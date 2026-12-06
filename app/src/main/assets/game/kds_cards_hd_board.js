// The table Pizza Cards' HD-2D mode is played on: a framed Hearthstone-style
// board with kitchen props in the margins, themed to the act or the foe, plus the live
// layer of fire, embers, snow, spell trails and hit bursts over it.
//
// Imported by kds_cards_hd.js with a ?v= query: bump it there when this changes.

const TAU = Math.PI * 2;

const THEMES = {
  hearth: { wood: ['#4a2c18', '#2a170c'], field: ['#d3a56b', '#a8733f', '#6c4423'], frame: ['#d99a55', '#7c471f', '#351a09'], accent: '#ffb457', gem: '#ff8a2a', air: 'ember' },
  garden: { wood: ['#27321c', '#131c0d'], field: ['#93b567', '#5d8140', '#324d21'], frame: ['#b99a58', '#64491f', '#2a1d08'], accent: '#d4ff8a', gem: '#7af26a', air: 'firefly' },
  cellar: { wood: ['#2b1f33', '#140e1b'], field: ['#8d77a6', '#5d4879', '#33254b'], frame: ['#a88ac0', '#58406e', '#24152f'], accent: '#d6a2ff', gem: '#c46bff', air: 'spore' },
  frost: { wood: ['#1e2c40', '#0d1626'], field: ['#c4e2ee', '#83aecb', '#466a8e'], frame: ['#cfe0ee', '#64819e', '#223650'], accent: '#c8f2ff', gem: '#5ad8ff', air: 'snow' },
  forge: { wood: ['#33160f', '#170806'], field: ['#a05a40', '#6a2e1f', '#35120b'], frame: ['#b88a72', '#5c3426', '#22100a'], accent: '#ff7c3c', gem: '#ff4a1e', air: 'ember' },
  sea: { wood: ['#143038', '#08181e'], field: ['#6ab4b2', '#377e86', '#154652'], frame: ['#c0a878', '#6a5230', '#2a1e0c'], accent: '#9af4ff', gem: '#3ae0d8', air: 'bubble' },
  space: { wood: ['#17142e', '#09081a'], field: ['#6a58a0', '#3e2e6e', '#1c1440'], frame: ['#9aa4d0', '#475080', '#171c3a'], accent: '#a8ffe0', gem: '#5affc0', air: 'star' },
  // The five acts, and the first rival's deep fryer.
  alley: { wood: ['#2e2a26', '#151210'], field: ['#9a8a74', '#6a5a48', '#3a3026'], frame: ['#b0a090', '#5c5048', '#241e1a'], accent: '#ffcf8a', gem: '#ffb02a', air: 'ember' },
  harbor: { wood: ['#183040', '#0a1822'], field: ['#8ac0c8', '#4e8290', '#244652'], frame: ['#c8b088', '#6a5434', '#2a200e'], accent: '#a8ecff', gem: '#48d0f0', air: 'bubble' },
  arcade: { wood: ['#2a1040', '#12061e'], field: ['#9a5ab8', '#5e2e84', '#2e1248'], frame: ['#ff9ad8', '#8c2c78', '#340c30'], accent: '#ffe05a', gem: '#ff4ad0', air: 'star' },
  uptown: { wood: ['#222a3a', '#0e121c'], field: ['#a8b4c8', '#66748e', '#323c54'], frame: ['#e8d088', '#8c6c2c', '#34260c'], accent: '#ffe6a0', gem: '#6af0a0', air: 'firefly' },
  shadow: { wood: ['#1e0e1e', '#0a040c'], field: ['#7a3a5a', '#4a1a38', '#23081e'], frame: ['#a870a8', '#4e2a56', '#1c0a24'], accent: '#e07cff', gem: '#c43cff', air: 'spore' },
  grease: { wood: ['#3a2c10', '#1c1406'], field: ['#d0b45a', '#96782c', '#544010'], frame: ['#e8c860', '#8c6418', '#342406'], accent: '#ffd23c', gem: '#ffb000', air: 'ember' },
};

const BOSS_THEME = {
  ratking: 'cellar', ratula: 'cellar', pterano: 'hearth', anchovy: 'sea', shellosaur: 'garden', stego: 'garden',
  pineapple: 'garden', brioche: 'hearth', trex: 'garden', hydra: 'cellar', yeastbeast: 'cellar', inspector: 'hearth',
  cardinal_calzone: 'cellar', wyrm: 'forge', freezerburn: 'frost', deepdish: 'forge', kraken: 'sea', gorgonzilla: 'frost',
  towerofpizza: 'hearth', vesuvioli: 'forge', mothership: 'space', ganondough_avatar: 'forge',
  greasy_gus: 'grease', frostbite_franny: 'frost', wacky_wendell: 'arcade', mr_margin: 'uptown', nonna_nera: 'shadow',
};

// Stops with a room of their own; the rest of the road wears the act's colours.
const ROOMS = { title: 'hearth', shop: 'hearth', rest: 'hearth', event: 'cellar', treasure: 'frost', victory: 'hearth', defeat: 'cellar' };

export function themeFor(phase, boss, act) {
  if (phase === 'combat') return THEMES[BOSS_THEME[boss]] || THEMES[act] || THEMES.hearth;
  return THEMES[ROOMS[phase] || act] || THEMES.hearth;
}

function noise(a, b) {
  let n = Math.imul(a + 7, 374761393) ^ Math.imul(b + 13, 668265263);
  n = Math.imul(n ^ (n >>> 13), 1274126177);
  return ((n ^ (n >>> 16)) >>> 0) / 4294967296;
}

function ramp(grad, stops) {
  stops.forEach(([at, color]) => grad.addColorStop(at, color));
  return grad;
}
const down = (g, y0, y1, stops) => ramp(g.createLinearGradient(0, y0, 0, y1), stops);
const round = (g, x, y, rx, ry, fill) => {
  g.beginPath();
  g.ellipse(x, y, Math.max(.1, rx), Math.max(.1, ry), 0, 0, TAU);
  g.fillStyle = fill;
  g.fill();
};

function box(g, x, y, w, h, r, fill, stroke, width = 1) {
  const k = Math.max(0, Math.min(r, w / 2, h / 2));
  g.beginPath();
  g.moveTo(x + k, y);
  g.arcTo(x + w, y, x + w, y + h, k);
  g.arcTo(x + w, y + h, x, y + h, k);
  g.arcTo(x, y + h, x, y, k);
  g.arcTo(x, y, x + w, y, k);
  g.closePath();
  if (fill) { g.fillStyle = fill; g.fill(); }
  if (stroke) { g.strokeStyle = stroke; g.lineWidth = width; g.stroke(); }
}

export function halo(g, x, y, r, color, alpha) {
  if (r <= 0 || alpha <= 0) return;
  g.save();
  g.globalAlpha = Math.min(1, alpha);
  g.fillStyle = ramp(g.createRadialGradient(x, y, 0, x, y, r), [[0, color], [.4, `${color}77`], [1, `${color}00`]]);
  g.fillRect(x - r, y - r, r * 2, r * 2);
  g.restore();
}

// How many table pixels one pixel of the canvas covers: details are drawn at
// least that big, or a low-resolution backdrop loses them.
const grainOf = g => 1 / (g.getTransform().a || 1);

function planks(g, w, h, [lite, dark]) {
  g.fillStyle = down(g, 0, h, [[0, dark], [.5, lite], [1, dark]]);
  g.fillRect(0, 0, w, h);
  const px = grainOf(g), board = Math.round(48 / px) * px;
  for (let row = 0; row * board < h; row += 1) {
    const y = row * board;
    g.fillStyle = noise(row, 3) > .5 ? 'rgba(255,214,160,.045)' : 'rgba(0,0,0,.14)';
    g.fillRect(0, y, w, board);
    g.fillStyle = 'rgba(0,0,0,.55)';
    g.fillRect(0, y, w, px);
    g.fillStyle = 'rgba(255,220,170,.13)';
    g.fillRect(0, y + px, w, px);
    for (let i = 0; i < w / 60; i += 1) {
      const x = noise(row, i) * w, yy = y + 8 + noise(i, row) * (board - 16), len = 40 + noise(i, row + 9) * 110;
      g.fillStyle = i % 3 ? 'rgba(0,0,0,.24)' : 'rgba(255,205,150,.11)';
      g.fillRect(Math.round(x / px) * px, Math.round(yy / px) * px, Math.round(len * .6 / px) * px, px);
      g.fillRect(Math.round((x + len * .45) / px) * px, Math.round(yy / px + 1) * px, Math.round(len * .55 / px) * px, px);
    }
    const seam = Math.round(noise(row, 21) * w / px) * px;
    g.fillStyle = 'rgba(0,0,0,.5)';
    g.fillRect(seam, y, px, board);
  }
}

function rivet(g, x, y, r) {
  round(g, x + .5, y + 1, r, r, 'rgba(0,0,0,.55)');
  round(g, x, y, r, r, ramp(g.createRadialGradient(x - r * .4, y - r * .5, 0, x, y, r), [[0, '#fff0c8'], [.45, '#b98a4c'], [1, '#3c2610']]));
}

function gem(g, x, y, r, color) {
  halo(g, x, y, r * 4, color, .5);
  round(g, x, y, r * 1.45, r * 1.45, down(g, y - r, y + r, [[0, '#f4cf8c'], [1, '#5c3c14']]));
  round(g, x, y, r, r, ramp(g.createRadialGradient(x - r * .35, y - r * .45, 0, x, y, r * 1.1), [[0, '#ffffff'], [.3, color], [1, '#2a0a06']]));
}

function playfield(g, zone, theme) {
  const { x, y, w, h, mid } = zone;
  const rim = Math.max(7, Math.min(15, h * .045));
  const [lite, base, dark] = theme.frame;
  // Shadows are measured in canvas pixels, not table pixels.
  const px = grainOf(g);
  g.save();
  g.shadowColor = 'rgba(0,0,0,.75)';
  g.shadowBlur = 22 / px;
  g.shadowOffsetY = 7 / px;
  box(g, x - rim, y - rim, w + rim * 2, h + rim * 2, 22 + rim, down(g, y - rim, y + h + rim, [[0, lite], [.18, base], [.8, dark], [1, base]]));
  g.restore();
  box(g, x - rim, y - rim, w + rim * 2, h + rim * 2, 22 + rim, null, 'rgba(20,8,2,.95)', px * 1.4);
  box(g, x - rim + px * 1.4, y - rim + px * 1.4, w + rim * 2 - px * 2.8, h + rim * 2 - px * 2.8, 20 + rim, null, 'rgba(255,230,180,.45)', px);

  const [pale, tone, deep] = theme.field;
  box(g, x, y, w, h, 20, ramp(g.createRadialGradient(x + w / 2, mid, h * .1, x + w / 2, mid, w * .62), [[0, pale], [.55, tone], [1, deep]]));
  g.save();
  box(g, x, y, w, h, 20);
  g.clip();
  // Mottled stone, then fine grit.
  for (let i = 0; i < w * h / 3600; i += 1) {
    halo(g, x + noise(i, 1) * w, y + noise(i, 2) * h, 12 + noise(i, 3) * 44, i % 2 ? '#ffe9c0' : '#1c0c04', .09);
  }
  for (let i = 0; i < Math.min(2600, w * h / (130 * px)); i += 1) {
    g.fillStyle = i % 2 ? 'rgba(255,244,214,.13)' : 'rgba(30,14,6,.19)';
    g.fillRect(Math.round((x + noise(i, 4) * w) / px) * px, Math.round((y + noise(i, 5) * h) / px) * px, i % 7 ? px : px * 2, px);
  }
  for (let i = 0; i < w / 90; i += 1) {
    let cx = x + noise(i, 6) * w, cy = y + noise(i, 7) * h;
    g.beginPath();
    g.moveTo(cx, cy);
    for (let k = 0; k < 4; k += 1) {
      cx += (noise(i, 8 + k) - .5) * 46;
      cy += (noise(i, 14 + k) - .5) * 24;
      g.lineTo(cx, cy);
    }
    g.strokeStyle = 'rgba(38,18,6,.26)';
    g.lineWidth = px * .8;
    g.stroke();
  }
  // The crest in the middle of the board.
  const r = Math.min(h * .3, 78);
  g.globalAlpha = .26;
  round(g, x + w / 2, mid, r, r, 'rgba(40,16,4,.7)');
  round(g, x + w / 2, mid, r * .9, r * .9, theme.frame[0]);
  round(g, x + w / 2, mid, r * .72, r * .72, 'rgba(50,20,6,.85)');
  g.strokeStyle = theme.frame[0];
  g.lineWidth = 2;
  for (let i = 0; i < 8; i += 1) {
    const a = i / 8 * TAU;
    g.beginPath();
    g.moveTo(x + w / 2, mid);
    g.lineTo(x + w / 2 + Math.cos(a) * r * .72, mid + Math.sin(a) * r * .72);
    g.stroke();
    round(g, x + w / 2 + Math.cos(a + .39) * r * .45, mid + Math.sin(a + .39) * r * .45, r * .09, r * .09, theme.frame[0]);
  }
  g.globalAlpha = 1;
  // Divider between the two sides.
  g.fillStyle = ramp(g.createLinearGradient(x, 0, x + w, 0), [[0, 'rgba(30,12,2,0)'], [.12, 'rgba(30,12,2,.6)'], [.88, 'rgba(30,12,2,.6)'], [1, 'rgba(30,12,2,0)']]);
  g.fillRect(x, mid - 1.5, w, 3);
  g.fillStyle = ramp(g.createLinearGradient(x, 0, x + w, 0), [[0, 'rgba(255,232,184,0)'], [.5, 'rgba(255,232,184,.5)'], [1, 'rgba(255,232,184,0)']]);
  g.fillRect(x, mid + 1.5, w, 1);
  // Shade falling in from the frame.
  g.shadowColor = 'rgba(16,6,0,.85)';
  g.shadowBlur = 26 / px;
  box(g, x - 14, y - 14, w + 28, h + 28, 34, null, 'rgba(20,8,0,.95)', 26);
  g.restore();
  box(g, x, y, w, h, 20, null, 'rgba(18,6,0,.92)', px * 1.4);

  for (const [cx, cy, sx, sy] of [[x, y, 1, 1], [x + w, y, -1, 1], [x, y + h, 1, -1], [x + w, y + h, -1, -1]]) {
    g.beginPath();
    g.moveTo(cx - sx * rim, cy + sy * 34);
    g.quadraticCurveTo(cx - sx * rim, cy - sy * rim, cx + sx * 34, cy - sy * rim);
    g.lineTo(cx + sx * 34, cy + sy * 1);
    g.quadraticCurveTo(cx + sx * 2, cy + sy * 2, cx + sx * 1, cy + sy * 34);
    g.closePath();
    g.fillStyle = down(g, cy - 20, cy + 20, [[0, '#8c7a66'], [.5, '#463828'], [1, '#1e1610']]);
    g.fill();
    g.strokeStyle = 'rgba(0,0,0,.8)';
    g.lineWidth = 1.2;
    g.stroke();
    rivet(g, cx - sx * rim * .25, cy + sy * 24, 3);
    rivet(g, cx + sx * 24, cy - sy * rim * .25, 3);
    rivet(g, cx + sx * 3, cy + sy * 3, 3.6);
  }
  for (const gx of [x - rim * .5, x + w + rim * .5]) gem(g, gx, mid, Math.max(4, rim * .45), theme.gem);
}

function brickOven(g, x, y, s, lights, theme) {
  round(g, x, y + s * .04, s * .62, s * .13, 'rgba(0,0,0,.55)');
  const arch = (rx, top, bottom, fill) => {
    g.beginPath();
    g.moveTo(x - rx, bottom);
    g.lineTo(x - rx, top + rx);
    g.arc(x, top + rx, rx, Math.PI, TAU);
    g.lineTo(x + rx, bottom);
    g.closePath();
    g.fillStyle = fill;
    g.fill();
  };
  arch(s * .52, y - s * 1.08, y, down(g, y - s, y, [[0, '#c87a4c'], [.5, '#8c4228'], [1, '#3c180e']]));
  for (let i = 0; i <= 9; i += 1) {
    const a = Math.PI + i / 9 * Math.PI, cy = y - s * .56;
    g.beginPath();
    g.moveTo(x + Math.cos(a) * s * .34, cy + Math.sin(a) * s * .34);
    g.lineTo(x + Math.cos(a) * s * .52, cy + Math.sin(a) * s * .52);
    g.strokeStyle = 'rgba(30,8,2,.75)';
    g.lineWidth = 2;
    g.stroke();
  }
  arch(s * .34, y - s * .9, y - s * .08, down(g, y - s * .9, y, [[0, '#0c0402'], [.55, '#4a1204'], [1, '#ff8a22']]));
  box(g, x - s * .6, y - s * .08, s * 1.2, s * .13, 3, down(g, y - s * .08, y + s * .05, [[0, '#a8968a'], [1, '#42342c']]), 'rgba(0,0,0,.7)');
  lights.push({ x, y: y - s * .1, size: s * .3, color: theme.accent === '#c8f2ff' ? '#6ad8ff' : '#ff7a22', kind: 'fire' });
}

function cheese(g, x, y, s) {
  round(g, x + 3, y + 4, s * .56, s * .18, 'rgba(0,0,0,.5)');
  for (const [dy, k] of [[0, 1], [-s * .26, .74]]) {
    g.fillStyle = down(g, y + dy - s * .26, y + dy, [[0, '#ffd968'], [1, '#b87612']]);
    g.fillRect(x - s * .5 * k, y + dy - s * .22, s * k, s * .22);
    round(g, x, y + dy, s * .5 * k, s * .13 * k, '#b87612');
    round(g, x, y + dy - s * .22, s * .5 * k, s * .13 * k, '#ffe58c');
  }
  for (const [dx, dy, r] of [[-.2, -.5, .05], [.15, -.46, .035], [.3, -.1, .05], [-.28, -.08, .035]]) round(g, x + dx * s, y + dy * s, r * s, r * s * .7, '#c8891c');
}

function bottles(g, x, y, s) {
  round(g, x, y + 3, s * .62, s * .13, 'rgba(0,0,0,.5)');
  for (const [dx, tall, color] of [[-.32, .92, '#5c8c2a'], [.06, 1.16, '#8c2a22'], [.38, .72, '#c89022']]) {
    const w = s * .26, h = s * tall * .72, left = x + dx * s - w / 2;
    box(g, left, y - h, w, h, w * .34, ramp(g.createLinearGradient(left, 0, left + w, 0), [[0, color], [.28, '#fff4c8'], [.4, color], [1, '#180c04']]), 'rgba(0,0,0,.6)');
    box(g, left + w * .3, y - h - s * .2, w * .4, s * .22, 2, color, 'rgba(0,0,0,.6)');
    box(g, left + w * .26, y - h - s * .25, w * .48, s * .07, 2, '#c8a470');
    box(g, left + w * .12, y - h * .62, w * .76, h * .26, 2, '#f0dfb4');
  }
}

function candles(g, x, y, s, lights) {
  round(g, x, y + 2, s * .46, s * .12, 'rgba(0,0,0,.5)');
  round(g, x, y, s * .42, s * .1, down(g, y - s * .1, y + s * .1, [[0, '#c8a060'], [1, '#4c3010']]));
  for (const [dx, tall] of [[-.2, .5], [.04, .72], [.24, .38]]) {
    const w = s * .15, h = s * tall;
    box(g, x + dx * s - w / 2, y - h, w, h, 3, ramp(g.createLinearGradient(x + dx * s - w / 2, 0, x + dx * s + w / 2, 0), [[0, '#fff6dc'], [1, '#a8906a']]), 'rgba(0,0,0,.4)');
    lights.push({ x: x + dx * s, y: y - h - 2, size: s * .13, color: '#ffb03a', kind: 'flame' });
  }
}

function herbs(g, x, y, s) {
  round(g, x, y + 3, s * .4, s * .11, 'rgba(0,0,0,.5)');
  for (let i = 0; i < 17; i += 1) {
    const a = -Math.PI * (.05 + .9 * noise(i, 31)), d = s * (.18 + noise(i, 33) * .36);
    g.save();
    g.translate(x + Math.cos(a) * d * .9, y - s * .4 + Math.sin(a) * d);
    g.rotate(a);
    round(g, 0, 0, s * .15, s * .075, down(g, -s * .08, s * .08, [[0, '#9cdc62'], [1, '#2a6a24']]));
    g.restore();
  }
  g.beginPath();
  g.moveTo(x - s * .34, y - s * .42);
  g.lineTo(x + s * .34, y - s * .42);
  g.lineTo(x + s * .24, y);
  g.lineTo(x - s * .24, y);
  g.closePath();
  g.fillStyle = down(g, y - s * .42, y, [[0, '#e08a52'], [1, '#743418']]);
  g.fill();
  box(g, x - s * .38, y - s * .48, s * .76, s * .11, 3, '#c8703c', 'rgba(0,0,0,.45)');
}

function tavern(g, w, h, theme, lights) {
  const bw = 62, bh = 30;
  for (let row = 0; row * bh < h * .72; row += 1) {
    for (let i = -1; i < w / bw + 1; i += 1) {
      const x = i * bw + (row % 2 ? bw / 2 : 0), n = noise(i, row);
      box(g, x + 2, row * bh + 2, bw - 4, bh - 4, 4, `rgba(${110 + n * 50},${52 + n * 22},${32 + n * 16},.3)`);
    }
  }
  g.fillStyle = down(g, 0, h, [[0, 'rgba(10,4,2,.86)'], [.4, 'rgba(10,4,2,.5)'], [.75, 'rgba(10,4,2,.62)'], [1, 'rgba(8,3,1,.9)']]);
  g.fillRect(0, 0, w, h);
  halo(g, w / 2, h * .52, Math.min(w * .6, 520), theme.accent, .26);
  const s = Math.max(46, Math.min(110, w * .085));
  if (w > 620) {
    brickOven(g, s * .8, h - 12, s, lights, theme);
    candles(g, w - s * .7, h - 12, s * .86, lights);
    herbs(g, w - s * 1.6, h - 10, s * .68);
  }
  halo(g, w * .08, h * .12, 150, theme.accent, .2);
  halo(g, w * .92, h * .12, 150, theme.accent, .2);
  lights.push({ x: w * .06, y: h * .09, size: 8, color: '#ffb03a', kind: 'flame' });
  lights.push({ x: w * .94, y: h * .09, size: 8, color: '#ffb03a', kind: 'flame' });
}

// Paints everything that holds still. Returns where the live flames belong.
export function paintBoard(g, w, h, zone, theme) {
  const lights = [];
  g.clearRect(0, 0, w, h);
  planks(g, w, h, theme.wood);
  if (zone) {
    halo(g, w / 2, 0, Math.min(w * .5, 460), theme.accent, .2);
    halo(g, w / 2, h, Math.min(w * .5, 460), theme.accent, .16);
    playfield(g, zone, theme);
    const margin = zone.x - 16;
    if (margin >= 44) {
      const s = Math.min(margin * .8, zone.h * .42, 112);
      const left = zone.x / 2 - 6, right = w - left;
      brickOven(g, left, zone.y + zone.h * .44, s, lights, theme);
      cheese(g, left, zone.y + zone.h * .94, s * .86);
      bottles(g, right, zone.y + zone.h * .4, s * .78);
      if (theme.air === 'firefly') herbs(g, right, zone.y + zone.h * .92, s * .86);
      else candles(g, right, zone.y + zone.h * .92, s * .86, lights);
    }
  } else {
    tavern(g, w, h, theme, lights);
  }
  g.fillStyle = ramp(g.createRadialGradient(w / 2, h / 2, Math.min(w, h) * .35, w / 2, h / 2, Math.max(w, h) * .72), [[0, 'rgba(0,0,0,0)'], [1, 'rgba(6,2,0,.7)']]);
  g.fillRect(0, 0, w, h);
  return lights;
}

function flicker(g, light, now, i) {
  const wave = Math.sin(now / 130 + i * 2.1) * .5 + Math.sin(now / 71 + i) * .5;
  halo(g, light.x, light.y, light.size * (light.kind === 'fire' ? 3.1 : 4.6) + wave * 3, light.color, light.kind === 'fire' ? .42 + wave * .08 : .45 + wave * .1);
  const tongues = light.kind === 'fire' ? 5 : 1;
  for (let k = 0; k < tongues; k += 1) {
    const x = light.x + (light.kind === 'fire' ? (k - 2) * light.size * .3 : 0);
    const lick = Math.sin(now / 90 + k * 1.7 + i) * .25;
    const high = light.size * (light.kind === 'fire' ? .78 - Math.abs(k - 2) * .14 : 1.3) * (1 + lick);
    const wide = light.size * (light.kind === 'fire' ? .2 : .42);
    for (const [scale, color] of [[1, light.color], [.55, '#ffe9a0']]) {
      g.beginPath();
      g.moveTo(x - wide * scale, light.y);
      g.quadraticCurveTo(x - wide * scale, light.y - high * scale * .55, x + lick * wide * 2, light.y - high * scale);
      g.quadraticCurveTo(x + wide * scale, light.y - high * scale * .45, x + wide * scale, light.y);
      g.quadraticCurveTo(x, light.y + wide * scale * .8, x - wide * scale, light.y);
      g.fillStyle = color;
      g.fill();
    }
  }
}

// The air above the board.
export function paintAir(g, w, h, theme, lights, now) {
  lights.forEach((light, i) => flicker(g, light, now, i));
  const count = Math.round(Math.max(18, Math.min(46, w / 28)));
  for (let i = 0; i < count; i += 1) {
    const speed = 5200 + 5200 * noise(i, 9);
    const age = (now / speed + noise(i, 41)) % 1;
    const sway = Math.sin(age * TAU * (1 + noise(i, 5)) + i) * (10 + noise(i, 6) * 18);
    let x = w * noise(i, 19) + sway, y, r = 1 + noise(i, 8) * 1.6, color = theme.accent;
    let alpha = Math.sin(Math.PI * age);
    if (theme.air === 'snow') y = h * age;
    else if (theme.air === 'firefly') {
      x = w * noise(i, 19) + Math.sin(now / 2100 + i) * 38;
      y = h * noise(i, 31) + Math.cos(now / 1700 + i * 2) * 24;
      alpha = .35 + .65 * Math.abs(Math.sin(now / 760 + i * 3));
    } else if (theme.air === 'star') {
      x = w * noise(i, 19);
      y = h * noise(i, 31);
      alpha = Math.max(0, Math.sin(now / 900 + i * 5));
    } else y = h * (1.02 - age * (.5 + noise(i, 3) * .5));
    if (theme.air === 'ember') color = i % 3 ? theme.accent : '#ffe08a';
    if (theme.air === 'bubble') {
      g.globalAlpha = alpha * .45;
      g.beginPath();
      g.arc(x, y, r * 2.2, 0, TAU);
      g.strokeStyle = color;
      g.lineWidth = 1;
      g.stroke();
    } else {
      halo(g, x, y, r * 5, color, alpha * .34);
      g.globalAlpha = alpha * .85;
      round(g, x, y, r * .8, r * .8, i % 4 ? color : '#fff8e0');
    }
    g.globalAlpha = 1;
  }
}

export function paintSparks(g, burst, fraction, w, h) {
  const x = burst.x * w, y = burst.y * h, fade = 1 - fraction;
  const r = (12 + fraction * 62) * burst.size, tint = burst.tint;
  g.save();
  g.globalCompositeOperation = 'lighter';
  halo(g, x, y, r + 18, tint, fade * .7);
  if (fraction < .35) halo(g, x, y, 34 * burst.size, '#ffffff', (1 - fraction / .35) * .85);
  g.globalAlpha = fade * .8;
  g.beginPath();
  g.ellipse(x, y, r, r * .62, 0, 0, TAU);
  g.strokeStyle = tint;
  g.lineWidth = 1 + fade * 4;
  g.stroke();
  for (let i = 0; i < 26; i += 1) {
    const a = i * 2.39996, speed = 26 + 70 * noise(i, burst.seed);
    const u = x + Math.cos(a) * speed * fraction * burst.size, v = y + Math.sin(a) * speed * fraction * .8 * burst.size + fraction * fraction * 26 - (burst.kind === 'heal' || burst.kind === 'buff' ? fraction * 44 : 0);
    g.globalAlpha = fade;
    g.beginPath();
    g.moveTo(u, v);
    g.lineTo(u - Math.cos(a) * 9 * fade, v - Math.sin(a) * 9 * fade);
    g.strokeStyle = i % 4 ? tint : '#fff4ca';
    g.lineWidth = 1.4 + (i % 3);
    g.lineCap = 'round';
    g.stroke();
  }
  g.restore();
}

export function paintTrail(g, burst, progress, w, h) {
  const x0 = burst.fromX * w, y0 = burst.fromY * h, x1 = burst.x * w, y1 = burst.y * h;
  const lift = Math.min(90, Math.hypot(x1 - x0, y1 - y0) * .3);
  const at = t => [x0 + (x1 - x0) * t, y0 + (y1 - y0) * t - Math.sin(t * Math.PI) * lift];
  g.save();
  g.globalCompositeOperation = 'lighter';
  for (let i = 12; i >= 0; i -= 1) {
    const [x, y] = at(Math.max(0, progress - i * .028));
    halo(g, x, y, 20 - i * 1.2, burst.tint, .85 - i * .062);
  }
  const [x, y] = at(progress);
  halo(g, x, y, 11, '#ffffff', 1);
  g.restore();
}
