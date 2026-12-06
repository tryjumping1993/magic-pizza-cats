// Pixel art for the Enchantments and the cats with abilities (kds_cards_pixel.js merges
// this into CARD_ART). Each entry is [scene, (p, f, rand) => draw]; f is the idle frame.
import {
  INK, RAMP, COATS, E, R, P, L, U, Cut, And, turn, each, fill, solid, line, path, dots,
  gradient, glow, bloom, sparkle, motes, bayer, mix, flame, leaf, steam, heart, cat, catHead, plume, headband, pizza,
} from './kds_cards_pix.js';

const FUR = name => COATS[name].fur;

// --- Little shared props ------------------------------------------------------------
// A wooden counter along the bottom, lit from the top edge.
const counter = (g, y = 34) => {
  solid(g, R(-2, y, 44, 40 - y + 2), RAMP.wood, { edge: false, spec: false, depth: 1 });
  line(g, 0, y, 39, y, RAMP.wood[4]);
  line(g, 0, y + 1, 39, y + 1, RAMP.wood[3]);
  for (const [x, yy, n] of [[3, y + 3, 8], [20, y + 4, 10], [30, y + 2, 7]]) line(g, x, yy, x + n, yy, RAMP.wood[1]);
};

// Round a drawn solid into a cylinder: lit on the left, turning to shade on the right.
const cyl = (g, shape, x0, x1, ramp, lit = 3.4) => {
  each(g, shape, (x, y) => {
    if (!g.get(x, y)) return;
    const t = (x + .5 - x0) / (x1 - x0);
    const v = t < .1 ? 4 : lit - (t - .1) * 3.1, fr = v - Math.floor(v);
    const up = Math.max(0, Math.min(1, (fr - .35) / .3)) > bayer(x, y) ? 1 : 0;
    g.set(x, y, ramp[Math.max(1, Math.min(4, Math.floor(v) + up))]);
  });
};

const TOMATO = RAMP.red;

// A small chef's toque, set between the ears (placed from the middle of the head).
const chefHat = (s, x, y) => {
  solid(s, U(E(x - 3.6, y - 11.6, 3.4, 3), E(x + 3.6, y - 11.6, 3.4, 3), E(x, y - 12.6, 4.2, 3.6)), RAMP.white, { depth: 1, spec: false });
  solid(s, R(x - 5.6, y - 9.6, 11.2, 4), RAMP.white, { depth: 1, spec: false });
  dots(s, RAMP.white[1], [x - 2, y - 8], [x - 2, y - 7], [x + 2, y - 8], [x + 2, y - 7]);
};
const SPOON = RAMP.wood;
const BURLAP = ['#3a2a14', '#8c6a38', '#c49a58', '#e6c27c', '#fbe8b0'];

// A ribbon of smoke, wavering and widening as it climbs, thinning out at the top.
const smoke = (g, x0, f, ph, y0 = 8, y1 = 34) => {
  for (let y = y1; y >= y0; y -= 1) {
    const t = (y - y0) / (y1 - y0), x = Math.round(x0 + Math.sin(y / 3.2 + ph + f * 1.2) * (1.3 + (1 - t) * 1.5)), a = .3 + t * .9;
    if (bayer(x, y) < a) g.set(x, y, t > .5 ? '#a89cc4' : '#d4cce6');
    if (bayer(x + 1, y + 1) < a) g.set(x + 1, y, t > .5 ? '#cfc6e0' : '#ece6f6');
  }
};

// Puffs of smoke climbing from (x, y), each bigger and thinner than the last.
const puffs = (g, x, y, f, n = 4) => {
  for (let i = 0; i < n; i += 1) {
    const cx = x + Math.sin(i * 1.9 + f * 1.5) * 1.4, cy = y - i * 5 - (i % 2 ? f : 0), r = 1.7 + i * .7;
    each(g, E(cx, cy, r), (px, py) => { if (bayer(px, py) < 1 - i * .17) g.set(px, py, mix('#f2ecfa', '#8a7aa8', i / n)); });
  }
};

// A dithered veil: sets only some of a shape's pixels, so what is behind it shows through.
const haze = (g, shape, color, a, ox = 0) => each(g, shape, (x, y) => { if (bayer(x + ox, y) < (typeof a === 'function' ? a(x, y) : a)) g.set(x, y, color); });

// A soap bubble: a thin bright ring with a glint.
const bubble = (g, x, y, r, tint = '#d8f4ff') => {
  each(g, E(x, y, r), (px, py) => { if (bayer(px, py) < .5) g.set(px, py, mix(tint, '#6a8ab8', .2)); });
  fill(g, Cut(E(x, y, r), E(x, y, Math.max(.4, r - .9))), tint);
  dots(g, '#ffffff', [x - r * .45, y - r * .5]);
};

// A dark stainless backsplash, so warm things stand out of the scene's glow.
const panel = (g, x, y, w, h) => {
  const steel = RAMP.iron.map(c => mix(c, '#150822', .5));
  solid(g, R(x, y, w, h), steel, { depth: 1, spec: false });
  line(g, x + w / 2, y, x + w / 2, y + h - 1, steel[1]);
  for (const [dx, dy] of [[2, 2], [w - 3, 2], [2, h - 3], [w - 3, h - 3]]) dots(g, steel[4], [x + dx, y + dy]);
  return steel;
};

// A little fish-shaped treat, nose toward `dir`.
const fish = (g, x, y, ramp, dir = 1, k = 1) => {
  solid(g, E(x, y, 3.2 * k, 1.9 * k), ramp, { depth: 1, spec: false });
  solid(g, P([x - dir * 2.4 * k, y], [x - dir * 5 * k, y - 2.2 * k], [x - dir * 5 * k, y + 2.2 * k]), ramp, { depth: 1, spec: false });
  dots(g, ramp[0], [x + dir * 1.6 * k, y - .6 * k]);
  if (k > .8) line(g, x - dir * .4, y - 1, x - dir * .4, y + 1, ramp[1]);
};

// Round gold spectacles over a cat's eyes (placed from the middle of the head).
const specs = (s, x, y) => {
  for (const cx of [x - 5, x + 4]) {
    fill(s, Cut(E(cx, y - .4, 3.9, 3.6), E(cx, y - .4, 2.7, 2.4)), RAMP.gold[3]);
    dots(s, RAMP.gold[4], [cx - 2.6, y - 2.4], [cx - 3, y - 1.4]);
    dots(s, RAMP.gold[1], [cx + 2.8, y + 1.6]);
  }
  line(s, x - 1.4, y - 1.6, x + .4, y - 1.6, RAMP.gold[3]);
  line(s, x - 8.8, y - 1.6, x - 11.4, y - 3, RAMP.gold[2]);
  line(s, x + 8.2, y - 1.6, x + 10.8, y - 3, RAMP.gold[2]);
};

// A dollop of foam on a cat's head (placed from the middle of the head).
const dollop = (s, x, y) => {
  const FOAM = ['#5a78b4', '#b4cef0', '#eaf4ff', '#ffffff', '#ffffff'];
  solid(s, E(x - 2.6, y - 8.4, 3, 2.4), FOAM, { depth: 1, spec: false });
  solid(s, E(x + 2.8, y - 8.2, 2.8, 2.2), FOAM, { depth: 1, spec: false });
  solid(s, E(x, y - 10.4, 2.6, 2.2), FOAM, { depth: 1, spec: false });
  dots(s, '#bff0ff', [x + 3, y - 8]);
};

// A feather quill from (x0, y0) up to its tip at (x1, y1): a slim vane round a shaft.
const quill = (g, x0, y0, x1, y1, ramp) => {
  const d = Math.hypot(x1 - x0, y1 - y0), nx = -(y1 - y0) / d, ny = (x1 - x0) / d;
  const side = k => [0, .2, .4, .6, .8, .94, 1].map(t => {
    const w = k * 1.7 * Math.sin(Math.PI * Math.min(1, t * .92 + .08)) * (t > .15 ? 1 : .3);
    return [x0 + (x1 - x0) * t + nx * w, y0 + (y1 - y0) * t + ny * w];
  });
  solid(g, P(...side(1), ...side(-1).reverse()), ramp, { spec: false, depth: 1 });
  line(g, x0, y0, x1, y1, ramp[1]);
};

// Wisps of steam rising from (x, y).
const vapor = (g, x, y, f, n = 3) => {
  for (let i = 0; i < n; i += 1) {
    const x0 = x + (i - (n - 1) / 2) * 6.4;
    for (let k = 0; k < 12; k += 1) {
      if (k > 7 && k % 2) continue;
      const xx = Math.round(x0 + Math.sin(k / 3 + i * 1.9 + f * 1.4) * 1.3);
      g.set(xx, y - k - (i % 2) * 2, k < 4 ? '#fff6ec' : '#efe4ec');
      if (k > 1 && k < 9) g.set(xx + 1, y - k - (i % 2) * 2, '#cfc4dc');
    }
  }
};

// A pixel Z, size 3 to 5, for a sleeper's snore.
const stampZ = (g, x, y, n) => {
  const rows = ['zzzzz', '...zz', '..zz.', '.zz..', 'zzzzz'].map(r => r.slice(0, n)).slice(0, n);
  if (n === 3) rows.splice(0, 3, 'zzz', '.z.', 'zzz');
  if (n === 4) rows.splice(0, 4, 'zzzz', '..z.', '.z..', 'zzzz');
  rows.forEach((row, j) => [...row].forEach((c, i) => { if (c === 'z') { g.set(x + i + 1, y + j + 1, '#3a2060'); g.set(x + i, y + j, '#fffbe8'); } }));
};

// A witch's hat in leaf green with a gold buckle, the tip bent over (placed from the middle of the head).
const witchHat = (s, x, y) => {
  solid(s, P([x - 5.6, y - 8.2], [x - 3, y - 12.6], [x + .6, y - 16], [x + 6, y - 17.4], [x + 10.4, y - 14.4], [x + 5.4, y - 14.4], [x + 3.8, y - 11.4], [x + 5.6, y - 8.2]), RAMP.emerald, { depth: 2, spec: false });
  solid(s, E(x, y - 8, 11.6, 2.4), RAMP.emerald, { depth: 1, spec: false });
  fill(s, R(x - 5.4, y - 10.4, 11, 2.4), RAMP.gold[1]);
  dots(s, RAMP.gold[4], [x - 1, y - 10], [x, y - 10], [x - 1, y - 9], [x, y - 9]);
  leaf(s, x + 5, y - 9, 5, -.5);
};

export const PERM_ART = {
  // Sous Chef Cat: grey in a toque and apron, tasting the sauce off a wooden spoon.
  sous_chef: ['iron', (p, f) => {
    const s = p.s;
    glow(null, p.back, 22, 19, 14, '#ffd8a8', .5);
    cat(p, f, {
      coat: 'ash', mood: 'happy', x: 22, size: .9, hat: chefHat, whiskers: false,
      body: (sl, x) => {
        // Apron: white bib with a red hem and a pocket.
        solid(sl, P([x - 4, 26], [x + 4, 26], [x + 6.4, 36], [x - 6.4, 36]), RAMP.white, { depth: 1, spec: false });
        line(sl, x - 6, 35, x + 5, 35, '#c4343a');
        fill(sl, R(x - 3, 30, 6, 3), RAMP.white[3]);
        line(sl, x - 3, 30, x + 2, 30, RAMP.white[1]);
      },
    });
    line(p.front, 14, 24, 9, 23, '#e0dcea');
    line(p.front, 14, 26, 10, 27, '#e0dcea');
    // The spoon, a dab of sauce in it, held up to the muzzle.
    solid(p.front, L(1.8, [26.4, 28], [33, 36.4]), SPOON, { depth: 1, spec: false });
    solid(p.front, L(3.6, [23.6, 27.6], [26.2, 27]), SPOON, { depth: 1, spec: false });
    fill(p.front, L(2.2, [23.8, 27.4], [26, 26.8]), TOMATO[2]);
    dots(p.front, TOMATO[4], [24, 27]);
    dots(p.front, TOMATO[3], [26, 26]);
    solid(s, E(31.4, 33.4, 3.2, 2.8), FUR('ash'), { depth: 1, spec: false });
    dots(s, FUR('ash')[1], [30, 35], [32, 35]);
    // The pot, steaming.
    const pot = P([1.5, 27], [14, 27], [13.4, 39], [2.2, 39]);
    solid(s, pot, RAMP.steel, { depth: 3, spec: false });
    cyl(s, pot, 1.5, 14, RAMP.steel);
    solid(s, E(7.8, 27, 6.8, 2), RAMP.steel, { depth: 1, spec: false });
    fill(s, E(7.8, 27.2, 5.6, 1.2), TOMATO[2]);
    dots(s, TOMATO[4], [5 + f, 27], [9, 27 - f]);
    line(s, 2, 34, 13, 34, RAMP.steel[1]);
    for (const [x0, x1] of [[1.5, -.5], [14, 16]]) solid(s, L(1.6, [x0, 29], [x1, 30], [x1, 33]), RAMP.steel, { depth: 1, spec: false });
    steam(p.front, 8, 25, f);
    sparkle(p, p.front, 36, 9 - f, 2, '#fff6cc');
  }],

  // Grill Cat: an orange cat behind a smoking grill, spatula up, the char marks coming along.
  grill_cat: ['marinara', (p, f, rand) => {
    const s = p.s;
    // A steel backsplash behind him so the orange coat stands out of the glow, utensils on a rail.
    const steel = RAMP.iron.map(c => mix(c, '#150822', .5));
    solid(p.back, R(2, -2, 36, 33), steel, { depth: 1, spec: false });
    each(p.back, R(3, 18, 34, 12), (x, y) => { if (bayer(x, y) < (y - 18) / 16) p.back.set(x, y, mix(p.back.get(x, y) || steel[2], '#ff7a1e', .38)); });
    line(p.back, 20, 0, 20, 29, steel[1]);
    for (const [x, y] of [[4, 2], [35, 2], [4, 27], [35, 27]]) dots(p.back, steel[4], [x, y]);
    line(p.back, 3, 4, 36, 4, steel[3]);
    cat(p, f, { coat: 'orange', mood: 'happy', x: 20, y: -3, size: .94, tail: false });
    // Red neckerchief.
    solid(s, P([15.4, 23.4], [24.6, 23.4], [20, 29.4]), RAMP.red, { depth: 1, spec: false });
    dots(s, RAMP.red[4], [16.4, 24]);
    // The grill: a black trough, fire glowing up through the bars.
    solid(s, P([0, 33], [40, 33], [39, 40], [1, 40]), RAMP.black, { depth: 2, spec: false });
    line(s, 1, 34, 38, 34, RAMP.black[4]);
    for (const x of [7, 17, 27, 35]) line(s, x, 37, x + 3, 37, RAMP.black[1]);
    gradient(s, R(1, 30, 38, 3), [RAMP.fire[4], RAMP.fire[3], RAMP.fire[2], RAMP.fire[1]], (x, y) => (y - 30) / 3 + Math.abs(x - 20) / 60);
    for (let x = 2; x < 39; x += 3) line(s, x, 30, x, 32, '#1a0c0c');
    line(s, 0, 29, 39, 29, RAMP.iron[3]);
    // Sausage, a pepper and a pepperoni on the bars, seared and ticked with char.
    solid(s, L(4.6, [4, 27], [13, 27]), RAMP.sauce, { depth: 1, spec: false });
    for (const x of [6, 9, 12]) dots(s, '#2a0a0a', [x, 25.6], [x + 1, 26.6], [x, 27.6]);
    dots(s, RAMP.sauce[4], [5, 25.6]);
    solid(s, E(32, 27.4, 3.8, 2.6), RAMP.leaf, { depth: 1, spec: false });
    for (const x of [30, 33]) dots(s, RAMP.leaf[0], [x, 26.2], [x, 28.2]);
    dots(s, RAMP.leaf[4], [30, 25.6]);
    solid(s, E(37, 28, 2.4, 1.8), TOMATO, { depth: 1, spec: false });
    // Paws on the rail, one gripping the spatula held high.
    solid(s, L(1.8, [26.6, 28], [34, 14]), RAMP.wood, { depth: 1, spec: false });
    solid(s, P(...turn(35.2, 10.4, .3, [[-3.4, -3.6], [3.4, -3.6], [3.4, 3.6], [-3.4, 3.6]])), RAMP.steel, { depth: 1, spec: false });
    dots(s, RAMP.steel[0], [34, 8], [36, 8], [34, 10], [36, 10]);
    solid(s, E(26.4, 28.4, 3, 2.2), FUR('orange'), { depth: 1, spec: false });
    solid(s, E(14.6, 28.6, 3, 2.2), FUR('orange'), { depth: 1, spec: false });
    flame(p, s, 2, 31, 5, 7, f);
    flame(p, s, 22, 31, 5, 6, 1 - f);
    puffs(p.front, 8, 24, f, 3);
    motes(p, p.front, rand, 6, ['#ffd45a', '#ff7a1e'], [3, 6, 37, 24], f);
  }],

  // Herb Witch: a brown cat in a leaf-green witch hat, stirring a cauldron of green brew.
  herb_witch: ['basil', (p, f, rand) => {
    const s = p.s;
    // A bunch of herbs hung up to dry.
    line(s, 5, 0, 5, 5, '#c8b078');
    for (const [a, len, ramp] of [[1.15, 10, RAMP.olive], [2.0, 10, RAMP.olive], [1.4, 12, RAMP.leaf], [1.75, 12, RAMP.leaf], [1.57, 14, RAMP.emerald]]) leaf(s, 5, 6, len, a, ramp);
    fill(s, R(3, 5, 5, 2), RAMP.red[2]);
    dots(s, '#d49cff', [3, 18], [8, 18], [5, 21]);
    cat(p, f, { coat: 'druid', mood: 'glow', x: 19, y: -3, size: .8, tail: false, hat: witchHat });
    // The cauldron, brew to the brim, and the spoon stirring it.
    const pot = U(E(20, 35.6, 16.4, 5.8), R(3.6, 31, 32.8, 4.6));
    solid(s, pot, RAMP.black, { depth: 2, spec: false });
    cyl(s, pot, 3.6, 36.4, RAMP.black, 3);
    for (const x of [8, 32]) solid(s, R(x - 1.5, 38, 3, 2), RAMP.black, { depth: 1, spec: false });
    solid(s, E(20, 31, 15, 3.6), RAMP.black, { depth: 1, spec: false });
    gradient(s, E(20, 31.2, 13.2, 2.5), [RAMP.leaf[4], RAMP.leaf[3], RAMP.leaf[2]], (x, y) => Math.hypot(x - 20, (y - 31.2) * 3) / 13);
    path(s, RAMP.black[4], [6, 33], [9, 35.2], [13, 36.2]);
    for (const [x, y, r] of [[12 + f, 30.4, 1.5], [17, 31.6 - f, 1.1], [29, 30.6, 1.2]]) {
      fill(s, E(x, y, r, r * .8), RAMP.leaf[4]);
      dots(s, '#ffffff', [x - r * .4, y - r * .4]);
    }
    solid(s, L(1.8, [25 + f, 31], [35, 14]), RAMP.wood, { depth: 1, spec: false });
    solid(s, L(3.2, [27, 33], [32, 24.6]), FUR('druid'), { depth: 1, spec: false });
    solid(s, E(33, 22.8, 2.8, 2.5), FUR('druid'), { depth: 1, spec: false });
    solid(s, E(9.4, 31.4, 2.8, 2), FUR('druid'), { depth: 1, spec: false });
    // Green vapour curling up off the brew, and a few bubbles.
    for (const [x, ph] of [[8, 0], [34, 2]]) {
      for (let y = 29; y > 13; y -= 1) {
        const xx = Math.round(x + Math.sin(y / 3 + ph + f * 1.3) * 1.6);
        if (bayer(xx, y) < .2 + (y - 13) / 24) p.front.set(xx, y, (y + xx) % 3 ? '#a8f0a0' : '#e4ffcc');
      }
    }
    for (const [x, y, r] of [[4, 22 - f, 1.4], [37, 18 - f, 1.1], [3, 14 - f, 1]]) {
      fill(p.front, E(x, y, r), '#c8ffc0');
      dots(p.front, '#ffffff', [x - r * .5, y - r * .5]);
    }
    sparkle(p, p.front, 36, 7 + f, 1, '#e4ff9a');
  }],

  // Nap Tabby: a round sleepy tabby on a flour sack, snoring in a warm glow.
  nap_tabby: ['mozzarella', (p, f, rand) => {
    const s = p.s, fur = FUR('forest'), flour = RAMP.cream;
    bloom(p, 20, 6, 9, '#ffd070');
    // The sack lying on its side, flour-white with a printed band, the neck cinched with twine.
    const sack = U(E(19.6, 33.4, 16.2, 6.4), P([33, 29.6], [38.6, 27.4], [38.6, 38.8], [33, 37.4]));
    solid(s, sack, flour, { depth: 3, spec: false });
    for (const y of [34, 37]) line(s, 5, y, 31, y, RAMP.red[2]);
    each(s, sack, (x, y) => { if (s.get(x, y) && (x * 3 + y) % 5 === 0 && bayer(x, y) < .4) s.set(x, y, flour[1]); });
    line(s, 33.4, 29.4, 33.4, 38, '#a04a2c');
    path(s, flour[4], [4, 32], [7, 29.4]);
    solid(s, E(12, 35.4, 2.6, 2), RAMP.sauce, { depth: 1, spec: false });
    solid(s, E(26, 35.4, 2.6, 2), RAMP.leaf, { depth: 1, spec: false });
    // The cat: a round loaf of back, the tail laid across the front, the head on its paws.
    solid(s, E(22.4, 21.4, 10.2, 8.2), fur, { depth: 3, spec: false });
    for (const a of [-2.3, -1.95, -1.6, -1.25, -.9, -.55]) {
      const x0 = 22.4 + Math.cos(a) * 10.2, y0 = 21.4 + Math.sin(a) * 8.2, x1 = 22.4 + Math.cos(a) * 6, y1 = 21.4 + Math.sin(a) * 4.6;
      line(s, x0, y0, x1, y1, fur[0]);
      line(s, x0 + 1, y0, x1 + 1, y1, fur[1]);
    }
    dots(s, fur[4], [17, 15], [18, 14.4], [23, 12.8]);
    plume(s, fur, [[32, 28.2], [28.6, 29.8], [24, 30.2], [20, 29.6]], [2.4, 2.8, 2.8, 2.2], { ring: ['#120804', '#2a1408', '#4a2a12', '#6a4424', '#a07a44'], band: 3 });
    catHead(p, 14, 23, 'forest', { mood: 'calm', size: .76, tabby: true });
    // Eyes shut: a little downturned curve each, over what the head drew.
    fill(s, R(8, 21, 4, 4), fur[2]);
    fill(s, R(16, 21, 4, 4), fur[2]);
    dots(s, INK, [8, 23], [9, 24], [10, 24], [11, 23], [16, 23], [17, 24], [18, 24], [19, 23]);
    for (const [x, y, z] of [[25, 8, 3], [29, 4, 4], [33, 0, 5]]) stampZ(p.front, x + f, y - f, z);
    for (const [x, y] of [[4, 24], [36, 22], [8, 12], [34, 12]]) p.front.set(x, y + (x % 2 ? f : -f), '#fffbe8');
  }],
  // Pizza Stone: a thick baking stone glowing at the rim, a pie on it, the heat shimmering up.
  pizza_stone: ['iron', (p, f, rand) => {
    const s = p.s, ST = RAMP.stone;
    bloom(p, 20, 30, 17, '#ff6a14');
    // The slab: a cylinder lit from the left, then the top face.
    const side = U(E(20, 32.4, 17.4, 6.2), R(2.6, 27.4, 34.8, 5));
    solid(s, side, ST, { depth: 2, spec: false });
    cyl(s, side, 2.6, 37.4, ST, 3.2);
    haze(s, R(3, 34, 34, 5), RAMP.fire[2], (x, y) => (y - 33) / 7);
    solid(s, E(20, 27.4, 17.4, 6.6), ST, { edge: false, depth: 1, spec: false, flat: true });
    fill(s, E(20, 27.4, 17.4, 6.6), ST[3]);
    fill(s, Cut(E(20, 27.4, 17.4, 6.6), E(20, 27.9, 16.6, 6)), ST[4]);
    haze(s, E(20, 28, 16, 5.6), ST[2], (x, y) => .25 + (y - 24) / 12);
    // The hot ring, bright inside, dithered out into the stone.
    gradient(s, Cut(E(20, 27.6, 15.4, 5.7), E(20, 27.6, 12.4, 4.4)), [RAMP.fire[4], RAMP.fire[3], RAMP.fire[2]], (x, y) => 1 - Math.abs(Math.hypot((x - 20) / 15.4, (y - 27.6) / 5.7) - .86) * 5);
    haze(s, Cut(E(20, 27.6, 16.6, 6.2), E(20, 27.6, 15.2, 5.6)), RAMP.fire[1], .5, f);
    // The pie, a little domed, bubbling.
    pizza(s, 20, 26.8, 10, .42);
    for (const [x, y] of [[16, 25], [24.4, 27.6]]) p.front.set(x, y + f * 0, '#fff6cc');
    steam(p.front, 20, 21, f);
    // Heat shimmer: a few wavering threads of air rising off the stone.
    for (const [x, ph] of [[9, 0], [16, 2], [24, 4], [31, 1]]) {
      for (let y = 20; y > 5; y -= 1) {
        const xx = Math.round(x + Math.sin((y + f * 2.4) / 2.6 + ph) * 1.7);
        if (bayer(xx, y) < .95 - (20 - y) / 18) p.front.set(xx, y, y % 3 ? '#ffc880' : '#fff0c8');
      }
    }
    motes(p, p.front, rand, 8, ['#ffe27a', '#ff8a2a', '#ffffff'], [3, 6, 37, 30], f);
  }],

  // Heat Lamp: a lamp on a stalk over the pass, its beam laid hot across a waiting pie.
  heat_lamp: ['marinara', (p, f, rand) => {
    const s = p.s;
    panel(p.back, 2, -2, 36, 34);
    // The beam, thick as dither near the bulb, thinning as it spreads onto the pass.
    const cone = P([18.6, 16], [25.4, 16], [41, 32], [3, 32]);
    haze(p.back, cone, '#ffb43a', (x, y) => .74 - (y - 16) / 44 + (f ? .06 : 0), f);
    haze(p.back, And(cone, P([20.4, 16], [23.6, 16], [32, 32], [12, 32])), '#fff0a0', (x, y) => .62 - (y - 16) / 34, f + 1);
    line(p.back, 18.6, 16, 3, 31, '#ffc25a');
    line(p.back, 25.4, 16, 41, 31, '#ffc25a');
    bloom(p, 22, 26, 12, '#ff8a1e');
    // The pass: a steel shelf with a screen tray, and the pie on it.
    solid(s, R(-1, 31, 42, 9), RAMP.steel, { depth: 1, spec: false });
    line(s, 0, 31, 39, 31, RAMP.steel[4]);
    line(s, 0, 32, 39, 32, RAMP.steel[3]);
    for (const x of [6, 17, 28, 38]) line(s, x, 35, x + 2, 35, RAMP.steel[1]);
    solid(s, E(22, 30.4, 14, 3.8), RAMP.iron, { depth: 1, spec: false });
    pizza(s, 22, 29.6, 12, .34);
    // The lamp: a stalk up from the pass, an arm, a small conical shade with the bulb glowing under it.
    solid(s, R(34, 10, 2.6, 22), RAMP.steel, { depth: 1, spec: false });
    solid(s, L(2.2, [35.2, 10.4], [35.2, 7.4], [26, 6.4], [22, 7.4]), RAMP.steel, { depth: 1, spec: false });
    solid(s, E(35.2, 31.4, 3.6, 1.2), RAMP.steel, { depth: 1, spec: false });
    solid(s, P([17.4, 15], [20, 9.2], [24, 9.2], [26.6, 15]), RAMP.steel, { depth: 2, spec: false });
    line(s, 19, 11.4, 20.6, 10, RAMP.steel[4]);
    solid(s, E(22, 15.2, 6, 1.6), RAMP.iron, { depth: 1, spec: false });
    fill(s, E(22, 15.8, 4.2, 1.4), f ? RAMP.fire[4] : '#ffe9a0');
    fill(s, E(22, 16, 2.4, .9), '#ffffff');
    bloom(p, 22, 17, 5 + f, '#ff8a1e');
    // Heat wobbling off the pie, a spark or two.
    for (const x of [14, 22, 30]) for (let y = 25; y > 18; y -= 1) {
      const xx = Math.round(x + Math.sin((y + f * 2) / 1.7 + x) * 1);
      if (bayer(xx, y) < .3) p.front.set(xx, y, '#ffe9b0');
    }
    sparkle(p, p.front, 6, 22 - f, 1, '#fff0a0');
    motes(p, p.front, rand, 4, ['#ffd45a', '#ffffff'], [4, 14, 38, 28], f);
  }],

  // Recipe Box: a wooden card box, index cards standing up in it, counters of light drifting above.
  recipe_box: ['oven', (p, f, rand) => {
    const s = p.s;
    glow(p, p.back, 20, 20, 14, '#ffe4a0', .22);
    // The back of the box, then the cards fanning up out of it, tabs in four colours.
    solid(s, P([6, 26], [34, 26], [33, 22], [7, 22]), RAMP.wood, { depth: 1, spec: false });
    const card = (bx, ty, lean, w, tab, head) => {
      const at = y => bx + lean * (27 - y) / (27 - ty);
      solid(s, P([bx, 27], [bx + w, 27], [bx + w + lean, ty], [bx + lean, ty]), RAMP.cream, { depth: 1, spec: false });
      if (tab) fill(s, R(Math.round(bx + lean) + 1, ty - 2, w - 2, 2.4), tab);
      for (let y = ty + 2; y < 25; y += 3) line(s, Math.round(at(y)) + 1, y, Math.round(at(y)) + w - 1, y, y === ty + 2 ? '#d0443c' : '#8aaed8');
      return at;
    };
    [[7, 15, -1, 5, '#e84a4a'], [11.6, 13, -1, 5, null], [16, 16, 0, 5, '#ffd23c'], [21, 14, 1, 5, null], [25.6, 16, 1, 5, '#4ac8ff'], [29.6, 18, 2, 4, null]].forEach(([bx, ty, lean, w, tab], i) => card(bx, ty - (f && i % 2 ? 1 : 0), lean, w, tab));
    // One card drawn halfway out and tipped over, a tomato inked on it.
    card(16.4, 7 - f, 3, 8, '#6ad86a');
    line(s, 19, 12 - f, 23, 11 - f, '#d0443c');
    // The front of the box: planks and a brass label holder.
    solid(s, R(4, 26, 32, 12), RAMP.wood, { depth: 2, spec: false });
    line(s, 5, 26, 34, 26, RAMP.wood[4]);
    line(s, 5, 32, 34, 32, RAMP.wood[1]);
    for (const x of [9, 24, 31]) line(s, x, 33, x + 3, 33, RAMP.wood[1]);
    solid(s, R(13, 27.8, 14, 5.4), RAMP.gold, { depth: 1, spec: false });
    fill(s, R(14.6, 29.2, 10.8, 2.6), RAMP.cream[3]);
    path(s, '#b84a3a', [16, 30.6], [18, 29.8], [20, 31.2], [22, 29.8], [24, 30.8]);
    for (const [x, y] of [[5, 27], [34, 27], [5, 36.6], [34, 36.6]]) fill(s, R(x - 1, y - 1, 2.4, 2.4), RAMP.gold[3]);
    // Counter pips, floating up out of the box.
    for (const [x, y, c] of [[6, 7, '#7aff9a'], [34, 8, '#7ad8ff'], [29, 2, '#ffe27a']]) {
      const dy = x % 2 ? -f : f;
      fill(p.front, P([x, y + dy - 2], [x + 2, y + dy], [x, y + dy + 2], [x - 2, y + dy]), c);
      dots(p.front, '#ffffff', [x, y + dy - 1]);
      bloom(p, x, y + dy, 3, c);
    }
    sparkle(p, p.front, 4, 17 - f, 1, '#ffffff');
    sparkle(p, p.front, 36, 20 + f, 1, '#e4faff');
    motes(p, p.front, rand, 4, ['#ffffff', '#c4f0ff'], [3, 3, 37, 20], f);
  }],

  // Catnip Garden: a raised bed of grey-green catnip in flower, a ginger tail waving out of it.
  catnip_garden: ['basil', (p, f, rand) => {
    const s = p.s;
    const SAGE = ['#142a1c', '#3c6a48', '#6c9a70', '#9cc496', '#d8f0c8'];
    // Tall flower spikes standing over the bush, whorls of lilac up each stem.
    for (const [x, top] of [[17, 7], [23.5, 11], [35, 12]]) {
      line(s, x, top, x, 24, SAGE[2]);
      for (let y = top; y < top + 8; y += 3) dots(s, y % 2 ? '#d8b8ff' : '#f0e0ff', [x - 1, y], [x + 1, y], [x, y - 1]);
      dots(s, '#ffffff', [x, top - 1]);
    }
    // The tail, rising out of the middle of the bush, tip swaying.
    plume(s, FUR('orange'), [[10, 26], [9.6, 20.4], [8.4 + f * .6, 15], [9.4 + f, 10.4], [12.4 + f * 1.8, 8]], [2.5, 2.7, 2.7, 2.5, 2.1], { ring: ['#3a1008', '#9c3410', '#c8581c', '#e87a2a', '#ffb870'], band: 3 });
    dots(s, '#fff2d8', [12 + f * 1.8, 7], [13 + f * 1.8, 7.6]);
    // The bush: a heap of round, silvery clumps with the heart-shaped leaves showing on them.
    const clumps = [[7, 27, 6.4, 5.4], [14.4, 23.4, 7.6, 6.6], [22.5, 21.6, 8, 7.4], [30, 23.6, 7.6, 6.8], [35, 28, 5.6, 5], [20, 28, 11, 6]];
    for (const [x, y, rx, ry] of clumps) solid(s, E(x, y, rx, ry), SAGE, { depth: 2, spec: false });
    clumps.forEach(([x, y, rx, ry], i) => {
      for (let k = 0; k < 4; k += 1) {
        const a = rand() * 6.28, d = rand() * .55;
        leaf(s, x + Math.cos(a) * rx * d, y + Math.sin(a) * ry * d - 1, 4.4 + rand() * 2, -1.57 + (rand() - .5) * 2.4, (i + k) % 3 ? SAGE : RAMP.olive);
      }
    });
    // Little white and lilac flowers dotted over it.
    for (const [x, y] of [[8, 22], [13, 17], [19, 14], [25, 16], [31, 19], [36, 24], [11, 28], [28, 26], [17, 22]]) dots(s, (x + y) % 2 ? '#e8d4ff' : '#ffffff', [x, y], [x + 1, y + 1]);
    // The bed: planks, nails, a lip of dark earth.
    solid(s, R(1, 30.6, 38, 12), RAMP.wood, { depth: 2, spec: false });
    fill(s, R(2, 30.6, 36, 1.8), '#2a1608');
    dots(s, '#4a2c14', [6, 31], [14, 31], [25, 31], [33, 31]);
    line(s, 1, 35, 38, 35, RAMP.wood[1]);
    line(s, 2, 36, 37, 36, RAMP.wood[3]);
    for (const [x, y] of [[3, 33], [36, 33], [3, 38.4], [36, 38.4]]) dots(s, RAMP.wood[4], [x, y]);
    sparkle(p, p.front, 32, 7 + f, 2, '#e4ff9a');
    sparkle(p, p.front, 5, 17 - f, 1, '#ffffff');
    sparkle(p, p.front, 36, 14 + f, 1, '#d8c4ff');
    motes(p, p.front, rand, 5, ['#e4ff7a', '#ffffff', '#d8c4ff'], [3, 4, 37, 27], f);
  }],

  // Warm Welcome: an armchair by the oven, a bowl of milk laid out on the mat, a heart rising.
  warm_welcome: ['mozzarella', (p, f, rand) => {
    const s = p.s, LEA = RAMP.leather, PORC = ['#2c2a52', '#7c80b4', '#cfd6ee', '#f2f6ff', '#ffffff'];
    bloom(p, 18, 20, 15, '#ffd070');
    // The chair: a rounded back, tufted, deep arms, a plump cream cushion on little wooden feet.
    const back = U(E(14.6, 14, 9.6, 7.4), R(5, 14, 19.2, 15));
    solid(s, back, LEA, { depth: 3, spec: false });
    for (const [x, y] of [[11, 12], [18, 12], [8, 17], [14.6, 17], [21, 17]]) { dots(s, LEA[0], [x, y]); dots(s, LEA[3], [x - 1, y - 1]); }
    for (const x of [3.4, 22.6]) {
      solid(s, U(E(x + 2.8, 22.4, 3.6, 3.4), R(x - .8, 22.4, 7.2, 12)), LEA, { depth: 2, spec: false });
      line(s, x + 1.4, 20.6, x + 4.4, 20.6, LEA[4]);
    }
    solid(s, R(7.6, 27, 14, 5.4), RAMP.cream, { depth: 2, spec: false });
    line(s, 8.6, 27, 20, 27, RAMP.cream[4]);
    line(s, 8, 31, 21, 31, RAMP.cream[1]);
    fill(s, R(7.6, 32.4, 14, 3.6), LEA[2]);
    line(s, 7.6, 32.4, 20.6, 32.4, LEA[1]);
    // A knitted blanket over one arm.
    solid(s, P([22.4, 21.4], [28, 22.4], [28.4, 33], [24.4, 34], [24, 27]), RAMP.pink, { depth: 1, spec: false });
    for (const y of [25, 29]) line(s, 24.4, y, 27.6, y, RAMP.cream[3]);
    for (const x of [3.4, 23.6]) solid(s, R(x, 35, 3.4, 3), RAMP.wood, { depth: 1, spec: false });
    // The doormat, woven coir with a paw printed on it, and the bowl of milk beside it.
    const COIR = ['#2a1a0c', '#6a4a28', '#a07840', '#c8a060', '#e8c88c'];
    solid(s, P([1, 37.6], [39, 37.6], [40, 40], [0, 40]), COIR, { depth: 1, spec: false });
    line(s, 2, 38.4, 38, 38.4, COIR[4]);
    dots(s, COIR[0], [11, 39], [13, 39], [15, 39]);
    solid(s, Cut(E(32.4, 33.6, 5.8, 4), R(25, 28, 15, 5.6)), PORC, { depth: 1, spec: false });
    solid(s, E(32.4, 33.4, 6, 2.2), PORC, { depth: 1, spec: false });
    fill(s, E(32.4, 33.6, 4.6, 1.4), '#fffaf0');
    dots(s, '#ffffff', [30, 33], [31, 33]);
    line(s, 28, 36.4, 36, 36.4, RAMP.royal[2]);
    // The heart, drifting up off the milk, and a few motes of warmth.
    heart(p.front, 30, 20 - f * 2);
    bloom(p, 32.5, 22.5 - f * 2, 4, '#ff7a8a');
    heart(p.front, 26, 11 - f);
    sparkle(p, p.front, 5, 7 + f, 2, '#fff6cc');
    sparkle(p, p.front, 36, 8 - f, 1, '#ffffff');
    motes(p, p.front, rand, 5, ['#fff6a0', '#ffe27a'], [3, 3, 37, 30], f);
  }],

  // Cat Tree: a carpeted tower, a sisal post, platforms to flop on and a mouse on a string.
  cat_tree: ['iron', (p, f, rand) => {
    const s = p.s, CP = RAMP.teal, SI = RAMP.dough;
    // A flat-topped carpet platform: lit top face, shaded front, a pale lip.
    const slab = (x0, x1, y, t, skew = 2) => {
      solid(s, R(x0 - skew, y + skew, x1 - x0 + skew * 2, t), CP, { depth: 1, spec: false });
      solid(s, P([x0, y], [x1, y], [x1 + skew, y + skew], [x0 - skew, y + skew]), CP, { depth: 1, spec: false, edge: false });
      fill(s, P([x0 + 1, y + .5], [x1 - 1, y + .5], [x1, y + skew - .5], [x0, y + skew - .5]), CP[3]);
      haze(s, P([x0 + 1, y + .5], [x1 - 1, y + .5], [x1, y + skew - .5], [x0, y + skew - .5]), CP[4], .3);
      line(s, x0 - skew, y + skew, x1 + skew, y + skew, CP[4]);
    };
    // The post, wrapped in sisal rope.
    solid(s, R(16.6, 11, 7, 24), SI, { depth: 2, spec: false });
    each(s, R(16.6, 11, 7, 24), (x, y) => {
      const rope = (x + y * 1) % 4;
      s.set(x, y, x > 21.4 ? (rope < 2 ? SI[1] : SI[2]) : (rope < 2 ? SI[2] : SI[3]));
      if ((x + y) % 4 === 3) s.set(x, y, SI[1]);
    });
    // Platforms: top perch, the right-hand shelf, the low left bed, and the base.
    slab(6, 33, 9, 3);
    solid(s, E(20, 8, 6, 2.4), RAMP.cream, { depth: 1, spec: false });
    slab(24, 36, 21, 3);
    slab(2, 15, 26, 3);
    solid(s, R(1, 36, 38, 3), CP, { depth: 1, spec: false });
    slab(4, 35, 33, 3, 2);
    line(s, 3, 38, 36, 38, CP[1]);
    // The mouse, hanging on a string from the perch, swinging.
    path(s, '#e8d8b8', [10, 15], [10 + f, 20], [10 + f * 2, 24]);
    const mx = 10 + f * 2;
    solid(s, E(mx, 26, 2.8, 2), RAMP.rat, { depth: 1, spec: false });
    solid(s, E(mx - 1.6, 24.2, 1.2, 1.2), RAMP.pink, { depth: 1, spec: false });
    dots(s, INK, [mx + 1, 25.6]);
    dots(s, RAMP.pink[3], [mx - 3.4, 27], [mx - 4.4, 27.8]);
    // Little paw prints on the lower carpet.
    for (const [x, y] of [[9, 35], [14, 36], [27, 35]]) {
      dots(s, CP[0], [x, y], [x - 1, y - 2], [x + 1, y - 2], [x, y - 3]);
      dots(s, CP[0], [x, y - 1]);
    }
    sparkle(p, p.front, 33, 4 + f, 2, '#fff6cc');
    sparkle(p, p.front, 3, 14 - f, 1, '#ffffff');
    motes(p, p.front, rand, 5, ['#ffd45a', '#ff8a1e'], [3, 8, 37, 30], f);
  }],

  // Sizzling Griddle: a flat-top spitting oil round the pepperoni cups, steam going up.
  sizzling_griddle: ['marinara', (p, f, rand) => {
    const s = p.s;
    panel(p.back, 2, -2, 36, 17);
    // The flat-top, seasoned near black with a sheen, on a steel front with its knobs and the fire below.
    solid(s, R(1, 14.4, 38, 2.2), RAMP.steel, { depth: 1, spec: false });
    const top = P([2, 16.6], [38, 16.6], [40, 33], [0, 33]);
    fill(s, top, '#10131c');
    gradient(s, top, ['#10131c', '#1c2030', '#2c3448', '#1c2030'], (x, y) => (y - 16) / 17 + Math.abs(x - 20) / 90);
    haze(s, P([6, 18], [12, 18], [6, 32], [1, 32]), '#4a5470', .4);
    haze(s, P([28, 18], [31, 18], [29, 32], [24, 32]), '#4a5470', .28);
    line(s, 0, 33, 39, 33, RAMP.steel[4]);
    solid(s, R(-1, 33.6, 42, 4.4), RAMP.steel, { depth: 1, spec: false });
    for (const x of [9, 31]) {
      solid(s, E(x, 35.8, 2.4, 2), RAMP.iron, { depth: 1, spec: false });
      dots(s, RAMP.fire[2], [x, 34.8]);
    }
    gradient(s, R(0, 38, 40, 3), [RAMP.fire[3], RAMP.fire[2], RAMP.fire[1]], (x, y) => (y - 38) / 3);
    // Pepperoni cups curling up at the rim, a pool of grease shining in each: small at the back, big at the front.
    for (const [x, y, r] of [[9, 22, 3.4], [20, 20.8, 3.4], [31, 22, 3.4], [6.6, 29.2, 4.8], [17.6, 29.8, 5], [28.6, 29.4, 4.8], [36, 25, 3.2]]) {
      solid(s, E(x, y, r, r * .66), RAMP.sauce, { depth: 1, spec: false });
      fill(s, E(x + .3, y + .6, r * .66, r * .38), '#5a0e10');
      fill(s, E(x + .2, y + .4, r * .5, r * .26), '#b83a1c');
      dots(s, '#ffd870', [x - r * .3 + (f ? 1 : 0), y + .2], [x + r * .2 - (f ? 1 : 0), y + .6]);
      path(s, RAMP.sauce[4], [x - r * .8, y - r * .1], [x - r * .4, y - r * .5]);
    }
    // Droplets of oil thrown up, a different set of them each frame.
    [[5, 18], [13, 15], [24, 16], [34, 17], [27, 11], [11, 25], [21, 25]].forEach(([x, y], i) => {
      const k = (i + f) % 2, dy = k ? -3 : 0, dx = k ? (x < 20 ? -1 : 1) : 0;
      fill(p.front, E(x + dx, y + dy, .9, 1.2), RAMP.cheese[3]);
      dots(p.front, '#ffffff', [x + dx, y + dy - 1]);
      if (k) dots(p.front, RAMP.cheese[1], [x + dx * 2, y + dy + 2]);
    });
    for (const [x, y] of [[8, 20], [19, 19], [32, 21], [15, 27], [26, 27]]) sparkle(null, p.front, x + (f ? 1 : 0), y - (f ? 1 : 0), 1, '#fff0b0');
    vapor(p.front, 20, 12, f);
    motes(p, p.front, rand, 3, ['#ffd45a', '#ffffff'], [3, 2, 37, 10], f);
  }],

  // Lucky Collar: a red collar hung up by a hook, a gold bell and a four-leaf clover charm swinging.
  lucky_collar: ['iron', (p, f, rand) => {
    const s = p.s, LE = RAMP.crimson;
    bloom(p, 27, 29, 8, '#9aff9a');
    // The hook it hangs from.
    solid(s, L(2, [20, 0], [20, 4]), RAMP.gold, { depth: 1, spec: false });
    // The collar: a ring of red leather, a line of stitching round it, a gold buckle.
    const ring = Cut(E(20, 14, 14.4, 10.6), E(20, 14.4, 11.4, 7.8));
    solid(s, ring, LE, { depth: 1, spec: false });
    for (let a = 0; a < 6.28; a += .5) dots(s, a < 3.1 ? LE[4] : LE[3], [20 + Math.cos(a) * 12.9, 14.2 + Math.sin(a) * 9.1]);
    solid(s, R(9.6, 6, 5.6, 4.6), RAMP.gold, { depth: 1, spec: false });
    fill(s, R(11, 7.4, 2.8, 1.8), LE[1]);
    line(s, 9.6, 8.6, 15, 8.6, RAMP.gold[4]);
    // Bell and charm swing together from rings at the bottom of the loop.
    const sw = f ? 1 : 0;
    for (const x of [14, 26.4]) dots(s, RAMP.gold[3], [x, 22], [x + 1, 22], [x + .5 + sw * .5, 23.4]);
    const bx = 13.6 + sw * .6;
    solid(s, E(bx, 28, 3.6, 3.6), RAMP.gold, { depth: 1 });
    line(s, bx - 3, 28.8, bx + 3, 28.8, RAMP.gold[0]);
    dots(s, RAMP.gold[0], [bx, 30.4], [bx, 31]);
    dots(s, RAMP.gold[4], [bx - 1.6, 26.4]);
    // The four-leaf clover: four plump lobes round a notch, a stem curling down.
    const cx = 26.8 + sw, cy = 30.4;
    for (const [dx, dy] of [[-2.7, -2.7], [2.7, -2.7], [-2.7, 2.7], [2.7, 2.7]]) {
      solid(s, E(cx + dx, cy + dy, 2.8, 2.6), RAMP.leaf, { depth: 1, spec: false });
      dots(s, RAMP.leaf[4], [cx + dx - 1, cy + dy - 1]);
      dots(s, RAMP.leaf[1], [cx + dx * 1.7, cy + dy * 1.7]);
    }
    dots(s, RAMP.leaf[0], [cx, cy - 1], [cx - 1, cy], [cx, cy], [cx, cy + 1]);
    dots(s, RAMP.gold[3], [cx, cy]);
    path(s, RAMP.leaf[1], [cx, cy + 5], [cx + 1, cy + 7], [cx + 3, cy + 8]);
    sparkle(p, p.front, 33 + sw, 23 - f, 2, '#e4ffb0');
    sparkle(p, p.front, 6, 24 + f, 1, '#ffffff');
    sparkle(p, p.front, 11 + sw, 24, 1, '#fff6cc');
    motes(p, p.front, rand, 6, ['#b8ff9a', '#fff6a0', '#ffffff'], [4, 6, 36, 36], f);
  }],

  // Treat Jar: a glass jar of fish-shaped treats, a cork in it, a few spilled on the shelf.
  treat_jar: ['iron', (p, f, rand) => {
    const s = p.s, ICE = RAMP.ice;
    bloom(p, 18, 24, 11, '#bfe8ff');
    counter(s, 34);
    // The jar, dark through the glass, a rim of bright glass round it.
    const body = P([8.4, 17.4], [10.6, 13.6], [25.4, 13.6], [27.6, 17.4], [27.6, 32], [26, 34], [10, 34], [8.4, 32]);
    fill(s, body, '#0e1a2c');
    haze(s, body, '#2a4a70', .3);
    // Fish-shaped treats packed in: orange, gold and toasted brown.
    const TREAT = [RAMP.orange, RAMP.gold, RAMP.crust];
    [[14.6, 18.6, 1, 0], [23.2, 19, -1, 1], [13.4, 22.4, -1, 1], [21.6, 23, 1, 0], [15, 26, 1, 2], [23.4, 26.4, -1, 0], [13.4, 29.6, -1, 0], [21.4, 30, 1, 1], [18, 32.4, -1, 2]].forEach(([x, y, d, c]) => fish(s, x, y, TREAT[c], d));
    // The glass over them: a lit edge, a streak of shine, a shaded side.
    const inner = P([9.6, 17.8], [11.2, 14.6], [24.8, 14.6], [26.4, 17.8], [26.4, 31.6], [25.4, 32.8], [10.6, 32.8], [9.6, 31.6]);
    fill(s, Cut(body, inner), ICE[3]);
    line(s, 9, 18, 9, 31, ICE[4]);
    line(s, 11, 17, 11, 24, ICE[4]);
    dots(s, ICE[4], [11, 26], [11, 28]);
    line(s, 27, 18, 27, 31, ICE[2]);
    line(s, 11, 33, 25, 33, ICE[2]);
    // The neck with twine and a tag, and the cork.
    solid(s, R(11, 10.6, 14, 3.6), ICE, { depth: 1, spec: false });
    line(s, 11, 11.6, 24, 11.6, '#c89a5a');
    dots(s, '#e8c88c', [12, 12.6], [13, 13.6], [23, 12.6], [24, 13.6]);
    solid(s, P([22.6, 12.6], [26.6, 12.6], [27, 17.6], [23, 17.6]), RAMP.cream, { depth: 1, spec: false });
    fish(s, 24.8, 15.2, RAMP.orange, -1, .6);
    const CORK = ['#3a2410', '#7a5230', '#b07c48', '#d8a468', '#f4cc90'];
    solid(s, R(12.4, 5, 11.2, 6), CORK, { depth: 1, spec: false });
    dots(s, CORK[1], [14, 8], [18, 6], [21, 9], [16, 9]);
    line(s, 13, 5, 22, 5, CORK[4]);
    // A few spilled out along the shelf.
    fish(s, 32, 32.4, RAMP.orange, 1);
    fish(s, 36.4, 31, RAMP.gold, -1);
    fish(s, 4.6, 32.6, RAMP.crust, -1);
    fish(s, 31, 36.4, RAMP.gold, -1);
    // The glint of a sparkle on the glass.
    sparkle(p, p.front, 12, 18 - f, 2 - f, '#ffffff');
    sparkle(p, p.front, 34, 24 + f, 1, '#fff6cc');
    sparkle(p, p.front, 5, 10, 1, '#c4f0ff');
    motes(p, p.front, rand, 4, ['#ffffff', '#ffd45a'], [3, 3, 37, 24], f);
  }],

  // Open Kitchen: a pass-through window onto the lit kitchen, the cook's silhouette inside, a pie on the sill.
  open_kitchen: ['mozzarella', (p, f, rand) => {
    const s = p.s;
    // Frame, then the opening, glowing hearth-orange, brightest behind the cook's head.
    solid(s, R(1, 3, 38, 30), RAMP.wood, { depth: 2, spec: false });
    const hole = R(4, 6, 32, 21);
    gradient(s, hole, ['#fff0b0', '#ffc050', '#e8781c', '#a84010', '#5a1c0c'], (x, y) => Math.hypot((x - 22) / 17, (y - 17) / 12));
    for (let y = 9; y < 27; y += 5) haze(s, R(4, y, 32, 1), '#7a2c0c', .4);
    // A ticket rail with the orders hanging off it, pans on the far wall.
    solid(s, R(4, 7, 13, 1.6), RAMP.steel, { depth: 1, spec: false, edge: false });
    for (const [x, c] of [[6, '#d0443c'], [10, '#3a6cc8'], [14, '#3a8c4c']]) {
      const sw = f && x === 10 ? 1 : 0;
      solid(s, R(x + sw, 8.8, 3, 5 + (x === 10 ? 1 : 0)), RAMP.cream, { depth: 1, spec: false });
      line(s, x + sw + 1, 10.4, x + sw + 1, 12.4, c);
    }
    line(s, 31, 6, 31, 11, RAMP.black[3]);
    solid(s, E(31, 15, 4, 4), RAMP.black, { depth: 1, spec: false });
    solid(s, L(2, [34, 15], [36, 13]), RAMP.black, { depth: 1, spec: false });
    dots(s, RAMP.black[4], [29.4, 13.6], [29.4, 14.6]);
    // The cook, in silhouette against the glow: toque, ears, two bright eyes, a tail flicking.
    const sil = '#26091a';
    fill(s, U(E(22, 18.6, 5.4, 4.8), P([16.4, 17], [16.6, 10.8], [20.8, 14.6]), P([27.6, 17], [27.4, 10.8], [23.2, 14.6]), E(22, 28.4, 8, 7.4)), sil);
    fill(s, U(E(22, 10.2, 4.6, 3), R(18, 11, 8, 3)), '#4a1c2a');
    path(s, '#ff9a3a', [17.4, 10.8], [20.8, 14.6]);
    path(s, '#ff9a3a', [26.6, 10.6], [23.2, 14.6]);
    line(s, 18, 11, 25, 11, '#6a2c32');
    path(s, sil, [28, 25], [31 + f, 22.6], [32 + f * 1.4, 19]);
    dots(s, '#ffe66a', [19.6, 18.6], [20.6, 18.6], [23.4, 18.6], [24.4, 18.6]);
    // The sill with a pie on it and a service bell, steam rising.
    solid(s, R(0, 26.4, 40, 3.6), RAMP.wood, { depth: 1, spec: false });
    line(s, 0, 26.4, 39, 26.4, RAMP.wood[4]);
    solid(s, R(1, 30, 38, 4), RAMP.wood, { depth: 2, spec: false });
    line(s, 2, 31, 37, 31, RAMP.wood[1]);
    pizza(s, 12.6, 26.4, 9, .36);
    solid(s, Cut(E(32, 27.4, 3.8, 3.4), R(27, 27.4, 10, 5)), RAMP.steel, { depth: 1, spec: false });
    solid(s, R(28, 27.2, 8, 1.8), RAMP.steel, { depth: 1, spec: false });
    dots(s, RAMP.gold[3], [31, 23.6], [32, 23.6]);
    for (const x of [9, 15]) path(p.front, '#fff2d8', [x, 22 - f], [x + 1, 20 - f], [x - 1, 18 - f], [x, 16 - f]);
    sparkle(p, p.front, 36, 21 - f, 1, '#fff0b0');
    sparkle(p, p.front, 4, 19 + f, 1, '#fff0b0');
  }],

  // Wake of Whiskers: a candle on a little shrine, a paw-print plaque, and a ghost of a cat in its smoke.
  wake_of_whiskers: ['truffle', (p, f, rand) => {
    const s = p.s, ST = ['#120a1c', '#3a2c4c', '#5e4c78', '#8a76a8', '#c0aedc'];
    bloom(p, 20, 20, 9, '#ffb45a');
    // The ghost cat in the smoke: a sitting cat, ears up and tail curled, pale lavender, thinning to wisps at its foot.
    const sw = f ? 1 : 0;
    const ghost = U(E(19.6 + sw, 7.4, 5, 4.2), P([14.8 + sw, 7], [15.4 + sw, .6], [19.4 + sw, 4.2]), P([24.6 + sw, 7], [24, .6 + 0], [20.4 + sw, 4.2]),
      P([16 + sw, 10.6], [23.6 + sw, 10.6], [26.4 + sw * .6, 17.4], [12.8 + sw * .6, 17.4]), L(2.4, [25.4, 16.6], [29 + sw, 14.8], [30 + sw * 1.4, 10.4], [28.4 + sw * 1.4, 7.6]));
    each(p.front, ghost, (x, y) => {
      if (y > 15 && bayer(x, y) > .85 - (y - 15) * .22) return;
      const edge = !ghost.has(x - .5, y + .5) || !ghost.has(x + .5, y - .5) || !ghost.has(x + 1.5, y + .5);
      p.front.set(x, y, edge ? '#f6f0ff' : (x + y) % 5 === 0 ? '#c8aef2' : '#b496e6');
    });
    dots(p.front, '#3a1c70', [17.6 + sw, 7.2], [18.6 + sw, 7.2], [21.6 + sw, 7.2], [22.6 + sw, 7.2]);
    dots(p.front, '#8a5ad0', [20 + sw, 9.4]);
    for (let y = 18; y < 21; y += 1) p.front.set(Math.round(19.6 + Math.sin(y * 1.1 + f * 1.6) * 1.2), y, '#d8c8f4');
    // The shrine: two steps of dark stone, and the pedestal with the paw-print plaque.
    solid(s, R(4, 33, 32, 6), ST, { depth: 2, spec: false });
    line(s, 4, 33, 35, 33, ST[4]);
    solid(s, R(9, 26, 22, 7), ST, { depth: 2, spec: false });
    line(s, 9, 26, 30, 26, ST[4]);
    solid(s, R(12.4, 27.6, 15.2, 4.4), ['#08040e', '#1c1228', '#2c1e3c', '#4a3866', '#8a76a8'], { depth: 1, spec: false });
    dots(s, '#d8c4ff', [19, 30.4], [20, 30.4], [21, 30.4], [19.6, 31], [20.4, 31], [17.8, 29.2], [19, 28.4], [21, 28.4], [22.4, 29.2]);
    // The candle: wax, a drip down one side, a flame that wavers.
    solid(s, R(17.6, 20, 4.8, 6), RAMP.cream, { depth: 1, spec: false });
    dots(s, RAMP.cream[4], [18.4, 21], [18.4, 22]);
    line(s, 21, 20, 21, 23, RAMP.cream[2]);
    dots(s, RAMP.cream[4], [21, 23.6]);
    flame(p, p.front, 20, 20, 4, 6.4, f);
    // Two small candles on the lower step.
    for (const x of [8, 32]) {
      solid(s, R(x - 1.6, 28.6, 3.2, 4.4), RAMP.cream, { depth: 1, spec: false });
      flame(p, p.front, x, 28.6, 3, 4.4, 1 - f);
    }
    // Offerings: a little fish, some flowers.
    fish(s, 28.6, 36, RAMP.orange, -1);
    for (const [x, y] of [[6, 35.4], [8.6, 36.6], [11, 35.2]]) {
      dots(s, '#ffffff', [x, y], [x + 1, y], [x, y - 1], [x, y + 1]);
      dots(s, RAMP.gold[3], [x, y]);
    }
    motes(p, p.front, rand, 5, ['#e09aff', '#ffd8a0', '#ffffff'], [3, 20, 37, 32], f);
  }],

  // Dough Altar: a floury slab with a rolling pin across it and a ball of dough, a ring of runes glowing round it.
  dough_altar: ['truffle', (p, f, rand) => {
    const s = p.s, ST = RAMP.stone;
    // The ring of runes on the floor, lit violet, a glyph every few steps.
    fill(p.back, Cut(E(20, 31.4, 18.6, 5.8), E(20, 31.4, 17.2, 4.8)), '#b46af2');
    haze(p.back, Cut(E(20, 31.4, 19.8, 6.6), E(20, 31.4, 18.4, 5.8)), '#d482ff', .5, f);
    haze(p.back, E(20, 31.4, 17, 4.6), '#58168e', .6, f);
    for (let i = 0; i < 12; i += 1) {
      const a = i / 12 * Math.PI * 2 + .26, x = 20 + Math.cos(a) * 18, y = 31.4 + Math.sin(a) * 5.3;
      dots(p.front, '#fadcff', [x, y - 1], [x, y], [x, y + 1]);
      if (i % 3 === 0) dots(p.front, '#fadcff', [x + 1, y - 1]);
      if (i % 3 === 1) dots(p.front, '#fadcff', [x - 1, y]);
      if (i % 3 === 2) dots(p.front, '#fadcff', [x + 1, y + 1], [x - 1, y - 1]);
    }
    bloom(p, 20, 31, 13, '#b45aff');
    // The slab: a block of pale stone, top face lit, flour spilled over its edge.
    solid(s, R(7, 25, 26, 7), ST, { depth: 2, spec: false });
    solid(s, P([11, 18], [29, 18], [33, 25], [7, 25]), ST, { depth: 1, spec: false, edge: false });
    fill(s, P([11.6, 18.8], [28.4, 18.8], [31.8, 24.4], [8.2, 24.4]), ST[3]);
    haze(s, P([11.6, 18.8], [28.4, 18.8], [31.8, 24.4], [8.2, 24.4]), ST[4], .4);
    line(s, 8, 25, 32, 25, ST[4]);
    for (const x of [11, 21, 28]) line(s, x, 28, x + 3, 28, ST[1]);
    haze(s, P([9, 25], [26, 25], [23, 29], [12, 29]), '#fffbe8', .5);
    // The dough: a smooth round ball on the left, a dent from a thumb, flour on it.
    solid(s, E(15.6, 15.6, 6.4, 5.6), RAMP.dough, { depth: 2 });
    dots(s, RAMP.dough[1], [16.6, 16.4], [17.6, 15.6]);
    haze(s, E(15.6, 14.4, 4.4, 2.8), '#ffffff', .4);
    // The rolling pin laid across the front of the slab, handles at both ends.
    solid(s, R(14, 21.4, 15, 3.4), RAMP.wood, { depth: 1, spec: false });
    solid(s, R(9.4, 22.2, 5, 1.8), RAMP.wood, { depth: 1, spec: false });
    solid(s, R(28.6, 22.2, 5, 1.8), RAMP.wood, { depth: 1, spec: false });
    line(s, 15, 21.4, 28, 21.4, RAMP.wood[4]);
    // A little pile of flour.
    solid(s, Cut(E(28, 19.6, 3.6, 2.6), R(22, 19.6, 12, 4)), RAMP.white, { depth: 1, spec: false });
    // Motes of dough-light drifting up out of the ring.
    for (const [x, y] of [[8, 14], [14, 7], [33, 12], [30, 5], [21, 4]]) {
      p.front.set(x, y - (f && x % 2 ? 1 : 0), '#fadcff');
      p.light.set(x, y, '#d482ff');
    }
    sparkle(p, p.front, 10, 5 + f, 2, '#e8c4ff');
    sparkle(p, p.front, 35, 19 - f, 1, '#ffffff');
    motes(p, p.front, rand, 5, ['#e09aff', '#fadcff'], [3, 3, 37, 22], f);
  }],

  // Ledger Cat: a lean shadow cat in round spectacles, a tall ledger beside him, a quill and a coin or two.
  ledger_cat: ['truffle', (p, f, rand) => {
    const s = p.s, LEA = RAMP.leather, PAGES = RAMP.cream;
    cat(p, f, { coat: 'shadow', mood: 'fierce', x: 24, size: .88, girth: .86, hat: specs });
    // The ledger: a tall book tipped back, spine ribbed in gold on the left, the page block showing on top and right.
    solid(s, P([1, 16.4], [13, 13], [16.4, 11.4], [4.4, 14.8]), PAGES, { depth: 1, spec: false });
    solid(s, P([13, 13], [16.4, 11.4], [16.4, 35.6], [13, 37.2]), PAGES, { depth: 1, spec: false });
    for (let y = 14; y < 36; y += 3) line(s, 14.6, y - 1, 14.6, y + .6, PAGES[1]);
    solid(s, P([1, 16.4], [13, 13], [13, 37.2], [1, 39.6]), LEA, { depth: 2, spec: false });
    fill(s, P([1, 16.4], [4, 15.5], [4, 38.7], [1, 39.6]), LEA[1]);
    for (const y of [19, 24, 32, 37]) line(s, 1, y, 4, y - .8, RAMP.gold[3]);
    fill(s, Cut(P([5.4, 17.8], [12, 15.8], [12, 35], [5.4, 37]), P([6.4, 19], [11, 17.6], [11, 33.8], [6.4, 35.2])), RAMP.gold[2]);
    fill(s, P([7, 22.4], [10.4, 21.4], [10.4, 28], [7, 29]), PAGES[3]);
    for (const [y, w] of [[24.4, 2.4], [26.2, 2.4], [28, 1.6]]) line(s, 7.6, y, 7.6 + w, y - .7, '#6a5a8a');
    dots(s, RAMP.gold[4], [4.4, 16.4], [12, 13.8]);
    path(s, '#d0443c', [11, 37], [11, 39.4]);
    // The quill, held up in the paw, its nib dark with ink.
    quill(s, 30, 29, 37.6, 12.4, ['#2a2040', '#8a80b0', '#cfc8e8', '#f2eeff', '#ffffff']);
    dots(s, '#1c1030', [29.4, 29], [29.2, 30], [29, 31]);
    solid(s, E(30, 29.4, 2.8, 2.4), FUR('shadow'), { depth: 1, spec: false });
    // Coins stacked on the right, one standing, and a glint.
    for (const [x, y] of [[33.4, 37.4], [33.4, 35.2], [33.4, 33]]) solid(s, E(x, y, 3.6, 1.7), RAMP.gold, { depth: 1, spec: false });
    solid(s, E(37.2, 36.4, 2.6, 2.6), RAMP.gold, { depth: 1, spec: false });
    dots(s, RAMP.gold[0], [37, 36], [37, 37]);
    dots(s, RAMP.gold[4], [36, 35.4]);
    sparkle(p, p.front, 33, 29 - f, 1 + f, '#fff6b0');
    sparkle(p, p.front, 6, 7 + f, 1, '#e8c4ff');
    motes(p, p.front, rand, 4, ['#ffe27a', '#fadcff'], [14, 4, 30, 12], f);
  }],

  // Foam Cat: a pale cat sitting in a heap of foam, bubbles drifting up.
  foam_cat: ['oven', (p, f, rand) => {
    const s = p.s, FOAM = ['#5a78b4', '#b4cef0', '#eaf4ff', '#ffffff', '#ffffff'];
    cat(p, f, { coat: 'cream', mood: 'cute', x: 20, y: -2, size: .9, tail: false, hat: dollop });
    // The heap: round, shiny bubbles piled round and in front of him.
    const lumps = [[3, 32, 5.2], [10, 29.8, 4.6], [30.4, 29.4, 4.4], [37, 31, 4.8], [24, 29.2, 3.6], [15, 28.6, 3], [7, 35, 5], [15.6, 35.4, 5.4], [24.6, 35.6, 5.6], [33, 36, 5.2], [20, 31.6, 4], [38, 38, 4]];
    lumps.forEach(([x, y, r], i) => {
      const bob = f && i % 3 === 0 ? -1 : 0;
      solid(s, E(x, y + bob, r, r * .94), FOAM, { depth: 1 });
      dots(s, i % 2 ? '#ffd0ec' : '#bff0ff', [x + r * .4, y + bob + r * .3], [x + r * .5, y + bob + r * .1]);
    });
    // Bubbles floating up, wobbling between the frames.
    for (const [x, y, r, tint] of [[5, 22, 2.6, '#bff0ff'], [34, 18, 2.2, '#ffd0ec'], [30, 8, 3, '#d8f4ff'], [9, 11, 2, '#c8ffe0'], [36, 26, 1.6, '#ffffff'], [13, 4, 1.6, '#ffd0ec'], [24, 4, 1.2, '#bff0ff']]) {
      bubble(p.front, x + (f ? 1 : -1) * (r > 2 ? 1 : 0), y - (f ? 2 : 0), r, tint);
    }
    sparkle(p, p.front, 7, 5 + f, 2, '#ffffff');
    sparkle(p, p.front, 36, 4 - f, 1, '#d8f4ff');
  }],

  // Pilot Light: the small blue-and-gold flame that never goes out, burning in a dark oven.
  pilot_light: ['marinara', (p, f, rand) => {
    const s = p.s, lean = f ? 1 : 0;
    // The oven cavity, warm at the heart and black in the corners, in a steel frame.
    gradient(s, R(1, 2, 38, 36), ['#8a3416', '#4a1c10', '#220e0c', '#0e0608'], (x, y) => Math.hypot((x - 20) / 22, (y - 30) / 26));
    solid(s, Cut(R(-1, 0, 42, 40), R(2, 3, 36, 34)), RAMP.steel.map(c => mix(c, '#150822', .45)), { depth: 1, spec: false });
    // A wire rack above, warm along its undersides, a loaf proving on it.
    for (const y of [12, 13]) line(s, 3, y, 36, y, y === 12 ? RAMP.iron[3] : RAMP.iron[1]);
    for (let x = 6; x < 36; x += 5) line(s, x, 12, x, 15, RAMP.iron[2]);
    haze(s, R(3, 14, 33, 2), '#ff8a2a', .45);
    solid(s, Cut(E(25, 11, 7, 5.4), R(16, 11, 18, 6)), RAMP.crust, { depth: 1, spec: false });
    for (const x of [21.4, 25, 28.6]) path(s, RAMP.crust[4], [x - 1, 8], [x + 1, 10.4]);
    // The burner: a cast-iron ring on the floor of the oven, ports round its crown.
    solid(s, P([2, 28], [38, 28], [38, 37], [2, 37]), ['#050304', '#120a0a', '#1e100e', '#34201a', '#6a3a28'], { depth: 1, spec: false, edge: false });
    solid(s, E(20, 32.8, 12.6, 4.2), RAMP.iron, { depth: 2, spec: false });
    solid(s, E(20, 32.4, 8.8, 2.6), RAMP.black, { depth: 1, spec: false, edge: false });
    for (let a = 0; a < 6.28; a += .56) dots(s, Math.sin(a) > -.2 ? RAMP.iron[4] : RAMP.iron[0], [20 + Math.cos(a) * 10.6, 32.8 + Math.sin(a) * 3.2]);
    solid(s, E(21, 32.6, 3.2, 1.3), RAMP.iron, { depth: 1, spec: false });
    // The pilot: a thin steel tube from the front, a small flame at its end beside the crown.
    solid(s, L(1.8, [3, 37], [8, 35.4], [11.4, 31.4]), RAMP.steel, { depth: 1, spec: false });
    const fx = 11.4;
    fill(p.front, P([fx - 2.2, 30.6], [fx + 2.2, 30.6], [fx + 1.6, 27.2], [fx + .8 + lean, 21.4], [fx - .4 + lean * .5, 26.2], [fx - 1.8, 28]), RAMP.fire[2]);
    fill(p.front, P([fx - 1.2, 30.6], [fx + 1.2, 30.6], [fx + .9, 27.6], [fx + .3 + lean * .8, 24], [fx - .4 + lean * .4, 27]), RAMP.fire[3]);
    fill(p.front, P([fx - 1.8, 30.6], [fx + 1.8, 30.6], [fx + 1.4, 28.4], [fx - 1.4, 28.4]), '#3a78ff');
    fill(p.front, E(fx, 29.8, 1.1, 1.3), '#bfe4ff');
    dots(p.front, RAMP.fire[4], [fx + lean * .6, 25], [fx + lean * .3, 26]);
    bloom(p, fx, 28.4, 6, '#6aa8ff');
    bloom(p, fx + 4, 29, 16 + lean, '#ff8a2a');
    sparkle(p, p.front, 5, 22 + lean, 1, '#ffd890');
    sparkle(p, p.front, 34, 24 - lean, 1, '#ffd890');
    motes(p, p.front, rand, 4, ['#ffd45a', '#ff8a2a'], [6, 15, 30, 27], f);
  }],

  // Sourdough Culture: a big glass crock of bubbling starter, its gingham cover half slid off.
  sourdough_culture: ['basil', (p, f, rand) => {
    const s = p.s, ICE = RAMP.ice;
    counter(s, 34);
    bloom(p, 18, 24, 10, '#e8ffc8');
    // The crock: dark through the glass, starter filling the lower two thirds, domed and pocked.
    const body = P([7, 14.4], [9, 12], [27, 12], [29, 14.4], [29, 32], [27.4, 34], [8.6, 34], [7, 32]);
    fill(s, body, '#0e2418');
    const mass = P([8, 20.4], [28, 20.4], [28, 32.4], [26.8, 33.4], [9.2, 33.4], [8, 32.4]);
    fill(s, mass, '#f2e6c4');
    gradient(s, mass, ['#fff6dc', '#f2e6c4', '#d8c498', '#b89c68'], (x, y) => (x - 8) / 20 * .8 + (y - 20) / 30 * .3);
    solid(s, E(18, 20.4, 10.4, 2.6), RAMP.dough, { depth: 1, spec: false, edge: false });
    fill(s, E(18, 20.4, 9.4, 1.8), '#fff6dc');
    for (const [x, y, r] of [[12, 24, 2], [18, 26.6, 2.4], [24, 24.4, 1.8], [14, 30, 2.4], [22, 30.4, 2], [10.6, 27.4, 1.3], [26, 28.2, 1.5], [17, 22.6, 1.3], [27.4, 31.6, 1.1]]) {
      fill(s, Cut(E(x, y, r + .8), E(x, y, Math.max(.4, r - .3))), '#8c6a38');
      fill(s, E(x, y, Math.max(.4, r - .3)), '#fff6dc');
      dots(s, '#ffffff', [x - r * .4, y - r * .5]);
    }
    for (const [x, y, r] of [[12, 20.4, 1.4], [20, 20, 1.2], [24, 20.6, 1.6]]) {
      fill(s, E(x, y - (f ? 1 : 0), r, r), '#fffaf0');
      dots(s, '#d8c498', [x + 1, y + 1 - (f ? 1 : 0)]);
    }
    // A red band on the glass marks where it started the day, and the glass shows round it.
    line(s, 7, 27.4, 29, 27.4, '#d0443c');
    line(s, 7, 28.4, 29, 28.4, '#8a1c1c');
    const inner = P([8.2, 14.8], [9.8, 13], [26.2, 13], [27.8, 14.8], [27.8, 31.6], [26.8, 32.8], [9.2, 32.8], [8.2, 31.6]);
    fill(s, Cut(body, inner), ICE[3]);
    line(s, 8, 16, 8, 30, ICE[4]);
    dots(s, ICE[4], [10, 15], [11, 15]);
    line(s, 28, 16, 28, 30, ICE[2]);
    line(s, 9, 33, 27, 33, ICE[2]);
    // The gingham cloth, slipping off the right of the rim and hanging down the side.
    const cloth = P([15, 11.4], [29.6, 11.4], [32, 15], [32.6, 22], [30.4, 25.4], [28.6, 22.6], [27, 25.8], [25, 20.4], [20, 14.4]);
    solid(s, cloth, RAMP.cream, { depth: 1, spec: false });
    each(s, cloth, (x, y) => {
      if (!s.get(x, y) || s.get(x, y) === RAMP.cream[0]) return;
      const a = (x >> 1) & 1, b = (y >> 1) & 1;
      s.set(x, y, a && b ? '#c8342c' : a || b ? '#f09088' : '#fff6ee');
    });
    path(s, '#8a1c1c', [20, 14.6], [25, 20.6], [27, 26]);
    // A wooden spoon on the counter, a dusting of flour.
    solid(s, L(1.6, [31, 37.4], [38, 34.6]), RAMP.wood, { depth: 1, spec: false });
    solid(s, E(30, 37.6, 2.6, 1.6), RAMP.wood, { depth: 1, spec: false });
    haze(s, E(18, 37.4, 12, 1.6), '#fffbe8', .5);
    // Bubbles climbing out of the open half, a few pips of light.
    for (const [x, y, r] of [[12, 9, 2.2], [17, 4, 1.6], [10, 3, 1.2], [21, 8.4, 1.4]]) bubble(p.front, x + (f ? 1 : 0), y - (f ? 2 : 0), r, '#e4ffd8');
    sparkle(p, p.front, 5, 20 + f, 1, '#e4ff9a');
    sparkle(p, p.front, 34, 6 - f, 2, '#ffffff');
    motes(p, p.front, rand, 4, ['#e4ff7a', '#ffffff'], [3, 4, 37, 20], f);
  }],

};
