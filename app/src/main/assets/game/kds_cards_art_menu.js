// Pantry, accelerant and menu-item cards (see kds_cards.js).
import {
  N, INK, RAMP, E, R, P, L, U, Cut, And, turn, each, fill, solid, line, path, dots, stamp,
  gradient, glow, bloom, sparkle, motes, rays, bayer, mix, seeded,
  flame, leaf, steam, coin, cat, catHead,
} from './kds_cards_pix.js';

// --- Palettes of our own (edge, shadow, base, light, shine) ------------------------
const COPPER = ['#2e0e06', '#7e3412', '#c4682a', '#f2a25a', '#ffe4b8'];
const TERRA = ['#2c0e08', '#74281a', '#b44e2a', '#dc7a46', '#fcb67e'];
const SHRED = ['#4a3418', '#b0884a', '#ecd48c', '#fff0b4', '#ffffff'];
const BACON = ['#3a0810', '#8a1c22', '#c4403a', '#e8705a', '#ffb09a'];
const FAT = ['#a0603c', '#d8a07c', '#f6d4b0', '#fff0dc', '#ffffff'];
const GARLIC = ['#5c4a72', '#b8a8cc', '#f0e8ee', '#fffaf6', '#ffffff'];
const PORCELAIN = ['#2c2a52', '#7c80b4', '#cfd6ee', '#f2f6ff', '#ffffff'];
const WHITE_SAUCE = ['#a89478', '#e4d4b4', '#fff2cc', '#fffae6', '#ffffff'];

const arch = (x, y, w, h) => U(E(x + w / 2, y + w / 2, w / 2), R(x, y + w / 2, w, h - w / 2));

// --- Little shared props ------------------------------------------------------------
// The wooden shelf every pantry card stands on.
function shelf(g, y = 34) {
  solid(g, R(-2, y, 44, 40 - y + 2), RAMP.wood, { edge: false, spec: false, depth: 1 });
  line(g, 0, y, 39, y, RAMP.wood[4]);
  line(g, 0, y + 1, 39, y + 1, RAMP.wood[3]);
  for (const [x, yy, n] of [[3, y + 3, 8], [20, y + 4, 10], [30, y + 2, 7]]) line(g, x, yy, x + n, yy, RAMP.wood[1]);
}

function tomato(g, x, y, r = 4) {
  const ry = r * .88, top = Math.round(y - ry);
  solid(g, E(x, y, r, ry), RAMP.red, { depth: 1, spec: false });
  dots(g, RAMP.red[4], [x - r * .55, y - ry * .35], [x - r * .55, y - ry * .35 + 1]);
  dots(g, RAMP.leaf[3], [x - 1, top], [x, top], [x - 2, top + 1], [x + 1, top + 1]);
  dots(g, RAMP.leaf[2], [x - 1, top + 1], [x, top + 1], [x - 1, top - 1]);
}

function garlic(g, x, y, r = 4.4) {
  solid(g, U(E(x, y + 1, r, r * .86), P([x - 1.6, y - r * .5], [x + 1.6, y - r * .5], [x + .7, y - r - 3], [x - .7, y - r - 3])), GARLIC, { depth: 1, spec: false });
  for (const t of [-.5, 0, .5]) path(g, GARLIC[1], [x + t * r * .5, y - r * .5], [x + t * r * 1.3, y + 1], [x + t * r * .8, y + r * .8]);
  dots(g, GARLIC[4], [x - r * .5, y - 1], [x - r * .5, y]);
  dots(g, '#b89870', [x - 1, y + r * .8 + 1], [x, y + r * .8 + 1], [x + 1, y + r * .8 + 1]);
}

// Texture a heap of strands over an existing shape.
function shreds(g, shape, ramp, rand, n) {
  for (let i = 0; i < n; i += 1) {
    const x = shape.x0 + rand() * (shape.x1 - shape.x0), y = shape.y0 + rand() * (shape.y1 - shape.y0);
    const dx = rand() > .5 ? 1 : -1, c = ramp[[1, 3, 1, 4, 2, 3][i % 6]];
    for (let k = 0; k < 3; k += 1) if (shape.has(Math.round(x + dx * k) + .5, Math.round(y + (k >> 1)) + .5)) g.set(x + dx * k, y + (k >> 1), c);
  }
}

// A bowl seen from just above: body, rim and a dark inside. Fill the contents, then call lip().
function bowl(g, x, y, rx, ry, h, ramp, inner) {
  solid(g, Cut(E(x, y, rx, h), R(x - rx - 1, y - h - 1, rx * 2 + 2, h + 1)), ramp, { depth: 2, spec: false });
  solid(g, E(x, y, rx + .4, ry), ramp, { depth: 1, spec: false, edge: false });
  fill(g, E(x, y + .3, rx - 1.6, ry - 1), inner);
}
function lip(g, x, y, rx, ry, color, shade) {
  for (let a = 0; a <= Math.PI; a += .07) {
    g.set(x + Math.cos(a) * (rx + .2), y + Math.sin(a) * (ry + .2), color);
    if (shade) g.set(x + Math.cos(a) * (rx + .2), y + Math.sin(a) * (ry + .2) + 1, shade);
  }
}

// Round a drawn solid into a cylinder: lit left, turning to shade on the right.
function cyl(g, shape, x0, x1, ramp, lit = 3.4) {
  each(g, shape, (x, y) => {
    if (!g.get(x, y)) return;
    const t = (x + .5 - x0) / (x1 - x0);
    const v = t < .1 ? 4 : lit - (t - .1) * 3.1, fr = v - Math.floor(v);
    const up = Math.max(0, Math.min(1, (fr - .35) / .3)) > bayer(x, y) ? 1 : 0;
    g.set(x, y, ramp[Math.max(1, Math.min(4, Math.floor(v) + up))]);
  });
}

// A ribbon of smoke, wavering and widening as it climbs, breaking up at the top.
function smoke(g, x0, f, ph, y0 = 8, y1 = 34) {
  for (let y = y1; y >= y0; y -= 1) {
    const t = (y - y0) / (y1 - y0), x = Math.round(x0 + Math.sin(y / 3.2 + ph + f * 1.2) * (1.3 + (1 - t) * 1.5)), a = .3 + t * .9;
    if (bayer(x, y) < a) g.set(x, y, t > .5 ? '#a89cc4' : '#d4cce6');
    if (bayer(x + 1, y + 1) < a) g.set(x + 1, y, t > .5 ? '#cfc6e0' : '#ece6f6');
  }
}

const OVEN_TAN = ['#2c1c14', '#6c4c3c', '#a88060', '#d4ac84', '#f4d8b0'];
const SAUSAGE = ['#240c06', '#5a2814', '#8a4426', '#b8683c', '#e0a070'];
const PORK = ['#3a1408', '#7a3418', '#a85a2c', '#d08848', '#f0c080'];
const GRAVY = ['#6c5030', '#b89868', '#e4cc9c', '#f8e8c4', '#fffbe8'];
const SLATE = ['#08120e', '#14281f', '#1e3a2e', '#2c5444', '#3f7060'];
const FETA = ['#5c5470', '#9c96b2', '#e0dcea', '#f8f6fc', '#ffffff'];
const PEPPER = ['#2c3a08', '#6c8a1c', '#a8c440', '#d8e872', '#f6ffb4'];
const CURD = ['#7a7cae', '#a6a8d0', '#ecf0fa', '#fffdf6', '#ffffff'];
const OLIVE = ['#0a0a10', '#2c2034', '#4a3a58', '#78668c', '#b4a4c8'];

// A pepperoni cup: curled rim, shaded dish, a bead of grease.
function pep(g, x, y, r = 3) {
  solid(g, E(x, y, r, r * .74), RAMP.red, { depth: 1, spec: false });
  fill(g, E(x + .3, y + .3, r * .64, r * .44), RAMP.red[1]);
  dots(g, RAMP.red[4], [x - r * .45, y - r * .4], [x + r * .35, y + r * .3]);
  dots(g, RAMP.red[0], [x + r * .5, y - r * .1]);
}

// Wisps of steam rising from (x, y).
function vapor(g, x, y, f, n = 3) {
  for (let i = 0; i < n; i += 1) {
    const x0 = x + (i - (n - 1) / 2) * 6.4;
    for (let k = 0; k < 12; k += 1) {
      if (k > 7 && k % 2) continue;
      const xx = Math.round(x0 + Math.sin(k / 3 + i * 1.9 + f * 1.4) * 1.3);
      g.set(xx, y - k - (i % 2) * 2, k < 4 ? '#fff6ec' : '#efe4ec');
      if (k > 1 && k < 9) g.set(xx + 1, y - k - (i % 2) * 2, '#cfc4dc');
    }
  }
}

// A glass jar with a steel lid.
function jar(g, x, y, w, h, ramp, label) {
  solid(g, R(x, y, w, h), ramp, { depth: 2, spec: false });
  solid(g, R(x + 1, y - 2, w - 2, 3), RAMP.steel, { depth: 1, spec: false });
  line(g, x + 1, y + 2, x + 1, y + h - 3, ramp[4]);
  if (label) {
    fill(g, R(x + 2, y + Math.round(h * .45), w - 4, Math.max(2, Math.round(h * .3))), RAMP.cream[3]);
    dots(g, label, [x + 3, y + Math.round(h * .45) + 1], [x + 4, y + Math.round(h * .45) + 1]);
  }
}

// A cheese slice with a lightly browned face, tip toward +y at angle 0.
function cheeseSlice(g, cx, cy, size, angle = 0) {
  const k = size / 10;
  solid(g, P(...turn(cx, cy, angle, [[-6 * k, -5 * k], [6 * k, -5 * k], [0, 8 * k]])), RAMP.cheese);
  solid(g, L(Math.max(1.8, 3 * k), ...turn(cx, cy, angle, [[-6 * k, -5.4 * k], [0, -7 * k], [6 * k, -5.4 * k]])), RAMP.crust);
  for (const [x, y] of turn(cx, cy, angle, [[-2.2 * k, -1.4 * k], [2.4 * k, -2.6 * k], [.4 * k, 2.6 * k]])) solid(g, E(x, y, Math.max(1, 1.2 * k), Math.max(.8, 1 * k)), RAMP.crust, { edge: false, spec: false, depth: 1 });
}

export const MENU_ART = {
  pantry_red: ['marinara', (p, f, rand) => {
    const s = p.s;
    bloom(p, 14, 24, 15, '#ff7a1e');
    shelf(s);
    // The steel stock pot, ears on either side.
    for (const [x0, x1] of [[2, -.5], [25, 27.5]]) solid(s, L(2.2, [x0, 21], [x1, 22], [x1, 27], [x0, 28]), RAMP.steel, { depth: 1, spec: false });
    const body = P([2, 17], [25, 17], [24, 34], [3, 34]);
    solid(s, body, RAMP.steel, { depth: 3, spec: false });
    cyl(s, body, 2, 25, RAMP.steel);
    line(s, 3, 28, 24, 28, RAMP.steel[1]);
    line(s, 3, 29, 23, 29, RAMP.steel[3]);
    solid(s, E(13.5, 17, 12, 3.4), RAMP.steel, { depth: 1, spec: false });
    gradient(s, E(13.5, 17.4, 10, 2.3), [RAMP.sauce[3], RAMP.sauce[2], RAMP.sauce[1]], (x, y) => (x - 3.5) / 22 + (y - 15) / 7);
    for (const [x, y] of [[8 + f, 17], [16 - f, 18], [20, 16 + f]]) dots(s, RAMP.sauce[4], [x, y]), dots(s, RAMP.sauce[3], [x + 1, y]);
    // The ladle lifted over it, a thread of sauce running back down.
    solid(s, L(2, [20, 7], [27, 5], [35, 1.6]), RAMP.steel, { depth: 1, spec: false });
    dots(s, RAMP.steel[3], [36, 1], [37, 2]);
    solid(s, E(17, 8, 4.4, 2.9), RAMP.steel, { depth: 1, spec: false });
    fill(s, E(17, 8.2, 3.2, 1.8), RAMP.sauce[2]);
    dots(s, RAMP.sauce[4], [15, 7], [16, 7]);
    line(s, 17, 11, 17, 13 + f, RAMP.sauce[2]);
    dots(s, RAMP.sauce[3], [17, 14 + f]);
    tomato(s, 30, 30, 4.8);
    tomato(s, 35.5, 33.5, 3.6);
    steam(p.front, 5, 12, f);
    motes(p, p.front, rand, 7, ['#ffd45a', '#ff7a1e'], [3, 3, 37, 26], f);
  }],

  pantry_white: ['mozzarella', (p, f, rand) => {
    const s = p.s;
    shelf(s);
    // The box grater stands behind, the wedge in front of it.
    solid(s, L(1.8, [26, 12.5], [26.5, 8], [32, 8], [32.5, 12.5]), RAMP.steel, { depth: 1, spec: false });
    solid(s, P([24, 12], [34, 12], [37, 33], [21, 33]), RAMP.steel, { depth: 2, spec: false });
    for (let r = 0, y = 15; y < 31; r += 1, y += 3) for (let x = 25 + (r % 2) * 2 - r * .5; x < 34 + r * .6; x += 4) dots(s, RAMP.steel[0], [x, y]), dots(s, RAMP.steel[4], [x + 1, y]);
    // Cobalt bowl heaped with shreds.
    bowl(s, 12, 27, 11.6, 2.8, 7, RAMP.royal, '#1c2468');
    const heap = P([3.4, 29], [4.6, 24], [8, 19.4], [12, 15.6], [16, 19.4], [19.4, 24], [20.6, 29]);
    solid(s, heap, SHRED, { depth: 3, spec: false });
    shreds(s, heap, SHRED, rand, 120);
    lip(s, 12, 27, 11.6, 2.8, RAMP.royal[3], RAMP.royal[2]);
    for (let a = .15; a < Math.PI - .1; a += .2) s.set(12 + Math.cos(a) * 9.8, 30.2 + Math.sin(a) * 1.8, '#eef4ff');
    // Cheddar wedge with holes.
    solid(s, P([22, 34], [22, 27], [38, 34]), RAMP.cheese, { depth: 2, spec: false });
    solid(s, P([22, 27], [26, 24.6], [38.4, 33.4], [38, 34]), RAMP.cheese, { depth: 1, spec: false, edge: false });
    line(s, 23, 27, 26, 25, RAMP.cheese[4]);
    for (const [x, y] of [[25, 30], [29, 32], [24, 33]]) fill(s, R(x, y, 2, 2), RAMP.cheese[1]);
    sparkle(p, p.front, 6, 10 - f, 2, '#ffffff');
    sparkle(p, p.front, 34, 19 + f, 1, '#ffffff');
    motes(p, p.front, rand, 6, ['#ff9a2a', '#ffd45a'], [3, 3, 37, 20], f);
  }],

  pantry_green: ['basil', (p, f, rand) => {
    const s = p.s;
    bloom(p, 20, 24, 13, '#ffb43c');
    shelf(s);
    // Terracotta pot, the bunch fanning out of it on stems.
    const pot = P([11, 25], [29, 25], [26.5, 34], [13.5, 34]);
    solid(s, pot, TERRA, { depth: 2, spec: false });
    cyl(s, pot, 11, 29, TERRA, 3);
    const sway = f ? .1 : 0;
    const stems = [
      [-2.75, 13, RAMP.emerald, 15], [-.4, 13, RAMP.emerald, 25],
      [-2.4, 14, RAMP.leaf, 17], [-.75, 14, RAMP.leaf, 23],
      [-2.0, 15, RAMP.emerald, 18], [-1.12, 15, RAMP.emerald, 22],
      [-1.57, 16, RAMP.leaf, 20], [-2.15, 10, RAMP.leaf, 19], [-.95, 10, RAMP.leaf, 21],
    ];
    for (const [a, len, ramp, bx] of stems) {
      const top = Math.abs(a + 1.57) < .6, ang = a + (top ? sway : 0);
      line(s, bx, 24, bx + Math.cos(ang) * len * .35, 24 + Math.sin(ang) * len * .35, RAMP.leaf[1]);
      leaf(s, bx + Math.cos(ang) * len * .3, 24 + Math.sin(ang) * len * .3, len * .78, ang, ramp);
    }
    solid(s, R(9, 22, 22, 4), TERRA, { depth: 1, spec: false });
    line(s, 10, 22, 30, 22, TERRA[4]);
    dots(s, TERRA[1], [14, 29], [14, 30], [22, 31], [23, 31], [18, 32]);
    tomato(s, 5.5, 31, 3.8);
    tomato(s, 34, 30, 4.8);
    leaf(s, 27, 35, 6, -.4);
    sparkle(p, p.front, 31, 11 + f, 2, '#caff7a');
    motes(p, p.front, rand, 8, ['#e4ff7a', '#ffd45a'], [3, 3, 37, 24], f);
  }],

  pantry_black: ['truffle', (p, f, rand) => {
    const s = p.s;
    shelf(s);
    bloom(p, 20, 35, 9, '#ff7a1e');
    // Iron rail with a hook for each strip.
    solid(s, R(-1, 1, 42, 4), RAMP.iron, { depth: 1, spec: false });
    for (const [cx, len] of [[8, 22], [20, 25], [32, 20]]) {
      path(s, RAMP.iron[3], [cx, 5], [cx, 8], [cx + 1, 9], [cx, 10]);
      const wave = y => Math.round(Math.sin((y - 7) / 3.1 + f * .9 + cx) * 1.3);
      const pts = [];
      for (let y = 9; y <= 9 + len; y += 2) pts.push([cx - 3.4 + wave(y), y]);
      for (let y = 9 + len; y >= 9; y -= 2) pts.push([cx + 3.4 + wave(y + 1), y]);
      const strip = P(...pts);
      solid(s, strip, BACON, { depth: 1, spec: false });
      each(s, strip, (x, y) => {
        const u = x - cx - wave(y) + Math.sin(y / 2.6 + cx) * .6;
        const fat = u < -2.2 || (u > -.9 && u < .1) || u > 1.8;
        if (fat) s.set(x, y, !strip.has(x + 1.5, y + .5) ? FAT[1] : FAT[2]);
        else s.set(x, y, !strip.has(x + 1.5, y + .5) ? BACON[1] : u < -1 ? BACON[3] : BACON[2]);
      });
    }
    // An iron brazier of embers under the strips.
    solid(s, Cut(E(20, 33, 14, 5), R(0, 28, 40, 5)), RAMP.iron, { depth: 2, spec: false });
    for (let x = 8; x < 33; x += 2) dots(s, (x + f) % 4 ? RAMP.fire[2] : RAMP.fire[4], [x, 32], [x + 1, 33]);
    dots(s, RAMP.fire[3], [13, 31], [19 + f, 31], [26, 31], [22, 30]);
    smoke(p.front, 14, f, 0, 5, 31);
    smoke(p.front, 26, f, 2.3, 8, 31);

    motes(p, p.front, rand, 6, ['#ffb45a', '#ff7a1e'], [6, 20, 34, 31], f);
  }],

  pantry_blue: ['oven', (p, f, rand) => {
    const s = p.s;
    shelf(s);
    // A porcelain pitcher: handle, spout, a cobalt band, cream brimming over the lip.
    solid(s, L(2.8, [20, 17], [26, 17], [27, 24], [21, 28]), PORCELAIN, { depth: 1, spec: false });
    const jug = P([7, 34], [5, 28], [6, 22], [9, 17], [10, 14], [19, 14], [20, 17], [23, 22], [24, 28], [22, 34]);
    solid(s, jug, PORCELAIN, { depth: 3, spec: false });
    solid(s, P([10, 14], [5.5, 12.5], [9, 17]), PORCELAIN, { depth: 1, spec: false });
    cyl(s, jug, 5, 24, PORCELAIN);
    each(s, R(4, 24, 22, 3), (x, y) => { if (s.get(x, y)) s.set(x, y, y === 24 ? RAMP.royal[3] : y === 25 ? RAMP.royal[2] : RAMP.royal[1]); });
    dots(s, PORCELAIN[4], [8, 20], [8, 21], [8, 29], [8, 30]);
    solid(s, E(14.5, 14, 5.2, 1.9), WHITE_SAUCE, { depth: 1, spec: false });
    fill(s, P([10.5, 14], [13.5, 14], [13, 21], [11.5, 23], [10.5, 19]), WHITE_SAUCE[2]);
    dots(s, WHITE_SAUCE[4], [11, 15], [11, 16]);
    // A wooden spoon tilts a ribbon of cream into it.
    solid(s, L(1.8, [37, 1.5], [24, 6]), RAMP.wood, { depth: 1, spec: false });
    solid(s, E(21.5, 7, 3.6, 2), RAMP.wood, { depth: 1, spec: false });
    fill(s, E(21.2, 6.8, 2.6, 1.2), WHITE_SAUCE[3]);
    path(s, WHITE_SAUCE[3], [19, 8], [18 - f, 10], [17, 11], [17, 13]);
    // Garlic bulbs in front, a loose clove.
    garlic(s, 31, 29.5, 4.8);
    garlic(s, 24.5, 32, 3.6);
    solid(s, P([35, 34], [36, 31], [38, 34]), GARLIC, { depth: 1, spec: false });
    sparkle(p, p.front, 5, 7 + f, 2, '#e4faff');
    motes(p, p.front, rand, 7, ['#ffffff', '#ffd45a'], [3, 3, 37, 24], f);
  }],
  preheat: ['marinara', (p, f, rand) => {
    const s = p.s;
    glow(p, p.back, 20, 32, 20, '#ff6a14', .8);
    // A stone dome, bricks coursed in rows, the mouth thrown wide open.
    const dome = U(Cut(E(20, 28, 18.8, 19), R(0, 28, 40, 21)), R(1.2, 28, 37.6, 12));
    solid(s, dome, OVEN_TAN, { depth: 3, spec: false });
    each(s, dome, (x, y) => {
      const row = Math.floor(y / 4);
      if (y % 4 === 3 || (x + (row % 2) * 4) % 8 === 7) s.set(x, y, mix(s.get(x, y), OVEN_TAN[0], .5));
    });
    const mouth = arch(11, 21, 18, 19);
    fill(s, Cut(arch(9, 19, 22, 21), mouth), '#2a100c');
    path(s, OVEN_TAN[3], [9, 27], [10, 23], [14, 20], [20, 19], [26, 20], [30, 23], [31, 27]);
    gradient(s, mouth, ['#fff6b0', '#ffcf3a', '#ff8a1e', '#d4380c', '#6a0c08'], (x, y) => Math.hypot(x - 20, (y - 39) * .9) / 19);
    flame(p, s, 14, 39, 7, 12, f);
    flame(p, s, 20, 39, 9, 17, 1 - f);
    flame(p, s, 26, 39, 7, 11, f);
    // The gauge above the door, needle pegged in the red.
    solid(s, E(20, 12.5, 5.6), RAMP.gold, { depth: 1 });
    fill(s, E(20, 12.5, 4.1), '#fff4d8');
    for (const a of [-3.1, -2.6, -2.1, -1.65]) dots(s, INK, [20 + Math.cos(a) * 3.3, 12.5 + Math.sin(a) * 3.3]);
    for (let a = -1.35; a <= .5; a += .27) dots(s, '#e0301c', [20 + Math.cos(a) * 3.3, 12.5 + Math.sin(a) * 3.3]);
    line(s, 20, 12.5, 23, 11 + f, INK);
    dots(s, RAMP.gold[2], [20, 12], [20, 13]);
    // Flames licking out over the stone, sparks rising.
    flame(p, p.front, 9, 36, 5, 15, f, -1);
    flame(p, p.front, 31, 36, 5, 13, 1 - f, 1);
    bloom(p, 20, 32, 11, '#ff7a14');
    motes(p, p.front, rand, 12, ['#ffe27a', '#ff7a20', '#ffffff'], [3, 2, 37, 24], f);
  }],

  second_oven: ['iron', (p, f, rand) => {
    const s = p.s;
    glow(p, p.back, 20, 28, 20, '#ff7a14', .6);
    // Two cast-iron ovens, each with its own fire behind a riveted arch door.
    for (const [x, y, w, d, stack, ph] of [[1.5, 8, 17, 8, 3.5, 0], [21.5, 13, 17, 6, 30, 1]]) {
      const cx = x + w / 2, h = 38 - y;
      solid(s, R(cx - 2.6, y - 7, 5.2, 9), RAMP.iron, { depth: 1, spec: false });
      solid(s, R(cx - 3.8, y - 8, 7.6, 2.4), RAMP.iron, { depth: 1, spec: false });
      for (const dx of [-1, 1]) solid(s, R(cx + dx * (w / 2 - 2) - 2, 37, 4, 3), RAMP.iron, { depth: 1, spec: false });
      const body = arch(x, y, w, h);
      solid(s, body, RAMP.iron, { depth: 3, spec: false });
      cyl(s, body, x, x + w, RAMP.iron, 3.2);
      const door = arch(x + 3.2, y + 7, w - 6.4, h - 11);
      fill(s, Cut(arch(x + 2, y + 5.8, w - 4, h - 8.8), door), RAMP.black[1]);
      gradient(s, door, ph ? ['#ffffff', '#fff0a0', '#ffc02a', '#ff7a14', '#8c260c'] : ['#fff0a0', '#ffc02a', '#ff7a14', '#c4260c', '#4c0808'], (px, py) => Math.hypot(px - cx, (py - 36) * .9) / (w * .8));
      flame(p, s, cx - 2.6, 37, 5, 8 + d * .5, (f + ph) % 2);
      flame(p, s, cx + 2.4, 37, 5, 6 + d * .5, 1 - (f + ph) % 2);
      solid(s, R(cx - 2.4, y + 3, 4.8, 2), RAMP.gold, { depth: 1, spec: false });
      solid(s, R(x + w - 6.4, y + 17, 5.4, 2), RAMP.gold, { depth: 1, spec: false });
      dots(s, RAMP.gold[4], [x + w - 6, y + 17]);
      const ring = (w - 4) / 2, rc = y + 5.8 + ring;
      for (const a of [-2.9, -2.4, -1.9, -1.2, -.7, -.2]) dots(s, RAMP.iron[4], [cx + Math.cos(a) * (ring + .6), rc + Math.sin(a) * (ring + .6)]);
      for (const ry of [rc + 4, rc + 9, rc + 14]) dots(s, RAMP.iron[4], [x + 1.5, ry], [x + w - 2.5, ry]);
      bloom(p, cx, 31, 7, '#ff7a14');
      motes(p, p.front, seeded('smoke' + stack), 4, ['#ffe27a', '#ff8a2a'], [cx - 3, y - 14, cx + 3, y - 8], f);
    }
    sparkle(p, p.front, 20, 12 + f, 2, '#ffd84a');
    motes(p, p.front, rand, 8, ['#ffe27a', '#ff7a20'], [3, 4, 37, 30], f);
  }],

  pantry_run: ['basil', (p, f, rand) => {
    const s = p.s;
    // The pantry: two planks, jars and tins, one slot already empty.
    solid(s, R(-2, 17, 44, 3), RAMP.wood, { depth: 1, spec: false });
    solid(s, R(-2, 35, 44, 6), RAMP.wood, { depth: 1, spec: false });
    line(s, 0, 17, 39, 17, RAMP.wood[4]);
    line(s, 0, 35, 39, 35, RAMP.wood[4]);
    jar(s, 3, 7, 8, 10, RAMP.red, RAMP.red[1]);
    jar(s, 13, 5, 7, 12, RAMP.leaf, RAMP.leaf[1]);
    jar(s, 24, 8, 9, 9, RAMP.cheese, RAMP.cheese[1]);
    jar(s, 34, 10, 7, 7, RAMP.violet, null);
    jar(s, 2, 25, 9, 10, RAMP.violet, RAMP.violet[1]);
    jar(s, 12, 28, 6, 7, RAMP.red, null);
    // The jar in the air, a paw closed round its lid.
    const lift = f ? 1 : 0;
    jar(s, 16 - lift, 21 - lift, 9, 11, RAMP.gold, RAMP.gold[1]);
    fill(s, E(21.5, 35.5, 5, 1), RAMP.wood[1]);
    solid(s, L(7, [41, 27 - lift], [34, 25 - lift], [29, 24 - lift]), RAMP.orange, { depth: 2, spec: false });
    for (const [x, y] of [[36, 26], [38, 27], [33, 23]]) dots(s, '#9c3410', [x - lift, y - lift], [x + 1 - lift, y - lift]);
    solid(s, E(26 - lift, 23 - lift, 5.4, 4.4), RAMP.orange, { depth: 1 });
    for (const dy of [-2.4, 0, 2.4]) solid(s, E(21.4 - lift, 23 - lift + dy, 1.9, 1.5), RAMP.orange, { depth: 1, spec: false });
    for (const dy of [-1, 1.5]) dots(s, '#fffaf0', [19.6 - lift, 21.6 - lift + dy * 1.3]);
    // Speed lines trailing the grab.
    line(p.front, 31 + f, 18, 39, 18, '#e4ff9a');
    line(p.front, 29 + f * 2, 31, 38, 31, '#e4ff9a');
    line(p.front, 35, 34 - f, 39, 34 - f, '#ffffff');
    sparkle(p, p.front, 20, 17 - f, 1, '#ffffff');
    motes(p, p.front, rand, 5, ['#fff6a0'], [3, 3, 37, 16], f);
  }],

  classic_pepperoni: ['marinara', (p, f, rand) => {
    const s = p.s;
    cat(p, f, { coat: 'orange', mood: 'happy', y: -4, x: 20, tail: false, whiskers: false });
    // The whole pie in front of him, paws propped on the rim.
    solid(s, E(20, 33, 19.4, 9.6), RAMP.crust, { depth: 2 });
    solid(s, E(20, 32.6, 16.8, 7.6), RAMP.cheese, { depth: 2, edge: false, spec: false });
    for (const dx of [-1, 1]) solid(s, E(20 + dx * 10.6, 25 + (dx > 0 ? f : 0), 3.6, 3), RAMP.orange, { depth: 1, spec: false });
    for (const [x, y, r] of [[9, 33, 3.2], [15, 29, 3.4], [22, 31.6, 3.6], [29, 29, 3.4], [32, 34, 3], [14, 36, 3.2], [24, 36.6, 3.2], [19, 26.4, 2.6]]) pep(s, x, y, r);
    for (const [x, y] of [[17, 33], [27, 32], [11, 30]]) dots(s, RAMP.cheese[4], [x, y], [x + 1, y]);
    for (const [x, y] of [[16, 28], [30, 28], [23, 30.4]]) p.front.set(x, y, '#ffffff');
    sparkle(p, p.front, 6, 8 + f, 2, '#ffe9a8');
    motes(p, p.front, rand, 5, ['#ffd45a', '#ff7a1e'], [3, 3, 37, 20], f);
  }],

  daily_special: ['iron', (p, f, rand) => {
    const s = p.s;
    glow(p, p.back, 20, 18, 17, '#ffd878', .35);
    // Easel legs, then the framed slate.
    solid(s, L(2.4, [11, 28], [5, 38]), RAMP.wood, { depth: 1, spec: false });
    solid(s, L(2.4, [29, 28], [35, 38]), RAMP.wood, { depth: 1, spec: false });
    solid(s, R(5, 2, 30, 28), RAMP.wood, { depth: 2, spec: false });
    solid(s, R(8, 5, 24, 22), SLATE, { depth: 2, edge: false, spec: false });
    for (const [x, y] of [[10, 8], [27, 24], [12, 23], [26, 9]]) dots(s, SLATE[3], [x, y], [x + 1, y]);
    // Chalk pizza: a crust ring, double pepperoni, ricotta dollops, a pesto swirl.
    fill(s, Cut(E(20, 14.4, 9, 7.6), E(20, 14.4, 7.6, 6.2)), '#f6f4ea');
    for (const [x, y] of [[16.4, 12.6], [22.8, 13.6]]) {
      fill(s, Cut(E(x, y, 2.6, 2.2), E(x, y, 1.4, 1.1)), '#f27a68');
      fill(s, E(x, y, 1.2, 1), '#f27a68');
    }
    for (const [x, y] of [[19.6, 17.4], [24, 17], [15.4, 16.8]]) fill(s, E(x, y, 1.5, 1.2), '#ffffff');
    path(s, '#7adc6a', [18, 10.2], [20, 9.6], [22, 10.4], [21, 11.6], [19.6, 11.4]);
    path(s, '#ffe27a', [11, 24], [14, 25], [17, 24], [20, 25], [23, 24], [26, 25], [29, 24]);
    dots(s, '#f6f4ea', [10, 7], [30, 7], [30, 25 - f]);
    // The rosette: a red ribbon and a gold star.
    solid(s, P([27, 8], [31, 8], [29, 17], [33, 17], [30, 13]), RAMP.red, { depth: 1, spec: false });
    solid(s, P([30, 8], [34, 8], [36.6, 17], [33, 14.4]), RAMP.red, { depth: 1, spec: false });
    solid(s, E(31.4, 6.4, 5.2), RAMP.red, { depth: 1, spec: false });
    solid(s, P([31.4, 2.6], [32.6, 5.2], [35.4, 5.4], [33.2, 7.2], [34, 10], [31.4, 8.4], [28.8, 10], [29.6, 7.2], [27.4, 5.4], [30.2, 5.2]), RAMP.gold, { depth: 1, spec: false });
    sparkle(p, p.front, 5, 5 + f, 2, '#fff6cc');
    sparkle(p, p.front, 36, 24 - f, 2, '#fff6cc');
    sparkle(p, p.front, 4, 26 + f, 1, '#ffffff');
    motes(p, p.front, rand, 6, ['#fff6a0', '#ffd45a'], [3, 3, 37, 34], f);
  }],

  build_your_own: ['iron', (p, f, rand) => {
    const s = p.s;
    // A bare round, sauced and waiting.
    solid(s, E(20, 32.4, 17.6, 7.4), RAMP.dough, { depth: 2 });
    solid(s, E(20, 32.2, 14.8, 5.4), RAMP.sauce, { depth: 2, edge: false, spec: false });
    for (const [x, y] of [[11, 32], [22, 30], [29, 33], [16, 35], [8, 31.4]]) dots(s, RAMP.sauce[3], [x, y], [x + 1, y]);
    line(s, 6, 35, 9, 37, RAMP.dough[4]);
    const topping = (g, kind, x, y, r = 2) => {
      if (kind === 'pep') pep(g, x, y, r + .8);
      else if (kind === 'olive') {
        solid(g, E(x, y, r, r * .85), OLIVE, { depth: 1, spec: false });
        dots(g, RAMP.cheese[3], [x, y]);
      } else if (kind === 'pepper') {
        solid(g, E(x, y, r + .4, r), RAMP.leaf, { depth: 1, spec: false });
        dots(g, RAMP.leaf[0], [x, y], [x + 1, y]);
      } else {
        solid(g, Cut(E(x, y, r + .6, r), R(x - r - 1, y + r * .3, r * 2 + 2, r)), RAMP.dough, { depth: 1, spec: false });
        fill(g, R(x - .6, y + r * .3, 1.6, r * .9), RAMP.cream[3]);
        dots(g, RAMP.dough[1], [x - 1, y - 1], [x + 1, y]);
      }
    };
    const BOWLS = [[5.4, 'pep'], [14.9, 'olive'], [24.7, 'pepper'], [34.5, 'mush']];
    for (const [x, kind] of BOWLS) {
      bowl(s, x, 11.4, 4.2, 1.6, 5, RAMP.steel, '#202838');
      for (const [dx, dy] of [[-2.2, -.8], [2.2, -.6], [0, -2.4]]) topping(s, kind, x + dx, 10.2 + dy, 2);
      lip(s, x, 11.4, 4.2, 1.6, RAMP.steel[3], RAMP.steel[2]);
    }
    // Toppings in flight, one frame later a little nearer the pie.
    const fly = (kind, a, b, lag) => {
      const t = (f ? .6 : .34) + lag, x = a[0] + (b[0] - a[0]) * t, y = a[1] + (b[1] - a[1]) * t - Math.sin(t * Math.PI) * 3;
      path(p.front, '#d8e8ff', [x - (b[0] - a[0]) * .2, y - (b[1] - a[1]) * .2 - 2], [x - (b[0] - a[0]) * .08, y - (b[1] - a[1]) * .08 - .6]);
      topping(s, kind, x, y, 2.4);
    };
    fly('pep', [5.6, 12], [12, 32], 0);
    fly('olive', [15.4, 12], [20, 33], .04);
    fly('pepper', [24.8, 12], [27, 31], -.04);
    fly('mush', [34.4, 12], [32, 33], .02);
    // A few already landed.
    pep(s, 10.4, 33.6, 3);
    topping(s, 'olive', 24.4, 34.6, 2);
    topping(s, 'pepper', 30, 31, 2);
    sparkle(p, p.front, 20, 21 - f, 1, '#fff6cc');
    sparkle(p, p.front, 37, 24 + f, 1, '#fff6cc');
    motes(p, p.front, rand, 6, ['#fff6a0', '#ff9a4a'], [3, 15, 37, 38], f);
  }],

  house_salad: ['basil', (p, f, rand) => {
    const s = p.s;
    // A big wooden bowl, heaped with chopped romaine.
    bowl(s, 20, 28, 16, 3.6, 8, RAMP.wood, '#2a0f06');
    const heap = Cut(E(20, 29, 15.6, 20), R(0, 29, 40, 16));
    solid(s, heap, RAMP.emerald, { depth: 3, spec: false });
    for (const [x, y, a, len, ramp] of [
      [14, 17, -1.9, 9, RAMP.emerald], [20, 14, -1.57, 10, RAMP.leaf], [26, 17, -1.2, 9, RAMP.emerald], [9, 21, -2.5, 8, RAMP.leaf], [31, 21, -.6, 8, RAMP.leaf],
      [13, 23, -2.2, 8, RAMP.olive], [20, 20, -1.7, 9, RAMP.olive], [27, 23, -1.0, 8, RAMP.olive], [7, 26, -2.8, 7, RAMP.emerald], [33, 26, -.3, 7, RAMP.emerald],
      [16, 26, -2.4, 7, RAMP.leaf], [24, 27, -.8, 7, RAMP.leaf]]) leaf(s, x, y, len + (f && x > 20 ? .6 : 0), a, ramp);
    // Tomato wedges, onion rings, carrot coins and cucumber rounds, scattered on top.
    for (const [x, y, a] of [[12.4, 20.4, -.5], [28, 18.6, .5], [21, 25.6, 0]]) {
      solid(s, P(...turn(x, y, a, [[-3.6, 0], [0, -2.8], [3.6, 0], [0, 1.9]])), RAMP.red, { depth: 1, spec: false });
      dots(s, RAMP.red[4], [x - 1.6, y - 1]);
    }
    for (const [x, y] of [[18, 17.6], [26, 24]]) fill(s, Cut(E(x, y, 3, 2.4), E(x, y, 1.5, 1.1)), '#d85a9c');
    for (const [x, y] of [[9.6, 25], [22.6, 15.6], [31, 24.4]]) {
      solid(s, E(x, y, 2.6, 2), RAMP.orange, { depth: 1, spec: false });
      dots(s, RAMP.orange[4], [x - 1, y - 1]);
      dots(s, RAMP.orange[1], [x + 1, y]);
    }
    for (const [x, y] of [[15.4, 25.4], [29, 28.4], [19, 21.4]]) {
      solid(s, E(x, y, 2.7, 2.1), RAMP.olive, { depth: 1, spec: false });
      fill(s, E(x, y, 1.6, 1.2), '#e8f6b0');
      dots(s, RAMP.olive[1], [x, y]);
    }
    lip(s, 20, 28, 16, 3.6, RAMP.wood[4], RAMP.wood[3]);
    // A ribbon of dressing and the drop that fell from it.
    path(s, '#fffbe8', [10, 22.6], [14, 21.4], [18, 23], [22, 21.4], [26, 23], [30, 21.6]);
    dots(s, '#ffffff', [14, 21], [22, 21]);
    solid(s, P([34, 4 + f], [36, 8 + f], [34, 10.4 + f], [32, 8 + f]), RAMP.frost, { depth: 1, spec: false });
    dots(s, '#ffffff', [33, 7 + f]);
    sparkle(p, p.front, 5, 10 + f, 2, '#e4ff9a');
    sparkle(p, p.front, 35, 15 - f, 1, '#ffffff');
    motes(p, p.front, rand, 6, ['#e4ff7a', '#ffffff'], [3, 3, 37, 16], f);
  }],

  curdle: ['oven', (p, f, rand) => {
    const s = p.s;
    glow(p, p.back, 20, 18, 16, '#c8f0ff', .45);
    // The stop: a raised paw, pads to the front.
    const fur = RAMP.orange;
    solid(s, U(E(20, 15.4, 7.8, 7.2), R(13, 15, 14, 12)), fur, { depth: 2 });
    for (const [x, y, r] of [[11.6, 8.4, 2.9], [16.6, 4.4, 2.9], [23.4, 4.4, 2.9], [28.4, 8.4, 2.9]]) {
      solid(s, E(x, y, r, r + .8), fur, { depth: 1, spec: false });
      solid(s, E(x, y + .6, 1.4, 1.5), RAMP.pink, { depth: 1, spec: false, edge: false });
    }
    solid(s, U(E(20, 17.4, 4, 3.2), E(20, 15, 3, 2)), RAMP.pink, { depth: 1, spec: false, edge: false });
    dots(s, RAMP.pink[4], [18.6, 15.8]);
    path(s, RAMP.orange[1], [13, 11.6], [14.6, 9.6]);
    path(s, RAMP.orange[1], [27, 11.6], [25.4, 9.6]);
    // The wall of clotted cream, lump upon lump, drips running down its face.
    solid(s, R(0, 29, 40, 12), CURD, { depth: 2, spec: false });
    const lumps = [[5, 27.4, 5.4, 4.6], [14, 23.8, 6, 5.4], [22.6, 25.4, 5.6, 5], [31, 22.8, 6, 5.4], [37, 27.4, 4.6, 4.4], [9, 32, 5, 4], [18, 31, 5.6, 4.6], [28, 30, 5.4, 4.6], [35, 33, 4.6, 4], [3, 36, 4.4, 3.6], [13, 37, 5, 3.6], [24, 37, 5.2, 3.6], [32, 38, 5, 3]];
    for (const [x, y, rx, ry] of lumps) {
      solid(s, E(x, y + (f && x > 20 ? -.6 : 0), rx, ry), CURD, { depth: 2, spec: false });
      dots(s, CURD[4], [x - rx * .4, y - ry * .5], [x - rx * .4 + 1, y - ry * .5]);
    }
    for (const [x, y, len] of [[8, 29, 6], [20, 31, 4], [27, 27, 5], [34, 28, 6]]) {
      solid(s, L(2.2, [x, y], [x, y + len + f]), CURD, { depth: 1, spec: false, edge: false });
      solid(s, E(x, y + len + 1 + f, 1.6, 1.8), CURD, { depth: 1, spec: false, edge: false });
    }
    // The glass, tipped, pouring into the wall; droplets flung up.
    const glass = P(...turn(8, 7.6, 2.2, [[-3.8, -5], [3.8, -5], [3, 5], [-3, 5]]));
    solid(s, glass, RAMP.frost, { depth: 1, spec: false });
    fill(s, P(...turn(8, 7.6, 2.2, [[-2.8, -4.4], [2.8, -4.4], [3, .4], [-3, .4]])), WHITE_SAUCE[3]);
    path(s, RAMP.frost[4], ...turn(8, 7.6, 2.2, [[-3, 4], [-3, -4]]));
    path(s, WHITE_SAUCE[3], [12, 11], [13.4, 14], [13.6 + f, 17], [13.4, 19.6]);
    path(s, '#ffffff', [11.6, 11.4], [12.6, 14.6]);
    for (const [x, y, r] of [[4, 20, 1.6], [33, 14, 2], [36, 19, 1.4], [28, 18, 1.2], [8, 24, 1.2], [37.6, 23, 1.2]]) {
      const dy = (f ? -1 : 0) * (x > 20 ? 1 : 0);
      solid(s, E(x, y + dy, r, r * 1.2), CURD, { depth: 1, spec: false });
    }
    sparkle(p, p.front, 34, 6 + f, 2, '#ffffff');
    sparkle(p, p.front, 4, 15 - f, 1, '#e4faff');
    motes(p, p.front, rand, 7, ['#ffffff', '#c8f0ff'], [3, 3, 37, 26], f);
  }],

  greek_salad: ['mozzarella', (p, f, rand) => {
    const s = p.s;
    // The shield of blue-white light.
    bloom(p, 20, 21, 20, '#cfeaff');
    each(p.back, Cut(E(20, 21, 19.6, 19.6), E(20, 21, 18.5, 18.5)), (x, y) => { if ((x + y + f) % 2 === 0) p.back.set(x, y, '#e8f8ff'); });
    // A Greek-blue-and-white bowl seen from above, so the round of it is the shield.
    solid(s, E(20, 21.6, 16.8, 16.2), PORCELAIN, { depth: 2 });
    each(s, Cut(E(20, 21.6, 15.2, 14.6), E(20, 21.6, 13.4, 12.8)), (x, y) => { if (s.get(x, y)) s.set(x, y, (x + y) % 2 ? RAMP.royal[3] : RAMP.royal[1]); });
    solid(s, E(20, 21.6, 12.8, 12.2), RAMP.emerald, { depth: 2, edge: false, spec: false });
    for (const [x, y, a, len, ramp] of [[9, 17, -.5, 7, RAMP.leaf], [31, 16, 2.8, 7, RAMP.leaf], [10, 27, .6, 7, RAMP.leaf], [30, 28, 2.4, 7, RAMP.leaf], [14, 31, -1.1, 6, RAMP.olive], [26, 31, -2, 6, RAMP.olive]]) leaf(s, x, y, len, a, ramp);
    // Tomato, cucumber, onion, olives, pepperoncini around the feta.
    for (const [x, y, a] of [[10.8, 20.4, -.5], [29.4, 20.6, .5], [20, 30.4, 0]]) {
      solid(s, P(...turn(x, y, a, [[-3.6, 0], [0, -2.8], [3.6, 0], [0, 2]])), RAMP.red, { depth: 1, spec: false });
      dots(s, RAMP.red[4], [x - 1.6, y - 1]);
    }
    for (const [x, y] of [[13.6, 27.4], [26.6, 27.6], [14, 13.4]]) {
      solid(s, E(x, y, 2.7, 2.4), RAMP.olive, { depth: 1, spec: false });
      fill(s, E(x, y, 1.5, 1.3), '#e8f6b0');
    }
    for (const [x, y] of [[26.4, 13.4], [10, 25]]) fill(s, Cut(E(x, y, 3, 2.3), E(x, y, 1.5, 1.1)), '#d85a9c');
    solid(s, L(2.2, [28, 24], [30.4, 25.4], [31.4, 28]), PEPPER, { depth: 1, spec: false });
    solid(s, L(2.2, [10, 15.6], [8.6, 19.6], [10, 22]), PEPPER, { depth: 1, spec: false });
    for (const [x, y] of [[16.4, 30.4], [24, 30.6], [12, 23.4], [29.4, 16.6]]) {
      solid(s, E(x, y, 2.2, 1.9), OLIVE, { depth: 1, spec: false });
      dots(s, OLIVE[4], [x - 1, y - 1]);
    }
    // The big block of feta: top, lit side, shaded side.
    fill(s, P([20, 12.6], [27, 16], [20, 19.6], [13, 16]), FETA[3]);
    fill(s, P([13, 16.4], [20, 20], [20, 28.4], [13, 24.8]), FETA[2]);
    fill(s, P([20.4, 20], [27, 16.4], [27, 24.8], [20.4, 28.4]), FETA[1]);
    path(s, FETA[0], [13, 16.4], [13, 24.8], [20, 28.4], [27, 24.8], [27, 16.4]);
    path(s, FETA[0], [20, 20], [20, 28.4]);
    path(s, FETA[4], [13.6, 16], [20, 12.8], [26.4, 16]);
    dots(s, FETA[1], [16, 22], [17, 25], [23, 23], [24, 26]);
    dots(s, FETA[1], [19, 15], [21, 17], [16, 15.6]);
    dots(s, FETA[2], [22.4, 31.4], [27.6, 21.4]);
    // Dill on top.
    for (const [x, y, a] of [[19.6, 14.4, -1.9], [23.4, 15, -1.1]]) {
      path(s, RAMP.leaf[3], [x, y], [x + Math.cos(a) * 3.4, y + Math.sin(a) * 3.4]);
      dots(s, RAMP.leaf[4], [x + Math.cos(a - .7) * 4, y + Math.sin(a - .7) * 4], [x + Math.cos(a + .7) * 4, y + Math.sin(a + .7) * 4]);
    }
    // Two paws gripping the rim.
    for (const d of [-1, 1]) {
      const px = 20 + d * 16.4, py = 28.4 + (d > 0 ? f : 0);
      solid(s, L(3.8, [20 + d * 22, 40], [20 + d * 19, 34], [px + d * 1.4, py + 2]), RAMP.cream, { depth: 1, spec: false });
      solid(s, E(px, py, 3.6, 3.2), RAMP.cream, { depth: 1 });
      for (const dy of [-2.2, 0, 2.2]) solid(s, E(px - d * 3, py + dy, 1.5, 1.3), RAMP.cream, { depth: 1, spec: false });
    }
    sparkle(p, p.front, 5, 6 + f, 2, '#ffffff');
    sparkle(p, p.front, 36, 7 - f, 2, '#d8f0ff');
    motes(p, p.front, rand, 5, ['#ffffff', '#cfeaff'], [3, 3, 37, 12], f);
  }],

  the_penny: ['truffle', (p, f, rand) => {
    const s = p.s;
    // A dark pan, the pie piled with every meat in the house.
    solid(s, E(20, 29.6, 19.8, 10.8), RAMP.iron, { depth: 2, spec: false });
    solid(s, E(20, 28.4, 18.4, 10.2), RAMP.crust, { depth: 2 });
    solid(s, E(20, 28.2, 15.8, 8), RAMP.cheese, { depth: 2, edge: false, spec: false });
    for (const [x, y] of [[9, 29], [31, 31], [24, 35], [14, 34.4]]) dots(s, RAMP.cheese[4], [x, y], [x + 1, y]);
    // Smoked pork, shredded and glazed.
    for (const [x, y] of [[8.4, 27.6], [31.4, 27.8], [19.4, 22.2], [22, 34.4]]) {
      solid(s, E(x, y, 3.4, 2.2), PORK, { depth: 1, spec: false });
      for (const [dx, dy] of [[-2, -1], [0, 0], [2, 1], [-1, 1]]) line(s, x + dx - 1, y + dy, x + dx + 1, y + dy - 1, PORK[(dx + 4) % 2 ? 4 : 3]);
    }
    // Sausage, chunked and flecked.
    for (const [x, y] of [[16.4, 25.6], [24.6, 25.2], [12.6, 31.6], [28.4, 32], [20.4, 29.6]]) {
      solid(s, P([x - 3, y - .6], [x - 1.2, y - 2.2], [x + 2, y - 1.8], [x + 3, y + .4], [x + 1, y + 2.2], [x - 2, y + 1.8]), SAUSAGE, { depth: 1, spec: false });
      dots(s, SAUSAGE[4], [x - 1, y - 1], [x + 1, y + 1]);
    }
    // Bacon, rippled and striped.
    for (const [x, y, d] of [[13, 27.6, 1], [27.6, 28.2, -1], [20.4, 33, 1]]) {
      const strip = L(2.8, [x - 5 * d, y - 1.2], [x - 2.4 * d, y + .8], [x + .8 * d, y - 1], [x + 4.6 * d, y + .8]);
      solid(s, strip, BACON, { depth: 1, spec: false });
      each(s, strip, (px, py) => { if ((px + py) % 4 < 2) s.set(px, py, FAT[2]); });
    }
    // Pepperoni cups on top, glistening.
    for (const [x, y, r] of [[10.2, 31, 3], [29.4, 25.8, 3.1], [16.8, 22.4, 2.9], [24.4, 30, 3], [22.4, 22.6, 2.5]]) pep(s, x, y, r);
    for (const [x, y] of [[9.6, 30.4], [28.6, 25.2], [16, 21.8], [23.6, 29.4]]) p.front.set(x + f, y, '#ffffff');
    vapor(p.front, 20, 16, f);
    // The penny, copper, catching the light.
    solid(s, E(33, 8, 5.4), COPPER, { depth: 2 });
    fill(s, Cut(E(33, 8, 4), E(33, 8, 3)), COPPER[3]);
    fill(s, E(33, 8, 2.6), COPPER[2]);
    dots(s, COPPER[0], [33, 6], [34, 6], [34, 7], [34, 8], [33, 9], [32, 10], [33, 10]);
    sparkle(p, p.front, 29, 4 + f, 2 + f, '#fff0d0');
    bloom(p, 33, 8, 6, '#ff9a4a');
    motes(p, p.front, rand, 6, ['#ffd45a', '#ff9a4a'], [3, 3, 26, 14], f);
  }],

  classic_cheese: ['mozzarella', (p, f, rand) => {
    const s = p.s;
    // The pie waiting below, a long pull of cheese between it and the slice.
    solid(s, E(29, 39, 16, 6.6), RAMP.crust, { depth: 2 });
    solid(s, E(29, 38.6, 13.6, 4.8), RAMP.cheese, { depth: 2, edge: false, spec: false });
    for (const [x, y] of [[22, 37], [30, 39], [36, 37]]) dots(s, RAMP.cheese[4], [x, y], [x + 1, y]);
    cat(p, f, { coat: 'cream', mood: 'happy', x: 10, whiskers: false });
    solid(s, L(3.4, [16, 30], [21, 26.4], [26, 21]), RAMP.cream, { depth: 1, spec: false });
    cheeseSlice(s, 31, 15 - f, 13, 0);
    solid(s, E(27, 20.6 - f, 3.4, 3), RAMP.cream, { depth: 1, spec: false });
    for (const dy of [-1.4, .4]) dots(s, RAMP.cream[1], [28.2, 20 + dy - f]);
    // The strands: stretched, sagging, bridging slice and pie.
    const sag = f ? 1 : 0;
    for (const [pts, c] of [
      [[[31, 25.4 - f], [31 + sag, 29], [30.4, 33], [30.4, 37]], RAMP.cheese[4]],
      [[[34.8, 21 - f], [36.6 + sag, 26], [35.6, 31], [35, 37]], RAMP.cheese[3]],
      [[[27.6, 22.6 - f], [29 - sag, 27], [28, 32], [27.4, 37]], RAMP.cheese[3]],
    ]) path(s, c, ...pts);
    dots(s, '#ffffff', [31, 28 - f], [36, 26], [28, 29]);
    sparkle(p, p.front, 37, 6 + f, 2, '#ffffff');
    motes(p, p.front, rand, 5, ['#fff6c0', '#ffe27a'], [22, 3, 38, 12], f);
  }],

  breakfast_pizza: ['mozzarella', (p, f, rand) => {
    const s = p.s;
    solid(s, E(20, 28, 18.8, 11.4), RAMP.crust, { depth: 2 });
    solid(s, E(20, 27.6, 16.2, 9.2), RAMP.cheese, { depth: 2, edge: false, spec: false });
    for (const [x, y] of [[9, 28], [31, 30], [14, 34], [27, 22]]) dots(s, RAMP.cheese[4], [x, y], [x + 1, y]);
    // Sausage gravy in peppery dollops.
    for (const [x, y, r] of [[10.4, 27, 3], [30, 27, 3.2], [15, 21.4, 2.6], [27, 33.4, 3.2], [12.6, 33, 2.6], [31.6, 32, 2.2]]) {
      solid(s, E(x, y, r, r * .72), GRAVY, { depth: 1, spec: false });
      dots(s, GRAVY[0], [x - 1, y], [x + 1, y - 1]);
    }
    // Bacon strips laid either side.
    for (const [x, y, d] of [[10, 22.6, 1], [30, 22.6, -1]]) {
      const strip = L(2.8, [x - 4 * d, y + 2], [x - 1 * d, y], [x + 2 * d, y - 1.4], [x + 5 * d, y - 3]);
      solid(s, strip, BACON, { depth: 1, spec: false });
      each(s, strip, (px, py) => { if ((px + py) % 4 < 2) s.set(px, py, FAT[2]); });
    }
    // Sausage crumbles.
    for (const [x, y] of [[17, 33], [25, 20], [13.6, 25.6], [21, 35], [32.4, 28]]) solid(s, E(x, y, 1.9, 1.5), SAUSAGE, { depth: 1, spec: false }), dots(s, SAUSAGE[4], [x - 1, y - 1]);
    // The sunny-side egg: a loose, rounded splat of white round a bright yolk.
    const white = U(E(19, 25.4, 6, 4.8), E(14.6, 27.6, 3.4, 3), E(24.6, 22.6, 3.8, 3), E(24, 28.4, 4.2, 3.2), E(16.4, 22.4, 3, 2.4));
    solid(s, white, RAMP.white, { depth: 1, spec: false });
    solid(s, E(21, 26, 3, 2.7), RAMP.gold, { depth: 1, spec: false });
    fill(s, E(21.4, 26.4, 1.8, 1.5), RAMP.orange[2]);
    dots(s, '#ffffff', [19.6, 25], [19, 26]);
    p.front.set(31, 26 + f, '#ffffff');
    vapor(p.front, 20, 16, f);
    sparkle(p, p.front, 5, 8 + f, 2, '#ffffff');
    sparkle(p, p.front, 35, 10 - f, 1, '#fff6cc');
    motes(p, p.front, rand, 5, ['#fff6c0', '#ffe27a'], [3, 3, 37, 18], f);
  }],

};
