// Movement and inspection for Pizza Cards' HD-2D mode: targeting arrows, the
// highlighting of a card and whatever it is tangled up with, dragging, turn
// banners, attack lunges, shattering cards, the spell just cast, and the big
// card shown on hover or a long press. Apart from dragging, which reports back
// as an hs-drop event, everything here is laid over markup that works without it.
//
// Imported by kds_cards_hd.js with a ?v= query: bump it there when this changes.

const SVG = 'http://www.w3.org/2000/svg';
const ARROWS = {
  attack: ['#ffd36a', '#e8481c'], clash: ['#ffe08a', '#f07a14'], block: ['#d6fbff', '#2a9ce0'],
  threat: ['#ffb0a0', '#d8202c'], aim: ['#fff0a8', '#ff6a1c'],
};
// A numbered clash takes its pair's colour: PAIR_COLORS in kds_cards_pix_ui.js.
const PAIRS = [
  ['#c8fbff', '#12a8c0'], ['#ffd0f2', '#d826a8'], ['#e8ffb0', '#6cac10'], ['#ffe4b8', '#e07808'], ['#e4d8ff', '#6844e0'],
];
const DRAG_START = 10;
const HOVER_DELAY = 240;
const TABLE_DELAY = 420; // longer over the table, where the pointer is busy picking
const AIM_DELAY = 1100;
const PRESS_DELAY = 420;
const LUNGE = 560;

export function createCardsMotion({ engine, views, hydrate }) {
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)');
  const layer = document.createElement('div');
  layer.className = 'hs-layer is-hd';
  layer.setAttribute('aria-hidden', 'true');

  let host = null;
  let last = null;
  let units = new Map();
  let anchors = {};
  let inspect = null;
  let inspected = null;
  let hoverTimer = 0;
  let pressTimer = 0;
  let pressAt = null;
  let swallowUntil = 0;
  let holding = false;
  let pointer = null;
  let arrowFrame = 0;
  let settleTimer = 0;
  let focus = null; // uid, 'boss' or 'chef' under the mouse
  let quiet = null; // the card just clicked: no big card over it until the mouse moves on
  let drag = null;
  const timers = new Set();

  const later = (fn, ms) => {
    const id = setTimeout(() => { timers.delete(id); fn(); }, ms);
    timers.add(id);
  };
  const table = () => host && host.querySelector('.hs-table');
  const findUnit = uid => host && host.querySelector(`.hs-unit[data-uid="${CSS.escape(uid)}"]`);
  const anchorEl = name => host && host.querySelector(`[data-anchor="${name}"] .hs-portrait`);
  const centre = r => [r.left + r.width / 2, r.top + r.height / 2];
  const isAnchor = id => id === 'boss' || id === 'chef';
  const thing = id => host && (isAnchor(id) ? host.querySelector(`[data-anchor="${id}"]`)
    : findUnit(id) || host.querySelector(`.hs-hand [data-uid="${CSS.escape(id)}"], .hs-ench-tile[data-uid="${CSS.escape(id)}"]`));
  const idOf = el => el && (el.dataset.uid || el.dataset.anchor);

  // --- Highlighting a card and what it is tangled up with ----------------------
  // The card under the mouse, or else the one the player has marked.
  const focused = () => {
    if (focus && thing(focus)) return focus;
    return idOf(table()?.querySelector('.hs-unit.hs-marked, .hs-unit.hs-selected')) || null;
  };

  function paintFocus() {
    const stage = table();
    if (!stage) return;
    stage.querySelectorAll('.hs-lit, .hs-lit-main').forEach(el => el.classList.remove('hs-lit', 'hs-lit-main'));
    const id = focused();
    const el = id && thing(id);
    const partners = el ? (el.dataset.links || '').split(' ').filter(Boolean) : [];
    el?.classList.add('hs-lit-main');
    partners.forEach(other => thing(other)?.classList.add('hs-lit'));
    // The rest of the table only falls back when two cards are tied together.
    stage.classList.toggle('hs-focusing', partners.some(other => !isAnchor(other)) && !drag?.live);
  }

  function setFocus(el) {
    const id = idOf(el) || null;
    if (id === focus) return;
    focus = id;
    paintFocus();
    drawArrows();
  }

  // --- Dragging ---------------------------------------------------------------
  // data-drops lists where something may be let go: uids, 'boss', 'field' (the
  // table) or 'enemy-field' (the far side of it, which counts as the Boss).
  function zones(id) {
    if (!host) return [];
    if (id === 'field') return [...host.querySelectorAll('.hs-lane, .hs-mid')];
    if (id === 'enemy-field') return [...host.querySelectorAll('.hs-lane-enemy, .hs-top')];
    const el = thing(id);
    return el ? [el] : [];
  }

  function dropAt(x, y) {
    const under = document.elementFromPoint(x, y);
    if (!under || !drag) return null;
    // A card or the Boss wins over the stretch of table it stands on.
    const ids = drag.drops.slice().sort((a, b) => a.endsWith('field') - b.endsWith('field'));
    return ids.find(id => zones(id).some(zone => zone.contains(under))) || null;
  }

  function dressDrag() {
    const stage = table();
    if (!stage || !drag?.live) return;
    const source = thing(drag.from);
    if (!source?.dataset.drops) { stopDrag(); return; }
    drag.drops = source.dataset.drops.split(' ');
    stage.classList.add('hs-dragging');
    source.classList.add('hs-dragged');
    drag.drops.forEach(id => zones(id).forEach(el => el.classList.add('hs-droppable')));
  }

  function undressDrag() {
    if (!host) return;
    table()?.classList.remove('hs-dragging');
    host.querySelectorAll('.hs-dragged, .hs-droppable, .hs-over').forEach(el => el.classList.remove('hs-dragged', 'hs-droppable', 'hs-over'));
  }

  function stopDrag() {
    window.removeEventListener('pointermove', onDragMove);
    window.removeEventListener('pointerup', onDragEnd);
    window.removeEventListener('pointercancel', onDragEnd);
    const was = drag;
    drag = null;
    if (was?.live) { undressDrag(); paintFocus(); drawArrows(); }
    return was;
  }

  function onDragMove(e) {
    if (!drag || e.pointerId !== drag.id) return;
    if (!drag.live) {
      if (Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < DRAG_START) return;
      drag.live = true;
      clearTimeout(pressTimer);
      pressAt = null;
      holding = false;
      hideInspect();
      dressDrag();
      paintFocus();
    }
    pointer = [e.clientX, e.clientY];
    const over = dropAt(e.clientX, e.clientY);
    host.querySelectorAll('.hs-over').forEach(el => el.classList.remove('hs-over'));
    if (over && !over.endsWith('field')) thing(over)?.classList.add('hs-over');
    redrawSoon();
  }

  function onDragEnd(e) {
    if (!drag || e.pointerId !== drag.id) return;
    const live = drag.live;
    const to = live && e.type === 'pointerup' ? dropAt(e.clientX, e.clientY) : null;
    const was = stopDrag();
    if (!live) return;
    // The click that follows a drag is part of the drag.
    swallowUntil = Date.now() + 400;
    if (to) {
      (thing(was.from) || host).dispatchEvent(new CustomEvent('hs-drop', { bubbles: true, detail: { from: was.from, to: to === 'enemy-field' ? 'boss' : to } }));
    }
  }

  function startDrag(e) {
    stopDrag();
    const el = e.target instanceof Element ? e.target.closest('[data-drops]') : null;
    // A finger drags cards on the table; in the hand it scrolls them.
    if (!el || e.button > 0 || (e.pointerType === 'touch' && !el.classList.contains('hs-unit'))) return;
    drag = { from: el.dataset.uid, drops: el.dataset.drops.split(' '), x: e.clientX, y: e.clientY, id: e.pointerId, live: false };
    window.addEventListener('pointermove', onDragMove);
    window.addEventListener('pointerup', onDragEnd);
    window.addEventListener('pointercancel', onDragEnd);
  }

  function redrawSoon() {
    if (!arrowFrame) arrowFrame = requestAnimationFrame(() => { arrowFrame = 0; drawArrows(); });
  }

  // --- Inspecting a card -----------------------------------------------------
  function hideInspect() {
    clearTimeout(hoverTimer);
    inspect?.remove();
    inspect = null;
    inspected = null;
  }

  function showInspect(el) {
    if (!el.isConnected) return;
    let spec;
    try { spec = JSON.parse(el.dataset.card); } catch (e) { return; }
    hideInspect();
    inspected = el;
    inspect = document.createElement('div');
    inspect.className = 'hs-inspect';
    inspect.innerHTML = views.preview(spec);
    layer.append(inspect);
    hydrate(inspect);
    const r = el.getBoundingClientRect();
    const w = inspect.offsetWidth, h = inspect.offsetHeight;
    const vw = document.documentElement.clientWidth, vh = window.innerHeight;
    const clampX = x => Math.max(6, Math.min(vw - w - 6, x));
    const clampY = y => Math.max(6, Math.min(vh - h - 6, y));
    let x, y;
    if (el.closest('.hs-hand') && r.top - h - 10 > 0) {
      x = clampX(r.left + r.width / 2 - w / 2);
      y = r.top - h - 10;
    } else if (r.right + 12 + w <= vw) {
      x = r.right + 12;
      y = clampY(r.top + r.height / 2 - h / 2);
    } else if (r.left - 12 - w >= 0) {
      x = r.left - 12 - w;
      y = clampY(r.top + r.height / 2 - h / 2);
    } else {
      x = clampX(vw / 2 - w / 2);
      y = r.top > vh / 2 ? clampY(r.top - h - 10) : clampY(r.bottom + 10);
    }
    inspect.style.left = `${Math.round(x)}px`;
    inspect.style.top = `${Math.round(y)}px`;
  }

  const inspectable = target => target instanceof Element ? target.closest('[data-card]') : null;

  function onOver(e) {
    if (e.pointerType !== 'mouse' || drag?.live) return;
    setFocus(e.target instanceof Element ? e.target.closest('.hs-unit, [data-anchor]') : null);
    const el = inspectable(e.target);
    if (!el || el === inspected || el.contains(e.relatedTarget)) return;
    clearTimeout(hoverTimer);
    if (quiet && idOf(el) === quiet) return;
    quiet = null;
    // With an arrow out, the big card waits for a hover that is clearly to read.
    const aiming = !!table()?.querySelector('.hs-arrows[data-aiming]');
    const delay = !el.closest('.hs-lane') ? HOVER_DELAY : aiming ? AIM_DELAY : TABLE_DELAY;
    hoverTimer = setTimeout(() => showInspect(el), delay);
  }

  function onOut(e) {
    if (e.pointerType !== 'mouse') return;
    if (!e.relatedTarget || !host.contains(e.relatedTarget)) setFocus(null);
    const el = inspectable(e.target);
    if (el && !el.contains(e.relatedTarget)) hideInspect();
  }

  function endPress() {
    clearTimeout(pressTimer);
    pressAt = null;
    if (!holding) return;
    holding = false;
    swallowUntil = Date.now() + 600;
    hideInspect();
  }

  function onDown(e) {
    swallowUntil = 0;
    startDrag(e);
    if (e.pointerType === 'mouse') {
      hideInspect();
      quiet = idOf(e.target instanceof Element ? e.target.closest('.hs-unit') : null) || null;
      return;
    }
    const el = inspectable(e.target);
    clearTimeout(pressTimer);
    if (!el) return;
    pressAt = [e.clientX, e.clientY];
    pressTimer = setTimeout(() => { holding = true; showInspect(el); }, PRESS_DELAY);
  }

  function onMove(e) {
    if (pressAt && Math.hypot(e.clientX - pressAt[0], e.clientY - pressAt[1]) > 12) {
      clearTimeout(pressTimer);
      if (holding) endPress();
    }
    if (e.pointerType !== 'mouse') return;
    pointer = [e.clientX, e.clientY];
    if (table()?.querySelector('.hs-arrows[data-aiming]')) redrawSoon();
  }

  // A long press is for reading: the tap it ends in must not play the card.
  function onClick(e) {
    if (Date.now() < swallowUntil) {
      swallowUntil = 0;
      e.preventDefault();
      e.stopPropagation();
    }
  }

  function onMenu(e) {
    if (inspectable(e.target)) e.preventDefault();
  }

  function onKey(e) {
    if ((e.key === 'Enter' || e.key === ' ') && e.target instanceof Element && e.target.matches('div[role="button"][data-action]')) {
      e.preventDefault();
      e.target.click();
    }
  }

  const listeners = [
    ['pointerover', onOver], ['pointerout', onOut], ['pointerdown', onDown], ['pointermove', onMove],
    ['pointerup', endPress], ['pointercancel', endPress], ['click', onClick, true], ['contextmenu', onMenu], ['keydown', onKey],
  ];

  function attach(panel) {
    if (host !== panel) {
      detach();
      host = panel;
      listeners.forEach(([type, fn, capture]) => host.addEventListener(type, fn, !!capture));
      window.addEventListener('scroll', hideInspect, true);
    }
    if (!layer.isConnected) document.body.append(layer);
  }

  function detach() {
    if (host) listeners.forEach(([type, fn, capture]) => host.removeEventListener(type, fn, !!capture));
    window.removeEventListener('scroll', hideInspect, true);
    timers.forEach(clearTimeout);
    timers.clear();
    clearTimeout(pressTimer);
    clearTimeout(settleTimer);
    cancelAnimationFrame(arrowFrame);
    arrowFrame = 0;
    stopDrag();
    focus = null;
    hideInspect();
    layer.replaceChildren();
    layer.remove();
    host = null;
    last = null;
    holding = false;
    units = new Map();
  }

  // --- Targeting arrows ------------------------------------------------------
  // While aiming, the arrow clicks on to a card that would take it.
  function snapTarget(from) {
    if (!pointer || drag?.live) return null;
    const under = document.elementFromPoint(pointer[0], pointer[1]);
    const source = thing(from);
    const wants = source?.classList.contains('hs-foe') ? '.hs-unit.hs-friend.hs-blocker' : '.hs-unit.hs-target, .hs-boss.hs-target';
    const hit = under?.closest(wants);
    return hit && host.contains(hit) ? (hit.querySelector(':scope > .hs-portrait') || hit) : null;
  }

  function drawArrows() {
    const stage = table();
    if (!stage) return;
    let list = [];
    try { list = JSON.parse(stage.dataset.arrows || '[]'); } catch (e) { /* nothing to draw */ }
    if (drag?.live) {
      list = list.filter(a => a.to !== 'pointer' && !(a.from === drag.from && a.to === 'chef'));
      list.push({ from: drag.from, to: 'pointer', kind: 'aim' });
    }
    let svg = stage.querySelector(':scope > .hs-arrows');
    if (!list.length) { svg?.remove(); return; }
    if (!svg) {
      svg = document.createElementNS(SVG, 'svg');
      svg.setAttribute('class', 'hs-arrows');
      svg.setAttribute('aria-hidden', 'true');
      stage.append(svg);
    }
    const base = stage.getBoundingClientRect();
    const local = ([x, y]) => [x - base.left, y - base.top];
    svg.toggleAttribute('data-aiming', list.some(a => a.to === 'pointer'));
    svg.replaceChildren();
    const id = focused();
    const tangled = !!id && !drag?.live && list.some(a => a.from === id || a.to === id);
    for (const a of list) {
      const source = thing(a.from);
      if (!source) continue;
      let to = null, free = false;
      if (a.to === 'pointer') {
        const snapped = snapTarget(a.from);
        to = snapped ? centre(snapped.getBoundingClientRect()) : pointer;
        free = !snapped;
      } else {
        const target = isAnchor(a.to) ? anchorEl(a.to) : findUnit(a.to);
        if (target) to = centre(target.getBoundingClientRect());
      }
      if (!to) continue;
      const from = centre((isAnchor(a.from) ? anchorEl(a.from) : source).getBoundingClientRect());
      const group = document.createElementNS(SVG, 'g');
      if (tangled && a.to !== 'pointer') group.setAttribute('class', a.from === id || a.to === id ? 'hs-arrow-lit' : 'hs-arrow-faded');
      appendArrow(group, local(from), local(to), a.pair ? PAIRS[(a.pair - 1) % PAIRS.length] : ARROWS[a.kind] || ARROWS.attack, free);
      svg.append(group);
    }
  }

  function appendArrow(svg, [x0, y0], [x1, y1], [lite, deep], free) {
    const length = Math.hypot(x1 - x0, y1 - y0);
    if (length < 24) return;
    const width = Math.max(5, Math.min(12, length / 24));
    const mx = (x0 + x1) / 2, my = (y0 + y1) / 2 - Math.min(70, length * .24);
    // Stop short of the target's middle so the head sits on it.
    const t = free ? 1 : Math.max(.5, 1 - 14 / length);
    const at = p => [(1 - p) ** 2 * x0 + 2 * (1 - p) * p * mx + p ** 2 * x1, (1 - p) ** 2 * y0 + 2 * (1 - p) * p * my + p ** 2 * y1];
    const [ex, ey] = at(t);
    const [bx, by] = at(t - .04);
    const angle = Math.atan2(ey - by, ex - bx) * 180 / Math.PI;
    const d = `M ${x0} ${y0} Q ${x0 + (mx - x0) * t} ${y0 + (my - y0) * t} ${bx} ${by}`;
    const path = (stroke, w, cls) => {
      const el = document.createElementNS(SVG, 'path');
      el.setAttribute('d', d);
      el.setAttribute('stroke', stroke);
      el.setAttribute('stroke-width', w);
      el.setAttribute('class', cls);
      svg.append(el);
    };
    path('#24090a', width + 5, 'hs-arrow-edge');
    path(deep, width, 'hs-arrow-body');
    path(lite, width * .45, 'hs-arrow-flow');
    const head = document.createElementNS(SVG, 'path');
    const s = width * 1.9;
    head.setAttribute('d', `M ${s} 0 L ${-s * .7} ${-s} L ${-s * .25} 0 L ${-s * .7} ${s} Z`);
    head.setAttribute('transform', `translate(${ex} ${ey}) rotate(${angle})`);
    head.setAttribute('fill', deep);
    head.setAttribute('class', 'hs-arrow-head');
    svg.append(head);
  }

  // --- Banners and flourishes --------------------------------------------------
  function overStage(el, life) {
    const stage = table();
    if (!stage) return;
    const r = stage.closest('.kds-cards-body, .kds-game-body')?.getBoundingClientRect() || stage.getBoundingClientRect();
    const top = Math.max(0, r.top), bottom = Math.min(window.innerHeight, r.bottom);
    if (bottom - top < 60) return;
    Object.assign(el.style, { left: `${r.left}px`, top: `${top}px`, width: `${r.width}px`, height: `${bottom - top}px` });
    layer.append(el);
    hydrate(el);
    later(() => el.remove(), life);
  }

  function banner(kind, head, sub = '', artKey = '') {
    layer.querySelectorAll('.hs-splash').forEach(el => el.remove());
    const el = document.createElement('div');
    el.className = `hs-splash hs-splash-${kind}`;
    el.innerHTML = `<div class="hs-splash-card">
        ${artKey ? '<span class="hs-splash-art"><canvas></canvas></span>' : ''}
        <b></b><small></small></div>`;
    if (artKey) el.querySelector('canvas').dataset.art = artKey;
    el.querySelector('b').textContent = head;
    el.querySelector('small').textContent = sub;
    overStage(el, artKey ? 1650 : 1250);
  }

  function announce(before, now) {
    if (!before) return;
    const same = before.runId === now.runId;
    if (now.phase === 'combat') {
      if (before.phase !== 'combat' || !same || before.fight !== now.fight) {
        banner('versus', now.boss, `Act ${now.act + 1} · ${now.tag}`, `foe:${now.sprite}`);
      } else if (now.phase2 && !before.phase2) {
        const second = engine.findFoeDef(now.foe).phase2;
        banner('rage', second.title, second.line, `foe:${now.sprite}`);
      } else if (now.sub === 'block' && before.sub !== 'block') banner('defend', 'Defend!', 'Choose your blockers');
      else if (now.sub === 'react' && before.sub !== 'react') banner('react', 'Reaction!', 'Cast an instant or deal damage');
      else if (now.turn > before.turn) banner('turn', 'Your Turn', `Turn ${now.turn}`);
    } else if (now.phase === 'reward' && before.phase === 'combat') {
      banner('slain', now.kind === 'boss' ? 'Pizzeria Conquered!' : 'Victory!', before.boss, `foe:${before.sprite}`);
    } else if (now.phase === 'map' && same && now.act > before.act) {
      const act = engine.ACTS[now.act];
      banner('versus', `Act ${now.act + 1}`, act.name, `foe:${act.boss.sprite}`);
    }
  }

  function ghostOf(snapshot) {
    const ghost = snapshot.node.cloneNode(true);
    ghost.classList.remove('hs-slam', 'hs-target', 'hs-ready', 'hs-blocker', 'hs-selected', 'hs-illegal', 'hs-doomed', 'hs-marked', 'hs-lit', 'hs-lit-main');
    ghost.classList.add('hs-ghost');
    ['data-action', 'data-uid', 'data-links', 'data-drops'].forEach(name => ghost.removeAttribute(name));
    ghost.querySelectorAll('.hs-flag, .hs-fate, .hs-pair, .hs-mark').forEach(el => el.remove());
    const r = snapshot.rect;
    Object.assign(ghost.style, { left: `${r.left}px`, top: `${r.top}px`, width: `${r.width}px`, height: `${r.height}px` });
    layer.append(ghost);
    hydrate(ghost);
    return ghost;
  }

  function impact([x, y], targetEl) {
    const el = document.createElement('div');
    el.className = 'hs-impact';
    el.style.left = `${x}px`;
    el.style.top = `${y}px`;
    layer.append(el);
    later(() => el.remove(), 420);
    if (targetEl?.isConnected) {
      targetEl.animate(
        [{ translate: '0 0' }, { translate: '-6px 2px' }, { translate: '5px -2px' }, { translate: '-3px 1px' }, { translate: '0 0' }],
        { duration: 280 },
      );
    }
  }

  // Returns when each minion's last lunge is over, so deaths can wait for it.
  function lunges(strikes) {
    const busy = new Map();
    strikes.slice(0, 8).forEach((move, i) => {
      const source = units.get(move.from);
      if (!source) return;
      const targetName = move.to === 'boss' ? 'boss' : move.to === 'hero' ? 'chef' : null;
      const targetEl = targetName ? anchorEl(targetName) : findUnit(move.to);
      const rect = targetEl ? targetEl.getBoundingClientRect() : targetName ? anchors[targetName] : units.get(move.to)?.rect;
      if (!rect) return;
      const delay = i * 130;
      const [sx, sy] = centre(source.rect), [tx, ty] = centre(rect);
      const dx = (tx - sx) * .8, dy = (ty - sy) * .8;
      const ghost = ghostOf(source);
      const original = findUnit(move.from);
      if (original) original.style.visibility = 'hidden';
      ghost.animate([
        { transform: 'translate(0, 0) scale(1)' },
        { transform: `translate(${-dx * .08}px, ${-dy * .08}px) scale(1.16)`, offset: .24 },
        { transform: `translate(${dx}px, ${dy}px) scale(1.08)`, offset: .5 },
        { transform: `translate(${dx * .93}px, ${dy * .93}px) scale(1.08)`, offset: .62 },
        { transform: 'translate(0, 0) scale(1)' },
      ], { duration: LUNGE, delay, fill: 'both', easing: 'cubic-bezier(.45, 0, .3, 1)' });
      later(() => impact([tx, ty], targetEl), delay + LUNGE * .5);
      later(() => { ghost.remove(); if (original) original.style.visibility = ''; }, delay + LUNGE);
      busy.set(move.from, delay + LUNGE);
      if (!targetName) busy.set(move.to, Math.max(busy.get(move.to) || 0, delay + LUNGE * .55));
    });
    return busy;
  }

  function shatter(busy) {
    let count = 0;
    for (const [uid, snapshot] of units) {
      if (findUnit(uid) || count >= 6) continue;
      count += 1;
      const wait = busy.get(uid) || 0;
      later(() => {
        const ghost = ghostOf(snapshot);
        ghost.classList.add('hs-dying');
        later(() => ghost.remove(), 720);
      }, wait);
    }
  }

  function reveal(move) {
    const def = engine.CARDS[move.cardId];
    if (!def || def.kind === 'creature') return;
    const spec = views.cardSpec({ id: def.id, enhancements: move.enh || [] }, engine.cardStats({ id: def.id, enhancements: move.enh || [] }));
    const el = document.createElement('div');
    el.className = 'hs-played';
    el.innerHTML = views.preview({ ...spec, kw: [], enh: [], flavor: '' });
    overStage(el, 1150);
  }

  // --- Around each re-render ---------------------------------------------------
  // Remember where everyone stood before the markup is replaced.
  function capture(root) {
    hideInspect();
    holding = false;
    units = new Map();
    anchors = {};
    root.querySelectorAll('.hs-unit[data-uid]').forEach(el => {
      units.set(el.dataset.uid, { rect: el.getBoundingClientRect(), node: el.cloneNode(true) });
    });
    root.querySelectorAll('[data-anchor] .hs-portrait').forEach(el => {
      anchors[el.parentElement.dataset.anchor] = el.getBoundingClientRect();
    });
  }

  function settle({ run, moves = [] }) {
    const c = run && run.phase === 'combat' ? run.combat : null;
    const now = run ? {
      runId: run.runId, phase: run.phase, act: run.actIndex, kind: run.reward?.kind,
      fight: c?.seq, turn: c?.turn, sub: c?.subPhase, phase2: !!c?.phase2, foe: c?.bossId,
      tag: c?.bossTag, boss: c?.bossName, sprite: c ? c.bossSprite || c.bossId : null,
    } : { phase: 'title' };
    const before = last;
    last = now;
    if (!reduced.matches) {
      announce(before, now);
      moves.filter(m => m.kind === 'play').slice(-1).forEach(reveal);
      if (c && before && before.phase === 'combat' && before.runId === now.runId && before.fight === now.fight) {
        shatter(lunges(moves.filter(m => m.kind === 'strike')));
      }
    }
    units = new Map();
    // The markup is new: put the highlighting, and any drag under way, back on it.
    dressDrag();
    paintFocus();
    // A dialog covers the table from its top, so bring the top into view.
    const stage = table();
    if (stage?.querySelector('.hs-overlay')) {
      const scroller = stage.closest('.kds-cards-body');
      if (scroller) scroller.scrollTop = 0;
    }
    drawArrows();
    // Once more after cards and minions have finished sliding into place.
    clearTimeout(settleTimer);
    settleTimer = setTimeout(drawArrows, 460);
  }

  return { attach, detach, capture, settle, redraw: drawArrows };
}
