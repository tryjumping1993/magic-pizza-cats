use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use async_trait::async_trait;
use futures_util::{SinkExt, StreamExt};
use rand::RngCore;
use serde_json::{Value, json};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio_tungstenite::tungstenite::Message as WsMessage;
use webrtc::data_channel::{DataChannel, DataChannelEvent, RTCDataChannelInit};
use webrtc::peer_connection::{
    PeerConnection, PeerConnectionBuilder, PeerConnectionEventHandler, RTCConfigurationBuilder,
    RTCIceCandidateInit, RTCIceServer, RTCPeerConnectionIceEvent, RTCPeerConnectionState,
    RTCSessionDescription,
};

use crate::engine::deck::{SavedDeck, validate_saved_deck};
use crate::engine::duel::{
    DuelAction, DuelDeckInput, DuelMatch, DuelView, apply_action, create_match, view_for,
};
use crate::engine::rng::SystemRng;
use crate::engine::types::DUEL_PROTOCOL;

const ALPHABET: &[u8] = b"23456789ABCDEFGHJKLMNPQRSTUVWXYZ";
const WAIT_TIMEOUT: Duration = Duration::from_secs(25);
const PEERJS_HOST: &str = "0.peerjs.com";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuelRole {
    Host,
    Guest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LobbyStatus {
    Idle,
    Starting,
    Joining,
    Waiting,
    Connected,
    Error,
}

#[derive(Debug, Clone)]
pub enum DuelEvent {
    Status(LobbyStatus, String),
    View(DuelView),
    Error(String),
}

pub fn make_code() -> String {
    let mut bytes = [0u8; 10];
    rand::rng().fill_bytes(&mut bytes);
    bytes
        .into_iter()
        .map(|b| ALPHABET[(b as usize) % ALPHABET.len()] as char)
        .collect()
}

pub fn normalize_code(value: &str) -> Option<String> {
    let cleaned: String = value
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '-')
        .map(|c| c.to_ascii_uppercase())
        .collect();
    if cleaned.len() == 10 && cleaned.bytes().all(|b| ALPHABET.contains(&b)) {
        Some(cleaned)
    } else {
        None
    }
}

pub fn format_code(code: &str) -> String {
    if code.len() == 10 {
        format!("{}-{}", &code[..5], &code[5..])
    } else {
        code.to_string()
    }
}

pub fn peer_id(code: &str) -> String {
    format!("mpc-{}", code.to_ascii_lowercase())
}

fn random_token(prefix: &str) -> String {
    let mut bytes = [0u8; 8];
    rand::rng().fill_bytes(&mut bytes);
    let mut hex = String::with_capacity(prefix.len() + 16);
    hex.push_str(prefix);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

fn runtime() -> &'static tokio::runtime::Runtime {
    static RT: OnceLock<tokio::runtime::Runtime> = OnceLock::new();
    RT.get_or_init(|| {
        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("Failed to start async network runtime")
    })
}

fn ensure_tls_provider() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
    });
}

enum SessionCmd {
    Submit(DuelAction),
    Close,
}

pub struct DuelSession {
    cmd_tx: Option<mpsc::UnboundedSender<SessionCmd>>,
    event_rx: Option<std::sync::mpsc::Receiver<DuelEvent>>,
    task: Option<JoinHandle<()>>,
}

impl Default for DuelSession {
    fn default() -> Self {
        Self::new()
    }
}

impl DuelSession {
    pub fn new() -> Self {
        Self {
            cmd_tx: None,
            event_rx: None,
            task: None,
        }
    }

    pub fn close(&mut self) {
        if let Some(tx) = self.cmd_tx.take() {
            let _ = tx.send(SessionCmd::Close);
        }
        if let Some(task) = self.task.take() {
            task.abort();
        }
        self.event_rx = None;
    }

    pub fn open(&mut self, role: DuelRole, deck: SavedDeck, code: &str) {
        self.close();
        let (ev_tx, ev_rx) = std::sync::mpsc::channel();
        self.event_rx = Some(ev_rx);

        if validate_saved_deck(&deck).is_err() {
            let _ = ev_tx.send(DuelEvent::Status(
                LobbyStatus::Error,
                "Choose a valid deck".into(),
            ));
            return;
        }

        let room = match role {
            DuelRole::Host => make_code(),
            DuelRole::Guest => match normalize_code(code) {
                Some(c) => c,
                None => {
                    let _ = ev_tx.send(DuelEvent::Status(
                        LobbyStatus::Error,
                        "Invalid room code".into(),
                    ));
                    return;
                }
            },
        };

        let (cmd_tx, cmd_rx) = mpsc::unbounded_channel();
        self.cmd_tx = Some(cmd_tx);

        let initial = match role {
            DuelRole::Host => LobbyStatus::Starting,
            DuelRole::Guest => LobbyStatus::Joining,
        };
        let _ = ev_tx.send(DuelEvent::Status(initial, String::new()));

        ensure_tls_provider();
        let handle = runtime().spawn(async move {
            if let Err(err) = run_session(role, deck, room, cmd_rx, ev_tx.clone()).await {
                let _ = ev_tx.send(DuelEvent::Status(LobbyStatus::Error, err));
            }
        });
        self.task = Some(handle);
    }

    pub fn submit(&mut self, action: DuelAction) {
        if let Some(tx) = &self.cmd_tx {
            let _ = tx.send(SessionCmd::Submit(action));
        }
    }

    pub fn poll(&mut self) -> Vec<DuelEvent> {
        let mut out = Vec::new();
        if let Some(rx) = &self.event_rx {
            while let Ok(ev) = rx.try_recv() {
                out.push(ev);
            }
        }
        out
    }
}

impl Drop for DuelSession {
    fn drop(&mut self) {
        self.close();
    }
}

enum InternalEvent {
    IceCandidate {
        dst: String,
        conn_id: String,
        candidate: RTCIceCandidateInit,
    },
    DataChannel(Arc<dyn DataChannel>),
    ConnectionFailed,
}

struct Handler {
    dst: Arc<Mutex<String>>,
    conn_id: Arc<Mutex<String>>,
    tx: mpsc::UnboundedSender<InternalEvent>,
}

#[async_trait]
impl PeerConnectionEventHandler for Handler {
    async fn on_ice_candidate(&self, event: RTCPeerConnectionIceEvent) {
        let Ok(init) = event.candidate.to_json() else {
            return;
        };
        let dst = self.dst.lock().map(|g| g.clone()).unwrap_or_default();
        let conn_id = self.conn_id.lock().map(|g| g.clone()).unwrap_or_default();
        if !dst.is_empty() && !init.candidate.is_empty() {
            let _ = self.tx.send(InternalEvent::IceCandidate {
                dst,
                conn_id,
                candidate: init,
            });
        }
    }

    async fn on_data_channel(&self, dc: Arc<dyn DataChannel>) {
        let _ = self.tx.send(InternalEvent::DataChannel(dc));
    }

    async fn on_connection_state_change(&self, state: RTCPeerConnectionState) {
        if matches!(
            state,
            RTCPeerConnectionState::Failed
                | RTCPeerConnectionState::Disconnected
                | RTCPeerConnectionState::Closed
        ) {
            let _ = self.tx.send(InternalEvent::ConnectionFailed);
        }
    }
}

async fn build_peer_connection(
    dst: Arc<Mutex<String>>,
    conn_id: Arc<Mutex<String>>,
    tx: mpsc::UnboundedSender<InternalEvent>,
) -> Result<Arc<dyn PeerConnection>, String> {
    let config = RTCConfigurationBuilder::default()
        .with_ice_servers(vec![
            RTCIceServer {
                urls: vec!["stun:stun.cloudflare.com:3478".to_string()],
                ..Default::default()
            },
            RTCIceServer {
                urls: vec!["stun:stun.l.google.com:19302".to_string()],
                ..Default::default()
            },
        ])
        .build();

    let pc = PeerConnectionBuilder::new()
        .with_configuration(config)
        .with_handler(Arc::new(Handler { dst, conn_id, tx }))
        .with_udp_addrs(vec!["0.0.0.0:0"])
        .build()
        .await
        .map_err(|_| "WebRTC unavailable".to_string())?;
    Ok(Arc::new(pc))
}

enum WireMsg {
    Opened,
    Text(String),
    Closed,
}

fn spawn_dc_reader(dc: Arc<dyn DataChannel>, tx: mpsc::UnboundedSender<WireMsg>) -> JoinHandle<()> {
    tokio::spawn(async move {
        while let Some(ev) = dc.poll().await {
            match ev {
                DataChannelEvent::OnOpen => {
                    let _ = tx.send(WireMsg::Opened);
                }
                DataChannelEvent::OnMessage(msg) => {
                    if let Ok(text) = String::from_utf8(msg.data.to_vec()) {
                        let _ = tx.send(WireMsg::Text(text));
                    }
                }
                DataChannelEvent::OnClose => {
                    let _ = tx.send(WireMsg::Closed);
                    break;
                }
                _ => {}
            }
        }
    })
}

async fn send_packet(dc: &Option<Arc<dyn DataChannel>>, value: &Value) -> Result<(), String> {
    let Some(channel) = dc else {
        return Ok(());
    };
    let text = serde_json::to_string(value).map_err(|_| "Connection lost".to_string())?;
    channel
        .send_text(&text)
        .await
        .map_err(|_| "Connection lost".to_string())
}

async fn run_session(
    role: DuelRole,
    deck: SavedDeck,
    room: String,
    mut cmd_rx: mpsc::UnboundedReceiver<SessionCmd>,
    ev_tx: std::sync::mpsc::Sender<DuelEvent>,
) -> Result<(), String> {
    let local_id = match role {
        DuelRole::Host => peer_id(&room),
        DuelRole::Guest => random_token("mpc-g-"),
    };
    let token = random_token("t");
    let ws_url = format!("wss://{PEERJS_HOST}/peerjs?key=peerjs&id={local_id}&token={token}");

    let (ws_stream, _) = tokio::time::timeout(
        WAIT_TIMEOUT,
        tokio_tungstenite::connect_async(&ws_url),
    )
    .await
    .map_err(|_| "Connection timed out".to_string())?
    .map_err(|_| "Could not connect".to_string())?;

    let (mut ws_write, mut ws_read) = ws_stream.split();

    // Wait for PeerJS OPEN message.
    let open_deadline = tokio::time::Instant::now() + WAIT_TIMEOUT;
    loop {
        let next = tokio::time::timeout_at(open_deadline, ws_read.next())
            .await
            .map_err(|_| "Connection timed out".to_string())?;
        match next {
            Some(Ok(WsMessage::Text(txt))) => {
                if let Ok(v) = serde_json::from_str::<Value>(&txt) {
                    match v.get("type").and_then(Value::as_str) {
                        Some("OPEN") => break,
                        Some("ID-TAKEN") | Some("ERROR") => {
                            return Err("Could not connect".into());
                        }
                        _ => {}
                    }
                }
            }
            Some(Ok(WsMessage::Ping(p))) => {
                let _ = ws_write.send(WsMessage::Pong(p)).await;
            }
            Some(Ok(WsMessage::Close(_))) | None | Some(Err(_)) => {
                return Err("Signaling disconnected".into());
            }
            _ => {}
        }
    }

    let (int_tx, mut int_rx) = mpsc::unbounded_channel::<InternalEvent>();
    let (wire_tx, mut wire_rx) = mpsc::unbounded_channel::<WireMsg>();

    let remote_dst = Arc::new(Mutex::new(String::new()));
    let conn_id_shared = Arc::new(Mutex::new(String::new()));

    let mut pc: Option<Arc<dyn PeerConnection>> = None;
    let mut dc: Option<Arc<dyn DataChannel>> = None;
    let mut dc_task: Option<JoinHandle<()>> = None;
    let mut match_state: Option<DuelMatch> = None;
    let mut current_view: Option<DuelView> = None;
    let mut connect_deadline: Option<tokio::time::Instant> = None;

    if role == DuelRole::Host {
        let _ = ev_tx.send(DuelEvent::Status(LobbyStatus::Waiting, format_code(&room)));
    } else {
        let host_id = peer_id(&room);
        let cid = random_token("dc_");
        *remote_dst.lock().unwrap() = host_id.clone();
        *conn_id_shared.lock().unwrap() = cid.clone();

        let created_pc =
            build_peer_connection(remote_dst.clone(), conn_id_shared.clone(), int_tx.clone())
                .await?;
        let init = RTCDataChannelInit {
            ordered: true,
            ..Default::default()
        };
        let channel = created_pc
            .create_data_channel(&cid, Some(init))
            .await
            .map_err(|_| "Could not connect".to_string())?;
        dc_task = Some(spawn_dc_reader(channel.clone(), wire_tx.clone()));
        dc = Some(channel);

        let offer = created_pc
            .create_offer(None)
            .await
            .map_err(|_| "Could not connect".to_string())?;
        let offer_sdp = offer.sdp.clone();
        created_pc
            .set_local_description(offer)
            .await
            .map_err(|_| "Could not connect".to_string())?;
        pc = Some(created_pc);

        let msg = json!({
            "type": "OFFER",
            "dst": host_id,
            "payload": {
                "sdp": { "type": "offer", "sdp": offer_sdp },
                "type": "data",
                "connectionId": cid,
                "label": cid,
                "reliable": true,
                "serialization": "json",
            }
        });
        ws_write
            .send(WsMessage::Text(msg.to_string().into()))
            .await
            .map_err(|_| "Could not connect".to_string())?;
        connect_deadline = Some(tokio::time::Instant::now() + WAIT_TIMEOUT);
    }

    let mut heartbeat = tokio::time::interval(Duration::from_secs(20));
    heartbeat.tick().await;

    loop {
        let timeout_fut = async {
            if let Some(deadline) = connect_deadline {
                tokio::time::sleep_until(deadline).await;
            } else {
                std::future::pending::<()>().await;
            }
        };

        tokio::select! {
            _ = heartbeat.tick() => {
                let _ = ws_write.send(WsMessage::Text(r#"{"type":"HEARTBEAT"}"#.into())).await;
            }

            _ = timeout_fut => {
                connect_deadline = None;
                if role == DuelRole::Guest {
                    if let Some(p) = pc.take() { let _ = p.close().await; }
                    return Err("Connection timed out".into());
                } else {
                    if let Some(t) = dc_task.take() { t.abort(); }
                    dc = None;
                    if let Some(p) = pc.take() { let _ = p.close().await; }
                    *remote_dst.lock().unwrap() = String::new();
                    *conn_id_shared.lock().unwrap() = String::new();
                    let _ = ev_tx.send(DuelEvent::Status(LobbyStatus::Waiting, format_code(&room)));
                }
            }

            cmd = cmd_rx.recv() => {
                match cmd {
                    None | Some(SessionCmd::Close) => {
                        if let Some(t) = dc_task.take() { t.abort(); }
                        if let Some(p) = pc.take() { let _ = p.close().await; }
                        let _ = ws_write.close().await;
                        return Ok(());
                    }
                    Some(SessionCmd::Submit(action)) => {
                        let Some(cur) = current_view.clone() else { continue; };
                        if role == DuelRole::Host {
                            if let Some(m) = match_state.as_mut() {
                                if cur.revision == m.revision {
                                    let mut rng = SystemRng;
                                    let res = apply_action(m, 0, &action, &mut rng);
                                    if res.ok {
                                        let host_view = view_for(m, 0);
                                        let guest_view = view_for(m, 1);
                                        current_view = Some(host_view.clone());
                                        let _ = ev_tx.send(DuelEvent::View(host_view));
                                        let pkt = json!({
                                            "version": DUEL_PROTOCOL,
                                            "type": "state",
                                            "view": guest_view,
                                        });
                                        if send_packet(&dc, &pkt).await.is_err() {
                                            return Err("Connection lost".into());
                                        }
                                    } else if let Some(reason) = res.reason {
                                        let _ = ev_tx.send(DuelEvent::Error(reason));
                                    }
                                }
                            }
                        } else {
                            let pkt = json!({
                                "version": DUEL_PROTOCOL,
                                "type": "action",
                                "revision": cur.revision,
                                "action": action,
                            });
                            if send_packet(&dc, &pkt).await.is_err() {
                                return Err("Connection lost".into());
                            }
                        }
                    }
                }
            }

            int_ev = int_rx.recv() => {
                let Some(ev) = int_ev else { continue; };
                match ev {
                    InternalEvent::IceCandidate { dst, conn_id, candidate } => {
                        let msg = json!({
                            "type": "CANDIDATE",
                            "dst": dst,
                            "payload": {
                                "candidate": candidate,
                                "type": "data",
                                "connectionId": conn_id,
                            }
                        });
                        let _ = ws_write.send(WsMessage::Text(msg.to_string().into())).await;
                    }
                    InternalEvent::DataChannel(channel) => {
                        if role == DuelRole::Host && dc.is_none() {
                            dc_task = Some(spawn_dc_reader(channel.clone(), wire_tx.clone()));
                            dc = Some(channel);
                        }
                    }
                    InternalEvent::ConnectionFailed => {
                        if match_state.is_some() || role == DuelRole::Guest {
                            return Err("Rival disconnected".into());
                        } else {
                            if let Some(t) = dc_task.take() { t.abort(); }
                            dc = None;
                            if let Some(p) = pc.take() { let _ = p.close().await; }
                            connect_deadline = None;
                            let _ = ev_tx.send(DuelEvent::Status(LobbyStatus::Waiting, format_code(&room)));
                        }
                    }
                }
            }

            wire_ev = wire_rx.recv() => {
                let Some(ev) = wire_ev else { continue; };
                match ev {
                    WireMsg::Opened => {
                        if role == DuelRole::Guest {
                            let pkt = json!({
                                "version": DUEL_PROTOCOL,
                                "type": "join",
                                "deck": {
                                    "name": deck.name,
                                    "cards": deck.cards,
                                }
                            });
                            if send_packet(&dc, &pkt).await.is_err() {
                                return Err("Connection lost".into());
                            }
                        }
                    }
                    WireMsg::Closed => {
                        if match_state.is_some() || role == DuelRole::Guest {
                            return Err("Rival disconnected".into());
                        } else {
                            if let Some(t) = dc_task.take() { t.abort(); }
                            dc = None;
                            if let Some(p) = pc.take() { let _ = p.close().await; }
                            connect_deadline = None;
                            let _ = ev_tx.send(DuelEvent::Status(LobbyStatus::Waiting, format_code(&room)));
                        }
                    }
                    WireMsg::Text(text) => {
                        let Ok(pkt) = serde_json::from_str::<Value>(&text) else { continue; };
                        let version = pkt.get("version").and_then(Value::as_u64).unwrap_or(0);
                        if version != DUEL_PROTOCOL as u64 {
                            if role == DuelRole::Guest {
                                return Err("Game versions differ".into());
                            } else {
                                if let Some(p) = pc.take() { let _ = p.close().await; }
                                dc = None;
                                continue;
                            }
                        }
                        let kind = pkt.get("type").and_then(Value::as_str).unwrap_or("");
                        if role == DuelRole::Host && kind == "join" && match_state.is_none() {
                            let guest_name = pkt
                                .pointer("/deck/name")
                                .and_then(Value::as_str)
                                .unwrap_or("Rival")
                                .to_string();
                            let guest_cards: Vec<String> = pkt
                                .pointer("/deck/cards")
                                .and_then(Value::as_array)
                                .map(|arr| {
                                    arr.iter()
                                        .filter_map(Value::as_str)
                                        .map(ToString::to_string)
                                        .collect()
                                })
                                .unwrap_or_default();
                            let guest_deck = SavedDeck {
                                id: "deck-guest".into(),
                                name: guest_name,
                                cards: guest_cards,
                            };
                            if validate_saved_deck(&guest_deck).is_err() {
                                let err_pkt = json!({
                                    "version": DUEL_PROTOCOL,
                                    "type": "error",
                                    "message": "Invalid deck",
                                });
                                let _ = send_packet(&dc, &err_pkt).await;
                                if let Some(p) = pc.take() { let _ = p.close().await; }
                                dc = None;
                                continue;
                            }
                            connect_deadline = None;
                            let mut rng = SystemRng;
                            let host_input = DuelDeckInput {
                                name: deck.name.clone(),
                                cards: deck.cards.clone(),
                            };
                            let guest_input = DuelDeckInput {
                                name: guest_deck.name.clone(),
                                cards: guest_deck.cards.clone(),
                            };
                            match create_match(&host_input, &guest_input, &mut rng) {
                                Ok(m) => {
                                    let host_view = view_for(&m, 0);
                                    let guest_view = view_for(&m, 1);
                                    match_state = Some(m);
                                    current_view = Some(host_view.clone());
                                    let _ = ev_tx.send(DuelEvent::Status(LobbyStatus::Connected, String::new()));
                                    let _ = ev_tx.send(DuelEvent::View(host_view));
                                    let state_pkt = json!({
                                        "version": DUEL_PROTOCOL,
                                        "type": "state",
                                        "view": guest_view,
                                    });
                                    if send_packet(&dc, &state_pkt).await.is_err() {
                                        return Err("Connection lost".into());
                                    }
                                }
                                Err(_) => {
                                    return Err("Invalid deck".into());
                                }
                            }
                        } else if role == DuelRole::Host && kind == "action" {
                            let Some(m) = match_state.as_mut() else { continue; };
                            let Some(rev) = pkt.get("revision").and_then(Value::as_u64) else { continue; };
                            let Some(act_val) = pkt.get("action") else { continue; };
                            if serde_json::to_string(act_val).map(|s| s.len() > 2048).unwrap_or(true) {
                                continue;
                            }
                            if rev != m.revision {
                                let sync = json!({
                                    "version": DUEL_PROTOCOL,
                                    "type": "state",
                                    "view": view_for(m, 1),
                                });
                                let _ = send_packet(&dc, &sync).await;
                                continue;
                            }
                            let Ok(action) = serde_json::from_value::<DuelAction>(act_val.clone()) else {
                                continue;
                            };
                            let mut rng = SystemRng;
                            let res = apply_action(m, 1, &action, &mut rng);
                            if res.ok {
                                let host_view = view_for(m, 0);
                                let guest_view = view_for(m, 1);
                                current_view = Some(host_view.clone());
                                let _ = ev_tx.send(DuelEvent::View(host_view));
                                let state_pkt = json!({
                                    "version": DUEL_PROTOCOL,
                                    "type": "state",
                                    "view": guest_view,
                                });
                                if send_packet(&dc, &state_pkt).await.is_err() {
                                    return Err("Connection lost".into());
                                }
                            } else if let Some(reason) = res.reason {
                                let err_pkt = json!({
                                    "version": DUEL_PROTOCOL,
                                    "type": "error",
                                    "message": reason,
                                });
                                let _ = send_packet(&dc, &err_pkt).await;
                            }
                        } else if role == DuelRole::Guest && kind == "state" {
                            let Some(view_val) = pkt.get("view") else { continue; };
                            let Ok(view) = serde_json::from_value::<DuelView>(view_val.clone()) else {
                                continue;
                            };
                            if view.you != 1 {
                                continue;
                            }
                            if let Some(prev) = &current_view {
                                if view.revision < prev.revision {
                                    continue;
                                }
                            }
                            connect_deadline = None;
                            current_view = Some(view.clone());
                            let _ = ev_tx.send(DuelEvent::Status(LobbyStatus::Connected, String::new()));
                            let _ = ev_tx.send(DuelEvent::View(view));
                        } else if role == DuelRole::Guest && kind == "error" {
                            if let Some(msg) = pkt.get("message").and_then(Value::as_str) {
                                let truncated: String = msg.chars().take(100).collect();
                                let _ = ev_tx.send(DuelEvent::Error(truncated));
                            }
                        }
                    }
                }
            }

            ws_msg = ws_read.next() => {
                match ws_msg {
                    Some(Ok(WsMessage::Text(txt))) => {
                        let Ok(sig) = serde_json::from_str::<Value>(&txt) else { continue; };
                        let kind = sig.get("type").and_then(Value::as_str).unwrap_or("");
                        match kind {
                            "OFFER" if role == DuelRole::Host && pc.is_none() => {
                                let src = sig.get("src").and_then(Value::as_str).unwrap_or("").to_string();
                                let payload = sig.get("payload").cloned().unwrap_or(Value::Null);
                                let serialization = payload.get("serialization").and_then(Value::as_str).unwrap_or("json");
                                if serialization != "json" || src.is_empty() {
                                    continue;
                                }
                                let cid = payload.get("connectionId").and_then(Value::as_str).unwrap_or("").to_string();
                                let sdp = payload.pointer("/sdp/sdp").and_then(Value::as_str).unwrap_or("").to_string();
                                if sdp.is_empty() {
                                    continue;
                                }
                                *remote_dst.lock().unwrap() = src.clone();
                                *conn_id_shared.lock().unwrap() = cid.clone();
                                let Ok(created_pc) = build_peer_connection(
                                    remote_dst.clone(),
                                    conn_id_shared.clone(),
                                    int_tx.clone(),
                                ).await else { continue; };
                                let Ok(offer_desc) = RTCSessionDescription::offer(sdp) else { continue; };
                                if created_pc.set_remote_description(offer_desc).await.is_err() {
                                    continue;
                                }
                                let Ok(answer) = created_pc.create_answer(None).await else { continue; };
                                let answer_sdp = answer.sdp.clone();
                                if created_pc.set_local_description(answer).await.is_err() {
                                    continue;
                                }
                                pc = Some(created_pc);
                                connect_deadline = Some(tokio::time::Instant::now() + WAIT_TIMEOUT);
                                let reply = json!({
                                    "type": "ANSWER",
                                    "dst": src,
                                    "payload": {
                                        "sdp": { "type": "answer", "sdp": answer_sdp },
                                        "type": "data",
                                        "connectionId": cid,
                                    }
                                });
                                let _ = ws_write.send(WsMessage::Text(reply.to_string().into())).await;
                            }
                            "ANSWER" if role == DuelRole::Guest => {
                                if let Some(p) = &pc {
                                    if let Some(sdp) = sig.pointer("/payload/sdp/sdp").and_then(Value::as_str) {
                                        if let Ok(desc) = RTCSessionDescription::answer(sdp.to_string()) {
                                            let _ = p.set_remote_description(desc).await;
                                        }
                                    }
                                }
                            }
                            "CANDIDATE" => {
                                if let Some(p) = &pc {
                                    if let Some(cand_val) = sig.pointer("/payload/candidate") {
                                        if let Ok(init) = serde_json::from_value::<RTCIceCandidateInit>(cand_val.clone()) {
                                            if !init.candidate.is_empty() {
                                                let _ = p.add_ice_candidate(init).await;
                                            }
                                        }
                                    }
                                }
                            }
                            "EXPIRE" => {
                                if role == DuelRole::Guest && current_view.is_none() {
                                    return Err("Room not found".into());
                                }
                            }
                            "ERROR" => {
                                if current_view.is_none() {
                                    let msg = sig.pointer("/payload/msg").and_then(Value::as_str).unwrap_or("");
                                    if msg.contains("Could not connect to peer") {
                                        return Err("Room not found".into());
                                    }
                                    return Err("Could not connect".into());
                                }
                            }
                            _ => {}
                        }
                    }
                    Some(Ok(WsMessage::Ping(p))) => {
                        let _ = ws_write.send(WsMessage::Pong(p)).await;
                    }
                    Some(Ok(WsMessage::Close(_))) | None | Some(Err(_)) => {
                        if current_view.is_none() {
                            return Err("Signaling disconnected".into());
                        }
                    }
                    _ => {}
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_codes_generate_normalize_and_format() {
        let code = make_code();
        assert_eq!(code.len(), 10);
        assert_eq!(normalize_code(&format_code(&code)), Some(code.clone()));
        assert_eq!(
            normalize_code(&format!(" {} ", code.to_ascii_lowercase())),
            Some(code.clone())
        );
        assert_eq!(peer_id(&code), format!("mpc-{}", code.to_ascii_lowercase()));
        assert_eq!(normalize_code("short"), None);
        assert_eq!(normalize_code("00000-00000"), None); // '0' not in alphabet
        assert_eq!(normalize_code("IIIII-OOOOO"), None); // 'I' and 'O' excluded
    }
}
