// Pixel art for Pizza Cards' HD-2D mode. Every card, enemy and hero is a 40x40
// 16-bit illustration with a two-frame idle, composed once and cached; HD-2D's
// part is the soft bloom laid over the pixels as they are scaled up. Markup only
// ever holds <canvas data-art="..."> placeholders, which hydrate() fills in.
//
// Keys: card:<cardId>  foe:<spriteKey>  hero:chef  back  pack:<0|1>
//
// Imported by kds_cards_hd.js with a ?v= query: bump it there when this changes
// (and the ?v= below when kds_cards_pix.js does).
import {
  N, INK, RAMP, SCENES, Layer, E, R, P, L, U, Cut, And, turn, each, fill, solid, line, path, dots, stamp,
  outline, rimLight, gradient, glow, bloom, sparkle, motes, rays, bayer, mix, channels, seeded,
  pizza, slice, skillet, sword, flame, crystal, leaf, steam, coin, heart, bolt, skull,
  batWings, featherWings, cape, toque, goggles, hood, helm, crown, strawHat, headband, halo,
  eyes, mouth, cat, catHead, rodent, bird, dragon, face,
} from './kds_cards_pix.js';
import { CAT_ART } from './kds_cards_art_cats.js';
import { MENU_ART } from './kds_cards_art_menu.js';
import { PERM_ART } from './kds_cards_art_perm.js';

const streaks = (layer, color, ...rows) => rows.forEach(([y, x0, x1]) => {
  line(layer, x0, y, x1, y, color);
  layer.set(x1 + 1, y, '#ffffff');
});

const horns = (layer, x, y) => {
  for (const d of [-1, 1]) solid(layer, P([x + d * 3, y - 8], [x + d * 5, y - 14], [x + d * 10, y - 17], [x + d * 7, y - 12], [x + d * 7, y - 7]), RAMP.dough, { spec: false, depth: 1 });
};

const apron = ramp => (layer, x) => {
  solid(layer, P([x - 5, 27], [x + 5, 27], [x + 7, 40], [x - 7, 40]), ramp, { spec: false, depth: 1 });
  line(layer, x - 5, 27, x - 7, 24, ramp[1]);
  line(layer, x + 4, 27, x + 6, 24, ramp[1]);
  line(layer, x - 3, 33, x + 2, 33, ramp[1]);
};

// A very small cat for crowds and reflections.
function kitten(p, layer, x, y, coat, f = 0) {
  const k = { orange: RAMP.orange, cream: RAMP.cream, gold: RAMP.gold, iron: RAMP.iron }[coat] || RAMP.orange;
  solid(layer, E(x, y + 7 + f, 4, 4), k, { spec: false, depth: 1 });
  for (const d of [-1, 1]) solid(layer, P([x + d, y - 3 + f], [x + d * 5.6, y - 6 + f], [x + d * 5.6, y + 1 + f]), k, { spec: false, depth: 1 });
  solid(layer, E(x, y + f, 5.4, 4.4), k, { spec: false, depth: 1 });
  fill(layer, E(x, y + 2.4 + f, 2.8, 1.8), k[4]);
  dots(layer, INK, [x - 3, y - 1 + f], [x - 3, y + f], [x + 2, y - 1 + f], [x + 2, y + f]);
  dots(layer, '#f0647c', [x - 1, y + 1 + f], [x, y + 1 + f]);
}

function chef(p, f, o = {}) {
  const x = o.x ?? 22;
  cat(p, f, { coat: 'orange', mood: o.mood || 'cute', x, y: 2, body: apron(RAMP.white), hat: toque });
  slice(p.s, x - 13, 31 - f, 10, -.5);
  solid(p.s, E(x - 8, 36 - f, 2.8, 2.2), RAMP.orange, { spec: false, depth: 1 });
}

function mirror(p, x, f) {
  solid(p.s, E(x, 20, 8.6, 15), RAMP.gold);
  const glass = E(x, 20, 6.4, 12.6);
  gradient(p.s, glass, ['#d8f4ff', '#6c9cec', '#3a48b0', '#2c1c6c'], (px, py) => (px - x + py - 8) / 26);
  kitten(p, p.s, x, 21, 'gold', f);
  path(p.s, '#ffffff', [x - 5, 15], [x - 2, 10]);
  path(p.s, '#bfe0ff', [x - 4, 19], [x + 1, 11]);
  solid(p.s, E(x, 4.6, 2.2), RAMP.ice, { spec: false });
}

// --- The cards -----------------------------------------------------------------
const CARD_ART = {
  // Marinara
  pep_prowler: ['marinara', (p, f) => {
    streaks(p.back, '#ffd45a', [13, 1 - f, 8], [19, 0, 6 + f], [25, 2 - f, 9]);
    cat(p, f, { coat: 'orange', mood: 'fierce', x: 23 });
    pizza(p.s, 11, 31 + f, 7);
  }],
  sriracha_tabby: ['marinara', (p, f) => {
    solid(p.back, L(3.4, [2, 33], [14, 22], [28, 11], [39, 7]), RAMP.fire, { edge: false, spec: false, depth: 1 });
    cat(p, f, { coat: 'crimson', mood: 'fierce', x: 22, hat: headband(RAMP.gold, '#e0241c') });
    sword(p.s, 9, 31 + f, 4, 6 + f);
    solid(p.s, E(10, 32 + f, 3, 2.6), RAMP.crimson, { spec: false, depth: 1 });
    sparkle(p, p.front, 5, 8 + f * 2, 2);
  }],
  calzone_bomber: ['marinara', (p, f) => {
    cat(p, f, { coat: 'orange', x: 17, hat: goggles(RAMP.gold, RAMP.ice) });
    solid(p.s, Cut(E(29, 36, 9.6, 9.6), R(18, 36, 24, 10)), RAMP.crust, { depth: 2 });
    for (let i = 0; i < 8; i += 1) solid(p.s, E(21 + i * 2.3, 36.4, 1.4), RAMP.crust, { spec: false, depth: 1 });
    path(p.s, INK, [30, 27], [31, 24], [34, 22]);
    sparkle(p, p.front, 34, 21 - f, 2 + f, '#ffd84a');
    motes(p, p.front, seeded('fuse'), 5, ['#fff0a0', '#ff8a2a'], [29, 15, 38, 25], f);
  }],
  oven_spark_kit: ['marinara', (p, f) => {
    glow(p, p.back, 20, 22, 19, '#ff8a14', .7);
    flame(p, p.back, 11, 41, 22, 36, f, -4);
    flame(p, p.back, 30, 41, 22, 38, 1 - f, 4);
    flame(p, p.back, 4, 30, 9, 19, 1 - f, -1);
    flame(p, p.back, 37, 29, 9, 20, f, 1);
    p.back.px = p.back.px.map(c => c && mix(c, '#4c0610', .3));
    cat(p, f, { coat: 'orange', mood: 'cute', y: 3, tail: false });
    glow(p, p.back, 20, 35, 9, '#ffd23c', .8);
    flame(p, p.s, 20, 40, 11, 12, 1 - f);
    for (const d of [-1, 1]) solid(p.s, E(20 + d * 6.4, 37 - f, 3.2, 2.6), RAMP.orange, { spec: false, depth: 1 });
    sparkle(p, p.front, 5 + f, 9, 2);
    sparkle(p, p.front, 35 - f, 6, 1);
    sparkle(p, p.front, 36, 36 - f, 1);
  }],
  woodfired_drake: ['marinara', (p, f) => {
    cat(p, f, { coat: 'crimson', mood: 'roar', x: 17, hat: horns, behind: s => batWings(s, 18, 23, RAMP.red, 19, f), tail: false });
    // The breath: three nested tongues of flame rolling out of the open mouth.
    const tongue = (color, pts) => fill(p.front, P(...pts.map(([x, y], i) => [x, y + (i % 2 ? f : 0)])), color);
    tongue(RAMP.fire[1], [[18, 26], [24, 23], [27, 26], [33, 21], [32, 27], [40, 25], [36, 30], [40, 35], [33, 33], [35, 39], [27, 33], [23, 35], [21, 29]]);
    tongue(RAMP.fire[2], [[19, 26], [25, 25], [28, 28], [32, 25], [32, 29], [38, 28], [34, 31], [37, 34], [31, 32], [31, 36], [26, 31], [23, 32]]);
    tongue(RAMP.fire[3], [[20, 26], [26, 27], [32, 28], [30, 30], [34, 32], [28, 31], [23, 30]]);
    line(p.front, 20, 27, 27, 29, RAMP.fire[4]);
    line(p.front, 21, 28, 24, 29, '#ffffff');
    bloom(p, 28, 29, 7, '#ff7a14');
    motes(p, p.front, seeded('breath'), 6, ['#fff0a0', '#ff8a2a'], [27, 16, 39, 38], f);
  }],
  blaze_spell: ['marinara', (p, f, rand) => {
    fill(p.back, P([1, 2 + f], [15, 5], [20, 12], [32, 17], [19, 33], [11, 24], [9, 15], [3, 13]), RAMP.fire[1]);
    fill(p.back, P([5, 6 + f], [17, 12], [30, 19], [20, 30], [13, 20]), RAMP.fire[2]);
    fill(p.back, P([11, 11 + f], [28, 20], [20, 27]), RAMP.fire[3]);
    path(p.back, RAMP.fire[4], [9, 9 + f], [18, 17], [24, 21]);
    solid(p.s, E(24, 25, 10), RAMP.fire, { depth: 3 });
    solid(p.s, E(22, 23, 4.6), ['#e0540e', '#ffb222', '#ffe46a', '#fffbd0', '#ffffff'], { edge: false });
    for (const [x, y, r] of [[28, 28, 2.2], [20, 31, 1.6], [30, 21, 1.4]]) solid(p.s, E(x, y, r), ['#2c0806', '#4c100a', '#7c1c0c', '#b43c14', '#ff8a2a'], { spec: false, depth: 1 });
    bloom(p, 24, 25, 9, '#ff8a14');
    motes(p, p.front, rand, 14, ['#ffe27a', '#ff7a20'], [3, 3, 37, 37], f);
  }],
  hot_honey_spell: ['marinara', (p, f, rand) => {
    flame(p, p.back, 18, 24, 22, 24, f, -2);
    p.back.px = p.back.px.map(c => c && mix(c, '#3c040c', .2));
    // A jar of amber honey under a gingham lid, chili label to the front.
    const jar = U(R(8, 17, 21, 21), R(10, 15, 17, 25));
    solid(p.s, jar, RAMP.cheese, { depth: 4, spec: false });
    gradient(p.s, R(10, 19, 17, 18), ['#ffd23c', '#f4a418', '#d0700c', '#a84a06'], (x, y) => (y - 19) / 19 + (x - 10) / 60);
    line(p.s, 11, 20, 11, 33, '#fff6ac');
    line(p.s, 12, 20, 12, 24, '#ffffff');
    solid(p.s, R(12, 25, 13, 9), RAMP.cream, { depth: 1, spec: false });
    solid(p.s, L(2.8, [15, 27], [19, 30], [22, 31]), RAMP.red, { depth: 1, spec: false });
    dots(p.s, RAMP.leaf[2], [14, 26], [13, 26], [14, 25]);
    const cloth = P([7, 10], [11, 7], [26, 7], [30, 10], [31, 17], [27, 15], [23, 17], [18, 15], [14, 17], [10, 15], [6, 17]);
    solid(p.s, cloth, RAMP.red, { depth: 1, spec: false });
    each(p.s, cloth, (x, y) => { if ((x >> 1) % 2 === 0 && (y >> 1) % 2 === 0) p.s.set(x, y, RAMP.white[2]); });
    line(p.s, 9, 13, 28, 13, RAMP.dough[2]);
    // The dipper, trailing a thread of honey.
    solid(p.s, L(2.6, [31, 20], [38, 4]), RAMP.wood, { depth: 1, spec: false });
    solid(p.s, E(31, 23, 4.2, 4.8), RAMP.crust, { depth: 1 });
    for (const y of [21, 23, 25]) line(p.s, 28, y, 33, y, RAMP.crust[0]);
    line(p.s, 31, 28, 31, 33 + f, RAMP.cheese[3]);
    solid(p.s, E(31, 35 + f, 1.8, 2.2), RAMP.cheese, { depth: 1, spec: false });
    solid(p.s, L(3.8, [3, 28], [4, 34], [8, 38], [13, 39]), RAMP.red, { depth: 1 });
    dots(p.s, RAMP.leaf[2], [2, 25], [2, 26], [3, 26], [3, 25], [1, 24]);
    sparkle(p, p.front, 24, 20, 2 - f, '#ffffff');
    bloom(p, 18, 24, 8, '#a85a08');
    motes(p, p.front, rand, 8, ['#ffe27a', '#ff8a2a'], [2, 2, 38, 18], f);
  }],
  flash_bake: ['marinara', (p, f, rand) => {
    rays(p.bg, 20, 21, 14, '#ffd45a', .55, f * .18);
    glow(p, p.back, 20, 21, 20, '#ff7a14', .85);
    for (let i = 0; i < 12; i += 1) {
      const a = i / 12 * Math.PI * 2 + (f ? .26 : 0), long = i % 2 ? 19 : 15;
      fill(p.back, P(...turn(20, 21, a, [[-3.6, -9], [-1, -13], [1.6, -long], [3.6, -9]])), i % 2 ? RAMP.fire[2] : RAMP.fire[3]);
    }
    solid(p.s, E(20, 21, 12.4 + f * .5), RAMP.fire, { depth: 2, spec: false });
    pizza(p.s, 20, 21, 10.4);
    each(p.s, Cut(E(20, 21, 10.4), E(21.6, 22.6, 10.4)), (x, y) => p.s.set(x, y, '#fffbd0'));
    steam(p.front, 17, 9, f);
    sparkle(p, p.front, 11, 12, 3 - f, '#ffffff');
    bloom(p, 20, 21, 11, '#e0841a');
    motes(p, p.front, rand, 16, ['#fff2a8', '#ff8a2a'], [2, 2, 38, 38], f);
  }],

  // Mozzarella
  crust_sentinel: ['mozzarella', (p, f) => {
    cat(p, f, { coat: 'cream', mood: 'fierce', x: 24, hat: helm(RAMP.steel) });
    solid(p.s, P([3, 20], [10, 18], [18, 20], [17, 31], [10, 39], [4, 31]), RAMP.crust, { depth: 2 });
    solid(p.s, P([5, 22], [10, 21], [16, 22], [15, 30], [10, 36], [6, 30]), RAMP.cheese, { spec: false, depth: 1 });
    fill(p.s, U(R(9, 22, 3, 13), R(6, 25, 9, 3)), RAMP.sauce[2]);
    solid(p.s, E(10.5, 26.5, 2.4), RAMP.gold, { spec: false });
    for (const [x, y] of [[4, 20], [8, 19], [13, 19], [17, 21], [17, 27], [14, 34], [7, 34], [4, 27]]) p.s.set(x, y, RAMP.crust[4]);
    sparkle(p, p.front, 5, 17 + f, 2);
  }],
  mozz_cleric: ['mozzarella', (p, f, rand) => {
    cat(p, f, {
      coat: 'cream', mood: 'cute', x: 17,
      body: s => {
        solid(s, P([11, 26], [23, 26], [27, 40], [7, 40]), RAMP.white, { depth: 2, spec: false });
        fill(s, R(16, 26, 2, 14), RAMP.gold[2]);
        line(s, 8, 38, 26, 38, RAMP.gold[2]);
        dots(s, '#4ad0ff', [16, 29], [17, 29]);
      },
    });
    halo(p, p.s, 17, 4 + f);
    line(p.s, 33, 14, 33, 39, RAMP.wood[2]);
    line(p.s, 34, 14, 34, 39, RAMP.wood[1]);
    glow(p, p.back, 33.5, 11, 9, '#fff0a0', .9);
    solid(p.s, E(33.5, 11, 4), RAMP.cheese, { depth: 1 });
    sparkle(p, p.front, 33, 10, 3 - f, '#ffffff');
    heart(p.front, 4, 10 - f);
    heart(p.front, 28, 28 + f);
    motes(p, p.front, rand, 6, ['#fff6c0'], [4, 4, 36, 36], f);
  }],
  parm_paladin: ['mozzarella', (p, f) => {
    sword(p.s, 8, 28 + f, 5, 3 + f, RAMP.steel, RAMP.gold, 4.4);
    cat(p, f, {
      coat: 'gold', mood: 'fierce', x: 23, hat: helm(RAMP.steel, RAMP.red),
      body: s => {
        solid(s, P([16, 26], [30, 26], [29, 35], [23, 39], [17, 35]), RAMP.steel, { depth: 2 });
        fill(s, U(R(22, 27, 2, 11), R(18, 30, 10, 1)), RAMP.gold[2]);
        solid(s, E(23, 30.5, 2), RAMP.red, { spec: false });
        for (const x of [14.5, 31.5]) solid(s, E(x, 28, 4, 3.2), RAMP.gold, { spec: false });
      },
    });
    solid(p.s, E(9, 30 + f, 3, 2.6), RAMP.gold, { spec: false, depth: 1 });
    sparkle(p, p.front, 6, 9, 2 - f);
  }],
  dough_squire: ['mozzarella', (p, f, rand) => {
    cat(p, f, { coat: 'cream', mood: 'cute', y: -2, body: apron(RAMP.frost), tail: false });
    solid(p.s, E(20, 36, 13, 6.4 - f * .4), RAMP.dough, { depth: 2 });
    for (const d of [-1, 1]) solid(p.s, E(20 + d * 6.4, 31.6 + f, 3.4, 2.6), RAMP.cream, { spec: false, depth: 1 });
    path(p.s, RAMP.dough[4], [13, 35], [17, 33], [22, 33]);
    for (let i = 0; i < 18; i += 1) p.front.set(6 + rand() * 28, 28 + rand() * 11, i % 2 ? '#fffaf0' : '#f4e4c8');
  }],
  kitten_barracks: ['mozzarella', (p, f) => {
    const tower = U(R(8, 12, 24, 24), R(8, 8, 4, 5), R(15, 8, 4, 5), R(22, 8, 4, 5), R(28, 8, 4, 5));
    solid(p.s, tower, RAMP.stone, { depth: 2, spec: false });
    for (const y of [18, 25, 31]) line(p.s, 9, y, 30, y, RAMP.stone[1]);
    for (const [x, y] of [[14, 13], [26, 13], [11, 19], [29, 19], [14, 26], [26, 26]]) line(p.s, x, y, x, y + 5, RAMP.stone[1]);
    solid(p.s, arch(15, 20, 10, 16), RAMP.wood, { depth: 1, spec: false });
    line(p.s, 20, 24, 20, 35, RAMP.wood[0]);
    line(p.s, 20, 8, 20, 1, RAMP.wood[1]);
    solid(p.s, P([21, 1], [29, 2 + f], [27, 4], [29, 6 - f], [21, 6]), RAMP.red, { spec: false, depth: 1 });
    kitten(p, p.s, 8, 29, 'orange', f);
    kitten(p, p.s, 32, 29, 'cream', 1 - f);
    sword(p.s, 4, 36, 2, 24, RAMP.steel, RAMP.gold, 2);
    sword(p.s, 36, 36, 38, 24, RAMP.steel, RAMP.gold, 2);
  }],
  skillet_shield: ['mozzarella', (p, f, rand) => {
    glow(p, p.back, 18, 22, 19, '#ffd86a', .55);
    skillet(p.s, 18, 23, 13, .72);
    each(p.s, Cut(E(18, 23, 9.4), E(18, 23, 8.2)), (x, y) => p.s.set(x, y, y + x < 41 ? RAMP.gold[3] : RAMP.gold[1]));
    solid(p.s, U(E(18, 26, 4, 3.2), E(18, 24.4, 2.4)), RAMP.gold, { depth: 1, spec: false });
    for (const [x, y] of [[13.4, 21.6], [16, 18.4], [20, 18.4], [22.6, 21.6]]) solid(p.s, E(x, y, 1.6, 1.9), RAMP.gold, { depth: 1, spec: false });
    for (const [x, y, r] of [[8, 11, 4], [15, 6, 2], [5, 20, 2]]) sparkle(p, p.front, x, y, r - f, '#ffd84a');
    streaks(p.front, '#fff2a8', [3, 1, 4 + f], [14, 0, 3]);
    path(p.front, '#fff2a8', [12, 1], [13, 4 + f]);
    motes(p, p.front, rand, 9, ['#fff0a0', '#ff9a2a'], [3, 4, 20, 24], f);
  }],
  basil_blessing: ['mozzarella', (p, f, rand) => {
    rays(p.bg, 20, 18, 12, '#fff0a0', .4, f * .2);
    glow(p, p.back, 20, 22, 18, '#ffd84a', .6);
    solid(p.s, P([15, 12], [25, 12], [30, 18], [33, 30], [37, 38], [31, 36], [27, 39], [23, 36], [20, 39], [17, 36], [13, 39], [9, 36], [3, 38], [7, 30], [10, 18]), RAMP.gold, { depth: 3 });
    for (const [a, b] of [[[16, 17], [11, 35]], [[24, 17], [29, 35]], [[20, 20], [20, 36]]]) path(p.s, RAMP.gold[4], a, b);
    solid(p.s, P([14, 12], [20, 15], [26, 12], [24, 17], [20, 19], [16, 17]), RAMP.cream, { spec: false, depth: 1 });
    for (const [len, a] of [[8, -2.9], [8, -.24], [6, 2.4], [6, .74]]) leaf(p.s, 20, 19, len, a);
    solid(p.s, E(20, 18.6, 2.6), RAMP.leaf);
    halo(p, p.s, 20, 6 - f);
    sparkle(p, p.front, 7, 12 + f, 2);
    sparkle(p, p.front, 33, 17 - f, 2);
    motes(p, p.front, rand, 10, ['#ffffff', '#fff0a0'], [5, 5, 35, 35], f);
  }],
  grand_feast: ['mozzarella', (p, f) => {
    skillet(p.s, 18, 28, 15, .12, .58);
    pizza(p.s, 18, 27, 12.4, .54);
    slice(p.s, 29, 13 - f, 9, .75);
    for (const x of [3, 35]) {
      solid(p.s, R(x, 27, 3, 11), RAMP.cream, { spec: false, depth: 1 });
      flame(p, p.s, x + 1.5, 27, 3, 6, f);
    }
    steam(p.front, 15, 19, f);
  }],

  // Basil
  herb_gardener: ['basil', (p, f, rand) => {
    cat(p, f, {
      coat: 'druid', x: 17, hat: strawHat,
      body: s => { for (let i = 0; i < 5; i += 1) leaf(s, 17 + (i - 2) * 2.4, 25, 8, 1.57 + (i - 2) * .34); },
    });
    line(p.s, 32, 40, 33, 22, RAMP.wood[2]);
    leaf(p.s, 33, 23, 8, -2.6);
    leaf(p.s, 33, 23, 8, -.6);
    leaf(p.s, 33, 22, 7, -1.6);
    glow(p, p.back, 33, 19, 9, '#a8ff6a', .8);
    sparkle(p, p.front, 33, 12 - f, 1 + f, '#caff7a');
    motes(p, p.front, rand, 6, ['#d4ff8a'], [24, 6, 38, 24], f);
  }],
  pesto_panther: ['basil', (p, f, rand) => {
    for (let i = 0; i < 6; i += 1) leaf(p.back, 2 + rand() * 8, 8 + rand() * 28, 7, -.6 + rand());
    cat(p, f, { coat: 'emerald', mood: 'roar', x: 21, tufts: true });
    for (const d of [-1, 1]) {
      const x = 20 + d * 11;
      solid(p.s, E(x, 33 + (d > 0 ? f : -f), 4.4, 3.6), RAMP.emerald, { spec: false });
      for (let i = -3; i <= 3; i += 3) dots(p.s, '#fffbe8', [x + i, 36 + (d > 0 ? f : -f)], [x + i, 37 + (d > 0 ? f : -f)]);
    }
    for (let i = 0; i < 3; i += 1) path(p.front, '#e4ff9a', [32 + i * 3, 3 + i * 2], [36 + i * 2, 9 + i * 3]);
  }],
  olive_stalker: ['basil', (p, f) => {
    cat(p, f, { coat: 'olive', mood: 'fierce', behind: s => cape(RAMP.olive)(s, 20, 0), hat: hood(RAMP.olive), tail: false });
    for (const d of [-1, 1]) {
      sword(p.s, 20 + d * 11, 32 - (d > 0 ? f : 0), 20 + d * 17, 15 - (d > 0 ? f : 0), RAMP.leaf, RAMP.wood, 3.6);
      solid(p.s, E(20 + d * 10, 33 - (d > 0 ? f : 0), 2.8, 2.4), RAMP.olive, { spec: false, depth: 1 });
    }
    sparkle(p, p.front, 4, 16 + f, 1, '#e4ff9a');
  }],
  sourdough_golem: ['basil', (p, f, rand) => {
    const y = f;
    for (const d of [-1, 1]) {
      solid(p.s, E(20 + d * 6, 37, 5, 3.6), RAMP.dough);
      solid(p.s, E(20 + d * 12.4, 23 + y, 5, 5.6), RAMP.dough);
      solid(p.s, E(20 + d * 14, 31 + y, 4.4, 4.2), RAMP.crust);
    }
    solid(p.s, E(20, 27 + y, 10, 9.4), RAMP.dough, { depth: 3 });
    solid(p.s, E(20, 13 + y, 8, 6.8), RAMP.dough, { depth: 2 });
    path(p.s, RAMP.dough[1], [15, 9 + y], [19, 7 + y], [24, 9 + y]);
    path(p.s, RAMP.dough[0], [12, 26 + y], [14, 29 + y], [13, 33 + y]);
    path(p.s, RAMP.dough[0], [27, 23 + y], [25, 27 + y], [28, 30 + y]);
    for (const x of [14, 23]) {
      fill(p.s, R(x, 12 + y, 4, 3), INK);
      fill(p.s, R(x + 1, 12 + y, 2, 2), '#a4ffb4');
      bloom(p, x + 2, 13 + y, 3, '#3cff6a');
    }
    path(p.s, INK, [15, 17 + y], [17, 16 + y], [19, 18 + y], [21, 16 + y], [23, 18 + y], [25, 16 + y]);
    for (const [a, b] of [[[20, 22], [16, 27]], [[16, 27], [20, 32]], [[20, 32], [24, 27]], [[24, 27], [20, 22]], [[20, 22], [20, 32]]]) path(p.s, '#8cffa4', [a[0], a[1] + y], [b[0], b[1] + y]);
    bloom(p, 20, 27 + y, 5, '#2cd45a');
    leaf(p.s, 9, 18 + y, 6, -2.4);
    leaf(p.s, 10, 18 + y, 5, -1.2);
    for (let i = 0; i < 16; i += 1) {
      const x = 10 + Math.floor(rand() * 20), yy = 9 + Math.floor(rand() * 28);
      if (p.s.get(x, yy) === RAMP.dough[2]) p.s.set(x, yy, RAMP.dough[3]);
    }
  }],
  giant_doughball: ['basil', (p, f) => {
    cat(p, f, {
      coat: 'gold', mood: 'roar', y: 1, tail: false,
      behind: s => {
        for (let i = 0; i < 14; i += 1) {
          const a = i / 14 * Math.PI * 2;
          solid(s, P(...turn(20, 19 + f, a, [[8, -4.4], [18 + (i % 2), 0], [8, 4.4]])), RAMP.crust, { spec: false, depth: 1 });
        }
        solid(s, E(20, 19 + f, 14, 13), RAMP.druid, { spec: false });
      },
    });
    for (const [x, w] of [[1, 8], [31, 8]]) {
      solid(p.s, R(x, 34, w, 6), RAMP.dough, { spec: false, depth: 1 });
      solid(p.s, P([x - 1, 35], [x + w / 2, 29], [x + w + 1, 35]), RAMP.red, { spec: false, depth: 1 });
      fill(p.s, R(x + 3, 36, 2, 2), '#ffe27a');
      bloom(p, x + 4, 37, 2, '#ffb42a');
    }
  }],
  extra_proofing: ['basil', (p, f, rand) => {
    glow(p, p.back, 20, 26, 19, '#8aff6a', .65);
    solid(p.s, U(E(20, 28 - f * .5, 14, 10 + f * .5), R(7, 30, 26, 6)), RAMP.dough, { depth: 3 });
    for (const x of [12, 19, 26]) path(p.s, RAMP.crust[2], [x, 21], [x + 3, 25], [x + 2, 30]);
    for (const x of [13, 20, 27]) path(p.s, RAMP.dough[4], [x, 22], [x + 2, 25]);
    for (const [x, y, k] of [[8, 14, 1], [20, 9, 1.3], [32, 14, 1]]) {
      solid(p.s, P([x, y - 7 * k - f], [x + 5 * k, y - 1 - f], [x + 2, y - 1 - f], [x + 2, y + 5 - f], [x - 2, y + 5 - f], [x - 2, y - 1 - f], [x - 5 * k, y - 1 - f]), RAMP.leaf, { spec: false, depth: 1 });
      bloom(p, x, y - 2, 4, '#5cff4a');
    }
    motes(p, p.front, rand, 9, ['#d8ff9a'], [3, 3, 37, 36], f);
  }],
  fresh_oregano: ['basil', (p, f, rand) => {
    glow(p, p.back, 20, 21, 18, '#6aff7a', .7);
    for (let i = 0; i < 17; i += 1) {
      const t = i / 17, a = t * Math.PI * 4.4 + f * .28, r = 4 + t * 14;
      leaf(p.s, 20 + Math.cos(a) * r, 21 + Math.sin(a) * r * .86, 4 + t * 5, a + 1.9);
    }
    solid(p.s, E(20, 21, 4), ['#2f9c3c', '#8cf06a', '#d4ffb4', '#ffffff', '#ffffff'], { depth: 1 });
    bloom(p, 20, 21, 7, '#8cff6a');
    sparkle(p, p.front, 20, 21, 2, '#e4ffd0');
    motes(p, p.front, rand, 10, ['#eaffb0'], [3, 3, 37, 37], f);
  }],

  // Truffle
  alley_cat: ['truffle', (p, f) => {
    glow(p, p.back, 25, 20, 19, '#9c54e8', .75);
    solid(p.back, E(31, 9, 6.4), ['#4c2c7c', '#9c74d0', '#d4b4f4', '#f0dcff', '#ffffff'], { edge: false, spec: false, depth: 1 });
    cat(p, f, { coat: 'shadow', mood: 'glow', jaw: 'smile', x: 22 });
    for (let i = 0; i < 3; i += 1) {
      const x = 3 + i * 4;
      solid(p.front, P([x, 7 - i], [x + 6, 16], [x + 9, 31 - i + f], [x + 4, 19]), ['#1a6a0c', '#3cb41e', '#72ea2c', '#d4ff8a', '#ffffff'], { edge: false, spec: false, depth: 1 });
      bloom(p, x + 5, 17, 2.4, '#4aff1a');
    }
  }],
  vamp_whiskers: ['truffle', (p, f) => {
    cat(p, f, {
      coat: 'vamp', mood: 'fierce', jaw: 'fangs', tail: false,
      behind: s => { batWings(s, 20, 18, RAMP.violet, 19, f); cape(RAMP.violet, RAMP.red)(s, 20, 0); },
      body: s => { solid(s, E(20, 28, 2.6), RAMP.gold, { spec: false }); dots(s, '#ff3a4a', [19, 27], [20, 28]); },
    });
    bloom(p, 20, 28, 3, '#ff2a3a');
  }],
  truffle_assassin: ['truffle', (p, f) => {
    cat(p, f, { coat: 'violet', mood: 'fierce', behind: s => cape(RAMP.magic)(s, 20, 0), hat: hood(RAMP.magic), tail: false });
    fill(p.s, P([12, 22 + f], [28, 22 + f], [25, 27 + f], [15, 27 + f]), RAMP.violet[1]);
    line(p.s, 12, 22 + f, 27, 22 + f, RAMP.violet[3]);
    for (const d of [-1, 1]) {
      sword(p.s, 20 + d * 10, 33, 20 + d * 17, 19, ['#2c0852', '#8c34c8', '#d482ff', '#fae0ff', '#ffffff'], RAMP.violet, 3.4);
      glow(p, p.back, 20 + d * 14, 25, 7, '#e85aff', .7);
    }
    sparkle(p, p.front, 36, 19 + f, 2, '#f0b4ff');
  }],
  ash_necro: ['truffle', (p, f, rand) => {
    cat(p, f, { coat: 'ash', mood: 'glow', jaw: 'calm', x: 17, y: 3, behind: s => cape(RAMP.violet)(s, 17, 3), hat: (s, x, y) => skull(p, s, x, y - 11, '#c46aff'), tail: false });
    glow(p, p.back, 32, 14, 9, '#7affb0', .75);
    path(p.back, '#7ae8b4', [34, 32], [30, 27], [35, 23], [32, 19 - f]);
    skull(p, p.s, 32, 12 - f, '#d4ff4a', ['#0e4c38', '#4cb488', '#a8f4c8', '#eafff2', '#ffffff']);
    motes(p, p.front, rand, 9, ['#a8ffc8', '#d08aff'], [3, 3, 38, 34], f);
  }],
  charred_hex: ['truffle', (p, f, rand) => {
    glow(p, p.back, 20, 20, 19, '#b44aff', .75);
    fill(p.s, Cut(E(20, 20, 16), E(20, 20, 14.4)), '#e6a8ff');
    fill(p.s, Cut(E(20, 20, 12.4), E(20, 20, 11.4)), '#a85ae0');
    for (const spin of [0, Math.PI / 3]) {
      const pts = [0, 1, 2, 0].map(i => { const a = spin - Math.PI / 2 + i * Math.PI * 2 / 3; return [20 + Math.cos(a) * 12, 20 + Math.sin(a) * 12]; });
      path(p.s, '#d488ff', ...pts);
    }
    for (let i = 0; i < 6; i += 1) {
      const a = i / 6 * Math.PI * 2 + f * .35, x = Math.round(20 + Math.cos(a) * 15), y = Math.round(20 + Math.sin(a) * 15);
      solid(p.s, E(x + .5, y + .5, 2.2), RAMP.magic, { spec: false, depth: 1 });
      p.s.set(x, y, '#ffffff');
    }
    solid(p.s, E(20, 20, 6.4 + f * .4), ['#4c0220', '#a8103c', '#e8205c', '#ff7a9c', '#ffd8e4'], { depth: 2 });
    sparkle(p, p.front, 18, 18, 1, '#ffd8e4');
    bloom(p, 20, 20, 8, '#ff2a6a');
    motes(p, p.front, rand, 10, ['#e8a8ff', '#ff7aa8'], [3, 3, 37, 37], f);
  }],
  oven_ash_nova: ['truffle', (p, f, rand) => {
    rays(p.bg, 20, 20, 16, '#c86aff', .6, f * .16);
    glow(p, p.back, 20, 20, 20, '#a83cff', .9);
    solid(p.s, E(20, 20, 13 + f * .6), RAMP.magic, { depth: 3, spec: false });
    solid(p.s, E(20, 20, 10), ['#000000', '#05020a', '#150826', '#2c1446', '#4c2a6c'], { edge: false, depth: 3 });
    each(p.s, Cut(E(20, 20, 10), E(21.4, 21.4, 10)), (x, y) => p.s.set(x, y, '#fadcff'));
    bloom(p, 14, 14, 6, '#e49aff');
    for (let i = 0; i < 30; i += 1) {
      const x = Math.floor(rand() * 38), y = Math.floor(rand() * 38) - (i % 2 ? f : 0);
      line(p.front, x, y, x + 1, y, i % 3 ? '#1c0e24' : '#ff9ae8');
    }
  }],
  midnight_snack: ['truffle', (p, f, rand) => {
    glow(p, p.back, 9, 10, 11, '#ffe9a8', .75);
    solid(p.s, Cut(E(9, 9, 7), E(12.6, 7, 6)), RAMP.cheese, { depth: 1 });
    glow(p, p.back, 25, 27, 14, '#ff2a5a', .75);
    slice(p.s, 24, 25 - f, 15, -.42);
    fill(p.s, R(31, 33 - f, 2, 4), '#e8143c');
    p.s.set(31, 38 + f, '#ff5a74');
    sparkle(p, p.front, 33, 8 + f, 2, '#ffe9a8');
    motes(p, p.front, rand, 9, ['#ff7a9a', '#fff0a8'], [3, 3, 37, 37], f);
  }],

  // Oven Frost
  dough_acrobat: ['oven', (p, f) => {
    streaks(p.back, '#e4faff', [24, 0 - f, 8], [31, 1, 5 + f], [11, 31 + f, 37]);
    cat(p, f, { coat: 'frost', y: -3, lean: 1, behind: s => featherWings(s, 20, 21, RAMP.white, 17, f), hat: goggles(RAMP.steel, RAMP.fire), tail: false });
    pizza(p.s, 20, 35 + f, 15, .3);
  }],
  freezer_lynx: ['oven', (p, f, rand) => {
    cat(p, f, {
      coat: 'frost', mood: 'roar', x: 17, tufts: true,
      behind: s => { for (let i = 0; i < 5; i += 1) crystal(s, 17 + (i - 2) * 4.4, 25, 5, 17 - Math.abs(i - 2) * 3, (i - 2) * .46); },
    });
    fill(p.back, P([19, 24 + f], [40, 19], [40, 37]), '#8cdcf8');
    each(p.back, P([19, 24 + f], [40, 19], [40, 37]), (x, y) => { if (bayer(x, y) > .5) p.back.set(x, y, '#c8f4ff'); });
    for (const [x, y, h, a] of [[28, 28, 6, 1.9], [33, 24, 7, 1.6], [34, 33, 8, 2.1], [38, 28, 6, 1.8]]) crystal(p.front, x, y, 4, h, a);
    bloom(p, 31, 28, 6, '#8ce4ff');
    motes(p, p.front, rand, 9, ['#ffffff', '#bdf2ff'], [24, 12, 39, 38], f);
  }],
  sphinx_chef: ['oven', (p, f, rand) => {
    cat(p, f, {
      coat: 'royal', y: 2, hat: toque, tail: false,
      behind: s => featherWings(s, 20, 24, RAMP.gold, 19, f),
      body: s => {
        path(s, RAMP.gold[3], [14, 27], [17, 30], [20, 31], [23, 30], [26, 27]);
        solid(s, E(20, 32, 2.4), RAMP.ice, { spec: false });
      },
    });
    bloom(p, 20, 32, 3, '#2ab4ff');
    sparkle(p, p.front, 5, 8 + f, 2, '#fff0a0');
    sparkle(p, p.front, 35, 33 - f, 2, '#bdeaff');
    motes(p, p.front, rand, 6, ['#fff0a0', '#bdeaff'], [3, 3, 37, 37], f);
  }],
  recipe_scroll: ['oven', (p, f, rand) => {
    glow(p, p.back, 20, 21, 19, '#4ad8ff', .7);
    solid(p.s, P([10, 9], [30, 8], [29, 20], [31, 33], [10, 34], [11, 21]), RAMP.dough, { depth: 3, spec: false });
    for (const y of [8, 34]) {
      solid(p.s, L(5, [8, y], [32, y]), RAMP.crust, { depth: 1 });
      for (const x of [6, 34]) solid(p.s, E(x, y, 2, 3), RAMP.gold, { spec: false });
    }
    for (let row = 0; row < 5; row += 1) {
      for (let x = 13; x < (row % 2 ? 25 : 28); x += 3) {
        const y = 14 + row * 4;
        const color = (x + row + f) % 5 === 0 ? '#5ce4ff' : '#1678b4';
        dots(p.s, color, [x, y], [x + 1, y + ((x + row) % 3 === 0 ? 1 : 0)]);
      }
    }
    bloom(p, 20, 21, 8, '#1c8cc8');
    motes(p, p.front, rand, 10, ['#bdf4ff', '#ffffff'], [3, 3, 37, 37], f);
  }],
  peel_bounce: ['oven', (p, f, rand) => {
    for (let i = 0; i < 4; i += 1) path(p.back, i % 2 ? '#a8e4ff' : '#e8faff', [2 + i * 2, 33 - i * 5], [12 + i * 2, 29 - i * 6 - f], [24 + i, 31 - i * 6], [37, 23 - i * 5 + f]);
    solid(p.s, L(3.2, [2, 38], [16, 28]), RAMP.wood, { spec: false, depth: 1 });
    solid(p.s, P(...turn(23, 25, -.64, [[-9, -6], [-2, -9], [9, -8], [11, 0], [9, 8], [-2, 9], [-9, 6]])), RAMP.crust, { depth: 2 });
    for (const dy of [-4, 0, 4]) path(p.s, RAMP.crust[1], ...turn(23, 25, -.64, [[-5, dy], [8, dy]]));
    for (const d of [-1, 1]) solid(p.s, E(29 + d * 5, 6 - f, 3), RAMP.rat, { spec: false });
    solid(p.s, E(29, 11 - f, 6, 5.4), RAMP.rat);
    eyes(p, p.s, 29, 8 - f, INK, 'dizzy', 1);
    fill(p.s, R(28, 13 - f, 2, 2), RAMP.pink[2]);
    sparkle(p, p.front, 19, 6 + f, 1, '#fff6a0');
    sparkle(p, p.front, 37, 15 - f, 1, '#fff6a0');
    motes(p, p.front, rand, 6, ['#ffffff', '#bdeaff'], [5, 5, 36, 20], f);
  }],
  deep_chill: ['oven', (p, f, rand) => {
    glow(p, p.back, 20, 26, 19, '#bdf2ff', .75);
    for (const [x, w, h, a] of [[7, 8, 17, -.34], [33, 8, 18, .34], [13, 8, 23, -.13], [28, 8, 22, .15], [20, 11, 31, 0], [17, 6, 13, -.52], [24, 6, 14, .5]]) crystal(p.s, x, 39, w, h, a);
    sparkle(p, p.front, 20, 9, 3 - f, '#ffffff');
    sparkle(p, p.front, 11, 18, 1 + f, '#bdeaff');
    sparkle(p, p.front, 30, 20, 2 - f, '#bdeaff');
    bloom(p, 20, 18, 6, '#8ce4ff');
    motes(p, p.front, rand, 14, ['#ffffff', '#9ee6ff'], [2, 2, 38, 38], f);
  }],
  twin_slice: ['oven', (p, f, rand) => {
    mirror(p, 11, f);
    mirror(p, 29, 1 - f);
    sparkle(p, p.front, 20, 20, 4 - f, '#bdeaff');
    motes(p, p.front, rand, 8, ['#ffffff', '#fff0a0'], [3, 3, 37, 37], f);
  }],

  // Cast Iron
  delivery_kitten: ['iron', (p, f) => {
    streaks(p.back, '#ffe296', [14, 0 - f, 6], [20, 0, 4 + f], [26, 1 - f, 5]);
    cat(p, f, {
      coat: 'iron', mood: 'cute', x: 16, y: -1, tail: false,
      hat: (s, x, y) => {
        solid(s, Cut(E(x, y - 4, 11, 8.4), R(x - 12, y - 3, 24, 10)), RAMP.red, { depth: 2 });
        fill(s, R(x - 1, y - 12, 2, 9), RAMP.white[3]);
      },
    });
    solid(p.s, R(24, 22, 15, 11), RAMP.red, { depth: 2, spec: false });
    solid(p.s, R(24, 20, 15, 3), RAMP.dough, { spec: false, depth: 1 });
    pizza(p.s, 31.5, 28, 4);
    steam(p.front, 31, 18, f);
    solid(p.s, P([5, 33], [28, 32], [34, 35], [31, 38], [7, 38]), RAMP.red, { spec: false, depth: 1 });
    for (const x of [8, 30]) {
      solid(p.s, E(x, 38, 3.6), RAMP.black, { spec: false });
      fill(p.s, E(x, 38, 1.4), RAMP.steel[3]);
      p.s.set(x + (f ? 2 : -2), 38, RAMP.steel[2]);
    }
  }],
  garlic_wall: ['iron', (p, f) => {
    catHead(p, 20, 15 + f, 'iron', { mood: 'calm', whiskers: false });
    for (let row = 0; row < 3; row += 1) {
      const count = row % 2 ? 4 : 5;
      for (let i = 0; i < count; i += 1) {
        const x = (row % 2 ? 7 : 3) + i * 8.6, y = 23 + row * 6.6;
        solid(p.s, E(x, y, 5.2, 4.2), RAMP.crust, { depth: 1 });
        path(p.s, RAMP.crust[1], [x - 3, y + 1], [x - 1, y - 2], [x + 2, y - 1], [x + 1, y + 1], [x - 1, y]);
        dots(p.s, RAMP.leaf[3], [x - 2, y - 2], [x + 2, y + 2]);
        p.s.set(x + 3, y - 1, '#fff6d8');
      }
    }
    for (const d of [-1, 1]) {
      solid(p.s, E(20 + d * 6, 20, 3.4, 2.4), RAMP.iron, { spec: false, depth: 1 });
      p.s.set(20 + d * 5, 21, RAMP.iron[1]);
    }
  }],
  cast_iron_pan: ['iron', (p, f, rand) => {
    glow(p, p.back, 18, 22, 19, '#ffd23c', .65);
    skillet(p.s, 18, 24, 13, -.55);
    bolt(p, p.s, 20, 6 + f, 1.4);
    for (const pts of [[[9, 15], [6, 13], [8, 10], [3, 7]], [[27, 29], [32, 31], [30, 34], [37, 37]], [[26, 13], [31, 11], [29, 8], [34, 4]]]) path(p.front, f ? '#ffffff' : '#fff29a', ...pts);
    motes(p, p.front, rand, 9, ['#fff6b0', '#ffb62a'], [3, 3, 37, 37], f);
  }],
  golden_cutter: ['iron', (p, f, rand) => {
    glow(p, p.back, 16, 17, 19, '#ffc83c', .65);
    solid(p.s, E(16, 17, 13), RAMP.steel, { depth: 3 });
    solid(p.s, E(16, 17, 10.4), RAMP.gold, { spec: false, depth: 2 });
    for (let i = 0; i < 6; i += 1) {
      const a = i / 6 * Math.PI * 2 + f * .52;
      line(p.s, 16 + Math.cos(a) * 4, 17 + Math.sin(a) * 4, 16 + Math.cos(a) * 9, 17 + Math.sin(a) * 9, RAMP.gold[1]);
    }
    // The yoke runs over the blade from the axle down to the grip.
    solid(p.s, L(4.2, [16, 17], [27, 28]), RAMP.steel, { spec: false, depth: 1 });
    solid(p.s, L(6.4, [27, 28], [36, 36]), RAMP.wood, { depth: 2 });
    for (const t of [0, 3]) line(p.s, 28 + t, 31 + t, 31 + t, 28 + t, RAMP.gold[3]);
    solid(p.s, E(16, 17, 3), RAMP.steel, { spec: false });
    p.s.set(15, 16, '#ffffff');
    path(p.front, '#fff8c8', [2, 14], [3, 9], [7, 4], [12, 2]);
    coin(p.s, 33, 8 - f, 3.4);
    coin(p.s, 36, 18 + f, 2.6);
    coin(p.s, 7, 35 - f, 3);
    sparkle(p, p.front, 10, 11, 2 - f);
    motes(p, p.front, rand, 7, ['#fff6b0'], [3, 3, 37, 37], f);
  }],

  // Tokens
  // Curses: dead weight, drawn in the Shadow District's colours.
  burnt_crust: ['shadow', (p, f, rand) => {
    for (const [x, y, r] of [[13, 12, 2.4], [22, 8, 3.2], [28, 13, 2]]) glow(p, p.back, x + f, y - f * 2, r * 2.2, '#8a7c90', .55);
    slice(p.s, 20, 24, 20, .12);
    // Charred right through, with ashy flecks.
    each(p.s, E(20, 24, 17, 17), (x, y) => { if (p.s.get(x, y)) p.s.blend(x, y, rand() > .9 ? '#8c8088' : '#140a0a', .8 + rand() * .14); });
    for (const [x, y] of [[15, 18], [24, 22], [19, 28], [22, 15]]) { dots(p.s, RAMP.fire[(x + f) % 2 ? 2 : 3], [x, y], [x + 1, y]); bloom(p, x, y, 2, '#ff6a14'); }
    for (const d of [-1, 1]) { fill(p.s, R(20 + d * 4 - 1, 19 + f, 3, 2), '#fff0c0'); p.s.set(20 + d * 4, 20 + f, INK); }
    line(p.s, 17, 25 + f, 22, 25 + f, '#fff0c0');
  }],
  moldy_dough: ['shadow', (p, f) => {
    for (const [x, y] of [[8, 14], [31, 10], [34, 22]]) glow(p, p.back, x, y - f * 2, 6, '#8ccc3a', .6);
    blob(p, p.s, f, RAMP.dough, [[8, 34], [7, 25], [11, 18], [18, 15], [27, 16], [32, 23], [33, 33], [27, 38], [14, 38]]);
    for (const [x, y, r] of [[13, 23, 3], [28, 28, 3.4], [22, 19, 2], [16, 34, 2.2]]) {
      solid(p.s, E(x, y + (f && x > 20 ? 1 : 0), r, r * .8), RAMP.olive, { spec: false, depth: 1 });
      dots(p.s, RAMP.olive[4], [x - 1, y - 1]);
    }
    eyes(p, p.s, 21, 25 + f, '#caff4a', 'glow', 1);
    path(p.s, INK, [17, 33 + f], [19, 31 + f], [21, 33 + f], [23, 31 + f], [25, 33 + f]);
    for (const x of [6, 35]) leaf(p.s, x, 37 - f, 4, x < 20 ? -1.3 : -1.9, RAMP.olive);
  }],
  grease_fire: ['shadow', (p, f) => {
    for (let i = 0; i < 6; i += 1) flame(p, p.back, 9 + i * 4.4, 30, 7, 22 - Math.abs(i - 2.5) * 4, (f + i) % 2);
    skillet(p.s, 19, 31, 13, .1, .42);
    flame(p, p.s, 15, 31, 7, 13, f);
    flame(p, p.s, 23, 32, 8, 17, 1 - f);
    for (const [x, y] of [[7, 9], [32, 7], [28, 15]]) sparkle(p, p.s, x, y - f, 1, '#ffd45a');
  }],
  unpaid_invoice: ['shadow', (p, f) => {
    glow(p, p.back, 20, 20, 19, '#c02a3a', .45);
    const y = f;
    solid(p.s, P([10, 5 + y], [30, 7 + y], [29, 34 + y], [27, 32 + y], [24, 35 + y], [21, 32 + y], [18, 35 + y], [15, 32 + y], [12, 35 + y], [9, 33 + y]), RAMP.cream, { depth: 2, spec: false });
    for (const row of [11, 15, 19]) { line(p.s, 13, row + y, 22, row + y, RAMP.cream[1]); line(p.s, 24, row + y, 26, row + y, RAMP.cream[0]); }
    solid(p.s, L(2.8, [12, 29 + y], [28, 21 + y]), RAMP.red, { spec: false, depth: 1 });
    solid(p.s, L(2.8, [13, 22 + y], [27, 30 + y]), RAMP.red, { spec: false, depth: 1 });
    coin(p.s, 33, 34 - f * 2, 3.4);
    coin(p.s, 6, 28 + f * 2, 2.6);
  }],
  kitten_slice: ['mozzarella', (p, f) => chef(p, f)],
};
// The house cats and the menu cards live in their own modules.
Object.assign(CARD_ART, CAT_ART, MENU_ART, PERM_ART);

function arch(x, y, w, h) {
  return U(E(x + w / 2, y + w / 2, w / 2), R(x, y + w / 2, w, h - w / 2));
}

// --- The enemies -------------------------------------------------------------
function blob(p, layer, f, ramp, pts) {
  solid(layer, P(...pts.map(([x, y], i) => [x, y + (i % 3 === 0 ? f : 0)])), ramp, { depth: 3, spec: false });
}

function tentacle(p, ramp, pts) {
  solid(p.s, L(4.2, ...pts), ramp, { spec: false, depth: 1 });
}

const FOE_ART = {
  rat: ['sewer', (p, f) => { rodent(p, f, {}); }],
  ratking: ['sewer', (p, f) => {
    rodent(p, f, {
      fur: ['#171020', '#3e3650', '#625878', '#8e84a4', '#c4bcd8'], eyes: '#ffb42a', hat: crown,
      behind: s => cape(RAMP.red)(s, 20, 0),
      front: s => {
        for (let i = -3; i <= 3; i += 1) solid(s, E(20 + i * 3.2, 29.6 - Math.abs(i) * .6, 2.2, 1.9), RAMP.white, { spec: false, depth: 1 });
        for (const i of [-2, 0, 2]) s.set(20 + i * 3, 29, INK);
        coin(s, 20, 34, 2.8);
      },
    });
  }],
  possum: ['sewer', (p, f) => {
    rodent(p, f, { fur: ['#1a161e', '#57525f', '#86808e', '#b4aebc', '#e2dce8'], mask: RAMP.white, eyes: '#ff9aa8', look: 'calm' });
  }],
  skunk: ['truffle', (p, f) => {
    rodent(p, f, { fur: RAMP.black, eyes: '#ccff3a', stripe: true, bushy: true, paws: ['#050608', '#272c38', '#454c5e', '#6c748a', '#a8b0c4'] });
    for (const [x, y] of [[5, 28], [8, 33], [3, 35]]) glow(p, p.back, x, y - f, 4, '#a4e43c', .6);
  }],
  medic: ['kitchen', (p, f) => {
    rodent(p, f, {
      fur: RAMP.white, eyes: '#ff5a7a',
      hat: (s, x, y) => {
        solid(s, P([x - 6, y - 7], [x - 5, y - 13], [x + 5, y - 13], [x + 6, y - 7]), RAMP.white, { spec: false, depth: 1 });
        fill(s, U(R(x - 1, y - 12, 2, 5), R(x - 3, y - 11, 6, 2)), RAMP.red[2]);
      },
      front: s => {
        solid(s, R(24, 29, 12, 9), RAMP.cream, { spec: false, depth: 1 });
        path(s, RAMP.black[2], [27, 29], [27, 27], [32, 27], [32, 29]);
        fill(s, U(R(29, 31, 2, 6), R(27, 33, 6, 2)), RAMP.red[2]);
      },
    });
  }],
  dog: ['kitchen', (p, f) => {
    rodent(p, f, { fur: RAMP.druid, belly: RAMP.dough, floppy: RAMP.wood, eyes: '#5c2c08', look: 'cute', tongue: true, nose: RAMP.black, wag: RAMP.druid, paws: RAMP.dough });
    solid(p.s, L(2, [13, 29], [20, 30], [27, 29]), RAMP.red, { spec: false, depth: 1 });
    coin(p.s, 20, 32, 2);
  }],
  ratula: ['crypt', (p, f) => {
    rodent(p, f, {
      fur: RAMP.vamp, belly: RAMP.rat, eyes: '#ff2a2a', fangs: true,
      behind: s => cape(RAMP.vamp, RAMP.red)(s, 20, 0),
      front: s => { coin(s, 20, 31, 2.8); dots(s, '#ff2a3a', [19, 31], [20, 31]); },
    });
    bloom(p, 20, 31, 3, '#ff2a3a');
  }],
  wingrat: ['crypt', (p, f) => {
    rodent(p, f, { fur: ['#1a0e2a', '#483468', '#6e5894', '#9c86c0', '#d0c0ec'], eyes: '#ff5ad0', fangs: true, behind: s => batWings(s, 20, 22, RAMP.violet, 19, f) });
  }],
  bat: ['crypt', (p, f) => {
    const y = f * 2, fur = ['#140a26', '#3a2860', '#5c448c', '#8a70bc', '#c4aeea'];
    batWings(p.s, 20, 22 + y, RAMP.violet, 20, f * 2);
    solid(p.s, E(20, 27 + y, 6, 7), fur, { depth: 2 });
    for (const d of [-1, 1]) {
      solid(p.s, P([20 + d * 2, 13 + y], [20 + d * 9, 2 + y], [20 + d * 9, 17 + y]), fur, { spec: false, depth: 1 });
      fill(p.s, P([20 + d * 4.6, 12 + y], [20 + d * 7.8, 6 + y], [20 + d * 7.8, 14 + y]), RAMP.pink[2]);
    }
    solid(p.s, E(20, 17 + y, 8, 7), fur, { depth: 2 });
    eyes(p, p.s, 20, 13 + y, '#ffc82a', 'glow', 1);
    solid(p.s, E(20, 19.4 + y, 2, 1.5), RAMP.pink, { spec: false, depth: 1 });
    fill(p.s, R(17, 21 + y, 6, 2), '#4c0614');
    dots(p.s, '#fffaf0', [17, 21 + y], [17, 22 + y], [17, 23 + y], [22, 21 + y], [22, 22 + y], [22, 23 + y]);
    for (const d of [-1, 1]) line(p.s, 20 + d * 3, 34 + y, 20 + d * 3, 36 + y, fur[1]);
  }],
  pigeon: ['sky', (p, f) => bird(p, f, { body: RAMP.iron, belly: RAMP.white, head: RAMP.iron, wing: RAMP.steel, neck: '#5cd8ac', eyes: '#ff8a1e' })],
  magpie: ['sky', (p, f) => {
    bird(p, f, { body: RAMP.black, belly: RAMP.white, head: RAMP.black, wing: RAMP.royal, eyes: '#ffe04a' });
    glow(p, p.back, 30, 31, 7, '#7ae8ff', .8);
    crystal(p.s, 30, 36, 7, 10, .3);
    sparkle(p, p.front, 31, 27, 2 - f, '#bdf4ff');
  }],
  wasp: ['basil', (p, f) => {
    const y = f;
    for (const d of [-1, 1]) {
      const upper = L(7, [20 + d * 5, 18 + y], [20 + d * 17, 9 + y - f * 3]), lower = L(5, [20 + d * 5, 22 + y], [20 + d * 15, 23 + y - f]);
      for (const wing of [upper, lower]) each(p.back, wing, (x, yy) => p.back.set(x, yy, (x + yy) & 1 ? '#e8fbff' : '#9cd4f4'));
      path(p.back, '#5c8cbc', [20 + d * 5, 18 + y], [20 + d * 16, 9 + y - f * 3]);
    }
    const abdomen = U(E(20, 29 + y, 7, 7), P([15, 32 + y], [25, 32 + y], [20, 39 + y]));
    solid(p.s, abdomen, RAMP.cheese, { depth: 2 });
    for (const band of [26, 30, 34]) each(p.s, And(abdomen, R(0, band + y, 40, 2)), (x, yy) => p.s.set(x, yy, x > 23 ? '#0c0604' : '#2c1a08'));
    dots(p.s, INK, [19, 39 + y], [20, 39 + y], [20, 38 + y]);
    solid(p.s, E(20, 15 + y, 8, 7), RAMP.cheese, { depth: 2 });
    for (const d of [-1, 1]) {
      solid(p.s, E(20 + d * 4.6, 14 + y, 3.4, 4.2), RAMP.red);
      p.s.set(20 + d * 5 - 1, 12 + y, '#ffffff');
      bloom(p, 20 + d * 4.6, 14 + y, 3, '#ff3a1c');
      path(p.s, INK, [20 + d * 3, 8 + y], [20 + d * 5, 3 + y], [20 + d * 10, 3 + y]);
      path(p.s, INK, [20 + d * 2, 20 + y], [20 + d * 4, 22 + y], [20 + d, 23 + y]);
    }
  }],
  pterano: ['sky', (p, f) => {
    const y = f;
    for (const d of [-1, 1]) {
      const at = (x, yy) => [20 + d * x, yy + y];
      const tip = f * 3;
      solid(p.s, P(at(3, 23), at(10, 16), at(20, 10 + tip), at(17, 19), at(19, 25 + tip), at(13, 23), at(13, 30), at(8, 27), at(5, 32)), RAMP.crimson, { depth: 2, spec: false });
      path(p.s, RAMP.orange[3], at(3, 23), at(10, 16), at(19, 11 + tip));
      path(p.s, RAMP.crimson[1], at(10, 17), at(13, 23));
      path(p.s, RAMP.crimson[1], at(7, 20), at(8, 27));
    }
    solid(p.s, E(20, 29 + y, 5.4, 7.4), RAMP.orange, { depth: 2 });
    solid(p.s, E(20, 31 + y, 2.8, 4.6), RAMP.dough, { edge: false, spec: false, depth: 1 });
    for (const yy of [29, 32, 34]) line(p.s, 19, yy + y, 21, yy + y, RAMP.dough[1]);
    for (const d of [-1, 1]) {
      line(p.s, 20 + d * 3, 35 + y, 20 + d * 3, 38, RAMP.gold[2]);
      path(p.s, RAMP.gold[3], [20 + d, 39], [20 + d * 3, 38], [20 + d * 6, 39]);
    }
    solid(p.s, P([23, 10 + y], [28, 3 + y], [37, 1 + y], [31, 7 + y], [27, 13 + y]), RAMP.red, { spec: false, depth: 1 });
    solid(p.s, E(21, 15 + y, 7.4, 6.4), RAMP.orange, { depth: 2 });
    solid(p.s, P([15, 14 + y], [24, 18 + y], [16, 24 + y], [4, 31 + y], [9, 21 + y]), RAMP.cheese, { depth: 1, spec: false });
    path(p.s, RAMP.cheese[0], [20, 18 + y], [11, 24 + y], [5, 30 + y]);
    eyes(p, p.s, 21, 11 + y, '#fff04a', 'fierce', 1);
  }],
  whelp: ['volcano', (p, f) => dragon(p, f, { scales: RAMP.orange, belly: RAMP.cheese, horn: RAMP.dough, wings: RAMP.red, eyes: '#fff04a' })],
  wyrm: ['volcano', (p, f) => dragon(p, f, { scales: ['#0a060a', '#2a2028', '#46383e', '#6c585c', '#a89094'], belly: RAMP.fire, horn: RAMP.stone, wings: RAMP.leather, eyes: '#ff8a14', cracks: '#ff8a1e' })],
  scoville: ['volcano', (p, f) => {
    for (let i = 0; i < 5; i += 1) flame(p, p.back, 4 + i * 8, 40, 9, 17 + (i % 2) * 9, (f + i) % 2);
    dragon(p, f, { scales: RAMP.red, belly: RAMP.cheese, horn: RAMP.leaf, wings: RAMP.crimson, eyes: '#ffe62a', cracks: '#ffd23c' });
  }],
  frost: ['oven', (p, f) => {
    dragon(p, f, { scales: RAMP.frost, belly: RAMP.white, horn: RAMP.ice, wings: RAMP.ice, eyes: '#fff8a0', cracks: '#e0fbff' });
    for (let i = 0; i < 6; i += 1) crystal(p.s, 3 + i * 7, 41, 5, 7 + (i % 3) * 3, (i - 2.5) * .12);
  }],
  hydra: ['truffle', (p, f) => {
    const knot = RAMP.dough;
    for (const [x, y] of [[8, 17], [32, 17], [20, 11]]) solid(p.s, L(5, [20, 34], [20 + (x - 20) * .25, 26], [x, 26], [x, y + 2]), knot, { spec: false, depth: 1 });
    solid(p.s, E(20, 35, 11, 6.4), knot, { depth: 2 });
    for (const [x, y, bob] of [[8, 16, f], [32, 16, 1 - f], [20, 9, f]]) {
      solid(p.s, E(x, y + bob, 6.4, 5.8), knot, { depth: 2 });
      path(p.s, RAMP.crust[2], [x - 4, y - 3 + bob], [x - 1, y - 5 + bob], [x + 3, y - 3 + bob]);
      leaf(p.s, x - 3, y - 4 + bob, 5, -2.2);
      for (const d of [-1, 1]) {
        const ex = x + (d < 0 ? -3 : 1);
        dots(p.s, '#d4ff3a', [ex, y - 1 + bob], [ex + 1, y - 1 + bob], [ex + (d < 0 ? 1 : 0), y + bob]);
        dots(p.s, INK, [ex + (d < 0 ? 0 : 1), y - 2 + bob], [ex + (d < 0 ? 1 : 0), y - 1 + bob]);
        bloom(p, ex + 1, y + bob, 1.6, '#a8ff2a');
      }
      fill(p.s, R(x - 3, y + 2 + bob, 6, 2), '#38060a');
      dots(p.s, '#fff6e4', [x - 3, y + 2 + bob], [x - 1, y + 2 + bob], [x + 2, y + 2 + bob]);
    }
  }],
  anchovy: ['sea', (p, f) => {
    line(p.s, 33, 6, 33, 39, RAMP.wood[2]);
    solid(p.s, P([33, 1], [36, 8], [30, 8]), RAMP.steel, { spec: false, depth: 1 });
    solid(p.s, P([20, 31], [11, 39 - f], [20, 37], [28, 39 - f], [21, 31]), RAMP.teal, { spec: false, depth: 1 });
    solid(p.s, P([20, 5], [27, 10], [28, 20], [23, 33], [18, 33], [12, 22], [13, 10]), RAMP.ice, { depth: 3 });
    for (const d of [-1, 1]) solid(p.s, P([20 + d * 7, 22], [20 + d * 13, 24 + f * 2], [20 + d * 6, 28]), RAMP.teal, { spec: false, depth: 1 });
    solid(p.s, P([13, 9], [15, 3], [20, 2], [26, 4], [27, 10], [20, 7]), RAMP.gold, { spec: false, depth: 1 });
    solid(p.s, P([19, 3], [15, 0], [27, 0], [24, 2], [22, 4]), RAMP.red, { spec: false, depth: 1 });
    face(p, 20, 12, '#ffe04a', { gap: 1, wide: 5 });
    for (const [x, y] of [[16, 27], [20, 28], [24, 26], [18, 30], [22, 31]]) path(p.s, RAMP.ice[1], [x - 1, y - 1], [x, y], [x + 1, y - 1]);
  }],
  turtle: ['sea', (p, f) => {
    for (const d of [-1, 1]) {
      solid(p.s, E(20 + d * 13, 31, 5, 3.6), RAMP.leaf);
      solid(p.s, E(20 + d * 8, 37, 4, 3), RAMP.leaf);
    }
    solid(p.s, Cut(E(20, 28, 17, 20), R(0, 30, 40, 20)), RAMP.crust, { depth: 3 });
    solid(p.s, Cut(E(20, 27, 13.4, 15.6), R(0, 28, 40, 20)), RAMP.cheese, { depth: 2 });
    for (const [x, y, r] of [[13, 19, 2.6], [22, 16, 2.4], [28, 23, 2.4], [16, 25, 2]]) solid(p.s, E(x, y, r, r * .85), RAMP.sauce, { spec: false, depth: 1 });
    solid(p.s, E(20, 30 + f, 7.6, 6.6), RAMP.leaf, { depth: 2 });
    face(p, 20, 26 + f, '#ffe04a', { gap: 1, wide: 4 });
  }],
  snail: ['sea', (p, f) => {
    const slime = ['#2c3c10', '#6c8438', '#a4c05c', '#d0ea8c', '#f4ffcc'];
    solid(p.s, P([4, 38], [10, 33], [13, 26], [19, 27], [20, 33], [30, 33], [38, 38], [20, 40]), slime, { depth: 2, spec: false });
    solid(p.s, E(26, 22, 12.4, 12), RAMP.cream, { depth: 3 });
    path(p.s, RAMP.cream[1], [26, 22], [28, 21], [29, 24], [26, 26], [22, 24], [22, 19], [26, 16], [31, 17], [34, 22], [33, 28], [28, 31], [21, 30], [18, 27]);
    for (const [x, bob] of [[9, f], [18, 1 - f]]) {
      solid(p.s, L(2.2, [x + 3, 30], [x + 1, 23], [x, 17 + bob]), slime, { spec: false, depth: 1 });
      solid(p.s, E(x, 15 + bob, 4, 4), ['#7a3a02', '#e0a41c', '#ffd83c', '#fff6a0', '#ffffff'], { depth: 1 });
      fill(p.s, R(x - 1, 14 + bob, 2, 3), INK);
      p.s.set(x - 2, 13 + bob, '#ffffff');
    }
    path(p.s, INK, [11, 33], [14, 32], [17, 34]);
  }],
  trex: ['jungle', (p, f) => {
    solid(p.s, P([16, 19], [29, 19], [33, 28], [33, 40], [12, 40], [13, 29]), RAMP.orange, { depth: 3, spec: false });
    for (const [x, y] of [[12, 28], [27, 29]]) {
      solid(p.s, L(3, [x + 3, y - 1], [x, y + 2 + f], [x + 2, y + 4 + f]), RAMP.orange, { spec: false, depth: 1 });
      dots(p.s, '#fffbe8', [x + 3, y + 5 + f]);
    }
    solid(p.s, P([9, 21 + f], [27, 20 + f], [28, 24 + f], [20, 27 + f], [11, 26 + f]), RAMP.orange, { spec: false, depth: 1 });
    fill(p.s, P([9, 17], [27, 18], [26, 21 + f], [10, 22 + f]), '#4c0a08');
    solid(p.s, P([6, 15], [7, 10], [15, 7], [20, 3], [30, 4], [33, 10], [32, 20], [26, 21], [24, 17], [8, 18]), RAMP.orange, { depth: 3 });
    for (let x = 8; x < 25; x += 3) dots(p.s, '#fffaec', [x, 18], [x + 1, 18], [x, 19]);
    for (let x = 11; x < 25; x += 3) dots(p.s, '#fffaec', [x, 21 + f], [x + 1, 21 + f], [x + 1, 20 + f]);
    fill(p.s, E(23.5, 10.5, 3, 2.6), '#ffde2a');
    fill(p.s, R(23, 9, 2, 4), INK);
    p.s.set(22, 9, '#ffffff');
    bloom(p, 23.5, 10.5, 3, '#ffb42a');
    line(p.s, 19, 5, 28, 9, RAMP.orange[0]);
    dots(p.s, RAMP.orange[0], [9, 12], [10, 12]);
    for (const [x, y] of [[27, 6], [30, 13], [18, 8]]) solid(p.s, E(x, y, 1.6), RAMP.sauce, { spec: false, depth: 1 });
  }],
  tricera: ['jungle', (p, f) => {
    solid(p.s, E(20, 35, 12, 7), RAMP.druid, { depth: 2 });
    for (let i = 0; i < 9; i += 1) {
      const a = Math.PI + i / 8 * Math.PI;
      solid(p.s, E(20 + Math.cos(a) * 14.4, 19 + f + Math.sin(a) * 13, 2.4), RAMP.dough, { spec: false, depth: 1 });
    }
    solid(p.s, E(20, 18 + f, 13.6, 11.6), RAMP.orange, { depth: 3 });
    solid(p.s, E(20, 17 + f, 9, 7.4), RAMP.crimson, { spec: false, depth: 2 });
    solid(p.s, P([12, 18 + f], [28, 18 + f], [27, 27 + f], [23, 35 + f], [17, 35 + f], [13, 27 + f]), RAMP.druid, { depth: 2 });
    for (const d of [-1, 1]) solid(p.s, P([20 + d * 4, 18 + f], [20 + d * 9, 10 + f], [20 + d * 15, 5 + f], [20 + d * 11, 13 + f], [20 + d * 8, 21 + f]), RAMP.white, { spec: false, depth: 1 });
    eyes(p, p.s, 20, 20 + f, '#ffd23c', 'fierce', 1);
    solid(p.s, P([20, 22 + f], [23, 30 + f], [17, 30 + f]), RAMP.white, { spec: false, depth: 1 });
    solid(p.s, P([16, 31 + f], [24, 31 + f], [20, 38 + f]), RAMP.wood, { spec: false, depth: 1 });
  }],
  stego: ['jungle', (p, f) => {
    for (const [x, y, k] of [[13, 19, .8], [18, 15, 1], [24, 13, 1.15], [30, 17, 1], [34, 23, .75]]) {
      solid(p.s, P([x, y - 7 * k - f], [x + 4 * k, y], [x, y + 4 * k], [x - 4 * k, y]), RAMP.red, { depth: 1, spec: false });
    }
    solid(p.s, L(3.6, [30, 30], [35, 29], [37, 24 + f]), RAMP.teal, { spec: false, depth: 1 });
    path(p.s, '#fff2cc', [36, 23 + f], [38, 19 + f]);
    path(p.s, '#fff2cc', [34, 25 + f], [39, 24 + f]);
    for (const x of [13, 19, 26, 31]) solid(p.s, R(x - 2, 29, 4, 10), RAMP.teal, { spec: false, depth: 1 });
    solid(p.s, E(23, 26, 12.4, 8.6), RAMP.teal, { depth: 3 });
    for (const [x, y] of [[21, 22], [27, 25], [23, 30]]) fill(p.s, E(x, y, 1.6), RAMP.teal[3]);
    solid(p.s, E(10, 28 + f, 7.6, 6.2), RAMP.teal, { depth: 2 });
    fill(p.s, E(8.6, 26 + f, 2.4, 2), '#ffd23c');
    fill(p.s, R(8, 25 + f, 2, 3), INK);
    line(p.s, 5, 23 + f, 12, 24 + f, RAMP.teal[0]);
    path(p.s, INK, [3, 31 + f], [7, 32 + f], [12, 31 + f]);
    bloom(p, 8.6, 26 + f, 2.4, '#ffb42a');
  }],
  shellosaur: ['jungle', (p, f) => {
    // A long-necked sauropod in profile, wearing a calzone-crust shell.
    solid(p.s, L(3.4, [33, 31], [37, 34], [39, 30 - f]), RAMP.leaf, { spec: false, depth: 1 });
    solid(p.s, P([22, 25], [16, 23], [14, 17], [15, 10 + f], [9, 10 + f], [8, 19], [10, 28], [18, 33]), RAMP.leaf, { spec: false, depth: 2 });
    for (const [x, y] of [[10, 17], [10, 21], [12, 25], [15, 29]]) line(p.s, x, y, x + 2, y, RAMP.dough[2]);
    for (const x of [15, 21, 28, 33]) {
      solid(p.s, R(x - 2, 31, 5, 8), RAMP.leaf, { spec: false, depth: 1 });
      dots(p.s, RAMP.dough[3], [x - 1, 38], [x + 1, 38]);
    }
    solid(p.s, E(24, 29, 11, 6), RAMP.leaf, { depth: 2, spec: false });
    solid(p.s, Cut(E(25, 29, 11.4, 13), R(0, 30, 40, 20)), RAMP.crust, { depth: 3 });
    for (let i = 0; i < 8; i += 1) solid(p.s, E(15.4 + i * 2.8, 29.6 + Math.sin(i / 7 * Math.PI) * 1.6, 1.7), RAMP.crust, { spec: false, depth: 1 });
    path(p.s, RAMP.crust[1], [20, 22], [24, 19], [29, 21]);
    path(p.s, RAMP.crust[1], [28, 25], [32, 23], [34, 26]);
    for (const [x, y] of [[20, 25], [26, 23], [31, 20]]) solid(p.s, E(x, y, 1.6), RAMP.sauce, { spec: false, depth: 1 });
    // Head: a round skull with a snout reaching left.
    solid(p.s, U(E(13, 8 + f, 6.4, 5.6), E(7, 10.4 + f, 5, 3.6)), RAMP.leaf, { depth: 2 });
    fill(p.s, R(11, 5 + f, 4, 4), INK);
    fill(p.s, R(12, 6 + f, 2, 2), '#ffe23c');
    p.s.set(12, 6 + f, '#ffffff');
    line(p.s, 9, 4 + f, 15, 4 + f, RAMP.leaf[0]);
    dots(p.s, INK, [4, 9 + f]);
    path(p.s, INK, [3, 12 + f], [8, 13 + f], [13, 11 + f]);
    dots(p.s, '#fffaf0', [5, 13 + f], [8, 14 + f]);
    bloom(p, 13, 7 + f, 2.6, '#ffb42a');
  }],
  gorgonzilla: ['oven', (p, f) => {
    const hide = ['#262c1c', '#7c8064', '#c4c6a4', '#e8e8cc', '#ffffee'];
    for (let i = 0; i < 5; i += 1) crystal(p.s, 28 + Math.sin(i * .9) * 4, 11 + i * 6.4, 5, 9 - i * .5, .6 + i * .24, RAMP.teal);
    solid(p.s, P([13, 18], [26, 18], [32, 28], [33, 40], [8, 40], [9, 28]), hide, { depth: 3, spec: false });
    for (const d of [-1, 1]) solid(p.s, L(3.6, [20 + d * 8, 25], [20 + d * 12, 29 + (d > 0 ? f : -f)], [20 + d * 10, 32 + (d > 0 ? f : -f)]), hide, { spec: false, depth: 1 });
    for (const [x, y, r] of [[13, 31, 2], [25, 28, 2.4], [27, 36, 1.8], [17, 36, 2.2]]) solid(p.s, E(x, y, r, r * .8), RAMP.teal, { spec: false, depth: 1 });
    solid(p.s, U(E(20, 13 + f, 10, 8.4), R(12, 14 + f, 16, 8)), hide, { depth: 2 });
    for (const [x, y] of [[13, 8], [27, 9]]) solid(p.s, E(x, y + f, 2, 1.6), RAMP.teal, { spec: false, depth: 1 });
    face(p, 20, 10 + f, '#5ffcff', { gap: 2, wide: 6 });
    glow(p, p.front, 20, 25 + f, 5, '#5ffcff', .6);
  }],
  tomato: ['kitchen', (p, f) => {
    for (const d of [-1, 1]) {
      solid(p.s, E(20 + d * 6, 37, 4, 2.6), RAMP.leaf);
      solid(p.s, E(20 + d * 15, 26 + (d > 0 ? f : -f), 3.4, 3.2), RAMP.red);
    }
    solid(p.s, E(20, 24 + f, 13.6, 12.4), RAMP.red, { depth: 4 });
    line(p.s, 20, 11 + f, 22, 5 + f, RAMP.leaf[1]);
    for (let i = 0; i < 6; i += 1) leaf(p.s, 20, 12 + f, 8, -Math.PI / 2 + (i - 2.5) * .68);
    fill(p.s, L(1.6, [11, 20 + f], [13, 16 + f]), RAMP.red[4]);
    face(p, 20, 20 + f, '#fff04a', { gap: 2, wide: 7 });
  }],
  pineapple: ['jungle', (p, f) => {
    for (let i = 0; i < 7; i += 1) leaf(p.s, 20, 17 + f, 17 - Math.abs(i - 3) * 1.4, -Math.PI / 2 + (i - 3) * .42);
    const body = E(20, 27 + f, 10.4, 12.6);
    solid(p.s, body, RAMP.cheese, { depth: 3 });
    each(p.s, body, (x, y) => { if ((x + y - f) % 6 === 0 || (x - y + f + 60) % 6 === 0) p.s.set(x, y, x > 24 ? RAMP.cheese[0] : RAMP.cheese[1]); });
    solid(p.s, E(20, 26 + f, 8, 7.6), RAMP.cheese, { edge: false, spec: false, depth: 1 });
    face(p, 20, 22 + f, '#ff8a1e', { gap: 1, wide: 5 });
    fill(p.s, Cut(E(24, 23.6 + f, 4), E(24, 23.6 + f, 2.8)), RAMP.gold[3]);
    path(p.s, RAMP.gold[3], [27, 26 + f], [29, 31 + f], [28, 35 + f]);
    solid(p.s, P([15, 15 + f], [14, 9 + f], [17, 12 + f], [20, 8 + f], [23, 12 + f], [26, 9 + f], [25, 15 + f]), RAMP.gold, { depth: 1, spec: false });
    dots(p.s, '#ff4a5a', [19, 13 + f], [20, 13 + f]);
  }],
  wheel: ['kitchen', (p, f) => {
    streaks(p.back, '#ffe696', [12, 0 - f, 6], [20, 0, 4 + f], [29, 1 - f, 7]);
    const bite = P([22, 21], [30, 2], [40, 12]);
    solid(p.s, Cut(E(23, 22, 14.6, 15), bite), RAMP.crust, { depth: 3 });
    solid(p.s, Cut(E(21, 21, 14, 14.6), bite), RAMP.cheese, { depth: 4 });
    path(p.s, RAMP.cheese[4], [22, 20], [28, 8]);
    path(p.s, RAMP.cheese[0], [22, 22], [34, 14]);
    for (const [x, y, r] of [[12, 13, 2.8], [19, 9, 1.6], [32, 25, 2.8], [11, 29, 2.4], [23, 33, 1.8], [30, 32, 1.4]]) {
      fill(p.s, E(x + f * .5, y, r), RAMP.cheese[0]);
      fill(p.s, E(x + f * .5 + .5, y + .6, r - .7), RAMP.cheese[1]);
      p.s.set(x + r * .5, y + r * .8, RAMP.cheese[3]);
    }
    face(p, 20, 18, '#fff04a', { gap: 2, wide: 7 });
    for (const [x, y] of [[35, 5], [38, 9 + f]]) solid(p.s, R(x - 1, y - 1, 3, 3), RAMP.cheese, { spec: false, depth: 1 });
  }],
  brioche: ['mozzarella', (p, f) => {
    solid(p.s, P([10, 29], [30, 29], [35, 40], [5, 40]), RAMP.violet, { depth: 2, spec: false });
    solid(p.s, E(20, 23 + f, 12.4, 10), RAMP.crust, { depth: 3 });
    solid(p.s, E(20, 13 + f, 7.6, 6), RAMP.crust, { depth: 2 });
    path(p.s, RAMP.crust[4], [16, 11 + f], [19, 9 + f], [23, 11 + f]);
    eyes(p, p.s, 20, 19 + f, '#7ad8ff', 'cute', 3);
    for (const d of [-1, 1]) {
      path(p.s, INK, [20 + d * 6 - (d > 0 ? 1 : 0), 19 + f], [20 + d * 9 - (d > 0 ? 1 : 0), 17 + f]);
      fill(p.s, R(20 + d * 8 - 1, 25 + f, 3, 2), '#f4807c');
    }
    stamp(p.s, ['.rr..rr.', 'rrrrrrrr', '.rrrrrr.', '...rr...'], { r: '#d4204c' }, 16, 25 + f);
    dots(p.s, '#ff8a9c', [17, 26 + f], [22, 26 + f]);
    crown(p.s, 20, 16 + f);
    for (let i = -3; i <= 3; i += 1) solid(p.s, E(20 + i * 3.6, 33 - Math.abs(i) * .5 + (i % 2 ? 0 : 0), 1.8), RAMP.white, { spec: false, depth: 1 });
  }],
  yeastbeast: ['sewer', (p, f) => {
    blob(p, p.s, f, RAMP.dough, [[4, 38], [5, 29], [9, 25], [7, 16], [13, 9], [20, 11], [28, 7], [35, 15], [33, 23], [38, 30], [35, 39], [29, 35], [25, 40], [20, 36], [14, 40], [10, 35]]);
    for (const [x, y, r] of [[11, 15, 2.6], [30, 12, 2], [32, 28, 2.4], [8, 31, 1.8], [21, 11, 1.4]]) solid(p.s, E(x, y + f, r), RAMP.dough, { depth: 1 });
    fill(p.s, P([12, 25], [28, 25], [25, 33], [15, 33]), '#3c0e08');
    for (let x = 13; x < 27; x += 3) dots(p.s, '#fff8dc', [x, 25], [x + 1, 25], [x, 26], [x + 1, 32], [x + 1, 31]);
    for (const [x, y, r] of [[14, 18, 3.6], [25, 17, 4.4], [31, 21, 2]]) {
      solid(p.s, E(x, y + f, r), ['#26380a', '#74b41c', '#c4f43a', '#eaff9a', '#ffffff'], { depth: 1, spec: false });
      fill(p.s, R(x - 1, y - 1 + f, 2, Math.max(2, Math.round(r * .8))), INK);
      p.s.set(x - 2, y - 1 + f, '#ffffff');
      bloom(p, x, y + f, r, '#8cff1a');
    }
    line(p.s, 10, 13 + f, 17, 14 + f, RAMP.dough[0]);
    line(p.s, 29, 11 + f, 22, 13 + f, RAMP.dough[0]);
  }],
  deepdish: ['iron', (p, f) => {
    for (const x of [10, 30]) solid(p.s, E(x, 37, 4.6, 3), RAMP.black);
    for (const d of [-1, 1]) solid(p.s, E(20 + d * 17, 20 + f, 3.6, 3), RAMP.steel);
    solid(p.s, P([4, 17 + f], [36, 17 + f], [33, 34 + f], [27, 36 + f], [13, 36 + f], [7, 34 + f]), RAMP.steel, { depth: 3, spec: false });
    solid(p.s, E(20, 17 + f, 16, 5), RAMP.steel, { depth: 1 });
    pizza(p.s, 20, 16 + f, 13.6, .28);
    solid(p.s, R(9, 23 + f, 22, 6), RAMP.black, { spec: false, depth: 1 });
    for (const [x, d] of [[12, 1], [23, -1]]) {
      fill(p.s, P([x, 24 + f + (d < 0 ? 1 : -.2)], [x + 5, 24 + f + (d > 0 ? 1 : -.2)], [x + 4, 27 + f], [x + 1, 27 + f]), '#ffe9a0');
      bloom(p, x + 2.5, 26 + f, 4, '#ff8a14');
    }
    path(p.s, '#ff7a14', [14, 31 + f], [17, 30 + f], [20, 32 + f], [23, 30 + f], [26, 31 + f]);
    for (let i = 0; i < 6; i += 1) p.s.set(9 + i * 4.4, 33 + f, RAMP.steel[4]);
    steam(p.front, 17, 11, f);
  }],
  cardinal_calzone: ['crypt', (p, f) => {
    solid(p.s, P([12, 27], [28, 27], [34, 40], [6, 40]), RAMP.red, { depth: 2, spec: false });
    fill(p.s, R(19, 28, 2, 12), RAMP.gold[2]);
    line(p.s, 35, 14, 35, 39, RAMP.gold[2]);
    fill(p.s, Cut(Cut(E(33, 12, 4), E(33, 12, 2)), R(28, 12, 4, 8)), RAMP.gold[3]);
    solid(p.s, Cut(E(20, 25 + f, 13.6, 13), R(0, 27 + f, 40, 20)), RAMP.crust, { depth: 3 });
    for (let i = 0; i < 9; i += 1) solid(p.s, E(8.4 + i * 2.9, 27 + f + Math.sin(i / 8 * Math.PI) * 2, 1.8), RAMP.crust, { spec: false, depth: 1 });
    face(p, 20, 17 + f, '#ffd23c', { gap: 2, wide: 6 });
    solid(p.s, P([12, 13 + f], [14, 6 + f], [20, 1 + f], [26, 6 + f], [28, 13 + f], [20, 11 + f]), RAMP.red, { depth: 1, spec: false });
    solid(p.s, L(2.4, [11, 13 + f], [20, 11 + f], [29, 13 + f]), RAMP.red, { spec: false, depth: 1 });
    fill(p.s, U(R(19, 3 + f, 2, 7), R(17, 5 + f, 6, 1)), RAMP.gold[3]);
  }],
  towerofpizza: ['sky', (p, f) => {
    for (let i = 0; i < 5; i += 1) {
      const y = 33 - i * 6, w = 11 - i * .8, x = 20 + i * 1.2 + (i > 2 ? f : 0);
      solid(p.s, R(x - w, y, w * 2, 6), RAMP.cream, { depth: 2, spec: false });
      for (let j = -2; j <= 2; j += 1) fill(p.s, U(R(x + j * w * .38 - 1, y + 2, 2, 4), R(x + j * w * .38 - 1, y + 1.4, 1, 1)), RAMP.leather[1]);
      solid(p.s, L(2.2, [x - w - 1, y], [x + w + 1, y]), RAMP.crust, { spec: false, depth: 1 });
    }
    pizza(p.s, 25.6 + f, 7, 8.4, .34);
    line(p.s, 26 + f, 6, 26 + f, 0, RAMP.wood[1]);
    fill(p.s, P([27 + f, 0], [34 + f, 2], [27 + f, 4]), RAMP.red[2]);
    solid(p.s, E(22, 23, 7.4, 6.4), RAMP.cream, { spec: false, depth: 1 });
    face(p, 22, 19, '#ff9a2a', { gap: 1, wide: 4 });
  }],
  vesuvioli: ['volcano', (p, f) => {
    for (let i = -2; i <= 2; i += 1) flame(p, p.back, 20 + i * 3.4, 15, 6, 15 - Math.abs(i) * 3, (f + i + 4) % 2);
    solid(p.s, P([2, 37], [14, 13], [26, 13], [38, 37]), RAMP.druid, { depth: 3, spec: false });
    for (let i = 0; i < 12; i += 1) solid(p.s, E(3.4 + i * 3, 37 + Math.sin(i / 11 * Math.PI) * 1.4, 2, 1.8), RAMP.crust, { spec: false, depth: 1 });
    fill(p.s, P([14, 13], [26, 13], [28, 17], [26, 22 + f], [24, 17], [21, 17], [20, 24 - f], [18, 18], [15, 18], [14, 21 + f], [12, 17]), RAMP.fire[2]);
    fill(p.s, R(14, 13, 12, 3), RAMP.fire[3]);
    line(p.s, 15, 13, 24, 13, RAMP.fire[4]);
    bloom(p, 20, 15, 8, '#ff7a14');
    face(p, 20, 24, '#ffb42a', { gap: 2, wide: 7 });
  }],
  kraken: ['sea', (p, f) => {
    const skin = ['#3c0828', '#942458', '#d44c88', '#f888b4', '#ffd4e4'];
    for (const pts of [[[15, 25], [6, 27], [3, 21 - f], [6, 16 - f]], [[25, 25], [34, 28], [37, 22 + f], [34, 17 + f]], [[16, 28], [9, 32], [4, 31], [3, 38]], [[24, 28], [31, 33], [36, 32], [37, 39]], [[18, 29], [16, 34 + f], [11, 36], [12, 40]], [[22, 29], [24, 35 - f], [29, 37], [27, 40]]]) tentacle(p, skin, pts);
    for (const [x, y] of [[4, 20], [35, 21], [7, 32], [33, 33], [14, 36], [26, 36]]) p.s.set(x, y, skin[4]);
    solid(p.s, P([11, 25], [9, 15], [13, 6 + f], [20, 4 + f], [27, 6 + f], [31, 15], [29, 25], [20, 29]), skin, { depth: 4 });
    for (const [x, y] of [[14, 10], [25, 8], [27, 13]]) fill(p.s, E(x, y + f, 1.6), skin[3]);
    eyes(p, p.s, 20, 17 + f, '#ffe04a', 'glow', 2);
    line(p.s, 12, 13 + f, 18, 17 + f, skin[0]);
    line(p.s, 27, 13 + f, 21, 17 + f, skin[0]);
    solid(p.s, P([17, 23 + f], [23, 23 + f], [20, 28 + f]), RAMP.cheese, { spec: false, depth: 1 });
  }],
  mothzarella: ['basil', (p, f) => {
    for (const d of [-1, 1]) {
      const at = (x, y) => [20 + d * x, y];
      solid(p.s, P(at(2, 18), at(8, 7 - f * 2), at(16, 4 - f * 2), at(19, 9 - f), at(16, 18), at(10, 22), at(3, 23)), RAMP.cheese, { depth: 2, spec: false });
      solid(p.s, P(at(3, 23), at(13, 24), at(16, 31 + f), at(12, 36 + f), at(9, 32), at(6, 37 + f), at(2, 29)), RAMP.dough, { depth: 2, spec: false });
      solid(p.s, E(20 + d * 11.4, 12 - f, 3.4), RAMP.sauce);
      fill(p.s, E(20 + d * 11.4, 12 - f, 1.4), RAMP.cheese[4]);
      solid(p.s, E(20 + d * 8.4, 29, 2.4), RAMP.sauce, { spec: false });
      path(p.s, RAMP.wood[2], at(2, 12), at(5, 4), at(10, 2));
      dots(p.s, RAMP.wood[3], at(5, 2), at(8, 4), at(3, 6));
    }
    solid(p.s, E(20, 28, 3.8, 8.4), RAMP.dough, { depth: 1, spec: false });
    for (const y of [26, 30, 33]) line(p.s, 18, y, 21, y, RAMP.dough[1]);
    solid(p.s, E(20, 17, 6, 5.4), RAMP.cream, { depth: 2 });
    eyes(p, p.s, 20, 15, '#ff6a2a', 'glow', 0);
    solid(p.s, L(2.6, [15, 22], [20, 23], [25, 22]), RAMP.white, { spec: false, depth: 1 });
  }],
  inspector: ['kitchen', (p, f) => {
    solid(p.s, P([13, 24], [27, 24], [34, 40], [6, 40]), RAMP.black, { depth: 2, spec: false });
    solid(p.s, P([16, 24], [24, 24], [20, 31]), RAMP.white, { spec: false, depth: 1 });
    solid(p.s, P([19, 26], [21, 26], [22, 33], [20, 36], [18, 33]), RAMP.red, { spec: false, depth: 1 });
    solid(p.s, E(20, 17 + f, 8, 8.4), RAMP.skin, { depth: 2 });
    for (const d of [-1, 1]) {
      const x = 20 + d * 4;
      fill(p.s, E(x, 15.5 + f, 3.4), INK);
      fill(p.s, E(x, 15.5 + f, 2.2), '#bfeaff');
      fill(p.s, R(x - 1, 15 + f, 2, 2), INK);
      p.s.set(x - 2, 14 + f, '#ffffff');
      line(p.s, 20 + d * 7, 11 + f, 20 + d * 2, 12 + f, RAMP.wood[0]);
    }
    solid(p.s, P([13, 21 + f], [17, 19 + f], [20, 21 + f], [23, 19 + f], [27, 21 + f], [23, 23 + f], [20, 22 + f], [17, 23 + f]), RAMP.wood, { spec: false, depth: 1 });
    line(p.s, 18, 25 + f, 21, 25 + f, RAMP.skin[0]);
    solid(p.s, Cut(E(20, 10 + f, 8, 8), R(0, 10 + f, 40, 12)), RAMP.black, { depth: 2, spec: false });
    solid(p.s, L(2.6, [9, 10 + f], [31, 10 + f]), RAMP.black, { spec: false, depth: 1 });
    line(p.s, 13, 8 + f, 26, 8 + f, RAMP.red[2]);
    solid(p.s, R(24, 27, 12, 13), RAMP.wood, { spec: false, depth: 1 });
    fill(p.s, R(26, 29, 8, 10), RAMP.white[3]);
    for (const y of [31, 33, 35]) line(p.s, 27, y, 32, y, RAMP.white[0]);
    path(p.s, RAMP.red[2], [28, 36], [29, 38], [33, 34]);
    fill(p.s, R(28, 26, 4, 3), RAMP.steel[3]);
  }],
  phantom: ['crypt', (p, f) => {
    glow(p, p.back, 20, 22, 19, '#8ac8ff', .65);
    const y = f;
    solid(p.s, P([10, 20 + y], [11, 13 + y], [15, 10 + y], [25, 10 + y], [29, 13 + y], [30, 20 + y], [32, 36 + y], [28, 33 + y], [26, 39], [22, 34 + y], [19, 40], [16, 34 + y], [12, 38], [8, 35 + y]), RAMP.ice, { depth: 4, spec: false });
    for (const d of [-1, 1]) {
      solid(p.s, L(3.2, [20 + d * 9, 24 + y], [20 + d * 14, 24 - y], [20 + d * 14, 29 - y]), RAMP.ice, { spec: false, depth: 1 });
      fill(p.s, E(20 + d * 4, 19 + y, 2.8, 3.4), '#0c1236');
      fill(p.s, R(20 + d * 4 - 1, 19 + y, 2, 2), '#ccffff');
      bloom(p, 20 + d * 4, 20 + y, 4, '#3ce4ff');
    }
    fill(p.s, E(20, 27 + y, 2.6, 3.2), '#0c1236');
    toque(p.s, 20, 17 + y);
  }],
  mothership: ['space', (p, f) => {
    each(p.back, P([15, 25], [25, 25], [34, 40], [6, 40]), (x, y) => { if (bayer(x, y + f * 2) < .62) p.back.set(x, y, y > 33 ? '#6cd46c' : '#c4ffa8'); });
    bloom(p, 20, 33, 7, '#4aff6a');
    solid(p.s, Cut(E(20, 18 + f, 9, 10), R(0, 20 + f, 40, 20)), RAMP.teal, { depth: 2 });
    solid(p.s, E(20, 17 + f, 4, 4.4), RAMP.leaf, { spec: false, depth: 1 });
    for (const d of [-1, 1]) fill(p.s, R(20 + (d < 0 ? -3 : 1), 15 + f, 2, 3), INK);
    path(p.s, '#ffffff', [13, 15 + f], [15, 11 + f], [18, 10 + f]);
    solid(p.s, E(20, 24 + f, 17, 6), RAMP.steel, { depth: 2 });
    pizza(p.s, 20, 22 + f, 11, .26);
    for (let i = 0; i < 7; i += 1) {
      const x = 7 + i * 4.4, y = 25 + f + Math.sin(i / 6 * Math.PI) * 2.6, on = (i + f) % 2;
      fill(p.s, R(x, y, 2, 2), on ? '#ffffff' : '#ff7a4a');
      bloom(p, x + 1, y + 1, 2, on ? '#8aff6a' : '#ff6a3a');
    }
    leaf(p.s, 8, 34 - f, 4, -.8);
    leaf(p.s, 29, 37 - f, 4, 1.2);
  }],
  ganondough_avatar: ['shadow', (p, f) => {
    const skin = ['#201c0c', '#56502c', '#847c4c', '#b0a870', '#e0d8a0'];
    for (let i = 0; i < 7; i += 1) flame(p, p.back, 8 + i * 4, 22 + Math.abs(i - 3) * 2, 6, 19 - Math.abs(i - 3) * 3, (f + i) % 2);
    solid(p.s, P([8, 28], [14, 24], [26, 24], [32, 28], [36, 40], [4, 40]), RAMP.vamp, { depth: 3, spec: false });
    for (const d of [-1, 1]) {
      solid(p.s, E(20 + d * 12, 29, 6, 4.6), RAMP.violet, { depth: 2 });
      for (const [dx, dy] of [[10, 26], [15, 27]]) solid(p.s, P([20 + d * (dx - 2), dy + 1], [20 + d * (dx + 2), dy - 5], [20 + d * (dx + 2), dy + 2]), RAMP.gold, { spec: false, depth: 1 });
    }
    solid(p.s, P([13, 12 + f], [27, 12 + f], [28, 19 + f], [24, 26 + f], [16, 26 + f], [12, 19 + f]), skin, { depth: 2 });
    solid(p.s, P([12, 15 + f], [13, 8 + f], [17, 6 + f], [20, 10 + f], [23, 6 + f], [27, 8 + f], [28, 15 + f], [24, 11 + f], [20, 14 + f], [16, 11 + f]), RAMP.orange, { spec: false, depth: 1 });
    for (const d of [-1, 1]) solid(p.s, P([20 + d * 6, 10 + f], [20 + d * 11, 8 + f], [20 + d * 13, 1 + f], [20 + d * 16, 8 + f], [20 + d * 13, 14 + f], [20 + d * 8, 15 + f]), RAMP.dough, { spec: false, depth: 1 });
    eyes(p, p.s, 20, 15 + f, '#ffd22a', 'glow', 1);
    fill(p.s, R(16, 22 + f, 8, 2), '#240604');
    dots(p.s, '#fff4d8', [16, 23 + f], [16, 22 + f], [23, 22 + f], [23, 23 + f]);
    solid(p.s, P([20, 9 + f], [22, 12 + f], [20, 15 + f], [18, 12 + f]), RAMP.fire, { spec: false, depth: 1 });
    bloom(p, 20, 12 + f, 3, '#ffb42a');
    solid(p.s, E(20, 33, 4.4), RAMP.gold);
    solid(p.s, E(20, 33, 2.4), RAMP.magic, { spec: false });
    bloom(p, 20, 33, 5, '#ff4ac8');
  }],
  // The rival pizzerias, one at the end of each act.
  greasy_gus: ['kitchen', (p, f) => {
    solid(p.s, P([9, 26], [31, 26], [36, 40], [4, 40]), RAMP.white, { depth: 3, spec: false });
    for (const [x, y, r] of [[13, 33, 2.6], [25, 36, 3], [27, 30, 1.6]]) solid(p.s, E(x, y, r, r * .8), RAMP.druid, { edge: false, spec: false, depth: 1 });
    path(p.s, RAMP.white[1], [16, 26], [20, 31], [24, 26]);
    solid(p.s, E(20, 17 + f, 10.5, 10), RAMP.skin, { depth: 3 });
    solid(p.s, P([9, 13 + f], [11, 6 + f], [18, 4 + f], [27, 5 + f], [31, 11 + f], [31, 14 + f], [24, 9 + f], [16, 11 + f], [13, 9 + f]), RAMP.black, { depth: 2, spec: false });
    path(p.s, '#9aa4bc', [14, 7 + f], [20, 5 + f], [26, 7 + f]);
    for (const d of [-1, 1]) line(p.s, 20 + d * 7, 12 + f, 20 + d * 2, 14 + f, RAMP.wood[0]);
    eyes(p, p.s, 20, 15 + f, '#ffb42a', 'fierce', 1);
    solid(p.s, E(20, 20 + f, 2.6, 2), RAMP.pink, { spec: false, depth: 1 });
    solid(p.s, P([13, 23 + f], [17, 21 + f], [20, 23 + f], [23, 21 + f], [27, 23 + f], [23, 24 + f], [17, 24 + f]), RAMP.black, { spec: false, depth: 1 });
    fill(p.s, R(17, 25 + f, 7, 2), '#3c0c10');
    p.s.set(22, 25 + f, '#fff2a0');
    for (const [x, y] of [[11, 18], [30, 20]]) dots(p.s, '#bfe8ff', [x, y + f * 2], [x, y + 1 + f * 2]);
    for (const [x, tall] of [[30, 12], [32, 15], [34, 11], [36, 13]]) solid(p.s, R(x, 36 - tall - ((x / 2) % 2 === f ? 1 : 0), 2, tall), RAMP.cheese, { spec: false, depth: 1 });
    solid(p.s, P([28, 30], [39, 30], [37, 40], [30, 40]), RAMP.red, { depth: 1, spec: false });
  }],
  frostbite_franny: ['oven', (p, f) => {
    glow(p, p.back, 20, 19, 20, '#bff0ff', .55);
    for (const [x, y, h, a] of [[7, 30, 13, -.5], [33, 30, 13, .5], [12, 12, 10, -.9], [28, 12, 10, .9]]) crystal(p.back, x, y, 6, h, a);
    solid(p.s, P([8, 40], [10, 27], [14, 24], [26, 24], [30, 27], [32, 40]), RAMP.royal, { depth: 3, spec: false });
    solid(p.s, E(20, 15 + f, 13, 12.4), RAMP.frost, { depth: 3 });
    solid(p.s, E(20, 16.4 + f, 10.4, 10), RAMP.white, { depth: 2, spec: false });
    solid(p.s, E(20, 17.6 + f, 8.2, 8.4), RAMP.ice, { depth: 2, spec: false });
    solid(p.s, P([12, 15 + f], [14, 9 + f], [20, 8 + f], [26, 9 + f], [28, 15 + f], [24, 12 + f], [22, 15 + f], [18, 11 + f], [15, 14 + f]), RAMP.white, { spec: false, depth: 1 });
    eyes(p, p.s, 20, 16 + f, '#2670ff', 'fierce', 1);
    bloom(p, 20, 17 + f, 5, '#6ad8ff');
    fill(p.s, R(17, 22 + f, 6, 1), '#1c3c8c');
    p.s.set(23, 21 + f, '#1c3c8c');
    for (const d of [-1, 1]) dots(p.s, RAMP.pink[2], [20 + d * 6, 20 + f], [20 + d * 5, 20 + f]);
    solid(p.s, L(4.4, [11, 27 + f], [20, 28.6 + f], [29, 27 + f]), RAMP.red, { spec: false, depth: 1 });
    solid(p.s, P([22, 28 + f], [27, 28 + f], [29, 37 - f], [24, 38 - f]), RAMP.red, { spec: false, depth: 1 });
    for (const [x, y] of [[5, 7], [35, 12], [33, 3], [6, 22]]) sparkle(p, p.front, x, y + ((x + f) % 2), 1, '#e4fbff');
  }],
  wacky_wendell: ['space', (p, f) => {
    solid(p.s, P([9, 27], [31, 27], [35, 40], [5, 40]), RAMP.violet, { depth: 3, spec: false });
    for (const [x, y] of [[11, 34], [16, 38], [28, 33], [24, 37]]) solid(p.s, E(x, y, 1.6), RAMP.gold, { spec: false, depth: 1 });
    for (const d of [-1, 1]) solid(p.s, E(20 + d * 11, 17 + f, 5, 6), RAMP.orange, { spec: false, depth: 2 });
    solid(p.s, E(20, 18 + f, 9.6, 10), RAMP.white, { depth: 3 });
    for (const d of [-1, 1]) {
      solid(p.s, P([20 + d * 4, 12 + f], [20 + d * 6.5, 15 + f], [20 + d * 4, 18 + f], [20 + d * 1.5, 15 + f]), RAMP.frost, { spec: false, depth: 1 });
      fill(p.s, R(20 + d * 4 - 1, 14 + f, 2, 2), INK);
      p.s.set(20 + d * 4 - 1, 14 + f, '#ffffff');
    }
    solid(p.s, E(20, 19.5 + f, 2.8), RAMP.red, { depth: 1 });
    bloom(p, 20, 19.5 + f, 3, '#ff4a3a');
    solid(p.s, P([13, 22 + f], [27, 22 + f], [24, 26.5 + f], [16, 26.5 + f]), RAMP.red, { spec: false, depth: 1 });
    fill(p.s, R(15, 23 + f, 10, 2), '#fff8ee');
    for (const x of [17, 20, 22]) line(p.s, x, 23 + f, x, 24 + f, '#8c8498');
    solid(p.s, Cut(E(20, 10 + f, 8.4, 7), R(0, 10 + f, 40, 12)), RAMP.emerald, { depth: 2, spec: false });
    fill(p.s, R(19, 4 + f, 2, 4), RAMP.gold[2]);
    solid(p.s, E(20 - (f ? 5 : 2), 3 + f, f ? 4.4 : 2, 1.4), RAMP.red, { spec: false, depth: 1 });
    solid(p.s, E(20 + (f ? 5 : 2), 3 + f, f ? 4.4 : 2, 1.4), RAMP.cheese, { spec: false, depth: 1 });
    for (const d of [-1, 1]) solid(p.s, P([20, 29 + f], [20 + d * 8, 26 + f], [20 + d * 8, 32 + f]), RAMP.cheese, { spec: false, depth: 1 });
    solid(p.s, E(20, 29 + f, 2), RAMP.red, { spec: false, depth: 1 });
    coin(p.front, 4, 25 - f * 3, 2.6);
    coin(p.front, 36, 20 + f * 3, 2.6);
  }],
  mr_margin: ['sky', (p, f) => {
    for (const [x, top] of [[1, 12], [8, 20], [29, 17], [35, 8]]) {
      fill(p.back, R(x, top, 5, 40 - top), '#2c3c64');
      for (let y = top + 2; y < 38; y += 4) dots(p.back, (y + x + f) % 3 ? '#ffe48a' : '#8cb4e4', [x + 1, y], [x + 3, y]);
    }
    solid(p.s, P([8, 27], [15, 24], [25, 24], [32, 27], [36, 40], [4, 40]), RAMP.black, { depth: 3, spec: false });
    solid(p.s, P([15, 24], [25, 24], [20, 33]), RAMP.white, { spec: false, depth: 1 });
    solid(p.s, P([19, 26], [21, 26], [22, 34], [20, 37], [18, 34]), RAMP.emerald, { spec: false, depth: 1 });
    solid(p.s, P([12, 9 + f], [28, 9 + f], [28, 20 + f], [24, 25 + f], [16, 25 + f], [12, 20 + f]), RAMP.skin, { depth: 3, spec: false });
    solid(p.s, P([11, 14 + f], [11, 7 + f], [16, 3 + f], [28, 4 + f], [29, 13 + f], [27, 9 + f], [15, 9 + f], [13, 11 + f]), RAMP.steel, { depth: 2, spec: false });
    for (const x of [14, 21]) {
      solid(p.s, R(x, 13 + f, 6, 5), RAMP.black, { spec: false, depth: 1 });
      fill(p.s, R(x + 1, 14 + f, 4, 3), f ? '#9cff8c' : '#c8f0ff');
      p.s.set(x + 1, 14 + f, '#ffffff');
      bloom(p, x + 3, 15 + f, 3, '#6cff8a');
    }
    line(p.s, 19, 14 + f, 21, 14 + f, INK);
    for (const d of [-1, 1]) line(p.s, 20 + d * 7, 11 + f, 20 + d * 2, 12 + f, RAMP.steel[1]);
    line(p.s, 19, 19 + f, 20, 20 + f, RAMP.skin[1]);
    path(p.s, '#5c1a14', [16, 22 + f], [22, 22 + f], [24, 21 + f]);
    solid(p.s, R(26, 31 - f, 12, 9), RAMP.leather, { depth: 2, spec: false });
    path(p.s, RAMP.gold[2], [29, 31 - f], [29, 29 - f], [34, 29 - f], [34, 31 - f]);
    fill(p.s, R(31, 34 - f, 2, 2), RAMP.gold[3]);
    for (let i = 0; i < 3; i += 1) coin(p.s, 7, 38 - i * 3, 3);
    coin(p.front, 6 + f, 20 - f * 3, 2.4);
  }],
  nonna_nera: ['shadow', (p, f) => {
    for (let i = 0; i < 5; i += 1) flame(p, p.back, 6 + i * 7, 30, 8, 22 - Math.abs(i - 2) * 3, (f + i) % 2);
    each(p.back, R(0, 0, 40, 40), (x, y) => { if (p.back.get(x, y)) p.back.blend(x, y, '#5a14a0', .78); });
    solid(p.s, P([6, 40], [9, 25], [14, 21], [26, 21], [31, 25], [34, 40]), RAMP.vamp, { depth: 3, spec: false });
    for (let x = 8; x <= 32; x += 4) line(p.s, x, 37, x + 1, 39, RAMP.violet[3]);
    solid(p.s, E(20, 8 + f, 6.4, 5), RAMP.ash, { depth: 2, spec: false });
    line(p.s, 13, 4 + f, 27, 11 + f, RAMP.wood[3]);
    dots(p.s, RAMP.magic[3], [13, 4 + f], [27, 11 + f]);
    solid(p.s, E(20, 18 + f, 9, 9.4), RAMP.skin, { depth: 3 });
    solid(p.s, P([11, 18 + f], [11, 12 + f], [15, 9 + f], [20, 11 + f], [25, 9 + f], [29, 12 + f], [29, 18 + f], [26, 13 + f], [20, 14 + f], [14, 13 + f]), RAMP.ash, { spec: false, depth: 1 });
    eyes(p, p.s, 20, 16 + f, '#e45cff', 'glow', 1);
    for (const d of [-1, 1]) {
      each(p.s, Cut(E(20 + d * 4, 17.5 + f, 3.8, 3), E(20 + d * 4, 17.5 + f, 2.8, 2.1)), (x, y) => p.s.set(x, y, RAMP.gold[2]));
      line(p.s, 20 + d * 6, 22 + f, 20 + d * 5, 24 + f, RAMP.skin[1]);
    }
    solid(p.s, P([19, 18 + f], [21, 18 + f], [23, 23 + f], [19, 23 + f]), RAMP.skin, { spec: false, depth: 1 });
    path(p.s, '#4c0a20', [17, 25 + f], [19, 26 + f], [23, 25 + f]);
    solid(p.s, P([9, 25], [20, 31], [31, 25], [28, 23], [20, 28], [12, 23]), RAMP.violet, { spec: false, depth: 1 });
    solid(p.s, E(20, 31, 2.4), RAMP.magic, { spec: false });
    bloom(p, 20, 31, 5, '#d45cff');
    solid(p.s, L(2.8, [31, 39], [36, 20 - f]), RAMP.wood, { spec: false, depth: 1 });
    glow(p, p.front, 36, 15 - f, 6, '#c45cff', .8);
    solid(p.s, E(36, 16 - f, 3), RAMP.magic, { depth: 1 });
    for (const [x, y] of [[4, 8], [32, 5], [7, 18]]) sparkle(p, p.front, x, y - ((x + f) % 2) * 2, 1, '#f0b4ff');
  }],
  kitten_slice: ['mozzarella', (p, f) => chef(p, f)],
};

// --- Card back and booster packs ----------------------------------------------
function cardBack() {
  const w = 40, h = 56, p = { s: new Layer(w, h), light: new Layer(w, h) }, s = p.s;
  gradient(s, R(0, 0, w, h), ['#7c2818', '#591812', '#3c0c0c', '#260609'], (x, y) => (x + y) / (w + h));
  each(s, R(0, 0, w, h), (x, y) => { if ((x + y) % 6 === 0 || (x - y + 120) % 6 === 0) s.blend(x, y, '#ffb45a', .2); });
  for (const [inset, color] of [[0, INK], [1, RAMP.gold[1]], [2, RAMP.gold[3]], [3, RAMP.gold[1]], [4, INK], [6, RAMP.gold[2]]]) {
    each(s, Cut(R(inset, inset, w - inset * 2, h - inset * 2), R(inset + 1, inset + 1, w - inset * 2 - 2, h - inset * 2 - 2)), (x, y) => s.set(x, y, color));
  }
  rays(s, 20, 28, 16, '#ffc86a', .22);
  solid(s, E(20, 28, 13.4), RAMP.gold, { depth: 2 });
  solid(s, E(20, 28, 11), RAMP.leather, { depth: 2, spec: false });
  pizza(s, 20, 28, 9);
  for (let i = 0; i < 8; i += 1) {
    const a = i / 8 * Math.PI * 2 + Math.PI / 8;
    solid(s, E(20 + Math.cos(a) * 12.4, 28 + Math.sin(a) * 12.4, 1.2), RAMP.red, { spec: false, depth: 1 });
  }
  for (const [x, y] of [[4, 4], [36, 4], [4, 52], [36, 52]]) {
    solid(s, E(x, y, 3), RAMP.gold, { spec: false });
    fill(s, R(x - 1, y - 1, 2, 2), RAMP.ice[2]);
    s.set(x - 1, y - 1, '#ffffff');
  }
  return { pix: s, light: p.light };
}

function boosterPack(index, f) {
  const w = 33, h = 45, p = { s: new Layer(w, h), light: new Layer(w, h) }, s = p.s;
  const foil = index ? ['#2c0a5c', '#58168e', '#9c3cda', '#d482ff', '#ff7ac8'] : ['#5c0e08', '#a8280c', '#e0641a', '#ffb02a', '#ffe47a'];
  gradient(s, R(0, 0, w, h), [foil[1], foil[3], foil[2], foil[1], foil[0], foil[2], foil[4], foil[1]], (x, y) => (x + y) / (w + h));
  rays(s, 16.5, 21, 14, '#ffffff', .2, f * .2);
  solid(s, E(16.5, 21, 11.4), RAMP.gold, { depth: 2 });
  solid(s, E(16.5, 21, 9), index ? RAMP.violet : RAMP.leather, { depth: 2, spec: false });
  if (index) {
    glow(p, s, 16.5, 21, 10, '#e88aff', .7);
    for (const [x, y, r] of [[16, 20, 6], [21, 16, 2], [11, 25, 2]]) sparkle(p, s, x, y, r - f, '#f4c4ff');
  } else pizza(s, 16.5, 21, 7.4);
  for (const y of [0, h - 5]) {
    solid(s, R(0, y, w, 5), RAMP.gold, { edge: false, spec: false, depth: 1 });
    for (let x = 1; x < w; x += 3) line(s, x, y + 1, x, y + 3, RAMP.gold[1]);
  }
  line(s, 2, 36, 25, 6, mix(foil[4], '#ffffff', .5));
  for (const [x, y] of [[5, 9], [27, 33], [28, 10]]) sparkle(p, s, x, y, 1, '#fff6c0');
  return { pix: s, light: p.light };
}

// --- Composing ------------------------------------------------------------------
const RIM = {
  marinara: '#ffb45a', mozzarella: '#fff0b4', basil: '#a4ffb4', truffle: '#dc9cff', oven: '#c4f4ff', iron: '#ffb46a',
  sewer: '#d4ff7a', crypt: '#ff9ac4', sky: '#fff0c0', sea: '#a4f4ff', jungle: '#fff09a', kitchen: '#fff2d0',
  volcano: '#ffb43c', space: '#a4ffe4', shadow: '#ff7a8c',
};

const entry = (kind, id) => {
  if (kind === 'hero') return ['mozzarella', (p, f) => chef(p, f, { mood: 'happy' })];
  if (kind === 'foe') return FOE_ART[id] || FOE_ART.rat;
  return CARD_ART[id] || CARD_ART.pep_prowler;
};

// One finished frame as pixels, plus where the light should bleed.
export function compose(key, f = 0) {
  const [kind, id] = key.split(':');
  if (kind === 'back') return cardBack();
  if (kind === 'pack') return boosterPack(Number(id) ? 1 : 0, f);
  const [scene, draw] = entry(kind, id);
  const p = { bg: new Layer(), back: new Layer(), s: new Layer(), front: new Layer(), light: new Layer() };
  SCENES[scene](p, seeded(scene + key), f);
  // Push the scenery back so the figure stands in front of it.
  p.bg.px = p.bg.px.map(c => mix(c || INK, '#150822', .18));
  draw(p, f, seeded(key));
  rimLight(p.s, RIM[scene] || '#ffd0a0');
  outline(p.s);
  const out = new Layer();
  for (let y = 0; y < N; y += 1) {
    for (let x = 0; x < N; x += 1) {
      let color = p.bg.get(x, y) || INK;
      if (p.s.get(x - 2, y - 1)) color = mix(color, '#07020c', .45);
      color = p.front.get(x, y) || p.s.get(x, y) || p.back.get(x, y) || color;
      const edge = Math.hypot((x + .5 - N / 2) / (N / 2), (y + .5 - N / 2) / (N / 2));
      if (!p.s.get(x, y) && edge > .9 && bayer(x, y) < (edge - .9) * 2.6) color = mix(color, '#0b0314', .5);
      out.set(x, y, color);
    }
  }
  return { pix: out, light: p.light };
}

// --- Painting canvases -------------------------------------------------------
const cache = new Map();
let beat = 0;

function bitmap(layer) {
  const c = document.createElement('canvas');
  c.width = layer.w;
  c.height = layer.h;
  const g = c.getContext('2d');
  const image = g.createImageData(layer.w, layer.h);
  layer.px.forEach((color, i) => {
    if (!color) return;
    image.data.set([...channels(color), 255], i * 4);
  });
  g.putImageData(image, 0, 0);
  return c;
}

function frame(key, f) {
  const id = `${key}|${f}`;
  let art = cache.get(id);
  if (!art) {
    const { pix, light } = compose(key, f);
    const lit = bitmap(light), soft = document.createElement('canvas');
    soft.width = Math.ceil(light.w / 3);
    soft.height = Math.ceil(light.h / 3);
    soft.getContext('2d').drawImage(lit, 0, 0, soft.width, soft.height);
    art = { base: bitmap(pix), soft };
    cache.set(id, art);
  }
  return art;
}

// Hard pixels first, then the soft bloom HD-2D hangs over them.
function draw(target, key, f, scale) {
  const art = frame(key, f);
  const w = art.base.width * scale, h = art.base.height * scale;
  if (target.width !== w || target.height !== h) {
    target.width = w;
    target.height = h;
  }
  const g = target.getContext('2d');
  g.save();
  g.imageSmoothingEnabled = false;
  g.drawImage(art.base, 0, 0, w, h);
  g.imageSmoothingEnabled = true;
  g.imageSmoothingQuality = 'high';
  g.globalCompositeOperation = 'lighter';
  g.globalAlpha = .3;
  g.drawImage(art.soft, 0, 0, w, h);
  g.restore();
}

export function paint(key, f = 0) {
  const c = document.createElement('canvas');
  draw(c, key, f, 8);
  return c;
}

// Whole art pixels, a little larger than the screen needs, so none come out lopsided.
function scaleFor(target, key) {
  const shown = target.clientWidth * (window.devicePixelRatio || 1);
  const across = key === 'back' ? 40 : key.startsWith('pack') ? 33 : N;
  return shown ? Math.max(2, Math.min(8, Math.ceil(shown / across))) : 6;
}

// Fill every <canvas data-art> under root with its picture.
export function hydrate(root) {
  root.querySelectorAll('canvas[data-art]').forEach(target => {
    const key = target.dataset.art, scale = scaleFor(target, key);
    target.dataset.scale = scale;
    draw(target, key, beat, scale);
  });
}

// Step every picture under the given roots on to the other idle frame.
export function tick(...roots) {
  beat = 1 - beat;
  for (const root of roots) {
    root?.querySelectorAll('canvas[data-art]').forEach(target => draw(target, target.dataset.art, beat, Number(target.dataset.scale) || 6));
  }
}

export const CARD_ART_IDS = Object.keys(CARD_ART);
export const FOE_ART_IDS = Object.keys(FOE_ART);
