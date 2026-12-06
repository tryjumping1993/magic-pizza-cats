(() => {
  'use strict';

  const Rules = window.MpcDuelRules;
  const Decks = window.MpcDeckRules;
  const alphabet = '23456789ABCDEFGHJKLMNPQRSTUVWXYZ';
  const WAIT = 25000;

  function makeCode() {
    return Array.from(crypto.getRandomValues(new Uint8Array(10)), value => alphabet[value % alphabet.length]).join('');
  }

  function normalizeCode(value) {
    const code = value.toUpperCase().replace(/[\s-]/g, '');
    return code.length === 10 && [...code].every(char => alphabet.includes(char)) ? code : null;
  }

  const peerId = code => 'mpc-' + code.toLowerCase();
  const formatCode = code => code.slice(0, 5) + '-' + code.slice(5);

  function createSession({ onStatus, onView, onError }) {
    let peer, wire, timeout, role, match, current, deck, room;
    let generation = 0;

    function close() {
      generation += 1;
      clearTimeout(timeout);
      wire?.close();
      peer?.destroy();
      wire = peer = match = current = null;
      room = null;
    }

    function fail(message) {
      close();
      onStatus('error', message);
    }

    function send(type, value = {}) {
      if (!wire?.open) return;
      try {
        wire.send({ version: Rules.PROTOCOL, type, ...value });
      } catch { fail('Connection lost'); }
    }

    function publish() {
      current = Rules.viewFor(match, 0);
      onView(current);
      send('state', { view: Rules.viewFor(match, 1) });
    }

    function act(side, revision, action) {
      if (revision !== match.revision) {
        if (side === 1) send('state', { view: Rules.viewFor(match, 1) });
        return;
      }
      const result = Rules.applyAction(match, side, action);
      if (result.ok) publish();
      else if (side === 1) send('error', { message: result.reason });
      else onError(result.reason);
    }

    function attach(conn, attempt) {
      if (wire || (role === 'host' && conn.serialization !== 'json')) {
        conn.close();
        return;
      }
      wire = conn;
      clearTimeout(timeout);
      timeout = setTimeout(() => {
        if (generation !== attempt) return;
        if (role === 'guest') fail('Connection timed out');
        else {
          wire = null;
          conn.close();
          onStatus('waiting', formatCode(room));
        }
      }, WAIT);

      conn.on('open', () => {
        if (attempt !== generation || wire !== conn) return;
        if (role === 'guest') send('join', { deck: { name: deck.name, cards: deck.cards } });
      });

      conn.on('data', packet => {
        if (attempt !== generation || wire !== conn || !packet || typeof packet !== 'object') return;
        if (packet.version !== Rules.PROTOCOL) {
          if (role === 'guest') fail('Game versions differ');
          else conn.close();
          return;
        }
        if (role === 'host' && packet.type === 'join' && !match) {
          if (Decks.validate(packet.deck)) {
            send('error', { message: 'Invalid deck' });
            conn.close();
            return;
          }
          clearTimeout(timeout);
          match = Rules.createMatch(deck, packet.deck);
          publish();
        } else if (role === 'host' && packet.type === 'action' && match) {
          if (!Number.isInteger(packet.revision) || !packet.action ||
              typeof packet.action !== 'object' || JSON.stringify(packet.action).length > 2048) return;
          act(1, packet.revision, packet.action);
        } else if (role === 'guest' && packet.type === 'state') {
          const view = packet.view;
          if (!view || view.you !== 1 || !Number.isInteger(view.revision) ||
              !Array.isArray(view.hand) || !Array.isArray(view.players) || view.players.length !== 2 ||
              (current && view.revision < current.revision)) return;
          clearTimeout(timeout);
          current = view;
          onView(current);
        } else if (role === 'guest' && packet.type === 'error' && typeof packet.message === 'string') {
          onError(packet.message.slice(0, 100));
        }
      });

      function disconnected() {
        if (attempt !== generation || wire !== conn) return;
        if (match || role === 'guest') fail('Rival disconnected');
        else {
          wire = null;
          clearTimeout(timeout);
          onStatus('waiting', formatCode(room));
        }
      }
      conn.on('close', disconnected);
      conn.on('error', disconnected);
    }

    function open(mode, selectedDeck, code = '') {
      close();
      role = mode;
      deck = selectedDeck;
      if (Decks.validate(deck)) { onStatus('error', 'Choose a valid deck'); return; }
      room = role === 'host' ? makeCode() : normalizeCode(code);
      if (!room) { onStatus('error', 'Invalid room code'); return; }
      if (typeof window.Peer !== 'function' || !window.RTCPeerConnection) {
        onStatus('error', 'WebRTC unavailable');
        return;
      }
      const attempt = generation;
      onStatus(role === 'host' ? 'starting' : 'joining');
      try {
        const defaults = window.peerjs.util.defaultConfig;
        const options = { secure: true, config: { ...defaults, iceServers: [
          { urls: 'stun:stun.cloudflare.com:3478' },
          ...defaults.iceServers,
        ] } };
        peer = role === 'host' ? new window.Peer(peerId(room), options) : new window.Peer(options);
      } catch {
        fail('Could not connect');
        return;
      }
      timeout = setTimeout(() => { if (generation === attempt) fail('Connection timed out'); }, WAIT);
      peer.on('open', () => {
        if (attempt !== generation) return;
        if (role === 'host') {
          clearTimeout(timeout);
          onStatus('waiting', formatCode(room));
        } else attach(peer.connect(peerId(room), { reliable: true, serialization: 'json' }), attempt);
      });
      peer.on('connection', conn => {
        if (attempt === generation && role === 'host') attach(conn, attempt);
        else conn.close();
      });
      peer.on('error', error => {
        if (attempt !== generation) return;
        if (error.type === 'peer-unavailable') fail('Room not found');
        else if (!current) fail('Could not connect');
      });
      peer.on('disconnected', () => {
        if (attempt === generation && !current) fail('Signaling disconnected');
      });
    }

    function submit(action) {
      if (!current) return;
      if (role === 'host') act(0, current.revision, action);
      else send('action', { revision: current.revision, action });
    }

    return { open, submit, close };
  }

  window.MpcDuelLink = { createSession };
})();
