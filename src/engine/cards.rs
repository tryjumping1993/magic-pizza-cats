use crate::engine::rng::make_uid;
use crate::engine::types::{
    AbilityDef, BuffDuration, CardDef, CardInst, CardKind, Color, ComputedCardStats, CurseEndTurn,
    EffectDef, EnhancementId, EtbDef, Keyword, LoyaltyAbilityDef, OnAttackDef, OnKillDef, Rarity,
    RelicDef, RunState, SacrificeKind, StarterDeckDef, StaticRule, TargetKind, TokenSpec,
    TriggerDef, TriggerEvent, TriggerTarget, Unit, WalkerUnit,
};

const fn base_card(
    id: &'static str,
    name: &'static str,
    icon: &'static str,
    color: Color,
    kind: CardKind,
    cost: Option<i32>,
    rarity: Rarity,
    rule: &'static str,
    text: &'static str,
) -> CardDef {
    CardDef {
        id,
        name,
        icon,
        color,
        kind,
        cost,
        atk: None,
        hp: None,
        kw: &[],
        instant: false,
        walker: false,
        legendary: false,
        loyalty: None,
        target: TargetKind::None,
        effects: &[],
        etb: None,
        on_attack: None,
        on_kill: None,
        ability: None,
        loyalty_abilities: &[],
        static_rules: &[],
        triggers: &[],
        end_turn: None,
        tags: &[],
        rarity,
        rule,
        text,
    }
}

pub const CARD_DEFS: &[CardDef] = &[
    // --- Marinara (Red) ---
    CardDef {
        atk: Some(3),
        hp: Some(2),
        kw: &[Keyword::Haste],
        ..base_card(
            "pep_prowler",
            "Pep Prowler",
            "🐱",
            Color::Marinara,
            CardKind::Creature,
            Some(2),
            Rarity::Common,
            "",
            "Fast alley tabby chasing sizzling pepperoni.",
        )
    },
    CardDef {
        atk: Some(4),
        hp: Some(2),
        kw: &[Keyword::FirstStrike],
        ..base_card(
            "sriracha_tabby",
            "Sriracha Tabby",
            "🌶️",
            Color::Marinara,
            CardKind::Creature,
            Some(3),
            Rarity::Common,
            "",
            "Twin chili blades strike before foes blink.",
        )
    },
    CardDef {
        atk: Some(4),
        hp: Some(3),
        etb: Some(EtbDef::DmgBoss(3)),
        ..base_card(
            "calzone_bomber",
            "Calzone Bomber",
            "🥟",
            Color::Marinara,
            CardKind::Creature,
            Some(4),
            Rarity::Uncommon,
            "Play: 3 damage to Boss",
            "",
        )
    },
    CardDef {
        atk: Some(2),
        hp: Some(1),
        kw: &[Keyword::Haste],
        ..base_card(
            "oven_spark_kit",
            "Ember Kitten",
            "🔥",
            Color::Marinara,
            CardKind::Creature,
            Some(1),
            Rarity::Common,
            "",
            "Tiny fiery spark straight out of the brick oven.",
        )
    },
    CardDef {
        atk: Some(5),
        hp: Some(4),
        kw: &[Keyword::Flying],
        on_attack: Some(OnAttackDef::AoeEnemy { val: 2 }),
        ..base_card(
            "woodfired_drake",
            "Oven Catdragon",
            "🐉",
            Color::Marinara,
            CardKind::Creature,
            Some(5),
            Rarity::Rare,
            "Attack: 2 dmg all foes",
            "Attack: Breathes 2 fire damage across all enemy minions.",
        )
    },
    CardDef {
        instant: true,
        target: TargetKind::AnyEnemy,
        effects: &[EffectDef::Damage(4)],
        ..base_card(
            "blaze_spell",
            "Brick Blaze",
            "💥",
            Color::Marinara,
            CardKind::Spell,
            Some(2),
            Rarity::Common,
            "4 dmg to any target",
            "Deal 4 fire damage to any enemy minion or the Boss.",
        )
    },
    CardDef {
        instant: true,
        target: TargetKind::FriendlyCreature,
        effects: &[EffectDef::Buff {
            atk: 3,
            hp: 0,
            kw: &[Keyword::FirstStrike],
            until: BuffDuration::Permanent,
        }],
        ..base_card(
            "hot_honey_spell",
            "Hot Honey",
            "🍯",
            Color::Marinara,
            CardKind::Spell,
            Some(1),
            Rarity::Common,
            "+3/+0 & 1st Strike",
            "Give a friendly cat +3/+0 and First Strike.",
        )
    },
    CardDef {
        target: TargetKind::None,
        effects: &[EffectDef::AoeAllEnemies(3)],
        ..base_card(
            "flash_bake",
            "500°F Bake",
            "🌋",
            Color::Marinara,
            CardKind::Spell,
            Some(4),
            Rarity::Rare,
            "3 dmg to ALL enemies",
            "Deal 3 damage to the Boss and every enemy minion.",
        )
    },
    // --- Mozzarella (White) ---
    CardDef {
        atk: Some(1),
        hp: Some(5),
        kw: &[Keyword::Defender],
        ..base_card(
            "crust_sentinel",
            "Crust Sentinel",
            "🛡️",
            Color::Mozzarella,
            CardKind::Creature,
            Some(2),
            Rarity::Common,
            "",
            "Braided deep-dish crust shield holds the front line.",
        )
    },
    CardDef {
        atk: Some(2),
        hp: Some(4),
        kw: &[Keyword::Lifelink],
        etb: Some(EtbDef::Heal(3)),
        ..base_card(
            "mozz_cleric",
            "Mozz Cleric",
            "🐱",
            Color::Mozzarella,
            CardKind::Creature,
            Some(3),
            Rarity::Common,
            "Play: Heal 3",
            "",
        )
    },
    CardDef {
        atk: Some(4),
        hp: Some(5),
        kw: &[Keyword::Defender, Keyword::FirstStrike],
        ..base_card(
            "parm_paladin",
            "Parm Paladin",
            "⚔️",
            Color::Mozzarella,
            CardKind::Creature,
            Some(4),
            Rarity::Uncommon,
            "",
            "Aged 24 months in golden armor.",
        )
    },
    CardDef {
        atk: Some(1),
        hp: Some(3),
        kw: &[Keyword::Lifelink],
        ..base_card(
            "dough_squire",
            "Dough Squire",
            "🐾",
            Color::Mozzarella,
            CardKind::Creature,
            Some(1),
            Rarity::Common,
            "",
            "Kneads warm dough to mend your Chef HP.",
        )
    },
    CardDef {
        target: TargetKind::None,
        effects: &[EffectDef::Summon {
            count: 2,
            token: TokenSpec {
                name: "Pie Kitten",
                icon: "🐱",
                color: Color::Mozzarella,
                atk: 2,
                hp: 1,
                kw: &[Keyword::Haste],
                sprite: Some("kitten_slice"),
                card_id: Some("pep_prowler"),
            },
        }],
        ..base_card(
            "kitten_barracks",
            "Kitten Squad",
            "🏰",
            Color::Mozzarella,
            CardKind::Spell,
            Some(3),
            Rarity::Uncommon,
            "Summon two 2/1 Cats",
            "Summon two 2/1 Haste Pie Kittens onto the skillet.",
        )
    },
    CardDef {
        instant: true,
        target: TargetKind::FriendlyCreature,
        effects: &[EffectDef::Buff {
            atk: 1,
            hp: 4,
            kw: &[Keyword::Defender],
            until: BuffDuration::Permanent,
        }],
        ..base_card(
            "skillet_shield",
            "Skillet Guard",
            "🍳",
            Color::Mozzarella,
            CardKind::Spell,
            Some(1),
            Rarity::Common,
            "+1/+4 & Guard",
            "Give a friendly cat +1/+4 and Defender.",
        )
    },
    CardDef {
        target: TargetKind::FriendlyCreature,
        effects: &[EffectDef::Buff {
            atk: 2,
            hp: 3,
            kw: &[Keyword::Lifelink],
            until: BuffDuration::Permanent,
        }],
        ..base_card(
            "basil_blessing",
            "Cheese Mantle",
            "✨",
            Color::Mozzarella,
            CardKind::Aura,
            Some(2),
            Rarity::Uncommon,
            "+2/+3 & Lifelink",
            "Equip a cat with +2/+3 and Lifelink.",
        )
    },
    CardDef {
        target: TargetKind::None,
        effects: &[EffectDef::TeamBuffHeal {
            atk: 2,
            hp: 2,
            heal: 4,
        }],
        ..base_card(
            "grand_feast",
            "Cast Iron Feast",
            "🍕",
            Color::Mozzarella,
            CardKind::Spell,
            Some(4),
            Rarity::Rare,
            "Team +2/+2 & Heal 4",
            "Give all friendly cats +2/+2 and heal 4 Chef HP.",
        )
    },
    // --- Basil (Green) ---
    CardDef {
        atk: Some(1),
        hp: Some(3),
        etb: Some(EtbDef::Ramp(1)),
        ..base_card(
            "herb_gardener",
            "Basil Druid",
            "🌱",
            Color::Basil,
            CardKind::Creature,
            Some(2),
            Rarity::Common,
            "Play: +1 Max Heat, +1 Heat",
            "",
        )
    },
    CardDef {
        atk: Some(4),
        hp: Some(3),
        kw: &[Keyword::Reach],
        ..base_card(
            "pesto_panther",
            "Pesto Panther",
            "🐆",
            Color::Basil,
            CardKind::Creature,
            Some(3),
            Rarity::Common,
            "",
            "Leaps high to swat airborne attackers out of the sky.",
        )
    },
    CardDef {
        atk: Some(3),
        hp: Some(4),
        on_attack: Some(OnAttackDef::GrowSelf { atk: 1, hp: 1 }),
        ..base_card(
            "olive_stalker",
            "Olive Stalker",
            "🫒",
            Color::Basil,
            CardKind::Creature,
            Some(3),
            Rarity::Uncommon,
            "Attack: +1/+1",
            "",
        )
    },
    CardDef {
        atk: Some(5),
        hp: Some(5),
        kw: &[Keyword::Trample],
        ..base_card(
            "sourdough_golem",
            "Dough Golem",
            "🍞",
            Color::Basil,
            CardKind::Creature,
            Some(4),
            Rarity::Uncommon,
            "",
            "Rises straight over blockers to crush the Boss.",
        )
    },
    CardDef {
        atk: Some(7),
        hp: Some(7),
        kw: &[Keyword::Trample, Keyword::Reach],
        ..base_card(
            "giant_doughball",
            "Titan Doughcat",
            "🦁",
            Color::Basil,
            CardKind::Creature,
            Some(6),
            Rarity::Rare,
            "",
            "Overproofed colossus that shakes the entire kitchen.",
        )
    },
    CardDef {
        target: TargetKind::FriendlyCreature,
        effects: &[EffectDef::DoubleAtk],
        ..base_card(
            "extra_proofing",
            "Double Proof",
            "📈",
            Color::Basil,
            CardKind::Spell,
            Some(2),
            Rarity::Rare,
            "2× ATK & Trample",
            "Double a friendly cat’s ATK and grant +0/+2 & Trample.",
        )
    },
    CardDef {
        instant: true,
        target: TargetKind::FriendlyCreature,
        effects: &[EffectDef::Buff {
            atk: 2,
            hp: 2,
            kw: &[Keyword::Trample],
            until: BuffDuration::Permanent,
        }],
        ..base_card(
            "fresh_oregano",
            "Wild Oregano",
            "🌿",
            Color::Basil,
            CardKind::Spell,
            Some(2),
            Rarity::Common,
            "+2/+2 & Trample",
            "Give a friendly cat +2/+2 and Trample.",
        )
    },
    // --- Truffle (Black) ---
    CardDef {
        atk: Some(2),
        hp: Some(1),
        kw: &[Keyword::Deathtouch],
        ..base_card(
            "alley_cat",
            "Alley Vipercat",
            "🐈\u{200d}⬛",
            Color::Truffle,
            CardKind::Creature,
            Some(2),
            Rarity::Common,
            "",
            "One venomous scratch fells even the biggest monster.",
        )
    },
    CardDef {
        atk: Some(3),
        hp: Some(3),
        kw: &[Keyword::Lifelink],
        on_kill: Some(OnKillDef::GrowSelf { atk: 2, hp: 1 }),
        ..base_card(
            "vamp_whiskers",
            "Count Whiskers",
            "🦇",
            Color::Truffle,
            CardKind::Creature,
            Some(3),
            Rarity::Uncommon,
            "Slay: +2/+1",
            "",
        )
    },
    CardDef {
        atk: Some(2),
        hp: Some(2),
        kw: &[Keyword::Deathtouch, Keyword::FirstStrike],
        ..base_card(
            "truffle_assassin",
            "Truffle Blade",
            "🗡️",
            Color::Truffle,
            CardKind::Creature,
            Some(3),
            Rarity::Rare,
            "",
            "First Strike + Deathtouch: untouchable in combat.",
        )
    },
    CardDef {
        atk: Some(3),
        hp: Some(4),
        etb: Some(EtbDef::ReturnDiscard),
        ..base_card(
            "ash_necro",
            "Ash Necrocat",
            "💀",
            Color::Truffle,
            CardKind::Creature,
            Some(4),
            Rarity::Rare,
            "Play: Revive Golden",
            "Play: Return a random card from Discard to hand as Golden!",
        )
    },
    CardDef {
        instant: true,
        target: TargetKind::AnyEnemy,
        effects: &[EffectDef::Drain(3)],
        ..base_card(
            "charred_hex",
            "Charred Hex",
            "🔮",
            Color::Truffle,
            CardKind::Spell,
            Some(2),
            Rarity::Common,
            "Drain 3 HP",
            "Deal 3 dmg to any enemy or Boss and heal 3 Chef HP.",
        )
    },
    CardDef {
        target: TargetKind::None,
        effects: &[EffectDef::DrainAoe(2)],
        ..base_card(
            "oven_ash_nova",
            "Ash Eclipse",
            "🌑",
            Color::Truffle,
            CardKind::Spell,
            Some(4),
            Rarity::Uncommon,
            "2 dmg all + Drain",
            "Deal 2 dmg to all enemies & Boss; heal 1 HP per hit.",
        )
    },
    CardDef {
        instant: true,
        target: TargetKind::None,
        effects: &[EffectDef::BloodDraw {
            dmg: 2,
            draw: 2,
            heat: 1,
        }],
        ..base_card(
            "midnight_snack",
            "Midnight Slice",
            "🍖",
            Color::Truffle,
            CardKind::Spell,
            Some(1),
            Rarity::Uncommon,
            "Take 2 damage, draw 2, +1 Heat",
            "",
        )
    },
    // --- Oven Frost (Blue) ---
    CardDef {
        atk: Some(2),
        hp: Some(2),
        kw: &[Keyword::Flying],
        ..base_card(
            "dough_acrobat",
            "Sky Doughcat",
            "🪁",
            Color::Oven,
            CardKind::Creature,
            Some(2),
            Rarity::Common,
            "",
            "Surfs high above blockers on a spinning pizza crust.",
        )
    },
    CardDef {
        atk: Some(2),
        hp: Some(4),
        kw: &[Keyword::Flying],
        etb: Some(EtbDef::FreezeRandom),
        ..base_card(
            "freezer_lynx",
            "Frost Lynx",
            "❄️",
            Color::Oven,
            CardKind::Creature,
            Some(3),
            Rarity::Uncommon,
            "Play: Freeze a random minion for 1 turn",
            "",
        )
    },
    CardDef {
        atk: Some(4),
        hp: Some(5),
        kw: &[Keyword::Flying],
        etb: Some(EtbDef::Draw(2)),
        ..base_card(
            "sphinx_chef",
            "Oracle Sphinx",
            "🦉",
            Color::Oven,
            CardKind::Creature,
            Some(5),
            Rarity::Rare,
            "Play: Draw 2",
            "",
        )
    },
    CardDef {
        target: TargetKind::None,
        effects: &[EffectDef::Draw(3)],
        ..base_card(
            "recipe_scroll",
            "Secret Recipe",
            "📜",
            Color::Oven,
            CardKind::Spell,
            Some(2),
            Rarity::Common,
            "Draw 3",
            "",
        )
    },
    CardDef {
        instant: true,
        target: TargetKind::EnemyCreature,
        effects: &[EffectDef::BounceDraw],
        ..base_card(
            "peel_bounce",
            "Peel Flick",
            "💨",
            Color::Oven,
            CardKind::Spell,
            Some(1),
            Rarity::Common,
            "Unsummon + Draw 1",
            "Flick an enemy minion off the pan and draw 1 card.",
        )
    },
    CardDef {
        instant: true,
        target: TargetKind::None,
        effects: &[EffectDef::FreezeAll],
        ..base_card(
            "deep_chill",
            "Flash Freeze",
            "🧊",
            Color::Oven,
            CardKind::Spell,
            Some(2),
            Rarity::Uncommon,
            "Freeze all enemy minions for 1 turn, draw 1",
            "",
        )
    },
    CardDef {
        target: TargetKind::FriendlyCreature,
        effects: &[EffectDef::CloneAlly],
        ..base_card(
            "twin_slice",
            "Mirror Slice",
            "🪞",
            Color::Oven,
            CardKind::Spell,
            Some(3),
            Rarity::Rare,
            "Summon twin copy",
            "Summon an exact copy of target friendly cat.",
        )
    },
    // --- Cast Iron (Colorless) ---
    CardDef {
        atk: Some(1),
        hp: Some(2),
        kw: &[Keyword::Haste],
        on_attack: Some(OnAttackDef::Coins { val: 2 }),
        ..base_card(
            "delivery_kitten",
            "Courier Kitty",
            "🛵",
            Color::Iron,
            CardKind::Creature,
            Some(1),
            Rarity::Common,
            "Attack: +2🪙",
            "Attack: Collects a +2 Dough Coin tip!",
        )
    },
    CardDef {
        atk: Some(0),
        hp: Some(4),
        kw: &[Keyword::Defender],
        etb: Some(EtbDef::Draw(1)),
        ..base_card(
            "garlic_wall",
            "Knot Bastion",
            "🥨",
            Color::Iron,
            CardKind::Creature,
            Some(1),
            Rarity::Common,
            "Play: Draw 1",
            "",
        )
    },
    CardDef {
        target: TargetKind::FriendlyCreature,
        effects: &[EffectDef::Buff {
            atk: 2,
            hp: 2,
            kw: &[Keyword::FirstStrike],
            until: BuffDuration::Permanent,
        }],
        ..base_card(
            "cast_iron_pan",
            "Iron Skillet",
            "🍳",
            Color::Iron,
            CardKind::Aura,
            Some(2),
            Rarity::Uncommon,
            "+2/+2 & 1st Strike",
            "Equip a cat with a heavy skillet (+2/+2 & First Strike).",
        )
    },
    CardDef {
        target: TargetKind::AnyEnemy,
        effects: &[EffectDef::CutterDmg { val: 4, coins: 3 }],
        ..base_card(
            "golden_cutter",
            "Gold Cutter",
            "⚙️",
            Color::Iron,
            CardKind::Spell,
            Some(3),
            Rarity::Uncommon,
            "4 dmg & +3🪙",
            "Deal 4 damage to any target and mint +3 Dough Coins.",
        )
    },
    // --- The Pantry (5 cards) ---
    base_card(
        "pantry_red",
        "House Tomato Sauce",
        "🍅",
        Color::Marinara,
        CardKind::Mana,
        Some(0),
        Rarity::Common,
        "+1 Max Heat, +1 Heat",
        "+1 Max Heat, +1 Marinara mana. Exile for the fight.",
    ),
    base_card(
        "pantry_white",
        "Cheese Blend",
        "🧀",
        Color::Mozzarella,
        CardKind::Mana,
        Some(0),
        Rarity::Common,
        "+1 Max Heat, +1 Heat",
        "+1 Max Heat, +1 Mozzarella mana. Exile for the fight.",
    ),
    base_card(
        "pantry_green",
        "Fresh Basil",
        "🌿",
        Color::Basil,
        CardKind::Mana,
        Some(0),
        Rarity::Common,
        "+1 Max Heat, +1 Heat",
        "+1 Max Heat, +1 Basil mana. Exile for the fight.",
    ),
    base_card(
        "pantry_black",
        "Smoked Bacon",
        "🥓",
        Color::Truffle,
        CardKind::Mana,
        Some(0),
        Rarity::Common,
        "+1 Max Heat, +1 Heat",
        "+1 Max Heat, +1 Truffle mana. Exile for the fight.",
    ),
    base_card(
        "pantry_blue",
        "Garlic Cream Sauce",
        "🧄",
        Color::Oven,
        CardKind::Mana,
        Some(0),
        Rarity::Common,
        "+1 Max Heat, +1 Heat",
        "+1 Max Heat, +1 Oven Frost mana. Exile for the fight.",
    ),
    // --- Accelerants (3 cards) ---
    CardDef {
        target: TargetKind::None,
        effects: &[EffectDef::Ramp { max: 2, now: 2 }],
        ..base_card(
            "preheat",
            "Preheat the Oven",
            "🌡️",
            Color::Marinara,
            CardKind::Spell,
            Some(1),
            Rarity::Uncommon,
            "+2 Max Heat, +2 Heat",
            "",
        )
    },
    CardDef {
        target: TargetKind::None,
        effects: &[EffectDef::Ramp { max: 3, now: 3 }],
        ..base_card(
            "second_oven",
            "Second Oven",
            "🧱",
            Color::Iron,
            CardKind::Spell,
            Some(3),
            Rarity::Rare,
            "+3 Max Heat, +3 Heat",
            "",
        )
    },
    CardDef {
        target: TargetKind::None,
        effects: &[EffectDef::FetchPantry],
        ..base_card(
            "pantry_run",
            "Pantry Run",
            "🧺",
            Color::Basil,
            CardKind::Spell,
            Some(1),
            Rarity::Common,
            "Fetch a Pantry card",
            "Move a Pantry card from your deck to your hand.",
        )
    },
    // --- The House Cats: Walkers (9 cards) ---
    CardDef {
        walker: true,
        legendary: true,
        loyalty: Some(4),
        loyalty_abilities: &[
            LoyaltyAbilityDef {
                name: "Peck",
                delta: 1,
                target: TargetKind::AnyEnemy,
                effects: &[EffectDef::Damage(1)],
                rule: "1 damage to any foe",
            },
            LoyaltyAbilityDef {
                name: "Scavenge",
                delta: -2,
                target: TargetKind::None,
                effects: &[EffectDef::Draw(2)],
                rule: "Draw 2 cards",
            },
            LoyaltyAbilityDef {
                name: "Murder of One",
                delta: -7,
                target: TargetKind::None,
                effects: &[EffectDef::DamageBoss(10), EffectDef::AoeMinions(4)],
                rule: "10 damage to the Boss, 4 to every minion",
            },
        ],
        tags: &["walker"],
        ..base_card(
            "cat_raven",
            "Raven",
            "🐈\u{200d}⬛",
            Color::Oven,
            CardKind::Walker,
            Some(5),
            Rarity::Rare,
            "+1 Peck · −2 Draw 2 · −7 Murder",
            "The Raven pizza: ranch, roast chicken, bacon and dill. A fluffy tuxedo who strikes from above. Loyalty 4. +1 Peck (1 damage to any foe), −2 Scavenge (draw 2), −7 Murder of One (10 to the Boss, 4 to every minion).",
        )
    },
    CardDef {
        walker: true,
        legendary: true,
        loyalty: Some(5),
        loyalty_abilities: &[
            LoyaltyAbilityDef {
                name: "Fluff Up",
                delta: 1,
                target: TargetKind::FriendlyCreature,
                effects: &[EffectDef::Buff {
                    atk: 1,
                    hp: 1,
                    kw: &[],
                    until: BuffDuration::Eot,
                }],
                rule: "A cat gets +1/+1 this turn",
            },
            LoyaltyAbilityDef {
                name: "Footstool Sprawl",
                delta: 0,
                target: TargetKind::None,
                effects: &[EffectDef::Animate {
                    atk: 6,
                    hp: 7,
                    kw: &[Keyword::Reach, Keyword::Haste],
                    perm: false,
                }],
                rule: "Boomer becomes a 6/7 Reach cat until end of turn",
            },
            LoyaltyAbilityDef {
                name: "Pile On",
                delta: -3,
                target: TargetKind::None,
                effects: &[EffectDef::TeamBuff {
                    atk: 2,
                    hp: 2,
                    kw: &[Keyword::Trample],
                    until: BuffDuration::Eot,
                }],
                rule: "Your cats get +2/+2 and Trample this turn",
            },
            LoyaltyAbilityDef {
                name: "Stampede",
                delta: -8,
                target: TargetKind::None,
                effects: &[EffectDef::CatsHitBoss],
                rule: "Each of your cats deals damage equal to its attack to the Boss",
            },
        ],
        tags: &["walker", "wide"],
        ..base_card(
            "cat_boomer",
            "Boomer",
            "🐈",
            Color::Basil,
            CardKind::Walker,
            Some(6),
            Rarity::Rare,
            "+1 Fluff Up · 0 Sprawl · −3 Pile On · −8 Stampede",
            "The Boomer pizza: garlic cream, mushrooms, pepperoni, pickled red onion and bacon. A fluffy Norwegian Forest Cat the size of a footstool. Loyalty 5. +1 Fluff Up, 0 Footstool Sprawl (a 6/7 cat for a turn), −3 Pile On (team +2/+2 and Trample), −8 Stampede (every cat hits the Boss for its attack).",
        )
    },
    CardDef {
        walker: true,
        legendary: true,
        loyalty: Some(3),
        loyalty_abilities: &[
            LoyaltyAbilityDef {
                name: "Shadow Step",
                delta: 1,
                target: TargetKind::FriendlyCreature,
                effects: &[EffectDef::UntapBuff { atk: 0, kw: &[] }],
                rule: "Untap a cat",
            },
            LoyaltyAbilityDef {
                name: "Needle",
                delta: -2,
                target: TargetKind::EnemyCreature,
                effects: &[EffectDef::DestroyTarget],
                rule: "Destroy an enemy minion",
            },
            LoyaltyAbilityDef {
                name: "The List",
                delta: -6,
                target: TargetKind::None,
                effects: &[EffectDef::DestroyFoes {
                    count: 9,
                    draw: false,
                }],
                rule: "Destroy every enemy minion",
            },
        ],
        tags: &["walker"],
        ..base_card(
            "cat_arya",
            "Arya",
            "🐱",
            Color::Mozzarella,
            CardKind::Walker,
            Some(4),
            Rarity::Rare,
            "+1 Step · −2 Needle · −6 The List",
            "The Arya pizza: garlic cream, cheese and bacon. A cream-coloured American Longhair who is never where you look. Loyalty 3. +1 Shadow Step (untap a cat), −2 Needle (destroy a minion), −6 The List (destroy every minion).",
        )
    },
    CardDef {
        walker: true,
        legendary: true,
        loyalty: Some(4),
        static_rules: &[StaticRule::SpellPower(1)],
        loyalty_abilities: &[
            LoyaltyAbilityDef {
                name: "Hot Honey",
                delta: 1,
                target: TargetKind::None,
                effects: &[EffectDef::DamageBoss(2)],
                rule: "2 damage to the Boss",
            },
            LoyaltyAbilityDef {
                name: "Pepperoni Rain",
                delta: -2,
                target: TargetKind::None,
                effects: &[EffectDef::AoeMinions(3)],
                rule: "3 damage to every enemy minion",
            },
            LoyaltyAbilityDef {
                name: "Inferno",
                delta: -7,
                target: TargetKind::None,
                effects: &[EffectDef::DamageBoss(14)],
                rule: "14 damage to the Boss",
            },
        ],
        tags: &["walker", "spell"],
        ..base_card(
            "cat_sansa",
            "Sansa",
            "🐱",
            Color::Marinara,
            CardKind::Walker,
            Some(5),
            Rarity::Rare,
            "Spells +1 · +1 Honey · −2 Rain · −7 Inferno",
            "The Sansa pizza: tomato sauce, cheese, pepperoni, hot honey and basil. A deep orange American Longhair with a sweet, spicy streak. Your spells deal 1 more damage. Loyalty 4. +1 Hot Honey (2 to the Boss), −2 Pepperoni Rain (3 to every minion), −7 Inferno (14 to the Boss).",
        )
    },
    CardDef {
        walker: true,
        legendary: true,
        loyalty: Some(3),
        loyalty_abilities: &[
            LoyaltyAbilityDef {
                name: "Evolve",
                delta: 1,
                target: TargetKind::FriendlyCreature,
                effects: &[EffectDef::Buff {
                    atk: 1,
                    hp: 1,
                    kw: &[],
                    until: BuffDuration::Permanent,
                }],
                rule: "A cat gets +1/+1 for good",
            },
            LoyaltyAbilityDef {
                name: "Adapt",
                delta: -2,
                target: TargetKind::FriendlyCreature,
                effects: &[EffectDef::RandomKeyword],
                rule: "A cat gains a random keyword for good",
            },
            LoyaltyAbilityDef {
                name: "Mega Evolution",
                delta: -6,
                target: TargetKind::None,
                effects: &[EffectDef::Animate {
                    atk: 7,
                    hp: 7,
                    kw: &[
                        Keyword::Flying,
                        Keyword::Trample,
                        Keyword::Lifelink,
                        Keyword::Haste,
                    ],
                    perm: true,
                }],
                rule: "Eevee becomes a 7/7 Flying, Trample, Lifelink cat for good",
            },
        ],
        tags: &["walker"],
        ..base_card(
            "cat_eevee",
            "Eevee",
            "🐱",
            Color::Basil,
            CardKind::Walker,
            Some(4),
            Rarity::Rare,
            "+1 Evolve · −2 Adapt · −6 Mega",
            "The Eevee pizza: garlic cream, mushrooms, spinach, tomatoes and basil. A Turkish Van who loves water and keeps on changing. Loyalty 3. +1 Evolve (a cat gets +1/+1 for good), −2 Adapt (a cat gains a random keyword), −6 Mega Evolution (Eevee becomes a 7/7 flyer for good).",
        )
    },
    CardDef {
        walker: true,
        legendary: true,
        loyalty: Some(4),
        loyalty_abilities: &[
            LoyaltyAbilityDef {
                name: "Alley Kitten",
                delta: 1,
                target: TargetKind::None,
                effects: &[EffectDef::Summon {
                    count: 1,
                    token: TokenSpec {
                        name: "Alley Kitten",
                        icon: "🐈\u{200d}⬛",
                        color: Color::Truffle,
                        atk: 1,
                        hp: 1,
                        kw: &[],
                        sprite: None,
                        card_id: Some("alley_cat"),
                    },
                }],
                rule: "Make a 1/1 Alley Kitten",
            },
            LoyaltyAbilityDef {
                name: "Prowl",
                delta: -2,
                target: TargetKind::None,
                effects: &[EffectDef::Animate {
                    atk: 4,
                    hp: 4,
                    kw: &[Keyword::FirstStrike, Keyword::Haste],
                    perm: false,
                }],
                rule: "Scar becomes a 4/4 First Strike cat until end of turn",
            },
            LoyaltyAbilityDef {
                name: "The Supreme",
                delta: -6,
                target: TargetKind::None,
                effects: &[EffectDef::DamageBoss(7), EffectDef::AoeMinions(7)],
                rule: "The Boss and every enemy minion take 7 damage",
            },
        ],
        tags: &["walker", "wide"],
        ..base_card(
            "cat_scar",
            "Scar",
            "🐱",
            Color::Marinara,
            CardKind::Walker,
            Some(5),
            Rarity::Rare,
            "+1 Kitten · −2 Prowl · −6 Supreme",
            "The Scar pizza: the supreme, with everything on it. A scruffy short-hair tabby with a line over one eye. Loyalty 4. +1 Alley Kitten (a 1/1), −2 Prowl (a 4/4 First Strike cat for a turn), −6 The Supreme (7 to the Boss and every minion).",
        )
    },
    CardDef {
        walker: true,
        legendary: true,
        loyalty: Some(3),
        loyalty_abilities: &[
            LoyaltyAbilityDef {
                name: "Garlic Breath",
                delta: 1,
                target: TargetKind::EnemyCreature,
                effects: &[EffectDef::FreezeTarget { turns: 1 }],
                rule: "Freeze an enemy minion for a turn",
            },
            LoyaltyAbilityDef {
                name: "Sneak",
                delta: 0,
                target: TargetKind::None,
                effects: &[EffectDef::BloodDraw {
                    dmg: 1,
                    draw: 1,
                    heat: 0,
                }],
                rule: "Draw a card; you take 1 damage",
            },
            LoyaltyAbilityDef {
                name: "Catnap Fog",
                delta: -5,
                target: TargetKind::None,
                effects: &[EffectDef::FreezeFoes { turns: 2 }, EffectDef::Draw(1)],
                rule: "Freeze every enemy minion for 2 turns; draw a card",
            },
        ],
        tags: &["walker"],
        ..base_card(
            "cat_slinky",
            "Slinky",
            "🐈\u{200d}⬛",
            Color::Oven,
            CardKind::Walker,
            Some(3),
            Rarity::Rare,
            "+1 Breath · 0 Sneak · −5 Fog",
            "The Slinky pizza: garlic cream, cheese, pepperoni and a lot of garlic. A small, sleek tuxedo with big ears. Loyalty 3. +1 Garlic Breath (freeze one minion), 0 Sneak (draw a card, take 1), −5 Catnap Fog (freeze every minion for 2 turns, draw a card).",
        )
    },
    CardDef {
        walker: true,
        legendary: true,
        loyalty: Some(3),
        static_rules: &[StaticRule::ExtraPantry(1)],
        loyalty_abilities: &[
            LoyaltyAbilityDef {
                name: "Forage",
                delta: 1,
                target: TargetKind::None,
                effects: &[EffectDef::Heat(1)],
                rule: "+1 Heat",
            },
            LoyaltyAbilityDef {
                name: "Pantry Haul",
                delta: -1,
                target: TargetKind::None,
                effects: &[EffectDef::FetchPantry],
                rule: "Fetch a Pantry card",
            },
            LoyaltyAbilityDef {
                name: "Feast",
                delta: -5,
                target: TargetKind::None,
                effects: &[EffectDef::Ramp { max: 3, now: 3 }],
                rule: "+3 Max Heat, +3 Heat",
            },
        ],
        tags: &["walker", "heat"],
        ..base_card(
            "cat_rosa",
            "Rosa",
            "🐈\u{200d}⬛",
            Color::Basil,
            CardKind::Walker,
            Some(3),
            Rarity::Rare,
            "Extra Pantry · +1 Forage · −1 Haul · −5 Feast",
            "The Rosa pizza: vegan, with tomatoes, spinach, mushrooms, pickled red onion and basil. A sleek black cat who finds ingredients everywhere. You may stock one extra Pantry card each turn. Loyalty 3. +1 Forage (+1 Heat), −1 Pantry Haul (fetch a Pantry card), −5 Feast (+3 Max Heat, +3 Heat).",
        )
    },
    CardDef {
        walker: true,
        legendary: true,
        loyalty: Some(4),
        loyalty_abilities: &[
            LoyaltyAbilityDef {
                name: "Purr",
                delta: 1,
                target: TargetKind::None,
                effects: &[EffectDef::Heal(2)],
                rule: "You heal 2",
            },
            LoyaltyAbilityDef {
                name: "Treat Time",
                delta: -2,
                target: TargetKind::FriendlyCreature,
                effects: &[EffectDef::Buff {
                    atk: 1,
                    hp: 1,
                    kw: &[Keyword::Lifelink],
                    until: BuffDuration::Permanent,
                }],
                rule: "A cat gets +1/+1 and Lifelink for good",
            },
            LoyaltyAbilityDef {
                name: "Happy Ending",
                delta: -6,
                target: TargetKind::None,
                effects: &[EffectDef::Heal(10), EffectDef::Draw(2)],
                rule: "You heal 10 and draw 2 cards",
            },
        ],
        tags: &["walker"],
        ..base_card(
            "cat_chichi",
            "Chi-Chi",
            "🐱",
            Color::Truffle,
            CardKind::Walker,
            Some(4),
            Rarity::Rare,
            "+1 Purr · −2 Treat · −6 Ending",
            "The Chi-Chi pizza: BBQ sauce, smoked pork, crispy fried onions. A small, light orange medium-hair, always happy to see you. Loyalty 4. +1 Purr (heal 2), −2 Treat Time (a cat gets +1/+1 and Lifelink for good), −6 Happy Ending (heal 10, draw 2).",
        )
    },
    // --- The Rest of the Menu (9 cards) ---
    CardDef {
        target: TargetKind::AnyEnemy,
        effects: &[EffectDef::Damage(6)],
        ..base_card(
            "the_penny",
            "The Penny",
            "🍕",
            Color::Truffle,
            CardKind::Spell,
            Some(4),
            Rarity::Uncommon,
            "6 dmg to any target",
            "The meat-lover’s: pepperoni, sausage, smoked pork and bacon. Deal 6 damage to any enemy minion or the Boss.",
        )
    },
    CardDef {
        atk: Some(2),
        hp: Some(3),
        etb: Some(EtbDef::Heal(2)),
        ..base_card(
            "classic_cheese",
            "Classic Cheese",
            "🧀",
            Color::Mozzarella,
            CardKind::Creature,
            Some(2),
            Rarity::Common,
            "Play: Heal 2",
            "",
        )
    },
    CardDef {
        atk: Some(2),
        hp: Some(2),
        on_attack: Some(OnAttackDef::PingBoss { val: 1 }),
        ..base_card(
            "classic_pepperoni",
            "Classic Pepperoni",
            "🍕",
            Color::Marinara,
            CardKind::Creature,
            Some(2),
            Rarity::Common,
            "Attack: 1 damage to Boss",
            "",
        )
    },
    CardDef {
        target: TargetKind::FriendlyCreature,
        effects: &[EffectDef::Toppings { picks: 3 }],
        ..base_card(
            "build_your_own",
            "Build Your Own",
            "🍕",
            Color::Iron,
            CardKind::Aura,
            Some(2),
            Rarity::Uncommon,
            "3 random toppings",
            "Choose a cat; three random toppings land on it for good (+1 attack, +1 health, First Strike, Lifelink, Reach or Trample).",
        )
    },
    CardDef {
        target: TargetKind::None,
        effects: &[EffectDef::Daily],
        ..base_card(
            "daily_special",
            "Daily Special",
            "📋",
            Color::Iron,
            CardKind::Spell,
            Some(2),
            Rarity::Uncommon,
            "Get a random card, 1 cheaper",
            "Whatever the chalkboard says today: put a random card from the menu into your hand. It costs 1 less this fight.",
        )
    },
    CardDef {
        target: TargetKind::None,
        effects: &[EffectDef::HealDraw { heal: 3, draw: 1 }],
        ..base_card(
            "breakfast_pizza",
            "Breakfast Pizza",
            "🍳",
            Color::Mozzarella,
            CardKind::Spell,
            Some(2),
            Rarity::Common,
            "Heal 3, draw 1",
            "",
        )
    },
    CardDef {
        instant: true,
        target: TargetKind::FriendlyCreature,
        effects: &[EffectDef::Buff {
            atk: 2,
            hp: 2,
            kw: &[],
            until: BuffDuration::Eot,
        }],
        ..base_card(
            "house_salad",
            "House Salad",
            "🥗",
            Color::Basil,
            CardKind::Spell,
            Some(1),
            Rarity::Common,
            "Instant · +2/+2 this turn",
            "Crisp and fresh. Instant: a cat gets +2/+2 until end of turn.",
        )
    },
    CardDef {
        instant: true,
        target: TargetKind::None,
        effects: &[EffectDef::Feta(6)],
        ..base_card(
            "greek_salad",
            "Greek Salad",
            "🥙",
            Color::Mozzarella,
            CardKind::Spell,
            Some(2),
            Rarity::Uncommon,
            "Prevent 6 damage to you this turn",
            "",
        )
    },
    CardDef {
        instant: true,
        target: TargetKind::StackSpell,
        effects: &[EffectDef::Counter],
        ..base_card(
            "curdle",
            "Curdle",
            "🥛",
            Color::Oven,
            CardKind::Spell,
            Some(2),
            Rarity::Uncommon,
            "Instant · Counter a Boss spell",
            "Garlic cream splashed into the works. Instant: counter the Boss’s spell while it is on the stack.",
        )
    },
    // --- Cats with Abilities of Their Own (6 cards) ---
    CardDef {
        atk: Some(1),
        hp: Some(3),
        ability: Some(AbilityDef {
            name: "Taste Test",
            cost: 1,
            tap: true,
            once: false,
            mana: false,
            counters: 0,
            sacrifice: SacrificeKind::None,
            target: TargetKind::None,
            effects: &[EffectDef::Draw(1)],
        }),
        tags: &["engine"],
        ..base_card(
            "sous_chef",
            "Sous Chef Cat",
            "🧑\u{200d}🍳",
            Color::Iron,
            CardKind::Creature,
            Some(2),
            Rarity::Uncommon,
            "1 Heat, Tap: Draw 1",
            "",
        )
    },
    CardDef {
        atk: Some(3),
        hp: Some(2),
        ability: Some(AbilityDef {
            name: "Sear",
            cost: 2,
            tap: false,
            once: true,
            mana: false,
            counters: 0,
            sacrifice: SacrificeKind::None,
            target: TargetKind::EnemyCreature,
            effects: &[EffectDef::Damage(2)],
        }),
        tags: &["engine"],
        ..base_card(
            "grill_cat",
            "Grill Cat",
            "🔥",
            Color::Marinara,
            CardKind::Creature,
            Some(3),
            Rarity::Uncommon,
            "2 Heat: 2 damage to a minion",
            "2 Heat, once per turn: 2 damage to an enemy minion.",
        )
    },
    CardDef {
        atk: Some(2),
        hp: Some(3),
        ability: Some(AbilityDef {
            name: "Steep",
            cost: 1,
            tap: true,
            once: false,
            mana: false,
            counters: 0,
            sacrifice: SacrificeKind::None,
            target: TargetKind::FriendlyCreature,
            effects: &[EffectDef::Buff {
                atk: 1,
                hp: 1,
                kw: &[],
                until: BuffDuration::Permanent,
            }],
        }),
        tags: &["engine", "wide"],
        ..base_card(
            "herb_witch",
            "Herb Witch",
            "🧙",
            Color::Basil,
            CardKind::Creature,
            Some(3),
            Rarity::Uncommon,
            "1 Heat, Tap: +1/+1 to a friendly cat",
            "",
        )
    },
    CardDef {
        atk: Some(1),
        hp: Some(4),
        ability: Some(AbilityDef {
            name: "Purr",
            cost: 0,
            tap: true,
            once: false,
            mana: false,
            counters: 0,
            sacrifice: SacrificeKind::None,
            target: TargetKind::None,
            effects: &[EffectDef::Heal(2)],
        }),
        tags: &["engine"],
        ..base_card(
            "nap_tabby",
            "Nap Tabby",
            "😴",
            Color::Mozzarella,
            CardKind::Creature,
            Some(2),
            Rarity::Common,
            "Tap: heal 2",
            "Purrs on the flour sacks. Tap: you heal 2.",
        )
    },
    CardDef {
        atk: Some(2),
        hp: Some(2),
        ability: Some(AbilityDef {
            name: "Cash Out",
            cost: 0,
            tap: false,
            once: false,
            mana: false,
            counters: 0,
            sacrifice: SacrificeKind::SelfUnit,
            target: TargetKind::None,
            effects: &[EffectDef::Draw(2), EffectDef::Heat(2)],
        }),
        tags: &["sac"],
        ..base_card(
            "ledger_cat",
            "Ledger Cat",
            "📒",
            Color::Truffle,
            CardKind::Creature,
            Some(2),
            Rarity::Uncommon,
            "Sacrifice this cat: Draw 2, +2 Heat",
            "",
        )
    },
    CardDef {
        atk: Some(1),
        hp: Some(4),
        kw: &[Keyword::Defender],
        ability: Some(AbilityDef {
            name: "Lift",
            cost: 1,
            tap: false,
            once: false,
            mana: false,
            counters: 0,
            sacrifice: SacrificeKind::None,
            target: TargetKind::FriendlyCreature,
            effects: &[EffectDef::Buff {
                atk: 0,
                hp: 0,
                kw: &[Keyword::Flying],
                until: BuffDuration::Eot,
            }],
        }),
        tags: &["engine"],
        ..base_card(
            "foam_cat",
            "Foam Cat",
            "🫧",
            Color::Oven,
            CardKind::Creature,
            Some(3),
            Rarity::Uncommon,
            "1 Heat: Give a friendly cat Flying this turn",
            "",
        )
    },
    // --- Enchantments (14 cards) ---
    CardDef {
        static_rules: &[StaticRule::SpellDiscount(1)],
        tags: &["spell"],
        ..base_card(
            "pizza_stone",
            "Pizza Stone",
            "🪨",
            Color::Iron,
            CardKind::Enchant,
            Some(2),
            Rarity::Uncommon,
            "Your first spell each turn costs 1 less",
            "",
        )
    },
    CardDef {
        triggers: &[TriggerDef {
            on: TriggerEvent::Spell,
            target: TriggerTarget::Boss,
            effects: &[EffectDef::Damage(2)],
        }],
        tags: &["spell"],
        ..base_card(
            "heat_lamp",
            "Heat Lamp",
            "💡",
            Color::Marinara,
            CardKind::Enchant,
            Some(3),
            Rarity::Uncommon,
            "Cast a spell: 2 damage to Boss",
            "",
        )
    },
    CardDef {
        triggers: &[TriggerDef {
            on: TriggerEvent::Spell,
            target: TriggerTarget::None,
            effects: &[EffectDef::AddCounter(1)],
        }],
        ability: Some(AbilityDef {
            name: "Cook Up",
            cost: 0,
            tap: false,
            once: false,
            mana: false,
            counters: 4,
            sacrifice: SacrificeKind::None,
            target: TargetKind::None,
            effects: &[EffectDef::Draw(3)],
        }),
        tags: &["spell", "engine"],
        ..base_card(
            "recipe_box",
            "Recipe Box",
            "🗃️",
            Color::Oven,
            CardKind::Enchant,
            Some(3),
            Rarity::Rare,
            "Spell: +1 counter. −4 counters: draw 3",
            "Cards in grease-stained handwriting. Whenever you cast a Spell it gets a counter. Remove 4 counters: draw 3 cards.",
        )
    },
    CardDef {
        triggers: &[TriggerDef {
            on: TriggerEvent::TurnStart,
            target: TriggerTarget::RandomCat,
            effects: &[EffectDef::Buff {
                atk: 1,
                hp: 1,
                kw: &[],
                until: BuffDuration::Permanent,
            }],
        }],
        tags: &["wide"],
        ..base_card(
            "catnip_garden",
            "Catnip Garden",
            "🌱",
            Color::Basil,
            CardKind::Enchant,
            Some(3),
            Rarity::Uncommon,
            "Your turn: a random cat +1/+1 for good",
            "Rolled in by the whole crew. At the start of your turn a random cat of yours gets +1/+1 for good.",
        )
    },
    CardDef {
        triggers: &[TriggerDef {
            on: TriggerEvent::CatEnters,
            target: TriggerTarget::Event,
            effects: &[
                EffectDef::Heal(2),
                EffectDef::Buff {
                    atk: 1,
                    hp: 1,
                    kw: &[],
                    until: BuffDuration::Permanent,
                },
            ],
        }],
        tags: &["wide"],
        ..base_card(
            "warm_welcome",
            "Warm Welcome",
            "🛋️",
            Color::Mozzarella,
            CardKind::Enchant,
            Some(2),
            Rarity::Common,
            "A cat arrives: you heal 2, it gets +1/+1",
            "A seat by the oven for everyone. Whenever a cat arrives you heal 2, and it gets +1/+1 for good.",
        )
    },
    CardDef {
        static_rules: &[StaticRule::TeamAtk(2)],
        tags: &["wide"],
        ..base_card(
            "cat_tree",
            "Cat Tree",
            "🌴",
            Color::Iron,
            CardKind::Enchant,
            Some(4),
            Rarity::Rare,
            "Your cats have +2 attack",
            "Three levels, a hammock and a sisal trunk. Your cats deal 2 more damage.",
        )
    },
    CardDef {
        triggers: &[TriggerDef {
            on: TriggerEvent::Attack,
            target: TriggerTarget::Boss,
            effects: &[EffectDef::Damage(3)],
        }],
        tags: &["wide"],
        ..base_card(
            "sizzling_griddle",
            "Sizzling Griddle",
            "🍳",
            Color::Marinara,
            CardKind::Enchant,
            Some(3),
            Rarity::Rare,
            "Whenever a cat attacks: 3 to the Boss",
            "Everything on it spits. Whenever one of your cats attacks, the Boss takes 3 damage.",
        )
    },
    CardDef {
        static_rules: &[StaticRule::WalkerExtra(1)],
        tags: &["walker"],
        ..base_card(
            "lucky_collar",
            "Lucky Collar",
            "📿",
            Color::Iron,
            CardKind::Enchant,
            Some(4),
            Rarity::Rare,
            "Walkers may use a 2nd loyalty ability each turn",
            "A little bell and a four-leaf clover. Each of your Walker cats may use a second loyalty ability every turn.",
        )
    },
    CardDef {
        ability: Some(AbilityDef {
            name: "Treats",
            cost: 2,
            tap: false,
            once: true,
            mana: false,
            counters: 0,
            sacrifice: SacrificeKind::None,
            target: TargetKind::None,
            effects: &[EffectDef::AddLoyalty(1)],
        }),
        tags: &["walker", "engine"],
        ..base_card(
            "treat_jar",
            "Treat Jar",
            "🫙",
            Color::Iron,
            CardKind::Enchant,
            Some(2),
            Rarity::Uncommon,
            "2 Heat: +1 Loyalty to your Walkers",
            "2 Heat, once per turn: +1 Loyalty to your Walkers.",
        )
    },
    CardDef {
        triggers: &[TriggerDef {
            on: TriggerEvent::Instant,
            target: TriggerTarget::None,
            effects: &[EffectDef::Draw(1)],
        }],
        tags: &["spell"],
        ..base_card(
            "open_kitchen",
            "Open Kitchen",
            "👀",
            Color::Mozzarella,
            CardKind::Enchant,
            Some(4),
            Rarity::Rare,
            "Cast an Instant: Draw 1",
            "",
        )
    },
    CardDef {
        triggers: &[TriggerDef {
            on: TriggerEvent::CatDies,
            target: TriggerTarget::Boss,
            effects: &[EffectDef::Damage(3), EffectDef::Draw(1)],
        }],
        tags: &["sac"],
        ..base_card(
            "wake_of_whiskers",
            "Wake of Whiskers",
            "🕯️",
            Color::Truffle,
            CardKind::Enchant,
            Some(3),
            Rarity::Uncommon,
            "A cat dies: 3 to the Boss, draw 1",
            "They are remembered, loudly. Whenever one of your cats dies, the Boss takes 3 damage and you draw a card.",
        )
    },
    CardDef {
        ability: Some(AbilityDef {
            name: "Offering",
            cost: 0,
            tap: false,
            once: false,
            mana: false,
            counters: 0,
            sacrifice: SacrificeKind::Target,
            target: TargetKind::FriendlyCreature,
            effects: &[EffectDef::Heat(2), EffectDef::Draw(1)],
        }),
        tags: &["sac", "heat"],
        ..base_card(
            "dough_altar",
            "Dough Altar",
            "⛩️",
            Color::Truffle,
            CardKind::Enchant,
            Some(2),
            Rarity::Uncommon,
            "Sacrifice a friendly cat: +2 Heat, draw 1",
            "",
        )
    },
    CardDef {
        triggers: &[TriggerDef {
            on: TriggerEvent::TurnStart,
            target: TriggerTarget::None,
            effects: &[EffectDef::Heat(1)],
        }],
        tags: &["heat"],
        ..base_card(
            "pilot_light",
            "Pilot Light",
            "🕯️",
            Color::Marinara,
            CardKind::Enchant,
            Some(2),
            Rarity::Common,
            "Turn start: +1 Heat",
            "",
        )
    },
    CardDef {
        triggers: &[TriggerDef {
            on: TriggerEvent::TurnStart,
            target: TriggerTarget::None,
            effects: &[EffectDef::AddCounter(1)],
        }],
        ability: Some(AbilityDef {
            name: "Bake Off",
            cost: 0,
            tap: false,
            once: false,
            mana: false,
            counters: 3,
            sacrifice: SacrificeKind::None,
            target: TargetKind::None,
            effects: &[EffectDef::Summon {
                count: 1,
                token: TokenSpec {
                    name: "Sourdough Cat",
                    icon: "🍞",
                    color: Color::Basil,
                    atk: 3,
                    hp: 3,
                    kw: &[],
                    sprite: None,
                    card_id: Some("dough_squire"),
                },
            }],
        }),
        tags: &["wide", "engine"],
        ..base_card(
            "sourdough_culture",
            "Mother Dough",
            "🫕",
            Color::Basil,
            CardKind::Enchant,
            Some(3),
            Rarity::Rare,
            "Your turn: +1 counter. −3 counters: a 3/3 cat",
            "Fed since the first day. Each of your turns it gets a counter. Remove 3 counters: summon a 3/3 Sourdough Cat.",
        )
    },
];

pub const CURSE_DEFS: &[CardDef] = &[
    base_card(
        "burnt_crust",
        "Burnt Crust",
        "🍞",
        Color::Curse,
        CardKind::Curse,
        None,
        Rarity::Common,
        "Unplayable",
        "Pure charcoal. It does nothing but take up room.",
    ),
    CardDef {
        end_turn: Some(CurseEndTurn::Hurt(1)),
        ..base_card(
            "moldy_dough",
            "Moldy Dough",
            "🦠",
            Color::Curse,
            CardKind::Curse,
            None,
            Rarity::Uncommon,
            "Turn end: -1 ❤️",
            "Unplayable. Ending a turn with it in hand costs 1 Chef HP.",
        )
    },
    CardDef {
        end_turn: Some(CurseEndTurn::Hurt(2)),
        ..base_card(
            "grease_fire",
            "Grease Fire",
            "🧯",
            Color::Curse,
            CardKind::Curse,
            Some(1),
            Rarity::Uncommon,
            "Play: put it out",
            "Pay 1 Heat to put it out for this fight. Left in hand, it burns you for 2.",
        )
    },
    CardDef {
        end_turn: Some(CurseEndTurn::Coins(-2)),
        ..base_card(
            "unpaid_invoice",
            "Unpaid Invoice",
            "🧾",
            Color::Curse,
            CardKind::Curse,
            None,
            Rarity::Common,
            "Turn end: -2 🪙",
            "Unplayable. Ending a turn with it in hand costs 2 Dough Coins.",
        )
    },
];

// --- Starter Decks (4 x 16 cards) --------------------------------------------

pub const STARTER_DECKS: &[StarterDeckDef] = &[
    StarterDeckDef {
        id: "woodfired",
        name: "Red Sauce Rush",
        icon: "🔥",
        preview: &["cat_sansa", "classic_pepperoni", "blaze_spell"],
        colors: &[Color::Marinara, Color::Oven],
        desc: "Sansa and the pepperoni crew: hot honey, fast cats and brick-oven burn.",
        cards: &[
            "pantry_red",
            "pantry_red",
            "pantry_red",
            "pantry_red",
            "pantry_blue",
            "pantry_blue",
            "oven_spark_kit",
            "classic_pepperoni",
            "pep_prowler",
            "dough_acrobat",
            "cat_sansa",
            "sriracha_tabby",
            "calzone_bomber",
            "blaze_spell",
            "hot_honey_spell",
            "preheat",
        ],
    },
    StarterDeckDef {
        id: "fortress",
        name: "Cheese Pull",
        icon: "🧀",
        preview: &["cat_arya", "classic_cheese", "greek_salad"],
        colors: &[Color::Mozzarella, Color::Basil],
        desc: "Arya ambushes from the dark; Defenders, Lifelink and a Feta Shield hold the line.",
        cards: &[
            "pantry_white",
            "pantry_white",
            "pantry_white",
            "pantry_white",
            "pantry_green",
            "pantry_green",
            "herb_gardener",
            "crust_sentinel",
            "classic_cheese",
            "cat_arya",
            "mozz_cleric",
            "pesto_panther",
            "sourdough_golem",
            "skillet_shield",
            "greek_salad",
            "breakfast_pizza",
        ],
    },
    StarterDeckDef {
        id: "truffle",
        name: "Smokehouse",
        icon: "🍄",
        preview: &["cat_chichi", "ledger_cat", "dough_altar"],
        colors: &[Color::Truffle, Color::Oven],
        desc: "Chi-Chi, the Ledger Cat and a Dough Altar: spend your cats for Heat and cards, and Curdle a Boss spell.",
        cards: &[
            "pantry_black",
            "pantry_black",
            "pantry_black",
            "pantry_black",
            "pantry_blue",
            "pantry_blue",
            "alley_cat",
            "alley_cat",
            "cat_chichi",
            "ledger_cat",
            "dough_altar",
            "vamp_whiskers",
            "charred_hex",
            "peel_bounce",
            "curdle",
            "pantry_run",
        ],
    },
    StarterDeckDef {
        id: "house",
        name: "Cast Iron House Pie",
        icon: "🍳",
        preview: &["cat_rosa", "sous_chef", "pizza_stone"],
        colors: &[Color::Iron, Color::Marinara, Color::Mozzarella, Color::Basil],
        desc: "Rosa stocks the pantry twice over, the Sous Chef keeps cards coming, and a Pizza Stone makes spells cheap.",
        cards: &[
            "pantry_green",
            "pantry_green",
            "pantry_green",
            "pantry_red",
            "pantry_red",
            "pantry_white",
            "delivery_kitten",
            "cat_rosa",
            "sous_chef",
            "pep_prowler",
            "crust_sentinel",
            "pizza_stone",
            "house_salad",
            "build_your_own",
            "cast_iron_pan",
            "daily_special",
        ],
    },
];

// --- Chef Relics / Jokers (19 relics) ----------------------------------------

pub const RELIC_DEFS: &[RelicDef] = &[
    RelicDef {
        id: "double_skillet",
        name: "Double Skillet",
        icon: "🔥",
        cost: 14,
        rarity: Rarity::Rare,
        desc: "Your first Spell each turn casts TWICE!",
    },
    RelicDef {
        id: "catnip_crown",
        name: "Catnip Crown",
        icon: "👑",
        cost: 12,
        rarity: Rarity::Uncommon,
        desc: "All your friendly cats get +1/+1.",
    },
    RelicDef {
        id: "stretchy_cheese",
        name: "Stretchy Mozz",
        icon: "🧀",
        cost: 10,
        rarity: Rarity::Common,
        desc: "Mozzarella cards heal 2 HP & give a random ally +0/+2.",
    },
    RelicDef {
        id: "hot_honey",
        name: "Hot Honey Jar",
        icon: "🌶️",
        cost: 11,
        rarity: Rarity::Uncommon,
        desc: "Haste & First Strike cats deal +2 combat damage.",
    },
    RelicDef {
        id: "tip_jar",
        name: "Kitchen Tip Jar",
        icon: "🪙",
        cost: 10,
        rarity: Rarity::Common,
        desc: "+2🪙 per enemy slain & interest cap raised to 8🪙.",
    },
    RelicDef {
        id: "sourdough_starter",
        name: "Secret Starter",
        icon: "🍞",
        cost: 13,
        rarity: Rarity::Rare,
        desc: "Start every fight with a Pantry card already stocked (1 Heat).",
    },
    RelicDef {
        id: "burnt_catalyst",
        name: "Burnt Catalyst",
        icon: "⚡",
        cost: 15,
        rarity: Rarity::Rare,
        desc: "Enhanced cards deal ×1.5 combat & spell damage!",
    },
    RelicDef {
        id: "stacked_deck",
        name: "Order Rail",
        icon: "🃏",
        cost: 14,
        rarity: Rarity::Rare,
        desc: "Draw +1 extra card at the start of every turn.",
    },
    RelicDef {
        id: "parmesan_grater",
        name: "Parm Grater",
        icon: "🎯",
        cost: 10,
        rarity: Rarity::Common,
        desc: "Direct attacks on the Boss deal +2 bonus damage.",
    },
    RelicDef {
        id: "truffle_shaver",
        name: "Truffle Shaver",
        icon: "🍄",
        cost: 11,
        rarity: Rarity::Uncommon,
        desc: "Whenever ANY creature dies, deal 2 dmg to the Boss.",
    },
    RelicDef {
        id: "iron_rim",
        name: "Cast Iron Rim",
        icon: "🛡️",
        cost: 10,
        rarity: Rarity::Common,
        desc: "Start every fight with a 0/5 Guard Iron Rim Wall.",
    },
    RelicDef {
        id: "golden_peel",
        name: "Golden Peel",
        icon: "🥇",
        cost: 12,
        rarity: Rarity::Uncommon,
        desc: "Shop prices -2🪙 & +1 free Reroll every shop.",
    },
    RelicDef {
        id: "full_pie",
        name: "Full Pie Combo",
        icon: "🍕",
        cost: 13,
        rarity: Rarity::Uncommon,
        desc: "Your 3rd card in a turn buffs all your cats +2/+1.",
    },
    RelicDef {
        id: "dragons_ember",
        name: "Dragon's Ember",
        icon: "🐉",
        cost: 12,
        rarity: Rarity::Uncommon,
        desc: "End of turn: 1 dmg to foes per Marinara cat.",
    },
    RelicDef {
        id: "litter_mult",
        name: "Litter Box",
        icon: "🐈",
        cost: 14,
        rarity: Rarity::Rare,
        desc: "Summoned cats get +1/+0 per other cat you control.",
    },
    RelicDef {
        id: "garlic_ward",
        name: "Garlic Ward",
        icon: "🧄",
        cost: 9,
        rarity: Rarity::Common,
        desc: "Blocks the first 3 Chef damage each boss turn.",
    },
    RelicDef {
        id: "brick_hearth",
        name: "Brick Hearth",
        icon: "🧱",
        cost: 12,
        rarity: Rarity::Uncommon,
        desc: "All Spells deal +2 bonus damage.",
    },
    RelicDef {
        id: "truffle_oil",
        name: "Truffle Oil",
        icon: "🧪",
        cost: 10,
        rarity: Rarity::Common,
        desc: "Start every fight with a 1/1 Venom Alley Kitten.",
    },
    RelicDef {
        id: "nine_lives",
        name: "Nine Lives",
        icon: "🐱",
        cost: 15,
        rarity: Rarity::Rare,
        desc: "Once per run, survive lethal damage at 6 HP!",
    },
];

// --- Lookup & Helper Functions -----------------------------------------------

pub fn card_def(id: &str) -> Option<&'static CardDef> {
    CARD_DEFS
        .iter()
        .chain(CURSE_DEFS.iter())
        .find(|c| c.id == id)
}

pub fn all_card_defs() -> Vec<&'static CardDef> {
    CARD_DEFS.iter().chain(CURSE_DEFS.iter()).collect()
}

pub fn relic_def(id: &str) -> Option<&'static RelicDef> {
    RELIC_DEFS.iter().find(|r| r.id == id)
}

pub fn starter_deck(id: &str) -> Option<&'static StarterDeckDef> {
    STARTER_DECKS.iter().find(|d| d.id == id)
}

pub fn has_relic(run: &RunState, relic_id: &str) -> bool {
    run.relics.iter().any(|r| r == relic_id)
}

pub fn is_curse(inst: &CardInst) -> bool {
    card_def(&inst.id).is_some_and(|d| d.kind == CardKind::Curse)
}

pub fn is_pantry(inst: &CardInst) -> bool {
    card_def(&inst.id).is_some_and(|d| d.kind == CardKind::Mana)
}

pub fn is_pantry_def(def: &CardDef) -> bool {
    def.kind == CardKind::Mana
}

pub fn is_build_around(def: &CardDef) -> bool {
    def.walker || def.kind == CardKind::Enchant || def.ability.is_some()
}

pub fn instantiate_card(card_id: &str, enhancements: &[EnhancementId]) -> CardInst {
    let def = card_def(card_id).unwrap_or_else(|| panic!("Unknown card: {card_id}"));
    CardInst {
        uid: make_uid("card"),
        id: def.id.to_string(),
        enhancements: enhancements.to_vec(),
        discount: 0,
        extra_kw: Vec::new(),
    }
}

pub fn walker_def_from_unit(walker: &WalkerUnit) -> Option<&'static CardDef> {
    let def = card_def(&walker.card_id)?;
    if def.walker && def.name == walker.name {
        Some(def)
    } else {
        None
    }
}

pub fn walker_def_by_id_name(card_id: &str, name: &str) -> Option<&'static CardDef> {
    let def = card_def(card_id)?;
    if def.walker && def.name == name {
        Some(def)
    } else {
        None
    }
}

pub fn ability_of_unit(u: &Unit) -> Option<AbilityDef> {
    let cid = u.card_id.as_deref()?;
    let def = card_def(cid)?;
    if def.name == u.name {
        def.ability
    } else {
        None
    }
}

pub fn ability_of_enchant(card_id: &str) -> Option<AbilityDef> {
    card_def(card_id).and_then(|d| d.ability)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaticKey {
    SpellDiscount,
    TeamAtk,
    WalkerExtra,
    SpellPower,
    ExtraPantry,
}

pub fn static_sum(run: &RunState, key: StaticKey) -> i32 {
    let Some(c) = run.combat.as_ref() else {
        return 0;
    };
    let mut n = 0;
    for e in &c.enchants {
        if let Some(d) = card_def(&e.card_id) {
            for r in d.static_rules {
                n += match (key, r) {
                    (StaticKey::SpellDiscount, StaticRule::SpellDiscount(v)) => *v,
                    (StaticKey::TeamAtk, StaticRule::TeamAtk(v)) => *v,
                    (StaticKey::WalkerExtra, StaticRule::WalkerExtra(v)) => *v,
                    (StaticKey::SpellPower, StaticRule::SpellPower(v)) => *v,
                    (StaticKey::ExtraPantry, StaticRule::ExtraPantry(v)) => *v,
                    _ => 0,
                };
            }
        }
    }
    for w in &c.walkers {
        if let Some(d) = walker_def_from_unit(w) {
            for r in d.static_rules {
                n += match (key, r) {
                    (StaticKey::SpellDiscount, StaticRule::SpellDiscount(v)) => *v,
                    (StaticKey::TeamAtk, StaticRule::TeamAtk(v)) => *v,
                    (StaticKey::WalkerExtra, StaticRule::WalkerExtra(v)) => *v,
                    (StaticKey::SpellPower, StaticRule::SpellPower(v)) => *v,
                    (StaticKey::ExtraPantry, StaticRule::ExtraPantry(v)) => *v,
                    _ => 0,
                };
            }
        }
    }
    n
}

pub fn card_stats(card_inst: &CardInst, run: Option<&RunState>) -> ComputedCardStats {
    let def = card_def(&card_inst.id).unwrap_or_else(|| panic!("Unknown card: {}", card_inst.id));
    let mut cost = def.cost.map(|c| (c - card_inst.discount).max(0));
    let mut atk = def.atk.unwrap_or(0);
    let mut hp = def.hp.unwrap_or(0);
    let mut kw: Vec<Keyword> = def.kw.to_vec();
    for &k in &card_inst.extra_kw {
        if !kw.contains(&k) {
            kw.push(k);
        }
    }
    let mut spell_bonus = 0;
    let mut holo_mult = 1.0_f64;
    let mut trigger_count = 1;
    let mut coin_on_play = 0;

    for &e in &card_inst.enhancements {
        match e {
            EnhancementId::ExtraCheese => {
                if def.kind == CardKind::Creature {
                    atk += 2;
                    hp += 2;
                } else {
                    spell_bonus += 2;
                }
            }
            EnhancementId::Charred => {
                if def.kind == CardKind::Creature {
                    atk += 2;
                    if !kw.contains(&Keyword::FirstStrike) {
                        kw.push(Keyword::FirstStrike);
                    }
                } else {
                    spell_bonus += 2;
                }
            }
            EnhancementId::Holo => {
                holo_mult *= 1.5;
            }
            EnhancementId::Spicy => {
                trigger_count += 1;
            }
            EnhancementId::Golden => {
                if let Some(c) = cost.as_mut() {
                    *c = (*c - 1).max(0);
                }
                coin_on_play += 2;
            }
            EnhancementId::Winged => {
                if def.kind == CardKind::Creature {
                    if !kw.contains(&Keyword::Flying) {
                        kw.push(Keyword::Flying);
                    }
                    if !kw.contains(&Keyword::Haste) {
                        kw.push(Keyword::Haste);
                    }
                }
            }
            EnhancementId::GhostPepper => {
                if def.kind == CardKind::Creature {
                    if !kw.contains(&Keyword::Deathtouch) {
                        kw.push(Keyword::Deathtouch);
                    }
                    if !kw.contains(&Keyword::Lifelink) {
                        kw.push(Keyword::Lifelink);
                    }
                }
            }
        }
    }

    if let Some(r) = run {
        if def.kind == CardKind::Creature && has_relic(r, "catnip_crown") {
            atk += 1;
            hp += 1;
        }
        if !card_inst.enhancements.is_empty() && has_relic(r, "burnt_catalyst") {
            holo_mult *= 1.5;
        }
        if def.kind == CardKind::Spell && has_relic(r, "brick_hearth") {
            spell_bonus += 2;
        }
        if let Some(c) = r.combat.as_ref() {
            if def.kind == CardKind::Spell {
                spell_bonus += static_sum(r, StaticKey::SpellPower);
                if c.spells_cast_this_turn == 0 {
                    if let Some(cost_val) = cost.as_mut() {
                        *cost_val = (*cost_val - static_sum(r, StaticKey::SpellDiscount)).max(0);
                    }
                }
            }
        }
    }

    ComputedCardStats {
        def,
        cost,
        atk,
        hp,
        kw,
        spell_bonus,
        holo_mult,
        trigger_count,
        coin_on_play,
    }
}

pub fn effective_creature_damage(
    creature: &Unit,
    run: Option<&RunState>,
    target_is_boss: bool,
) -> i32 {
    let on_player_board = run
        .and_then(|r| r.combat.as_ref())
        .is_some_and(|c| c.player_board.iter().any(|u| u.uid == creature.uid));
    effective_creature_damage_with_board(creature, run, target_is_boss, on_player_board)
}

pub fn effective_creature_damage_with_board(
    creature: &Unit,
    run: Option<&RunState>,
    target_is_boss: bool,
    is_owner_board_unit: bool,
) -> i32 {
    let mut dmg = creature.atk.max(0);
    if let Some(r) = run {
        if has_relic(r, "hot_honey")
            && (creature.kw.contains(&Keyword::Haste)
                || creature.kw.contains(&Keyword::FirstStrike))
        {
            dmg += 2;
        }
        if target_is_boss && has_relic(r, "parmesan_grater") {
            dmg += 2;
        }
        if creature.atk > 0 && is_owner_board_unit {
            dmg += static_sum(r, StaticKey::TeamAtk);
        }
    }
    let mult = if creature.holo_mult > 0.0 {
        creature.holo_mult
    } else {
        1.0
    };
    ((dmg as f64) * mult).ceil() as i32
}
