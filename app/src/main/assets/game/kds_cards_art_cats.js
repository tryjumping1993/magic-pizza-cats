// The nine house cats of Cast Iron Pizza, one card each (see kds_cards.js). Each is a seated
// portrait with a coat of its own (COATS in kds_cards_pix.js) and a prop nodding to its pizza.
import {
  RAMP, COATS, E, R, P, L, U, Cut, turn, fill, solid, line, path, dots, glow, bloom, sparkle, leaf, sword, cat, plume,
} from './kds_cards_pix.js';

const FUR = name => COATS[name].fur;

// --- Props ----------------------------------------------------------------------
const BUTTON = ['#4a3028', '#b49a8c', '#eadccc', '#fff6ea', '#ffffff'];
const mushroom = (layer, x, y, r) => {
  solid(layer, P([x - r * .55, y + r * .2], [x + r * .55, y + r * .2], [x + r * .7, y + r * 1.8], [x - r * .7, y + r * 1.8]), BUTTON, { spec: false, depth: 1 });
  solid(layer, Cut(E(x, y + r * .5, r, r * .95), R(x - r - 1, y + r * .5, r * 2 + 2, r + 1)), BUTTON, { depth: 1 });
  line(layer, x - r + 1, y + r * .55, x + r - 1, y + r * .55, '#8a6a58');
  dots(layer, '#d8b8a0', [x + r * .4, y - r * .1], [x + r * .1, y + r * .1]);
};

const GARLIC = ['#4a3258', '#b8a0c8', '#f6ecf2', '#ffffff', '#ffffff'];
const garlic = (layer, x, y, r) => {
  solid(layer, U(E(x - r * .45, y + r * .15, r * .62, r * .85), E(x + r * .45, y + r * .15, r * .62, r * .85), E(x, y, r * .7, r),
    P([x - 1.6, y - r * .6], [x + .3, y - r * 1.9], [x + 1.6, y - r * .6])), GARLIC, { spec: false, depth: 1 });
  line(layer, x, y - r * .4, x, y + r * .8, '#a07cb4');
  dots(layer, '#9a6cb8', [x - r * .78, y - r * .1], [x - r * .84, y + r * .3], [x + r * .78, y - r * .1], [x + r * .84, y + r * .3]);
  dots(layer, '#d8c8a0', [x - 1, y + r + .6], [x, y + r + 1], [x + 1, y + r + .6]);
};

const OLIVE = ['#050408', '#26222e', '#3a3646', '#6a6480', '#b4aec8'];
const olive = (layer, x, y, r = 3) => {
  solid(layer, Cut(E(x, y, r), E(x, y, r * .45)), OLIVE, { spec: false, depth: 1 });
  layer.set(x - r * .6, y - r * .6, '#e4e0f4');
};

const dill = (layer, x, y, angle, len = 12) => {
  path(layer, RAMP.leaf[1], ...turn(x, y, angle, [[0, 0], [len, 0]]));
  for (let i = 2; i < len; i += 2) {
    const [bx, by] = turn(x, y, angle, [[i, 0]])[0];
    const [ax, ay] = turn(x, y, angle, [[i + 2, -3.4 + i * .12]])[0];
    const [cx, cy] = turn(x, y, angle, [[i + 2, 3.4 - i * .12]])[0];
    line(layer, bx, by, ax, ay, RAMP.leaf[3]);
    line(layer, bx, by, cx, cy, RAMP.leaf[2]);
    layer.set(ax, ay, RAMP.leaf[4]);
  }
};

// A rasher of bacon lying along a gentle wave: red, a pale stripe of fat, red again.
const bacon = (layer, x, y, w, f = 0) => {
  for (let i = 0; i <= w; i += 1) {
    const cy = Math.round(y + Math.sin((i + f) * .7) * 1.3);
    [RAMP.sauce[3], '#ffd0b0', RAMP.sauce[2], RAMP.sauce[1]].forEach((color, j) => layer.set(x + i, cy + j - 1, color));
  }
};

const tomato = (layer, x, y, r) => {
  solid(layer, E(x, y, r, r * .9), RAMP.red, { depth: 1 });
  leaf(layer, x, y - r * .8, r * .8, -2.4);
  leaf(layer, x, y - r * .8, r * .8, -.7);
};

const pepperoni = (layer, x, y, r) => {
  solid(layer, E(x, y, r), RAMP.sauce, { depth: 1 });
  dots(layer, RAMP.sauce[4], [x - 1, y - 1], [x + 1, y + 1]);
  dots(layer, RAMP.sauce[1], [x + 1, y - 1], [x - 1, y + 1]);
};

// A honey dipper with a golden thread of honey dripping off it.
const dipper = (p, layer, x, y, f) => {
  bloom(p, x, y + 8, 7, '#ffc43a');
  solid(layer, L(2.4, [x + 3, y - 18], [x + .5, y - 2]), RAMP.wood, { depth: 1, spec: false });
  solid(layer, E(x, y + 3, 4, 4.4), RAMP.cheese, { depth: 1 });
  for (const dy of [1.5, 3.5, 5.5]) line(layer, x - 3, y + dy, x + 3, y + dy, RAMP.cheese[1]);
  line(layer, x, y + 7, x, y + 12 + f, RAMP.cheese[3]);
  line(layer, x - 1, y + 7, x - 1, y + 10, RAMP.cheese[2]);
  solid(layer, E(x, y + 14 + f, 1.8, 2.3), RAMP.cheese, { depth: 1, spec: false });
  sparkle(p, p.front, x + 5, y - 2, 1, '#fff6c0');
};

// A squeeze bottle: white for ranch, dark red-brown for barbecue sauce.
const bottle = (layer, x, y, body, label) => {
  solid(layer, R(x - 4, y, 8, 14), body, { depth: 1, spec: false });
  solid(layer, P([x - 4, y], [x + 4, y], [x + 2, y - 4], [x - 2, y - 4]), body, { depth: 1, spec: false });
  solid(layer, R(x - 1, y - 7, 2, 3.4), RAMP.cream, { depth: 1, spec: false });
  fill(layer, R(x - 3, y + 4, 6, 6), label);
  line(layer, x - 3, y + 2, x - 3, y + 12, body[4]);
};

// Puffs of smoke rising, fading as they go.
const smoke = (layer, x, y, f) => {
  [[0, 0, 1.4, '#f6f0ff'], [1.2 - f, -4, 1.7, '#e0d2f8'], [-.4 + f, -8, 2, '#c4acec'], [1, -12, 1.4, '#a48ad0']].forEach(([dx, dy, r, color]) => fill(layer, E(x + dx, y + dy - f, r), color));
};

// --- The cats -------------------------------------------------------------------
export const CAT_ART = {
  // Raven: fluffy tuxedo with a plumed tail, ranch and a swooping feel.
  cat_raven: ['oven', (p, f) => {
    const s = p.s;
    for (const [y, x0, x1] of [[9, 2 - f, 10], [14, 0, 7 + f], [19, 3 - f, 8]]) {
      line(p.back, x0, y, x1, y, '#bfe4ff');
      p.back.set(x1 + 1, y, '#ffffff');
    }
    cat(p, f, {
      coat: 'tux', x: 20, y: 1, size: .9, ruff: 2.8, tufts: 2, tail: false,
      behind: sl => plume(sl, FUR('tux'), [[27, 38], [31, 37.5], [34.5, 34], [35.5 + f, 29], [34.5 + f * 2, 24.5]], [2.8, 3.4, 4, 4, 3]),
    });
    bottle(s, 6, 25, RAMP.white, RAMP.leaf[2]);
    dots(s, RAMP.leaf[4], [5, 29], [7, 31], [6, 33]);
    bacon(s, 2, 37, 12, f);
    dots(p.front, '#ffffff', [5, 34 + f], [10, 33 + f], [12, 35 + f]);
    dill(s, 31, 38, -1.2, 9);
  }],

  // Boomer: a huge fluffy Norwegian Forest Cat.
  cat_boomer: ['basil', (p, f) => {
    const s = p.s;
    cat(p, f, {
      coat: 'forest', x: 18, ruff: 4.4, tufts: 2, tabby: true, tail: false,
      behind: sl => {
        plume(sl, FUR('forest'), [[24, 38], [30, 37], [35, 32], [36 + f, 25], [33 + f * 2, 18]], [4, 4.8, 5.4, 5.4, 4], { ring: ['#14090a', '#2a1408', '#4a2a12', '#6a4424', '#a07a44'], band: 3 });
      },
      body: (sl, x) => {
        for (const d of [-1, 1]) for (const [a, b] of [[8.6, 29], [9.6, 33], [10, 37]]) line(sl, x + d * a, b, x + d * (a - 2.6), b + 1, '#2a1408');
      },
    });
    mushroom(s, 5, 31, 3.4);
    mushroom(s, 9, 35, 2.8);
    mushroom(s, 2, 36, 2.2);
  }],

  // Arya: cream longhair, crouched and ready with a needle for a blade.
  cat_arya: ['mozzarella', (p, f) => {
    const s = p.s;
    cat(p, f, { coat: 'buff', mood: 'fierce', x: 22, y: 1, ruff: 2.4, size: .94 });
    sword(s, 8, 30, 3, 8 + f, RAMP.steel, RAMP.gold, 2);
    solid(s, E(8.6, 34.4, 3, 2.6), FUR('buff'), { spec: false, depth: 1 });
    sparkle(p, p.front, 3, 7 + f, 2, '#ffffff');
  }],

  // Sansa: deep orange longhair with a honey dipper.
  cat_sansa: ['marinara', (p, f) => {
    const s = p.s;
    cat(p, f, {
      coat: 'ginger', mood: 'cute', x: 21, ruff: 2.8, size: .96, tail: false,
      behind: sl => plume(sl, FUR('ginger'), [[27, 38], [32, 37], [35.5, 33], [36 + f, 27], [34 + f * 2, 22]], [3, 3.6, 4.2, 4.2, 3]),
    });
    dipper(p, s, 6, 19, f);
    pepperoni(s, 33, 36, 3);
    leaf(s, 29, 39, 6, -.9);
  }],

  // Eevee: a Turkish Van, white with an auburn head and ringed tail.
  cat_eevee: ['basil', (p, f) => {
    const s = p.s;
    cat(p, f, {
      coat: 'van', headCoat: 'auburn', mood: 'cute', blaze: true, x: 20, size: .94, tail: false,
      behind: sl => plume(sl, FUR('van'), [[26, 38], [31, 37], [35, 33], [36 + f, 27], [34 + f * 2, 21]], [3, 3.5, 4, 4, 3.2], { ring: FUR('auburn'), band: 3 }),
    });
    leaf(s, 5, 36, 8, -.5);
    leaf(s, 3, 31, 7, -1.1);
    leaf(s, 8, 38, 6, -.1);
    sparkle(p, p.front, 7, 12 + f, 2, '#d4ffd0');
    sparkle(p, p.front, 34, 8 - f, 1, '#fff6c0');
    sparkle(p, p.front, 5, 24, 1, '#bff0ff');
  }],

  // Scar: a lean grey tabby with a scar over the eye.
  cat_scar: ['marinara', (p, f) => {
    const s = p.s;
    cat(p, f, {
      coat: 'tabby', mood: 'fierce', x: 20, scar: true, tabby: true, size: .94,
      body: (sl, x) => {
        for (const d of [-1, 1]) for (const [a, b] of [[7, 30], [8.4, 33], [9, 36]]) line(sl, x + d * a, b, x + d * (a - 3), b + 1, '#26201a');
      },
    });
    olive(s, 6, 32, 3.6);
    olive(s, 11, 37, 3);
    olive(s, 3, 38, 2.4);
    solid(s, E(33, 35, 3.6, 3.2), RAMP.red, { depth: 1 });
    leaf(s, 33, 31, 4, -1.2);
  }],

  // Slinky: small and sleek, a tuxedo with socks and big ears.
  cat_slinky: ['oven', (p, f) => {
    const s = p.s;
    line(s, 6, 0, 6, 24, '#c8b498');
    [[6, 7, 3.4], [8, 15, 3.4], [5, 22, 3.2]].forEach(([x, y, r]) => garlic(s, x, y, r));
    cat(p, f, { coat: 'tux', mood: 'cute', x: 22, y: 1, size: .78, ear: 1.3 });
    garlic(s, 35, 36, 3.2);
  }],

  // Rosa: sleek short-hair black cat with gold eyes.
  cat_rosa: ['basil', (p, f) => {
    const s = p.s;
    glow(p, p.back, 20, 21, 16, '#a8ffcc', .42);
    cat(p, f, { coat: 'jet', mood: 'calm', x: 20, size: .92 });
    leaf(s, 5, 36, 8, -.5);
    leaf(s, 3, 31, 7, -1.1);
    tomato(s, 33, 35, 4);
  }],

  // Chi-Chi: small, round and happy, light orange.
  cat_chichi: ['truffle', (p, f) => {
    const s = p.s;
    cat(p, f, {
      coat: 'peach', mood: 'happy', x: 18, y: 1, size: .84, tail: false,
      behind: sl => plume(sl, FUR('peach'), [[23, 39], [28, 38.5], [32, 36], [34.5 + f, 31.5], [34.5 + f * 2, 27], [32.5 + f * 2, 24]], [2.6, 3, 3.3, 3.3, 3, 2.2]),
    });
    bottle(s, 6, 27, RAMP.leather, RAMP.cream[3]);
    solid(s, Cut(E(34, 36, 4.4), E(34, 36, 2)), RAMP.crust, { depth: 1 });
    dots(s, RAMP.crust[4], [31, 34], [32, 33]);
    smoke(p.front, 4, 19, f);
    dots(s, '#ff5a2a', [5, 33], [5, 34], [6, 34]);
    dots(s, '#ffc83c', [5, 35], [6, 35], [6, 36]);
  }],
};
