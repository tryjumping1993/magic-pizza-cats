const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const context = vm.createContext({ window: {} });
const game = path.join(__dirname, '../app/src/main/assets/game');
for (const name of ['kds_cards_acts.js', 'kds_cards.js', 'deck-rules.js', 'duel-rules.js']) {
  vm.runInContext(fs.readFileSync(path.join(game, name), 'utf8'), context, { filename: name });
}
const { KdsCardsEngine: E, MpcDeckRules: Decks, MpcDuelRules: Duel } = context.window;
const rng = () => 0.25;
const plain = value => JSON.parse(JSON.stringify(value));

function fight() {
  const run = E.createRun('woodfired', rng);
  E.startCombat(run, E.findFoeDef('alley_rats'), 'fight', rng);
  return run;
}

function duel() {
  return Duel.createMatch(E.STARTER_DECKS[0], E.STARTER_DECKS[1], rng);
}

function cards(match, side, ids) {
  const c = match.players[side].combat;
  c.hand = ids.map(id => E.instantiateCard(id));
  c.heat = c.maxHeat = 6;
  c.mana = { marinara: 2, oven: 2, mozzarella: 2 };
  return c.hand;
}

function move(match, side, action) {
  const result = Duel.applyAction(match, side, action, rng);
  assert.equal(result.ok, true, result.reason);
}

test('Pantry produces its own color, matching mana is spent before wild, and neutral uses untyped Heat', () => {
  const run = fight();
  const c = run.combat;
  const [red, blue, pantry, neutral] = ['oven_spark_kit', 'peel_bounce', 'pantry_red', 'delivery_kitten']
    .map(id => E.instantiateCard(id));
  c.hand = [red, blue, pantry, neutral];
  assert.equal(E.playCard(run, pantry.uid).ok, true);
  assert.equal(c.heat, 2);
  assert.deepEqual(plain(c.mana), { wild: 1, marinara: 1 });

  assert.equal(E.playCard(run, red.uid).ok, true);
  assert.deepEqual(plain(c.mana), { wild: 1, marinara: 0 });
  c.heat += 1;
  assert.equal(E.playCard(run, neutral.uid).ok, true);
  assert.equal(c.mana.wild, 1);
  E.beginPlayerTurn(run, rng);
  assert.deepEqual(plain(c.mana), { wild: 1, marinara: 1 });
  assert.equal(c.heat, 2);

  c.mana = { marinara: 1 };
  assert.equal(E.playability(run, blue), 'Need Oven Frost mana');
  assert.equal(c.heat, 2);
});

test('Version 5 mid-fight saves gain mana without restarting the encounter', () => {
  const run = fight();
  run.version = 5;
  const c = run.combat;
  c.pantryRow = ['pantry_red', 'pantry_blue'];
  c.maxHeat = 3;
  c.heat = 2;
  delete c.mana;
  const migrated = E.upgradeRun(run);
  assert.equal(migrated.version, 6);
  assert.equal(migrated.phase, 'combat');
  assert.equal(migrated.combat, c);
  assert.equal(c.heat, 2);
  assert.equal(Object.values(c.mana).reduce((sum, count) => sum + count, 0), 2);
});

test('Deck library enforces size, pantry and copy limits, and copies the saved cards into a new run', () => {
  const starter = plain(E.STARTER_DECKS[0]);
  const deck = { id: 'deck-example', name: 'Friday Pie', cards: starter.cards.slice() };
  assert.equal(Decks.validate(deck), '');
  assert.match(Decks.validate({ ...deck, cards: deck.cards.slice(1) }), /16 cards/);
  const duplicate = { ...deck, cards: deck.cards.map(id => id === 'dough_acrobat' ? 'cat_sansa' : id) };
  assert.match(Decks.validate(duplicate), /Too many copies/);
  const shortPantry = { ...deck, cards: deck.cards.map((id, index) => index === 0 ? 'delivery_kitten' : id) };
  assert.match(Decks.validate(shortPantry), /6 Pantry/);
  const malformed = { ...deck, cards: ['constructor', ...deck.cards.slice(1)] };
  assert.match(Decks.validate(malformed), /Unknown card/);

  let saved;
  const storage = { setItem: (_, value) => { saved = value; }, getItem: () => saved };
  Decks.save([deck], storage);
  const [loaded] = Decks.load(storage);
  assert.equal(loaded.name, deck.name);
  const run = E.createRun(loaded, rng);
  assert.deepEqual(plain(run.deck.map(card => card.id)), deck.cards);
  loaded.cards.pop();
  assert.equal(run.deck.length, 16);
});

test('Duel can only see its own hand and the host rejects out-of-turn moves', () => {
  const match = duel();
  cards(match, 0, ['blaze_spell']);
  const [secret] = cards(match, 1, ['curdle']);
  const host = Duel.viewFor(match, 0);
  const guest = Duel.viewFor(match, 1);
  assert.equal(host.hand[0].id, 'blaze_spell');
  assert.equal(guest.hand[0].id, 'curdle');
  assert.equal(host.players[1].handCount, 1);
  assert.equal(JSON.stringify(host).includes(secret.uid), false);
  assert.equal(Duel.applyAction(match, 1, { type: 'play', uid: secret.uid }).ok, false);
  assert.equal(match.revision, 0);
});

test('A duel spell waits for both passes and Curdle counters it across the peer viewpoints', () => {
  const match = duel();
  const [blaze] = cards(match, 0, ['blaze_spell']);
  const [curdle] = cards(match, 1, ['curdle']);
  move(match, 0, { type: 'play', uid: blaze.uid, target: { kind: 'boss' } });
  assert.equal(match.players[1].playerHp, 30);
  assert.equal(Duel.viewFor(match, 1).hand[0].legal, true);
  move(match, 1, { type: 'play', uid: curdle.uid });
  move(match, 0, { type: 'pass' });
  move(match, 1, { type: 'pass' });
  assert.equal(match.stack.length, 0);
  assert.equal(match.players[1].playerHp, 30);
  assert.equal(match.priority, 0);
});

test('Duel turn hands off, a rival blocks, and the damage step resolves for both sides', () => {
  const match = duel();
  const [prowler] = cards(match, 0, ['pep_prowler']);
  move(match, 0, { type: 'play', uid: prowler.uid });
  move(match, 0, { type: 'end' });
  const [squire] = cards(match, 1, ['dough_squire']);
  move(match, 1, { type: 'play', uid: squire.uid });
  move(match, 1, { type: 'end' });

  const [attacker] = match.players[0].combat.playerBoard;
  const [blocker] = match.players[1].combat.playerBoard;
  move(match, 0, { type: 'attack', uids: [attacker.uid] });
  assert.equal(match.phase, 'block');
  move(match, 1, { type: 'block', attacker: attacker.uid, blocker: blocker.uid });
  move(match, 1, { type: 'lock' });
  move(match, 0, { type: 'pass' });
  move(match, 1, { type: 'pass' });
  assert.equal(match.players[0].combat.playerBoard[0].hp, 1);
  assert.equal(match.players[1].combat.playerBoard.length, 0);
  assert.equal(match.players[1].playerHp, 30);
  assert.equal(match.phase, 'main');
  assert.equal(Duel.viewFor(match, 0).mayAttack, false);
});

test('A lethal spell ends the duel without producing Adventure rewards', () => {
  const match = duel();
  match.players[1].playerHp = 4;
  const [spell] = cards(match, 0, ['blaze_spell']);
  move(match, 0, { type: 'play', uid: spell.uid, target: { kind: 'boss' } });
  move(match, 1, { type: 'pass' });
  move(match, 0, { type: 'pass' });
  assert.equal(Duel.viewFor(match, 0).winner, 0);
  assert.equal(Duel.viewFor(match, 1).phase, 'over');
  assert.equal(match.players[0].reward, null);
});

test('Peel Flick returns the original played card to the rival hand', () => {
  const match = duel();
  const [red] = cards(match, 0, ['pep_prowler']);
  move(match, 0, { type: 'play', uid: red.uid });
  move(match, 0, { type: 'end' });
  const [peel] = cards(match, 1, ['peel_bounce']);
  const [cat] = match.players[0].combat.playerBoard;
  move(match, 1, { type: 'play', uid: peel.uid, target: { kind: 'enemy_creature', uid: cat.uid } });
  move(match, 0, { type: 'pass' });
  move(match, 1, { type: 'pass' });
  assert.equal(match.players[0].combat.playerBoard.length, 0);
  assert.equal(match.players[0].combat.hand.some(card => card.uid === red.uid), true);
  assert.equal(match.players[0].combat.discardPile.some(card => card.uid === red.uid), false);
});

test('An empty draw pile costs the duel without reshuffling spells', () => {
  const match = duel();
  const c = match.players[1].combat;
  c.drawPile.length = 0;
  c.discardPile = [E.instantiateCard('pantry_white')];
  move(match, 0, { type: 'end' });
  assert.equal(match.winner, 0);
  assert.equal(c.discardPile.length, 1);
});
