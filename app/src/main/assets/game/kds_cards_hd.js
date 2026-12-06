// HD-2D graphics for Pizza Cards. kds_cards.js keeps the rules and the clicks;
// this puts an MTG Arena-style table on them:
//   views   card, minion, hero and screen markup
//   pixel   the 16-bit card art (drawn with the engine in kds_cards_pix.js)
//   pix_ui  pixel buttons, windows, frames and gems, and emoji as pixel icons
//   board   the table, its fire and air, spell trails and hit bursts
//   motion  arrows, banners, lunges and the big card on hover
import { hydrate, tick } from './kds_cards_pixel.js';
import { installPixelUi, createIconSkin, dither } from './kds_cards_pix_ui.js';
import { createCardsViews } from './kds_cards_hd_views.js';
import { createCardsMotion } from './kds_cards_hd_motion.js';
import { themeFor, paintBoard, paintAir, paintSparks, paintTrail } from './kds_cards_hd_board.js';

const FX_COLORS = { dmg: '#ff6a2e', heal: '#6af2a4', buff: '#6ac4ff', coin: '#ffd24a', cast: '#ffb457' };
const IDLE_MS = 520; // how long each of a sprite's two idle frames is held

export function createCardsHdRenderer() {
  const engine = window.KdsCardsEngine;
  if (!engine) throw new Error('Pizza Cards engine is missing');
  installPixelUi();
  const views = createCardsViews(engine);
  const motion = createCardsMotion({ engine, views, hydrate });
  const backdrop = document.createElement('canvas'), effects = document.createElement('canvas');
  backdrop.className = 'hs-backdrop';
  effects.className = 'hs-effects';
  backdrop.setAttribute('aria-hidden', 'true');
  effects.setAttribute('aria-hidden', 'true');
  const base = backdrop.getContext('2d', { willReadFrequently: true }), fx = effects.getContext('2d');
  if (!base || !fx) throw new Error('Canvas is unavailable');
  const reduced = window.matchMedia('(prefers-reduced-motion: reduce)');
  let table = null, theme = themeFor('title'), lights = [], key = '', w = 0, h = 0, visible = false;
  let raf = 0, last = 0, sceneKey = '', burstSeed = 0, bursts = [], idle = 0, followed = '';

  // Emoji are drawn as pixel icons for as long as the panel wears HD, which
  // includes while it is folded away and only its title bar shows.
  const icons = createIconSkin();
  let dressed = null;
  const outfit = new MutationObserver(() => {
    if (dressed?.classList.contains('is-hd')) return;
    outfit.disconnect();
    icons.stop();
    dressed = null;
  });

  function dress(panel) {
    if (dressed !== panel) {
      outfit.disconnect();
      icons.stop();
      dressed = panel;
      outfit.observe(panel, { attributes: true, attributeFilter: ['class'] });
    }
    icons.watch(panel);
    icons.watch(document.querySelector('.hs-layer'));
  }

  const resizeObs = new ResizeObserver(() => { layout(); motion.redraw(); });
  const intersect = new IntersectionObserver(entries => {
    const entry = entries[entries.length - 1];
    if (entry?.target !== table) return;
    visible = entry.isIntersecting;
    wake();
  });

  // The framed playfield sits behind both rows of minions and the strip between them.
  function playZone() {
    const top = table.querySelector('.hs-lane-enemy'), bottom = table.querySelector('.hs-lane-ally'), strip = table.querySelector('.hs-mid');
    if (!top || !bottom || !strip) return null;
    return {
      x: Math.round(top.offsetLeft), y: Math.round(top.offsetTop), w: Math.round(top.offsetWidth),
      h: Math.round(bottom.offsetTop + bottom.offsetHeight - top.offsetTop), mid: Math.round(strip.offsetTop + strip.offsetHeight / 2),
    };
  }

  function layout() {
    if (!table || !table.clientHeight) return;
    w = table.clientWidth;
    h = table.clientHeight;
    const zone = playZone();
    const scale = Math.min(window.devicePixelRatio || 1, 2, Math.sqrt(1_400_000 / (w * h)), 3200 / Math.max(w, h));
    const next = JSON.stringify([w, h, scale, zone, theme.field]);
    if (next === key) return;
    key = next;
    // The table itself is painted in chunky pixels; the light over it is not.
    const chunk = w < 640 ? 2 : 3;
    backdrop.width = Math.ceil(w / chunk);
    backdrop.height = Math.ceil(h / chunk);
    backdrop.style.width = `${backdrop.width * chunk}px`;
    backdrop.style.height = `${backdrop.height * chunk}px`;
    base.setTransform(1 / chunk, 0, 0, 1 / chunk, 0, 0);
    lights = paintBoard(base, w, h, zone, theme);
    dither(base, backdrop.width, backdrop.height);
    effects.width = Math.max(1, Math.round(w * scale));
    effects.height = Math.max(1, Math.round(h * scale));
    fx.setTransform(effects.width / w, 0, 0, effects.height / h, 0, 0);
    draw(performance.now());
  }

  function draw(now) {
    fx.clearRect(0, 0, w, h);
    paintAir(fx, w, h, theme, lights, now);
    bursts = bursts.filter(b => now - b.at < b.life);
    for (const b of bursts) {
      const age = now - b.at;
      if (age >= 0 && age < b.travel) paintTrail(fx, b, age / b.travel, w, h);
      else if (age >= b.travel) paintSparks(fx, b, (age - b.travel) / (b.life - b.travel), w, h);
    }
  }

  function wake() {
    if (table && visible && !document.hidden && !reduced.matches && !raf) raf = requestAnimationFrame(frame);
  }

  function frame(now) {
    raf = 0;
    if (!table || !visible || document.hidden || reduced.matches) return;
    // Gentle while idle, smooth while something is exploding.
    if (now - last >= (bursts.length ? 30 : 62)) {
      last = now;
      draw(now);
    }
    wake();
  }

  function motionChange() {
    if (reduced.matches) bursts = [];
    if (table) draw(0);
    wake();
  }

  // Breathe the pixel art, in the panel and in whatever is floating over the page.
  function breathe() {
    if (!table || !visible || document.hidden || reduced.matches) return;
    tick(table.closest('.kds-cards-panel') || table, document.querySelector('.hs-layer'));
  }

  function unmount() {
    resizeObs.disconnect();
    intersect.disconnect();
    cancelAnimationFrame(raf);
    clearInterval(idle);
    raf = 0;
    idle = 0;
    backdrop.remove();
    effects.remove();
    visible = false;
    table = null;
    bursts = [];
    motion.detach();
    document.removeEventListener('visibilitychange', wake);
    reduced.removeEventListener('change', motionChange);
  }

  // The map is walked, not played on: bring the chef's stop into view when it
  // moves, and leave the scrolling alone otherwise.
  function followChef() {
    const board = table.querySelector('.hs-map-board');
    if (!board || board.dataset.here === followed) return;
    followed = board.dataset.here;
    const body = table.closest('.kds-cards-body');
    const stop = board.querySelector('.hs-here') || board.querySelector('.hs-open');
    if (!body || !stop || body.scrollHeight <= body.clientHeight) return;
    const at = stop.getBoundingClientRect().top - body.getBoundingClientRect().top + body.scrollTop;
    body.scrollTop = followed.endsWith(':0') ? 0 : Math.max(0, at - body.clientHeight * .32);
  }

  function mount(element, phase, boss, act) {
    const panel = element.closest('.kds-cards-panel') || element.parentElement;
    if (table === element) { motion.attach(panel); dress(panel); return; }
    if (!table) {
      document.addEventListener('visibilitychange', wake);
      reduced.addEventListener('change', motionChange);
    }
    resizeObs.disconnect();
    intersect.disconnect();
    table = element;
    const scene = `${phase}:${boss || ''}:${act || ''}`;
    const body = element.closest('.kds-cards-body');
    // A new screen starts at its top.
    if (scene !== sceneKey) { bursts = []; sceneKey = scene; followed = ''; if (body) body.scrollTop = 0; }
    theme = themeFor(phase, boss, act);
    table.style.setProperty('--hs-accent', theme.accent);
    table.prepend(backdrop);
    table.append(effects);
    hydrate(table);
    motion.attach(panel);
    dress(panel);
    key = '';
    layout();
    resizeObs.observe(table);
    table.querySelectorAll('.hs-lane, .hs-mid, .hs-hand').forEach(el => resizeObs.observe(el));
    intersect.observe(table);
    visible = true;
    idle = idle || setInterval(breathe, IDLE_MS);
    followChef();
    wake();
  }

  function burst(anchor, kind, tint, delay = 0) {
    if (!table || reduced.matches) return;
    const a = anchor.getBoundingClientRect(), b = table.getBoundingClientRect();
    if (!b.width || !b.height) return;
    // Spells fly out from the chef.
    const origin = kind === 'cast' && !anchor.closest('[data-anchor="chef"]')
      ? table.querySelector('[data-anchor="chef"] .hs-portrait')?.getBoundingClientRect() : null;
    bursts.push({
      x: (a.left + a.width * .5 - b.left) / b.width,
      y: (a.top + a.height * .5 - b.top) / b.height,
      fromX: origin && (origin.left + origin.width * .5 - b.left) / b.width,
      fromY: origin && (origin.top + origin.height * .5 - b.top) / b.height,
      travel: origin ? 260 : 0, at: performance.now() + delay, life: (kind === 'dmg' ? 520 : 720) + (origin ? 260 : 0),
      size: kind === 'cast' ? 1.25 : 1, seed: ++burstSeed, tint: tint || FX_COLORS[kind] || theme.accent, kind,
    });
    if (bursts.length > 15) bursts.shift();
    wake();
  }

  return { views, mount, unmount, burst, capture: root => motion.capture(root), settle: state => motion.settle(state) };
}
