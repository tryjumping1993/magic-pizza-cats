use crate::engine::acts::{ACTS, BOSS_TIERS, EVENTS, event_def, generate_map};
use crate::engine::cards::{
    CARD_DEFS, RELIC_DEFS, STARTER_DECKS, card_def, has_relic, instantiate_card, is_build_around,
    is_curse, is_pantry, is_pantry_def, relic_def, starter_deck,
};
use crate::engine::combat::{heal_player, refill_mana, start_combat};
use crate::engine::rng::{Rng, RngExt, make_uid};
use crate::engine::types::{
    ALL_ENHANCEMENTS, BASE_PLAYER_HP, CardDef, CardInst, Color, CombatKind, DeckActionResult,
    DeckPickKind, DeckPickSource, DeckPickState, EnhancementId, EventChoiceResult, EventEffectDef,
    EventOutcomeState, EventState, FoeDef, MANA_COLORS, MAX_RELICS, MIN_DECK, MapNode,
    OpenPackState, REST_HEAL, RUN_VERSION, Rarity, RestState, RewardCardChoice, RewardCardResult,
    RunPhase, RunState, ShopCardSlot, ShopPackSlot, ShopRelicSlot, ShopState, SimpleResult,
    StopMode, StopType, TravelResult, TreasureState,
};
use std::collections::{HashMap, HashSet};

// --- Run Creation & Progression ----------------------------------------------

pub fn create_run(starter_id: &str, rng: &mut dyn Rng) -> RunState {
    let starter = starter_deck(starter_id).unwrap_or(&STARTER_DECKS[0]);
    let cards: Vec<String> = starter.cards.iter().map(|s| (*s).to_string()).collect();
    create_run_from_deck(starter.id, starter.name, &cards, rng)
}

pub fn create_run_from_deck(
    id: &str,
    name: &str,
    cards: &[String],
    rng: &mut dyn Rng,
) -> RunState {
    let mut run = RunState {
        version: RUN_VERSION,
        run_id: make_uid("run"),
        starter_id: id.to_string(),
        deck_name: name.trim().to_string(),
        phase: RunPhase::Map,
        act_index: 0,
        map: None,
        node_id: None,
        path: Vec::new(),
        player_hp: BASE_PLAYER_HP,
        player_max_hp: BASE_PLAYER_HP,
        coins: 6,
        free_rerolls: 0,
        relics: Vec::new(),
        nine_lives_used: false,
        deck: cards.iter().map(|cid| instantiate_card(cid, &[])).collect(),
        max_hit: 0,
        fight_seq: 0,
        fights_won: 0,
        bosses_defeated: Vec::new(),
        elites_defeated: Vec::new(),
        act_clears: Vec::new(),
        seen: Vec::new(),
        reported: false,
        carried_over: false,
        stop_mode: StopMode::All,
        combat: None,
        shop: None,
        reward: None,
        rest: None,
        event: None,
        treasure: None,
        pick: None,
    };
    enter_act(&mut run, 0, rng);
    run
}

pub fn enter_act(run: &mut RunState, index: usize, rng: &mut dyn Rng) {
    run.act_index = index;
    run.map = Some(generate_map(rng));
    run.node_id = None;
    run.path.clear();
    run.phase = RunPhase::Map;
    run.combat = None;
    run.shop = None;
    run.reward = None;
    run.rest = None;
    run.event = None;
    run.treasure = None;
    run.pick = None;
}

pub fn ensure_pantry(run: &mut RunState) {
    let starter = starter_deck(&run.starter_id).unwrap_or(&STARTER_DECKS[0]);
    let kinds: Vec<&'static str> = starter
        .colors
        .iter()
        .filter_map(|c| c.pantry_card_id())
        .collect();
    let fallback: Vec<&'static str> = MANA_COLORS
        .iter()
        .filter_map(|c| c.pantry_card_id())
        .collect();
    let list = if kinds.is_empty() { &fallback } else { &kinds };
    let want = ((run.deck.len() as f64) * 0.36).round().max(5.0) as usize;
    let mut have = run.deck.iter().filter(|c| is_pantry(c)).count();
    let mut i = 0;
    while have < want {
        run.deck.push(instantiate_card(list[i % list.len()], &[]));
        i += 1;
        have += 1;
    }
}

// --- Save / Load & Migration (v6, v5, v2-4, legacy gauntlet) -----------------

pub fn save_run_json(run: &RunState) -> String {
    serde_json::to_string(run).unwrap_or_default()
}

pub fn load_run_json(json: &str, rng: &mut dyn Rng) -> Option<RunState> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    upgrade_run_value(value, rng)
}

pub fn upgrade_run(mut run: RunState, rng: &mut dyn Rng) -> Option<RunState> {
    if run.run_id.is_empty() {
        return None;
    }
    if run.version == RUN_VERSION || run.version == 5 {
        if run.map.as_ref().is_none_or(|m| m.nodes.is_empty()) {
            return None;
        }
        run.version = RUN_VERSION;
        if let Some(c) = run.combat.as_mut() {
            if c.mana.is_empty() {
                refill_mana(c);
            }
        }
        return Some(run);
    }
    if matches!(run.version, 2..=4) {
        if run.map.as_ref().is_none_or(|m| m.nodes.is_empty())
            || matches!(run.phase, RunPhase::Victory | RunPhase::Defeat)
            || run.player_hp <= 0
        {
            return None;
        }
        run.version = RUN_VERSION;
        ensure_pantry(&mut run);
        if run.phase == RunPhase::Combat {
            run.path.pop();
            run.node_id = run.path.last().cloned();
            run.combat = None;
            run.phase = RunPhase::Map;
        }
        run.carried_over = true;
        return Some(run);
    }
    // Legacy gauntlet fallback via JSON value
    let val = serde_json::to_value(&run).ok()?;
    upgrade_run_value(val, rng)
}

pub fn upgrade_run_value(mut val: serde_json::Value, rng: &mut dyn Rng) -> Option<RunState> {
    let obj = val.as_object_mut()?;
    let run_id = obj.get("runId")?.as_str()?.to_string();
    if run_id.is_empty() || !obj.get("deck")?.is_array() {
        return None;
    }
    let version = obj.get("version").and_then(|v| v.as_u64()).unwrap_or(0) as u32;

    if version == RUN_VERSION || version == 5 {
        let has_nodes = obj
            .get("map")
            .and_then(|m| m.get("nodes"))
            .and_then(|n| n.as_array())
            .is_some();
        if !has_nodes {
            return None;
        }
        let missing_mana = obj
            .get("combat")
            .and_then(|c| c.as_object())
            .is_some_and(|c| c.get("mana").is_none() || c.get("mana").is_some_and(|m| m.is_null()));
        obj.insert("version".to_string(), serde_json::json!(RUN_VERSION));
        let mut run: RunState = serde_json::from_value(val).ok()?;
        if missing_mana {
            if let Some(c) = run.combat.as_mut() {
                refill_mana(c);
            }
        }
        return Some(run);
    }

    if matches!(version, 2..=4) {
        let has_nodes = obj
            .get("map")
            .and_then(|m| m.get("nodes"))
            .and_then(|n| n.as_array())
            .is_some();
        let phase = obj.get("phase").and_then(|p| p.as_str()).unwrap_or("");
        let hp = obj.get("playerHp").and_then(|h| h.as_i64()).unwrap_or(0);
        if !has_nodes || phase == "victory" || phase == "defeat" || hp <= 0 {
            return None;
        }
        obj.insert("version".to_string(), serde_json::json!(RUN_VERSION));
        let mut run: RunState = serde_json::from_value(val).ok()?;
        ensure_pantry(&mut run);
        if run.phase == RunPhase::Combat {
            run.path.pop();
            run.node_id = run.path.last().cloned();
            run.combat = None;
            run.phase = RunPhase::Map;
        }
        run.carried_over = true;
        return Some(run);
    }

    // Version 0 / omitted: legacy gauntlet save
    let phase = obj.get("phase").and_then(|p| p.as_str()).unwrap_or("");
    let saved_hp = obj.get("playerHp").and_then(|h| h.as_i64()).unwrap_or(0) as i32;
    if version != 0 || phase == "victory" || phase == "defeat" || saved_hp <= 0 {
        return None;
    }

    let starter_id = obj
        .get("starterId")
        .and_then(|s| s.as_str())
        .unwrap_or("woodfired");
    let mut run = create_run(starter_id, rng);
    run.run_id = run_id;

    let mut deck = Vec::new();
    if let Some(arr) = obj.get("deck").and_then(|d| d.as_array()) {
        for item in arr {
            let Some(cid) = item.get("id").and_then(|s| s.as_str()) else {
                continue;
            };
            if card_def(cid).is_none() {
                continue;
            }
            let uid = item
                .get("uid")
                .and_then(|s| s.as_str())
                .map(str::to_string)
                .unwrap_or_else(|| make_uid("card"));
            let enhancements: Vec<EnhancementId> = item
                .get("enhancements")
                .and_then(|e| e.as_array())
                .map(|list| {
                    list.iter()
                        .filter_map(|v| v.as_str().and_then(EnhancementId::from_str_opt))
                        .collect()
                })
                .unwrap_or_default();
            deck.push(CardInst {
                uid,
                id: cid.to_string(),
                enhancements,
                discount: 0,
                extra_kw: Vec::new(),
            });
        }
    }
    run.deck = deck;
    run.coins = obj
        .get("coins")
        .and_then(|c| c.as_i64())
        .unwrap_or(0)
        .max(0) as i32;
    run.free_rerolls = obj
        .get("freeRerolls")
        .and_then(|c| c.as_i64())
        .unwrap_or(0)
        .max(0) as i32;
    run.relics = obj
        .get("relics")
        .and_then(|r| r.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str())
                .filter(|id| relic_def(id).is_some())
                .take(MAX_RELICS)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    run.nine_lives_used = obj
        .get("nineLivesUsed")
        .and_then(|b| b.as_bool())
        .unwrap_or(false);
    run.max_hit = obj.get("maxHit").and_then(|m| m.as_i64()).unwrap_or(0) as i32;
    run.player_hp = BASE_PLAYER_HP.min(saved_hp + BASE_PLAYER_HP - 25);
    ensure_pantry(&mut run);
    let bout_index = obj
        .get("boutIndex")
        .and_then(|b| b.as_i64())
        .unwrap_or(0)
        .clamp(0, (ACTS.len() - 1) as i64) as usize;
    enter_act(&mut run, bout_index, rng);
    run.carried_over = true;
    Some(run)
}

// --- Map Navigation ----------------------------------------------------------

pub fn node_by_id<'a>(run: &'a RunState, id: &str) -> Option<&'a MapNode> {
    let map = run.map.as_ref()?;
    if id == "boss" {
        Some(&map.boss)
    } else {
        map.nodes.iter().find(|n| n.id == id)
    }
}

pub fn available_nodes(run: &RunState) -> Vec<String> {
    if run.phase != RunPhase::Map {
        return Vec::new();
    }
    let Some(map) = run.map.as_ref() else {
        return Vec::new();
    };
    match run.node_id.as_deref() {
        None => map
            .nodes
            .iter()
            .filter(|n| n.floor == 0)
            .map(|n| n.id.clone())
            .collect(),
        Some(id) => node_by_id(run, id)
            .map(|n| n.next.clone())
            .unwrap_or_default(),
    }
}

fn pick_unseen_id<T: Copy>(
    run: &mut RunState,
    list: &[T],
    id_of: impl Fn(&T) -> &'static str,
    rng: &mut dyn Rng,
) -> T {
    let fresh: Vec<T> = list
        .iter()
        .copied()
        .filter(|item| !run.seen.iter().any(|s| s == id_of(item)))
        .collect();
    let chosen = if !fresh.is_empty() {
        *rng.pick(&fresh).unwrap()
    } else {
        *rng.pick(list).unwrap()
    };
    let cid = id_of(&chosen);
    run.seen.retain(|s| s != cid);
    run.seen.push(cid.to_string());
    if run.seen.len() > 60 {
        let excess = run.seen.len() - 60;
        run.seen.drain(0..excess);
    }
    chosen
}

pub fn travel_to(run: &mut RunState, node_id: &str, rng: &mut dyn Rng) -> TravelResult {
    if !available_nodes(run).iter().any(|id| id == node_id) {
        return TravelResult {
            ok: false,
            reason: Some("No road leads there from here".to_string()),
            stop_type: None,
        };
    }
    let Some(stop_type) = node_by_id(run, node_id).map(|n| n.node_type) else {
        return TravelResult {
            ok: false,
            reason: Some("Unknown stop".to_string()),
            stop_type: None,
        };
    };
    let act = &ACTS[run.act_index.min(ACTS.len() - 1)];
    run.node_id = Some(node_id.to_string());
    run.path.push(node_id.to_string());
    run.combat = None;

    match stop_type {
        StopType::Fight => {
            let foe = pick_unseen_id(run, act.foes, |f: &FoeDef| f.id, rng);
            start_combat(run, foe, CombatKind::Fight, rng);
        }
        StopType::Elite => {
            let tier = BOSS_TIERS[run.act_index.min(BOSS_TIERS.len() - 1)];
            let foe = pick_unseen_id(run, tier, |f: &FoeDef| f.id, rng);
            start_combat(run, foe, CombatKind::Elite, rng);
        }
        StopType::Boss => {
            start_combat(run, act.boss, CombatKind::Boss, rng);
        }
        StopType::Shop => {
            run.shop = Some(generate_shop(run, rng));
            if has_relic(run, "golden_peel") {
                run.free_rerolls += 1;
            }
            run.phase = RunPhase::Shop;
        }
        StopType::Rest => {
            let seasoning = *rng.pick(&ALL_ENHANCEMENTS).unwrap();
            run.rest = Some(RestState {
                done: false,
                seasoning,
                result: None,
            });
            run.phase = RunPhase::Rest;
        }
        StopType::Event => {
            let ev_id = pick_unseen_id(
                run,
                &EVENTS.iter().map(|e| e.id).collect::<Vec<_>>(),
                |id| *id,
                rng,
            );
            run.event = Some(EventState {
                id: ev_id.to_string(),
                result: None,
            });
            run.phase = RunPhase::Event;
        }
        StopType::Treasure => {
            let relic = grant_relic(run, rng);
            let coins = if relic.is_some() { 0 } else { 25 };
            run.coins += coins;
            run.treasure = Some(TreasureState { relic, coins });
            run.phase = RunPhase::Treasure;
        }
    }

    TravelResult {
        ok: true,
        reason: None,
        stop_type: Some(stop_type),
    }
}

pub fn leave_stop(run: &mut RunState, rng: &mut dyn Rng) -> bool {
    if !matches!(
        run.phase,
        RunPhase::Reward | RunPhase::Shop | RunPhase::Rest | RunPhase::Event | RunPhase::Treasure
    ) {
        return false;
    }
    if run.phase == RunPhase::Event && run.event.as_ref().is_none_or(|e| e.result.is_none()) {
        return false;
    }
    let act_cleared = run.phase == RunPhase::Reward
        && run
            .reward
            .as_ref()
            .is_some_and(|r| r.kind == CombatKind::Boss);
    if act_cleared {
        enter_act(run, run.act_index + 1, rng);
    } else {
        run.combat = None;
        run.shop = None;
        run.reward = None;
        run.rest = None;
        run.event = None;
        run.treasure = None;
        run.pick = None;
        run.phase = RunPhase::Map;
    }
    true
}

// --- Loot, Catalogue & Rewards -----------------------------------------------

pub fn catalogue(run: &RunState) -> Vec<&'static CardDef> {
    CARD_DEFS
        .iter()
        .filter(|d| {
            !is_pantry_def(d) && !(d.legendary && run.deck.iter().any(|c| c.id == d.id))
        })
        .collect()
}

pub fn grant_relic(run: &mut RunState, rng: &mut dyn Rng) -> Option<String> {
    if run.relics.len() >= MAX_RELICS {
        return None;
    }
    let unowned: Vec<&'static str> = RELIC_DEFS
        .iter()
        .filter(|r| !has_relic(run, r.id))
        .map(|r| r.id)
        .collect();
    if unowned.is_empty() {
        return None;
    }
    let chosen = (*rng.pick(&unowned)?).to_string();
    run.relics.push(chosen.clone());
    Some(chosen)
}

pub fn deck_tags(run: &RunState) -> HashMap<&'static str, usize> {
    let mut seen = HashMap::new();
    for card in &run.deck {
        if let Some(def) = card_def(&card.id) {
            for &t in def.tags {
                *seen.entry(t).or_insert(0) += 1;
            }
        }
    }
    seen
}

pub fn synergy_weight(def: &CardDef, tags: &HashMap<&'static str, usize>) -> f64 {
    let shared = def.tags.iter().filter(|t| tags.contains_key(*t)).count();
    let base = 1.0 + ((shared as f64) * 0.6).min(1.5);
    base * if is_build_around(def) { 1.6 } else { 1.0 }
}

pub fn draw_from_catalogue(
    run: &RunState,
    pool: &[&'static CardDef],
    rarity_weight: (f64, f64, f64),
    rng: &mut dyn Rng,
) -> &'static CardDef {
    let starter = starter_deck(&run.starter_id).unwrap_or(&STARTER_DECKS[0]);
    let mut colors: HashSet<Color> = starter.colors.iter().copied().collect();
    colors.insert(Color::Iron);
    let tags = deck_tags(run);
    let mut count_c = 0usize;
    let mut count_u = 0usize;
    let mut count_r = 0usize;
    for d in pool {
        match d.rarity {
            Rarity::Common => count_c += 1,
            Rarity::Uncommon => count_u += 1,
            Rarity::Rare => count_r += 1,
        }
    }
    let weights: Vec<f64> = pool
        .iter()
        .map(|d| {
            let (rw, cnt) = match d.rarity {
                Rarity::Common => (rarity_weight.0, count_c),
                Rarity::Uncommon => (rarity_weight.1, count_u),
                Rarity::Rare => (rarity_weight.2, count_r),
            };
            if cnt == 0 || rw <= 0.0 {
                return 0.0;
            }
            (rw / (cnt as f64))
                * if colors.contains(&d.color) { 2.0 } else { 1.0 }
                * synergy_weight(d, &tags)
        })
        .collect();
    let total: f64 = weights.iter().sum();
    let mut at = rng.next_f64() * total;
    for (i, &w) in weights.iter().enumerate() {
        at -= w;
        if at <= 0.0 && w > 0.0 {
            return pool[i];
        }
    }
    pool[pool.len() - 1]
}

pub fn needs_pantry(run: &RunState) -> bool {
    let have = run.deck.iter().filter(|c| is_pantry(c)).count();
    let want = ((run.deck.len() as f64) * 0.34).round() as usize;
    have < want
}

pub fn pantry_for(run: &RunState, rng: &mut dyn Rng) -> &'static str {
    let starter = starter_deck(&run.starter_id).unwrap_or(&STARTER_DECKS[0]);
    let kinds: Vec<&'static str> = starter
        .colors
        .iter()
        .filter_map(|c| c.pantry_card_id())
        .collect();
    if !kinds.is_empty() {
        *rng.pick(&kinds).unwrap()
    } else {
        let all: Vec<&'static str> = MANA_COLORS
            .iter()
            .filter_map(|c| c.pantry_card_id())
            .collect();
        *rng.pick(&all).unwrap()
    }
}

pub fn card_choices(
    run: &RunState,
    kind: CombatKind,
    rng: &mut dyn Rng,
    count: usize,
) -> Vec<RewardCardChoice> {
    let (common, uncommon, rare) = match kind {
        CombatKind::Ambush | CombatKind::Elite => (35.0, 45.0, 20.0),
        CombatKind::Boss => (0.0, 40.0, 60.0),
        _ => (60.0, 30.0, 10.0),
    };
    let enhance_odds = match kind {
        CombatKind::Ambush | CombatKind::Elite => 0.35,
        CombatKind::Boss => 0.5,
        _ => 0.15,
    };
    let lift = (run.act_index as f64) * 3.0;
    let weight = ((common - lift).max(0.0), uncommon, rare + lift);

    let cards = catalogue(run);
    let mut out: Vec<RewardCardChoice> = Vec::with_capacity(count);
    while out.len() < count {
        let pool: Vec<&'static CardDef> = cards
            .iter()
            .copied()
            .filter(|d| {
                let rw = match d.rarity {
                    Rarity::Common => weight.0,
                    Rarity::Uncommon => weight.1,
                    Rarity::Rare => weight.2,
                };
                rw > 0.0 && !out.iter().any(|c| c.card_id == d.id)
            })
            .collect();
        if pool.is_empty() {
            break;
        }
        let def = draw_from_catalogue(run, &pool, weight, rng);
        let enhancements = if rng.chance(enhance_odds) {
            vec![*rng.pick(&ALL_ENHANCEMENTS).unwrap()]
        } else {
            Vec::new()
        };
        out.push(RewardCardChoice {
            uid: make_uid("rw"),
            card_id: def.id.to_string(),
            enhancements,
        });
    }

    let mut kept: Option<usize> = None;
    let owned = out
        .iter()
        .any(|c| card_def(&c.card_id).is_some_and(is_build_around));
    let want_walker = kind == CombatKind::Boss
        && !out
            .iter()
            .any(|c| card_def(&c.card_id).is_some_and(|d| d.walker));
    let ba_chance = if kind == CombatKind::Fight { 0.55 } else { 1.0 };
    if want_walker || (!owned && rng.chance(ba_chance)) {
        let pool: Vec<&'static CardDef> = cards
            .iter()
            .copied()
            .filter(|d| {
                (if want_walker {
                    d.walker
                } else {
                    is_build_around(d)
                }) && !out.iter().any(|c| c.card_id == d.id)
            })
            .collect();
        if !pool.is_empty() && !out.is_empty() {
            let def = draw_from_catalogue(run, &pool, (1.0, 1.0, 1.0), rng);
            let at = rng.gen_index(out.len());
            kept = Some(at);
            out[at] = RewardCardChoice {
                uid: make_uid("rw"),
                card_id: def.id.to_string(),
                enhancements: Vec::new(),
            };
        }
    }

    if needs_pantry(run) && rng.chance(0.7) && !out.is_empty() {
        let mut at = rng.gen_index(out.len());
        if kept == Some(at) {
            at = (at + 1) % out.len();
        }
        out[at] = RewardCardChoice {
            uid: make_uid("rw"),
            card_id: pantry_for(run, rng).to_string(),
            enhancements: Vec::new(),
        };
    }

    out
}

pub fn take_reward_card(
    run: &mut RunState,
    choice_uid: &str,
    rng: &mut dyn Rng,
) -> RewardCardResult {
    if run.phase != RunPhase::Reward {
        return RewardCardResult {
            ok: false,
            left: false,
        };
    }
    let Some((card_id, enhancements, kind)) = run.reward.as_mut().and_then(|r| {
        if r.card_taken.is_some() {
            return None;
        }
        let found = r.cards.iter().find(|c| c.uid == choice_uid)?;
        let out = (found.card_id.clone(), found.enhancements.clone(), r.kind);
        r.card_taken = Some(found.uid.clone());
        Some(out)
    }) else {
        return RewardCardResult {
            ok: false,
            left: false,
        };
    };

    run.deck.push(instantiate_card(&card_id, &enhancements));
    let left = kind != CombatKind::Boss && leave_stop(run, rng);
    RewardCardResult { ok: true, left }
}

pub fn take_reward_relic(run: &mut RunState, relic_id: &str) -> SimpleResult {
    if run.phase != RunPhase::Reward {
        return SimpleResult::err("Not in reward");
    }
    let valid = run.reward.as_ref().is_some_and(|r| {
        r.relic_taken.is_none()
            && r.relic_choices
                .as_ref()
                .is_some_and(|choices| choices.iter().any(|c| c == relic_id))
    });
    if !valid {
        return SimpleResult::err("Unavailable");
    }
    if run.relics.len() >= MAX_RELICS {
        return SimpleResult::err("Joker tray full: sell one first");
    }
    run.relics.push(relic_id.to_string());
    if let Some(r) = run.reward.as_mut() {
        r.relic_taken = Some(relic_id.to_string());
    }
    SimpleResult::ok()
}

// --- Break Room (Rest) -------------------------------------------------------

pub fn rest_nap(run: &mut RunState) -> bool {
    if run.phase != RunPhase::Rest || run.rest.as_ref().is_none_or(|r| r.done) {
        return false;
    }
    let amt = ((run.player_max_hp as f64) * REST_HEAL).ceil() as i32;
    let gained = heal_player(run, amt);
    if let Some(r) = run.rest.as_mut() {
        r.done = true;
        r.result = Some(format!("You nap on a warm flour sack: +{gained} ❤️"));
    }
    run.pick = None;
    true
}

pub fn rest_season(run: &mut RunState) -> bool {
    if run.phase != RunPhase::Rest {
        return false;
    }
    let Some(seasoning) = run
        .rest
        .as_ref()
        .filter(|r| !r.done)
        .map(|r| r.seasoning)
    else {
        return false;
    };
    run.pick = Some(DeckPickState {
        kind: DeckPickKind::Enhance,
        enhancement_id: Some(seasoning),
        source: DeckPickSource::Rest,
    });
    true
}

pub fn rest_toss(run: &mut RunState) -> bool {
    if run.phase != RunPhase::Rest
        || run.rest.as_ref().is_none_or(|r| r.done)
        || run.deck.len() <= MIN_DECK
    {
        return false;
    }
    run.pick = Some(DeckPickState {
        kind: DeckPickKind::Trim,
        enhancement_id: None,
        source: DeckPickSource::Rest,
    });
    true
}

// --- Mystery Orders (Events) -------------------------------------------------

fn named_card(inst: &CardInst) -> String {
    let mut parts = vec![card_def(&inst.id).map(|d| d.name).unwrap_or(&inst.id).to_string()];
    for e in &inst.enhancements {
        parts.push(e.info().name.to_string());
    }
    parts.join(" · ")
}

pub fn apply_event_effects(
    run: &mut RunState,
    effects: &[EventEffectDef],
    rng: &mut dyn Rng,
) -> Vec<String> {
    let mut gains = Vec::new();
    for &e in effects {
        match e {
            EventEffectDef::Coins(val) => {
                let before = run.coins;
                run.coins = (run.coins + val).max(0);
                if run.coins != before {
                    let diff = run.coins - before;
                    gains.push(format!("{}{diff} 🪙", if diff > 0 { "+" } else { "" }));
                }
            }
            EventEffectDef::Heal(val) => {
                let gained = heal_player(run, val);
                gains.push(format!("+{gained} ❤️"));
            }
            EventEffectDef::Hurt(val) => {
                let before = run.player_hp;
                run.player_hp = (run.player_hp - val).max(1);
                gains.push(format!("-{} ❤️", before - run.player_hp));
            }
            EventEffectDef::MaxHp(val) => {
                run.player_max_hp += val;
                run.player_hp += val;
                gains.push(format!("+{val} max ❤️"));
            }
            EventEffectDef::Curse(cid) => {
                run.deck.push(instantiate_card(cid, &[]));
                let cname = card_def(cid).map(|d| d.name).unwrap_or(cid);
                gains.push(format!("Curse: {cname}"));
            }
            EventEffectDef::Cleanse => {
                let before = run.deck.len();
                run.deck.retain(|c| !is_curse(c));
                let lifted = before - run.deck.len();
                if lifted > 0 {
                    gains.push(format!(
                        "{lifted} Curse{} lifted",
                        if lifted == 1 { "" } else { "s" }
                    ));
                } else {
                    gains.push("No Curses to lift".to_string());
                }
            }
            EventEffectDef::Relic => {
                if let Some(id) = grant_relic(run, rng) {
                    let rname = relic_def(&id).map(|r| r.name).unwrap_or(&id);
                    gains.push(format!("Chef Joker: {rname}"));
                } else {
                    run.coins += 15;
                    gains.push("+15 🪙 (Joker tray full)".to_string());
                }
            }
            EventEffectDef::Card {
                rarity,
                kind,
                enhanced,
            } => {
                let pool: Vec<&'static CardDef> = catalogue(run)
                    .into_iter()
                    .filter(|d| {
                        rarity.is_none_or(|r| d.rarity == r) && kind.is_none_or(|k| d.kind == k)
                    })
                    .collect();
                if !pool.is_empty() {
                    let def = draw_from_catalogue(run, &pool, (50.0, 35.0, 15.0), rng);
                    let enhs = if enhanced {
                        vec![*rng.pick(&ALL_ENHANCEMENTS).unwrap()]
                    } else {
                        Vec::new()
                    };
                    let inst = instantiate_card(def.id, &enhs);
                    let label = named_card(&inst);
                    run.deck.push(inst);
                    gains.push(format!("New card: {label}"));
                }
            }
            EventEffectDef::Season { count } => {
                let mut elig: Vec<usize> = run
                    .deck
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| !is_curse(c) && !is_pantry(c) && c.enhancements.is_empty())
                    .map(|(i, _)| i)
                    .collect();
                rng.shuffle(&mut elig);
                elig.truncate(count);
                for idx in elig {
                    let enh = *rng.pick(&ALL_ENHANCEMENTS).unwrap();
                    run.deck[idx].enhancements.push(enh);
                    gains.push(named_card(&run.deck[idx]));
                }
            }
            EventEffectDef::Pick { .. } | EventEffectDef::Fight { .. } => {}
        }
    }
    gains
}

pub fn choose_event(
    run: &mut RunState,
    choice_id: &str,
    rng: &mut dyn Rng,
) -> EventChoiceResult {
    if run.phase != RunPhase::Event {
        return EventChoiceResult {
            ok: false,
            reason: None,
            fight: false,
            won: None,
        };
    }
    let Some(ev_id) = run
        .event
        .as_ref()
        .filter(|s| s.result.is_none())
        .map(|s| s.id.clone())
    else {
        return EventChoiceResult {
            ok: false,
            reason: None,
            fight: false,
            won: None,
        };
    };
    let Some(found) = event_def(&ev_id).and_then(|e| e.choices.iter().find(|c| c.id == choice_id))
    else {
        return EventChoiceResult {
            ok: false,
            reason: None,
            fight: false,
            won: None,
        };
    };
    if found.cost > 0 && run.coins < found.cost {
        return EventChoiceResult {
            ok: false,
            reason: Some("Need more Dough Coins 🪙".to_string()),
            fight: false,
            won: None,
        };
    }

    let mut text = found.text;
    let mut effects: Vec<EventEffectDef> = found.effects.to_vec();
    let mut won: Option<bool> = None;
    if let Some(gamble) = found.gamble {
        let did_win = rng.chance(gamble.chance);
        won = Some(did_win);
        let outcome = if did_win { gamble.win } else { gamble.lose };
        text = outcome.text;
        effects.extend_from_slice(outcome.effects);
    }

    let fight_kind = effects.iter().find_map(|e| match e {
        EventEffectDef::Fight { kind } => Some(*kind),
        _ => None,
    });
    let pick_eff = effects.iter().find_map(|e| match e {
        EventEffectDef::Pick {
            action,
            enhancement,
        } => Some((*action, *enhancement)),
        _ => None,
    });

    let non_special: Vec<EventEffectDef> = effects
        .into_iter()
        .filter(|e| {
            !matches!(
                e,
                EventEffectDef::Fight { .. } | EventEffectDef::Pick { .. }
            )
        })
        .collect();
    let mut gains = apply_event_effects(run, &non_special, rng);

    if let Some(kind) = fight_kind {
        run.event = None;
        let act_idx = run.act_index.min(ACTS.len() - 1);
        let pool = if kind == CombatKind::Elite {
            BOSS_TIERS[act_idx]
        } else {
            ACTS[act_idx].foes
        };
        let foe = pick_unseen_id(run, pool, |f: &FoeDef| f.id, rng);
        start_combat(run, foe, kind, rng);
        return EventChoiceResult {
            ok: true,
            reason: None,
            fight: true,
            won,
        };
    }

    if let Some((action, enhancement_id)) = pick_eff {
        if action == DeckPickKind::Trim && run.deck.len() <= MIN_DECK {
            gains.push("Deck too thin to cut".to_string());
        } else {
            run.pick = Some(DeckPickState {
                kind: action,
                enhancement_id,
                source: DeckPickSource::Event,
            });
        }
    }

    if let Some(state) = run.event.as_mut() {
        state.result = Some(EventOutcomeState {
            text: text.to_string(),
            gains,
            won,
        });
    }

    EventChoiceResult {
        ok: true,
        reason: None,
        fight: false,
        won,
    }
}

// --- Tavern (Shop) & Deck Sculpting ------------------------------------------

pub fn shop_discount(run: &RunState) -> i32 {
    if has_relic(run, "golden_peel") {
        2
    } else {
        0
    }
}

pub fn generate_shop(run: &RunState, rng: &mut dyn Rng) -> ShopState {
    let disc = shop_discount(run);
    let mut unowned_relics: Vec<_> = RELIC_DEFS
        .iter()
        .filter(|r| !has_relic(run, r.id))
        .collect();
    rng.shuffle(&mut unowned_relics);
    unowned_relics.truncate(2);

    let stock = catalogue(run);
    let ba_pool: Vec<&'static CardDef> = stock
        .iter()
        .copied()
        .filter(|d| is_build_around(d))
        .collect();
    let first = draw_from_catalogue(run, &ba_pool, (1.0, 1.0, 1.0), rng);
    let mut rest: Vec<&'static CardDef> = stock
        .iter()
        .copied()
        .filter(|d| d.id != first.id)
        .collect();
    rng.shuffle(&mut rest);
    rest.truncate(2);

    let mut chosen_defs = vec![first];
    chosen_defs.extend(rest);

    let mut cards_pool: Vec<ShopCardSlot> = chosen_defs
        .into_iter()
        .map(|def| {
            let mut enhs = Vec::new();
            if rng.chance(0.35) {
                enhs.push(*rng.pick(&ALL_ENHANCEMENTS).unwrap());
            }
            let base_cost = match def.rarity {
                Rarity::Rare => 9,
                Rarity::Uncommon => 6,
                Rarity::Common => 4,
            } + if def.walker { 4 } else { 0 };
            let enh_extra = if enhs.is_empty() { 0 } else { 3 };
            ShopCardSlot {
                uid: make_uid("sc"),
                card_id: def.id.to_string(),
                enhancements: enhs,
                cost: (base_cost + enh_extra - disc).max(2),
                sold: false,
            }
        })
        .collect();

    if needs_pantry(run) && !cards_pool.is_empty() {
        let last = cards_pool.len() - 1;
        cards_pool[last] = ShopCardSlot {
            uid: make_uid("sc"),
            card_id: pantry_for(run, rng).to_string(),
            enhancements: Vec::new(),
            cost: (3 - disc).max(2),
            sold: false,
        };
    }

    ShopState {
        reroll_cost: 4,
        relics: unowned_relics
            .into_iter()
            .map(|r| ShopRelicSlot {
                id: r.id.to_string(),
                cost: (r.cost - disc).max(3),
                sold: false,
            })
            .collect(),
        cards: cards_pool,
        packs: vec![
            ShopPackSlot {
                id: "topping_pack".to_string(),
                name: "Topping Pack".to_string(),
                sub: "Pick 1 of 3 Cards".to_string(),
                icon: "🍕".to_string(),
                cost: (6 - disc).max(3),
                bought: false,
            },
            ShopPackSlot {
                id: "recipe_pack".to_string(),
                name: "Foil & Seal Pack".to_string(),
                sub: "Enhance a Card".to_string(),
                icon: "✨".to_string(),
                cost: (7 - disc).max(3),
                bought: false,
            },
        ],
        trim_cost: (5 - disc).max(2),
        trim_used: false,
        clone_cost: (7 - disc).max(3),
        clone_used: false,
        heal_cost: (5 - disc).max(2),
        heal_used: false,
        open_pack: None,
    }
}

pub fn reroll_shop(run: &mut RunState, rng: &mut dyn Rng) -> bool {
    if run.phase != RunPhase::Shop || run.shop.is_none() {
        return false;
    }
    if run.free_rerolls > 0 {
        run.free_rerolls -= 1;
    } else {
        let cost = run.shop.as_ref().unwrap().reroll_cost;
        if run.coins < cost {
            return false;
        }
        run.coins -= cost;
        run.shop.as_mut().unwrap().reroll_cost += 2;
    }
    let fresh = generate_shop(run, rng);
    if let Some(s) = run.shop.as_mut() {
        s.relics = fresh.relics;
        s.cards = fresh.cards;
    }
    true
}

pub fn buy_shop_relic(run: &mut RunState, relic_id: &str) -> SimpleResult {
    if run.phase != RunPhase::Shop {
        return SimpleResult::err("Not in shop");
    }
    let Some(cost) = run.shop.as_ref().and_then(|s| {
        s.relics
            .iter()
            .find(|r| r.id == relic_id && !r.sold)
            .map(|r| r.cost)
    }) else {
        return SimpleResult::err("Unavailable");
    };
    if run.relics.len() >= MAX_RELICS {
        return SimpleResult::err(format!("Joker tray full ({MAX_RELICS}/{MAX_RELICS})"));
    }
    if run.coins < cost {
        return SimpleResult::err("Need more Dough Coins 🪙");
    }
    run.coins -= cost;
    if let Some(slot) = run
        .shop
        .as_mut()
        .and_then(|s| s.relics.iter_mut().find(|r| r.id == relic_id && !r.sold))
    {
        slot.sold = true;
    }
    run.relics.push(relic_id.to_string());
    SimpleResult::ok()
}

pub fn sell_relic(run: &mut RunState, relic_id: &str) -> bool {
    let Some(idx) = run.relics.iter().position(|r| r == relic_id) else {
        return false;
    };
    let cost = relic_def(relic_id).map(|r| r.cost).unwrap_or(10);
    run.relics.remove(idx);
    run.coins += (cost / 2).max(2);
    true
}

pub fn buy_shop_card(run: &mut RunState, shop_card_uid: &str) -> SimpleResult {
    if run.phase != RunPhase::Shop {
        return SimpleResult::err("Not in shop");
    }
    let Some((card_id, enhancements, cost)) = run.shop.as_ref().and_then(|s| {
        s.cards
            .iter()
            .find(|c| c.uid == shop_card_uid && !c.sold)
            .map(|c| (c.card_id.clone(), c.enhancements.clone(), c.cost))
    }) else {
        return SimpleResult::err("Unavailable");
    };
    if run.coins < cost {
        return SimpleResult::err("Need more Dough Coins 🪙");
    }
    run.coins -= cost;
    if let Some(slot) = run
        .shop
        .as_mut()
        .and_then(|s| s.cards.iter_mut().find(|c| c.uid == shop_card_uid))
    {
        slot.sold = true;
    }
    run.deck.push(instantiate_card(&card_id, &enhancements));
    SimpleResult::ok()
}

pub fn open_shop_pack(run: &mut RunState, pack_id: &str, rng: &mut dyn Rng) -> SimpleResult {
    if run.phase != RunPhase::Shop {
        return SimpleResult::err("Not in shop");
    }
    let Some(cost) = run.shop.as_ref().and_then(|s| {
        s.packs
            .iter()
            .find(|p| p.id == pack_id && !p.bought)
            .map(|p| p.cost)
    }) else {
        return SimpleResult::err("Unavailable");
    };
    if run.coins < cost {
        return SimpleResult::err("Need more Dough Coins 🪙");
    }
    run.coins -= cost;
    if let Some(pack) = run
        .shop
        .as_mut()
        .and_then(|s| s.packs.iter_mut().find(|p| p.id == pack_id))
    {
        pack.bought = true;
    }

    let open = if pack_id == "topping_pack" {
        let mut pool = catalogue(run);
        rng.shuffle(&mut pool);
        pool.truncate(3);
        let choices = pool
            .into_iter()
            .enumerate()
            .map(|(i, def)| RewardCardChoice {
                uid: make_uid("pk"),
                card_id: def.id.to_string(),
                enhancements: if i == 0 {
                    vec![*rng.pick(&ALL_ENHANCEMENTS).unwrap()]
                } else {
                    Vec::new()
                },
            })
            .collect();
        OpenPackState::Topping { choices }
    } else {
        let mut picks = ALL_ENHANCEMENTS.to_vec();
        rng.shuffle(&mut picks);
        picks.truncate(3);
        OpenPackState::Recipe { choices: picks }
    };
    if let Some(s) = run.shop.as_mut() {
        s.open_pack = Some(open);
    }
    SimpleResult::ok()
}

pub fn pick_topping_choice(run: &mut RunState, choice_uid: &str) -> bool {
    let found = run.shop.as_ref().and_then(|s| match s.open_pack.as_ref()? {
        OpenPackState::Topping { choices } => choices.iter().find(|c| c.uid == choice_uid).cloned(),
        _ => None,
    });
    let Some(choice) = found else {
        return false;
    };
    run.deck
        .push(instantiate_card(&choice.card_id, &choice.enhancements));
    if let Some(s) = run.shop.as_mut() {
        s.open_pack = None;
    }
    true
}

pub fn pick_recipe_enhancement(run: &mut RunState, enhancement_id: EnhancementId) -> bool {
    let is_recipe = run.shop.as_ref().is_some_and(|s| {
        matches!(s.open_pack, Some(OpenPackState::Recipe { .. }))
    });
    if !is_recipe {
        return false;
    }
    if let Some(s) = run.shop.as_mut() {
        s.open_pack = None;
    }
    run.pick = Some(DeckPickState {
        kind: DeckPickKind::Enhance,
        enhancement_id: Some(enhancement_id),
        source: DeckPickSource::Shop,
    });
    true
}

pub fn start_shop_work(run: &mut RunState, kind: DeckPickKind) -> bool {
    if run.phase != RunPhase::Shop {
        return false;
    }
    let Some(s) = run.shop.as_ref() else {
        return false;
    };
    let already_used = match kind {
        DeckPickKind::Trim => s.trim_used,
        DeckPickKind::Clone => s.clone_used,
        DeckPickKind::Enhance => return false,
    };
    if already_used {
        return false;
    }
    run.pick = Some(DeckPickState {
        kind,
        enhancement_id: None,
        source: DeckPickSource::Shop,
    });
    true
}

pub fn apply_deck_action(run: &mut RunState, card_uid: &str) -> DeckActionResult {
    let Some(act) = run.pick.clone() else {
        return DeckActionResult {
            ok: false,
            reason: None,
            message: None,
        };
    };
    let Some(idx) = run.deck.iter().position(|c| c.uid == card_uid) else {
        return DeckActionResult {
            ok: false,
            reason: None,
            message: None,
        };
    };
    let card = &run.deck[idx];
    let name = card_def(&card.id).map(|d| d.name).unwrap_or(&card.id).to_string();
    let price = if act.source == DeckPickSource::Shop {
        if let Some(s) = run.shop.as_ref() {
            match act.kind {
                DeckPickKind::Trim => s.trim_cost,
                DeckPickKind::Clone => s.clone_cost,
                DeckPickKind::Enhance => 0,
            }
        } else {
            0
        }
    } else {
        0
    };

    if act.kind != DeckPickKind::Trim && is_curse(card) {
        return DeckActionResult {
            ok: false,
            reason: Some("Curses cannot be seasoned or copied".to_string()),
            message: None,
        };
    }
    if act.kind == DeckPickKind::Enhance && is_pantry(card) {
        return DeckActionResult {
            ok: false,
            reason: Some("Pantry cards cannot be seasoned".to_string()),
            message: None,
        };
    }
    if act.kind == DeckPickKind::Enhance {
        if let Some(enh_id) = act.enhancement_id {
            if card.enhancements.contains(&enh_id) {
                return DeckActionResult {
                    ok: false,
                    reason: Some("That card already has it".to_string()),
                    message: None,
                };
            }
        }
    }
    if act.kind == DeckPickKind::Trim && run.deck.len() <= MIN_DECK {
        return DeckActionResult {
            ok: false,
            reason: Some(format!("Keep at least {MIN_DECK} cards")),
            message: None,
        };
    }
    if price > run.coins {
        return DeckActionResult {
            ok: false,
            reason: Some("Need more Dough Coins 🪙".to_string()),
            message: None,
        };
    }

    run.coins -= price;
    let done = match act.kind {
        DeckPickKind::Enhance => {
            let Some(enh_id) = act.enhancement_id else {
                return DeckActionResult {
                    ok: false,
                    reason: None,
                    message: None,
                };
            };
            run.deck[idx].enhancements.push(enh_id);
            format!("{name}: {}", enh_id.info().name)
        }
        DeckPickKind::Trim => {
            run.deck.remove(idx);
            format!("Threw out {name}")
        }
        DeckPickKind::Clone => {
            let copy = instantiate_card(&run.deck[idx].id, &run.deck[idx].enhancements);
            run.deck.push(copy);
            format!("Copied {name}")
        }
    };

    if act.source == DeckPickSource::Shop {
        if let Some(s) = run.shop.as_mut() {
            match act.kind {
                DeckPickKind::Trim => s.trim_used = true,
                DeckPickKind::Clone => s.clone_used = true,
                DeckPickKind::Enhance => {}
            }
        }
    }
    if act.source == DeckPickSource::Rest {
        if let Some(r) = run.rest.as_mut() {
            r.done = true;
            r.result = Some(done.clone());
        }
    }
    if act.source == DeckPickSource::Event {
        if let Some(res) = run.event.as_mut().and_then(|e| e.result.as_mut()) {
            res.gains.push(done.clone());
        }
    }
    run.pick = None;
    DeckActionResult {
        ok: true,
        reason: None,
        message: Some(done),
    }
}

pub fn buy_slice_heal(run: &mut RunState) -> bool {
    let Some(cost) = run
        .shop
        .as_ref()
        .filter(|s| !s.heal_used)
        .map(|s| s.heal_cost)
    else {
        return false;
    };
    if run.coins < cost {
        return false;
    }
    run.coins -= cost;
    if let Some(s) = run.shop.as_mut() {
        s.heal_used = true;
    }
    heal_player(run, 10);
    true
}
