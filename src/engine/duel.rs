use crate::engine::acts::DUEL_FOE;
use crate::engine::adventure::create_run_from_deck;
use crate::engine::cards::{
    ability_of_enchant, ability_of_unit, card_def, card_stats, effective_creature_damage,
};
use crate::engine::combat::{
    AbilityHolder, ability_problem, activate_ability, activate_loyalty, begin_player_turn,
    can_block_attacker, damage_duel_walker, deal_damage_to_boss, draw_cards, fire_attack_trigger,
    fire_event, heal_player, is_ready_attacker, loyalty_problem, move_duel_card, play_card_duel,
    playability, resolve_card_spell, resolve_creature_clash_duel, start_combat,
};
use crate::engine::deck::validate_deck;
use crate::engine::rng::Rng;
use crate::engine::types::{
    CardInst, CombatKind, CombatState, ComputedCardStats, DUEL_PROTOCOL, EnchantUnit,
    EnhancementId, Keyword, MAX_BOARD, MAX_HAND, ManaPool, RunPhase, RunState, SimpleResult,
    StackItem, SubPhase, TargetKind, TargetRef, TriggerEvent, Unit, WalkerUnit,
};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::collections::HashSet;

pub const PROTOCOL: u32 = DUEL_PROTOCOL;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DuelPhase {
    Main,
    Block,
    Damage,
    Over,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuelWinner {
    Side(usize),
    Draw,
}

impl Serialize for DuelWinner {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            DuelWinner::Side(s) => serializer.serialize_u64(*s as u64),
            DuelWinner::Draw => serializer.serialize_str("draw"),
        }
    }
}

impl<'de> Deserialize<'de> for DuelWinner {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = DuelWinner;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(f, "0, 1, or \"draw\"")
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Self::Value, E> {
                match v {
                    0 => Ok(DuelWinner::Side(0)),
                    1 => Ok(DuelWinner::Side(1)),
                    _ => Err(E::custom("side must be 0 or 1")),
                }
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Self::Value, E> {
                match v {
                    0 => Ok(DuelWinner::Side(0)),
                    1 => Ok(DuelWinner::Side(1)),
                    _ => Err(E::custom("side must be 0 or 1")),
                }
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                if v == "draw" {
                    Ok(DuelWinner::Draw)
                } else {
                    Err(E::custom("expected \"draw\""))
                }
            }
        }
        deserializer.deserialize_any(Visitor)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuelAttackRow {
    pub uid: String,
    pub blocker: Option<String>,
    pub walker: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DuelStackEntry {
    pub sid: String,
    pub side: usize,
    pub card: CardInst,
    pub stats: ComputedCardStats,
    pub target: Option<TargetRef>,
}

#[derive(Debug, Clone)]
pub struct DuelMatch {
    pub players: [RunState; 2],
    pub turn: usize,
    pub priority: usize,
    pub ply: i32,
    pub phase: DuelPhase,
    pub passes: usize,
    pub stack: Vec<DuelStackEntry>,
    pub attacks: Vec<DuelAttackRow>,
    pub attacked: bool,
    pub drew_with_coins: bool,
    pub winner: Option<DuelWinner>,
    pub revision: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuelDeckInput {
    pub name: String,
    pub cards: Vec<String>,
}

/// Wire-compatible Duel Action matching `duel-rules.js` JSON shape.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum DuelAction {
    Resign,
    Block {
        attacker: String,
        blocker: Option<String>,
    },
    Lock,
    Play {
        uid: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target: Option<TargetRef>,
    },
    Ability {
        uid: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        index: Option<usize>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        target: Option<TargetRef>,
    },
    Attack {
        uids: Vec<String>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        walker: Option<String>,
    },
    Pass,
    Draw,
    End,
}

/// Wire-compatible Public Combat View matching `duel-rules.js` `publicCombat`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PublicCombatView {
    pub hp: i32,
    pub max_hp: i32,
    pub coins: i32,
    pub deck_count: usize,
    pub hand_count: usize,
    pub board: Vec<Unit>,
    pub walkers: Vec<WalkerUnit>,
    pub enchants: Vec<EnchantUnit>,
    pub heat: i32,
    pub max_heat: i32,
    pub mana: ManaPool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuelHandCardView {
    pub uid: String,
    pub id: String,
    #[serde(default)]
    pub enhancements: Vec<EnhancementId>,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub discount: i32,
    pub cost: Option<i32>,
    pub legal: bool,
}

fn is_zero_i32(v: &i32) -> bool {
    *v == 0
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuelAbilityView {
    pub uid: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<usize>,
    pub name: String,
    pub who: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delta: Option<i32>,
    pub target: TargetKind,
    pub legal: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuelStackView {
    pub owner: usize,
    pub id: String,
}

/// Secret-safe wire-compatible view sent to each peer (`duel-rules.js` `viewFor`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DuelView {
    pub you: usize,
    pub turn: usize,
    pub priority: usize,
    pub phase: DuelPhase,
    pub ply: i32,
    pub revision: u64,
    pub winner: Option<DuelWinner>,
    pub attacks: Vec<DuelAttackRow>,
    pub players: [PublicCombatView; 2],
    pub hand: Vec<DuelHandCardView>,
    pub abilities: Vec<DuelAbilityView>,
    pub stack: Vec<DuelStackView>,
    pub may_attack: bool,
    pub may_draw: bool,
}

pub fn create_match(
    host: &DuelDeckInput,
    guest: &DuelDeckInput,
    rng: &mut dyn Rng,
) -> Result<DuelMatch, String> {
    if validate_deck(&host.name, &host.cards).is_err()
        || validate_deck(&guest.name, &guest.cards).is_err()
    {
        return Err("Invalid duel deck".to_string());
    }
    let mut make_player = |deck: &DuelDeckInput| {
        let mut run = create_run_from_deck("duel", deck.name.trim(), &deck.cards, rng);
        run.coins = 0;
        start_combat(&mut run, DUEL_FOE, CombatKind::Duel, rng);
        run
    };
    let p0 = make_player(host);
    let p1 = make_player(guest);
    let first = if rng.next_f64() < 0.5 { 0 } else { 1 };
    Ok(DuelMatch {
        players: [p0, p1],
        turn: first,
        priority: first,
        ply: 1,
        phase: DuelPhase::Main,
        passes: 0,
        stack: Vec::new(),
        attacks: Vec::new(),
        attacked: false,
        drew_with_coins: false,
        winner: None,
        revision: 0,
    })
}

fn split_sides(players: &mut [RunState; 2], side: usize) -> (&mut RunState, &mut RunState) {
    let (left, right) = players.split_at_mut(1);
    if side == 0 {
        (&mut left[0], &mut right[0])
    } else {
        (&mut right[0], &mut left[0])
    }
}

fn connect_side<R>(
    duel: &mut DuelMatch,
    side: usize,
    phase: SubPhase,
    rng: &mut dyn Rng,
    act: impl FnOnce(&mut RunState, &mut RunState, &mut dyn Rng) -> R,
) -> (R, Vec<Unit>) {
    let stack_items: Vec<StackItem> = duel
        .stack
        .iter()
        .map(|item| StackItem {
            sid: item.sid.clone(),
            owner: if item.side == side {
                "player".to_string()
            } else {
                "boss".to_string()
            },
            item_type: "spell".to_string(),
            name: item.stats.def.name.to_string(),
            text: String::new(),
            icon: item.stats.def.icon.to_string(),
            spell: None,
        })
        .collect();

    let ply = duel.ply;
    let (run, rival) = split_sides(&mut duel.players, side);
    let before_board: Vec<Unit>;
    let before_walker_uids: HashSet<String>;
    {
        let c = run.combat.as_mut().unwrap();
        let other = rival.combat.as_mut().unwrap();
        before_board = other.player_board.clone();
        before_walker_uids = other.walkers.iter().map(|w| w.uid.clone()).collect();
        c.boss_board = std::mem::take(&mut other.player_board);
        c.boss_hp = rival.player_hp;
        c.boss_shield = other.shield_left;
        c.bounced_cards.clear();
        c.sub_phase = phase;
        c.turn_id = ply;
        c.stack = stack_items;
    }

    let answer = act(run, rival, rng);

    let (dead, remaining_sids): (Vec<Unit>, HashSet<String>);
    {
        let c = run.combat.as_mut().unwrap();
        let other = rival.combat.as_mut().unwrap();

        let bounced_set: HashSet<String> = c.bounced_cards.iter().cloned().collect();
        let surviving_set: HashSet<String> = c
            .boss_board
            .iter()
            .filter(|u| u.hp > 0)
            .map(|u| u.uid.clone())
            .collect();
        let current_walker_uids: HashSet<String> =
            other.walkers.iter().map(|w| w.uid.clone()).collect();

        dead = before_board
            .into_iter()
            .filter(|u| {
                if bounced_set.contains(&u.uid) || surviving_set.contains(&u.uid) {
                    return false;
                }
                // If removed solely because its Walker died in damage_duel_walker,
                // the walker was already moved and unit was not killed by hp <= 0.
                if let Some(w_uid) = u.walker_uid.as_deref() {
                    if before_walker_uids.contains(w_uid) && !current_walker_uids.contains(w_uid) {
                        return false;
                    }
                }
                true
            })
            .collect();

        rival.player_hp = c.boss_hp;
        other.shield_left = c.boss_shield;
        other.player_board = std::mem::take(&mut c.boss_board)
            .into_iter()
            .filter(|u| u.hp > 0)
            .collect();

        for uid in std::mem::take(&mut c.bounced_cards) {
            move_duel_card(other, &uid, true);
        }
        for unit in &dead {
            move_duel_card(other, &unit.uid, false);
            if let Some(w_uid) = unit.walker_uid.as_deref() {
                move_duel_card(other, w_uid, false);
            }
        }
        other.walkers.retain(|w| {
            !dead
                .iter()
                .any(|unit| unit.walker_uid.as_deref() == Some(w.uid.as_str()))
        });
        if c.empty_draw {
            run.player_hp = 0;
            run.phase = RunPhase::Defeat;
        }
        remaining_sids = c.stack.iter().map(|item| item.sid.clone()).collect();
        c.stack.clear();
    }

    let old_stack = std::mem::take(&mut duel.stack);
    for item in old_stack {
        if remaining_sids.contains(&item.sid) {
            duel.stack.push(item);
        } else if let Some(c) = duel.players[item.side].combat.as_mut() {
            c.discard_pile.push(item.card);
        }
    }

    (answer, dead)
}

fn on_side<R>(
    duel: &mut DuelMatch,
    side: usize,
    phase: SubPhase,
    rng: &mut dyn Rng,
    act: impl FnOnce(&mut RunState, &mut RunState, &mut dyn Rng) -> R,
) -> R {
    let (answer, mut dead) = connect_side(duel, side, phase, rng, act);
    let mut owner = 1 - side;
    while !dead.is_empty() && duel.players.iter().all(|r| r.player_hp > 0) {
        let deaths = dead;
        let (_, next_dead) = connect_side(duel, owner, SubPhase::React, rng, |run, _, rng| {
            for unit in &deaths {
                fire_event(run, TriggerEvent::CatDies, Some(&unit.uid), rng);
            }
        });
        dead = next_dead;
        owner = 1 - owner;
    }

    let hp0 = duel.players[0].player_hp;
    let hp1 = duel.players[1].player_hp;
    if hp0 <= 0 || hp1 <= 0 {
        duel.winner = if hp0 > 0 {
            Some(DuelWinner::Side(0))
        } else if hp1 > 0 {
            Some(DuelWinner::Side(1))
        } else {
            Some(DuelWinner::Draw)
        };
        duel.phase = DuelPhase::Over;
    }
    answer
}

fn public_combat(run: &RunState) -> PublicCombatView {
    let c = run.combat.as_ref().unwrap();
    PublicCombatView {
        hp: run.player_hp,
        max_hp: run.player_max_hp,
        coins: run.coins,
        deck_count: c.draw_pile.len(),
        hand_count: c.hand.len(),
        board: c.player_board.clone(),
        walkers: c.walkers.clone(),
        enchants: c.enchants.clone(),
        heat: c.heat,
        max_heat: c.max_heat,
        mana: c.mana.clone(),
    }
}

fn priority_phase(duel: &DuelMatch, side: usize) -> SubPhase {
    if duel.phase == DuelPhase::Main && duel.turn == side && duel.stack.is_empty() {
        SubPhase::Player
    } else {
        SubPhase::React
    }
}

pub fn view_for(duel: &DuelMatch, side: usize) -> DuelView {
    let run = &duel.players[side];
    let other = &duel.players[1 - side];
    let c = run.combat.as_ref().unwrap();
    let other_c = other.combat.as_ref().unwrap();

    let mut view_run = run.clone();
    if let Some(vc) = view_run.combat.as_mut() {
        vc.boss_board = other_c.player_board.clone();
        vc.sub_phase = priority_phase(duel, side);
        vc.turn_id = duel.ply;
        vc.stack = duel
            .stack
            .iter()
            .map(|item| StackItem {
                sid: item.sid.clone(),
                owner: if item.side == side {
                    "player".to_string()
                } else {
                    "boss".to_string()
                },
                item_type: "spell".to_string(),
                name: item.stats.def.name.to_string(),
                text: String::new(),
                icon: item.stats.def.icon.to_string(),
                spell: None,
            })
            .collect();
    }

    let can_act =
        duel.winner.is_none() && duel.priority == side && duel.phase != DuelPhase::Block;
    let mut abilities = Vec::new();
    if can_act {
        for u in &c.player_board {
            if let Some(ab) = ability_of_unit(u) {
                abilities.push(DuelAbilityView {
                    uid: u.uid.clone(),
                    index: None,
                    name: ab.name.to_string(),
                    who: u.name.clone(),
                    cost: Some(ab.cost),
                    delta: None,
                    target: ab.target,
                    legal: ability_problem(&view_run, AbilityHolder::Unit(u)).is_none(),
                });
            }
        }
        for e in &c.enchants {
            if let Some(ab) = ability_of_enchant(&e.card_id) {
                abilities.push(DuelAbilityView {
                    uid: e.uid.clone(),
                    index: None,
                    name: ab.name.to_string(),
                    who: e.name.clone(),
                    cost: Some(ab.cost),
                    delta: None,
                    target: ab.target,
                    legal: ability_problem(&view_run, AbilityHolder::Enchant(e)).is_none(),
                });
            }
        }
        for w in &c.walkers {
            if let Some(def) = card_def(&w.card_id) {
                for (index, ab) in def.loyalty_abilities.iter().enumerate() {
                    abilities.push(DuelAbilityView {
                        uid: w.uid.clone(),
                        index: Some(index),
                        name: ab.name.to_string(),
                        who: w.name.clone(),
                        cost: None,
                        delta: Some(ab.delta),
                        target: ab.target,
                        legal: loyalty_problem(&view_run, w, index).is_none(),
                    });
                }
            }
        }
    }

    let hand = c
        .hand
        .iter()
        .map(|card| {
            let st = card_stats(card, Some(&view_run));
            DuelHandCardView {
                uid: card.uid.clone(),
                id: card.id.clone(),
                enhancements: card.enhancements.clone(),
                discount: card.discount,
                cost: st.cost,
                legal: can_act && playability(&view_run, card).is_none(),
            }
        })
        .collect();

    let stack = duel
        .stack
        .iter()
        .map(|item| DuelStackView {
            owner: item.side,
            id: item.card.id.clone(),
        })
        .collect();

    let main_ok =
        can_act && duel.turn == side && duel.phase == DuelPhase::Main && duel.stack.is_empty();

    DuelView {
        you: side,
        turn: duel.turn,
        priority: duel.priority,
        phase: duel.phase,
        ply: duel.ply,
        revision: duel.revision,
        winner: duel.winner,
        attacks: duel.attacks.clone(),
        players: [
            public_combat(&duel.players[0]),
            public_combat(&duel.players[1]),
        ],
        hand,
        abilities,
        stack,
        may_attack: main_ok && !duel.attacked,
        may_draw: main_ok
            && !duel.drew_with_coins
            && run.coins >= 3
            && c.hand.len() < MAX_HAND
            && !c.draw_pile.is_empty(),
    }
}

fn target_still_exists(c: &CombatState, target: Option<&TargetRef>) -> bool {
    match target {
        None | Some(TargetRef::Boss) => true,
        Some(TargetRef::Stack { sid }) => c.stack.iter().any(|item| item.sid == *sid),
        Some(TargetRef::FriendlyCreature { uid }) => c.player_board.iter().any(|u| u.uid == *uid),
        Some(TargetRef::EnemyCreature { uid }) => c.boss_board.iter().any(|u| u.uid == *uid),
    }
}

fn resolve_attack(duel: &mut DuelMatch, rng: &mut dyn Rng) {
    let side = duel.turn;
    let attacks = std::mem::take(&mut duel.attacks);
    on_side(duel, side, SubPhase::React, rng, |run, foe, _| {
        for row in &attacks {
            if run.phase != RunPhase::Combat {
                break;
            }
            let attacker = run
                .combat
                .as_ref()
                .and_then(|c| c.player_board.iter().find(|u| u.uid == row.uid).cloned());
            let Some(att) = attacker else {
                continue;
            };
            let blocker_exists = row.blocker.as_deref().and_then(|b_uid| {
                run.combat
                    .as_ref()
                    .and_then(|c| c.boss_board.iter().find(|u| u.uid == b_uid))
                    .map(|u| u.uid.clone())
            });
            if let Some(b_uid) = blocker_exists {
                resolve_creature_clash_duel(
                    run,
                    Some(foe),
                    &att.uid,
                    &b_uid,
                    true,
                    row.walker.as_deref(),
                );
            } else if row.blocker.is_none() || att.kw.contains(&Keyword::Trample) {
                let amount = effective_creature_damage(&att, Some(run), true);
                let dealt = if let Some(w_uid) = row.walker.as_deref() {
                    let has_w = foe
                        .combat
                        .as_ref()
                        .is_some_and(|fc| fc.walkers.iter().any(|w| w.uid == w_uid));
                    if has_w {
                        damage_duel_walker(run, foe, w_uid, amount)
                    } else {
                        0
                    }
                } else {
                    deal_damage_to_boss(run, amount, &att.name, true)
                };
                if att.kw.contains(&Keyword::Lifelink) {
                    heal_player(run, dealt);
                }
            }
        }
    });
    if duel.winner.is_none() {
        duel.phase = DuelPhase::Main;
    }
    duel.priority = side;
}

pub fn apply_action(
    duel: &mut DuelMatch,
    side: usize,
    action: &DuelAction,
    rng: &mut dyn Rng,
) -> SimpleResult {
    if duel.winner.is_some() || side > 1 {
        return SimpleResult::err("Action unavailable");
    }
    if side != duel.priority && !matches!(action, DuelAction::Resign) {
        return SimpleResult::err("Waiting for rival");
    }

    let phase = priority_phase(duel, side);
    let main = duel.phase == DuelPhase::Main && duel.turn == side && duel.stack.is_empty();

    match action {
        DuelAction::Resign => {
            duel.winner = Some(DuelWinner::Side(1 - side));
            duel.phase = DuelPhase::Over;
        }
        DuelAction::Block { attacker, blocker } if duel.phase == DuelPhase::Block => {
            let Some(row_idx) = duel.attacks.iter().position(|a| a.uid == *attacker) else {
                return SimpleResult::err("Invalid attacker");
            };
            match blocker {
                None => {
                    duel.attacks[row_idx].blocker = None;
                }
                Some(b_uid) => {
                    let c = duel.players[side].combat.as_ref().unwrap();
                    let enemy = duel.players[1 - side].combat.as_ref().unwrap();
                    let blk = c.player_board.iter().find(|u| u.uid == *b_uid);
                    let atk = enemy.player_board.iter().find(|u| u.uid == *attacker);
                    let valid = matches!((atk, blk), (Some(a), Some(b)) if can_block_attacker(a, b));
                    if !valid {
                        return SimpleResult::err("Cannot block");
                    }
                    for a in &mut duel.attacks {
                        if a.blocker.as_deref() == Some(b_uid.as_str()) {
                            a.blocker = None;
                        }
                    }
                    duel.attacks[row_idx].blocker = Some(b_uid.clone());
                }
            }
        }
        DuelAction::Lock if duel.phase == DuelPhase::Block => {
            duel.phase = DuelPhase::Damage;
            duel.priority = duel.turn;
            duel.passes = 0;
        }
        _ if duel.phase == DuelPhase::Block => {
            return SimpleResult::err("Choose blockers");
        }
        DuelAction::Play { uid, target } => {
            let mut queued = None;
            let res = on_side(duel, side, phase, rng, |player, _, rng| {
                let (r, q) = play_card_duel(player, uid, target.clone(), rng);
                queued = q;
                r
            });
            if !res.ok {
                return SimpleResult {
                    ok: false,
                    reason: res.reason,
                };
            }
            if let (Some(q), true) = (queued, duel.winner.is_none()) {
                duel.stack.push(DuelStackEntry {
                    sid: format!("spell-{}", duel.revision),
                    side,
                    card: q.card,
                    stats: q.stats,
                    target: q.target,
                });
                duel.priority = 1 - side;
                duel.passes = 0;
            }
        }
        DuelAction::Ability { uid, index, target } => {
            let res = on_side(duel, side, phase, rng, |player, _, rng| {
                if let Some(idx) = index {
                    activate_loyalty(player, uid, *idx, target.clone(), rng)
                } else {
                    activate_ability(player, uid, target.clone(), rng)
                }
            });
            if !res.ok {
                return res;
            }
            duel.passes = 0;
        }
        DuelAction::Attack { uids, walker } if main && !duel.attacked => {
            let unique: HashSet<&String> = uids.iter().collect();
            if uids.is_empty() || uids.len() > MAX_BOARD || unique.len() != uids.len() {
                return SimpleResult::err("Select attackers");
            }
            {
                let c = duel.players[side].combat.as_ref().unwrap();
                let enemy = duel.players[1 - side].combat.as_ref().unwrap();
                let all_ready = uids.iter().all(|uid| {
                    c.player_board
                        .iter()
                        .find(|u| u.uid == *uid)
                        .is_some_and(is_ready_attacker)
                });
                if !all_ready {
                    return SimpleResult::err("Cannot attack");
                }
                if let Some(w_uid) = walker.as_deref() {
                    if !enemy.walkers.iter().any(|w| w.uid == w_uid) {
                        return SimpleResult::err("Invalid target");
                    }
                }
            }
            duel.attacked = true;
            on_side(duel, side, SubPhase::Player, rng, |player, _, rng| {
                for uid in uids {
                    if player.phase != RunPhase::Combat {
                        break;
                    }
                    let exists = player.combat.as_mut().is_some_and(|c| {
                        if let Some(u) = c.player_board.iter_mut().find(|u| u.uid == *uid) {
                            u.tapped = true;
                            true
                        } else {
                            false
                        }
                    });
                    if exists {
                        fire_attack_trigger(player, uid, rng);
                    }
                }
            });
            if duel.winner.is_none() {
                let c = duel.players[side].combat.as_ref().unwrap();
                duel.attacks = uids
                    .iter()
                    .filter(|uid| c.player_board.iter().any(|u| u.uid == **uid))
                    .map(|uid| DuelAttackRow {
                        uid: uid.clone(),
                        blocker: None,
                        walker: walker.clone(),
                    })
                    .collect();
                if !duel.attacks.is_empty() {
                    duel.phase = DuelPhase::Block;
                    duel.priority = 1 - side;
                }
            }
        }
        DuelAction::Pass if !duel.stack.is_empty() || duel.phase == DuelPhase::Damage => {
            duel.passes += 1;
            if duel.passes == 1 {
                duel.priority = 1 - side;
            } else {
                duel.passes = 0;
                duel.priority = duel.turn;
                if let Some(spell) = duel.stack.pop() {
                    on_side(duel, spell.side, SubPhase::React, rng, |player, _, rng| {
                        let exists = {
                            let c = player.combat.as_mut().unwrap();
                            c.discard_pile.push(spell.card.clone());
                            target_still_exists(c, spell.target.as_ref())
                        };
                        if exists {
                            resolve_card_spell(
                                player,
                                &spell.card,
                                &spell.stats,
                                spell.target.as_ref(),
                                rng,
                            );
                        }
                    });
                } else {
                    resolve_attack(duel, rng);
                }
            }
        }
        DuelAction::Draw if main && !duel.drew_with_coins => {
            let ok_draw = {
                let run = &duel.players[side];
                let c = run.combat.as_ref().unwrap();
                run.coins >= 3 && c.hand.len() < MAX_HAND && !c.draw_pile.is_empty()
            };
            if !ok_draw {
                return SimpleResult::err("Action unavailable");
            }
            duel.players[side].coins -= 3;
            duel.drew_with_coins = true;
            draw_cards(duel.players[side].combat.as_mut().unwrap(), 1, rng);
        }
        DuelAction::End if main => {
            if let Some(c) = duel.players[side].combat.as_mut() {
                c.shield_left = 0;
            }
            duel.turn = 1 - side;
            duel.priority = duel.turn;
            duel.ply += 1;
            duel.attacked = false;
            duel.drew_with_coins = false;
            let next_turn = duel.turn;
            on_side(duel, next_turn, SubPhase::Player, rng, |player, _, rng| {
                begin_player_turn(player, rng);
            });
        }
        _ => return SimpleResult::err("Action unavailable"),
    }

    duel.revision += 1;
    SimpleResult::ok()
}
