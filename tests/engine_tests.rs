use magic_pizza_cats::engine::*;
use std::collections::{BTreeMap, HashMap, HashSet};

fn fixed_rng() -> SeqRng {
    SeqRng::default_fixed()
}

fn seeded(seed: u32) -> SeededRng {
    SeededRng::new(seed)
}

fn fight_run(starter: &str, foe_id: &str) -> RunState {
    let mut rng = fixed_rng();
    let mut run = create_run(starter, &mut rng);
    start_combat(&mut run, find_foe_def(foe_id), CombatKind::Fight, &mut rng);
    run
}

fn refuel(combat: &mut CombatState, amount: i32) {
    combat.heat = amount;
    combat.mana = ManaPool::wild_only(amount);
}

fn finish(run: &mut RunState) {
    let spell = instantiate_card("blaze_spell", &[]);
    let uid = spell.uid.clone();
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_hp = 2;
        refuel(c, 5);
        c.hand = vec![spell];
    }
    let mut rng = fixed_rng();
    assert!(play_card(run, &uid, Some(TargetRef::Boss), &mut rng).ok);
}

fn visit(run: &mut RunState, target_type: StopType, rng: &mut dyn Rng) -> MapNode {
    for attempt in 0..50u32 {
        if let Some(map) = run.map.as_ref() {
            if let Some(node) = map.nodes.iter().find(|n| n.node_type == target_type).cloned() {
                let from = map
                    .nodes
                    .iter()
                    .find(|n| n.next.contains(&node.id))
                    .map(|n| n.id.clone());
                run.phase = RunPhase::Map;
                run.node_id = from;
                assert!(travel_to(run, &node.id, rng).ok);
                return node;
            }
        }
        let mut r = seeded(attempt + 1);
        run.map = create_run("house", &mut r).map;
    }
    panic!("no {target_type:?} on any map");
}

fn make_cat(uid: &str, atk: i32, hp: i32, kw: &[Keyword]) -> Unit {
    Unit {
        uid: uid.to_string(),
        card_uid: None,
        card_id: None,
        sprite: None,
        name: uid.to_string(),
        icon: "🐱".to_string(),
        color: Color::Basil,
        atk,
        hp,
        max_hp: hp,
        kw: kw.to_vec(),
        enhancements: Vec::new(),
        holo_mult: 1.0,
        trigger_count: 1,
        sick: false,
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

fn settle(run: &mut RunState, rng: &mut dyn Rng) {
    for _ in 0..12 {
        if run.phase != RunPhase::Combat
            || run.combat.as_ref().is_none_or(|c| c.sub_phase != SubPhase::Boss)
        {
            break;
        }
        pass_priority(run, rng);
    }
}

fn to_next_turn(run: &mut RunState, rng: &mut dyn Rng) {
    for _ in 0..12 {
        if run.phase != RunPhase::Combat
            || run.combat.as_ref().is_none_or(|c| c.sub_phase == SubPhase::Player)
        {
            break;
        }
        if run.combat.as_ref().unwrap().sub_phase == SubPhase::Boss {
            pass_priority(run, rng);
        } else {
            resolve_blocks_and_start_player_turn(run, rng);
        }
    }
}

fn seat_unit(run: &mut RunState, card_id: &str) -> String {
    let inst = instantiate_card(card_id, &[]);
    let cid = inst.uid.clone();
    let saved = run.combat.as_ref().unwrap().heat;
    {
        let c = run.combat.as_mut().unwrap();
        c.hand.push(inst);
        refuel(c, 10);
    }
    let mut rng = fixed_rng();
    let played = play_card(run, &cid, None, &mut rng);
    assert!(played.ok, "{card_id} can be played: {:?}", played.reason);
    let c = run.combat.as_mut().unwrap();
    c.heat = saved;
    if played.walker {
        c.walkers.last().unwrap().uid.clone()
    } else {
        let u = c.player_board.last_mut().unwrap();
        u.sick = false;
        u.tapped = false;
        u.uid.clone()
    }
}

fn cast_enchant(run: &mut RunState, card_id: &str) -> String {
    let inst = instantiate_card(card_id, &[]);
    let cid = inst.uid.clone();
    let saved = run.combat.as_ref().unwrap().heat;
    {
        let c = run.combat.as_mut().unwrap();
        c.hand.push(inst);
        refuel(c, 10);
    }
    let mut rng = fixed_rng();
    let played = play_card(run, &cid, None, &mut rng);
    assert!(played.ok, "{card_id} can be cast: {:?}", played.reason);
    let c = run.combat.as_mut().unwrap();
    c.heat = saved;
    c.enchants.last().unwrap().uid.clone()
}

// --- 1..44: Core Adventure & Combat Tests (from kds_cards.test.js) -----------

#[test]
fn new_run_starts_on_road_with_choice_of_first_stops() {
    let mut rng = seeded(1);
    let mut run = create_run("woodfired", &mut rng);
    assert_eq!(run.phase, RunPhase::Map);
    assert_eq!(run.act_index, 0);
    assert_eq!(run.deck.len(), 16);
    assert_eq!(run.deck.iter().filter(|c| is_pantry(c)).count(), 6);
    assert!(run.combat.is_none());
    assert_eq!(ACTS.len(), 5);
    let open = available_nodes(&run);
    assert!(open.len() >= 2, "there is a choice from the first step");
    assert!(!travel_to(&mut run, "boss", &mut rng).ok, "no jumping ahead");

    let mut r2 = seeded(2);
    let tr = travel_to(&mut run, &open[0], &mut r2);
    assert_eq!(tr.stop_type, Some(StopType::Fight));
    assert_eq!(run.phase, RunPhase::Combat);
    let c = run.combat.as_ref().unwrap();
    assert_eq!(c.hand.len(), 7);
    assert_eq!(c.heat, 1);
    assert_eq!(c.max_heat, 1);
    assert!(ACTS[0].foes.iter().any(|f| f.id == c.boss_id));
}

#[test]
fn every_act_map_branches_never_crosses_and_puts_eleven_stops_before_rival() {
    assert!(FLOORS >= 10);
    for seed in 1..=400u32 {
        let mut rng = seeded(seed);
        let run = create_run("house", &mut rng);
        let map = run.map.as_ref().unwrap();
        let mut by_id: HashMap<&str, &MapNode> = HashMap::new();
        for n in &map.nodes {
            by_id.insert(n.id.as_str(), n);
        }
        by_id.insert(map.boss.id.as_str(), &map.boss);

        let mut reached: HashSet<&str> = map
            .nodes
            .iter()
            .filter(|n| n.floor == 0)
            .map(|n| n.id.as_str())
            .collect();

        for node in &map.nodes {
            assert!(
                reached.contains(node.id.as_str()),
                "seed {seed}: {} cannot be reached",
                node.id
            );
            assert!(!node.next.is_empty(), "seed {seed}: {} is a dead end", node.id);
            for id in &node.next {
                let to = by_id[id.as_str()];
                assert_eq!(to.floor, node.floor + 1);
                if to.node_type != StopType::Boss {
                    assert!((to.lane - node.lane).abs() <= 1.0);
                }
                reached.insert(id.as_str());
                let crossing = map.nodes.iter().any(|o| {
                    o.floor == node.floor
                        && (o.lane - to.lane).abs() < 0.01
                        && (to.lane - node.lane).abs() > 0.01
                        && o.next
                            .contains(&format!("f{}l{}", to.floor, node.lane as usize))
                });
                assert!(
                    to.node_type == StopType::Boss || !crossing,
                    "seed {seed}: roads cross at floor {}",
                    node.floor
                );
                if matches!(node.node_type, StopType::Elite | StopType::Shop | StopType::Rest) {
                    assert_ne!(
                        to.node_type, node.node_type,
                        "seed {seed}: two {:?}s running",
                        node.node_type
                    );
                }
            }
            if node.floor == 0 {
                assert_eq!(node.node_type, StopType::Fight);
            }
            if node.floor == 5 {
                assert_eq!(node.node_type, StopType::Treasure);
            }
            if node.floor == FLOORS - 1 {
                assert_eq!(node.node_type, StopType::Rest);
            }
        }
        assert!(reached.contains("boss"));
        assert!(
            map.nodes.iter().any(|n| n.node_type == StopType::Shop),
            "seed {seed}: no tavern"
        );
        assert!(
            map.nodes.iter().any(|n| n.node_type == StopType::Elite),
            "seed {seed}: no elite"
        );
    }
}

#[test]
fn beating_all_five_rival_pizzerias_wins_the_run() {
    let mut rng = seeded(3);
    let mut run = create_run("house", &mut rng);
    for act in 0..ACTS.len() {
        assert_eq!(run.act_index, act);
        assert_eq!(run.phase, RunPhase::Map);
        let last_id = run
            .map
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .find(|n| n.floor == FLOORS - 1)
            .unwrap()
            .id
            .clone();
        run.node_id = Some(last_id);
        assert_eq!(available_nodes(&run), vec!["boss".to_string()]);
        let mut r_boss = seeded((act as u32) + 10);
        travel_to(&mut run, "boss", &mut r_boss);
        assert_eq!(run.combat.as_ref().unwrap().boss_id, ACTS[act].boss.id);
        finish(&mut run);
        assert_eq!(run.act_clears.len(), act + 1);
        assert_eq!(run.act_clears[act].act, act + 1);
        assert_eq!(run.act_clears[act].boss, ACTS[act].boss.name);
        if act == ACTS.len() - 1 {
            break;
        }
        assert_eq!(run.phase, RunPhase::Reward);
        let r_choices = run
            .reward
            .as_ref()
            .unwrap()
            .relic_choices
            .clone()
            .unwrap();
        assert_eq!(r_choices.len(), 3);
        assert!(take_reward_relic(&mut run, &r_choices[0]).ok);
        assert!(!take_reward_relic(&mut run, &r_choices[1]).ok);
        let card_uid = run.reward.as_ref().unwrap().cards[0].uid.clone();
        let mut r_leave = seeded((act as u32) + 20);
        assert!(!take_reward_card(&mut run, &card_uid, &mut r_leave).left);
        assert!(leave_stop(&mut run, &mut r_leave));
    }
    assert_eq!(run.phase, RunPhase::Victory);
}

#[test]
fn fights_pay_a_card_elites_pay_chef_joker_and_defeat_ends_run() {
    let mut r4 = seeded(4);
    let mut run = create_run("woodfired", &mut r4);
    let first = available_nodes(&run)[0].clone();
    let mut r5 = seeded(5);
    travel_to(&mut run, &first, &mut r5);
    let coins = run.coins;
    let cards = run.deck.len();
    finish(&mut run);
    assert_eq!(run.phase, RunPhase::Reward);
    assert_eq!(run.reward.as_ref().unwrap().cards.len(), 3);
    assert!(run.coins > coins);
    let choice_uid = run.reward.as_ref().unwrap().cards[1].uid.clone();
    let mut r7 = seeded(7);
    assert!(take_reward_card(&mut run, &choice_uid, &mut r7).left);
    assert_eq!(run.phase, RunPhase::Map);
    assert_eq!(run.deck.len(), cards + 1);

    visit(&mut run, StopType::Elite, &mut r7);
    assert!(BOSS_TIERS[0]
        .iter()
        .any(|b| b.id == run.combat.as_ref().unwrap().boss_id));
    finish(&mut run);
    let rel = run.reward.as_ref().unwrap().relic.clone().unwrap();
    assert!(run.relics.contains(&rel));
    assert_eq!(run.elites_defeated.len(), 1);
    assert_eq!(run.act_clears.len(), 0);
    leave_stop(&mut run, &mut r7);

    visit(&mut run, StopType::Fight, &mut r7);
    run.relics.clear();
    run.player_hp = 1;
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board = vec![make_cat("biter", 9, 9, &[])];
        c.player_board.clear();
        c.hand.clear();
    }
    let mut r6 = seeded(6);
    end_player_turn(&mut run, &mut r6);
    assert_eq!(run.phase, RunPhase::Defeat);
    assert!(available_nodes(&run).is_empty());
}

#[test]
fn rivals_change_their_rules_once_at_half_health() {
    let mut r8 = seeded(8);
    let mut run = create_run("woodfired", &mut r8);
    let mut r9 = seeded(9);
    start_combat(&mut run, ACTS[0].boss, CombatKind::Boss, &mut r9);
    let spells = vec![
        instantiate_card("blaze_spell", &[]),
        instantiate_card("blaze_spell", &[]),
    ];
    let s0 = spells[0].uid.clone();
    let s1 = spells[1].uid.clone();
    let before = {
        let c = run.combat.as_mut().unwrap();
        c.boss_board.clear();
        refuel(c, 9);
        c.boss_hp = (c.boss_max_hp / 2) + 2;
        c.hand = spells;
        c.boss_passive.clone()
    };
    play_card(&mut run, &s0, Some(TargetRef::Boss), &mut r9);
    {
        let c = run.combat.as_ref().unwrap();
        assert!(c.phase2);
        assert_ne!(c.boss_passive, before);
        assert_eq!(
            c.boss_board.len(),
            ACTS[0].boss.phase2.unwrap().arrivals.len()
        );
    }
    let hp = run.combat.as_ref().unwrap().boss_hp;
    run.combat.as_mut().unwrap().player_board = vec![make_cat("hitter", 4, 4, &[])];
    attack_with_creature(&mut run, "hitter", &TargetRef::Boss);
    assert_eq!(run.combat.as_ref().unwrap().boss_hp, hp - 3);
    play_card(&mut run, &s1, Some(TargetRef::Boss), &mut r9);
    assert_eq!(
        run.combat.as_ref().unwrap().boss_board.len(),
        ACTS[0].boss.phase2.unwrap().arrivals.len()
    );

    let mut r10 = seeded(10);
    start_combat(&mut run, ACTS[4].boss, CombatKind::Boss, &mut r10);
    let spell = instantiate_card("blaze_spell", &[]);
    let suid = spell.uid.clone();
    let half = {
        let nonna = run.combat.as_mut().unwrap();
        refuel(nonna, 9);
        nonna.boss_hp = (nonna.boss_max_hp / 2) + 1;
        nonna.hand = vec![spell];
        nonna.boss_hp
    };
    play_card(&mut run, &suid, Some(TargetRef::Boss), &mut r10);
    assert_eq!(
        run.combat.as_ref().unwrap().boss_hp,
        half - 4 + ACTS[4].boss.phase2.unwrap().heal
    );
}

#[test]
fn acts_toughen_ordinary_foes_and_rivals_while_elites_keep_their_measure() {
    let mut r11 = seeded(11);
    let mut run = create_run("house", &mut r11);
    let foe = ACTS[0].foes[0];
    let grit = ACTS[0].grit;
    let mut z = SeqRng::constant(0.0);
    start_combat(&mut run, foe, CombatKind::Fight, &mut z);
    {
        let c = run.combat.as_ref().unwrap();
        assert_eq!(c.boss_hp, ((foe.hp as f64) * grit.hp).round() as i32);
        assert_eq!(c.boss_board.len(), grit.waiting);
        assert_eq!(c.boss_board[0].atk, foe.minions[0].atk + grit.atk);
    }
    let elite = BOSS_TIERS[4][0];
    run.act_index = 4;
    start_combat(&mut run, elite, CombatKind::Elite, &mut z);
    {
        let c = run.combat.as_ref().unwrap();
        assert_eq!(
            c.boss_hp,
            ((elite.hp as f64) * ACTS[4].grit.elite).round() as i32
        );
        assert_eq!(c.boss_board.len(), elite.start_minions.len());
    }
}

#[test]
fn curses_clog_hand_bite_at_end_of_turn_and_can_be_put_out() {
    let mut run = fight_run("woodfired", "alley_rats");
    let crust = instantiate_card("burnt_crust", &[]);
    let mold = instantiate_card("moldy_dough", &[]);
    let fire = instantiate_card("grease_fire", &[]);
    let bill = instantiate_card("unpaid_invoice", &[]);
    let crust_uid = crust.uid.clone();
    let fire_uid = fire.uid.clone();
    {
        let c = run.combat.as_mut().unwrap();
        c.hand = vec![crust, fire];
        refuel(c, 2);
    }
    let mut rng = fixed_rng();
    assert!(!play_card(&mut run, &crust_uid, None, &mut rng).ok);
    assert!(play_card(&mut run, &fire_uid, None, &mut rng).ok);
    {
        let c = run.combat.as_ref().unwrap();
        assert_eq!(c.heat, 1);
        assert!(!c.discard_pile.iter().any(|x| x.uid == fire_uid));
    }
    {
        let c = run.combat.as_mut().unwrap();
        c.hand = vec![mold, bill];
        c.boss_board.clear();
        c.player_board.clear();
    }
    run.coins = 9;
    let hp = run.player_hp;
    let mut r9 = SeqRng::constant(0.9);
    end_player_turn(&mut run, &mut r9);
    assert_eq!(run.player_hp, hp - 1);
    assert_eq!(run.coins, 7);
}

#[test]
fn tavern_sells_deck_work_and_only_charges_once_card_chosen() {
    let mut r12 = seeded(12);
    let mut run = create_run("house", &mut r12);
    visit(&mut run, StopType::Shop, &mut r12);
    assert_eq!(run.phase, RunPhase::Shop);
    assert_eq!(run.shop.as_ref().unwrap().cards.len(), 3);
    assert!(!run.shop.as_ref().unwrap().relics.is_empty());

    run.coins = 50;
    let mut r13 = seeded(13);
    assert!(open_shop_pack(&mut run, "recipe_pack", &mut r13).ok);
    let chosen = match run.shop.as_ref().unwrap().open_pack.as_ref().unwrap() {
        OpenPackState::Recipe { choices } => choices[0],
        _ => panic!("expected recipe pack"),
    };
    assert!(pick_recipe_enhancement(&mut run, chosen));
    let pantry_uid = run.deck.iter().find(|c| is_pantry(c)).unwrap().uid.clone();
    let target_uid = run.deck.iter().find(|c| !is_pantry(c)).unwrap().uid.clone();
    assert!(!apply_deck_action(&mut run, &pantry_uid).ok);
    assert!(apply_deck_action(&mut run, &target_uid).ok);
    assert!(run
        .deck
        .iter()
        .find(|c| c.uid == target_uid)
        .unwrap()
        .enhancements
        .contains(&chosen));

    let coins = run.coins;
    let count = run.deck.len();
    let clone_cost = run.shop.as_ref().unwrap().clone_cost;
    assert!(start_shop_work(&mut run, DeckPickKind::Clone));
    assert_eq!(run.coins, coins);
    assert!(apply_deck_action(&mut run, &target_uid).ok);
    assert_eq!(run.coins, coins - clone_cost);
    assert_eq!(run.deck.len(), count + 1);
    assert!(!start_shop_work(&mut run, DeckPickKind::Clone));

    assert!(start_shop_work(&mut run, DeckPickKind::Trim));
    run.pick = None;
    assert_eq!(run.coins, coins - clone_cost);
    assert!(leave_stop(&mut run, &mut r13));
    assert_eq!(run.phase, RunPhase::Map);
}

#[test]
fn break_room_allows_one_thing_walk_in_fridge_gives_chef_joker() {
    let mut r14 = seeded(14);
    let mut run = create_run("fortress", &mut r14);
    visit(&mut run, StopType::Rest, &mut r14);
    run.player_hp = 10;
    assert!(rest_nap(&mut run));
    assert_eq!(
        run.player_hp,
        10 + ((run.player_max_hp as f64) * REST_HEAL).ceil() as i32
    );
    assert!(!rest_nap(&mut run));
    assert!(!rest_toss(&mut run));
    leave_stop(&mut run, &mut r14);

    visit(&mut run, StopType::Rest, &mut r14);
    assert!(rest_season(&mut run));
    let target = run.deck.iter().find(|c| !is_pantry(c)).unwrap().uid.clone();
    assert!(apply_deck_action(&mut run, &target).ok);
    assert!(run.rest.as_ref().unwrap().done);
    leave_stop(&mut run, &mut r14);

    visit(&mut run, StopType::Treasure, &mut r14);
    assert_eq!(run.phase, RunPhase::Treasure);
    let rel = run.treasure.as_ref().unwrap().relic.clone().unwrap();
    assert!(run.relics.contains(&rel));
    leave_stop(&mut run, &mut r14);
    assert_eq!(run.phase, RunPhase::Map);
}

#[test]
fn every_mystery_order_choice_plays_out_lucky_or_not() {
    for event in EVENTS {
        for choice in event.choices {
            for luck in [0.01_f64, 0.99_f64] {
                let mut r15 = seeded(15);
                let mut run = create_run("truffle", &mut r15);
                visit(&mut run, StopType::Event, &mut r15);
                run.event.as_mut().unwrap().id = event.id.to_string();
                run.coins = 60;
                assert!(!leave_stop(&mut run, &mut r15));
                let mut r_luck = SeqRng::constant(luck);
                let result = choose_event(&mut run, choice.id, &mut r_luck);
                assert!(result.ok, "{}/{}", event.id, choice.id);
                assert!(run.player_hp >= 1 && run.coins >= 0);
                assert!(run.deck.iter().all(|c| card_def(&c.id).is_some()));
                if result.fight {
                    assert_eq!(run.phase, RunPhase::Combat);
                    continue;
                }
                assert!(!run.event.as_ref().unwrap().result.as_ref().unwrap().text.is_empty());
                if let Some(pick) = run.pick.clone() {
                    let target = run
                        .deck
                        .iter()
                        .find(|card| {
                            let kind = card_def(&card.id).unwrap().kind;
                            !matches!(kind, CardKind::Curse | CardKind::Mana)
                                && pick
                                    .enhancement_id
                                    .is_none_or(|e| !card.enhancements.contains(&e))
                        })
                        .unwrap()
                        .uid
                        .clone();
                    assert!(apply_deck_action(&mut run, &target).ok);
                }
                assert!(leave_stop(&mut run, &mut r15));
                assert_eq!(run.phase, RunPhase::Map);
            }
        }
    }
    let mut r16 = seeded(16);
    let mut run = create_run("house", &mut r16);
    visit(&mut run, StopType::Event, &mut r16);
    run.event.as_mut().unwrap().id = "confessional".to_string();
    run.coins = 60;
    run.deck.push(instantiate_card("burnt_crust", &[]));
    run.deck.push(instantiate_card("moldy_dough", &[]));
    choose_event(&mut run, "confess", &mut r16);
    assert!(run.deck.iter().all(|c| !is_curse(c)));
}

#[test]
fn gauntlet_run_saved_part_way_takes_up_road_at_same_act() {
    let old = serde_json::json!({
        "runId": "old",
        "starterId": "truffle",
        "phase": "shop",
        "boutIndex": 2,
        "playerHp": 20,
        "coins": 9,
        "relics": ["tip_jar", "retired_joker"],
        "deck": [
            { "uid": "a", "id": "pep_prowler", "enhancements": ["holo"] },
            { "uid": "b", "id": "retired_card" }
        ]
    });
    let mut r17 = seeded(17);
    let run = upgrade_run_value(old.clone(), &mut r17).unwrap();
    assert_eq!(run.run_id, "old");
    assert_eq!(run.phase, RunPhase::Map);
    assert_eq!(run.act_index, 2);
    assert_eq!(run.player_hp, 25);
    assert_eq!(run.coins, 9);
    assert_eq!(run.relics, vec!["tip_jar".to_string()]);
    let non_pantry: Vec<&str> = run
        .deck
        .iter()
        .filter(|c| !is_pantry(c))
        .map(|c| c.id.as_str())
        .collect();
    assert_eq!(non_pantry, vec!["pep_prowler"]);
    assert!(run.deck.iter().filter(|c| is_pantry(c)).count() >= 5);

    let re_upgraded = upgrade_run(run.clone(), &mut r17).unwrap();
    assert_eq!(re_upgraded, run);

    let mut vic = old.clone();
    vic["phase"] = serde_json::json!("victory");
    assert!(upgrade_run_value(vic, &mut r17).is_none());
    assert!(upgrade_run_value(serde_json::Value::Null, &mut r17).is_none());
}

#[test]
fn balatro_enhancements_modify_card_stats_cost_holo_and_golden() {
    let card = instantiate_card(
        "pep_prowler",
        &[
            EnhancementId::ExtraCheese,
            EnhancementId::Holo,
            EnhancementId::Golden,
            EnhancementId::Charred,
        ],
    );
    let st = card_stats(&card, None);
    assert_eq!(st.cost, Some(1));
    assert_eq!(st.atk, 7);
    assert_eq!(st.hp, 4);
    assert!(st.kw.contains(&Keyword::FirstStrike));
    assert_eq!(st.holo_mult, 1.5);
    assert_eq!(st.coin_on_play, 2);
}

#[test]
fn mtg_keywords_flying_first_strike_trample() {
    let mut run = fight_run("woodfired", "alley_rats");
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board = vec![make_cat("b_def", 3, 3, &[Keyword::Defender])];
        c.player_board = vec![
            make_cat("p_fly", 3, 2, &[Keyword::Flying]),
            make_cat("p_tramp", 6, 5, &[Keyword::FirstStrike, Keyword::Trample]),
        ];
    }
    {
        let c = run.combat.as_ref().unwrap();
        assert!(!can_attack_target(c, &c.player_board[1], &TargetRef::Boss));
        assert!(can_attack_target(
            c,
            &c.player_board[1],
            &TargetRef::EnemyCreature {
                uid: "b_def".into()
            }
        ));
        assert!(can_attack_target(c, &c.player_board[0], &TargetRef::Boss));
    }
    let start_boss_hp = run.combat.as_ref().unwrap().boss_hp;
    attack_with_creature(&mut run, "p_fly", &TargetRef::Boss);
    assert_eq!(run.combat.as_ref().unwrap().boss_hp, start_boss_hp - 3);

    let before_trample = run.combat.as_ref().unwrap().boss_hp;
    attack_with_creature(
        &mut run,
        "p_tramp",
        &TargetRef::EnemyCreature {
            uid: "b_def".into(),
        },
    );
    let c = run.combat.as_ref().unwrap();
    assert_eq!(c.player_board.iter().find(|u| u.uid == "p_tramp").unwrap().hp, 5);
    assert!(!c.boss_board.iter().any(|u| u.uid == "b_def"));
    assert_eq!(c.boss_hp, before_trample - 3);
}

#[test]
fn deathtouch_and_lifelink_work_in_creature_combat() {
    let mut run = fight_run("truffle", "alley_rats");
    run.player_hp = 15;
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board = vec![make_cat("b_big", 1, 12, &[])];
        c.player_board = vec![make_cat(
            "p_dt",
            2,
            2,
            &[Keyword::Deathtouch, Keyword::Lifelink, Keyword::FirstStrike],
        )];
    }
    attack_with_creature(
        &mut run,
        "p_dt",
        &TargetRef::EnemyCreature {
            uid: "b_big".into(),
        },
    );
    assert!(run.combat.as_ref().unwrap().boss_board.is_empty());
    assert_eq!(run.player_hp, 17);
}

#[test]
fn chef_relics_double_skillet_and_burnt_catalyst() {
    let mut run = fight_run("woodfired", "alley_rats");
    run.relics.push("double_skillet".into());
    run.relics.push("burnt_catalyst".into());
    let spell = instantiate_card("blaze_spell", &[EnhancementId::Holo]);
    let suid = spell.uid.clone();
    {
        let c = run.combat.as_mut().unwrap();
        refuel(c, 5);
        c.hand = vec![spell];
        c.boss_hp = 30;
        c.boss_max_hp = 30;
    }
    let mut rng = fixed_rng();
    assert!(play_card(&mut run, &suid, Some(TargetRef::Boss), &mut rng).ok);
    assert_eq!(run.combat.as_ref().unwrap().boss_hp, 12);
}

#[test]
fn interactive_mtg_block_phase_enforces_flying_reach() {
    let mut run = fight_run("fortress", "alley_rats");
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board = vec![make_cat("e_fly", 3, 2, &[Keyword::Flying])];
        c.player_board = vec![
            make_cat("p_ground", 1, 5, &[Keyword::Defender]),
            make_cat("p_reach", 4, 3, &[Keyword::Reach]),
        ];
        c.sub_phase = SubPhase::Block;
        c.incoming_attackers = vec![IncomingAttack {
            attacker_uid: "e_fly".into(),
            blocker_uid: None,
            walker_uid: None,
        }];
    }
    assert!(!assign_blocker(&mut run, Some("p_ground"), "e_fly"));
    assert!(assign_blocker(&mut run, Some("p_reach"), "e_fly"));
    let mut rng = fixed_rng();
    resolve_blocks_and_start_player_turn(&mut run, &mut rng);
    settle(&mut run, &mut rng);
    let c = run.combat.as_ref().unwrap();
    assert_eq!(c.sub_phase, SubPhase::Player);
    assert_eq!(c.turn, 2);
    assert_eq!(c.max_heat, 1);
    assert!(c.boss_board.is_empty());
}

#[test]
fn mtg_reaction_step_combat_trick() {
    let mut run = fight_run("woodfired", "alley_rats");
    let hot_honey = instantiate_card("hot_honey_spell", &[]);
    let creature = instantiate_card("oven_spark_kit", &[]);
    let hh_uid = hot_honey.uid.clone();
    let cr_uid = creature.uid.clone();
    {
        let c = run.combat.as_mut().unwrap();
        refuel(c, 5);
        c.boss_hp = 20;
        c.boss_max_hp = 20;
        c.player_board = vec![make_cat("p_cat", 2, 2, &[Keyword::Haste])];
        c.boss_board = vec![make_cat("b_guard", 2, 4, &[Keyword::Defender])];
        c.hand = vec![hot_honey, creature];
    }
    assert!(toggle_declared_attacker(&mut run, "p_cat"));
    let res = commit_attackers(&mut run, true);
    assert!(res.ok && !res.resolved && res.blockers == 1);
    {
        let c = run.combat.as_ref().unwrap();
        assert_eq!(c.sub_phase, SubPhase::React);
        assert_eq!(c.attack_pairings.len(), 1);
        assert_eq!(c.attack_pairings[0].blocker_uid.as_deref(), Some("b_guard"));
    }
    let mut rng = fixed_rng();
    assert!(!play_card(&mut run, &cr_uid, None, &mut rng).ok);
    assert!(
        play_card(
            &mut run,
            &hh_uid,
            Some(TargetRef::FriendlyCreature {
                uid: "p_cat".into()
            }),
            &mut rng
        )
        .ok
    );
    {
        let cat = &run.combat.as_ref().unwrap().player_board[0];
        assert_eq!(cat.atk, 5);
        assert!(cat.kw.contains(&Keyword::FirstStrike));
    }
    assert!(resolve_attack_damage(&mut run));
    let c = run.combat.as_ref().unwrap();
    assert_eq!(c.sub_phase, SubPhase::Player);
    assert_eq!(c.player_board[0].hp, 2);
    assert!(!c.boss_board.iter().any(|u| u.uid == "b_guard"));
}

#[test]
fn reaction_step_bouncing_blocker_clears_lane() {
    let mut run = fight_run("truffle", "alley_rats");
    let bounce = instantiate_card("peel_bounce", &[]);
    let b_uid = bounce.uid.clone();
    {
        let c = run.combat.as_mut().unwrap();
        refuel(c, 5);
        c.boss_hp = 20;
        c.boss_max_hp = 20;
        c.player_board = vec![make_cat("p_cat2", 4, 2, &[Keyword::Haste])];
        c.boss_board = vec![make_cat("b_wall", 1, 5, &[Keyword::Defender])];
        c.hand = vec![bounce];
    }
    declare_all_attackers(&mut run);
    commit_attackers(&mut run, true);
    assert_eq!(run.combat.as_ref().unwrap().sub_phase, SubPhase::React);
    assert_eq!(
        run.combat.as_ref().unwrap().attack_pairings[0]
            .blocker_uid
            .as_deref(),
        Some("b_wall")
    );
    let mut rng = fixed_rng();
    assert!(
        play_card(
            &mut run,
            &b_uid,
            Some(TargetRef::EnemyCreature {
                uid: "b_wall".into()
            }),
            &mut rng
        )
        .ok
    );
    assert!(run.combat.as_ref().unwrap().attack_pairings[0]
        .blocker_uid
        .is_none());
    resolve_attack_damage(&mut run);
    assert_eq!(run.combat.as_ref().unwrap().boss_hp, 16);
}

#[test]
fn blocks_start_empty_and_forecast_does_not_touch_run() {
    let mut run = fight_run("house", "alley_rats");
    {
        let c = run.combat.as_mut().unwrap();
        c.player_board = vec![make_cat("wall", 1, 6, &[]), make_cat("biter", 3, 1, &[])];
        let mut brute = make_cat("brute", 4, 3, &[]);
        brute.sick = true;
        let mut rat = make_cat("rat", 2, 1, &[]);
        rat.sick = true;
        c.boss_board = vec![brute, rat];
        c.hand.clear();
    }
    let mut rng = fixed_rng();
    end_player_turn(&mut run, &mut rng);
    {
        let c = run.combat.as_ref().unwrap();
        assert_eq!(c.sub_phase, SubPhase::Block);
        assert!(c.incoming_attackers.len() >= 2);
        assert!(c.incoming_attackers.iter().all(|e| e.blocker_uid.is_none()));
    }
    let before = save_run_json(&run);
    let open = forecast_combat(&run).unwrap();
    let incoming: i32 = {
        let c = run.combat.as_ref().unwrap();
        c.incoming_attackers
            .iter()
            .map(|e| {
                c.boss_board
                    .iter()
                    .find(|u| u.uid == e.attacker_uid)
                    .unwrap()
                    .atk
            })
            .sum()
    };
    assert_eq!(open.player_damage, incoming);
    assert!(open.dies.is_empty());

    assert!(assign_blocker(&mut run, Some("biter"), "brute"));
    let mut blocked = forecast_combat(&run).unwrap();
    blocked.dies.sort();
    assert_eq!(blocked.dies, vec!["biter", "brute"]);
    let brute_atk = run
        .combat
        .as_ref()
        .unwrap()
        .boss_board
        .iter()
        .find(|u| u.uid == "brute")
        .unwrap()
        .atk;
    assert_eq!(blocked.player_damage, incoming - brute_atk);

    assert!(clear_blocks(&mut run));
    assert_eq!(save_run_json(&run), before);
}

#[test]
fn declared_attackers_forecast_unblocked_until_boss_answers() {
    let mut run = fight_run("woodfired", "alley_rats");
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_hp = 5;
        c.boss_max_hp = 20;
        c.player_board = vec![make_cat("a", 3, 2, &[]), make_cat("b", 2, 2, &[])];
        c.boss_board.clear();
    }
    assert!(forecast_combat(&run).is_none());
    toggle_declared_attacker(&mut run, "a");
    let f1 = forecast_combat(&run).unwrap();
    assert_eq!(f1.boss_damage, 3);
    assert!(!f1.lethal);
    assert_eq!(declare_all_attackers(&mut run), 2);
    assert!(forecast_combat(&run).unwrap().lethal);
    let c = run.combat.as_ref().unwrap();
    assert_eq!(c.boss_hp, 5);
    assert_eq!(run.phase, RunPhase::Combat);
    assert_eq!(c.sub_phase, SubPhase::Player);
    assert!(c.player_board.iter().all(|u| !u.tapped));
}

#[test]
fn oven_heat_does_not_grow_by_itself_pantry_cards_make_it() {
    let mut run = fight_run("woodfired", "alley_rats");
    let first = instantiate_card("pantry_red", &[]);
    let second = instantiate_card("pantry_blue", &[]);
    let f_uid = first.uid.clone();
    let s_uid = second.uid.clone();
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board.clear();
        c.hand = vec![first, second];
    }
    let mut rng = fixed_rng();
    let res = play_card(&mut run, &f_uid, None, &mut rng);
    assert!(res.ok && res.pantry);
    {
        let c = run.combat.as_ref().unwrap();
        assert_eq!((c.heat, c.max_heat), (2, 2));
        assert_eq!(c.pantry_row.len(), 1);
        assert!(!c.discard_pile.iter().any(|x| x.uid == f_uid));
    }
    let again = play_card(&mut run, &s_uid, None, &mut rng);
    assert!(!again.ok);
    assert!(again.reason.unwrap().contains("already raised this turn"));

    end_player_turn(&mut run, &mut rng);
    settle(&mut run, &mut rng);
    {
        let c = run.combat.as_ref().unwrap();
        assert_eq!(c.sub_phase, SubPhase::Player);
        assert_eq!(c.turn, 2);
        assert_eq!(c.max_heat, 2);
        assert_eq!(c.heat, 2);
    }
    assert!(play_card(&mut run, &s_uid, None, &mut rng).ok);
    let c = run.combat.as_ref().unwrap();
    assert_eq!((c.heat, c.max_heat), (3, 3));
}

#[test]
fn opening_hand_always_holds_three_pantry_cards_and_pilot_light() {
    for starter in STARTER_DECKS {
        for seed in 1..=60u32 {
            let mut r1 = seeded(seed);
            let mut run = create_run(starter.id, &mut r1);
            let mut r2 = seeded(seed + 500);
            start_combat(&mut run, find_foe_def("alley_rats"), CombatKind::Fight, &mut r2);
            {
                let c = run.combat.as_ref().unwrap();
                assert_eq!(c.hand.len(), 7);
                assert_eq!(c.hand.iter().filter(|x| is_pantry(x)).count(), 3);
                assert_eq!(c.heat, 1);
                assert_eq!(c.hand.len() + c.draw_pile.len(), run.deck.len());
            }
            let mut r3 = seeded(seed);
            assert!(mulligan_hand(&mut run, &mut r3));
            let c = run.combat.as_ref().unwrap();
            assert_eq!(c.hand.iter().filter(|x| is_pantry(x)).count(), 3);
        }
    }
}

#[test]
fn costed_accelerants_spend_same_once_a_turn_heat_boost() {
    let mut run = fight_run("woodfired", "alley_rats");
    let preheat = instantiate_card("preheat", &[]);
    let oven = instantiate_card("second_oven", &[]);
    let pantry = instantiate_card("pantry_red", &[]);
    let p_uid = preheat.uid.clone();
    let o_uid = oven.uid.clone();
    let m_uid = pantry.uid.clone();
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board.clear();
        c.max_heat = 3;
        refuel(c, 3);
        c.hand = vec![preheat, oven.clone(), pantry.clone()];
    }
    let mut rng = fixed_rng();
    assert!(play_card(&mut run, &p_uid, None, &mut rng).ok);
    {
        let c = run.combat.as_ref().unwrap();
        assert_eq!((c.heat, c.max_heat), (4, 5));
    }
    for blocked in [&oven, &pantry] {
        assert!(playability(&run, blocked)
            .unwrap()
            .contains("already raised this turn"));
        assert!(!play_card(&mut run, &blocked.uid, None, &mut rng).ok);
    }
    assert_eq!(
        (
            run.combat.as_ref().unwrap().heat,
            run.combat.as_ref().unwrap().max_heat
        ),
        (4, 5)
    );
    end_player_turn(&mut run, &mut rng);
    to_next_turn(&mut run, &mut rng);
    assert_eq!(run.combat.as_ref().unwrap().sub_phase, SubPhase::Player);
    assert!(play_card(&mut run, &o_uid, None, &mut rng).ok);
    assert_eq!(
        (
            run.combat.as_ref().unwrap().heat,
            run.combat.as_ref().unwrap().max_heat
        ),
        (5, 8)
    );
    assert!(playability(&run, &pantry).unwrap().contains("already raised"));
    assert!(!play_card(&mut run, &m_uid, None, &mut rng).ok);
}

#[test]
fn pantry_card_first_shuts_out_costed_accelerants_and_rosa_feast() {
    let mut run = fight_run("house", "alley_rats");
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board.clear();
        c.max_heat = 6;
        refuel(c, 6);
    }
    let rosa_uid = seat_unit(&mut run, "cat_rosa");
    run.combat.as_mut().unwrap().walkers[0].loyalty = 5;
    let pantry = instantiate_card("pantry_red", &[]);
    let preheat = instantiate_card("preheat", &[]);
    let druid = instantiate_card("herb_gardener", &[]);
    let p_uid = pantry.uid.clone();
    let pr_uid = preheat.uid.clone();
    run.combat.as_mut().unwrap().hand = vec![pantry, preheat.clone(), druid.clone()];

    assert!(loyalty_problem(&run, &run.combat.as_ref().unwrap().walkers[0], 2).is_none());
    let mut rng = fixed_rng();
    assert!(play_card(&mut run, &p_uid, None, &mut rng).ok);

    let saved_rosa = run.combat.as_mut().unwrap().walkers.pop().unwrap();
    assert!(playability(&run, &preheat)
        .unwrap()
        .contains("already raised"));
    assert!(playability(&run, &druid).unwrap().contains("already raised"));
    run.combat.as_mut().unwrap().walkers.push(saved_rosa);
    assert!(playability(&run, &preheat).is_none());
    assert!(loyalty_problem(&run, &run.combat.as_ref().unwrap().walkers[0], 2).is_none());
    assert!(play_card(&mut run, &pr_uid, None, &mut rng).ok);
    assert!(playability(&run, &druid)
        .unwrap()
        .contains("No more Heat boosts this turn"));
    assert!(loyalty_problem(&run, &run.combat.as_ref().unwrap().walkers[0], 2)
        .unwrap()
        .contains("No more Heat boosts"));
    let _ = rosa_uid;

    let mut run2 = fight_run("fortress", "alley_rats");
    let druid2 = instantiate_card("herb_gardener", &[]);
    let pantry2 = instantiate_card("pantry_white", &[]);
    let d2_uid = druid2.uid.clone();
    {
        let c2 = run2.combat.as_mut().unwrap();
        c2.boss_board.clear();
        c2.max_heat = 4;
        refuel(c2, 4);
        c2.hand = vec![druid2, pantry2.clone()];
    }
    assert!(play_card(&mut run2, &d2_uid, None, &mut rng).ok);
    assert_eq!(run2.combat.as_ref().unwrap().max_heat, 5);
    assert!(playability(&run2, &pantry2)
        .unwrap()
        .contains("already raised"));
}

#[test]
fn stocked_pantry_card_is_exiled_for_the_fight() {
    let mut run = fight_run("woodfired", "alley_rats");
    run.combat.as_mut().unwrap().boss_board.clear();
    let pantry_uid = run
        .combat
        .as_ref()
        .unwrap()
        .hand
        .iter()
        .find(|x| is_pantry(x))
        .unwrap()
        .uid
        .clone();
    let mut rng = fixed_rng();
    assert!(play_card(&mut run, &pantry_uid, None, &mut rng).ok);
    let gone = |r: &RunState| {
        let c = r.combat.as_ref().unwrap();
        !c.hand.iter().any(|x| x.uid == pantry_uid)
            && !c.draw_pile.iter().any(|x| x.uid == pantry_uid)
            && !c.discard_pile.iter().any(|x| x.uid == pantry_uid)
    };
    assert!(gone(&run));
    assert_eq!(run.combat.as_ref().unwrap().pantry_row.len(), 1);
    {
        let c = run.combat.as_mut().unwrap();
        let keep = c.draw_pile.pop();
        let mut drained = std::mem::take(&mut c.draw_pile);
        c.discard_pile.append(&mut drained);
        if let Some(k) = keep {
            c.draw_pile.push(k);
        }
    }
    for _ in 0..4 {
        if run.phase != RunPhase::Combat {
            break;
        }
        end_player_turn(&mut run, &mut rng);
        to_next_turn(&mut run, &mut rng);
        assert!(gone(&run));
    }
    assert!(run.deck.iter().any(|x| x.uid == pantry_uid));
}

#[test]
fn every_starter_deck_is_on_4_heat_for_turn_3() {
    for starter in STARTER_DECKS {
        for seed in 1..=40u32 {
            let mut rng = seeded(seed * 17);
            let mut run = create_run(starter.id, &mut rng);
            start_combat(
                &mut run,
                find_foe_def("alley_rats"),
                CombatKind::Fight,
                &mut rng,
            );
            for turn in 1..=3 {
                let c = run.combat.as_ref().unwrap();
                assert_eq!(c.turn, turn);
                assert_eq!(c.heat, turn);
                let pantry_uid = c
                    .hand
                    .iter()
                    .find(|x| is_pantry(x))
                    .expect("a Pantry card for turn")
                    .uid
                    .clone();
                assert!(play_card(&mut run, &pantry_uid, None, &mut rng).ok);
                if turn < 3 {
                    end_player_turn(&mut run, &mut rng);
                    to_next_turn(&mut run, &mut rng);
                    assert_eq!(run.phase, RunPhase::Combat);
                }
            }
            let c = run.combat.as_ref().unwrap();
            assert_eq!((c.heat, c.max_heat), (4, 4));
        }
    }
}

#[test]
fn house_cats_are_walkers_legendary_non_creature_permanents() {
    let mut run = fight_run("house", "alley_rats");
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board = vec![make_cat("foe", 2, 6, &[]), make_cat("foe2", 2, 6, &[])];
        c.max_heat = 9;
        refuel(c, 9);
    }
    for id in [
        "cat_raven",
        "cat_boomer",
        "cat_arya",
        "cat_sansa",
        "cat_eevee",
        "cat_scar",
        "cat_slinky",
        "cat_rosa",
        "cat_chichi",
    ] {
        let def = card_def(id).unwrap();
        assert_eq!(def.kind, CardKind::Walker);
        assert!(def.atk.is_none() && def.hp.is_none());
        assert_eq!(
            def.loyalty_abilities.iter().filter(|a| a.delta > 0).count(),
            1
        );
        assert!(def.loyalty_abilities.iter().any(|a| a.delta <= -5));
    }

    let mut rng = fixed_rng();
    let rosa_uid = seat_unit(&mut run, "cat_rosa");
    assert!(run.combat.as_ref().unwrap().walkers.iter().any(|w| w.uid == rosa_uid));
    assert!(!run.combat.as_ref().unwrap().player_board.iter().any(|u| u.uid == rosa_uid));

    let twin = instantiate_card("cat_rosa", &[]);
    let twin_uid = twin.uid.clone();
    run.combat.as_mut().unwrap().hand = vec![twin];
    assert!(play_card(&mut run, &twin_uid, None, &mut rng)
        .reason
        .unwrap()
        .contains("already in play"));
    assert_eq!(run.combat.as_ref().unwrap().walkers[0].loyalty, 3);
    refuel(run.combat.as_mut().unwrap(), 2);
    assert!(activate_loyalty(&mut run, &rosa_uid, 0, None, &mut rng).ok);
    assert_eq!(run.combat.as_ref().unwrap().heat, 3);
    assert_eq!(run.combat.as_ref().unwrap().walkers[0].loyalty, 4);
    assert!(activate_loyalty(&mut run, &rosa_uid, 0, None, &mut rng)
        .reason
        .unwrap()
        .contains("One loyalty ability a turn"));

    let slinky_uid = seat_unit(&mut run, "cat_slinky");
    assert!(activate_loyalty(&mut run, &slinky_uid, 0, None, &mut rng)
        .reason
        .unwrap()
        .contains("Tap an enemy minion"));
    assert!(
        activate_loyalty(
            &mut run,
            &slinky_uid,
            0,
            Some(TargetRef::EnemyCreature { uid: "foe".into() }),
            &mut rng
        )
        .ok
    );
    assert_eq!(run.combat.as_ref().unwrap().boss_board[0].frozen, 1);
    assert_eq!(run.combat.as_ref().unwrap().boss_board[1].frozen, 0);

    let raven_uid = seat_unit(&mut run, "cat_raven");
    let hp = run.combat.as_ref().unwrap().boss_hp;
    assert!(activate_loyalty(&mut run, &raven_uid, 0, None, &mut rng)
        .reason
        .unwrap()
        .contains("Tap the Boss or an enemy minion"));
    assert!(activate_loyalty(&mut run, &raven_uid, 0, Some(TargetRef::Boss), &mut rng).ok);
    assert_eq!(run.combat.as_ref().unwrap().boss_hp, hp - 1);

    run.combat
        .as_mut()
        .unwrap()
        .walkers
        .retain(|w| w.uid == raven_uid);
    let kit_uid = seat_unit(&mut run, "delivery_kitten");
    let eevee_uid = seat_unit(&mut run, "cat_eevee");
    let (katk, khp) = {
        let k = run
            .combat
            .as_ref()
            .unwrap()
            .player_board
            .iter()
            .find(|u| u.uid == kit_uid)
            .unwrap();
        (k.atk, k.hp)
    };
    assert!(
        activate_loyalty(
            &mut run,
            &eevee_uid,
            0,
            Some(TargetRef::FriendlyCreature {
                uid: kit_uid.clone()
            }),
            &mut rng
        )
        .ok
    );
    {
        let k = run
            .combat
            .as_ref()
            .unwrap()
            .player_board
            .iter()
            .find(|u| u.uid == kit_uid)
            .unwrap();
        assert_eq!((k.atk, k.hp), (katk + 1, khp + 1));
    }

    let arya_uid = seat_unit(&mut run, "cat_arya");
    assert!(activate_loyalty(&mut run, &arya_uid, 2, None, &mut rng)
        .reason
        .unwrap()
        .contains("Needs 6 Loyalty"));
    run.combat
        .as_mut()
        .unwrap()
        .walkers
        .iter_mut()
        .find(|w| w.uid == arya_uid)
        .unwrap()
        .loyalty = 6;
    assert!(activate_loyalty(&mut run, &arya_uid, 2, None, &mut rng).ok);
    assert!(run.combat.as_ref().unwrap().boss_board.is_empty());
    assert!(!run
        .combat
        .as_ref()
        .unwrap()
        .walkers
        .iter()
        .any(|w| w.uid == arya_uid));

    let mut run3 = fight_run("house", "alley_rats");
    {
        let c3 = run3.combat.as_mut().unwrap();
        c3.boss_board.clear();
        c3.max_heat = 10;
        refuel(c3, 10);
    }
    for id in ["cat_rosa", "cat_slinky", "cat_arya"] {
        seat_unit(&mut run3, id);
    }
    let fourth = instantiate_card("cat_raven", &[]);
    run3.combat.as_mut().unwrap().hand = vec![fourth.clone()];
    assert!(playability(&run3, &fourth)
        .unwrap()
        .contains("Walker row full"));

    run.combat.as_mut().unwrap().sub_phase = SubPhase::Boss;
    assert!(activate_loyalty(&mut run, &raven_uid, 1, None, &mut rng)
        .reason
        .unwrap()
        .contains("your own main phase"));
}

#[test]
fn walker_abilities_boomer_eevee_scar_chichi_rosa() {
    let mut rng = fixed_rng();
    let mut run = fight_run("house", "alley_rats");
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board = vec![make_cat("foe", 1, 3, &[])];
        c.max_heat = 9;
        refuel(c, 9);
    }
    let boomer_uid = seat_unit(&mut run, "cat_boomer");
    assert!(activate_loyalty(&mut run, &boomer_uid, 1, None, &mut rng).ok);
    {
        let c = run.combat.as_ref().unwrap();
        let form = c
            .player_board
            .iter()
            .find(|u| u.walker_uid.as_deref() == Some(boomer_uid.as_str()))
            .unwrap();
        assert_eq!((form.atk, form.hp, form.temp), (6, 7, true));
        assert!(form.kw.contains(&Keyword::Reach) && !form.sick);
        assert_eq!(c.walkers[0].loyalty, 5);
    }
    run.combat.as_mut().unwrap().boss_board.clear();
    end_player_turn(&mut run, &mut rng);
    assert!(!run
        .combat
        .as_ref()
        .unwrap()
        .player_board
        .iter()
        .any(|u| u.walker_uid.as_deref() == Some(boomer_uid.as_str())));
    assert!(run
        .combat
        .as_ref()
        .unwrap()
        .walkers
        .iter()
        .any(|w| w.uid == boomer_uid));
    to_next_turn(&mut run, &mut rng);

    let kit_uid = seat_unit(&mut run, "delivery_kitten");
    let katk = run
        .combat
        .as_ref()
        .unwrap()
        .player_board
        .iter()
        .find(|u| u.uid == kit_uid)
        .unwrap()
        .atk;
    assert!(activate_loyalty(&mut run, &boomer_uid, 2, None, &mut rng).ok);
    assert_eq!(
        run.combat
            .as_ref()
            .unwrap()
            .player_board
            .iter()
            .find(|u| u.uid == kit_uid)
            .unwrap()
            .atk,
        katk + 2
    );

    {
        let c = run.combat.as_mut().unwrap();
        c.max_heat = 9;
        refuel(c, 9);
    }
    let eevee_uid = seat_unit(&mut run, "cat_eevee");
    run.combat
        .as_mut()
        .unwrap()
        .walkers
        .iter_mut()
        .find(|w| w.uid == eevee_uid)
        .unwrap()
        .loyalty = 6;
    assert!(activate_loyalty(&mut run, &eevee_uid, 2, None, &mut rng).ok);
    assert!(!run
        .combat
        .as_ref()
        .unwrap()
        .walkers
        .iter()
        .any(|w| w.uid == eevee_uid));
    let mega_uid = {
        let mega = run
            .combat
            .as_ref()
            .unwrap()
            .player_board
            .iter()
            .find(|u| u.name == "Eevee")
            .unwrap();
        assert_eq!((mega.atk, mega.hp, mega.temp), (7, 7, false));
        assert!(mega.kw.contains(&Keyword::Flying));
        assert!(mega.kw.contains(&Keyword::Trample));
        assert!(mega.kw.contains(&Keyword::Lifelink));
        assert!(mega.walker_uid.is_none());
        mega.uid.clone()
    };
    end_player_turn(&mut run, &mut rng);
    assert!(run
        .combat
        .as_ref()
        .unwrap()
        .player_board
        .iter()
        .any(|u| u.uid == mega_uid));

    // Cat form dying kills Walker
    let mut run2 = fight_run("house", "alley_rats");
    {
        let c2 = run2.combat.as_mut().unwrap();
        c2.boss_board.clear();
        c2.max_heat = 9;
        refuel(c2, 9);
    }
    let scar_uid = seat_unit(&mut run2, "cat_scar");
    assert!(activate_loyalty(&mut run2, &scar_uid, 1, None, &mut rng).ok);
    {
        let c2 = run2.combat.as_mut().unwrap();
        let prowl = c2
            .player_board
            .iter_mut()
            .find(|u| u.walker_uid.as_deref() == Some(scar_uid.as_str()))
            .unwrap();
        assert_eq!((prowl.atk, prowl.hp), (4, 4));
        assert!(prowl.kw.contains(&Keyword::FirstStrike));
        prowl.hp = 0;
    }
    clean_dead_units(&mut run2);
    assert!(!run2
        .combat
        .as_ref()
        .unwrap()
        .walkers
        .iter()
        .any(|w| w.uid == scar_uid));

    // Scar plus, Chi-Chi heal
    let mut run3 = fight_run("house", "alley_rats");
    {
        let c3 = run3.combat.as_mut().unwrap();
        c3.boss_board.clear();
        c3.max_heat = 9;
        refuel(c3, 9);
    }
    let scar3 = seat_unit(&mut run3, "cat_scar");
    let before = run3.combat.as_ref().unwrap().player_board.len();
    assert!(activate_loyalty(&mut run3, &scar3, 0, None, &mut rng).ok);
    assert_eq!(run3.combat.as_ref().unwrap().player_board.len(), before + 1);
    let kit = run3.combat.as_ref().unwrap().player_board.last().unwrap();
    assert_eq!((kit.atk, kit.hp), (1, 1));

    let chichi = seat_unit(&mut run3, "cat_chichi");
    run3.player_hp = 10;
    assert!(activate_loyalty(&mut run3, &chichi, 0, None, &mut rng).ok);
    assert_eq!(run3.player_hp, 12);

    // Rosa second pantry card
    let mut pantry = fight_run("house", "alley_rats");
    pantry.combat.as_mut().unwrap().boss_board.clear();
    seat_unit(&mut pantry, "cat_rosa");
    let a = instantiate_card("pantry_red", &[]);
    let b = instantiate_card("pantry_red", &[]);
    let d = instantiate_card("pantry_red", &[]);
    let (au, bu, du) = (a.uid.clone(), b.uid.clone(), d.uid.clone());
    pantry.combat.as_mut().unwrap().hand = vec![a, b, d];
    assert!(play_card(&mut pantry, &au, None, &mut rng).ok);
    assert!(play_card(&mut pantry, &bu, None, &mut rng).ok);
    assert!(play_card(&mut pantry, &du, None, &mut rng)
        .reason
        .unwrap()
        .contains("No more Heat boosts this turn"));
}

#[test]
fn boss_minions_attack_walkers_block_to_protect_them() {
    let mut rng = fixed_rng();
    let mut run = fight_run("house", "alley_rats");
    {
        let c = run.combat.as_mut().unwrap();
        c.max_heat = 9;
        refuel(c, 9);
        c.player_board.clear();
    }
    let rosa_uid = seat_unit(&mut run, "cat_rosa");
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board = vec![make_cat("biter", 2, 2, &[])];
        c.turn = 2;
        c.boss_step = Some(BossStep::Attackers);
        c.sub_phase = SubPhase::Boss;
    }
    advance_boss_turn(&mut run, &mut rng);
    assert_eq!(
        run.combat
            .as_ref()
            .unwrap()
            .walkers
            .iter()
            .find(|w| w.uid == rosa_uid)
            .unwrap()
            .loyalty,
        1
    );
    {
        let c = run.combat.as_mut().unwrap();
        c.turn = 2;
        c.sub_phase = SubPhase::Boss;
        c.boss_step = Some(BossStep::Attackers);
        c.boss_board = vec![make_cat("biter", 2, 2, &[])];
    }
    run.player_hp = 20;
    advance_boss_turn(&mut run, &mut rng);
    assert!(run.combat.as_ref().unwrap().walkers.is_empty());
    assert_eq!(run.player_hp, 20);

    let mut run2 = fight_run("house", "alley_rats");
    {
        let c2 = run2.combat.as_mut().unwrap();
        c2.max_heat = 9;
        refuel(c2, 9);
        c2.player_board.clear();
    }
    let rosa2 = seat_unit(&mut run2, "cat_rosa");
    let guard = seat_unit(&mut run2, "crust_sentinel");
    {
        let c2 = run2.combat.as_mut().unwrap();
        c2.boss_board = vec![make_cat("biter", 2, 2, &[])];
        c2.turn = 2;
        c2.boss_step = Some(BossStep::Attackers);
        c2.sub_phase = SubPhase::Boss;
    }
    advance_boss_turn(&mut run2, &mut rng);
    {
        let c2 = run2.combat.as_ref().unwrap();
        assert_eq!(c2.sub_phase, SubPhase::Block);
        assert_eq!(
            c2.incoming_attackers[0].walker_uid.as_deref(),
            Some(rosa2.as_str())
        );
    }
    assert!(assign_blocker(&mut run2, Some(&guard), "biter"));
    resolve_blocks_and_start_player_turn(&mut run2, &mut rng);
    settle(&mut run2, &mut rng);
    assert_eq!(
        run2.combat
            .as_ref()
            .unwrap()
            .walkers
            .iter()
            .find(|w| w.uid == rosa2)
            .unwrap()
            .loyalty,
        3
    );
}

#[test]
fn dark_walkers_raise_loyalty_until_ultimate_and_past_defender() {
    for act_idx in 0..ACTS.len() {
        let darks = dark_walkers_for_act(act_idx);
        assert!(darks.len() >= 2);
        for d in &darks {
            assert!(d.ult.cost >= d.loyalty + 2);
            assert!(!d.plus.fx.is_empty() && !d.ult.fx.is_empty());
        }
    }

    let act1 = fight_run("house", "alley_rats");
    assert!(act1.combat.as_ref().unwrap().dark_plan.is_none());

    let mut rival = fight_run("house", "alley_rats");
    let mut half = SeqRng::constant(0.5);
    start_combat(&mut rival, ACTS[0].boss, CombatKind::Boss, &mut half);
    let dp = rival.combat.as_ref().unwrap().dark_plan.clone().unwrap();
    assert_eq!((dp.turn, dp.again), (3, 0));

    let mut rival2 = fight_run("house", "alley_rats");
    rival2.act_index = 1;
    start_combat(&mut rival2, ACTS[1].boss, CombatKind::Boss, &mut half);
    assert_eq!(rival2.combat.as_ref().unwrap().dark_plan.as_ref().unwrap().again, 6);

    let mut run = fight_run("house", "alley_rats");
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board.clear();
        c.player_board = vec![make_cat("guard", 1, 3, &[])];
        c.dark_plan = Some(DarkPlan {
            turn: 3,
            again: 0,
            first: 0,
        });
        c.dark_casts = 0;
        c.turn = 2;
    }
    maybe_cast_dark_walker(&mut run);
    assert!(run.combat.as_ref().unwrap().boss_board.is_empty());
    run.combat.as_mut().unwrap().turn = 3;
    maybe_cast_dark_walker(&mut run);
    let (dark_uid, spec) = {
        let c = run.combat.as_ref().unwrap();
        let dark = c.boss_board.iter().find(|u| u.dark.is_some()).unwrap();
        assert_eq!(dark.atk, 0);
        let sp = dark.dark_spec.clone().unwrap();
        assert_eq!(dark.hp, sp.loyalty);
        assert!(!can_block_attacker(&c.player_board[0], dark));
        (dark.uid.clone(), sp)
    };
    maybe_cast_dark_walker(&mut run);
    assert_eq!(
        run.combat
            .as_ref()
            .unwrap()
            .boss_board
            .iter()
            .filter(|u| u.dark.is_some())
            .count(),
        1
    );

    let mut rng = fixed_rng();
    run_dark_walkers(&mut run, &mut rng);
    assert_eq!(
        run.combat
            .as_ref()
            .unwrap()
            .boss_board
            .iter()
            .find(|u| u.uid == dark_uid)
            .unwrap()
            .hp,
        spec.loyalty + 1
    );
    while run.phase == RunPhase::Combat
        && run
            .combat
            .as_ref()
            .unwrap()
            .boss_board
            .iter()
            .find(|u| u.uid == dark_uid)
            .is_some_and(|d| d.hp < spec.ult.cost)
    {
        run_dark_walkers(&mut run, &mut rng);
    }
    let cur_hp = run
        .combat
        .as_ref()
        .unwrap()
        .boss_board
        .iter()
        .find(|u| u.uid == dark_uid)
        .unwrap()
        .hp;
    assert_eq!(cur_hp, spec.ult.cost);
    let loyalty_left = cur_hp - spec.ult.cost;
    run_dark_walkers(&mut run, &mut rng);
    let after_hp = run
        .combat
        .as_ref()
        .unwrap()
        .boss_board
        .iter()
        .find(|u| u.uid == dark_uid)
        .map(|d| d.hp)
        .unwrap_or(0);
    assert_eq!(after_hp, loyalty_left);

    // Attacking dark walker goes past Defender
    let mut run2 = fight_run("house", "alley_rats");
    {
        let c2 = run2.combat.as_mut().unwrap();
        c2.player_board = vec![make_cat("hitter", 3, 3, &[])];
        c2.boss_board = vec![make_cat("wall", 0, 5, &[Keyword::Defender])];
        c2.dark_plan = Some(DarkPlan {
            turn: 1,
            again: 0,
            first: 0,
        });
        c2.dark_casts = 0;
        c2.turn = 1;
    }
    maybe_cast_dark_walker(&mut run2);
    let (t_uid, t_hp) = {
        let c2 = run2.combat.as_ref().unwrap();
        let t = c2.boss_board.iter().find(|u| u.dark.is_some()).unwrap();
        assert!(can_attack_target(
            c2,
            &c2.player_board[0],
            &TargetRef::EnemyCreature { uid: t.uid.clone() }
        ));
        assert!(!can_attack_target(c2, &c2.player_board[0], &TargetRef::Boss));
        (t.uid.clone(), t.hp)
    };
    assert!(
        attack_with_creature(
            &mut run2,
            "hitter",
            &TargetRef::EnemyCreature { uid: t_uid.clone() }
        )
        .ok
    );
    settle(&mut run2, &mut rng);
    let c2 = run2.combat.as_ref().unwrap();
    assert!(c2
        .boss_board
        .iter()
        .find(|u| u.uid == t_uid)
        .is_none_or(|d| d.hp < t_hp));

    // Dark walker does not heal back between turns
    let mut run3 = fight_run("house", "alley_rats");
    {
        let c3 = run3.combat.as_mut().unwrap();
        c3.dark_plan = Some(DarkPlan {
            turn: 1,
            again: 0,
            first: 0,
        });
        c3.dark_casts = 0;
        c3.boss_board.clear();
    }
    maybe_cast_dark_walker(&mut run3);
    let (d3_uid, d3_loy) = {
        let d = run3
            .combat
            .as_mut()
            .unwrap()
            .boss_board
            .iter_mut()
            .find(|u| u.dark.is_some())
            .unwrap();
        d.hp -= 1;
        (d.uid.clone(), d.dark_spec.as_ref().unwrap().loyalty)
    };
    end_player_turn(&mut run3, &mut rng);
    let d3_hp = run3
        .combat
        .as_ref()
        .unwrap()
        .boss_board
        .iter()
        .find(|u| u.uid == d3_uid)
        .unwrap()
        .hp;
    assert!(d3_hp <= d3_loy);
}

#[test]
fn enchantments_stay_on_table_up_to_four() {
    let mut run = fight_run("house", "alley_rats");
    let stone = instantiate_card("pizza_stone", &[]);
    let st_uid = stone.uid.clone();
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board.clear();
        c.max_heat = 9;
        refuel(c, 9);
        c.hand = vec![stone];
    }
    let mut rng = fixed_rng();
    let res = play_card(&mut run, &st_uid, None, &mut rng);
    assert!(res.ok && res.enchant);
    {
        let c = run.combat.as_ref().unwrap();
        assert_eq!(c.enchants.len(), 1);
        assert_eq!(c.enchants[0].card_id, "pizza_stone");
        assert_eq!(c.heat, 7);
        assert!(!c.discard_pile.iter().any(|x| x.uid == st_uid));
    }
    for id in ["pilot_light", "warm_welcome", "cat_tree"] {
        cast_enchant(&mut run, id);
    }
    assert_eq!(run.combat.as_ref().unwrap().enchants.len(), 4);
    let extra = instantiate_card("treat_jar", &[]);
    let ex_uid = extra.uid.clone();
    run.combat.as_mut().unwrap().hand = vec![extra];
    assert!(play_card(&mut run, &ex_uid, None, &mut rng)
        .reason
        .unwrap()
        .contains("row full"));

    run.combat.as_mut().unwrap().enchants.pop();
    run.combat.as_mut().unwrap().sub_phase = SubPhase::Boss;
    let reason = play_card(&mut run, &ex_uid, None, &mut rng).reason.unwrap();
    assert!(reason.contains("own turn") || reason.contains("Instants and Flash"));
}

#[test]
fn static_enchantments_change_rules() {
    let mut run = fight_run("house", "alley_rats");
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board.clear();
        c.max_heat = 9;
        refuel(c, 9);
    }
    let spell = instantiate_card("blaze_spell", &[]);
    let base = card_stats(&spell, Some(&run));
    cast_enchant(&mut run, "pizza_stone");
    assert_eq!(card_stats(&spell, Some(&run)).cost, Some(base.cost.unwrap() - 1));
    run.combat.as_mut().unwrap().spells_cast_this_turn = 1;
    assert_eq!(card_stats(&spell, Some(&run)).cost, base.cost);
    run.combat.as_mut().unwrap().spells_cast_this_turn = 0;

    let kit_uid = seat_unit(&mut run, "delivery_kitten");
    let atk = effective_creature_damage(
        run.combat
            .as_ref()
            .unwrap()
            .player_board
            .iter()
            .find(|u| u.uid == kit_uid)
            .unwrap(),
        Some(&run),
        true,
    );
    cast_enchant(&mut run, "cat_tree");
    assert_eq!(
        effective_creature_damage(
            run.combat
                .as_ref()
                .unwrap()
                .player_board
                .iter()
                .find(|u| u.uid == kit_uid)
                .unwrap(),
            Some(&run),
            true,
        ),
        atk + 2
    );

    let sansa_uid = seat_unit(&mut run, "cat_sansa");
    let dmg = card_stats(&spell, Some(&run)).spell_bonus;
    assert_eq!(static_sum(&run, StaticKey::SpellPower), 1);
    run.combat
        .as_mut()
        .unwrap()
        .walkers
        .iter_mut()
        .find(|w| w.uid == sansa_uid)
        .unwrap()
        .loyalty = 0;
    clean_walkers(&mut run);
    assert_eq!(static_sum(&run, StaticKey::SpellPower), 0);
    assert_eq!(card_stats(&spell, Some(&run)).spell_bonus, dmg - 1);

    let raven_uid = seat_unit(&mut run, "cat_raven");
    let mut rng = fixed_rng();
    assert!(activate_loyalty(&mut run, &raven_uid, 0, Some(TargetRef::Boss), &mut rng).ok);
    assert!(
        activate_loyalty(&mut run, &raven_uid, 0, Some(TargetRef::Boss), &mut rng)
            .reason
            .unwrap()
            .contains("One loyalty ability a turn")
    );
    cast_enchant(&mut run, "lucky_collar");
    assert!(activate_loyalty(&mut run, &raven_uid, 0, Some(TargetRef::Boss), &mut rng).ok);
    assert!(
        activate_loyalty(&mut run, &raven_uid, 0, Some(TargetRef::Boss), &mut rng)
            .reason
            .unwrap()
            .contains("Out of loyalty abilities")
    );
}

#[test]
fn triggered_enchantments_answer_events() {
    let mut rng = fixed_rng();
    let mut run = fight_run("house", "alley_rats");
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board.clear();
        c.max_heat = 10;
        refuel(c, 10);
        c.draw_pile = (0..12).map(|_| instantiate_card("pantry_red", &[])).collect();
        c.hand.clear();
    }

    cast_enchant(&mut run, "heat_lamp");
    let hp0 = run.combat.as_ref().unwrap().boss_hp;
    let bolt = instantiate_card("blaze_spell", &[]);
    let buid = bolt.uid.clone();
    run.combat.as_mut().unwrap().hand = vec![bolt];
    assert!(play_card(&mut run, &buid, Some(TargetRef::Boss), &mut rng).ok);
    assert!(hp0 - run.combat.as_ref().unwrap().boss_hp >= 4);

    cast_enchant(&mut run, "open_kitchen");
    let instant = instantiate_card("blaze_spell", &[]);
    assert!(card_stats(&instant, Some(&run)).def.instant);
    let iuid = instant.uid.clone();
    run.combat.as_mut().unwrap().hand = vec![instant];
    assert!(play_card(&mut run, &iuid, Some(TargetRef::Boss), &mut rng).ok);
    assert_eq!(run.combat.as_ref().unwrap().hand.len(), 1);

    let ww_uid = cast_enchant(&mut run, "warm_welcome");
    run.player_hp = 10;
    let newcomer_uid = seat_unit(&mut run, "delivery_kitten");
    assert_eq!(run.player_hp, 12);
    assert_eq!(
        run.combat
            .as_ref()
            .unwrap()
            .player_board
            .iter()
            .find(|u| u.uid == newcomer_uid)
            .unwrap()
            .max_hp,
        card_def("delivery_kitten").unwrap().hp.unwrap() + 1
    );
    run.combat
        .as_mut()
        .unwrap()
        .enchants
        .retain(|e| e.uid != ww_uid);

    {
        let c = run.combat.as_mut().unwrap();
        c.boss_hp = 200;
        c.boss_max_hp = 200;
    }
    cast_enchant(&mut run, "wake_of_whiskers");
    let hp1 = run.combat.as_ref().unwrap().boss_hp;
    let hand_before = run.combat.as_ref().unwrap().hand.len();
    run.combat
        .as_mut()
        .unwrap()
        .player_board
        .iter_mut()
        .find(|u| u.uid == newcomer_uid)
        .unwrap()
        .hp = 0;
    clean_dead_units(&mut run);
    assert_eq!(run.combat.as_ref().unwrap().boss_hp, hp1 - 3);
    assert_eq!(run.combat.as_ref().unwrap().hand.len(), hand_before + 1);

    run.combat.as_mut().unwrap().enchants.clear();
    cast_enchant(&mut run, "pilot_light");
    cast_enchant(&mut run, "catnip_garden");
    let cat1_uid = seat_unit(&mut run, "nap_tabby");
    let (a0, h0) = {
        let u = run
            .combat
            .as_ref()
            .unwrap()
            .player_board
            .iter()
            .find(|u| u.uid == cat1_uid)
            .unwrap();
        (u.atk, u.hp)
    };
    {
        let c = run.combat.as_mut().unwrap();
        c.max_heat = 6;
        c.boss_board.clear();
    }
    end_player_turn(&mut run, &mut rng);
    to_next_turn(&mut run, &mut rng);
    let c = run.combat.as_ref().unwrap();
    assert_eq!(c.sub_phase, SubPhase::Player);
    assert_eq!(c.heat, c.max_heat + 1);
    let u = c.player_board.iter().find(|u| u.uid == cat1_uid).unwrap();
    assert_eq!((u.atk, u.hp), (a0 + 1, h0 + 1));
}

#[test]
fn attacking_cats_set_off_sizzling_griddle() {
    let mut run = fight_run("house", "alley_rats");
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board.clear();
        c.max_heat = 10;
        refuel(c, 10);
    }
    cast_enchant(&mut run, "sizzling_griddle");
    let kit_uid = seat_unit(&mut run, "delivery_kitten");
    let kit_atk = run
        .combat
        .as_ref()
        .unwrap()
        .player_board
        .iter()
        .find(|u| u.uid == kit_uid)
        .unwrap()
        .atk;
    run.combat.as_mut().unwrap().boss_board.clear();
    let hp = run.combat.as_ref().unwrap().boss_hp;
    assert!(attack_with_creature(&mut run, &kit_uid, &TargetRef::Boss).ok);
    assert!(hp - run.combat.as_ref().unwrap().boss_hp >= 2 + kit_atk);
}

#[test]
fn enchantment_abilities_and_cat_abilities() {
    let mut rng = fixed_rng();
    let mut run = fight_run("house", "alley_rats");
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board.clear();
        c.max_heat = 10;
        refuel(c, 10);
        c.draw_pile = (0..12).map(|_| instantiate_card("pantry_red", &[])).collect();
        c.hand.clear();
    }

    let box_uid = cast_enchant(&mut run, "recipe_box");
    assert!(activate_ability(&mut run, &box_uid, None, &mut rng)
        .reason
        .unwrap()
        .contains("Needs 4 counters"));
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_hp = 200;
        c.boss_max_hp = 200;
    }
    for _ in 0..4 {
        let s = instantiate_card("blaze_spell", &[]);
        let su = s.uid.clone();
        {
            let c = run.combat.as_mut().unwrap();
            c.hand.push(s);
            refuel(c, 10);
        }
        assert!(play_card(&mut run, &su, Some(TargetRef::Boss), &mut rng).ok);
    }
    assert_eq!(
        run.combat
            .as_ref()
            .unwrap()
            .enchants
            .iter()
            .find(|e| e.uid == box_uid)
            .unwrap()
            .counters,
        4
    );
    let hand = run.combat.as_ref().unwrap().hand.len();
    assert!(activate_ability(&mut run, &box_uid, None, &mut rng).ok);
    assert_eq!(
        run.combat
            .as_ref()
            .unwrap()
            .enchants
            .iter()
            .find(|e| e.uid == box_uid)
            .unwrap()
            .counters,
        0
    );
    assert_eq!(run.combat.as_ref().unwrap().hand.len(), hand + 3);

    let altar_uid = cast_enchant(&mut run, "dough_altar");
    let victim_uid = seat_unit(&mut run, "delivery_kitten");
    assert!(activate_ability(&mut run, &altar_uid, None, &mut rng)
        .reason
        .unwrap()
        .contains("Tap one of your cats"));
    refuel(run.combat.as_mut().unwrap(), 3);
    let cards_before = run.combat.as_ref().unwrap().hand.len();
    assert!(
        activate_ability(
            &mut run,
            &altar_uid,
            Some(TargetRef::FriendlyCreature {
                uid: victim_uid.clone()
            }),
            &mut rng
        )
        .ok
    );
    assert!(!run
        .combat
        .as_ref()
        .unwrap()
        .player_board
        .iter()
        .any(|u| u.uid == victim_uid));
    assert_eq!(run.combat.as_ref().unwrap().heat, 5);
    assert_eq!(run.combat.as_ref().unwrap().hand.len(), cards_before + 1);

    let jar_uid = cast_enchant(&mut run, "treat_jar");
    assert!(activate_ability(&mut run, &jar_uid, None, &mut rng)
        .reason
        .unwrap()
        .contains("no Walker"));
    let rosa_uid = seat_unit(&mut run, "cat_rosa");
    refuel(run.combat.as_mut().unwrap(), 1);
    assert!(activate_ability(&mut run, &jar_uid, None, &mut rng)
        .reason
        .unwrap()
        .contains("Heat"));
    refuel(run.combat.as_mut().unwrap(), 5);
    assert!(activate_ability(&mut run, &jar_uid, None, &mut rng).ok);
    assert_eq!(
        run.combat
            .as_ref()
            .unwrap()
            .walkers
            .iter()
            .find(|w| w.uid == rosa_uid)
            .unwrap()
            .loyalty,
        4
    );
    assert!(activate_ability(&mut run, &jar_uid, None, &mut rng)
        .reason
        .unwrap()
        .contains("Once a turn"));

    let dough_uid = cast_enchant(&mut run, "sourdough_culture");
    run.combat
        .as_mut()
        .unwrap()
        .enchants
        .iter_mut()
        .find(|e| e.uid == dough_uid)
        .unwrap()
        .counters = 3;
    let board = run.combat.as_ref().unwrap().player_board.len();
    assert!(activate_ability(&mut run, &dough_uid, None, &mut rng).ok);
    assert_eq!(run.combat.as_ref().unwrap().player_board.len(), board + 1);
    let baked = &run.combat.as_ref().unwrap().player_board[board];
    assert_eq!((baked.atk, baked.hp), (3, 3));

    run.combat.as_mut().unwrap().player_board.clear();
    let ledger_uid = seat_unit(&mut run, "ledger_cat");
    refuel(run.combat.as_mut().unwrap(), 0);
    let hand2 = run.combat.as_ref().unwrap().hand.len();
    assert!(activate_ability(&mut run, &ledger_uid, None, &mut rng).ok);
    assert!(!run
        .combat
        .as_ref()
        .unwrap()
        .player_board
        .iter()
        .any(|u| u.uid == ledger_uid));
    assert_eq!(run.combat.as_ref().unwrap().heat, 2);
    assert_eq!(run.combat.as_ref().unwrap().hand.len(), hand2 + 2);

    let sous_uid = seat_unit(&mut run, "sous_chef");
    run.combat
        .as_mut()
        .unwrap()
        .player_board
        .iter_mut()
        .find(|u| u.uid == sous_uid)
        .unwrap()
        .sick = true;
    refuel(run.combat.as_mut().unwrap(), 3);
    assert!(activate_ability(&mut run, &sous_uid, None, &mut rng)
        .reason
        .unwrap()
        .contains("only just arrived"));
    run.combat
        .as_mut()
        .unwrap()
        .player_board
        .iter_mut()
        .find(|u| u.uid == sous_uid)
        .unwrap()
        .sick = false;
    assert!(activate_ability(&mut run, &sous_uid, None, &mut rng).ok);
    assert!(activate_ability(&mut run, &sous_uid, None, &mut rng)
        .reason
        .unwrap()
        .contains("tapped"));

    run.combat.as_mut().unwrap().boss_board = vec![make_cat("imp", 1, 2, &[])];
    let grill_uid = seat_unit(&mut run, "grill_cat");
    refuel(run.combat.as_mut().unwrap(), 5);
    assert!(
        activate_ability(
            &mut run,
            &grill_uid,
            Some(TargetRef::EnemyCreature { uid: "imp".into() }),
            &mut rng
        )
        .ok
    );
    assert!(run.combat.as_ref().unwrap().boss_board.is_empty());

    let foam_uid = seat_unit(&mut run, "foam_cat");
    let tabby_uid = seat_unit(&mut run, "nap_tabby");
    refuel(run.combat.as_mut().unwrap(), 3);
    assert!(
        activate_ability(
            &mut run,
            &foam_uid,
            Some(TargetRef::FriendlyCreature {
                uid: tabby_uid.clone()
            }),
            &mut rng
        )
        .ok
    );
    assert!(run
        .combat
        .as_ref()
        .unwrap()
        .player_board
        .iter()
        .find(|u| u.uid == tabby_uid)
        .unwrap()
        .kw
        .contains(&Keyword::Flying));

    let herb_uid = seat_unit(&mut run, "herb_witch");
    let (a0, h0) = {
        let t = run
            .combat
            .as_ref()
            .unwrap()
            .player_board
            .iter()
            .find(|u| u.uid == tabby_uid)
            .unwrap();
        (t.atk, t.hp)
    };
    refuel(run.combat.as_mut().unwrap(), 3);
    assert!(
        activate_ability(
            &mut run,
            &herb_uid,
            Some(TargetRef::FriendlyCreature {
                uid: tabby_uid.clone()
            }),
            &mut rng
        )
        .ok
    );
    let t = run
        .combat
        .as_ref()
        .unwrap()
        .player_board
        .iter()
        .find(|u| u.uid == tabby_uid)
        .unwrap();
    assert_eq!((t.atk, t.hp), (a0 + 1, h0 + 1));
}

#[test]
fn act_5_is_hardest_road_and_punishes_one_note_combo() {
    let last = ACTS[4].grit;
    for i in 0..4 {
        let g = ACTS[i].grit;
        assert!(last.hp >= g.hp);
        assert!(last.elite >= g.elite);
        assert!(last.boss >= g.boss);
        assert!(last.atk >= g.atk);
        assert!(last.health >= g.health);
        assert!(last.spell >= g.spell);
        assert!(last.waiting >= g.waiting);
    }
    assert!(last.hp >= 1.9 && last.boss >= 2.3);
    let cult = ACTS[4].foes.iter().find(|f| f.id == "scoville_cult").unwrap();
    let wyrm = ACTS[4].foes.iter().find(|f| f.id == "wyrm_brood").unwrap();
    assert!(cult.turn_start.contains(&"erode_loyalty"));
    assert!(wyrm.turn_start.contains(&"purge_enchant"));
    assert!(ACTS[4].boss.turn_start.contains(&"purge_enchant"));
    for foe in ACTS[4].foes {
        assert!(foe.turn_start.contains(&"enrage"));
    }
    assert!(ACTS[3].foes.iter().all(|f| !f.turn_start.contains(&"enrage")));
}

#[test]
fn act_5_rivals_loyalty_wears_down_enchant_burns_enrage_turn_6() {
    let mut run = fight_run("house", "scoville_cult");
    run.act_index = 4;
    let mut r9 = SeqRng::constant(0.9);
    start_combat(&mut run, find_foe_def("scoville_cult"), CombatKind::Fight, &mut r9);
    {
        let c = run.combat.as_mut().unwrap();
        c.max_heat = 10;
        refuel(c, 10);
    }
    let rosa_uid = seat_unit(&mut run, "cat_rosa");
    run.combat.as_mut().unwrap().boss_board = vec![make_cat("imp", 2, 3, &[])];
    run.combat.as_mut().unwrap().turn = 1;
    let mut half = SeqRng::constant(0.5);
    run_boss_passive(&mut run, &find_foe_def("scoville_cult"), &mut half);
    assert_eq!(run.combat.as_ref().unwrap().walkers[0].loyalty, 3);
    run.combat.as_mut().unwrap().turn = 2;
    run_boss_passive(&mut run, &find_foe_def("scoville_cult"), &mut half);
    assert_eq!(run.combat.as_ref().unwrap().walkers[0].loyalty, 2);
    run.combat.as_mut().unwrap().walkers[0].loyalty = 1;
    run.combat.as_mut().unwrap().turn = 4;
    run_boss_passive(&mut run, &find_foe_def("scoville_cult"), &mut half);
    assert!(!run
        .combat
        .as_ref()
        .unwrap()
        .walkers
        .iter()
        .any(|w| w.uid == rosa_uid));
    assert_eq!(
        (
            run.combat.as_ref().unwrap().boss_board[0].atk,
            run.combat.as_ref().unwrap().boss_board[0].hp
        ),
        (2, 3)
    );

    run.combat.as_mut().unwrap().turn = 6;
    run.combat.as_mut().unwrap().boss_board = vec![make_cat("imp", 2, 3, &[])];
    run_boss_passive(&mut run, &find_foe_def("scoville_cult"), &mut half);
    assert_eq!(
        (
            run.combat.as_ref().unwrap().boss_board[0].atk,
            run.combat.as_ref().unwrap().boss_board[0].hp
        ),
        (3, 4)
    );

    let mut wyrm = fight_run("house", "wyrm_brood");
    wyrm.act_index = 4;
    wyrm.combat.as_mut().unwrap().enchants = vec![
        EnchantUnit {
            uid: "e1".into(),
            card_uid: None,
            card_id: "pizza_stone".into(),
            name: "Pizza Stone".into(),
            icon: "🪨".into(),
            color: Color::Iron,
            counters: 0,
            used_turn: 0,
            is_enchant: true,
        },
        EnchantUnit {
            uid: "e2".into(),
            card_uid: None,
            card_id: "cat_tree".into(),
            name: "Cat Tree".into(),
            icon: "🌴".into(),
            color: Color::Iron,
            counters: 0,
            used_turn: 0,
            is_enchant: true,
        },
    ];
    let mut r1 = SeqRng::constant(0.1);
    wyrm.combat.as_mut().unwrap().turn = 2;
    run_boss_passive(&mut wyrm, &find_foe_def("wyrm_brood"), &mut r1);
    assert_eq!(wyrm.combat.as_ref().unwrap().enchants.len(), 2);
    wyrm.combat.as_mut().unwrap().turn = 3;
    run_boss_passive(&mut wyrm, &find_foe_def("wyrm_brood"), &mut r1);
    assert_eq!(wyrm.combat.as_ref().unwrap().enchants.len(), 1);
    assert_eq!(wyrm.combat.as_ref().unwrap().enchants[0].card_id, "cat_tree");
}

#[test]
fn game_stops_on_boss_turn_for_instant_and_stop_modes() {
    let mut run = fight_run("woodfired", "alley_rats");
    let burn = instantiate_card("blaze_spell", &[]);
    let burn_uid = burn.uid.clone();
    {
        let c = run.combat.as_mut().unwrap();
        c.player_board.clear();
        c.boss_board.clear();
        c.hand = vec![burn];
        c.max_heat = 2;
        refuel(c, 2);
    }
    let mut r9 = SeqRng::constant(0.9);
    end_player_turn(&mut run, &mut r9);
    {
        let c = run.combat.as_ref().unwrap();
        assert_eq!(c.sub_phase, SubPhase::Boss);
        assert_eq!(c.stop, Some(BossStop::Combat));
        assert_eq!(c.boss_board.len(), 1);
    }
    let sorcery = instantiate_card("kitten_barracks", &[]);
    let sorc_uid = sorcery.uid.clone();
    let foe_uid = run.combat.as_ref().unwrap().boss_board[0].uid.clone();
    run.combat.as_mut().unwrap().hand.push(sorcery);
    assert!(play_card(&mut run, &sorc_uid, None, &mut r9)
        .reason
        .unwrap()
        .contains("Instants and Flash"));
    assert!(
        play_card(
            &mut run,
            &burn_uid,
            Some(TargetRef::EnemyCreature { uid: foe_uid }),
            &mut r9
        )
        .ok
    );
    assert!(run.combat.as_ref().unwrap().boss_board.is_empty());
    assert!(pass_priority(&mut run, &mut r9));
    assert_eq!(run.combat.as_ref().unwrap().sub_phase, SubPhase::Player);
    assert_eq!(run.combat.as_ref().unwrap().turn, 2);

    let mut quiet = fight_run("woodfired", "alley_rats");
    {
        let c = quiet.combat.as_mut().unwrap();
        c.hand = vec![instantiate_card("blaze_spell", &[])];
        c.max_heat = 2;
        refuel(c, 2);
        c.player_board.clear();
    }
    set_stop_mode(&mut quiet, StopMode::Off);
    end_player_turn(&mut quiet, &mut r9);
    assert_eq!(quiet.combat.as_ref().unwrap().sub_phase, SubPhase::Player);
    assert_eq!(quiet.combat.as_ref().unwrap().turn, 2);

    let mut empty = fight_run("woodfired", "alley_rats");
    {
        let c = empty.combat.as_mut().unwrap();
        c.hand = vec![instantiate_card("blaze_spell", &[])];
        refuel(c, 1);
        c.player_board.clear();
    }
    end_player_turn(&mut empty, &mut r9);
    assert_eq!(empty.combat.as_ref().unwrap().sub_phase, SubPhase::Player);
}

#[test]
fn boss_spell_waits_on_stack_and_curdle_counters_it() {
    let bite = 2 + ACTS[0].grit.spell;
    let setup = || {
        let mut run = fight_run("truffle", "ratking");
        {
            let c = run.combat.as_mut().unwrap();
            c.turn = 2;
            c.boss_board.clear();
            c.player_board.clear();
            c.hand = vec![instantiate_card("curdle", &[])];
            c.max_heat = 2;
            refuel(c, 2);
        }
        let mut r9 = SeqRng::constant(0.9);
        end_player_turn(&mut run, &mut r9);
        run
    };

    let mut run = setup();
    let curdle_uid = {
        let c = run.combat.as_ref().unwrap();
        assert_eq!(c.sub_phase, SubPhase::Boss);
        assert_eq!(c.stop, Some(BossStop::Spell));
        assert_eq!(c.stack.len(), 1);
        assert_eq!(c.stack[0].name, "Wheel Toss");
        assert_eq!(c.stack[0].owner, "boss");
        assert_eq!(run.player_hp, 30);
        c.hand[0].uid.clone()
    };
    let mut r9 = SeqRng::constant(0.9);
    assert!(play_card(&mut run, &curdle_uid, None, &mut r9).ok);
    assert!(run.combat.as_ref().unwrap().stack.is_empty());
    pass_priority(&mut run, &mut r9);
    assert_eq!(run.player_hp, 30);

    let mut lone = setup();
    pass_priority(&mut lone, &mut r9);
    assert_eq!(lone.player_hp, 30 - bite);
    assert_eq!(lone.combat.as_ref().unwrap().sub_phase, SubPhase::Player);

    let mut blank = fight_run("truffle", "alley_rats");
    let curdle = instantiate_card("curdle", &[]);
    let cu = curdle.uid.clone();
    {
        let c = blank.combat.as_mut().unwrap();
        c.hand = vec![curdle];
        c.max_heat = 2;
        refuel(c, 2);
    }
    assert!(play_card(&mut blank, &cu, None, &mut r9)
        .reason
        .unwrap()
        .contains("No spell to counter"));
}

#[test]
fn flash_springs_cat_in_on_boss_turn_in_time_to_block() {
    let mut run = fight_run("fortress", "alley_rats");
    let mut flash_cat = instantiate_card("sriracha_tabby", &[]);
    flash_cat.extra_kw.push(Keyword::Flash);
    let fuid = flash_cat.uid.clone();
    {
        let c = run.combat.as_mut().unwrap();
        c.player_board.clear();
        c.boss_board = vec![make_cat("biter", 2, 2, &[])];
        c.hand = vec![flash_cat];
        c.max_heat = 4;
        refuel(c, 4);
    }
    let mut rng = fixed_rng();
    end_player_turn(&mut run, &mut rng);
    assert_eq!(run.combat.as_ref().unwrap().sub_phase, SubPhase::Boss);
    assert_eq!(run.combat.as_ref().unwrap().stop, Some(BossStop::Combat));
    assert!(play_card(&mut run, &fuid, None, &mut rng).ok);
    run.combat
        .as_mut()
        .unwrap()
        .boss_board
        .retain(|u| u.uid == "biter");
    pass_priority(&mut run, &mut rng);
    assert_eq!(run.combat.as_ref().unwrap().sub_phase, SubPhase::Block);
    let hp = run.player_hp;
    let blk_uid = run.combat.as_ref().unwrap().player_board[0].uid.clone();
    assert!(assign_blocker(&mut run, Some(&blk_uid), "biter"));
    resolve_blocks_and_start_player_turn(&mut run, &mut rng);
    settle(&mut run, &mut rng);
    assert!(!run
        .combat
        .as_ref()
        .unwrap()
        .boss_board
        .iter()
        .any(|u| u.uid == "biter"));
    assert_eq!(run.player_hp, hp);
    assert_eq!(run.combat.as_ref().unwrap().sub_phase, SubPhase::Player);
    assert!(!run.combat.as_ref().unwrap().player_board[0].sick);
}

#[test]
fn blocks_locked_in_before_damage_and_instant_changes_outcome() {
    let mut run = fight_run("woodfired", "alley_rats");
    let honey = instantiate_card("hot_honey_spell", &[]);
    let h_uid = honey.uid.clone();
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board = vec![
            make_cat("brute", 4, 4, &[]),
            make_cat("keep", 0, 9, &[Keyword::Defender]),
        ];
        c.player_board = vec![make_cat("guard", 1, 2, &[])];
        c.hand = vec![honey];
        c.max_heat = 1;
        refuel(c, 1);
    }
    set_stop_mode(&mut run, StopMode::Key);
    let mut r9 = SeqRng::constant(0.9);
    end_player_turn(&mut run, &mut r9);
    assert_eq!(run.combat.as_ref().unwrap().sub_phase, SubPhase::Block);
    {
        let c = run.combat.as_mut().unwrap();
        c.boss_board
            .retain(|u| u.uid == "brute" || u.uid == "keep");
        c.incoming_attackers
            .retain(|e| e.attacker_uid == "brute");
    }
    assert!(assign_blocker(&mut run, Some("guard"), "brute"));
    resolve_blocks_and_start_player_turn(&mut run, &mut r9);
    {
        let c = run.combat.as_ref().unwrap();
        assert_eq!(c.sub_phase, SubPhase::Boss);
        assert_eq!(c.stop, Some(BossStop::Damage));
        assert_eq!(
            c.incoming_attackers[0].blocker_uid.as_deref(),
            Some("guard")
        );
    }
    assert_eq!(forecast_combat(&run).unwrap().dies, vec!["guard"]);
    assert!(
        play_card(
            &mut run,
            &h_uid,
            Some(TargetRef::FriendlyCreature {
                uid: "guard".into()
            }),
            &mut r9
        )
        .ok
    );
    assert_eq!(forecast_combat(&run).unwrap().dies, vec!["brute"]);
    pass_priority(&mut run, &mut r9);
    let c = run.combat.as_ref().unwrap();
    assert_eq!(c.sub_phase, SubPhase::Player);
    assert!(!c.boss_board.iter().any(|u| u.uid == "brute"));
    assert!(c.player_board.iter().any(|u| u.uid == "guard"));
    assert_eq!(run.player_hp, 30);
}

#[test]
fn rewards_and_shops_hand_out_pantry_cards_and_no_second_legend() {
    let mut r21 = seeded(21);
    let mut run = create_run("house", &mut r21);
    run.deck.retain(|c| !is_pantry(c));
    let mut seen = 0;
    for i in 0..80u32 {
        let mut ri = seeded(i + 1);
        let choices = card_choices(&run, CombatKind::Fight, &mut ri, 3);
        if choices
            .iter()
            .any(|c| card_def(&c.card_id).unwrap().kind == CardKind::Mana)
        {
            seen += 1;
        }
        assert!(
            choices
                .iter()
                .filter(|c| card_def(&c.card_id).unwrap().kind == CardKind::Mana)
                .count()
                <= 1
        );
        assert!(choices.iter().all(|c| {
            let def = card_def(&c.card_id).unwrap();
            !def.legendary || !run.deck.iter().any(|d| d.id == c.card_id)
        }));
    }
    assert!(seen > 40, "Pantry cards turned up in {seen} of 80 rewards");
    let mut r2 = seeded(2);
    assert!(generate_shop(&run, &mut r2)
        .cards
        .iter()
        .any(|s| card_def(&s.card_id).unwrap().kind == CardKind::Mana));

    let mut r22 = seeded(22);
    let stocked = create_run("house", &mut r22);
    for i in 0..40u32 {
        let mut ri = seeded(i + 1);
        assert!(card_choices(&stocked, CombatKind::Fight, &mut ri, 3)
            .iter()
            .all(|c| card_def(&c.card_id).unwrap().kind != CardKind::Mana));
    }
    let mut r3 = seeded(3);
    assert!(generate_shop(&stocked, &mut r3)
        .cards
        .iter()
        .all(|s| card_def(&s.card_id).unwrap().kind != CardKind::Mana));
    let mut r5 = seeded(5);
    assert!(card_choices(&run, CombatKind::Fight, &mut r5, 3)
        .iter()
        .all(|c| card_def(&c.card_id).unwrap().kind != CardKind::Curse));
}

#[test]
fn run_saved_while_heat_grew_keeps_road_and_gets_pantry() {
    for version in [2u32, 3, 4] {
        let mut r23 = seeded(23);
        let mut old = create_run("truffle", &mut r23);
        let first = available_nodes(&old)[0].clone();
        let mut r24 = seeded(24);
        travel_to(&mut old, &first, &mut r24);
        old.version = version;
        old.deck.retain(|c| !is_pantry(c));
        let json = save_run_json(&old);
        let mut r25 = seeded(25);
        let upgraded = load_run_json(&json, &mut r25).unwrap();
        assert_eq!(upgraded.version, 6);
        assert_eq!(upgraded.phase, RunPhase::Map);
        assert!(upgraded.combat.is_none());
        assert!(upgraded.node_id.is_none());
        assert!(upgraded.path.is_empty());
        assert!(upgraded.deck.iter().filter(|c| is_pantry(c)).count() >= 5);
        assert!(upgraded
            .deck
            .iter()
            .filter(|c| is_pantry(c))
            .all(|c| c.id == "pantry_black" || c.id == "pantry_blue"));
        assert_eq!(upgrade_run(upgraded.clone(), &mut r25).unwrap(), upgraded);
    }
}

#[test]
fn damage_on_ordinary_creatures_wears_off_walker_keeps_lost_loyalty() {
    let mut rng = fixed_rng();
    let mut run = fight_run("house", "alley_rats");
    {
        let mut foe = make_cat("foe", 0, 5, &[]);
        foe.hp = 2;
        foe.sick = true;
        run.combat.as_mut().unwrap().boss_board = vec![foe];
    }
    let plain_uid = seat_unit(&mut run, "crust_sentinel");
    let rosa_uid = seat_unit(&mut run, "cat_rosa");
    {
        let c = run.combat.as_mut().unwrap();
        let p = c.player_board.iter_mut().find(|u| u.uid == plain_uid).unwrap();
        p.hp = 1;
        assert!(p.max_hp > 1);
        c.walkers
            .iter_mut()
            .find(|w| w.uid == rosa_uid)
            .unwrap()
            .loyalty = 1;
    }
    end_player_turn(&mut run, &mut rng);
    {
        let c = run.combat.as_ref().unwrap();
        let p = c.player_board.iter().find(|u| u.uid == plain_uid).unwrap();
        assert_eq!(p.hp, p.max_hp);
        assert_eq!(
            c.walkers.iter().find(|w| w.uid == rosa_uid).unwrap().loyalty,
            1
        );
        assert_eq!(c.boss_board[0].hp, 5);
    }
    to_next_turn(&mut run, &mut rng);
    assert_eq!(
        run.combat
            .as_ref()
            .unwrap()
            .walkers
            .iter()
            .find(|w| w.uid == rosa_uid)
            .unwrap()
            .loyalty,
        1
    );
}

// --- 45..53: Mana, Deck Library & Duel Tests (from multiplayer-and-mana.test.js) ---

fn duel_rng() -> SeqRng {
    SeqRng::constant(0.25)
}

fn new_duel() -> DuelMatch {
    let mut rng = duel_rng();
    let d0 = DuelDeckInput {
        name: STARTER_DECKS[0].name.to_string(),
        cards: STARTER_DECKS[0].cards.iter().map(|s| (*s).to_string()).collect(),
    };
    let d1 = DuelDeckInput {
        name: STARTER_DECKS[1].name.to_string(),
        cards: STARTER_DECKS[1].cards.iter().map(|s| (*s).to_string()).collect(),
    };
    create_match(&d0, &d1, &mut rng).unwrap()
}

fn give_duel_cards(duel: &mut DuelMatch, side: usize, ids: &[&str]) -> Vec<CardInst> {
    let c = duel.players[side].combat.as_mut().unwrap();
    c.hand = ids.iter().map(|id| instantiate_card(id, &[])).collect();
    c.heat = 6;
    c.max_heat = 6;
    let mut m = BTreeMap::new();
    m.insert("marinara".to_string(), 2);
    m.insert("oven".to_string(), 2);
    m.insert("mozzarella".to_string(), 2);
    c.mana = ManaPool(m);
    c.hand.clone()
}

fn duel_move(duel: &mut DuelMatch, side: usize, action: DuelAction) {
    let mut rng = duel_rng();
    let res = apply_action(duel, side, &action, &mut rng);
    assert!(res.ok, "{:?}", res.reason);
}

#[test]
fn pantry_produces_own_color_matching_mana_spent_before_wild() {
    let mut rng = duel_rng();
    let mut run = create_run("woodfired", &mut rng);
    start_combat(&mut run, find_foe_def("alley_rats"), CombatKind::Fight, &mut rng);
    let red = instantiate_card("oven_spark_kit", &[]);
    let blue = instantiate_card("peel_bounce", &[]);
    let pantry = instantiate_card("pantry_red", &[]);
    let neutral = instantiate_card("delivery_kitten", &[]);
    let (ru, pu, nu) = (red.uid.clone(), pantry.uid.clone(), neutral.uid.clone());
    run.combat.as_mut().unwrap().hand = vec![red, blue.clone(), pantry, neutral];

    assert!(play_card(&mut run, &pu, None, &mut rng).ok);
    {
        let c = run.combat.as_ref().unwrap();
        assert_eq!(c.heat, 2);
        assert_eq!(c.mana.get("wild"), 1);
        assert_eq!(c.mana.get("marinara"), 1);
    }
    assert!(play_card(&mut run, &ru, None, &mut rng).ok);
    {
        let c = run.combat.as_mut().unwrap();
        assert_eq!(c.mana.get("wild"), 1);
        assert_eq!(c.mana.get("marinara"), 0);
    }
    run.combat.as_mut().unwrap().heat += 1;
    assert!(play_card(&mut run, &nu, None, &mut rng).ok);
    assert_eq!(run.combat.as_ref().unwrap().mana.get("wild"), 1);

    begin_player_turn(&mut run, &mut rng);
    {
        let c = run.combat.as_ref().unwrap();
        assert_eq!(c.mana.get("wild"), 1);
        assert_eq!(c.mana.get("marinara"), 1);
        assert_eq!(c.heat, 2);
    }
    let mut m = BTreeMap::new();
    m.insert("marinara".to_string(), 1);
    run.combat.as_mut().unwrap().mana = ManaPool(m);
    assert_eq!(
        playability(&run, &blue).as_deref(),
        Some("Need Oven Frost mana")
    );
    assert_eq!(run.combat.as_ref().unwrap().heat, 2);
}

#[test]
fn version_5_mid_fight_saves_gain_mana_without_restarting() {
    let mut rng = duel_rng();
    let mut run = create_run("woodfired", &mut rng);
    start_combat(&mut run, find_foe_def("alley_rats"), CombatKind::Fight, &mut rng);
    run.version = 5;
    {
        let c = run.combat.as_mut().unwrap();
        c.pantry_row = vec!["pantry_red".into(), "pantry_blue".into()];
        c.max_heat = 3;
        c.heat = 2;
    }
    let mut val = serde_json::to_value(&run).unwrap();
    val["combat"].as_object_mut().unwrap().remove("mana");
    let migrated = upgrade_run_value(val, &mut rng).unwrap();
    assert_eq!(migrated.version, 6);
    assert_eq!(migrated.phase, RunPhase::Combat);
    let c = migrated.combat.as_ref().unwrap();
    assert_eq!(c.heat, 2);
    assert_eq!(c.mana.total(), 2);
}

#[test]
fn deck_library_enforces_size_pantry_copy_limits_and_saves() {
    let cards: Vec<String> = STARTER_DECKS[0].cards.iter().map(|s| (*s).to_string()).collect();
    let deck = SavedDeck {
        id: "deck-example".into(),
        name: "Friday Pie".into(),
        cards: cards.clone(),
    };
    assert!(validate_saved_deck(&deck).is_ok());
    assert!(validate_deck(&deck.name, &cards[1..])
        .unwrap_err()
        .contains("16 cards"));

    let dup: Vec<String> = cards
        .iter()
        .map(|id| {
            if id == "dough_acrobat" {
                "cat_sansa".to_string()
            } else {
                id.clone()
            }
        })
        .collect();
    assert!(validate_deck(&deck.name, &dup)
        .unwrap_err()
        .contains("Too many copies"));

    let mut short_pantry = cards.clone();
    short_pantry[0] = "delivery_kitten".to_string();
    assert!(validate_deck(&deck.name, &short_pantry)
        .unwrap_err()
        .contains("6 Pantry"));

    let mut malformed = cards.clone();
    malformed[0] = "constructor".to_string();
    assert!(validate_deck(&deck.name, &malformed)
        .unwrap_err()
        .contains("Unknown card"));

    let saved = save_decks_json(&[deck.clone()]);
    let mut loaded = load_decks_json(&saved);
    assert_eq!(loaded.len(), 1);
    assert_eq!(loaded[0].name, deck.name);
    let mut rng = duel_rng();
    let run = create_run_from_deck(&loaded[0].id, &loaded[0].name, &loaded[0].cards, &mut rng);
    let run_ids: Vec<String> = run.deck.iter().map(|c| c.id.clone()).collect();
    assert_eq!(run_ids, deck.cards);
    loaded[0].cards.pop();
    assert_eq!(run.deck.len(), 16);
}

#[test]
fn duel_can_only_see_own_hand_and_rejects_out_of_turn() {
    let mut duel = new_duel();
    give_duel_cards(&mut duel, 0, &["blaze_spell"]);
    let secret = give_duel_cards(&mut duel, 1, &["curdle"]);
    let host = view_for(&duel, 0);
    let guest = view_for(&duel, 1);
    assert_eq!(host.hand[0].id, "blaze_spell");
    assert_eq!(guest.hand[0].id, "curdle");
    assert_eq!(host.players[1].hand_count, 1);
    let host_json = serde_json::to_string(&host).unwrap();
    assert!(!host_json.contains(&secret[0].uid));
    let mut rng = duel_rng();
    assert!(
        !apply_action(
            &mut duel,
            1,
            &DuelAction::Play {
                uid: secret[0].uid.clone(),
                target: None,
            },
            &mut rng
        )
        .ok
    );
    assert_eq!(duel.revision, 0);
}

#[test]
fn duel_spell_waits_for_both_passes_and_curdle_counters_it() {
    let mut duel = new_duel();
    let blaze = give_duel_cards(&mut duel, 0, &["blaze_spell"]);
    let curdle = give_duel_cards(&mut duel, 1, &["curdle"]);
    duel_move(
        &mut duel,
        0,
        DuelAction::Play {
            uid: blaze[0].uid.clone(),
            target: Some(TargetRef::Boss),
        },
    );
    assert_eq!(duel.players[1].player_hp, 30);
    assert!(view_for(&duel, 1).hand[0].legal);
    duel_move(
        &mut duel,
        1,
        DuelAction::Play {
            uid: curdle[0].uid.clone(),
            target: None,
        },
    );
    duel_move(&mut duel, 0, DuelAction::Pass);
    duel_move(&mut duel, 1, DuelAction::Pass);
    assert!(duel.stack.is_empty());
    assert_eq!(duel.players[1].player_hp, 30);
    assert_eq!(duel.priority, 0);
}

#[test]
fn duel_turn_hands_off_rival_blocks_and_damage_resolves() {
    let mut duel = new_duel();
    let prowler = give_duel_cards(&mut duel, 0, &["pep_prowler"]);
    duel_move(
        &mut duel,
        0,
        DuelAction::Play {
            uid: prowler[0].uid.clone(),
            target: None,
        },
    );
    duel_move(&mut duel, 0, DuelAction::End);
    let squire = give_duel_cards(&mut duel, 1, &["dough_squire"]);
    duel_move(
        &mut duel,
        1,
        DuelAction::Play {
            uid: squire[0].uid.clone(),
            target: None,
        },
    );
    duel_move(&mut duel, 1, DuelAction::End);

    let attacker_uid = duel.players[0].combat.as_ref().unwrap().player_board[0]
        .uid
        .clone();
    let blocker_uid = duel.players[1].combat.as_ref().unwrap().player_board[0]
        .uid
        .clone();
    duel_move(
        &mut duel,
        0,
        DuelAction::Attack {
            uids: vec![attacker_uid.clone()],
            walker: None,
        },
    );
    assert_eq!(duel.phase, DuelPhase::Block);
    duel_move(
        &mut duel,
        1,
        DuelAction::Block {
            attacker: attacker_uid,
            blocker: Some(blocker_uid),
        },
    );
    duel_move(&mut duel, 1, DuelAction::Lock);
    duel_move(&mut duel, 0, DuelAction::Pass);
    duel_move(&mut duel, 1, DuelAction::Pass);

    assert_eq!(duel.players[0].combat.as_ref().unwrap().player_board[0].hp, 1);
    assert!(duel.players[1].combat.as_ref().unwrap().player_board.is_empty());
    assert_eq!(duel.players[1].player_hp, 30);
    assert_eq!(duel.phase, DuelPhase::Main);
    assert!(!view_for(&duel, 0).may_attack);
}

#[test]
fn lethal_spell_ends_duel_without_adventure_rewards() {
    let mut duel = new_duel();
    duel.players[1].player_hp = 4;
    let spell = give_duel_cards(&mut duel, 0, &["blaze_spell"]);
    duel_move(
        &mut duel,
        0,
        DuelAction::Play {
            uid: spell[0].uid.clone(),
            target: Some(TargetRef::Boss),
        },
    );
    duel_move(&mut duel, 1, DuelAction::Pass);
    duel_move(&mut duel, 0, DuelAction::Pass);
    assert_eq!(view_for(&duel, 0).winner, Some(DuelWinner::Side(0)));
    assert_eq!(view_for(&duel, 1).phase, DuelPhase::Over);
    assert!(duel.players[0].reward.is_none());
}

#[test]
fn peel_flick_returns_original_played_card_to_rival_hand() {
    let mut duel = new_duel();
    let red = give_duel_cards(&mut duel, 0, &["pep_prowler"]);
    duel_move(
        &mut duel,
        0,
        DuelAction::Play {
            uid: red[0].uid.clone(),
            target: None,
        },
    );
    duel_move(&mut duel, 0, DuelAction::End);
    let peel = give_duel_cards(&mut duel, 1, &["peel_bounce"]);
    let cat_uid = duel.players[0].combat.as_ref().unwrap().player_board[0]
        .uid
        .clone();
    duel_move(
        &mut duel,
        1,
        DuelAction::Play {
            uid: peel[0].uid.clone(),
            target: Some(TargetRef::EnemyCreature { uid: cat_uid }),
        },
    );
    duel_move(&mut duel, 0, DuelAction::Pass);
    duel_move(&mut duel, 1, DuelAction::Pass);
    let c0 = duel.players[0].combat.as_ref().unwrap();
    assert!(c0.player_board.is_empty());
    assert!(c0.hand.iter().any(|c| c.uid == red[0].uid));
    assert!(!c0.discard_pile.iter().any(|c| c.uid == red[0].uid));
}

#[test]
fn empty_draw_pile_costs_duel_without_reshuffling() {
    let mut duel = new_duel();
    {
        let c = duel.players[1].combat.as_mut().unwrap();
        c.draw_pile.clear();
        c.discard_pile = vec![instantiate_card("pantry_white", &[])];
    }
    duel_move(&mut duel, 0, DuelAction::End);
    assert_eq!(duel.winner, Some(DuelWinner::Side(0)));
    assert_eq!(duel.players[1].combat.as_ref().unwrap().discard_pile.len(), 1);
}

// --- 54..56: Data Integrity, Wire Protocol & FX Tests ------------------------

#[test]
fn data_table_counts_and_integrity() {
    assert_eq!(ALL_COLORS.len(), 7);
    assert_eq!(MANA_COLORS.len(), 5);
    assert_eq!(ALL_KEYWORDS.len(), 9);
    assert_eq!(ALL_ENHANCEMENTS.len(), 7);
    assert_eq!(CARD_DEFS.len(), 87);
    assert_eq!(CURSE_DEFS.len(), 4);
    assert_eq!(all_card_defs().len(), 91);
    assert_eq!(STARTER_DECKS.len(), 4);
    for sd in STARTER_DECKS {
        assert_eq!(sd.cards.len(), 16);
        let cards: Vec<String> = sd.cards.iter().map(|s| (*s).to_string()).collect();
        assert!(validate_deck(sd.name, &cards).is_ok());
    }
    assert_eq!(RELIC_DEFS.len(), 19);
    let elite_count: usize = BOSS_TIERS.iter().map(|t| t.len()).sum();
    assert_eq!(elite_count, 22);
    assert_eq!(ACTS.len(), 5);
    let foe_count: usize = ACTS.iter().map(|a| a.foes.len()).sum();
    assert_eq!(foe_count, 20);
    let dark_count: usize = ACTS.iter().map(|a| a.dark_ids.len()).sum();
    assert_eq!(dark_count, 10);
    assert_eq!(EVENTS.len(), 13);
}

#[test]
fn duel_json_wire_format_matches_js_protocol() {
    let action_play: DuelAction = serde_json::from_str(
        r#"{"type":"play","uid":"card_1","target":{"kind":"boss"}}"#,
    )
    .unwrap();
    assert_eq!(
        action_play,
        DuelAction::Play {
            uid: "card_1".into(),
            target: Some(TargetRef::Boss),
        }
    );
    let action_block: DuelAction = serde_json::from_str(
        r#"{"type":"block","attacker":"u_1","blocker":null}"#,
    )
    .unwrap();
    assert_eq!(
        action_block,
        DuelAction::Block {
            attacker: "u_1".into(),
            blocker: None,
        }
    );

    let duel = new_duel();
    let view = view_for(&duel, 0);
    let json = serde_json::to_value(&view).unwrap();
    assert_eq!(json["you"], 0);
    assert_eq!(json["phase"], "main");
    assert!(json["winner"].is_null());
    assert!(json["players"][0]["deckCount"].is_number());
    assert!(json["players"][0]["handCount"].is_number());
    assert!(json["mayAttack"].is_boolean());
    assert!(json["mayDraw"].is_boolean());

    let draw_val = serde_json::to_value(Some(DuelWinner::Draw)).unwrap();
    assert_eq!(draw_val, "draw");
    let side_val = serde_json::to_value(Some(DuelWinner::Side(1))).unwrap();
    assert_eq!(side_val, 1);
}

#[test]
fn fx_and_motion_events_emit_and_stay_muted_during_forecast() {
    let mut run = fight_run("woodfired", "alley_rats");
    {
        let c = run.combat.as_mut().unwrap();
        c.player_board = vec![make_cat("a", 3, 2, &[])];
        c.boss_board.clear();
        c.drain_fx();
    }
    toggle_declared_attacker(&mut run, "a");
    let _ = forecast_combat(&run);
    let (fx_after_forecast, motion_after_forecast) = run.combat.as_mut().unwrap().drain_fx();
    assert!(fx_after_forecast.is_empty());
    assert!(motion_after_forecast.is_empty());

    attack_with_creature(&mut run, "a", &TargetRef::Boss);
    let (fx, motion) = run.combat.as_mut().unwrap().drain_fx();
    assert!(!fx.is_empty());
    assert!(motion
        .iter()
        .any(|m| matches!(m, MotionEvent::Strike { from, to } if from == "a" && to == "boss")));
}
