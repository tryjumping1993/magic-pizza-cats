(() => {
  'use strict';

  const { CARDS } = window.KdsCardsEngine;
  const DECK_SIZE = 16;
  const MIN_PANTRY = 6;
  const MAX_PANTRY = 10;
  const MAX_DECKS = 24;
  const STORAGE_KEY = 'mpc_decks_v1';
  const copyLimit = id => CARDS[id].kind === 'mana' ? DECK_SIZE : CARDS[id].legendary ? 1 : 3;

  function validate(deck) {
    if (!deck || typeof deck.name !== 'string' || !deck.name.trim() || deck.name.trim().length > 30) return 'Enter a deck name';
    if (!Array.isArray(deck.cards) || deck.cards.length !== DECK_SIZE) return '16 cards required';
    const counts = new Map();
    let pantry = 0;
    for (const id of deck.cards) {
      if (typeof id !== 'string' || !Object.hasOwn(CARDS, id) || CARDS[id].kind === 'curse') return 'Unknown card';
      const count = (counts.get(id) || 0) + 1;
      if (count > copyLimit(id)) return 'Too many copies of ' + CARDS[id].name;
      counts.set(id, count);
      if (CARDS[id].kind === 'mana') pantry += 1;
    }
    if (pantry < MIN_PANTRY) return '6 Pantry cards required';
    return pantry > MAX_PANTRY ? '10 Pantry cards maximum' : '';
  }

  function decorate(deck) {
    const cards = deck.cards.slice();
    const plays = cards.filter(id => CARDS[id].kind !== 'mana');
    const preview = [...new Set([...plays, ...cards])].slice(0, 3);
    return {
      id: deck.id,
      name: deck.name.trim(),
      cards,
      preview,
      colors: [...new Set((plays.length ? plays : cards).map(id => CARDS[id].color))],
    };
  }

  function load(storage = localStorage) {
    try {
      const saved = JSON.parse(storage.getItem(STORAGE_KEY) || '[]');
      if (!Array.isArray(saved)) return [];
      return saved.filter(deck => !validate(deck) && /^deck-[a-z0-9-]{1,49}$/.test(deck.id)).slice(0, MAX_DECKS).map(decorate);
    } catch { return []; }
  }

  function save(decks, storage = localStorage) {
    storage.setItem(STORAGE_KEY, JSON.stringify(decks.map(({ id, name, cards }) => ({ id, name, cards }))));
  }

  window.MpcDeckRules = { DECK_SIZE, MIN_PANTRY, MAX_DECKS, copyLimit, validate, decorate, load, save };
})();
