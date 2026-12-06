import { hydrate } from './kds_cards_pixel.js';

const E = window.KdsCardsEngine;
const Decks = window.MpcDeckRules;
const root = document.getElementById('meta-screen');
const settings = document.getElementById('settings');
const inspect = document.getElementById('card-inspect');
const sound = document.getElementById('sound-enabled');
const volume = document.getElementById('sound-volume');
const updateBridge = window.mpcUpdates;
let updateState = null;
const esc = value => String(value ?? '').replace(/[&<>"']/g, char => ({
  '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
}[char]));
const choice = (action, label, attrs = '', extra = '') =>
  '<button type="button" class="mpc-button ' + extra + '" data-ui="' + action + '" ' + attrs + '>' + esc(label) + '</button>';
const attr = (name, value) => ' data-' + name + '="' + esc(value) + '"';
const checked = selected => ' aria-pressed="' + Boolean(selected) + '"';
const allCards = E.CARD_DEFS;
const colorStyle = color => ' style="--mana-color:' + (E.COLORS[color]?.hex || '#ded1c3') + '"';
const title = name => '<h1>' + esc(name) + '</h1>';
const cardArt = id => '<canvas data-art="card:' + esc(id) + '" aria-hidden="true"></canvas>';

let decks = Decks.load();
let route = 'home', draft = null, draftTab = 'collection', filter = '', search = '', editorError = '';
let lobbyDeck = E.STARTER_DECKS[0].id, lobbyCode = '', lobbyStatus = 'idle', lobbyMessage = '';
let duel = null, error = '', pending = null, attackers = new Set(), attackWalker = '', blocker = null, showAbilities = false;
let audio;

try {
  sound.checked = localStorage.getItem('mpc_sound') !== 'off';
  volume.value = localStorage.getItem('mpc_volume') ?? 50;
} catch {
  sound.checked = true;
  volume.value = 50;
}

function saveSoundSettings() {
  try {
    localStorage.setItem('mpc_sound', sound.checked ? 'on' : 'off');
    localStorage.setItem('mpc_volume', volume.value);
  } catch { /* The settings still apply for this session. */ }
}
sound.addEventListener('change', saveSoundSettings);
volume.addEventListener('change', saveSoundSettings);

const adventure = window.initKdsCards({
  getAudioContext() {
    audio ??= new AudioContext();
    if (audio.state === 'suspended') audio.resume().catch(() => {});
    return audio;
  },
  getVolume: () => Number(volume.value) / 100,
  getSoundsEnabled: () => sound.checked,
  openSettings: () => settings.showModal(),
  listDecks: () => decks,
});

const link = window.MpcDuelLink.createSession({
  onStatus(status, message = '') {
    lobbyStatus = status;
    lobbyMessage = message;
    if (status === 'error' && duel?.winner == null) duel = null;
    if (route === 'duel') updateScreen();
  },
  onView(view) {
    if (duel && (view.priority !== duel.priority || view.phase !== duel.phase || view.ply !== duel.ply)) {
      pending = null;
      attackers.clear();
      attackWalker = '';
      blocker = null;
    }
    duel = view;
    error = '';
    if (route === 'duel') updateScreen();
  },
  onError(message) {
    error = message;
    if (route === 'duel') updateScreen();
  },
});

function leaveDuel() {
  link.close();
  duel = null;
  lobbyStatus = 'idle';
  lobbyMessage = error = '';
  pending = blocker = null;
  attackers.clear();
  attackWalker = '';
  showAbilities = false;
}

function navigate(next) {
  if (route === 'duel' && next !== 'duel') {
    if (duel && duel.winner === null && !confirm('Leave duel?')) return;
    leaveDuel();
  }
  if (next === 'duel' && ![...E.STARTER_DECKS, ...decks].some(deck => deck.id === lobbyDeck)) {
    lobbyDeck = E.STARTER_DECKS[0].id;
  }
  route = next;
  adventure.setVisible(next === 'adventure');
  root.hidden = next === 'adventure';
  if (!root.hidden) {
    root.scrollTop = 0;
    updateScreen();
  }
}

const deckOptions = [...E.STARTER_DECKS];
function options(decksToShow, selected) {
  return decksToShow.map(deck =>
    '<option value="' + esc(deck.id) + '"' + (selected === deck.id ? ' selected' : '') + '>' + esc(deck.name) + '</option>').join('');
}

function home() {
  return '<div class="mpc-home">' + title('Magic Pizza Cats') +
    '<div class="mpc-modes">' +
    choice('adventure', 'Adventure', ' style="--tile:#b75637"') +
    choice('duel', 'Duel', ' style="--tile:#7764ba"') +
    choice('decks', 'Decks', ' style="--tile:#46734e"') +
    choice('help', 'Help', ' style="--tile:#88673b"') + '</div>' +
    (hasUpdate() ? choice('install-app-update', 'Install v' + updateState.available, '', 'mpc-secondary') : '') + '</div>';
}

function updateScreen() {
  const body = document.getElementById('meta-content');
  const catalog = document.getElementById('editor-catalog');
  const scroll = catalog?.scrollTop || 0;
  document.getElementById('meta-back').hidden = route === 'home';
  root.classList.toggle('mpc-in-match', route === 'duel' && duel?.winner === null);
  body.innerHTML = route === 'home' ? home() : route === 'decks' ? (draft ? editor() : deckList())
    : route === 'duel' ? (duel ? duelBoard() : duelLobby())
      : document.getElementById('help-content').innerHTML;
  const refreshed = document.getElementById('editor-catalog');
  if (refreshed) refreshed.scrollTop = scroll;
  hydrate(body);
}

function deckList() {
  const rows = decks.map(deck => '<li>' +
    choice('edit-deck', deck.name, attr('id', deck.id), 'mpc-deck-line') +
    choice('delete-deck', 'Delete', attr('id', deck.id) + ' aria-label="Delete ' + esc(deck.name) + '"', 'mpc-secondary') + '</li>').join('');
  return title('Decks') +
    '<div class="mpc-tools">' + choice('new-deck', 'New deck') +
    '<form id="starter-copy"><label for="starter-source">Starter</label><select id="starter-source">' +
    options(deckOptions) + '</select><button class="mpc-button mpc-secondary">Copy</button></form></div>' +
    (rows ? '<ul class="mpc-deck-list">' + rows + '</ul>' : '<p class="mpc-empty">No saved decks</p>') +
    (editorError ? '<p class="mpc-error" role="status">' + esc(editorError) + '</p>' : '');
}

const countCard = id => draft.cards.filter(card => card === id).length;
const pantryCount = () => draft.cards.filter(id => E.CARDS[id].kind === 'mana').length;

function costBadge(def, cost = def.cost) {
  if (def.kind === 'mana') return '<span class="mpc-cost" title="' + esc(E.COLORS[def.color].name) + '"' + colorStyle(def.color) + '>+' + esc(E.COLORS[def.color].icon) + '</span>';
  const color = E.manaPips(def, cost) ? def.color : 'iron';
  return '<span class="mpc-cost" title="' + esc(cost + ' Heat' + (E.manaPips(def, cost) ? ', 1 ' + E.COLORS[color].name : '')) + '"' + colorStyle(color) + '>' + esc(cost) + '</span>';
}

function renderCatalog() {
  const available = draftTab === 'list' ? allCards.filter(def => countCard(def.id)) : allCards;
  const visible = available.filter(def => (!filter || def.color === filter) &&
    (!search || def.name.toLowerCase().includes(search.toLowerCase())));
  return visible.map(def => {
    const count = countCard(def.id);
    const minus = choice('remove-card', '−', attr('id', def.id) + ' aria-label="Remove ' + esc(def.name) + '"' + (count ? '' : ' disabled'), 'mpc-secondary');
    const plus = choice('add-card', '+', attr('id', def.id) + ' aria-label="Add ' + esc(def.name) + '"' +
      (draft.cards.length >= Decks.DECK_SIZE || count >= Decks.copyLimit(def.id) ? ' disabled' : ''), 'mpc-secondary');
    return '<article class="mpc-catalog-card"' + colorStyle(def.color) + '><button type="button" class="mpc-card-face" data-ui="inspect"' +
      attr('id', def.id) + '>' + cardArt(def.id) + costBadge(def) + '<b>' + esc(def.name) + '</b></button>' +
      '<div class="mpc-qty">' + minus + '<b aria-label="Copies">' + count + '</b>' + plus + '</div></article>';
  }).join('') || '<p class="mpc-empty">No cards</p>';
}

function editor() {
  const byColor = E.MANA_COLORS.map(color => {
    const count = draft.cards.filter(id => E.CARDS[id].kind === 'mana' && E.CARDS[id].color === color).length;
    return count ? '<span class="mpc-pip"' + colorStyle(color) + ' title="' + esc(E.COLORS[color].name) + '">' +
      esc(E.COLORS[color].icon) + ' ' + count + '</span>' : '';
  }).join('');
  return '<div class="mpc-editor-title">' + title('Deck builder') + choice('close-editor', 'Done', '', 'mpc-secondary') + '</div>' +
    '<div class="mpc-tools"><label for="deck-name">Name</label>' +
    '<input id="deck-name" maxlength="30" value="' + esc(draft.name) + '">' +
    choice('save-deck', 'Save') + '</div>' +
    '<div class="mpc-counts"><span>' + draft.cards.length + '/' + Decks.DECK_SIZE + ' cards</span><span>' +
    pantryCount() + ' Pantry</span>' + byColor + '</div>' +
    '<p class="mpc-error" role="status"' + (editorError ? '' : ' hidden') + '>' + esc(editorError) + '</p>' +
    '<div class="mpc-tools mpc-editor-tools">' +
    choice('collection', 'Collection', checked(draftTab === 'collection'), 'mpc-secondary') +
    choice('deck-tab', 'Deck', checked(draftTab === 'list'), 'mpc-secondary') +
    '<input id="card-search" type="search" value="' + esc(search) + '" placeholder="Search cards" aria-label="Search cards">' +
    '<select id="card-filter" aria-label="Mana color"><option value="">All colors</option>' +
    [...E.MANA_COLORS, 'iron'].map(color => '<option value="' + color + '"' + (filter === color ? ' selected' : '') + '>' +
      esc(E.COLORS[color].name) + '</option>').join('') + '</select></div>' +
    '<div class="mpc-catalog" id="editor-catalog">' + renderCatalog() + '</div>';
}

function startEditor(deck = null, copy = false) {
  if ((!deck || copy) && decks.length >= Decks.MAX_DECKS) {
    editorError = 'Deck library is full';
    updateScreen();
    return;
  }
  const id = !deck || copy ? 'deck-' + crypto.randomUUID() : deck.id;
  draft = { id, name: copy ? (deck.name.slice(0, 25) + ' Copy') : deck?.name || '', cards: deck?.cards.slice() || [] };
  filter = search = editorError = '';
  draftTab = 'collection';
  updateScreen();
}

function showCard(id) {
  if (!Object.hasOwn(E.CARDS, id)) return;
  const def = E.CARDS[id];
  const details = def.text || def.rule;
  const description = route === 'duel' ? details.replace(/\bBoss\b/g, 'rival chef') : details;
  const keywords = (def.kw || []).map(key => E.KEYWORDS[key]?.label).filter(Boolean).join(' · ');
  inspect.querySelector('.mpc-inspect-content').innerHTML =
    '<figure' + colorStyle(def.color) + '>' + cardArt(def.id) + '</figure>' + '<h2>' + esc(def.name) + '</h2>' +
    '<p>' + esc(E.COLORS[def.color].name) + ' ' + costBadge(def) +
    (def.kind === 'creature' ? ' · ' + def.atk + '/' + def.hp : '') + '</p>' +
    (keywords ? '<p>' + esc(keywords) + '</p>' : '') + '<p>' + esc(description) + '</p>' +
    (def.loyaltyAbilities ? '<dl>' + def.loyaltyAbilities.map(ability =>
      '<dt>' + (ability.delta >= 0 ? '+' : '') + ability.delta + ' ' + esc(ability.name) + '</dt><dd>' +
      esc(ability.rule) + '</dd>').join('') + '</dl>' : '');
  hydrate(inspect);
  inspect.showModal();
}

function duelLobby() {
  const busy = ['starting', 'joining', 'waiting'].includes(lobbyStatus);
  let main;
  if (lobbyStatus === 'waiting') {
    main = '<label for="room-code">Room code</label><div class="mpc-room">' +
      '<input id="room-code" readonly value="' + esc(lobbyMessage) + '">' + choice('copy-code', 'Copy') + '</div>' +
      '<p class="mpc-wait" role="status">Waiting for rival</p>' + choice('lobby-cancel', 'Cancel', '', 'mpc-secondary');
  } else if (busy) {
    main = '<p class="mpc-wait" role="status">' + (lobbyStatus === 'starting' ? 'Opening room…' : 'Joining room…') + '</p>' +
      choice('lobby-cancel', 'Cancel', '', 'mpc-secondary');
  } else {
    main = '<label for="duel-deck">Deck</label><select id="duel-deck">' + options([...deckOptions, ...decks], lobbyDeck) +
      '</select>' + choice('host', 'Host game') +
      '<form id="join-room"><label for="join-code">Room code</label><div class="mpc-room"><input id="join-code" maxlength="16"' +
      ' autocomplete="off" autocapitalize="characters" spellcheck="false" value="' + esc(lobbyCode) + '" required>' +
      '<button class="mpc-button mpc-secondary">Join</button></div></form>' +
      (lobbyMessage ? '<p role="status" class="mpc-error">' + esc(lobbyMessage) + '</p>' : '');
  }
  return title('Duel') + '<div class="mpc-lobby">' + main + '</div>';
}

function unitChip(unit, side, kind, extra = '') {
  const def = E.CARDS[unit.cardId];
  const chosen = attackers.has(unit.uid) || blocker === unit.uid;
  const attacker = duel.attacks.find(row => row.uid === unit.uid);
  const blocking = duel.attacks.some(row => row.blocker === unit.uid);
  const aimSpell = pending && ((pending.target === 'friendly_creature' && side === duel.you) ||
    (['enemy_creature', 'any_enemy'].includes(pending.target) && side !== duel.you)) && kind === 'cat';
  const blockWith = blocker && duel.players[duel.you].board.find(cat => cat.uid === blocker);
  const aimed = aimSpell || (side !== duel.you && attacker && blockWith && E.canBlockAttacker(unit, blockWith));
  const status = attacker ? (attacker.blocker ? 'Blocked' : 'Attacking') : blocking ? 'Blocking'
    : unit.frozen ? 'Frozen' : unit.tapped ? 'Tapped' : unit.sick ? 'New' : '';
  return '<button type="button" class="mpc-unit ' + (chosen ? 'mpc-selected ' : '') + (aimed ? 'mpc-aim ' : '') + extra + '"' +
    colorStyle(unit.color) + ' data-ui="unit"' + attr('uid', unit.uid) + attr('side', side) + attr('kind', kind) + checked(chosen) + '>' +
    (def ? cardArt(def.id) : '<span class="mpc-unit-icon">' + esc(unit.icon) + '</span>') +
    '<b>' + esc(unit.name) + '</b><span>' + (kind === 'walker' ? '◆ ' + unit.loyalty :
      kind === 'cat' ? unit.atk + '/' + unit.hp : unit.counters || '') + '</span>' +
    (status && kind === 'cat' ? '<small>' + status + '</small>' : '') + '</button>';
}

function playerLane(side) {
  const p = duel.players[side];
  const self = duel.you === side;
  const mana = E.MANA_COLORS.filter(color => p.mana?.[color]).map(color =>
    '<span class="mpc-pip"' + colorStyle(color) + ' aria-label="' + esc(E.COLORS[color].name) + '">' +
    esc(E.COLORS[color].icon) + ' ' + p.mana[color] + '</span>').join('');
  return '<section class="mpc-lane ' + (self ? 'mpc-friendly' : 'mpc-rival') + '">' +
    '<div class="mpc-lane-head">' +
    choice('chef', self ? 'You' : 'Rival', attr('side', side), !self && pending?.target === 'any_enemy' ? 'mpc-aim' : 'mpc-secondary') +
    '<span>♥ ' + p.hp + '</span><span>🔥 ' + p.heat + '/' + p.maxHeat + '</span>' +
    (p.mana?.wild ? '<span class="mpc-pip" title="Wild mana">✦ ' + p.mana.wild + '</span>' : '') + mana +
    '<span title="Dough Coins">🪙 ' + p.coins + '</span>' +
    (!self ? '<span title="Cards in hand">▰ ' + p.handCount + '</span>' : '') + '</div>' +
    '<div class="mpc-cats">' + p.board.map(unit => unitChip(unit, side, 'cat')).join('') + '</div>' +
    (p.walkers.length || p.enchants.length ? '<div class="mpc-permanents">' + p.walkers.map(unit => unitChip(unit, side, 'walker')).join('') +
      p.enchants.map(unit => unitChip(unit, side, 'enchant')).join('') + '</div>' : '') + '</section>';
}

function duelBoard() {
  const self = duel.you, mine = duel.priority === self;
  if (duel.winner !== null) {
    return '<div class="mpc-result">' + title(duel.winner === 'draw' ? 'Draw' : duel.winner === self ? 'Victory' : 'Defeat') +
      choice('lobby-cancel', 'Lobby') + '</div>';
  }
  const attacking = duel.mayAttack && attackers.size > 0;
  const canPass = mine && (duel.stack.length > 0 || duel.phase === 'damage');
  const canEnd = mine && duel.turn === self && duel.phase === 'main' && !duel.stack.length;
  const caption = duel.phase === 'block' ? (mine ? 'Blockers' : 'Rival blocking')
    : duel.phase === 'damage' ? 'Damage step'
      : duel.stack.length ? (mine ? 'Your priority' : 'Rival priority')
        : duel.turn === self ? 'Your turn' : 'Rival turn';
  const usedAction = attacking ? choice('attack', 'Attack (' + attackers.size + ')')
    : mine && duel.phase === 'block' ? choice('lock-blocks', 'Confirm blocks')
      : canPass ? choice('pass', duel.stack.length ? 'Pass' : 'Damage')
        : canEnd ? choice('end-turn', 'End turn') : '';
  const rival = duel.players[1 - self];
  const target = attacking && rival.walkers.length ? '<select id="duel-target" aria-label="Attack target"><option value="">Rival chef</option>' +
    rival.walkers.map(w => '<option value="' + esc(w.uid) + '"' + (attackWalker === w.uid ? ' selected' : '') + '>' +
      esc(w.name) + '</option>').join('') + '</select>' : '';
  const abilities = showAbilities ? '<div class="mpc-abilities">' + duel.abilities.map((ability, i) =>
    choice('ability', ability.who + ' · ' + ability.name + (ability.delta != null ? ' ' + (ability.delta >= 0 ? '+' : '') + ability.delta
      : ability.cost ? ' · ' + ability.cost + '🔥' : ''), attr('index', i) + (ability.legal ? '' : ' disabled'), 'mpc-secondary')).join('') + '</div>' : '';
  const hand = duel.hand.map(card => {
    const def = E.CARDS[card.id];
    if (!def || !Object.hasOwn(E.CARDS, card.id)) return '';
    return '<div class="mpc-hand-slot"><button type="button" class="mpc-unit mpc-hand-card ' + (card.legal ? '' : 'mpc-unready') + (pending?.uid === card.uid ? ' mpc-selected' : '') +
      '"' + colorStyle(def.color) + ' data-ui="hand"' + attr('uid', card.uid) + checked(pending?.uid === card.uid) + '>' +
      cardArt(card.id) + costBadge(def, card.cost) + '<b>' + esc(def.name) + '</b></button>' +
      '<button type="button" class="mpc-card-info" data-ui="inspect"' + attr('id', card.id) +
      ' aria-label="Inspect ' + esc(def.name) + '">i</button></div>';
  }).join('');
  return '<div class="mpc-duel-board">' + playerLane(1 - self) +
    '<div class="mpc-duel-center"><span class="mpc-priority" role="status">' + esc(caption) + '</span>' +
    (duel.stack.length ? '<span class="mpc-stack" title="Stack">' + duel.stack.map(item => esc(E.CARDS[item.id]?.name)).join(' · ') + '</span>' : '') +
    target + (pending ? choice('clear-target', 'Cancel', '', 'mpc-secondary') : usedAction) + '</div>' +
    playerLane(self) + '<div class="mpc-duel-tray"><div class="mpc-hand">' + hand + '</div><div class="mpc-duel-tools">' +
    (duel.mayDraw ? choice('coin-draw', '🪙 3 · Draw', '', 'mpc-secondary') : '') +
    (duel.abilities.length ? choice('abilities', 'Abilities', checked(showAbilities), 'mpc-secondary') : '') +
    abilities + (error ? '<span role="status" class="mpc-error">' + esc(error) + '</span>' : '') + '</div></div></div>';
}

function submit(action) {
  error = '';
  link.submit(action);
}

function aim(type, uid, target, index) {
  if (!target || target === 'none' || target === 'stack_spell') {
    submit({ type, uid, index });
    return;
  }
  pending = { type, uid, target, index };
  attackers.clear();
  updateScreen();
}

function chooseTarget(kind, uid) {
  const request = pending;
  pending = null;
  submit({ type: request.type, uid: request.uid, index: request.index, target: { kind, uid } });
  updateScreen();
}

function selectUnit(button) {
  const { uid, kind } = button.dataset;
  const side = Number(button.dataset.side), self = duel.you;
  const p = duel.players[side];
  const unit = [...p.board, ...p.walkers, ...p.enchants].find(item => item.uid === uid);
  if (!unit) return;

  if (pending && kind === 'cat') {
    if (side === self && pending.target === 'friendly_creature') chooseTarget('friendly_creature', uid);
    else if (side !== self && ['enemy_creature', 'any_enemy'].includes(pending.target)) chooseTarget('enemy_creature', uid);
    return;
  }
  if (duel.phase === 'block' && duel.priority === self && kind === 'cat') {
    if (side === self && !unit.tapped && !unit.frozen) blocker = blocker === uid ? null : uid;
    if (side !== self && duel.attacks.some(row => row.uid === uid)) {
      submit({ type: 'block', attacker: uid, blocker });
      blocker = null;
    }
    updateScreen();
  } else if (side === self && kind === 'cat' && duel.mayAttack && E.isReadyAttacker(unit)) {
    if (attackers.has(uid)) attackers.delete(uid);
    else attackers.add(uid);
    updateScreen();
  } else if (unit.cardId) showCard(unit.cardId);
}

function handleClick(event) {
  const button = event.target.closest('[data-ui]');
  if (!button) return;
  const action = button.dataset.ui;
  const { id, uid } = button.dataset;
  if (['home', 'adventure', 'duel', 'decks', 'help'].includes(action)) navigate(action);
  else if (action === 'settings') settings.showModal();
  else if (action === 'install-app-update') updateBridge?.postMessage('install');
  else if (action === 'new-deck') startEditor();
  else if (action === 'edit-deck') startEditor(decks.find(deck => deck.id === id));
  else if (action === 'close-editor') { draft = null; editorError = ''; updateScreen(); }
  else if (action === 'save-deck') {
    editorError = Decks.validate(draft);
    if (!editorError) {
      const next = [...decks.filter(deck => deck.id !== draft.id), Decks.decorate(draft)];
      try { Decks.save(next); decks = next; draft = null; }
      catch { editorError = 'Could not save deck'; }
    }
    updateScreen();
  } else if (action === 'delete-deck' && confirm('Delete this deck?')) {
    const next = decks.filter(deck => deck.id !== id);
    try { Decks.save(next); decks = next; }
    catch { editorError = 'Could not delete deck'; }
    updateScreen();
  } else if (action === 'collection' || action === 'deck-tab') {
    draftTab = action === 'collection' ? 'collection' : 'list';
    filter = search = '';
    updateScreen();
  } else if (action === 'add-card' && draft.cards.length < Decks.DECK_SIZE && countCard(id) < Decks.copyLimit(id)) {
    draft.cards.push(id);
    editorError = '';
    updateScreen();
  } else if (action === 'remove-card' && draft.cards.includes(id)) {
    draft.cards.splice(draft.cards.indexOf(id), 1);
    editorError = '';
    updateScreen();
  } else if (action === 'inspect') showCard(id);
  else if (action === 'host') link.open('host', [...deckOptions, ...decks].find(deck => deck.id === lobbyDeck));
  else if (action === 'lobby-cancel') { leaveDuel(); updateScreen(); }
  else if (action === 'copy-code') {
    const field = document.getElementById('room-code');
    const copy = navigator.clipboard?.writeText(field.value);
    const mark = () => { button.textContent = 'Copied'; };
    const fallback = () => { field.select(); if (document.execCommand('copy')) mark(); };
    if (copy) copy.then(mark, fallback);
    else fallback();
  } else if (action === 'hand') {
    const card = duel.hand.find(item => item.uid === uid);
    if (!card) return;
    if (!card.legal) { showCard(card.id); return; }
    aim('play', uid, E.CARDS[card.id].target);
  } else if (action === 'unit') selectUnit(button);
  else if (action === 'chef' && pending?.target === 'any_enemy' && Number(button.dataset.side) !== duel.you) chooseTarget('boss');
  else if (action === 'clear-target') { pending = null; updateScreen(); }
  else if (action === 'attack') submit({ type: 'attack', uids: [...attackers], walker: attackWalker || null });
  else if (action === 'lock-blocks') submit({ type: 'lock' });
  else if (action === 'pass') submit({ type: 'pass' });
  else if (action === 'end-turn') submit({ type: 'end' });
  else if (action === 'coin-draw') submit({ type: 'draw' });
  else if (action === 'abilities') { showAbilities = !showAbilities; updateScreen(); }
  else if (action === 'ability') {
    const ability = duel.abilities[Number(button.dataset.index)];
    if (ability?.legal) aim('ability', ability.uid, ability.target, ability.index);
  }
}

document.addEventListener('click', handleClick);
root.addEventListener('submit', event => {
  event.preventDefault();
  if (event.target.id === 'starter-copy') {
    const starter = deckOptions.find(deck => deck.id === document.getElementById('starter-source').value);
    if (starter) startEditor(starter, true);
  } else if (event.target.id === 'join-room') {
    link.open('guest', [...deckOptions, ...decks].find(deck => deck.id === lobbyDeck), lobbyCode);
  }
});
root.addEventListener('input', event => {
  const { id, value } = event.target;
  if (id === 'deck-name') draft.name = value;
  if (id === 'join-code') lobbyCode = value;
  if (id === 'card-search') {
    search = value;
    const catalog = document.getElementById('editor-catalog');
    catalog.innerHTML = renderCatalog();
    catalog.scrollTop = 0;
    hydrate(catalog);
  }
});
root.addEventListener('change', event => {
  const { id, value } = event.target;
  if (id === 'duel-deck') lobbyDeck = value;
  if (id === 'duel-target') attackWalker = value;
  if (id === 'card-filter') { filter = value; updateScreen(); }
});
window.magicPizzaCatsBack = () => {
  if (settings.open || inspect.open) {
    (settings.open ? settings : inspect).close();
    return true;
  }
  if (route === 'adventure' && adventure.handleBack()) return true;
  if (route === 'decks' && draft) {
    draft = null;
    updateScreen();
    return true;
  }
  if (route === 'home') return false;
  navigate('home');
  return true;
};

function hasUpdate() {
  return Boolean(updateState?.available && ['ready', 'permission', 'install_failed'].includes(updateState.status));
}

if (updateBridge) {
  const panel = document.getElementById('app-updates');
  const status = document.getElementById('update-status');
  const check = document.getElementById('check-update');
  const install = document.getElementById('install-update');
  check.addEventListener('click', () => updateBridge.postMessage('check'));
  install.addEventListener('click', () => updateBridge.postMessage('install'));
  updateBridge.onmessage = (event) => {
    updateState = JSON.parse(event.data);
    const { available, installed, status: phase } = updateState;
    status.textContent = {
      checking: 'Checking…',
      downloading: 'Downloading v' + available + '…',
      current: 'Up to date · v' + installed,
      ready: 'v' + available + ' ready to install',
      permission: 'Allow installs in Android Settings',
      failed: 'Could not check for updates',
      install_failed: 'Could not open Android installer',
    }[phase] || 'Installed v' + installed;
    panel.hidden = false;
    check.disabled = phase === 'checking' || phase === 'downloading';
    install.hidden = !hasUpdate();
    if (route === 'home') updateScreen();
  };
  updateBridge.postMessage('status');
}

navigate('home');
