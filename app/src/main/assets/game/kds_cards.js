// Magic Pizza Cats is a roguelike deck-builder. Keep the battle rules independent of the UI.
(() => {
  'use strict';

  const Road = window.KdsCardsActs;
  const { ACTS, EVENTS, STOPS, STRIKES, FLOORS } = Road;

  const RUN_VERSION = 6; // 1 was the five-bout gauntlet, 2 grew Heat every turn, 4 had Walkers as creatures; upgradeRun() carries those over
  const STORAGE_KEY = 'kds_pizza_cards_run_v1';
  const MAX_RELICS = 10;
  const MAX_BOARD = 5;
  const MAX_HAND = 8;
  const MAX_ENCHANTS = 4;
  const MAX_WALKERS = 3;
  const MAX_HEAT = 10;
  const MIN_DECK = 6;
  const BASE_PLAYER_HP = 30;
  const FIGHT_HEAL = 3;
  const ELITE_HEAL = 5;
  const BOSS_MAXHP_GAIN = 5;
  const REST_HEAL = 0.35;
  const KIND_TAG = { fight: 'Skirmish', ambush: 'Ambush', elite: 'Elite', boss: 'Rival Pizzeria' };

  // --- Colors / Ingredient Factions ------------------------------------------
  const COLORS = {
    marinara: { name: 'Marinara', icon: '🔥', hex: '#e04f3e', dark: '#541812', glow: '#ff784f' },
    mozzarella: { name: 'Mozzarella', icon: '🧀', hex: '#eab308', dark: '#4a3710', glow: '#fde047' },
    basil: { name: 'Basil', icon: '🌿', hex: '#22c55e', dark: '#113c23', glow: '#86efac' },
    truffle: { name: 'Truffle', icon: '🍄', hex: '#a855f7', dark: '#2d1548', glow: '#d8b4fe' },
    oven: { name: 'Oven Frost', icon: '❄️', hex: '#38bdf8', dark: '#0f2c47', glow: '#7dd3fc' },
    iron: { name: 'Cast Iron', icon: '🍳', hex: '#94a3b8', dark: '#1e2530', glow: '#e2e8f0' },
    curse: { name: 'Curse', icon: '💀', hex: '#7c6a8c', dark: '#1c1226', glow: '#b48cd4' },
  };

  // --- MTG Keywords ----------------------------------------------------------
  const KEYWORDS = {
    haste: { icon: '⚡', label: 'Haste', short: 'Haste', tip: 'Can attack the turn it is played' },
    flying: { icon: '🪽', label: 'Flying', short: 'Fly', tip: 'Only blocked by Flying or Reach' },
    defender: { icon: '🛡️', label: 'Defender', short: 'Guard', tip: 'Guards the lane; must be attacked first' },
    first_strike: { icon: '⚔️', label: 'First Strike', short: '1st', tip: 'Deals combat damage before the defender' },
    deathtouch: { icon: '☠️', label: 'Deathtouch', short: 'Venom', tip: 'Any damage destroys opposing creature' },
    lifelink: { icon: '💖', label: 'Lifelink', short: 'Drain', tip: 'Damage dealt heals your Chef HP' },
    trample: { icon: '🦏', label: 'Trample', short: 'Tramp', tip: 'Excess combat damage hits the Boss' },
    reach: { icon: '🎯', label: 'Reach', short: 'Reach', tip: 'Can block Flying creatures' },
    flash: { icon: '✨', label: 'Flash', short: 'Flash', tip: 'Can be cast whenever you have priority, even on the Boss’s turn' },
  };

  // --- Balatro-Style Card Enhancements & Seals -------------------------------
  const ENHANCEMENTS = {
    extra_cheese: {
      id: 'extra_cheese', name: 'Extra Cheese', icon: '🧀', badge: '+2/+2',
      desc: 'Creatures gain +2/+2 permanently; Spells gain +2 power.',
    },
    charred: {
      id: 'charred', name: 'Charred Foil', icon: '🔥', badge: 'Foil',
      desc: 'Creatures gain +2 ATK & First Strike; Spells burn Boss for +2.',
    },
    holo: {
      id: 'holo', name: 'Truffle Holo', icon: '✨', badge: '×1.5',
      desc: 'Prismatic holo! Deals ×1.5 combat and spell damage.',
    },
    spicy: {
      id: 'spicy', name: 'Spicy Seal', icon: '🌶️', badge: '2×',
      desc: 'Red Wax Seal! Triggers play/spell/attack effects TWICE.',
    },
    golden: {
      id: 'golden', name: 'Golden Crust', icon: '🪙', badge: '-1🔥 +2🪙',
      desc: 'Costs 1 less Oven Heat (min 0) and earns +2🪙 when played.',
    },
    winged: {
      id: 'winged', name: 'Winged Bake', icon: '🪽', badge: 'Winged',
      desc: 'Grants Flying & Haste to a creature (Spells draw 1 card).',
    },
    ghost_pepper: {
      id: 'ghost_pepper', name: 'Ghost Pepper', icon: '☠️', badge: 'Reaper',
      desc: 'Grants Deathtouch & Lifelink (Spells heal 3 HP).',
    },
  };
  const ENHANCEMENT_LIST = Object.values(ENHANCEMENTS);

  // --- Card Catalog (~40 Cast Iron Pizza + Cat MTG Cards) --------------------
  // `rule` is ultra-concise card-face rule text (empty if keywords say it all);
  // `text` is full flavor + detail shown in the inspect tooltip.
  const CARD_DEFS = [
    // --- Marinara (Red) ---
    { id: 'pep_prowler', name: 'Pep Prowler', icon: '🐱', color: 'marinara', kind: 'creature', cost: 2, atk: 3, hp: 2, kw: ['haste'], rarity: 'common', rule: '', text: 'Fast alley tabby chasing sizzling pepperoni.' },
    { id: 'sriracha_tabby', name: 'Sriracha Tabby', icon: '🌶️', color: 'marinara', kind: 'creature', cost: 3, atk: 4, hp: 2, kw: ['first_strike'], rarity: 'common', rule: '', text: 'Twin chili blades strike before foes blink.' },
    { id: 'calzone_bomber', name: 'Calzone Bomber', icon: '🥟', color: 'marinara', kind: 'creature', cost: 4, atk: 4, hp: 3, kw: [], etb: { type: 'dmg_boss', val: 3 }, rarity: 'uncommon', rule: 'Play: 3 dmg to Boss', text: 'Play: Hurls a molten calzone for 3 dmg to the Boss.' },
    { id: 'oven_spark_kit', name: 'Ember Kitten', icon: '🔥', color: 'marinara', kind: 'creature', cost: 1, atk: 2, hp: 1, kw: ['haste'], rarity: 'common', rule: '', text: 'Tiny fiery spark straight out of the brick oven.' },
    { id: 'woodfired_drake', name: 'Oven Catdragon', icon: '🐉', color: 'marinara', kind: 'creature', cost: 5, atk: 5, hp: 4, kw: ['flying'], onAttack: { type: 'aoe_enemy', val: 2 }, rarity: 'rare', rule: 'Attack: 2 dmg all foes', text: 'Attack: Breathes 2 fire damage across all enemy minions.' },
    { id: 'blaze_spell', name: 'Brick Blaze', icon: '💥', color: 'marinara', kind: 'spell', instant: true, target: 'any_enemy', cost: 2, effect: { type: 'damage', val: 4 }, rarity: 'common', rule: '4 dmg to any target', text: 'Deal 4 fire damage to any enemy minion or the Boss.' },
    { id: 'hot_honey_spell', name: 'Hot Honey', icon: '🍯', color: 'marinara', kind: 'spell', instant: true, target: 'friendly_creature', cost: 1, effect: { type: 'buff', atk: 3, hp: 0, kw: ['first_strike'] }, rarity: 'common', rule: '+3/+0 & 1st Strike', text: 'Give a friendly cat +3/+0 and First Strike.' },
    { id: 'flash_bake', name: '500°F Bake', icon: '🌋', color: 'marinara', kind: 'spell', target: 'none', cost: 4, effect: { type: 'aoe_all_enemies', val: 3 }, rarity: 'rare', rule: '3 dmg to ALL enemies', text: 'Deal 3 damage to the Boss and every enemy minion.' },

    // --- Mozzarella (White) ---
    { id: 'crust_sentinel', name: 'Crust Sentinel', icon: '🛡️', color: 'mozzarella', kind: 'creature', cost: 2, atk: 1, hp: 5, kw: ['defender'], rarity: 'common', rule: '', text: 'Braided deep-dish crust shield holds the front line.' },
    { id: 'mozz_cleric', name: 'Mozz Cleric', icon: '🐱', color: 'mozzarella', kind: 'creature', cost: 3, atk: 2, hp: 4, kw: ['lifelink'], etb: { type: 'heal', val: 3 }, rarity: 'common', rule: 'Play: Heal +3 ❤️', text: 'Play: Restore 3 Chef HP immediately.' },
    { id: 'parm_paladin', name: 'Parm Paladin', icon: '⚔️', color: 'mozzarella', kind: 'creature', cost: 4, atk: 4, hp: 5, kw: ['defender', 'first_strike'], rarity: 'uncommon', rule: '', text: 'Aged 24 months in golden armor.' },
    { id: 'dough_squire', name: 'Dough Squire', icon: '🐾', color: 'mozzarella', kind: 'creature', cost: 1, atk: 1, hp: 3, kw: ['lifelink'], rarity: 'common', rule: '', text: 'Kneads warm dough to mend your Chef HP.' },
    { id: 'kitten_barracks', name: 'Kitten Squad', icon: '🏰', color: 'mozzarella', kind: 'spell', target: 'none', cost: 3, effect: { type: 'summon', count: 2, token: { name: 'Pie Kitten', icon: '🐱', color: 'mozzarella', atk: 2, hp: 1, kw: ['haste'], sprite: 'kitten_slice' } }, rarity: 'uncommon', rule: 'Summon two 2/1 Cats', text: 'Summon two 2/1 Haste Pie Kittens onto the skillet.' },
    { id: 'skillet_shield', name: 'Skillet Guard', icon: '🍳', color: 'mozzarella', kind: 'spell', instant: true, target: 'friendly_creature', cost: 1, effect: { type: 'buff', atk: 1, hp: 4, kw: ['defender'] }, rarity: 'common', rule: '+1/+4 & Guard', text: 'Give a friendly cat +1/+4 and Defender.' },
    { id: 'basil_blessing', name: 'Cheese Mantle', icon: '✨', color: 'mozzarella', kind: 'aura', target: 'friendly_creature', cost: 2, effect: { type: 'buff', atk: 2, hp: 3, kw: ['lifelink'] }, rarity: 'uncommon', rule: '+2/+3 & Lifelink', text: 'Equip a cat with +2/+3 and Lifelink.' },
    { id: 'grand_feast', name: 'Cast Iron Feast', icon: '🍕', color: 'mozzarella', kind: 'spell', target: 'none', cost: 4, effect: { type: 'team_buff_heal', atk: 2, hp: 2, heal: 4 }, rarity: 'rare', rule: 'Team +2/+2 & Heal 4', text: 'Give all friendly cats +2/+2 and heal 4 Chef HP.' },

    // --- Basil (Green) ---
    { id: 'herb_gardener', name: 'Basil Druid', icon: '🌱', color: 'basil', kind: 'creature', cost: 2, atk: 1, hp: 3, kw: [], etb: { type: 'ramp', val: 1 }, rarity: 'common', rule: 'Play: +1 Max 🔥', text: 'Play: Gain +1 Max Oven Heat for the rest of this fight.' },
    { id: 'pesto_panther', name: 'Pesto Panther', icon: '🐆', color: 'basil', kind: 'creature', cost: 3, atk: 4, hp: 3, kw: ['reach'], rarity: 'common', rule: '', text: 'Leaps high to swat airborne attackers out of the sky.' },
    { id: 'olive_stalker', name: 'Olive Stalker', icon: '🫒', color: 'basil', kind: 'creature', cost: 3, atk: 3, hp: 4, kw: [], onAttack: { type: 'grow_self', atk: 1, hp: 1 }, rarity: 'uncommon', rule: 'Attack: +1/+1', text: 'Whenever this cat attacks, it gains +1/+1.' },
    { id: 'sourdough_golem', name: 'Dough Golem', icon: '🍞', color: 'basil', kind: 'creature', cost: 4, atk: 5, hp: 5, kw: ['trample'], rarity: 'uncommon', rule: '', text: 'Rises straight over blockers to crush the Boss.' },
    { id: 'giant_doughball', name: 'Titan Doughcat', icon: '🦁', color: 'basil', kind: 'creature', cost: 6, atk: 7, hp: 7, kw: ['trample', 'reach'], rarity: 'rare', rule: '', text: 'Overproofed colossus that shakes the entire kitchen.' },
    { id: 'extra_proofing', name: 'Double Proof', icon: '📈', color: 'basil', kind: 'spell', target: 'friendly_creature', cost: 2, effect: { type: 'double_atk' }, rarity: 'rare', rule: '2× ATK & Trample', text: 'Double a friendly cat’s ATK and grant +0/+2 & Trample.' },
    { id: 'fresh_oregano', name: 'Wild Oregano', icon: '🌿', color: 'basil', kind: 'spell', instant: true, target: 'friendly_creature', cost: 2, effect: { type: 'buff', atk: 2, hp: 2, kw: ['trample'] }, rarity: 'common', rule: '+2/+2 & Trample', text: 'Give a friendly cat +2/+2 and Trample.' },

    // --- Truffle (Black) ---
    { id: 'alley_cat', name: 'Alley Vipercat', icon: '🐈‍⬛', color: 'truffle', kind: 'creature', cost: 2, atk: 2, hp: 1, kw: ['deathtouch'], rarity: 'common', rule: '', text: 'One venomous scratch fells even the biggest monster.' },
    { id: 'vamp_whiskers', name: 'Count Whiskers', icon: '🦇', color: 'truffle', kind: 'creature', cost: 3, atk: 3, hp: 3, kw: ['lifelink'], onKill: { type: 'grow_self', atk: 2, hp: 1 }, rarity: 'uncommon', rule: 'Slay: +2/+1', text: 'Gains +2/+1 whenever it slays an enemy minion.' },
    { id: 'truffle_assassin', name: 'Truffle Blade', icon: '🗡️', color: 'truffle', kind: 'creature', cost: 3, atk: 2, hp: 2, kw: ['deathtouch', 'first_strike'], rarity: 'rare', rule: '', text: 'First Strike + Deathtouch: untouchable in combat.' },
    { id: 'ash_necro', name: 'Ash Necrocat', icon: '💀', color: 'truffle', kind: 'creature', cost: 4, atk: 3, hp: 4, kw: [], etb: { type: 'return_discard' }, rarity: 'rare', rule: 'Play: Revive Golden', text: 'Play: Return a random card from Discard to hand as Golden!' },
    { id: 'charred_hex', name: 'Charred Hex', icon: '🔮', color: 'truffle', kind: 'spell', instant: true, target: 'any_enemy', cost: 2, effect: { type: 'drain', val: 3 }, rarity: 'common', rule: 'Drain 3 HP', text: 'Deal 3 dmg to any enemy or Boss and heal 3 Chef HP.' },
    { id: 'oven_ash_nova', name: 'Ash Eclipse', icon: '🌑', color: 'truffle', kind: 'spell', target: 'none', cost: 4, effect: { type: 'drain_aoe', val: 2 }, rarity: 'uncommon', rule: '2 dmg all + Drain', text: 'Deal 2 dmg to all enemies & Boss; heal 1 HP per hit.' },
    { id: 'midnight_snack', name: 'Midnight Slice', icon: '🍖', color: 'truffle', kind: 'spell', instant: true, target: 'none', cost: 1, effect: { type: 'blood_draw', dmg: 2, draw: 2, heat: 1 }, rarity: 'uncommon', rule: '-2❤️: Draw 2 & +1🔥', text: 'Pay 2 HP: Draw 2 cards and gain +1 Oven Heat now.' },

    // --- Oven Frost (Blue) ---
    { id: 'dough_acrobat', name: 'Sky Doughcat', icon: '🪁', color: 'oven', kind: 'creature', cost: 2, atk: 2, hp: 2, kw: ['flying'], rarity: 'common', rule: '', text: 'Surfs high above blockers on a spinning pizza crust.' },
    { id: 'freezer_lynx', name: 'Frost Lynx', icon: '❄️', color: 'oven', kind: 'creature', cost: 3, atk: 2, hp: 4, kw: ['flying'], etb: { type: 'freeze_random' }, rarity: 'uncommon', rule: 'Play: Freeze foe', text: 'Play: Freeze a random enemy minion for 1 turn.' },
    { id: 'sphinx_chef', name: 'Oracle Sphinx', icon: '🦉', color: 'oven', kind: 'creature', cost: 5, atk: 4, hp: 5, kw: ['flying'], etb: { type: 'draw', val: 2 }, rarity: 'rare', rule: 'Play: Draw 2', text: 'Play: Draw 2 cards from your deck.' },
    { id: 'recipe_scroll', name: 'Secret Recipe', icon: '📜', color: 'oven', kind: 'spell', target: 'none', cost: 2, effect: { type: 'draw', val: 3 }, rarity: 'common', rule: 'Draw 3 cards', text: 'Unfurl the ancient dough scroll and draw 3 cards.' },
    { id: 'peel_bounce', name: 'Peel Flick', icon: '💨', color: 'oven', kind: 'spell', instant: true, target: 'enemy_creature', cost: 1, effect: { type: 'bounce_draw' }, rarity: 'common', rule: 'Unsummon + Draw 1', text: 'Flick an enemy minion off the pan and draw 1 card.' },
    { id: 'deep_chill', name: 'Flash Freeze', icon: '🧊', color: 'oven', kind: 'spell', instant: true, target: 'none', cost: 2, effect: { type: 'freeze_all' }, rarity: 'uncommon', rule: 'Freeze ALL + Draw 1', text: 'Freeze every enemy minion for 1 turn and draw 1 card.' },
    { id: 'twin_slice', name: 'Mirror Slice', icon: '🪞', color: 'oven', kind: 'spell', target: 'friendly_creature', cost: 3, effect: { type: 'clone_ally' }, rarity: 'rare', rule: 'Summon twin copy', text: 'Summon an exact copy of target friendly cat.' },

    // --- Cast Iron (Colorless) ---
    { id: 'delivery_kitten', name: 'Courier Kitty', icon: '🛵', color: 'iron', kind: 'creature', cost: 1, atk: 1, hp: 2, kw: ['haste'], onAttack: { type: 'coins', val: 2 }, rarity: 'common', rule: 'Attack: +2🪙', text: 'Attack: Collects a +2 Dough Coin tip!' },
    { id: 'garlic_wall', name: 'Knot Bastion', icon: '🥨', color: 'iron', kind: 'creature', cost: 1, atk: 0, hp: 4, kw: ['defender'], etb: { type: 'draw', val: 1 }, rarity: 'common', rule: 'Play: Draw 1', text: 'Play: Draw 1 card while guarding the lane.' },
    { id: 'cast_iron_pan', name: 'Iron Skillet', icon: '🍳', color: 'iron', kind: 'aura', target: 'friendly_creature', cost: 2, effect: { type: 'buff', atk: 2, hp: 2, kw: ['first_strike'] }, rarity: 'uncommon', rule: '+2/+2 & 1st Strike', text: 'Equip a cat with a heavy skillet (+2/+2 & First Strike).' },
    { id: 'golden_cutter', name: 'Gold Cutter', icon: '⚙️', color: 'iron', kind: 'spell', target: 'any_enemy', cost: 3, effect: { type: 'cutter_dmg', val: 4, coins: 3 }, rarity: 'uncommon', rule: '4 dmg & +3🪙', text: 'Deal 4 damage to any target and mint +3 Dough Coins.' },

    // --- The Pantry: free cards that raise your Oven Heat ---------------------------
    // Heat no longer grows by itself. Once a turn you may stock one Pantry card:
    // +1 maximum Heat (and +1 to spend right now). It stays on the shelf for the fight.
    { id: 'pantry_red', name: 'House Tomato Sauce', icon: '🍅', color: 'marinara', kind: 'mana', cost: 0, rarity: 'common', rule: '+1 🔥', text: 'Your one Heat boost a turn: +1 Maximum Oven Heat, and +1 Heat to spend now. Exiled for the rest of the fight.' },
    { id: 'pantry_white', name: 'Cheese Blend', icon: '🧀', color: 'mozzarella', kind: 'mana', cost: 0, rarity: 'common', rule: '+1 🔥', text: 'Your one Heat boost a turn: +1 Maximum Oven Heat, and +1 Heat to spend now. Exiled for the rest of the fight.' },
    { id: 'pantry_green', name: 'Fresh Basil', icon: '🌿', color: 'basil', kind: 'mana', cost: 0, rarity: 'common', rule: '+1 🔥', text: 'Your one Heat boost a turn: +1 Maximum Oven Heat, and +1 Heat to spend now. Exiled for the rest of the fight.' },
    { id: 'pantry_black', name: 'Smoked Bacon', icon: '🥓', color: 'truffle', kind: 'mana', cost: 0, rarity: 'common', rule: '+1 🔥', text: 'Your one Heat boost a turn: +1 Maximum Oven Heat, and +1 Heat to spend now. Exiled for the rest of the fight.' },
    { id: 'pantry_blue', name: 'Garlic Cream Sauce', icon: '🧄', color: 'oven', kind: 'mana', cost: 0, rarity: 'common', rule: '+1 🔥', text: 'Your one Heat boost a turn: +1 Maximum Oven Heat, and +1 Heat to spend now. Exiled for the rest of the fight.' },

    // --- Accelerants: paid cards that outrun the one-Pantry-a-turn limit -------------
    { id: 'preheat', name: 'Preheat the Oven', icon: '🌡️', color: 'marinara', kind: 'spell', target: 'none', cost: 1, effect: { type: 'ramp', max: 2, now: 2 }, rarity: 'uncommon', rule: '+2 max 🔥', text: 'Crank the dial: +2 Maximum Oven Heat, and +2 Heat to spend right now.' },
    { id: 'second_oven', name: 'Second Oven', icon: '🧱', color: 'iron', kind: 'spell', target: 'none', cost: 3, effect: { type: 'ramp', max: 3, now: 3 }, rarity: 'rare', rule: '+3 max 🔥', text: 'Light a second oven: +3 Maximum Oven Heat, and +3 Heat to spend right now.' },
    { id: 'pantry_run', name: 'Pantry Run', icon: '🧺', color: 'basil', kind: 'spell', target: 'none', cost: 1, effect: { type: 'fetch_pantry' }, rarity: 'common', rule: 'Fetch a Pantry card', text: 'Dash to the walk-in and put a Pantry card from your deck into your hand.' },

    // --- The house cats: Walkers. Legendary permanents (not creatures) modelled on Magic's
    // planeswalkers: they come down with Loyalty, may use ONE loyalty ability a turn in your own
    // main phase (+ adds Loyalty, − spends it), can be attacked by the Boss's minions, and are
    // spent when the Loyalty runs out. A few can animate: become a creature for a turn, or
    // for good, which is the price of an ultimate.
    { id: 'cat_raven', name: 'Raven', icon: '🐈‍⬛', color: 'oven', kind: 'walker', walker: true, legendary: true, cost: 5, loyalty: 4,
      loyaltyAbilities: [
        { name: 'Peck', delta: 1, target: 'any_enemy', effect: { type: 'damage', val: 1 }, rule: '1 damage to any foe' },
        { name: 'Scavenge', delta: -2, target: 'none', effect: { type: 'draw', val: 2 }, rule: 'Draw 2 cards' },
        { name: 'Murder of One', delta: -7, target: 'none', effect: [{ type: 'damage_boss', val: 10 }, { type: 'aoe_minions', val: 4 }], rule: '10 damage to the Boss, 4 to every minion' },
      ],
      tags: ['walker'], rarity: 'rare', rule: '+1 Peck · −2 Draw 2 · −7 Murder', text: 'The Raven pizza: ranch, roast chicken, bacon and dill. A fluffy tuxedo who strikes from above. Loyalty 4. +1 Peck (1 damage to any foe), −2 Scavenge (draw 2), −7 Murder of One (10 to the Boss, 4 to every minion).' },
    { id: 'cat_boomer', name: 'Boomer', icon: '🐈', color: 'basil', kind: 'walker', walker: true, legendary: true, cost: 6, loyalty: 5,
      loyaltyAbilities: [
        { name: 'Fluff Up', delta: 1, target: 'friendly_creature', effect: { type: 'buff', atk: 1, hp: 1, until: 'eot' }, rule: 'A cat gets +1/+1 this turn' },
        { name: 'Footstool Sprawl', delta: 0, target: 'none', effect: { type: 'animate', atk: 6, hp: 7, kw: ['reach', 'haste'], perm: false }, rule: 'Boomer becomes a 6/7 Reach cat until end of turn' },
        { name: 'Pile On', delta: -3, target: 'none', effect: { type: 'team_buff', atk: 2, hp: 2, kw: ['trample'], until: 'eot' }, rule: 'Your cats get +2/+2 and Trample this turn' },
        { name: 'Stampede', delta: -8, target: 'none', effect: { type: 'cats_hit_boss' }, rule: 'Each of your cats deals damage equal to its attack to the Boss' },
      ],
      tags: ['walker', 'wide'], rarity: 'rare', rule: '+1 Fluff Up · 0 Sprawl · −3 Pile On · −8 Stampede', text: 'The Boomer pizza: garlic cream, mushrooms, pepperoni, pickled red onion and bacon. A fluffy Norwegian Forest Cat the size of a footstool. Loyalty 5. +1 Fluff Up, 0 Footstool Sprawl (a 6/7 cat for a turn), −3 Pile On (team +2/+2 and Trample), −8 Stampede (every cat hits the Boss for its attack).' },
    { id: 'cat_arya', name: 'Arya', icon: '🐱', color: 'mozzarella', kind: 'walker', walker: true, legendary: true, cost: 4, loyalty: 3,
      loyaltyAbilities: [
        { name: 'Shadow Step', delta: 1, target: 'friendly_creature', effect: { type: 'untap_buff', atk: 0, kw: [] }, rule: 'Untap a cat' },
        { name: 'Needle', delta: -2, target: 'enemy_creature', effect: { type: 'destroy_target' }, rule: 'Destroy an enemy minion' },
        { name: 'The List', delta: -6, target: 'none', effect: { type: 'destroy_foes', count: 9, draw: false }, rule: 'Destroy every enemy minion' },
      ],
      tags: ['walker'], rarity: 'rare', rule: '+1 Step · −2 Needle · −6 The List', text: 'The Arya pizza: garlic cream, cheese and bacon. A cream-coloured American Longhair who is never where you look. Loyalty 3. +1 Shadow Step (untap a cat), −2 Needle (destroy a minion), −6 The List (destroy every minion).' },
    { id: 'cat_sansa', name: 'Sansa', icon: '🐱', color: 'marinara', kind: 'walker', walker: true, legendary: true, cost: 5, loyalty: 4, passive: { spell_power: 1 },
      loyaltyAbilities: [
        { name: 'Hot Honey', delta: 1, target: 'none', effect: { type: 'damage_boss', val: 2 }, rule: '2 damage to the Boss' },
        { name: 'Pepperoni Rain', delta: -2, target: 'none', effect: { type: 'aoe_minions', val: 3 }, rule: '3 damage to every enemy minion' },
        { name: 'Inferno', delta: -7, target: 'none', effect: { type: 'damage_boss', val: 14 }, rule: '14 damage to the Boss' },
      ],
      tags: ['walker', 'spell'], rarity: 'rare', rule: 'Spells +1 · +1 Honey · −2 Rain · −7 Inferno', text: 'The Sansa pizza: tomato sauce, cheese, pepperoni, hot honey and basil. A deep orange American Longhair with a sweet, spicy streak. Your spells deal 1 more damage. Loyalty 4. +1 Hot Honey (2 to the Boss), −2 Pepperoni Rain (3 to every minion), −7 Inferno (14 to the Boss).' },
    { id: 'cat_eevee', name: 'Eevee', icon: '🐱', color: 'basil', kind: 'walker', walker: true, legendary: true, cost: 4, loyalty: 3,
      loyaltyAbilities: [
        { name: 'Evolve', delta: 1, target: 'friendly_creature', effect: { type: 'buff', atk: 1, hp: 1 }, rule: 'A cat gets +1/+1 for good' },
        { name: 'Adapt', delta: -2, target: 'friendly_creature', effect: { type: 'random_keyword' }, rule: 'A cat gains a random keyword for good' },
        { name: 'Mega Evolution', delta: -6, target: 'none', effect: { type: 'animate', atk: 7, hp: 7, kw: ['flying', 'trample', 'lifelink', 'haste'], perm: true }, rule: 'Eevee becomes a 7/7 Flying, Trample, Lifelink cat for good' },
      ],
      tags: ['walker'], rarity: 'rare', rule: '+1 Evolve · −2 Adapt · −6 Mega', text: 'The Eevee pizza: garlic cream, mushrooms, spinach, tomatoes and basil. A Turkish Van who loves water and keeps on changing. Loyalty 3. +1 Evolve (a cat gets +1/+1 for good), −2 Adapt (a cat gains a random keyword), −6 Mega Evolution (Eevee becomes a 7/7 flyer for good).' },
    { id: 'cat_scar', name: 'Scar', icon: '🐱', color: 'marinara', kind: 'walker', walker: true, legendary: true, cost: 5, loyalty: 4,
      loyaltyAbilities: [
        { name: 'Alley Kitten', delta: 1, target: 'none', effect: { type: 'summon', count: 1, token: { name: 'Alley Kitten', icon: '🐈‍⬛', color: 'truffle', atk: 1, hp: 1, kw: [], cardId: 'alley_cat' } }, rule: 'Make a 1/1 Alley Kitten' },
        { name: 'Prowl', delta: -2, target: 'none', effect: { type: 'animate', atk: 4, hp: 4, kw: ['first_strike', 'haste'], perm: false }, rule: 'Scar becomes a 4/4 First Strike cat until end of turn' },
        { name: 'The Supreme', delta: -6, target: 'none', effect: [{ type: 'damage_boss', val: 7 }, { type: 'aoe_minions', val: 7 }], rule: 'The Boss and every enemy minion take 7 damage' },
      ],
      tags: ['walker', 'wide'], rarity: 'rare', rule: '+1 Kitten · −2 Prowl · −6 Supreme', text: 'The Scar pizza: the supreme, with everything on it. A scruffy short-hair tabby with a line over one eye. Loyalty 4. +1 Alley Kitten (a 1/1), −2 Prowl (a 4/4 First Strike cat for a turn), −6 The Supreme (7 to the Boss and every minion).' },
    { id: 'cat_slinky', name: 'Slinky', icon: '🐈‍⬛', color: 'oven', kind: 'walker', walker: true, legendary: true, cost: 3, loyalty: 3,
      loyaltyAbilities: [
        { name: 'Garlic Breath', delta: 1, target: 'enemy_creature', effect: { type: 'freeze_target', turns: 1 }, rule: 'Freeze an enemy minion for a turn' },
        { name: 'Sneak', delta: 0, target: 'none', effect: { type: 'blood_draw', dmg: 1, draw: 1, heat: 0 }, rule: 'Draw a card; you take 1 damage' },
        { name: 'Catnap Fog', delta: -5, target: 'none', effect: [{ type: 'freeze_foes', turns: 2 }, { type: 'draw', val: 1 }], rule: 'Freeze every enemy minion for 2 turns; draw a card' },
      ],
      tags: ['walker'], rarity: 'rare', rule: '+1 Breath · 0 Sneak · −5 Fog', text: 'The Slinky pizza: garlic cream, cheese, pepperoni and a lot of garlic. A small, sleek tuxedo with big ears. Loyalty 3. +1 Garlic Breath (freeze one minion), 0 Sneak (draw a card, take 1), −5 Catnap Fog (freeze every minion for 2 turns, draw a card).' },
    { id: 'cat_rosa', name: 'Rosa', icon: '🐈‍⬛', color: 'basil', kind: 'walker', walker: true, legendary: true, cost: 3, loyalty: 3, passive: { extra_pantry: 1 },
      loyaltyAbilities: [
        { name: 'Forage', delta: 1, target: 'none', effect: { type: 'heat', val: 1 }, rule: 'Add 1 Oven Heat' },
        { name: 'Pantry Haul', delta: -1, target: 'none', effect: { type: 'fetch_pantry' }, rule: 'Put a Pantry card from your deck into your hand' },
        { name: 'Feast', delta: -5, target: 'none', effect: { type: 'ramp', max: 3, now: 3 }, rule: '+3 maximum Heat and +3 Heat now' },
      ],
      tags: ['walker', 'heat'], rarity: 'rare', rule: 'Extra Pantry · +1 Forage · −1 Haul · −5 Feast', text: 'The Rosa pizza: vegan, with tomatoes, spinach, mushrooms, pickled red onion and basil. A sleek black cat who finds ingredients everywhere. You may stock one extra Pantry card each turn. Loyalty 3. +1 Forage (1 Heat), −1 Pantry Haul, −5 Feast (+3 max Heat).' },
    { id: 'cat_chichi', name: 'Chi-Chi', icon: '🐱', color: 'truffle', kind: 'walker', walker: true, legendary: true, cost: 4, loyalty: 4,
      loyaltyAbilities: [
        { name: 'Purr', delta: 1, target: 'none', effect: { type: 'heal', val: 2 }, rule: 'You heal 2' },
        { name: 'Treat Time', delta: -2, target: 'friendly_creature', effect: { type: 'buff', atk: 1, hp: 1, kw: ['lifelink'] }, rule: 'A cat gets +1/+1 and Lifelink for good' },
        { name: 'Happy Ending', delta: -6, target: 'none', effect: [{ type: 'heal', val: 10 }, { type: 'draw', val: 2 }], rule: 'You heal 10 and draw 2 cards' },
      ],
      tags: ['walker'], rarity: 'rare', rule: '+1 Purr · −2 Treat · −6 Ending', text: 'The Chi-Chi pizza: BBQ sauce, smoked pork, crispy fried onions. A small, light orange medium-hair, always happy to see you. Loyalty 4. +1 Purr (heal 2), −2 Treat Time (a cat gets +1/+1 and Lifelink for good), −6 Happy Ending (heal 10, draw 2).' },

    // --- The rest of the menu ------------------------------------------------------
    { id: 'the_penny', name: 'The Penny', icon: '🍕', color: 'truffle', kind: 'spell', target: 'any_enemy', cost: 4, effect: { type: 'damage', val: 6 }, rarity: 'uncommon', rule: '6 dmg to any target', text: 'The meat-lover’s: pepperoni, sausage, smoked pork and bacon. Deal 6 damage to any enemy minion or the Boss.' },
    { id: 'classic_cheese', name: 'Classic Cheese', icon: '🧀', color: 'mozzarella', kind: 'creature', cost: 2, atk: 2, hp: 3, kw: [], etb: { type: 'heal', val: 2 }, rarity: 'common', rule: 'Play: Heal +2 ❤️', text: 'Plain, friendly and stretchy. Play: restore 2 Chef HP.' },
    { id: 'classic_pepperoni', name: 'Classic Pepperoni', icon: '🍕', color: 'marinara', kind: 'creature', cost: 2, atk: 2, hp: 2, kw: [], onAttack: { type: 'ping_boss', val: 1 }, rarity: 'common', rule: 'Attack: 1 dmg to Boss', text: 'The curling cups spit hot grease. Whenever it attacks, 1 damage to the Boss.' },
    { id: 'build_your_own', name: 'Build Your Own', icon: '🍕', color: 'iron', kind: 'aura', target: 'friendly_creature', cost: 2, effect: { type: 'toppings', picks: 3 }, rarity: 'uncommon', rule: '3 random toppings', text: 'Choose a cat; three random toppings land on it for good (+1 attack, +1 health, First Strike, Lifelink, Reach or Trample).' },
    { id: 'daily_special', name: 'Daily Special', icon: '📋', color: 'iron', kind: 'spell', target: 'none', cost: 2, effect: { type: 'daily' }, rarity: 'uncommon', rule: 'Get a random card, 1 cheaper', text: 'Whatever the chalkboard says today: put a random card from the menu into your hand. It costs 1 less this fight.' },
    { id: 'breakfast_pizza', name: 'Breakfast Pizza', icon: '🍳', color: 'mozzarella', kind: 'spell', target: 'none', cost: 2, effect: { type: 'heal_draw', heal: 3, draw: 1 }, rarity: 'common', rule: 'Heal 3, draw 1', text: 'Egg, bacon and sausage gravy. Restore 3 Chef HP and draw a card.' },
    { id: 'house_salad', name: 'House Salad', icon: '🥗', color: 'basil', kind: 'spell', instant: true, target: 'friendly_creature', cost: 1, effect: { type: 'buff', atk: 2, hp: 2, until: 'eot' }, rarity: 'common', rule: 'Instant · +2/+2 this turn', text: 'Crisp and fresh. Instant: a cat gets +2/+2 until end of turn.' },
    { id: 'greek_salad', name: 'Greek Salad', icon: '🥙', color: 'mozzarella', kind: 'spell', instant: true, target: 'none', cost: 2, effect: { type: 'feta', val: 6 }, rarity: 'uncommon', rule: 'Instant · Feta Shield 6', text: 'Hold up the feta like a shield. Instant: prevent the next 6 damage to your Chef this turn.' },
    { id: 'curdle', name: 'Curdle', icon: '🥛', color: 'oven', kind: 'spell', instant: true, target: 'stack_spell', cost: 2, effect: { type: 'counter' }, rarity: 'uncommon', rule: 'Instant · Counter a Boss spell', text: 'Garlic cream splashed into the works. Instant: counter the Boss’s spell while it is on the stack.' },

    // --- Cats with abilities of their own ---------------------------------------------
    { id: 'sous_chef', name: 'Sous Chef Cat', icon: '🧑‍🍳', color: 'iron', kind: 'creature', cost: 2, atk: 1, hp: 3, kw: [], ability: { name: 'Taste Test', cost: 1, tap: true, target: 'none', effect: { type: 'draw', val: 1 } }, tags: ['engine'], rarity: 'uncommon', rule: '1🔥, Tap: draw a card', text: 'Always tasting something. 1 Heat, Tap: draw a card.' },
    { id: 'grill_cat', name: 'Grill Cat', icon: '🔥', color: 'marinara', kind: 'creature', cost: 3, atk: 3, hp: 2, kw: [], ability: { name: 'Sear', cost: 2, once: true, target: 'enemy_creature', effect: { type: 'damage', val: 2 } }, tags: ['engine'], rarity: 'uncommon', rule: '2🔥: 2 damage to a minion', text: 'Smells of char. 2 Heat, once a turn: 2 damage to an enemy minion, at any time.' },
    { id: 'herb_witch', name: 'Herb Witch', icon: '🧙', color: 'basil', kind: 'creature', cost: 3, atk: 2, hp: 3, kw: [], ability: { name: 'Steep', cost: 1, tap: true, target: 'friendly_creature', effect: { type: 'buff', atk: 1, hp: 1 } }, tags: ['engine', 'wide'], rarity: 'uncommon', rule: '1🔥, Tap: a cat +1/+1 for good', text: 'A cat who brews. 1 Heat, Tap: a cat gets +1/+1 for good.' },
    { id: 'nap_tabby', name: 'Nap Tabby', icon: '😴', color: 'mozzarella', kind: 'creature', cost: 2, atk: 1, hp: 4, kw: [], ability: { name: 'Purr', cost: 0, tap: true, target: 'none', effect: { type: 'heal', val: 2 } }, tags: ['engine'], rarity: 'common', rule: 'Tap: heal 2', text: 'Purrs on the flour sacks. Tap: you heal 2.' },
    { id: 'ledger_cat', name: 'Ledger Cat', icon: '📒', color: 'truffle', kind: 'creature', cost: 2, atk: 2, hp: 2, kw: [], ability: { name: 'Cash Out', cost: 0, sacrifice: 'self', target: 'none', effect: [{ type: 'draw', val: 2 }, { type: 'heat', val: 2 }] }, tags: ['sac'], rarity: 'uncommon', rule: 'Sacrifice: draw 2, +2🔥', text: 'Knows what everything is worth. Sacrifice this cat: draw 2 cards and add 2 Heat.' },
    { id: 'foam_cat', name: 'Foam Cat', icon: '🫧', color: 'oven', kind: 'creature', cost: 3, atk: 1, hp: 4, kw: ['defender'], ability: { name: 'Lift', cost: 1, target: 'friendly_creature', effect: { type: 'buff', atk: 0, hp: 0, kw: ['flying'], until: 'eot' } }, tags: ['engine'], rarity: 'uncommon', rule: '1🔥: a cat gains Flying this turn', text: 'Light as whipped cream. 1 Heat, at any time: a cat gains Flying until end of turn.' },

    // --- Enchantments: permanents that stay on the table for the fight --------------------
    // Cast in your own turn (up to four at once). Some change the rules for as long as they
    // stay, some trigger on what happens, some have an ability to use.
    { id: 'pizza_stone', name: 'Pizza Stone', icon: '🪨', color: 'iron', kind: 'enchant', cost: 2, static: { spell_discount: 1 }, tags: ['spell'], rarity: 'uncommon', rule: 'Your first spell each turn costs 1 less', text: 'Holds the heat. Your first Spell each turn costs 1 less Oven Heat.' },
    { id: 'heat_lamp', name: 'Heat Lamp', icon: '💡', color: 'marinara', kind: 'enchant', cost: 3, triggers: [{ on: 'spell', target: 'boss', effect: { type: 'damage', val: 2 } }], tags: ['spell'], rarity: 'uncommon', rule: 'Whenever you cast a spell: 2 to the Boss', text: 'Keeps the pass warm and the Boss warmer. Whenever you cast a Spell, it takes 2 damage.' },
    { id: 'recipe_box', name: 'Recipe Box', icon: '🗃️', color: 'oven', kind: 'enchant', cost: 3, triggers: [{ on: 'spell', target: 'none', effect: { type: 'add_counter', val: 1 } }], ability: { name: 'Cook Up', cost: 0, counters: 4, target: 'none', effect: { type: 'draw', val: 3 } }, tags: ['spell', 'engine'], rarity: 'rare', rule: 'Spell: +1 counter. −4 counters: draw 3', text: 'Cards in grease-stained handwriting. Whenever you cast a Spell it gets a counter. Remove 4 counters: draw 3 cards.' },
    { id: 'catnip_garden', name: 'Catnip Garden', icon: '🌱', color: 'basil', kind: 'enchant', cost: 3, triggers: [{ on: 'turn_start', target: 'random_cat', effect: { type: 'buff', atk: 1, hp: 1 } }], tags: ['wide'], rarity: 'uncommon', rule: 'Your turn: a random cat +1/+1 for good', text: 'Rolled in by the whole crew. At the start of your turn a random cat of yours gets +1/+1 for good.' },
    { id: 'warm_welcome', name: 'Warm Welcome', icon: '🛋️', color: 'mozzarella', kind: 'enchant', cost: 2, triggers: [{ on: 'cat_enters', target: 'event', effect: [{ type: 'heal', val: 2 }, { type: 'buff', atk: 1, hp: 1 }] }], tags: ['wide'], rarity: 'common', rule: 'A cat arrives: you heal 2, it gets +1/+1', text: 'A seat by the oven for everyone. Whenever a cat arrives you heal 2, and it gets +1/+1 for good.' },
    { id: 'cat_tree', name: 'Cat Tree', icon: '🌴', color: 'iron', kind: 'enchant', cost: 4, static: { team_atk: 2 }, tags: ['wide'], rarity: 'rare', rule: 'Your cats have +2 attack', text: 'Three levels, a hammock and a sisal trunk. Your cats deal 2 more damage.' },
    { id: 'sizzling_griddle', name: 'Sizzling Griddle', icon: '🍳', color: 'marinara', kind: 'enchant', cost: 3, triggers: [{ on: 'attack', target: 'boss', effect: { type: 'damage', val: 3 } }], tags: ['wide'], rarity: 'rare', rule: 'Whenever a cat attacks: 3 to the Boss', text: 'Everything on it spits. Whenever one of your cats attacks, the Boss takes 3 damage.' },
    { id: 'lucky_collar', name: 'Lucky Collar', icon: '📿', color: 'iron', kind: 'enchant', cost: 4, static: { walker_extra: 1 }, tags: ['walker'], rarity: 'rare', rule: 'Walkers may use a 2nd loyalty ability each turn', text: 'A little bell and a four-leaf clover. Each of your Walker cats may use a second loyalty ability every turn.' },
    { id: 'treat_jar', name: 'Treat Jar', icon: '🫙', color: 'iron', kind: 'enchant', cost: 2, ability: { name: 'Treats', cost: 2, once: true, target: 'none', effect: { type: 'add_loyalty', val: 1 } }, tags: ['walker', 'engine'], rarity: 'uncommon', rule: '2🔥: +1 loyalty on each Walker', text: 'Shake it and everyone comes running. 2 Heat, once a turn: each Walker cat of yours gets +1 loyalty.' },
    { id: 'open_kitchen', name: 'Open Kitchen', icon: '👀', color: 'mozzarella', kind: 'enchant', cost: 4, triggers: [{ on: 'instant', target: 'none', effect: { type: 'draw', val: 1 } }], tags: ['spell'], rarity: 'rare', rule: 'Whenever you cast an Instant: draw a card', text: 'Nothing to hide. Whenever you cast an Instant, draw a card.' },
    { id: 'wake_of_whiskers', name: 'Wake of Whiskers', icon: '🕯️', color: 'truffle', kind: 'enchant', cost: 3, triggers: [{ on: 'cat_dies', target: 'boss', effect: [{ type: 'damage', val: 3 }, { type: 'draw', val: 1 }] }], tags: ['sac'], rarity: 'uncommon', rule: 'A cat dies: 3 to the Boss, draw 1', text: 'They are remembered, loudly. Whenever one of your cats dies, the Boss takes 3 damage and you draw a card.' },
    { id: 'dough_altar', name: 'Dough Altar', icon: '⛩️', color: 'truffle', kind: 'enchant', cost: 2, ability: { name: 'Offering', cost: 0, sacrifice: 'target', target: 'friendly_creature', effect: [{ type: 'heat', val: 2 }, { type: 'draw', val: 1 }] }, tags: ['sac', 'heat'], rarity: 'uncommon', rule: 'Sacrifice a cat: +2🔥, draw 1', text: 'A flour-dusted slab. Sacrifice one of your cats: add 2 Oven Heat and draw a card.' },
    { id: 'pilot_light', name: 'Pilot Light', icon: '🕯️', color: 'marinara', kind: 'enchant', cost: 2, triggers: [{ on: 'turn_start', target: 'none', effect: { type: 'heat', val: 1 } }], tags: ['heat'], rarity: 'common', rule: 'Your turn: +1🔥 this turn', text: 'It never goes out. At the start of your turn, add 1 Oven Heat.' },
    { id: 'sourdough_culture', name: 'Mother Dough', icon: '🫕', color: 'basil', kind: 'enchant', cost: 3, triggers: [{ on: 'turn_start', target: 'none', effect: { type: 'add_counter', val: 1 } }], ability: { name: 'Bake Off', cost: 0, counters: 3, target: 'none', effect: { type: 'summon', count: 1, token: { name: 'Sourdough Cat', icon: '🍞', color: 'basil', atk: 3, hp: 3, kw: [], cardId: 'dough_squire' } } }, tags: ['wide', 'engine'], rarity: 'rare', rule: 'Your turn: +1 counter. −3 counters: a 3/3 cat', text: 'Fed since the first day. Each of your turns it gets a counter. Remove 3 counters: summon a 3/3 Sourdough Cat.' },
  ];
  // --- Curses -----------------------------------------------------------------
  // Dead weight that mystery orders and dark recipes slip into a deck. Never sold
  // or offered. A Curse still in hand at the end of a turn bites (endTurn) and is
  // tossed to the discard pile.
  const CURSE_DEFS = [
    { id: 'burnt_crust', name: 'Burnt Crust', icon: '🍞', color: 'curse', kind: 'curse', cost: null, rarity: 'common', rule: 'Unplayable', text: 'Pure charcoal. It does nothing but take up room.' },
    { id: 'moldy_dough', name: 'Moldy Dough', icon: '🦠', color: 'curse', kind: 'curse', cost: null, endTurn: { type: 'hurt', val: 1 }, rarity: 'uncommon', rule: 'Turn end: -1 ❤️', text: 'Unplayable. Ending a turn with it in hand costs 1 Chef HP.' },
    { id: 'grease_fire', name: 'Grease Fire', icon: '🧯', color: 'curse', kind: 'curse', cost: 1, endTurn: { type: 'hurt', val: 2 }, rarity: 'uncommon', rule: 'Play: put it out', text: 'Pay 1 Heat to put it out for this fight. Left in hand, it burns you for 2.' },
    { id: 'unpaid_invoice', name: 'Unpaid Invoice', icon: '🧾', color: 'curse', kind: 'curse', cost: null, endTurn: { type: 'coins', val: -2 }, rarity: 'common', rule: 'Turn end: -2 🪙', text: 'Unplayable. Ending a turn with it in hand costs 2 Dough Coins.' },
  ];
  const CARDS = Object.fromEntries(CARD_DEFS.concat(CURSE_DEFS).map(c => [c.id, c]));
  const isCurse = inst => !!CARDS[inst.id] && CARDS[inst.id].kind === 'curse';

  // --- Starter Decks ---------------------------------------------------------
  // Sixteen cards each: six Pantry cards (the Heat), ten to cook with. Three of the six are
  // always in the opening hand (smoothOpeningHand), so every deck is on 4 Heat for turn 3.
  // Every deck also brings one accelerant to trade a free Pantry drop for more.
  const STARTER_DECKS = [
    {
      id: 'woodfired',
      name: 'Red Sauce Rush',
      icon: '🔥',
      preview: ['cat_sansa', 'classic_pepperoni', 'blaze_spell'],
      colors: ['marinara', 'oven'],
      desc: 'Sansa and the pepperoni crew: hot honey, fast cats and brick-oven burn.',
      cards: [
        'pantry_red', 'pantry_red', 'pantry_red', 'pantry_red', 'pantry_blue', 'pantry_blue',
        'oven_spark_kit', 'classic_pepperoni', 'pep_prowler', 'dough_acrobat', 'cat_sansa',
        'sriracha_tabby', 'calzone_bomber', 'blaze_spell', 'hot_honey_spell', 'preheat',
      ],
    },
    {
      id: 'fortress',
      name: 'Cheese Pull',
      icon: '🧀',
      preview: ['cat_arya', 'classic_cheese', 'greek_salad'],
      colors: ['mozzarella', 'basil'],
      desc: 'Arya ambushes from the dark; Defenders, Lifelink and a Feta Shield hold the line.',
      cards: [
        'pantry_white', 'pantry_white', 'pantry_white', 'pantry_white', 'pantry_green', 'pantry_green',
        'herb_gardener', 'crust_sentinel', 'classic_cheese', 'cat_arya', 'mozz_cleric',
        'pesto_panther', 'sourdough_golem', 'skillet_shield', 'greek_salad', 'breakfast_pizza',
      ],
    },
    {
      id: 'truffle',
      name: 'Smokehouse',
      icon: '🍄',
      preview: ['cat_chichi', 'ledger_cat', 'dough_altar'],
      colors: ['truffle', 'oven'],
      desc: 'Chi-Chi, the Ledger Cat and a Dough Altar: spend your cats for Heat and cards, and Curdle a Boss spell.',
      cards: [
        'pantry_black', 'pantry_black', 'pantry_black', 'pantry_black', 'pantry_blue', 'pantry_blue',
        'alley_cat', 'alley_cat', 'cat_chichi', 'ledger_cat', 'dough_altar',
        'vamp_whiskers', 'charred_hex', 'peel_bounce', 'curdle', 'pantry_run',
      ],
    },
    {
      id: 'house',
      name: 'Cast Iron House Pie',
      icon: '🍳',
      preview: ['cat_rosa', 'sous_chef', 'pizza_stone'],
      colors: ['iron', 'marinara', 'mozzarella', 'basil'],
      desc: 'Rosa stocks the pantry twice over, the Sous Chef keeps cards coming, and a Pizza Stone makes spells cheap.',
      cards: [
        'pantry_green', 'pantry_green', 'pantry_green', 'pantry_red', 'pantry_red', 'pantry_white',
        'delivery_kitten', 'cat_rosa', 'sous_chef', 'pep_prowler', 'crust_sentinel',
        'pizza_stone', 'house_salad', 'build_your_own', 'cast_iron_pan', 'daily_special',
      ],
    },
  ];

  // --- Balatro-Style Chef Relics ("Jokers") ----------------------------------
  const RELIC_DEFS = [
    { id: 'double_skillet', name: 'Double Skillet', icon: '🔥', cost: 14, rarity: 'rare', desc: 'Your first Spell each turn casts TWICE!' },
    { id: 'catnip_crown', name: 'Catnip Crown', icon: '👑', cost: 12, rarity: 'uncommon', desc: 'All your friendly cats get +1/+1.' },
    { id: 'stretchy_cheese', name: 'Stretchy Mozz', icon: '🧀', cost: 10, rarity: 'common', desc: 'Mozzarella cards heal 2 HP & give a random ally +0/+2.' },
    { id: 'hot_honey', name: 'Hot Honey Jar', icon: '🌶️', cost: 11, rarity: 'uncommon', desc: 'Haste & First Strike cats deal +2 combat damage.' },
    { id: 'tip_jar', name: 'Kitchen Tip Jar', icon: '🪙', cost: 10, rarity: 'common', desc: '+2🪙 per enemy slain & interest cap raised to 8🪙.' },
    { id: 'sourdough_starter', name: 'Secret Starter', icon: '🍞', cost: 13, rarity: 'rare', desc: 'Start every fight with a Pantry card already stocked (1 Heat).' },
    { id: 'burnt_catalyst', name: 'Burnt Catalyst', icon: '⚡', cost: 15, rarity: 'rare', desc: 'Enhanced cards deal ×1.5 combat & spell damage!' },
    { id: 'stacked_deck', name: 'Order Rail', icon: '🃏', cost: 14, rarity: 'rare', desc: 'Draw +1 extra card at the start of every turn.' },
    { id: 'parmesan_grater', name: 'Parm Grater', icon: '🎯', cost: 10, rarity: 'common', desc: 'Direct attacks on the Boss deal +2 bonus damage.' },
    { id: 'truffle_shaver', name: 'Truffle Shaver', icon: '🍄', cost: 11, rarity: 'uncommon', desc: 'Whenever ANY creature dies, deal 2 dmg to the Boss.' },
    { id: 'iron_rim', name: 'Cast Iron Rim', icon: '🛡️', cost: 10, rarity: 'common', desc: 'Start every fight with a 0/5 Guard Iron Rim Wall.' },
    { id: 'golden_peel', name: 'Golden Peel', icon: '🥇', cost: 12, rarity: 'uncommon', desc: 'Shop prices -2🪙 & +1 free Reroll every shop.' },
    { id: 'full_pie', name: 'Full Pie Combo', icon: '🍕', cost: 13, rarity: 'uncommon', desc: 'Your 3rd card in a turn buffs all your cats +2/+1.' },
    { id: 'dragons_ember', name: "Dragon's Ember", icon: '🐉', cost: 12, rarity: 'uncommon', desc: 'End of turn: 1 dmg to foes per Marinara cat.' },
    { id: 'litter_mult', name: 'Litter Box', icon: '🐈', cost: 14, rarity: 'rare', desc: 'Summoned cats get +1/+0 per other cat you control.' },
    { id: 'garlic_ward', name: 'Garlic Ward', icon: '🧄', cost: 9, rarity: 'common', desc: 'Blocks the first 3 Chef damage each boss turn.' },
    { id: 'brick_hearth', name: 'Brick Hearth', icon: '🧱', cost: 12, rarity: 'uncommon', desc: 'All Spells deal +2 bonus damage.' },
    { id: 'truffle_oil', name: 'Truffle Oil', icon: '🧪', cost: 10, rarity: 'common', desc: 'Start every fight with a 1/1 Venom Alley Kitten.' },
    { id: 'nine_lives', name: 'Nine Lives', icon: '🐱', cost: 15, rarity: 'rare', desc: 'Once per run, survive lethal damage at 6 HP!' },
  ];
  const RELICS = Object.fromEntries(RELIC_DEFS.map(r => [r.id, r]));

  // --- Elites, by act ---------------------------------------------------------
  // The tougher fights on each act's map: BOSS_TIERS[act]. Each act ends instead
  // at its rival pizzeria (ACTS[act].boss). `sprite` keys art in kds_cards_pixel.js.
  const BOSS_TIERS = [
    [
      {
        id: 'ratking', sprite: 'ratking', name: 'The Rat King', icon: '🐀', hp: 18, tag: 'Pizza Castle',
        passive: 'Spawns a 1/1 Rat when hurt',
        onDamaged: 'summon_rat',
        minions: [
          { name: 'Cheese Rat', sprite: 'rat', icon: '🐭', atk: 2, hp: 1, kw: ['haste'] },
          { name: 'Cart Guard', sprite: 'rat', icon: '🐀', atk: 1, hp: 3, kw: ['defender'] },
          { name: 'Sewer Thief', sprite: 'possum', icon: '🐁', atk: 2, hp: 2, kw: [] },
        ],
        spell: { name: 'Wheel Toss', type: 'dmg_player', val: 2 },
      },
      {
        id: 'ratula', sprite: 'ratula', name: 'Count Ratula', icon: '🧛', hp: 18, tag: 'Pizza Castle',
        passive: 'Heals +1 HP each turn',
        turnStart: 'heal_1',
        minions: [
          { name: 'Vampire Bat', sprite: 'bat', icon: '🦇', atk: 2, hp: 1, kw: ['flying', 'lifelink'] },
          { name: 'Winged Rat', sprite: 'wingrat', icon: '🐀', atk: 2, hp: 2, kw: ['lifelink'] },
        ],
        spell: { name: 'Marinara Drain', type: 'drain_player', val: 2 },
      },
      {
        id: 'pterano', sprite: 'pterano', name: 'Pepperonodon', icon: '🦅', hp: 17, tag: 'Pizza Castle',
        passive: 'Pings a random cat for 1 dmg',
        turnStart: 'ping_ally_1',
        minions: [
          { name: 'Dive Flier', sprite: 'pigeon', icon: '🦅', atk: 2, hp: 1, kw: ['flying', 'haste'] },
          { name: 'Crisp Wing', sprite: 'whelp', icon: '🦎', atk: 2, hp: 2, kw: ['flying'] },
        ],
        spell: { name: 'Swoop Strike', type: 'dmg_player', val: 2 },
      },
      {
        id: 'anchovy', sprite: 'anchovy', name: 'Sir Anchovy', icon: '🐟', hp: 19, tag: 'New Challenger',
        passive: 'His minions enter with +0/+1',
        onSummonBuff: { atk: 0, hp: 1 },
        minions: [
          { name: 'Brine Guard', sprite: 'turtle', icon: '🐟', atk: 1, hp: 3, kw: ['defender'] },
          { name: 'Salt Lancer', sprite: 'snail', icon: '🦈', atk: 3, hp: 2, kw: [] },
        ],
        spell: { name: 'Brine Splash', type: 'aoe_ally_1', val: 1 },
      },
    ],
    [
      {
        id: 'shellosaur', sprite: 'shellosaur', name: 'Calzonesaurus', icon: '🦕', hp: 28, tag: 'Pizza Castle',
        passive: 'Armor 1 against hits of 3+',
        armor: 1,
        minions: [
          { name: 'Crust Raptor', sprite: 'trex', icon: '🦖', atk: 3, hp: 2, kw: ['first_strike'] },
          { name: 'Calzone Shell', sprite: 'turtle', icon: '🥟', atk: 1, hp: 5, kw: ['defender'] },
        ],
        spell: { name: 'Steam Vent', type: 'aoe_ally_1', val: 1 },
      },
      {
        id: 'stego', sprite: 'stego', name: 'Stegosaucus', icon: '🦎', hp: 27, tag: 'Pizza Castle',
        passive: 'Lobs 2 dmg sauce every other turn',
        turnStart: 'sauce_lob',
        minions: [
          { name: 'Sauce Spiker', sprite: 'tomato', icon: '🌶️', atk: 3, hp: 3, kw: [] },
          { name: 'Plated Tail', sprite: 'turtle', icon: '🛡️', atk: 2, hp: 4, kw: ['defender'] },
        ],
        spell: { name: 'Tail Whip', type: 'dmg_strongest_ally', val: 3 },
      },
      {
        id: 'pineapple', sprite: 'pineapple', name: 'Lord Pineapple', icon: '🍍', hp: 26, tag: 'Pizza Castle',
        passive: 'Gives his minions +1/+0 each turn',
        turnStart: 'buff_minions_atk',
        minions: [
          { name: 'Tangy Ring', sprite: 'wheel', icon: '🍍', atk: 2, hp: 2, kw: ['haste'] },
          { name: 'Ham Squire', sprite: 'dog', icon: '🍖', atk: 2, hp: 4, kw: [] },
        ],
        spell: { name: 'Tropical Decree', type: 'dmg_player', val: 3 },
      },
      {
        id: 'brioche', sprite: 'brioche', name: 'Baroness Brioche', icon: '🥐', hp: 26, tag: 'New Challenger',
        passive: 'Heals +2 HP every boss turn',
        turnStart: 'heal_2',
        minions: [
          { name: 'Pastry Guard', sprite: 'snail', icon: '🥐', atk: 2, hp: 4, kw: ['defender', 'lifelink'] },
          { name: 'Flaky Duelist', sprite: 'magpie', icon: '🥖', atk: 3, hp: 2, kw: ['first_strike'] },
        ],
        spell: { name: 'Glaze Shield', type: 'buff_boss_board', val: 1 },
      },
    ],
    [
      {
        id: 'trex', sprite: 'trex', name: 'Tyrannosaurus Crust', icon: '🦖', hp: 36, tag: 'Pizza Castle',
        passive: 'Roars for 2 Chef dmg from Turn 3+',
        turnStart: 'roar_late',
        minions: [
          { name: 'Jaw Snapper', sprite: 'trex', icon: '🦖', atk: 4, hp: 3, kw: ['trample'] },
          { name: 'Crust Stomper', sprite: 'tricera', icon: '🦕', atk: 3, hp: 5, kw: ['trample'] },
        ],
        spell: { name: 'Mighty Chomp', type: 'dmg_strongest_ally', val: 4 },
      },
      {
        id: 'hydra', sprite: 'hydra', name: 'Garlic Knot Hydra', icon: '🐍', hp: 38, tag: 'Pizza Castle',
        passive: 'Starts with two 2/2 Garlic Heads',
        startMinions: [
          { name: 'Garlic Head', sprite: 'whelp', icon: '🥨', atk: 2, hp: 2, kw: [] },
          { name: 'Garlic Head', sprite: 'whelp', icon: '🥨', atk: 2, hp: 2, kw: [] },
        ],
        minions: [
          { name: 'Knot Snapper', sprite: 'hydra', icon: '🥨', atk: 3, hp: 3, kw: ['first_strike'] },
          { name: 'Butter Fang', sprite: 'skunk', icon: '🐍', atk: 4, hp: 2, kw: ['haste'] },
        ],
        spell: { name: 'Garlic Breath', type: 'aoe_ally_2', val: 2 },
      },
      {
        id: 'yeastbeast', sprite: 'yeastbeast', name: 'The Yeast Beast', icon: '🫧', hp: 36, tag: 'Pizza Castle',
        passive: 'Regenerates +3 HP every turn!',
        turnStart: 'heal_3',
        minions: [
          { name: 'Rising Ooze', sprite: 'yeastbeast', icon: '🫧', atk: 2, hp: 5, kw: ['lifelink'] },
          { name: 'Ferment Blob', sprite: 'tomato', icon: '🍄', atk: 4, hp: 3, kw: ['trample'] },
        ],
        spell: { name: 'Proof Surge', type: 'buff_boss_board', val: 2 },
      },
      {
        id: 'inspector', sprite: 'inspector', name: 'Health Inspector', icon: '📋', hp: 35, tag: 'Pizza Castle',
        passive: 'Freezes your top cat & fines 1🪙',
        turnStart: 'inspector_cite',
        minions: [
          { name: 'Code Officer', sprite: 'inspector', icon: '📋', atk: 3, hp: 4, kw: ['defender'] },
          { name: 'Temp Probe', sprite: 'wasp', icon: '🌡️', atk: 3, hp: 2, kw: ['deathtouch'] },
        ],
        spell: { name: 'Violation Fine', type: 'dmg_player', val: 3 },
      },
      {
        id: 'cardinal_calzone', sprite: 'cardinal_calzone', name: 'Cardinal Calzone', icon: '⛪', hp: 36, tag: 'New Challenger',
        passive: 'His minions gain First Strike',
        onSummonKw: 'first_strike',
        minions: [
          { name: 'Ricotta Guard', sprite: 'medic', icon: '🛡️', atk: 3, hp: 4, kw: ['defender'] },
          { name: 'Sauce Zealot', sprite: 'whelp', icon: '🔥', atk: 4, hp: 2, kw: ['haste'] },
        ],
        spell: { name: 'Holy Marinara', type: 'drain_player', val: 3 },
      },
    ],
    [
      {
        id: 'wyrm', sprite: 'wyrm', name: 'Ashmaw the Burnt', icon: '🐉', hp: 48, tag: 'Pizza Castle',
        passive: 'Burns all your cats for 1 each turn',
        turnStart: 'cinder_aoe',
        minions: [
          { name: 'Ash Whelp', sprite: 'whelp', icon: '🐉', atk: 4, hp: 3, kw: ['flying'] },
          { name: 'Charred Drake', sprite: 'scoville', icon: '🔥', atk: 5, hp: 3, kw: ['flying', 'haste'] },
        ],
        spell: { name: 'Dragon Breath', type: 'dmg_player', val: 4 },
      },
      {
        id: 'freezerburn', sprite: 'frost', name: 'Freezerburn', icon: '❄️', hp: 48, tag: 'Pizza Castle',
        passive: 'Freezes a random cat every turn',
        turnStart: 'freeze_ally',
        minions: [
          { name: 'Ice Wing', sprite: 'frost', icon: '❄️', atk: 4, hp: 4, kw: ['flying'] },
          { name: 'Glacier Crust', sprite: 'deepdish', icon: '🧊', atk: 2, hp: 6, kw: ['defender'] },
        ],
        spell: { name: 'Deep Freeze', type: 'aoe_ally_2', val: 2 },
      },
      {
        id: 'deepdish', sprite: 'deepdish', name: 'Deep Dish Dreadnought', icon: '🛡️', hp: 52, tag: 'Pizza Castle',
        passive: 'Heavy Iron Pan: Armor 1',
        armor: 1,
        minions: [
          { name: 'Iron Bastion', sprite: 'deepdish', icon: '🍳', atk: 2, hp: 7, kw: ['defender'] },
          { name: 'Pan Rammer', sprite: 'wheel', icon: '🦏', atk: 5, hp: 4, kw: ['trample'] },
        ],
        spell: { name: 'Cast Iron Slam', type: 'dmg_strongest_ally', val: 5 },
      },
      {
        id: 'kraken', sprite: 'kraken', name: 'Calamari Kraken', icon: '🐙', hp: 48, tag: 'Pizza Castle',
        passive: 'Starts with two 2/3 Reach Tentacles',
        startMinions: [
          { name: 'Ink Tentacle', sprite: 'kraken', icon: '🐙', atk: 2, hp: 3, kw: ['reach'] },
          { name: 'Ink Tentacle', sprite: 'kraken', icon: '🐙', atk: 2, hp: 3, kw: ['reach'] },
        ],
        minions: [
          { name: 'Kraken Arm', sprite: 'kraken', icon: '🐙', atk: 4, hp: 4, kw: ['deathtouch'] },
          { name: 'Squid Ring', sprite: 'mothzarella', icon: '🦑', atk: 3, hp: 3, kw: ['haste'] },
        ],
        spell: { name: 'Ink Cloud', type: 'aoe_ally_2', val: 2 },
      },
      {
        id: 'gorgonzilla', sprite: 'gorgonzilla', name: 'Gorgonzilla', icon: '🦖', hp: 54, tag: 'Pizza Castle',
        passive: 'Stomps for 2 Chef dmg from Turn 3+',
        turnStart: 'roar_late',
        minions: [
          { name: 'Kaiju Wedge', sprite: 'gorgonzilla', icon: '🧀', atk: 6, hp: 5, kw: ['trample'] },
          { name: 'Blue Titan', sprite: 'tricera', icon: '🦕', atk: 4, hp: 6, kw: ['defender'] },
        ],
        spell: { name: 'Cheese Quake', type: 'aoe_ally_2', val: 2 },
      },
    ],
    [
      {
        id: 'towerofpizza', sprite: 'towerofpizza', name: 'Leaning Tower of Pizza', icon: '🗼', hp: 66, tag: 'Titan',
        passive: 'Armor 1 + 3/7 Stone Buttress',
        armor: 1,
        startMinions: [
          { name: 'Stone Buttress', sprite: 'towerofpizza', icon: '🏛️', atk: 3, hp: 7, kw: ['defender'] },
        ],
        minions: [
          { name: 'Marble Golem', sprite: 'wheel', icon: '🗿', atk: 5, hp: 5, kw: ['trample'] },
          { name: 'Bell Gargoyle', sprite: 'phantom', icon: '🦅', atk: 4, hp: 4, kw: ['flying', 'first_strike'] },
        ],
        spell: { name: 'Falling Masonry', type: 'dmg_strongest_ally', val: 6 },
      },
      {
        id: 'vesuvioli', sprite: 'vesuvioli', name: 'Mount Vesuvioli', icon: '🌋', hp: 64, tag: 'Titan',
        passive: 'Erupts: +2 HP & 1 dmg to your board',
        turnStart: 'vesuvioli_erupt',
        minions: [
          { name: 'Lava Ravioli', sprite: 'tomato', icon: '🌋', atk: 5, hp: 4, kw: ['haste'] },
          { name: 'Magma Crust', sprite: 'vesuvioli', icon: '🔥', atk: 4, hp: 6, kw: ['defender'] },
        ],
        spell: { name: 'Pyroclastic Sauce', type: 'dmg_player', val: 5 },
      },
      {
        id: 'mothership', sprite: 'mothership', name: 'Mothership Margherita', icon: '🛸', hp: 62, tag: 'Titan',
        passive: '2 Flying Drones + Tractor Freeze',
        turnStart: 'inspector_cite',
        startMinions: [
          { name: 'Sauce Drone', sprite: 'mothership', icon: '🛸', atk: 3, hp: 2, kw: ['flying'] },
          { name: 'Sauce Drone', sprite: 'mothership', icon: '🛸', atk: 3, hp: 2, kw: ['flying'] },
        ],
        minions: [
          { name: 'Star Cruiser', sprite: 'mothership', icon: '🛸', atk: 5, hp: 4, kw: ['flying', 'first_strike'] },
          { name: 'Basil Alien', sprite: 'phantom', icon: '👽', atk: 4, hp: 5, kw: ['lifelink'] },
        ],
        spell: { name: 'Orbital Oven Beam', type: 'aoe_ally_2', val: 2 },
      },
      {
        id: 'ganondough_avatar', sprite: 'ganondough_avatar', name: 'Avatar of Ganondough', icon: '👹', hp: 65, tag: 'Dark Lord',
        passive: 'Buffs minions +1/+1 & drains 2 HP',
        turnStart: 'ganondough_aura',
        startMinions: [
          { name: 'Shadow Yeast', sprite: 'phantom', icon: '🌑', atk: 3, hp: 4, kw: ['deathtouch'] },
        ],
        minions: [
          { name: 'Dread Calzone', sprite: 'wyrm', icon: '👹', atk: 5, hp: 5, kw: ['trample'] },
          { name: 'Cinder Wraith', sprite: 'phantom', icon: '👻', atk: 4, hp: 3, kw: ['flying', 'lifelink'] },
        ],
        spell: { name: 'Cataclysmic Bake', type: 'drain_player', val: 4 },
      },
    ],
  ];

  // --- Helpers & Pure Engine (covered by tests/test_kds_cards.js) ------------
  let _uidSeq = 1;
  function makeUid(prefix = 'c') {
    _uidSeq += 1;
    return `${prefix}_${Date.now().toString(36)}_${_uidSeq}_${Math.random().toString(36).slice(2, 6)}`;
  }

  function shuffle(arr, rng = Math.random) {
    const out = arr.slice();
    for (let i = out.length - 1; i > 0; i -= 1) {
      const j = Math.floor(rng() * (i + 1));
      [out[i], out[j]] = [out[j], out[i]];
    }
    return out;
  }

  function pick(arr, rng = Math.random) {
    return arr[Math.floor(rng() * arr.length)];
  }

  function hasRelic(run, relicId) {
    return (run.relics || []).includes(relicId);
  }

  function instantiateCard(cardId, enhancements = []) {
    const def = CARDS[cardId];
    if (!def) throw new Error(`Unknown card: ${cardId}`);
    return {
      uid: makeUid('card'),
      id: def.id,
      enhancements: Array.isArray(enhancements) ? enhancements.slice() : [],
    };
  }

  function cardStats(cardInst, run = null) {
    const def = CARDS[cardInst.id];
    const enhs = cardInst.enhancements || [];
    let cost = def.cost == null ? null : Math.max(0, def.cost - (cardInst.discount || 0));
    let atk = def.atk || 0;
    let hp = def.hp || 0;
    const kw = new Set(def.kw || []);
    let spellBonus = 0;
    let holoMult = 1;
    let triggerCount = 1;
    let coinOnPlay = 0;

    for (const e of enhs) {
      if (e === 'extra_cheese') {
        if (def.kind === 'creature') { atk += 2; hp += 2; }
        else spellBonus += 2;
      } else if (e === 'charred') {
        if (def.kind === 'creature') { atk += 2; kw.add('first_strike'); }
        else spellBonus += 2;
      } else if (e === 'holo') {
        holoMult *= 1.5;
      } else if (e === 'spicy') {
        triggerCount += 1;
      } else if (e === 'golden') {
        if (cost != null) cost = Math.max(0, cost - 1);
        coinOnPlay += 2;
      } else if (e === 'winged') {
        if (def.kind === 'creature') { kw.add('flying'); kw.add('haste'); }
      } else if (e === 'ghost_pepper') {
        if (def.kind === 'creature') { kw.add('deathtouch'); kw.add('lifelink'); }
      }
    }

    if (run && def.kind === 'creature' && hasRelic(run, 'catnip_crown')) {
      atk += 1;
      hp += 1;
    }
    if (run && enhs.length > 0 && hasRelic(run, 'burnt_catalyst')) {
      holoMult *= 1.5;
    }
    if (run && def.kind === 'spell' && hasRelic(run, 'brick_hearth')) {
      spellBonus += 2;
    }
    if (run && run.combat && def.kind === 'spell') {
      spellBonus += staticSum(run, 'spell_power');
      if (cost != null && run.combat.spellsCastThisTurn === 0) cost = Math.max(0, cost - staticSum(run, 'spell_discount'));
    }
    return {
      def,
      cost,
      atk,
      hp,
      kw: [...kw],
      spellBonus,
      holoMult,
      triggerCount,
      coinOnPlay,
    };
  }

  function effectiveCreatureDamage(creature, run, targetIsBoss = false) {
    let dmg = Math.max(0, creature.atk);
    if (run) {
      const kw = creature.kw || [];
      if (hasRelic(run, 'hot_honey') && (kw.includes('haste') || kw.includes('first_strike'))) {
        dmg += 2;
      }
      if (targetIsBoss && hasRelic(run, 'parmesan_grater')) {
        dmg += 2;
      }
    }
    if (run && run.combat && creature.atk > 0 && run.combat.playerBoard.includes(creature)) dmg += staticSum(run, 'team_atk');
    const mult = creature.holoMult || 1;
    return Math.ceil(dmg * mult);
  }

  // --- The run ----------------------------------------------------------------
  // A run walks the acts one stop at a time. run.phase is the screen it is on:
  // map, combat, reward, shop, rest, event, treasure, victory or defeat.
  function createRun(starterId = 'woodfired', rng = Math.random) {
    const starter = typeof starterId === 'object' ? starterId : STARTER_DECKS.find(d => d.id === starterId) || STARTER_DECKS[0];
    const run = {
      version: RUN_VERSION,
      runId: makeUid('run'),
      starterId: starter.id,
      deckName: starter.name,
      phase: 'map',
      actIndex: 0,
      map: null,
      nodeId: null,
      path: [],
      playerHp: BASE_PLAYER_HP,
      playerMaxHp: BASE_PLAYER_HP,
      coins: 6,
      freeRerolls: 0,
      relics: [],
      nineLivesUsed: false,
      deck: starter.cards.map(id => instantiateCard(id)),
      maxHit: 0,
      fightSeq: 0,
      fightsWon: 0,
      bossesDefeated: [],  // the rival pizzerias, one per act cleared
      elitesDefeated: [],
      actClears: [],
      seen: [],            // foes and mystery orders met lately
      reported: false,
    };
    enterAct(run, 0, rng);
    return run;
  }

  function enterAct(run, index, rng = Math.random) {
    run.actIndex = index;
    run.map = Road.generateMap(rng);
    run.nodeId = null;
    run.path = [];
    run.phase = 'map';
    run.combat = run.shop = run.reward = run.rest = run.event = run.treasure = run.pick = null;
  }

  // The Pantry card for each colour of the kitchen.
  const PANTRY_FOR = { marinara: 'pantry_red', mozzarella: 'pantry_white', basil: 'pantry_green', truffle: 'pantry_black', oven: 'pantry_blue' };
  const isPantry = inst => !!CARDS[inst.id] && CARDS[inst.id].kind === 'mana';
  const isPantryDef = def => def.kind === 'mana';

  // A deck from before the Pantry has none of the cards that now make Heat, so it
  // would never get past Heat 0. Top it up in the deck's own colours.
  function ensurePantry(run) {
    const starter = STARTER_DECKS.find(d => d.id === run.starterId) || STARTER_DECKS[0];
    const kinds = starter.colors.map(color => PANTRY_FOR[color]).filter(Boolean);
    const list = kinds.length ? kinds : Object.values(PANTRY_FOR);
    const want = Math.max(5, Math.round(run.deck.length * 0.36));
    let have = run.deck.filter(isPantry).length;
    for (let i = 0; have < want; i += 1, have += 1) run.deck.push(instantiateCard(list[i % list.length]));
  }

  // Carry a saved run into the present. Returns null for one not worth keeping.
  function upgradeRun(saved, rng = Math.random) {
    if (!saved || !saved.runId || !Array.isArray(saved.deck)) return null;
    if (saved.version === RUN_VERSION || saved.version === 5) {
      if (!Array.isArray(saved.map?.nodes)) return null;
      saved.version = RUN_VERSION;
      if (saved.combat && !saved.combat.mana) refillMana(saved.combat);
      return saved;
    }
    if (saved.version === 2 || saved.version === 3 || saved.version === 4) {
      // Heat used to grow by itself. Keep the road, deck, Jokers and coins; add the
      // Pantry cards the new rules need; and put a fight in progress back on the road.
      if (!saved.map || !Array.isArray(saved.map.nodes) || saved.phase === 'victory' || saved.phase === 'defeat' || !(saved.playerHp > 0)) return null;
      const run = saved;
      run.version = RUN_VERSION;
      ensurePantry(run);
      if (run.phase === 'combat') {
        run.path = (run.path || []).slice(0, -1);
        run.nodeId = run.path[run.path.length - 1] || null;
        run.combat = null;
        run.phase = 'map';
      }
      run.carriedOver = true;
      return run;
    }
    if (saved.version || saved.phase === 'victory' || saved.phase === 'defeat' || !(saved.playerHp > 0)) return null;
    // A gauntlet run part-way through takes up the road at the same act, keeping
    // its deck, coins and Jokers.
    const run = createRun(saved.starterId, rng);
    run.runId = saved.runId;
    run.deck = saved.deck.filter(c => c && CARDS[c.id]).map(c => ({ uid: c.uid || makeUid('card'), id: c.id, enhancements: (c.enhancements || []).slice() }));
    run.coins = Math.max(0, saved.coins || 0);
    run.freeRerolls = Math.max(0, saved.freeRerolls || 0);
    run.relics = (saved.relics || []).filter(id => RELICS[id]).slice(0, MAX_RELICS);
    run.nineLivesUsed = !!saved.nineLivesUsed;
    run.maxHit = saved.maxHit || 0;
    run.playerHp = Math.min(BASE_PLAYER_HP, saved.playerHp + BASE_PLAYER_HP - 25);
    ensurePantry(run);
    enterAct(run, Math.max(0, Math.min(ACTS.length - 1, saved.boutIndex || 0)), rng);
    run.carriedOver = true;
    return run;
  }

  const FOES = new Map([
    ...BOSS_TIERS.flat(),
    ...ACTS.flatMap(act => [...act.foes, act.boss]),
  ].map(def => [def.id, def]));
  const findFoeDef = id => FOES.get(id) || BOSS_TIERS[0][0];

  // A rival past half health fights by different rules.
  const DUEL_FOE = { id: 'duel', name: 'Rival Chef', hp: BASE_PLAYER_HP, sprite: 'ratking' };

  function currentFoe(combat) {
    if (combat.kind === 'duel') return DUEL_FOE;
    const def = findFoeDef(combat.bossId);
    return combat.phase2 && def.phase2 ? { ...def, ...def.phase2.changes } : def;
  }

  function nodeById(run, id) {
    if (!run.map) return null;
    return id === 'boss' ? run.map.boss : run.map.nodes.find(n => n.id === id) || null;
  }

  // The stops the road leads to from here.
  function availableNodes(run) {
    if (!run || run.phase !== 'map') return [];
    if (!run.nodeId) return run.map.nodes.filter(n => n.floor === 0).map(n => n.id);
    return nodeById(run, run.nodeId)?.next.slice() || [];
  }

  // Something not met lately, if there is anything of the sort left.
  function pickUnseen(run, list, rng = Math.random) {
    const fresh = list.filter(item => !run.seen.includes(item.id));
    const chosen = pick(fresh.length ? fresh : list, rng);
    run.seen = run.seen.filter(id => id !== chosen.id).concat(chosen.id).slice(-60);
    return chosen;
  }

  function travelTo(run, nodeId, rng = Math.random) {
    if (!availableNodes(run).includes(nodeId)) return { ok: false, reason: 'No road leads there from here' };
    const stop = nodeById(run, nodeId);
    const act = ACTS[run.actIndex];
    run.nodeId = nodeId;
    run.path.push(nodeId);
    run.combat = null;
    if (stop.type === 'fight') startCombat(run, pickUnseen(run, act.foes, rng), 'fight', rng);
    else if (stop.type === 'elite') startCombat(run, pickUnseen(run, BOSS_TIERS[run.actIndex], rng), 'elite', rng);
    else if (stop.type === 'boss') startCombat(run, act.boss, 'boss', rng);
    else if (stop.type === 'shop') {
      run.shop = generateShop(run, rng);
      if (hasRelic(run, 'golden_peel')) run.freeRerolls += 1;
      run.phase = 'shop';
    } else if (stop.type === 'rest') {
      run.rest = { done: false, seasoning: pick(ENHANCEMENT_LIST, rng).id, result: null };
      run.phase = 'rest';
    } else if (stop.type === 'event') {
      run.event = { id: pickUnseen(run, EVENTS, rng).id, result: null };
      run.phase = 'event';
    } else {
      const relic = grantRelic(run, rng);
      const coins = relic ? 0 : 25;
      run.coins += coins;
      run.treasure = { relic, coins };
      run.phase = 'treasure';
    }
    return { ok: true, type: stop.type };
  }

  function spawnUnitFromCard(cardInst, run) {
    const st = cardStats(cardInst, run);
    return {
      uid: makeUid('u'),
      cardUid: cardInst.uid,
      cardId: cardInst.id,
      name: st.def.name,
      icon: st.def.icon,
      color: st.def.color,
      atk: st.atk,
      hp: st.hp,
      maxHp: st.hp,
      kw: st.kw.slice(),
      enhancements: (cardInst.enhancements || []).slice(),
      holoMult: st.holoMult,
      triggerCount: st.triggerCount,
      sick: !st.kw.includes('haste'),
      tapped: false,
      frozen: 0,
      onAttack: st.def.onAttack || null,
      onKill: st.def.onKill || null,
      loyalty: st.def.loyalty || 0,
      loyaltyUses: 0,
      loyaltyTurn: 0,
    };
  }

  function spawnToken(spec, run = null, isPlayer = true) {
    const bonus = (isPlayer && run && hasRelic(run, 'catnip_crown')) ? 1 : 0;
    return {
      uid: makeUid('t'),
      cardId: spec.cardId || null,
      sprite: spec.sprite || null,
      name: spec.name,
      icon: spec.icon,
      color: spec.color || 'iron',
      atk: (spec.atk || 0) + bonus,
      hp: (spec.hp || 1) + bonus,
      maxHp: (spec.hp || 1) + bonus,
      kw: (spec.kw || []).slice(),
      enhancements: [],
      holoMult: 1,
      triggerCount: 1,
      sick: !(spec.kw || []).includes('haste'),
      tapped: false,
      frozen: 0,
      onAttack: null,
      onKill: null,
    };
  }

  function drawCards(combat, count, rng = Math.random) {
    let drawn = 0;
    for (let i = 0; i < count; i += 1) {
      if (combat.hand.length >= MAX_HAND) break;
      if (combat.drawPile.length === 0) {
        if (combat.kind === 'duel') { combat.emptyDraw = true; break; }
        if (combat.discardPile.length === 0) break;
        combat.drawPile = shuffle(combat.discardPile, rng);
        combat.discardPile = [];
      }
      const next = combat.drawPile.pop();
      if (next) {
        combat.hand.push(next);
        drawn += 1;
      }
    }
    return drawn;
  }

  // The knobs that decide how hard the no-automatic-Heat rules feel (the headless balance
  // sim turns them; the game itself leaves them alone).
  const TUNING = { openingHand: 7, drawPerTurn: 1, startHeat: 1, pantryMin: 3, pantryMax: 3 };

  function startCombat(run, foe, kind = 'fight', rng = Math.random) {
    const stop = run.nodeId ? nodeById(run, run.nodeId) : null;
    // Ordinary fights toughen the further up the road they are met.
    const toughen = kind === 'fight' || kind === 'ambush' ? 1 + ((stop ? stop.floor : 0) / FLOORS) * 0.35 : 1;
    const grit = gritFor(run, kind);
    const hp = Math.round(foe.hp * toughen * (kind === 'boss' ? grit.boss : kind === 'elite' ? ACTS[run.actIndex].grit.elite : grit.hp));
    // Only the pilot light is lit to begin with: from there it is the Pantry cards that make Heat
    // (Secret Starter lights a second ring).
    const startMaxHeat = TUNING.startHeat + (hasRelic(run, 'sourdough_starter') ? 1 : 0);
    run.fightSeq = (run.fightSeq || 0) + 1;
    const combat = {
      seq: run.fightSeq,
      kind,
      bossId: foe.id,
      bossSprite: foe.sprite || foe.id,
      bossName: foe.name,
      bossIcon: foe.icon,
      bossTag: KIND_TAG[kind] || foe.tag,
      bossPassive: foe.passive,
      bossHp: hp,
      bossMaxHp: hp,
      phase2: false,
      turn: 1,
      subPhase: 'player',
      heat: startMaxHeat,
      mana: { wild: 1 },
      ...(kind === 'duel' ? { duelCards: {}, emptyDraw: false } : {}),
      maxHeat: startMaxHeat,
      drawPile: shuffle(run.deck.map(c => ({ ...c, enhancements: c.enhancements.slice() })), rng),
      hand: [],
      discardPile: [],
      playerBoard: [],
      bossBoard: [],
      mulliganUsed: false,
      cardsPlayedThisTurn: 0,
      spellsCastThisTurn: 0,
      pantryDropped: false,   // one Pantry card each turn
      pantryRow: [],          // the Pantry cards stocked this fight
      pantryCount: 0,         // how many were stocked this turn
      enchants: [],           // Enchantments on the table for this fight
      walkers: [],            // Walkers on the table (permanents with Loyalty, not creatures)
      darkPlan: kind === 'duel' ? [] : darkPlanFor(run, kind),
      darkCasts: 0,
      eventDepth: 0,
      turnId: 1,              // counts turns of either side ("once a turn" abilities)
      shieldLeft: 0,          // Feta Shield: damage still to be prevented this turn
      stack: [],              // Boss spells waiting for an answer, top last
      stop: null,             // where the game paused for the player on the Boss's turn
      bossStep: null,         // how far along the Boss's turn is
      bossDamagedThisTurn: false,
      garlicWardLeft: hasRelic(run, 'garlic_ward') ? 3 : 0,
      declaredAttackers: [],
      attackPairings: [],
      incomingAttackers: [],
      log: [`${KIND_TAG[kind] || 'Fight'}: ${foe.name}`],
    };

    if (hasRelic(run, 'iron_rim')) {
      combat.playerBoard.push(spawnToken({ cardId: 'garlic_wall', name: 'Iron Rim', icon: '🛡️', color: 'iron', atk: 0, hp: 5, kw: ['defender'] }, run, true));
    }
    if (hasRelic(run, 'truffle_oil')) {
      combat.playerBoard.push(spawnToken({ cardId: 'alley_cat', name: 'Alley Kitten', icon: '🐈‍⬛', color: 'truffle', atk: 1, hp: 1, kw: ['deathtouch'] }, run, true));
    }
    for (const spec of foe.startMinions || []) {
      const minion = spawnBossMinion(run, foe, spec, kind);
      minion.sick = false;
      combat.bossBoard.push(minion);
    }
    // Deeper in, help is already waiting at the door.
    while (combat.bossBoard.length < Math.min(MAX_BOARD, grit.waiting)) {
      combat.bossBoard.push(spawnBossMinion(run, foe, pick(foe.minions, rng), kind));
    }

    drawCards(combat, TUNING.openingHand + (hasRelic(run, 'stacked_deck') ? 1 : 0), rng);
    smoothOpeningHand(combat, rng);
    run.combat = combat;
    run.phase = 'combat';
    return combat;
  }

  // Elites are already built for their act, so only ordinary foes and rivals are
  // made any hardier by it (ACTS[].grit).
  const NO_GRIT = { hp: 1, boss: 1, atk: 0, health: 0, spell: 0, waiting: 0 };
  const gritFor = (run, kind) => (kind === 'elite' || kind === 'duel' ? NO_GRIT : ACTS[run.actIndex].grit);

  // A minion the other side calls in, with whatever its master does to recruits.
  function spawnBossMinion(run, foe, spec, kind) {
    const minion = spawnToken(spec, null, false);
    const grit = gritFor(run, kind);
    const atk = grit.atk + (foe.onSummonBuff ? foe.onSummonBuff.atk : 0);
    const hp = grit.health + (foe.onSummonBuff ? foe.onSummonBuff.hp : 0);
    if (minion.atk > 0) minion.atk += atk;
    minion.hp += hp;
    minion.maxHp += hp;
    if (foe.onSummonKw && !minion.kw.includes(foe.onSummonKw)) minion.kw.push(foe.onSummonKw);
    return minion;
  }

  function checkPhaseTwo(run) {
    const c = run.combat;
    const def = findFoeDef(c.bossId);
    if (!def.phase2 || c.phase2 || c.bossHp <= 0 || c.bossHp > c.bossMaxHp / 2) return;
    c.phase2 = true;
    const now = currentFoe(c);
    c.bossPassive = now.passive;
    if (def.phase2.heal) {
      c.bossHp = Math.min(c.bossMaxHp, c.bossHp + def.phase2.heal);
      emitFx({ target: 'boss', text: `+${def.phase2.heal} ❤️`, kind: 'heal' });
    }
    for (const spec of def.phase2.arrivals || []) {
      if (c.bossBoard.length >= MAX_BOARD) break;
      c.bossBoard.push(spawnBossMinion(run, now, spec, c.kind));
    }
    pushLog(c, `${c.bossName}: ${def.phase2.title}`);
  }

  function pushLog(combat, msg) {
    combat.log.push(msg);
    if (combat.log.length > 18) combat.log = combat.log.slice(-18);
  }

  // With one Heat to start and one Heat boost a turn, a hand short of Pantry cards would lose
  // the fight before it began (Arena smooths hands the same way). So an opening hand always
  // holds three Pantry cards when the deck has them to give: one for each of the first three
  // turns, which is what puts every player on 4 Heat for turn 3. After that it is the deck's call.
  function smoothOpeningHand(c, rng = Math.random) {
    const mana = inst => CARDS[inst.id].kind === 'mana';
    const swap = (handIdx, pileIdx) => {
      const held = c.hand[handIdx];
      c.hand[handIdx] = c.drawPile[pileIdx];
      c.drawPile[pileIdx] = held;
    };
    const pick1 = (list, want) => {
      const at = [];
      list.forEach((x, i) => { if (want(x)) at.push(i); });
      return at.length ? at[Math.floor(rng() * at.length)] : -1;
    };
    for (let guard = 0; guard < 8; guard += 1) {
      const have = c.hand.filter(mana).length;
      if (have >= TUNING.pantryMin) break;
      const from = pick1(c.drawPile, mana);
      // Send away the dearest card in hand rather than a cheap one.
      let to = -1;
      c.hand.forEach((x, i) => {
        if (!mana(x) && (to < 0 || (CARDS[x.id].cost || 0) > (CARDS[c.hand[to].id].cost || 0))) to = i;
      });
      if (from < 0 || to < 0) break;
      swap(to, from);
    }
    for (let guard = 0; guard < 8; guard += 1) {
      if (c.hand.filter(mana).length <= TUNING.pantryMax) break;
      const from = pick1(c.drawPile, x => !mana(x));
      const to = pick1(c.hand, mana);
      if (from < 0 || to < 0) break;
      swap(to, from);
    }
  }

  function mulliganHand(run, rng = Math.random) {
    const c = run.combat;
    if (!c || c.subPhase !== 'player' || c.turn !== 1 || c.mulliganUsed || c.cardsPlayedThisTurn > 0 || c.pantryDropped) return false;
    c.mulliganUsed = true;
    const n = c.hand.length;
    c.drawPile = shuffle(c.drawPile.concat(c.hand), rng);
    c.hand = [];
    drawCards(c, n, rng);
    smoothOpeningHand(c, rng);
    pushLog(c, `Redrew ${n} fresh cards!`);
    return true;
  }

  // Optional UI fx callback hook (never needed in headless tests)
  let _fxHook = null;
  let _fxMuted = false; // true while a forecast plays damage out on a copy
  function emitFx(fx) {
    if (_fxHook && !_fxMuted) _fxHook(fx);
  }

  function dealDamageToBoss(run, amount, sourceLabel = '', isAttack = false) {
    const c = run.combat;
    if (!c || amount <= 0) return 0;
    const bossDef = currentFoe(c);
    let dmg = Math.max(0, Math.round(amount));
    if (isAttack && bossDef.armor && dmg >= 3) {
      dmg = Math.max(1, dmg - bossDef.armor);
    }
    if (c.kind === 'duel') {
      const prevented = Math.min(dmg, c.bossShield || 0);
      c.bossShield = (c.bossShield || 0) - prevented;
      dmg -= prevented;
    }
    c.bossHp = Math.max(0, c.bossHp - dmg);
    if (dmg > run.maxHit) run.maxHit = dmg;
    if (sourceLabel) pushLog(c, `${sourceLabel} → ${c.bossName} −${dmg} HP`);
    emitFx({ target: 'boss', text: `-${dmg}`, kind: 'dmg' });

    if (bossDef.onDamaged === 'summon_rat' && !c.bossDamagedThisTurn && c.bossHp > 0 && c.bossBoard.length < MAX_BOARD) {
      c.bossDamagedThisTurn = true;
      const rat = spawnToken({ name: 'Cheese Rat', sprite: 'rat', icon: '🐭', atk: 1, hp: 1, kw: ['haste'] }, null, false);
      c.bossBoard.push(rat);
      pushLog(c, `${c.bossName} spawned a Cheese Rat!`);
    }
    checkPhaseTwo(run);
    checkCombatEnd(run);
    return dmg;
  }

  function dealDamageToPlayer(run, amount, sourceLabel = '') {
    const c = run.combat;
    if (!c || amount <= 0) return 0;
    let dmg = Math.round(amount);
    if (c.shieldLeft > 0) {
      const held = Math.min(c.shieldLeft, dmg);
      c.shieldLeft -= held;
      dmg -= held;
      if (held > 0) emitFx({ target: 'player', text: `🥗 -${held}`, kind: 'buff' });
    }
    if (c.garlicWardLeft > 0) {
      const absorbed = Math.min(c.garlicWardLeft, dmg);
      c.garlicWardLeft -= absorbed;
      dmg -= absorbed;
      if (absorbed > 0) emitFx({ target: 'player', text: `🛡️ -${absorbed}`, kind: 'buff' });
    }
    if (dmg <= 0) return 0;
    run.playerHp = Math.max(0, run.playerHp - dmg);
    if (sourceLabel) pushLog(c, `${sourceLabel} hits you for ${dmg}!`);
    emitFx({ target: 'player', text: `-${dmg} ❤️`, kind: 'dmg' });

    if (run.playerHp <= 0 && hasRelic(run, 'nine_lives') && !run.nineLivesUsed) {
      run.nineLivesUsed = true;
      run.playerHp = 6;
      c.bossBoard = c.bossBoard.filter(u => u.hp > 3);
      pushLog(c, '🐱 Nine Lives saved you at 6 HP!');
      emitFx({ target: 'player', text: '🐱 NINE LIVES!', kind: 'heal' });
    }
    checkCombatEnd(run);
    return dmg;
  }

  function healPlayer(run, amount) {
    if (amount <= 0) return 0;
    const before = run.playerHp;
    run.playerHp = Math.min(run.playerMaxHp, run.playerHp + Math.round(amount));
    const gained = run.playerHp - before;
    if (gained > 0) emitFx({ target: 'player', text: `+${gained} ❤️`, kind: 'heal' });
    return gained;
  }

  function cleanDeadUnits(run) {
    const c = run.combat;
    if (!c) return;
    let deaths = 0;
    const deadMine = [];
    const deadFoes = [];
    const keptP = [];
    for (const u of c.playerBoard) {
      if (u.hp <= 0) { deaths += 1; deadMine.push(u); }
      else keptP.push(u);
    }
    const keptB = [];
    for (const u of c.bossBoard) {
      if (u.hp <= 0) {
        deaths += 1;
        deadFoes.push(u);
        if (hasRelic(run, 'tip_jar')) {
          run.coins += 2;
          emitFx({ target: 'player', text: '+2 🪙', kind: 'coin' });
        }
      } else keptB.push(u);
    }
    c.playerBoard = keptP;
    c.bossBoard = keptB;
    for (const u of deadMine) {
      if (c.kind === 'duel') moveDuelCard(c, u.uid);
      if (u.walkerUid && c.walkers) {
        const w = c.walkers.find(x => x.uid === u.walkerUid);
        if (w) {
          if (c.kind === 'duel') moveDuelCard(c, w.uid);
          pushLog(c, `${w.name} falls with the cat form`);
          c.walkers = c.walkers.filter(x => x !== w);
        }
      }
    }

    // Keep declared attackers & reaction pairings in sync if a creature died mid-combat
    if (c.declaredAttackers && c.declaredAttackers.length) {
      c.declaredAttackers = c.declaredAttackers.filter(uid => c.playerBoard.some(u => u.uid === uid));
    }
    if (c.attackPairings && c.attackPairings.length) {
      for (const p of c.attackPairings) {
        if (p.blockerUid && !c.bossBoard.some(u => u.uid === p.blockerUid)) {
          p.blockerUid = null;
        }
      }
      c.attackPairings = c.attackPairings.filter(p => c.playerBoard.some(u => u.uid === p.attackerUid));
    }

    // An attacker that dies (or is sent home) leaves the attack. A blocker that dies
    // while blocks are still being chosen is free to be replaced; once blocks are
    // locked in, the attacker it stopped stays stopped.
    if (c.incomingAttackers && c.incomingAttackers.length) {
      c.incomingAttackers = c.incomingAttackers.filter(e => c.bossBoard.some(u => u.uid === e.attackerUid));
      if (c.subPhase === 'block') {
        for (const e of c.incomingAttackers) {
          if (e.blockerUid && !c.playerBoard.some(u => u.uid === e.blockerUid)) e.blockerUid = null;
        }
      }
    }

    if (deaths > 0 && hasRelic(run, 'truffle_shaver') && c.bossHp > 0) {
      dealDamageToBoss(run, deaths * 2, '🍄 Truffle Shaver');
    }
    for (const u of deadMine) fireEvent(run, 'cat_dies', { unit: u });
    for (const u of deadFoes) fireEvent(run, 'foe_dies', { unit: u });
  }

  function checkCombatEnd(run) {
    const c = run.combat;
    if (!c || run.phase !== 'combat') return;
    if (c.bossHp <= 0 && c.kind === 'duel') run.phase = 'victory';
    else if (c.bossHp <= 0) winCombat(run);
    else if (run.playerHp <= 0) {
      run.phase = 'defeat';
      pushLog(c, `Defeated by ${c.bossName}.`);
    }
  }

  function winCombat(run) {
    const c = run.combat;
    const kind = c.kind || 'fight';
    run.fightsWon += 1;
    c.declaredAttackers = [];
    c.attackPairings = [];
    c.incomingAttackers = [];
    if (kind === 'boss') {
      run.bossesDefeated.push(c.bossName);
      run.actClears.push({ act: run.actIndex + 1, boss: c.bossName, hp: Math.max(0, run.playerHp), damage: null });
      if (run.actIndex + 1 >= ACTS.length) {
        run.phase = 'victory';
        pushLog(c, '🏆 VICTORY! Every rival pizzeria has fallen!');
        return;
      }
    } else if (kind === 'elite') run.elitesDefeated.push(c.bossName);

    const base = { fight: 7, ambush: 12, elite: 15, boss: 24 }[kind] + run.actIndex * 2;
    const interest = Math.min(hasRelic(run, 'tip_jar') ? 8 : 5, Math.floor(run.coins / 5));
    run.coins += base + interest;
    let healed;
    if (kind === 'boss') {
      run.playerMaxHp += BOSS_MAXHP_GAIN;
      healed = healPlayer(run, run.playerMaxHp);
    } else healed = healPlayer(run, kind === 'elite' ? ELITE_HEAL : FIGHT_HEAL);

    const reward = {
      kind, foeName: c.bossName, foeSprite: c.bossSprite, base, interest, coins: base + interest, healed,
      relic: null, relicCoins: 0, relicChoices: null, relicTaken: null, cards: cardChoices(run, kind), cardTaken: null,
    };
    if (kind === 'elite') {
      reward.relic = grantRelic(run);
      if (!reward.relic) {
        reward.relicCoins = 15;
        run.coins += 15;
      }
    }
    if (kind === 'boss') reward.relicChoices = shuffle(RELIC_DEFS.filter(r => !hasRelic(run, r.id))).slice(0, 3).map(r => r.id);
    run.reward = reward;
    run.phase = 'reward';
    pushLog(c, `${c.bossName} is defeated!`);
  }

  // --- Effects, priority and the stack ---------------------------------------------
  // Priority works the way Magic's does. An Instant, a Flash cat or an ability on one
  // of your cats can be used whenever you hold priority: in your own turn, while the
  // blocks are chosen, and on the Boss's turn at the points where the game pauses for
  // you (a Boss spell waiting on the stack, the start of its combat, blocks locked in
  // before damage, its end step). Creatures, auras, sorceries and Pantry cards need
  // your own main phase. What you cast resolves at once (the Boss never holds an
  // answer), but a Boss spell waits on the stack where Curdle can still counter it.
  const PRIORITY_PHASES = ['player', 'react', 'block', 'boss'];
  const isInstantSpeed = st => st.def.instant === true || st.kw.includes('flash');
  const bossSpellsOnStack = c => (c.stack || []).filter(i => i.owner === 'boss' && i.type === 'spell');
  const legendaryInPlay = (c, def) => !!def.legendary && (c.playerBoard.concat(c.walkers || [])).some(u => u.cardId === def.id && u.name === def.name);
  // The ability a cat (or an Enchantment) on the table has, if it is the card it says it is
  // (not a copy a rival franchised).
  const abilityOf = u => {
    if (!u) return null;
    if (u.isEnchant) {
      const d = CARDS[u.cardId];
      return (d && d.ability) || null;
    }
    const def = u.cardId ? CARDS[u.cardId] : null;
    return def && def.ability && def.name === u.name ? def.ability : null;
  };

  // The catalogue rewards, shops and mystery orders draw from: Pantry cards are handed
  // out separately, and a legendary cat already in the deck is not offered twice.
  const catalogue = run => CARD_DEFS.filter(d => !isPantryDef(d) && !(d.legendary && run.deck.some(c => c.id === d.id)));

  // --- Walkers, Enchantments and events ----------------------------------------------------
  // A Walker is one of the house cats at planeswalker strength: she comes down with Loyalty,
  // may use one loyalty ability a turn in your own main phase (+ adds Loyalty, − spends it)
  // and is spent when it runs out. An Enchantment is a permanent: it stays for the fight and
  // has a rule that changes the game ("static"), things it does when something happens
  // ("triggers") and sometimes an ability to use.
  const walkerDef = u => {
    const def = u && u.cardId ? CARDS[u.cardId] : null;
    return def && def.walker && def.name === u.name ? def : null;
  };
  const walkersOf = c => c.walkers || [];

  // What your Enchantments and Walkers add up to for one rule (spell_power, extra_pantry...).
  function staticSum(run, key) {
    const c = run && run.combat;
    if (!c) return 0;
    let n = 0;
    for (const e of c.enchants || []) {
      const d = CARDS[e.cardId];
      if (d && d.static && d.static[key]) n += d.static[key];
    }
    for (const u of c.walkers || []) {
      const d = walkerDef(u);
      if (d && d.passive && d.passive[key]) n += d.passive[key];
    }
    return n;
  }

  // Who a trigger is aimed at; false when it wants a target and there is none.
  function triggerTarget(c, t, ctx, rng) {
    if (t.target === 'boss') return { kind: 'boss' };
    if (t.target === 'random_cat') return c.playerBoard.length ? { kind: 'friendly_creature', uid: pick(c.playerBoard, rng).uid } : false;
    if (t.target === 'event') return ctx.unit ? { kind: 'friendly_creature', uid: ctx.unit.uid } : false;
    return null;
  }

  // Something happened (a spell was cast, a cat arrived or died, an attack...): let the
  // Enchantments that were waiting for it do their thing.
  function fireEvent(run, name, ctx = {}, rng = Math.random) {
    const c = run.combat;
    if (!c || run.phase !== 'combat' || !(c.enchants || []).length || (c.eventDepth || 0) >= 3) return;
    c.eventDepth = (c.eventDepth || 0) + 1;
    try {
      for (const e of c.enchants.slice()) {
        const def = CARDS[e.cardId];
        for (const t of (def && def.triggers) || []) {
          if (t.on !== name || run.phase !== 'combat') continue;
          const ref = triggerTarget(c, t, ctx, rng);
          if (ref === false) continue;
          emitFx({ target: 'player', text: def.icon, kind: 'buff' });
          applyEffect(run, t.effect, { name: def.name, bonus: 0, mult: 1, unit: null, holder: e, event: ctx }, ref, rng);
        }
      }
    } finally {
      c.eventDepth -= 1;
    }
  }

  // Why a Walker's loyalty ability cannot be used now ('' when it can).
  function loyaltyProblem(run, u, idx) {
    const c = run.combat;
    if (!c || run.phase !== 'combat') return 'Not your turn';
    const def = walkerDef(u);
    const ab = def && def.loyaltyAbilities && def.loyaltyAbilities[idx];
    if (!ab) return 'No such ability';
    if (c.subPhase !== 'player') return 'Loyalty abilities are for your own main phase';
    const cap = 1 + staticSum(run, 'walker_extra');
    const uses = u.loyaltyTurn === c.turnId ? (u.loyaltyUses || 0) : 0;
    if (uses >= cap) return cap > 1 ? 'Out of loyalty abilities this turn' : 'One loyalty ability a turn';
    if ((u.loyalty || 0) + ab.delta < 0) return `Needs ${-ab.delta} Loyalty`;
    if (ab.target === 'enemy_creature' && !c.bossBoard.length) return 'No enemy minion to aim at';
    if (ab.target === 'friendly_creature' && !c.playerBoard.length) return 'You have no cat to aim at';
    if ([].concat(ab.effect).some(e => e.type === 'animate') && c.playerBoard.some(x => x.walkerUid === u.uid)) return `${u.name} is already a cat`;
    if ([].concat(ab.effect).some(e => e.type === 'ramp')) return heatBoostProblem(run);
    return '';
  }

  function activateLoyalty(run, unitUid, idx, targetRef = null, rng = Math.random) {
    const c = run.combat;
    const u = c && (c.walkers || []).find(x => x.uid === unitUid);
    if (!u) return { ok: false, reason: 'Not on the table' };
    const problem = loyaltyProblem(run, u, idx);
    if (problem) return { ok: false, reason: problem };
    const ab = walkerDef(u).loyaltyAbilities[idx];
    if (ab.target === 'friendly_creature' && (!targetRef || !c.playerBoard.some(x => x.uid === targetRef.uid))) return { ok: false, reason: 'Tap one of your cats' };
    if (ab.target === 'enemy_creature' && (!targetRef || !c.bossBoard.some(x => x.uid === targetRef.uid))) return { ok: false, reason: 'Tap an enemy minion' };
    if (ab.target === 'any_enemy' && (!targetRef || (targetRef.kind !== 'boss' && !c.bossBoard.some(x => x.uid === targetRef.uid)))) return { ok: false, reason: 'Tap the Boss or an enemy minion' };
    if (u.loyaltyTurn !== c.turnId) { u.loyaltyTurn = c.turnId; u.loyaltyUses = 0; }
    u.loyaltyUses += 1;
    u.loyalty = (u.loyalty || 0) + ab.delta;
    pushLog(c, `${u.name}: ${ab.name} (${ab.delta > 0 ? '+' : ''}${ab.delta})`);
    emitFx({ target: 'ally', uid: u.uid, kind: 'cast', tint: COLORS[u.color] ? COLORS[u.color].glow : '#fff' });
    applyEffect(run, ab.effect, { name: ab.name, bonus: 0, mult: u.holoMult || 1, unit: u }, targetRef, rng);
    cleanWalkers(run);
    checkCombatEnd(run);
    return { ok: true };
  }

  // A Walker whose Loyalty has run out is spent. A cat it turned itself into for good stays;
  // one it turned into for a turn goes with it.
  function cleanWalkers(run) {
    const c = run.combat;
    if (!c || !c.walkers) return;
    const gone = c.walkers.filter(w => w.loyalty <= 0);
    if (!gone.length) return;
    c.walkers = c.walkers.filter(w => w.loyalty > 0);
    for (const w of gone) {
      pushLog(c, `${w.name} is spent and curls up`);
      for (const u of c.playerBoard) {
        if (u.walkerUid !== w.uid) continue;
        if (u.temp) u.hp = 0;
        else u.walkerUid = null;
      }
    }
    cleanDeadUnits(run);
  }

  // A buff to a cat on the table; "eot" ones wear off when the turn ends.
  function addBuff(u, atk, hp, kws, until) {
    u.atk += atk;
    u.hp += hp;
    u.maxHp += hp;
    const added = [];
    for (const k of kws || []) {
      if (!u.kw.includes(k)) { u.kw.push(k); added.push(k); }
    }
    if (until === 'eot') {
      const t = u.eot || (u.eot = { atk: 0, hp: 0, kw: [] });
      t.atk += atk;
      t.hp += hp;
      t.kw.push(...added);
    }
  }

  // The end of every turn: "until end of turn" effects wear off, and damage on ordinary
  // creatures heals (as in Magic). A dark Walker's Loyalty is not damage, so it stays.
  function expireEot(units) {
    for (const u of units) {
      const t = u.eot;
      if (t) {
        u.eot = null;
        u.atk -= t.atk;
        u.maxHp -= t.hp;
        u.hp = Math.min(u.hp, u.maxHp);
        u.kw = u.kw.filter(k => !t.kw.includes(k));
      }
      if (u.hp > 0 && u.hp < u.maxHp && !u.dark) u.hp = u.maxHp;
    }
  }

  const MANA_COLORS = Object.keys(PANTRY_FOR);
  const manaPips = (def, cost = def.cost) => MANA_COLORS.includes(def.color) && cost > 0 ? 1 : 0;
  const manaTotal = mana => Object.values(mana).reduce((sum, count) => sum + count, 0);

  function refillMana(c) {
    c.mana = { wild: 1 };
    for (const id of c.pantryRow || []) {
      const color = CARDS[id]?.color;
      if (MANA_COLORS.includes(color)) c.mana[color] = (c.mana[color] || 0) + 1;
    }
    // A Heat tax or a migrated mid-turn save may have less than a full refill.
    drainMana(c.mana, Math.max(0, manaTotal(c.mana) - c.heat));
  }

  function drainMana(mana, amount) {
    const order = [...MANA_COLORS].sort((a, b) => (mana[b] || 0) - (mana[a] || 0));
    for (const color of [...order, 'wild']) {
      const spent = Math.min(amount, mana[color] || 0);
      if (spent) mana[color] -= spent;
      amount -= spent;
      if (!amount) break;
    }
  }

  function manaProblem(c, stats) {
    if (stats.cost > c.heat) return 'Not enough Heat';
    const color = stats.def.color;
    if (c.mana && manaPips(stats.def, stats.cost) && !(c.mana[color] || c.mana.wild)) {
      return 'Need ' + COLORS[color].name + ' mana';
    }
    return '';
  }

  function spendHeat(c, cost, def = {}) {
    if (c.mana && cost > 0) {
      let generic = cost;
      if (manaPips(def, cost)) {
        const source = c.mana[def.color] ? def.color : 'wild';
        c.mana[source] -= 1;
        generic -= 1;
      }
      const neutral = Math.max(0, c.heat - (cost - generic) - manaTotal(c.mana));
      drainMana(c.mana, Math.max(0, generic - neutral));
    }
    c.heat -= cost;
  }

  function gainHeat(c, max, now, color = null) {
    c.maxHeat = Math.min(MAX_HEAT, c.maxHeat + max);
    const gained = Math.min(MAX_HEAT - c.heat, now);
    c.heat += gained;
    if (c.mana && color) c.mana[color] = (c.mana[color] || 0) + gained;
  }

  // Raising the maximum Heat is the turn's one "land drop": a free Pantry card or one of
  // the costed accelerants (Preheat, Second Oven, Basil Druid, Feast), never both.
  // (Rosa's passive makes room for a second.)
  const heatBoostsAllowed = run => 1 + staticSum(run, 'extra_pantry');
  const raisesMaxHeat = def => !!def && (def.kind === 'mana'
    || [].concat(def.effect || []).some(e => e.type === 'ramp') || !!(def.etb && def.etb.type === 'ramp'));
  function heatBoostProblem(run) {
    const room = heatBoostsAllowed(run);
    if ((run.combat.pantryCount || 0) < room) return '';
    return room > 1 ? 'No more Heat boosts this turn' : 'Max Heat is already raised this turn';
  }
  function noteHeatBoost(c) {
    c.pantryCount = (c.pantryCount || 0) + 1;
    c.pantryDropped = true;
  }

  // Why a card in hand cannot be played right now ('' when it can). Whether it has a
  // legal target is checked here; which target it is aimed at is checked by playCard.
  function playability(run, inst) {
    const c = run.combat;
    if (!c || run.phase !== 'combat' || !PRIORITY_PHASES.includes(c.subPhase)) return 'Not your turn';
    const st = cardStats(inst, run);
    const def = st.def;
    const main = c.subPhase === 'player';
    const payment = manaProblem(c, st);
    if (def.kind === 'curse') {
      if (!main) return 'Only in your own turn';
      if (st.cost == null) return `${def.name} cannot be played`;
      return payment;
    }
    if (def.kind === 'mana') {
      if (!main) return 'Pantry cards are stocked in your own turn';
      const boost = heatBoostProblem(run);
      if (boost) return boost;
      if (c.maxHeat >= MAX_HEAT) return 'The pantry is full';
      return '';
    }
    if (def.kind === 'enchant') {
      if (!main) return 'Enchantments are cast in your own turn';
      if (payment) return payment;
      if ((c.enchants || []).length >= MAX_ENCHANTS) return `Enchantment row full (max ${MAX_ENCHANTS})`;
      return '';
    }
    if (def.kind === 'walker') {
      if (!main) return 'Walkers are cast in your own turn';
      if (payment) return payment;
      if (legendaryInPlay(c, def)) return `${def.name} is already in play`;
      if ((c.walkers || []).length >= MAX_WALKERS) return `Walker row full (max ${MAX_WALKERS})`;
      return '';
    }
    if (!main && !isInstantSpeed(st)) return 'Only Instants and Flash cards can be cast now';
    if (raisesMaxHeat(def)) {
      const boost = heatBoostProblem(run);
      if (boost) return boost;
    }
    if (payment) return payment;
    if (def.kind === 'creature') {
      if (c.playerBoard.length >= MAX_BOARD) return 'Skillet full (max 5 cats)';
      if (legendaryInPlay(c, def)) return `${def.name} is already in play`;
      return '';
    }
    if (def.target === 'friendly_creature' && !c.playerBoard.length) return 'You have no cat to aim at';
    if (def.target === 'enemy_creature' && !c.bossBoard.length) return 'No enemy minion to aim at';
    if (def.target === 'stack_spell' && !bossSpellsOnStack(c).length) return 'Nothing to counter right now';
    return '';
  }

  // Why an ability cannot be used right now ('' when it can).
  function abilityProblem(run, u) {
    const c = run.combat;
    if (!c || run.phase !== 'combat' || !PRIORITY_PHASES.includes(c.subPhase)) return 'Not your turn';
    const ab = abilityOf(u);
    if (!ab) return 'No ability';
    if (!u.isEnchant) {
      if (ab.tap && u.sick) return `${u.name} only just arrived`;
      if (ab.tap && (u.tapped || u.frozen > 0)) return `${u.name} is tapped`;
    }
    if (ab.once && u.usedTurn === c.turnId) return 'Once a turn';
    if (c.heat < ab.cost) return 'Need more Oven Heat 🔥';
    if (ab.counters && (u.counters || 0) < ab.counters) return `Needs ${ab.counters} counters`;
    if (ab.target === 'enemy_creature' && !c.bossBoard.length) return 'No enemy minion to aim at';
    if ((ab.target === 'friendly_creature' || ab.sacrifice === 'target') && !c.playerBoard.length) return 'You have no cat to aim at';
    if ([].concat(ab.effect).some(e => e.type === 'add_loyalty') && !walkersOf(c).length) return 'You have no Walker cat';
    if ([].concat(ab.effect).some(e => e.type === 'ramp')) return heatBoostProblem(run);
    return '';
  }

  // Is there anything worth stopping the Boss's turn for?
  function playerCanRespond(run) {
    const c = run.combat;
    if (!c) return false;
    const spell = c.hand.some(inst => isInstantSpeed(cardStats(inst, run)) && !playability(run, inst));
    return spell || c.playerBoard.concat(c.enchants || []).some(u => { const ab = abilityOf(u); return ab && !ab.mana && !abilityProblem(run, u); });
  }

  // `ctx` says what is casting: { name, bonus, mult, unit }, bonus and mult being the
  // spell power an enhancement or relic adds, unit the cat an ability belongs to.
  function applyEffect(run, eff, ctx, targetRef, rng = Math.random) {
    const c = run.combat;
    const name = ctx.name;
    const scaleDmg = (base) => Math.ceil((base + ctx.bonus) * ctx.mult);
    const ally = () => (targetRef ? c.playerBoard.find(x => x.uid === targetRef.uid) : null);
    const foe = () => (targetRef ? c.bossBoard.find(x => x.uid === targetRef.uid) : null);

    if (Array.isArray(eff)) {
      for (const one of eff) {
        if (run.phase !== 'combat') break;
        applyEffect(run, one, ctx, targetRef, rng);
      }
      return;
    }
    if (eff.type === 'damage') {
      const dmg = scaleDmg(eff.val);
      if (targetRef && targetRef.kind === 'boss') {
        dealDamageToBoss(run, dmg, name);
      } else if (targetRef && targetRef.kind === 'enemy_creature') {
        const u = foe();
        if (u) {
          u.hp -= dmg;
          if (dmg > run.maxHit) run.maxHit = dmg;
          emitFx({ target: 'enemy', uid: u.uid, text: `-${dmg}`, kind: 'dmg' });
          pushLog(c, `${name} → ${u.name} −${dmg}`);
          cleanDeadUnits(run);
        }
      }
    } else if (eff.type === 'cutter_dmg') {
      const dmg = scaleDmg(eff.val);
      run.coins += eff.coins;
      emitFx({ target: 'player', text: `+${eff.coins} 🪙`, kind: 'coin' });
      if (targetRef && targetRef.kind === 'boss') {
        dealDamageToBoss(run, dmg, name);
      } else if (targetRef && targetRef.kind === 'enemy_creature') {
        const u = foe();
        if (u) {
          u.hp -= dmg;
          emitFx({ target: 'enemy', uid: u.uid, text: `-${dmg}`, kind: 'dmg' });
          cleanDeadUnits(run);
        }
      }
    } else if (eff.type === 'drain') {
      const dmg = scaleDmg(eff.val);
      let dealt = 0;
      if (targetRef && targetRef.kind === 'boss') {
        dealt = dealDamageToBoss(run, dmg, name);
      } else if (targetRef && targetRef.kind === 'enemy_creature') {
        const u = foe();
        if (u) {
          u.hp -= dmg;
          dealt = dmg;
          emitFx({ target: 'enemy', uid: u.uid, text: `-${dmg}`, kind: 'dmg' });
          cleanDeadUnits(run);
        }
      }
      if (dealt > 0) healPlayer(run, dealt);
    } else if (eff.type === 'aoe_all_enemies') {
      const dmg = scaleDmg(eff.val);
      for (const u of c.bossBoard) u.hp -= dmg;
      emitFx({ target: 'enemy', text: `🔥 -${dmg} ALL`, kind: 'dmg' });
      cleanDeadUnits(run);
      dealDamageToBoss(run, dmg, name);
    } else if (eff.type === 'drain_aoe') {
      const dmg = scaleDmg(eff.val);
      let hits = 0;
      for (const u of c.bossBoard) { u.hp -= dmg; hits += 1; }
      cleanDeadUnits(run);
      dealDamageToBoss(run, dmg, name);
      hits += 1;
      healPlayer(run, hits);
    } else if (eff.type === 'buff' || eff.type === 'buff_self') {
      const u = eff.type === 'buff_self' ? ctx.unit : ally();
      if (u) {
        const half = ctx.bonus > 0 ? Math.floor(ctx.bonus / 2) : 0;
        const addAtk = (eff.atk || 0) + half;
        const addHp = (eff.hp || 0) + half;
        addBuff(u, addAtk, addHp, eff.kw, eff.until);
        emitFx({ target: 'ally', text: `+${addAtk}/+${addHp}`, kind: 'buff' });
      }
    } else if (eff.type === 'grow_self') {
      const u = ctx.unit;
      if (u) {
        addBuff(u, eff.atk, eff.hp, [], null);
        emitFx({ target: 'ally', text: `+${eff.atk}/+${eff.hp}`, kind: 'buff' });
      }
    } else if (eff.type === 'double_atk') {
      const u = ally();
      if (u) {
        u.atk = Math.max(1, u.atk * 2);
        u.hp += 2;
        u.maxHp += 2;
        if (!u.kw.includes('trample')) u.kw.push('trample');
        emitFx({ target: 'ally', text: `2× ATK!`, kind: 'buff' });
      }
    } else if (eff.type === 'summon') {
      for (let i = 0; i < eff.count; i += 1) {
        if (c.playerBoard.length >= MAX_BOARD) break;
        const tok = spawnToken({ cardId: 'pep_prowler', ...eff.token }, run, true);
        if (hasRelic(run, 'litter_mult')) tok.atk += c.playerBoard.length;
        c.playerBoard.push(tok);
        fireEvent(run, 'cat_enters', { unit: tok }, rng);
      }
      emitFx({ target: 'ally', text: `+${eff.count} KITTENS!`, kind: 'buff' });
    } else if (eff.type === 'team_buff_heal') {
      for (const u of c.playerBoard) {
        u.atk += eff.atk;
        u.hp += eff.hp;
        u.maxHp += eff.hp;
      }
      healPlayer(run, eff.heal + ctx.bonus);
      emitFx({ target: 'ally', text: `TEAM +${eff.atk}/+${eff.hp}`, kind: 'buff' });
    } else if (eff.type === 'draw') {
      const got = drawCards(c, eff.val, rng);
      emitFx({ target: 'player', text: `+${got} CARDS`, kind: 'buff' });
    } else if (eff.type === 'heal_draw') {
      healPlayer(run, eff.heal + ctx.bonus);
      const got = drawCards(c, eff.draw, rng);
      if (got) emitFx({ target: 'player', text: `+${got} CARD`, kind: 'buff' });
    } else if (eff.type === 'blood_draw') {
      dealDamageToPlayer(run, eff.dmg, name);
      drawCards(c, eff.draw, rng);
      c.heat = Math.min(MAX_HEAT, c.heat + eff.heat);
    } else if (eff.type === 'bounce_draw') {
      const idx = targetRef ? c.bossBoard.findIndex(x => x.uid === targetRef.uid) : -1;
      if (idx >= 0) {
        const [removed] = c.bossBoard.splice(idx, 1);
        if (c.kind === 'duel') c.bouncedCards.push(removed.uid);
        if (c.attackPairings && c.attackPairings.length) {
          for (const p of c.attackPairings) {
            if (p.blockerUid === removed.uid) p.blockerUid = null;
          }
        }
        // Sent home mid-attack: it is out of the attack.
        c.incomingAttackers = (c.incomingAttackers || []).filter(e => e.attackerUid !== removed.uid);
        emitFx({ target: 'enemy', text: 'BOUNCED! 💨', kind: 'buff' });
      }
      drawCards(c, 1, rng);
    } else if (eff.type === 'freeze_all') {
      for (const u of c.bossBoard) u.frozen = Math.max(u.frozen, 1);
      drawCards(c, 1, rng);
      emitFx({ target: 'enemy', text: '🧊 FROZEN!', kind: 'buff' });
    } else if (eff.type === 'tap_foe') {
      const u = foe();
      if (u) {
        u.tapped = true;
        emitFx({ target: 'enemy', uid: u.uid, text: '💤 TAPPED', kind: 'buff' });
        pushLog(c, `${name}: ${u.name} is tapped down`);
      }
    } else if (eff.type === 'clone_ally') {
      const u = ally();
      const def = u && u.cardId ? CARDS[u.cardId] : null;
      if (def && def.legendary && def.name === u.name) {
        pushLog(c, `${u.name} is one of a kind: it cannot be copied`);
      } else if (u && c.playerBoard.length < MAX_BOARD) {
        const copy = { ...u, uid: makeUid('u'), kw: u.kw.slice(), enhancements: u.enhancements.slice(), eot: u.eot ? { ...u.eot, kw: u.eot.kw.slice() } : null, sick: !u.kw.includes('haste'), tapped: false };
        c.playerBoard.push(copy);
        emitFx({ target: 'ally', text: '🪞 TWIN!', kind: 'buff' });
      }
    } else if (eff.type === 'ramp') {
      gainHeat(c, eff.max, eff.now);
      noteHeatBoost(c);
      emitFx({ target: 'player', text: `+${eff.max} MAX 🔥`, kind: 'buff' });
      pushLog(c, `${name}: maximum Heat is now ${c.maxHeat}`);
    } else if (eff.type === 'heat') {
      c.heat = Math.min(MAX_HEAT, c.heat + eff.val);
      emitFx({ target: 'player', text: `+${eff.val} 🔥`, kind: 'buff' });
    } else if (eff.type === 'fetch_pantry') {
      let at = -1;
      for (let i = c.drawPile.length - 1; i >= 0 && at < 0; i -= 1) if (isPantry(c.drawPile[i])) at = i;
      if (at >= 0 && c.hand.length < MAX_HAND) {
        const [card] = c.drawPile.splice(at, 1);
        c.hand.push(card);
        emitFx({ target: 'player', text: '+PANTRY CARD', kind: 'buff' });
        pushLog(c, `${name}: fetched ${CARDS[card.id].name}`);
      } else pushLog(c, `${name}: nothing left in the walk-in`);
    } else if (eff.type === 'toppings') {
      const u = ally();
      if (u) {
        const options = [{ atk: 1 }, { hp: 1 }, { atk: 1, hp: 1 }, { kw: 'first_strike' }, { kw: 'lifelink' }, { kw: 'reach' }, { kw: 'trample' }];
        const got = shuffle(options, rng).slice(0, eff.picks);
        const label = got.map(t => (t.kw ? KEYWORDS[t.kw].label : `+${t.atk || 0}/+${t.hp || 0}`));
        for (const t of got) addBuff(u, t.atk || 0, t.hp || 0, t.kw ? [t.kw] : [], null);
        emitFx({ target: 'ally', text: label.join(' '), kind: 'buff' });
        pushLog(c, `${u.name} gets ${label.join(', ')}`);
      }
    } else if (eff.type === 'daily') {
      const pool = catalogue(run).filter(d => d.id !== 'daily_special');
      if (pool.length && c.hand.length < MAX_HAND) {
        const def = pick(pool, rng);
        const special = instantiateCard(def.id);
        special.discount = 1;
        c.hand.push(special);
        emitFx({ target: 'player', text: `📋 ${def.name}`, kind: 'coin' });
        pushLog(c, `Today's special: ${def.name}`);
      }
    } else if (eff.type === 'feta') {
      c.shieldLeft = (c.shieldLeft || 0) + eff.val + ctx.bonus;
      emitFx({ target: 'player', text: `🥗 SHIELD ${c.shieldLeft}`, kind: 'buff' });
      pushLog(c, `${name}: the next ${c.shieldLeft} damage to you this turn is prevented`);
    } else if (eff.type === 'counter') {
      const item = (c.stack || []).find(i => targetRef && i.sid === targetRef.sid);
      if (item) {
        c.stack = c.stack.filter(i => i !== item);
        emitFx({ target: 'boss', text: 'COUNTERED!', kind: 'buff' });
        pushLog(c, `${name} counters ${item.name}!`);
      }
    } else if (eff.type === 'damage_boss') {
      dealDamageToBoss(run, scaleDmg(eff.val), name);
    } else if (eff.type === 'aoe_minions') {
      const dmg = scaleDmg(eff.val);
      if (c.bossBoard.length) {
        for (const u of c.bossBoard) u.hp -= dmg;
        emitFx({ target: 'enemy', text: `🔥 -${dmg} ALL`, kind: 'dmg' });
        cleanDeadUnits(run);
      }
    } else if (eff.type === 'destroy_target') {
      const u = foe();
      if (u) {
        u.hp = 0;
        emitFx({ target: 'enemy', uid: u.uid, text: '☠️ GONE', kind: 'dmg' });
        pushLog(c, `${name} destroys ${u.name}`);
        cleanDeadUnits(run);
      }
    } else if (eff.type === 'destroy_foes') {
      const doomed = c.bossBoard.slice().sort((a, b) => b.atk - a.atk).slice(0, eff.count);
      for (const u of doomed) u.hp = 0;
      if (doomed.length) {
        emitFx({ target: 'enemy', text: `☠️ ${doomed.length} GONE`, kind: 'dmg' });
        cleanDeadUnits(run);
        if (eff.draw && run.phase === 'combat') drawCards(c, doomed.length, rng);
      }
    } else if (eff.type === 'cats_hit_boss') {
      let total = 0;
      for (const u of c.playerBoard.slice()) {
        if (run.phase !== 'combat') break;
        total += dealDamageToBoss(run, effectiveCreatureDamage(u, run, true), '');
      }
      pushLog(c, `${name}: your cats hit ${c.bossName} for ${total}`);
    } else if (eff.type === 'team_buff') {
      for (const u of c.playerBoard) addBuff(u, eff.atk || 0, eff.hp || 0, eff.kw, eff.until);
      emitFx({ target: 'ally', text: `TEAM +${eff.atk || 0}/+${eff.hp || 0}`, kind: 'buff' });
    } else if (eff.type === 'untap_buff') {
      const u = ally();
      if (u) {
        u.tapped = false;
        addBuff(u, eff.atk || 0, 0, eff.kw, 'eot');
        emitFx({ target: 'ally', uid: u.uid, text: `UNTAPPED +${eff.atk || 0}`, kind: 'buff' });
      }
    } else if (eff.type === 'random_keyword') {
      const u = ally();
      if (u) {
        const options = ['flying', 'first_strike', 'lifelink', 'trample', 'reach', 'deathtouch'].filter(k => !u.kw.includes(k));
        if (options.length) {
          const kw = pick(options, rng);
          addBuff(u, 0, 0, [kw], null);
          emitFx({ target: 'ally', uid: u.uid, text: KEYWORDS[kw].label, kind: 'buff' });
          pushLog(c, `${u.name} gains ${KEYWORDS[kw].label}`);
        }
      }
    } else if (eff.type === 'mega_self') {
      if (ctx.unit) {
        addBuff(ctx.unit, 6, 6, ['flying', 'trample', 'lifelink'], null);
        emitFx({ target: 'ally', uid: ctx.unit.uid, text: 'MEGA!', kind: 'buff' });
      }
    } else if (eff.type === 'bite') {
      const src = ctx.unit;
      if (src && targetRef) {
        const dmg = effectiveCreatureDamage(src, run, targetRef.kind === 'boss');
        if (targetRef.kind === 'boss') dealDamageToBoss(run, dmg, name);
        else {
          const u = foe();
          if (u) {
            u.hp -= dmg;
            emitFx({ target: 'enemy', uid: u.uid, text: `-${dmg}`, kind: 'dmg' });
            pushLog(c, `${name} → ${u.name} −${dmg}`);
            if (u.hp <= 0 && src.onKill && src.onKill.type === 'grow_self') addBuff(src, src.onKill.atk, src.onKill.hp, [], null);
            cleanDeadUnits(run);
          }
        }
      }
    } else if (eff.type === 'aoe_atk') {
      const dmg = ctx.unit ? effectiveCreatureDamage(ctx.unit, run, false) : 0;
      if (dmg > 0) {
        for (const u of c.bossBoard) u.hp -= dmg;
        emitFx({ target: 'enemy', text: `🔥 -${dmg} ALL`, kind: 'dmg' });
        cleanDeadUnits(run);
        dealDamageToBoss(run, dmg, name);
      }
    } else if (eff.type === 'freeze_target') {
      const u = foe();
      if (u) {
        u.frozen = Math.max(u.frozen, eff.turns || 1);
        u.tapped = true;
        emitFx({ target: 'enemy', uid: u.uid, text: '🧊 FROZEN!', kind: 'buff' });
      }
    } else if (eff.type === 'animate') {
      // A Walker becomes a creature, for a turn or for good.
      const w = ctx.unit;
      if (w && w.isWalker && !c.playerBoard.some(x => x.walkerUid === w.uid)) {
        if (c.playerBoard.length >= MAX_BOARD) { pushLog(c, `No room on the skillet for ${w.name}`); return; }
        const av = spawnToken({ cardId: w.cardId, name: w.name, icon: w.icon, color: w.color, atk: eff.atk, hp: eff.hp, kw: eff.kw }, null, true);
        av.walkerUid = w.uid;
        av.temp = !eff.perm;
        av.holoMult = w.holoMult || 1;
        c.playerBoard.push(av);
        pushLog(c, `${w.name} becomes a ${eff.atk}/${eff.hp} cat${eff.perm ? ' for good' : ' until end of turn'}`);
        emitFx({ target: 'ally', uid: av.uid, text: eff.perm ? 'MEGA!' : 'AWAKE!', kind: 'buff' });
      }
    } else if (eff.type === 'freeze_foes') {
      for (const u of c.bossBoard) if (!u.dark) u.frozen = Math.max(u.frozen, eff.turns || 1);
      if (c.bossBoard.length) emitFx({ target: 'enemy', text: '🧊 FROZEN!', kind: 'buff' });
    } else if (eff.type === 'heal') {
      healPlayer(run, eff.val + (ctx.bonus || 0));
    } else if (eff.type === 'add_counter') {
      if (ctx.holder) ctx.holder.counters = (ctx.holder.counters || 0) + eff.val;
    } else if (eff.type === 'add_loyalty') {
      for (const u of walkersOf(c)) u.loyalty = (u.loyalty || 0) + eff.val;
      emitFx({ target: 'ally', text: `+${eff.val} LOYALTY`, kind: 'buff' });
    }
  }

  function applyCardEffect(run, cardInst, stats, targetRef, rng = Math.random) {
    const c = run.combat;
    const def = stats.def;
    if (def.effect) {
      applyEffect(run, def.effect, { name: def.name, bonus: stats.spellBonus, mult: stats.holoMult, unit: null }, targetRef, rng);
    }

    if ((cardInst.enhancements || []).includes('charred') && def.kind === 'spell') {
      dealDamageToBoss(run, 2, '🔥 Foil');
    }
    if ((cardInst.enhancements || []).includes('winged') && def.kind === 'spell') {
      drawCards(c, 1, rng);
    }
    if ((cardInst.enhancements || []).includes('ghost_pepper') && def.kind === 'spell') {
      healPlayer(run, 3);
    }
  }

  function resolveCardSpell(run, cardInst, stats, targetRef, rng = Math.random) {
    const c = run.combat;
    const target = { boss: 'boss', enemy_creature: 'enemy', friendly_creature: 'ally' }[targetRef?.kind] || 'player';
    emitFx({ target, uid: targetRef?.uid, kind: 'cast', tint: COLORS[stats.def.color].glow });
    let casts = stats.triggerCount;
    if (stats.def.kind === 'spell' && c.kind !== 'duel') {
      c.spellsCastThisTurn += 1;
      if (c.spellsCastThisTurn === 1 && hasRelic(run, 'double_skillet')) {
        casts += 1;
        emitFx({ target: 'ally', text: '🔥 2× SPELL!', kind: 'coin' });
      }
    }
    for (let t = 0; t < casts; t += 1) {
      if (run.phase !== 'combat') break;
      applyCardEffect(run, cardInst, stats, targetRef, rng);
    }
    if (stats.def.kind === 'spell' && c.kind !== 'duel') {
      fireEvent(run, 'spell', { def: stats.def }, rng);
      if (stats.def.instant) fireEvent(run, 'instant', { def: stats.def }, rng);
    }
  }

  function playCard(run, cardUid, targetRef = null, rng = Math.random, deferSpell = null) {
    const c = run.combat;
    if (!c || run.phase !== 'combat' || !PRIORITY_PHASES.includes(c.subPhase)) {
      return { ok: false, reason: 'Not your turn' };
    }
    const idx = c.hand.findIndex(x => x.uid === cardUid);
    if (idx < 0) return { ok: false, reason: 'Card not in hand' };
    const cardInst = c.hand[idx];
    const stats = cardStats(cardInst, run);
    const why = playability(run, cardInst);
    if (why) return { ok: false, reason: why };

    if (stats.def.kind === 'curse') {
      // Most Curses cannot be played; one that can is simply put out for the fight.
      spendHeat(c, stats.cost, stats.def);
      c.hand.splice(idx, 1);
      c.cardsPlayedThisTurn += 1;
      emitFx({ kind: 'play', cardId: cardInst.id, enh: [] });
      pushLog(c, `Put out the ${stats.def.name}`);
      return { ok: true };
    }
    if (stats.def.kind === 'mana') {
      // Stocked, not cast: it stays on the shelf for the rest of the fight.
      c.hand.splice(idx, 1);
      c.pantryRow.push(cardInst.id);
      noteHeatBoost(c);
      gainHeat(c, 1, 1, stats.def.color);
      emitFx({ kind: 'play', cardId: cardInst.id, enh: [] });
      emitFx({ target: 'player', text: '+1 MAX 🔥', kind: 'buff' });
      pushLog(c, `Stocked ${stats.def.name}: ${c.heat}/${c.maxHeat} 🔥`);
      return { ok: true, pantry: true };
    }
    if (stats.def.kind === 'enchant') {
      // It stays on the table for the rest of the fight.
      spendHeat(c, stats.cost, stats.def);
      c.hand.splice(idx, 1);
      c.cardsPlayedThisTurn += 1;
      c.enchants.push({ uid: makeUid('e'), cardUid: cardInst.uid, cardId: cardInst.id, name: stats.def.name, icon: stats.def.icon, color: stats.def.color, counters: 0, usedTurn: 0, isEnchant: true });
      emitFx({ kind: 'play', cardId: cardInst.id, enh: [] });
      pushLog(c, `Cast ${stats.def.name}`);
      return { ok: true, enchant: true };
    }
    if (stats.def.kind === 'walker') {
      // A permanent, but not a creature: it stands behind the cats and the Boss's minions may attack it.
      spendHeat(c, stats.cost, stats.def);
      c.hand.splice(idx, 1);
      c.cardsPlayedThisTurn += 1;
      const w = { uid: makeUid('w'), cardUid: cardInst.uid, cardId: cardInst.id, name: stats.def.name, icon: stats.def.icon, color: stats.def.color, loyalty: stats.def.loyalty || 0, loyaltyUses: 0, loyaltyTurn: 0, holoMult: stats.holoMult, isWalker: true };
      c.walkers.push(w);
      if (c.kind === 'duel') c.duelCards[w.uid] = cardInst;
      emitFx({ kind: 'play', cardId: cardInst.id, enh: (cardInst.enhancements || []).slice() });
      emitFx({ target: 'ally', uid: w.uid, kind: 'cast', tint: COLORS[stats.def.color].glow });
      pushLog(c, `${stats.def.name} arrives with ${w.loyalty} Loyalty`);
      return { ok: true, walker: true };
    }
    if (stats.def.target === 'friendly_creature' && (!targetRef || !c.playerBoard.some(u => u.uid === targetRef.uid))) {
      return { ok: false, reason: 'Tap one of your cats' };
    }
    if (stats.def.target === 'enemy_creature' && (!targetRef || !c.bossBoard.some(u => u.uid === targetRef.uid))) {
      return { ok: false, reason: 'Tap an enemy minion' };
    }
    if (stats.def.target === 'any_enemy' && (!targetRef || (targetRef.kind !== 'boss' && !c.bossBoard.some(u => u.uid === targetRef.uid)))) {
      return { ok: false, reason: 'Tap the Boss or an enemy minion' };
    }
    if (stats.def.target === 'stack_spell') {
      // There is only ever one thing to counter: the Boss's spell on top of the stack.
      const spells = bossSpellsOnStack(c);
      targetRef = { kind: 'stack', sid: spells[spells.length - 1].sid };
    }

    spendHeat(c, stats.cost, stats.def);
    c.hand.splice(idx, 1);
    if (!deferSpell) c.discardPile.push(cardInst);
    c.cardsPlayedThisTurn += 1;
    emitFx({ kind: 'play', cardId: cardInst.id, enh: (cardInst.enhancements || []).slice() });
    if (c.subPhase !== 'player') pushLog(c, `You respond with ${stats.def.name}`);

    if (stats.coinOnPlay > 0) {
      run.coins += stats.coinOnPlay;
      emitFx({ target: 'player', text: `+${stats.coinOnPlay} 🪙`, kind: 'coin' });
    }

    if (stats.def.kind === 'creature') {
      const unit = spawnUnitFromCard(cardInst, run);
      if (hasRelic(run, 'litter_mult') && c.playerBoard.length > 0) {
        unit.atk += c.playerBoard.length;
      }
      c.playerBoard.push(unit);
      if (c.kind === 'duel') c.duelCards[unit.uid] = cardInst;
      pushLog(c, `Summoned ${unit.name}`);
      fireEvent(run, 'cat_enters', { unit }, rng);
      emitFx({ target: 'ally', uid: unit.uid, kind: 'cast', tint: COLORS[stats.def.color].glow });

      if (stats.def.etb) {
        for (let t = 0; t < stats.triggerCount; t += 1) {
          const etb = stats.def.etb;
          if (etb.type === 'dmg_boss') dealDamageToBoss(run, Math.ceil(etb.val * stats.holoMult), unit.name);
          else if (etb.type === 'heal') healPlayer(run, etb.val);
          else if (etb.type === 'ramp') {
            gainHeat(c, etb.val, etb.val);
            if (t === 0) noteHeatBoost(c);
            emitFx({ target: 'player', text: '+1 MAX 🔥', kind: 'buff' });
          } else if (etb.type === 'draw') {
            drawCards(c, etb.val, rng);
          } else if (etb.type === 'freeze_random' && c.bossBoard.length) {
            const foe = pick(c.bossBoard, rng);
            foe.frozen = Math.max(foe.frozen, 1);
            emitFx({ target: 'enemy', text: '🧊 FROZEN', kind: 'buff' });
          } else if (etb.type === 'return_discard') {
            const pool = c.discardPile.filter(d => d.uid !== cardInst.uid && !isCurse(d));
            if (pool.length && c.hand.length < MAX_HAND) {
              const chosen = pick(pool, rng);
              const dIdx = c.discardPile.indexOf(chosen);
              c.discardPile.splice(dIdx, 1);
              const copy = { ...chosen, enhancements: chosen.enhancements.includes('golden') ? chosen.enhancements.slice() : chosen.enhancements.concat(['golden']) };
              c.hand.push(copy);
              emitFx({ target: 'player', text: '💀 REVIVED!', kind: 'coin' });
            }
          }
        }
      }
    } else {
      if (deferSpell) {
        if (stats.def.kind === 'spell') {
          c.spellsCastThisTurn += 1;
          fireEvent(run, 'spell', { def: stats.def }, rng);
          if (stats.def.instant) fireEvent(run, 'instant', { def: stats.def }, rng);
        }
        deferSpell({ card: cardInst, stats, target: targetRef });
      } else resolveCardSpell(run, cardInst, stats, targetRef, rng);
    }

    if (stats.def.color === 'mozzarella' && hasRelic(run, 'stretchy_cheese')) {
      healPlayer(run, 2);
      if (c.playerBoard.length) {
        const ally = pick(c.playerBoard, rng);
        ally.hp += 2;
        ally.maxHp += 2;
      }
    }
    if (c.cardsPlayedThisTurn === 3 && hasRelic(run, 'full_pie')) {
      for (const u of c.playerBoard) { u.atk += 2; u.hp += 1; u.maxHp += 1; }
      emitFx({ target: 'ally', text: '🍕 FULL PIE +2/+1!', kind: 'coin' });
    }

    checkCombatEnd(run);
    return { ok: true };
  }

  // An ability of a cat or an Enchantment: pay its cost (Heat, a tap, counters, a
  // sacrifice), then it happens. Tap abilities need a cat that has been there since your
  // last turn, as in Magic. An ability that only adds Heat is a mana ability and never needs
  // an answer.
  function activateAbility(run, holderUid, targetRef = null, rng = Math.random) {
    const c = run.combat;
    const u = c && (c.playerBoard.find(x => x.uid === holderUid) || (c.enchants || []).find(x => x.uid === holderUid));
    if (!u) return { ok: false, reason: 'Not on the table' };
    const problem = abilityProblem(run, u);
    if (problem) return { ok: false, reason: problem };
    const ab = abilityOf(u);
    if ((ab.target === 'friendly_creature' || ab.sacrifice === 'target') && (!targetRef || !c.playerBoard.some(x => x.uid === targetRef.uid))) {
      return { ok: false, reason: 'Tap one of your cats' };
    }
    if (ab.target === 'enemy_creature' && (!targetRef || !c.bossBoard.some(x => x.uid === targetRef.uid))) {
      return { ok: false, reason: 'Tap an enemy minion' };
    }
    if (ab.target === 'any_enemy' && (!targetRef || (targetRef.kind !== 'boss' && !c.bossBoard.some(x => x.uid === targetRef.uid)))) {
      return { ok: false, reason: 'Tap the Boss or an enemy minion' };
    }
    spendHeat(c, ab.cost);
    if (ab.tap) u.tapped = true;
    if (ab.once) u.usedTurn = c.turnId;
    if (ab.counters) u.counters -= ab.counters;
    pushLog(c, `${u.name}: ${ab.name}`);
    emitFx({ target: u.isEnchant ? 'player' : 'ally', uid: u.uid, kind: 'cast', tint: COLORS[u.color] ? COLORS[u.color].glow : '#fff' });
    if (ab.sacrifice === 'target') {
      c.playerBoard.find(x => x.uid === targetRef.uid).hp = 0;
      cleanDeadUnits(run);
      targetRef = null;
    } else if (ab.sacrifice === 'self') {
      u.hp = 0;
      cleanDeadUnits(run);
    }
    if (run.phase === 'combat') applyEffect(run, ab.effect, { name: ab.name, bonus: 0, mult: u.holoMult || 1, unit: u.isEnchant ? null : u, holder: u }, targetRef, rng);
    checkCombatEnd(run);
    return { ok: true };
  }

  function canAttackTarget(combat, attacker, targetRef) {
    if (!attacker || attacker.sick || attacker.tapped || attacker.frozen > 0 || attacker.atk <= 0) return false;
    // A dark Walker can be attacked straight past any defender, as in Magic.
    if (targetRef.kind === 'enemy_creature' && combat.bossBoard.some(u => u.dark && u.uid === targetRef.uid)) return true;
    const defenders = combat.bossBoard.filter(u => u.kw.includes('defender'));
    const attackerFlies = attacker.kw.includes('flying');
    const blockingDefenders = attackerFlies
      ? defenders.filter(u => u.kw.includes('flying') || u.kw.includes('reach'))
      : defenders;
    if (blockingDefenders.length > 0) {
      return targetRef.kind === 'enemy_creature' && blockingDefenders.some(u => u.uid === targetRef.uid);
    }
    if (targetRef.kind === 'boss') return true;
    return targetRef.kind === 'enemy_creature' && combat.bossBoard.some(u => u.uid === targetRef.uid);
  }

  function moveDuelCard(c, uid, bounce = false) {
    const card = c.duelCards[uid];
    if (!card) return;
    delete c.duelCards[uid];
    if (bounce && c.hand.length < MAX_HAND) c.hand.push(card);
    else c.discardPile.push(card);
  }

  function damageDuelWalker(run, uid, amount) {
    const c = run.combat;
    const enemy = c.duelRival.combat;
    const walker = enemy.walkers.find(unit => unit.uid === uid);
    if (!walker) return 0;
    walker.loyalty -= amount;
    if (walker.loyalty <= 0) {
      moveDuelCard(enemy, uid);
      enemy.walkers = enemy.walkers.filter(unit => unit.uid !== uid);
      c.bossBoard = c.bossBoard.filter(unit => unit.walkerUid !== uid);
    }
    return amount;
  }

  function resolveCreatureClash(run, attacker, defender, attackerIsPlayer, walkerTarget = null) {
    const c = run.combat;
    const atkDmg = attackerIsPlayer ? effectiveCreatureDamage(attacker, run, false) : Math.max(0, attacker.atk);
    const defDmg = !attackerIsPlayer ? effectiveCreatureDamage(defender, run, false)
      : c.duelRival ? effectiveCreatureDamage(defender, c.duelRival, false) : Math.max(0, defender.atk);
    const atkFS = attacker.kw.includes('first_strike');
    const defFS = defender.kw.includes('first_strike');
    const atkDT = attacker.kw.includes('deathtouch');
    const defDT = defender.kw.includes('deathtouch');
    const atkLL = attacker.kw.includes('lifelink');
    const defLL = defender.kw.includes('lifelink');
    const atkTrample = attacker.kw.includes('trample');

    emitFx({ kind: 'strike', from: attacker.uid, to: defender.uid });
    let trampleOverflow = 0;
    const applyHit = (src, dst, dmg, isDT, isLL, srcIsPlayer) => {
      if (dmg <= 0) return 0;
      const beforeHp = dst.hp;
      dst.hp -= isDT ? Math.max(dmg, dst.hp) : dmg;
      if (srcIsPlayer && dmg > run.maxHit) run.maxHit = dmg;
      if (isLL) {
        if (srcIsPlayer) healPlayer(run, dmg);
        else c.bossHp = Math.min(c.bossMaxHp, c.bossHp + dmg);
      }
      return Math.max(0, dmg - Math.max(0, beforeHp));
    };

    if (atkFS && !defFS) {
      trampleOverflow = applyHit(attacker, defender, atkDmg, atkDT, atkLL, attackerIsPlayer);
      if (defender.hp > 0) applyHit(defender, attacker, defDmg, defDT, defLL, !attackerIsPlayer);
    } else if (defFS && !atkFS) {
      applyHit(defender, attacker, defDmg, defDT, defLL, !attackerIsPlayer);
      if (attacker.hp > 0) trampleOverflow = applyHit(attacker, defender, atkDmg, atkDT, atkLL, attackerIsPlayer);
    } else {
      trampleOverflow = applyHit(attacker, defender, atkDmg, atkDT, atkLL, attackerIsPlayer);
      applyHit(defender, attacker, defDmg, defDT, defLL, !attackerIsPlayer);
    }

    emitFx({ target: attackerIsPlayer ? 'enemy' : 'ally', uid: defender.uid, text: `⚔️ -${atkDmg}`, kind: 'dmg' });

    if (attackerIsPlayer && defender.hp <= 0 && attacker.onKill && attacker.onKill.type === 'grow_self') {
      attacker.atk += attacker.onKill.atk;
      attacker.hp += attacker.onKill.hp;
      attacker.maxHp += attacker.onKill.hp;
    }

    if (atkTrample && trampleOverflow > 0 && defender.hp <= 0) {
      if (walkerTarget) damageDuelWalker(run, walkerTarget, trampleOverflow);
      else if (attackerIsPlayer) dealDamageToBoss(run, trampleOverflow, `${attacker.name} Trample`, true);
      else dealDamageToPlayer(run, trampleOverflow, `${attacker.name} Trample`);
    }

    cleanDeadUnits(run);
  }

  // What an attacking cat's own trigger does, each time it is meant to fire.
  function fireAttackTrigger(run, attacker) {
    const c = run.combat;
    fireEvent(run, 'attack', { unit: attacker });
    if (!attacker.onAttack) return;
    const times = attacker.triggerCount || 1;
    for (let t = 0; t < times; t += 1) {
      const oa = attacker.onAttack;
      if (oa.type === 'grow_self') {
        attacker.atk += oa.atk;
        attacker.hp += oa.hp;
        attacker.maxHp += oa.hp;
      } else if (oa.type === 'coins') {
        run.coins += oa.val;
        emitFx({ target: 'player', text: `+${oa.val} 🪙`, kind: 'coin' });
      } else if (oa.type === 'aoe_enemy') {
        const dmg = Math.ceil(oa.val * (attacker.holoMult || 1));
        for (const foe of c.bossBoard) foe.hp -= dmg;
        emitFx({ target: 'enemy', text: `🔥 -${dmg} ALL`, kind: 'dmg' });
        cleanDeadUnits(run);
      } else if (oa.type === 'ping_boss') {
        dealDamageToBoss(run, Math.ceil(oa.val * (attacker.holoMult || 1)), attacker.name);
      }
    }
  }

  function attackWithCreature(run, attackerUid, targetRef) {
    const c = run.combat;
    if (!c || run.phase !== 'combat' || c.subPhase !== 'player') return { ok: false };
    const attacker = c.playerBoard.find(u => u.uid === attackerUid);
    if (!canAttackTarget(c, attacker, targetRef)) return { ok: false, reason: 'Guarded by a Defender!' };

    attacker.tapped = true;
    fireAttackTrigger(run, attacker);

    if (targetRef.kind === 'boss') {
      emitFx({ kind: 'strike', from: attacker.uid, to: 'boss' });
      const dmg = effectiveCreatureDamage(attacker, run, true);
      const dealt = dealDamageToBoss(run, dmg, attacker.name, true);
      if (dealt > 0 && attacker.kw.includes('lifelink')) healPlayer(run, dealt);
    } else if (targetRef.kind === 'enemy_creature') {
      const defender = c.bossBoard.find(u => u.uid === targetRef.uid);
      if (defender) resolveCreatureClash(run, attacker, defender, true);
    }

    checkCombatEnd(run);
    return { ok: true };
  }

  // --- MTG Declare Attackers -> Opponent Blockers -> Player Reaction Step ----
  function isReadyAttacker(u) {
    return !!(u && !u.sick && !u.tapped && u.frozen <= 0 && u.atk > 0);
  }

  function toggleDeclaredAttacker(run, attackerUid) {
    const c = run.combat;
    if (!c || run.phase !== 'combat' || c.subPhase !== 'player') return false;
    c.declaredAttackers = c.declaredAttackers || [];
    const idx = c.declaredAttackers.indexOf(attackerUid);
    if (idx >= 0) {
      c.declaredAttackers.splice(idx, 1);
      if (c.declaredTargets) delete c.declaredTargets[attackerUid];
      return true;
    }
    const unit = c.playerBoard.find(u => u.uid === attackerUid);
    if (!isReadyAttacker(unit)) return false;
    c.declaredAttackers.push(attackerUid);
    return true;
  }

  function declareAllAttackers(run) {
    const c = run.combat;
    if (!c || run.phase !== 'combat' || c.subPhase !== 'player') return 0;
    c.declaredAttackers = c.playerBoard.filter(isReadyAttacker).map(u => u.uid);
    return c.declaredAttackers.length;
  }

  function chooseBossBlockers(run, attackerUids) {
    const c = run.combat;
    const usedBlockers = new Set();
    const attackers = attackerUids
      .map(uid => c.playerBoard.find(u => u.uid === uid))
      .filter(Boolean);

    // Sort highest-threat attackers first so the Boss blocks the biggest hits
    const ordered = attackers.slice().sort((a, b) => {
      const da = effectiveCreatureDamage(a, run, true) + (a.kw.includes('trample') ? 1 : 0);
      const db = effectiveCreatureDamage(b, run, true) + (b.kw.includes('trample') ? 1 : 0);
      return db - da;
    });

    const map = new Map();
    let incomingUnblocked = ordered.reduce((sum, u) => sum + effectiveCreatureDamage(u, run, true), 0);

    for (const atk of ordered) {
      const atkDmg = effectiveCreatureDamage(atk, run, false);
      const bossDmg = effectiveCreatureDamage(atk, run, true);
      const mustProtectBoss = incomingUnblocked >= c.bossHp || c.bossHp <= 12;

      const legal = c.bossBoard.filter(b => !usedBlockers.has(b.uid) && b.hp > 0 && canBlockAttacker(atk, b));
      let best = null;
      let bestScore = -Infinity;

      for (const blk of legal) {
        const blkKillsAtk = blk.kw.includes('deathtouch') || blk.atk >= atk.hp;
        const atkKillsBlk = atk.kw.includes('deathtouch') || atkDmg >= blk.hp;
        const blkFirstKills = blk.kw.includes('first_strike') && !atk.kw.includes('first_strike') && blkKillsAtk;
        const atkFirstKills = atk.kw.includes('first_strike') && !blk.kw.includes('first_strike') && atkKillsBlk;

        const survives = blkFirstKills || !atkKillsBlk;
        const kills = !atkFirstKills && blkKillsAtk;

        let score = 0;
        if (blk.kw.includes('defender')) score += 45;
        if (kills && survives) score += 50;
        else if (kills) score += 28;
        else if (survives) score += 18;
        else if (mustProtectBoss || bossDmg >= 4) score += 12 + bossDmg;
        else score -= 5; // avoid throwing away a useful attacker against a tiny chip hit

        // Prefer lower-ATK blocker when both survive, or higher-HP defender
        score += blk.hp * 0.5 - blk.atk * 0.3;

        if (score > bestScore) {
          bestScore = score;
          best = blk;
        }
      }

      if (best && bestScore > 0) {
        usedBlockers.add(best.uid);
        map.set(atk.uid, best.uid);
        incomingUnblocked -= bossDmg;
      } else {
        map.set(atk.uid, null);
      }
    }

    return attackerUids
      .filter(uid => c.playerBoard.some(u => u.uid === uid))
      .map(uid => ({ attackerUid: uid, blockerUid: map.get(uid) || null }));
  }

  // Tap the attackers and fire their onAttack triggers.
  function tapAndTrigger(run, attackerUids) {
    const c = run.combat;
    for (const uid of attackerUids) {
      if (run.phase !== 'combat') break;
      const attacker = c.playerBoard.find(u => u.uid === uid);
      if (!attacker) continue;
      attacker.tapped = true;
      fireAttackTrigger(run, attacker);
    }
  }

  // Point every declared attacker at a dark Walker (or, with null, back at the Boss).
  function setAttackTarget(run, targetUid) {
    const c = run.combat;
    if (!c || run.phase !== 'combat' || c.subPhase !== 'player') return false;
    const declared = c.declaredAttackers || [];
    if (!declared.length) return false;
    if (targetUid && !c.bossBoard.some(u => u.dark && u.uid === targetUid)) return false;
    c.declaredTargets = c.declaredTargets || {};
    for (const uid of declared) {
      if (targetUid) c.declaredTargets[uid] = targetUid;
      else delete c.declaredTargets[uid];
    }
    return true;
  }

  function commitAttackers(run, { autoResolveIfIdle = false } = {}) {
    const c = run.combat;
    if (!c || run.phase !== 'combat' || c.subPhase !== 'player') return { ok: false, reason: 'Cannot attack now' };
    const attackerUids = (c.declaredAttackers || []).filter(uid => isReadyAttacker(c.playerBoard.find(u => u.uid === uid)));
    if (!attackerUids.length) return { ok: false, reason: 'Select at least one ready cat to attack' };

    const targets = c.declaredTargets || {};
    c.declaredAttackers = [];
    c.declaredTargets = {};
    tapAndTrigger(run, attackerUids);

    checkCombatEnd(run);
    if (run.phase !== 'combat') return { ok: true, resolved: true, blockers: 0 };

    // Opponent chooses blockers!
    c.attackPairings = chooseBossBlockers(run, attackerUids);
    for (const p of c.attackPairings) p.targetUid = targets[p.attackerUid] || null;
    const blockCount = c.attackPairings.filter(p => p.blockerUid).length;

    // Enter Player Reaction Step whenever opponent blocked OR player has an instant to cast
    if (autoResolveIfIdle && blockCount === 0 && !playerCanRespond(run)) {
      resolveAttackDamage(run);
      return { ok: true, resolved: true, blockers: 0 };
    }

    c.subPhase = 'react';
    pushLog(
      c,
      blockCount > 0
        ? `🛡️ ${c.bossName} assigned ${blockCount} blocker${blockCount === 1 ? '' : 's'}! Cast Instants or Deal Damage.`
        : `⚔️ Attackers unblocked! Cast Combat Tricks or Deal Damage.`,
    );
    return { ok: true, resolved: false, blockers: blockCount };
  }

  function resolveAttackDamage(run) {
    const c = run.combat;
    if (!c || run.phase !== 'combat') return false;
    const pairings = (c.attackPairings || []).slice();
    c.attackPairings = [];

    for (const p of pairings) {
      if (run.phase !== 'combat') break;
      const attacker = c.playerBoard.find(u => u.uid === p.attackerUid);
      if (!attacker || attacker.hp <= 0) continue;
      const blocker = p.blockerUid ? c.bossBoard.find(u => u.uid === p.blockerUid && u.hp > 0) : null;
      if (blocker) {
        resolveCreatureClash(run, attacker, blocker, true);
      } else if (p.targetUid) {
        // Aimed at a dark Walker: the damage comes off its Loyalty.
        const dark = c.bossBoard.find(u => u.uid === p.targetUid && u.hp > 0);
        if (dark) {
          const dmg = effectiveCreatureDamage(attacker, run, false);
          dark.hp -= dmg;
          emitFx({ kind: 'strike', from: attacker.uid, to: dark.uid });
          emitFx({ target: 'enemy', uid: dark.uid, text: `-${dmg}`, kind: 'dmg' });
          pushLog(c, `${attacker.name} attacks ${dark.name}: -${dmg} Loyalty`);
          if (dmg > 0 && attacker.kw.includes('lifelink')) healPlayer(run, dmg);
          cleanDeadUnits(run);
        }
      } else {
        emitFx({ kind: 'strike', from: attacker.uid, to: 'boss' });
        const dmg = effectiveCreatureDamage(attacker, run, true);
        const dealt = dealDamageToBoss(run, dmg, attacker.name, true);
        if (dealt > 0 && attacker.kw.includes('lifelink')) healPlayer(run, dealt);
      }
    }

    if (run.phase === 'combat') {
      c.subPhase = 'player';
    }
    checkCombatEnd(run);
    return true;
  }

  function attackAllBoss(run) {
    const c = run.combat;
    if (!c || run.phase !== 'combat' || c.subPhase !== 'player') return 0;
    let count = 0;
    const ready = c.playerBoard.filter(u => !u.sick && !u.tapped && u.frozen <= 0 && u.atk > 0).map(u => u.uid);
    for (const uid of ready) {
      if (run.phase !== 'combat') break;
      const attacker = c.playerBoard.find(u => u.uid === uid);
      if (!attacker) continue;
      if (canAttackTarget(c, attacker, { kind: 'boss' })) {
        attackWithCreature(run, uid, { kind: 'boss' });
        count += 1;
      } else {
        const def = c.bossBoard.find(u => canAttackTarget(c, attacker, { kind: 'enemy_creature', uid: u.uid }));
        if (def) {
          attackWithCreature(run, uid, { kind: 'enemy_creature', uid: def.uid });
          count += 1;
        }
      }
    }
    return count;
  }

  // Curses still held when the turn ends bite, then drop into the discard pile.
  function burnCurses(run) {
    const c = run.combat;
    const held = c.hand.filter(isCurse);
    if (!held.length) return;
    c.hand = c.hand.filter(x => !held.includes(x));
    c.discardPile.push(...held);
    for (const inst of held) {
      if (run.phase !== 'combat') break;
      const def = CARDS[inst.id], bite = def.endTurn;
      if (bite && bite.type === 'hurt') dealDamageToPlayer(run, bite.val, def.name);
      else if (bite && bite.type === 'coins' && run.coins > 0) {
        run.coins = Math.max(0, run.coins + bite.val);
        pushLog(c, `${def.name} costs you ${-bite.val} coins`);
        emitFx({ target: 'player', text: `${bite.val} 🪙`, kind: 'coin' });
      }
    }
  }

  // --- The Boss's turn, one step at a time -------------------------------------------
  // begin (untap, its passive, new minions) -> cast (a spell goes on the stack) ->
  // combat (before it attacks) -> attackers -> blocks -> damage -> end -> your turn.
  // After most steps the game offers you priority, but only when you could actually
  // answer (an Instant or Flash cat you can pay for, or a cat with a usable ability),
  // and only at the stops you have left on. Blocks are always yours to choose.
  const STOP_MODES = { all: ['spell', 'combat', 'damage', 'end'], key: ['spell', 'damage'], off: [] };
  let _stopMode = 'all';
  const STOP_TEXT = {
    spell: 'Boss spell on the stack: respond, or let it resolve',
    combat: 'The Boss is about to attack: your priority',
    damage: 'Blocks are set, before damage: your priority',
    end: 'The Boss\'s end step: your priority',
  };
  function setStopMode(mode) { if (STOP_MODES[mode]) _stopMode = mode; return _stopMode; }
  function getStopMode() { return _stopMode; }

  function bossSpellBite(run, spell) {
    return spell.val + gritFor(run, run.combat.kind).spell;
  }

  // What a Boss spell will do, in a line, for the stack.
  function bossSpellText(run, spell) {
    const bite = bossSpellBite(run, spell);
    if (spell.type === 'dmg_player') return `${bite} damage to you`;
    if (spell.type === 'drain_player') return `${bite} damage to you; it heals as much`;
    if (spell.type === 'aoe_ally_1' || spell.type === 'aoe_ally_2') return `${spell.val} damage to each of your cats`;
    if (spell.type === 'dmg_strongest_ally') return `${bite} damage to your strongest cat`;
    if (spell.type === 'buff_boss_board') return `+${spell.val}/+${spell.val} to each of its minions`;
    return '';
  }

  function pushBossSpell(run, spell) {
    const c = run.combat;
    c.stack.push({ sid: makeUid('s'), owner: 'boss', type: 'spell', name: spell.name, text: bossSpellText(run, spell), spell });
    pushLog(c, `${c.bossName} casts ${spell.name}`);
    emitFx({ target: 'boss', text: `✨ ${spell.name}`, kind: 'buff' });
  }

  function resolveStackTop(run) {
    const c = run.combat;
    const item = c.stack.pop();
    if (!item) return;
    pushLog(c, `${item.name} resolves`);
    castBossSpell(run, item.spell);
  }

  // Hand the player priority at a stop, if there is a reason to and they want it.
  function offerPriority(run, stop) {
    const c = run.combat;
    if (!STOP_MODES[_stopMode].includes(stop) || !playerCanRespond(run)) return false;
    c.subPhase = 'boss';
    c.stop = stop;
    return true;
  }

  // The player is done responding at a stop: let the stack resolve, then carry on.
  function passPriority(run, rng = Math.random) {
    const c = run.combat;
    if (!c || run.phase !== 'combat' || c.subPhase !== 'boss') return false;
    while (c.stack.length) {
      resolveStackTop(run);
      if (run.phase !== 'combat') return true;
    }
    c.stop = null;
    advanceBossTurn(run, rng);
    return true;
  }

  // --- Dark Walkers -----------------------------------------------------------------------
  // The Boss's side has its own planeswalkers. A dark Walker sits on the Boss's board with
  // Loyalty (its health): every Boss turn it raises its Loyalty by one and does a small mean
  // thing, until it has enough for its ultimate, which hurts. Attack it or burn it down in time.
  // It cannot block or attack, and an attack may go straight past any Defender to reach it.
  function darkPlanFor(run, kind) {
    const act = ACTS[run.actIndex];
    const pool = (act && act.dark) || [];
    if (!pool.length) return null;
    const seq = run.fightSeq || 0;
    // Ordinary fights get one from the second act on (about half of them); elites and rivals always do.
    if ((kind === 'fight' || kind === 'ambush') && (run.actIndex === 0 || seq % 2 !== 0)) return null;
    return {
      turn: 3,
      again: (kind === 'boss' || kind === 'elite') && run.actIndex >= 1 ? 6 : 0,   // a second one, from act 2 on
      first: (seq + run.actIndex) % pool.length,
    };
  }

  function spawnDarkWalker(spec) {
    const u = spawnToken({ name: spec.name, icon: spec.icon, sprite: spec.sprite || 'phantom', color: 'truffle', atk: 0, hp: spec.loyalty, kw: [] }, null, false);
    u.sick = false;
    u.dark = spec.id;
    u.darkSpec = JSON.parse(JSON.stringify(spec));
    return u;
  }

  function maybeCastDarkWalker(run) {
    const c = run.combat;
    const plan = c.darkPlan;
    if (!plan || c.bossBoard.some(u => u.dark)) return;
    const due = (c.darkCasts === 0 && c.turn >= plan.turn) || (c.darkCasts === 1 && plan.again && c.turn >= plan.again);
    if (!due || c.bossBoard.length > MAX_BOARD) return;
    const pool = ACTS[run.actIndex].dark;
    const spec = pool[(plan.first + c.darkCasts) % pool.length];
    c.darkCasts += 1;
    const u = spawnDarkWalker(spec);
    c.bossBoard.push(u);
    pushLog(c, `🕯️ ${c.bossName} calls up ${spec.name} (Loyalty ${spec.loyalty}) — destroy it before it reaches ${spec.ult.cost}!`);
    emitFx({ target: 'enemy', uid: u.uid, text: `🕯️ ${spec.name}`, kind: 'buff' });
  }

  // On the Boss's turn each dark Walker raises its Loyalty, or, with enough of it, spends it.
  function runDarkWalkers(run, rng) {
    const c = run.combat;
    for (const u of c.bossBoard.slice()) {
      if (!u.dark || u.hp <= 0 || run.phase !== 'combat') continue;
      const spec = u.darkSpec;
      if (u.hp >= spec.ult.cost) {
        u.hp -= spec.ult.cost;
        pushLog(c, `🕯️ ${spec.name}: ${spec.ult.name} (−${spec.ult.cost})`);
        emitFx({ target: 'enemy', uid: u.uid, text: `☠️ ${spec.ult.name}`, kind: 'dmg' });
        darkEffects(run, spec.ult.fx, rng);
      } else {
        u.hp += 1;
        u.maxHp = Math.max(u.maxHp, u.hp);
        pushLog(c, `🕯️ ${spec.name}: ${spec.plus.name} (+1, now ${u.hp})`);
        darkEffects(run, spec.plus.fx, rng);
      }
      cleanDeadUnits(run);
      checkCombatEnd(run);
    }
  }

  function darkEffects(run, fxList, rng) {
    const c = run.combat;
    for (const fx of fxList) {
      if (run.phase !== 'combat') return;
      if (fx.t === 'summon') {
        for (let i = 0; i < (fx.count || 1) && c.bossBoard.length < MAX_BOARD + 1; i += 1) {
          c.bossBoard.push(spawnBossMinion(run, currentFoe(c), { name: fx.name, sprite: fx.sprite, icon: fx.icon, atk: fx.atk, hp: fx.hp, kw: fx.kw || [] }, c.kind));
        }
      } else if (fx.t === 'hit_cats') {
        for (const u of c.playerBoard) u.hp -= fx.n;
        if (c.playerBoard.length) emitFx({ target: 'ally', text: `-${fx.n}`, kind: 'dmg' });
        cleanDeadUnits(run);
      } else if (fx.t === 'hit_random_cat' && c.playerBoard.length) {
        pick(c.playerBoard, rng).hp -= fx.n;
        cleanDeadUnits(run);
      } else if (fx.t === 'hit_player') {
        dealDamageToPlayer(run, fx.n, 'dark Walker');
      } else if (fx.t === 'heat_tax') {
        c.heatTax = (c.heatTax || 0) + fx.n;
        pushLog(c, `You will have ${fx.n} less Oven Heat next turn`);
      } else if (fx.t === 'discard') {
        for (let i = 0; i < fx.n && c.hand.length; i += 1) {
          const [gone] = c.hand.splice(Math.floor(rng() * c.hand.length), 1);
          c.discardPile.push(gone);
        }
        pushLog(c, `You discard ${fx.n} card${fx.n === 1 ? '' : 's'}`);
      } else if (fx.t === 'freeze_cats') {
        for (const u of c.playerBoard) { u.frozen = Math.max(u.frozen, fx.turns || 1); u.tapped = true; }
      } else if (fx.t === 'freeze_cat' && c.playerBoard.length) {
        const top = c.playerBoard.slice().sort((a, b) => b.atk - a.atk)[0];
        top.frozen = Math.max(top.frozen, fx.turns || 1);
        top.tapped = true;
      } else if (fx.t === 'hit_walkers') {
        for (const w of c.walkers) w.loyalty -= fx.n;
        if (c.walkers.length) emitFx({ target: 'ally', text: `-${fx.n} LOYALTY`, kind: 'dmg' });
        cleanWalkers(run);
      } else if (fx.t === 'buff_foes') {
        for (const u of c.bossBoard) if (!u.dark && u.atk > 0) u.atk += fx.n;
      } else if (fx.t === 'heal_boss') {
        c.bossHp = Math.min(c.bossMaxHp, c.bossHp + fx.n);
        emitFx({ target: 'boss', text: `+${fx.n} ❤️`, kind: 'heal' });
      } else if (fx.t === 'coins') {
        run.coins = Math.max(0, run.coins - fx.n);
      }
    }
  }

  function advanceBossTurn(run, rng = Math.random) {
    const c = run.combat;
    for (let guard = 0; guard < 24 && c && run.phase === 'combat'; guard += 1) {
      const step = c.bossStep;
      if (step === 'begin') {
        for (const u of c.bossBoard) {
          u.tapped = false;
          if (u.frozen > 0) {
            u.frozen -= 1;
            u.tapped = true;
          } else {
            u.sick = false;
          }
        }
        runBossPassive(run, currentFoe(c), rng);
        if (run.phase !== 'combat') return;
        runDarkWalkers(run, rng);
        if (run.phase !== 'combat') return;
        maybeCastDarkWalker(run, rng);

        // Rivals and ordinary foes keep a timetable; elites press harder late on.
        const foe = currentFoe(c);
        const wanted = foe.summonEvery ? ((c.turn - 1) % foe.summonEvery === 0 ? 1 : 0) : ((c.turn >= 4 && run.actIndex >= 2) ? 2 : 1);
        for (let i = 0; i < wanted; i += 1) {
          if (c.bossBoard.length >= MAX_BOARD) break;
          c.bossBoard.push(spawnBossMinion(run, foe, pick(foe.minions, rng), c.kind));
        }
        c.bossStep = 'cast';
      } else if (step === 'cast') {
        const foe = currentFoe(c);
        const casts = foe.spellEvery ? c.turn % foe.spellEvery === 0 : c.turn % 2 === 0 || (run.actIndex >= 3 && c.turn >= 3);
        c.bossStep = 'resolve';
        if (foe.spell && casts) {
          pushBossSpell(run, foe.spell);
          if (offerPriority(run, 'spell')) return;
        }
      } else if (step === 'resolve') {
        while (c.stack.length) {
          resolveStackTop(run);
          if (run.phase !== 'combat') return;
        }
        c.bossStep = 'combat';
      } else if (step === 'combat') {
        c.bossStep = 'attackers';
        if (offerPriority(run, 'combat')) return;
      } else if (step === 'attackers') {
        const attackers = c.bossBoard.filter(u => !u.sick && !u.tapped && u.frozen <= 0 && u.atk > 0 && !u.kw.includes('defender'));
        const potentialBlockers = c.playerBoard.filter(u => !u.tapped && u.frozen <= 0);
        // With Walkers on the table the Boss's minions go after them too, every other attacker.
        const walkerTargets = (c.walkers || []).slice().sort((a, b) => a.loyalty - b.loyalty);
        c.incomingAttackers = attackers.map((u, i) => ({ attackerUid: u.uid, blockerUid: null, walkerUid: walkerTargets.length && (i + c.turn) % 2 === 0 ? walkerTargets[i % walkerTargets.length].uid : null }));
        c.bossStep = 'damage_stop';
        if (attackers.length > 0 && potentialBlockers.length > 0) {
          c.subPhase = 'block';
          c.stop = null;
          pushLog(c, `🛡️ ${attackers.length} enemy attacking — assign blockers!`);
          return;
        }
        if (attackers.length > 0) pushLog(c, `⚔️ ${attackers.length} enemy attacking — nothing can block`);
      } else if (step === 'damage_stop') {
        c.bossStep = 'damage';
        if (c.incomingAttackers.length && offerPriority(run, 'damage')) return;
      } else if (step === 'damage') {
        resolveIncomingAttacks(run);
        if (run.phase !== 'combat') return;
        c.bossStep = 'end';
      } else if (step === 'end') {
        c.bossStep = 'cleanup';
        if (offerPriority(run, 'end')) return;
      } else if (step === 'cleanup') {
        beginPlayerTurn(run, rng);
        return;
      } else return;
    }
  }

  function endPlayerTurn(run, rng = Math.random) {
    const c = run.combat;
    if (!c || run.phase !== 'combat' || c.subPhase !== 'player') return;
    c.declaredAttackers = [];

    c.declaredTargets = {};
    if (hasRelic(run, 'dragons_ember')) {
      const redCount = c.playerBoard.filter(u => u.color === 'marinara').length;
      if (redCount > 0 && c.bossBoard.length > 0) {
        for (const u of c.bossBoard) u.hp -= redCount;
        emitFx({ target: 'enemy', text: `🐉 -${redCount}`, kind: 'dmg' });
        cleanDeadUnits(run);
      }
    }
    if (run.phase !== 'combat') return;

    // The turn ends: "until end of turn" effects wear off, on both sides.
    expireEot(c.playerBoard);
    expireEot(c.bossBoard);
    c.playerBoard = c.playerBoard.filter(u => !(u.walkerUid && u.temp));
    c.bossDamagedThisTurn = false;
    c.garlicWardLeft = hasRelic(run, 'garlic_ward') ? 3 : 0;
    burnCurses(run);
    if (run.phase !== 'combat') return;

    c.subPhase = 'boss';
    c.stop = null;
    c.stack = [];
    c.bossStep = 'begin';
    c.turnId += 1;
    advanceBossTurn(run, rng);
  }

  function runBossPassive(run, bossDef, rng) {
    for (const p of [].concat(bossDef.turnStart || [])) {
      if (run.phase !== 'combat') return;
      runBossPassiveOne(run, bossDef, p, rng);
    }
  }

  function runBossPassiveOne(run, bossDef, p, rng) {
    const c = run.combat;
    const odd = c.turn % 2 === 1;
    const strongest = () => c.playerBoard.slice().sort((a, b) => b.atk - a.atk)[0];
    const freeze = u => { u.frozen = Math.max(u.frozen, 1); };
    const scorch = (units, val) => {
      for (const u of units) u.hp -= val;
      cleanDeadUnits(run);
    };
    if (p === 'heal_1' || p === 'heal_2' || p === 'heal_3') {
      const amt = Number(p.split('_')[1]);
      c.bossHp = Math.min(c.bossMaxHp, c.bossHp + amt);
      emitFx({ target: 'boss', text: `+${amt} ❤️`, kind: 'heal' });
    } else if (p === 'ping_ally_1' && c.playerBoard.length) {
      scorch([pick(c.playerBoard, rng)], 1);
    } else if (p === 'stink_odd' && odd && c.playerBoard.length) {
      scorch([pick(c.playerBoard, rng)], 1);
    } else if (p === 'sauce_lob' && odd) {
      dealDamageToPlayer(run, 2, bossDef.name);
    } else if (p === 'buff_minions_atk') {
      for (const u of c.bossBoard) u.atk += 1;
    } else if (p === 'roar_late' && c.turn >= 3) {
      dealDamageToPlayer(run, 2, bossDef.name);
    } else if (p === 'inspector_cite' && odd) {
      if (c.playerBoard.length) freeze(strongest());
      if (run.coins > 0) run.coins -= 1;
    } else if (p === 'cinder_aoe' || (p === 'cinder_odd' && odd)) {
      if (c.playerBoard.length) scorch(c.playerBoard, 1);
    } else if ((p === 'freeze_ally' || (p === 'freeze_odd' && odd)) && c.playerBoard.length) {
      freeze(pick(c.playerBoard, rng));
    } else if (p === 'grease_slick' && !odd && c.playerBoard.length) {
      freeze(strongest());
      emitFx({ target: 'ally', text: '🍟 SLICK!', kind: 'buff' });
    } else if (p === 'pickpocket') {
      if (run.coins > 0) run.coins -= 1;
    } else if (p === 'token_tax') {
      run.coins = Math.max(0, run.coins - 2);
      dealDamageToPlayer(run, 1, bossDef.name);
    } else if (p === 'takeover' && !odd && c.playerBoard.length && c.bossBoard.length < MAX_BOARD) {
      const prize = strongest();
      c.bossBoard.push(spawnToken({
        cardId: prize.cardId, sprite: prize.sprite, name: `Franchise ${prize.name}`, icon: prize.icon, color: prize.color,
        atk: Math.min(7, prize.atk), hp: Math.min(8, prize.maxHp), kw: prize.kw.filter(k => k !== 'haste'),
      }, null, false));
      pushLog(c, `${c.bossName} franchised your ${prize.name}!`);
    } else if (p === 'nonna_curse' && c.turn % 3 === 0) {
      const hex = instantiateCard(pick(['burnt_crust', 'moldy_dough', 'grease_fire'], rng));
      c.discardPile.push(hex);
      pushLog(c, `${c.bossName} slipped a ${CARDS[hex.id].name} into your deck`);
      emitFx({ target: 'player', text: '💀 CURSED!', kind: 'dmg' });
    } else if (p === 'vesuvioli_erupt') {
      c.bossHp = Math.min(c.bossMaxHp, c.bossHp + 2);
      scorch(c.playerBoard, 1);
    } else if (p === 'enrage') {
      // A clock for slow decks: from turn 6 its minions grow every turn.
      if (c.turn >= 6 && c.bossBoard.length) {
        for (const u of c.bossBoard) if (!u.dark) { u.atk += 1; u.hp += 1; u.maxHp += 1; }
        emitFx({ target: 'enemy', text: '😡 ENRAGED', kind: 'buff' });
        pushLog(c, `${c.bossName}'s minions are enraged: +1/+1`);
      }
    } else if (p === 'erode_loyalty') {
      const walkers = walkersOf(c);
      if (walkers.length && c.turn % 2 === 0) {
        for (const u of walkers) u.loyalty -= 1;
        emitFx({ target: 'ally', text: '-1 LOYALTY', kind: 'dmg' });
        pushLog(c, `${c.bossName} wears your Walkers down: -1 Loyalty each`);
        cleanWalkers(run);
      }
    } else if (p === 'purge_enchant') {
      if (c.turn % 3 === 0 && (c.enchants || []).length) {
        const [gone] = c.enchants.splice(Math.floor(rng() * c.enchants.length), 1);
        emitFx({ target: 'player', text: `💥 ${gone.name}`, kind: 'dmg' });
        pushLog(c, `${c.bossName} burns away your ${gone.name}`);
      }
    } else if (p === 'ganondough_aura') {
      for (const u of c.bossBoard) if (!u.dark) { u.atk += 1; u.hp += 1; u.maxHp += 1; }
      if (c.turn >= 3) {
        dealDamageToPlayer(run, 2, 'Dark Proofing');
        c.bossHp = Math.min(c.bossMaxHp, c.bossHp + 2);
      }
    }
  }

  function castBossSpell(run, spell) {
    const c = run.combat;
    const bite = spell.val + gritFor(run, c.kind).spell;
    if (spell.type === 'dmg_player') {
      dealDamageToPlayer(run, bite, spell.name);
    } else if (spell.type === 'drain_player') {
      const dealt = dealDamageToPlayer(run, bite, spell.name);
      if (dealt > 0) c.bossHp = Math.min(c.bossMaxHp, c.bossHp + dealt);
    } else if (spell.type === 'aoe_ally_1' || spell.type === 'aoe_ally_2') {
      if (c.playerBoard.length) {
        for (const u of c.playerBoard) u.hp -= spell.val;
        emitFx({ target: 'ally', text: `-${spell.val} ALL`, kind: 'dmg' });
        cleanDeadUnits(run);
      }
    } else if (spell.type === 'dmg_strongest_ally' && c.playerBoard.length) {
      const top = c.playerBoard.slice().sort((a, b) => b.atk - a.atk)[0];
      top.hp -= bite;
      emitFx({ target: 'ally', uid: top.uid, text: `-${bite}`, kind: 'dmg' });
      cleanDeadUnits(run);
    } else if (spell.type === 'buff_boss_board' && c.bossBoard.length) {
      for (const u of c.bossBoard) if (!u.dark) { u.atk += spell.val; u.hp += spell.val; u.maxHp += spell.val; }
    }
  }

  function canBlockAttacker(attacker, blocker) {
    if (!attacker || !blocker || blocker.tapped || blocker.frozen > 0 || blocker.dark) return false;
    if (attacker.kw.includes('flying')) {
      return blocker.kw.includes('flying') || blocker.kw.includes('reach');
    }
    return true;
  }

  function assignBlocker(run, blockerUid, attackerUid) {
    const c = run.combat;
    if (!c || c.subPhase !== 'block') return false;
    const entry = c.incomingAttackers.find(e => e.attackerUid === attackerUid);
    if (!entry) return false;
    if (blockerUid === null) {
      entry.blockerUid = null;
      return true;
    }
    const attacker = c.bossBoard.find(u => u.uid === attackerUid);
    const blocker = c.playerBoard.find(u => u.uid === blockerUid);
    if (!canBlockAttacker(attacker, blocker)) return false;
    for (const e of c.incomingAttackers) {
      if (e.blockerUid === blockerUid) e.blockerUid = null;
    }
    entry.blockerUid = blockerUid;
    return true;
  }

  function autoAssignBlockers(run) {
    const c = run.combat;
    if (!c || c.subPhase !== 'block') return;
    for (const e of c.incomingAttackers) e.blockerUid = null;
    const used = new Set();
    const sorted = c.incomingAttackers.slice().sort((a, b) => {
      const ua = c.bossBoard.find(u => u.uid === a.attackerUid);
      const ub = c.bossBoard.find(u => u.uid === b.attackerUid);
      return ((ub && ub.atk) || 0) - ((ua && ua.atk) || 0);
    });
    for (const e of sorted) {
      const atk = c.bossBoard.find(u => u.uid === e.attackerUid);
      if (!atk) continue;
      const candidates = c.playerBoard
        .filter(b => !used.has(b.uid) && canBlockAttacker(atk, b))
        .sort((a, b) => {
          const defDiff = (b.kw.includes('defender') ? 1 : 0) - (a.kw.includes('defender') ? 1 : 0);
          if (defDiff !== 0) return defDiff;
          return b.hp - a.hp;
        });
      if (candidates.length) {
        e.blockerUid = candidates[0].uid;
        used.add(candidates[0].uid);
      }
    }
  }

  function clearBlocks(run) {
    const c = run.combat;
    if (!c || c.subPhase !== 'block') return false;
    for (const e of c.incomingAttackers) e.blockerUid = null;
    return true;
  }

  // The enemy's combat damage, with whatever blocks have been declared. An attacker
  // that was blocked stays blocked even if its blocker has since gone.
  function resolveIncomingAttacks(run) {
    const c = run.combat;
    for (const entry of c.incomingAttackers) {
      if (run.phase !== 'combat') break;
      const atk = c.bossBoard.find(u => u.uid === entry.attackerUid);
      if (!atk || atk.hp <= 0) continue;
      atk.tapped = true;
      const blk = entry.blockerUid ? c.playerBoard.find(u => u.uid === entry.blockerUid) : null;
      if (blk && blk.hp > 0) {
        resolveCreatureClash(run, atk, blk, false);
      } else if (!entry.blockerUid && entry.walkerUid && c.walkers.some(w => w.uid === entry.walkerUid)) {
        const w = c.walkers.find(x => x.uid === entry.walkerUid);
        w.loyalty -= atk.atk;
        emitFx({ kind: 'strike', from: atk.uid, to: w.uid });
        emitFx({ target: 'ally', uid: w.uid, text: `-${atk.atk} LOYALTY`, kind: 'dmg' });
        pushLog(c, `${atk.name} attacks ${w.name}: -${atk.atk} Loyalty`);
        cleanWalkers(run);
      } else if (!entry.blockerUid) {
        emitFx({ kind: 'strike', from: atk.uid, to: 'hero' });
        const dealt = dealDamageToPlayer(run, atk.atk, atk.name);
        if (dealt > 0 && atk.kw.includes('lifelink')) {
          c.bossHp = Math.min(c.bossMaxHp, c.bossHp + dealt);
        }
      }
    }

    c.incomingAttackers = [];
  }

  // The blocks are chosen: on to damage (and any pause for you before it), then the
  // Boss's end step, then your turn.
  function resolveBlocksAndStartPlayerTurn(run, rng = Math.random) {
    const c = run.combat;
    if (!c || run.phase !== 'combat' || c.subPhase !== 'block') return false;
    c.subPhase = 'boss';
    c.stop = null;
    c.bossStep = 'damage_stop';
    advanceBossTurn(run, rng);
    return true;
  }

  // Your turn begins. Heat only refills; it does not grow (that is what the Pantry is for).
  function beginPlayerTurn(run, rng = Math.random) {
    const c = run.combat;
    expireEot(c.playerBoard);
    expireEot(c.bossBoard);
    c.subPhase = 'player';
    c.stop = null;
    c.bossStep = null;
    c.stack = [];
    c.turn += 1;
    c.turnId += 1;
    c.heat = Math.max(0, c.maxHeat - (c.heatTax || 0));
    if (c.mana) refillMana(c);
    c.heatTax = 0;
    c.cardsPlayedThisTurn = 0;
    c.spellsCastThisTurn = 0;
    c.pantryDropped = false;
    c.pantryCount = 0;
    c.shieldLeft = 0;
    for (const u of c.playerBoard) {
      u.tapped = false;
      if (u.frozen > 0) {
        u.frozen -= 1;
        u.tapped = true;
      } else {
        u.sick = false;
      }
    }
    const draws = TUNING.drawPerTurn + (hasRelic(run, 'stacked_deck') ? 1 : 0);
    drawCards(c, draws, rng);
    pushLog(c, `Turn ${c.turn} — ${c.heat} 🔥 Oven Heat`);
    fireEvent(run, 'turn_start', {}, rng);
    if (run.phase === 'combat') pushLog(c, `Turn ${c.turn} — ${c.heat} 🔥 Oven Heat`);
  }

  // --- Combat forecast -------------------------------------------------------
  // What the combat on the table would do if it resolved now, found by playing
  // it out on a copy of the run: nothing here touches the real one. Before the
  // Boss has chosen blockers, declared attackers are counted as unblocked.
  function forecastCombat(run) {
    const c = run && run.combat;
    if (!c || run.phase !== 'combat') return null;
    if (c.subPhase === 'boss' && c.stop !== 'damage') return null;
    const declared = c.subPhase === 'player'
      ? (c.declaredAttackers || []).filter(uid => isReadyAttacker(c.playerBoard.find(u => u.uid === uid)))
      : [];
    if (c.subPhase === 'player' && !declared.length) return null;
    const sim = JSON.parse(JSON.stringify(run));
    const was = _fxMuted;
    _fxMuted = true;
    try {
      if (c.subPhase === 'block' || c.subPhase === 'boss') resolveIncomingAttacks(sim);
      else {
        if (c.subPhase === 'player') {
          tapAndTrigger(sim, declared);
          sim.combat.attackPairings = declared.map(uid => ({ attackerUid: uid, blockerUid: null }));
        }
        if (sim.phase === 'combat') resolveAttackDamage(sim);
      }
    } finally {
      _fxMuted = was;
    }
    const alive = new Set(sim.combat.playerBoard.concat(sim.combat.bossBoard).filter(u => u.hp > 0).map(u => u.uid));
    const lethal = sim.combat.bossHp <= 0; // winning heals the chef, so skip that
    return {
      dies: c.playerBoard.concat(c.bossBoard).filter(u => !alive.has(u.uid)).map(u => u.uid),
      bossDamage: Math.max(0, c.bossHp - sim.combat.bossHp),
      bossHeal: Math.max(0, sim.combat.bossHp - c.bossHp),
      playerDamage: lethal ? 0 : Math.max(0, run.playerHp - sim.playerHp),
      playerHeal: lethal ? 0 : Math.max(0, sim.playerHp - run.playerHp),
      lethal,
      fatal: sim.phase === 'defeat',
    };
  }

  // --- Loot -------------------------------------------------------------------
  function grantRelic(run, rng = Math.random) {
    const unowned = RELIC_DEFS.filter(r => !hasRelic(run, r.id));
    if (run.relics.length >= MAX_RELICS || !unowned.length) return null;
    const { id } = pick(unowned, rng);
    run.relics.push(id);
    return id;
  }

  const RARITY_ODDS = { fight: [60, 30, 10], ambush: [35, 45, 20], elite: [35, 45, 20], boss: [0, 40, 60] };
  const ENHANCE_ODDS = { fight: 0.15, ambush: 0.35, elite: 0.35, boss: 0.5 };

  // Walkers, Enchantments and cats with abilities are the pieces a combo is built from.
  const isBuildAround = def => !!def && (!!def.walker || def.kind === 'enchant' || !!def.ability);

  // How many of each theme (walker, spell, wide, heat, sac, engine...) the deck already has.
  function deckTags(run) {
    const seen = {};
    for (const card of run.deck) {
      const def = CARDS[card.id];
      for (const t of (def && def.tags) || []) seen[t] = (seen[t] || 0) + 1;
    }
    return seen;
  }

  // Cards that fit what the deck is already doing come up more often; so do the pieces a
  // combo is built from, so a run has something to build around.
  function synergyWeight(def, tags) {
    const shared = (def.tags || []).filter(t => tags[t]).length;
    return (1 + Math.min(1.5, shared * 0.6)) * (isBuildAround(def) ? 1.6 : 1);
  }

  // A card from the catalogue, leaning to the deck's own colours and themes.
  function drawFromCatalogue(run, pool, rarityWeight, rng) {
    const colors = new Set([...(STARTER_DECKS.find(d => d.id === run.starterId) || STARTER_DECKS[0]).colors, 'iron']);
    const tags = deckTags(run);
    const count = pool.reduce((map, d) => map.set(d.rarity, (map.get(d.rarity) || 0) + 1), new Map());
    const weights = pool.map(d => (rarityWeight[d.rarity] / count.get(d.rarity)) * (colors.has(d.color) ? 2 : 1) * synergyWeight(d, tags));
    let at = rng() * weights.reduce((sum, w) => sum + w, 0);
    for (let i = 0; i < pool.length; i += 1) {
      at -= weights[i];
      if (at <= 0 && weights[i] > 0) return pool[i];
    }
    return pool[pool.length - 1];
  }

  // A deck short of Pantry cards is a deck short of Heat. Rewards and shops lean
  // towards handing one over until a third or so of the deck is Pantry.
  function needsPantry(run) {
    return run.deck.filter(isPantry).length < Math.round(run.deck.length * 0.34);
  }

  // A Pantry card in one of the deck's own colours.
  function pantryFor(run, rng = Math.random) {
    const starter = STARTER_DECKS.find(d => d.id === run.starterId) || STARTER_DECKS[0];
    const kinds = starter.colors.map(color => PANTRY_FOR[color]).filter(Boolean);
    return pick(kinds.length ? kinds : Object.values(PANTRY_FOR), rng);
  }

  function cardChoices(run, kind, rng = Math.random, count = 3) {
    const [common, uncommon, rare] = RARITY_ODDS[kind] || RARITY_ODDS.fight;
    const lift = run.actIndex * 3; // better cards the deeper the run
    const weight = { common: Math.max(0, common - lift), uncommon, rare: rare + lift };
    const out = [];
    const cards = catalogue(run);
    while (out.length < count) {
      const pool = cards.filter(d => weight[d.rarity] > 0 && !out.some(c => c.cardId === d.id));
      const def = drawFromCatalogue(run, pool, weight, rng);
      const enhancements = rng() < (ENHANCE_ODDS[kind] || 0.15) ? [pick(ENHANCEMENT_LIST, rng).id] : [];
      out.push({ uid: makeUid('rw'), cardId: def.id, enhancements });
    }
    // Every reward holds something to build around: most of the time after a fight, always
    // after an elite or a rival, and a rival's reward holds a Walker if one is left.
    let kept = -1;
    const owned = out.some(choice => isBuildAround(CARDS[choice.cardId]));
    const wantWalker = kind === 'boss' && !out.some(choice => (CARDS[choice.cardId] || {}).walker);
    if (wantWalker || (!owned && rng() < (kind === 'fight' ? 0.55 : 1))) {
      const pool = cards.filter(d => (wantWalker ? d.walker : isBuildAround(d)) && !out.some(choice => choice.cardId === d.id));
      if (pool.length) {
        const def = drawFromCatalogue(run, pool, { common: 1, uncommon: 1, rare: 1 }, rng);
        kept = Math.floor(rng() * out.length);
        out[kept] = { uid: makeUid('rw'), cardId: def.id, enhancements: [] };
      }
    }
    if (needsPantry(run) && rng() < 0.7) {
      let at = Math.floor(rng() * out.length);
      if (at === kept) at = (at + 1) % out.length;
      out[at] = { uid: makeUid('rw'), cardId: pantryFor(run, rng), enhancements: [] };
    }
    return out;
  }

  function takeRewardCard(run, choiceUid, rng = Math.random) {
    const r = run.reward;
    if (run.phase !== 'reward' || !r || r.cardTaken) return { ok: false };
    const found = r.cards.find(c => c.uid === choiceUid);
    if (!found) return { ok: false };
    run.deck.push(instantiateCard(found.cardId, found.enhancements));
    r.cardTaken = found.uid;
    // After an ordinary fight there is nothing else to choose: back to the road.
    const left = r.kind !== 'boss' && leaveStop(run, rng);
    return { ok: true, left };
  }

  function takeRewardRelic(run, relicId) {
    const r = run.reward;
    if (run.phase !== 'reward' || !r || r.relicTaken || !(r.relicChoices || []).includes(relicId)) return { ok: false };
    if (run.relics.length >= MAX_RELICS) return { ok: false, reason: `Joker tray full: sell one first` };
    run.relics.push(relicId);
    r.relicTaken = relicId;
    return { ok: true };
  }

  // Done with this stop: back to the map, or on to the next act after a rival.
  function leaveStop(run, rng = Math.random) {
    if (!['reward', 'shop', 'rest', 'event', 'treasure'].includes(run.phase)) return false;
    if (run.phase === 'event' && !run.event.result) return false;
    const actCleared = run.phase === 'reward' && run.reward.kind === 'boss';
    if (actCleared) enterAct(run, run.actIndex + 1, rng);
    else {
      run.combat = run.shop = run.reward = run.rest = run.event = run.treasure = run.pick = null;
      run.phase = 'map';
    }
    return true;
  }

  // --- Break room -------------------------------------------------------------
  function restNap(run) {
    const r = run.rest;
    if (run.phase !== 'rest' || !r || r.done) return false;
    const gained = healPlayer(run, Math.ceil(run.playerMaxHp * REST_HEAL));
    r.done = true;
    r.result = `You nap on a warm flour sack: +${gained} ❤️`;
    run.pick = null;
    return true;
  }

  function restSeason(run) {
    const r = run.rest;
    if (run.phase !== 'rest' || !r || r.done) return false;
    run.pick = { type: 'enhance', enhancementId: r.seasoning, source: 'rest' };
    return true;
  }

  function restToss(run) {
    const r = run.rest;
    if (run.phase !== 'rest' || !r || r.done || run.deck.length <= MIN_DECK) return false;
    run.pick = { type: 'trim', source: 'rest' };
    return true;
  }

  // --- Mystery orders ----------------------------------------------------------
  function applyEffects(run, effects, rng) {
    const gains = [];
    const named = inst => [CARDS[inst.id].name, ...inst.enhancements.map(id => ENHANCEMENTS[id].name)].join(' · ');
    for (const e of effects) {
      if (e.type === 'coins') {
        const before = run.coins;
        run.coins = Math.max(0, run.coins + e.val);
        if (run.coins !== before) gains.push(`${run.coins > before ? '+' : ''}${run.coins - before} 🪙`);
      } else if (e.type === 'heal') {
        gains.push(`+${healPlayer(run, e.val)} ❤️`);
      } else if (e.type === 'hurt') {
        const before = run.playerHp;
        run.playerHp = Math.max(1, run.playerHp - e.val); // a mystery never ends a run
        gains.push(`-${before - run.playerHp} ❤️`);
      } else if (e.type === 'maxhp') {
        run.playerMaxHp += e.val;
        run.playerHp += e.val;
        gains.push(`+${e.val} max ❤️`);
      } else if (e.type === 'curse') {
        run.deck.push(instantiateCard(e.id));
        gains.push(`Curse: ${CARDS[e.id].name}`);
      } else if (e.type === 'cleanse') {
        const before = run.deck.length;
        run.deck = run.deck.filter(c => !isCurse(c));
        const lifted = before - run.deck.length;
        gains.push(lifted ? `${lifted} Curse${lifted === 1 ? '' : 's'} lifted` : 'No Curses to lift');
      } else if (e.type === 'relic') {
        const id = grantRelic(run, rng);
        if (id) gains.push(`Chef Joker: ${RELICS[id].name}`);
        else {
          run.coins += 15;
          gains.push('+15 🪙 (Joker tray full)');
        }
      } else if (e.type === 'card') {
        const pool = catalogue(run).filter(d => (!e.rarity || d.rarity === e.rarity) && (!e.kind || d.kind === e.kind));
        const def = drawFromCatalogue(run, pool, { common: 50, uncommon: 35, rare: 15 }, rng);
        const inst = instantiateCard(def.id, e.enhanced ? [pick(ENHANCEMENT_LIST, rng).id] : []);
        run.deck.push(inst);
        gains.push(`New card: ${named(inst)}`);
      } else if (e.type === 'season') {
        for (const inst of shuffle(run.deck.filter(c => !isCurse(c) && !isPantry(c) && !c.enhancements.length), rng).slice(0, e.count)) {
          inst.enhancements.push(pick(ENHANCEMENT_LIST, rng).id);
          gains.push(named(inst));
        }
      }
    }
    return gains;
  }

  function chooseEvent(run, choiceId, rng = Math.random) {
    const state = run.event;
    if (run.phase !== 'event' || !state || state.result) return { ok: false };
    const found = EVENTS.find(e => e.id === state.id)?.choices.find(c => c.id === choiceId);
    if (!found) return { ok: false };
    if (found.cost && run.coins < found.cost) return { ok: false, reason: 'Need more Dough Coins 🪙' };
    let { text, effects } = found;
    let won = null;
    if (found.gamble) {
      won = rng() < found.gamble.chance;
      const result = won ? found.gamble.win : found.gamble.lose;
      text = result.text;
      effects = effects.concat(result.effects);
    }
    const fight = effects.find(e => e.type === 'fight');
    const choosing = effects.find(e => e.type === 'pick');
    const gains = applyEffects(run, effects.filter(e => e !== fight && e !== choosing), rng);
    if (fight) {
      run.event = null;
      const pool = fight.kind === 'elite' ? BOSS_TIERS[run.actIndex] : ACTS[run.actIndex].foes;
      startCombat(run, pickUnseen(run, pool, rng), fight.kind, rng);
      return { ok: true, fight: true };
    }
    state.result = { text, gains, won };
    if (choosing) {
      if (choosing.action === 'trim' && run.deck.length <= MIN_DECK) gains.push('Deck too thin to cut');
      else run.pick = { type: choosing.action, enhancementId: choosing.id || null, source: 'event' };
    }
    return { ok: true, won };
  }

  // --- Tavern and deck sculpting ----------------------------------------------
  function shopDiscount(run) {
    return hasRelic(run, 'golden_peel') ? 2 : 0;
  }

  function generateShop(run, rng = Math.random) {
    const disc = shopDiscount(run);
    const availableRelics = shuffle(RELIC_DEFS.filter(r => !hasRelic(run, r.id)), rng).slice(0, 2);
    const stock = catalogue(run);
    const first = drawFromCatalogue(run, stock.filter(isBuildAround), { common: 1, uncommon: 1, rare: 1 }, rng);
    const rest = shuffle(stock.filter(d => d.id !== first.id), rng).slice(0, 2);
    const cardsPool = [first, ...rest].map(def => {
      const enhs = [];
      if (rng() < 0.35) enhs.push(pick(ENHANCEMENT_LIST, rng).id);
      const baseCost = (def.rarity === 'rare' ? 9 : (def.rarity === 'uncommon' ? 6 : 4)) + (def.walker ? 4 : 0);
      const enhExtra = enhs.length ? 3 : 0;
      return {
        uid: makeUid('sc'),
        cardId: def.id,
        enhancements: enhs,
        cost: Math.max(2, baseCost + enhExtra - disc),
        sold: false,
      };
    });
    // The pantry shelf: one Pantry card, cheap, while the deck is short of Heat.
    if (needsPantry(run)) {
      cardsPool[cardsPool.length - 1] = {
        uid: makeUid('sc'), cardId: pantryFor(run, rng), enhancements: [], cost: Math.max(2, 3 - disc), sold: false,
      };
    }

    return {
      rerollCost: 4,
      relics: availableRelics.map(r => ({
        id: r.id,
        cost: Math.max(3, r.cost - disc),
        sold: false,
      })),
      cards: cardsPool,
      packs: [
        { id: 'topping_pack', name: 'Topping Pack', sub: 'Pick 1 of 3 Cards', icon: '🍕', cost: Math.max(3, 6 - disc), bought: false },
        { id: 'recipe_pack', name: 'Foil & Seal Pack', sub: 'Enhance a Card', icon: '✨', cost: Math.max(3, 7 - disc), bought: false },
      ],
      trimCost: Math.max(2, 5 - disc),
      trimUsed: false,
      cloneCost: Math.max(3, 7 - disc),
      cloneUsed: false,
      healCost: Math.max(2, 5 - disc),
      healUsed: false,
      openPack: null,
    };
  }

  function rerollShop(run, rng = Math.random) {
    const s = run.shop;
    if (!s || run.phase !== 'shop') return false;
    if (run.freeRerolls > 0) {
      run.freeRerolls -= 1;
    } else {
      if (run.coins < s.rerollCost) return false;
      run.coins -= s.rerollCost;
      s.rerollCost += 2;
    }
    const fresh = generateShop(run, rng);
    s.relics = fresh.relics;
    s.cards = fresh.cards;
    return true;
  }

  function buyShopRelic(run, relicId) {
    const s = run.shop;
    if (!s || run.phase !== 'shop') return { ok: false };
    const slot = s.relics.find(r => r.id === relicId && !r.sold);
    if (!slot) return { ok: false, reason: 'Unavailable' };
    if (run.relics.length >= MAX_RELICS) return { ok: false, reason: `Joker tray full (${MAX_RELICS}/${MAX_RELICS})` };
    if (run.coins < slot.cost) return { ok: false, reason: 'Need more Dough Coins 🪙' };
    run.coins -= slot.cost;
    slot.sold = true;
    run.relics.push(relicId);
    return { ok: true };
  }

  function sellRelic(run, relicId) {
    const idx = run.relics.indexOf(relicId);
    if (idx < 0) return false;
    const def = RELICS[relicId];
    run.relics.splice(idx, 1);
    run.coins += Math.max(2, Math.floor(((def && def.cost) || 10) / 2));
    return true;
  }

  function buyShopCard(run, shopCardUid) {
    const s = run.shop;
    if (!s || run.phase !== 'shop') return { ok: false };
    const slot = s.cards.find(c => c.uid === shopCardUid && !c.sold);
    if (!slot) return { ok: false };
    if (run.coins < slot.cost) return { ok: false, reason: 'Need more Dough Coins 🪙' };
    run.coins -= slot.cost;
    slot.sold = true;
    run.deck.push(instantiateCard(slot.cardId, slot.enhancements));
    return { ok: true };
  }

  function openShopPack(run, packId, rng = Math.random) {
    const s = run.shop;
    if (!s || run.phase !== 'shop') return { ok: false };
    const pack = s.packs.find(p => p.id === packId && !p.bought);
    if (!pack) return { ok: false };
    if (run.coins < pack.cost) return { ok: false, reason: 'Need more Dough Coins 🪙' };
    run.coins -= pack.cost;
    pack.bought = true;
    if (packId === 'topping_pack') {
      const picks = shuffle(catalogue(run), rng).slice(0, 3).map((def, i) => ({
        uid: makeUid('pk'),
        cardId: def.id,
        enhancements: i === 0 ? [pick(ENHANCEMENT_LIST, rng).id] : [],
      }));
      s.openPack = { type: 'topping', choices: picks };
    } else {
      const picks = shuffle(ENHANCEMENT_LIST, rng).slice(0, 3).map(e => e.id);
      s.openPack = { type: 'recipe', choices: picks };
    }
    return { ok: true };
  }

  function pickToppingChoice(run, choiceUid) {
    const s = run.shop;
    if (!s || !s.openPack || s.openPack.type !== 'topping') return false;
    const choice = s.openPack.choices.find(c => c.uid === choiceUid);
    if (!choice) return false;
    run.deck.push(instantiateCard(choice.cardId, choice.enhancements));
    s.openPack = null;
    return true;
  }

  function pickRecipeEnhancement(run, enhancementId) {
    const s = run.shop;
    if (!s || !s.openPack || s.openPack.type !== 'recipe') return false;
    if (!ENHANCEMENTS[enhancementId]) return false;
    s.openPack = null;
    run.pick = { type: 'enhance', enhancementId, source: 'shop' };
    return true;
  }

  // The tavern's workshop: nothing is paid until a card is actually chosen.
  function startShopWork(run, type) {
    const s = run.shop;
    if (run.phase !== 'shop' || !s || (type !== 'trim' && type !== 'clone') || s[`${type}Used`]) return false;
    run.pick = { type, source: 'shop' };
    return true;
  }

  // Finish whatever is waiting on a card from the deck (run.pick).
  function applyDeckAction(run, cardUid) {
    const act = run.pick;
    if (!act) return { ok: false };
    const idx = run.deck.findIndex(c => c.uid === cardUid);
    if (idx < 0) return { ok: false };
    const card = run.deck[idx];
    const name = CARDS[card.id].name;
    const s = act.source === 'shop' ? run.shop : null;
    const price = !s ? 0 : act.type === 'trim' ? s.trimCost : act.type === 'clone' ? s.cloneCost : 0;
    if (act.type !== 'trim' && isCurse(card)) return { ok: false, reason: 'Curses cannot be seasoned or copied' };
    if (act.type === 'enhance' && isPantry(card)) return { ok: false, reason: 'Pantry cards cannot be seasoned' };
    if (act.type === 'enhance' && card.enhancements.includes(act.enhancementId)) return { ok: false, reason: 'That card already has it' };
    if (act.type === 'trim' && run.deck.length <= MIN_DECK) return { ok: false, reason: `Keep at least ${MIN_DECK} cards` };
    if (price > run.coins) return { ok: false, reason: 'Need more Dough Coins 🪙' };
    run.coins -= price;
    let done;
    if (act.type === 'enhance') {
      card.enhancements.push(act.enhancementId);
      done = `${name}: ${ENHANCEMENTS[act.enhancementId].name}`;
    } else if (act.type === 'trim') {
      run.deck.splice(idx, 1);
      done = `Threw out ${name}`;
    } else {
      run.deck.push(instantiateCard(card.id, card.enhancements));
      done = `Copied ${name}`;
    }
    if (s && act.type !== 'enhance') s[`${act.type}Used`] = true;
    if (act.source === 'rest' && run.rest) {
      run.rest.done = true;
      run.rest.result = done;
    }
    if (act.source === 'event') run.event?.result?.gains.push(done);
    run.pick = null;
    return { ok: true, message: done };
  }

  function buySliceHeal(run) {
    const s = run.shop;
    if (!s || s.healUsed || run.coins < s.healCost) return false;
    run.coins -= s.healCost;
    s.healUsed = true;
    healPlayer(run, 10);
    return true;
  }

  window.KdsCardsEngine = {
    MANA_COLORS, manaPips, DUEL_FOE, beginPlayerTurn, drawCards,
    resolveCardSpell, fireAttackTrigger, damageDuelWalker, moveDuelCard,
    resolveCreatureClash, dealDamageToBoss, healPlayer, isReadyAttacker,
    COLORS,
    KEYWORDS,
    ENHANCEMENTS,
    CARD_DEFS,
    CURSE_DEFS,
    CARDS,
    STARTER_DECKS,
    RELIC_DEFS,
    RELICS,
    BOSS_TIERS,
    ACTS,
    EVENTS,
    STOPS,
    STRIKES,
    FLOORS,
    LANES: Road.LANES,
    MAX_RELICS,
    MIN_DECK,
    REST_HEAL,
    instantiateCard,
    cardStats,
    effectiveCreatureDamage,
    createRun,
    upgradeRun,
    findFoeDef,
    nodeById,
    availableNodes,
    travelTo,
    startCombat,
    mulliganHand,
    playCard,
    canAttackTarget,
    attackWithCreature,
    attackAllBoss,
    toggleDeclaredAttacker,
    declareAllAttackers,
    chooseBossBlockers,
    commitAttackers,
    resolveAttackDamage,
    endPlayerTurn,
    canBlockAttacker,
    assignBlocker,
    autoAssignBlockers,
    clearBlocks,
    forecastCombat,
    resolveBlocksAndStartPlayerTurn,
    confirmBlocks: resolveBlocksAndStartPlayerTurn,
    passPriority,
    activateAbility,
    abilityOf,
    abilityProblem,
    playability,
    playerCanRespond,
    isInstantSpeed,
    setStopMode,
    getStopMode,
    STOP_TEXT,
    TUNING,
    MAX_ENCHANTS,
    walkerDef,
    walkersOf,
    staticSum,
    fireEvent,
    cleanDeadUnits,
    cleanWalkers,
    advanceBossTurn,
    setAttackTarget,
    maybeCastDarkWalker,
    runDarkWalkers,
    runBossPassive,
    loyaltyProblem,
    activateLoyalty,
    MAX_HEAT,
    MAX_BOARD,
    MAX_HAND,
    isPantry,
    isBuildAround,
    deckTags,
    cardChoices,
    takeRewardCard,
    takeRewardRelic,
    leaveStop,
    restNap,
    restSeason,
    restToss,
    chooseEvent,
    generateShop,
    rerollShop,
    buyShopRelic,
    sellRelic,
    buyShopCard,
    openShopPack,
    pickToppingChoice,
    pickRecipeEnhancement,
    startShopWork,
    applyDeckAction,
    buySliceHeal,
  };

  // --- UI controller -----------------------------------------------------------
  function initKdsCards({
    getAudioContext,
    getVolume,
    getSoundsEnabled,
    openSettings,
    listDecks = () => [],
  }) {
    const byId = id => document.getElementById(id);
    const panel = byId('kds-cards-panel');
    const body = byId('kds-cards-body');
    const stageEl = byId('kds-cards-stage');
    const hpEl = byId('kds-cards-hp');
    const coinsEl = byId('kds-cards-coins');
    const rerollsEl = byId('kds-cards-rerolls');
    const gearBtn = byId('kds-cards-settings-btn');
    if (!panel || !body) return null;

    let pausedAtMap = false;
    let hdRenderer = null, hdLoading = null, hdFailed = false;

    let run = loadLocalRun();
    let selectedHandUid = null;
    let selectedBlockerUid = null;
    let selectedIncomingUid = null; // an attacker picked before its blocker
    let markedUid = null;           // a card highlighted just to look at it
    let openWalkerUid = null;       // the Walker whose sheet (description and ability buttons) is open
    let selectedAbilityUid = null;  // a cat (or Enchantment) whose ability is waiting to be aimed
    let selectedLoyaltyIdx = null;  // which loyalty ability, when that holder is a Walker
    let showDeckDrawer = false;
    let mobileHandLayout = 'grid';
    try {
      const savedLayout = localStorage.getItem('kds_cards_hand_layout');
      if (savedLayout === 'row' || savedLayout === 'grid') mobileHandLayout = savedLayout;
    } catch (e) { /* ignore */ }
    try {
      const savedStops = localStorage.getItem('kds_cards_stops');
      if (savedStops) setStopMode(savedStops);
    } catch (e) { /* ignore */ }
    let toastMsg = '';
    let toastTimer = null;
    let seenHandUids = new Set();
    let seenBoardUids = new Set();
    const pendingFx = [];
    const pendingMoves = []; // attacks and plays, which get animated

    function loadHd() {
      if (hdRenderer || hdLoading || hdFailed) return;
      hdLoading = import('./kds_cards_hd.js')
        .then(module => { hdRenderer = module.createCardsHdRenderer(); })
        .catch(error => {
          hdFailed = true;
          console.warn('Magic Pizza Cats graphics failed to load', error);
        })
        .finally(() => { hdLoading = null; render(); });
    }

    _fxHook = (fx) => {
      if (panel.hidden) return;
      if (fx.kind === 'strike' || fx.kind === 'play') {
        pendingMoves.push(fx);
        if (pendingMoves.length > 24) pendingMoves.shift();
        return;
      }
      pendingFx.push(fx);
      if (pendingFx.length > 8) pendingFx.shift();
    };

    function playTones(notes) {
      if (!getSoundsEnabled || !getSoundsEnabled()) return;
      try {
        const ctx = getAudioContext();
        const start = ctx.currentTime;
        const vol = Math.max(0, Math.min(1, getVolume ? getVolume() : 0.5)) * 0.16;
        for (const n of notes) {
          const osc = ctx.createOscillator();
          const gain = ctx.createGain();
          osc.type = n.type || 'triangle';
          osc.frequency.setValueAtTime(n.f, start + n.t);
          if (n.f2) osc.frequency.linearRampToValueAtTime(n.f2, start + n.t + n.d);
          gain.gain.setValueAtTime(0, start + n.t);
          gain.gain.linearRampToValueAtTime(vol * (n.v || 1), start + n.t + 0.01);
          gain.gain.exponentialRampToValueAtTime(0.001, start + n.t + n.d);
          osc.connect(gain).connect(ctx.destination);
          osc.start(start + n.t);
          osc.stop(start + n.t + n.d + 0.02);
        }
      } catch (e) { /* audio blocked */ }
    }
    const sfxPlay = () => playTones([{ f: 440, f2: 660, t: 0, d: 0.08 }]);
    const sfxHit = () => playTones([{ type: 'sawtooth', f: 220, f2: 85, t: 0, d: 0.12, v: 1.15 }]);
    const sfxCoin = () => playTones([{ f: 988, t: 0, d: 0.06 }, { f: 1319, t: 0.06, d: 0.13 }]);
    const sfxWin = () => playTones([
      { f: 523, t: 0, d: 0.1 }, { f: 659, t: 0.1, d: 0.1 }, { f: 784, t: 0.2, d: 0.12 }, { f: 1047, t: 0.32, d: 0.35, v: 1.3 },
    ]);
    const sfxLose = () => playTones([{ type: 'sawtooth', f: 280, t: 0, d: 0.18 }, { type: 'sawtooth', f: 210, t: 0.2, d: 0.3 }]);

    function flashToast(msg) {
      toastMsg = msg;
      clearTimeout(toastTimer);
      toastTimer = setTimeout(() => { toastMsg = ''; render(); }, 2500);
    }

    function flushFloatingFx() {
      if (!pendingFx.length) {
        pendingFx.length = 0;
        return;
      }
      const items = pendingFx.splice(0, pendingFx.length);
      const spots = { boss: '[data-anchor="boss"]', enemy: '.hs-lane-enemy', ally: '.hs-lane-ally', player: '[data-anchor="chef"]' };
      // The numbers wait for the lunge that caused them to land.
      const windup = pendingMoves.some(m => m.kind === 'strike') ? 260 : 0;
      items.forEach((fx, idx) => {
        const unit = fx.uid && body.querySelector(`.hs-unit[data-uid="${CSS.escape(fx.uid)}"]`);
        const anchor = unit || body.querySelector(spots[fx.target] || spots.player);
        if (!anchor) return;
        hdRenderer.burst(anchor, fx.kind, fx.tint, windup + idx * 65);
        if (!fx.text) return;
        const pop = document.createElement('div');
        pop.className = `hs-fx-pop hs-fx-${fx.kind}`;
        pop.style.animationDelay = `${windup + idx * 75}ms`;
        if (windup) pop.style.animationFillMode = 'both';
        pop.textContent = fx.kind === 'dmg' ? fx.text.replace(/⚔️|❤️/gu, '').trim() : fx.text;
        anchor.appendChild(pop);
        // Only whoever was hit recoils.
        if (fx.kind === 'dmg' && !anchor.classList.contains('hs-lane')) {
          anchor.style.setProperty('--hs-struck-at', `${windup + idx * 65}ms`);
          anchor.classList.add('hs-struck');
        }
        setTimeout(() => pop.remove(), 1150 + windup + idx * 75);
      });
    }

    // --- Local save -----------------------------------------------------------
    function loadLocalRun() {
      try {
        const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) || 'null');
        const found = upgradeRun(saved);
        if (found && found !== saved) localStorage.setItem(STORAGE_KEY, JSON.stringify(found));
        return found;
      } catch (e) { return null; }
    }

    function saveRun() {
      try {
        if (run) localStorage.setItem(STORAGE_KEY, JSON.stringify(run));
        else localStorage.removeItem(STORAGE_KEY);
      } catch (e) { /* storage unavailable */ }
    }

    if (gearBtn && openSettings) gearBtn.addEventListener('click', openSettings);

    function renderTopBar() {
      if (run && !pausedAtMap) {
        const act = run.actIndex + 1;
        const total = n => `<span class="kds-wide-only">/${n}</span>`; // dropped on a phone
        const where = run.phase === 'victory' ? '🏆 Champion!'
          : run.phase === 'defeat' ? `💀 Fell in Act ${act}`
            : run.nodeId === 'boss' ? `👑 Act ${act} · Rival`
              : `🗺️ Act ${act}${total(ACTS.length)} · ${run.path.length ? `Stop ${run.path.length}${total(FLOORS)}` : 'Start'}`;
        if (stageEl) stageEl.innerHTML = `<span>${where}</span>`;
        if (hpEl) { hpEl.hidden = false; hpEl.textContent = `❤️ ${run.playerHp}/${run.playerMaxHp}`; }
        if (coinsEl) { coinsEl.hidden = false; coinsEl.textContent = `🪙 ${run.coins}`; }
        if (rerollsEl) {
          rerollsEl.hidden = !(run.freeRerolls > 0);
          rerollsEl.textContent = `🎲 ${run.freeRerolls}`;
        }
      } else {
        if (stageEl) stageEl.textContent = pausedAtMap ? 'Run paused' : 'Choose Deck';
        if (hpEl) hpEl.hidden = true;
        if (coinsEl) coinsEl.hidden = true;
        if (rerollsEl) rerollsEl.hidden = true;
      }

    }

    // --- Screens --------------------------------------------------------------
    const cardHtml = (inst, options) => hdRenderer.views.card(inst, cardStats(inst, run), options);

    // The deck laid out: to look through, or to choose a card from (run.pick).
    function deckModalHtml() {
      const act = run.pick;
      if (!act && !showDeckDrawer) return '';
      const price = act && act.source === 'shop' && run.shop ? { trim: run.shop.trimCost, clone: run.shop.cloneCost }[act.type] : 0;
      const cost = price ? ` (${price}🪙)` : '';
      const heading = !act ? `🃏 Your Deck (${run.deck.length} cards)`
        : act.type === 'enhance' ? `${ENHANCEMENTS[act.enhancementId].icon} Stamp ${ENHANCEMENTS[act.enhancementId].name} onto a card`
          : act.type === 'trim' ? `✂️ Choose a card to throw out${cost}`
            : `🪞 Choose a card to copy${cost}`;
      const cards = run.deck.map(inst => {
        if (!act) return cardHtml(inst);
        const can = act.type === 'trim' || (!isCurse(inst) && !(act.type === 'enhance' && (isPantry(inst) || inst.enhancements.includes(act.enhancementId))));
        return cardHtml(inst, can ? { action: 'deck-pick', extraClass: 'is-pickable' } : { extraClass: 'is-dim' });
      }).join('');
      return hdRenderer.views.deckModal(heading, cards, act && act.source === 'event' ? 'Skip' : act ? 'Cancel' : 'Close');
    }

    function renderCombat() {
      const c = run.combat;
      const inBlock = c.subPhase === 'block';
      const inReact = c.subPhase === 'react';
      const inBoss = c.subPhase === 'boss'; // the Boss's turn, and the game has paused for you
      const inInstant = inReact || inBlock || inBoss;
      const inMain = c.subPhase === 'player';
      const declared = c.declaredAttackers || [];
      const pairings = c.attackPairings || [];
      const incoming = c.incomingAttackers || [];
      const handCard = selectedHandUid ? c.hand.find(x => x.uid === selectedHandUid) : null;
      const handStats = handCard ? cardStats(handCard, run) : null;
      const unitOf = uid => c.playerBoard.find(u => u.uid === uid) || c.walkers.find(u => u.uid === uid) || c.bossBoard.find(u => u.uid === uid);
      const holderOf = uid => unitOf(uid) || c.enchants.find(e => e.uid === uid);
      const loyaltyAbilityOf = (u, idx) => { const d = walkerDef(u); return d && idx != null ? d.loyaltyAbilities[idx] : null; };
      // What is waiting to be aimed: a loyalty ability or an ordinary one, if it can still be used.
      if (selectedAbilityUid) {
        const holder = holderOf(selectedAbilityUid);
        const why = !holder ? 'gone' : selectedLoyaltyIdx != null ? loyaltyProblem(run, holder, selectedLoyaltyIdx) : abilityProblem(run, holder);
        if (why) selectedAbilityUid = selectedLoyaltyIdx = null;
      }
      const abilityUnit = selectedAbilityUid ? holderOf(selectedAbilityUid) : null;
      const abilityDef = abilityUnit ? (selectedLoyaltyIdx != null ? loyaltyAbilityOf(abilityUnit, selectedLoyaltyIdx) : abilityOf(abilityUnit)) : null;
      // What the pick in hand (a card, or a cat's ability) is aimed at, if anything.
      const aimTarget = handStats ? handStats.def.target : abilityDef ? abilityDef.target : null;
      const aiming = !!(handCard || abilityDef);
      const aimsCard = !!aimTarget && aimTarget !== 'none' && aimTarget !== 'stack_spell';

      // A selection only means something in the step it was made in.
      if (!inBlock || (selectedBlockerUid && !unitOf(selectedBlockerUid))) selectedBlockerUid = null;
      if (!inBlock || (selectedIncomingUid && !unitOf(selectedIncomingUid))) selectedIncomingUid = null;
      if (markedUid && !unitOf(markedUid)) markedUid = null;

      // Who is fighting whom, numbered so both ends of a clash can be matched,
      // and linked so highlighting one end lights the other.
      const clashNumbers = new Map();
      const links = new Map();
      const link = (a, b) => {
        links.set(a, (links.get(a) || []).concat(b));
        links.set(b, (links.get(b) || []).concat(a));
      };
      const engagements = (inBlock || (inBoss && incoming.length)) ? incoming.map(e => [e.attackerUid, e.blockerUid, 'chef'])
        : inReact ? pairings.map(p => [p.attackerUid, p.blockerUid, p.targetUid || 'boss'])
          : declared.map(uid => [uid, null, (c.declaredTargets || {})[uid] || 'boss']);
      let clashes = 0;
      for (const [attackerUid, blockerUid, face] of engagements) {
        link(attackerUid, blockerUid || face);
        if (!blockerUid) continue;
        clashes += 1;
        clashNumbers.set(attackerUid, clashes);
        clashNumbers.set(blockerUid, clashes);
      }
      const forecast = forecastCombat(run);
      const shared = uid => ({
        pair: clashNumbers.get(uid) || 0, links: links.get(uid) || [],
        doomed: !!forecast && forecast.dies.includes(uid), marked: markedUid === uid,
      });

      const bossTargetable = (
        aimTarget === 'any_enemy'
        || (!inInstant && !aiming && declared.length > 0)
      );
      // Where a hand card may be dragged to.
      const cardDrops = def => {
        if (!def.target || def.target === 'none' || def.target === 'stack_spell') return ['field'];
        if (def.target === 'friendly_creature') return c.playerBoard.map(u => u.uid);
        const foes = c.bossBoard.map(u => u.uid);
        return def.target === 'any_enemy' ? ['boss', ...foes] : foes;
      };

      const nextBoardUids = new Set();
      const enemyUnits = c.bossBoard.slice(0, MAX_BOARD).map(u => {
        nextBoardUids.add(u.uid);
        const inc = c.incomingAttackers.find(e => e.attackerUid === u.uid);
        const canSpellHit = aimTarget === 'any_enemy' || aimTarget === 'enemy_creature';
        const blocker = selectedBlockerUid ? c.playerBoard.find(b => b.uid === selectedBlockerUid) : null;
        const canBlkTarget = inBlock && !aiming && inc && blocker && canBlockAttacker(u, blocker);
        const blkPairing = inReact && pairings.find(p => p.blockerUid === u.uid);
        const aimedWalker = inc && inc.walkerUid ? c.walkers.find(w => w.uid === inc.walkerUid) : null;
        const hunters = (inReact ? pairings.filter(p => p.targetUid === u.uid).map(p => p.attackerUid) : declared.filter(a => (c.declaredTargets || {})[a] === u.uid)).length;
        return hdRenderer.views.unit(u, {
          side: 'enemy', highlight: canSpellHit || canBlkTarget || (u.dark && !inInstant && !aiming && declared.length > 0), inc, isNew: !seenBoardUids.has(u.uid),
          aimsAt: aimedWalker ? aimedWalker.name : '', hunters,
          ...shared(u.uid),
          isSel: selectedIncomingUid === u.uid,
          illegal: aiming ? aimsCard && !canSpellHit : !!blocker && !canBlkTarget,
          role: blkPairing ? 'blocking' : inc ? (inc.blockerUid ? 'blocked' : 'attacking') : '',
        });
      }).join('');

      // What a cat's own ability looks like on its card.
      const abilityInfo = u => {
        const ab = abilityOf(u);
        if (!ab) return null;
        const why = abilityProblem(run, u);
        return { name: ab.name, cost: ab.cost, tap: !!ab.tap, mana: !!ab.mana, once: !!ab.once, usable: !why, why, picked: selectedAbilityUid === u.uid && selectedLoyaltyIdx == null, rule: CARDS[u.cardId].rule };
      };

      // A Walker's loyalty abilities, each with whether it can be used right now.
      const loyaltyInfo = u => {
        const def = walkerDef(u);
        if (!def) return null;
        return {
          n: u.loyalty,
          abs: def.loyaltyAbilities.map((ab, idx) => {
            const why = loyaltyProblem(run, u, idx);
            return { idx, delta: ab.delta, name: ab.name, rule: ab.rule, usable: !why, why, picked: selectedAbilityUid === u.uid && selectedLoyaltyIdx === idx };
          }),
        };
      };

      // The Enchantments on the table, with their counters and any ability.
      const enchants = c.enchants.map(e => {
        const def = CARDS[e.cardId];
        const ab = abilityOf(e);
        const why = ab ? abilityProblem(run, e) : '';
        return {
          uid: e.uid, cardId: e.cardId, name: def.name, color: def.color, rarity: def.rarity, cost: def.cost, rule: def.rule, text: def.text, counters: e.counters || 0,
          ability: ab ? { name: ab.name, cost: ab.cost, counters: ab.counters || 0, usable: !why, why, picked: selectedAbilityUid === e.uid } : null,
        };
      });

      const allyUnits = c.playerBoard.slice(0, MAX_BOARD).map(u => {
        nextBoardUids.add(u.uid);
        const isDeclared = !inInstant && declared.includes(u.uid);
        const canAtk = !inInstant && isReadyAttacker(u);
        const canBuff = aimTarget === 'friendly_creature';
        const attackerPicked = selectedIncomingUid ? c.bossBoard.find(b => b.uid === selectedIncomingUid) : null;
        const untied = !u.tapped && u.frozen <= 0;
        const canBlk = inBlock && !aiming && untied && (!attackerPicked || canBlockAttacker(attackerPicked, u));
        const isBlocking = (inBlock || inBoss) && c.incomingAttackers.some(e => e.blockerUid === u.uid);
        const atkPairing = inReact && pairings.find(p => p.attackerUid === u.uid);
        const drops = aiming ? []
          : canAtk && !isDeclared ? ['boss', 'enemy-field']
            : inBlock && untied ? incoming.map(e => e.attackerUid).filter(uid => canBlockAttacker(unitOf(uid), u)) : [];
        return hdRenderer.views.unit(u, {
          side: 'ally', atk: effectiveCreatureDamage(u, run, false),
          canAtk, canBuff, canBlk, isSel: selectedBlockerUid === u.uid, isDeclared, isNew: !seenBoardUids.has(u.uid),
          ...shared(u.uid),
          drops,
          illegal: aiming ? aimsCard && !canBuff : !!attackerPicked && !canBlk,
          ability: abilityInfo(u),
          role: isDeclared ? 'attacking' : atkPairing ? (atkPairing.blockerUid ? 'blocked' : 'unblocked') : isBlocking ? 'blocking' : '',
        });
      }).join('');
      const walkerUnits = c.walkers.map(w => {
        nextBoardUids.add(w.uid);
        const hits = incoming.filter(e => e.walkerUid === w.uid && !e.blockerUid);
        return hdRenderer.views.walker(w, {
          isNew: !seenBoardUids.has(w.uid), loyalty: loyaltyInfo(w), threat: hits.reduce((n, e) => n + ((c.bossBoard.find(b => b.uid === e.attackerUid) || {}).atk || 0), 0),
          aimed: hits.length > 0 || incoming.some(e => e.walkerUid === w.uid),
        });
      }).join('');
      seenBoardUids = nextBoardUids;

      const nextHandUids = new Set();
      const nHand = c.hand.length;
      const mid = (nHand - 1) / 2;
      let dealIdx = 0;
      let anyPlayable = false;
      const handHtml = c.hand.map((inst, i) => {
        nextHandUids.add(inst.uid);
        const isDealt = !seenHandUids.has(inst.uid);
        const st = cardStats(inst, run);
        const playable = !playability(run, inst);
        const pantry = st.def.kind === 'mana';
        anyPlayable = anyPlayable || playable;
        const isSel = selectedHandUid === inst.uid;
        const offset = i - mid;
        const deg = nHand > 1 ? offset * Math.min(4.2, 18 / nHand) : 0;
        const liftY = Math.abs(offset) * Math.abs(offset) * 1.6;
        const delay = isDealt ? (dealIdx++ * 55) : 0;
        return cardHtml(inst, {
          action: 'tap-hand',
          priceTag: pantry ? (playable ? 'STOCK' : '') : (inInstant && playable) ? (st.kw.includes('flash') ? '⚡ FLASH' : '⚡ INSTANT') : '',
          extraClass: `${playable ? 'is-playable' : 'is-dim'}${inInstant && playable ? ' is-instant' : ''}${isSel ? ' is-aiming' : ''}${isDealt ? ' is-dealt' : ''}`,
          style: `--fan-rot:${deg.toFixed(1)}deg;--fan-y:${liftY.toFixed(1)}px;--deal-delay:${delay}ms;`,
          drops: playable ? cardDrops(st.def) : [],
        });
      }).join('');
      seenHandUids = nextHandUids;

      const pantryReady = inMain && c.hand.some(inst => isPantry(inst) && !playability(run, inst));
      const topOfStack = c.stack[c.stack.length - 1];
      const statusText = toastMsg || (handCard ? handStats.def.name
        : abilityDef ? abilityDef.name
          : inBoss ? (topOfStack ? topOfStack.name : 'Your priority')
            : inReact ? 'Damage step' : inBlock ? 'Blockers' : '');
      const hasReadyAttackers = !inInstant && c.playerBoard.some(isReadyAttacker);
      const canMulligan = !inInstant && c.turn === 1 && !c.mulliganUsed && c.cardsPlayedThisTurn === 0 && !c.pantryDropped && declared.length === 0;

      // Every ability a cat or Enchantment has, as a list for the big buttons shown on narrow screens.
      const actions = [];
      for (const u of c.playerBoard) {
        const ab = abilityInfo(u);
        if (ab) actions.push({ kind: 'activate', uid: u.uid, who: u.name, name: ab.name, cost: ab.cost, tap: ab.tap, usable: ab.usable, why: ab.why, picked: ab.picked });
      }
      // Walkers are used from their own sheet (tap the card), not from the action bar.
      const sheetWalker = openWalkerUid ? c.walkers.find(w => w.uid === openWalkerUid) : null;
      if (!sheetWalker) openWalkerUid = null;
      const walkerSheet = sheetWalker ? hdRenderer.views.walkerSheet(sheetWalker, loyaltyInfo(sheetWalker)) : '';
      for (const e of enchants) {
        if (e.ability) actions.push({ kind: 'activate', uid: e.uid, who: e.name, name: e.ability.name, cost: e.ability.cost, counters: e.ability.counters, usable: e.ability.usable, why: e.ability.why, picked: e.ability.picked });
      }

      body.innerHTML = hdRenderer.views.combat({
        actions, run, c, handHtml, statusText, declared, handCard, selectedHandUid, selectedBlockerUid, selectedIncomingUid,
        inBlock, inReact, inBoss, bossTargetable, hasReadyAttackers, canMulligan, forecast, blocks: inBlock ? clashes : 0,
        pantryReady, enchants, stopMode: getStopMode(), aimUid: selectedHandUid || selectedAbilityUid,
        allDeclared: c.playerBoard.filter(isReadyAttacker).every(u => declared.includes(u.uid)),
        bossLinks: links.get('boss') || [], chefLinks: links.get('chef') || [],
        enemyUnits, allyUnits, walkerUnits, walkerSheet,
        idle: !hasReadyAttackers && !anyPlayable && declared.length === 0 && !c.stack.length,
        layout: mobileHandLayout,
        modal: deckModalHtml(),
      });
    }

    function renderScreen() {
      const views = hdRenderer.views;
      if (!run || pausedAtMap) { body.innerHTML = views.title(pausedAtMap, listDecks()); return; }
      if (run.phase === 'combat') { renderCombat(); return; }
      if (run.phase === 'victory' || run.phase === 'defeat') { body.innerHTML = views.end({ run }); return; }
      const screen = { run, toast: toastMsg, modal: deckModalHtml() };
      if (run.phase === 'map') body.innerHTML = views.map({ ...screen, open: availableNodes(run) });
      else if (run.phase === 'reward') {
        const r = run.reward;
        const cardsHtml = r.cards.map(choice => cardHtml(
          { uid: choice.uid, id: choice.cardId, enhancements: choice.enhancements },
          r.cardTaken ? { extraClass: r.cardTaken === choice.uid ? 'is-taken' : 'is-sold' } : { action: 'reward-card', extraClass: 'is-pickable' },
        )).join('');
        body.innerHTML = views.reward({ ...screen, cardsHtml });
      } else if (run.phase === 'shop') {
        const cardsHtml = run.shop.cards.map(slot => cardHtml(
          { uid: slot.uid, id: slot.cardId, enhancements: slot.enhancements },
          {
            action: 'buy-card',
            priceTag: slot.sold ? 'SOLD' : `${slot.cost}🪙`,
            extraClass: slot.sold ? 'is-sold' : 'is-playable',
            disabled: slot.sold || run.coins < slot.cost,
          },
        )).join('');
        body.innerHTML = views.shop({ ...screen, s: run.shop, cardsHtml });
      } else if (run.phase === 'rest') body.innerHTML = views.rest(screen);
      else if (run.phase === 'event') body.innerHTML = views.event(screen);
      else body.innerHTML = views.treasure(screen);
    }

    function failHd(error) {
      try { hdRenderer?.unmount(); } catch (e) { /* already broken */ }
      hdRenderer = null;
      hdFailed = true;
      console.warn('Magic Pizza Cats graphics stopped working', error);
      render();
    }

    function render() {
      if (panel.hidden) return;
      renderTopBar();
      panel.classList.toggle('is-hd', !!hdRenderer);
      if (!hdRenderer) {
        body.innerHTML = hdFailed
          ? '<p class="kds-cards-loading">Magic Pizza Cats could not draw its table. <button type="button" class="kds-cards-chip" data-action="reload-page">Reload</button></p>'
          : '<p class="kds-cards-loading">Shuffling the deck…</p>';
        return;
      }
      try {
        hdRenderer.capture(body);
        renderScreen();
        const activeRun = pausedAtMap ? null : run;
        hdRenderer.mount(body.firstElementChild, activeRun?.phase ?? 'title',
          activeRun?.phase === 'combat' ? activeRun.combat.bossId : null,
          activeRun ? ACTS[activeRun.actIndex].id : null);
        if (run?.phase === 'combat') flushFloatingFx();
        else if (pendingFx.length) {
          const spot = body.querySelector('.hs-wallet, .hs-verdict span');
          if (spot) hdRenderer.burst(spot, run?.phase === 'defeat' ? 'dmg' : 'coin');
          pendingFx.length = 0;
        }
        const moves = pendingMoves.splice(0, pendingMoves.length);
        hdRenderer.settle({ run: activeRun, moves });
      } catch (error) {
        failHd(error);
        return;
      }
    }

    // --- Selection, MTG Arena style -------------------------------------------
    // Attackers and blockers start empty and only change when the player says so.
    function clearPicks() {
      const had = !!(selectedHandUid || selectedBlockerUid || selectedIncomingUid || markedUid || selectedAbilityUid);
      selectedHandUid = selectedBlockerUid = selectedIncomingUid = markedUid = selectedAbilityUid = selectedLoyaltyIdx = null;
      return had;
    }

    // Moving on to another screen: nothing stays picked, open or half dealt.
    function leaveScreen() {
      clearPicks();
      showDeckDrawer = false;
      toastMsg = '';
      seenHandUids = new Set();
      seenBoardUids = new Set();
    }

    // Highlight a card there is nothing else to do with, and say why.
    function toggleMark(uid, why = '') {
      markedUid = markedUid === uid ? null : uid;
      selectedBlockerUid = selectedIncomingUid = null;
      if (why && markedUid) flashToast(why);
      render();
    }

    function whyNoBlock(blocker, attacker) {
      if (blocker.frozen > 0) return `${blocker.name} is frozen and cannot block`;
      if (blocker.tapped) return `${blocker.name} is tapped and cannot block`;
      if (attacker && attacker.kw.includes('flying')) return 'Need Flying or Reach to block a Flier!';
      return `${blocker.name} cannot block that`;
    }

    function whyNoAttack(u) {
      if (u.frozen > 0) return `${u.name} is frozen`;
      if (u.sick) return `${u.name} just arrived and can attack next turn`;
      if (u.tapped) return `${u.name} has already acted`;
      return `${u.name} has no attack`;
    }

    function declareBlock(blockerUid, attackerUid) {
      const c = run.combat;
      if (assignBlocker(run, blockerUid, attackerUid)) {
        clearPicks();
        sfxPlay();
        saveRun();
      } else {
        const blocker = c.playerBoard.find(u => u.uid === blockerUid);
        if (blocker) flashToast(whyNoBlock(blocker, c.bossBoard.find(u => u.uid === attackerUid)));
      }
      render();
    }

    function tapAlly(uid) {
      const c = run.combat;
      const u = c.playerBoard.find(x => x.uid === uid);
      if (!u) return;
      if (c.subPhase === 'block') {
        if (u.tapped || u.frozen > 0) { toggleMark(uid, whyNoBlock(u)); return; }
        const held = c.incomingAttackers.find(e => e.blockerUid === uid);
        if (selectedIncomingUid && !(held && held.attackerUid === selectedIncomingUid)) {
          declareBlock(uid, selectedIncomingUid);
          return;
        }
        markedUid = selectedIncomingUid = null;
        if (held) {
          // Tapping a blocker takes it back, ready to be sent somewhere else.
          assignBlocker(run, null, held.attackerUid);
          selectedBlockerUid = uid;
          saveRun();
        } else {
          selectedBlockerUid = selectedBlockerUid === uid ? null : uid;
        }
        sfxPlay();
        render();
        return;
      }
      if (c.subPhase === 'player' && (isReadyAttacker(u) || (c.declaredAttackers || []).includes(uid))) {
        toggleDeclaredAttacker(run, uid);
        markedUid = null;
        sfxPlay();
        saveRun();
        render();
        return;
      }
      toggleMark(uid, c.subPhase === 'player' ? whyNoAttack(u) : '');
    }

    function tapEnemy(uid) {
      const c = run.combat;
      const foe = c.bossBoard.find(x => x.uid === uid);
      if (foe && foe.dark && c.subPhase === 'player' && (c.declaredAttackers || []).length) {
        // Declared attackers can go after a dark Walker instead of the Boss; tapping again sends them back.
        const all = c.declaredAttackers.every(a => (c.declaredTargets || {})[a] === uid);
        setAttackTarget(run, all ? null : uid);
        markedUid = null;
        sfxPlay();
        saveRun();
        render();
        return;
      }
      if (!(c.subPhase === 'block' && c.incomingAttackers.some(e => e.attackerUid === uid))) {
        toggleMark(uid);
        return;
      }
      if (selectedBlockerUid) { declareBlock(selectedBlockerUid, uid); return; }
      selectedIncomingUid = selectedIncomingUid === uid ? null : uid;
      markedUid = null;
      sfxPlay();
      render();
    }

    // A drag: a card onto its target, a cat at the Boss, or a cat onto the
    // attacker it is to block.
    body.addEventListener('hs-drop', (e) => {
      if (!run || run.phase !== 'combat') return;
      const c = run.combat;
      const { from, to } = e.detail;
      const held = c.hand.find(x => x.uid === from);
      if (held) {
        const def = cardStats(held, run).def;
        let ref = null;
        if (def.target && def.target !== 'none' && def.target !== 'stack_spell') {
          ref = to === 'boss' ? { kind: 'boss' }
            : { kind: c.bossBoard.some(u => u.uid === to) ? 'enemy_creature' : 'friendly_creature', uid: to };
        }
        const res = playCard(run, from, ref);
        if (res.ok) { clearPicks(); sfxPlay(); onPhaseCheck(); saveRun(); }
        else if (res.reason) flashToast(res.reason);
        render();
      } else if (c.subPhase === 'block') {
        declareBlock(from, to);
      } else if (c.subPhase === 'player' && !(c.declaredAttackers || []).includes(from)) {
        if (toggleDeclaredAttacker(run, from)) { markedUid = null; sfxPlay(); saveRun(); render(); }
      }
    });

    // Right-click or Escape lets go of whatever is picked up.
    body.addEventListener('contextmenu', (e) => {
      if (run?.phase !== 'combat' || e.pointerType === 'touch') return;
      if (clearPicks()) { e.preventDefault(); render(); }
    });
    document.addEventListener('keydown', (e) => {
      if (e.key !== 'Escape' || run?.phase !== 'combat') return;
      if (clearPicks()) render();
    });

    // --- Touch & click ---------------------------------------------------------
    // After a combat action that may have ended things one way or the other.
    function settled(sound) {
      sound();
      onPhaseCheck();
      saveRun();
      render();
    }

    function combatAction(action, uid, idx = null) {
      const c = run.combat;
      if (action === 'mulligan') {
        if (mulliganHand(run)) { sfxPlay(); saveRun(); render(); }
      } else if (action === 'tap-hand') {
        const card = c.hand.find(x => x.uid === uid);
        if (!card) return;
        const st = cardStats(card, run);
        const why = playability(run, card);
        if (why) { flashToast(why); render(); return; }
        if (st.def.target && st.def.target !== 'none' && st.def.target !== 'stack_spell') {
          selectedBlockerUid = selectedIncomingUid = markedUid = selectedAbilityUid = selectedLoyaltyIdx = null;
          selectedHandUid = selectedHandUid === uid ? null : uid;
          render();
          return;
        }
        const res = playCard(run, uid);
        if (res.ok) {
          selectedHandUid = null;
          settled(res.pantry ? sfxCoin : sfxPlay);
        } else if (res.reason) { flashToast(res.reason); render(); }
      } else if (action === 'tap-walker') {
        openWalkerUid = openWalkerUid === uid ? null : uid;
        clearPicks();
        sfxPlay();
        render();
      } else if (action === 'close-walker') {
        openWalkerUid = null;
        render();
      } else if (action === 'loyalty') {
        const u = c.walkers.find(x => x.uid === uid);
        const def = u && walkerDef(u);
        const ab = def && def.loyaltyAbilities[idx];
        if (!ab) return;
        const why = loyaltyProblem(run, u, idx);
        if (why) { flashToast(why); render(); return; }
        openWalkerUid = null;
        if (ab.target && ab.target !== 'none') {
          selectedBlockerUid = selectedIncomingUid = markedUid = selectedHandUid = null;
          const same = selectedAbilityUid === uid && selectedLoyaltyIdx === idx;
          selectedAbilityUid = same ? null : uid;
          selectedLoyaltyIdx = same ? null : idx;
          render();
          return;
        }
        const res = activateLoyalty(run, uid, idx);
        if (res.ok) { clearPicks(); settled(ab.delta < 0 ? sfxHit : sfxPlay); } else if (res.reason) { flashToast(res.reason); render(); }
      } else if (action === 'activate') {
        const u = c.playerBoard.find(x => x.uid === uid) || c.enchants.find(x => x.uid === uid);
        const ab = u && abilityOf(u);
        if (!ab) return;
        const why = abilityProblem(run, u);
        if (why) { flashToast(why); render(); return; }
        if (ab.target && ab.target !== 'none') {
          selectedBlockerUid = selectedIncomingUid = markedUid = selectedHandUid = null;
          selectedLoyaltyIdx = null;
          selectedAbilityUid = selectedAbilityUid === uid && selectedLoyaltyIdx == null ? null : uid;
          render();
          return;
        }
        const res = activateAbility(run, uid);
        if (res.ok) { clearPicks(); settled(ab.mana ? sfxCoin : sfxPlay); } else if (res.reason) { flashToast(res.reason); render(); }
      } else if (action === 'pass-priority') {
        clearPicks();
        if (passPriority(run)) settled(sfxPlay);
      } else if (action === 'cycle-stops') {
        const next = { all: 'key', key: 'off', off: 'all' }[getStopMode()] || 'all';
        setStopMode(next);
        try { localStorage.setItem('kds_cards_stops', next); } catch (err) { /* ignore */ }
        render();
      } else if (action === 'tap-boss') {
        if (selectedAbilityUid) aimAbility({ kind: 'boss' }, sfxHit);
        else if (selectedHandUid) {
          if (playCard(run, selectedHandUid, { kind: 'boss' }).ok) { selectedHandUid = null; settled(sfxHit); }
        } else if (c.subPhase === 'player' && (c.declaredAttackers || []).length > 0) {
          commit();
        }
      } else if (action === 'tap-enemy-unit') {
        if (selectedAbilityUid) aimAbility({ kind: 'enemy_creature', uid }, sfxHit);
        else if (!selectedHandUid) tapEnemy(uid);
        else if (playCard(run, selectedHandUid, { kind: 'enemy_creature', uid }).ok) { selectedHandUid = null; settled(sfxHit); }
      } else if (action === 'tap-ally-unit') {
        if (selectedAbilityUid) aimAbility({ kind: 'friendly_creature', uid }, sfxPlay);
        else if (!selectedHandUid) tapAlly(uid);
        else if (playCard(run, selectedHandUid, { kind: 'friendly_creature', uid }).ok) { selectedHandUid = null; settled(sfxPlay); }
      } else if (action === 'clear-attackers') {
        c.declaredAttackers = [];
        c.declaredTargets = {};
        markedUid = null;
        saveRun();
        render();
      } else if (action === 'clear-blocks') {
        clearPicks();
        if (clearBlocks(run)) { saveRun(); render(); }
      } else if (action === 'commit-attack') {
        clearPicks();
        commit();
      } else if (action === 'attack-all') {
        // Only lines them up: nothing attacks until it is confirmed.
        selectedHandUid = null;
        if (declareAllAttackers(run) > 0) { markedUid = null; sfxPlay(); saveRun(); render(); }
      } else if (action === 'resolve-attack') {
        clearPicks();
        if (resolveAttackDamage(run)) settled(sfxHit);
      } else if (action === 'end-turn') {
        clearPicks();
        endPlayerTurn(run);
        onPhaseCheck();
        saveRun();
        render();
      } else if (action === 'auto-block') {
        autoAssignBlockers(run);
        clearPicks();
        sfxPlay();
        saveRun();
        render();
      } else if (action === 'confirm-blocks') {
        clearPicks();
        resolveBlocksAndStartPlayerTurn(run);
        settled(sfxHit);
      }
    }

    // A cat's ability, aimed at what was tapped.
    function aimAbility(ref, sound) {
      const res = selectedLoyaltyIdx != null ? activateLoyalty(run, selectedAbilityUid, selectedLoyaltyIdx, ref) : activateAbility(run, selectedAbilityUid, ref);
      if (res.ok) { selectedAbilityUid = selectedLoyaltyIdx = null; settled(sound); }
      else if (res.reason) { flashToast(res.reason); render(); }
    }

    function commit() {
      const res = commitAttackers(run, { autoResolveIfIdle: true });
      if (res.ok) settled(res.resolved ? sfxHit : sfxPlay);
    }

    // Everything off the battlefield: the map, loot and the stops along the way.
    function stopAction(action, uid, id) {
      const done = (res, sound = sfxCoin) => {
        const ok = res === true || !!(res && res.ok);
        if (ok) { sound(); saveRun(); }
        else if (res && res.reason) flashToast(res.reason);
        render();
        return ok;
      };
      const move = (res, sound = sfxPlay) => {
        const ok = res === true || !!(res && res.ok);
        if (ok) leaveScreen();
        done(res, sound);
      };
      if (action === 'travel') {
        if (!availableNodes(run).includes(id)) {
          render();
        } else move(travelTo(run, id));
      } else if (action === 'leave-stop') move(leaveStop(run));
      else if (action === 'reward-card') {
        const res = takeRewardCard(run, uid);
        if (res.ok && res.left) move(res, sfxCoin);
        else done(res);
      } else if (action === 'reward-relic') done(takeRewardRelic(run, id));
      else if (action === 'rest-nap') done(restNap(run));
      else if (action === 'rest-season') done(restSeason(run), sfxPlay);
      else if (action === 'rest-toss') done(restToss(run), sfxPlay);
      else if (action === 'event-choice') {
        const res = chooseEvent(run, id);
        if (res.ok && res.fight) move(res, sfxHit);
        else done(res, res.won === false ? sfxHit : sfxCoin);
      } else if (action === 'buy-relic') done(buyShopRelic(run, id));
      else if (action === 'buy-card') done(buyShopCard(run, uid));
      else if (action === 'open-pack') done(openShopPack(run, id), sfxPlay);
      else if (action === 'pick-topping') done(pickToppingChoice(run, uid));
      else if (action === 'pick-recipe') done(pickRecipeEnhancement(run, id), sfxPlay);
      else if (action === 'start-trim') done(startShopWork(run, 'trim'), sfxPlay);
      else if (action === 'start-clone') done(startShopWork(run, 'clone'), sfxPlay);
      else if (action === 'buy-heal') done(buySliceHeal(run));
      else if (action === 'reroll') done(rerollShop(run), sfxPlay);
    }

    body.addEventListener('click', (e) => {
      const btn = e.target.closest('[data-action]');
      if (!btn) return;
      const { action, uid, id } = btn.dataset;

      if (action === 'reload-page') { window.location.reload(); return; }
      if (action === 'resume-run') {
        pausedAtMap = false;
        render();
        return;
      }
      if (action === 'start-run') {
        const deck = listDecks().find(d => d.id === btn.dataset.starter);
        run = createRun(deck || btn.dataset.starter);
        leaveScreen();
        sfxPlay();
        saveRun();
        render();
        return;
      }
      if (action === 'new-run' || action === 'abandon-run') {
        if (action === 'abandon-run' && !confirm('Abandon this run and choose a new deck?')) return;
        run = null;
        leaveScreen();
        saveRun();
        render();
        return;
      }
      if (!run) return;

      if (action === 'toggle-deck') {
        showDeckDrawer = !showDeckDrawer;
        render();
      } else if (action === 'toggle-hand-layout') {
        mobileHandLayout = mobileHandLayout === 'grid' ? 'row' : 'grid';
        try { localStorage.setItem('kds_cards_hand_layout', mobileHandLayout); } catch (err) { /* ignore */ }
        render();
      } else if (action === 'close-modal') {
        showDeckDrawer = false;
        run.pick = null;
        saveRun();
        render();
      } else if (action === 'deck-pick') {
        const res = applyDeckAction(run, uid);
        if (res.ok) { sfxCoin(); flashToast(res.message); saveRun(); }
        else if (res.reason) flashToast(res.reason);
        render();
      } else if (action === 'sell-relic') {
        if ((run.phase === 'shop' || run.phase === 'reward') && sellRelic(run, id)) { sfxCoin(); saveRun(); }
        render();
      } else if (run.phase === 'combat') combatAction(action, uid, btn.dataset.idx == null ? null : Number(btn.dataset.idx));
      else stopAction(action, uid, id);
    });

    function onPhaseCheck() {
      if (!run || run.phase === 'combat') return;
      if (run.phase === 'reward' || run.phase === 'victory') sfxWin();
      else if (run.phase === 'defeat') sfxLose();
    }

    function handleBack() {
      if (!run || pausedAtMap) return false;
      if (openWalkerUid) {
        openWalkerUid = null;
      } else if (showDeckDrawer || run.pick) {
        showDeckDrawer = false;
        run.pick = null;
        saveRun();
      } else if (clearPicks()) {
        // Cancel targeting without changing the turn.
      } else if (run.phase === 'map') {
        pausedAtMap = true;
      } else {
        return false;
      }
      render();
      return true;
    }

    loadHd();
    render();
    return {
      handleBack,
      setVisible(visible) {
        panel.hidden = !visible;
        if (visible) render();
        else hdRenderer?.unmount();
      },
    };
  }

  window.initKdsCards = initKdsCards;
})();
