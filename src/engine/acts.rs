use crate::engine::rng::Rng;
use crate::engine::types::{
    ActDef, ActMap, BASE_PLAYER_HP, BossSpellType, CardKind, CombatKind, DarkAbilitySpec, DarkFx,
    DarkUltSpec, DarkWalkerSpec, DeckPickKind, EnhancementId, EventChoiceDef, EventDef,
    EventEffectDef, FLOORS, FoeDef, GambleDef, GambleOutcomeDef, GritDef, Keyword, LANES, MapNode,
    MinionSpec, Phase2Changes, Phase2Def, ROADS, Rarity, StaticBossSpell, StopInfo, StopType,
};
use std::collections::BTreeMap;

// --- Stop Metadata -----------------------------------------------------------

pub const fn stop_info(kind: StopType) -> StopInfo {
    match kind {
        StopType::Fight => StopInfo {
            kind: StopType::Fight,
            name: "Skirmish",
            icon: "⚔️",
            tip: "A kitchen brawl: coins and a new card",
        },
        StopType::Elite => StopInfo {
            kind: StopType::Elite,
            name: "Elite",
            icon: "💀",
            tip: "A famous monster. A hard fight that pays a Chef Joker",
        },
        StopType::Event => StopInfo {
            kind: StopType::Event,
            name: "Mystery Order",
            icon: "❓",
            tip: "Who knows what is in the box?",
        },
        StopType::Shop => StopInfo {
            kind: StopType::Shop,
            name: "Tavern",
            icon: "🛒",
            tip: "Spend Dough Coins on cards, Jokers and deck work",
        },
        StopType::Rest => StopInfo {
            kind: StopType::Rest,
            name: "Break Room",
            icon: "💤",
            tip: "Nap, season a card, or throw one out",
        },
        StopType::Treasure => StopInfo {
            kind: StopType::Treasure,
            name: "Walk-in Fridge",
            icon: "🎁",
            tip: "A free Chef Joker",
        },
        StopType::Boss => StopInfo {
            kind: StopType::Boss,
            name: "Rival Pizzeria",
            icon: "👑",
            tip: "Beat it to clear the act",
        },
    }
}

// --- Map Generator (100% faithful to kds_cards_acts.js) ----------------------

fn fixed_stop_for_floor(floor: usize) -> Option<StopType> {
    if floor == 0 {
        Some(StopType::Fight)
    } else if floor == 5 {
        Some(StopType::Treasure)
    } else if floor == FLOORS - 1 {
        Some(StopType::Rest)
    } else {
        None
    }
}

fn is_never_twice(kind: StopType) -> bool {
    matches!(kind, StopType::Elite | StopType::Shop | StopType::Rest)
}

const EARLY_ODDS: &[(StopType, f64)] = &[
    (StopType::Fight, 60.0),
    (StopType::Event, 34.0),
    (StopType::Shop, 6.0),
];

const LATER_ODDS: &[(StopType, f64)] = &[
    (StopType::Fight, 42.0),
    (StopType::Event, 24.0),
    (StopType::Elite, 15.0),
    (StopType::Shop, 9.0),
    (StopType::Rest, 10.0),
];

fn weighted_pick(list: &[(StopType, f64)], rng: &mut dyn Rng) -> StopType {
    let total: f64 = list.iter().map(|(_, w)| *w).sum();
    let mut at = rng.next_f64() * total;
    for &(value, w) in list {
        at -= w;
        if at <= 0.0 {
            return value;
        }
    }
    list[list.len() - 1].0
}

pub fn generate_map(rng: &mut dyn Rng) -> ActMap {
    struct TempStop {
        id: String,
        floor: usize,
        lane: usize,
        node_type: Option<StopType>,
        next: Vec<String>,
    }

    let id_of = |floor: usize, lane: usize| format!("f{floor}l{lane}");
    let mut grid: Vec<BTreeMap<usize, TempStop>> =
        (0..FLOORS).map(|_| BTreeMap::new()).collect();

    let ensure_stop = |grid: &mut Vec<BTreeMap<usize, TempStop>>, floor: usize, lane: usize| {
        grid[floor].entry(lane).or_insert_with(|| TempStop {
            id: format!("f{floor}l{lane}"),
            floor,
            lane,
            node_type: None,
            next: Vec::new(),
        });
    };

    let mut first: Option<usize> = None;
    for road in 0..ROADS {
        let mut lane = ((rng.next_f64() * (LANES as f64)).floor() as usize).min(LANES - 1);
        if road == 0 {
            first = Some(lane);
        } else if road == 1 && Some(lane) == first {
            lane = (lane + 2) % LANES;
        }
        ensure_stop(&mut grid, 0, lane);
        for floor in 0..(FLOORS - 1) {
            let mut ways = Vec::with_capacity(3);
            for offset in [-1_isize, 0, 1] {
                let cand = (lane as isize) + offset;
                if cand < 0 || cand >= (LANES as isize) {
                    continue;
                }
                let to = cand as usize;
                let crosses = lane != to
                    && grid[floor]
                        .get(&to)
                        .is_some_and(|s| s.next.contains(&id_of(floor + 1, lane)));
                if !crosses {
                    ways.push(to);
                }
            }
            let to_idx = ((rng.next_f64() * (ways.len() as f64)).floor() as usize)
                .min(ways.len().saturating_sub(1));
            let to = ways[to_idx];
            ensure_stop(&mut grid, floor, lane);
            ensure_stop(&mut grid, floor + 1, to);
            let target_id = id_of(floor + 1, to);
            let here = grid[floor].get_mut(&lane).unwrap();
            if !here.next.contains(&target_id) {
                here.next.push(target_id);
            }
            lane = to;
        }
    }

    let mut stops: Vec<TempStop> = grid
        .into_iter()
        .flat_map(|row| row.into_values())
        .collect();

    let fits = |stops: &[TempStop], idx: usize, kind: StopType| -> bool {
        let stop = &stops[idx];
        if kind == StopType::Rest && (stop.floor < 3 || stop.floor == FLOORS - 2) {
            return false;
        }
        if kind == StopType::Elite && stop.floor < 3 {
            return false;
        }
        if is_never_twice(kind) {
            let has_before = stops
                .iter()
                .any(|s| s.next.contains(&stop.id) && s.node_type == Some(kind));
            if has_before {
                return false;
            }
            let has_after = stops
                .iter()
                .any(|s| stop.next.contains(&s.id) && s.node_type == Some(kind));
            if has_after {
                return false;
            }
        }
        true
    };

    for idx in 0..stops.len() {
        if let Some(fixed) = fixed_stop_for_floor(stops[idx].floor) {
            stops[idx].node_type = Some(fixed);
            continue;
        }
        let base_odds = if stops[idx].floor < 3 {
            EARLY_ODDS
        } else {
            LATER_ODDS
        };
        let filtered: Vec<(StopType, f64)> = base_odds
            .iter()
            .copied()
            .filter(|&(t, _)| fits(&stops, idx, t))
            .collect();
        stops[idx].node_type = Some(weighted_pick(&filtered, rng));
    }

    let ensure_type =
        |stops: &mut Vec<TempStop>, kind: StopType, wanted: usize, floors: &[usize], rng: &mut dyn Rng| {
            loop {
                let have = stops
                    .iter()
                    .filter(|s| s.node_type == Some(kind) && floors.contains(&s.floor))
                    .count();
                if have >= wanted {
                    break;
                }
                let open: Vec<usize> = (0..stops.len())
                    .filter(|&i| {
                        fixed_stop_for_floor(stops[i].floor).is_none()
                            && floors.contains(&stops[i].floor)
                            && matches!(
                                stops[i].node_type,
                                Some(StopType::Fight) | Some(StopType::Event)
                            )
                            && fits(stops, i, kind)
                    })
                    .collect();
                if open.is_empty() {
                    break;
                }
                let pick_i = ((rng.next_f64() * (open.len() as f64)).floor() as usize)
                    .min(open.len() - 1);
                stops[open[pick_i]].node_type = Some(kind);
            }
        };

    ensure_type(&mut stops, StopType::Shop, 1, &[1, 2, 3, 4], rng);
    ensure_type(&mut stops, StopType::Shop, 1, &[6, 7, 8, 9], rng);
    ensure_type(&mut stops, StopType::Elite, 2, &[3, 4, 6, 7, 8, 9], rng);

    let nodes: Vec<MapNode> = stops
        .into_iter()
        .map(|s| {
            let next = if s.floor == FLOORS - 1 {
                vec!["boss".to_string()]
            } else {
                s.next
            };
            MapNode {
                id: s.id,
                floor: s.floor,
                lane: s.lane as f64,
                node_type: s.node_type.unwrap_or(StopType::Fight),
                next,
            }
        })
        .collect();

    let boss = MapNode {
        id: "boss".to_string(),
        floor: FLOORS,
        lane: ((LANES - 1) as f64) / 2.0,
        node_type: StopType::Boss,
        next: Vec::new(),
    };

    ActMap { nodes, boss }
}

// --- Helper Constructors for Static Foe/Minion/Spell Data --------------------

const fn m(
    name: &'static str,
    sprite: &'static str,
    icon: &'static str,
    atk: i32,
    hp: i32,
    kw: &'static [Keyword],
) -> MinionSpec {
    MinionSpec {
        name,
        sprite,
        icon,
        atk,
        hp,
        kw,
    }
}

const fn sp(name: &'static str, spell_type: BossSpellType, val: i32) -> StaticBossSpell {
    StaticBossSpell {
        name,
        spell_type,
        val,
    }
}

const fn base_elite(
    id: &'static str,
    sprite: &'static str,
    name: &'static str,
    icon: &'static str,
    hp: i32,
    tag: &'static str,
    passive: &'static str,
    minions: &'static [MinionSpec],
    spell: StaticBossSpell,
) -> FoeDef {
    FoeDef {
        id,
        sprite,
        name,
        shop: None,
        icon,
        hp,
        tag,
        passive,
        turn_start: &[],
        on_damaged: None,
        armor: 0,
        on_summon_buff: None,
        on_summon_kw: None,
        summon_every: None,
        spell_every: None,
        start_minions: &[],
        minions,
        spell: Some(spell),
        phase2: None,
    }
}

const fn base_foe(
    id: &'static str,
    sprite: &'static str,
    name: &'static str,
    icon: &'static str,
    hp: i32,
    minions: &'static [MinionSpec],
    spell: StaticBossSpell,
) -> FoeDef {
    FoeDef {
        id,
        sprite,
        name,
        shop: None,
        icon,
        hp,
        tag: "Skirmish",
        passive: "Calls in help every other turn",
        turn_start: &[],
        on_damaged: None,
        armor: 0,
        on_summon_buff: None,
        on_summon_kw: None,
        summon_every: Some(2),
        spell_every: Some(4),
        start_minions: &[],
        minions,
        spell: Some(spell),
        phase2: None,
    }
}

// --- Duel Placeholder Foe ----------------------------------------------------

pub const DUEL_FOE: FoeDef = FoeDef {
    id: "duel",
    sprite: "ratking",
    name: "Rival Chef",
    shop: None,
    icon: "⚔️",
    hp: BASE_PLAYER_HP,
    tag: "Duel",
    passive: "",
    turn_start: &[],
    on_damaged: None,
    armor: 0,
    on_summon_buff: None,
    on_summon_kw: None,
    summon_every: None,
    spell_every: None,
    start_minions: &[],
    minions: &[],
    spell: None,
    phase2: None,
};

// --- Elites: BOSS_TIERS (22 elites across 5 tiers) ---------------------------

pub const BOSS_TIERS: &[&[FoeDef]] = &[
    // Tier 0 (Act 1)
    &[
        FoeDef {
            on_damaged: Some("summon_rat"),
            ..base_elite(
                "ratking",
                "ratking",
                "The Rat King",
                "🐀",
                18,
                "Pizza Castle",
                "Spawns a 1/1 Rat when hurt",
                &[
                    m("Cheese Rat", "rat", "🐭", 2, 1, &[Keyword::Haste]),
                    m("Cart Guard", "rat", "🐀", 1, 3, &[Keyword::Defender]),
                    m("Sewer Thief", "possum", "🐁", 2, 2, &[]),
                ],
                sp("Wheel Toss", BossSpellType::DmgPlayer, 2),
            )
        },
        FoeDef {
            turn_start: &["heal_1"],
            ..base_elite(
                "ratula",
                "ratula",
                "Count Ratula",
                "🧛",
                18,
                "Pizza Castle",
                "Heals +1 HP each turn",
                &[
                    m(
                        "Vampire Bat",
                        "bat",
                        "🦇",
                        2,
                        1,
                        &[Keyword::Flying, Keyword::Lifelink],
                    ),
                    m("Winged Rat", "wingrat", "🐀", 2, 2, &[Keyword::Lifelink]),
                ],
                sp("Marinara Drain", BossSpellType::DrainPlayer, 2),
            )
        },
        FoeDef {
            turn_start: &["ping_ally_1"],
            ..base_elite(
                "pterano",
                "pterano",
                "Pepperonodon",
                "🦅",
                17,
                "Pizza Castle",
                "Pings a random cat for 1 dmg",
                &[
                    m(
                        "Dive Flier",
                        "pigeon",
                        "🦅",
                        2,
                        1,
                        &[Keyword::Flying, Keyword::Haste],
                    ),
                    m("Crisp Wing", "whelp", "🦎", 2, 2, &[Keyword::Flying]),
                ],
                sp("Swoop Strike", BossSpellType::DmgPlayer, 2),
            )
        },
        FoeDef {
            on_summon_buff: Some((0, 1)),
            ..base_elite(
                "anchovy",
                "anchovy",
                "Sir Anchovy",
                "🐟",
                19,
                "New Challenger",
                "His minions enter with +0/+1",
                &[
                    m("Brine Guard", "turtle", "🐟", 1, 3, &[Keyword::Defender]),
                    m("Salt Lancer", "snail", "🦈", 3, 2, &[]),
                ],
                sp("Brine Splash", BossSpellType::AoeAlly1, 1),
            )
        },
    ],
    // Tier 1 (Act 2)
    &[
        FoeDef {
            armor: 1,
            ..base_elite(
                "shellosaur",
                "shellosaur",
                "Calzonesaurus",
                "🦕",
                28,
                "Pizza Castle",
                "Armor 1 against hits of 3+",
                &[
                    m("Crust Raptor", "trex", "🦖", 3, 2, &[Keyword::FirstStrike]),
                    m("Calzone Shell", "turtle", "🥟", 1, 5, &[Keyword::Defender]),
                ],
                sp("Steam Vent", BossSpellType::AoeAlly1, 1),
            )
        },
        FoeDef {
            turn_start: &["sauce_lob"],
            ..base_elite(
                "stego",
                "stego",
                "Stegosaucus",
                "🦎",
                27,
                "Pizza Castle",
                "Lobs 2 dmg sauce every other turn",
                &[
                    m("Sauce Spiker", "tomato", "🌶️", 3, 3, &[]),
                    m("Plated Tail", "turtle", "🛡️", 2, 4, &[Keyword::Defender]),
                ],
                sp("Tail Whip", BossSpellType::DmgStrongestAlly, 3),
            )
        },
        FoeDef {
            turn_start: &["buff_minions_atk"],
            ..base_elite(
                "pineapple",
                "pineapple",
                "Lord Pineapple",
                "🍍",
                26,
                "Pizza Castle",
                "Gives his minions +1/+0 each turn",
                &[
                    m("Tangy Ring", "wheel", "🍍", 2, 2, &[Keyword::Haste]),
                    m("Ham Squire", "dog", "🍖", 2, 4, &[]),
                ],
                sp("Tropical Decree", BossSpellType::DmgPlayer, 3),
            )
        },
        FoeDef {
            turn_start: &["heal_2"],
            ..base_elite(
                "brioche",
                "brioche",
                "Baroness Brioche",
                "🥐",
                26,
                "New Challenger",
                "Heals +2 HP every boss turn",
                &[
                    m(
                        "Pastry Guard",
                        "snail",
                        "🥐",
                        2,
                        4,
                        &[Keyword::Defender, Keyword::Lifelink],
                    ),
                    m(
                        "Flaky Duelist",
                        "magpie",
                        "🥖",
                        3,
                        2,
                        &[Keyword::FirstStrike],
                    ),
                ],
                sp("Glaze Shield", BossSpellType::BuffBossBoard, 1),
            )
        },
    ],
    // Tier 2 (Act 3)
    &[
        FoeDef {
            turn_start: &["roar_late"],
            ..base_elite(
                "trex",
                "trex",
                "Tyrannosaurus Crust",
                "🦖",
                36,
                "Pizza Castle",
                "Roars for 2 Chef dmg from Turn 3+",
                &[
                    m("Jaw Snapper", "trex", "🦖", 4, 3, &[Keyword::Trample]),
                    m("Crust Stomper", "tricera", "🦕", 3, 5, &[Keyword::Trample]),
                ],
                sp("Mighty Chomp", BossSpellType::DmgStrongestAlly, 4),
            )
        },
        FoeDef {
            start_minions: &[
                m("Garlic Head", "whelp", "🥨", 2, 2, &[]),
                m("Garlic Head", "whelp", "🥨", 2, 2, &[]),
            ],
            ..base_elite(
                "hydra",
                "hydra",
                "Garlic Knot Hydra",
                "🐍",
                38,
                "Pizza Castle",
                "Starts with two 2/2 Garlic Heads",
                &[
                    m("Knot Snapper", "hydra", "🥨", 3, 3, &[Keyword::FirstStrike]),
                    m("Butter Fang", "skunk", "🐍", 4, 2, &[Keyword::Haste]),
                ],
                sp("Garlic Breath", BossSpellType::AoeAlly2, 2),
            )
        },
        FoeDef {
            turn_start: &["heal_3"],
            ..base_elite(
                "yeastbeast",
                "yeastbeast",
                "The Yeast Beast",
                "🫧",
                36,
                "Pizza Castle",
                "Regenerates +3 HP every turn!",
                &[
                    m("Rising Ooze", "yeastbeast", "🫧", 2, 5, &[Keyword::Lifelink]),
                    m("Ferment Blob", "tomato", "🍄", 4, 3, &[Keyword::Trample]),
                ],
                sp("Proof Surge", BossSpellType::BuffBossBoard, 2),
            )
        },
        FoeDef {
            turn_start: &["inspector_cite"],
            ..base_elite(
                "inspector",
                "inspector",
                "Health Inspector",
                "📋",
                35,
                "Pizza Castle",
                "Freezes your top cat & fines 1🪙",
                &[
                    m("Code Officer", "inspector", "📋", 3, 4, &[Keyword::Defender]),
                    m("Temp Probe", "wasp", "🌡️", 3, 2, &[Keyword::Deathtouch]),
                ],
                sp("Violation Fine", BossSpellType::DmgPlayer, 3),
            )
        },
        FoeDef {
            on_summon_kw: Some(Keyword::FirstStrike),
            ..base_elite(
                "cardinal_calzone",
                "cardinal_calzone",
                "Cardinal Calzone",
                "⛪",
                36,
                "New Challenger",
                "His minions gain First Strike",
                &[
                    m("Ricotta Guard", "medic", "🛡️", 3, 4, &[Keyword::Defender]),
                    m("Sauce Zealot", "whelp", "🔥", 4, 2, &[Keyword::Haste]),
                ],
                sp("Holy Marinara", BossSpellType::DrainPlayer, 3),
            )
        },
    ],
    // Tier 3 (Act 4)
    &[
        FoeDef {
            turn_start: &["cinder_aoe"],
            ..base_elite(
                "wyrm",
                "wyrm",
                "Ashmaw the Burnt",
                "🐉",
                48,
                "Pizza Castle",
                "Burns all your cats for 1 each turn",
                &[
                    m("Ash Whelp", "whelp", "🐉", 4, 3, &[Keyword::Flying]),
                    m(
                        "Charred Drake",
                        "scoville",
                        "🔥",
                        5,
                        3,
                        &[Keyword::Flying, Keyword::Haste],
                    ),
                ],
                sp("Dragon Breath", BossSpellType::DmgPlayer, 4),
            )
        },
        FoeDef {
            turn_start: &["freeze_ally"],
            ..base_elite(
                "freezerburn",
                "frost",
                "Freezerburn",
                "❄️",
                48,
                "Pizza Castle",
                "Freezes a random cat every turn",
                &[
                    m("Ice Wing", "frost", "❄️", 4, 4, &[Keyword::Flying]),
                    m("Glacier Crust", "deepdish", "🧊", 2, 6, &[Keyword::Defender]),
                ],
                sp("Deep Freeze", BossSpellType::AoeAlly2, 2),
            )
        },
        FoeDef {
            armor: 1,
            ..base_elite(
                "deepdish",
                "deepdish",
                "Deep Dish Dreadnought",
                "🛡️",
                52,
                "Pizza Castle",
                "Heavy Iron Pan: Armor 1",
                &[
                    m("Iron Bastion", "deepdish", "🍳", 2, 7, &[Keyword::Defender]),
                    m("Pan Rammer", "wheel", "🦏", 5, 4, &[Keyword::Trample]),
                ],
                sp("Cast Iron Slam", BossSpellType::DmgStrongestAlly, 5),
            )
        },
        FoeDef {
            start_minions: &[
                m("Ink Tentacle", "kraken", "🐙", 2, 3, &[Keyword::Reach]),
                m("Ink Tentacle", "kraken", "🐙", 2, 3, &[Keyword::Reach]),
            ],
            ..base_elite(
                "kraken",
                "kraken",
                "Calamari Kraken",
                "🐙",
                48,
                "Pizza Castle",
                "Starts with two 2/3 Reach Tentacles",
                &[
                    m("Kraken Arm", "kraken", "🐙", 4, 4, &[Keyword::Deathtouch]),
                    m("Squid Ring", "mothzarella", "🦑", 3, 3, &[Keyword::Haste]),
                ],
                sp("Ink Cloud", BossSpellType::AoeAlly2, 2),
            )
        },
        FoeDef {
            turn_start: &["roar_late"],
            ..base_elite(
                "gorgonzilla",
                "gorgonzilla",
                "Gorgonzilla",
                "🦖",
                54,
                "Pizza Castle",
                "Stomps for 2 Chef dmg from Turn 3+",
                &[
                    m("Kaiju Wedge", "gorgonzilla", "🧀", 6, 5, &[Keyword::Trample]),
                    m("Blue Titan", "tricera", "🦕", 4, 6, &[Keyword::Defender]),
                ],
                sp("Cheese Quake", BossSpellType::AoeAlly2, 2),
            )
        },
    ],
    // Tier 4 (Act 5)
    &[
        FoeDef {
            armor: 1,
            start_minions: &[m(
                "Stone Buttress",
                "towerofpizza",
                "🏛️",
                3,
                7,
                &[Keyword::Defender],
            )],
            ..base_elite(
                "towerofpizza",
                "towerofpizza",
                "Leaning Tower of Pizza",
                "🗼",
                66,
                "Titan",
                "Armor 1 + 3/7 Stone Buttress",
                &[
                    m("Marble Golem", "wheel", "🗿", 5, 5, &[Keyword::Trample]),
                    m(
                        "Bell Gargoyle",
                        "phantom",
                        "🦅",
                        4,
                        4,
                        &[Keyword::Flying, Keyword::FirstStrike],
                    ),
                ],
                sp("Falling Masonry", BossSpellType::DmgStrongestAlly, 6),
            )
        },
        FoeDef {
            turn_start: &["vesuvioli_erupt"],
            ..base_elite(
                "vesuvioli",
                "vesuvioli",
                "Mount Vesuvioli",
                "🌋",
                64,
                "Titan",
                "Erupts: +2 HP & 1 dmg to your board",
                &[
                    m("Lava Ravioli", "tomato", "🌋", 5, 4, &[Keyword::Haste]),
                    m("Magma Crust", "vesuvioli", "🔥", 4, 6, &[Keyword::Defender]),
                ],
                sp("Pyroclastic Sauce", BossSpellType::DmgPlayer, 5),
            )
        },
        FoeDef {
            turn_start: &["inspector_cite"],
            start_minions: &[
                m("Sauce Drone", "mothership", "🛸", 3, 2, &[Keyword::Flying]),
                m("Sauce Drone", "mothership", "🛸", 3, 2, &[Keyword::Flying]),
            ],
            ..base_elite(
                "mothership",
                "mothership",
                "Mothership Margherita",
                "🛸",
                62,
                "Titan",
                "2 Flying Drones + Tractor Freeze",
                &[
                    m(
                        "Star Cruiser",
                        "mothership",
                        "🛸",
                        5,
                        4,
                        &[Keyword::Flying, Keyword::FirstStrike],
                    ),
                    m("Basil Alien", "phantom", "👽", 4, 5, &[Keyword::Lifelink]),
                ],
                sp("Orbital Oven Beam", BossSpellType::AoeAlly2, 2),
            )
        },
        FoeDef {
            turn_start: &["ganondough_aura"],
            start_minions: &[m(
                "Shadow Yeast",
                "phantom",
                "🌑",
                3,
                4,
                &[Keyword::Deathtouch],
            )],
            ..base_elite(
                "ganondough_avatar",
                "ganondough_avatar",
                "Avatar of Ganondough",
                "👹",
                65,
                "Dark Lord",
                "Buffs minions +1/+1 & drains 2 HP",
                &[
                    m("Dread Calzone", "wyrm", "👹", 5, 5, &[Keyword::Trample]),
                    m(
                        "Cinder Wraith",
                        "phantom",
                        "👻",
                        4,
                        3,
                        &[Keyword::Flying, Keyword::Lifelink],
                    ),
                ],
                sp("Cataclysmic Bake", BossSpellType::DrainPlayer, 4),
            )
        },
    ],
];

// --- 5 Acts (20 foes + 5 rival bosses with phase2 + grit scaling) ------------

pub const ACTS: &[ActDef] = &[
    // Act 1: The Back Alley
    ActDef {
        id: "alley",
        name: "The Back Alley",
        blurb: "Rats, possums and the smell of old fryer oil.",
        grit: GritDef {
            hp: 1.5,
            elite: 1.3,
            boss: 1.55,
            atk: 1,
            health: 0,
            spell: 0,
            waiting: 1,
        },
        dark_ids: &["rat_king", "grease_ghost"],
        foes: &[
            base_foe(
                "alley_rats",
                "rat",
                "Rat Pack",
                "🐀",
                10,
                &[
                    m("Cheese Rat", "rat", "🐭", 2, 1, &[Keyword::Haste]),
                    m("Cart Guard", "rat", "🐀", 1, 3, &[Keyword::Defender]),
                ],
                sp("Gnaw", BossSpellType::DmgPlayer, 1),
            ),
            base_foe(
                "possum_prowl",
                "possum",
                "Possum Prowlers",
                "🐁",
                12,
                &[
                    m("Sewer Thief", "possum", "🐁", 2, 2, &[]),
                    m("Playing Dead", "possum", "💤", 1, 3, &[]),
                ],
                sp("Trash Toss", BossSpellType::DmgPlayer, 2),
            ),
            base_foe(
                "roof_pigeons",
                "pigeon",
                "Rooftop Pigeons",
                "🐦",
                9,
                &[
                    m("Dive Pigeon", "pigeon", "🐦", 1, 1, &[Keyword::Flying]),
                    m("Crumb Hawk", "magpie", "🐦", 2, 1, &[Keyword::Flying]),
                ],
                sp("Splat", BossSpellType::DmgPlayer, 1),
            ),
            FoeDef {
                passive: "Stinks: 1 damage to a cat on odd turns",
                turn_start: &["stink_odd"],
                ..base_foe(
                    "skunk_cart",
                    "skunk",
                    "Stinky Skunk Cart",
                    "🦨",
                    11,
                    &[
                        m("Cart Rat", "rat", "🐀", 2, 2, &[]),
                        m("Odor Cloud", "skunk", "💨", 1, 2, &[]),
                    ],
                    sp("Spray", BossSpellType::AoeAlly1, 1),
                )
            },
        ],
        boss: FoeDef {
            id: "greasy_gus",
            sprite: "greasy_gus",
            name: "Greasy Gus",
            shop: Some("Gus's Grease Pit"),
            icon: "🍟",
            hp: 32,
            tag: "Rival Pizzeria",
            passive: "Grease slick: freezes your strongest cat on even turns",
            turn_start: &["grease_slick"],
            on_damaged: None,
            armor: 0,
            on_summon_buff: None,
            on_summon_kw: None,
            summon_every: Some(1),
            spell_every: Some(3),
            start_minions: &[],
            minions: &[
                m("Fryer Rat", "rat", "🐀", 2, 1, &[Keyword::Haste]),
                m("Grease Blob", "yeastbeast", "🫧", 1, 4, &[Keyword::Defender]),
                m("Dumpster Possum", "possum", "🐁", 2, 2, &[]),
            ],
            spell: Some(sp("Hot Oil Splash", BossSpellType::DmgPlayer, 2)),
            phase2: Some(Phase2Def {
                title: "Deep Fry!",
                line: "Gus dunks himself in batter",
                heal: 0,
                arrivals: &[m("Delivery Scooter", "wheel", "🛵", 2, 2, &[Keyword::Haste])],
                changes: Phase2Changes {
                    passive: "Battered: Armor 1 against attacks of 3+",
                    turn_start: Some(&[]),
                    armor: Some(1),
                    spell: Some(sp("Fryer Flare", BossSpellType::AoeAlly1, 1)),
                },
            }),
        },
    },
    // Act 2: Harbor Market
    ActDef {
        id: "harbor",
        name: "Harbor Market",
        blurb: "Salt air, slippery docks and a very cold aisle.",
        grit: GritDef {
            hp: 1.7,
            elite: 1.4,
            boss: 1.7,
            atk: 2,
            health: 1,
            spell: 1,
            waiting: 1,
        },
        dark_ids: &["tide_hag", "salt_siren"],
        foes: &[
            base_foe(
                "snail_trail",
                "snail",
                "Slime Trail Snails",
                "🐌",
                16,
                &[
                    m("Shell Snail", "snail", "🐌", 1, 5, &[Keyword::Defender]),
                    m("Escargot Rush", "snail", "🐌", 3, 2, &[]),
                ],
                sp("Slime", BossSpellType::DmgStrongestAlly, 2),
            ),
            base_foe(
                "turtle_crew",
                "turtle",
                "Wharf Turtle Crew",
                "🐢",
                18,
                &[
                    m("Turtle Guard", "turtle", "🐢", 2, 4, &[Keyword::Defender]),
                    m("Shell Slinger", "turtle", "🐢", 3, 2, &[]),
                ],
                sp("Tide Slap", BossSpellType::DmgPlayer, 2),
            ),
            FoeDef {
                summon_every: Some(1),
                passive: "The nest never stops buzzing",
                ..base_foe(
                    "wasp_nest",
                    "wasp",
                    "Basil Wasp Nest",
                    "🐝",
                    14,
                    &[
                        m("Stinger", "wasp", "🐝", 2, 1, &[Keyword::Flying]),
                        m(
                            "Venom Drone",
                            "wasp",
                            "🐝",
                            1,
                            1,
                            &[Keyword::Flying, Keyword::Deathtouch],
                        ),
                    ],
                    sp("Swarm", BossSpellType::AoeAlly1, 1),
                )
            },
            base_foe(
                "tomato_patch",
                "tomato",
                "Angry Tomato Patch",
                "🍅",
                17,
                &[
                    m("Roma Brawler", "tomato", "🍅", 3, 2, &[]),
                    m("Beefsteak", "tomato", "🍅", 2, 5, &[]),
                ],
                sp("Sauce Burst", BossSpellType::DmgPlayer, 2),
            ),
        ],
        boss: FoeDef {
            id: "frostbite_franny",
            sprite: "frostbite_franny",
            name: "Frostbite Franny",
            shop: Some("Franny's Freezer Aisle"),
            icon: "🧊",
            hp: 48,
            tag: "Rival Pizzeria",
            passive: "Cold snap: freezes a random cat on odd turns",
            turn_start: &["freeze_odd"],
            on_damaged: None,
            armor: 0,
            on_summon_buff: None,
            on_summon_kw: None,
            summon_every: Some(1),
            spell_every: Some(3),
            start_minions: &[],
            minions: &[
                m("Frozen Slice", "deepdish", "🧊", 2, 5, &[Keyword::Defender]),
                m("Icicle Bat", "bat", "🦇", 3, 2, &[Keyword::Flying]),
                m("Microwave Meal", "frost", "📦", 3, 3, &[]),
            ],
            spell: Some(sp("Brain Freeze", BossSpellType::AoeAlly1, 1)),
            phase2: Some(Phase2Def {
                title: "Freezer Burn!",
                line: "Franny refreezes herself solid",
                heal: 0,
                arrivals: &[m("Ice Sculpture", "frost", "🗿", 1, 6, &[Keyword::Defender])],
                changes: Phase2Changes {
                    passive: "Refreezes: heals 2 every turn",
                    turn_start: Some(&["heal_2"]),
                    armor: None,
                    spell: Some(sp("Blizzard", BossSpellType::AoeAlly2, 2)),
                },
            }),
        },
    },
    // Act 3: Arcade Row
    ActDef {
        id: "arcade",
        name: "Arcade Row",
        blurb: "Blinking lights, sticky tokens and singing mascots.",
        grit: GritDef {
            hp: 1.75,
            elite: 1.45,
            boss: 1.7,
            atk: 2,
            health: 2,
            spell: 1,
            waiting: 2,
        },
        dark_ids: &["mascot_mimic", "cabinet_ghost"],
        foes: &[
            FoeDef {
                passive: "Pickpockets 1 coin every turn",
                turn_start: &["pickpocket"],
                ..base_foe(
                    "magpie_mob",
                    "magpie",
                    "Magpie Mob",
                    "🐦",
                    23,
                    &[
                        m("Coin Magpie", "magpie", "🐦", 3, 2, &[Keyword::Flying]),
                        m("Hoarder", "magpie", "💰", 2, 5, &[Keyword::Reach]),
                    ],
                    sp("Shiny Grab", BossSpellType::DmgPlayer, 3),
                )
            },
            base_foe(
                "dog_pound",
                "dog",
                "Delivery Dog Pound",
                "🐶",
                27,
                &[
                    m("Good Boy", "dog", "🐶", 3, 4, &[]),
                    m("Zoomies", "dog", "💨", 4, 2, &[Keyword::Haste]),
                ],
                sp("Bark", BossSpellType::DmgStrongestAlly, 3),
            ),
            FoeDef {
                passive: "Patches up 2 health every turn",
                turn_start: &["heal_2"],
                ..base_foe(
                    "medic_squad",
                    "medic",
                    "Rat Medic Squad",
                    "🩹",
                    22,
                    &[
                        m("Nurse Rat", "medic", "🩹", 2, 4, &[Keyword::Lifelink]),
                        m("Orderly", "medic", "🛏️", 4, 3, &[]),
                    ],
                    sp("Big Needle", BossSpellType::DmgStrongestAlly, 3),
                )
            },
            base_foe(
                "wheel_gang",
                "wheel",
                "Rolling Wheel Gang",
                "🛞",
                24,
                &[
                    m("Pizza Wheel", "wheel", "🍕", 4, 2, &[Keyword::Haste]),
                    m("Hubcap", "wheel", "🛡️", 2, 6, &[Keyword::Defender]),
                ],
                sp("Pile-Up", BossSpellType::AoeAlly1, 1),
            ),
        ],
        boss: FoeDef {
            id: "wacky_wendell",
            sprite: "wacky_wendell",
            name: "Wacky Wendell",
            shop: Some("Wendell's Pizza Arcade"),
            icon: "🎪",
            hp: 62,
            tag: "Rival Pizzeria",
            passive: "Token tax: takes 2 coins and zaps you for 1 each turn",
            turn_start: &["token_tax"],
            on_damaged: None,
            armor: 0,
            on_summon_buff: None,
            on_summon_kw: None,
            summon_every: Some(1),
            spell_every: Some(3),
            start_minions: &[],
            minions: &[
                m("Animatronic Pup", "dog", "🤖", 3, 4, &[]),
                m("Skee-Ball Bandit", "possum", "🎳", 4, 2, &[Keyword::Haste]),
                m(
                    "Claw Machine",
                    "shellosaur",
                    "🕹️",
                    2,
                    6,
                    &[Keyword::Defender, Keyword::Reach],
                ),
            ],
            spell: Some(sp("Jackpot Jolt", BossSpellType::DmgPlayer, 3)),
            phase2: Some(Phase2Def {
                title: "Haywire!",
                line: "The animatronics are malfunctioning",
                heal: 0,
                arrivals: &[m("Haywire Hopper", "whelp", "⚡", 4, 3, &[Keyword::Haste])],
                changes: Phase2Changes {
                    passive: "Haywire: his mascots gain +1 attack every turn",
                    turn_start: Some(&["buff_minions_atk"]),
                    armor: None,
                    spell: Some(sp("Short Circuit", BossSpellType::DmgStrongestAlly, 5)),
                },
            }),
        },
    },
    // Act 4: Uptown Kitchens
    ActDef {
        id: "uptown",
        name: "Uptown Kitchens",
        blurb: "Glass towers, franchise fees and prehistoric security.",
        grit: GritDef {
            hp: 1.55,
            elite: 1.25,
            boss: 1.65,
            atk: 1,
            health: 3,
            spell: 1,
            waiting: 2,
        },
        dark_ids: &["franchise_fiend", "tar_spirit"],
        foes: &[
            base_foe(
                "raptor_pen",
                "trex",
                "Crust Raptor Pen",
                "🦖",
                33,
                &[
                    m("Crust Raptor", "trex", "🦖", 5, 3, &[Keyword::FirstStrike]),
                    m("Tricera Guard", "tricera", "🦕", 3, 7, &[Keyword::Defender]),
                ],
                sp("Chomp", BossSpellType::DmgStrongestAlly, 4),
            ),
            base_foe(
                "phantom_choir",
                "phantom",
                "Phantom Pie Choir",
                "👻",
                29,
                &[
                    m("Wailing Slice", "phantom", "👻", 4, 3, &[Keyword::Flying]),
                    m(
                        "Echo",
                        "phantom",
                        "🎵",
                        3,
                        3,
                        &[Keyword::Flying, Keyword::Lifelink],
                    ),
                ],
                sp("High Note", BossSpellType::AoeAlly1, 1),
            ),
            base_foe(
                "moth_swarm",
                "mothzarella",
                "Mozzamoth Swarm",
                "🦋",
                31,
                &[
                    m("Mozzamoth", "mothzarella", "🦋", 4, 3, &[Keyword::Flying]),
                    m("Cheese Larva", "mothzarella", "🐛", 2, 6, &[]),
                ],
                sp("Dust Cloud", BossSpellType::AoeAlly2, 2),
            ),
            FoeDef {
                passive: "Cinders: 1 damage to all cats on odd turns",
                turn_start: &["cinder_odd"],
                ..base_foe(
                    "whelp_roost",
                    "whelp",
                    "Ember Whelp Roost",
                    "🐉",
                    30,
                    &[
                        m("Ember Whelp", "whelp", "🐉", 4, 3, &[Keyword::Flying]),
                        m("Nest Guard", "whelp", "🥚", 3, 6, &[Keyword::Defender]),
                    ],
                    sp("Flare", BossSpellType::DmgPlayer, 3),
                )
            },
        ],
        boss: FoeDef {
            id: "mr_margin",
            sprite: "mr_margin",
            name: "Mr. Margin",
            shop: Some("MegaSlice Incorporated"),
            icon: "💼",
            hp: 80,
            tag: "Rival Pizzeria",
            passive: "Armor 1. Franchising: new hires arrive with +1/+1",
            turn_start: &[],
            on_damaged: None,
            armor: 1,
            on_summon_buff: Some((1, 1)),
            on_summon_kw: None,
            summon_every: Some(1),
            spell_every: Some(3),
            start_minions: &[],
            minions: &[
                m("Intern Drone", "mothership", "🛸", 3, 2, &[Keyword::Flying]),
                m("Middle Manager", "inspector", "📋", 2, 6, &[Keyword::Defender]),
                m("Delivery Fleet", "wheel", "🚚", 4, 3, &[]),
            ],
            spell: Some(sp("Layoffs", BossSpellType::DmgStrongestAlly, 6)),
            phase2: Some(Phase2Def {
                title: "Hostile Takeover!",
                line: "Your recipes are company property now",
                heal: 0,
                arrivals: &[m(
                    "Company Lawyer",
                    "ratula",
                    "⚖️",
                    3,
                    5,
                    &[Keyword::Deathtouch],
                )],
                changes: Phase2Changes {
                    passive: "Armor 1. Franchises a copy of your strongest cat on even turns",
                    turn_start: Some(&["takeover"]),
                    armor: None,
                    spell: Some(sp("Audit", BossSpellType::DrainPlayer, 4)),
                },
            }),
        },
    },
    // Act 5: The Shadow District
    ActDef {
        id: "shadow",
        name: "The Shadow District",
        blurb: "Where the ovens burn black and Ganondough is listening.",
        grit: GritDef {
            hp: 2.0,
            elite: 1.45,
            boss: 2.4,
            atk: 3,
            health: 3,
            spell: 2,
            waiting: 3,
        },
        dark_ids: &["dough_shade", "shadow_nonna"],
        foes: &[
            FoeDef {
                summon_every: Some(1),
                passive: "The faithful keep coming and wear your Walkers down: -1 Loyalty every other turn",
                turn_start: &["erode_loyalty", "enrage"],
                ..base_foe(
                    "scoville_cult",
                    "scoville",
                    "Scoville Cult",
                    "🌶️",
                    42,
                    &[
                        m("Pepper Zealot", "scoville", "🌶️", 4, 3, &[Keyword::Haste]),
                        m("Ghost Pepper", "phantom", "👻", 3, 3, &[Keyword::Deathtouch]),
                    ],
                    sp("Capsaicin", BossSpellType::DmgPlayer, 3),
                )
            },
            FoeDef {
                passive: "Regrows 3 health every turn. Enrages from turn 6",
                turn_start: &["heal_3", "enrage"],
                ..base_foe(
                    "rancid_horde",
                    "yeastbeast",
                    "Rancid Yeast Horde",
                    "🫧",
                    44,
                    &[
                        m("Rancid Blob", "yeastbeast", "🫧", 4, 6, &[]),
                        m("Spore Brute", "tomato", "🍄", 5, 4, &[Keyword::Trample]),
                    ],
                    sp("Spore Burst", BossSpellType::AoeAlly2, 2),
                )
            },
            FoeDef {
                passive: "Ash burns away one of your Enchantments every third turn. Enrages from turn 6",
                turn_start: &["purge_enchant", "enrage"],
                ..base_foe(
                    "wyrm_brood",
                    "wyrm",
                    "Ash Wyrm Brood",
                    "🐉",
                    46,
                    &[
                        m("Wyrmling", "wyrm", "🐉", 5, 4, &[Keyword::Flying]),
                        m("Cinder Guard", "deepdish", "🛡️", 4, 7, &[Keyword::Defender]),
                    ],
                    sp("Ashfall", BossSpellType::AoeAlly2, 2),
                )
            },
            FoeDef {
                passive: "Chills a random cat on odd turns. Enrages from turn 6",
                turn_start: &["freeze_odd", "enrage"],
                ..base_foe(
                    "frost_wraiths",
                    "frost",
                    "Frostbound Wraiths",
                    "❄️",
                    42,
                    &[
                        m("Wraith", "frost", "👻", 5, 4, &[Keyword::Flying]),
                        m("Iceberg", "turtle", "🧊", 3, 8, &[Keyword::Defender]),
                    ],
                    sp("Hailstones", BossSpellType::DmgPlayer, 4),
                )
            },
        ],
        boss: FoeDef {
            id: "nonna_nera",
            sprite: "nonna_nera",
            name: "Nonna Nera",
            shop: Some("La Forno Nero"),
            icon: "🔮",
            hp: 100,
            tag: "Rival Pizzeria",
            passive: "Dark recipe: a Curse every third turn, and she burns an Enchantment too. Enrages from turn 6",
            turn_start: &["nonna_curse", "purge_enchant", "enrage"],
            on_damaged: None,
            armor: 0,
            on_summon_buff: None,
            on_summon_kw: None,
            summon_every: Some(1),
            spell_every: Some(3),
            start_minions: &[m("Shadow Meatball", "phantom", "🍝", 4, 5, &[])],
            minions: &[
                m("Shadow Meatball", "phantom", "🍝", 5, 5, &[Keyword::Trample]),
                m(
                    "Black Oven Imp",
                    "whelp",
                    "👿",
                    4,
                    3,
                    &[Keyword::Flying, Keyword::Lifelink],
                ),
                m(
                    "Cursed Cannoli",
                    "brioche",
                    "🥐",
                    3,
                    7,
                    &[Keyword::Defender],
                ),
            ],
            spell: Some(sp("Evil Eye", BossSpellType::DrainPlayer, 4)),
            phase2: Some(Phase2Def {
                title: "Ganondough's Blessing!",
                line: "The Dark Lord answers her prayer",
                heal: 18,
                arrivals: &[m("Dread Calzone", "wyrm", "👹", 5, 5, &[Keyword::Trample])],
                changes: Phase2Changes {
                    passive: "Blessed: her minions grow every turn and she drains you",
                    turn_start: Some(&["ganondough_aura", "purge_enchant"]),
                    armor: None,
                    spell: Some(sp("Cataclysm", BossSpellType::DmgPlayer, 4)),
                },
            }),
        },
    },
];

// --- 10 Dark Walkers (2 per Act) ---------------------------------------------

pub fn dark_walker_spec(id: &str) -> Option<DarkWalkerSpec> {
    let spec = match id {
        "rat_king" => DarkWalkerSpec {
            id: "rat_king".into(),
            name: "The Rat King".into(),
            icon: "👑".into(),
            loyalty: 4,
            plus: DarkAbilitySpec {
                name: "Scurry".into(),
                rule: "A 1/1 Cheese Rat joins the fight".into(),
                fx: vec![DarkFx::Summon {
                    count: 1,
                    name: "Cheese Rat".into(),
                    sprite: "rat".into(),
                    icon: "🐭".into(),
                    atk: 1,
                    hp: 1,
                    kw: vec![Keyword::Haste],
                }],
            },
            ult: DarkUltSpec {
                cost: 6,
                name: "Plague Swarm".into(),
                rule: "Three 2/1 Rats with Haste join".into(),
                fx: vec![DarkFx::Summon {
                    count: 3,
                    name: "Plague Rat".into(),
                    sprite: "rat".into(),
                    icon: "🐀".into(),
                    atk: 2,
                    hp: 1,
                    kw: vec![Keyword::Haste],
                }],
            },
        },
        "grease_ghost" => DarkWalkerSpec {
            id: "grease_ghost".into(),
            name: "Grease Ghost".into(),
            icon: "👻".into(),
            loyalty: 3,
            plus: DarkAbilitySpec {
                name: "Slick".into(),
                rule: "1 damage to each of your cats".into(),
                fx: vec![DarkFx::HitCats { n: 1 }],
            },
            ult: DarkUltSpec {
                cost: 5,
                name: "Grease Fire".into(),
                rule: "3 damage to each cat and to you".into(),
                fx: vec![DarkFx::HitCats { n: 3 }, DarkFx::HitPlayer { n: 3 }],
            },
        },
        "tide_hag" => DarkWalkerSpec {
            id: "tide_hag".into(),
            name: "The Tide Hag".into(),
            icon: "🧜".into(),
            loyalty: 4,
            plus: DarkAbilitySpec {
                name: "Undertow".into(),
                rule: "Your strongest cat is frozen for a turn".into(),
                fx: vec![DarkFx::FreezeCat { turns: 1 }],
            },
            ult: DarkUltSpec {
                cost: 6,
                name: "Flood".into(),
                rule: "Every cat of yours is frozen for 2 turns".into(),
                fx: vec![DarkFx::FreezeCats { turns: 2 }],
            },
        },
        "salt_siren" => DarkWalkerSpec {
            id: "salt_siren".into(),
            name: "Salt Siren".into(),
            icon: "🧿".into(),
            loyalty: 3,
            plus: DarkAbilitySpec {
                name: "Siren Song".into(),
                rule: "You will have 1 less Oven Heat next turn".into(),
                fx: vec![DarkFx::HeatTax { n: 1 }],
            },
            ult: DarkUltSpec {
                cost: 5,
                name: "Wail".into(),
                rule: "You discard 2 cards and take 3".into(),
                fx: vec![DarkFx::Discard { n: 2 }, DarkFx::HitPlayer { n: 3 }],
            },
        },
        "mascot_mimic" => DarkWalkerSpec {
            id: "mascot_mimic".into(),
            name: "Mascot Mimic".into(),
            icon: "🎭".into(),
            loyalty: 4,
            plus: DarkAbilitySpec {
                name: "Rigged Claw".into(),
                rule: "You lose 2 coins".into(),
                fx: vec![DarkFx::Coins { n: 2 }],
            },
            ult: DarkUltSpec {
                cost: 6,
                name: "Jackpot".into(),
                rule: "You discard 2 cards and take 4".into(),
                fx: vec![DarkFx::Discard { n: 2 }, DarkFx::HitPlayer { n: 4 }],
            },
        },
        "cabinet_ghost" => DarkWalkerSpec {
            id: "cabinet_ghost".into(),
            name: "Cabinet Ghost".into(),
            icon: "🕹️".into(),
            loyalty: 3,
            plus: DarkAbilitySpec {
                name: "Static".into(),
                rule: "2 damage to a random cat".into(),
                fx: vec![DarkFx::HitRandomCat { n: 2 }],
            },
            ult: DarkUltSpec {
                cost: 5,
                name: "Blue Screen".into(),
                rule: "Every cat is frozen for 2 turns; each Walker loses 2 Loyalty".into(),
                fx: vec![
                    DarkFx::FreezeCats { turns: 2 },
                    DarkFx::HitWalkers { n: 2 },
                ],
            },
        },
        "franchise_fiend" => DarkWalkerSpec {
            id: "franchise_fiend".into(),
            name: "Franchise Fiend".into(),
            icon: "💼".into(),
            loyalty: 4,
            plus: DarkAbilitySpec {
                name: "Royalties".into(),
                rule: "Every enemy minion gets +1 attack for good".into(),
                fx: vec![DarkFx::BuffFoes { n: 1 }],
            },
            ult: DarkUltSpec {
                cost: 6,
                name: "Hostile Takeover".into(),
                rule: "Two 4/4 Security Guards join".into(),
                fx: vec![DarkFx::Summon {
                    count: 2,
                    name: "Security Guard".into(),
                    sprite: "dino".into(),
                    icon: "🦖".into(),
                    atk: 4,
                    hp: 4,
                    kw: vec![],
                }],
            },
        },
        "tar_spirit" => DarkWalkerSpec {
            id: "tar_spirit".into(),
            name: "Tar Pit Spirit".into(),
            icon: "🫥".into(),
            loyalty: 3,
            plus: DarkAbilitySpec {
                name: "Sink".into(),
                rule: "The Boss heals 3".into(),
                fx: vec![DarkFx::HealBoss { n: 3 }],
            },
            ult: DarkUltSpec {
                cost: 5,
                name: "Drown".into(),
                rule: "4 damage to each of your cats".into(),
                fx: vec![DarkFx::HitCats { n: 4 }],
            },
        },
        "dough_shade" => DarkWalkerSpec {
            id: "dough_shade".into(),
            name: "Ganondough's Shade".into(),
            icon: "🌑".into(),
            loyalty: 5,
            plus: DarkAbilitySpec {
                name: "Dark Proof".into(),
                rule: "Each of your Walkers loses 1 Loyalty".into(),
                fx: vec![DarkFx::HitWalkers { n: 1 }],
            },
            ult: DarkUltSpec {
                cost: 7,
                name: "Black Oven".into(),
                rule: "5 damage to you and to every cat".into(),
                fx: vec![DarkFx::HitPlayer { n: 5 }, DarkFx::HitCats { n: 5 }],
            },
        },
        "shadow_nonna" => DarkWalkerSpec {
            id: "shadow_nonna".into(),
            name: "Shadow Nonna".into(),
            icon: "👵".into(),
            loyalty: 4,
            plus: DarkAbilitySpec {
                name: "Evil Eye".into(),
                rule: "You take 2 damage".into(),
                fx: vec![DarkFx::HitPlayer { n: 2 }],
            },
            ult: DarkUltSpec {
                cost: 6,
                name: "Family Curse".into(),
                rule: "Every enemy minion gets +2 attack for good; you discard 2".into(),
                fx: vec![DarkFx::BuffFoes { n: 2 }, DarkFx::Discard { n: 2 }],
            },
        },
        _ => return None,
    };
    Some(spec)
}

pub fn dark_walkers_for_act(act_index: usize) -> Vec<DarkWalkerSpec> {
    ACTS.get(act_index)
        .map(|a| {
            a.dark_ids
                .iter()
                .filter_map(|id| dark_walker_spec(id))
                .collect()
        })
        .unwrap_or_default()
}

// --- 13 Mystery Order Events -------------------------------------------------

pub const EVENTS: &[EventDef] = &[
    EventDef {
        id: "ticking_box",
        title: "A Suspicious Delivery",
        art: "pack:0",
        text: "An unmarked box sits on the back step. Something inside is ticking. Or sizzling.",
        choices: &[
            EventChoiceDef {
                id: "open",
                label: "Open it",
                detail: "60% a Chef Joker · 40% a Grease Fire",
                text: "",
                cost: 0,
                effects: &[],
                gamble: Some(GambleDef {
                    chance: 0.6,
                    win: GambleOutcomeDef {
                        text: "A gleaming Chef Joker, still warm!",
                        effects: &[EventEffectDef::Relic],
                    },
                    lose: GambleOutcomeDef {
                        text: "It bursts into flames.",
                        effects: &[EventEffectDef::Curse("grease_fire")],
                    },
                }),
            },
            EventChoiceDef {
                id: "sell",
                label: "Sell it unopened",
                detail: "+12 coins",
                text: "Somebody else’s problem now.",
                cost: 0,
                effects: &[EventEffectDef::Coins(12)],
                gamble: None,
            },
            EventChoiceDef {
                id: "leave",
                label: "Leave it",
                detail: "Nothing happens",
                text: "You step over it and get back to work.",
                cost: 0,
                effects: &[],
                gamble: None,
            },
        ],
    },
    EventDef {
        id: "inspection",
        title: "Surprise Inspection",
        art: "foe:inspector",
        text: "The Health Inspector taps a clipboard and stares very hard at your skillet.",
        choices: &[
            EventChoiceDef {
                id: "pay",
                label: "Pay the fine",
                detail: "-12 coins · +4 max HP",
                text: "A spotless record does wonders for morale.",
                cost: 12,
                effects: &[EventEffectDef::Coins(-12), EventEffectDef::MaxHp(4)],
                gamble: None,
            },
            EventChoiceDef {
                id: "argue",
                label: "Argue it out",
                detail: "50% +14 coins · 50% an Unpaid Invoice",
                text: "",
                cost: 0,
                effects: &[],
                gamble: Some(GambleDef {
                    chance: 0.5,
                    win: GambleOutcomeDef {
                        text: "You win the argument and a refund.",
                        effects: &[EventEffectDef::Coins(14)],
                    },
                    lose: GambleOutcomeDef {
                        text: "The inspector files the paperwork.",
                        effects: &[EventEffectDef::Curse("unpaid_invoice")],
                    },
                }),
            },
            EventChoiceDef {
                id: "scrub",
                label: "Deep clean everything",
                detail: "-5 HP · remove a card",
                text: "You scrub until your paws ache.",
                cost: 0,
                effects: &[
                    EventEffectDef::Hurt(5),
                    EventEffectDef::Pick {
                        action: DeckPickKind::Trim,
                        enhancement: None,
                    },
                ],
                gamble: None,
            },
        ],
    },
    EventDef {
        id: "starter_shrine",
        title: "The Sourdough Shrine",
        art: "card:herb_gardener",
        text: "A jar of ancient starter bubbles on a mossy pedestal. It seems hungry.",
        choices: &[
            EventChoiceDef {
                id: "feed",
                label: "Feed the starter",
                detail: "-6 HP · season a card with Extra Cheese",
                text: "It gurgles happily and gives something back.",
                cost: 0,
                effects: &[
                    EventEffectDef::Hurt(6),
                    EventEffectDef::Pick {
                        action: DeckPickKind::Enhance,
                        enhancement: Some(EnhancementId::ExtraCheese),
                    },
                ],
                gamble: None,
            },
            EventChoiceDef {
                id: "taste",
                label: "Take a spoonful",
                detail: "+6 max HP · gain Moldy Dough",
                text: "Bracing! Slightly fuzzy.",
                cost: 0,
                effects: &[
                    EventEffectDef::MaxHp(6),
                    EventEffectDef::Curse("moldy_dough"),
                ],
                gamble: None,
            },
            EventChoiceDef {
                id: "bow",
                label: "Bow politely",
                detail: "Heal 6",
                text: "The jar fogs warmly.",
                cost: 0,
                effects: &[EventEffectDef::Heal(6)],
                gamble: None,
            },
        ],
    },
    EventDef {
        id: "pie_toss",
        title: "The Pie Toss Wager",
        art: "card:dough_acrobat",
        text: "A regular bets you can’t spin a pie behind your back without dropping it.",
        choices: &[
            EventChoiceDef {
                id: "small",
                label: "Bet 10 coins",
                detail: "50% win 16 · 50% lose 10",
                text: "",
                cost: 10,
                effects: &[],
                gamble: Some(GambleDef {
                    chance: 0.5,
                    win: GambleOutcomeDef {
                        text: "Flawless spin. Pay up!",
                        effects: &[EventEffectDef::Coins(16)],
                    },
                    lose: GambleOutcomeDef {
                        text: "Cheese side down.",
                        effects: &[EventEffectDef::Coins(-10)],
                    },
                }),
            },
            EventChoiceDef {
                id: "big",
                label: "Bet 25 coins",
                detail: "45% a Chef Joker · 55% lose 25",
                text: "",
                cost: 25,
                effects: &[],
                gamble: Some(GambleDef {
                    chance: 0.45,
                    win: GambleOutcomeDef {
                        text: "The crowd goes wild. They hand over a Joker.",
                        effects: &[EventEffectDef::Relic],
                    },
                    lose: GambleOutcomeDef {
                        text: "It lands on the ceiling fan.",
                        effects: &[EventEffectDef::Coins(-25)],
                    },
                }),
            },
            EventChoiceDef {
                id: "pass",
                label: "Decline",
                detail: "Nothing happens",
                text: "Discretion is the better part of flour.",
                cost: 0,
                effects: &[],
                gamble: None,
            },
        ],
    },
    EventDef {
        id: "recipe_box",
        title: "Grandma’s Recipe Box",
        art: "card:recipe_scroll",
        text: "A tin of index cards in careful handwriting, smelling of oregano.",
        choices: &[
            EventChoiceDef {
                id: "learn",
                label: "Learn a secret recipe",
                detail: "Gain a seasoned rare card",
                text: "You commit it to memory.",
                cost: 0,
                effects: &[EventEffectDef::Card {
                    rarity: Some(Rarity::Rare),
                    kind: None,
                    enhanced: true,
                }],
                gamble: None,
            },
            EventChoiceDef {
                id: "trade",
                label: "Trade the tin",
                detail: "+18 coins",
                text: "A collector pays handsomely.",
                cost: 0,
                effects: &[EventEffectDef::Coins(18)],
                gamble: None,
            },
            EventChoiceDef {
                id: "copy",
                label: "Copy out a favourite",
                detail: "Clone a card in your deck",
                text: "Practice makes two.",
                cost: 0,
                effects: &[EventEffectDef::Pick {
                    action: DeckPickKind::Clone,
                    enhancement: None,
                }],
                gamble: None,
            },
        ],
    },
    EventDef {
        id: "runaway_dough",
        title: "Runaway Dough",
        art: "foe:yeastbeast",
        text: "Last night’s batch has grown legs and is heading for the door.",
        choices: &[
            EventChoiceDef {
                id: "punch",
                label: "Punch it down",
                detail: "-7 HP · +22 coins",
                text: "A long fight, but it makes excellent bread.",
                cost: 0,
                effects: &[EventEffectDef::Hurt(7), EventEffectDef::Coins(22)],
                gamble: None,
            },
            EventChoiceDef {
                id: "rise",
                label: "Let it rise",
                detail: "Fight it for a richer reward",
                text: "It rises. Oh dear.",
                cost: 0,
                effects: &[EventEffectDef::Fight {
                    kind: CombatKind::Ambush,
                }],
                gamble: None,
            },
            EventChoiceDef {
                id: "shoo",
                label: "Hold the door for it",
                detail: "Heal 3",
                text: "Free dough, free to go.",
                cost: 0,
                effects: &[EventEffectDef::Heal(3)],
                gamble: None,
            },
        ],
    },
    EventDef {
        id: "catnip",
        title: "The Catnip Stash",
        art: "card:pesto_panther",
        text: "Behind the flour bins: one enormous sack of premium catnip.",
        choices: &[
            EventChoiceDef {
                id: "share",
                label: "Share it with the crew",
                detail: "Season 2 random cards · -4 HP",
                text: "Things get rowdy. Productive, but rowdy.",
                cost: 0,
                effects: &[EventEffectDef::Season { count: 2 }, EventEffectDef::Hurt(4)],
                gamble: None,
            },
            EventChoiceDef {
                id: "sell",
                label: "Sell it",
                detail: "+26 coins · gain an Unpaid Invoice",
                text: "The buyer says the cheque is in the mail.",
                cost: 0,
                effects: &[
                    EventEffectDef::Coins(26),
                    EventEffectDef::Curse("unpaid_invoice"),
                ],
                gamble: None,
            },
            EventChoiceDef {
                id: "roll",
                label: "Roll in it",
                detail: "Heal 12",
                text: "No regrets.",
                cost: 0,
                effects: &[EventEffectDef::Heal(12)],
                gamble: None,
            },
        ],
    },
    EventDef {
        id: "rival_flyer",
        title: "A Rude Flyer",
        art: "foe:dog",
        text: "A flyer for a rival pizzeria is taped over your sign. It calls your crust “fine”.",
        choices: &[
            EventChoiceDef {
                id: "crash",
                label: "Crash their stall",
                detail: "Fight an Elite",
                text: "Their champion steps out.",
                cost: 0,
                effects: &[EventEffectDef::Fight {
                    kind: CombatKind::Elite,
                }],
                gamble: None,
            },
            EventChoiceDef {
                id: "study",
                label: "Study their menu",
                detail: "Gain a random card",
                text: "Not bad. You are stealing that.",
                cost: 0,
                effects: &[EventEffectDef::Card {
                    rarity: None,
                    kind: None,
                    enhanced: false,
                }],
                gamble: None,
            },
            EventChoiceDef {
                id: "tear",
                label: "Tear it down",
                detail: "+3 max HP",
                text: "That felt very good.",
                cost: 0,
                effects: &[EventEffectDef::MaxHp(3)],
                gamble: None,
            },
        ],
    },
    EventDef {
        id: "broken_oven",
        title: "The Coughing Oven",
        art: "card:flash_bake",
        text: "An abandoned brick oven spits sparks every time you walk past.",
        choices: &[
            EventChoiceDef {
                id: "fix",
                label: "Fix it yourself",
                detail: "-4 HP · season a card with Charred Foil",
                text: "Singed whiskers, glorious sear.",
                cost: 0,
                effects: &[
                    EventEffectDef::Hurt(4),
                    EventEffectDef::Pick {
                        action: DeckPickKind::Enhance,
                        enhancement: Some(EnhancementId::Charred),
                    },
                ],
                gamble: None,
            },
            EventChoiceDef {
                id: "repair",
                label: "Call a repair cat",
                detail: "-12 coins · remove a card",
                text: "The repair cat hauls off some junk.",
                cost: 12,
                effects: &[
                    EventEffectDef::Coins(-12),
                    EventEffectDef::Pick {
                        action: DeckPickKind::Trim,
                        enhancement: None,
                    },
                ],
                gamble: None,
            },
            EventChoiceDef {
                id: "kick",
                label: "Kick it",
                detail: "50% +18 coins · 50% a Grease Fire",
                text: "",
                cost: 0,
                effects: &[],
                gamble: Some(GambleDef {
                    chance: 0.5,
                    win: GambleOutcomeDef {
                        text: "A hidden coin drawer pops open.",
                        effects: &[EventEffectDef::Coins(18)],
                    },
                    lose: GambleOutcomeDef {
                        text: "You started a Grease Fire.",
                        effects: &[EventEffectDef::Curse("grease_fire")],
                    },
                }),
            },
        ],
    },
    EventDef {
        id: "stray",
        title: "The Stray at the Back Door",
        art: "card:delivery_kitten",
        text: "A scruffy cat paws at the screen and gives you the look.",
        choices: &[
            EventChoiceDef {
                id: "adopt",
                label: "Adopt the stray",
                detail: "Gain a seasoned cat",
                text: "Welcome to the crew.",
                cost: 0,
                effects: &[EventEffectDef::Card {
                    rarity: None,
                    kind: Some(CardKind::Creature),
                    enhanced: true,
                }],
                gamble: None,
            },
            EventChoiceDef {
                id: "lunch",
                label: "Share your lunch",
                detail: "-5 HP · +5 max HP",
                text: "Hungry now, but strangely stronger.",
                cost: 0,
                effects: &[EventEffectDef::Hurt(5), EventEffectDef::MaxHp(5)],
                gamble: None,
            },
            EventChoiceDef {
                id: "wave",
                label: "Wish it luck",
                detail: "Nothing happens",
                text: "It judges you and leaves.",
                cost: 0,
                effects: &[],
                gamble: None,
            },
        ],
    },
    EventDef {
        id: "critic",
        title: "The Food Critic",
        art: "card:sphinx_chef",
        text: "A famous critic sits down, folds a napkin and says, “Impress me.”",
        choices: &[
            EventChoiceDef {
                id: "best",
                label: "Serve your boldest pie",
                detail: "65% +26 coins and +2 max HP · 35% an Unpaid Invoice",
                text: "",
                cost: 0,
                effects: &[],
                gamble: Some(GambleDef {
                    chance: 0.65,
                    win: GambleOutcomeDef {
                        text: "“Transcendent.” The tips pour in.",
                        effects: &[EventEffectDef::Coins(26), EventEffectDef::MaxHp(2)],
                    },
                    lose: GambleOutcomeDef {
                        text: "“I won’t be paying for that.”",
                        effects: &[EventEffectDef::Curse("unpaid_invoice")],
                    },
                }),
            },
            EventChoiceDef {
                id: "usual",
                label: "Serve the usual",
                detail: "+10 coins",
                text: "“Perfectly adequate.”",
                cost: 0,
                effects: &[EventEffectDef::Coins(10)],
                gamble: None,
            },
            EventChoiceDef {
                id: "hide",
                label: "Hide in the pantry",
                detail: "Heal 5",
                text: "You enjoy a quiet snack.",
                cost: 0,
                effects: &[EventEffectDef::Heal(5)],
                gamble: None,
            },
        ],
    },
    EventDef {
        id: "dumpster",
        title: "Something Shiny",
        art: "foe:possum",
        text: "Something glints at the very bottom of a dumpster.",
        choices: &[
            EventChoiceDef {
                id: "dive",
                label: "Dive in",
                detail: "55% a Chef Joker · 45% -8 HP",
                text: "",
                cost: 0,
                effects: &[],
                gamble: Some(GambleDef {
                    chance: 0.55,
                    win: GambleOutcomeDef {
                        text: "A Chef Joker, barely used!",
                        effects: &[EventEffectDef::Relic],
                    },
                    lose: GambleOutcomeDef {
                        text: "A possum was using it. It objects.",
                        effects: &[EventEffectDef::Hurt(8)],
                    },
                }),
            },
            EventChoiceDef {
                id: "rummage",
                label: "Rummage carefully",
                detail: "+8 coins",
                text: "Loose change adds up.",
                cost: 0,
                effects: &[EventEffectDef::Coins(8)],
                gamble: None,
            },
            EventChoiceDef {
                id: "walk",
                label: "Walk past",
                detail: "Nothing happens",
                text: "Some mysteries can stay mysteries.",
                cost: 0,
                effects: &[],
                gamble: None,
            },
        ],
    },
    EventDef {
        id: "confessional",
        title: "The Dough Confessional",
        art: "card:mozz_cleric",
        text: "A quiet booth behind a curtain of cheese. A soft voice offers absolution.",
        choices: &[
            EventChoiceDef {
                id: "confess",
                label: "Confess your kitchen sins",
                detail: "-8 coins · remove every Curse",
                text: "You feel light as meringue.",
                cost: 8,
                effects: &[EventEffectDef::Coins(-8), EventEffectDef::Cleanse],
                gamble: None,
            },
            EventChoiceDef {
                id: "donate",
                label: "Leave an offering",
                detail: "-15 coins · +6 max HP",
                text: "Blessed be the crust.",
                cost: 15,
                effects: &[EventEffectDef::Coins(-15), EventEffectDef::MaxHp(6)],
                gamble: None,
            },
            EventChoiceDef {
                id: "sit",
                label: "Sit quietly",
                detail: "Heal 7",
                text: "A much needed moment.",
                cost: 0,
                effects: &[EventEffectDef::Heal(7)],
                gamble: None,
            },
        ],
    },
];

// --- Lookup Helpers ----------------------------------------------------------

pub fn find_foe_def(id: &str) -> FoeDef {
    for tier in BOSS_TIERS {
        for foe in *tier {
            if foe.id == id {
                return *foe;
            }
        }
    }
    for act in ACTS {
        for foe in act.foes {
            if foe.id == id {
                return *foe;
            }
        }
        if act.boss.id == id {
            return act.boss;
        }
    }
    BOSS_TIERS[0][0]
}

pub fn current_foe_def(boss_id: &str, kind: CombatKind, phase2: bool) -> FoeDef {
    if kind == CombatKind::Duel {
        return DUEL_FOE;
    }
    let mut def = find_foe_def(boss_id);
    if phase2 {
        if let Some(p2) = def.phase2 {
            def.passive = p2.changes.passive;
            if let Some(ts) = p2.changes.turn_start {
                def.turn_start = ts;
            }
            if let Some(armor) = p2.changes.armor {
                def.armor = armor;
            }
            if let Some(spell) = p2.changes.spell {
                def.spell = Some(spell);
            }
        }
    }
    def
}

pub fn act_def(index: usize) -> &'static ActDef {
    &ACTS[index.min(ACTS.len() - 1)]
}

pub fn event_def(id: &str) -> Option<&'static EventDef> {
    EVENTS.iter().find(|e| e.id == id)
}
