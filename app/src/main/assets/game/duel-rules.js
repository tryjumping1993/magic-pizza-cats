(() => {
  'use strict';

  const E = window.KdsCardsEngine;
  const Decks = window.MpcDeckRules;
  const PROTOCOL = 1;
  const ok = () => ({ ok: true });
  const deny = reason => ({ ok: false, reason });
  const clone = value => JSON.parse(JSON.stringify(value));

  function createMatch(host, guest, rng = Math.random) {
    const decks = [host, guest];
    if (decks.some(Decks.validate)) throw new Error('Invalid duel deck');
    const players = decks.map(deck => {
      const run = E.createRun({ id: 'duel', name: deck.name.trim(), cards: deck.cards }, rng);
      run.coins = 0;
      E.startCombat(run, E.DUEL_FOE, 'duel', rng);
      return run;
    });
    const first = rng() < 0.5 ? 0 : 1;
    return { players, turn: first, priority: first, ply: 1, phase: 'main', passes: 0, stack: [],
      attacks: [], attacked: false, drewWithCoins: false, winner: null, revision: 0 };
  }

  function connectSide(match, side, phase, act) {
    const run = match.players[side], rival = match.players[1 - side];
    const c = run.combat, other = rival.combat;
    c.bossBoard = other.playerBoard;
    c.bossHp = rival.playerHp;
    c.bossShield = other.shieldLeft;
    c.duelRival = rival;
    c.bouncedCards = [];
    c.subPhase = phase;
    c.turnId = match.ply;
    c.stack = match.stack.map(item => ({
      owner: item.side === side ? 'player' : 'boss', type: 'spell', sid: item.sid,
      name: item.stats.def.name, icon: item.stats.def.icon,
    }));
    const before = other.playerBoard.slice();
    const answer = act(run, rival);
    const dead = before.filter(unit => unit.hp <= 0);
    rival.playerHp = c.bossHp;
    other.shieldLeft = c.bossShield;
    other.playerBoard = c.bossBoard;
    for (const uid of c.bouncedCards) E.moveDuelCard(other, uid, true);
    for (const unit of dead) {
      E.moveDuelCard(other, unit.uid);
      if (unit.walkerUid) E.moveDuelCard(other, unit.walkerUid);
    }
    other.walkers = other.walkers.filter(w => !dead.some(unit => unit.walkerUid === w.uid));
    if (c.emptyDraw) {
      run.playerHp = 0;
      run.phase = 'defeat';
    }
    const remaining = new Set(c.stack.map(item => item.sid));
    match.stack = match.stack.filter(item => {
      if (remaining.has(item.sid)) return true;
      match.players[item.side].combat.discardPile.push(item.card);
      return false;
    });
    c.bossBoard = [];
    c.stack = [];
    delete c.duelRival;
    delete c.bouncedCards;
    return { answer, dead };
  }

  function onSide(match, side, phase, act) {
    const result = connectSide(match, side, phase, act);
    let dead = result.dead;
    let owner = 1 - side;
    // Death triggers belong to the cat's owner, even when a rival caused the damage.
    while (dead.length && match.players.every(run => run.playerHp > 0)) {
      const deaths = dead;
      dead = connectSide(match, owner, 'react', run => {
        for (const unit of deaths) E.fireEvent(run, 'cat_dies', { unit });
      }).dead;
      owner = 1 - owner;
    }
    const [host, guest] = match.players;
    if (!host.playerHp || !guest.playerHp) {
      match.winner = host.playerHp ? 0 : guest.playerHp ? 1 : 'draw';
      match.phase = 'over';
    }
    return result.answer;
  }

  function publicCombat(run) {
    const c = run.combat;
    return {
      hp: run.playerHp, maxHp: run.playerMaxHp, coins: run.coins, deckCount: c.drawPile.length,
      handCount: c.hand.length, board: c.playerBoard, walkers: c.walkers, enchants: c.enchants,
      heat: c.heat, maxHeat: c.maxHeat, mana: c.mana,
    };
  }

  function priorityPhase(match, side) {
    return match.phase === 'main' && match.turn === side && !match.stack.length ? 'player' : 'react';
  }

  function viewFor(match, side) {
    const run = match.players[side], other = match.players[1 - side];
    const c = run.combat;
    const viewRun = { ...run, combat: { ...c, bossBoard: other.combat.playerBoard, subPhase: priorityPhase(match, side),
      turnId: match.ply, stack: match.stack.map(item => ({ owner: item.side === side ? 'player' : 'boss', type: 'spell', sid: item.sid })) } };
    const canAct = match.winner === null && match.priority === side && match.phase !== 'block';
    const abilities = [];
    if (canAct) {
      for (const unit of [...c.playerBoard, ...c.enchants]) {
        const ability = E.abilityOf(unit);
        if (!ability) continue;
        abilities.push({ uid: unit.uid, name: ability.name, who: unit.name, cost: ability.cost,
          target: ability.target, legal: !E.abilityProblem(viewRun, unit) });
      }
      for (const walker of c.walkers) {
        const def = E.CARDS[walker.cardId];
        def.loyaltyAbilities.forEach((ability, index) => abilities.push({
          uid: walker.uid, index, name: ability.name, who: walker.name, delta: ability.delta,
          target: ability.target, legal: !E.loyaltyProblem(viewRun, walker, index),
        }));
      }
    }
    return clone({
      you: side, turn: match.turn, priority: match.priority, phase: match.phase, ply: match.ply,
      revision: match.revision, winner: match.winner, attacks: match.attacks,
      players: match.players.map(publicCombat),
      hand: c.hand.map(card => ({ ...card, cost: E.cardStats(card, viewRun).cost,
        legal: canAct && !E.playability(viewRun, card) })),
      abilities,
      stack: match.stack.map(({ side: owner, card }) => ({ owner, id: card.id })),
      mayAttack: canAct && match.turn === side && match.phase === 'main' && !match.stack.length && !match.attacked,
      mayDraw: canAct && match.turn === side && match.phase === 'main' && !match.stack.length &&
        !match.drewWithCoins && run.coins >= 3 && c.hand.length < E.MAX_HAND && c.drawPile.length > 0,
    });
  }

  function targetStillExists(c, target) {
    if (!target || target.kind === 'boss') return true;
    if (target.kind === 'stack') return c.stack.some(item => item.sid === target.sid);
    return (target.kind === 'friendly_creature' ? c.playerBoard : c.bossBoard).some(unit => unit.uid === target.uid);
  }

  function resolveAttack(match) {
    const side = match.turn;
    onSide(match, side, 'react', (run, foe) => {
      const c = run.combat;
      for (const row of match.attacks) {
        if (run.phase !== 'combat') break;
        const attacker = c.playerBoard.find(unit => unit.uid === row.uid);
        if (!attacker) continue;
        const blocker = c.bossBoard.find(unit => unit.uid === row.blocker);
        if (blocker) E.resolveCreatureClash(run, attacker, blocker, true, row.walker);
        else if (!row.blocker || attacker.kw.includes('trample')) {
          const amount = E.effectiveCreatureDamage(attacker, run, true);
          const walker = row.walker && foe.combat.walkers.find(unit => unit.uid === row.walker);
          const dealt = row.walker ? (walker ? E.damageDuelWalker(run, row.walker, amount) : 0)
            : E.dealDamageToBoss(run, amount, attacker.name, true);
          if (attacker.kw.includes('lifelink')) E.healPlayer(run, dealt);
        }
      }
    });
    match.attacks = [];
    if (match.winner === null) match.phase = 'main';
    match.priority = side;
  }

  function applyAction(match, side, action, rng = Math.random) {
    if (!action || typeof action.type !== 'string' || match.winner !== null || (side !== 0 && side !== 1)) return deny('Action unavailable');
    if (side !== match.priority && action.type !== 'resign') return deny('Waiting for rival');
    const run = match.players[side], opponent = match.players[1 - side];
    const c = run.combat, enemy = opponent.combat;
    const phase = priorityPhase(match, side);
    const main = match.phase === 'main' && match.turn === side && !match.stack.length;
    let result;

    if (action.type === 'resign') {
      match.winner = 1 - side;
      match.phase = 'over';
    } else if (action.type === 'block' && match.phase === 'block') {
      const row = match.attacks.find(attack => attack.uid === action.attacker);
      if (!row) return deny('Invalid attacker');
      if (action.blocker === null) row.blocker = null;
      else {
        const blocker = c.playerBoard.find(unit => unit.uid === action.blocker);
        const attacker = enemy.playerBoard.find(unit => unit.uid === row.uid);
        if (!blocker || !attacker || !E.canBlockAttacker(attacker, blocker)) return deny('Cannot block');
        for (const attack of match.attacks) if (attack.blocker === blocker.uid) attack.blocker = null;
        row.blocker = blocker.uid;
      }
    } else if (action.type === 'lock' && match.phase === 'block') {
      match.phase = 'damage';
      match.priority = match.turn;
      match.passes = 0;
    } else if (match.phase === 'block') return deny('Choose blockers');
    else if (action.type === 'play') {
      let queued;
      result = onSide(match, side, phase, player => E.playCard(player, action.uid, action.target, rng, item => { queued = item; }));
      if (result.ok && queued && match.winner === null) {
        match.stack.push({ ...queued, side, sid: 'spell-' + match.revision });
        match.priority = 1 - side;
        match.passes = 0;
      }
    } else if (action.type === 'ability') {
      result = onSide(match, side, phase, player => Number.isInteger(action.index)
        ? E.activateLoyalty(player, action.uid, action.index, action.target, rng)
        : E.activateAbility(player, action.uid, action.target, rng));
      if (result.ok) match.passes = 0;
    } else if (action.type === 'attack' && main && !match.attacked) {
      const uids = action.uids;
      if (!Array.isArray(uids) || !uids.length || uids.length > E.MAX_BOARD || new Set(uids).size !== uids.length) return deny('Select attackers');
      const ready = uids.map(uid => c.playerBoard.find(unit => unit.uid === uid));
      if (ready.some(unit => !unit || !E.isReadyAttacker(unit))) return deny('Cannot attack');
      if (action.walker && !enemy.walkers.some(walker => walker.uid === action.walker)) return deny('Invalid target');
      match.attacked = true;
      onSide(match, side, 'player', player => {
        for (const unit of ready) {
          if (player.phase !== 'combat') break;
          unit.tapped = true;
          E.fireAttackTrigger(player, unit);
        }
      });
      if (match.winner === null) {
        match.attacks = uids.filter(uid => c.playerBoard.some(unit => unit.uid === uid))
          .map(uid => ({ uid, blocker: null, walker: action.walker || null }));
        if (match.attacks.length) {
          match.phase = 'block';
          match.priority = 1 - side;
        }
      }
    } else if (action.type === 'pass' && (match.stack.length || match.phase === 'damage')) {
      match.passes += 1;
      if (match.passes === 1) match.priority = 1 - side;
      else {
        match.passes = 0;
        match.priority = match.turn;
        const spell = match.stack.pop();
        if (spell) {
          onSide(match, spell.side, 'react', player => {
            player.combat.discardPile.push(spell.card);
            if (targetStillExists(player.combat, spell.target)) E.resolveCardSpell(player, spell.card, spell.stats, spell.target, rng);
          });
        } else resolveAttack(match);
      }
    } else if (action.type === 'draw' && main && !match.drewWithCoins && run.coins >= 3 &&
        c.hand.length < E.MAX_HAND && c.drawPile.length) {
      run.coins -= 3;
      match.drewWithCoins = true;
      E.drawCards(c, 1, rng);
    } else if (action.type === 'end' && main) {
      c.shieldLeft = 0;
      match.turn = match.priority = 1 - side;
      match.ply += 1;
      match.attacked = match.drewWithCoins = false;
      onSide(match, match.turn, 'player', player => E.beginPlayerTurn(player, rng));
    } else return deny('Action unavailable');

    if (result && !result.ok) return result;
    match.revision += 1;
    return ok();
  }

  window.MpcDuelRules = { PROTOCOL, createMatch, viewFor, applyAction };
})();
