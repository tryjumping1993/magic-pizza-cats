// Pizza Cards' road trip: five acts, each a branching map of stops that ends at
// a rival pizzeria. Data and map-making only; kds_cards.js plays it. Loaded
// before kds_cards.js.
(() => {
  'use strict';

  const FLOORS = 11; // stops on any road before the rival pizzeria
  const LANES = 4;
  const ROADS = 5;   // walks laid across the map; where they meet, they share stops
  // Kept for compatibility with existing run data.
  const STRIKES = [50, 75, 100, 130, 200];

  const STOPS = {
    fight: { name: 'Skirmish', icon: '⚔️', tip: 'A kitchen brawl: coins and a new card' },
    elite: { name: 'Elite', icon: '💀', tip: 'A famous monster. A hard fight that pays a Chef Joker' },
    event: { name: 'Mystery Order', icon: '❓', tip: 'Who knows what is in the box?' },
    shop: { name: 'Tavern', icon: '🛒', tip: 'Spend Dough Coins on cards, Jokers and deck work' },
    rest: { name: 'Break Room', icon: '💤', tip: 'Nap, season a card, or throw one out' },
    treasure: { name: 'Walk-in Fridge', icon: '🎁', tip: 'A free Chef Joker' },
    boss: { name: 'Rival Pizzeria', icon: '👑', tip: 'Beat it to clear the act' },
  };

  // --- The road -------------------------------------------------------------
  // Some stops are the same on every road: it opens with a fight, finds a fridge
  // half way and a break room at the rival's door.
  const FIXED = { 0: 'fight', 5: 'treasure', [FLOORS - 1]: 'rest' };
  const NEVER_TWICE = ['elite', 'shop', 'rest']; // not on two stops in a row
  const EARLY = [['fight', 60], ['event', 34], ['shop', 6]];
  const LATER = [['fight', 42], ['event', 24], ['elite', 15], ['shop', 9], ['rest', 10]];

  function weighted(list, rng) {
    const total = list.reduce((sum, [, w]) => sum + w, 0);
    let at = rng() * total;
    for (const [value, w] of list) {
      at -= w;
      if (at <= 0) return value;
    }
    return list[list.length - 1][0];
  }

  function generateMap(rng = Math.random) {
    const grid = Array.from({ length: FLOORS }, () => new Map());
    const idOf = (floor, lane) => `f${floor}l${lane}`;
    const stopAt = (floor, lane) => {
      let stop = grid[floor].get(lane);
      if (!stop) {
        stop = { id: idOf(floor, lane), floor, lane, type: null, next: [] };
        grid[floor].set(lane, stop);
      }
      return stop;
    };
    // Two roads may meet at a stop but never cross between stops.
    const crosses = (floor, from, to) => from !== to && !!grid[floor].get(to)?.next.includes(idOf(floor + 1, from));

    let first = null;
    for (let road = 0; road < ROADS; road += 1) {
      let lane = Math.min(LANES - 1, Math.floor(rng() * LANES));
      if (road === 0) first = lane;
      else if (road === 1 && lane === first) lane = (lane + 2) % LANES; // always a choice at the start
      stopAt(0, lane);
      for (let floor = 0; floor < FLOORS - 1; floor += 1) {
        const ways = [lane - 1, lane, lane + 1].filter(to => to >= 0 && to < LANES && !crosses(floor, lane, to));
        const to = ways[Math.min(ways.length - 1, Math.floor(rng() * ways.length))];
        const here = stopAt(floor, lane), there = stopAt(floor + 1, to);
        if (!here.next.includes(there.id)) here.next.push(there.id);
        lane = to;
      }
    }

    const stops = grid.flatMap(row => [...row.values()].sort((a, b) => a.lane - b.lane));
    const before = stop => stops.filter(s => s.next.includes(stop.id));
    const after = stop => stops.filter(s => stop.next.includes(s.id));
    const fits = (stop, type) => !(type === 'rest' && (stop.floor < 3 || stop.floor === FLOORS - 2))
      && !(type === 'elite' && stop.floor < 3)
      && !(NEVER_TWICE.includes(type) && before(stop).concat(after(stop)).some(s => s.type === type));

    for (const stop of stops) {
      if (FIXED[stop.floor]) { stop.type = FIXED[stop.floor]; continue; }
      const odds = (stop.floor < 3 ? EARLY : LATER).filter(([type]) => fits(stop, type));
      stop.type = weighted(odds, rng);
    }
    // Every map offers a tavern in each half and at least two elites to chase.
    const ensure = (type, wanted, floors) => {
      const have = () => stops.filter(s => s.type === type && floors.includes(s.floor)).length;
      while (have() < wanted) {
        const open = stops.filter(s => !FIXED[s.floor] && floors.includes(s.floor) && (s.type === 'fight' || s.type === 'event') && fits(s, type));
        if (!open.length) break;
        open[Math.min(open.length - 1, Math.floor(rng() * open.length))].type = type;
      }
    };
    ensure('shop', 1, [1, 2, 3, 4]);
    ensure('shop', 1, [6, 7, 8, 9]);
    ensure('elite', 2, [3, 4, 6, 7, 8, 9]);

    for (const stop of grid[FLOORS - 1].values()) stop.next = ['boss'];
    return { nodes: stops, boss: { id: 'boss', floor: FLOORS, lane: (LANES - 1) / 2, type: 'boss', next: [] } };
  }

  // --- Who stands in the way -------------------------------------------------
  // How hard an act is: health multipliers for ordinary foes, elites and the
  // rival; then, for ordinary foes and rivals, extra attack and health for their
  // minions, extra damage on their spells, and how many minions are waiting when
  // a fight starts.
  const grit = (hp, elite, boss, atk, health, spell, waiting) => ({ hp, elite, boss, atk, health, spell, waiting });
  const m = (name, sprite, icon, atk, hp, kw = []) => ({ name, sprite, icon, atk, hp, kw });
  const spell = (name, type, val) => ({ name, type, val });
  // A dark Walker: id, name, icon, starting Loyalty, [+1 name, rule, effects], [ultimate cost, name, rule, effects].
  const dw = (id, name, icon, loyalty, plus, ult) => ({ id, name, icon, loyalty, plus: { name: plus[0], rule: plus[1], fx: plus[2] }, ult: { cost: ult[0], name: ult[1], rule: ult[2], fx: ult[3] } });
  // Ordinary fights: they send help every other turn and cast now and then.
  const foe = (id, sprite, name, icon, hp, over) => ({ id, sprite, name, icon, hp, tag: 'Skirmish', passive: 'Calls in help every other turn', summonEvery: 2, spellEvery: 4, ...over });

  const ACTS = [
    {
      id: 'alley', name: 'The Back Alley', blurb: 'Rats, possums and the smell of old fryer oil.',
      grit: grit(1.5, 1.3, 1.55, 1, 0, 0, 1),
      // Dark Walkers: the foes' own planeswalkers. +1 each Boss turn; the ultimate fires once Loyalty reaches its cost.
      dark: [
        dw('rat_king', 'The Rat King', '👑', 4, ['Scurry', 'A 1/1 Cheese Rat joins the fight', [{ t: 'summon', name: 'Cheese Rat', sprite: 'rat', icon: '🐭', atk: 1, hp: 1, kw: ['haste'] }]], [6, 'Plague Swarm', 'Three 2/1 Rats with Haste join', [{ t: 'summon', count: 3, name: 'Plague Rat', sprite: 'rat', icon: '🐀', atk: 2, hp: 1, kw: ['haste'] }]]),
        dw('grease_ghost', 'Grease Ghost', '👻', 3, ['Slick', '1 damage to each of your cats', [{ t: 'hit_cats', n: 1 }]], [5, 'Grease Fire', '3 damage to each cat and to you', [{ t: 'hit_cats', n: 3 }, { t: 'hit_player', n: 3 }]]),
      ],
      foes: [
        foe('alley_rats', 'rat', 'Rat Pack', '🐀', 10, { minions: [m('Cheese Rat', 'rat', '🐭', 2, 1, ['haste']), m('Cart Guard', 'rat', '🐀', 1, 3, ['defender'])], spell: spell('Gnaw', 'dmg_player', 1) }),
        foe('possum_prowl', 'possum', 'Possum Prowlers', '🐁', 12, { minions: [m('Sewer Thief', 'possum', '🐁', 2, 2), m('Playing Dead', 'possum', '💤', 1, 3)], spell: spell('Trash Toss', 'dmg_player', 2) }),
        foe('roof_pigeons', 'pigeon', 'Rooftop Pigeons', '🐦', 9, { minions: [m('Dive Pigeon', 'pigeon', '🐦', 1, 1, ['flying']), m('Crumb Hawk', 'magpie', '🐦', 2, 1, ['flying'])], spell: spell('Splat', 'dmg_player', 1) }),
        foe('skunk_cart', 'skunk', 'Stinky Skunk Cart', '🦨', 11, { passive: 'Stinks: 1 damage to a cat on odd turns', turnStart: 'stink_odd', minions: [m('Cart Rat', 'rat', '🐀', 2, 2), m('Odor Cloud', 'skunk', '💨', 1, 2)], spell: spell('Spray', 'aoe_ally_1', 1) }),
      ],
      boss: {
        id: 'greasy_gus', sprite: 'greasy_gus', name: 'Greasy Gus', shop: "Gus's Grease Pit", icon: '🍟', hp: 32, tag: 'Rival Pizzeria',
        passive: 'Grease slick: freezes your strongest cat on even turns', turnStart: 'grease_slick', summonEvery: 1, spellEvery: 3,
        minions: [m('Fryer Rat', 'rat', '🐀', 2, 1, ['haste']), m('Grease Blob', 'yeastbeast', '🫧', 1, 4, ['defender']), m('Dumpster Possum', 'possum', '🐁', 2, 2)],
        spell: spell('Hot Oil Splash', 'dmg_player', 2),
        phase2: {
          title: 'Deep Fry!', line: 'Gus dunks himself in batter',
          arrivals: [m('Delivery Scooter', 'wheel', '🛵', 2, 2, ['haste'])],
          changes: { passive: 'Battered: Armor 1 against attacks of 3+', turnStart: null, armor: 1, spell: spell('Fryer Flare', 'aoe_ally_1', 1) },
        },
      },
    },
    {
      id: 'harbor', name: 'Harbor Market', blurb: 'Salt air, slippery docks and a very cold aisle.',
      grit: grit(1.7, 1.4, 1.7, 2, 1, 1, 1),
      dark: [
        dw('tide_hag', 'The Tide Hag', '🧜', 4, ['Undertow', 'Your strongest cat is frozen for a turn', [{ t: 'freeze_cat', turns: 1 }]], [6, 'Flood', 'Every cat of yours is frozen for 2 turns', [{ t: 'freeze_cats', turns: 2 }]]),
        dw('salt_siren', 'Salt Siren', '🧿', 3, ['Siren Song', 'You will have 1 less Oven Heat next turn', [{ t: 'heat_tax', n: 1 }]], [5, 'Wail', 'You discard 2 cards and take 3', [{ t: 'discard', n: 2 }, { t: 'hit_player', n: 3 }]]),
      ],
      foes: [
        foe('snail_trail', 'snail', 'Slime Trail Snails', '🐌', 16, { minions: [m('Shell Snail', 'snail', '🐌', 1, 5, ['defender']), m('Escargot Rush', 'snail', '🐌', 3, 2)], spell: spell('Slime', 'dmg_strongest_ally', 2) }),
        foe('turtle_crew', 'turtle', 'Wharf Turtle Crew', '🐢', 18, { minions: [m('Turtle Guard', 'turtle', '🐢', 2, 4, ['defender']), m('Shell Slinger', 'turtle', '🐢', 3, 2)], spell: spell('Tide Slap', 'dmg_player', 2) }),
        foe('wasp_nest', 'wasp', 'Basil Wasp Nest', '🐝', 14, { summonEvery: 1, passive: 'The nest never stops buzzing', minions: [m('Stinger', 'wasp', '🐝', 2, 1, ['flying']), m('Venom Drone', 'wasp', '🐝', 1, 1, ['flying', 'deathtouch'])], spell: spell('Swarm', 'aoe_ally_1', 1) }),
        foe('tomato_patch', 'tomato', 'Angry Tomato Patch', '🍅', 17, { minions: [m('Roma Brawler', 'tomato', '🍅', 3, 2), m('Beefsteak', 'tomato', '🍅', 2, 5)], spell: spell('Sauce Burst', 'dmg_player', 2) }),
      ],
      boss: {
        id: 'frostbite_franny', sprite: 'frostbite_franny', name: 'Frostbite Franny', shop: "Franny's Freezer Aisle", icon: '🧊', hp: 48, tag: 'Rival Pizzeria',
        passive: 'Cold snap: freezes a random cat on odd turns', turnStart: 'freeze_odd', summonEvery: 1, spellEvery: 3,
        minions: [m('Frozen Slice', 'deepdish', '🧊', 2, 5, ['defender']), m('Icicle Bat', 'bat', '🦇', 3, 2, ['flying']), m('Microwave Meal', 'frost', '📦', 3, 3)],
        spell: spell('Brain Freeze', 'aoe_ally_1', 1),
        phase2: {
          title: 'Freezer Burn!', line: 'Franny refreezes herself solid',
          arrivals: [m('Ice Sculpture', 'frost', '🗿', 1, 6, ['defender'])],
          changes: { passive: 'Refreezes: heals 2 every turn', turnStart: 'heal_2', spell: spell('Blizzard', 'aoe_ally_2', 2) },
        },
      },
    },
    {
      id: 'arcade', name: 'Arcade Row', blurb: 'Blinking lights, sticky tokens and singing mascots.',
      grit: grit(1.75, 1.45, 1.7, 2, 2, 1, 2),
      dark: [
        dw('mascot_mimic', 'Mascot Mimic', '🎭', 4, ['Rigged Claw', 'You lose 2 coins', [{ t: 'coins', n: 2 }]], [6, 'Jackpot', 'You discard 2 cards and take 4', [{ t: 'discard', n: 2 }, { t: 'hit_player', n: 4 }]]),
        dw('cabinet_ghost', 'Cabinet Ghost', '🕹️', 3, ['Static', '2 damage to a random cat', [{ t: 'hit_random_cat', n: 2 }]], [5, 'Blue Screen', 'Every cat is frozen for 2 turns; each Walker loses 2 Loyalty', [{ t: 'freeze_cats', turns: 2 }, { t: 'hit_walkers', n: 2 }]]),
      ],
      foes: [
        foe('magpie_mob', 'magpie', 'Magpie Mob', '🐦', 23, { passive: 'Pickpockets 1 coin every turn', turnStart: 'pickpocket', minions: [m('Coin Magpie', 'magpie', '🐦', 3, 2, ['flying']), m('Hoarder', 'magpie', '💰', 2, 5, ['reach'])], spell: spell('Shiny Grab', 'dmg_player', 3) }),
        foe('dog_pound', 'dog', 'Delivery Dog Pound', '🐶', 27, { minions: [m('Good Boy', 'dog', '🐶', 3, 4), m('Zoomies', 'dog', '💨', 4, 2, ['haste'])], spell: spell('Bark', 'dmg_strongest_ally', 3) }),
        foe('medic_squad', 'medic', 'Rat Medic Squad', '🩹', 22, { passive: 'Patches up 2 health every turn', turnStart: 'heal_2', minions: [m('Nurse Rat', 'medic', '🩹', 2, 4, ['lifelink']), m('Orderly', 'medic', '🛏️', 4, 3)], spell: spell('Big Needle', 'dmg_strongest_ally', 3) }),
        foe('wheel_gang', 'wheel', 'Rolling Wheel Gang', '🛞', 24, { minions: [m('Pizza Wheel', 'wheel', '🍕', 4, 2, ['haste']), m('Hubcap', 'wheel', '🛡️', 2, 6, ['defender'])], spell: spell('Pile-Up', 'aoe_ally_1', 1) }),
      ],
      boss: {
        id: 'wacky_wendell', sprite: 'wacky_wendell', name: 'Wacky Wendell', shop: "Wendell's Pizza Arcade", icon: '🎪', hp: 62, tag: 'Rival Pizzeria',
        passive: 'Token tax: takes 2 coins and zaps you for 1 each turn', turnStart: 'token_tax', summonEvery: 1, spellEvery: 3,
        minions: [m('Animatronic Pup', 'dog', '🤖', 3, 4), m('Skee-Ball Bandit', 'possum', '🎳', 4, 2, ['haste']), m('Claw Machine', 'shellosaur', '🕹️', 2, 6, ['defender', 'reach'])],
        spell: spell('Jackpot Jolt', 'dmg_player', 3),
        phase2: {
          title: 'Haywire!', line: 'The animatronics are malfunctioning',
          arrivals: [m('Haywire Hopper', 'whelp', '⚡', 4, 3, ['haste'])],
          changes: { passive: 'Haywire: his mascots gain +1 attack every turn', turnStart: 'buff_minions_atk', spell: spell('Short Circuit', 'dmg_strongest_ally', 5) },
        },
      },
    },
    {
      id: 'uptown', name: 'Uptown Kitchens', blurb: 'Glass towers, franchise fees and prehistoric security.',
      grit: grit(1.55, 1.25, 1.65, 1, 3, 1, 2),
      dark: [
        dw('franchise_fiend', 'Franchise Fiend', '💼', 4, ['Royalties', 'Every enemy minion gets +1 attack for good', [{ t: 'buff_foes', n: 1 }]], [6, 'Hostile Takeover', 'Two 4/4 Security Guards join', [{ t: 'summon', count: 2, name: 'Security Guard', sprite: 'dino', icon: '🦖', atk: 4, hp: 4 }]]),
        dw('tar_spirit', 'Tar Pit Spirit', '🫥', 3, ['Sink', 'The Boss heals 3', [{ t: 'heal_boss', n: 3 }]], [5, 'Drown', '4 damage to each of your cats', [{ t: 'hit_cats', n: 4 }]]),
      ],
      foes: [
        foe('raptor_pen', 'trex', 'Crust Raptor Pen', '🦖', 33, { minions: [m('Crust Raptor', 'trex', '🦖', 5, 3, ['first_strike']), m('Tricera Guard', 'tricera', '🦕', 3, 7, ['defender'])], spell: spell('Chomp', 'dmg_strongest_ally', 4) }),
        foe('phantom_choir', 'phantom', 'Phantom Pie Choir', '👻', 29, { minions: [m('Wailing Slice', 'phantom', '👻', 4, 3, ['flying']), m('Echo', 'phantom', '🎵', 3, 3, ['flying', 'lifelink'])], spell: spell('High Note', 'aoe_ally_1', 1) }),
        foe('moth_swarm', 'mothzarella', 'Mozzamoth Swarm', '🦋', 31, { minions: [m('Mozzamoth', 'mothzarella', '🦋', 4, 3, ['flying']), m('Cheese Larva', 'mothzarella', '🐛', 2, 6)], spell: spell('Dust Cloud', 'aoe_ally_2', 2) }),
        foe('whelp_roost', 'whelp', 'Ember Whelp Roost', '🐉', 30, { passive: 'Cinders: 1 damage to all cats on odd turns', turnStart: 'cinder_odd', minions: [m('Ember Whelp', 'whelp', '🐉', 4, 3, ['flying']), m('Nest Guard', 'whelp', '🥚', 3, 6, ['defender'])], spell: spell('Flare', 'dmg_player', 3) }),
      ],
      boss: {
        id: 'mr_margin', sprite: 'mr_margin', name: 'Mr. Margin', shop: 'MegaSlice Incorporated', icon: '💼', hp: 80, tag: 'Rival Pizzeria',
        passive: 'Armor 1. Franchising: new hires arrive with +1/+1', armor: 1, onSummonBuff: { atk: 1, hp: 1 }, summonEvery: 1, spellEvery: 3,
        minions: [m('Intern Drone', 'mothership', '🛸', 3, 2, ['flying']), m('Middle Manager', 'inspector', '📋', 2, 6, ['defender']), m('Delivery Fleet', 'wheel', '🚚', 4, 3)],
        spell: spell('Layoffs', 'dmg_strongest_ally', 6),
        phase2: {
          title: 'Hostile Takeover!', line: 'Your recipes are company property now',
          arrivals: [m('Company Lawyer', 'ratula', '⚖️', 3, 5, ['deathtouch'])],
          changes: { passive: 'Armor 1. Franchises a copy of your strongest cat on even turns', turnStart: 'takeover', spell: spell('Audit', 'drain_player', 4) },
        },
      },
    },
    {
      id: 'shadow', name: 'The Shadow District', blurb: 'Where the ovens burn black and Ganondough is listening.',
      grit: grit(2.0, 1.45, 2.4, 3, 3, 2, 3),
      dark: [
        dw('dough_shade', "Ganondough's Shade", '🌑', 5, ['Dark Proof', 'Each of your Walkers loses 1 Loyalty', [{ t: 'hit_walkers', n: 1 }]], [7, 'Black Oven', '5 damage to you and to every cat', [{ t: 'hit_player', n: 5 }, { t: 'hit_cats', n: 5 }]]),
        dw('shadow_nonna', 'Shadow Nonna', '👵', 4, ['Evil Eye', 'You take 2 damage', [{ t: 'hit_player', n: 2 }]], [6, 'Family Curse', 'Every enemy minion gets +2 attack for good; you discard 2', [{ t: 'buff_foes', n: 2 }, { t: 'discard', n: 2 }]]),
      ],
      foes: [
        foe('scoville_cult', 'scoville', 'Scoville Cult', '🌶️', 42, { summonEvery: 1, passive: 'The faithful keep coming and wear your Walkers down: -1 Loyalty every other turn', turnStart: ['erode_loyalty', 'enrage'], minions: [m('Pepper Zealot', 'scoville', '🌶️', 4, 3, ['haste']), m('Ghost Pepper', 'phantom', '👻', 3, 3, ['deathtouch'])], spell: spell('Capsaicin', 'dmg_player', 3) }),
        foe('rancid_horde', 'yeastbeast', 'Rancid Yeast Horde', '🫧', 44, { passive: 'Regrows 3 health every turn. Enrages from turn 6', turnStart: ['heal_3', 'enrage'], minions: [m('Rancid Blob', 'yeastbeast', '🫧', 4, 6), m('Spore Brute', 'tomato', '🍄', 5, 4, ['trample'])], spell: spell('Spore Burst', 'aoe_ally_2', 2) }),
        foe('wyrm_brood', 'wyrm', 'Ash Wyrm Brood', '🐉', 46, { passive: 'Ash burns away one of your Enchantments every third turn. Enrages from turn 6', turnStart: ['purge_enchant', 'enrage'], minions: [m('Wyrmling', 'wyrm', '🐉', 5, 4, ['flying']), m('Cinder Guard', 'deepdish', '🛡️', 4, 7, ['defender'])], spell: spell('Ashfall', 'aoe_ally_2', 2) }),
        foe('frost_wraiths', 'frost', 'Frostbound Wraiths', '❄️', 42, { passive: 'Chills a random cat on odd turns. Enrages from turn 6', turnStart: ['freeze_odd', 'enrage'], minions: [m('Wraith', 'frost', '👻', 5, 4, ['flying']), m('Iceberg', 'turtle', '🧊', 3, 8, ['defender'])], spell: spell('Hailstones', 'dmg_player', 4) }),
      ],
      boss: {
        id: 'nonna_nera', sprite: 'nonna_nera', name: 'Nonna Nera', shop: 'La Forno Nero', icon: '🔮', hp: 100, tag: 'Rival Pizzeria',
        passive: 'Dark recipe: a Curse every third turn, and she burns an Enchantment too. Enrages from turn 6', turnStart: ['nonna_curse', 'purge_enchant', 'enrage'], summonEvery: 1, spellEvery: 3,
        startMinions: [m('Shadow Meatball', 'phantom', '🍝', 4, 5)],
        minions: [m('Shadow Meatball', 'phantom', '🍝', 5, 5, ['trample']), m('Black Oven Imp', 'whelp', '👿', 4, 3, ['flying', 'lifelink']), m('Cursed Cannoli', 'brioche', '🥐', 3, 7, ['defender'])],
        spell: spell('Evil Eye', 'drain_player', 4),
        phase2: {
          title: "Ganondough's Blessing!", line: 'The Dark Lord answers her prayer', heal: 18,
          arrivals: [m('Dread Calzone', 'wyrm', '👹', 5, 5, ['trample'])],
          changes: { passive: 'Blessed: her minions grow every turn and she drains you', turnStart: ['ganondough_aura', 'purge_enchant'], spell: spell('Cataclysm', 'dmg_player', 4) },
        },
      },
    },
  ];

  // --- Mystery orders --------------------------------------------------------
  // Each choice either applies its effects, or rolls its gamble and applies the
  // winning or losing set. kds_cards.js knows what every effect does.
  const choice = (id, label, detail, text, effects = [], over = {}) => ({ id, label, detail, text, effects, ...over });
  const gamble = (id, label, detail, chance, win, lose, over = {}) => ({ id, label, detail, effects: [], gamble: { chance, win, lose }, ...over });
  const outcome = (text, ...effects) => ({ text, effects });
  const coins = val => ({ type: 'coins', val });
  const heal = val => ({ type: 'heal', val });
  const hurt = val => ({ type: 'hurt', val });
  const maxhp = val => ({ type: 'maxhp', val });
  const curse = id => ({ type: 'curse', id });
  const pickCard = (action, id) => ({ type: 'pick', action, id });
  const relic = { type: 'relic' };

  const EVENTS = [
    {
      id: 'ticking_box', title: 'A Suspicious Delivery', art: 'pack:0',
      text: 'An unmarked box sits on the back step. Something inside is ticking. Or sizzling.',
      choices: [
        gamble('open', 'Open it', '60% a Chef Joker · 40% a Grease Fire', .6,
          outcome('A gleaming Chef Joker, still warm!', relic), outcome('It bursts into flames.', curse('grease_fire'))),
        choice('sell', 'Sell it unopened', '+12 coins', 'Somebody else’s problem now.', [coins(12)]),
        choice('leave', 'Leave it', 'Nothing happens', 'You step over it and get back to work.'),
      ],
    },
    {
      id: 'inspection', title: 'Surprise Inspection', art: 'foe:inspector',
      text: 'The Health Inspector taps a clipboard and stares very hard at your skillet.',
      choices: [
        choice('pay', 'Pay the fine', '-12 coins · +4 max HP', 'A spotless record does wonders for morale.', [coins(-12), maxhp(4)], { cost: 12 }),
        gamble('argue', 'Argue it out', '50% +14 coins · 50% an Unpaid Invoice', .5,
          outcome('You win the argument and a refund.', coins(14)), outcome('The inspector files the paperwork.', curse('unpaid_invoice'))),
        choice('scrub', 'Deep clean everything', '-5 HP · remove a card', 'You scrub until your paws ache.', [hurt(5), pickCard('trim')]),
      ],
    },
    {
      id: 'starter_shrine', title: 'The Sourdough Shrine', art: 'card:herb_gardener',
      text: 'A jar of ancient starter bubbles on a mossy pedestal. It seems hungry.',
      choices: [
        choice('feed', 'Feed the starter', '-6 HP · season a card with Extra Cheese', 'It gurgles happily and gives something back.', [hurt(6), pickCard('enhance', 'extra_cheese')]),
        choice('taste', 'Take a spoonful', '+6 max HP · gain Moldy Dough', 'Bracing! Slightly fuzzy.', [maxhp(6), curse('moldy_dough')]),
        choice('bow', 'Bow politely', 'Heal 6', 'The jar fogs warmly.', [heal(6)]),
      ],
    },
    {
      id: 'pie_toss', title: 'The Pie Toss Wager', art: 'card:dough_acrobat',
      text: 'A regular bets you can’t spin a pie behind your back without dropping it.',
      choices: [
        gamble('small', 'Bet 10 coins', '50% win 16 · 50% lose 10', .5,
          outcome('Flawless spin. Pay up!', coins(16)), outcome('Cheese side down.', coins(-10)), { cost: 10 }),
        gamble('big', 'Bet 25 coins', '45% a Chef Joker · 55% lose 25', .45,
          outcome('The crowd goes wild. They hand over a Joker.', relic), outcome('It lands on the ceiling fan.', coins(-25)), { cost: 25 }),
        choice('pass', 'Decline', 'Nothing happens', 'Discretion is the better part of flour.'),
      ],
    },
    {
      id: 'recipe_box', title: 'Grandma’s Recipe Box', art: 'card:recipe_scroll',
      text: 'A tin of index cards in careful handwriting, smelling of oregano.',
      choices: [
        choice('learn', 'Learn a secret recipe', 'Gain a seasoned rare card', 'You commit it to memory.', [{ type: 'card', rarity: 'rare', enhanced: true }]),
        choice('trade', 'Trade the tin', '+18 coins', 'A collector pays handsomely.', [coins(18)]),
        choice('copy', 'Copy out a favourite', 'Clone a card in your deck', 'Practice makes two.', [pickCard('clone')]),
      ],
    },
    {
      id: 'runaway_dough', title: 'Runaway Dough', art: 'foe:yeastbeast',
      text: 'Last night’s batch has grown legs and is heading for the door.',
      choices: [
        choice('punch', 'Punch it down', '-7 HP · +22 coins', 'A long fight, but it makes excellent bread.', [hurt(7), coins(22)]),
        choice('rise', 'Let it rise', 'Fight it for a richer reward', 'It rises. Oh dear.', [{ type: 'fight', kind: 'ambush' }]),
        choice('shoo', 'Hold the door for it', 'Heal 3', 'Free dough, free to go.', [heal(3)]),
      ],
    },
    {
      id: 'catnip', title: 'The Catnip Stash', art: 'card:pesto_panther',
      text: 'Behind the flour bins: one enormous sack of premium catnip.',
      choices: [
        choice('share', 'Share it with the crew', 'Season 2 random cards · -4 HP', 'Things get rowdy. Productive, but rowdy.', [{ type: 'season', count: 2 }, hurt(4)]),
        choice('sell', 'Sell it', '+26 coins · gain an Unpaid Invoice', 'The buyer says the cheque is in the mail.', [coins(26), curse('unpaid_invoice')]),
        choice('roll', 'Roll in it', 'Heal 12', 'No regrets.', [heal(12)]),
      ],
    },
    {
      id: 'rival_flyer', title: 'A Rude Flyer', art: 'foe:dog',
      text: 'A flyer for a rival pizzeria is taped over your sign. It calls your crust “fine”.',
      choices: [
        choice('crash', 'Crash their stall', 'Fight an Elite right now', 'Their champion steps out.', [{ type: 'fight', kind: 'elite' }]),
        choice('study', 'Study their menu', 'Gain a random card', 'Not bad. You are stealing that.', [{ type: 'card' }]),
        choice('tear', 'Tear it down', '+3 max HP', 'That felt very good.', [maxhp(3)]),
      ],
    },
    {
      id: 'broken_oven', title: 'The Coughing Oven', art: 'card:flash_bake',
      text: 'An abandoned brick oven spits sparks every time you walk past.',
      choices: [
        choice('fix', 'Fix it yourself', '-4 HP · season a card with Charred Foil', 'Singed whiskers, glorious sear.', [hurt(4), pickCard('enhance', 'charred')]),
        choice('repair', 'Call a repair cat', '-12 coins · remove a card', 'The repair cat hauls off some junk.', [coins(-12), pickCard('trim')], { cost: 12 }),
        gamble('kick', 'Kick it', '50% +18 coins · 50% a Grease Fire', .5,
          outcome('A hidden coin drawer pops open.', coins(18)), outcome('You started a Grease Fire.', curse('grease_fire'))),
      ],
    },
    {
      id: 'stray', title: 'The Stray at the Back Door', art: 'card:delivery_kitten',
      text: 'A scruffy cat paws at the screen and gives you the look.',
      choices: [
        choice('adopt', 'Adopt the stray', 'Gain a seasoned cat', 'Welcome to the crew.', [{ type: 'card', kind: 'creature', enhanced: true }]),
        choice('lunch', 'Share your lunch', '-5 HP · +5 max HP', 'Hungry now, but strangely stronger.', [hurt(5), maxhp(5)]),
        choice('wave', 'Wish it luck', 'Nothing happens', 'It judges you and leaves.'),
      ],
    },
    {
      id: 'critic', title: 'The Food Critic', art: 'card:sphinx_chef',
      text: 'A famous critic sits down, folds a napkin and says, “Impress me.”',
      choices: [
        gamble('best', 'Serve your boldest pie', '65% +26 coins and +2 max HP · 35% an Unpaid Invoice', .65,
          outcome('“Transcendent.” The tips pour in.', coins(26), maxhp(2)), outcome('“I won’t be paying for that.”', curse('unpaid_invoice'))),
        choice('usual', 'Serve the usual', '+10 coins', '“Perfectly adequate.”', [coins(10)]),
        choice('hide', 'Hide in the pantry', 'Heal 5', 'You enjoy a quiet snack.', [heal(5)]),
      ],
    },
    {
      id: 'dumpster', title: 'Something Shiny', art: 'foe:possum',
      text: 'Something glints at the very bottom of a dumpster.',
      choices: [
        gamble('dive', 'Dive in', '55% a Chef Joker · 45% -8 HP', .55,
          outcome('A Chef Joker, barely used!', relic), outcome('A possum was using it. It objects.', hurt(8))),
        choice('rummage', 'Rummage carefully', '+8 coins', 'Loose change adds up.', [coins(8)]),
        choice('walk', 'Walk past', 'Nothing happens', 'Some mysteries can stay mysteries.'),
      ],
    },
    {
      id: 'confessional', title: 'The Dough Confessional', art: 'card:mozz_cleric',
      text: 'A quiet booth behind a curtain of cheese. A soft voice offers absolution.',
      choices: [
        choice('confess', 'Confess your kitchen sins', '-8 coins · remove every Curse', 'You feel light as meringue.', [coins(-8), { type: 'cleanse' }], { cost: 8 }),
        choice('donate', 'Leave an offering', '-15 coins · +6 max HP', 'Blessed be the crust.', [coins(-15), maxhp(6)], { cost: 15 }),
        choice('sit', 'Sit quietly', 'Heal 7', 'A much needed moment.', [heal(7)]),
      ],
    },
  ];

  window.KdsCardsActs = { FLOORS, LANES, STRIKES, STOPS, ACTS, EVENTS, generateMap };
})();
