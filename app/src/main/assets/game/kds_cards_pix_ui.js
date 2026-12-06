// 16-bit window dressing for Pizza Cards' HD-2D mode: buttons, windows, card
// frames, gems and icons, painted pixel by pixel and handed to the stylesheet as
// --px-* images. Also turns emoji into little pixel icons, and grinds the board
// backdrop down to a dithered palette.
//
// Imported by kds_cards_hd.js with a ?v= query: bump it there when this changes
// (and the ?v= below when kds_cards_pix.js does).
import { Layer, E, R, P, U, Cut, fill, solid, line, dots, mix, bayer, seeded, channels, RAMP, INK } from './kds_cards_pix.js';

const CARD_COLORS = {
  marinara: ['#e04f3e', '#541812'], mozzarella: ['#eab308', '#4a3710'], basil: ['#22c55e', '#113c23'],
  truffle: ['#a855f7', '#2d1548'], oven: ['#38bdf8', '#0f2c47'], iron: ['#94a3b8', '#1e2530'],
  curse: ['#7c6a8c', '#1c1226'],
};

// --- Boxes: chamfered nine-slice pieces ----------------------------------------
// How many rings in from the edge a pixel sits; negative means cut away.
const depth = (x, y, w, h, cut) => {
  const dx = Math.min(x, w - 1 - x), dy = Math.min(y, h - 1 - y);
  return Math.min(dx, dy, dx + dy - cut);
};

// rings: [lit, shaded] colours from the outside in; fills: bands top to bottom;
// lip: [colour, rows] of thickness along the bottom of a button.
export function box({ w = 16, h = 16, cut = 2, rings, fills, lip = null, studs = null, planks = null }) {
  const layer = new Layer(w, h);
  for (let y = 0; y < h; y += 1) {
    for (let x = 0; x < w; x += 1) {
      const d = depth(x, y, w, h, cut);
      if (d < 0) continue;
      const lit = Math.min(y, x) <= Math.min(h - 1 - y, w - 1 - x);
      let color;
      if (d < rings.length) color = rings[d][lit ? 0 : 1];
      else color = fills[Math.min(fills.length - 1, Math.floor((y / h) * fills.length))];
      if (lip && d >= 1 && y >= h - 1 - lip[1]) color = lip[0];
      if (planks && d >= rings.length && x === planks[1]) color = planks[0];
      layer.set(x, y, color);
    }
  }
  if (studs) {
    const at = rings.length - 1;
    for (const x of [at, w - 2 - at]) for (const y of [at, h - 2 - at]) {
      fill(layer, R(x, y, 2, 2), studs[0]);
      layer.set(x, y, studs[1]);
    }
  }
  return layer;
}

const inked = [INK, INK];
const button = (lit, shade, top, bottom, lip, extra = []) => box({
  w: 16, h: 18, cut: 2, rings: [inked, [lit, shade], ...extra], fills: [top, top, bottom, bottom], lip: [lip, 2],
});
const pane = (lit, shade, top, bottom, studs = true) => box({
  w: 18, h: 18, cut: 2, rings: [inked, [lit, shade], ['#140a05', '#140a05'], [mix(bottom, lit, .22), mix(bottom, INK, .3)]],
  fills: [top, bottom], studs: studs ? [lit, '#ffffff'] : null,
});
const chip = (lit, shade, top, bottom) => box({ w: 12, h: 12, cut: 2, rings: [inked, [lit, shade]], fills: [top, bottom] });
const slot = (lit, shade, empty = false) => {
  const layer = box({ w: 20, h: 20, cut: 6, rings: [inked, [lit, shade], inked], fills: empty ? ['#170c07', '#100804'] : ['#5c4030', '#3a2416', '#241409'] });
  if (empty) for (let y = 0; y < 20; y += 1) for (let x = 0; x < 20; x += 1) if (depth(x, y, 20, 20, 6) === 1 && ((x + y) >> 1) % 2) layer.set(x, y, '#241409');
  return layer;
};

// A swallow-tailed banner: ends are the corner slices, the middle stretches.
function banner(base, light, dark, trim) {
  const w = 44, h = 20, layer = new Layer(w, h);
  const has = (x, y) => {
    if (x < 0 || y < 0 || x >= w || y >= h) return false;
    const notch = Math.round(7 * (1 - Math.abs(y - (h - 1) / 2) / ((h - 1) / 2)));
    return x >= notch && x <= w - 1 - notch;
  };
  for (let y = 0; y < h; y += 1) {
    for (let x = 0; x < w; x += 1) {
      if (!has(x, y)) continue;
      const edge = !has(x - 1, y) || !has(x + 1, y) || !has(x, y - 1) || !has(x, y + 1);
      let color = y < 8 ? light : y < 15 ? base : dark;
      if (y === 2 || y === h - 3) color = trim;
      if (y === 3 || y === h - 4) color = mix(dark, INK, .35);
      layer.set(x, y, edge ? INK : color);
    }
  }
  return layer;
}

// --- Gems and badges -------------------------------------------------------
function inkAround(layer) {
  const add = [];
  for (let y = 0; y < layer.h; y += 1) {
    for (let x = 0; x < layer.w; x += 1) {
      if (!layer.get(x, y) && (layer.get(x - 1, y) || layer.get(x + 1, y) || layer.get(x, y - 1) || layer.get(x, y + 1))) add.push([x, y]);
    }
  }
  add.forEach(([x, y]) => layer.set(x, y, INK));
  return layer;
}

function coin() {
  const s = new Layer(12, 12);
  solid(s, E(6, 6, 5), RAMP.gold, { depth: 1, spec: false });
  line(s, 5, 4, 5, 7, RAMP.gold[0]);
  line(s, 6, 4, 6, 7, RAMP.gold[4]);
  dots(s, RAMP.gold[4], [3, 3], [4, 2]);
  return inkAround(s);
}

function emberGem() {
  const s = new Layer(16, 17);
  fill(s, P([8, 1], [15, 5], [15, 12], [8, 16], [1, 12], [1, 5]), RAMP.gold[3]);
  fill(s, P([8, 2.4], [13.6, 5.6], [13.6, 11.4], [8, 14.6], [2.4, 11.4], [2.4, 5.6]), RAMP.fire[2]);
  fill(s, P([8, 2.4], [13.6, 5.6], [8, 8.6], [2.4, 5.6]), RAMP.fire[3]);
  fill(s, P([8, 8.6], [13.6, 5.6], [13.6, 11.4], [8, 14.6]), RAMP.fire[1]);
  dots(s, RAMP.fire[4], [5, 4], [6, 3], [7, 3]);
  return inkAround(s);
}

function bladeGem() {
  const s = new Layer(17, 17);
  fill(s, P([1, 16], [3, 9], [8, 14]), RAMP.steel[3]);
  line(s, 2, 14, 5, 11, RAMP.steel[4]);
  solid(s, E(9.5, 8, 6.8), RAMP.gold, { depth: 2, spec: false });
  solid(s, E(9.5, 8, 4.8), ['#5c2c04', '#8c5006', '#b87408', '#d8981a', '#f0c040'], { edge: false, spec: false, depth: 1 });
  dots(s, RAMP.gold[4], [6, 3], [7, 2], [8, 2]);
  return inkAround(s);
}

function heartGem() {
  const s = new Layer(17, 17);
  const heart = U(E(5.2, 5.8, 4.4), E(11.8, 5.8, 4.4), P([1, 7], [16, 7], [8.5, 16]));
  fill(s, heart, RAMP.red[2]);
  fill(s, Cut(heart, U(E(3.6, 4.2, 4.4), E(10.2, 4.2, 4.4), P([-.6, 5.4], [14.4, 5.4], [6.9, 14.4]))), RAMP.red[1]);
  dots(s, RAMP.red[4], [3, 4], [4, 3], [5, 3], [10, 3], [11, 3]);
  dots(s, RAMP.red[3], [3, 5], [3, 6], [6, 3], [12, 4]);
  return inkAround(s);
}

function diamond(ramp) {
  const s = new Layer(9, 9);
  fill(s, P([4.5, 1], [8, 4.5], [4.5, 8], [1, 4.5]), ramp[2]);
  fill(s, P([4.5, 1], [4.5, 4.5], [1, 4.5]), ramp[4]);
  fill(s, P([4.5, 8], [4.5, 4.5], [8, 4.5]), ramp[1]);
  return inkAround(s);
}

function round(ramp, size = 11) {
  const s = new Layer(size, size);
  solid(s, E(size / 2, size / 2, size / 2 - 1), ramp, { depth: 2, spec: false });
  dots(s, ramp[4], [3, 3], [4, 2]);
  return inkAround(s);
}

function crystal(full) {
  const s = new Layer(9, 10);
  const hex = P([4.5, .8], [8.2, 3], [8.2, 7], [4.5, 9.2], [.8, 7], [.8, 3]);
  fill(s, hex, full ? RAMP.fire[2] : '#2a1a14');
  fill(s, P([4.5, .8], [8.2, 3], [4.5, 5], [.8, 3]), full ? RAMP.fire[3] : '#3c2820');
  fill(s, P([4.5, 5], [8.2, 3], [8.2, 7], [4.5, 9.2]), full ? RAMP.fire[1] : '#1c100c');
  if (full) dots(s, RAMP.fire[4], [3, 2], [4, 2], [3, 3]);
  return inkAround(s);
}

function burst() {
  const s = new Layer(28, 28), points = [];
  for (let i = 0; i < 20; i += 1) {
    const a = i / 20 * Math.PI * 2, r = i % 2 ? 8.4 : 13 - (i % 4 ? 1.6 : 0);
    points.push([14 + Math.cos(a) * r, 14 + Math.sin(a) * r]);
  }
  fill(s, P(...points), RAMP.red[1]);
  fill(s, P(...points.map(([x, y]) => [14 + (x - 14) * .72, 14 + (y - 14) * .72])), RAMP.fire[1]);
  fill(s, E(14, 14, 5.4), RAMP.fire[2]);
  return inkAround(s);
}

// The steel shield behind a Defender.
function shield() {
  const s = new Layer(50, 64);
  const at = (dx, dy) => P([1 + dx, 5 + dy], [8, 1 + dy], [17, 3 + dy], [25, 1 + dy], [33, 3 + dy], [42, 1 + dy], [49 - dx, 5 + dy], [49 - dx, 36], [45 - dx, 48], [36, 57 - dy], [25, 63 - dy], [14, 57 - dy], [5 + dx, 48], [1 + dx, 36]);
  solid(s, at(0, 0), RAMP.steel, { depth: 3, spec: false });
  solid(s, at(4, 3), RAMP.iron, { edge: true, depth: 2, spec: false });
  for (const [x, y] of [[4, 9], [45, 9], [4, 32], [45, 32]]) { fill(s, R(x, y, 2, 2), RAMP.steel[4]); s.set(x + 1, y + 1, RAMP.steel[1]); }
  return inkAround(s);
}

// --- Frames with a window in them ---------------------------------------------
const outlineShape = (w, h, has) => ({ x0: 0, y0: 0, x1: w, y1: h, has });
const ovalOf = (w, h) => i => E(w / 2, h / 2, w / 2 - i, h / 2 - i);
// A box whose corners are quarter ellipses: [rx, ry] for the top and the bottom.
const archOf = (w, h, top, bottom) => i => outlineShape(w, h, (x, y) => {
  if (x < i || y < i || x > w - i || y > h - i) return false;
  const [rx, ry] = y < h / 2 ? top : bottom;
  const ax = Math.max(0.001, rx - i), ay = Math.max(0.001, ry - i);
  const dx = Math.max(0, rx - Math.min(x, w - x)), dy = Math.max(0, ry - Math.min(y, h - y));
  return dx === 0 || dy === 0 || (dx / ax) ** 2 + (dy / ay) ** 2 <= 1;
});
const WINDOWS = {
  oval: [39, 35, ovalOf(39, 35)],
  spell: [42, 35, archOf(42, 35, [4, 4], [10, 10])],
  aura: [39, 35, archOf(39, 35, [19, 15], [4, 4])],
  portrait: [40, 46, archOf(40, 46, [20, 20], [6, 5])],
  circle: [44, 44, ovalOf(44, 44)],
};

// The frame itself, hollow: ink, a lit moulding, a shadowed reveal, ink.
export function ring(kind, ramp) {
  const [w, h, at] = WINDOWS[kind], layer = new Layer(w, h);
  const steps = [0, 1, 2, 3].map(i => at(i));
  for (let y = 0; y < h; y += 1) {
    for (let x = 0; x < w; x += 1) {
      const inside = steps.map(s => s.has(x + .5, y + .5));
      if (!inside[0] || inside[3]) continue;
      const lit = x / w + y / h < .9, dim = x / w + y / h > 1.15;
      layer.set(x, y, !inside[1] ? INK : !inside[2] ? ramp[lit ? 4 : dim ? 1 : 3] : ramp[lit ? 3 : dim ? 0 : 2]);
    }
  }
  return layer;
}

// The same window as a staircase polygon, so what shows through steps like pixels.
export function windowClip(kind) {
  const [w, h, at] = WINDOWS[kind], shape = at(2), left = [], right = [];
  const pc = (v, of) => `${+(v / of * 100).toFixed(2)}%`;
  for (let y = 0; y < h; y += 1) {
    const row = [];
    for (let x = 0; x < w; x += 1) if (shape.has(x + .5, y + .5)) row.push(x);
    if (!row.length) continue;
    const a = row[0], b = row[row.length - 1] + 1;
    left.push(`${pc(a, w)} ${pc(y, h)}`, `${pc(a, w)} ${pc(y + 1, h)}`);
    right.unshift(`${pc(b, w)} ${pc(y + 1, h)}`, `${pc(b, w)} ${pc(y, h)}`);
  }
  return `polygon(${[...left, ...right].join(', ')})`;
}

// --- The card itself ----------------------------------------------------------
export function stone(color) {
  const [hex, dark] = CARD_COLORS[color] || CARD_COLORS.iron;
  const w = 48, h = 67, layer = new Layer(w, h), rand = seeded(color);
  const at = archOf(w, h, [8, 8], [5, 5]);
  const steps = [0, 1, 2, 3, 4].map(i => at(i));
  const bands = [mix(hex, '#e8d4b8', .52), mix(hex, '#b89878', .46), mix(hex, '#7c5c48', .46), mix(hex, '#52382c', .56), mix(dark, '#1c0e08', .3)];
  for (let y = 0; y < h; y += 1) {
    for (let x = 0; x < w; x += 1) {
      const inside = steps.map(s => s.has(x + .5, y + .5));
      if (!inside[0]) continue;
      const lit = x / w + y / h < 1;
      let color_;
      if (!inside[1]) color_ = INK;
      else if (!inside[2]) color_ = lit ? mix(hex, '#fff2d8', .62) : mix(dark, '#000000', .1);
      else if (!inside[3]) color_ = lit ? '#e8bc74' : '#8c5c28';
      else if (!inside[4]) color_ = mix(dark, INK, .45);
      else {
        const t = Math.min(bands.length - 1.001, (y / h) * (bands.length - 1) + (bayer(x, y) - .5) * .7);
        color_ = bands[Math.max(0, Math.round(t))];
        const grain = rand();
        if (grain > .94) color_ = mix(color_, '#fff0d8', .22);
        else if (grain < .07) color_ = mix(color_, INK, .28);
      }
      layer.set(x, y, color_);
    }
  }
  for (const [x, y] of [[6, 61], [40, 61], [6, 40], [40, 40]]) {
    fill(layer, R(x, y, 2, 2), '#e8bc74');
    layer.set(x + 1, y + 1, '#6c4018');
  }
  return layer;
}

// The name banner across a card.
function nameplate() {
  const s = new Layer(50, 11);
  fill(s, P([1, 3], [5, 1.4], [14, 2], [25, .8], [36, 2], [45, 1.4], [49, 3], [47.4, 9], [41, 8.4], [25, 10.4], [9, 8.4], [2.6, 9]), '#b88450');
  fill(s, P([9, 3], [25, 1.6], [41, 3], [41, 5], [9, 5]), '#d8aa70');
  fill(s, P([1, 3], [6, 2], [6, 8.6], [2.6, 9]), '#6c4220');
  fill(s, P([49, 3], [44, 2], [44, 8.6], [47.4, 9]), '#6c4220');
  line(s, 8, 8, 41, 8, '#8c5c30');
  line(s, 14, 2, 36, 2, '#f4d49c');
  return inkAround(s);
}

// A deck's wooden box on the title screen: planks of the deck's own colour.
function deckBox(color) {
  const [hex, dark] = CARD_COLORS[color] || CARD_COLORS.iron;
  const base = mix(dark, hex, .24);
  return box({
    w: 24, h: 24, cut: 3, rings: [inked, ['#f0cc84', '#8c5c28'], inked, [mix(base, hex, .5), mix(base, INK, .4)]],
    fills: [base], planks: [mix(base, INK, .45), 15], studs: ['#e8bc74', '#fff6d0'],
  });
}

// A shelf of planks for the tavern counter.
const counter = () => box({
  w: 24, h: 24, cut: 3, rings: [inked, ['#d8a460', '#6c4018'], inked, ['#7c502c', '#2a1608']],
  fills: ['#432713'], planks: ['#2c180a', 15], studs: ['#e8bc74', '#fff6d0'],
});

// Tiling woodwork for the bar across the top of the panel.
function woodwork() {
  const s = new Layer(32, 16), rand = seeded('bar');
  for (let y = 0; y < 16; y += 1) {
    for (let x = 0; x < 32; x += 1) {
      let color = y < 8 ? '#4c2e1a' : '#3c2314';
      if (y === 0 || y === 8) color = '#6c4426';
      if (y === 7 || y === 15) color = '#1c0e07';
      if (x === (y < 8 ? 9 : 25)) color = '#241309';
      else if (rand() > .9 && y !== 7 && y !== 15) color = mix(color, rand() > .5 ? '#9c6c40' : '#170a04', .3);
      s.set(x, y, color);
    }
  }
  return s;
}

// Tiling parchment for the road map: two tones of weave and a few old stains.
function vellum() {
  const size = 48, layer = new Layer(size, size), rand = seeded('road');
  for (let y = 0; y < size; y += 1) {
    for (let x = 0; x < size; x += 1) {
      const roll = rand();
      layer.set(x, y, roll > .965 ? '#c8a66c' : roll > .86 ? '#dcc08a' : roll < .05 ? '#f4e0b4' : '#e6cc96');
    }
  }
  // Stains wrap round the edges so the tile never shows its seams.
  for (let n = 0; n < 5; n += 1) {
    const cx = Math.floor(rand() * size), cy = Math.floor(rand() * size), r = 2 + Math.floor(rand() * 3);
    for (let y = -r; y <= r; y += 1) {
      for (let x = -r; x <= r; x += 1) {
        if (x * x + y * y <= r * r && (x + y) % 2 === 0) layer.set((cx + x + size) % size, (cy + y + size) % size, '#d4b67c');
      }
    }
  }
  return layer;
}

// --- Cards on the battlefield -------------------------------------------------
// Icons drawn a pixel at a time, then inked round. Each letter is a colour.
const KEY = {
  w: '#fff8e8', y: '#ffd84a', o: '#f0881c', r: '#e84230', R: '#96180e', b: '#6cccff', B: '#2670c0',
  g: '#b4c0d0', G: '#68768c', n: '#a86c34', N: '#64381a', l: '#8cec54', L: '#38942a', p: '#ff8cc0', k: '#170a14',
};
function glyph(rows) {
  const layer = new Layer(Math.max(...rows.map(row => row.length)) + 2, rows.length + 2);
  rows.forEach((row, y) => [...row].forEach((mark, x) => { if (KEY[mark]) layer.set(x + 1, y + 1, KEY[mark]); }));
  return inkAround(layer);
}

const GLYPHS = {
  'kw-haste': [
    '......yyy..', '.....yyy...', '....yyy....', '...yyy.....', '..yyyyyyy..', '..ooyyyyo..',
    '.....yyo...', '....yyo....', '...yyo.....', '...yo......', '..yo.......'],
  'kw-flying': [
    '...........', '..........w', 'w.......www', 'www...wwwwg', 'wwwwwwwwwgg', 'wwwwwwwwgg.',
    'gwwwwwwgg..', '.ggwwwgg...', '...gwwg....', '....gg.....', '...........'],
  'kw-defender': [
    'ggggggggggg', 'gbbbbwBBBBg', 'gbbbbwBBBBg', 'gbbbbwBBBBg', 'gwwwwwwwwwg', 'gBBBBwbbbbg',
    'gBBBBwbbbbg', '.gBBBwbbbg.', '..gBBwbbg..', '...gBwbg...', '....ggg....'],
  'kw-first-strike': [
    '.........ww', '........wwg', '.......wwg.', '......wwg..', '.y...wwg...', '.yy.wwg....',
    '..yywg.....', '...yy......', '..nnoy.....', '.nN..oy....', 'yy.........'],
  'kw-deathtouch': [
    '...wwwww...', '.wwwwwwwww.', 'wwwwwwwwwww', 'wllwwwwwllw', 'wlLLwwwLLlw', 'wLLLwwwLLLw',
    'wwwwwgwwwww', '.wwwgggwww.', '..wwwwwww..', '..wgwgwgw..', '..wgwgwgw..'],
  'kw-lifelink': [
    '..rrr.rrr..', '.rppwrrrrr.', 'rppwrrrrrrr', 'rpwrrrrrrrr', 'rwrrrrrrrrR', 'rrrrrrrrrRR',
    '.rrrrrrrRR.', '..rrrrrRR..', '...rrrRR...', '....rRR....', '.....R.....'],
  'kw-trample': [
    'w.........w', 'wg.......gw', 'wwg.....gww', '.wwnnnnnww.', '..nnnnnnn..', '..nynnnyn..',
    '..nnnnnnn..', '...nNNNn...', '...pppppp..', '...pkppkp..', '....pppp...'],
  'kw-reach': [
    '.....w.....', '....www....', '...wwwww...', '..wwwnwww..', '.....n.....', '.....n.....',
    '.....n.....', '....lnl....', '...llnll...', '..ll.n.ll..', '..l..n..l..'],
  'kw-flash': [
    '.....b.....', '.....b.....', '....bwb....', '....bwb....', '.bbbbwbbbb.', 'bwwwwwwwwwb',
    '.bbbbwbbbb.', '....bwb....', '....bwb....', '.....b.....', '.....b.....'],
  'ico-swords': [
    'ww.......ww', 'www.....www', '.wwg...gww.', '..wwg.gww..', '...wwgww...', '....gww....',
    '...wwgww...', '.ywwg.gwwy.', '..yy...yy..', '.nnyy.yynn.', 'nn.......nn'],
  'ico-guard': [
    'yyyyyyyyyyy', 'ywwbbbbbBBy', 'ywbbbwbbBBy', 'ybbbwwwbBBy', 'ybbwwwwwBBy', 'ybbbwwwbBBy',
    '.ybbbwbBBy.', '.ybbbbbBBy.', '..ybbbBBy..', '...ybBBy...', '....yyy....'],
  // What each kind of stop wears on the road map.
  'ico-quest': [
    '...yyyyyy...', '..yyyyyyyy..', '.yyyoooyyyy.', '.yyo....yyy.', '........yyy.', '.......yyyo.', '.....yyyyo..',
    '.....yyyo...', '.....yyo....', '.....ooo....', '............', '.....yyy....', '.....yyo....'],
  'ico-bag': [
    '....nnnnn....', '.....nnn.....', '....yyyyy....', '.....nnn.....', '...nnnnnnn...', '..nnnnynnnn..', '.nnnyyyyynnn.',
    'nnnnyynnnnnnN', 'nnnnnyyyynnnN', 'nnnnnnnyynnNN', '.nnyyyyynnNN.', '..nnnnynNNN..', '...NNNNNNN...'],
  'ico-fire': [
    '......r......', '.....rr......', '.....rrr.r...', '...r.rorrr...', '...rrooorr...', '..rrooyoorr..', '..rooyyyorr..',
    '.rroyywyyorr.', '..royyyyyor..', '...ooyyyoo...', '.nn..ooo..nn.', '..NNnnnnnNN..', '.nnNNNNNNNnn.'],
  'ico-chest': [
    '...nnnnnnn...', '..nnnnnnnnn..', '.nyynnnnnyyn.', 'nnyynnnnnyynn', 'yyyyyyyyyyyyy', 'NyyNNyyyNNyyN', 'nyynnyNynnyyn',
    'nyynnyyynnyyn', 'nyynnnnnnnyyn', 'nyynnnnnnnyyn', 'NNNNNNNNNNNNN'],
  'ico-crown': [
    '.............', 'y.....w.....y', 'yy...yyy...yy', 'yyy.yyyyy.yyy', 'yyyyyyyyyyyyy', 'yyryyybyyyryy', 'yrrryybyyrrry',
    'yyryyyyyyyryy', 'ooooooooooooo', 'ooooooooooooo'],
  'ico-skull': [
    '....wwwww....', '..wwwwwwwww..', '.wwwwwwwwwww.', 'wwwwwwwwwwwww', 'wwRRRwwwRRRww', 'wRrrrRwRrrrRw',
    'wRrrrRwRrrrRw', 'wwRRRwkwRRRww', '.wwwwkkkwwww.', '..gwwwwwwwg..', '...wkwkwkw...', '...wkwkwkw...', '....ggggg....'],
};

// The rim of a card on the table, in its colour: ink, a lit bevel, brass, ink.
function unitFrame(color) {
  const [hex, dark] = CARD_COLORS[color] || CARD_COLORS.iron;
  return box({
    w: 20, h: 20, cut: 3,
    rings: [inked, [mix(hex, '#fff2d8', .5), mix(dark, '#000000', .1)], [mix(hex, '#fff2d8', .12), mix(hex, dark, .55)], ['#f0cc80', '#9c6c2c'], inked],
    fills: [mix(dark, hex, .3), mix(dark, '#120804', .25)],
  });
}
// Its name bar: pale stone tinted with the colour, for dark lettering.
function unitTitle(color) {
  const [hex] = CARD_COLORS[color] || CARD_COLORS.iron;
  const pale = mix(hex, '#fff4dc', .74);
  return box({ w: 12, h: 12, cut: 2, rings: [inked, ['#fffaf0', mix(hex, '#5c3418', .5)]], fills: [mix(pale, '#ffffff', .3), pale, pale, mix(hex, '#e8c8a0', .56)] });
}

// Corner brackets round a card the player has highlighted.
function brackets() {
  const size = 18, layer = new Layer(size, size);
  for (let y = 0; y < size; y += 1) {
    for (let x = 0; x < size; x += 1) {
      const dx = Math.min(x, size - 1 - x), dy = Math.min(y, size - 1 - y);
      const d = Math.min(dx, dy), along = Math.max(dx, dy);
      if (d > 3 || along > 6) continue;
      layer.set(x, y, d === 0 || d === 3 || along === 6 ? INK : d === 1 ? '#ffffff' : '#ffd84a');
    }
  }
  return layer;
}

// One colour per clash, so both ends of it can be picked out at a glance.
export const PAIR_COLORS = ['#38e0f0', '#ff58d0', '#a8f028', '#ffa028', '#a084ff'];

// Every texture, by the name the stylesheet knows it as (--px-<name>).
export function textures() {
  const out = {
    'btn-wood': button('#e0b070', '#6c4424', '#8c603c', '#6c4428', '#3a2210'),
    'btn-hot': button('#ffc492', '#8c240c', '#ec6830', '#c83e16', '#681406'),
    'btn-gold': button('#fff8c4', '#b06c08', '#ffd43c', '#f0a418', '#8c4e06', [['#ffe67c', '#c88410']]),
    'btn-fire': button('#ffd0a0', '#8c1c04', '#ff7c30', '#d83e0c', '#6c1004', [['#ff9c58', '#a82a08']]),
    'btn-green': button('#eaffb8', '#2c7c10', '#84e048', '#4cb022', '#1c5408', [['#aef070', '#369416']]),
    pane: pane('#e4b870', '#8c5c2c', '#3c2616', '#2c1a0e'),
    'pane-red': pane('#ffa866', '#8c3014', '#55161a', '#3a0e16'),
    'pane-blue': pane('#b4ecff', '#2c60a4', '#1c3c6c', '#122850'),
    'pane-purple': pane('#e8b4ff', '#70309c', '#46205c', '#2c1244'),
    'pane-gold': pane('#fff0a4', '#a87408', '#5c3e10', '#432c08'),
    parch: box({ w: 14, h: 14, cut: 2, rings: [['#3a2008', '#3a2008'], ['#fff8e0', '#b08c54'], ['#f4e2b8', '#d8bc88']], fills: ['#f6e6c0', '#f0dcae'] }),
    chip: chip('#d8ac68', '#80542a', '#4c341e', '#301e10'),
    'chip-gold': chip('#fff2b0', '#b07c10', '#74501a', '#50340a'),
    'chip-red': chip('#ffb08c', '#8c2410', '#a8301c', '#781a10'),
    'chip-blue': chip('#c4f0ff', '#24609c', '#2c74b8', '#184480'),
    'slot-empty': slot('#8c6c48', '#4c3420', true),
    'slot-common': slot('#f0cc90', '#80582c'),
    'slot-uncommon': slot('#c4f0ff', '#2c70b4'),
    'slot-rare': slot('#fff2a0', '#c06c0c'),
    banner: banner('#8c2616', '#ac3c24', '#64180e', '#ffd084'),
    'banner-loss': banner('#46325c', '#5e4678', '#2c1e40', '#c4aedc'),
    coin: coin(), ember: emberGem(), blade: bladeGem(), heart: heartGem(), burst: burst(),
    'gem-common': diamond(RAMP.steel), 'gem-uncommon': diamond(RAMP.ice), 'gem-rare': diamond(RAMP.fire),
    seal: round(RAMP.red), 'seal-holo': round(RAMP.magic), 'seal-golden': round(RAMP.gold),
    badge: round(['#170a06', '#3a2414', '#56381f', '#7c542e', '#e8c080']),
    'crystal-full': crystal(true), 'crystal-empty': crystal(false),
    nameplate: nameplate(), counter: counter(), woodwork: woodwork(), vellum: vellum(), shield: shield(),
    ...Object.fromEntries(Object.entries(GLYPHS).map(([name, rows]) => [name, glyph(rows)])),
    ...Object.fromEntries(PAIR_COLORS.map((c, i) => [`pair-${i + 1}`, chip(mix(c, '#ffffff', .62), mix(c, INK, .45), mix(c, INK, .18), mix(c, INK, .5))])),
    'pt-plate': box({ w: 14, h: 14, cut: 3, rings: [inked, ['#ffe8a0', '#a8701c'], inked], fills: ['#4a3422', '#2c1c10'] }),
    mark: brackets(),
    'ring-oval': ring('oval', RAMP.gold), 'ring-spell': ring('spell', RAMP.gold), 'ring-aura': ring('aura', RAMP.gold),
    'ring-chef': ring('portrait', RAMP.iron), 'ring-boss': ring('portrait', RAMP.leather), 'ring-gold': ring('portrait', RAMP.gold),
    'ring-circle': ring('circle', RAMP.gold), 'ring-circle-loss': ring('circle', RAMP.ash),
  };
  return out;
}

export const colorTextures = color => ({ stone: stone(color), box: deckBox(color), frame: unitFrame(color), title: unitTitle(color), orb: round([INK, ...[.45, 0, -.35, -.7].map(t => mix((CARD_COLORS[color] || CARD_COLORS.iron)[0], t > 0 ? INK : '#ffffff', Math.abs(t)))]) });
export const CARD_COLOR_IDS = Object.keys(CARD_COLORS);

// --- In the browser ------------------------------------------------------------
function dataUrl(layer) {
  const c = document.createElement('canvas');
  c.width = layer.w;
  c.height = layer.h;
  const g = c.getContext('2d');
  const image = g.createImageData(layer.w, layer.h);
  layer.px.forEach((color, i) => { if (color) image.data.set([...channels(color), 255], i * 4); });
  g.putImageData(image, 0, 0);
  return `url("${c.toDataURL()}")`;
}

// Paint everything once and publish it to the stylesheet.
export function installPixelUi() {
  if (document.getElementById('hs-pixel-ui')) return;
  const rules = [
    ...Object.entries(textures()).map(([name, layer]) => `--px-${name}:${dataUrl(layer)};`),
    ...Object.keys(WINDOWS).map(kind => `--px-clip-${kind}:${windowClip(kind)};`),
  ];
  const colors = CARD_COLOR_IDS.map(color => `.is-hd .hs-c-${color}{${Object.entries(colorTextures(color)).map(([name, layer]) => `--px-${name}:${dataUrl(layer)};`).join('')}}`);
  const style = document.createElement('style');
  style.id = 'hs-pixel-ui';
  style.textContent = `.is-hd{${rules.join('')}}\n${colors.join('\n')}`;
  document.head.append(style);
}

// Smooth painted gradients become stepped, dithered ones.
export function dither(g, w, h, step = 13) {
  const image = g.getImageData(0, 0, w, h), data = image.data;
  for (let y = 0; y < h; y += 1) {
    for (let x = 0; x < w; x += 1) {
      const i = (y * w + x) * 4, nudge = (bayer(x, y) - .5) * step;
      for (let j = 0; j < 3; j += 1) data[i + j] = Math.round((data[i + j] + nudge) / step) * step;
    }
  }
  g.putImageData(image, 0, 0);
}

// --- Emoji, redrawn as pixel icons ----------------------------------------------
const EMOJI = /(?:\p{Emoji_Presentation}|\p{Extended_Pictographic}️|[🛡⚔❄🍽🗡🌶🌡])(?:️|\p{Emoji_Modifier}|‍\p{Extended_Pictographic}️?)*/gu;
const icons = new Map();

function pixelIcon(emoji) {
  if (icons.has(emoji)) return icons.get(emoji);
  const big = document.createElement('canvas');
  big.width = big.height = 96;
  const g = big.getContext('2d', { willReadFrequently: true });
  g.font = '64px "Segoe UI Emoji", "Noto Color Emoji", "Apple Color Emoji", sans-serif';
  g.textAlign = 'center';
  g.textBaseline = 'middle';
  g.fillText(emoji, 48, 52);
  const seen = g.getImageData(0, 0, 96, 96).data;
  let x0 = 96, y0 = 96, x1 = -1, y1 = -1;
  for (let y = 0; y < 96; y += 1) {
    for (let x = 0; x < 96; x += 1) {
      if (seen[(y * 96 + x) * 4 + 3] > 40) { x0 = Math.min(x0, x); x1 = Math.max(x1, x); y0 = Math.min(y0, y); y1 = Math.max(y1, y); }
    }
  }
  let url = null;
  if (x1 >= 0) {
    const size = 13, side = Math.max(x1 - x0, y1 - y0) + 1;
    const small = document.createElement('canvas');
    small.width = small.height = size;
    const s = small.getContext('2d', { willReadFrequently: true });
    s.imageSmoothingQuality = 'high';
    s.drawImage(big, x0 - (side - (x1 - x0 + 1)) / 2, y0 - (side - (y1 - y0 + 1)) / 2, side, side, 0, 0, size, size);
    const px = s.getImageData(0, 0, size, size).data;
    const layer = new Layer(size + 2, size + 2);
    for (let y = 0; y < size; y += 1) {
      for (let x = 0; x < size; x += 1) {
        const i = (y * size + x) * 4;
        if (px[i + 3] < 120) continue;
        const mean = (px[i] + px[i + 1] + px[i + 2]) / 3;
        const hex = [0, 1, 2].map(j => Math.max(0, Math.min(255, Math.round((mean + (px[i + j] - mean) * 1.2) / 51) * 51)).toString(16).padStart(2, '0')).join('');
        layer.set(x + 1, y + 1, `#${hex}`);
      }
    }
    url = dataUrl(inkAround(layer));
  }
  icons.set(emoji, url);
  return url;
}

function swapText(node) {
  const parent = node.parentElement;
  if (!parent || parent.closest('.hs-pi, script, style, textarea, option, svg, [data-card-json]')) return;
  const text = node.nodeValue;
  EMOJI.lastIndex = 0;
  if (!EMOJI.test(text)) return;
  const parts = [];
  let from = 0;
  EMOJI.lastIndex = 0; // matchAll starts where test() left off
  for (const match of text.matchAll(EMOJI)) {
    const url = pixelIcon(match[0]);
    if (!url) continue;
    if (match.index > from) parts.push(document.createTextNode(text.slice(from, match.index)));
    const icon = document.createElement('i');
    icon.className = 'hs-pi';
    icon.textContent = match[0];
    icon.style.setProperty('--i', url);
    parts.push(icon);
    from = match.index + match[0].length;
  }
  if (!parts.length) return;
  if (from < text.length) parts.push(document.createTextNode(text.slice(from)));
  // A lone text node is a flex item of its own; keep the pieces together as one.
  const display = getComputedStyle(parent).display;
  if (display.includes('flex') || display.includes('grid')) {
    const run = document.createElement('span');
    run.className = 'hs-pi-run';
    run.append(...parts);
    node.replaceWith(run);
  } else node.replaceWith(...parts);
}

function sweep(root) {
  if (root.nodeType === Node.TEXT_NODE) { swapText(root); return; }
  if (root.nodeType !== Node.ELEMENT_NODE) return;
  const walker = document.createTreeWalker(root, NodeFilter.SHOW_TEXT), found = [];
  while (walker.nextNode()) found.push(walker.currentNode);
  found.forEach(swapText);
}

// Keeps every emoji under the watched roots drawn as pixels until stop().
export function createIconSkin() {
  const roots = new Set();
  const observer = new MutationObserver(changes => {
    for (const change of changes) {
      if (change.type === 'characterData') swapText(change.target);
      else change.addedNodes.forEach(node => { if (node.isConnected) sweep(node); });
    }
  });
  return {
    watch(root) {
      if (!root || roots.has(root)) return;
      roots.add(root);
      sweep(root);
      observer.observe(root, { childList: true, subtree: true, characterData: true });
    },
    stop() {
      observer.disconnect();
      for (const root of roots) {
        root.querySelectorAll('.hs-pi').forEach(icon => icon.replaceWith(document.createTextNode(icon.textContent)));
        root.querySelectorAll('.hs-pi-run').forEach(run => run.replaceWith(...run.childNodes));
        root.normalize();
      }
      roots.clear();
    },
  };
}
