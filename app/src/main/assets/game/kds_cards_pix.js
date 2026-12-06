// 16-bit pixel-art engine for Pizza Cards' HD-2D mode: a tiny software canvas
// with hard edges, cel shading from five-step colour ramps, selective outlines
// and ordered dithering, plus the cats, hats, props and scenery drawn with it.
//
// Imported by kds_cards_pixel.js with a ?v= query: bump it there when this changes.

export const N = 40;
export const INK = '#170a14';

// Every ramp runs edge, shadow, base, light, shine. Shadows lean cool and
// highlights lean warm, the way a 16-bit palette was mixed.
export const RAMP = {
  orange: ['#3d1016', '#a63a1c', '#e5732a', '#ffa84a', '#ffe09a'],
  crimson: ['#2c0716', '#8c1a2a', '#d03430', '#f5664a', '#ffb48c'],
  cream: ['#4a2e46', '#c49a86', '#ecd6b4', '#fff0d6', '#ffffff'],
  gold: ['#43190a', '#b06a12', '#eca81e', '#ffd94c', '#fff7b4'],
  emerald: ['#05241f', '#0f6240', '#1f9e50', '#5cd668', '#c6ffae'],
  olive: ['#17200c', '#42561c', '#6c8828', '#9ebc3a', '#e2f384'],
  druid: ['#2a1008', '#6c3a18', '#a4662a', '#d29648', '#f8d08c'],
  shadow: ['#06040e', '#19122e', '#2d2450', '#473a76', '#7e6cb8'],
  vamp: ['#07030a', '#19101e', '#2d2136', '#4b3a58', '#8c7098'],
  violet: ['#180528', '#47167a', '#7230b2', '#a458e2', '#dea0ff'],
  ash: ['#141018', '#3d3848', '#625b6e', '#90899c', '#cbc5d6'],
  frost: ['#071a3c', '#125398', '#2b95d6', '#6ccef6', '#dcf9ff'],
  royal: ['#0a0c36', '#212e92', '#3a5aca', '#6c90f2', '#bcd2ff'],
  iron: ['#10161f', '#43536c', '#72859f', '#a8bbcf', '#e8f1fb'],
  steel: ['#141926', '#48546e', '#8492ac', '#bfcde2', '#ffffff'],
  black: ['#050608', '#14171f', '#272c38', '#454c5e', '#8a93a8'],
  wood: ['#220c06', '#5c2c12', '#8c4a20', '#ba763a', '#e8ac64'],
  crust: ['#3a1406', '#8e4614', '#c67828', '#ecae4a', '#ffdf90'],
  cheese: ['#5c2806', '#cc7810', '#f4b22c', '#ffde54', '#fff6ac'],
  sauce: ['#2e0308', '#7c0c12', '#ba2218', '#e44e2c', '#ff9462'],
  leaf: ['#062414', '#15612c', '#2c9a3a', '#64ce4a', '#c6fa80'],
  fire: ['#5c060c', '#c22208', '#ff680e', '#ffb222', '#fff2a4'],
  ice: ['#0a2660', '#2466b6', '#56aeea', '#a8e8ff', '#ffffff'],
  magic: ['#20043c', '#58168e', '#9c3cda', '#d482ff', '#fadcff'],
  red: ['#2a0308', '#7e0a18', '#be1a22', '#ea4a3a', '#ff987a'],
  white: ['#534866', '#b2a8bc', '#e2dce4', '#faf6f4', '#ffffff'],
  rat: ['#16101e', '#46404f', '#706a7a', '#9e98a8', '#d0cada'],
  pink: ['#4a1628', '#a8445e', '#e27a8c', '#ffb0b6', '#ffe4e2'],
  stone: ['#1c181c', '#4c4446', '#7c726c', '#b0a498', '#e6dacc'],
  dough: ['#4a2814', '#b28048', '#e4ba7a', '#fbe0a6', '#fff7de'],
  leather: ['#1c0a10', '#4e1c24', '#7c3030', '#aa4c3c', '#e08264'],
  skin: ['#3c1a14', '#a45e42', '#d8946a', '#f6bc8c', '#ffe2c4'],
  teal: ['#042228', '#0e5a60', '#209494', '#5cd0c0', '#c4fff0'],
};

export const COATS = {
  orange: { fur: RAMP.orange, belly: ['#d89a6c', '#f8d4a4', '#fff2da'], stripe: '#9c3410', eye: '#ffd83c' },
  crimson: { fur: RAMP.crimson, belly: ['#cc7c70', '#f6b8a0', '#ffe4d4'], stripe: '#701022', eye: '#ffe24a' },
  cream: { fur: RAMP.cream, belly: ['#d8c4ac', '#f8ecd8', '#ffffff'], stripe: '#c89c70', eye: '#48c4ff' },
  gold: { fur: RAMP.gold, belly: ['#d8b060', '#fbe498', '#fffbd8'], stripe: '#a86408', eye: '#7ae8ff' },
  emerald: { fur: RAMP.emerald, belly: ['#78b478', '#b8e49c', '#e8ffd0'], stripe: '#0b5236', eye: '#fff24a' },
  olive: { fur: RAMP.olive, belly: ['#98aa58', '#ccda88', '#f2f8c4'], stripe: '#364a14', eye: '#ffd83c' },
  druid: { fur: RAMP.druid, belly: ['#b8906c', '#e6c690', '#fff0cc'], stripe: '#64380e', eye: '#74ff8c' },
  shadow: { fur: RAMP.shadow, belly: ['#2f2652', '#463a70', '#665896'], stripe: null, eye: '#96ff5a' },
  vamp: { fur: RAMP.vamp, belly: ['#5c1220', '#8c2432', '#c44a50'], stripe: null, eye: '#ff3c34' },
  violet: { fur: RAMP.violet, belly: ['#8c66bc', '#be94e6', '#ecd6ff'], stripe: '#3c1070', eye: '#ffe24a' },
  ash: { fur: RAMP.ash, belly: ['#827c90', '#aaa4b6', '#e0dcea'], stripe: '#322d3c', eye: '#d492ff' },
  frost: { fur: RAMP.frost, belly: ['#92c0de', '#d2ecfa', '#ffffff'], stripe: '#13609e', eye: '#fff47a' },
  royal: { fur: RAMP.royal, belly: ['#c0a068', '#ecd088', '#fff6c8'], stripe: '#1c308c', eye: '#ffd83c' },
  iron: { fur: RAMP.iron, belly: ['#a4b2c4', '#d4dfea', '#ffffff'], stripe: '#46546e', eye: '#ffd83c' },
  // The house cats (kds_cards_art_cats.js): tuxedo, solid black, brown tabby, buff, deep ginger,
  // white Van with an auburn head, grey-brown tabby, pale peach.
  tux: { fur: ['#07070d', '#191b2a', '#2c3048', '#5a6490', '#b0c0f0'], belly: ['#a8aac8', '#e8e8f4', '#ffffff'], stripe: null, eye: '#c4ff4a' },
  jet: { fur: ['#06070c', '#13161f', '#212636', '#3c4764', '#8294c0'], belly: ['#1e2434', '#2e364c', '#4c5876'], stripe: null, eye: '#ffc61e' },
  forest: { fur: ['#24120a', '#583214', '#8a5628', '#b98a4c', '#ecd08c'], belly: ['#c0b09a', '#eee4d2', '#ffffff'], stripe: '#2a1408', eye: '#ffe040' },
  buff: { fur: ['#4a2a28', '#b4824e', '#e2b678', '#f8d9a2', '#fff6d8'], belly: ['#dcc09a', '#f8e8c8', '#fffaf0'], stripe: '#c08c58', eye: '#8cf0c8' },
  ginger: { fur: ['#380a10', '#7e1c0e', '#c63c18', '#ee6a2a', '#ffbc6a'], belly: ['#dc9070', '#f8c8a0', '#ffeedc'], stripe: '#7a1608', eye: '#6cdcff' },
  van: { fur: ['#3c3a58', '#a4a8c8', '#e8e8f4', '#fbfaff', '#ffffff'], belly: ['#b4b8d4', '#e8eaf6', '#ffffff'], stripe: null, eye: '#ffc83c' },
  auburn: { fur: ['#34100a', '#802c14', '#bc5a20', '#e48c40', '#ffd48e'], belly: ['#b4b8d4', '#eceef8', '#ffffff'], stripe: null, eye: '#6cd8ff' },
  tabby: { fur: ['#1c1814', '#4c4438', '#7c7060', '#a8a086', '#dcd0b0'], belly: ['#8c8472', '#b8b09a', '#e0d8c2'], stripe: '#26201a', eye: '#ffb81c' },
  peach: { fur: ['#5a2c2a', '#cc8860', '#f4b88a', '#ffd9b4', '#fff4e0'], belly: ['#f0cca8', '#ffe8d0', '#ffffff'], stripe: '#e49c70', eye: '#8c4a2c' },
};

const BAYER = [0, 8, 2, 10, 12, 4, 14, 6, 3, 11, 1, 9, 15, 7, 13, 5];
export const bayer = (x, y) => (BAYER[(y & 3) * 4 + (x & 3)] + .5) / 16;

const parsed = new Map();
function channels(color) {
  let c = parsed.get(color);
  if (!c) {
    const n = parseInt(color.slice(1, 7), 16);
    c = [n >> 16 & 255, n >> 8 & 255, n & 255];
    parsed.set(color, c);
  }
  return c;
}
export function mix(a, b, t) {
  const x = channels(a), y = channels(b);
  let n = 0;
  for (let i = 0; i < 3; i += 1) n = n * 256 + Math.round(x[i] + (y[i] - x[i]) * t);
  return `#${n.toString(16).padStart(6, '0')}`;
}
export { channels };

export function seeded(text) {
  let a = 2166136261;
  for (let i = 0; i < text.length; i += 1) a = Math.imul(a ^ text.charCodeAt(i), 16777619) >>> 0;
  return () => {
    a = (a + 0x6D2B79F5) >>> 0;
    let t = Math.imul(a ^ (a >>> 15), a | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export class Layer {
  constructor(w = N, h = N) {
    this.w = w;
    this.h = h;
    this.px = new Array(w * h).fill(null);
  }

  get(x, y) {
    return x < 0 || y < 0 || x >= this.w || y >= this.h ? null : this.px[y * this.w + x];
  }

  set(x, y, color) {
    x = Math.round(x);
    y = Math.round(y);
    if (color && x >= 0 && y >= 0 && x < this.w && y < this.h) this.px[y * this.w + x] = color;
  }

  blend(x, y, color, t) {
    const old = this.get(Math.round(x), Math.round(y));
    this.set(x, y, old ? mix(old, color, t) : color);
  }
}

// --- Shapes, tested at pixel centres ----------------------------------------
const shape = (x0, y0, x1, y1, has) => ({ x0, y0, x1, y1, has });
export const E = (cx, cy, rx, ry = rx) => shape(cx - rx, cy - ry, cx + rx, cy + ry, (x, y) => ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1);
export const R = (x0, y0, w, h) => shape(x0, y0, x0 + w, y0 + h, (x, y) => x >= x0 && x < x0 + w && y >= y0 && y < y0 + h);
export function P(...pts) {
  const xs = pts.map(p => p[0]), ys = pts.map(p => p[1]);
  return shape(Math.min(...xs), Math.min(...ys), Math.max(...xs), Math.max(...ys), (x, y) => {
    let inside = false;
    for (let i = 0, j = pts.length - 1; i < pts.length; j = i, i += 1) {
      const [xi, yi] = pts[i], [xj, yj] = pts[j];
      if ((yi > y) !== (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi) inside = !inside;
    }
    return inside;
  });
}
// A thick stroke along points.
export function L(width, ...pts) {
  const r = width / 2, xs = pts.map(p => p[0]), ys = pts.map(p => p[1]);
  return shape(Math.min(...xs) - r, Math.min(...ys) - r, Math.max(...xs) + r, Math.max(...ys) + r, (x, y) => {
    for (let i = 0; i + 1 < pts.length; i += 1) {
      const [ax, ay] = pts[i], [bx, by] = pts[i + 1], dx = bx - ax, dy = by - ay;
      const t = Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / (dx * dx + dy * dy || 1)));
      if (Math.hypot(x - ax - dx * t, y - ay - dy * t) <= r) return true;
    }
    return false;
  });
}
export const U = (...list) => shape(
  Math.min(...list.map(s => s.x0)), Math.min(...list.map(s => s.y0)),
  Math.max(...list.map(s => s.x1)), Math.max(...list.map(s => s.y1)),
  (x, y) => list.some(s => s.has(x, y)));
export const Cut = (a, b) => shape(a.x0, a.y0, a.x1, a.y1, (x, y) => a.has(x, y) && !b.has(x, y));
export const And = (a, b) => shape(a.x0, a.y0, a.x1, a.y1, (x, y) => a.has(x, y) && b.has(x, y));
export const turn = (cx, cy, angle, pts) => {
  const c = Math.cos(angle), s = Math.sin(angle);
  return pts.map(([x, y]) => [cx + x * c - y * s, cy + x * s + y * c]);
};

export function each(layer, s, fn) {
  const x0 = Math.max(0, Math.floor(s.x0)), x1 = Math.min(layer.w - 1, Math.ceil(s.x1));
  const y0 = Math.max(0, Math.floor(s.y0)), y1 = Math.min(layer.h - 1, Math.ceil(s.y1));
  for (let y = y0; y <= y1; y += 1) {
    for (let x = x0; x <= x1; x += 1) if (s.has(x + .5, y + .5)) fn(x, y);
  }
}

export const fill = (layer, s, color) => each(layer, s, (x, y) => layer.set(x, y, color));
export const tint = (layer, s, color, t) => each(layer, s, (x, y) => { if (layer.get(x, y)) layer.blend(x, y, color, t); });

const SIDES = [[1, 0], [-1, 0], [0, 1], [0, -1]];

// A cel-shaded solid lit from the upper left. `edge` inks a line wherever it
// overlaps something already drawn, so parts stay readable against each other.
export function solid(layer, s, ramp, { edge = true, depth, spec = true, flat = false } = {}) {
  const inside = (x, y) => s.has(x + .5, y + .5);
  const cells = [];
  each(layer, s, (x, y) => cells.push([x, y]));
  if (edge) {
    for (const [x, y] of cells) {
      for (const [dx, dy] of SIDES) if (!inside(x + dx, y + dy) && layer.get(x + dx, y + dy)) layer.set(x + dx, y + dy, ramp[0]);
    }
  }
  const size = Math.min(s.x1 - s.x0, s.y1 - s.y0);
  const k = depth ?? Math.max(1, Math.round(size * .16));
  for (const [x, y] of cells) {
    let color = ramp[2];
    if (!flat) {
      if (!inside(x + k, y + k)) color = ramp[1];
      else if (!inside(x + k + 1, y + k + 1) && ((x + y) & 1)) color = ramp[1];
      else if (!inside(x - 1, y - 1) && size > 3) color = ramp[3];
    }
    layer.set(x, y, color);
  }
  if (spec && !flat && size >= 7) {
    const sx = Math.round(s.x0 + (s.x1 - s.x0) * .26), sy = Math.round(s.y0 + (s.y1 - s.y0) * .2);
    if (inside(sx, sy)) layer.set(sx, sy, ramp[4]);
    if (inside(sx + 1, sy)) layer.set(sx + 1, sy, ramp[3]);
  }
}

export function line(layer, x0, y0, x1, y1, color) {
  const steps = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1);
  for (let i = 0; i <= steps; i += 1) layer.set(x0 + (x1 - x0) * i / steps, y0 + (y1 - y0) * i / steps, color);
}
export function path(layer, color, ...pts) {
  for (let i = 0; i + 1 < pts.length; i += 1) line(layer, pts[i][0], pts[i][1], pts[i + 1][0], pts[i + 1][1], color);
}
export const dots = (layer, color, ...pts) => pts.forEach(([x, y]) => layer.set(x, y, color));

export function stamp(layer, rows, pal, x, y, flip = false) {
  rows.forEach((row, j) => {
    for (let i = 0; i < row.length; i += 1) {
      const color = pal[row[flip ? row.length - 1 - i : i]];
      if (color) layer.set(x + i, y + j, color);
    }
  });
}

// Trace the silhouette with a darkened echo of whatever it borders.
export function outline(layer, strength = .8) {
  const before = layer.px.slice();
  for (let y = 0; y < layer.h; y += 1) {
    for (let x = 0; x < layer.w; x += 1) {
      if (before[y * layer.w + x]) continue;
      for (const [dx, dy] of SIDES) {
        const nx = x + dx, ny = y + dy;
        if (nx < 0 || ny < 0 || nx >= layer.w || ny >= layer.h || !before[ny * layer.w + nx]) continue;
        layer.set(x, y, mix(before[ny * layer.w + nx], INK, strength));
        break;
      }
    }
  }
}

// Scene light catching the right-hand edge of the figure.
export function rimLight(layer, color, t = .6) {
  const before = layer.px.slice();
  for (let y = 0; y < layer.h; y += 1) {
    for (let x = 0; x < layer.w - 1; x += 1) {
      const i = y * layer.w + x;
      if (before[i] && !before[i + 1]) layer.px[i] = mix(before[i], color, t);
    }
  }
}

// --- Dithered light and gradients -------------------------------------------
export function gradient(layer, s, colors, at) {
  each(layer, s, (x, y) => {
    const t = Math.max(0, Math.min(.9999, at(x + .5, y + .5))) * (colors.length - 1);
    const i = Math.floor(t);
    // Solid bands with a dithered seam between each pair.
    const seam = Math.max(0, Math.min(1, (t - i - .3) / .4));
    layer.set(x, y, seam > bayer(x, y) ? colors[Math.min(colors.length - 1, i + 1)] : colors[i]);
  });
}
export const sky = (layer, y0, y1, colors) => gradient(layer, R(0, y0, layer.w, y1 - y0), colors, (x, y) => (y - y0) / (y1 - y0));

export function glow(p, layer, cx, cy, r, color, strength = .75) {
  each(layer, E(cx, cy, r), (x, y) => {
    const t = 1 - Math.hypot(x + .5 - cx, y + .5 - cy) / r;
    const level = Math.floor(t * 3 + bayer(x, y)) / 3;
    if (level > 0) layer.blend(x, y, color, Math.min(1, level) * strength);
  });
  if (p) bloom(p, cx, cy, r * .55, color);
}
// Only the soft halo HD-2D lays over the pixels.
export function bloom(p, cx, cy, r, color) {
  fill(p.light, E(cx, cy, Math.max(1, r)), color);
}

export function sparkle(p, layer, x, y, r = 2, color = '#fff6cc') {
  layer.set(x, y, '#ffffff');
  for (let i = 1; i <= r; i += 1) {
    const c = i === r && r > 1 ? mix(color, '#ff9c2a', .35) : color;
    dots(layer, c, [x + i, y], [x - i, y], [x, y + i], [x, y - i]);
  }
  if (p) bloom(p, x + .5, y + .5, r, color);
}

export function motes(p, layer, rand, n, colors, [x0, y0, x1, y1], f = 0) {
  for (let i = 0; i < n; i += 1) {
    const x = Math.round(x0 + rand() * (x1 - x0)), rise = rand() > .5 ? f : 0;
    const y = Math.round(y0 + rand() * (y1 - y0)) - rise, color = colors[i % colors.length];
    if (i % 5 === 0) sparkle(p, layer, x, y, 1, color);
    else {
      layer.set(x, y, color);
      p.light.set(x, y, color);
    }
  }
}

export function rays(layer, cx, cy, count, color, t = .3, spin = 0) {
  each(layer, R(0, 0, layer.w, layer.h), (x, y) => {
    const a = Math.atan2(y + .5 - cy, x + .5 - cx) + spin;
    if (((a / (Math.PI * 2) * count % 1) + 1) % 1 < .42 && layer.get(x, y)) layer.blend(x, y, color, t);
  });
}

// --- Props --------------------------------------------------------------------
export function pizza(layer, cx, cy, r, squash = 1) {
  solid(layer, E(cx, cy, r, r * squash), RAMP.crust);
  solid(layer, E(cx, cy, r - 2, (r - 2) * squash), RAMP.cheese, { edge: false, spec: false, depth: 1 });
  const dot = Math.max(1, r * .2);
  for (const [dx, dy] of [[-.42, -.3], [.36, -.36], [.02, .06], [-.3, .42], [.46, .26]]) {
    solid(layer, E(cx + dx * r, cy + dy * r * squash, dot, Math.max(.8, dot * squash)), RAMP.sauce, { edge: false, spec: false, depth: 1 });
  }
  if (r > 6) dots(layer, RAMP.leaf[3], [cx - 1, cy - r * .4 * squash], [cx + r * .2, cy + r * .45 * squash]);
}

// A slice pointing along `angle` (0 is straight down).
export function slice(layer, cx, cy, size, angle = 0) {
  const k = size / 10;
  solid(layer, P(...turn(cx, cy, angle, [[-6 * k, -5 * k], [6 * k, -5 * k], [0, 8 * k]])), RAMP.cheese);
  solid(layer, L(Math.max(1.8, 3 * k), ...turn(cx, cy, angle, [[-6 * k, -5.4 * k], [0, -7 * k], [6 * k, -5.4 * k]])), RAMP.crust);
  for (const [x, y] of turn(cx, cy, angle, [[-2 * k, -2 * k], [2.4 * k, -1 * k], [0, 2.8 * k]])) solid(layer, E(x, y, Math.max(1, 1.3 * k)), RAMP.sauce, { edge: false, spec: false });
}

export function skillet(layer, cx, cy, r, angle = .6, squash = 1) {
  const ex = Math.cos(angle), ey = Math.sin(angle);
  solid(layer, L(3.4, [cx + ex * r * .8, cy + ey * r * .8 * squash], [cx + ex * (r + 8), cy + ey * (r + 8) * squash]), RAMP.black);
  layer.set(cx + ex * (r + 7), cy + ey * (r + 7) * squash, INK);
  solid(layer, E(cx, cy, r, r * squash), RAMP.steel);
  solid(layer, E(cx, cy, r - 2, (r - 2) * squash), RAMP.black, { spec: false });
  path(layer, '#7884a0', [cx - r * .5, cy - r * .1 * squash], [cx - r * .38, cy - r * .42 * squash], [cx - r * .08, cy - r * .54 * squash]);
}

export function sword(layer, hx, hy, tx, ty, blade = RAMP.steel, guard = RAMP.gold, width = 3.2) {
  const d = Math.hypot(tx - hx, ty - hy) || 1, ux = (tx - hx) / d, uy = (ty - hy) / d, nx = -uy, ny = ux;
  solid(layer, P([hx + nx * width / 2, hy + ny * width / 2], [tx - ux * 3 + nx * width / 2, ty - uy * 3 + ny * width / 2], [tx, ty], [tx - ux * 3 - nx * width / 2, ty - uy * 3 - ny * width / 2], [hx - nx * width / 2, hy - ny * width / 2]), blade, { spec: false, depth: 1 });
  line(layer, hx + ux, hy + uy, tx - ux * 3, ty - uy * 3, blade[4]);
  solid(layer, L(2.2, [hx + nx * 4, hy + ny * 4], [hx - nx * 4, hy - ny * 4]), guard, { spec: false });
  solid(layer, L(2, [hx - ux, hy - uy], [hx - ux * 5, hy - uy * 5]), RAMP.wood, { spec: false });
  solid(layer, E(hx - ux * 5.6, hy - uy * 5.6, 1.6), guard, { spec: false });
}

// A tongue of pixel fire, flickering between the two frames.
export function flame(p, layer, x, base, w, h, f = 0, lean = 0) {
  const sway = lean + (f ? 1 : -1);
  const body = (k, kh) => P([x - w / 2 * k, base - h * kh * .22], [x - w * .34 * k, base - h * kh * .55], [x + sway * kh, base - h * kh], [x + w * .22 * k, base - h * kh * .62],
    [x + w * .46 * k, base - h * kh * .74], [x + w / 2 * k, base - h * kh * .3], [x + w * .3 * k, base], [x - w * .3 * k, base]);
  fill(layer, body(1, 1), RAMP.fire[1]);
  fill(layer, body(.74, .78), RAMP.fire[2]);
  fill(layer, body(.5, .56), RAMP.fire[3]);
  fill(layer, body(.28, .34), RAMP.fire[4]);
  if (p) bloom(p, x, base - h * .4, h * .3, '#ff7a1a');
}

export function crystal(layer, x, y, w, h, angle = 0, ramp = RAMP.ice) {
  const pts = turn(x, y, angle, [[0, -h], [w / 2, -h * .66], [w * .4, 0], [-w * .4, 0], [-w / 2, -h * .66]]);
  solid(layer, P(...pts), ramp, { spec: false });
  const [tip, mid, foot] = turn(x, y, angle, [[0, -h + 1], [w * .08, -h * .62], [0, -1]]);
  path(layer, ramp[4], tip, mid, foot);
  fill(layer, And(P(...pts), P(mid, ...turn(x, y, angle, [[w, -h * .66], [w, 0]]), foot)), ramp[1]);
}

export function leaf(layer, x, y, len, angle, ramp = RAMP.leaf) {
  const w = len * .42;
  solid(layer, P(...turn(x, y, angle, [[0, 0], [len * .3, -w], [len * .68, -w * .8], [len, 0], [len * .68, w * .8], [len * .3, w]])), ramp, { spec: false, depth: 1 });
  if (len > 5) path(layer, ramp[4], ...turn(x, y, angle, [[1, 0], [len * .75, 0]]));
}

export function steam(layer, x, y, f = 0) {
  for (const [dx, rise] of [[-6, 0], [1, 2], [8, 1]]) {
    path(layer, '#efe4ec', [x + dx, y - rise - f], [x + dx + 1, y - rise - 2 - f], [x + dx - 1, y - rise - 4 - f], [x + dx, y - rise - 6 - f]);
  }
}

export function coin(layer, x, y, r = 3) {
  solid(layer, E(x, y, r), RAMP.gold, { spec: false });
  line(layer, x - 1, y - 1, x - 1, y, RAMP.gold[4]);
  layer.set(x, y, RAMP.gold[1]);
}

export function heart(layer, x, y) {
  stamp(layer, ['.o.o.', 'orwro', 'orrro', '.oro.', '..o..'], { o: '#4a0616', r: '#ec3a54', w: '#ffc4ce' }, x, y);
}

export function bolt(p, layer, x, y, k = 1) {
  const pts = [[x + 4 * k, y], [x - 4 * k, y + 11 * k], [x, y + 11 * k], [x - 3 * k, y + 20 * k], [x + 6 * k, y + 8 * k], [x + 2 * k, y + 8 * k], [x + 7 * k, y]];
  solid(layer, P(...pts), ['#7a3a02', '#f29a0c', '#ffdc3a', '#fff4a0', '#ffffff'], { spec: false, depth: 1 });
  bloom(p, x, y + 10 * k, 7 * k, '#ffd02a');
}

export function skull(p, layer, x, y, eyes = '#c46aff', ramp = RAMP.white) {
  solid(layer, U(E(x, y, 5.5, 4.6), R(x - 3, y + 2, 6, 5)), ramp, { spec: false });
  fill(layer, U(R(x - 4, y - 1, 3, 3), R(x + 1, y - 1, 3, 3)), INK);
  dots(layer, eyes, [x - 3, y], [x + 2, y]);
  dots(layer, INK, [x - 1, y + 3], [x, y + 3], [x - 2, y + 6], [x, y + 6], [x + 2, y + 6]);
  bloom(p, x - 2.5, y + .5, 2, eyes);
  bloom(p, x + 2.5, y + .5, 2, eyes);
}

// --- Wings and clothes ---------------------------------------------------------
export function batWings(layer, cx, cy, ramp, span = 18, f = 0) {
  for (const s of [-1, 1]) {
    const at = (x, y) => [cx + s * x, cy + y];
    solid(layer, P(at(4, 0), at(span * .45, -10 - f), at(span, -11 - f * 2), at(span - 1, -4 - f), at(span - 3, 2), at(span * .64, -1), at(span * .58, 5), at(span * .36, 3), at(5, 8)), ramp, { spec: false, depth: 1 });
    path(layer, ramp[0], at(5, 1), at(span * .46, -8 - f), at(span - 1, -10 - f * 2));
    path(layer, ramp[0], at(span * .46, -8 - f), at(span * .63, -2));
    path(layer, ramp[3], at(span * .5, -9 - f), at(span - 3, -10 - f * 2));
  }
}

export function featherWings(layer, cx, cy, ramp, span = 17, f = 0) {
  for (const s of [-1, 1]) {
    for (let i = 3; i >= 0; i -= 1) {
      const tipX = cx + s * (span - i * 2.2), tipY = cy - 10 + i * 5 - (i < 2 ? f : 0);
      solid(layer, L(4.2, [cx + s * 4, cy + i * 1.6], [cx + s * span * .55, cy - 4 + i * 3], [tipX, tipY]), ramp, { spec: false, depth: 1 });
    }
  }
}

export const cape = (ramp, collar) => (layer, x, y) => {
  solid(layer, P([x - 7, y + 25], [x + 7, y + 25], [x + 13, y + 33], [x + 17, y + 40], [x + 9, y + 37], [x + 4, y + 40], [x - 4, y + 38], [x - 10, y + 40], [x - 17, y + 38], [x - 13, y + 32]), ramp, { depth: 2, spec: false });
  path(layer, ramp[1], [x - 9, y + 29], [x - 12, y + 37]);
  path(layer, ramp[1], [x + 9, y + 29], [x + 11, y + 36]);
  if (collar) {
    for (const s of [-1, 1]) solid(layer, P([x + s * 4, y + 28], [x + s * 15, y + 13], [x + s * 14, y + 27], [x + s * 8, y + 31]), collar, { spec: false });
  }
};

// Hats are placed from the middle of the head.
export const toque = (layer, x, y) => {
  solid(layer, U(E(x - 5, y - 11, 4.5, 4), E(x + 5, y - 11, 4.5, 4), E(x, y - 13, 5.5, 4.5)), RAMP.white, { depth: 1 });
  solid(layer, R(x - 7, y - 10, 14, 5), RAMP.white, { spec: false, depth: 1 });
  dots(layer, RAMP.white[1], [x - 3, y - 8], [x - 3, y - 7], [x + 1, y - 8], [x + 1, y - 7], [x + 4, y - 8], [x + 4, y - 7]);
};
export const goggles = (rim, glass) => (layer, x, y) => {
  line(layer, x - 11, y - 5, x + 10, y - 5, RAMP.leather[1]);
  for (const s of [-5, 5]) {
    solid(layer, E(x + s, y - 6, 3.6, 3), rim, { spec: false, depth: 1 });
    fill(layer, E(x + s, y - 6, 2, 1.6), glass[2]);
    layer.set(x + s - 1, y - 7, glass[4]);
  }
};
export const hood = ramp => (layer, x, y) => {
  const outer = P([x - 13, y + 9], [x - 13, y - 3], [x - 8, y - 11], [x, y - 15], [x + 8, y - 11], [x + 13, y - 3], [x + 13, y + 9]);
  solid(layer, Cut(outer, U(E(x, y + 2, 9.4, 8.4), R(x - 10, y + 6, 20, 6))), ramp, { depth: 1, spec: false });
  path(layer, ramp[3], [x - 9, y - 7], [x - 2, y - 12], [x + 1, y - 12]);
};
export const helm = (ramp, plume) => (layer, x, y) => {
  solid(layer, Cut(E(x, y - 4, 11, 8), R(x - 12, y - 2, 24, 10)), ramp, { depth: 2 });
  line(layer, x - 10, y - 3, x + 9, y - 3, RAMP.gold[3]);
  solid(layer, R(x - 1, y - 12, 2, 11), RAMP.gold, { spec: false, edge: false });
  if (plume) solid(layer, P([x - 1, y - 11], [x + 1, y - 16], [x + 8, y - 16], [x + 13, y - 12], [x + 7, y - 13], [x + 5, y - 9]), plume, { spec: false });
};
export const crown = (layer, x, y) => {
  solid(layer, P([x - 7, y - 7], [x - 8, y - 15], [x - 4, y - 11], [x, y - 16], [x + 4, y - 11], [x + 8, y - 15], [x + 7, y - 7]), RAMP.gold, { spec: false, depth: 1 });
  dots(layer, '#ff4a5a', [x - 1, y - 9], [x, y - 9]);
  dots(layer, '#6ad8ff', [x - 5, y - 9], [x + 4, y - 9]);
};
export const strawHat = (layer, x, y) => {
  solid(layer, E(x, y - 6, 15, 3), RAMP.cheese, { spec: false, depth: 1 });
  solid(layer, Cut(E(x, y - 8, 7.5, 7), R(x - 9, y - 6, 18, 8)), RAMP.cheese, { depth: 1, spec: false });
  line(layer, x - 7, y - 8, x + 6, y - 8, RAMP.leaf[2]);
  leaf(layer, x + 5, y - 9, 6, -.9);
};
export const headband = (ramp, knot) => (layer, x, y) => {
  solid(layer, L(2.6, [x - 10, y - 4], [x, y - 6.4], [x + 10, y - 4]), ramp, { spec: false, depth: 1 });
  path(layer, ramp[2], [x + 11, y - 4], [x + 15, y - 6], [x + 17, y - 4]);
  path(layer, ramp[3], [x + 11, y - 3], [x + 14, y - 1], [x + 17, y]);
  dots(layer, knot, [x - 1, y - 6], [x, y - 6]);
};
export const halo = (p, layer, x, y) => {
  fill(layer, Cut(E(x, y, 8, 2.8), E(x, y, 5.6, 1.2)), '#ffdc48');
  line(layer, x - 5, y - 3, x + 3, y - 3, '#fff6b0');
  bloom(p, x, y, 6, '#ffd23c');
};

// --- Faces --------------------------------------------------------------------
const EYES = {
  calm: [['.oo.', 'oeko', 'oeko', '.oo.'], ['.oo.', 'okeo', 'okeo', '.oo.']],
  fierce: [['oo...', 'oooo.', '.ekeo', '..oo.'], ['...oo', '.oooo', 'oeke.', '.oo..']],
  cute: [['.oo.', 'owko', 'okko', 'oeeo', '.oo.'], ['.oo.', 'owko', 'okko', 'oeeo', '.oo.']],
  happy: [['....', '.oo.', 'o..o', '....'], ['....', '.oo.', 'o..o', '....']],
  glow: [['oo...', 'oeeo.', '.eweo', '..oo.'], ['...oo', '.oeeo', 'oewe.', '.oo..']],
  dizzy: [['o..o', '.oo.', '.oo.', 'o..o'], ['o..o', '.oo.', '.oo.', 'o..o']],
};
const MOUTHS = {
  calm: ['...nn...', '..m.m...', '...m.m..'],
  smile: ['...nn...', '.m.mm.m.', '..m..m..'],
  fangs: ['...nn...', '.m.mm.m.', '..mmmm..', '..w..w..'],
  roar: ['...nn...', '.oooooo.', 'owrrrrwo', 'orrrrrro', 'orwttwro', '.oooooo.'],
  tongue: ['...nn...', '.m.mm.m.', '..mttm..', '...tt...'],
};

export function eyes(p, layer, x, y, color, mood = 'calm', gap = 3) {
  const pair = EYES[mood] || EYES.calm;
  const pal = { o: INK, e: color, k: mood === 'glow' ? color : INK, w: '#ffffff' };
  const lx = x - gap - pair[0][0].length, rx = x + gap;
  stamp(layer, pair[0], pal, lx, y);
  stamp(layer, pair[1], pal, rx, y);
  if (mood === 'calm' || mood === 'fierce') dots(layer, mix(color, '#ffffff', .6), [lx + 1, y + (mood === 'calm' ? 1 : 2)], [rx + (mood === 'calm' ? 2 : 1), y + (mood === 'calm' ? 1 : 2)]);
  if (mood === 'glow') {
    bloom(p, lx + 2.5, y + 2, 2.6, color);
    bloom(p, rx + 2.5, y + 2, 2.6, color);
  }
}

export function mouth(layer, x, y, kind = 'smile') {
  stamp(layer, MOUTHS[kind] || MOUTHS.smile, { n: '#f0647c', m: '#3c1218', w: '#fffaf0', o: INK, r: '#8c1428', t: '#f4708a' }, x - 4, y);
}

// --- The cats -------------------------------------------------------------------
// A ring of fur spikes round (cx, cy), swept from angle `from` to `to` (0 is right, PI/2 is down).
function fluff(cx, cy, rx, ry, from, to, n, spike, droop = .5) {
  const pts = [];
  for (let i = 0; i <= n * 2; i += 1) {
    const a = from + (to - from) * i / (n * 2), out = i % 2 ? 0 : spike * (.72 + .28 * Math.sin(i * 2.7 + 1));
    pts.push([cx + Math.cos(a) * (rx + out), cy + Math.sin(a) * (ry + out) + out * droop]);
  }
  return pts;
}

// A fluffy tail, or any plume: a string of overlapping blobs along `pts`, one radius each.
// `ring` is a second ramp painted in bands every `band` pixels along it (a ringed tail).
export function plume(layer, ramp, pts, radii, { ring, band = 3 } = {}) {
  const shape = U(...pts.map(([x, y], i) => E(x, y, radii[i], radii[i] * .96)));
  solid(layer, shape, ramp, { spec: false, depth: 2 });
  if (!ring) return;
  const lens = [0];
  for (let i = 1; i < pts.length; i += 1) lens.push(lens[i - 1] + Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]));
  each(layer, shape, (x, y) => {
    let best = 1e9, along = 0;
    for (let i = 0; i + 1 < pts.length; i += 1) {
      const [ax, ay] = pts[i], [bx, by] = pts[i + 1], dx = bx - ax, dy = by - ay;
      const t = Math.max(0, Math.min(1, ((x + .5 - ax) * dx + (y + .5 - ay) * dy) / (dx * dx + dy * dy || 1)));
      const d = Math.hypot(x + .5 - ax - dx * t, y + .5 - ay - dy * t);
      if (d < best) {
        best = d;
        along = lens[i] + Math.hypot(dx, dy) * t;
      }
    }
    if (Math.floor(along / band) % 2 === 0) return;
    const at = ramp.indexOf(layer.get(x, y));
    layer.set(x, y, ring[at < 0 ? 2 : at]);
  });
}

// Options beyond the plain cat, all off unless asked for: size (below 1 is a smaller cat), ear
// (taller ears), tufts: 2 (lynx tufts), ruff (a fluffy mane, in spike pixels), blaze, scar, tabby.
export function catHead(p, x, y, coat, { mood = 'calm', jaw, tufts = false, whiskers = true, size: z = 1, ear = 1, ruff = 0, blaze = false, scar = false, tabby = false } = {}) {
  const k = COATS[coat] || COATS.orange;
  const s = p.s;
  const hx = n => x + n * z, hy = n => y + n * z, Z = n => Math.round(n * z);
  const bib = [k.fur[1], k.belly[0], k.belly[1], k.belly[2], '#ffffff'];
  const ex = ear === 1 ? 10.5 : 10.5 + (ear - 1) * 1.5, ey = ear === 1 ? 13.4 : 13.4 + (ear - 1) * 8;
  for (const d of [-1, 1]) {
    solid(s, P([hx(d * 3), hy(-6)], [hx(d * ex), hy(-ey)], [hx(d * ex), hy(-2)]), k.fur, { spec: false, depth: 1 });
    fill(s, P([hx(d * 5.6), hy(-6)], [hx(d * (ex - 1.2)), hy(3 - ey)], [hx(d * (ex - 1.3)), hy(-4)]), RAMP.pink[2]);
    s.set(x + Z(d < 0 ? -9 : 8), y + Z(-9), RAMP.pink[3]);
    if (tufts === true) line(s, x + (d < 0 ? -11 : 10), y - 14, x + (d < 0 ? -12 : 11), y - 16, k.fur[1]);
    else if (tufts) {
      const tx = hx(d * ex), ty = hy(-ey);
      solid(s, P([tx - d * 1.4, ty + 4], [tx + d * 1.2, ty - 4], [tx + d * 3.4, ty + 3]), k.fur, { spec: false, depth: 1 });
      line(s, tx + d * 1.2, ty - 3, tx + d * 1.4, ty - 1, k.fur[0]);
    }
  }
  if (ruff) {
    // A mane of fur spikes round the face, with the paler chest fluff hanging under the chin.
    const cy = y + 3 * z, spike = (1.6 + ruff * .62) * z;
    solid(s, P([hx(-8), hy(-3)], ...fluff(x, cy, (10.6 + ruff) * z, (8.8 + ruff * .8) * z, Math.PI * 1.1, -Math.PI * .1, 9, spike), [hx(8), hy(-3)]), k.fur, { depth: 2, spec: false });
    solid(s, P(...fluff(x, y + 5 * z, (6.4 + ruff * .5) * z, (8.4 + ruff * .7) * z, Math.PI * .88, Math.PI * .12, 5, spike * .9)), bib, { edge: false, depth: 1, spec: false });
  }
  solid(s, U(E(x, y, 10.2 * z, 8.4 * z), P([hx(-9), hy(-1)], [hx(-13.4), hy(5)], [hx(-8), hy(5)], [hx(-9), hy(8)], [hx(-3), hy(6)]),
    P([hx(9), hy(-1)], [hx(13.4), hy(5)], [hx(8), hy(5)], [hx(9), hy(8)], [hx(3), hy(6)])), k.fur, { depth: 2, edge: !ruff });
  if (k.stripe) {
    dots(s, k.stripe, ...[[-1, -8], [0, -8], [-1, -7], [0, -7], [-1, -6], [0, -6], [-5, -7], [-4, -6], [4, -7], [3, -6]].map(([a, b]) => [x + Z(a), y + Z(b)]));
    dots(s, k.stripe, ...[[-11, 1], [-10, 1], [-11, 3], [-10, 3], [10, 1], [9, 1], [10, 3], [9, 3]].map(([a, b]) => [x + Z(a), y + Z(b)]));
  }
  if (tabby) {
    // Classic tabby swirls: a wider M on the brow, pencil lines along the cheeks.
    for (const d of [-1, 1]) {
      dots(s, k.stripe, [x + d * 3 - (d > 0 ? 1 : 0), y - 8], [x + d * 4 - (d > 0 ? 1 : 0), y - 7], [x + d * 7 - (d > 0 ? 1 : 0), y - 6], [x + d * 8 - (d > 0 ? 1 : 0), y - 5]);
      path(s, k.stripe, [x + d * 9 - (d > 0 ? 1 : 0), y + 5], [x + d * 7 - (d > 0 ? 1 : 0), y + 6]);
    }
  }
  solid(s, U(E(x - 2.2 * z, y + 4.4 * z, 3.4 * z, 2.6 * z), E(x + 2.2 * z, y + 4.4 * z, 3.4 * z, 2.6 * z), E(x, y + 6 * z, 2.6 * z, 2 * z)), bib, { edge: false, spec: false, depth: 1 });
  if (blaze) solid(s, P([hx(-1.4), hy(-8)], [hx(1.4), hy(-8)], [hx(2.6), hy(3)], [hx(-2.6), hy(3)]), bib, { edge: false, spec: false, depth: 1 });
  const look = mood === 'roar' ? 'fierce' : EYES[mood] ? mood : 'calm';
  eyes(p, s, x, y - (look === 'cute' ? 3 : 2), k.eye, look, 2);
  mouth(s, x, y + 3, jaw || (mood === 'roar' ? 'roar' : mood === 'cute' || mood === 'happy' ? 'tongue' : 'smile'));
  if (scar) {
    // A pale scar slashed down across the left eye.
    path(s, '#f8eadc', [x - 6, y - 8], [x - 5, y - 4], [x - 4, y], [x - 3, y + 3]);
    path(s, '#f8eadc', [x - 5, y - 8], [x - 4, y - 4], [x - 3, y]);
    dots(s, '#b86c60', [x - 7, y - 7], [x - 6, y - 3], [x - 2, y + 2]);
  }
  if (mood === 'cute' || mood === 'happy') dots(s, '#f48c96', [x + Z(-8), y + 3], [x + Z(-7), y + 3], [x + Z(6), y + 3], [x + Z(7), y + 3]);
  if (whiskers) {
    const pale = mix(k.belly[2], k.fur[3], .25);
    for (const d of [-1, 1]) {
      const at = n => x + d * n - (d > 0 ? 1 : 0);
      line(p.front, at(Z(9)), y + 4, at(Z(15)), y + 3, pale);
      line(p.front, at(Z(9)), y + 6, at(Z(14)), y + 7, pale);
    }
  }
}

// Sitting cat, head and all. `hx, hy` returned for anything held up to the face.
// Besides the face options of catHead: size, girth (body width), headCoat (a head of another coat).
export function cat(p, f, o = {}) {
  const coat = o.coat || 'orange', k = COATS[coat] || COATS.orange;
  const x = o.x ?? 20, dy = o.y ?? 0, z = o.size ?? 1, g = o.girth ?? 1;
  const hy = Math.round(39 + (18 - 39) * z) + dy + (f && !o.still ? 1 : 0), hx = x + (o.lean || 0);
  const bx = z === 1 && g === 1 ? n => x + n : n => x + n * z * g;
  const by = z === 1 ? n => n + dy : n => 39 + dy + (n - 39) * z;
  const rx = n => n * z * g, ry = n => n * z;
  const bib = [k.fur[1], k.belly[0], k.belly[1], k.belly[2], '#ffffff'];
  const s = p.s;
  if (o.behind) o.behind(s, x, dy);
  if (o.tail !== false) {
    const flick = f ? 1 : 0;
    const tail = L(3.4 * z, [bx(6), by(37)], [bx(12), by(37)], [bx(15), by(33)], [bx(15 + flick), by(28)], [bx(13 + flick * 2), by(25)]);
    solid(s, tail, k.fur, { spec: false, depth: 1 });
    if (k.stripe) dots(s, k.stripe, [bx(14), by(33)], [bx(15), by(32)], [bx(15), by(29)], [bx(16), by(29)]);
  }
  // Haunches, chest, then the two front legs split by a single dark seam.
  for (const d of [-1, 1]) solid(s, E(bx(d * 7.4), by(35.6), rx(4.2), ry(4.6)), k.fur, { spec: false, depth: 1 });
  solid(s, P([bx(-5.4), by(24)], [bx(5.4), by(24)], [bx(7.6), by(31)], [bx(6), by(39)], [bx(-6), by(39)], [bx(-7.6), by(31)]), k.fur, { spec: false, depth: 2 });
  solid(s, P([bx(-4.6), by(24)], [bx(4.6), by(24)], [bx(3.8), by(30)], [bx(1.6), by(29)], [bx(0), by(33)], [bx(-1.6), by(29)], [bx(-3.8), by(30)]), bib, { edge: false, spec: false, depth: 1 });
  line(s, bx(-1), by(33), bx(-1), by(38), k.fur[0]);
  line(s, bx(0), by(33), bx(0), by(38), k.fur[1]);
  for (const d of [-1, 1]) {
    const px = bx(d < 0 ? -4 : 3);
    line(s, bx(d < 0 ? -6 : 5), by(31), bx(d < 0 ? -6 : 5), by(36), k.fur[1]);
    solid(s, E(px + .5, by(38.2), rx(3.3), ry(2.1)), [k.fur[0], k.belly[0], k.belly[1], k.belly[2], '#ffffff'], { spec: false, depth: 1 });
    dots(s, k.belly[0], [px - 1, by(39)], [px + 1, by(39)]);
  }
  if (o.body) o.body(s, x, dy);
  catHead(p, hx, hy, o.headCoat || coat, o);
  if (o.hat) o.hat(s, hx, hy);
  return { hx, hy };
}

// --- Other creatures ---------------------------------------------------------
export function rodent(p, f, o = {}) {
  const fur = o.fur || RAMP.rat, s = p.s, x = 20, y = 17 + (f ? 1 : 0);
  if (o.behind) o.behind(s, x, 0);
  if (o.bushy) {
    solid(s, L(9, [26, 36], [32, 33], [34, 24], [31, 15 + f], [26, 12 + f]), fur, { spec: false, depth: 2 });
    solid(s, L(3, [28, 34], [32, 30], [32, 20], [28, 15 + f]), RAMP.white, { edge: false, spec: false });
  } else if (o.wag) solid(s, L(4, [26, 35], [32, 32], [33 + f * 2, 25]), o.wag, { spec: false, depth: 1 });
  else solid(s, L(2.2, [26, 37], [32, 37], [35, 33], [33, 29 + f], [35, 26 + f]), RAMP.pink, { spec: false, depth: 1 });
  solid(s, E(x, 32, 9, 8), fur, { depth: 2, spec: false });
  solid(s, E(x, 33.4, 5, 5.6), o.belly || [fur[1], fur[2], fur[3], fur[4], fur[4]], { edge: false, spec: false });
  for (const d of [-1, 1]) solid(s, E(x + d * 5.4, 38.6, 3.4, 1.6), o.paws || RAMP.pink, { spec: false, depth: 1 });
  for (const d of [-1, 1]) {
    if (o.floppy) solid(s, P([x + d * 5, y - 7], [x + d * 12, y - 7], [x + d * 14, y + 4], [x + d * 10, y + 7], [x + d * 8, y - 2]), o.floppy, { spec: false });
    else {
      solid(s, E(x + d * 9.4, y - 7, 5, 5.2), fur, { spec: false });
      solid(s, E(x + d * 9.4, y - 6.8, 2.8, 3), RAMP.pink, { edge: false, spec: false, depth: 1 });
    }
  }
  solid(s, U(E(x, y - 1, 9.4, 8), P([x - 8.6, y], [x + 8.6, y], [x + 3, y + 10], [x - 3, y + 10])), fur, { depth: 2 });
  if (o.mask) solid(s, P([x - 6, y - 6], [x, y - 2], [x + 6, y - 6], [x + 7, y + 3], [x + 3, y + 9], [x - 3, y + 9], [x - 7, y + 3]), o.mask, { edge: false, spec: false });
  if (o.stripe) fill(s, P([x - 2, y - 9], [x + 2, y - 9], [x + 1, y + 6], [x - 1, y + 6]), RAMP.white[3]);
  eyes(p, s, x, y - 4, o.eyes || '#ff4a3c', o.look || 'glow', 1);
  solid(s, E(x, y + 8.6, 2.6, 1.9), o.nose || RAMP.pink, { spec: false, depth: 1 });
  s.set(x - 1, y + 8, '#ffffff');
  if (o.fangs) dots(s, '#fffaf0', [x - 3, y + 11], [x - 3, y + 12], [x - 2, y + 11], [x + 1, y + 11], [x + 2, y + 11], [x + 2, y + 12]);
  else if (o.tongue) fill(s, R(x - 2, y + 11, 4, 4), RAMP.pink[2]);
  else {
    fill(s, R(x - 2, y + 11, 4, 3), '#fff2c8');
    line(s, x, y + 11, x, y + 13, '#b89860');
  }
  if (!o.wag) for (const d of [-1, 1]) {
    const at = n => x + d * n - (d > 0 ? 1 : 0);
    line(p.front, at(5), y + 7, at(13), y + 5, '#d8d0dc');
    line(p.front, at(5), y + 9, at(12), y + 10, '#d8d0dc');
  }
  if (o.hat) o.hat(s, x, y);
  for (const d of [-1, 1]) solid(s, E(x + d * 5, 31, 2.4, 2.8), o.paws || RAMP.pink, { spec: false, depth: 1 });
  if (o.front) o.front(s, x, y);
}

export function bird(p, f, o) {
  const s = p.s, x = 20, hy = 13 + (f ? 1 : 0);
  featherWings(s, x, 25, o.wing, 17, f);
  for (const d of [-1, 1]) {
    line(s, x + d * 3, 34, x + d * 3, 38, RAMP.gold[2]);
    path(s, RAMP.gold[2], [x + d * 1, 39], [x + d * 3, 38], [x + d * 6, 39]);
  }
  solid(s, E(x, 27, 8, 8.4), o.body, { depth: 2 });
  solid(s, E(x, 29.4, 4.6, 5.4), o.belly, { edge: false, spec: false });
  solid(s, E(x, hy, 7.4, 7), o.head, { depth: 2 });
  if (o.neck) path(s, o.neck, [x - 5, hy + 7], [x, hy + 9], [x + 4, hy + 7]);
  eyes(p, s, x, hy - 3, o.eyes, 'fierce', 0);
  solid(s, P([x - 3.6, hy + 1], [x + 3.6, hy + 1], [x + .6, hy + 9], [x - .6, hy + 9]), RAMP.gold, { spec: false, depth: 1 });
  line(s, x - 2, hy + 4, x + 1, hy + 4, RAMP.gold[0]);
}

export function dragon(p, f, o) {
  const s = p.s, scale = o.scales, x = 20, y = 17 + (f ? 1 : 0);
  if (o.wings) batWings(s, x, 24, o.wings, 19, f);
  solid(s, P([x - 6, y + 6], [x + 6, y + 6], [x + 10, 33], [x + 10, 40], [x - 10, 40], [x - 10, 33]), scale, { depth: 2, spec: false });
  for (let i = 0; i < 4; i += 1) {
    fill(s, R(x - 4, 28 + i * 3, 8, 2), o.belly[2]);
    line(s, x - 4, 30 + i * 3, x + 3, 30 + i * 3, o.belly[1]);
  }
  for (const d of [-1, 1]) {
    solid(s, P([x + d * 4, y - 7], [x + d * 9, y - 15], [x + d * 16, y - 16], [x + d * 11, y - 12], [x + d * 10, y - 4]), o.horn, { spec: false, depth: 1 });
    solid(s, P([x + d * 8, y - 3], [x + d * 17, y - 6], [x + d * 13, y - 1], [x + d * 17, y + 3], [x + d * 8, y + 4]), scale, { spec: false, depth: 1 });
  }
  solid(s, U(E(x, y - 2, 10, 8.6), P([x - 7, y + 2], [x + 7, y + 2], [x + 8, y + 9], [x + 4, y + 13], [x - 4, y + 13], [x - 8, y + 9])), scale, { depth: 2 });
  solid(s, P([x - 1.6, y - 9], [x, y - 15], [x + 1.6, y - 9]), o.horn, { spec: false, depth: 1 });
  eyes(p, s, x, y - 4, o.eyes, 'glow', 1);
  line(s, x - 9, y - 7, x - 3, y - 4, scale[0]);
  line(s, x + 8, y - 7, x + 2, y - 4, scale[0]);
  dots(s, INK, [x - 3, y + 4], [x - 3, y + 5], [x + 2, y + 4], [x + 2, y + 5]);
  fill(s, R(x - 6, y + 8, 12, 4), '#32040a');
  fill(s, E(x, y + 11, 3.4, 1.6), '#f06a14');
  for (let i = -6; i < 6; i += 3) dots(s, '#fffaf0', [x + i, y + 8], [x + i + 1, y + 8], [x + i, y + 9]);
  dots(s, '#fffaf0', [x - 5, y + 11], [x - 2, y + 11], [x + 1, y + 11], [x + 4, y + 11]);
  if (o.cracks) {
    for (const pts of [[[x - 8, y - 6], [x - 6, y - 4], [x - 7, y + 1]], [[x + 7, y - 7], [x + 5, y - 4], [x + 8, y + 1]], [[x - 7, 31], [x - 8, 34], [x - 6, 37]], [[x + 6, 30], [x + 8, 35]]]) path(s, o.cracks, ...pts);
    bloom(p, x - 7, y - 3, 3, o.cracks);
    bloom(p, x + 7, 33, 3, o.cracks);
  }
}

// Eyes, brows and a toothy mouth for anything that was not meant to have them.
export function face(p, x, y, color = '#fff04a', { gap = 2, wide = 6 } = {}) {
  const s = p.s;
  eyes(p, s, x, y, color, 'glow', gap);
  line(s, x - gap - 6, y - 3, x - gap - 1, y, INK);
  line(s, x + gap + 5, y - 3, x + gap, y, INK);
  fill(s, P([x - wide, y + 7], [x + wide, y + 7], [x + wide - 2, y + 12], [x - wide + 2, y + 12]), '#38060a');
  for (let i = -wide + 1; i < wide - 1; i += 3) dots(s, '#fff6e4', [x + i, y + 7], [x + i + 1, y + 7], [x + i, y + 8]);
  dots(s, '#fff6e4', [x - 2, y + 11], [x + 1, y + 11]);
  dots(s, '#e8506a', [x - 1, y + 10], [x, y + 10]);
}

// --- Scenery -------------------------------------------------------------------
function bricks(layer, rand, [mortar, dark, base, lite], bw = 9, bh = 5, until = N) {
  fill(layer, R(0, 0, N, until), mortar);
  for (let row = 0; row * bh < until; row += 1) {
    for (let i = -1; i < N / bw + 1; i += 1) {
      const x = i * bw + (row % 2 ? Math.floor(bw / 2) : 0), y = row * bh;
      const body = rand() > .62 ? dark : base;
      fill(layer, R(x, y, bw - 1, bh - 1), body);
      line(layer, x, y, x + bw - 3, y, body === base ? lite : base);
      if (rand() > .8) layer.set(x + 2 + Math.floor(rand() * (bw - 4)), y + 2, mortar);
    }
  }
}

function hills(layer, rand, base, amp, color, lite, step = 7) {
  const pts = [[-1, N + 1], [-1, base]];
  for (let x = 0; x <= N + step; x += step) pts.push([x, base - Math.round(rand() * amp)]);
  pts.push([N + 1, N + 1]);
  const s = P(...pts);
  fill(layer, s, color);
  if (lite) each(layer, s, (x, y) => { if (!s.has(x + .5, y - .5)) layer.set(x, y, lite); });
}

const arch = (x, y, w, h) => U(E(x + w / 2, y + w / 2, w / 2), R(x, y + w / 2, w, h - w / 2));

export const SCENES = {
  marinara(p, rand, f) {
    const g = p.bg;
    bricks(g, rand, ['#220707', '#4c110c', '#6e1d12', '#8e2c18']);
    fill(g, arch(3, 3, 34, 40), '#a45a32');
    fill(g, arch(4, 4, 32, 40), '#6c3018');
    for (let a = 0; a <= 8; a += 1) line(g, 20 - Math.cos(a / 8 * Math.PI) * 16, 20 - Math.sin(a / 8 * Math.PI) * 16, 20 - Math.cos(a / 8 * Math.PI) * 18, 20 - Math.sin(a / 8 * Math.PI) * 18, '#3a1208');
    gradient(g, arch(6, 6, 28, 36), ['#fcb43a', '#e0601a', '#8c200c', '#44090a', '#1e0406'], (x, y) => Math.hypot(x - 20, (y - 36) * 1.05) / 30);
    for (let i = 0; i < 6; i += 1) flame(p, g, 8 + i * 5, 36, 5, 7 + Math.round(rand() * 8), (f + i) % 2);
    fill(g, R(0, 35, N, 5), '#2c0c08');
    for (let x = 0; x < N; x += 2) g.set(x + Math.floor(rand() * 2), 36, rand() > .5 ? '#ff8a1e' : '#a82c0c');
    motes(p, g, rand, 9, ['#ffd45a', '#ff7a1e'], [8, 10, 32, 30], f);
  },
  mozzarella(p, rand, f) {
    const g = p.bg;
    sky(g, 0, 27, ['#7a4616', '#a86a22', '#d49638', '#e8b450']);
    fill(g, arch(8, 2, 24, 28), '#6c3c12');
    gradient(g, arch(9, 3, 22, 27), ['#fffbe0', '#ffeaa0', '#f8c860', '#dc9838'], (x, y) => Math.hypot(x - 20, y - 12) / 20);
    line(g, 20, 3, 20, 28, '#8c5218');
    line(g, 9, 15, 30, 15, '#8c5218');
    rays(g, 20, 8, 11, '#fff0b4', .22, f * .08);
    fill(g, R(0, 28, N, 1), '#4a2408');
    for (let row = 0; row < 3; row += 1) {
      const y = 29 + [0, 2, 6][row], h = [2, 4, 5][row], w = 5 + row * 2;
      for (let i = -6; i < 7; i += 1) fill(g, P([20 + i * w, y], [20 + (i + 1) * w, y], [20 + (i + 1) * (w + 2), y + h], [20 + i * (w + 2), y + h]), (i + row) & 1 ? '#8c2218' : '#e4c896');
    }
    motes(p, g, rand, 7, ['#fffbe0', '#ffe27a'], [3, 3, 37, 26], f);
  },
  basil(p, rand, f) {
    const g = p.bg;
    sky(g, 0, 30, ['#08152c', '#0c2c40', '#12504c', '#227654']);
    glow(p, g, 29, 10, 10, '#c8ffe0', .5);
    solid(g, E(29, 10, 5), ['#a8d8c0', '#b8e0c8', '#e4fbe8', '#ffffff', '#ffffff'], { edge: false, spec: false });
    dots(g, '#b8dcc4', [30, 9], [31, 11], [28, 12]);
    for (let i = 0; i < 12; i += 1) g.set(Math.floor(rand() * 26), Math.floor(rand() * 16), '#d8ffe8');
    hills(g, rand, 29, 9, '#135238', '#2a7a4c', 8);
    hills(g, rand, 35, 6, '#0b3424', '#1c5c34', 6);
    for (let i = 0; i < 16; i += 1) {
      const left = i % 2 === 0;
      leaf(g, left ? -1 : 41, Math.round(rand() * 38), 6 + rand() * 5, (left ? 0 : Math.PI) + (rand() - .5) * 1.8, ['#041c10', '#0c3c1e', '#18602c', '#2c8a3a', '#60b84c']);
    }
    motes(p, g, rand, 8, ['#e4ff7a', '#fff48a'], [4, 6, 36, 34], f);
  },
  truffle(p, rand, f) {
    const g = p.bg;
    bricks(g, rand, ['#0e0618', '#1e0e34', '#301850', '#462470'], 11, 6);
    fill(g, arch(5, 4, 30, 38), '#5c3c88');
    gradient(g, arch(7, 6, 26, 36), ['#9c5ae0', '#6a30a8', '#431c70', '#240c40', '#12051f'], (x, y) => Math.hypot(x - 20, y - 19) / 21);
    hills(g, rand, 36, 3, '#160a26', '#34185c', 5);
    for (const [x, y, r] of [[4, 36, 3.4], [9, 38, 2.2], [35, 35, 4], [30, 39, 2]]) {
      fill(g, R(x - 1, y - 1, 2, 4), '#cdb4e8');
      solid(g, Cut(E(x, y - 1, r + .6, r), R(x - r - 2, y - 1, r * 2 + 4, r + 1)), RAMP.magic, { spec: false, depth: 1 });
      g.set(x - 1, y - 3, '#ffe4ff');
      bloom(p, x, y - 2, r, '#b45aff');
    }
    motes(p, g, rand, 11, ['#e09aff', '#ff9ae8'], [5, 6, 35, 32], f);
  },
  oven(p, rand, f) {
    const g = p.bg;
    sky(g, 0, 32, ['#060b2a', '#0c1e50', '#16447e', '#2c76ae', '#6cbcdc']);
    for (let i = 0; i < 3; i += 1) for (let x = 0; x < N; x += 1) {
      const y = Math.round(5 + i * 5 + Math.sin((x + i * 9) / 6) * 3);
      if (bayer(x, y) < .55) g.blend(x, y, i % 2 ? '#b48cff' : '#5cffc8', .45);
      if (bayer(x, y) < .3) g.blend(x, y + 1, i % 2 ? '#b48cff' : '#5cffc8', .3);
    }
    for (let i = 0; i < 22; i += 1) g.set(Math.floor(rand() * N), Math.floor(rand() * 18), (i + f) % 4 ? '#bcdcff' : '#ffffff');
    hills(g, rand, 30, 14, '#24588e', '#a8e0f8', 9);
    hills(g, rand, 35, 8, '#5ca4ce', '#e4fbff', 7);
    hills(g, rand, 39, 3, '#bce4f4', '#ffffff', 5);
    for (const [x, h, a] of [[3, 11, -.3], [7, 7, .2], [36, 13, .28], [32, 6, -.15]]) crystal(g, x, 40, 5, h, a);
    motes(p, g, rand, 8, ['#ffffff', '#c4f0ff'], [2, 2, 38, 38], f);
  },
  iron(p, rand, f) {
    const g = p.bg;
    bricks(g, rand, ['#0c0e12', '#1c2029', '#2a303c', '#404a5a'], 14, 8);
    gradient(g, R(0, 22, N, 18), ['#2a2832', '#4c2420', '#8c3414', '#d4621a'], (x, y) => (y - 22) / 18 - Math.abs(x - 20) / 55);
    for (const x of [3, 36]) for (let i = 0; i < 6; i += 1) {
      fill(g, Cut(E(x + .5, 2 + i * 4, i % 2 ? 1.2 : 2.2, 2.8), E(x + .5, 2 + i * 4, i % 2 ? .1 : .9, 1.4)), '#0a0b10');
      g.set(x - (i % 2 ? 0 : 1), 1 + i * 4, '#5c6678');
    }
    for (const [x, y] of [[9, 3], [30, 3], [9, 18], [30, 18]]) {
      g.set(x, y, '#8a94a8');
      g.set(x + 1, y + 1, '#0a0b10');
    }
    for (let i = 0; i < 7; i += 1) flame(p, g, 3 + i * 6, 40, 5, 4 + Math.round(rand() * 5), (f + i) % 2);
    motes(p, g, rand, 8, ['#ffd45a', '#ff8a1e'], [3, 12, 37, 34], f);
  },
  sewer(p, rand, f) {
    const g = p.bg;
    bricks(g, rand, ['#0a120c', '#17261a', '#243a26', '#385638'], 9, 5);
    fill(g, arch(6, 4, 28, 30), '#4c6a44');
    gradient(g, arch(8, 6, 24, 28), ['#8cc04a', '#3c6c28', '#183416', '#08160a'], (x, y) => Math.hypot(x - 20, y - 18) / 17);
    for (const x of [14, 20, 26]) line(g, x, 7, x, 32, '#0c180c');
    sky(g, 33, 40, ['#4a7a2c', '#2c5420', '#163010']);
    for (let i = 0; i < 9; i += 1) {
      const x = Math.floor(rand() * 34), y = 34 + Math.floor(rand() * 6);
      line(g, x + f, y, x + 3 + f, y, '#9cd45a');
    }
    for (const [x, y] of [[3, 12], [35, 20]]) {
      line(g, x, y, x, y + 7, '#74c43c');
      g.set(x, y + 9 + f, '#b4ff6a');
    }
    motes(p, g, rand, 6, ['#c8ff5a'], [4, 6, 36, 30], f);
  },
  crypt(p, rand, f) {
    const g = p.bg;
    bricks(g, rand, ['#0e0810', '#201424', '#331e36', '#4a2e4c'], 10, 6);
    for (const [x, w] of [[2, 9], [29, 9]]) {
      fill(g, arch(x, 5, w, 22), '#5c3c64');
      gradient(g, arch(x + 1, 6, w - 2, 20), ['#ff8aa0', '#a8346c', '#481646'], (px, py) => (py - 6) / 20);
      line(g, x + 4, 7, x + 4, 25, '#22102a');
      line(g, x + 1, 15, x + w - 2, 15, '#22102a');
      bloom(p, x + 4.5, 14, 3, '#a8345c');
    }
    glow(p, g, 20, 12, 12, '#b43c6c', .45);
    fill(g, R(0, 33, N, 7), '#150a18');
    line(g, 0, 33, 39, 33, '#4c2c50');
    for (const x of [6, 33]) {
      fill(g, R(x, 28, 2, 6), '#e4d4b8');
      flame(p, g, x + 1, 28, 3, 5, f);
    }
    motes(p, g, rand, 6, ['#ff9ab4', '#d4a0ff'], [4, 4, 36, 30], f);
  },
  sky(p, rand, f) {
    const g = p.bg;
    sky(g, 0, N, ['#1c4c9c', '#3478c8', '#62a8e4', '#a4d4f0', '#ffe4b4', '#ffbc80']);
    glow(p, g, 32, 31, 11, '#fff4c0', .8);
    for (const [x, y, w] of [[7, 8, 7], [31, 15, 6], [12, 32, 9], [34, 4, 4]]) {
      const c = U(E(x + f, y, w, 2.4), E(x - 2 + f, y - 2, w * .5, 2.4), E(x + 3 + f, y - 1, w * .45, 2.2));
      solid(g, c, ['#a8c8e8', '#bcd8f0', '#e8f4fc', '#ffffff', '#ffffff'], { edge: false, spec: false, depth: 1 });
    }
    hills(g, rand, 39, 4, '#8c5c6c', '#c88478', 8);
  },
  sea(p, rand, f) {
    const g = p.bg;
    sky(g, 0, 18, ['#38206c', '#8c3c80', '#e4706c', '#ffb45c']);
    solid(g, Cut(E(10, 18, 7), R(0, 18, N, 10)), ['#ffb44c', '#ffc858', '#ffe488', '#fff6c0', '#ffffff'], { edge: false, spec: false });
    bloom(p, 10, 15, 5, '#ffb04a');
    sky(g, 18, N, ['#1c7c9c', '#125c86', '#0c3c68', '#08244c']);
    for (let i = 0; i < 26; i += 1) {
      const x = Math.floor(rand() * 38), y = 19 + Math.floor(rand() * 20), w = 1 + Math.floor((y - 18) / 6);
      line(g, x + (i % 2 ? f : -f), y, x + w + (i % 2 ? f : -f), y, y < 24 ? '#ffc890' : '#6cd0dc');
    }
  },
  jungle(p, rand, f) {
    const g = p.bg;
    sky(g, 0, 30, ['#2c5c3c', '#689c4c', '#c4c460', '#f4d878']);
    solid(g, P([16, 28], [27, 11], [31, 11], [42, 28]), ['#3c4c34', '#4c5c3c', '#687448', '#8c9458', '#8c9458'], { edge: false, spec: false });
    flame(p, g, 29, 12, 4, 6, f);
    hills(g, rand, 31, 8, '#28603c', '#4c9048', 6);
    hills(g, rand, 37, 6, '#12402a', '#287040', 5);
    for (let i = 0; i < 14; i += 1) {
      const left = i % 2 === 0;
      leaf(g, left ? -2 : 42, Math.round(rand() * 14) + (i > 8 ? 26 : -2), 8 + rand() * 6, (left ? .3 : Math.PI - .3) + (rand() - .5), ['#04200e', '#0e421c', '#1c6c28', '#3c9c34', '#80cc48']);
    }
    motes(p, g, rand, 5, ['#fff4a0'], [8, 6, 32, 28], f);
  },
  kitchen(p, rand) {
    const g = p.bg;
    fill(g, R(0, 0, N, N), '#5c7478');
    for (let y = 0; y < 30; y += 6) for (let x = 0; x < N; x += 6) {
      const c = rand() > .8 ? '#3c7c8c' : '#a8bcb4';
      fill(g, R(x, y, 5, 5), c);
      line(g, x, y, x + 3, y, c === '#3c7c8c' ? '#5ca4ac' : '#d4e4d4');
    }
    each(g, R(0, 0, N, 30), (x, y) => { if (bayer(x, y) < (y - 8) / 40) g.blend(x, y, '#2c1c2c', .45); });
    solid(g, R(0, 30, N, 4), RAMP.wood, { edge: false, spec: false, depth: 1 });
    fill(g, R(0, 34, N, 6), '#4c2410');
    for (let x = 5; x < N; x += 12) line(g, x, 34, x, 39, '#2c1208');
    for (const [x, c] of [[2, RAMP.sauce], [34, RAMP.leaf]]) {
      solid(g, R(x, 22, 5, 8), c, { edge: false, spec: false });
      fill(g, R(x, 20, 5, 2), '#c8a874');
    }
  },
  volcano(p, rand, f) {
    const g = p.bg;
    sky(g, 0, 32, ['#240814', '#541018', '#a4281a', '#e86a1e', '#ffb43c']);
    for (const [x, y, w] of [[8, 5, 8], [30, 9, 9], [18, 2, 7]]) solid(g, U(E(x + f, y, w, 2.6), E(x + 3 + f, y - 2, w * .5, 2.4)), ['#200c14', '#341420', '#4c2028', '#6c3030', '#6c3030'], { edge: false, spec: false });
    solid(g, P([-4, 36], [14, 17], [26, 17], [44, 36]), ['#140808', '#240e10', '#3c1816', '#5c2820', '#5c2820'], { edge: false, spec: false, depth: 2 });
    path(g, '#ff8a1e', [18, 17], [16, 22], [17, 26], [13, 31]);
    path(g, '#ffd23c', [23, 17], [25, 23], [23, 27], [26, 33]);
    bloom(p, 20, 17, 7, '#ff6a14');
    sky(g, 33, N, ['#ffb42a', '#e0540e', '#8c1c08']);
    for (let i = 0; i < 12; i += 1) {
      const x = Math.floor(rand() * 36), y = 34 + Math.floor(rand() * 6);
      line(g, x + f, y, x + 3 + f, y, '#fff08a');
    }
    motes(p, g, rand, 10, ['#ffd45a', '#ff6a1e'], [3, 3, 37, 32], f);
  },
  space(p, rand, f) {
    const g = p.bg;
    gradient(g, R(0, 0, N, N), ['#3c1c64', '#201046', '#0c0828', '#04030f'], (x, y) => Math.hypot(x - 8, y - 32) / 40);
    for (let i = 0; i < 40; i += 1) g.set(Math.floor(rand() * N), Math.floor(rand() * N), (i + f) % 5 ? '#8c9cd8' : '#ffffff');
    solid(g, E(33, 8, 6), RAMP.teal, { edge: false });
    fill(g, Cut(E(33, 8, 10, 2.4), E(33, 7, 7, 1.4)), '#d4a0ff');
    sparkle(p, g, 6, 8, 2, '#c4e4ff');
  },
  shadow(p, rand, f) {
    const g = p.bg;
    gradient(g, R(0, 0, N, N), ['#d4304c', '#8c1448', '#48083c', '#200424', '#0a020e'], (x, y) => Math.hypot(x - 20, y - 18) / 27);
    rays(g, 20, 17, 14, '#ff6a3c', .22, f * .1);
    for (let i = 0; i < 10; i += 1) {
      const a = i / 10 * Math.PI * 2 + f * .16, x = Math.round(20 + Math.cos(a) * 17), y = Math.round(19 + Math.sin(a) * 17);
      dots(g, '#ffb45a', [x, y], [x + 1, y + 1], [x - 1, y + 1], [x, y + 2]);
      bloom(p, x, y + 1, 1.6, '#ff7a2a');
    }
    hills(g, rand, 37, 5, '#14040e', '#5c1030', 4);
    motes(p, g, rand, 9, ['#ff8a3c', '#ff4a8a'], [3, 3, 37, 34], f);
  },
};
