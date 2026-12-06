const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const context = vm.createContext({ window: {} });
for (const file of ['kds_cards_acts.js', 'kds_cards.js']) {
  vm.runInContext(fs.readFileSync(path.join(__dirname, '../app/src/main/assets/game', file), 'utf8'), context, { filename: file });
}
const E = context.window.KdsCardsEngine;

function fixedRng(seq = [0.2, 0.7, 0.4, 0.9, 0.1]) {
  let i = 0;
  return () => {
    const v = seq[i % seq.length];
    i += 1;
    return v;
  };
}

// A fight against a known foe, so no random passive gets into the arithmetic.
function fightRun(starter = 'woodfired', foeId = 'alley_rats', rng = fixedRng()) {
  const run = E.createRun(starter, rng);
  E.startCombat(run, E.findFoeDef(foeId), 'fight', rng);
  return run;
}

// A repeatable stream of random numbers for walking many maps.
function seeded(seed) {
  let s = seed;
  return () => {
    s = (s + 0x6D2B79F5) | 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

// Put the chef one step short of a stop of this kind and walk onto it.
function visit(run, type, rng = seeded(7)) {
  for (let attempt = 0; attempt < 50; attempt += 1) {
    const node = run.map.nodes.find(n => n.type === type);
    if (node) {
      const from = run.map.nodes.find(n => n.next.includes(node.id));
      run.phase = 'map';
      run.nodeId = from ? from.id : null;
      assert.equal(E.travelTo(run, node.id, rng).ok, true);
      return node;
    }
    run.map = E.createRun('house', seeded(attempt + 1)).map;
  }
  throw new Error(`no ${type} on any map`);
}

// Give synthetic encounters enough wild mana for tests of mechanics other than mana payment.
function refuel(combat, amount) {
  combat.heat = amount;
  combat.mana = { wild: amount };
}

// Finish the fight in progress with a spell.
function finish(run) {
  run.combat.bossHp = 2;
  refuel(run.combat, 5);
  const spell = E.instantiateCard('blaze_spell');
  run.combat.hand = [spell];
  assert.equal(E.playCard(run, spell.uid, { kind: 'boss' }).ok, true);
}

test('A new run starts on the road with a choice of first stops', () => {
  const run = E.createRun('woodfired', seeded(1));
  assert.equal(run.phase, 'map');
  assert.equal(run.actIndex, 0);
  assert.equal(run.deck.length, 16);
  assert.equal(run.deck.filter(E.isPantry).length, 6, 'six of the sixteen are Pantry cards');
  assert.equal(run.combat, null);
  assert.equal(E.ACTS.length, 5);
  const open = E.availableNodes(run);
  assert.ok(open.length >= 2, 'there is a choice from the first step');
  assert.equal(E.travelTo(run, 'boss').ok, false, 'no jumping ahead');

  assert.equal(E.travelTo(run, open[0], seeded(2)).type, 'fight');
  assert.equal(run.phase, 'combat');
  assert.equal(run.combat.hand.length, 7);
  assert.equal(run.combat.heat, 1, 'only the pilot light is lit: the Pantry makes the rest');
  assert.equal(run.combat.maxHeat, 1);
  assert.ok(E.ACTS[0].foes.some(f => f.id === run.combat.bossId));
});

test('Every act map branches, never crosses, and puts eleven stops before the rival', () => {
  assert.ok(E.FLOORS >= 10);
  for (let seed = 1; seed <= 400; seed += 1) {
    const { map } = E.createRun('house', seeded(seed));
    const byId = new Map(map.nodes.concat(map.boss).map(n => [n.id, n]));
    const reached = new Set(map.nodes.filter(n => n.floor === 0).map(n => n.id));
    for (const node of map.nodes) {
      assert.ok(reached.has(node.id), `seed ${seed}: ${node.id} cannot be reached`);
      assert.ok(node.next.length > 0, `seed ${seed}: ${node.id} is a dead end`);
      for (const id of node.next) {
        const to = byId.get(id);
        assert.equal(to.floor, node.floor + 1);
        if (to.type !== 'boss') assert.ok(Math.abs(to.lane - node.lane) <= 1);
        reached.add(id);
        const crossing = map.nodes.some(o => o.floor === node.floor && o.lane === to.lane && to.lane !== node.lane
          && o.next.includes(`f${to.floor}l${node.lane}`));
        assert.ok(to.type === 'boss' || !crossing, `seed ${seed}: roads cross at floor ${node.floor}`);
        if (['elite', 'shop', 'rest'].includes(node.type)) assert.notEqual(to.type, node.type, `seed ${seed}: two ${node.type}s running`);
      }
      if (node.floor === 0) assert.equal(node.type, 'fight');
      if (node.floor === 5) assert.equal(node.type, 'treasure');
      if (node.floor === E.FLOORS - 1) assert.equal(node.type, 'rest');
    }
    assert.ok(reached.has('boss'));
    assert.ok(map.nodes.some(n => n.type === 'shop'), `seed ${seed}: no tavern`);
    assert.ok(map.nodes.some(n => n.type === 'elite'), `seed ${seed}: no elite`);
  }
});

test('Beating all five rival pizzerias wins the run, with each act recorded', () => {
  const run = E.createRun('house', seeded(3));
  for (let act = 0; act < E.ACTS.length; act += 1) {
    assert.equal(run.actIndex, act);
    assert.equal(run.phase, 'map');
    run.nodeId = run.map.nodes.find(n => n.floor === E.FLOORS - 1).id;
    assert.deepEqual([...E.availableNodes(run)], ['boss']);
    E.travelTo(run, 'boss', seeded(act + 10));
    assert.equal(run.combat.bossId, E.ACTS[act].boss.id);
    finish(run);
    assert.equal(run.actClears.length, act + 1);
    assert.equal(run.actClears[act].act, act + 1);
    assert.equal(run.actClears[act].boss, E.ACTS[act].boss.name);
    if (act === E.ACTS.length - 1) break;
    assert.equal(run.phase, 'reward');
    assert.equal(run.reward.relicChoices.length, 3);
    assert.equal(E.takeRewardRelic(run, run.reward.relicChoices[0]).ok, true);
    assert.equal(E.takeRewardRelic(run, run.reward.relicChoices[1]).ok, false, 'only one Joker');
    assert.equal(E.takeRewardCard(run, run.reward.cards[0].uid).left, false, 'the rival\'s spoils wait for the player');
    assert.equal(E.leaveStop(run, seeded(act + 20)), true);
  }
  assert.equal(run.phase, 'victory');
});

test('Fights pay a card, elites pay a Chef Joker too, and defeat ends the run', () => {
  const run = E.createRun('woodfired', seeded(4));
  E.travelTo(run, E.availableNodes(run)[0], seeded(5));
  const coins = run.coins, cards = run.deck.length;
  finish(run);
  assert.equal(run.phase, 'reward');
  assert.equal(run.reward.cards.length, 3);
  assert.ok(run.coins > coins);
  assert.equal(E.takeRewardCard(run, run.reward.cards[1].uid).left, true);
  assert.equal(run.phase, 'map');
  assert.equal(run.deck.length, cards + 1);

  visit(run, 'elite');
  assert.ok(E.BOSS_TIERS[0].some(b => b.id === run.combat.bossId));
  finish(run);
  assert.ok(run.relics.includes(run.reward.relic));
  assert.equal(run.elitesDefeated.length, 1);
  assert.equal(run.actClears.length, 0, 'only rivals clear an act');
  E.leaveStop(run);

  visit(run, 'fight');
  run.relics = [];
  run.playerHp = 1;
  run.combat.bossBoard = [cat('biter', 9, 9)];
  run.combat.playerBoard = [];
  run.combat.hand = [];
  E.endPlayerTurn(run, seeded(6));
  assert.equal(run.phase, 'defeat');
  assert.equal(E.availableNodes(run).length, 0);
});

test('Rivals change their rules once at half health', () => {
  const run = E.createRun('woodfired', seeded(8));
  E.startCombat(run, E.ACTS[0].boss, 'boss', seeded(9));
  const c = run.combat;
  c.bossBoard = [];
  refuel(c, 9);
  c.bossHp = Math.floor(c.bossMaxHp / 2) + 2;
  const before = c.bossPassive;
  const spells = [E.instantiateCard('blaze_spell'), E.instantiateCard('blaze_spell')];
  c.hand = spells.slice();
  E.playCard(run, spells[0].uid, { kind: 'boss' });
  assert.equal(c.phase2, true);
  assert.notEqual(c.bossPassive, before);
  assert.equal(c.bossBoard.length, E.ACTS[0].boss.phase2.arrivals.length);
  const hp = c.bossHp;
  c.playerBoard = [cat('hitter', 4, 4)];
  E.attackWithCreature(run, 'hitter', { kind: 'boss' });
  assert.equal(c.bossHp, hp - 3, 'the second wind brings Armor against attacks');
  E.playCard(run, spells[1].uid, { kind: 'boss' });
  assert.equal(c.bossBoard.length, E.ACTS[0].boss.phase2.arrivals.length, 'only once');

  E.startCombat(run, E.ACTS[4].boss, 'boss', seeded(10));
  const nonna = run.combat;
  refuel(nonna, 9);
  nonna.bossHp = Math.floor(nonna.bossMaxHp / 2) + 1;
  const half = nonna.bossHp;
  const spell = E.instantiateCard('blaze_spell');
  nonna.hand = [spell];
  E.playCard(run, spell.uid, { kind: 'boss' });
  assert.equal(nonna.bossHp, half - 4 + E.ACTS[4].boss.phase2.heal);
});

test('Acts toughen ordinary foes and rivals, while elites keep their own measure', () => {
  const run = E.createRun('house', seeded(11));
  const foe = E.ACTS[0].foes[0], grit = E.ACTS[0].grit;
  E.startCombat(run, foe, 'fight', () => 0);
  assert.equal(run.combat.bossHp, Math.round(foe.hp * grit.hp));
  assert.equal(run.combat.bossBoard.length, grit.waiting);
  assert.equal(run.combat.bossBoard[0].atk, foe.minions[0].atk + grit.atk);
  const elite = E.BOSS_TIERS[4][0];
  run.actIndex = 4;
  E.startCombat(run, elite, 'elite', () => 0);
  assert.equal(run.combat.bossHp, Math.round(elite.hp * E.ACTS[4].grit.elite));
  assert.equal(run.combat.bossBoard.length, (elite.startMinions || []).length);
});

test('Curses clog the hand, bite at the end of a turn, and can be put out or lifted', () => {
  const run = fightRun();
  const c = run.combat;
  const [crust, mold, fire, bill] = ['burnt_crust', 'moldy_dough', 'grease_fire', 'unpaid_invoice'].map(id => E.instantiateCard(id));
  c.hand = [crust, fire];
  refuel(c, 2);
  assert.equal(E.playCard(run, crust.uid).ok, false);
  assert.equal(E.playCard(run, fire.uid).ok, true);
  assert.equal(c.heat, 1);
  assert.equal(c.discardPile.some(x => x.uid === fire.uid), false, 'put out for the whole fight');

  c.hand = [mold, bill];
  c.bossBoard = [];
  c.playerBoard = [];
  run.coins = 9;
  const hp = run.playerHp;
  E.endPlayerTurn(run, () => 0.9); // the help it calls in only guards
  assert.equal(run.playerHp, hp - 1);
  assert.equal(run.coins, 7);
});

test('The tavern sells deck work and only charges once a card is chosen', () => {
  const run = E.createRun('house', seeded(12));
  visit(run, 'shop');
  assert.equal(run.phase, 'shop');
  assert.equal(run.shop.cards.length, 3);
  assert.ok(run.shop.relics.length > 0);

  run.coins = 50;
  assert.equal(E.openShopPack(run, 'recipe_pack', seeded(13)).ok, true);
  const chosen = run.shop.openPack.choices[0];
  assert.equal(E.pickRecipeEnhancement(run, chosen), true);
  const dish = run.deck.find(card => !E.isPantry(card));
  const target = dish.uid;
  assert.equal(E.applyDeckAction(run, run.deck.find(card => E.isPantry(card)).uid).ok, false, 'Pantry cards cannot be seasoned');
  assert.equal(E.applyDeckAction(run, target).ok, true);
  assert.ok(dish.enhancements.includes(chosen));

  const coins = run.coins, count = run.deck.length;
  assert.equal(E.startShopWork(run, 'clone'), true);
  assert.equal(run.coins, coins);
  assert.equal(E.applyDeckAction(run, target).ok, true);
  assert.equal(run.coins, coins - run.shop.cloneCost);
  assert.equal(run.deck.length, count + 1);
  assert.equal(E.startShopWork(run, 'clone'), false);

  assert.equal(E.startShopWork(run, 'trim'), true);
  run.pick = null; // thought better of it
  assert.equal(run.coins, coins - run.shop.cloneCost);
  assert.equal(E.leaveStop(run), true);
  assert.equal(run.phase, 'map');
});

test('The break room allows one thing; the walk-in fridge gives a Chef Joker', () => {
  const run = E.createRun('fortress', seeded(14));
  visit(run, 'rest');
  run.playerHp = 10;
  assert.equal(E.restNap(run), true);
  assert.equal(run.playerHp, 10 + Math.ceil(run.playerMaxHp * E.REST_HEAL));
  assert.equal(E.restNap(run), false);
  assert.equal(E.restToss(run), false);
  E.leaveStop(run);

  visit(run, 'rest');
  assert.equal(E.restSeason(run), true);
  assert.equal(E.applyDeckAction(run, run.deck.find(card => !E.isPantry(card)).uid).ok, true);
  assert.equal(run.rest.done, true);
  E.leaveStop(run);

  visit(run, 'treasure');
  assert.equal(run.phase, 'treasure');
  assert.ok(run.relics.includes(run.treasure.relic));
  E.leaveStop(run);
  assert.equal(run.phase, 'map');
});

test('Every mystery order choice plays out, lucky or not, and leads somewhere', () => {
  for (const event of E.EVENTS) {
    for (const choice of event.choices) {
      for (const luck of [0.01, 0.99]) {
        const run = E.createRun('truffle', seeded(15));
        visit(run, 'event');
        run.event.id = event.id;
        run.coins = 60;
        assert.equal(E.leaveStop(run), false, 'an order wants an answer');
        const result = E.chooseEvent(run, choice.id, () => luck);
        assert.equal(result.ok, true, `${event.id}/${choice.id}`);
        assert.ok(run.playerHp >= 1 && run.coins >= 0);
        assert.ok(run.deck.every(card => E.CARDS[card.id]));
        if (result.fight) {
          assert.equal(run.phase, 'combat');
          continue;
        }
        assert.ok(run.event.result.text);
        if (run.pick) assert.equal(E.applyDeckAction(run, run.deck.find(card => !['curse', 'mana'].includes(E.CARDS[card.id].kind) && !card.enhancements.includes(run.pick.enhancementId)).uid).ok, true);
        assert.equal(E.leaveStop(run), true);
        assert.equal(run.phase, 'map');
      }
    }
  }
  const run = E.createRun('house', seeded(16));
  visit(run, 'event');
  run.event.id = 'confessional';
  run.coins = 60;
  run.deck.push(E.instantiateCard('burnt_crust'), E.instantiateCard('moldy_dough'));
  E.chooseEvent(run, 'confess');
  assert.ok(run.deck.every(card => E.CARDS[card.id].kind !== 'curse'));
});

test('A gauntlet run saved part-way takes up the road at the same act', () => {
  const old = {
    runId: 'old', starterId: 'truffle', phase: 'shop', boutIndex: 2, playerHp: 20, coins: 9, relics: ['tip_jar', 'retired_joker'],
    deck: [{ uid: 'a', id: 'pep_prowler', enhancements: ['holo'] }, { uid: 'b', id: 'retired_card' }],
  };
  const run = E.upgradeRun(old, seeded(17));
  assert.equal(run.runId, 'old');
  assert.equal(run.phase, 'map');
  assert.equal(run.actIndex, 2);
  assert.equal(run.playerHp, 25);
  assert.equal(run.coins, 9);
  assert.deepEqual([...run.relics], ['tip_jar']);
  assert.deepEqual([...run.deck.filter(card => !E.isPantry(card)).map(card => card.id)], ['pep_prowler']);
  assert.ok(run.deck.filter(E.isPantry).length >= 5, 'a deck from before the Pantry is topped up so it can make Heat');
  assert.equal(E.upgradeRun(run), run);
  assert.equal(E.upgradeRun({ ...old, phase: 'victory' }), null);
  assert.equal(E.upgradeRun(null), null);
});

test('Balatro enhancements modify card stats, cost, holo mult, and golden coins', () => {
  const card = E.instantiateCard('pep_prowler', ['extra_cheese', 'holo', 'golden', 'charred']);
  const st = E.cardStats(card, null);
  assert.equal(st.cost, 1); // 2 - 1 from golden
  assert.equal(st.atk, 7);  // 3 + 2 (extra_cheese) + 2 (charred)
  assert.equal(st.hp, 4);   // 2 + 2 (extra_cheese)
  assert.ok(st.kw.includes('first_strike'));
  assert.equal(st.holoMult, 1.5);
  assert.equal(st.coinOnPlay, 2);
});

test('MTG keywords: Flying bypasses ground Defenders, First Strike kills without retaliation, Trample overflows to Boss', () => {
  const run = fightRun('woodfired');
  const c = run.combat;
  c.bossBoard = [
    { uid: 'b_def', name: 'Wall', icon: '🛡️', atk: 3, hp: 3, maxHp: 3, kw: ['defender'], sick: false, tapped: false, frozen: 0 },
  ];
  const flier = { uid: 'p_fly', name: 'FlyCat', icon: '🪁', color: 'oven', atk: 3, hp: 2, maxHp: 2, kw: ['flying'], enhancements: [], holoMult: 1, triggerCount: 1, sick: false, tapped: false, frozen: 0 };
  const trampler = { uid: 'p_tramp', name: 'Golem', icon: '🍞', color: 'basil', atk: 6, hp: 5, maxHp: 5, kw: ['first_strike', 'trample'], enhancements: [], holoMult: 1, triggerCount: 1, sick: false, tapped: false, frozen: 0 };
  c.playerBoard = [flier, trampler];

  // Ground trampler MUST attack the Defender, cannot hit Boss directly
  assert.equal(E.canAttackTarget(c, trampler, { kind: 'boss' }), false);
  assert.equal(E.canAttackTarget(c, trampler, { kind: 'enemy_creature', uid: 'b_def' }), true);

  // Flying cat bypasses ground Defender and hits Boss directly!
  assert.equal(E.canAttackTarget(c, flier, { kind: 'boss' }), true);
  const startBossHp = c.bossHp;
  E.attackWithCreature(run, 'p_fly', { kind: 'boss' });
  assert.equal(c.bossHp, startBossHp - 3);

  // First Strike + Trample kills 3/3 defender taking 0 damage and overflows 3 damage to Boss!
  const beforeTrample = c.bossHp;
  E.attackWithCreature(run, 'p_tramp', { kind: 'enemy_creature', uid: 'b_def' });
  assert.equal(trampler.hp, 5); // took 0 retaliation damage due to First Strike!
  assert.equal(c.bossBoard.some(u => u.uid === 'b_def'), false);
  assert.equal(c.bossHp, beforeTrample - 3);
});

test('Deathtouch and Lifelink work in creature combat', () => {
  const run = fightRun('truffle');
  run.playerHp = 15;
  const c = run.combat;
  c.bossBoard = [
    { uid: 'b_big', name: 'Giant', icon: '🦖', atk: 1, hp: 12, maxHp: 12, kw: [], sick: false, tapped: false, frozen: 0 },
  ];
  const assassin = { uid: 'p_dt', name: 'Assassin', icon: '🗡️', color: 'truffle', atk: 2, hp: 2, maxHp: 2, kw: ['deathtouch', 'lifelink', 'first_strike'], enhancements: [], holoMult: 1, triggerCount: 1, sick: false, tapped: false, frozen: 0 };
  c.playerBoard = [assassin];

  E.attackWithCreature(run, 'p_dt', { kind: 'enemy_creature', uid: 'b_big' });
  assert.equal(c.bossBoard.length, 0); // 12-HP giant killed by 2-ATK deathtouch
  assert.equal(run.playerHp, 17);     // healed +2 from lifelink
});

test('Chef Relics: Double-Baked Skillet casts first spell twice, Burnt-Edge Catalyst boosts enhanced cards', () => {
  const run = fightRun('woodfired');
  run.relics.push('double_skillet', 'burnt_catalyst');
  const c = run.combat;
  refuel(c, 5);
  const spell = E.instantiateCard('blaze_spell', ['holo']);
  c.hand = [spell];
  c.bossHp = 30;
  c.bossMaxHp = 30;

  const res = E.playCard(run, spell.uid, { kind: 'boss' });
  assert.equal(res.ok, true);
  // Base 4 * 1.5 (holo) * 1.5 (burnt_catalyst) = 9, cast twice by double_skillet = 18!
  assert.equal(c.bossHp, 12);
});

test('Interactive MTG block phase enforces Flying/Reach legality and resolves cleanly', () => {
  const run = fightRun('fortress');
  const c = run.combat;
  c.bossBoard = [
    { uid: 'e_fly', name: 'Bat', icon: '🦇', atk: 3, hp: 2, maxHp: 2, kw: ['flying'], sick: false, tapped: false, frozen: 0 },
  ];
  c.playerBoard = [
    { uid: 'p_ground', name: 'Wall', icon: '🛡️', color: 'mozzarella', atk: 1, hp: 5, maxHp: 5, kw: ['defender'], enhancements: [], holoMult: 1, triggerCount: 1, sick: false, tapped: false, frozen: 0 },
    { uid: 'p_reach', name: 'Panther', icon: '🐆', color: 'basil', atk: 4, hp: 3, maxHp: 3, kw: ['reach'], enhancements: [], holoMult: 1, triggerCount: 1, sick: false, tapped: false, frozen: 0 },
  ];
  c.subPhase = 'block';
  c.incomingAttackers = [{ attackerUid: 'e_fly', blockerUid: null }];

  // Ground creature cannot block Flying
  assert.equal(E.assignBlocker(run, 'p_ground', 'e_fly'), false);
  // Reach creature CAN block Flying
  assert.equal(E.assignBlocker(run, 'p_reach', 'e_fly'), true);

  E.resolveBlocksAndStartPlayerTurn(run, fixedRng());
  settle(run);
  assert.equal(c.subPhase, 'player');
  assert.equal(c.turn, 2);
  assert.equal(c.maxHeat, 1, 'Heat does not grow with the turns');
  assert.equal(c.bossBoard.length, 0); // Bat died to Panther
});



test('HD-2D has its own 16-bit art, with a two-frame idle, for every card and enemy', async () => {
  const { pathToFileURL } = require('node:url');
  const art = await import(pathToFileURL(path.join(__dirname, '../app/src/main/assets/game/kds_cards_pixel.js')).href);
  const source = fs.readFileSync(path.join(__dirname, '../app/src/main/assets/game/kds_cards.js'), 'utf8');
  const sprites = new Set([...source.matchAll(/sprite: '([a-z_0-9]+)'/g)].map(m => m[1]));
  for (const tier of E.BOSS_TIERS) for (const boss of tier) sprites.add(boss.sprite);
  for (const act of E.ACTS) {
    for (const foe of [...act.foes, act.boss]) {
      for (const unit of [foe, ...foe.minions, ...(foe.startMinions || []), ...(foe.phase2?.arrivals || [])]) sprites.add(unit.sprite);
    }
  }

  for (const card of [...E.CARD_DEFS, ...E.CURSE_DEFS]) assert.ok(art.CARD_ART_IDS.includes(card.id), `Missing pixel art for card ${card.id}`);
  for (const sprite of sprites) assert.ok(art.FOE_ART_IDS.includes(sprite), `Missing pixel art for enemy ${sprite}`);

  const keys = [...art.CARD_ART_IDS.map(id => `card:${id}`), ...art.FOE_ART_IDS.map(id => `foe:${id}`), 'hero:chef', 'back', 'pack:0', 'pack:1'];
  for (const event of E.EVENTS) assert.ok(keys.includes(event.art), `Missing art for mystery order ${event.id}`);
  for (const key of keys) {
    const [first, second] = [art.compose(key, 0), art.compose(key, 1)];
    for (const { pix } of [first, second]) {
      assert.ok(pix.px.every(c => /^#[0-9a-f]{6}$/i.test(c)), `${key} has unpainted or malformed pixels`);
    }
    if (key !== 'back') assert.notDeepEqual(first.pix.px, second.pix.px, `${key} does not animate`);
  }
});

test('HD-2D paints every pixel texture its stylesheet asks for', async () => {
  const { pathToFileURL } = require('node:url');
  const ui = await import(pathToFileURL(path.join(__dirname, '../app/src/main/assets/game/kds_cards_pix_ui.js')).href);
  const css = fs.readFileSync(path.join(__dirname, '../app/src/main/assets/game/kds_cards_hd.css'), 'utf8');

  const shared = ui.textures();
  const painted = [...Object.values(shared), ...ui.CARD_COLOR_IDS.flatMap(color => Object.values(ui.colorTextures(color)))];
  for (const layer of painted) {
    const used = layer.px.filter(Boolean);
    assert.ok(used.length > 0 && used.every(c => /^#[0-9a-f]{6}$/i.test(c)), 'a texture is empty or has malformed pixels');
  }
  for (const color of Object.keys(E.COLORS)) assert.ok(ui.CARD_COLOR_IDS.includes(color), `No card frame for ${color}`);

  const perColor = Object.keys(ui.colorTextures('basil'));
  for (const [, name] of css.matchAll(/var\(--px-([a-z0-9-]+)/g)) {
    const kind = name.startsWith('clip-') && name.slice(5);
    if (kind) assert.match(ui.windowClip(kind), /^polygon\([\d.% ,]+\)$/);
    else assert.ok(shared[name] || perColor.includes(name), `The stylesheet asks for --px-${name}, which nothing paints`);
  }
});

test('MTG Reaction Step: opponent chooses blockers, player casts combat trick or removes blocker, then resolves damage', () => {
  const run = fightRun('woodfired');
  const c = run.combat;
  refuel(c, 5);
  c.bossHp = 20;
  c.bossMaxHp = 20;

  // Player has a 2/2 cat; Boss has a 2/4 Defender that will block it
  const cat = { uid: 'p_cat', name: 'Pep Prowler', icon: '🐱', color: 'marinara', atk: 2, hp: 2, maxHp: 2, kw: ['haste'], enhancements: [], holoMult: 1, triggerCount: 1, sick: false, tapped: false, frozen: 0 };
  const blocker = { uid: 'b_guard', name: 'Crust Guard', icon: '🛡️', atk: 2, hp: 4, maxHp: 4, kw: ['defender'], sick: false, tapped: false, frozen: 0 };
  c.playerBoard = [cat];
  c.bossBoard = [blocker];

  const hotHoney = E.instantiateCard('hot_honey_spell'); // 1H: +3/+0 & First Strike
  const creature = E.instantiateCard('oven_spark_kit');  // Creature: NOT castable during Reaction Step
  c.hand = [hotHoney, creature];

  // 1. Declare attacker and commit -> Boss chooses blocker -> enters 'react' step!
  assert.equal(E.toggleDeclaredAttacker(run, 'p_cat'), true);
  const res = E.commitAttackers(run, { autoResolveIfIdle: true });
  assert.equal(res.ok, true);
  assert.equal(res.resolved, false);
  assert.equal(res.blockers, 1);
  assert.equal(c.subPhase, 'react');
  assert.equal(c.attackPairings.length, 1);
  assert.equal(c.attackPairings[0].blockerUid, 'b_guard');

  // 2. Creatures cannot be cast during Reaction Step, only Spells (Instants)
  assert.equal(E.playCard(run, creature.uid).ok, false);

  // 3. Cast Hot Honey on our blocked cat during Reaction Step (+3/+0 & First Strike -> 5/2 First Strike!)
  assert.equal(E.playCard(run, hotHoney.uid, { kind: 'friendly_creature', uid: 'p_cat' }).ok, true);
  assert.equal(cat.atk, 5);
  assert.ok(cat.kw.includes('first_strike'));

  // 4. Resolve combat damage: our 5/2 First Strike cat kills the 2/4 blocker and takes 0 damage!
  assert.equal(E.resolveAttackDamage(run), true);
  assert.equal(c.subPhase, 'player');
  assert.equal(cat.hp, 2);
  assert.equal(c.bossBoard.some(u => u.uid === 'b_guard'), false);
});

test('Reaction Step: bouncing/removing opponent blocker clears the lane so attacker strikes Boss', () => {
  const run = fightRun('truffle');
  const c = run.combat;
  refuel(c, 5);
  c.bossHp = 20;
  c.bossMaxHp = 20;

  const cat = { uid: 'p_cat2', name: 'Tabby', icon: '🐱', color: 'marinara', atk: 4, hp: 2, maxHp: 2, kw: ['haste'], enhancements: [], holoMult: 1, triggerCount: 1, sick: false, tapped: false, frozen: 0 };
  const blocker = { uid: 'b_wall', name: 'Wall', icon: '🛡️', atk: 1, hp: 5, maxHp: 5, kw: ['defender'], sick: false, tapped: false, frozen: 0 };
  c.playerBoard = [cat];
  c.bossBoard = [blocker];

  const bounce = E.instantiateCard('peel_bounce'); // 1H: unsummon enemy creature & draw 1
  c.hand = [bounce];

  E.declareAllAttackers(run);
  E.commitAttackers(run, { autoResolveIfIdle: true });
  assert.equal(c.subPhase, 'react');
  assert.equal(c.attackPairings[0].blockerUid, 'b_wall');

  // Bounce the blocker during Reaction Step!
  assert.equal(E.playCard(run, bounce.uid, { kind: 'enemy_creature', uid: 'b_wall' }).ok, true);
  assert.equal(c.attackPairings[0].blockerUid, null);

  // Now resolving damage strikes the Boss for 4!
  E.resolveAttackDamage(run);
  assert.equal(c.bossHp, 16);
});

const cat = (uid, atk, hp, kw = [], over = {}) => ({ uid, name: uid, icon: '🐱', color: 'basil', atk, hp, maxHp: hp, kw, enhancements: [], holoMult: 1, triggerCount: 1, sick: false, tapped: false, frozen: 0, ...over });

test('Blocks start empty and the forecast plays them out without touching the run', () => {
  const run = fightRun('house');
  const c = run.combat;
  c.playerBoard = [cat('wall', 1, 6), cat('biter', 3, 1)];
  c.bossBoard = [cat('brute', 4, 3, [], { sick: true }), cat('rat', 2, 1, [], { sick: true })];
  c.hand = [];
  E.endPlayerTurn(run, fixedRng());
  assert.equal(c.subPhase, 'block');
  assert.ok(c.incomingAttackers.length >= 2);
  assert.ok(c.incomingAttackers.every(e => e.blockerUid === null), 'nothing is assigned for the player');

  const before = JSON.stringify(run);
  const open = E.forecastCombat(run);
  const incoming = c.incomingAttackers.reduce((sum, e) => sum + c.bossBoard.find(u => u.uid === e.attackerUid).atk, 0);
  assert.equal(open.playerDamage, incoming);
  assert.equal(open.dies.length, 0);

  assert.equal(E.assignBlocker(run, 'biter', 'brute'), true);
  const blocked = E.forecastCombat(run);
  assert.deepEqual([...blocked.dies].sort(), ['biter', 'brute']);
  assert.equal(blocked.playerDamage, incoming - c.bossBoard.find(u => u.uid === 'brute').atk);

  assert.equal(E.clearBlocks(run), true);
  assert.equal(JSON.stringify(run), before, 'forecasting and clearing leave the run as it was');
});

test('Declared attackers are forecast as unblocked until the Boss answers', () => {
  const run = fightRun('woodfired');
  const c = run.combat;
  c.bossHp = 5;
  c.bossMaxHp = 20;
  c.playerBoard = [cat('a', 3, 2), cat('b', 2, 2)];
  c.bossBoard = [];
  assert.equal(E.forecastCombat(run), null, 'nothing is declared yet');

  E.toggleDeclaredAttacker(run, 'a');
  assert.equal(E.forecastCombat(run).bossDamage, 3);
  assert.equal(E.forecastCombat(run).lethal, false);
  assert.equal(E.declareAllAttackers(run), 2);
  assert.equal(E.forecastCombat(run).lethal, true);
  assert.equal(c.bossHp, 5);
  assert.equal(run.phase, 'combat');
  assert.equal(c.subPhase, 'player');
  assert.ok(c.playerBoard.every(u => !u.tapped));
});

test('HD-2D battlefield cards carry their text, clash number, links and drop targets', async () => {
  const { pathToFileURL } = require('node:url');
  const { createCardsViews } = await import(pathToFileURL(path.join(__dirname, '../app/src/main/assets/game/kds_cards_hd_views.js')).href);
  const views = createCardsViews(E);
  const unit = E.createRun('house', fixedRng()) && cat('u1', 3, 2, ['flying', 'first_strike'], { maxHp: 4 });
  const html = views.unit(unit, { side: 'ally', canBlk: true, role: 'blocking', pair: 2, links: ['e1'], drops: ['e1', 'e2'], doomed: true });
  for (const part of ['hs-kw-flying', 'hs-kw-first-strike', 'Flying, First Strike', 'hs-pt', 'hs-wound', 'hs-pair-2', 'data-links="e1"', 'data-drops="e1 e2"', 'hs-fate', 'hs-role-blocking']) {
    assert.ok(html.includes(part), `battlefield card is missing ${part}`);
  }
  const arrows = views.arrowsFor({ c: { incomingAttackers: [{ attackerUid: 'e1', blockerUid: 'u1' }, { attackerUid: 'e2', blockerUid: null }] }, inBlock: true, declared: [] });
  assert.deepEqual(arrows.map(a => `${a.from}>${a.to}`), ['u1>e1', 'e2>chef'], 'a block points from the blocker at its attacker');
});

test('HD-2D draws the road and every stop on it', async () => {
  const { pathToFileURL } = require('node:url');
  const { createCardsViews } = await import(pathToFileURL(path.join(__dirname, '../app/src/main/assets/game/kds_cards_hd_views.js')).href);
  const views = createCardsViews(E);
  const css = fs.readFileSync(path.join(__dirname, '../app/src/main/assets/game/kds_cards_hd.css'), 'utf8');
  const run = E.createRun('house', seeded(18));
  const screen = () => ({ run, toast: '', modal: '' });

  const map = views.map({ ...screen(), open: E.availableNodes(run) });
  for (const part of ['hs-roads-wide', 'hs-roads-tall', 'hs-stop-boss', 'hs-open', 'data-action="travel"', E.ACTS[0].boss.name]) {
    assert.ok(map.includes(part), `the map is missing ${part}`);
  }
  assert.equal((map.match(/data-action="travel"/g) || []).length, run.map.nodes.length + 1);
  assert.ok(!map.includes('hs-prompt') && !map.includes('Choose where'), 'the map carries no how-to line');

  const titleHtml = views.title(false);
  assert.ok(titleHtml.includes('Magic Pizza Cats'), 'the title screen carries the game name');
  assert.ok(!titleHtml.includes('hs-pitch') && !titleHtml.includes('Pantry card each turn'), 'the title screen has no pitch paragraph');
  const pausedHtml = views.title(true);
  assert.ok(pausedHtml.includes('data-action="resume-run"'));
  assert.ok(!pausedHtml.includes('data-action="start-run"'));
  const pages = [map, titleHtml, pausedHtml];
  visit(run, 'event');
  pages.push(views.event(screen()));
  visit(run, 'rest');
  pages.push(views.rest(screen()));
  visit(run, 'treasure');
  pages.push(views.treasure(screen()));
  visit(run, 'shop');
  pages.push(views.shop({ ...screen(), s: run.shop, cardsHtml: '' }));
  E.startCombat(run, E.ACTS[0].boss, 'boss', seeded(19));
  finish(run);
  const spoils = views.reward({ ...screen(), cardsHtml: '' });
  assert.ok(spoils.includes('Pizzeria Conquered!'));
  assert.ok(spoils.includes('Travel to Act 2'));
  pages.push(spoils);
  run.phase = 'defeat';
  pages.push(views.end({ run }));

  for (const html of pages) {
    assert.ok(!/undefined|NaN|\[object/.test(html), `a screen leaked a bad value: ${/.{40}(undefined|NaN|\[object).{40}/.exec(html)?.[0]}`);
    for (const [, name] of html.matchAll(/class="hs-ico hs-ico-([a-z]+)"/g)) assert.ok(css.includes(`.hs-ico-${name} `), `no icon style for ${name}`);
  }
});

// --- Pantry, priority, the stack and cat abilities ----------------------------------

// Let the Boss's turn run on to its end, passing every time the game offers priority.
function settle(run, rng = fixedRng()) {
  for (let i = 0; i < 12 && run.phase === 'combat' && run.combat.subPhase === 'boss'; i += 1) E.passPriority(run, rng);
}

// Play the Boss's whole turn out (no blocks) and land back in your own main phase.
function toNextTurn(run, rng = fixedRng()) {
  for (let i = 0; i < 12 && run.phase === 'combat' && run.combat.subPhase !== 'player'; i += 1) {
    if (run.combat.subPhase === 'boss') E.passPriority(run, rng);
    else E.resolveBlocksAndStartPlayerTurn(run, rng);
  }
}

// Put a cat of the given card on the table, ready to act.
function seat(run, cardId, over = {}) {
  const c = run.combat;
  const inst = E.instantiateCard(cardId);
  c.hand = c.hand.concat(inst);
  const saved = c.heat;
  refuel(c, 10);
  const played = E.playCard(run, inst.uid); assert.equal(played.ok, true, `${cardId} can be played: ${played.reason}`);
  c.heat = saved;
  const unit = played.walker ? c.walkers[c.walkers.length - 1] : c.playerBoard[c.playerBoard.length - 1];
  Object.assign(unit, { sick: false, tapped: false }, over);
  return unit;
}

test('Oven Heat does not grow by itself: Pantry cards make it, one Heat boost a turn', () => {
  const run = fightRun('woodfired');
  const c = run.combat;
  c.bossBoard = [];
  const [first, second] = [E.instantiateCard('pantry_red'), E.instantiateCard('pantry_blue')];
  c.hand = [first, second];
  const res = E.playCard(run, first.uid);
  assert.deepEqual([res.ok, res.pantry], [true, true]);
  assert.deepEqual([c.heat, c.maxHeat], [2, 2], 'a stocked Pantry card gives its Heat at once');
  const again = E.playCard(run, second.uid);
  assert.equal(again.ok, false);
  assert.match(again.reason, /already raised this turn/);
  assert.equal(c.pantryRow.length, 1);
  assert.equal(c.discardPile.some(x => x.uid === first.uid), false, 'it stays on the shelf for the fight');

  E.endPlayerTurn(run, fixedRng());
  settle(run);
  assert.equal(c.subPhase, 'player');
  assert.equal(c.turn, 2);
  assert.equal(c.maxHeat, 2, 'a new turn does not raise it');
  assert.equal(c.heat, 2);
  assert.equal(E.playCard(run, second.uid).ok, true);
  assert.deepEqual([c.heat, c.maxHeat], [3, 3]);
});

test('An opening hand always holds three Pantry cards, and the pilot light is lit', () => {
  for (const starter of E.STARTER_DECKS) {
    for (let seed = 1; seed <= 60; seed += 1) {
      const run = E.createRun(starter.id, seeded(seed));
      E.startCombat(run, E.findFoeDef('alley_rats'), 'fight', seeded(seed + 500));
      const held = run.combat.hand.filter(E.isPantry).length;
      assert.equal(run.combat.hand.length, 7);
      assert.equal(held, 3, `${starter.id}/${seed}: ${held} Pantry cards`);
      assert.equal(run.combat.heat, 1);
      assert.equal(run.combat.hand.length + run.combat.drawPile.length, run.deck.length, 'smoothing only swaps cards');
      assert.equal(E.mulliganHand(run, seeded(seed)), true);
      const redrawn = run.combat.hand.filter(E.isPantry).length;
      assert.equal(redrawn, 3, 'a redraw is smoothed too');
    }
  }
});

test('Costed accelerants spend the same once-a-turn Heat boost as a Pantry card', () => {
  const run = fightRun('woodfired');
  const c = run.combat;
  c.bossBoard = [];
  c.maxHeat = 3;
  refuel(c, 3);
  const [preheat, oven, pantry] = ['preheat', 'second_oven', 'pantry_red'].map(id => E.instantiateCard(id));
  c.hand = [preheat, oven, pantry];
  assert.equal(E.playCard(run, preheat.uid).ok, true);
  assert.deepEqual([c.heat, c.maxHeat], [4, 5], 'pays 1, gives 2 now and 2 for good');
  for (const blocked of [oven, pantry]) {
    assert.match(E.playability(run, blocked), /already raised this turn/, `${blocked.id} is shut out for the turn`);
    assert.equal(E.playCard(run, blocked.uid).ok, false);
  }
  assert.deepEqual([c.heat, c.maxHeat], [4, 5], 'nothing changed');

  E.endPlayerTurn(run, fixedRng());
  toNextTurn(run);
  assert.equal(c.subPhase, 'player');
  assert.equal(E.playCard(run, oven.uid).ok, true, 'a new turn, a new boost');
  assert.deepEqual([c.heat, c.maxHeat], [5, 8], 'pays 3, gives 3 back and 3 for good');
  assert.match(E.playability(run, pantry), /already raised/);
});

test('A Pantry card first shuts out the costed accelerants: Preheat, the Basil Druid and Rosa\'s Feast', () => {
  const run = fightRun('house');
  const c = run.combat;
  c.bossBoard = [];
  c.maxHeat = 6;
  refuel(c, 6);
  const rosa = seat(run, 'cat_rosa');
  rosa.loyalty = 5;
  const [pantry, preheat, druid] = ['pantry_red', 'preheat', 'herb_gardener'].map(id => E.instantiateCard(id));
  c.hand = [pantry, preheat, druid];
  assert.equal(E.loyaltyProblem(run, rosa, 2), '', 'Feast is open while the boost is unspent');
  assert.equal(E.playCard(run, pantry.uid).ok, true);
  // Without Rosa on the table there is exactly one boost, and the Pantry card used it.
  c.walkers = [];
  assert.match(E.playability(run, preheat), /already raised/);
  assert.match(E.playability(run, druid), /already raised/);
  c.walkers = [rosa];
  assert.equal(E.playability(run, preheat), '', 'Rosa makes room for a second boost');
  assert.equal(E.loyaltyProblem(run, rosa, 2), '', 'and Feast fits that second boost');
  assert.equal(E.playCard(run, preheat.uid).ok, true);
  assert.match(E.playability(run, druid), /No more Heat boosts this turn/);
  assert.match(E.loyaltyProblem(run, rosa, 2), /No more Heat boosts/, 'a third is too many');

  // The Druid and Feast count too.
  const run2 = fightRun('fortress');
  const c2 = run2.combat;
  c2.bossBoard = [];
  c2.maxHeat = 4;
  refuel(c2, 4);
  const druid2 = E.instantiateCard('herb_gardener');
  const pantry2 = E.instantiateCard('pantry_white');
  c2.hand = [druid2, pantry2];
  assert.equal(E.playCard(run2, druid2.uid).ok, true);
  assert.equal(c2.maxHeat, 5);
  assert.match(E.playability(run2, pantry2), /already raised/, 'the Druid used the boost');
});

test('A stocked Pantry card is exiled for the fight: it never comes back to hand, deck or discard', () => {
  const run = fightRun('woodfired');
  const c = run.combat;
  c.bossBoard = [];
  const pantry = c.hand.find(E.isPantry);
  assert.equal(E.playCard(run, pantry.uid).ok, true);
  const gone = () => [c.hand, c.drawPile, c.discardPile].every(pile => !pile.some(x => x.uid === pantry.uid));
  assert.ok(gone());
  assert.equal(c.pantryRow.length, 1);
  c.discardPile = c.discardPile.concat(c.drawPile.splice(0, c.drawPile.length - 1)); // a reshuffle is coming
  for (let turn = 0; turn < 4 && run.phase === 'combat'; turn += 1) {
    E.endPlayerTurn(run, fixedRng());
    toNextTurn(run);
    assert.ok(gone(), `still exiled after turn ${c.turn}`);
  }
  assert.equal(run.deck.some(x => x.uid === pantry.uid), true, 'the card is back in the deck for the next fight');
});

test('Every starter deck is on 4 Heat for turn 3: a Pantry card for each of the first three turns', () => {
  for (const starter of E.STARTER_DECKS) {
    for (let seed = 1; seed <= 40; seed += 1) {
      const rng = seeded(seed * 17);
      const run = E.createRun(starter.id, rng);
      E.startCombat(run, E.findFoeDef('alley_rats'), 'fight', rng);
      const c = run.combat;
      for (let turn = 1; turn <= 3; turn += 1) {
        assert.equal(c.turn, turn);
        assert.equal(c.heat, turn, `${starter.id}/${seed}: ${turn} Heat to begin turn ${turn}`);
        const pantry = c.hand.find(E.isPantry);
        assert.ok(pantry, `${starter.id}/${seed}: a Pantry card for turn ${turn}`);
        assert.equal(E.playCard(run, pantry.uid).ok, true);
        if (turn < 3) {
          E.endPlayerTurn(run, rng);
          toNextTurn(run, rng);
          assert.equal(run.phase, 'combat');
        }
      }
      assert.deepEqual([c.heat, c.maxHeat], [4, 4], `${starter.id}/${seed}: 4 Heat on turn 3`);
    }
  }
});

test('The house cats are Walkers: legendary non-creature permanents, one loyalty ability a turn, spent when the Loyalty runs out', () => {
  const run = fightRun('house');
  const c = run.combat;
  c.bossBoard = [cat('foe', 2, 6), cat('foe2', 2, 6)];
  c.maxHeat = 9;
  refuel(c, 9);

  for (const id of ['cat_raven', 'cat_boomer', 'cat_arya', 'cat_sansa', 'cat_eevee', 'cat_scar', 'cat_slinky', 'cat_rosa', 'cat_chichi']) {
    const def = E.CARDS[id];
    assert.equal(def.kind, 'walker', `${id} is not a creature`);
    assert.ok(def.atk == null && def.hp == null, `${id} has no attack or health`);
    const plus = def.loyaltyAbilities.filter(a => a.delta > 0);
    assert.equal(plus.length, 1, `${id} has one plus ability`);
    assert.ok(def.loyaltyAbilities.some(a => a.delta <= -5), `${id} has an ultimate`);
  }

  const rosa = seat(run, 'cat_rosa');
  assert.ok(c.walkers.includes(rosa) && !c.playerBoard.includes(rosa), 'she stands in the Walker row, not on the skillet');
  const twin = E.instantiateCard('cat_rosa');
  c.hand = [twin];
  assert.match(E.playCard(run, twin.uid).reason, /already in play/);
  assert.equal(rosa.loyalty, 3, 'she comes down with her starting Loyalty');
  refuel(c, 2);
  assert.equal(E.activateLoyalty(run, rosa.uid, 0).ok, true, 'Rosa forages');
  assert.equal(c.heat, 3, 'for one Heat, not two');
  assert.equal(rosa.loyalty, 4);
  assert.match(E.activateLoyalty(run, rosa.uid, 0).reason, /One loyalty ability a turn/);
  assert.match(E.activateLoyalty(run, rosa.uid, 2).reason, /One loyalty ability a turn/);

  // Slinky can no longer lock the whole board: her plus freezes one minion.
  const slinky = seat(run, 'cat_slinky');
  assert.match(E.activateLoyalty(run, slinky.uid, 0).reason, /Tap an enemy minion/);
  assert.equal(E.activateLoyalty(run, slinky.uid, 0, { kind: 'enemy_creature', uid: 'foe' }).ok, true);
  assert.equal(c.bossBoard[0].frozen, 1);
  assert.equal(c.bossBoard[1].frozen, 0, 'only the one she aimed at');
  assert.equal(slinky.loyalty, 4);

  const raven = seat(run, 'cat_raven');
  const hp = c.bossHp;
  assert.match(E.activateLoyalty(run, raven.uid, 0).reason, /Tap the Boss or an enemy minion/);
  assert.equal(E.activateLoyalty(run, raven.uid, 0, { kind: 'boss' }).ok, true);
  assert.equal(c.bossHp, hp - 1, 'a pinger, not a cannon');
  assert.equal(raven.loyalty, 5);

  // Eevee's plus grows a cat, not herself.
  c.walkers = c.walkers.filter(w => w === raven);
  const kitten = seat(run, 'delivery_kitten');
  const eevee = seat(run, 'cat_eevee');
  const [katk, khp] = [kitten.atk, kitten.hp];
  assert.equal(E.activateLoyalty(run, eevee.uid, 0, { kind: 'friendly_creature', uid: kitten.uid }).ok, true);
  assert.deepEqual([kitten.atk, kitten.hp, eevee.loyalty], [katk + 1, khp + 1, 4]);

  // An ultimate needs the Loyalty to pay for it, and a Walker at 0 is spent.
  const arya = seat(run, 'cat_arya');
  assert.match(E.activateLoyalty(run, arya.uid, 2).reason, /Needs 6 Loyalty/);
  arya.loyalty = 6;
  assert.equal(E.activateLoyalty(run, arya.uid, 2).ok, true, 'The List clears the foes');
  assert.equal(c.bossBoard.length, 0);
  assert.equal(c.walkers.includes(arya), false, 'at 0 Loyalty she is spent');

  // Three Walkers is the most that fit.
  const run3 = fightRun('house');
  run3.combat.bossBoard = [];
  run3.combat.maxHeat = 10;
  refuel(run3.combat, 10);
  for (const id of ['cat_rosa', 'cat_slinky', 'cat_arya']) seat(run3, id);
  const fourth = E.instantiateCard('cat_raven');
  run3.combat.hand = [fourth];
  assert.match(E.playability(run3, fourth), /Walker row full/);

  // They work in your own turn only.
  c.subPhase = 'boss';
  assert.match(E.activateLoyalty(run, raven.uid, 1).reason, /your own main phase/);
});

test('Walker abilities: Boomer wakes for a turn, Eevee wakes for good, Scar makes kittens, Chi-Chi heals, Rosa lets a second Pantry card in', () => {
  const run = fightRun('house');
  const c = run.combat;
  c.bossBoard = [cat('foe', 1, 3)];
  c.maxHeat = 9;
  refuel(c, 9);
  const boomer = seat(run, 'cat_boomer');
  assert.equal(E.activateLoyalty(run, boomer.uid, 1).ok, true, 'Footstool Sprawl');
  const form = c.playerBoard.find(u => u.walkerUid === boomer.uid);
  assert.ok(form, 'Boomer is a cat on the skillet now');
  assert.deepEqual([form.atk, form.hp, form.temp], [6, 7, true]);
  assert.ok(form.kw.includes('reach') && form.sick === false, 'ready to fight');
  assert.equal(boomer.loyalty, 5, 'a 0 ability costs nothing');
  c.bossBoard = [];
  E.endPlayerTurn(run, fixedRng());
  assert.equal(c.playerBoard.some(u => u.walkerUid === boomer.uid), false, 'until end of turn');
  assert.ok(c.walkers.includes(boomer), 'and the Walker is still there');
  toNextTurn(run);

  // The team pump is a minus ability.
  const kitten = seat(run, 'delivery_kitten');
  const katk = kitten.atk;
  assert.equal(E.activateLoyalty(run, boomer.uid, 2).ok, true);
  assert.equal(kitten.atk, katk + 2);

  // Eevee's ultimate turns her into a cat for good (and spends the Walker).
  c.maxHeat = 9;
  refuel(c, 9);
  const eevee = seat(run, 'cat_eevee');
  eevee.loyalty = 6;
  assert.equal(E.activateLoyalty(run, eevee.uid, 2).ok, true);
  assert.equal(c.walkers.includes(eevee), false, 'the Loyalty is gone');
  const mega = c.playerBoard.find(u => u.name === 'Eevee');
  assert.deepEqual([mega.atk, mega.hp, mega.temp], [7, 7, false]);
  assert.ok(['flying', 'trample', 'lifelink'].every(k => mega.kw.includes(k)));
  assert.equal(mega.walkerUid, null, 'but the cat stays');
  E.endPlayerTurn(run, fixedRng());
  assert.ok(c.playerBoard.includes(mega), 'for good');

  // A cat form that dies takes the Walker with it.
  const run2 = fightRun('house');
  const c2 = run2.combat;
  c2.bossBoard = [];
  c2.maxHeat = 9;
  refuel(c2, 9);
  const scar = seat(run2, 'cat_scar');
  scar.loyalty = 4;
  assert.equal(E.activateLoyalty(run2, scar.uid, 1).ok, true, 'Prowl');
  const prowl = c2.playerBoard.find(u => u.walkerUid === scar.uid);
  assert.deepEqual([prowl.atk, prowl.hp], [4, 4]);
  assert.ok(prowl.kw.includes('first_strike'));
  prowl.hp = 0;
  E.cleanDeadUnits(run2);
  assert.equal(c2.walkers.includes(scar), false, 'killed as a cat, gone as a Walker');

  // Scar's plus: one small kitten.
  const run3 = fightRun('house');
  const c3 = run3.combat;
  c3.bossBoard = [];
  c3.maxHeat = 9;
  refuel(c3, 9);
  const scar3 = seat(run3, 'cat_scar');
  const before = c3.playerBoard.length;
  assert.equal(E.activateLoyalty(run3, scar3.uid, 0).ok, true);
  assert.equal(c3.playerBoard.length, before + 1);
  const kit = c3.playerBoard[c3.playerBoard.length - 1];
  assert.deepEqual([kit.atk, kit.hp], [1, 1]);

  const chichi = seat(run3, 'cat_chichi');
  run3.playerHp = 10;
  assert.equal(E.activateLoyalty(run3, chichi.uid, 0).ok, true);
  assert.equal(run3.playerHp, 12);

  // Rosa lets a second Pantry card in, and only a second.
  const pantry = fightRun('house');
  const pc = pantry.combat;
  pc.bossBoard = [];
  seat(pantry, 'cat_rosa');
  const [a, b, d] = ['pantry_red', 'pantry_red', 'pantry_red'].map(id => E.instantiateCard(id));
  pc.hand = [a, b, d];
  assert.equal(E.playCard(pantry, a.uid).ok, true);
  assert.equal(E.playCard(pantry, b.uid).ok, true, 'a second one');
  assert.match(E.playCard(pantry, d.uid).reason, /No more Heat boosts this turn/);
});

test('The Boss\'s minions attack Walkers: block to protect them, or they lose Loyalty', () => {
  const run = fightRun('house');
  const c = run.combat;
  c.maxHeat = 9;
  refuel(c, 9);
  c.playerBoard = [];
  const rosa = seat(run, 'cat_rosa');
  c.bossBoard = [cat('biter', 2, 2)];
  c.turn = 2; // even turns: the first attacker goes after a Walker
  c.bossStep = 'attackers';
  c.subPhase = 'boss';
  E.advanceBossTurn(run, fixedRng());
  assert.equal(rosa.loyalty, 1, 'the unblocked minion took 2 Loyalty off her');
  c.turn = 2;
  c.subPhase = 'boss';
  c.bossStep = 'attackers';
  c.bossBoard = [cat('biter', 2, 2, [], { sick: false })];
  run.playerHp = 20;
  E.advanceBossTurn(run, fixedRng());
  assert.equal(c.walkers.length, 0, 'at 0 she is spent');
  assert.equal(run.playerHp, 20, 'and the player was not hit instead');

  // With a cat to block, the attack on a Walker can be stopped.
  const run2 = fightRun('house');
  const c2 = run2.combat;
  c2.maxHeat = 9;
  refuel(c2, 9);
  c2.playerBoard = [];
  const rosa2 = seat(run2, 'cat_rosa');
  const guard = seat(run2, 'crust_sentinel');
  c2.bossBoard = [cat('biter', 2, 2)];
  c2.turn = 2;
  c2.bossStep = 'attackers';
  c2.subPhase = 'boss';
  E.advanceBossTurn(run2, fixedRng());
  assert.equal(c2.subPhase, 'block');
  assert.equal(c2.incomingAttackers[0].walkerUid, rosa2.uid, 'the block screen knows what it is aimed at');
  assert.equal(E.assignBlocker(run2, guard.uid, 'biter'), true);
  E.resolveBlocksAndStartPlayerTurn(run2, fixedRng());
  settle(run2);
  assert.equal(rosa2.loyalty, 3, 'the Walker was spared');
});

test('Dark Walkers: the foes cast their own, which raise Loyalty every turn until the ultimate', () => {
  const run = fightRun('house');
  const act = E.ACTS[run.actIndex];
  assert.ok(act.dark.length >= 2, 'every act has dark Walkers');
  for (const a of E.ACTS) for (const d of a.dark) {
    assert.ok(d.ult.cost >= d.loyalty + 2, `${d.id} needs a few turns to reach its ultimate`);
    assert.ok(d.plus.fx.length && d.ult.fx.length);
  }

  // The first act's ordinary fights are left alone; its rival and elites are not.
  const act1 = fightRun('house');
  assert.equal(act1.combat.darkPlan, null, 'an ordinary act 1 fight has none');
  const rival = fightRun('house');
  E.startCombat(rival, E.ACTS[0].boss, 'boss', () => 0.5);
  assert.ok(rival.combat.darkPlan && rival.combat.darkPlan.turn === 3 && rival.combat.darkPlan.again === 0, 'the act 1 rival casts one');
  const rival2 = fightRun('house');
  rival2.actIndex = 1;
  E.startCombat(rival2, E.ACTS[1].boss, 'boss', () => 0.5);
  assert.equal(rival2.combat.darkPlan.again, 6, 'later rivals cast a second one');

  const c = run.combat;
  c.bossBoard = [];
  c.playerBoard = [cat('guard', 1, 3, [], { sick: false })];
  c.darkPlan = { turn: 3, again: 0, first: 0 };
  c.darkCasts = 0;
  c.turn = 2;
  E.maybeCastDarkWalker(run);
  assert.equal(c.bossBoard.length, 0, 'not before its turn');
  c.turn = 3;
  E.maybeCastDarkWalker(run);
  const dark = c.bossBoard.find(u => u.dark);
  assert.ok(dark, 'cast on turn 3');
  assert.equal(dark.atk, 0);
  assert.equal(dark.hp, dark.darkSpec.loyalty);
  assert.equal(E.canBlockAttacker(c.playerBoard[0], dark), false, 'it never blocks');
  E.maybeCastDarkWalker(run);
  assert.equal(c.bossBoard.filter(u => u.dark).length, 1, 'one at a time');

  // It grows each Boss turn and fires its ultimate at the cost.
  const spec = dark.darkSpec;
  E.runDarkWalkers(run, fixedRng());
  assert.equal(dark.hp, spec.loyalty + 1);
  while (dark.hp < spec.ult.cost && run.phase === 'combat') E.runDarkWalkers(run, fixedRng());
  assert.equal(dark.hp, spec.ult.cost);
  const loyaltyLeft = dark.hp - spec.ult.cost;
  E.runDarkWalkers(run, fixedRng());
  assert.equal(c.bossBoard.includes(dark) ? dark.hp : 0, loyaltyLeft, 'it spent its Loyalty on the ultimate');

  // Attacking it goes straight past a Defender, and damage takes Loyalty off.
  const run2 = fightRun('house');
  const c2 = run2.combat;
  c2.playerBoard = [cat('hitter', 3, 3, [], { sick: false })];
  const wall = cat('wall', 0, 5, ['defender']);
  c2.bossBoard = [wall];
  c2.darkPlan = { turn: 1, again: 0, first: 0 };
  c2.darkCasts = 0;
  c2.turn = 1;
  E.maybeCastDarkWalker(run2);
  const target = c2.bossBoard.find(u => u.dark);
  assert.equal(E.canAttackTarget(c2, c2.playerBoard[0], { kind: 'enemy_creature', uid: target.uid }), true, 'past the Defender');
  assert.equal(E.canAttackTarget(c2, c2.playerBoard[0], { kind: 'boss' }), false, 'the Boss is still behind it');
  const hp = target.hp;
  assert.equal(E.attackWithCreature(run2, c2.playerBoard[0].uid, { kind: 'enemy_creature', uid: target.uid }).ok, true);
  settle(run2);
  assert.ok(!c2.bossBoard.includes(target) || target.hp < hp, 'the attack cost it Loyalty');

  // It does not heal back between turns like a minion does.
  const run3 = fightRun('house');
  const c3 = run3.combat;
  c3.darkPlan = { turn: 1, again: 0, first: 0 };
  c3.darkCasts = 0;
  c3.bossBoard = [];
  E.maybeCastDarkWalker(run3);
  const d3 = c3.bossBoard.find(u => u.dark);
  d3.hp -= 1;
  E.endPlayerTurn(run3, fixedRng());
  assert.ok(d3.hp <= d3.darkSpec.loyalty, 'Loyalty is not damage that wears off');
});

// Cast an Enchantment straight onto the table (free of cost and of the main-phase rule).
function enchant(run, cardId) {
  const c = run.combat;
  const inst = E.instantiateCard(cardId);
  c.hand = c.hand.concat(inst);
  const saved = c.heat;
  refuel(c, 10);
  const played = E.playCard(run, inst.uid);
  assert.equal(played.ok, true, `${cardId} can be cast: ${played.reason}`);
  c.heat = saved;
  return c.enchants[c.enchants.length - 1];
}

test('Enchantments stay on the table for the fight, up to four of them', () => {
  const run = fightRun('house');
  const c = run.combat;
  c.bossBoard = [];
  c.maxHeat = 9;
  refuel(c, 9);
  const stone = E.instantiateCard('pizza_stone');
  c.hand = [stone];
  const res = E.playCard(run, stone.uid);
  assert.deepEqual([res.ok, res.enchant], [true, true]);
  assert.equal(c.enchants.length, 1);
  assert.equal(c.enchants[0].cardId, 'pizza_stone');
  assert.equal(c.heat, 7, 'it cost 2');
  assert.equal(c.discardPile.some(x => x.uid === stone.uid), false, 'it stays out of the discard pile');
  assert.equal(c.hand.some(x => x.uid === stone.uid), false);

  for (const id of ['pilot_light', 'warm_welcome', 'cat_tree']) enchant(run, id);
  assert.equal(c.enchants.length, 4);
  const extra = E.instantiateCard('treat_jar');
  c.hand = [extra];
  assert.match(E.playCard(run, extra.uid).reason, /row full/);

  // It is a sorcery-speed card.
  c.enchants.pop();
  c.subPhase = 'boss';
  assert.match(E.playCard(run, extra.uid).reason, /own turn|Instants and Flash/);
});

test('Static Enchantments change the rules: Pizza Stone, Cat Tree, Lucky Collar and Sansa\'s passive', () => {
  const run = fightRun('house');
  const c = run.combat;
  c.bossBoard = [];
  c.maxHeat = 9;
  refuel(c, 9);
  const spell = E.instantiateCard('blaze_spell');
  const base = E.cardStats(spell, run);
  enchant(run, 'pizza_stone');
  assert.equal(E.cardStats(spell, run).cost, base.cost - 1, 'the first spell is cheaper');
  c.spellsCastThisTurn = 1;
  assert.equal(E.cardStats(spell, run).cost, base.cost, 'but only the first');
  c.spellsCastThisTurn = 0;

  const kitten = seat(run, 'delivery_kitten');
  const atk = E.effectiveCreatureDamage(kitten, run, true);
  enchant(run, 'cat_tree');
  assert.equal(E.effectiveCreatureDamage(kitten, run, true), atk + 2, 'every cat hits harder');

  const sansa = seat(run, 'cat_sansa');
  const dmg = E.cardStats(spell, run).spellBonus;
  assert.equal(E.staticSum(run, 'spell_power'), 1);
  sansa.loyalty = 0;
  E.cleanWalkers(run);
  assert.equal(E.staticSum(run, 'spell_power'), 0, 'her rule goes with her');
  assert.equal(E.cardStats(spell, run).spellBonus, dmg - 1);

  const raven = seat(run, 'cat_raven');
  assert.equal(E.activateLoyalty(run, raven.uid, 0, { kind: 'boss' }).ok, true);
  assert.match(E.activateLoyalty(run, raven.uid, 0, { kind: 'boss' }).reason, /One loyalty ability a turn/);
  enchant(run, 'lucky_collar');
  assert.equal(E.activateLoyalty(run, raven.uid, 0, { kind: 'boss' }).ok, true, 'a second one with the collar');
  assert.match(E.activateLoyalty(run, raven.uid, 0, { kind: 'boss' }).reason, /Out of loyalty abilities/);
});

test('Triggered Enchantments answer spells, instants, attacks, arrivals, deaths and your turn', () => {
  const run = fightRun('house');
  const c = run.combat;
  c.bossBoard = [];
  c.maxHeat = 10;
  refuel(c, 10);
  c.drawPile = Array.from({ length: 12 }, () => E.instantiateCard('pantry_red'));
  c.hand = [];

  enchant(run, 'heat_lamp');
  const hp0 = c.bossHp;
  const bolt = E.instantiateCard('blaze_spell');
  c.hand = [bolt];
  assert.equal(E.playCard(run, bolt.uid, { kind: 'boss' }).ok, true);
  const bolted = hp0 - c.bossHp;
  assert.ok(bolted >= 2 + 2, `the spell and the Lamp both hit (${bolted})`);

  enchant(run, 'open_kitchen');
  const before = c.hand.length;
  const instant = E.instantiateCard('blaze_spell');
  assert.ok(E.cardStats(instant, run).def.instant, 'Blaze is an Instant');
  c.hand = [instant];
  assert.equal(E.playCard(run, instant.uid, { kind: 'boss' }).ok, true);
  assert.equal(c.hand.length, 1, 'an Instant drew a card (the spell itself left the hand)');
  assert.ok(before >= 0);

  // Arrivals and deaths.
  const lp = enchant(run, 'warm_welcome');
  run.playerHp = 10;
  const newcomer = seat(run, 'delivery_kitten');
  assert.equal(run.playerHp, 12, 'the newcomer was welcomed');
  assert.equal(newcomer.maxHp, E.CARDS.delivery_kitten.hp + 1);
  c.enchants.splice(c.enchants.indexOf(lp), 1);

  c.bossHp = c.bossMaxHp = 200;
  enchant(run, 'wake_of_whiskers');
  const hp1 = c.bossHp;
  const handBefore = c.hand.length;
  newcomer.hp = 0;
  E.cleanDeadUnits(run);
  assert.equal(c.bossHp, hp1 - 3, 'a cat died: 3 to the Boss');
  assert.equal(c.hand.length, handBefore + 1, 'and a card');

  // Your turn.
  c.enchants = [];
  enchant(run, 'pilot_light');
  const garden = enchant(run, 'catnip_garden');
  assert.ok(garden);
  const cat1 = seat(run, 'nap_tabby');
  const stats = [cat1.atk, cat1.hp];
  c.maxHeat = 6;
  c.bossBoard = [];
  E.endPlayerTurn(run, fixedRng());
  toNextTurn(run);
  assert.equal(c.subPhase, 'player');
  assert.equal(c.heat, c.maxHeat + 1, 'the Pilot Light added a Heat on top');
  assert.deepEqual([cat1.atk, cat1.hp], [stats[0] + 1, stats[1] + 1], 'the Garden grew the only cat');
});

test('Attacking cats set off a Sizzling Griddle', () => {
  const run = fightRun('house');
  const c = run.combat;
  c.bossBoard = [];
  c.maxHeat = 10;
  refuel(c, 10);
  enchant(run, 'sizzling_griddle');
  const kitten = seat(run, 'delivery_kitten');
  c.bossBoard = [];
  const hp = c.bossHp;
  assert.equal(E.attackWithCreature(run, kitten.uid, { kind: 'boss' }).ok, true);
  assert.ok(hp - c.bossHp >= 2 + kitten.atk, `griddle plus the cat (${hp - c.bossHp})`);
});

test('Enchantment abilities: counters, sacrifice, once a turn, and cats with abilities of their own', () => {
  const run = fightRun('house');
  const c = run.combat;
  c.bossBoard = [];
  c.maxHeat = 10;
  refuel(c, 10);
  c.drawPile = Array.from({ length: 12 }, () => E.instantiateCard('pantry_red'));
  c.hand = [];

  const box = enchant(run, 'recipe_box');
  assert.match(E.activateAbility(run, box.uid).reason, /Needs 4 counters/);
  c.bossHp = c.bossMaxHp = 200;
  for (let i = 0; i < 4; i += 1) {
    const s = E.instantiateCard('blaze_spell');
    c.hand = c.hand.concat(s);
    refuel(c, 10);
    assert.equal(E.playCard(run, s.uid, { kind: 'boss' }).ok, true);
  }
  assert.equal(box.counters, 4);
  const hand = c.hand.length;
  assert.equal(E.activateAbility(run, box.uid).ok, true);
  assert.equal(box.counters, 0);
  assert.equal(c.hand.length, hand + 3, 'Cook Up drew 3');

  // Sacrifice a cat at the Altar.
  const altar = enchant(run, 'dough_altar');
  const victim = seat(run, 'delivery_kitten');
  assert.match(E.activateAbility(run, altar.uid).reason, /Tap one of your cats/);
  refuel(c, 3);
  const cards = c.hand.length;
  assert.equal(E.activateAbility(run, altar.uid, { kind: 'friendly_creature', uid: victim.uid }).ok, true);
  assert.equal(c.playerBoard.includes(victim), false);
  assert.equal(c.heat, 5);
  assert.equal(c.hand.length, cards + 1);

  // Treat Jar: costs Heat, once a turn, needs a Walker.
  const jar = enchant(run, 'treat_jar');
  assert.match(E.activateAbility(run, jar.uid).reason, /no Walker/);
  const rosa = seat(run, 'cat_rosa');
  refuel(c, 1);
  assert.match(E.activateAbility(run, jar.uid).reason, /Heat/);
  refuel(c, 5);
  assert.equal(E.activateAbility(run, jar.uid).ok, true);
  assert.equal(rosa.loyalty, 4);
  assert.match(E.activateAbility(run, jar.uid).reason, /Once a turn/);

  // Mother Dough bakes a cat once it has grown.
  const dough = enchant(run, 'sourdough_culture');
  dough.counters = 3;
  const board = c.playerBoard.length;
  assert.equal(E.activateAbility(run, dough.uid).ok, true);
  assert.equal(c.playerBoard.length, board + 1);
  assert.deepEqual([c.playerBoard[board].atk, c.playerBoard[board].hp], [3, 3]);

  c.playerBoard = [];
  // Ledger Cat cashes itself out; Sous Chef taps; Grill Cat sears; the Foam Cat lifts.
  const ledger = seat(run, 'ledger_cat');
  refuel(c, 0);
  const hand2 = c.hand.length;
  assert.equal(E.activateAbility(run, ledger.uid).ok, true);
  assert.equal(c.playerBoard.includes(ledger), false);
  assert.equal(c.heat, 2);
  assert.equal(c.hand.length, hand2 + 2);

  const sous = seat(run, 'sous_chef', { sick: true });
  refuel(c, 3);
  assert.match(E.activateAbility(run, sous.uid).reason, /only just arrived/);
  sous.sick = false;
  assert.equal(E.activateAbility(run, sous.uid).ok, true);
  assert.match(E.activateAbility(run, sous.uid).reason, /tapped/);

  c.bossBoard = [cat('imp', 1, 2)];
  const grill = seat(run, 'grill_cat');
  refuel(c, 5);
  assert.equal(E.activateAbility(run, grill.uid, { kind: 'enemy_creature', uid: 'imp' }).ok, true);
  assert.equal(c.bossBoard.length, 0, 'seared');

  const foam = seat(run, 'foam_cat');
  const tabby = seat(run, 'nap_tabby');
  refuel(c, 3);
  assert.equal(E.activateAbility(run, foam.uid, { kind: 'friendly_creature', uid: tabby.uid }).ok, true);
  assert.ok(tabby.kw.includes('flying'));
  const herb = seat(run, 'herb_witch');
  const [a0, h0] = [tabby.atk, tabby.hp];
  refuel(c, 3);
  assert.equal(E.activateAbility(run, herb.uid, { kind: 'friendly_creature', uid: tabby.uid }).ok, true);
  assert.deepEqual([tabby.atk, tabby.hp], [a0 + 1, h0 + 1]);
});

test('Act 5 is the hardest road yet, and its rivals punish a one-note combo', () => {
  const last = E.ACTS[4].grit;
  for (const key of ['hp', 'elite', 'boss', 'atk', 'health', 'spell', 'waiting']) {
    for (let i = 0; i < 4; i += 1) assert.ok(last[key] >= E.ACTS[i].grit[key], `act 5 ${key} is at least act ${i + 1}'s`);
  }
  assert.ok(last.hp >= 1.9 && last.boss >= 2.3, 'its foes and the rival carry a lot more health');
  const named = id => E.ACTS[4].foes.find(f => f.id === id);
  assert.ok([].concat(named('scoville_cult').turnStart).includes('erode_loyalty'), 'the Cult wears Walkers down');
  assert.ok([].concat(named('wyrm_brood').turnStart).includes('purge_enchant'), 'the Wyrms burn Enchantments');
  assert.ok([].concat(E.ACTS[4].boss.turnStart).includes('purge_enchant'), 'so does Nonna Nera');
  for (const foe of E.ACTS[4].foes) assert.ok([].concat(foe.turnStart).includes('enrage'), `${foe.id} enrages`);
  assert.ok(E.ACTS[3].foes.every(f => ![].concat(f.turnStart || []).includes('enrage')), 'earlier acts do not');
});

test('Act 5 rivals: Loyalty wears down, an Enchantment burns every third turn, minions enrage from turn 6', () => {
  const run = fightRun('house', 'scoville_cult');
  run.actIndex = 4;
  E.startCombat(run, E.findFoeDef('scoville_cult'), 'fight', () => 0.9);
  const c = run.combat;
  c.maxHeat = 10;
  refuel(c, 10);
  const rosa = seat(run, 'cat_rosa');
  c.bossBoard = [cat('imp', 2, 3)];
  c.turn = 1;
  E.runBossPassive(run, E.findFoeDef('scoville_cult'), () => 0.5);
  assert.equal(rosa.loyalty, 3, 'odd turns leave the Walkers alone');
  c.turn = 2;
  E.runBossPassive(run, E.findFoeDef('scoville_cult'), () => 0.5);
  assert.equal(rosa.loyalty, 2, 'even turns cost each Walker 1 Loyalty');
  rosa.loyalty = 1;
  c.turn = 4;
  E.runBossPassive(run, E.findFoeDef('scoville_cult'), () => 0.5);
  assert.equal(c.walkers.includes(rosa), false, 'a Walker with no Loyalty left is spent');
  assert.deepEqual([c.bossBoard[0].atk, c.bossBoard[0].hp], [2, 3], 'not enraged yet');

  c.turn = 6;
  c.bossBoard = [cat('imp', 2, 3)];
  E.runBossPassive(run, E.findFoeDef('scoville_cult'), () => 0.5);
  assert.deepEqual([c.bossBoard[0].atk, c.bossBoard[0].hp], [3, 4], 'from turn 6 the minions grow every turn');

  const wyrm = fightRun('house', 'wyrm_brood');
  wyrm.actIndex = 4;
  const wc = wyrm.combat;
  wc.enchants = [{ uid: 'e1', cardId: 'pizza_stone', name: 'Pizza Stone', isEnchant: true, counters: 0 }, { uid: 'e2', cardId: 'cat_tree', name: 'Cat Tree', isEnchant: true, counters: 0 }];
  wc.turn = 2;
  E.runBossPassive(wyrm, E.findFoeDef('wyrm_brood'), () => 0.1);
  assert.equal(wc.enchants.length, 2, 'not on the second turn');
  wc.turn = 3;
  E.runBossPassive(wyrm, E.findFoeDef('wyrm_brood'), () => 0.1);
  assert.equal(wc.enchants.length, 1, 'the third turn burns one away');
  assert.equal(wc.enchants[0].cardId, 'cat_tree');
});

test('The game stops on the Boss\'s turn for an Instant you can pay for, and only then', () => {
  const run = fightRun('woodfired');
  const c = run.combat;
  c.playerBoard = [];
  const burn = E.instantiateCard('blaze_spell');
  c.hand = [burn];
  c.bossBoard = [];
  c.maxHeat = 2;
  refuel(c, 2);
  E.endPlayerTurn(run, () => 0.9);
  assert.equal(c.subPhase, 'boss');
  assert.equal(c.stop, 'combat');
  assert.equal(c.bossBoard.length, 1, 'the Boss has called in help');

  // Sorcery-speed things wait for your own turn; the Instant works now.
  const sorcery = E.instantiateCard('kitten_barracks');
  c.hand.push(sorcery);
  assert.match(E.playCard(run, sorcery.uid).reason, /Instants and Flash/);
  assert.equal(E.playCard(run, burn.uid, { kind: 'enemy_creature', uid: c.bossBoard[0].uid }).ok, true);
  assert.equal(c.bossBoard.length, 0, 'burned before it could do anything');
  assert.equal(E.passPriority(run, () => 0.9), true);
  assert.equal(c.subPhase, 'player');
  assert.equal(c.turn, 2);

  // The Stops button: off means no pauses at all.
  const quiet = fightRun('woodfired');
  quiet.combat.hand = [E.instantiateCard('blaze_spell')];
  quiet.combat.maxHeat = 2;
  refuel(quiet.combat, 2);
  quiet.combat.playerBoard = [];
  try {
    E.setStopMode('off');
    E.endPlayerTurn(quiet, () => 0.9);
    assert.equal(quiet.combat.subPhase, 'player');
    assert.equal(quiet.combat.turn, 2);
  } finally {
    E.setStopMode('all');
  }

  // Nothing to answer with, nothing to stop for.
  const empty = fightRun('woodfired');
  empty.combat.hand = [E.instantiateCard('blaze_spell')];
  refuel(empty.combat, 1);
  empty.combat.playerBoard = [];
  E.endPlayerTurn(empty, () => 0.9);
  assert.equal(empty.combat.subPhase, 'player');
});

test('A Boss spell waits on the stack, and Curdle can counter it', () => {
  const bite = 2 + E.ACTS[0].grit.spell;
  const setup = () => {
    const run = fightRun('truffle', 'ratking');
    const c = run.combat;
    c.turn = 2; // the Rat King casts on even turns
    c.bossBoard = [];
    c.playerBoard = [];
    c.hand = [E.instantiateCard('curdle')];
    c.maxHeat = 2;
    refuel(c, 2);
    E.endPlayerTurn(run, () => 0.9);
    return run;
  };

  const run = setup();
  const c = run.combat;
  assert.equal(c.subPhase, 'boss');
  assert.equal(c.stop, 'spell');
  assert.equal(c.stack.length, 1);
  assert.equal(c.stack[0].name, 'Wheel Toss');
  assert.equal(c.stack[0].owner, 'boss');
  assert.equal(run.playerHp, 30, 'it has not happened yet');
  assert.equal(E.playCard(run, c.hand[0].uid).ok, true);
  assert.equal(c.stack.length, 0, 'countered');
  E.passPriority(run, () => 0.9);
  assert.equal(run.playerHp, 30, 'the spell never resolved');

  const lone = setup();
  E.passPriority(lone, () => 0.9); // let it resolve
  assert.equal(lone.playerHp, 30 - bite);
  assert.equal(lone.combat.subPhase, 'player');

  const blank = fightRun('truffle');
  const curdle = E.instantiateCard('curdle');
  blank.combat.hand = [curdle];
  blank.combat.maxHeat = 2;
  refuel(blank.combat, 2);
  assert.match(E.playCard(blank, curdle.uid).reason, /No spell to counter/);
});

test('Flash springs a cat in on the Boss\'s turn, in time to block', () => {
  const run = fightRun('fortress');
  const c = run.combat;
  c.playerBoard = [];
  c.bossBoard = [cat('biter', 2, 2)];
  E.CARDS.test_flash_cat = { id: 'test_flash_cat', name: 'Flash Cat', icon: '🐱', color: 'mozzarella', kind: 'creature', cost: 4, atk: 3, hp: 2, kw: ['flash', 'first_strike'], rarity: 'rare', rule: 'Flash', text: 'Flash' };
  const arya = E.instantiateCard('test_flash_cat');
  c.hand = [arya];
  c.maxHeat = 4;
  refuel(c, 4);
  E.endPlayerTurn(run, fixedRng());
  assert.equal(c.subPhase, 'boss');
  assert.equal(c.stop, 'combat');
  assert.equal(E.playCard(run, arya.uid).ok, true, 'it has flash');
  c.bossBoard = c.bossBoard.filter(u => u.uid === 'biter'); // whatever else it called in stays home
  E.passPriority(run, fixedRng());
  assert.equal(c.subPhase, 'block', 'she is there to be chosen as a blocker');
  const hp = run.playerHp;
  assert.equal(E.assignBlocker(run, c.playerBoard[0].uid, 'biter'), true);
  E.resolveBlocksAndStartPlayerTurn(run, fixedRng());
  settle(run);
  assert.equal(c.bossBoard.some(u => u.uid === 'biter'), false, 'first strike killed the attacker');
  assert.equal(run.playerHp, hp);
  assert.equal(c.subPhase, 'player');
  assert.equal(c.playerBoard[0].sick, false, 'she can attack on your turn');
});

test('Blocks are locked in before damage, and an Instant can still change the outcome', () => {
  const run = fightRun('woodfired');
  const c = run.combat;
  c.bossBoard = [cat('brute', 4, 4)];
  c.playerBoard = [cat('guard', 1, 2)];
  const rng = () => 0.9;
  const honey = E.instantiateCard('hot_honey_spell');
  c.hand = [honey];
  c.maxHeat = 1;
  refuel(c, 1);
  E.setStopMode('key');
  try {
    c.bossBoard.push(cat('keep', 0, 9, ['defender'])); // a bystander, so a minion called in is not alone
    E.endPlayerTurn(run, rng);
    assert.equal(c.subPhase, 'block');
    c.bossBoard = c.bossBoard.filter(u => ['brute', 'keep'].includes(u.uid));
    c.incomingAttackers = c.incomingAttackers.filter(e => e.attackerUid === 'brute');
    assert.equal(E.assignBlocker(run, 'guard', 'brute'), true);
    E.resolveBlocksAndStartPlayerTurn(run, rng);
    assert.equal(c.subPhase, 'boss');
    assert.equal(c.stop, 'damage');
    assert.equal(c.incomingAttackers[0].blockerUid, 'guard', 'the block stands');
    assert.deepEqual([...E.forecastCombat(run).dies], ['guard'], 'as blocked, the little cat is lost');
    assert.equal(E.playCard(run, honey.uid, { kind: 'friendly_creature', uid: 'guard' }).ok, true);
    assert.deepEqual([...E.forecastCombat(run).dies], ['brute'], 'with Hot Honey it strikes first and wins');
    E.passPriority(run, rng);
    assert.equal(c.subPhase, 'player');
    assert.equal(c.bossBoard.some(u => u.uid === 'brute'), false);
    assert.equal(c.playerBoard.some(u => u.uid === 'guard'), true);
    assert.equal(run.playerHp, 30, 'the blocked attacker did not hit the Chef');
  } finally {
    E.setStopMode('all');
  }
});

test('Rewards and shops hand out Pantry cards to a deck that is short of them, and no second legend', () => {
  const run = E.createRun('house', seeded(21));
  run.deck = run.deck.filter(card => !E.isPantry(card));
  let seen = 0;
  for (let i = 0; i < 80; i += 1) {
    const choices = E.cardChoices(run, 'fight', seeded(i + 1));
    seen += choices.some(choice => E.CARDS[choice.cardId].kind === 'mana') ? 1 : 0;
    assert.equal(choices.filter(choice => E.CARDS[choice.cardId].kind === 'mana').length <= 1, true);
    assert.ok(choices.every(choice => !E.CARDS[choice.cardId].legendary || !run.deck.some(card => card.id === choice.cardId)));
  }
  assert.ok(seen > 40, `Pantry cards turned up in ${seen} of 80 rewards`);
  assert.ok(E.generateShop(run, seeded(2)).cards.some(slot => E.CARDS[slot.cardId].kind === 'mana'), 'the shop keeps a Pantry shelf');

  const stocked = E.createRun('house', seeded(22));
  for (let i = 0; i < 40; i += 1) {
    assert.ok(E.cardChoices(stocked, 'fight', seeded(i + 1)).every(choice => E.CARDS[choice.cardId].kind !== 'mana'), 'a stocked deck is not offered more');
  }
  assert.equal(E.generateShop(stocked, seeded(3)).cards.every(slot => E.CARDS[slot.cardId].kind !== 'mana'), true, 'a stocked deck is not offered more');
  assert.equal(E.cardChoices(run, 'fight', seeded(5)).every(choice => E.CARDS[choice.cardId].kind !== 'curse'), true);
});

test('A run saved while Heat grew by itself keeps its road and gets a Pantry', () => {
  for (const version of [2, 3, 4]) {
    const old = E.createRun('truffle', seeded(23));
    E.travelTo(old, E.availableNodes(old)[0], seeded(24));
    old.version = version;
    old.deck = old.deck.filter(card => !E.isPantry(card));
    const upgraded = E.upgradeRun(JSON.parse(JSON.stringify(old)), seeded(25));
    assert.equal(upgraded.version, 6);
    assert.equal(upgraded.phase, 'map', 'a fight in progress goes back onto the road');
    assert.equal(upgraded.combat, null);
    assert.equal(upgraded.nodeId, null);
    assert.deepEqual([...upgraded.path], []);
    assert.ok(upgraded.deck.filter(E.isPantry).length >= 5);
    assert.ok(upgraded.deck.filter(E.isPantry).every(card => ['pantry_black', 'pantry_blue'].includes(card.id)), "in the deck's own colours");
    assert.equal(E.upgradeRun(upgraded), upgraded);
  }
});

test('HD-2D shows the stack, the priority button, abilities and the Pantry', async () => {
  const { pathToFileURL } = require('node:url');
  const { createCardsViews } = await import(pathToFileURL(path.join(__dirname, '../app/src/main/assets/game/kds_cards_hd_views.js')).href);
  const views = createCardsViews(E);
  const run = fightRun('truffle', 'ratking');
  const c = run.combat;
  c.turn = 2;
  c.bossBoard = [];
  c.hand = [E.instantiateCard('curdle')];
  c.maxHeat = 3;
  refuel(c, 3);
  E.endPlayerTurn(run, () => 0.9);
  const model = {
    run, c, handHtml: '', statusText: 'x', declared: [], handCard: null, selectedHandUid: null, selectedBlockerUid: null, selectedIncomingUid: null,
    inBlock: false, inReact: false, inBoss: true, bossTargetable: false, hasReadyAttackers: false, canMulligan: false, forecast: null, blocks: 0,
    allDeclared: true, bossLinks: [], chefLinks: [], enemyUnits: '', allyUnits: '', idle: false, layout: 'row', modal: '', stopMode: 'all', pantryReady: true,
  };
  const html = views.combat(model);
  for (const part of ['hs-priority', 'hs-stack-item', 'Wheel Toss', 'data-action="pass-priority"', 'Let it resolve', 'data-action="cycle-stops"', 'Stops: All', 'hs-hungry']) {
    assert.ok(html.includes(part), `the table is missing ${part}`);
  }
  assert.ok(!html.includes('+1 maximum each turn'));

  const rosa = cat('rosa', 1, 2, [], { cardId: 'cat_rosa', name: 'Rosa', color: 'basil' });
  const chip = views.unit(rosa, { side: 'ally', ability: { name: 'Forage', cost: 0, tap: true, mana: true, usable: true, why: '', picked: false, rule: 'Tap: +1' } });
  for (const part of ['hs-act', 'hs-usable', 'data-action="activate"', 'Forage', 'Walker']) assert.ok(chip.includes(part), `the cat is missing ${part}`);

  // A Walker wears its Loyalty and one button per loyalty ability.
  const abs = E.walkerDef({ cardId: 'cat_raven', name: 'Raven' }).loyaltyAbilities.map((ab, idx) => ({ idx, delta: ab.delta, name: ab.name, rule: ab.rule, usable: idx < 2, why: idx < 2 ? '' : 'Needs 7 Loyalty', picked: false }));
  const walker = views.walker({ uid: 'w1', cardId: 'cat_raven', name: 'Raven', color: 'oven', loyalty: 4 }, { loyalty: { n: 4, abs }, aimed: true, threat: 2 });
  for (const part of ['hs-walker', 'hs-loyal', 'hs-loy-b', 'data-action="loyalty"', 'data-idx="2"', 'hs-plus', 'hs-minus', 'Peck', 'Walker', '−2']) assert.ok(walker.includes(part), `the Walker is missing ${part}`);
  assert.equal((walker.match(/hs-loy-b hs-/g) || []).length, 3, 'three loyalty buttons');
  assert.ok(!walker.includes('hs-pt'), 'a Walker has no attack or health');
  // A dark Walker shows its Loyalty against the ultimate it is heading for, and what it does.
  const spec0 = E.ACTS[0].dark[0];
  const dark = views.unit({ uid: 'd1', name: spec0.name, icon: spec0.icon, color: 'truffle', sprite: 'phantom', atk: 0, hp: 5, maxHp: 5, kw: [], frozen: 0, tapped: false, sick: false, dark: spec0.id, darkSpec: spec0 }, { side: 'enemy', hunters: 2 });
  for (const part of ['hs-dark', 'hs-pt-dark', 'Dark Walker', spec0.plus.rule, `−${spec0.ult.cost}`, 'hs-aims']) assert.ok(dark.includes(part), `the dark Walker is missing ${part}`);
  const raven = E.instantiateCard('cat_raven');
  const ravenCard = views.card(raven, E.cardStats(raven, run));
  assert.ok(ravenCard.includes('hs-loyal') && ravenCard.includes('Walker'), 'the card in hand shows its starting Loyalty');

  // Enchantments sit on a shelf; the ones with an ability are buttons.
  const shelf = views.enchantShelf([
    { uid: 'e1', cardId: 'recipe_box', name: 'Recipe Box', color: 'oven', rarity: 'rare', cost: 3, rule: 'r', text: 't', counters: 3, ability: { name: 'Cook Up', cost: 0, counters: 4, usable: false, why: 'Needs 4 counters', picked: false } },
    { uid: 'e2', cardId: 'pizza_stone', name: 'Pizza Stone', color: 'iron', rarity: 'uncommon', cost: 2, rule: 'r', text: 't', counters: 0, ability: null },
  ]);
  for (const part of ['hs-ench', 'hs-ench-tile', 'hs-ench-ct', 'data-action="activate"', 'data-uid="e1"', 'Pizza Stone']) assert.ok(shelf.includes(part), `the shelf is missing ${part}`);
  assert.ok(!shelf.includes('data-uid="e2"'), 'a plain Enchantment is not a button');
  assert.equal(views.enchantShelf([]), '');
  const stone = E.instantiateCard('pizza_stone');
  assert.ok(views.card(stone, E.cardStats(stone, run)).includes('Enchantment'));
  const pantry = views.card(E.instantiateCard('pantry_red'), E.cardStats(E.instantiateCard('pantry_red'), run));
  assert.ok(pantry.includes('Pantry') && pantry.includes('hs-kind-mana') && !pantry.includes('class="hs-cost"'), 'a Pantry card is free and says so');
  assert.ok(pantry.includes('+1 Max Heat, +1 Heat'), 'a Pantry card shows both Heat gains');
  const preheat = E.instantiateCard('preheat');
  const preheatStats = E.cardStats(preheat, run);
  const preheatCard = views.card(preheat, preheatStats);
  assert.match(preheatCard, /\+2 Max Heat, \+2 Heat/);
  assert.match(preheatCard, /aria-label="[^"]*\+2 Max Heat, \+2 Heat/);
  const preheatPreview = views.preview(views.cardSpec(preheat, preheatStats));
  assert.equal((preheatPreview.match(/\+2 Max Heat, \+2 Heat/g) || []).length, 1);
  for (const id of ['pantry_red', 'pantry_white', 'pantry_green', 'pantry_black', 'pantry_blue']) assert.ok(!/\bFree\b/.test(E.CARDS[id].rule), `${id} rule`);
});

test('Damage on ordinary creatures wears off at the end of every turn, but a Walker keeps the Loyalty it has lost', () => {
  const run = fightRun('house');
  const c = run.combat;
  c.bossBoard = [cat('foe', 0, 5, [], { hp: 2, sick: true })];
  const plain = seat(run, 'crust_sentinel');
  const rosa = seat(run, 'cat_rosa');
  plain.hp = 1;
  rosa.loyalty = 1;
  assert.ok(plain.maxHp > 1);
  E.endPlayerTurn(run, fixedRng());
  assert.equal(plain.hp, plain.maxHp, 'the ordinary cat is whole again');
  assert.equal(rosa.loyalty, 1, 'the Walker is still down');
  assert.equal(c.bossBoard[0].hp, 5, 'foes heal too');
  toNextTurn(run);
  assert.equal(rosa.loyalty, 1, 'and stays down into the next turn');
});

test('Narrow screens get big buttons for every cat, Walker and Enchantment ability', async () => {
  const { pathToFileURL } = require('node:url');
  const { createCardsViews } = await import(pathToFileURL(path.join(__dirname, '../app/src/main/assets/game/kds_cards_hd_views.js')).href);
  const views = createCardsViews(E);
  const actions = [
    { kind: 'loyalty', uid: 'u1', idx: 0, who: 'Raven', name: 'Peck', delta: 1, usable: true, why: '', picked: false },
    { kind: 'activate', uid: 'u2', who: 'Sous Chef Cat', name: 'Taste Test', cost: 1, tap: true, usable: false, why: 'Need more Oven Heat', picked: false },
  ];
  const html = views.actionBar ? views.actionBar(actions, 1) : '';
  assert.ok(html.includes('data-action="loyalty"') && html.includes('data-idx="0"') && html.includes('data-action="activate"'), 'both kinds of button');
  assert.ok(html.includes('hs-usable') && html.includes('hs-clear-ench') && html.includes('Taste Test'));
  assert.equal(views.actionBar([], 0), '');
});
