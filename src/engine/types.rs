use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

// --- Engine Constants --------------------------------------------------------

pub const RUN_VERSION: u32 = 6;
pub const STORAGE_KEY: &str = "kds_pizza_cards_run_v1";
pub const MAX_RELICS: usize = 10;
pub const MAX_BOARD: usize = 5;
pub const MAX_HAND: usize = 8;
pub const MAX_ENCHANTS: usize = 4;
pub const MAX_WALKERS: usize = 3;
pub const MAX_HEAT: i32 = 10;
pub const MIN_DECK: usize = 6;
pub const BASE_PLAYER_HP: i32 = 30;
pub const FIGHT_HEAL: i32 = 3;
pub const ELITE_HEAL: i32 = 5;
pub const BOSS_MAXHP_GAIN: i32 = 5;
pub const REST_HEAL: f64 = 0.35;

pub const FLOORS: usize = 11;
pub const LANES: usize = 4;
pub const ROADS: usize = 5;
pub const STRIKES: [i32; 5] = [50, 75, 100, 130, 200];

pub const DUEL_PROTOCOL: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tuning {
    pub opening_hand: usize,
    pub draw_per_turn: usize,
    pub start_heat: i32,
    pub pantry_min: usize,
    pub pantry_max: usize,
}

pub const TUNING: Tuning = Tuning {
    opening_hand: 7,
    draw_per_turn: 1,
    start_heat: 1,
    pantry_min: 3,
    pantry_max: 3,
};

// --- Colors / Ingredient Factions --------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Color {
    Marinara,
    Mozzarella,
    Basil,
    Truffle,
    Oven,
    Iron,
    Curse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorInfo {
    pub id: Color,
    pub name: &'static str,
    pub icon: &'static str,
    pub hex: &'static str,
    pub dark: &'static str,
    pub glow: &'static str,
}

pub const MANA_COLORS: [Color; 5] = [
    Color::Marinara,
    Color::Mozzarella,
    Color::Basil,
    Color::Truffle,
    Color::Oven,
];

pub const ALL_COLORS: [Color; 7] = [
    Color::Marinara,
    Color::Mozzarella,
    Color::Basil,
    Color::Truffle,
    Color::Oven,
    Color::Iron,
    Color::Curse,
];

impl Color {
    pub const fn as_str(self) -> &'static str {
        match self {
            Color::Marinara => "marinara",
            Color::Mozzarella => "mozzarella",
            Color::Basil => "basil",
            Color::Truffle => "truffle",
            Color::Oven => "oven",
            Color::Iron => "iron",
            Color::Curse => "curse",
        }
    }

    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s {
            "marinara" => Some(Color::Marinara),
            "mozzarella" => Some(Color::Mozzarella),
            "basil" => Some(Color::Basil),
            "truffle" => Some(Color::Truffle),
            "oven" => Some(Color::Oven),
            "iron" => Some(Color::Iron),
            "curse" => Some(Color::Curse),
            _ => None,
        }
    }

    pub const fn is_mana_color(self) -> bool {
        matches!(
            self,
            Color::Marinara | Color::Mozzarella | Color::Basil | Color::Truffle | Color::Oven
        )
    }

    pub const fn pantry_card_id(self) -> Option<&'static str> {
        match self {
            Color::Marinara => Some("pantry_red"),
            Color::Mozzarella => Some("pantry_white"),
            Color::Basil => Some("pantry_green"),
            Color::Truffle => Some("pantry_black"),
            Color::Oven => Some("pantry_blue"),
            Color::Iron | Color::Curse => None,
        }
    }

    pub const fn info(self) -> ColorInfo {
        match self {
            Color::Marinara => ColorInfo {
                id: Color::Marinara,
                name: "Marinara",
                icon: "🔥",
                hex: "#e04f3e",
                dark: "#541812",
                glow: "#ff784f",
            },
            Color::Mozzarella => ColorInfo {
                id: Color::Mozzarella,
                name: "Mozzarella",
                icon: "🧀",
                hex: "#eab308",
                dark: "#4a3710",
                glow: "#fde047",
            },
            Color::Basil => ColorInfo {
                id: Color::Basil,
                name: "Basil",
                icon: "🌿",
                hex: "#22c55e",
                dark: "#113c23",
                glow: "#86efac",
            },
            Color::Truffle => ColorInfo {
                id: Color::Truffle,
                name: "Truffle",
                icon: "🍄",
                hex: "#a855f7",
                dark: "#2d1548",
                glow: "#d8b4fe",
            },
            Color::Oven => ColorInfo {
                id: Color::Oven,
                name: "Oven Frost",
                icon: "❄️",
                hex: "#38bdf8",
                dark: "#0f2c47",
                glow: "#7dd3fc",
            },
            Color::Iron => ColorInfo {
                id: Color::Iron,
                name: "Cast Iron",
                icon: "🍳",
                hex: "#94a3b8",
                dark: "#1e2530",
                glow: "#e2e8f0",
            },
            Color::Curse => ColorInfo {
                id: Color::Curse,
                name: "Curse",
                icon: "💀",
                hex: "#7c6a8c",
                dark: "#1c1226",
                glow: "#b48cd4",
            },
        }
    }
}

// --- MTG Keywords ------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Keyword {
    Haste,
    Flying,
    Defender,
    FirstStrike,
    Deathtouch,
    Lifelink,
    Trample,
    Reach,
    Flash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeywordInfo {
    pub id: Keyword,
    pub icon: &'static str,
    pub label: &'static str,
    pub short: &'static str,
    pub tip: &'static str,
}

pub const ALL_KEYWORDS: [Keyword; 9] = [
    Keyword::Haste,
    Keyword::Flying,
    Keyword::Defender,
    Keyword::FirstStrike,
    Keyword::Deathtouch,
    Keyword::Lifelink,
    Keyword::Trample,
    Keyword::Reach,
    Keyword::Flash,
];

impl Keyword {
    pub const fn as_str(self) -> &'static str {
        match self {
            Keyword::Haste => "haste",
            Keyword::Flying => "flying",
            Keyword::Defender => "defender",
            Keyword::FirstStrike => "first_strike",
            Keyword::Deathtouch => "deathtouch",
            Keyword::Lifelink => "lifelink",
            Keyword::Trample => "trample",
            Keyword::Reach => "reach",
            Keyword::Flash => "flash",
        }
    }

    pub const fn info(self) -> KeywordInfo {
        match self {
            Keyword::Haste => KeywordInfo {
                id: Keyword::Haste,
                icon: "⚡",
                label: "Haste",
                short: "Haste",
                tip: "Can attack the turn it is played",
            },
            Keyword::Flying => KeywordInfo {
                id: Keyword::Flying,
                icon: "🪽",
                label: "Flying",
                short: "Fly",
                tip: "Only blocked by Flying or Reach",
            },
            Keyword::Defender => KeywordInfo {
                id: Keyword::Defender,
                icon: "🛡️",
                label: "Defender",
                short: "Guard",
                tip: "Guards the lane; must be attacked first",
            },
            Keyword::FirstStrike => KeywordInfo {
                id: Keyword::FirstStrike,
                icon: "⚔️",
                label: "First Strike",
                short: "1st",
                tip: "Deals combat damage before the defender",
            },
            Keyword::Deathtouch => KeywordInfo {
                id: Keyword::Deathtouch,
                icon: "☠️",
                label: "Deathtouch",
                short: "Venom",
                tip: "Any damage destroys opposing creature",
            },
            Keyword::Lifelink => KeywordInfo {
                id: Keyword::Lifelink,
                icon: "💖",
                label: "Lifelink",
                short: "Drain",
                tip: "Damage dealt heals your Chef HP",
            },
            Keyword::Trample => KeywordInfo {
                id: Keyword::Trample,
                icon: "🦏",
                label: "Trample",
                short: "Tramp",
                tip: "Excess combat damage hits the Boss",
            },
            Keyword::Reach => KeywordInfo {
                id: Keyword::Reach,
                icon: "🎯",
                label: "Reach",
                short: "Reach",
                tip: "Can block Flying creatures",
            },
            Keyword::Flash => KeywordInfo {
                id: Keyword::Flash,
                icon: "✨",
                label: "Flash",
                short: "Flash",
                tip: "Can be cast whenever you have priority, even on the Boss’s turn",
            },
        }
    }
}

// --- Balatro-Style Card Enhancements & Seals ---------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnhancementId {
    ExtraCheese,
    Charred,
    Holo,
    Spicy,
    Golden,
    Winged,
    GhostPepper,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnhancementInfo {
    pub id: EnhancementId,
    pub key: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub badge: &'static str,
    pub desc: &'static str,
}

pub const ALL_ENHANCEMENTS: [EnhancementId; 7] = [
    EnhancementId::ExtraCheese,
    EnhancementId::Charred,
    EnhancementId::Holo,
    EnhancementId::Spicy,
    EnhancementId::Golden,
    EnhancementId::Winged,
    EnhancementId::GhostPepper,
];

impl EnhancementId {
    pub const fn as_str(self) -> &'static str {
        match self {
            EnhancementId::ExtraCheese => "extra_cheese",
            EnhancementId::Charred => "charred",
            EnhancementId::Holo => "holo",
            EnhancementId::Spicy => "spicy",
            EnhancementId::Golden => "golden",
            EnhancementId::Winged => "winged",
            EnhancementId::GhostPepper => "ghost_pepper",
        }
    }

    pub fn from_str_opt(s: &str) -> Option<Self> {
        match s {
            "extra_cheese" => Some(EnhancementId::ExtraCheese),
            "charred" => Some(EnhancementId::Charred),
            "holo" => Some(EnhancementId::Holo),
            "spicy" => Some(EnhancementId::Spicy),
            "golden" => Some(EnhancementId::Golden),
            "winged" => Some(EnhancementId::Winged),
            "ghost_pepper" => Some(EnhancementId::GhostPepper),
            _ => None,
        }
    }

    pub const fn info(self) -> EnhancementInfo {
        match self {
            EnhancementId::ExtraCheese => EnhancementInfo {
                id: EnhancementId::ExtraCheese,
                key: "extra_cheese",
                name: "Extra Cheese",
                icon: "🧀",
                badge: "+2/+2",
                desc: "Creatures gain +2/+2 permanently; Spells gain +2 power.",
            },
            EnhancementId::Charred => EnhancementInfo {
                id: EnhancementId::Charred,
                key: "charred",
                name: "Charred Foil",
                icon: "🔥",
                badge: "Foil",
                desc: "Creatures gain +2 ATK & First Strike; Spells burn Boss for +2.",
            },
            EnhancementId::Holo => EnhancementInfo {
                id: EnhancementId::Holo,
                key: "holo",
                name: "Truffle Holo",
                icon: "✨",
                badge: "×1.5",
                desc: "Prismatic holo! Deals ×1.5 combat and spell damage.",
            },
            EnhancementId::Spicy => EnhancementInfo {
                id: EnhancementId::Spicy,
                key: "spicy",
                name: "Spicy Seal",
                icon: "🌶️",
                badge: "2×",
                desc: "Red Wax Seal! Triggers play/spell/attack effects TWICE.",
            },
            EnhancementId::Golden => EnhancementInfo {
                id: EnhancementId::Golden,
                key: "golden",
                name: "Golden Crust",
                icon: "🪙",
                badge: "-1🔥 +2🪙",
                desc: "Costs 1 less Oven Heat (min 0) and earns +2🪙 when played.",
            },
            EnhancementId::Winged => EnhancementInfo {
                id: EnhancementId::Winged,
                key: "winged",
                name: "Winged Bake",
                icon: "🪽",
                badge: "Winged",
                desc: "Grants Flying & Haste to a creature (Spells draw 1 card).",
            },
            EnhancementId::GhostPepper => EnhancementInfo {
                id: EnhancementId::GhostPepper,
                key: "ghost_pepper",
                name: "Ghost Pepper",
                icon: "☠️",
                badge: "Reaper",
                desc: "Grants Deathtouch & Lifelink (Spells heal 3 HP).",
            },
        }
    }
}

// --- Card & State Enums ------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CardKind {
    Creature,
    Spell,
    Aura,
    Mana,
    Enchant,
    Walker,
    Curse,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TargetKind {
    None,
    FriendlyCreature,
    EnemyCreature,
    AnyEnemy,
    StackSpell,
}

impl TargetKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            TargetKind::None => "none",
            TargetKind::FriendlyCreature => "friendly_creature",
            TargetKind::EnemyCreature => "enemy_creature",
            TargetKind::AnyEnemy => "any_enemy",
            TargetKind::StackSpell => "stack_spell",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunPhase {
    Map,
    Combat,
    Reward,
    Shop,
    Rest,
    Event,
    Treasure,
    Victory,
    Defeat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CombatKind {
    Fight,
    Ambush,
    Elite,
    Boss,
    Duel,
}

impl CombatKind {
    pub const fn tag(self) -> &'static str {
        match self {
            CombatKind::Fight => "Skirmish",
            CombatKind::Ambush => "Ambush",
            CombatKind::Elite => "Elite",
            CombatKind::Boss => "Rival Pizzeria",
            CombatKind::Duel => "Duel",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubPhase {
    Player,
    React,
    Block,
    Boss,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopMode {
    #[default]
    All,
    Key,
    Off,
}

impl StopMode {
    pub const fn allows(self, stop: BossStop) -> bool {
        match self {
            StopMode::All => true,
            StopMode::Key => matches!(stop, BossStop::Spell | BossStop::Damage),
            StopMode::Off => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BossStop {
    Spell,
    Combat,
    Damage,
    End,
}

impl BossStop {
    pub const fn text(self) -> &'static str {
        match self {
            BossStop::Spell => "Boss spell on the stack: respond, or let it resolve",
            BossStop::Combat => "The Boss is about to attack: your priority",
            BossStop::Damage => "Blocks are set, before damage: your priority",
            BossStop::End => "The Boss's end step: your priority",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BossStep {
    Begin,
    Cast,
    Resolve,
    Combat,
    Attackers,
    DamageStop,
    Damage,
    End,
    Cleanup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopType {
    Fight,
    Elite,
    Event,
    Shop,
    Rest,
    Treasure,
    Boss,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StopInfo {
    pub kind: StopType,
    pub name: &'static str,
    pub icon: &'static str,
    pub tip: &'static str,
}

// --- Target Reference (JSON wire-compatible with JS) -------------------------

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TargetRef {
    Boss,
    FriendlyCreature { uid: String },
    EnemyCreature { uid: String },
    Stack { sid: String },
}

// --- Mana Pool (JSON wire-compatible with JS `{ "wild": 1, "marinara": 1 }`) -

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ManaPool(pub BTreeMap<String, i32>);

impl ManaPool {
    pub fn new() -> Self {
        Self(BTreeMap::new())
    }

    pub fn wild_only(amount: i32) -> Self {
        let mut map = BTreeMap::new();
        map.insert("wild".to_string(), amount);
        Self(map)
    }

    pub fn get(&self, key: &str) -> i32 {
        self.0.get(key).copied().unwrap_or(0)
    }

    pub fn set(&mut self, key: &str, val: i32) {
        self.0.insert(key.to_string(), val);
    }

    pub fn add(&mut self, key: &str, delta: i32) {
        let entry = self.0.entry(key.to_string()).or_insert(0);
        *entry += delta;
    }

    pub fn total(&self) -> i32 {
        self.0.values().sum()
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

// --- Card & Effect Definitions (static data descriptors) ---------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BuffDuration {
    Permanent,
    Eot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenSpec {
    pub name: &'static str,
    pub icon: &'static str,
    pub color: Color,
    pub atk: i32,
    pub hp: i32,
    pub kw: &'static [Keyword],
    pub sprite: Option<&'static str>,
    pub card_id: Option<&'static str>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EffectDef {
    Damage(i32),
    CutterDmg { val: i32, coins: i32 },
    Drain(i32),
    AoeAllEnemies(i32),
    DrainAoe(i32),
    Buff { atk: i32, hp: i32, kw: &'static [Keyword], until: BuffDuration },
    BuffSelf { atk: i32, hp: i32, kw: &'static [Keyword], until: BuffDuration },
    GrowSelf { atk: i32, hp: i32 },
    DoubleAtk,
    Summon { count: usize, token: TokenSpec },
    TeamBuffHeal { atk: i32, hp: i32, heal: i32 },
    Draw(usize),
    HealDraw { heal: i32, draw: usize },
    BloodDraw { dmg: i32, draw: usize, heat: i32 },
    BounceDraw,
    FreezeAll,
    TapFoe,
    CloneAlly,
    Ramp { max: i32, now: i32 },
    Heat(i32),
    FetchPantry,
    Toppings { picks: usize },
    Daily,
    Feta(i32),
    Counter,
    DamageBoss(i32),
    AoeMinions(i32),
    DestroyTarget,
    DestroyFoes { count: usize, draw: bool },
    CatsHitBoss,
    TeamBuff { atk: i32, hp: i32, kw: &'static [Keyword], until: BuffDuration },
    UntapBuff { atk: i32, kw: &'static [Keyword] },
    RandomKeyword,
    MegaSelf,
    Bite,
    AoeAtk,
    FreezeTarget { turns: i32 },
    Animate { atk: i32, hp: i32, kw: &'static [Keyword], perm: bool },
    FreezeFoes { turns: i32 },
    Heal(i32),
    AddCounter(i32),
    AddLoyalty(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtbDef {
    DmgBoss(i32),
    Heal(i32),
    Ramp(i32),
    Draw(usize),
    FreezeRandom,
    ReturnDiscard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OnAttackDef {
    GrowSelf { atk: i32, hp: i32 },
    Coins { val: i32 },
    AoeEnemy { val: i32 },
    PingBoss { val: i32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OnKillDef {
    GrowSelf { atk: i32, hp: i32 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SacrificeKind {
    None,
    SelfUnit,
    Target,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AbilityDef {
    pub name: &'static str,
    pub cost: i32,
    pub tap: bool,
    pub once: bool,
    pub mana: bool,
    pub counters: i32,
    pub sacrifice: SacrificeKind,
    pub target: TargetKind,
    pub effects: &'static [EffectDef],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LoyaltyAbilityDef {
    pub name: &'static str,
    pub delta: i32,
    pub target: TargetKind,
    pub effects: &'static [EffectDef],
    pub rule: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaticRule {
    SpellDiscount(i32),
    TeamAtk(i32),
    WalkerExtra(i32),
    SpellPower(i32),
    ExtraPantry(i32),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerEvent {
    Spell,
    Instant,
    TurnStart,
    CatEnters,
    Attack,
    CatDies,
    FoeDies,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TriggerTarget {
    None,
    Boss,
    RandomCat,
    Event,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TriggerDef {
    pub on: TriggerEvent,
    pub target: TriggerTarget,
    pub effects: &'static [EffectDef],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CurseEndTurn {
    Hurt(i32),
    Coins(i32),
}

#[derive(Debug, Clone, Copy)]
pub struct CardDef {
    pub id: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub color: Color,
    pub kind: CardKind,
    pub cost: Option<i32>,
    pub atk: Option<i32>,
    pub hp: Option<i32>,
    pub kw: &'static [Keyword],
    pub instant: bool,
    pub walker: bool,
    pub legendary: bool,
    pub loyalty: Option<i32>,
    pub target: TargetKind,
    pub effects: &'static [EffectDef],
    pub etb: Option<EtbDef>,
    pub on_attack: Option<OnAttackDef>,
    pub on_kill: Option<OnKillDef>,
    pub ability: Option<AbilityDef>,
    pub loyalty_abilities: &'static [LoyaltyAbilityDef],
    pub static_rules: &'static [StaticRule],
    pub triggers: &'static [TriggerDef],
    pub end_turn: Option<CurseEndTurn>,
    pub tags: &'static [&'static str],
    pub rarity: Rarity,
    pub rule: &'static str,
    pub text: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub struct StarterDeckDef {
    pub id: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub preview: &'static [&'static str],
    pub colors: &'static [Color],
    pub desc: &'static str,
    pub cards: &'static [&'static str],
}

#[derive(Debug, Clone, Copy)]
pub struct RelicDef {
    pub id: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub cost: i32,
    pub rarity: Rarity,
    pub desc: &'static str,
}

// --- Acts, Foes, Bosses, Dark Walkers & Events Definitions -------------------

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GritDef {
    pub hp: f64,
    pub elite: f64,
    pub boss: f64,
    pub atk: i32,
    pub health: i32,
    pub spell: i32,
    pub waiting: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MinionSpec {
    pub name: &'static str,
    pub sprite: &'static str,
    pub icon: &'static str,
    pub atk: i32,
    pub hp: i32,
    pub kw: &'static [Keyword],
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BossSpellDef {
    pub name: String,
    #[serde(rename = "type")]
    pub spell_type: BossSpellType,
    pub val: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BossSpellType {
    DmgPlayer,
    DrainPlayer,
    AoeAlly1,
    AoeAlly2,
    DmgStrongestAlly,
    BuffBossBoard,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaticBossSpell {
    pub name: &'static str,
    pub spell_type: BossSpellType,
    pub val: i32,
}

impl StaticBossSpell {
    pub fn to_owned_spell(self) -> BossSpellDef {
        BossSpellDef {
            name: self.name.to_string(),
            spell_type: self.spell_type,
            val: self.val,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Phase2Changes {
    pub passive: &'static str,
    pub turn_start: Option<&'static [&'static str]>,
    pub armor: Option<i32>,
    pub spell: Option<StaticBossSpell>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Phase2Def {
    pub title: &'static str,
    pub line: &'static str,
    pub heal: i32,
    pub arrivals: &'static [MinionSpec],
    pub changes: Phase2Changes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FoeDef {
    pub id: &'static str,
    pub sprite: &'static str,
    pub name: &'static str,
    pub shop: Option<&'static str>,
    pub icon: &'static str,
    pub hp: i32,
    pub tag: &'static str,
    pub passive: &'static str,
    pub turn_start: &'static [&'static str],
    pub on_damaged: Option<&'static str>,
    pub armor: i32,
    pub on_summon_buff: Option<(i32, i32)>,
    pub on_summon_kw: Option<Keyword>,
    pub summon_every: Option<i32>,
    pub spell_every: Option<i32>,
    pub start_minions: &'static [MinionSpec],
    pub minions: &'static [MinionSpec],
    pub spell: Option<StaticBossSpell>,
    pub phase2: Option<Phase2Def>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "t", rename_all = "snake_case")]
pub enum DarkFx {
    Summon {
        #[serde(default = "default_one_usize")]
        count: usize,
        name: String,
        sprite: String,
        icon: String,
        atk: i32,
        hp: i32,
        #[serde(default)]
        kw: Vec<Keyword>,
    },
    HitCats { n: i32 },
    HitRandomCat { n: i32 },
    HitPlayer { n: i32 },
    HeatTax { n: i32 },
    Discard { n: usize },
    FreezeCats { turns: i32 },
    FreezeCat { turns: i32 },
    HitWalkers { n: i32 },
    BuffFoes { n: i32 },
    HealBoss { n: i32 },
    Coins { n: i32 },
}

fn default_one_usize() -> usize {
    1
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DarkAbilitySpec {
    pub name: String,
    pub rule: String,
    pub fx: Vec<DarkFx>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DarkUltSpec {
    pub cost: i32,
    pub name: String,
    pub rule: String,
    pub fx: Vec<DarkFx>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DarkWalkerSpec {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub loyalty: i32,
    pub plus: DarkAbilitySpec,
    pub ult: DarkUltSpec,
}

#[derive(Debug, Clone, Copy)]
pub struct ActDef {
    pub id: &'static str,
    pub name: &'static str,
    pub blurb: &'static str,
    pub grit: GritDef,
    pub dark_ids: &'static [&'static str],
    pub foes: &'static [FoeDef],
    pub boss: FoeDef,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventEffectDef {
    Coins(i32),
    Heal(i32),
    Hurt(i32),
    MaxHp(i32),
    Curse(&'static str),
    Cleanse,
    Relic,
    Card {
        rarity: Option<Rarity>,
        kind: Option<CardKind>,
        enhanced: bool,
    },
    Season { count: usize },
    Pick { action: DeckPickKind, enhancement: Option<EnhancementId> },
    Fight { kind: CombatKind },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GambleOutcomeDef {
    pub text: &'static str,
    pub effects: &'static [EventEffectDef],
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GambleDef {
    pub chance: f64,
    pub win: GambleOutcomeDef,
    pub lose: GambleOutcomeDef,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EventChoiceDef {
    pub id: &'static str,
    pub label: &'static str,
    pub detail: &'static str,
    pub text: &'static str,
    pub cost: i32,
    pub effects: &'static [EventEffectDef],
    pub gamble: Option<GambleDef>,
}

#[derive(Debug, Clone, Copy)]
pub struct EventDef {
    pub id: &'static str,
    pub title: &'static str,
    pub art: &'static str,
    pub text: &'static str,
    pub choices: &'static [EventChoiceDef],
}

// --- Runtime State Structs (all Serialize + Deserialize) ---------------------

fn is_zero_i32(v: &i32) -> bool {
    *v == 0
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardInst {
    pub uid: String,
    pub id: String,
    #[serde(default)]
    pub enhancements: Vec<EnhancementId>,
    #[serde(default, skip_serializing_if = "is_zero_i32")]
    pub discount: i32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_kw: Vec<Keyword>,
}

#[derive(Debug, Clone)]
pub struct ComputedCardStats {
    pub def: &'static CardDef,
    pub cost: Option<i32>,
    pub atk: i32,
    pub hp: i32,
    pub kw: Vec<Keyword>,
    pub spell_bonus: i32,
    pub holo_mult: f64,
    pub trigger_count: i32,
    pub coin_on_play: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EotBuff {
    pub atk: i32,
    pub hp: i32,
    #[serde(default)]
    pub kw: Vec<Keyword>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Unit {
    pub uid: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_uid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sprite: Option<String>,
    pub name: String,
    pub icon: String,
    pub color: Color,
    pub atk: i32,
    pub hp: i32,
    pub max_hp: i32,
    #[serde(default)]
    pub kw: Vec<Keyword>,
    #[serde(default)]
    pub enhancements: Vec<EnhancementId>,
    #[serde(default = "default_holo")]
    pub holo_mult: f64,
    #[serde(default = "default_one_i32")]
    pub trigger_count: i32,
    #[serde(default)]
    pub sick: bool,
    #[serde(default)]
    pub tapped: bool,
    #[serde(default)]
    pub frozen: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_attack: Option<OnAttackDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on_kill: Option<OnKillDef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eot: Option<EotBuff>,
    #[serde(default)]
    pub used_turn: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub walker_uid: Option<String>,
    #[serde(default)]
    pub temp: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dark: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dark_spec: Option<DarkWalkerSpec>,
}

fn default_holo() -> f64 {
    1.0
}

fn default_one_i32() -> i32 {
    1
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WalkerUnit {
    pub uid: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_uid: Option<String>,
    pub card_id: String,
    pub name: String,
    pub icon: String,
    pub color: Color,
    pub loyalty: i32,
    #[serde(default)]
    pub loyalty_uses: i32,
    #[serde(default)]
    pub loyalty_turn: i32,
    #[serde(default = "default_holo")]
    pub holo_mult: f64,
    #[serde(default = "default_true")]
    pub is_walker: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EnchantUnit {
    pub uid: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card_uid: Option<String>,
    pub card_id: String,
    pub name: String,
    pub icon: String,
    pub color: Color,
    #[serde(default)]
    pub counters: i32,
    #[serde(default)]
    pub used_turn: i32,
    #[serde(default = "default_true")]
    pub is_enchant: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StackItem {
    pub sid: String,
    pub owner: String,
    #[serde(rename = "type")]
    pub item_type: String,
    pub name: String,
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub icon: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spell: Option<BossSpellDef>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttackPairing {
    pub attacker_uid: String,
    pub blocker_uid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_uid: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IncomingAttack {
    pub attacker_uid: String,
    pub blocker_uid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub walker_uid: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DarkPlan {
    pub turn: i32,
    pub again: i32,
    pub first: usize,
}

// --- Floating FX & Motion Events (drained by UI) -----------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FxTarget {
    Boss,
    Player,
    Ally,
    Enemy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FxKind {
    Dmg,
    Heal,
    Buff,
    Coin,
    Cast,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "event", rename_all = "snake_case")]
pub enum FxEvent {
    Pop {
        target: FxTarget,
        uid: Option<String>,
        text: String,
        kind: FxKind,
    },
    Cast {
        target: FxTarget,
        uid: Option<String>,
        tint: String,
    },
    Banner {
        title: String,
        subtitle: String,
    },
    Audio {
        cue: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MotionEvent {
    Strike {
        from: String,
        to: String,
    },
    Play {
        card_id: String,
        enh: Vec<EnhancementId>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CombatForecast {
    pub dies: Vec<String>,
    pub boss_damage: i32,
    pub boss_heal: i32,
    pub player_damage: i32,
    pub player_heal: i32,
    pub lethal: bool,
    pub fatal: bool,
}

// --- Combat State ------------------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CombatState {
    pub seq: u32,
    pub kind: CombatKind,
    pub boss_id: String,
    pub boss_sprite: String,
    pub boss_name: String,
    pub boss_icon: String,
    pub boss_tag: String,
    pub boss_passive: String,
    pub boss_hp: i32,
    pub boss_max_hp: i32,
    #[serde(default)]
    pub boss_shield: i32,
    #[serde(default)]
    pub phase2: bool,
    pub turn: i32,
    pub sub_phase: SubPhase,
    pub heat: i32,
    pub max_heat: i32,
    #[serde(default)]
    pub mana: ManaPool,
    #[serde(default)]
    pub heat_tax: i32,
    pub draw_pile: Vec<CardInst>,
    pub hand: Vec<CardInst>,
    pub discard_pile: Vec<CardInst>,
    pub player_board: Vec<Unit>,
    pub boss_board: Vec<Unit>,
    #[serde(default)]
    pub mulligan_used: bool,
    #[serde(default)]
    pub cards_played_this_turn: i32,
    #[serde(default)]
    pub spells_cast_this_turn: i32,
    #[serde(default)]
    pub pantry_dropped: bool,
    #[serde(default)]
    pub pantry_row: Vec<String>,
    #[serde(default)]
    pub pantry_count: i32,
    #[serde(default)]
    pub enchants: Vec<EnchantUnit>,
    #[serde(default)]
    pub walkers: Vec<WalkerUnit>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dark_plan: Option<DarkPlan>,
    #[serde(default)]
    pub dark_casts: usize,
    #[serde(default)]
    pub event_depth: usize,
    #[serde(default = "default_one_i32")]
    pub turn_id: i32,
    #[serde(default)]
    pub shield_left: i32,
    #[serde(default)]
    pub stack: Vec<StackItem>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<BossStop>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boss_step: Option<BossStep>,
    #[serde(default)]
    pub boss_damaged_this_turn: bool,
    #[serde(default)]
    pub garlic_ward_left: i32,
    #[serde(default)]
    pub declared_attackers: Vec<String>,
    #[serde(default)]
    pub declared_targets: BTreeMap<String, String>,
    #[serde(default)]
    pub attack_pairings: Vec<AttackPairing>,
    #[serde(default)]
    pub incoming_attackers: Vec<IncomingAttack>,
    #[serde(default)]
    pub log: Vec<String>,
    // Duel-only bookkeeping
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub duel_cards: BTreeMap<String, CardInst>,
    #[serde(default)]
    pub empty_draw: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bounced_cards: Vec<String>,
    // UI event queues (not persisted in saves, muted during forecasts)
    #[serde(skip)]
    pub fx_events: Vec<FxEvent>,
    #[serde(skip)]
    pub motion_events: Vec<MotionEvent>,
    #[serde(skip)]
    pub fx_muted: bool,
}

impl CombatState {
    pub fn emit_pop(&mut self, target: FxTarget, uid: Option<String>, text: impl Into<String>, kind: FxKind) {
        if !self.fx_muted {
            self.fx_events.push(FxEvent::Pop {
                target,
                uid,
                text: text.into(),
                kind,
            });
        }
    }

    pub fn emit_cast(&mut self, target: FxTarget, uid: Option<String>, tint: impl Into<String>) {
        if !self.fx_muted {
            self.fx_events.push(FxEvent::Cast {
                target,
                uid,
                tint: tint.into(),
            });
        }
    }

    pub fn emit_banner(&mut self, title: impl Into<String>, subtitle: impl Into<String>) {
        if !self.fx_muted {
            self.fx_events.push(FxEvent::Banner {
                title: title.into(),
                subtitle: subtitle.into(),
            });
        }
    }

    pub fn emit_audio(&mut self, cue: impl Into<String>) {
        if !self.fx_muted {
            self.fx_events.push(FxEvent::Audio { cue: cue.into() });
        }
    }

    pub fn emit_strike(&mut self, from: impl Into<String>, to: impl Into<String>) {
        if !self.fx_muted {
            self.motion_events.push(MotionEvent::Strike {
                from: from.into(),
                to: to.into(),
            });
        }
    }

    pub fn emit_play(&mut self, card_id: impl Into<String>, enh: Vec<EnhancementId>) {
        if !self.fx_muted {
            self.motion_events.push(MotionEvent::Play {
                card_id: card_id.into(),
                enh,
            });
        }
    }

    pub fn drain_fx(&mut self) -> (Vec<FxEvent>, Vec<MotionEvent>) {
        (
            std::mem::take(&mut self.fx_events),
            std::mem::take(&mut self.motion_events),
        )
    }
}

// --- Adventure Map, Reward, Shop, Rest, Event, Treasure, Pick States ---------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MapNode {
    pub id: String,
    pub floor: usize,
    pub lane: f64,
    #[serde(rename = "type")]
    pub node_type: StopType,
    pub next: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActMap {
    pub nodes: Vec<MapNode>,
    pub boss: MapNode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActClear {
    pub act: usize,
    pub boss: String,
    pub hp: i32,
    pub damage: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RewardCardChoice {
    pub uid: String,
    pub card_id: String,
    #[serde(default)]
    pub enhancements: Vec<EnhancementId>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RewardState {
    pub kind: CombatKind,
    pub foe_name: String,
    pub foe_sprite: String,
    pub base: i32,
    pub interest: i32,
    pub coins: i32,
    pub healed: i32,
    pub relic: Option<String>,
    pub relic_coins: i32,
    pub relic_choices: Option<Vec<String>>,
    pub relic_taken: Option<String>,
    pub cards: Vec<RewardCardChoice>,
    pub card_taken: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShopRelicSlot {
    pub id: String,
    pub cost: i32,
    pub sold: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShopCardSlot {
    pub uid: String,
    pub card_id: String,
    #[serde(default)]
    pub enhancements: Vec<EnhancementId>,
    pub cost: i32,
    pub sold: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShopPackSlot {
    pub id: String,
    pub name: String,
    pub sub: String,
    pub icon: String,
    pub cost: i32,
    pub bought: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum OpenPackState {
    Topping { choices: Vec<RewardCardChoice> },
    Recipe { choices: Vec<EnhancementId> },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShopState {
    pub reroll_cost: i32,
    pub relics: Vec<ShopRelicSlot>,
    pub cards: Vec<ShopCardSlot>,
    pub packs: Vec<ShopPackSlot>,
    pub trim_cost: i32,
    pub trim_used: bool,
    pub clone_cost: i32,
    pub clone_used: bool,
    pub heal_cost: i32,
    pub heal_used: bool,
    pub open_pack: Option<OpenPackState>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RestState {
    pub done: bool,
    pub seasoning: EnhancementId,
    pub result: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventOutcomeState {
    pub text: String,
    pub gains: Vec<String>,
    pub won: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EventState {
    pub id: String,
    pub result: Option<EventOutcomeState>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TreasureState {
    pub relic: Option<String>,
    pub coins: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeckPickKind {
    Enhance,
    Trim,
    Clone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeckPickSource {
    Shop,
    Rest,
    Event,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeckPickState {
    #[serde(rename = "type")]
    pub kind: DeckPickKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enhancement_id: Option<EnhancementId>,
    pub source: DeckPickSource,
}

// --- Top-Level Run State -----------------------------------------------------

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RunState {
    pub version: u32,
    pub run_id: String,
    pub starter_id: String,
    pub deck_name: String,
    pub phase: RunPhase,
    pub act_index: usize,
    pub map: Option<ActMap>,
    pub node_id: Option<String>,
    #[serde(default)]
    pub path: Vec<String>,
    pub player_hp: i32,
    pub player_max_hp: i32,
    pub coins: i32,
    #[serde(default)]
    pub free_rerolls: i32,
    #[serde(default)]
    pub relics: Vec<String>,
    #[serde(default)]
    pub nine_lives_used: bool,
    pub deck: Vec<CardInst>,
    #[serde(default)]
    pub max_hit: i32,
    #[serde(default)]
    pub fight_seq: u32,
    #[serde(default)]
    pub fights_won: u32,
    #[serde(default)]
    pub bosses_defeated: Vec<String>,
    #[serde(default)]
    pub elites_defeated: Vec<String>,
    #[serde(default)]
    pub act_clears: Vec<ActClear>,
    #[serde(default)]
    pub seen: Vec<String>,
    #[serde(default)]
    pub reported: bool,
    #[serde(default)]
    pub carried_over: bool,
    #[serde(default)]
    pub stop_mode: StopMode,
    pub combat: Option<CombatState>,
    pub shop: Option<ShopState>,
    pub reward: Option<RewardState>,
    pub rest: Option<RestState>,
    pub event: Option<EventState>,
    pub treasure: Option<TreasureState>,
    pub pick: Option<DeckPickState>,
}

// --- Action Result Types -----------------------------------------------------

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayCardResult {
    pub ok: bool,
    pub reason: Option<String>,
    pub pantry: bool,
    pub enchant: bool,
    pub walker: bool,
}

impl PlayCardResult {
    pub fn ok() -> Self {
        Self {
            ok: true,
            reason: None,
            pantry: false,
            enchant: false,
            walker: false,
        }
    }

    pub fn err(reason: impl Into<String>) -> Self {
        Self {
            ok: false,
            reason: Some(reason.into()),
            pantry: false,
            enchant: false,
            walker: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SimpleResult {
    pub ok: bool,
    pub reason: Option<String>,
}

impl SimpleResult {
    pub fn ok() -> Self {
        Self {
            ok: true,
            reason: None,
        }
    }

    pub fn err(reason: impl Into<String>) -> Self {
        Self {
            ok: false,
            reason: Some(reason.into()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitResult {
    pub ok: bool,
    pub reason: Option<String>,
    pub resolved: bool,
    pub blockers: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TravelResult {
    pub ok: bool,
    pub reason: Option<String>,
    pub stop_type: Option<StopType>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RewardCardResult {
    pub ok: bool,
    pub left: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventChoiceResult {
    pub ok: bool,
    pub reason: Option<String>,
    pub fight: bool,
    pub won: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeckActionResult {
    pub ok: bool,
    pub reason: Option<String>,
    pub message: Option<String>,
}

/// A deferred spell queued onto the duel stack when `play_card_duel` is used.
#[derive(Debug, Clone)]
pub struct DeferredSpell {
    pub card: CardInst,
    pub stats: ComputedCardStats,
    pub target: Option<TargetRef>,
}
