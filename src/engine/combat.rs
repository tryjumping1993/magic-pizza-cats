use crate::engine::acts::{ACTS, current_foe_def, dark_walkers_for_act, find_foe_def};
use crate::engine::adventure::{card_choices, catalogue, grant_relic, node_by_id};
use crate::engine::cards::{
    RELIC_DEFS, StaticKey, ability_of_enchant, ability_of_unit, card_def, card_stats,
    effective_creature_damage, effective_creature_damage_with_board, has_relic, instantiate_card,
    is_curse, is_pantry, static_sum, walker_def_from_unit,
};
use crate::engine::rng::{Rng, RngExt, SystemRng, make_uid};
use crate::engine::types::{
    AbilityDef, AttackPairing, BOSS_MAXHP_GAIN, BossSpellDef, BossSpellType, BossStep, BossStop,
    BuffDuration, CardDef, CardInst, CardKind, Color, CombatForecast, CombatKind, CombatState,
    ComputedCardStats, CurseEndTurn, DarkFx, DarkPlan, DarkWalkerSpec, DeferredSpell, ELITE_HEAL,
    EffectDef, EnchantUnit, EnhancementId, EotBuff, EtbDef, FIGHT_HEAL, FLOORS, FoeDef, FxKind,
    FxTarget, GritDef, IncomingAttack, Keyword, MANA_COLORS, MAX_BOARD, MAX_ENCHANTS, MAX_HAND,
    MAX_HEAT, MAX_WALKERS, ManaPool, MinionSpec, OnAttackDef, OnKillDef, PlayCardResult,
    RewardState, RunPhase, RunState, SacrificeKind, SimpleResult, StackItem, StopMode, SubPhase,
    TUNING, TargetKind, TargetRef, TokenSpec, TriggerEvent, TriggerTarget, Unit, WalkerUnit,
    CommitResult, ActClear,
};
use std::collections::{BTreeMap, HashMap, HashSet};

const NO_GRIT: GritDef = GritDef {
    hp: 1.0,
    elite: 1.0,
    boss: 1.0,
    atk: 0,
    health: 0,
    spell: 0,
    waiting: 0,
};

pub fn grit_for(run: &RunState, kind: CombatKind) -> GritDef {
    if matches!(kind, CombatKind::Elite | CombatKind::Duel) {
        NO_GRIT
    } else {
        ACTS[run.act_index.min(ACTS.len() - 1)].grit
    }
}

pub fn set_stop_mode(run: &mut RunState, mode: StopMode) -> StopMode {
    run.stop_mode = mode;
    mode
}

pub fn get_stop_mode(run: &RunState) -> StopMode {
    run.stop_mode
}

// --- Mana & Heat Helpers -----------------------------------------------------

pub fn mana_pips(def: &CardDef, cost: i32) -> i32 {
    if def.color.is_mana_color() && cost > 0 {
        1
    } else {
        0
    }
}

pub fn mana_total(mana: &ManaPool) -> i32 {
    mana.total()
}

pub fn refill_mana(c: &mut CombatState) {
    c.mana = ManaPool::wild_only(1);
    for id in &c.pantry_row {
        if let Some(def) = card_def(id) {
            if def.color.is_mana_color() {
                c.mana.add(def.color.as_str(), 1);
            }
        }
    }
    let excess = (c.mana.total() - c.heat).max(0);
    drain_mana(&mut c.mana, excess);
}

pub fn drain_mana(mana: &mut ManaPool, mut amount: i32) {
    if amount <= 0 {
        return;
    }
    let mut order: Vec<Color> = MANA_COLORS.to_vec();
    order.sort_by(|a, b| mana.get(b.as_str()).cmp(&mana.get(a.as_str())));
    for color in order {
        let key = color.as_str();
        let avail = mana.get(key);
        let spent = amount.min(avail);
        if spent > 0 {
            mana.set(key, avail - spent);
            amount -= spent;
            if amount == 0 {
                return;
            }
        }
    }
    let avail = mana.get("wild");
    let spent = amount.min(avail);
    if spent > 0 {
        mana.set("wild", avail - spent);
    }
}

pub fn mana_problem(c: &CombatState, stats: &ComputedCardStats) -> Option<String> {
    let cost = stats.cost?;
    if cost > c.heat {
        return Some("Not enough Heat".to_string());
    }
    let color = stats.def.color;
    if mana_pips(stats.def, cost) > 0
        && c.mana.get(color.as_str()) <= 0
        && c.mana.get("wild") <= 0
    {
        return Some(format!("Need {} mana", color.info().name));
    }
    None
}

pub fn spend_heat(c: &mut CombatState, cost: i32, def: Option<&CardDef>) {
    if cost > 0 {
        let mut generic = cost;
        if let Some(d) = def {
            if mana_pips(d, cost) > 0 {
                let col_key = d.color.as_str();
                let source = if c.mana.get(col_key) > 0 {
                    col_key
                } else {
                    "wild"
                };
                let cur = c.mana.get(source);
                c.mana.set(source, cur - 1);
                generic -= 1;
            }
        }
        let neutral = (c.heat - (cost - generic) - c.mana.total()).max(0);
        drain_mana(&mut c.mana, (generic - neutral).max(0));
    }
    c.heat -= cost;
}

pub fn gain_heat(c: &mut CombatState, max_delta: i32, now_delta: i32, color: Option<Color>) {
    c.max_heat = (c.max_heat + max_delta).min(MAX_HEAT);
    let gained = (MAX_HEAT - c.heat).min(now_delta);
    c.heat += gained;
    if let Some(col) = color {
        if col.is_mana_color() {
            c.mana.add(col.as_str(), gained);
        }
    }
}

pub fn heat_boosts_allowed(run: &RunState) -> i32 {
    1 + static_sum(run, StaticKey::ExtraPantry)
}

pub fn raises_max_heat(def: &CardDef) -> bool {
    def.kind == CardKind::Mana
        || def
            .effects
            .iter()
            .any(|e| matches!(e, EffectDef::Ramp { .. }))
        || matches!(def.etb, Some(EtbDef::Ramp(_)))
}

pub fn heat_boost_problem(run: &RunState) -> Option<String> {
    let room = heat_boosts_allowed(run);
    let count = run.combat.as_ref().map(|c| c.pantry_count).unwrap_or(0);
    if count < room {
        None
    } else if room > 1 {
        Some("No more Heat boosts this turn".to_string())
    } else {
        Some("Max Heat is already raised this turn".to_string())
    }
}

pub fn note_heat_boost(c: &mut CombatState) {
    c.pantry_count += 1;
    c.pantry_dropped = true;
}

// --- Spawning & Setup --------------------------------------------------------

pub fn push_log(combat: &mut CombatState, msg: impl Into<String>) {
    combat.log.push(msg.into());
    if combat.log.len() > 18 {
        let excess = combat.log.len() - 18;
        combat.log.drain(0..excess);
    }
}

pub fn spawn_unit_from_card(card_inst: &CardInst, run: &RunState) -> Unit {
    let st = card_stats(card_inst, Some(run));
    Unit {
        uid: make_uid("u"),
        card_uid: Some(card_inst.uid.clone()),
        card_id: Some(card_inst.id.clone()),
        sprite: None,
        name: st.def.name.to_string(),
        icon: st.def.icon.to_string(),
        color: st.def.color,
        atk: st.atk,
        hp: st.hp,
        max_hp: st.hp,
        sick: !st.kw.contains(&Keyword::Haste),
        kw: st.kw,
        enhancements: card_inst.enhancements.clone(),
        holo_mult: st.holo_mult,
        trigger_count: st.trigger_count,
        tapped: false,
        frozen: 0,
        on_attack: st.def.on_attack,
        on_kill: st.def.on_kill,
        eot: None,
        used_turn: 0,
        walker_uid: None,
        temp: false,
        dark: None,
        dark_spec: None,
    }
}

pub fn spawn_token_spec(spec: &TokenSpec, run: Option<&RunState>, is_player: bool) -> Unit {
    let bonus = if is_player && run.is_some_and(|r| has_relic(r, "catnip_crown")) {
        1
    } else {
        0
    };
    let hp = spec.hp + bonus;
    Unit {
        uid: make_uid("t"),
        card_uid: None,
        card_id: spec.card_id.map(str::to_string),
        sprite: spec.sprite.map(str::to_string),
        name: spec.name.to_string(),
        icon: spec.icon.to_string(),
        color: spec.color,
        atk: spec.atk + bonus,
        hp,
        max_hp: hp,
        kw: spec.kw.to_vec(),
        enhancements: Vec::new(),
        holo_mult: 1.0,
        trigger_count: 1,
        sick: !spec.kw.contains(&Keyword::Haste),
        tapped: false,
        frozen: 0,
        on_attack: None,
        on_kill: None,
        eot: None,
        used_turn: 0,
        walker_uid: None,
        temp: false,
        dark: None,
        dark_spec: None,
    }
}

pub fn spawn_minion_token(
    name: &str,
    sprite: Option<&str>,
    icon: &str,
    color: Color,
    atk: i32,
    hp: i32,
    kw: &[Keyword],
    card_id: Option<&str>,
    run: Option<&RunState>,
    is_player: bool,
) -> Unit {
    let bonus = if is_player && run.is_some_and(|r| has_relic(r, "catnip_crown")) {
        1
    } else {
        0
    };
    let final_hp = hp + bonus;
    Unit {
        uid: make_uid("t"),
        card_uid: None,
        card_id: card_id.map(str::to_string),
        sprite: sprite.map(str::to_string),
        name: name.to_string(),
        icon: icon.to_string(),
        color,
        atk: atk + bonus,
        hp: final_hp,
        max_hp: final_hp,
        kw: kw.to_vec(),
        enhancements: Vec::new(),
        holo_mult: 1.0,
        trigger_count: 1,
        sick: !kw.contains(&Keyword::Haste),
        tapped: false,
        frozen: 0,
        on_attack: None,
        on_kill: None,
        eot: None,
        used_turn: 0,
        walker_uid: None,
        temp: false,
        dark: None,
        dark_spec: None,
    }
}

pub fn spawn_boss_minion(
    run: &RunState,
    foe: &FoeDef,
    spec: &MinionSpec,
    kind: CombatKind,
) -> Unit {
    let mut minion = spawn_minion_token(
        spec.name,
        Some(spec.sprite),
        spec.icon,
        Color::Iron,
        spec.atk,
        spec.hp,
        spec.kw,
        None,
        None,
        false,
    );
    let grit = grit_for(run, kind);
    let (buff_atk, buff_hp) = foe.on_summon_buff.unwrap_or((0, 0));
    let atk = grit.atk + buff_atk;
    let hp = grit.health + buff_hp;
    if minion.atk > 0 {
        minion.atk += atk;
    }
    minion.hp += hp;
    minion.max_hp += hp;
    if let Some(kw) = foe.on_summon_kw {
        if !minion.kw.contains(&kw) {
            minion.kw.push(kw);
        }
    }
    minion
}

pub fn draw_cards(combat: &mut CombatState, count: usize, rng: &mut dyn Rng) -> usize {
    let mut drawn = 0;
    for _ in 0..count {
        if combat.hand.len() >= MAX_HAND {
            break;
        }
        if combat.draw_pile.is_empty() {
            if combat.kind == CombatKind::Duel {
                combat.empty_draw = true;
                break;
            }
            if combat.discard_pile.is_empty() {
                break;
            }
            let mut reshuffled = std::mem::take(&mut combat.discard_pile);
            rng.shuffle(&mut reshuffled);
            combat.draw_pile = reshuffled;
        }
        if let Some(next) = combat.draw_pile.pop() {
            combat.hand.push(next);
            drawn += 1;
        }
    }
    drawn
}

pub fn smooth_opening_hand(c: &mut CombatState, rng: &mut dyn Rng) {
    let pick1 = |list: &[CardInst], want_mana: bool, rng: &mut dyn Rng| -> Option<usize> {
        let at: Vec<usize> = list
            .iter()
            .enumerate()
            .filter(|(_, x)| is_pantry(x) == want_mana)
            .map(|(i, _)| i)
            .collect();
        if at.is_empty() {
            None
        } else {
            Some(at[rng.gen_index(at.len())])
        }
    };

    for _ in 0..8 {
        let have = c.hand.iter().filter(|x| is_pantry(x)).count();
        if have >= TUNING.pantry_min {
            break;
        }
        let Some(from) = pick1(&c.draw_pile, true, rng) else {
            break;
        };
        let mut to: Option<usize> = None;
        for (i, x) in c.hand.iter().enumerate() {
            if !is_pantry(x) {
                let x_cost = card_def(&x.id).and_then(|d| d.cost).unwrap_or(0);
                let better = match to {
                    None => true,
                    Some(ti) => {
                        let t_cost = card_def(&c.hand[ti].id).and_then(|d| d.cost).unwrap_or(0);
                        x_cost > t_cost
                    }
                };
                if better {
                    to = Some(i);
                }
            }
        }
        let Some(to_idx) = to else {
            break;
        };
        std::mem::swap(&mut c.hand[to_idx], &mut c.draw_pile[from]);
    }

    for _ in 0..8 {
        let have = c.hand.iter().filter(|x| is_pantry(x)).count();
        if have <= TUNING.pantry_max {
            break;
        }
        let Some(from) = pick1(&c.draw_pile, false, rng) else {
            break;
        };
        let Some(to) = pick1(&c.hand, true, rng) else {
            break;
        };
        std::mem::swap(&mut c.hand[to], &mut c.draw_pile[from]);
    }
}

pub fn mulligan_hand(run: &mut RunState, rng: &mut dyn Rng) -> bool {
    let Some(c) = run.combat.as_mut() else {
        return false;
    };
    if c.sub_phase != SubPhase::Player
        || c.turn != 1
        || c.mulligan_used
        || c.cards_played_this_turn > 0
        || c.pantry_dropped
    {
        return false;
    }
    c.mulligan_used = true;
    let n = c.hand.len();
    let mut combined = std::mem::take(&mut c.draw_pile);
    combined.append(&mut c.hand);
    rng.shuffle(&mut combined);
    c.draw_pile = combined;
    draw_cards(c, n, rng);
    smooth_opening_hand(c, rng);
    push_log(c, format!("Redrew {n} fresh cards!"));
    true
}

pub fn dark_plan_for(run: &RunState, kind: CombatKind) -> Option<DarkPlan> {
    if kind == CombatKind::Duel {
        return None;
    }
    let act = &ACTS[run.act_index.min(ACTS.len() - 1)];
    if act.dark_ids.is_empty() {
        return None;
    }
    let seq = run.fight_seq as usize;
    if matches!(kind, CombatKind::Fight | CombatKind::Ambush)
        && (run.act_index == 0 || seq % 2 != 0)
    {
        return None;
    }
    Some(DarkPlan {
        turn: 3,
        again: if matches!(kind, CombatKind::Boss | CombatKind::Elite) && run.act_index >= 1 {
            6
        } else {
            0
        },
        first: (seq + run.act_index) % act.dark_ids.len(),
    })
}

pub fn start_combat(run: &mut RunState, foe: FoeDef, kind: CombatKind, rng: &mut dyn Rng) {
    let stop_floor = run
        .node_id
        .as_deref()
        .and_then(|id| node_by_id(run, id))
        .map(|n| n.floor)
        .unwrap_or(0);
    let toughen = if matches!(kind, CombatKind::Fight | CombatKind::Ambush) {
        1.0 + ((stop_floor as f64) / (FLOORS as f64)) * 0.35
    } else {
        1.0
    };
    let grit = grit_for(run, kind);
    let act_elite_mult = ACTS[run.act_index.min(ACTS.len() - 1)].grit.elite;
    let mult = match kind {
        CombatKind::Boss => grit.boss,
        CombatKind::Elite => act_elite_mult,
        _ => grit.hp,
    };
    let hp = ((foe.hp as f64) * toughen * mult).round() as i32;
    let start_max_heat = TUNING.start_heat
        + if has_relic(run, "sourdough_starter") {
            1
        } else {
            0
        };
    run.fight_seq += 1;

    let mut deck_copy = run.deck.clone();
    rng.shuffle(&mut deck_copy);

    let boss_tag = if kind == CombatKind::Duel {
        foe.tag.to_string()
    } else {
        kind.tag().to_string()
    };

    let mut combat = CombatState {
        seq: run.fight_seq,
        kind,
        boss_id: foe.id.to_string(),
        boss_sprite: foe.sprite.to_string(),
        boss_name: foe.name.to_string(),
        boss_icon: foe.icon.to_string(),
        boss_tag: boss_tag.clone(),
        boss_passive: foe.passive.to_string(),
        boss_hp: hp,
        boss_max_hp: hp,
        boss_shield: 0,
        phase2: false,
        turn: 1,
        sub_phase: SubPhase::Player,
        heat: start_max_heat,
        max_heat: start_max_heat,
        mana: ManaPool::wild_only(1),
        heat_tax: 0,
        draw_pile: deck_copy,
        hand: Vec::new(),
        discard_pile: Vec::new(),
        player_board: Vec::new(),
        boss_board: Vec::new(),
        mulligan_used: false,
        cards_played_this_turn: 0,
        spells_cast_this_turn: 0,
        pantry_dropped: false,
        pantry_row: Vec::new(),
        pantry_count: 0,
        enchants: Vec::new(),
        walkers: Vec::new(),
        dark_plan: dark_plan_for(run, kind),
        dark_casts: 0,
        event_depth: 0,
        turn_id: 1,
        shield_left: 0,
        stack: Vec::new(),
        stop: None,
        boss_step: None,
        boss_damaged_this_turn: false,
        garlic_ward_left: if has_relic(run, "garlic_ward") { 3 } else { 0 },
        declared_attackers: Vec::new(),
        declared_targets: BTreeMap::new(),
        attack_pairings: Vec::new(),
        incoming_attackers: Vec::new(),
        log: vec![format!("{boss_tag}: {}", foe.name)],
        duel_cards: BTreeMap::new(),
        empty_draw: false,
        bounced_cards: Vec::new(),
        fx_events: Vec::new(),
        motion_events: Vec::new(),
        fx_muted: false,
    };

    if has_relic(run, "iron_rim") {
        combat.player_board.push(spawn_minion_token(
            "Iron Rim",
            None,
            "🛡️",
            Color::Iron,
            0,
            5,
            &[Keyword::Defender],
            Some("garlic_wall"),
            Some(run),
            true,
        ));
    }
    if has_relic(run, "truffle_oil") {
        combat.player_board.push(spawn_minion_token(
            "Alley Kitten",
            None,
            "🐈\u{200d}⬛",
            Color::Truffle,
            1,
            1,
            &[Keyword::Deathtouch],
            Some("alley_cat"),
            Some(run),
            true,
        ));
    }
    for spec in foe.start_minions {
        let mut minion = spawn_boss_minion(run, &foe, spec, kind);
        minion.sick = false;
        combat.boss_board.push(minion);
    }
    if !foe.minions.is_empty() {
        while combat.boss_board.len() < MAX_BOARD.min(grit.waiting) {
            let spec = rng.pick(foe.minions).unwrap();
            combat
                .boss_board
                .push(spawn_boss_minion(run, &foe, spec, kind));
        }
    }

    let opening = TUNING.opening_hand
        + if has_relic(run, "stacked_deck") {
            1
        } else {
            0
        };
    draw_cards(&mut combat, opening, rng);
    smooth_opening_hand(&mut combat, rng);
    run.combat = Some(combat);
    run.phase = RunPhase::Combat;
}

// --- Damage, Healing, Phase 2, Deaths, Victory/Defeat ------------------------

pub fn check_phase_two(run: &mut RunState) {
    let (boss_id, kind, boss_hp, boss_max_hp, already_p2) = match run.combat.as_ref() {
        Some(c) => (c.boss_id.clone(), c.kind, c.boss_hp, c.boss_max_hp, c.phase2),
        None => return,
    };
    if kind == CombatKind::Duel {
        return;
    }
    let def = find_foe_def(&boss_id);
    let Some(p2) = def.phase2 else {
        return;
    };
    if already_p2 || boss_hp <= 0 || (boss_hp as f64) > (boss_max_hp as f64) / 2.0 {
        return;
    }
    let now = current_foe_def(&boss_id, kind, true);
    let mut arrivals = Vec::new();
    for spec in p2.arrivals {
        arrivals.push(spawn_boss_minion(run, &now, spec, kind));
    }
    if let Some(c) = run.combat.as_mut() {
        c.phase2 = true;
        c.boss_passive = now.passive.to_string();
        if p2.heal > 0 {
            c.boss_hp = (c.boss_hp + p2.heal).min(c.boss_max_hp);
            c.emit_pop(
                FxTarget::Boss,
                None,
                format!("+{} ❤️", p2.heal),
                FxKind::Heal,
            );
        }
        for minion in arrivals {
            if c.boss_board.len() >= MAX_BOARD {
                break;
            }
            c.boss_board.push(minion);
        }
        let boss_name = c.boss_name.clone();
        push_log(c, format!("{boss_name}: {}", p2.title));
        c.emit_banner(p2.title, p2.line);
        c.emit_audio("phase2");
    }
}

pub fn deal_damage_to_boss(
    run: &mut RunState,
    amount: i32,
    source_label: &str,
    is_attack: bool,
) -> i32 {
    if amount <= 0 {
        return 0;
    }
    let Some(c) = run.combat.as_mut() else {
        return 0;
    };
    let boss_def = current_foe_def(&c.boss_id, c.kind, c.phase2);
    let mut dmg = amount.max(0);
    if is_attack && boss_def.armor > 0 && dmg >= 3 {
        dmg = (dmg - boss_def.armor).max(1);
    }
    if c.kind == CombatKind::Duel {
        let prevented = dmg.min(c.boss_shield);
        c.boss_shield -= prevented;
        dmg -= prevented;
    }
    c.boss_hp = (c.boss_hp - dmg).max(0);
    if dmg > run.max_hit {
        run.max_hit = dmg;
    }
    if !source_label.is_empty() {
        let boss_name = c.boss_name.clone();
        push_log(c, format!("{source_label} → {boss_name} −{dmg} HP"));
    }
    c.emit_pop(FxTarget::Boss, None, format!("-{dmg}"), FxKind::Dmg);

    if boss_def.on_damaged == Some("summon_rat")
        && !c.boss_damaged_this_turn
        && c.boss_hp > 0
        && c.boss_board.len() < MAX_BOARD
    {
        c.boss_damaged_this_turn = true;
        let rat = spawn_minion_token(
            "Cheese Rat",
            Some("rat"),
            "🐭",
            Color::Iron,
            1,
            1,
            &[Keyword::Haste],
            None,
            None,
            false,
        );
        c.boss_board.push(rat);
        let boss_name = c.boss_name.clone();
        push_log(c, format!("{boss_name} spawned a Cheese Rat!"));
    }
    check_phase_two(run);
    check_combat_end(run);
    dmg
}

pub fn deal_damage_to_player(run: &mut RunState, amount: i32, source_label: &str) -> i32 {
    if amount <= 0 || run.combat.is_none() {
        return 0;
    }
    let has_nine_lives = has_relic(run, "nine_lives");
    let mut dmg = amount;
    {
        let c = run.combat.as_mut().unwrap();
        if c.shield_left > 0 {
            let held = c.shield_left.min(dmg);
            c.shield_left -= held;
            dmg -= held;
            if held > 0 {
                c.emit_pop(
                    FxTarget::Player,
                    None,
                    format!("🥗 -{held}"),
                    FxKind::Buff,
                );
            }
        }
        if c.garlic_ward_left > 0 {
            let absorbed = c.garlic_ward_left.min(dmg);
            c.garlic_ward_left -= absorbed;
            dmg -= absorbed;
            if absorbed > 0 {
                c.emit_pop(
                    FxTarget::Player,
                    None,
                    format!("🛡️ -{absorbed}"),
                    FxKind::Buff,
                );
            }
        }
    }
    if dmg <= 0 {
        return 0;
    }
    run.player_hp = (run.player_hp - dmg).max(0);
    if let Some(c) = run.combat.as_mut() {
        if !source_label.is_empty() {
            push_log(c, format!("{source_label} hits you for {dmg}!"));
        }
        c.emit_pop(
            FxTarget::Player,
            None,
            format!("-{dmg} ❤️"),
            FxKind::Dmg,
        );
        if run.player_hp <= 0 && has_nine_lives && !run.nine_lives_used {
            run.nine_lives_used = true;
            run.player_hp = 6;
            c.boss_board.retain(|u| u.hp > 3);
            push_log(c, "🐱 Nine Lives saved you at 6 HP!");
            c.emit_pop(FxTarget::Player, None, "🐱 NINE LIVES!", FxKind::Heal);
        }
    }
    check_combat_end(run);
    dmg
}

pub fn heal_player(run: &mut RunState, amount: i32) -> i32 {
    if amount <= 0 {
        return 0;
    }
    let before = run.player_hp;
    run.player_hp = (run.player_hp + amount).min(run.player_max_hp);
    let gained = run.player_hp - before;
    if gained > 0 {
        if let Some(c) = run.combat.as_mut() {
            c.emit_pop(
                FxTarget::Player,
                None,
                format!("+{gained} ❤️"),
                FxKind::Heal,
            );
        }
    }
    gained
}

pub fn move_duel_card(c: &mut CombatState, uid: &str, bounce: bool) {
    let Some(card) = c.duel_cards.remove(uid) else {
        return;
    };
    if bounce && c.hand.len() < MAX_HAND {
        c.hand.push(card);
    } else {
        c.discard_pile.push(card);
    }
}

pub fn clean_dead_units(run: &mut RunState) {
    let mut sys = SystemRng;
    clean_dead_units_rng(run, &mut sys);
}

pub fn clean_dead_units_rng(run: &mut RunState, rng: &mut dyn Rng) {
    if run.combat.is_none() {
        return;
    }
    let has_tip_jar = has_relic(run, "tip_jar");
    let has_truffle_shaver = has_relic(run, "truffle_shaver");

    let mut deaths = 0i32;
    let mut dead_mine: Vec<Unit> = Vec::new();
    let mut dead_foes: Vec<Unit> = Vec::new();
    let mut boss_alive = false;

    if let Some(c) = run.combat.as_mut() {
        let old_p = std::mem::take(&mut c.player_board);
        for u in old_p {
            if u.hp <= 0 {
                deaths += 1;
                dead_mine.push(u);
            } else {
                c.player_board.push(u);
            }
        }
        let old_b = std::mem::take(&mut c.boss_board);
        for u in old_b {
            if u.hp <= 0 {
                deaths += 1;
                dead_foes.push(u);
                if has_tip_jar {
                    run.coins += 2;
                    c.emit_pop(FxTarget::Player, None, "+2 🪙", FxKind::Coin);
                }
            } else {
                c.boss_board.push(u);
            }
        }

        for u in &dead_mine {
            if c.kind == CombatKind::Duel {
                move_duel_card(c, &u.uid, false);
            }
            if let Some(w_uid) = u.walker_uid.as_deref() {
                if let Some(pos) = c.walkers.iter().position(|w| w.uid == w_uid) {
                    let w = c.walkers.remove(pos);
                    if c.kind == CombatKind::Duel {
                        move_duel_card(c, &w.uid, false);
                    }
                    push_log(c, format!("{} falls with the cat form", w.name));
                }
            }
        }

        if !c.declared_attackers.is_empty() {
            let p_uids: HashSet<String> = c.player_board.iter().map(|u| u.uid.clone()).collect();
            c.declared_attackers.retain(|uid| p_uids.contains(uid));
        }
        if !c.attack_pairings.is_empty() {
            let b_uids: HashSet<String> = c.boss_board.iter().map(|u| u.uid.clone()).collect();
            let p_uids: HashSet<String> = c.player_board.iter().map(|u| u.uid.clone()).collect();
            for p in &mut c.attack_pairings {
                if let Some(blk) = p.blocker_uid.as_deref() {
                    if !b_uids.contains(blk) {
                        p.blocker_uid = None;
                    }
                }
            }
            c.attack_pairings
                .retain(|p| p_uids.contains(&p.attacker_uid));
        }
        if !c.incoming_attackers.is_empty() {
            let b_uids: HashSet<String> = c.boss_board.iter().map(|u| u.uid.clone()).collect();
            c.incoming_attackers
                .retain(|e| b_uids.contains(&e.attacker_uid));
            if c.sub_phase == SubPhase::Block {
                let p_uids: HashSet<String> =
                    c.player_board.iter().map(|u| u.uid.clone()).collect();
                for e in &mut c.incoming_attackers {
                    if let Some(blk) = e.blocker_uid.as_deref() {
                        if !p_uids.contains(blk) {
                            e.blocker_uid = None;
                        }
                    }
                }
            }
        }
        boss_alive = c.boss_hp > 0;
    }

    if deaths > 0 && has_truffle_shaver && boss_alive {
        deal_damage_to_boss(run, deaths * 2, "🍄 Truffle Shaver", false);
    }
    for u in dead_mine {
        fire_event(run, TriggerEvent::CatDies, Some(&u.uid), rng);
    }
    for u in dead_foes {
        fire_event(run, TriggerEvent::FoeDies, Some(&u.uid), rng);
    }
}

pub fn clean_walkers(run: &mut RunState) {
    let mut sys = SystemRng;
    clean_walkers_rng(run, &mut sys);
}

pub fn clean_walkers_rng(run: &mut RunState, rng: &mut dyn Rng) {
    let mut had_gone = false;
    if let Some(c) = run.combat.as_mut() {
        let mut kept = Vec::new();
        let mut gone = Vec::new();
        for w in std::mem::take(&mut c.walkers) {
            if w.loyalty <= 0 {
                gone.push(w);
            } else {
                kept.push(w);
            }
        }
        c.walkers = kept;
        if !gone.is_empty() {
            had_gone = true;
            for w in gone {
                push_log(c, format!("{} is spent and curls up", w.name));
                for u in &mut c.player_board {
                    if u.walker_uid.as_deref() == Some(w.uid.as_str()) {
                        if u.temp {
                            u.hp = 0;
                        } else {
                            u.walker_uid = None;
                        }
                    }
                }
            }
        }
    }
    if had_gone {
        clean_dead_units_rng(run, rng);
    }
}

pub fn check_combat_end(run: &mut RunState) {
    if run.phase != RunPhase::Combat {
        return;
    }
    let Some((boss_hp, kind, boss_name)) = run
        .combat
        .as_ref()
        .map(|c| (c.boss_hp, c.kind, c.boss_name.clone()))
    else {
        return;
    };
    if boss_hp <= 0 && kind == CombatKind::Duel {
        run.phase = RunPhase::Victory;
    } else if boss_hp <= 0 {
        let mut sys = SystemRng;
        win_combat(run, &mut sys);
    } else if run.player_hp <= 0 {
        run.phase = RunPhase::Defeat;
        if let Some(c) = run.combat.as_mut() {
            push_log(c, format!("Defeated by {boss_name}."));
        }
    }
}

pub fn win_combat(run: &mut RunState, rng: &mut dyn Rng) {
    let (kind, boss_name, boss_sprite) = {
        let Some(c) = run.combat.as_mut() else {
            return;
        };
        c.declared_attackers.clear();
        c.attack_pairings.clear();
        c.incoming_attackers.clear();
        (c.kind, c.boss_name.clone(), c.boss_sprite.clone())
    };
    run.fights_won += 1;

    if kind == CombatKind::Boss {
        run.bosses_defeated.push(boss_name.clone());
        run.act_clears.push(ActClear {
            act: run.act_index + 1,
            boss: boss_name.clone(),
            hp: run.player_hp.max(0),
            damage: None,
        });
        if run.act_index + 1 >= ACTS.len() {
            run.phase = RunPhase::Victory;
            if let Some(c) = run.combat.as_mut() {
                push_log(c, "🏆 VICTORY! Every rival pizzeria has fallen!");
            }
            return;
        }
    } else if kind == CombatKind::Elite {
        run.elites_defeated.push(boss_name.clone());
    }

    let base_kind = match kind {
        CombatKind::Fight => 7,
        CombatKind::Ambush => 12,
        CombatKind::Elite => 15,
        CombatKind::Boss => 24,
        CombatKind::Duel => 0,
    };
    let base = base_kind + (run.act_index as i32) * 2;
    let cap = if has_relic(run, "tip_jar") { 8 } else { 5 };
    let interest = cap.min(run.coins / 5);
    run.coins += base + interest;

    let healed = if kind == CombatKind::Boss {
        run.player_max_hp += BOSS_MAXHP_GAIN;
        heal_player(run, run.player_max_hp)
    } else {
        heal_player(
            run,
            if kind == CombatKind::Elite {
                ELITE_HEAL
            } else {
                FIGHT_HEAL
            },
        )
    };

    let cards = card_choices(run, kind, rng, 3);
    let mut relic = None;
    let mut relic_coins = 0;
    if kind == CombatKind::Elite {
        relic = grant_relic(run, rng);
        if relic.is_none() {
            relic_coins = 15;
            run.coins += 15;
        }
    }
    let relic_choices = if kind == CombatKind::Boss {
        let mut unowned: Vec<String> = RELIC_DEFS
            .iter()
            .filter(|r| !has_relic(run, r.id))
            .map(|r| r.id.to_string())
            .collect();
        rng.shuffle(&mut unowned);
        unowned.truncate(3);
        Some(unowned)
    } else {
        None
    };

    run.reward = Some(RewardState {
        kind,
        foe_name: boss_name.clone(),
        foe_sprite: boss_sprite,
        base,
        interest,
        coins: base + interest,
        healed,
        relic,
        relic_coins,
        relic_choices,
        relic_taken: None,
        cards,
        card_taken: None,
    });
    run.phase = RunPhase::Reward;
    if let Some(c) = run.combat.as_mut() {
        push_log(c, format!("{boss_name} is defeated!"));
    }
}

// --- Priority, Playability, Triggers -----------------------------------------

pub fn is_instant_speed(stats: &ComputedCardStats) -> bool {
    stats.def.instant || stats.kw.contains(&Keyword::Flash)
}

pub fn boss_spells_on_stack(c: &CombatState) -> Vec<&StackItem> {
    c.stack
        .iter()
        .filter(|i| i.owner == "boss" && i.item_type == "spell")
        .collect()
}

pub fn legendary_in_play(c: &CombatState, def: &CardDef) -> bool {
    if !def.legendary {
        return false;
    }
    c.player_board
        .iter()
        .any(|u| u.card_id.as_deref() == Some(def.id) && u.name == def.name)
        || c.walkers
            .iter()
            .any(|w| w.card_id == def.id && w.name == def.name)
}

pub fn add_buff(u: &mut Unit, atk: i32, hp: i32, kws: &[Keyword], until: BuffDuration) {
    u.atk += atk;
    u.hp += hp;
    u.max_hp += hp;
    let mut added = Vec::new();
    for &k in kws {
        if !u.kw.contains(&k) {
            u.kw.push(k);
            added.push(k);
        }
    }
    if until == BuffDuration::Eot {
        let eot = u.eot.get_or_insert_with(|| EotBuff {
            atk: 0,
            hp: 0,
            kw: Vec::new(),
        });
        eot.atk += atk;
        eot.hp += hp;
        eot.kw.extend(added);
    }
}

pub fn expire_eot(units: &mut [Unit]) {
    for u in units {
        if let Some(t) = u.eot.take() {
            u.atk -= t.atk;
            u.max_hp -= t.hp;
            u.hp = u.hp.min(u.max_hp);
            u.kw.retain(|k| !t.kw.contains(k));
        }
        if u.hp > 0 && u.hp < u.max_hp && u.dark.is_none() {
            u.hp = u.max_hp;
        }
    }
}

pub fn fire_event(
    run: &mut RunState,
    event: TriggerEvent,
    event_unit_uid: Option<&str>,
    rng: &mut dyn Rng,
) {
    let snapshot: Vec<(String, String)> = match run.combat.as_ref() {
        Some(c)
            if run.phase == RunPhase::Combat
                && !c.enchants.is_empty()
                && c.event_depth < 3 =>
        {
            c.enchants
                .iter()
                .map(|e| (e.uid.clone(), e.card_id.clone()))
                .collect()
        }
        _ => return,
    };
    if let Some(c) = run.combat.as_mut() {
        c.event_depth += 1;
    }

    for (e_uid, card_id) in snapshot {
        let Some(def) = card_def(&card_id) else {
            continue;
        };
        for t in def.triggers {
            if t.on != event || run.phase != RunPhase::Combat {
                continue;
            }
            let target_opt: Option<Option<TargetRef>> = match t.target {
                TriggerTarget::Boss => Some(Some(TargetRef::Boss)),
                TriggerTarget::RandomCat => {
                    let c = run.combat.as_ref().unwrap();
                    if c.player_board.is_empty() {
                        None
                    } else {
                        let pick = rng.pick(&c.player_board).unwrap();
                        Some(Some(TargetRef::FriendlyCreature {
                            uid: pick.uid.clone(),
                        }))
                    }
                }
                TriggerTarget::Event => event_unit_uid.map(|uid| {
                    Some(TargetRef::FriendlyCreature {
                        uid: uid.to_string(),
                    })
                }),
                TriggerTarget::None => Some(None),
            };
            let Some(target_ref) = target_opt else {
                continue;
            };
            if let Some(c) = run.combat.as_mut() {
                c.emit_pop(FxTarget::Player, None, def.icon, FxKind::Buff);
            }
            let ctx = EffectCtx {
                name: def.name,
                bonus: 0,
                mult: 1.0,
                unit_uid: None,
                walker_uid: None,
                holder_enchant_uid: Some(e_uid.clone()),
            };
            apply_effects(run, t.effects, &ctx, target_ref.as_ref(), rng);
        }
    }

    if let Some(c) = run.combat.as_mut() {
        c.event_depth = c.event_depth.saturating_sub(1);
    }
}

pub fn playability(run: &RunState, inst: &CardInst) -> Option<String> {
    let c = run.combat.as_ref()?;
    if run.phase != RunPhase::Combat {
        return Some("Not your turn".to_string());
    }
    let st = card_stats(inst, Some(run));
    let def = st.def;
    let main = c.sub_phase == SubPhase::Player;
    let payment = mana_problem(c, &st);

    if def.kind == CardKind::Curse {
        if !main {
            return Some("Only in your own turn".to_string());
        }
        if st.cost.is_none() {
            return Some(format!("{} cannot be played", def.name));
        }
        return payment;
    }
    if def.kind == CardKind::Mana {
        if !main {
            return Some("Pantry cards are stocked in your own turn".to_string());
        }
        if let Some(boost) = heat_boost_problem(run) {
            return Some(boost);
        }
        if c.max_heat >= MAX_HEAT {
            return Some("The pantry is full".to_string());
        }
        return None;
    }
    if def.kind == CardKind::Enchant {
        if !main {
            return Some("Enchantments are cast in your own turn".to_string());
        }
        if payment.is_some() {
            return payment;
        }
        if c.enchants.len() >= MAX_ENCHANTS {
            return Some(format!("Enchantment row full (max {MAX_ENCHANTS})"));
        }
        return None;
    }
    if def.kind == CardKind::Walker {
        if !main {
            return Some("Walkers are cast in your own turn".to_string());
        }
        if payment.is_some() {
            return payment;
        }
        if legendary_in_play(c, def) {
            return Some(format!("{} is already in play", def.name));
        }
        if c.walkers.len() >= MAX_WALKERS {
            return Some(format!("Walker row full (max {MAX_WALKERS})"));
        }
        return None;
    }
    if !main && !is_instant_speed(&st) {
        return Some("Only Instants and Flash cards can be cast now".to_string());
    }
    if raises_max_heat(def) {
        if let Some(boost) = heat_boost_problem(run) {
            return Some(boost);
        }
    }
    if payment.is_some() {
        return payment;
    }
    if def.kind == CardKind::Creature {
        if c.player_board.len() >= MAX_BOARD {
            return Some("Skillet full (max 5 cats)".to_string());
        }
        if legendary_in_play(c, def) {
            return Some(format!("{} is already in play", def.name));
        }
        return None;
    }
    if def.target == TargetKind::FriendlyCreature && c.player_board.is_empty() {
        return Some("You have no cat to aim at".to_string());
    }
    if def.target == TargetKind::EnemyCreature && c.boss_board.is_empty() {
        return Some("No enemy minion to aim at".to_string());
    }
    if def.target == TargetKind::StackSpell && boss_spells_on_stack(c).is_empty() {
        return Some("No spell to counter".to_string());
    }
    None
}

pub enum AbilityHolder<'a> {
    Unit(&'a Unit),
    Enchant(&'a EnchantUnit),
}

pub fn ability_problem(run: &RunState, holder: AbilityHolder<'_>) -> Option<String> {
    let Some(c) = run.combat.as_ref() else {
        return Some("Not your turn".to_string());
    };
    if run.phase != RunPhase::Combat {
        return Some("Not your turn".to_string());
    }
    let (ab, used_turn, counters) = match holder {
        AbilityHolder::Unit(u) => {
            let Some(ab) = ability_of_unit(u) else {
                return Some("No ability".to_string());
            };
            if ab.tap && u.sick {
                return Some(format!("{} only just arrived", u.name));
            }
            if ab.tap && (u.tapped || u.frozen > 0) {
                return Some(format!("{} is tapped", u.name));
            }
            (ab, u.used_turn, 0)
        }
        AbilityHolder::Enchant(e) => {
            let Some(ab) = ability_of_enchant(&e.card_id) else {
                return Some("No ability".to_string());
            };
            (ab, e.used_turn, e.counters)
        }
    };
    if ab.once && used_turn == c.turn_id {
        return Some("Once a turn".to_string());
    }
    if c.heat < ab.cost {
        return Some("Need more Oven Heat 🔥".to_string());
    }
    if ab.counters > 0 && counters < ab.counters {
        return Some(format!("Needs {} counters", ab.counters));
    }
    if ab.target == TargetKind::EnemyCreature && c.boss_board.is_empty() {
        return Some("No enemy minion to aim at".to_string());
    }
    if (ab.target == TargetKind::FriendlyCreature || ab.sacrifice == SacrificeKind::Target)
        && c.player_board.is_empty()
    {
        return Some("You have no cat to aim at".to_string());
    }
    if ab
        .effects
        .iter()
        .any(|e| matches!(e, EffectDef::AddLoyalty(_)))
        && c.walkers.is_empty()
    {
        return Some("You have no Walker cat".to_string());
    }
    if ab
        .effects
        .iter()
        .any(|e| matches!(e, EffectDef::Ramp { .. }))
    {
        return heat_boost_problem(run);
    }
    None
}

pub fn loyalty_problem(run: &RunState, w: &WalkerUnit, idx: usize) -> Option<String> {
    let Some(c) = run.combat.as_ref() else {
        return Some("Not your turn".to_string());
    };
    if run.phase != RunPhase::Combat {
        return Some("Not your turn".to_string());
    }
    let Some(def) = walker_def_from_unit(w) else {
        return Some("No such ability".to_string());
    };
    let Some(ab) = def.loyalty_abilities.get(idx) else {
        return Some("No such ability".to_string());
    };
    if c.sub_phase != SubPhase::Player {
        return Some("Loyalty abilities are for your own main phase".to_string());
    }
    let cap = 1 + static_sum(run, StaticKey::WalkerExtra);
    let uses = if w.loyalty_turn == c.turn_id {
        w.loyalty_uses
    } else {
        0
    };
    if uses >= cap {
        return Some(if cap > 1 {
            "Out of loyalty abilities this turn".to_string()
        } else {
            "One loyalty ability a turn".to_string()
        });
    }
    if w.loyalty + ab.delta < 0 {
        return Some(format!("Needs {} Loyalty", -ab.delta));
    }
    if ab.target == TargetKind::EnemyCreature && c.boss_board.is_empty() {
        return Some("No enemy minion to aim at".to_string());
    }
    if ab.target == TargetKind::FriendlyCreature && c.player_board.is_empty() {
        return Some("You have no cat to aim at".to_string());
    }
    if ab
        .effects
        .iter()
        .any(|e| matches!(e, EffectDef::Animate { .. }))
        && c.player_board
            .iter()
            .any(|x| x.walker_uid.as_deref() == Some(w.uid.as_str()))
    {
        return Some(format!("{} is already a cat", w.name));
    }
    if ab
        .effects
        .iter()
        .any(|e| matches!(e, EffectDef::Ramp { .. }))
    {
        return heat_boost_problem(run);
    }
    None
}

pub fn player_can_respond(run: &RunState) -> bool {
    let Some(c) = run.combat.as_ref() else {
        return false;
    };
    let spell = c
        .hand
        .iter()
        .any(|inst| is_instant_speed(&card_stats(inst, Some(run))) && playability(run, inst).is_none());
    if spell {
        return true;
    }
    let unit_ab = c.player_board.iter().any(|u| {
        ability_of_unit(u)
            .is_some_and(|ab| !ab.mana && ability_problem(run, AbilityHolder::Unit(u)).is_none())
    });
    if unit_ab {
        return true;
    }
    c.enchants.iter().any(|e| {
        ability_of_enchant(&e.card_id)
            .is_some_and(|ab| !ab.mana && ability_problem(run, AbilityHolder::Enchant(e)).is_none())
    })
}

// --- Effect Application (ALL 42 handlers) ------------------------------------

pub struct EffectCtx {
    pub name: &'static str,
    pub bonus: i32,
    pub mult: f64,
    pub unit_uid: Option<String>,
    pub walker_uid: Option<String>,
    pub holder_enchant_uid: Option<String>,
}

pub fn apply_effects(
    run: &mut RunState,
    effects: &[EffectDef],
    ctx: &EffectCtx,
    target_ref: Option<&TargetRef>,
    rng: &mut dyn Rng,
) {
    for &eff in effects {
        if run.phase != RunPhase::Combat {
            break;
        }
        apply_effect(run, eff, ctx, target_ref, rng);
    }
}

pub fn apply_effect(
    run: &mut RunState,
    eff: EffectDef,
    ctx: &EffectCtx,
    target_ref: Option<&TargetRef>,
    rng: &mut dyn Rng,
) {
    let scale_dmg = |base: i32| -> i32 { (((base + ctx.bonus) as f64) * ctx.mult).ceil() as i32 };
    let name = ctx.name;

    match eff {
        EffectDef::Damage(val) => {
            let dmg = scale_dmg(val);
            match target_ref {
                Some(TargetRef::Boss) => {
                    deal_damage_to_boss(run, dmg, name, false);
                }
                Some(TargetRef::EnemyCreature { uid }) => {
                    let mut hit = false;
                    if let Some(c) = run.combat.as_mut() {
                        if let Some(u) = c.boss_board.iter_mut().find(|x| x.uid == *uid) {
                            u.hp -= dmg;
                            let uname = u.name.clone();
                            let u_uid = u.uid.clone();
                            if dmg > run.max_hit {
                                run.max_hit = dmg;
                            }
                            c.emit_pop(
                                FxTarget::Enemy,
                                Some(u_uid),
                                format!("-{dmg}"),
                                FxKind::Dmg,
                            );
                            push_log(c, format!("{name} → {uname} −{dmg}"));
                            hit = true;
                        }
                    }
                    if hit {
                        clean_dead_units_rng(run, rng);
                    }
                }
                _ => {}
            }
        }
        EffectDef::CutterDmg { val, coins } => {
            let dmg = scale_dmg(val);
            run.coins += coins;
            if let Some(c) = run.combat.as_mut() {
                c.emit_pop(
                    FxTarget::Player,
                    None,
                    format!("+{coins} 🪙"),
                    FxKind::Coin,
                );
            }
            match target_ref {
                Some(TargetRef::Boss) => {
                    deal_damage_to_boss(run, dmg, name, false);
                }
                Some(TargetRef::EnemyCreature { uid }) => {
                    let mut hit = false;
                    if let Some(c) = run.combat.as_mut() {
                        if let Some(u) = c.boss_board.iter_mut().find(|x| x.uid == *uid) {
                            u.hp -= dmg;
                            let u_uid = u.uid.clone();
                            c.emit_pop(
                                FxTarget::Enemy,
                                Some(u_uid),
                                format!("-{dmg}"),
                                FxKind::Dmg,
                            );
                            hit = true;
                        }
                    }
                    if hit {
                        clean_dead_units_rng(run, rng);
                    }
                }
                _ => {}
            }
        }
        EffectDef::Drain(val) => {
            let dmg = scale_dmg(val);
            let mut dealt = 0;
            match target_ref {
                Some(TargetRef::Boss) => {
                    dealt = deal_damage_to_boss(run, dmg, name, false);
                }
                Some(TargetRef::EnemyCreature { uid }) => {
                    let mut hit = false;
                    if let Some(c) = run.combat.as_mut() {
                        if let Some(u) = c.boss_board.iter_mut().find(|x| x.uid == *uid) {
                            u.hp -= dmg;
                            dealt = dmg;
                            let u_uid = u.uid.clone();
                            c.emit_pop(
                                FxTarget::Enemy,
                                Some(u_uid),
                                format!("-{dmg}"),
                                FxKind::Dmg,
                            );
                            hit = true;
                        }
                    }
                    if hit {
                        clean_dead_units_rng(run, rng);
                    }
                }
                _ => {}
            }
            if dealt > 0 {
                heal_player(run, dealt);
            }
        }
        EffectDef::AoeAllEnemies(val) => {
            let dmg = scale_dmg(val);
            if let Some(c) = run.combat.as_mut() {
                for u in &mut c.boss_board {
                    u.hp -= dmg;
                }
                c.emit_pop(
                    FxTarget::Enemy,
                    None,
                    format!("🔥 -{dmg} ALL"),
                    FxKind::Dmg,
                );
            }
            clean_dead_units_rng(run, rng);
            deal_damage_to_boss(run, dmg, name, false);
        }
        EffectDef::DrainAoe(val) => {
            let dmg = scale_dmg(val);
            let mut hits = 0i32;
            if let Some(c) = run.combat.as_mut() {
                for u in &mut c.boss_board {
                    u.hp -= dmg;
                    hits += 1;
                }
            }
            clean_dead_units_rng(run, rng);
            deal_damage_to_boss(run, dmg, name, false);
            hits += 1;
            heal_player(run, hits);
        }
        EffectDef::Buff { atk, hp, kw, until } => {
            if let Some(TargetRef::FriendlyCreature { uid }) = target_ref {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(u) = c.player_board.iter_mut().find(|x| x.uid == *uid) {
                        let half = if ctx.bonus > 0 { ctx.bonus / 2 } else { 0 };
                        let add_atk = atk + half;
                        let add_hp = hp + half;
                        add_buff(u, add_atk, add_hp, kw, until);
                        c.emit_pop(
                            FxTarget::Ally,
                            None,
                            format!("+{add_atk}/+{add_hp}"),
                            FxKind::Buff,
                        );
                    }
                }
            }
        }
        EffectDef::BuffSelf { atk, hp, kw, until } => {
            if let Some(uid) = ctx.unit_uid.as_deref() {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(u) = c.player_board.iter_mut().find(|x| x.uid == uid) {
                        let half = if ctx.bonus > 0 { ctx.bonus / 2 } else { 0 };
                        let add_atk = atk + half;
                        let add_hp = hp + half;
                        add_buff(u, add_atk, add_hp, kw, until);
                        c.emit_pop(
                            FxTarget::Ally,
                            None,
                            format!("+{add_atk}/+{add_hp}"),
                            FxKind::Buff,
                        );
                    }
                }
            }
        }
        EffectDef::GrowSelf { atk, hp } => {
            if let Some(uid) = ctx.unit_uid.as_deref() {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(u) = c.player_board.iter_mut().find(|x| x.uid == uid) {
                        add_buff(u, atk, hp, &[], BuffDuration::Permanent);
                        c.emit_pop(
                            FxTarget::Ally,
                            None,
                            format!("+{atk}/+{hp}"),
                            FxKind::Buff,
                        );
                    }
                }
            }
        }
        EffectDef::DoubleAtk => {
            if let Some(TargetRef::FriendlyCreature { uid }) = target_ref {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(u) = c.player_board.iter_mut().find(|x| x.uid == *uid) {
                        u.atk = (u.atk * 2).max(1);
                        u.hp += 2;
                        u.max_hp += 2;
                        if !u.kw.contains(&Keyword::Trample) {
                            u.kw.push(Keyword::Trample);
                        }
                        c.emit_pop(FxTarget::Ally, None, "2× ATK!", FxKind::Buff);
                    }
                }
            }
        }
        EffectDef::Summon { count, token } => {
            let has_litter = has_relic(run, "litter_mult");
            for _ in 0..count {
                let board_len = run
                    .combat
                    .as_ref()
                    .map(|c| c.player_board.len())
                    .unwrap_or(MAX_BOARD);
                if board_len >= MAX_BOARD {
                    break;
                }
                let mut tok = spawn_token_spec(&token, Some(run), true);
                if has_litter {
                    tok.atk += board_len as i32;
                }
                let tok_uid = tok.uid.clone();
                if let Some(c) = run.combat.as_mut() {
                    c.player_board.push(tok);
                }
                fire_event(run, TriggerEvent::CatEnters, Some(&tok_uid), rng);
            }
            if let Some(c) = run.combat.as_mut() {
                c.emit_pop(
                    FxTarget::Ally,
                    None,
                    format!("+{count} KITTENS!"),
                    FxKind::Buff,
                );
            }
        }
        EffectDef::TeamBuffHeal { atk, hp, heal } => {
            if let Some(c) = run.combat.as_mut() {
                for u in &mut c.player_board {
                    u.atk += atk;
                    u.hp += hp;
                    u.max_hp += hp;
                }
                c.emit_pop(
                    FxTarget::Ally,
                    None,
                    format!("TEAM +{atk}/+{hp}"),
                    FxKind::Buff,
                );
            }
            heal_player(run, heal + ctx.bonus);
        }
        EffectDef::Draw(val) => {
            if let Some(c) = run.combat.as_mut() {
                let got = draw_cards(c, val, rng);
                c.emit_pop(
                    FxTarget::Player,
                    None,
                    format!("+{got} CARDS"),
                    FxKind::Buff,
                );
            }
        }
        EffectDef::HealDraw { heal, draw } => {
            heal_player(run, heal + ctx.bonus);
            if let Some(c) = run.combat.as_mut() {
                let got = draw_cards(c, draw, rng);
                if got > 0 {
                    c.emit_pop(
                        FxTarget::Player,
                        None,
                        format!("+{got} CARD"),
                        FxKind::Buff,
                    );
                }
            }
        }
        EffectDef::BloodDraw { dmg, draw, heat } => {
            deal_damage_to_player(run, dmg, name);
            if let Some(c) = run.combat.as_mut() {
                draw_cards(c, draw, rng);
                c.heat = (c.heat + heat).min(MAX_HEAT);
            }
        }
        EffectDef::BounceDraw => {
            if let Some(c) = run.combat.as_mut() {
                if let Some(TargetRef::EnemyCreature { uid }) = target_ref {
                    if let Some(idx) = c.boss_board.iter().position(|x| x.uid == *uid) {
                        let removed = c.boss_board.remove(idx);
                        if c.kind == CombatKind::Duel {
                            c.bounced_cards.push(removed.uid.clone());
                        }
                        for p in &mut c.attack_pairings {
                            if p.blocker_uid.as_deref() == Some(removed.uid.as_str()) {
                                p.blocker_uid = None;
                            }
                        }
                        c.incoming_attackers
                            .retain(|e| e.attacker_uid != removed.uid);
                        c.emit_pop(FxTarget::Enemy, None, "BOUNCED! 💨", FxKind::Buff);
                    }
                }
                draw_cards(c, 1, rng);
            }
        }
        EffectDef::FreezeAll => {
            if let Some(c) = run.combat.as_mut() {
                for u in &mut c.boss_board {
                    u.frozen = u.frozen.max(1);
                }
                draw_cards(c, 1, rng);
                c.emit_pop(FxTarget::Enemy, None, "🧊 FROZEN!", FxKind::Buff);
            }
        }
        EffectDef::TapFoe => {
            if let Some(TargetRef::EnemyCreature { uid }) = target_ref {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(u) = c.boss_board.iter_mut().find(|x| x.uid == *uid) {
                        u.tapped = true;
                        let uname = u.name.clone();
                        let u_uid = u.uid.clone();
                        c.emit_pop(
                            FxTarget::Enemy,
                            Some(u_uid),
                            "💤 TAPPED",
                            FxKind::Buff,
                        );
                        push_log(c, format!("{name}: {uname} is tapped down"));
                    }
                }
            }
        }
        EffectDef::CloneAlly => {
            if let Some(TargetRef::FriendlyCreature { uid }) = target_ref {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(u) = c.player_board.iter().find(|x| x.uid == *uid).cloned() {
                        let is_leg = u
                            .card_id
                            .as_deref()
                            .and_then(card_def)
                            .is_some_and(|d| d.legendary && d.name == u.name);
                        if is_leg {
                            push_log(
                                c,
                                format!("{} is one of a kind: it cannot be copied", u.name),
                            );
                        } else if c.player_board.len() < MAX_BOARD {
                            let mut copy = u;
                            copy.uid = make_uid("u");
                            copy.sick = !copy.kw.contains(&Keyword::Haste);
                            copy.tapped = false;
                            c.player_board.push(copy);
                            c.emit_pop(FxTarget::Ally, None, "🪞 TWIN!", FxKind::Buff);
                        }
                    }
                }
            }
        }
        EffectDef::Ramp { max, now } => {
            if let Some(c) = run.combat.as_mut() {
                gain_heat(c, max, now, None);
                note_heat_boost(c);
                let mh = c.max_heat;
                c.emit_pop(
                    FxTarget::Player,
                    None,
                    format!("+{max} MAX 🔥"),
                    FxKind::Buff,
                );
                push_log(c, format!("{name}: maximum Heat is now {mh}"));
            }
        }
        EffectDef::Heat(val) => {
            if let Some(c) = run.combat.as_mut() {
                c.heat = (c.heat + val).min(MAX_HEAT);
                c.emit_pop(
                    FxTarget::Player,
                    None,
                    format!("+{val} 🔥"),
                    FxKind::Buff,
                );
            }
        }
        EffectDef::FetchPantry => {
            if let Some(c) = run.combat.as_mut() {
                let at = c.draw_pile.iter().rposition(is_pantry);
                if let Some(idx) = at {
                    if c.hand.len() < MAX_HAND {
                        let card = c.draw_pile.remove(idx);
                        let cname = card_def(&card.id).map(|d| d.name).unwrap_or("");
                        c.hand.push(card);
                        c.emit_pop(FxTarget::Player, None, "+PANTRY CARD", FxKind::Buff);
                        push_log(c, format!("{name}: fetched {cname}"));
                    } else {
                        push_log(c, format!("{name}: nothing left in the walk-in"));
                    }
                } else {
                    push_log(c, format!("{name}: nothing left in the walk-in"));
                }
            }
        }
        EffectDef::Toppings { picks } => {
            if let Some(TargetRef::FriendlyCreature { uid }) = target_ref {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(u) = c.player_board.iter_mut().find(|x| x.uid == *uid) {
                        #[derive(Clone, Copy)]
                        enum Top {
                            Stat(i32, i32),
                            Kw(Keyword),
                        }
                        let mut options = [
                            Top::Stat(1, 0),
                            Top::Stat(0, 1),
                            Top::Stat(1, 1),
                            Top::Kw(Keyword::FirstStrike),
                            Top::Kw(Keyword::Lifelink),
                            Top::Kw(Keyword::Reach),
                            Top::Kw(Keyword::Trample),
                        ];
                        rng.shuffle(&mut options);
                        let got = &options[..picks.min(options.len())];
                        let mut labels = Vec::new();
                        for &t in got {
                            match t {
                                Top::Stat(a, h) => {
                                    add_buff(u, a, h, &[], BuffDuration::Permanent);
                                    labels.push(format!("+{a}/+{h}"));
                                }
                                Top::Kw(k) => {
                                    add_buff(u, 0, 0, &[k], BuffDuration::Permanent);
                                    labels.push(k.info().label.to_string());
                                }
                            }
                        }
                        let uname = u.name.clone();
                        c.emit_pop(FxTarget::Ally, None, labels.join(" "), FxKind::Buff);
                        push_log(c, format!("{uname} gets {}", labels.join(", ")));
                    }
                }
            }
        }
        EffectDef::Daily => {
            let pool: Vec<&'static CardDef> = catalogue(run)
                .into_iter()
                .filter(|d| d.id != "daily_special")
                .collect();
            if !pool.is_empty() {
                let can_add = run
                    .combat
                    .as_ref()
                    .is_some_and(|c| c.hand.len() < MAX_HAND);
                if can_add {
                    let def = *rng.pick(&pool).unwrap();
                    let mut special = instantiate_card(def.id, &[]);
                    special.discount = 1;
                    if let Some(c) = run.combat.as_mut() {
                        c.hand.push(special);
                        c.emit_pop(
                            FxTarget::Player,
                            None,
                            format!("📋 {}", def.name),
                            FxKind::Coin,
                        );
                        push_log(c, format!("Today's special: {}", def.name));
                    }
                }
            }
        }
        EffectDef::Feta(val) => {
            if let Some(c) = run.combat.as_mut() {
                c.shield_left += val + ctx.bonus;
                let left = c.shield_left;
                c.emit_pop(
                    FxTarget::Player,
                    None,
                    format!("🥗 SHIELD {left}"),
                    FxKind::Buff,
                );
                push_log(
                    c,
                    format!("{name}: the next {left} damage to you this turn is prevented"),
                );
            }
        }
        EffectDef::Counter => {
            if let Some(TargetRef::Stack { sid }) = target_ref {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(pos) = c.stack.iter().position(|i| i.sid == *sid) {
                        let item = c.stack.remove(pos);
                        c.emit_pop(FxTarget::Boss, None, "COUNTERED!", FxKind::Buff);
                        push_log(c, format!("{name} counters {}!", item.name));
                    }
                }
            }
        }
        EffectDef::DamageBoss(val) => {
            deal_damage_to_boss(run, scale_dmg(val), name, false);
        }
        EffectDef::AoeMinions(val) => {
            let dmg = scale_dmg(val);
            let mut any = false;
            if let Some(c) = run.combat.as_mut() {
                if !c.boss_board.is_empty() {
                    for u in &mut c.boss_board {
                        u.hp -= dmg;
                    }
                    c.emit_pop(
                        FxTarget::Enemy,
                        None,
                        format!("🔥 -{dmg} ALL"),
                        FxKind::Dmg,
                    );
                    any = true;
                }
            }
            if any {
                clean_dead_units_rng(run, rng);
            }
        }
        EffectDef::DestroyTarget => {
            if let Some(TargetRef::EnemyCreature { uid }) = target_ref {
                let mut hit = false;
                if let Some(c) = run.combat.as_mut() {
                    if let Some(u) = c.boss_board.iter_mut().find(|x| x.uid == *uid) {
                        u.hp = 0;
                        let uname = u.name.clone();
                        let u_uid = u.uid.clone();
                        c.emit_pop(FxTarget::Enemy, Some(u_uid), "☠️ GONE", FxKind::Dmg);
                        push_log(c, format!("{name} destroys {uname}"));
                        hit = true;
                    }
                }
                if hit {
                    clean_dead_units_rng(run, rng);
                }
            }
        }
        EffectDef::DestroyFoes { count, draw } => {
            let doomed_count = if let Some(c) = run.combat.as_mut() {
                let mut indices: Vec<usize> = (0..c.boss_board.len()).collect();
                indices.sort_by(|&a, &b| c.boss_board[b].atk.cmp(&c.boss_board[a].atk));
                indices.truncate(count);
                let n = indices.len();
                for idx in indices {
                    c.boss_board[idx].hp = 0;
                }
                if n > 0 {
                    c.emit_pop(FxTarget::Enemy, None, format!("☠️ {n} GONE"), FxKind::Dmg);
                }
                n
            } else {
                0
            };
            if doomed_count > 0 {
                clean_dead_units_rng(run, rng);
                if draw && run.phase == RunPhase::Combat {
                    if let Some(c) = run.combat.as_mut() {
                        draw_cards(c, doomed_count, rng);
                    }
                }
            }
        }
        EffectDef::CatsHitBoss => {
            let cats: Vec<Unit> = run
                .combat
                .as_ref()
                .map(|c| c.player_board.clone())
                .unwrap_or_default();
            let mut total = 0;
            for u in &cats {
                if run.phase != RunPhase::Combat {
                    break;
                }
                let dmg = effective_creature_damage(u, Some(run), true);
                total += deal_damage_to_boss(run, dmg, "", false);
            }
            if let Some(c) = run.combat.as_mut() {
                let bname = c.boss_name.clone();
                push_log(c, format!("{name}: your cats hit {bname} for {total}"));
            }
        }
        EffectDef::TeamBuff { atk, hp, kw, until } => {
            if let Some(c) = run.combat.as_mut() {
                for u in &mut c.player_board {
                    add_buff(u, atk, hp, kw, until);
                }
                c.emit_pop(
                    FxTarget::Ally,
                    None,
                    format!("TEAM +{atk}/+{hp}"),
                    FxKind::Buff,
                );
            }
        }
        EffectDef::UntapBuff { atk, kw } => {
            if let Some(TargetRef::FriendlyCreature { uid }) = target_ref {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(u) = c.player_board.iter_mut().find(|x| x.uid == *uid) {
                        u.tapped = false;
                        add_buff(u, atk, 0, kw, BuffDuration::Eot);
                        let u_uid = u.uid.clone();
                        c.emit_pop(
                            FxTarget::Ally,
                            Some(u_uid),
                            format!("UNTAPPED +{atk}"),
                            FxKind::Buff,
                        );
                    }
                }
            }
        }
        EffectDef::RandomKeyword => {
            if let Some(TargetRef::FriendlyCreature { uid }) = target_ref {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(u) = c.player_board.iter_mut().find(|x| x.uid == *uid) {
                        let pool = [
                            Keyword::Flying,
                            Keyword::FirstStrike,
                            Keyword::Lifelink,
                            Keyword::Trample,
                            Keyword::Reach,
                            Keyword::Deathtouch,
                        ];
                        let options: Vec<Keyword> =
                            pool.into_iter().filter(|k| !u.kw.contains(k)).collect();
                        if let Some(&kw) = rng.pick(&options) {
                            add_buff(u, 0, 0, &[kw], BuffDuration::Permanent);
                            let uname = u.name.clone();
                            let u_uid = u.uid.clone();
                            c.emit_pop(
                                FxTarget::Ally,
                                Some(u_uid),
                                kw.info().label,
                                FxKind::Buff,
                            );
                            push_log(c, format!("{uname} gains {}", kw.info().label));
                        }
                    }
                }
            }
        }
        EffectDef::MegaSelf => {
            if let Some(uid) = ctx.unit_uid.as_deref() {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(u) = c.player_board.iter_mut().find(|x| x.uid == uid) {
                        add_buff(
                            u,
                            6,
                            6,
                            &[Keyword::Flying, Keyword::Trample, Keyword::Lifelink],
                            BuffDuration::Permanent,
                        );
                        let u_uid = u.uid.clone();
                        c.emit_pop(FxTarget::Ally, Some(u_uid), "MEGA!", FxKind::Buff);
                    }
                }
            }
        }
        EffectDef::Bite => {
            let src = ctx.unit_uid.as_deref().and_then(|uid| {
                run.combat
                    .as_ref()
                    .and_then(|c| c.player_board.iter().find(|x| x.uid == uid).cloned())
            });
            if let (Some(src_unit), Some(tref)) = (src, target_ref) {
                let is_boss = matches!(tref, TargetRef::Boss);
                let dmg = effective_creature_damage(&src_unit, Some(run), is_boss);
                if is_boss {
                    deal_damage_to_boss(run, dmg, name, false);
                } else if let TargetRef::EnemyCreature { uid } = tref {
                    let mut killed = false;
                    let mut hit = false;
                    if let Some(c) = run.combat.as_mut() {
                        if let Some(u) = c.boss_board.iter_mut().find(|x| x.uid == *uid) {
                            u.hp -= dmg;
                            let uname = u.name.clone();
                            let u_uid = u.uid.clone();
                            killed = u.hp <= 0;
                            c.emit_pop(
                                FxTarget::Enemy,
                                Some(u_uid),
                                format!("-{dmg}"),
                                FxKind::Dmg,
                            );
                            push_log(c, format!("{name} → {uname} −{dmg}"));
                            hit = true;
                        }
                        if killed {
                            if let Some(OnKillDef::GrowSelf { atk, hp }) = src_unit.on_kill {
                                if let Some(s) =
                                    c.player_board.iter_mut().find(|x| x.uid == src_unit.uid)
                                {
                                    add_buff(s, atk, hp, &[], BuffDuration::Permanent);
                                }
                            }
                        }
                    }
                    if hit {
                        clean_dead_units_rng(run, rng);
                    }
                }
            }
        }
        EffectDef::AoeAtk => {
            let dmg = ctx
                .unit_uid
                .as_deref()
                .and_then(|uid| {
                    run.combat
                        .as_ref()
                        .and_then(|c| c.player_board.iter().find(|x| x.uid == uid))
                })
                .map(|u| effective_creature_damage(u, Some(run), false))
                .unwrap_or(0);
            if dmg > 0 {
                if let Some(c) = run.combat.as_mut() {
                    for u in &mut c.boss_board {
                        u.hp -= dmg;
                    }
                    c.emit_pop(
                        FxTarget::Enemy,
                        None,
                        format!("🔥 -{dmg} ALL"),
                        FxKind::Dmg,
                    );
                }
                clean_dead_units_rng(run, rng);
                deal_damage_to_boss(run, dmg, name, false);
            }
        }
        EffectDef::FreezeTarget { turns } => {
            if let Some(TargetRef::EnemyCreature { uid }) = target_ref {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(u) = c.boss_board.iter_mut().find(|x| x.uid == *uid) {
                        u.frozen = u.frozen.max(turns.max(1));
                        u.tapped = true;
                        let u_uid = u.uid.clone();
                        c.emit_pop(FxTarget::Enemy, Some(u_uid), "🧊 FROZEN!", FxKind::Buff);
                    }
                }
            }
        }
        EffectDef::Animate { atk, hp, kw, perm } => {
            if let Some(w_uid) = ctx.walker_uid.as_deref() {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(w) = c.walkers.iter().find(|x| x.uid == w_uid).cloned() {
                        let already = c
                            .player_board
                            .iter()
                            .any(|x| x.walker_uid.as_deref() == Some(w.uid.as_str()));
                        if !already {
                            if c.player_board.len() >= MAX_BOARD {
                                push_log(c, format!("No room on the skillet for {}", w.name));
                                return;
                            }
                            let mut av = spawn_minion_token(
                                &w.name,
                                None,
                                &w.icon,
                                w.color,
                                atk,
                                hp,
                                kw,
                                Some(&w.card_id),
                                None,
                                true,
                            );
                            av.walker_uid = Some(w.uid.clone());
                            av.temp = !perm;
                            av.holo_mult = if w.holo_mult > 0.0 { w.holo_mult } else { 1.0 };
                            let av_uid = av.uid.clone();
                            c.player_board.push(av);
                            push_log(
                                c,
                                format!(
                                    "{} becomes a {atk}/{hp} cat{}",
                                    w.name,
                                    if perm {
                                        " for good"
                                    } else {
                                        " until end of turn"
                                    }
                                ),
                            );
                            c.emit_pop(
                                FxTarget::Ally,
                                Some(av_uid),
                                if perm { "MEGA!" } else { "AWAKE!" },
                                FxKind::Buff,
                            );
                        }
                    }
                }
            }
        }
        EffectDef::FreezeFoes { turns } => {
            if let Some(c) = run.combat.as_mut() {
                for u in &mut c.boss_board {
                    if u.dark.is_none() {
                        u.frozen = u.frozen.max(turns.max(1));
                    }
                }
                if !c.boss_board.is_empty() {
                    c.emit_pop(FxTarget::Enemy, None, "🧊 FROZEN!", FxKind::Buff);
                }
            }
        }
        EffectDef::Heal(val) => {
            heal_player(run, val + ctx.bonus);
        }
        EffectDef::AddCounter(val) => {
            if let Some(e_uid) = ctx.holder_enchant_uid.as_deref() {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(e) = c.enchants.iter_mut().find(|x| x.uid == e_uid) {
                        e.counters += val;
                    }
                }
            }
        }
        EffectDef::AddLoyalty(val) => {
            if let Some(c) = run.combat.as_mut() {
                for w in &mut c.walkers {
                    w.loyalty += val;
                }
                c.emit_pop(
                    FxTarget::Ally,
                    None,
                    format!("+{val} LOYALTY"),
                    FxKind::Buff,
                );
            }
        }
    }
}

pub fn apply_card_effect(
    run: &mut RunState,
    card_inst: &CardInst,
    stats: &ComputedCardStats,
    target_ref: Option<&TargetRef>,
    rng: &mut dyn Rng,
) {
    let def = stats.def;
    if !def.effects.is_empty() {
        let ctx = EffectCtx {
            name: def.name,
            bonus: stats.spell_bonus,
            mult: stats.holo_mult,
            unit_uid: None,
            walker_uid: None,
            holder_enchant_uid: None,
        };
        apply_effects(run, def.effects, &ctx, target_ref, rng);
    }
    if def.kind == CardKind::Spell {
        if card_inst.enhancements.contains(&EnhancementId::Charred) {
            deal_damage_to_boss(run, 2, "🔥 Foil", false);
        }
        if card_inst.enhancements.contains(&EnhancementId::Winged) {
            if let Some(c) = run.combat.as_mut() {
                draw_cards(c, 1, rng);
            }
        }
        if card_inst.enhancements.contains(&EnhancementId::GhostPepper) {
            heal_player(run, 3);
        }
    }
}

pub fn resolve_card_spell(
    run: &mut RunState,
    card_inst: &CardInst,
    stats: &ComputedCardStats,
    target_ref: Option<&TargetRef>,
    rng: &mut dyn Rng,
) {
    let (fx_target, fx_uid) = match target_ref {
        Some(TargetRef::Boss) => (FxTarget::Boss, None),
        Some(TargetRef::EnemyCreature { uid }) => (FxTarget::Enemy, Some(uid.clone())),
        Some(TargetRef::FriendlyCreature { uid }) => (FxTarget::Ally, Some(uid.clone())),
        _ => (FxTarget::Player, None),
    };
    let double_skillet = has_relic(run, "double_skillet");
    let mut casts = stats.trigger_count;
    let is_duel = run
        .combat
        .as_ref()
        .is_some_and(|c| c.kind == CombatKind::Duel);

    if let Some(c) = run.combat.as_mut() {
        c.emit_cast(fx_target, fx_uid, stats.def.color.info().glow);
        if stats.def.kind == CardKind::Spell && !is_duel {
            c.spells_cast_this_turn += 1;
            if c.spells_cast_this_turn == 1 && double_skillet {
                casts += 1;
                c.emit_pop(FxTarget::Ally, None, "🔥 2× SPELL!", FxKind::Coin);
            }
        }
    }
    for _ in 0..casts {
        if run.phase != RunPhase::Combat {
            break;
        }
        apply_card_effect(run, card_inst, stats, target_ref, rng);
    }
    if stats.def.kind == CardKind::Spell && !is_duel {
        fire_event(run, TriggerEvent::Spell, None, rng);
        if stats.def.instant {
            fire_event(run, TriggerEvent::Instant, None, rng);
        }
    }
}

// --- Playing Cards & Activating Abilities ------------------------------------

pub fn play_card(
    run: &mut RunState,
    card_uid: &str,
    target_ref: Option<TargetRef>,
    rng: &mut dyn Rng,
) -> PlayCardResult {
    play_card_inner(run, card_uid, target_ref, rng, None)
}

pub fn play_card_duel(
    run: &mut RunState,
    card_uid: &str,
    target_ref: Option<TargetRef>,
    rng: &mut dyn Rng,
) -> (PlayCardResult, Option<DeferredSpell>) {
    let mut queued: Option<DeferredSpell> = None;
    let res = play_card_inner(run, card_uid, target_ref, rng, Some(&mut queued));
    (res, queued)
}

fn play_card_inner(
    run: &mut RunState,
    card_uid: &str,
    mut target_ref: Option<TargetRef>,
    rng: &mut dyn Rng,
    mut defer_spell: Option<&mut Option<DeferredSpell>>,
) -> PlayCardResult {
    if run.phase != RunPhase::Combat || run.combat.is_none() {
        return PlayCardResult::err("Not your turn");
    }
    let Some(idx) = run
        .combat
        .as_ref()
        .unwrap()
        .hand
        .iter()
        .position(|x| x.uid == card_uid)
    else {
        return PlayCardResult::err("Card not in hand");
    };
    let card_inst = run.combat.as_ref().unwrap().hand[idx].clone();
    let stats = card_stats(&card_inst, Some(run));
    if let Some(why) = playability(run, &card_inst) {
        return PlayCardResult::err(why);
    }

    if stats.def.kind == CardKind::Curse {
        let cost = stats.cost.unwrap_or(0);
        let c = run.combat.as_mut().unwrap();
        spend_heat(c, cost, Some(stats.def));
        c.hand.remove(idx);
        c.cards_played_this_turn += 1;
        c.emit_play(&card_inst.id, Vec::new());
        push_log(c, format!("Put out the {}", stats.def.name));
        return PlayCardResult::ok();
    }

    if stats.def.kind == CardKind::Mana {
        let c = run.combat.as_mut().unwrap();
        c.hand.remove(idx);
        c.pantry_row.push(card_inst.id.clone());
        note_heat_boost(c);
        gain_heat(c, 1, 1, Some(stats.def.color));
        let heat = c.heat;
        let max_heat = c.max_heat;
        c.emit_play(&card_inst.id, Vec::new());
        c.emit_pop(FxTarget::Player, None, "+1 MAX 🔥", FxKind::Buff);
        push_log(
            c,
            format!("Stocked {}: {heat}/{max_heat} 🔥", stats.def.name),
        );
        let mut res = PlayCardResult::ok();
        res.pantry = true;
        return res;
    }

    if stats.def.kind == CardKind::Enchant {
        let cost = stats.cost.unwrap_or(0);
        let c = run.combat.as_mut().unwrap();
        spend_heat(c, cost, Some(stats.def));
        c.hand.remove(idx);
        c.cards_played_this_turn += 1;
        c.enchants.push(EnchantUnit {
            uid: make_uid("e"),
            card_uid: Some(card_inst.uid.clone()),
            card_id: card_inst.id.clone(),
            name: stats.def.name.to_string(),
            icon: stats.def.icon.to_string(),
            color: stats.def.color,
            counters: 0,
            used_turn: 0,
            is_enchant: true,
        });
        c.emit_play(&card_inst.id, Vec::new());
        push_log(c, format!("Cast {}", stats.def.name));
        let mut res = PlayCardResult::ok();
        res.enchant = true;
        return res;
    }

    if stats.def.kind == CardKind::Walker {
        let cost = stats.cost.unwrap_or(0);
        let c = run.combat.as_mut().unwrap();
        spend_heat(c, cost, Some(stats.def));
        c.hand.remove(idx);
        c.cards_played_this_turn += 1;
        let w = WalkerUnit {
            uid: make_uid("w"),
            card_uid: Some(card_inst.uid.clone()),
            card_id: card_inst.id.clone(),
            name: stats.def.name.to_string(),
            icon: stats.def.icon.to_string(),
            color: stats.def.color,
            loyalty: stats.def.loyalty.unwrap_or(0),
            loyalty_uses: 0,
            loyalty_turn: 0,
            holo_mult: stats.holo_mult,
            is_walker: true,
        };
        let w_uid = w.uid.clone();
        let w_loyalty = w.loyalty;
        c.walkers.push(w);
        if c.kind == CombatKind::Duel {
            c.duel_cards.insert(w_uid.clone(), card_inst.clone());
        }
        c.emit_play(&card_inst.id, card_inst.enhancements.clone());
        c.emit_cast(FxTarget::Ally, Some(w_uid), stats.def.color.info().glow);
        push_log(
            c,
            format!("{} arrives with {w_loyalty} Loyalty", stats.def.name),
        );
        let mut res = PlayCardResult::ok();
        res.walker = true;
        return res;
    }

    // Target validation
    {
        let c = run.combat.as_ref().unwrap();
        match stats.def.target {
            TargetKind::FriendlyCreature => {
                let valid = matches!(
                    target_ref.as_ref(),
                    Some(TargetRef::FriendlyCreature { uid }) if c.player_board.iter().any(|u| u.uid == *uid)
                );
                if !valid {
                    return PlayCardResult::err("Tap one of your cats");
                }
            }
            TargetKind::EnemyCreature => {
                let valid = matches!(
                    target_ref.as_ref(),
                    Some(TargetRef::EnemyCreature { uid }) if c.boss_board.iter().any(|u| u.uid == *uid)
                );
                if !valid {
                    return PlayCardResult::err("Tap an enemy minion");
                }
            }
            TargetKind::AnyEnemy => {
                let valid = match target_ref.as_ref() {
                    Some(TargetRef::Boss) => true,
                    Some(TargetRef::EnemyCreature { uid }) => {
                        c.boss_board.iter().any(|u| u.uid == *uid)
                    }
                    _ => false,
                };
                if !valid {
                    return PlayCardResult::err("Tap the Boss or an enemy minion");
                }
            }
            TargetKind::StackSpell => {
                let spells = boss_spells_on_stack(c);
                let Some(top) = spells.last() else {
                    return PlayCardResult::err("No spell to counter");
                };
                target_ref = Some(TargetRef::Stack {
                    sid: top.sid.clone(),
                });
            }
            TargetKind::None => {}
        }
    }

    // Pay cost and move card out of hand
    let cost = stats.cost.unwrap_or(0);
    {
        let c = run.combat.as_mut().unwrap();
        spend_heat(c, cost, Some(stats.def));
        c.hand.remove(idx);
        if defer_spell.is_none() {
            c.discard_pile.push(card_inst.clone());
        }
        c.cards_played_this_turn += 1;
        c.emit_play(&card_inst.id, card_inst.enhancements.clone());
        if c.sub_phase != SubPhase::Player {
            push_log(c, format!("You respond with {}", stats.def.name));
        }
    }

    if stats.coin_on_play > 0 {
        run.coins += stats.coin_on_play;
        if let Some(c) = run.combat.as_mut() {
            c.emit_pop(
                FxTarget::Player,
                None,
                format!("+{} 🪙", stats.coin_on_play),
                FxKind::Coin,
            );
        }
    }

    if stats.def.kind == CardKind::Creature {
        let mut unit = spawn_unit_from_card(&card_inst, run);
        let has_litter = has_relic(run, "litter_mult");
        let unit_uid = unit.uid.clone();
        let unit_name = unit.name.clone();
        {
            let c = run.combat.as_mut().unwrap();
            if has_litter && !c.player_board.is_empty() {
                unit.atk += c.player_board.len() as i32;
            }
            c.player_board.push(unit);
            if c.kind == CombatKind::Duel {
                c.duel_cards.insert(unit_uid.clone(), card_inst.clone());
            }
            push_log(c, format!("Summoned {unit_name}"));
        }
        fire_event(run, TriggerEvent::CatEnters, Some(&unit_uid), rng);
        if let Some(c) = run.combat.as_mut() {
            c.emit_cast(FxTarget::Ally, Some(unit_uid), stats.def.color.info().glow);
        }

        if let Some(etb) = stats.def.etb {
            for t in 0..stats.trigger_count {
                match etb {
                    EtbDef::DmgBoss(val) => {
                        let dmg = ((val as f64) * stats.holo_mult).ceil() as i32;
                        deal_damage_to_boss(run, dmg, &unit_name, false);
                    }
                    EtbDef::Heal(val) => {
                        heal_player(run, val);
                    }
                    EtbDef::Ramp(val) => {
                        if let Some(c) = run.combat.as_mut() {
                            gain_heat(c, val, val, None);
                            if t == 0 {
                                note_heat_boost(c);
                            }
                            c.emit_pop(FxTarget::Player, None, "+1 MAX 🔥", FxKind::Buff);
                        }
                    }
                    EtbDef::Draw(val) => {
                        if let Some(c) = run.combat.as_mut() {
                            draw_cards(c, val, rng);
                        }
                    }
                    EtbDef::FreezeRandom => {
                        if let Some(c) = run.combat.as_mut() {
                            if !c.boss_board.is_empty() {
                                let i = rng.gen_index(c.boss_board.len());
                                c.boss_board[i].frozen = c.boss_board[i].frozen.max(1);
                                c.emit_pop(FxTarget::Enemy, None, "🧊 FROZEN", FxKind::Buff);
                            }
                        }
                    }
                    EtbDef::ReturnDiscard => {
                        if let Some(c) = run.combat.as_mut() {
                            let pool_indices: Vec<usize> = c
                                .discard_pile
                                .iter()
                                .enumerate()
                                .filter(|(_, d)| d.uid != card_inst.uid && !is_curse(d))
                                .map(|(i, _)| i)
                                .collect();
                            if !pool_indices.is_empty() && c.hand.len() < MAX_HAND {
                                let chosen_idx = pool_indices[rng.gen_index(pool_indices.len())];
                                let mut chosen = c.discard_pile.remove(chosen_idx);
                                if !chosen.enhancements.contains(&EnhancementId::Golden) {
                                    chosen.enhancements.push(EnhancementId::Golden);
                                }
                                c.hand.push(chosen);
                                c.emit_pop(
                                    FxTarget::Player,
                                    None,
                                    "💀 REVIVED!",
                                    FxKind::Coin,
                                );
                            }
                        }
                    }
                }
            }
        }
    } else if let Some(slot) = defer_spell.as_mut() {
        if stats.def.kind == CardKind::Spell {
            if let Some(c) = run.combat.as_mut() {
                c.spells_cast_this_turn += 1;
            }
            fire_event(run, TriggerEvent::Spell, None, rng);
            if stats.def.instant {
                fire_event(run, TriggerEvent::Instant, None, rng);
            }
        }
        **slot = Some(DeferredSpell {
            card: card_inst.clone(),
            stats: stats.clone(),
            target: target_ref,
        });
    } else {
        resolve_card_spell(run, &card_inst, &stats, target_ref.as_ref(), rng);
    }

    if stats.def.color == Color::Mozzarella && has_relic(run, "stretchy_cheese") {
        heal_player(run, 2);
        if let Some(c) = run.combat.as_mut() {
            if !c.player_board.is_empty() {
                let idx = rng.gen_index(c.player_board.len());
                c.player_board[idx].hp += 2;
                c.player_board[idx].max_hp += 2;
            }
        }
    }
    let cards_played = run
        .combat
        .as_ref()
        .map(|c| c.cards_played_this_turn)
        .unwrap_or(0);
    if cards_played == 3 && has_relic(run, "full_pie") {
        if let Some(c) = run.combat.as_mut() {
            for u in &mut c.player_board {
                u.atk += 2;
                u.hp += 1;
                u.max_hp += 1;
            }
            c.emit_pop(FxTarget::Ally, None, "🍕 FULL PIE +2/+1!", FxKind::Coin);
        }
    }

    check_combat_end(run);
    PlayCardResult::ok()
}

pub fn activate_ability(
    run: &mut RunState,
    holder_uid: &str,
    mut target_ref: Option<TargetRef>,
    rng: &mut dyn Rng,
) -> SimpleResult {
    let Some(c) = run.combat.as_ref() else {
        return SimpleResult::err("Not on the table");
    };
    let (is_enchant, ab, holder_name, holder_color, holder_mult): (
        bool,
        AbilityDef,
        String,
        Color,
        f64,
    ) = if let Some(u) = c.player_board.iter().find(|x| x.uid == holder_uid) {
        if let Some(prob) = ability_problem(run, AbilityHolder::Unit(u)) {
            return SimpleResult::err(prob);
        }
        let ab = ability_of_unit(u).unwrap();
        (false, ab, u.name.clone(), u.color, u.holo_mult)
    } else if let Some(e) = c.enchants.iter().find(|x| x.uid == holder_uid) {
        if let Some(prob) = ability_problem(run, AbilityHolder::Enchant(e)) {
            return SimpleResult::err(prob);
        }
        let ab = ability_of_enchant(&e.card_id).unwrap();
        (true, ab, e.name.clone(), e.color, 1.0)
    } else {
        return SimpleResult::err("Not on the table");
    };

    if ab.target == TargetKind::FriendlyCreature || ab.sacrifice == SacrificeKind::Target {
        let valid = matches!(
            target_ref.as_ref(),
            Some(TargetRef::FriendlyCreature { uid }) if c.player_board.iter().any(|x| x.uid == *uid)
        );
        if !valid {
            return SimpleResult::err("Tap one of your cats");
        }
    }
    if ab.target == TargetKind::EnemyCreature {
        let valid = matches!(
            target_ref.as_ref(),
            Some(TargetRef::EnemyCreature { uid }) if c.boss_board.iter().any(|x| x.uid == *uid)
        );
        if !valid {
            return SimpleResult::err("Tap an enemy minion");
        }
    }
    if ab.target == TargetKind::AnyEnemy {
        let valid = match target_ref.as_ref() {
            Some(TargetRef::Boss) => true,
            Some(TargetRef::EnemyCreature { uid }) => c.boss_board.iter().any(|x| x.uid == *uid),
            _ => false,
        };
        if !valid {
            return SimpleResult::err("Tap the Boss or an enemy minion");
        }
    }

    {
        let c = run.combat.as_mut().unwrap();
        spend_heat(c, ab.cost, None);
        let turn_id = c.turn_id;
        if is_enchant {
            if let Some(e) = c.enchants.iter_mut().find(|x| x.uid == holder_uid) {
                if ab.once {
                    e.used_turn = turn_id;
                }
                if ab.counters > 0 {
                    e.counters -= ab.counters;
                }
            }
        } else if let Some(u) = c.player_board.iter_mut().find(|x| x.uid == holder_uid) {
            if ab.tap {
                u.tapped = true;
            }
            if ab.once {
                u.used_turn = turn_id;
            }
        }
        push_log(c, format!("{holder_name}: {}", ab.name));
        c.emit_cast(
            if is_enchant {
                FxTarget::Player
            } else {
                FxTarget::Ally
            },
            Some(holder_uid.to_string()),
            holder_color.info().glow,
        );
    }

    match ab.sacrifice {
        SacrificeKind::Target => {
            if let Some(TargetRef::FriendlyCreature { uid }) = target_ref.as_ref() {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(u) = c.player_board.iter_mut().find(|x| x.uid == *uid) {
                        u.hp = 0;
                    }
                }
                clean_dead_units_rng(run, rng);
                target_ref = None;
            }
        }
        SacrificeKind::SelfUnit => {
            if let Some(c) = run.combat.as_mut() {
                if let Some(u) = c.player_board.iter_mut().find(|x| x.uid == holder_uid) {
                    u.hp = 0;
                }
            }
            clean_dead_units_rng(run, rng);
        }
        SacrificeKind::None => {}
    }

    if run.phase == RunPhase::Combat {
        let ctx = EffectCtx {
            name: ab.name,
            bonus: 0,
            mult: if holder_mult > 0.0 { holder_mult } else { 1.0 },
            unit_uid: if is_enchant {
                None
            } else {
                Some(holder_uid.to_string())
            },
            walker_uid: None,
            holder_enchant_uid: if is_enchant {
                Some(holder_uid.to_string())
            } else {
                None
            },
        };
        apply_effects(run, ab.effects, &ctx, target_ref.as_ref(), rng);
    }
    check_combat_end(run);
    SimpleResult::ok()
}

pub fn activate_loyalty(
    run: &mut RunState,
    walker_uid: &str,
    idx: usize,
    target_ref: Option<TargetRef>,
    rng: &mut dyn Rng,
) -> SimpleResult {
    let Some(c) = run.combat.as_ref() else {
        return SimpleResult::err("Not on the table");
    };
    let Some(w) = c.walkers.iter().find(|x| x.uid == walker_uid).cloned() else {
        return SimpleResult::err("Not on the table");
    };
    if let Some(prob) = loyalty_problem(run, &w, idx) {
        return SimpleResult::err(prob);
    }
    let ab = walker_def_from_unit(&w).unwrap().loyalty_abilities[idx];

    if ab.target == TargetKind::FriendlyCreature {
        let valid = matches!(
            target_ref.as_ref(),
            Some(TargetRef::FriendlyCreature { uid }) if c.player_board.iter().any(|x| x.uid == *uid)
        );
        if !valid {
            return SimpleResult::err("Tap one of your cats");
        }
    }
    if ab.target == TargetKind::EnemyCreature {
        let valid = matches!(
            target_ref.as_ref(),
            Some(TargetRef::EnemyCreature { uid }) if c.boss_board.iter().any(|x| x.uid == *uid)
        );
        if !valid {
            return SimpleResult::err("Tap an enemy minion");
        }
    }
    if ab.target == TargetKind::AnyEnemy {
        let valid = match target_ref.as_ref() {
            Some(TargetRef::Boss) => true,
            Some(TargetRef::EnemyCreature { uid }) => c.boss_board.iter().any(|x| x.uid == *uid),
            _ => false,
        };
        if !valid {
            return SimpleResult::err("Tap the Boss or an enemy minion");
        }
    }

    {
        let c = run.combat.as_mut().unwrap();
        let turn_id = c.turn_id;
        if let Some(wm) = c.walkers.iter_mut().find(|x| x.uid == walker_uid) {
            if wm.loyalty_turn != turn_id {
                wm.loyalty_turn = turn_id;
                wm.loyalty_uses = 0;
            }
            wm.loyalty_uses += 1;
            wm.loyalty += ab.delta;
        }
        let sign = if ab.delta > 0 { "+" } else { "" };
        push_log(c, format!("{}: {} ({sign}{})", w.name, ab.name, ab.delta));
        c.emit_cast(
            FxTarget::Ally,
            Some(w.uid.clone()),
            w.color.info().glow,
        );
    }

    let ctx = EffectCtx {
        name: ab.name,
        bonus: 0,
        mult: if w.holo_mult > 0.0 { w.holo_mult } else { 1.0 },
        unit_uid: None,
        walker_uid: Some(w.uid.clone()),
        holder_enchant_uid: None,
    };
    apply_effects(run, ab.effects, &ctx, target_ref.as_ref(), rng);
    clean_walkers_rng(run, rng);
    check_combat_end(run);
    SimpleResult::ok()
}

// --- Combat Clash, Direct Attacks, Declare Attackers & Reaction Step ---------

pub fn can_attack_target(combat: &CombatState, attacker: &Unit, target_ref: &TargetRef) -> bool {
    if attacker.sick || attacker.tapped || attacker.frozen > 0 || attacker.atk <= 0 {
        return false;
    }
    if let TargetRef::EnemyCreature { uid } = target_ref {
        if combat
            .boss_board
            .iter()
            .any(|u| u.dark.is_some() && u.uid == *uid)
        {
            return true;
        }
    }
    let attacker_flies = attacker.kw.contains(&Keyword::Flying);
    let blocking_defenders: Vec<&Unit> = combat
        .boss_board
        .iter()
        .filter(|u| {
            u.kw.contains(&Keyword::Defender)
                && (!attacker_flies
                    || u.kw.contains(&Keyword::Flying)
                    || u.kw.contains(&Keyword::Reach))
        })
        .collect();
    if !blocking_defenders.is_empty() {
        return matches!(
            target_ref,
            TargetRef::EnemyCreature { uid } if blocking_defenders.iter().any(|u| u.uid == *uid)
        );
    }
    match target_ref {
        TargetRef::Boss => true,
        TargetRef::EnemyCreature { uid } => combat.boss_board.iter().any(|u| u.uid == *uid),
        _ => false,
    }
}

pub fn damage_duel_walker(
    run: &mut RunState,
    rival: &mut RunState,
    walker_uid: &str,
    amount: i32,
) -> i32 {
    let Some(enemy) = rival.combat.as_mut() else {
        return 0;
    };
    let Some(w) = enemy.walkers.iter_mut().find(|u| u.uid == walker_uid) else {
        return 0;
    };
    w.loyalty -= amount;
    if w.loyalty <= 0 {
        move_duel_card(enemy, walker_uid, false);
        enemy.walkers.retain(|u| u.uid != walker_uid);
        if let Some(c) = run.combat.as_mut() {
            c.boss_board
                .retain(|u| u.walker_uid.as_deref() != Some(walker_uid));
        }
    }
    amount
}

pub fn resolve_creature_clash(
    run: &mut RunState,
    attacker_uid: &str,
    defender_uid: &str,
    attacker_is_player: bool,
) {
    resolve_creature_clash_duel(run, None, attacker_uid, defender_uid, attacker_is_player, None);
}

pub fn resolve_creature_clash_duel(
    run: &mut RunState,
    mut duel_rival: Option<&mut RunState>,
    attacker_uid: &str,
    defender_uid: &str,
    attacker_is_player: bool,
    walker_target: Option<&str>,
) {
    let (attacker, defender) = {
        let Some(c) = run.combat.as_ref() else {
            return;
        };
        let atk_board = if attacker_is_player {
            &c.player_board
        } else {
            &c.boss_board
        };
        let def_board = if attacker_is_player {
            &c.boss_board
        } else {
            &c.player_board
        };
        let Some(a) = atk_board.iter().find(|u| u.uid == attacker_uid).cloned() else {
            return;
        };
        let Some(d) = def_board.iter().find(|u| u.uid == defender_uid).cloned() else {
            return;
        };
        (a, d)
    };

    let atk_dmg = if attacker_is_player {
        effective_creature_damage(&attacker, Some(run), false)
    } else {
        attacker.atk.max(0)
    };
    let def_dmg = if !attacker_is_player {
        effective_creature_damage(&defender, Some(run), false)
    } else if let Some(rival) = duel_rival.as_deref() {
        effective_creature_damage_with_board(&defender, Some(rival), false, true)
    } else {
        defender.atk.max(0)
    };

    let atk_fs = attacker.kw.contains(&Keyword::FirstStrike);
    let def_fs = defender.kw.contains(&Keyword::FirstStrike);
    let atk_dt = attacker.kw.contains(&Keyword::Deathtouch);
    let def_dt = defender.kw.contains(&Keyword::Deathtouch);
    let atk_ll = attacker.kw.contains(&Keyword::Lifelink);
    let def_ll = defender.kw.contains(&Keyword::Lifelink);
    let atk_trample = attacker.kw.contains(&Keyword::Trample);

    if let Some(c) = run.combat.as_mut() {
        c.emit_strike(&attacker.uid, &defender.uid);
    }

    let mut atk_hp = attacker.hp;
    let mut def_hp = defender.hp;
    let mut player_heal = 0i32;
    let mut boss_heal = 0i32;
    let mut trample_overflow = 0i32;

    let mut apply_hit =
        |dst_hp: &mut i32, dmg: i32, is_dt: bool, is_ll: bool, src_is_player: bool| -> i32 {
            if dmg <= 0 {
                return 0;
            }
            let before_hp = *dst_hp;
            *dst_hp -= if is_dt { dmg.max(*dst_hp) } else { dmg };
            if src_is_player && dmg > run.max_hit {
                run.max_hit = dmg;
            }
            if is_ll {
                if src_is_player {
                    player_heal += dmg;
                } else {
                    boss_heal += dmg;
                }
            }
            (dmg - before_hp.max(0)).max(0)
        };

    if atk_fs && !def_fs {
        trample_overflow = apply_hit(&mut def_hp, atk_dmg, atk_dt, atk_ll, attacker_is_player);
        if def_hp > 0 {
            apply_hit(&mut atk_hp, def_dmg, def_dt, def_ll, !attacker_is_player);
        }
    } else if def_fs && !atk_fs {
        apply_hit(&mut atk_hp, def_dmg, def_dt, def_ll, !attacker_is_player);
        if atk_hp > 0 {
            trample_overflow = apply_hit(&mut def_hp, atk_dmg, atk_dt, atk_ll, attacker_is_player);
        }
    } else {
        trample_overflow = apply_hit(&mut def_hp, atk_dmg, atk_dt, atk_ll, attacker_is_player);
        apply_hit(&mut atk_hp, def_dmg, def_dt, def_ll, !attacker_is_player);
    }

    // Write HP back to the board
    if let Some(c) = run.combat.as_mut() {
        if boss_heal > 0 {
            c.boss_hp = (c.boss_hp + boss_heal).min(c.boss_max_hp);
        }
        if attacker_is_player {
            if let Some(u) = c.player_board.iter_mut().find(|u| u.uid == attacker_uid) {
                u.hp = atk_hp;
                if def_hp <= 0 {
                    if let Some(OnKillDef::GrowSelf { atk, hp }) = u.on_kill {
                        u.atk += atk;
                        u.hp += hp;
                        u.max_hp += hp;
                    }
                }
            }
            if let Some(u) = c.boss_board.iter_mut().find(|u| u.uid == defender_uid) {
                u.hp = def_hp;
            }
        } else {
            if let Some(u) = c.boss_board.iter_mut().find(|u| u.uid == attacker_uid) {
                u.hp = atk_hp;
            }
            if let Some(u) = c.player_board.iter_mut().find(|u| u.uid == defender_uid) {
                u.hp = def_hp;
            }
        }
        c.emit_pop(
            if attacker_is_player {
                FxTarget::Enemy
            } else {
                FxTarget::Ally
            },
            Some(defender.uid.clone()),
            format!("⚔️ -{atk_dmg}"),
            FxKind::Dmg,
        );
    }

    if player_heal > 0 {
        heal_player(run, player_heal);
    }

    if atk_trample && trample_overflow > 0 && def_hp <= 0 {
        if let (Some(w_uid), Some(rival)) = (walker_target, duel_rival.as_deref_mut()) {
            damage_duel_walker(run, rival, w_uid, trample_overflow);
        } else if attacker_is_player {
            deal_damage_to_boss(
                run,
                trample_overflow,
                &format!("{} Trample", attacker.name),
                true,
            );
        } else {
            deal_damage_to_player(
                run,
                trample_overflow,
                &format!("{} Trample", attacker.name),
            );
        }
    }

    clean_dead_units(run);
}

pub fn fire_attack_trigger(run: &mut RunState, attacker_uid: &str, rng: &mut dyn Rng) {
    fire_event(run, TriggerEvent::Attack, Some(attacker_uid), rng);
    let attacker = run.combat.as_ref().and_then(|c| {
        c.player_board
            .iter()
            .find(|u| u.uid == attacker_uid)
            .cloned()
    });
    let Some(att) = attacker else {
        return;
    };
    let Some(oa) = att.on_attack else {
        return;
    };
    let times = att.trigger_count.max(1);
    let mult = if att.holo_mult > 0.0 {
        att.holo_mult
    } else {
        1.0
    };
    for _ in 0..times {
        match oa {
            OnAttackDef::GrowSelf { atk, hp } => {
                if let Some(c) = run.combat.as_mut() {
                    if let Some(u) = c.player_board.iter_mut().find(|x| x.uid == attacker_uid) {
                        u.atk += atk;
                        u.hp += hp;
                        u.max_hp += hp;
                    }
                }
            }
            OnAttackDef::Coins { val } => {
                run.coins += val;
                if let Some(c) = run.combat.as_mut() {
                    c.emit_pop(
                        FxTarget::Player,
                        None,
                        format!("+{val} 🪙"),
                        FxKind::Coin,
                    );
                }
            }
            OnAttackDef::AoeEnemy { val } => {
                let dmg = ((val as f64) * mult).ceil() as i32;
                if let Some(c) = run.combat.as_mut() {
                    for foe in &mut c.boss_board {
                        foe.hp -= dmg;
                    }
                    c.emit_pop(
                        FxTarget::Enemy,
                        None,
                        format!("🔥 -{dmg} ALL"),
                        FxKind::Dmg,
                    );
                }
                clean_dead_units_rng(run, rng);
            }
            OnAttackDef::PingBoss { val } => {
                let dmg = ((val as f64) * mult).ceil() as i32;
                deal_damage_to_boss(run, dmg, &att.name, false);
            }
        }
    }
}

pub fn attack_with_creature(
    run: &mut RunState,
    attacker_uid: &str,
    target_ref: &TargetRef,
) -> SimpleResult {
    let mut sys = SystemRng;
    attack_with_creature_rng(run, attacker_uid, target_ref, &mut sys)
}

pub fn attack_with_creature_rng(
    run: &mut RunState,
    attacker_uid: &str,
    target_ref: &TargetRef,
    rng: &mut dyn Rng,
) -> SimpleResult {
    if run.phase != RunPhase::Combat {
        return SimpleResult::err("Not in combat");
    }
    let Some(c) = run.combat.as_ref() else {
        return SimpleResult::err("Not in combat");
    };
    if c.sub_phase != SubPhase::Player {
        return SimpleResult::err("Not your turn");
    }
    let Some(attacker) = c.player_board.iter().find(|u| u.uid == attacker_uid) else {
        return SimpleResult::err("Guarded by a Defender!");
    };
    if !can_attack_target(c, attacker, target_ref) {
        return SimpleResult::err("Guarded by a Defender!");
    }

    if let Some(c) = run.combat.as_mut() {
        if let Some(u) = c.player_board.iter_mut().find(|u| u.uid == attacker_uid) {
            u.tapped = true;
        }
    }
    fire_attack_trigger(run, attacker_uid, rng);

    match target_ref {
        TargetRef::Boss => {
            let att = run.combat.as_ref().and_then(|c| {
                c.player_board
                    .iter()
                    .find(|u| u.uid == attacker_uid)
                    .cloned()
            });
            if let Some(a) = att {
                if let Some(c) = run.combat.as_mut() {
                    c.emit_strike(&a.uid, "boss");
                }
                let dmg = effective_creature_damage(&a, Some(run), true);
                let dealt = deal_damage_to_boss(run, dmg, &a.name, true);
                if dealt > 0 && a.kw.contains(&Keyword::Lifelink) {
                    heal_player(run, dealt);
                }
            }
        }
        TargetRef::EnemyCreature { uid } => {
            let exists = run
                .combat
                .as_ref()
                .is_some_and(|c| c.boss_board.iter().any(|u| u.uid == *uid));
            if exists {
                resolve_creature_clash(run, attacker_uid, uid, true);
            }
        }
        _ => {}
    }

    check_combat_end(run);
    SimpleResult::ok()
}

pub fn is_ready_attacker(u: &Unit) -> bool {
    !u.sick && !u.tapped && u.frozen <= 0 && u.atk > 0
}

pub fn toggle_declared_attacker(run: &mut RunState, attacker_uid: &str) -> bool {
    if run.phase != RunPhase::Combat {
        return false;
    }
    let Some(c) = run.combat.as_mut() else {
        return false;
    };
    if c.sub_phase != SubPhase::Player {
        return false;
    }
    if let Some(idx) = c
        .declared_attackers
        .iter()
        .position(|uid| uid == attacker_uid)
    {
        c.declared_attackers.remove(idx);
        c.declared_targets.remove(attacker_uid);
        return true;
    }
    let ready = c
        .player_board
        .iter()
        .find(|u| u.uid == attacker_uid)
        .is_some_and(is_ready_attacker);
    if !ready {
        return false;
    }
    c.declared_attackers.push(attacker_uid.to_string());
    true
}

pub fn declare_all_attackers(run: &mut RunState) -> usize {
    if run.phase != RunPhase::Combat {
        return 0;
    }
    let Some(c) = run.combat.as_mut() else {
        return 0;
    };
    if c.sub_phase != SubPhase::Player {
        return 0;
    }
    c.declared_attackers = c
        .player_board
        .iter()
        .filter(|u| is_ready_attacker(u))
        .map(|u| u.uid.clone())
        .collect();
    c.declared_attackers.len()
}

pub fn set_attack_target(run: &mut RunState, target_uid: Option<&str>) -> bool {
    if run.phase != RunPhase::Combat {
        return false;
    }
    let Some(c) = run.combat.as_mut() else {
        return false;
    };
    if c.sub_phase != SubPhase::Player || c.declared_attackers.is_empty() {
        return false;
    }
    if let Some(t_uid) = target_uid {
        if !c
            .boss_board
            .iter()
            .any(|u| u.dark.is_some() && u.uid == t_uid)
        {
            return false;
        }
    }
    let declared = c.declared_attackers.clone();
    for uid in declared {
        if let Some(t_uid) = target_uid {
            c.declared_targets.insert(uid, t_uid.to_string());
        } else {
            c.declared_targets.remove(&uid);
        }
    }
    true
}

pub fn choose_boss_blockers(run: &RunState, attacker_uids: &[String]) -> Vec<AttackPairing> {
    let Some(c) = run.combat.as_ref() else {
        return Vec::new();
    };
    let mut used_blockers: HashSet<String> = HashSet::new();
    let mut attackers: Vec<&Unit> = attacker_uids
        .iter()
        .filter_map(|uid| c.player_board.iter().find(|u| u.uid == *uid))
        .collect();

    attackers.sort_by(|a, b| {
        let da = effective_creature_damage(a, Some(run), true)
            + if a.kw.contains(&Keyword::Trample) { 1 } else { 0 };
        let db = effective_creature_damage(b, Some(run), true)
            + if b.kw.contains(&Keyword::Trample) { 1 } else { 0 };
        db.cmp(&da)
    });

    let mut map: HashMap<String, Option<String>> = HashMap::new();
    let mut incoming_unblocked: i32 = attackers
        .iter()
        .map(|u| effective_creature_damage(u, Some(run), true))
        .sum();

    for atk in attackers {
        let atk_dmg = effective_creature_damage(atk, Some(run), false);
        let boss_dmg = effective_creature_damage(atk, Some(run), true);
        let must_protect_boss = incoming_unblocked >= c.boss_hp || c.boss_hp <= 12;

        let mut best: Option<&Unit> = None;
        let mut best_score = f64::NEG_INFINITY;

        for blk in &c.boss_board {
            if used_blockers.contains(&blk.uid) || blk.hp <= 0 || !can_block_attacker(atk, blk) {
                continue;
            }
            let blk_kills_atk = blk.kw.contains(&Keyword::Deathtouch) || blk.atk >= atk.hp;
            let atk_kills_blk = atk.kw.contains(&Keyword::Deathtouch) || atk_dmg >= blk.hp;
            let blk_first_kills = blk.kw.contains(&Keyword::FirstStrike)
                && !atk.kw.contains(&Keyword::FirstStrike)
                && blk_kills_atk;
            let atk_first_kills = atk.kw.contains(&Keyword::FirstStrike)
                && !blk.kw.contains(&Keyword::FirstStrike)
                && atk_kills_blk;

            let survives = blk_first_kills || !atk_kills_blk;
            let kills = !atk_first_kills && blk_kills_atk;

            let mut score = 0.0_f64;
            if blk.kw.contains(&Keyword::Defender) {
                score += 45.0;
            }
            if kills && survives {
                score += 50.0;
            } else if kills {
                score += 28.0;
            } else if survives {
                score += 18.0;
            } else if must_protect_boss || boss_dmg >= 4 {
                score += 12.0 + (boss_dmg as f64);
            } else {
                score -= 5.0;
            }
            score += (blk.hp as f64) * 0.5 - (blk.atk as f64) * 0.3;

            if score > best_score {
                best_score = score;
                best = Some(blk);
            }
        }

        if let Some(chosen) = best {
            if best_score > 0.0 {
                used_blockers.insert(chosen.uid.clone());
                map.insert(atk.uid.clone(), Some(chosen.uid.clone()));
                incoming_unblocked -= boss_dmg;
            } else {
                map.insert(atk.uid.clone(), None);
            }
        } else {
            map.insert(atk.uid.clone(), None);
        }
    }

    attacker_uids
        .iter()
        .filter(|uid| c.player_board.iter().any(|u| u.uid == **uid))
        .map(|uid| AttackPairing {
            attacker_uid: uid.clone(),
            blocker_uid: map.get(uid).cloned().flatten(),
            target_uid: None,
        })
        .collect()
}

pub fn tap_and_trigger(run: &mut RunState, attacker_uids: &[String], rng: &mut dyn Rng) {
    for uid in attacker_uids {
        if run.phase != RunPhase::Combat {
            break;
        }
        let exists = run.combat.as_mut().is_some_and(|c| {
            if let Some(u) = c.player_board.iter_mut().find(|u| u.uid == *uid) {
                u.tapped = true;
                true
            } else {
                false
            }
        });
        if exists {
            fire_attack_trigger(run, uid, rng);
        }
    }
}

pub fn commit_attackers(run: &mut RunState, auto_resolve_if_idle: bool) -> CommitResult {
    let mut sys = SystemRng;
    commit_attackers_rng(run, auto_resolve_if_idle, &mut sys)
}

pub fn commit_attackers_rng(
    run: &mut RunState,
    auto_resolve_if_idle: bool,
    rng: &mut dyn Rng,
) -> CommitResult {
    if run.phase != RunPhase::Combat {
        return CommitResult {
            ok: false,
            reason: Some("Cannot attack now".to_string()),
            resolved: false,
            blockers: 0,
        };
    }
    let (attacker_uids, targets) = {
        let Some(c) = run.combat.as_mut() else {
            return CommitResult {
                ok: false,
                reason: Some("Cannot attack now".to_string()),
                resolved: false,
                blockers: 0,
            };
        };
        if c.sub_phase != SubPhase::Player {
            return CommitResult {
                ok: false,
                reason: Some("Cannot attack now".to_string()),
                resolved: false,
                blockers: 0,
            };
        }
        let uids: Vec<String> = c
            .declared_attackers
            .iter()
            .filter(|uid| {
                c.player_board
                    .iter()
                    .find(|u| u.uid == **uid)
                    .is_some_and(is_ready_attacker)
            })
            .cloned()
            .collect();
        if uids.is_empty() {
            return CommitResult {
                ok: false,
                reason: Some("Select at least one ready cat to attack".to_string()),
                resolved: false,
                blockers: 0,
            };
        }
        let targets = std::mem::take(&mut c.declared_targets);
        c.declared_attackers.clear();
        (uids, targets)
    };

    tap_and_trigger(run, &attacker_uids, rng);
    check_combat_end(run);
    if run.phase != RunPhase::Combat {
        return CommitResult {
            ok: true,
            reason: None,
            resolved: true,
            blockers: 0,
        };
    }

    let mut pairings = choose_boss_blockers(run, &attacker_uids);
    for p in &mut pairings {
        p.target_uid = targets.get(&p.attacker_uid).cloned();
    }
    let block_count = pairings.iter().filter(|p| p.blocker_uid.is_some()).count();
    if let Some(c) = run.combat.as_mut() {
        c.attack_pairings = pairings;
    }

    if auto_resolve_if_idle && block_count == 0 && !player_can_respond(run) {
        resolve_attack_damage(run);
        return CommitResult {
            ok: true,
            reason: None,
            resolved: true,
            blockers: 0,
        };
    }

    if let Some(c) = run.combat.as_mut() {
        c.sub_phase = SubPhase::React;
        let bname = c.boss_name.clone();
        let msg = if block_count > 0 {
            format!(
                "🛡️ {bname} assigned {block_count} blocker{}! Cast Instants or Deal Damage.",
                if block_count == 1 { "" } else { "s" }
            )
        } else {
            "⚔️ Attackers unblocked! Cast Combat Tricks or Deal Damage.".to_string()
        };
        push_log(c, msg);
    }

    CommitResult {
        ok: true,
        reason: None,
        resolved: false,
        blockers: block_count,
    }
}

pub fn resolve_attack_damage(run: &mut RunState) -> bool {
    if run.phase != RunPhase::Combat {
        return false;
    }
    let pairings = match run.combat.as_mut() {
        Some(c) => std::mem::take(&mut c.attack_pairings),
        None => return false,
    };

    for p in pairings {
        if run.phase != RunPhase::Combat {
            break;
        }
        let attacker = run.combat.as_ref().and_then(|c| {
            c.player_board
                .iter()
                .find(|u| u.uid == p.attacker_uid && u.hp > 0)
                .cloned()
        });
        let Some(att) = attacker else {
            continue;
        };
        let blocker_uid = p.blocker_uid.as_deref().and_then(|b_uid| {
            run.combat
                .as_ref()
                .and_then(|c| c.boss_board.iter().find(|u| u.uid == b_uid && u.hp > 0))
                .map(|u| u.uid.clone())
        });

        if let Some(b_uid) = blocker_uid {
            resolve_creature_clash(run, &att.uid, &b_uid, true);
        } else if let Some(t_uid) = p.target_uid.as_deref() {
            let dark_exists = run
                .combat
                .as_ref()
                .is_some_and(|c| c.boss_board.iter().any(|u| u.uid == t_uid && u.hp > 0));
            if dark_exists {
                let dmg = effective_creature_damage(&att, Some(run), false);
                if let Some(c) = run.combat.as_mut() {
                    if let Some(dark) = c.boss_board.iter_mut().find(|u| u.uid == t_uid) {
                        dark.hp -= dmg;
                        let dname = dark.name.clone();
                        let duid = dark.uid.clone();
                        c.emit_strike(&att.uid, &duid);
                        c.emit_pop(
                            FxTarget::Enemy,
                            Some(duid),
                            format!("-{dmg}"),
                            FxKind::Dmg,
                        );
                        push_log(c, format!("{} attacks {dname}: -{dmg} Loyalty", att.name));
                    }
                }
                if dmg > 0 && att.kw.contains(&Keyword::Lifelink) {
                    heal_player(run, dmg);
                }
                clean_dead_units(run);
            }
        } else {
            if let Some(c) = run.combat.as_mut() {
                c.emit_strike(&att.uid, "boss");
            }
            let dmg = effective_creature_damage(&att, Some(run), true);
            let dealt = deal_damage_to_boss(run, dmg, &att.name, true);
            if dealt > 0 && att.kw.contains(&Keyword::Lifelink) {
                heal_player(run, dealt);
            }
        }
    }

    if run.phase == RunPhase::Combat {
        if let Some(c) = run.combat.as_mut() {
            c.sub_phase = SubPhase::Player;
        }
    }
    check_combat_end(run);
    true
}

pub fn attack_all_boss(run: &mut RunState) -> usize {
    if run.phase != RunPhase::Combat {
        return 0;
    }
    let ready: Vec<String> = match run.combat.as_ref() {
        Some(c) if c.sub_phase == SubPhase::Player => c
            .player_board
            .iter()
            .filter(|u| is_ready_attacker(u))
            .map(|u| u.uid.clone())
            .collect(),
        _ => return 0,
    };
    let mut count = 0;
    for uid in ready {
        if run.phase != RunPhase::Combat {
            break;
        }
        let target = {
            let Some(c) = run.combat.as_ref() else {
                break;
            };
            let Some(attacker) = c.player_board.iter().find(|u| u.uid == uid) else {
                continue;
            };
            if can_attack_target(c, attacker, &TargetRef::Boss) {
                Some(TargetRef::Boss)
            } else {
                c.boss_board.iter().find_map(|u| {
                    let tref = TargetRef::EnemyCreature { uid: u.uid.clone() };
                    if can_attack_target(c, attacker, &tref) {
                        Some(tref)
                    } else {
                        None
                    }
                })
            }
        };
        if let Some(tref) = target {
            attack_with_creature(run, &uid, &tref);
            count += 1;
        }
    }
    count
}

// --- Curses, Stack, Boss Turn State Machine, Passives & Dark Walkers ---------

pub fn burn_curses(run: &mut RunState) {
    let held: Vec<CardInst> = {
        let Some(c) = run.combat.as_mut() else {
            return;
        };
        let mut h = Vec::new();
        let mut kept = Vec::new();
        for inst in std::mem::take(&mut c.hand) {
            if is_curse(&inst) {
                h.push(inst);
            } else {
                kept.push(inst);
            }
        }
        c.hand = kept;
        if h.is_empty() {
            return;
        }
        c.discard_pile.extend(h.iter().cloned());
        h
    };
    for inst in held {
        if run.phase != RunPhase::Combat {
            break;
        }
        if let Some(def) = card_def(&inst.id) {
            if let Some(bite) = def.end_turn {
                match bite {
                    CurseEndTurn::Hurt(val) => {
                        deal_damage_to_player(run, val, def.name);
                    }
                    CurseEndTurn::Coins(val) => {
                        if run.coins > 0 {
                            run.coins = (run.coins + val).max(0);
                            if let Some(c) = run.combat.as_mut() {
                                push_log(c, format!("{} costs you {} coins", def.name, -val));
                                c.emit_pop(
                                    FxTarget::Player,
                                    None,
                                    format!("{val} 🪙"),
                                    FxKind::Coin,
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

pub fn boss_spell_bite(run: &RunState, spell: &BossSpellDef) -> i32 {
    let kind = run.combat.as_ref().map(|c| c.kind).unwrap_or(CombatKind::Fight);
    spell.val + grit_for(run, kind).spell
}

pub fn boss_spell_text(run: &RunState, spell: &BossSpellDef) -> String {
    let bite = boss_spell_bite(run, spell);
    match spell.spell_type {
        BossSpellType::DmgPlayer => format!("{bite} damage to you"),
        BossSpellType::DrainPlayer => format!("{bite} damage to you; it heals as much"),
        BossSpellType::AoeAlly1 | BossSpellType::AoeAlly2 => {
            format!("{} damage to each of your cats", spell.val)
        }
        BossSpellType::DmgStrongestAlly => format!("{bite} damage to your strongest cat"),
        BossSpellType::BuffBossBoard => {
            format!("+{}/+{} to each of its minions", spell.val, spell.val)
        }
    }
}

pub fn push_boss_spell(run: &mut RunState, spell: BossSpellDef) {
    let text = boss_spell_text(run, &spell);
    if let Some(c) = run.combat.as_mut() {
        let sname = spell.name.clone();
        let bname = c.boss_name.clone();
        c.stack.push(StackItem {
            sid: make_uid("s"),
            owner: "boss".to_string(),
            item_type: "spell".to_string(),
            name: sname.clone(),
            text,
            icon: String::new(),
            spell: Some(spell),
        });
        push_log(c, format!("{bname} casts {sname}"));
        c.emit_pop(FxTarget::Boss, None, format!("✨ {sname}"), FxKind::Buff);
    }
}

pub fn resolve_stack_top(run: &mut RunState) {
    let item = run.combat.as_mut().and_then(|c| c.stack.pop());
    let Some(item) = item else {
        return;
    };
    if let Some(c) = run.combat.as_mut() {
        push_log(c, format!("{} resolves", item.name));
    }
    if let Some(spell) = item.spell {
        cast_boss_spell(run, &spell);
    }
}

pub fn offer_priority(run: &mut RunState, stop: BossStop) -> bool {
    if !run.stop_mode.allows(stop) || !player_can_respond(run) {
        return false;
    }
    if let Some(c) = run.combat.as_mut() {
        c.sub_phase = SubPhase::Boss;
        c.stop = Some(stop);
        true
    } else {
        false
    }
}

pub fn pass_priority(run: &mut RunState, rng: &mut dyn Rng) -> bool {
    if run.phase != RunPhase::Combat {
        return false;
    }
    if run.combat.as_ref().is_none_or(|c| c.sub_phase != SubPhase::Boss) {
        return false;
    }
    while run.combat.as_ref().is_some_and(|c| !c.stack.is_empty()) {
        resolve_stack_top(run);
        if run.phase != RunPhase::Combat {
            return true;
        }
    }
    if let Some(c) = run.combat.as_mut() {
        c.stop = None;
    }
    advance_boss_turn(run, rng);
    true
}

// --- Dark Walkers ------------------------------------------------------------

pub fn spawn_dark_walker(spec: DarkWalkerSpec) -> Unit {
    let mut u = spawn_minion_token(
        &spec.name,
        Some("phantom"),
        &spec.icon,
        Color::Truffle,
        0,
        spec.loyalty,
        &[],
        None,
        None,
        false,
    );
    u.sick = false;
    u.dark = Some(spec.id.clone());
    u.dark_spec = Some(spec);
    u
}

pub fn maybe_cast_dark_walker(run: &mut RunState) {
    let pool = dark_walkers_for_act(run.act_index);
    if pool.is_empty() {
        return;
    }
    let Some(c) = run.combat.as_mut() else {
        return;
    };
    let Some(plan) = c.dark_plan.clone() else {
        return;
    };
    if c.boss_board.iter().any(|u| u.dark.is_some()) {
        return;
    }
    let due = (c.dark_casts == 0 && c.turn >= plan.turn)
        || (c.dark_casts == 1 && plan.again > 0 && c.turn >= plan.again);
    if !due || c.boss_board.len() > MAX_BOARD {
        return;
    }
    let spec = pool[(plan.first + c.dark_casts) % pool.len()].clone();
    c.dark_casts += 1;
    let sname = spec.name.clone();
    let sloy = spec.loyalty;
    let sult = spec.ult.cost;
    let u = spawn_dark_walker(spec);
    let u_uid = u.uid.clone();
    let bname = c.boss_name.clone();
    c.boss_board.push(u);
    push_log(
        c,
        format!(
            "🕯️ {bname} calls up {sname} (Loyalty {sloy}) — destroy it before it reaches {sult}!"
        ),
    );
    c.emit_pop(
        FxTarget::Enemy,
        Some(u_uid),
        format!("🕯️ {sname}"),
        FxKind::Buff,
    );
}

pub fn run_dark_walkers(run: &mut RunState, rng: &mut dyn Rng) {
    let dark_uids: Vec<String> = run
        .combat
        .as_ref()
        .map(|c| {
            c.boss_board
                .iter()
                .filter(|u| u.dark.is_some())
                .map(|u| u.uid.clone())
                .collect()
        })
        .unwrap_or_default();

    for uid in dark_uids {
        if run.phase != RunPhase::Combat {
            break;
        }
        let fx_to_run: Option<Vec<DarkFx>> = run.combat.as_mut().and_then(|c| {
            let u = c.boss_board.iter_mut().find(|x| x.uid == uid && x.hp > 0)?;
            let spec = u.dark_spec.clone()?;
            if u.hp >= spec.ult.cost {
                u.hp -= spec.ult.cost;
                let u_uid = u.uid.clone();
                push_log(
                    c,
                    format!("🕯️ {}: {} (−{})", spec.name, spec.ult.name, spec.ult.cost),
                );
                c.emit_pop(
                    FxTarget::Enemy,
                    Some(u_uid),
                    format!("☠️ {}", spec.ult.name),
                    FxKind::Dmg,
                );
                Some(spec.ult.fx)
            } else {
                u.hp += 1;
                u.max_hp = u.max_hp.max(u.hp);
                let now_hp = u.hp;
                push_log(
                    c,
                    format!("🕯️ {}: {} (+1, now {now_hp})", spec.name, spec.plus.name),
                );
                Some(spec.plus.fx)
            }
        });

        if let Some(fx_list) = fx_to_run {
            dark_effects(run, &fx_list, rng);
            clean_dead_units_rng(run, rng);
            check_combat_end(run);
        }
    }
}

pub fn dark_effects(run: &mut RunState, fx_list: &[DarkFx], rng: &mut dyn Rng) {
    for fx in fx_list {
        if run.phase != RunPhase::Combat {
            return;
        }
        match fx {
            DarkFx::Summon {
                count,
                name,
                sprite,
                icon,
                atk,
                hp,
                kw,
            } => {
                let (foe, kind) = {
                    let c = run.combat.as_ref().unwrap();
                    (current_foe_def(&c.boss_id, c.kind, c.phase2), c.kind)
                };
                for _ in 0..*count {
                    let cur_len = run
                        .combat
                        .as_ref()
                        .map(|c| c.boss_board.len())
                        .unwrap_or(MAX_BOARD + 1);
                    if cur_len >= MAX_BOARD + 1 {
                        break;
                    }
                    let mut minion = spawn_minion_token(
                        name,
                        Some(sprite),
                        icon,
                        Color::Iron,
                        *atk,
                        *hp,
                        kw,
                        None,
                        None,
                        false,
                    );
                    let grit = grit_for(run, kind);
                    let (ba, bh) = foe.on_summon_buff.unwrap_or((0, 0));
                    if minion.atk > 0 {
                        minion.atk += grit.atk + ba;
                    }
                    minion.hp += grit.health + bh;
                    minion.max_hp += grit.health + bh;
                    if let Some(k) = foe.on_summon_kw {
                        if !minion.kw.contains(&k) {
                            minion.kw.push(k);
                        }
                    }
                    if let Some(c) = run.combat.as_mut() {
                        c.boss_board.push(minion);
                    }
                }
            }
            DarkFx::HitCats { n } => {
                if let Some(c) = run.combat.as_mut() {
                    let any = !c.player_board.is_empty();
                    for u in &mut c.player_board {
                        u.hp -= *n;
                    }
                    if any {
                        c.emit_pop(FxTarget::Ally, None, format!("-{n}"), FxKind::Dmg);
                    }
                }
                clean_dead_units_rng(run, rng);
            }
            DarkFx::HitRandomCat { n } => {
                let hit = if let Some(c) = run.combat.as_mut() {
                    if !c.player_board.is_empty() {
                        let i = rng.gen_index(c.player_board.len());
                        c.player_board[i].hp -= *n;
                        true
                    } else {
                        false
                    }
                } else {
                    false
                };
                if hit {
                    clean_dead_units_rng(run, rng);
                }
            }
            DarkFx::HitPlayer { n } => {
                deal_damage_to_player(run, *n, "dark Walker");
            }
            DarkFx::HeatTax { n } => {
                if let Some(c) = run.combat.as_mut() {
                    c.heat_tax += *n;
                    push_log(c, format!("You will have {n} less Oven Heat next turn"));
                }
            }
            DarkFx::Discard { n } => {
                if let Some(c) = run.combat.as_mut() {
                    for _ in 0..*n {
                        if c.hand.is_empty() {
                            break;
                        }
                        let i = rng.gen_index(c.hand.len());
                        let gone = c.hand.remove(i);
                        c.discard_pile.push(gone);
                    }
                    push_log(
                        c,
                        format!("You discard {n} card{}", if *n == 1 { "" } else { "s" }),
                    );
                }
            }
            DarkFx::FreezeCats { turns } => {
                if let Some(c) = run.combat.as_mut() {
                    for u in &mut c.player_board {
                        u.frozen = u.frozen.max((*turns).max(1));
                        u.tapped = true;
                    }
                }
            }
            DarkFx::FreezeCat { turns } => {
                if let Some(c) = run.combat.as_mut() {
                    if let Some((top_idx, _)) = c
                        .player_board
                        .iter()
                        .enumerate()
                        .max_by_key(|(_, u)| u.atk)
                    {
                        c.player_board[top_idx].frozen =
                            c.player_board[top_idx].frozen.max((*turns).max(1));
                        c.player_board[top_idx].tapped = true;
                    }
                }
            }
            DarkFx::HitWalkers { n } => {
                if let Some(c) = run.combat.as_mut() {
                    let any = !c.walkers.is_empty();
                    for w in &mut c.walkers {
                        w.loyalty -= *n;
                    }
                    if any {
                        c.emit_pop(
                            FxTarget::Ally,
                            None,
                            format!("-{n} LOYALTY"),
                            FxKind::Dmg,
                        );
                    }
                }
                clean_walkers_rng(run, rng);
            }
            DarkFx::BuffFoes { n } => {
                if let Some(c) = run.combat.as_mut() {
                    for u in &mut c.boss_board {
                        if u.dark.is_none() && u.atk > 0 {
                            u.atk += *n;
                        }
                    }
                }
            }
            DarkFx::HealBoss { n } => {
                if let Some(c) = run.combat.as_mut() {
                    c.boss_hp = (c.boss_hp + *n).min(c.boss_max_hp);
                    c.emit_pop(FxTarget::Boss, None, format!("+{n} ❤️"), FxKind::Heal);
                }
            }
            DarkFx::Coins { n } => {
                run.coins = (run.coins - *n).max(0);
            }
        }
    }
}

// --- Boss Turn State Machine -------------------------------------------------

pub fn advance_boss_turn(run: &mut RunState, rng: &mut dyn Rng) {
    for _ in 0..24 {
        if run.phase != RunPhase::Combat {
            return;
        }
        let Some(step) = run.combat.as_ref().and_then(|c| c.boss_step) else {
            return;
        };
        match step {
            BossStep::Begin => {
                if let Some(c) = run.combat.as_mut() {
                    for u in &mut c.boss_board {
                        u.tapped = false;
                        if u.frozen > 0 {
                            u.frozen -= 1;
                            u.tapped = true;
                        } else {
                            u.sick = false;
                        }
                    }
                }
                let foe = {
                    let c = run.combat.as_ref().unwrap();
                    current_foe_def(&c.boss_id, c.kind, c.phase2)
                };
                run_boss_passive(run, &foe, rng);
                if run.phase != RunPhase::Combat {
                    return;
                }
                run_dark_walkers(run, rng);
                if run.phase != RunPhase::Combat {
                    return;
                }
                maybe_cast_dark_walker(run);

                let (foe, kind, turn) = {
                    let c = run.combat.as_ref().unwrap();
                    (current_foe_def(&c.boss_id, c.kind, c.phase2), c.kind, c.turn)
                };
                let wanted: usize = if let Some(every) = foe.summon_every {
                    if (turn - 1) % every == 0 { 1 } else { 0 }
                } else if turn >= 4 && run.act_index >= 2 {
                    2
                } else {
                    1
                };
                if !foe.minions.is_empty() {
                    for _ in 0..wanted {
                        let cur_len = run.combat.as_ref().map(|c| c.boss_board.len()).unwrap_or(MAX_BOARD);
                        if cur_len >= MAX_BOARD {
                            break;
                        }
                        let spec = rng.pick(foe.minions).unwrap();
                        let minion = spawn_boss_minion(run, &foe, spec, kind);
                        if let Some(c) = run.combat.as_mut() {
                            c.boss_board.push(minion);
                        }
                    }
                }
                if let Some(c) = run.combat.as_mut() {
                    c.boss_step = Some(BossStep::Cast);
                }
            }
            BossStep::Cast => {
                let (foe, turn) = {
                    let c = run.combat.as_mut().unwrap();
                    c.boss_step = Some(BossStep::Resolve);
                    (current_foe_def(&c.boss_id, c.kind, c.phase2), c.turn)
                };
                let casts = if let Some(every) = foe.spell_every {
                    turn % every == 0
                } else {
                    turn % 2 == 0 || (run.act_index >= 3 && turn >= 3)
                };
                if let (Some(spell), true) = (foe.spell, casts) {
                    push_boss_spell(run, spell.to_owned_spell());
                    if offer_priority(run, BossStop::Spell) {
                        return;
                    }
                }
            }
            BossStep::Resolve => {
                while run.combat.as_ref().is_some_and(|c| !c.stack.is_empty()) {
                    resolve_stack_top(run);
                    if run.phase != RunPhase::Combat {
                        return;
                    }
                }
                if let Some(c) = run.combat.as_mut() {
                    c.boss_step = Some(BossStep::Combat);
                }
            }
            BossStep::Combat => {
                if let Some(c) = run.combat.as_mut() {
                    c.boss_step = Some(BossStep::Attackers);
                }
                if offer_priority(run, BossStop::Combat) {
                    return;
                }
            }
            BossStep::Attackers => {
                if let Some(c) = run.combat.as_mut() {
                    let attackers: Vec<String> = c
                        .boss_board
                        .iter()
                        .filter(|u| {
                            !u.sick
                                && !u.tapped
                                && u.frozen <= 0
                                && u.atk > 0
                                && !u.kw.contains(&Keyword::Defender)
                        })
                        .map(|u| u.uid.clone())
                        .collect();
                    let has_blockers = c
                        .player_board
                        .iter()
                        .any(|u| !u.tapped && u.frozen <= 0);
                    let mut walker_targets: Vec<(String, i32)> = c
                        .walkers
                        .iter()
                        .map(|w| (w.uid.clone(), w.loyalty))
                        .collect();
                    walker_targets.sort_by_key(|(_, l)| *l);

                    let turn = c.turn;
                    c.incoming_attackers = attackers
                        .iter()
                        .enumerate()
                        .map(|(i, uid)| {
                            let walker_uid = if !walker_targets.is_empty()
                                && ((i as i32) + turn) % 2 == 0
                            {
                                Some(walker_targets[i % walker_targets.len()].0.clone())
                            } else {
                                None
                            };
                            IncomingAttack {
                                attacker_uid: uid.clone(),
                                blocker_uid: None,
                                walker_uid,
                            }
                        })
                        .collect();
                    c.boss_step = Some(BossStep::DamageStop);
                    if !attackers.is_empty() && has_blockers {
                        c.sub_phase = SubPhase::Block;
                        c.stop = None;
                        push_log(
                            c,
                            format!("🛡️ {} enemy attacking — assign blockers!", attackers.len()),
                        );
                        return;
                    }
                    if !attackers.is_empty() {
                        push_log(
                            c,
                            format!("⚔️ {} enemy attacking — nothing can block", attackers.len()),
                        );
                    }
                }
            }
            BossStep::DamageStop => {
                let has_incoming = {
                    let c = run.combat.as_mut().unwrap();
                    c.boss_step = Some(BossStep::Damage);
                    !c.incoming_attackers.is_empty()
                };
                if has_incoming && offer_priority(run, BossStop::Damage) {
                    return;
                }
            }
            BossStep::Damage => {
                resolve_incoming_attacks(run);
                if run.phase != RunPhase::Combat {
                    return;
                }
                if let Some(c) = run.combat.as_mut() {
                    c.boss_step = Some(BossStep::End);
                }
            }
            BossStep::End => {
                if let Some(c) = run.combat.as_mut() {
                    c.boss_step = Some(BossStep::Cleanup);
                }
                if offer_priority(run, BossStop::End) {
                    return;
                }
            }
            BossStep::Cleanup => {
                begin_player_turn(run, rng);
                return;
            }
        }
    }
}

pub fn end_player_turn(run: &mut RunState, rng: &mut dyn Rng) {
    if run.phase != RunPhase::Combat {
        return;
    }
    if run
        .combat
        .as_ref()
        .is_none_or(|c| c.sub_phase != SubPhase::Player)
    {
        return;
    }
    if let Some(c) = run.combat.as_mut() {
        c.declared_attackers.clear();
        c.declared_targets.clear();
    }

    if has_relic(run, "dragons_ember") {
        let hit = if let Some(c) = run.combat.as_mut() {
            let red_count = c
                .player_board
                .iter()
                .filter(|u| u.color == Color::Marinara)
                .count() as i32;
            if red_count > 0 && !c.boss_board.is_empty() {
                for u in &mut c.boss_board {
                    u.hp -= red_count;
                }
                c.emit_pop(
                    FxTarget::Enemy,
                    None,
                    format!("🐉 -{red_count}"),
                    FxKind::Dmg,
                );
                true
            } else {
                false
            }
        } else {
            false
        };
        if hit {
            clean_dead_units_rng(run, rng);
        }
    }
    if run.phase != RunPhase::Combat {
        return;
    }

    let has_garlic = has_relic(run, "garlic_ward");
    if let Some(c) = run.combat.as_mut() {
        expire_eot(&mut c.player_board);
        expire_eot(&mut c.boss_board);
        c.player_board
            .retain(|u| !(u.walker_uid.is_some() && u.temp));
        c.boss_damaged_this_turn = false;
        c.garlic_ward_left = if has_garlic { 3 } else { 0 };
    }
    burn_curses(run);
    if run.phase != RunPhase::Combat {
        return;
    }

    if let Some(c) = run.combat.as_mut() {
        c.sub_phase = SubPhase::Boss;
        c.stop = None;
        c.stack.clear();
        c.boss_step = Some(BossStep::Begin);
        c.turn_id += 1;
    }
    advance_boss_turn(run, rng);
}

// --- All 23 Boss Passives & 6 Boss Spells ------------------------------------

pub fn run_boss_passive(run: &mut RunState, boss_def: &FoeDef, rng: &mut dyn Rng) {
    for &p in boss_def.turn_start {
        if run.phase != RunPhase::Combat {
            return;
        }
        run_boss_passive_one(run, boss_def, p, rng);
    }
}

fn strongest_player_unit_idx(board: &[Unit]) -> Option<usize> {
    // Matches JS `board.slice().sort((a, b) => b.atk - a.atk)[0]` (first max).
    let mut best: Option<(usize, i32)> = None;
    for (i, u) in board.iter().enumerate() {
        if best.is_none_or(|(_, ba)| u.atk > ba) {
            best = Some((i, u.atk));
        }
    }
    best.map(|(i, _)| i)
}

fn run_boss_passive_one(run: &mut RunState, boss_def: &FoeDef, p: &str, rng: &mut dyn Rng) {
    let Some(turn) = run.combat.as_ref().map(|c| c.turn) else {
        return;
    };
    let odd = turn % 2 == 1;

    match p {
        "heal_1" | "heal_2" | "heal_3" => {
            let amt: i32 = match p {
                "heal_1" => 1,
                "heal_2" => 2,
                _ => 3,
            };
            if let Some(c) = run.combat.as_mut() {
                c.boss_hp = (c.boss_hp + amt).min(c.boss_max_hp);
                c.emit_pop(FxTarget::Boss, None, format!("+{amt} ❤️"), FxKind::Heal);
            }
        }
        "ping_ally_1" => {
            let hit = if let Some(c) = run.combat.as_mut() {
                if !c.player_board.is_empty() {
                    let i = rng.gen_index(c.player_board.len());
                    c.player_board[i].hp -= 1;
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if hit {
                clean_dead_units_rng(run, rng);
            }
        }
        "stink_odd" if odd => {
            let hit = if let Some(c) = run.combat.as_mut() {
                if !c.player_board.is_empty() {
                    let i = rng.gen_index(c.player_board.len());
                    c.player_board[i].hp -= 1;
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if hit {
                clean_dead_units_rng(run, rng);
            }
        }
        "sauce_lob" if odd => {
            deal_damage_to_player(run, 2, boss_def.name);
        }
        "buff_minions_atk" => {
            if let Some(c) = run.combat.as_mut() {
                for u in &mut c.boss_board {
                    u.atk += 1;
                }
            }
        }
        "roar_late" if turn >= 3 => {
            deal_damage_to_player(run, 2, boss_def.name);
        }
        "inspector_cite" if odd => {
            if let Some(c) = run.combat.as_mut() {
                if let Some(i) = strongest_player_unit_idx(&c.player_board) {
                    c.player_board[i].frozen = c.player_board[i].frozen.max(1);
                }
            }
            if run.coins > 0 {
                run.coins -= 1;
            }
        }
        "cinder_aoe" => {
            let hit = if let Some(c) = run.combat.as_mut() {
                if !c.player_board.is_empty() {
                    for u in &mut c.player_board {
                        u.hp -= 1;
                    }
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if hit {
                clean_dead_units_rng(run, rng);
            }
        }
        "cinder_odd" if odd => {
            let hit = if let Some(c) = run.combat.as_mut() {
                if !c.player_board.is_empty() {
                    for u in &mut c.player_board {
                        u.hp -= 1;
                    }
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if hit {
                clean_dead_units_rng(run, rng);
            }
        }
        "freeze_ally" => {
            if let Some(c) = run.combat.as_mut() {
                if !c.player_board.is_empty() {
                    let i = rng.gen_index(c.player_board.len());
                    c.player_board[i].frozen = c.player_board[i].frozen.max(1);
                }
            }
        }
        "freeze_odd" if odd => {
            if let Some(c) = run.combat.as_mut() {
                if !c.player_board.is_empty() {
                    let i = rng.gen_index(c.player_board.len());
                    c.player_board[i].frozen = c.player_board[i].frozen.max(1);
                }
            }
        }
        "grease_slick" if !odd => {
            if let Some(c) = run.combat.as_mut() {
                if let Some(i) = strongest_player_unit_idx(&c.player_board) {
                    c.player_board[i].frozen = c.player_board[i].frozen.max(1);
                    c.emit_pop(FxTarget::Ally, None, "🍟 SLICK!", FxKind::Buff);
                }
            }
        }
        "pickpocket" => {
            if run.coins > 0 {
                run.coins -= 1;
            }
        }
        "token_tax" => {
            run.coins = (run.coins - 2).max(0);
            deal_damage_to_player(run, 1, boss_def.name);
        }
        "takeover" if !odd => {
            if let Some(c) = run.combat.as_mut() {
                if !c.player_board.is_empty() && c.boss_board.len() < MAX_BOARD {
                    if let Some(i) = strongest_player_unit_idx(&c.player_board) {
                        let prize = c.player_board[i].clone();
                        let kw: Vec<Keyword> = prize
                            .kw
                            .iter()
                            .copied()
                            .filter(|&k| k != Keyword::Haste)
                            .collect();
                        let clone_unit = spawn_minion_token(
                            &format!("Franchise {}", prize.name),
                            prize.sprite.as_deref(),
                            &prize.icon,
                            prize.color,
                            prize.atk.min(7),
                            prize.max_hp.min(8),
                            &kw,
                            prize.card_id.as_deref(),
                            None,
                            false,
                        );
                        c.boss_board.push(clone_unit);
                        let bname = c.boss_name.clone();
                        push_log(c, format!("{bname} franchised your {}!", prize.name));
                    }
                }
            }
        }
        "nonna_curse" if turn % 3 == 0 => {
            let curses = ["burnt_crust", "moldy_dough", "grease_fire"];
            let cid = *rng.pick(&curses).unwrap();
            let hex = instantiate_card(cid, &[]);
            let cname = card_def(cid).map(|d| d.name).unwrap_or("");
            if let Some(c) = run.combat.as_mut() {
                c.discard_pile.push(hex);
                let bname = c.boss_name.clone();
                push_log(c, format!("{bname} slipped a {cname} into your deck"));
                c.emit_pop(FxTarget::Player, None, "💀 CURSED!", FxKind::Dmg);
            }
        }
        "vesuvioli_erupt" => {
            if let Some(c) = run.combat.as_mut() {
                c.boss_hp = (c.boss_hp + 2).min(c.boss_max_hp);
                for u in &mut c.player_board {
                    u.hp -= 1;
                }
            }
            clean_dead_units_rng(run, rng);
        }
        "enrage" => {
            if turn >= 6 {
                if let Some(c) = run.combat.as_mut() {
                    if !c.boss_board.is_empty() {
                        for u in &mut c.boss_board {
                            if u.dark.is_none() {
                                u.atk += 1;
                                u.hp += 1;
                                u.max_hp += 1;
                            }
                        }
                        c.emit_pop(FxTarget::Enemy, None, "😡 ENRAGED", FxKind::Buff);
                        let bname = c.boss_name.clone();
                        push_log(c, format!("{bname}'s minions are enraged: +1/+1"));
                    }
                }
            }
        }
        "erode_loyalty" => {
            let eroded = if let Some(c) = run.combat.as_mut() {
                if !c.walkers.is_empty() && turn % 2 == 0 {
                    for w in &mut c.walkers {
                        w.loyalty -= 1;
                    }
                    c.emit_pop(FxTarget::Ally, None, "-1 LOYALTY", FxKind::Dmg);
                    let bname = c.boss_name.clone();
                    push_log(c, format!("{bname} wears your Walkers down: -1 Loyalty each"));
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if eroded {
                clean_walkers_rng(run, rng);
            }
        }
        "purge_enchant" => {
            if turn % 3 == 0 {
                if let Some(c) = run.combat.as_mut() {
                    if !c.enchants.is_empty() {
                        let i = rng.gen_index(c.enchants.len());
                        let gone = c.enchants.remove(i);
                        c.emit_pop(
                            FxTarget::Player,
                            None,
                            format!("💥 {}", gone.name),
                            FxKind::Dmg,
                        );
                        let bname = c.boss_name.clone();
                        push_log(c, format!("{bname} burns away your {}", gone.name));
                    }
                }
            }
        }
        "ganondough_aura" => {
            if let Some(c) = run.combat.as_mut() {
                for u in &mut c.boss_board {
                    if u.dark.is_none() {
                        u.atk += 1;
                        u.hp += 1;
                        u.max_hp += 1;
                    }
                }
            }
            if turn >= 3 {
                deal_damage_to_player(run, 2, "Dark Proofing");
                if let Some(c) = run.combat.as_mut() {
                    c.boss_hp = (c.boss_hp + 2).min(c.boss_max_hp);
                }
            }
        }
        _ => {}
    }
}

pub fn cast_boss_spell(run: &mut RunState, spell: &BossSpellDef) {
    let bite = boss_spell_bite(run, spell);
    match spell.spell_type {
        BossSpellType::DmgPlayer => {
            deal_damage_to_player(run, bite, &spell.name);
        }
        BossSpellType::DrainPlayer => {
            let dealt = deal_damage_to_player(run, bite, &spell.name);
            if dealt > 0 {
                if let Some(c) = run.combat.as_mut() {
                    c.boss_hp = (c.boss_hp + dealt).min(c.boss_max_hp);
                }
            }
        }
        BossSpellType::AoeAlly1 | BossSpellType::AoeAlly2 => {
            let hit = if let Some(c) = run.combat.as_mut() {
                if !c.player_board.is_empty() {
                    for u in &mut c.player_board {
                        u.hp -= spell.val;
                    }
                    c.emit_pop(
                        FxTarget::Ally,
                        None,
                        format!("-{} ALL", spell.val),
                        FxKind::Dmg,
                    );
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if hit {
                clean_dead_units(run);
            }
        }
        BossSpellType::DmgStrongestAlly => {
            let hit = if let Some(c) = run.combat.as_mut() {
                if let Some(i) = strongest_player_unit_idx(&c.player_board) {
                    c.player_board[i].hp -= bite;
                    let uid = c.player_board[i].uid.clone();
                    c.emit_pop(FxTarget::Ally, Some(uid), format!("-{bite}"), FxKind::Dmg);
                    true
                } else {
                    false
                }
            } else {
                false
            };
            if hit {
                clean_dead_units(run);
            }
        }
        BossSpellType::BuffBossBoard => {
            if let Some(c) = run.combat.as_mut() {
                for u in &mut c.boss_board {
                    if u.dark.is_none() {
                        u.atk += spell.val;
                        u.hp += spell.val;
                        u.max_hp += spell.val;
                    }
                }
            }
        }
    }
}

// --- Blocking & Turn Transitions ---------------------------------------------

pub fn can_block_attacker(attacker: &Unit, blocker: &Unit) -> bool {
    if blocker.tapped || blocker.frozen > 0 || blocker.dark.is_some() {
        return false;
    }
    if attacker.kw.contains(&Keyword::Flying) {
        blocker.kw.contains(&Keyword::Flying) || blocker.kw.contains(&Keyword::Reach)
    } else {
        true
    }
}

pub fn assign_blocker(
    run: &mut RunState,
    blocker_uid: Option<&str>,
    attacker_uid: &str,
) -> bool {
    let Some(c) = run.combat.as_mut() else {
        return false;
    };
    if c.sub_phase != SubPhase::Block {
        return false;
    }
    let Some(entry_idx) = c
        .incoming_attackers
        .iter()
        .position(|e| e.attacker_uid == attacker_uid)
    else {
        return false;
    };
    let Some(b_uid) = blocker_uid else {
        c.incoming_attackers[entry_idx].blocker_uid = None;
        return true;
    };
    let Some(attacker) = c.boss_board.iter().find(|u| u.uid == attacker_uid) else {
        return false;
    };
    let Some(blocker) = c.player_board.iter().find(|u| u.uid == b_uid) else {
        return false;
    };
    if !can_block_attacker(attacker, blocker) {
        return false;
    }
    for e in &mut c.incoming_attackers {
        if e.blocker_uid.as_deref() == Some(b_uid) {
            e.blocker_uid = None;
        }
    }
    c.incoming_attackers[entry_idx].blocker_uid = Some(b_uid.to_string());
    true
}

pub fn auto_assign_blockers(run: &mut RunState) {
    let Some(c) = run.combat.as_mut() else {
        return;
    };
    if c.sub_phase != SubPhase::Block {
        return;
    }
    for e in &mut c.incoming_attackers {
        e.blocker_uid = None;
    }
    let mut used: HashSet<String> = HashSet::new();
    let mut order: Vec<usize> = (0..c.incoming_attackers.len()).collect();
    order.sort_by(|&a, &b| {
        let atk_a = c
            .boss_board
            .iter()
            .find(|u| u.uid == c.incoming_attackers[a].attacker_uid)
            .map(|u| u.atk)
            .unwrap_or(0);
        let atk_b = c
            .boss_board
            .iter()
            .find(|u| u.uid == c.incoming_attackers[b].attacker_uid)
            .map(|u| u.atk)
            .unwrap_or(0);
        atk_b.cmp(&atk_a)
    });

    for idx in order {
        let a_uid = c.incoming_attackers[idx].attacker_uid.clone();
        let Some(atk) = c.boss_board.iter().find(|u| u.uid == a_uid) else {
            continue;
        };
        let mut candidates: Vec<&Unit> = c
            .player_board
            .iter()
            .filter(|b| !used.contains(&b.uid) && can_block_attacker(atk, b))
            .collect();
        candidates.sort_by(|a, b| {
            let def_a = i32::from(a.kw.contains(&Keyword::Defender));
            let def_b = i32::from(b.kw.contains(&Keyword::Defender));
            def_b.cmp(&def_a).then_with(|| b.hp.cmp(&a.hp))
        });
        if let Some(best) = candidates.first() {
            c.incoming_attackers[idx].blocker_uid = Some(best.uid.clone());
            used.insert(best.uid.clone());
        }
    }
}

pub fn clear_blocks(run: &mut RunState) -> bool {
    let Some(c) = run.combat.as_mut() else {
        return false;
    };
    if c.sub_phase != SubPhase::Block {
        return false;
    }
    for e in &mut c.incoming_attackers {
        e.blocker_uid = None;
    }
    true
}

pub fn resolve_incoming_attacks(run: &mut RunState) {
    let incoming = match run.combat.as_mut() {
        Some(c) => std::mem::take(&mut c.incoming_attackers),
        None => return,
    };

    for entry in incoming {
        if run.phase != RunPhase::Combat {
            break;
        }
        let atk = run.combat.as_mut().and_then(|c| {
            let u = c
                .boss_board
                .iter_mut()
                .find(|u| u.uid == entry.attacker_uid && u.hp > 0)?;
            u.tapped = true;
            Some(u.clone())
        });
        let Some(atk) = atk else {
            continue;
        };
        let blk_alive = entry.blocker_uid.as_deref().and_then(|b_uid| {
            run.combat
                .as_ref()
                .and_then(|c| c.player_board.iter().find(|u| u.uid == b_uid && u.hp > 0))
                .map(|u| u.uid.clone())
        });

        if let Some(b_uid) = blk_alive {
            resolve_creature_clash(run, &atk.uid, &b_uid, false);
        } else if entry.blocker_uid.is_none() {
            let hit_walker = entry.walker_uid.as_deref().and_then(|w_uid| {
                run.combat.as_mut().and_then(|c| {
                    let w = c.walkers.iter_mut().find(|x| x.uid == w_uid)?;
                    w.loyalty -= atk.atk;
                    let wname = w.name.clone();
                    let wuid = w.uid.clone();
                    c.emit_strike(&atk.uid, &wuid);
                    c.emit_pop(
                        FxTarget::Ally,
                        Some(wuid),
                        format!("-{} LOYALTY", atk.atk),
                        FxKind::Dmg,
                    );
                    push_log(c, format!("{} attacks {wname}: -{} Loyalty", atk.name, atk.atk));
                    Some(())
                })
            });
            if hit_walker.is_some() {
                clean_walkers(run);
            } else {
                if let Some(c) = run.combat.as_mut() {
                    c.emit_strike(&atk.uid, "hero");
                }
                let dealt = deal_damage_to_player(run, atk.atk, &atk.name);
                if dealt > 0 && atk.kw.contains(&Keyword::Lifelink) {
                    if let Some(c) = run.combat.as_mut() {
                        c.boss_hp = (c.boss_hp + dealt).min(c.boss_max_hp);
                    }
                }
            }
        }
    }
}

pub fn resolve_blocks_and_start_player_turn(run: &mut RunState, rng: &mut dyn Rng) -> bool {
    if run.phase != RunPhase::Combat {
        return false;
    }
    let Some(c) = run.combat.as_mut() else {
        return false;
    };
    if c.sub_phase != SubPhase::Block {
        return false;
    }
    c.sub_phase = SubPhase::Boss;
    c.stop = None;
    c.boss_step = Some(BossStep::DamageStop);
    advance_boss_turn(run, rng);
    true
}

pub fn confirm_blocks(run: &mut RunState, rng: &mut dyn Rng) -> bool {
    resolve_blocks_and_start_player_turn(run, rng)
}

pub fn begin_player_turn(run: &mut RunState, rng: &mut dyn Rng) {
    let draws = TUNING.draw_per_turn
        + if has_relic(run, "stacked_deck") {
            1
        } else {
            0
        };
    if let Some(c) = run.combat.as_mut() {
        expire_eot(&mut c.player_board);
        expire_eot(&mut c.boss_board);
        c.sub_phase = SubPhase::Player;
        c.stop = None;
        c.boss_step = None;
        c.stack.clear();
        c.turn += 1;
        c.turn_id += 1;
        c.heat = (c.max_heat - c.heat_tax).max(0);
        refill_mana(c);
        c.heat_tax = 0;
        c.cards_played_this_turn = 0;
        c.spells_cast_this_turn = 0;
        c.pantry_dropped = false;
        c.pantry_count = 0;
        c.shield_left = 0;
        for u in &mut c.player_board {
            u.tapped = false;
            if u.frozen > 0 {
                u.frozen -= 1;
                u.tapped = true;
            } else {
                u.sick = false;
            }
        }
        draw_cards(c, draws, rng);
        let turn = c.turn;
        let heat = c.heat;
        push_log(c, format!("Turn {turn} — {heat} 🔥 Oven Heat"));
    }
    fire_event(run, TriggerEvent::TurnStart, None, rng);
    if run.phase == RunPhase::Combat {
        if let Some(c) = run.combat.as_mut() {
            let turn = c.turn;
            let heat = c.heat;
            push_log(c, format!("Turn {turn} — {heat} 🔥 Oven Heat"));
        }
    }
}

// --- Combat Forecast (clones run, simulates without mutating live run) -------

pub fn forecast_combat(run: &RunState) -> Option<CombatForecast> {
    if run.phase != RunPhase::Combat {
        return None;
    }
    let c = run.combat.as_ref()?;
    if c.sub_phase == SubPhase::Boss && c.stop != Some(BossStop::Damage) {
        return None;
    }
    let declared: Vec<String> = if c.sub_phase == SubPhase::Player {
        c.declared_attackers
            .iter()
            .filter(|uid| {
                c.player_board
                    .iter()
                    .find(|u| u.uid == **uid)
                    .is_some_and(is_ready_attacker)
            })
            .cloned()
            .collect()
    } else {
        Vec::new()
    };
    if c.sub_phase == SubPhase::Player && declared.is_empty() {
        return None;
    }

    let mut sim = run.clone();
    if let Some(sc) = sim.combat.as_mut() {
        sc.fx_muted = true;
    }
    let mut sys = SystemRng;
    if matches!(c.sub_phase, SubPhase::Block | SubPhase::Boss) {
        resolve_incoming_attacks(&mut sim);
    } else {
        if c.sub_phase == SubPhase::Player {
            tap_and_trigger(&mut sim, &declared, &mut sys);
            if let Some(sc) = sim.combat.as_mut() {
                sc.attack_pairings = declared
                    .iter()
                    .map(|uid| AttackPairing {
                        attacker_uid: uid.clone(),
                        blocker_uid: None,
                        target_uid: None,
                    })
                    .collect();
            }
        }
        if sim.phase == RunPhase::Combat {
            resolve_attack_damage(&mut sim);
        }
    }

    let sim_c = sim.combat.as_ref()?;
    let alive: HashSet<&str> = sim_c
        .player_board
        .iter()
        .chain(sim_c.boss_board.iter())
        .filter(|u| u.hp > 0)
        .map(|u| u.uid.as_str())
        .collect();
    let dies: Vec<String> = c
        .player_board
        .iter()
        .chain(c.boss_board.iter())
        .filter(|u| !alive.contains(u.uid.as_str()))
        .map(|u| u.uid.clone())
        .collect();
    let lethal = sim_c.boss_hp <= 0;
    Some(CombatForecast {
        dies,
        boss_damage: (c.boss_hp - sim_c.boss_hp).max(0),
        boss_heal: (sim_c.boss_hp - c.boss_hp).max(0),
        player_damage: if lethal {
            0
        } else {
            (run.player_hp - sim.player_hp).max(0)
        },
        player_heal: if lethal {
            0
        } else {
            (sim.player_hp - run.player_hp).max(0)
        },
        lethal,
        fatal: sim.phase == RunPhase::Defeat,
    })
}
