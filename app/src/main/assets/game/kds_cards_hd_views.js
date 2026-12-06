// HD-2D markup for Pizza Cards: cards in hand, cards on the table (laid out and
// picked the way MTG Arena does it), heroes, the road map and every stop on it.
// Pure string templates: kds_cards.js decides what is legal and keeps
// every data-action; this only decides how it looks. Art is painted afterwards
// into the <canvas data-art> placeholders (kds_cards_pixel.js); frames and
// buttons are pixel textures from kds_cards_pix_ui.js.
//

const esc = s => String(s == null ? '' : s).replace(/[&<>"']/g, ch => ({
  '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
}[ch]));

const art = key => `<canvas data-art="${esc(key)}" aria-hidden="true"></canvas>`;
const specAttr = spec => ` data-card="${esc(JSON.stringify(spec))}"`;
const classes = (...list) => list.flat().filter(Boolean).join(' ');
const percent = n => Math.max(0, Math.min(100, n));
const list = (name, ids) => (ids && ids.length ? ` data-${name}="${esc(ids.join(' '))}"` : '');
const kwClass = k => `hs-kw-${k.replace(/_/g, '-')}`;
const icon = name => `<i class="hs-ico hs-ico-${name}"></i>`;
// Rule text with the flame glyph drawn as the game's own pixel Heat symbol.
const withHeat = text => esc(text).replace(/🔥/g, '<i class="hs-ico hs-ico-fire hs-heat" role="img" aria-label="Heat"></i>');

// What a card on the table is doing, as the ribbon across its top.
const ROLES = {
  attacking: ['swords', 'Attack'], blocked: ['swords', 'Blocked'], unblocked: ['swords', 'Open'], blocking: ['guard', 'Block'],
};

export function unitArtKey(u) {
  if (u.sprite === 'kitten_slice') return 'card:kitten_slice';
  return u.cardId ? `card:${u.cardId}` : `foe:${u.sprite || 'rat'}`;
}

// The pixel icon each kind of stop wears on the map (kds_cards_pix_ui.js).
const STOP_ICONS = { fight: 'swords', elite: 'skull', event: 'quest', shop: 'bag', rest: 'fire', treasure: 'chest', boss: 'crown' };

export function createCardsViews(engine) {
  const { COLORS, MANA_COLORS, manaPips, KEYWORDS, ENHANCEMENTS, CARDS, STARTER_DECKS, RELICS, MAX_RELICS, MIN_DECK, ACTS, EVENTS, STOPS, STRIKES, FLOORS } = engine;
  const tone = color => COLORS[color] || COLORS.iron;
  const vars = color => { const c = tone(color); return `--c:${c.hex};--cd:${c.dark};--cg:${c.glow};`; };
  // Names the pixel textures painted in this colour (kds_cards_pix_ui.js).
  const hue = color => `hs-c-${COLORS[color] ? color : 'iron'}`;

  // --- Card faces ------------------------------------------------------------
  function face(s) {
    const kws = (s.kw || []).map(k => KEYWORDS[k] && KEYWORDS[k].label).filter(Boolean);
    const rule = s.rule ? withHeat(s.rule) : (!kws.length && s.flavor ? `<em>${esc(s.flavor)}</em>` : '');
    const text = [kws.length ? `<b>${kws.map(esc).join(', ')}</b>` : '', rule].filter(Boolean).join('<br>');
    const length = kws.join(', ').length + (s.rule || '').length;
    const seals = (s.enh || []).map(id => ENHANCEMENTS[id]
      ? `<i class="hs-seal hs-seal-${esc(id)}">${ENHANCEMENTS[id].icon}</i>` : '').join('');
    const creature = s.kind === 'creature';
    return `<span class="hs-face">
        <span class="hs-stone"></span>
        <span class="hs-window">${art(s.art)}<i class="hs-gloss"></i></span>
        <span class="hs-ribbon"><b class="${s.name.length > 12 ? 'hs-long' : ''}">${esc(s.name)}</b></span>
        <span class="hs-rarity"></span>
        <span class="hs-text${length > 38 ? ' hs-wordier' : length > 26 ? ' hs-wordy' : ''}"><span>${text}</span></span>
        <span class="hs-tribe">${esc(s.tribe)}</span>
        ${s.cost == null ? '' : `<span class="hs-cost"><b>${s.cost}</b>${s.pip ? `<i class="hs-cost-pip" aria-hidden="true"></i>` : ''}</span>`}
        ${creature ? `<span class="hs-atk"><b>${s.atk}</b></span><span class="hs-hp${s.hurt ? ' hs-hurt' : ''}"><b>${s.hp}</b></span>` : ''}
        ${s.hp != null && !creature ? `<span class="hs-hp"><b>${s.hp}</b></span>` : ''}
        ${s.loyalty != null ? `<span class="hs-loyal" title="Loyalty"><b>${s.loyalty}</b></span>` : ''}
        ${seals ? `<span class="hs-seals">${seals}</span>` : ''}
      </span>`;
  }

  // The loyalty abilities of a Walker, as the tips shown beside its big card.
  const signed = n => (n > 0 ? `+${n}` : n < 0 ? `−${-n}` : '0');
  const walkerTips = def => (def && def.loyaltyAbilities
    ? def.loyaltyAbilities.map(ab => [`${signed(ab.delta)}  ${ab.name}`, ab.rule]) : []).concat(
    def && def.passive ? [['Passive', def.rule.split(' · ')[0]]] : []);

  function cardSpec(inst, st) {
    return {
      art: `card:${st.def.id}`, name: st.def.name, color: st.def.color, kind: st.def.kind, rarity: st.def.rarity,
      cost: st.def.kind === 'mana' ? null : st.cost, pip: manaPips(st.def, st.cost), atk: st.def.kind === 'creature' ? st.atk : null, hp: st.def.kind === 'creature' ? st.hp : null, kw: st.kw,
      rule: st.def.rule || '', flavor: st.def.text, enh: inst.enhancements || [],
      tribe: st.def.kind === 'creature' ? (st.def.legendary ? 'Legendary Cat' : tone(st.def.color).name)
        : st.def.kind === 'walker' ? 'Walker' : st.def.kind === 'aura' ? 'Equip' : st.def.kind === 'curse' ? 'Curse' : st.def.kind === 'mana' ? 'Pantry'
          : st.def.kind === 'enchant' ? 'Enchantment'
            : st.kw.includes('flash') || st.def.instant ? 'Instant' : 'Sorcery',
      loyalty: st.def.walker ? st.def.loyalty : null,
      status: st.def.walker ? walkerTips(st.def) : st.def.kind === 'enchant' && st.def.ability ? [[`Ability: ${st.def.ability.name}`, st.def.rule]] : [],
    };
  }

  function priceHtml(tag) {
    if (!tag) return '';
    const coins = /^(\d+)🪙$/u.exec(tag);
    return coins ? `<span class="hs-price"><i class="hs-coin"></i>${coins[1]}</span>` : `<span class="hs-tag">${esc(tag)}</span>`;
  }

  function card(inst, st, { action = '', extraClass = '', style = '', priceTag = '', disabled = false, drops = [] } = {}) {
    const spec = cardSpec(inst, st);
    const cls = classes(
      'hs-card', `hs-kind-${spec.kind}`, `hs-${spec.rarity}`, hue(spec.color),
      (inst.enhancements || []).map(id => `hs-ed-${id}`),
      extraClass.split(/\s+/).filter(Boolean).map(name => name.replace(/^is-/, 'hs-')),
    );
    const label = `${spec.name}, ${spec.kind === 'mana' ? 'free Pantry card' : spec.cost == null ? 'unplayable' : `${spec.cost} Heat${spec.pip ? `, including ${tone(spec.color).name} mana` : ''}`}${spec.kind === 'creature' ? `, ${spec.atk} attack, ${spec.hp} health` : ''}. ${spec.flavor || spec.rule}`;
    return `<button type="button" class="${esc(cls)}" style="${vars(spec.color)}${style}" aria-label="${esc(label)}"
        ${action ? `data-action="${esc(action)}" data-uid="${esc(inst.uid)}"` : ''} ${disabled ? 'disabled' : ''}${list('drops', drops)}${specAttr(spec)}>
        ${face(spec)}${priceHtml(priceTag)}
      </button>`;
  }

  // --- Cards on the table ----------------------------------------------------
  function unit(u, o) {
    const ally = o.side === 'ally';
    const def = u.cardId && CARDS[u.cardId] && CARDS[u.cardId].name === u.name ? CARDS[u.cardId] : null;
    const color = COLORS[u.color] ? u.color : 'iron';
    const attack = o.atk == null ? u.atk : o.atk;
    const dark = !!u.dark && !!u.darkSpec;
    const hurt = !dark && u.hp < u.maxHp;
    const frozen = u.frozen > 0 && !dark;
    const sick = ally && u.sick && !frozen;
    const tapped = u.tapped && !o.role && !frozen;
    const kws = u.kw.filter(k => KEYWORDS[k]);
    const words = kws.map(k => KEYWORDS[k].label).join(', ');
    const rule = dark ? '' : def ? def.rule || '' : '';
    const tribe = dark ? 'Dark Walker' : !ally ? 'Foe' : def ? (def.walker ? 'Walker' : def.legendary ? 'Legend' : tone(color).name) : 'Token';
    const rarity = def ? def.rarity : 'common';
    const grown = ally ? !!def && attack > def.atk : false;
    const tough = !!def && u.maxHp > def.hp;
    // (a dark Walker's Loyalty rides in the same place as a cat's health)
    const darkText = dark ? `<b>+1</b> ${esc(u.darkSpec.plus.rule)}<br><b>−${u.darkSpec.ult.cost}</b> ${esc(u.darkSpec.ult.rule)}` : '';
    const text = dark ? darkText : [words ? `<b>${esc(words)}</b>` : '', rule ? withHeat(rule) : !words && def ? `<em>${esc(def.text)}</em>` : ''].filter(Boolean).join('<br>');
    const status = dark ? [[`+1  ${u.darkSpec.plus.name}`, u.darkSpec.plus.rule], [`−${u.darkSpec.ult.cost}  ${u.darkSpec.ult.name}`, u.darkSpec.ult.rule], ['Dark Walker', `Loyalty ${u.hp}. At ${u.darkSpec.ult.cost} it unleashes its ultimate. It cannot block or attack: send cats at it, or burn it down`]] : [];
    if (frozen) status.push(['Frozen', 'Cannot attack or block this turn']);
    else if (sick) status.push(['Just arrived', 'Can block now, attacks from your next turn']);
    else if (tapped) status.push(['Tapped', 'Has acted: cannot block until it untaps']);
    if (hurt) status.push(['Damaged', `${u.maxHp - u.hp} damage on it`]);
    if (o.doomed) status.push(['Will die', 'Combat as it stands destroys this creature']);
    const cls = classes(
      'hs-unit', ally ? 'hs-friend' : 'hs-foe', hue(color), `hs-${rarity}`,
      u.kw.includes('defender') && 'hs-guard', o.canAtk && 'hs-ready', (o.canBuff || o.highlight) && 'hs-target',
      o.canBlk && 'hs-blocker', o.isSel && 'hs-selected', o.isDeclared && 'hs-declared', o.illegal && 'hs-illegal',
      o.role && `hs-role-${o.role}`, (o.role === 'blocked' || o.role === 'unblocked' || o.role === 'blocking') && 'hs-engaged',
      o.inc && 'hs-incoming', o.pair && `hs-pair-${(o.pair - 1) % 5 + 1}`, o.marked && 'hs-marked', o.doomed && 'hs-doomed',
      tapped && 'hs-tapped', frozen && 'hs-frozen', sick && 'hs-sick', hurt && 'hs-wounded',
      o.isNew && 'hs-slam', dark && 'hs-dark', o.hunters > 0 && 'hs-hunted', (u.enhancements || []).map(id => `hs-ed-${id}`),
    );
    const spec = {
      art: unitArtKey(u), name: u.name, color, kind: 'creature', rarity,
      cost: def ? def.cost : null, atk: attack, hp: u.hp, hurt, kw: u.kw, rule,
      flavor: def ? def.text : '', enh: u.enhancements || [], tribe, status,
      loyalty: dark ? u.hp : null,
    };
    const seals = (u.enhancements || []).map(id => ENHANCEMENTS[id] ? `<i class="hs-seal hs-seal-${esc(id)}">${ENHANCEMENTS[id].icon}</i>` : '').join('');
    const [roleIcon, roleName] = ROLES[o.role] || [];
    const label = [dark ? `${u.name}, dark Walker, ${u.hp} Loyalty, ultimate at ${u.darkSpec.ult.cost}` : `${u.name}, ${attack} attack, ${u.hp} health`, words, rule, roleName, ...status.map(([head]) => head),
      o.canAtk && !o.isDeclared ? 'Can attack' : '', o.canBlk ? 'Can block' : ''].filter(Boolean).join('. ');
    return `<button type="button" class="${esc(cls)}" style="${vars(color)}" aria-label="${esc(label)}"
        ${o.isSel || o.isDeclared || o.marked ? 'aria-pressed="true"' : ''}
        data-action="${ally ? 'tap-ally-unit' : 'tap-enemy-unit'}" data-uid="${esc(u.uid)}"${list('links', o.links)}${list('drops', o.drops)}${specAttr(spec)}>
        <span class="hs-face">
          <span class="hs-frame"></span>
          <span class="hs-nm"><b class="${u.name.length > 12 ? 'hs-long' : ''}">${esc(u.name)}</b>${def ? `<i class="hs-pip">${def.cost}</i>` : ''}</span>
          <span class="hs-art">${art(spec.art)}<i class="hs-gloss"></i></span>
          ${kws.length ? `<span class="hs-kws">${kws.slice(0, 4).map(k => `<i class="${kwClass(k)}" title="${esc(KEYWORDS[k].label)}"></i>`).join('')}</span>` : ''}
          <span class="hs-ut${words.length + rule.length > 28 ? ' hs-wordy' : ''}"><span>${text}</span></span>
          <span class="hs-type"><i class="hs-jewel"></i>${esc(tribe)}</span>
          ${dark ? `<span class="hs-pt hs-pt-dark" title="Loyalty / ultimate"><b class="hs-pt-h">${u.hp}</b><i>/</i><b class="hs-pt-a">${u.darkSpec.ult.cost}</b></span>` : `<span class="hs-pt"><b class="hs-pt-a${grown ? ' hs-up' : ''}">${attack}</b><i>/</i><b class="hs-pt-h${hurt ? ' hs-hurt' : tough ? ' hs-up' : ''}">${u.hp}</b></span>`}
          ${seals ? `<span class="hs-seals">${seals}</span>` : ''}
          ${hurt ? `<span class="hs-wound">-${u.maxHp - u.hp}</span>` : ''}
          ${sick ? '<span class="hs-zzz"><i>z</i><i>z</i><i>z</i></span>' : ''}
          ${frozen ? '<span class="hs-state">Frozen</span>' : tapped ? '<span class="hs-state">Tapped</span>' : ''}
          ${o.doomed ? `<span class="hs-fate">${icon('skull')}<b>Dies</b></span>` : ''}
          ${o.role ? `<span class="hs-flag">${icon(roleIcon)}<b>${roleName}</b></span>` : ''}
          ${o.pair ? `<span class="hs-pair">${o.pair}</span>` : ''}
          ${o.aimsAt ? `<span class="hs-aims">→ ${esc(o.aimsAt)}</span>` : o.hunters > 0 ? `<span class="hs-aims hs-aims-you">⚔ ${o.hunters}</span>` : ''}
          ${o.ability ? abilityChip(u, o.ability) : ''}
          <span class="hs-mark"></span>
        </span>
      </button>`;
  }

  // A Walker on the table: a card of its own with Loyalty on a gold shield and one small button per
  // loyalty ability. It is not a creature: the Boss's minions may attack it, and it never attacks.
  function walker(w, o) {
    const def = CARDS[w.cardId];
    const color = COLORS[w.color] ? w.color : 'iron';
    const status = walkerTips(def);
    if (o.aimed) status.push(['Under attack', o.threat > 0 ? `${o.threat} damage is aimed at its Loyalty. Block to protect it` : 'Blocked']);
    const cls = classes('hs-unit', 'hs-friend', 'hs-walker', hue(color), `hs-${def.rarity}`, o.aimed && 'hs-incoming', o.isNew && 'hs-slam');
    const spec = { art: `card:${w.cardId}`, name: w.name, color, kind: 'walker', rarity: def.rarity, cost: def.cost, kw: [], rule: def.rule, flavor: def.text, enh: [], tribe: 'Walker', status, loyalty: w.loyalty };
    const label = `${w.name}, Walker, ${w.loyalty} Loyalty. ${def.rule}`;
    const rule = def.rule || '';
    return `<button type="button" class="${esc(cls)}" style="${vars(color)}" aria-label="${esc(label)}" data-action="tap-walker" data-uid="${esc(w.uid)}"${specAttr(spec)}>
        <span class="hs-face">
          <span class="hs-frame"></span>
          <span class="hs-nm"><b class="${w.name.length > 12 ? 'hs-long' : ''}">${esc(w.name)}</b><i class="hs-pip">${def.cost}</i></span>
          <span class="hs-art">${art(spec.art)}<i class="hs-gloss"></i></span>
          <span class="hs-ut${rule.length > 28 ? ' hs-wordy' : ''}"><span>${withHeat(rule)}</span></span>
          <span class="hs-type"><i class="hs-jewel"></i>Walker</span>
          <span class="hs-loyal hs-loyal-main" title="Loyalty"><b>${w.loyalty}</b></span>
          ${o.aimed ? `<span class="hs-flag">${icon('swords')}<b>${o.threat > 0 ? `−${o.threat}` : 'Blocked'}</b></span>` : ''}
          ${o.loyalty ? loyaltyStrip(w, o.loyalty) : ''}
          <span class="hs-mark"></span>
        </span>
      </button>`;
  }

  // Tap a Walker and this sheet opens over the table: what it does, and one big button per
  // ability. It stays until dismissed or an ability is used.
  function walkerSheet(w, info) {
    const def = CARDS[w.cardId];
    const color = COLORS[w.color] ? w.color : 'iron';
    const passive = def.passive ? `<p class="hs-ws-passive"><b>Passive</b> ${esc(def.rule.split(' · ')[0])}</p>` : '';
    const rows = info.abs.map(ab => `<button type="button" class="hs-ws-ab${ab.usable ? ' hs-usable' : ''}" data-action="loyalty" data-uid="${esc(w.uid)}" data-idx="${ab.idx}">
        <b class="hs-ws-d ${ab.delta > 0 ? 'hs-plus' : ab.delta < 0 ? 'hs-minus' : ''}">${signed(ab.delta)}</b>
        <span><strong>${esc(ab.name)}</strong><em>${esc(ab.rule)}</em>${ab.usable ? '' : `<small>${esc(ab.why)}</small>`}</span>
      </button>`).join('');
    return `<div class="hs-wsheet-wrap" data-action="close-walker">
      <div class="hs-wsheet" style="${vars(color)}" role="dialog" aria-label="${esc(w.name)}" data-action="keep-walker">
        <div class="hs-ws-head"><b>${esc(w.name)}</b><span class="hs-ws-loy" title="Loyalty">${w.loyalty}</span><button type="button" class="hs-ws-x" data-action="close-walker" aria-label="Close">✕</button></div>
        <p class="hs-ws-text">${esc(def.text.split(' Loyalty ')[0])}</p>${passive}
        <div class="hs-ws-abs">${rows}</div>
      </div>
    </div>`;
  }

  // The ability on a cat's card: a button of its own, so a tap uses it rather than
  // sending the cat to attack. Greyed when it cannot be used just now (and why).
  function abilityChip(u, ab) {
    const cost = ab.cost ? `<b>${ab.cost}</b>${icon('fire')}` : '';
    const label = `${ab.name}${ab.cost ? `, ${ab.cost} Heat` : ''}${ab.tap ? ', tap' : ''}${ab.usable ? '' : `. ${ab.why}`}`;
    return `<span class="hs-act${ab.usable ? ' hs-usable' : ''}${ab.picked ? ' hs-picked' : ''}${ab.mana ? ' hs-mana-act' : ''}" role="button" data-action="activate" data-uid="${esc(u.uid)}"
        aria-label="${esc(label)}" title="${esc(`${ab.rule}${ab.usable ? '' : ` (${ab.why})`}`)}">${ab.tap ? '<i class="hs-tapmark"></i>' : ''}${cost}<em>${esc(ab.name)}</em></span>`;
  }

  // A Walker's loyalty abilities: one small button each (+ gains Loyalty, - spends it),
  // so a tap uses it rather than sending the cat to attack.
  function loyaltyStrip(u, info) {
    const buttons = info.abs.map(ab => {
      const label = `${ab.name}, ${signed(ab.delta)} loyalty. ${ab.rule}${ab.usable ? '' : ` (${ab.why})`}`;
      return `<span class="hs-loy-b ${ab.delta > 0 ? 'hs-plus' : ab.delta < 0 ? 'hs-minus' : 'hs-zero'}${ab.usable ? ' hs-usable' : ''}${ab.picked ? ' hs-picked' : ''}" role="button"
          data-action="loyalty" data-uid="${esc(u.uid)}" data-idx="${ab.idx}" aria-label="${esc(label)}" title="${esc(label)}"><b>${signed(ab.delta)}</b></span>`;
    }).join('');
    return `<span class="hs-loy" style="--ln:${info.abs.length}">${buttons}</span>`;
  }

  // Narrow screens: every ability in reach as a big button of its own (the tiny ones on the
  // cards are hidden there). Same data-actions as the small buttons.
  function actionBar(actions, hasEnchants) {
    if (!actions || !actions.length) return '';
    let last = null;
    const buttons = actions.map(a => {
      const who = a.uid === last ? '' : `<em class="hs-ab-who">${esc(a.who)}</em>`;
      last = a.uid;
      const head = a.kind === 'loyalty'
        ? `<b class="hs-ab-d ${a.delta > 0 ? 'hs-plus' : a.delta < 0 ? 'hs-minus' : ''}">${signed(a.delta)}</b>`
        : `${a.tap ? '<i class="hs-tapmark"></i>' : ''}${a.cost ? `<b>${a.cost}</b>${icon('fire')}` : ''}${a.counters ? `<b>${a.counters}●</b>` : ''}`;
      const label = `${a.who}: ${a.name}${a.usable ? '' : ` (${a.why})`}`;
      const btn = `<button type="button" class="hs-ab${a.usable ? ' hs-usable' : ''}${a.picked ? ' hs-picked' : ''}" data-action="${a.kind === 'loyalty' ? 'loyalty' : 'activate'}" data-uid="${esc(a.uid)}"${a.kind === 'loyalty' ? ` data-idx="${a.idx}"` : ''}
          aria-label="${esc(label)}" title="${esc(label)}">${head}${esc(a.name)}</button>`;
      return who + btn;
    }).join('');
    return `<div class="hs-actbar${hasEnchants ? ' hs-clear-ench' : ''}">${buttons}</div>`;
  }

  // The Enchantments on the table: small tiles down the side of your row of cats.
  function enchantShelf(list) {
    if (!list || !list.length) return '';
    const tiles = list.map(e => {
      const spec = {
        art: `card:${e.cardId}`, name: e.name, color: e.color, kind: 'enchant', rarity: e.rarity, cost: e.cost, kw: [], rule: e.rule, flavor: e.text,
        enh: [], tribe: 'Enchantment', status: e.ability ? [[`Ability: ${e.ability.name}`, e.rule]] : [],
      };
      const ab = e.ability;
      const label = `${e.name}. ${e.rule}${ab ? `. ${ab.name}${ab.usable ? '' : ` (${ab.why})`}` : ''}`;
      return `<${ab ? 'button type="button"' : 'span'} class="${classes('hs-ench-tile', hue(e.color), `hs-${e.rarity}`, ab && 'hs-has-act', ab && ab.usable && 'hs-usable', ab && ab.picked && 'hs-picked')}"
          style="${vars(e.color)}" aria-label="${esc(label)}" ${ab ? `data-action="activate" data-uid="${esc(e.uid)}"` : ''}${specAttr(spec)}>
          <span class="hs-ench-art">${art(spec.art)}</span>
          ${e.counters ? `<b class="hs-ench-ct">${e.counters}</b>` : ''}
          ${ab ? `<em class="hs-ench-act">${ab.cost ? `${ab.cost}${icon('fire')}` : ''}${ab.counters ? `${ab.counters}●` : ''}${ab.cost || ab.counters ? '' : '▶'}</em>` : ''}
        </${ab ? 'button' : 'span'}>`;
    }).join('');
    return `<div class="hs-ench" aria-label="Enchantments">${tiles}</div>`;
  }

  // --- Relics and dialogs ------------------------------------------
  const refundFor = relic => Math.max(2, Math.floor(relic.cost / 2));
  const relicSpec = relic => specAttr({ relic: true, icon: relic.icon, name: relic.name, rule: relic.desc });

  function relics(run) {
    const sellable = run.phase === 'shop' || run.phase === 'reward';
    const slots = [];
    // Five pockets to start with; more appear as the collection grows.
    for (let i = 0; i < Math.min(MAX_RELICS, Math.max(5, run.relics.length)); i += 1) {
      const relic = RELICS[run.relics[i]];
      if (!relic) {
        slots.push('<span class="hs-relic hs-empty" title="Empty Chef Joker slot"></span>');
        continue;
      }
      slots.push(`<span class="hs-relic hs-${esc(relic.rarity)}"${relicSpec(relic)}>
          <span class="hs-relic-icon">${relic.icon}</span>
          ${sellable ? `<button type="button" class="hs-sell" data-action="sell-relic" data-id="${esc(relic.id)}" aria-label="Sell ${esc(relic.name)} for ${refundFor(relic)} coins">+${refundFor(relic)}<i class="hs-coin"></i></button>` : ''}
        </span>`);
    }
    return `<div class="hs-relics${run.relics.length > 5 ? ' hs-many' : ''}">${slots.join('')}</div>`;
  }


  function dialog(heading, inner, closable = true, closeLabel = 'Close') {
    return `<div class="hs-overlay">
        <div class="hs-dialog" role="dialog" aria-label="${esc(heading)}">
          <div class="hs-dialog-bar"><h3>${esc(heading)}</h3>
            ${closable ? `<button type="button" class="hs-btn" data-action="close-modal">✕ ${esc(closeLabel)}</button>` : ''}</div>
          ${inner}
        </div>
      </div>`;
  }

  const deckModal = (heading, cardsHtml, closeLabel) => dialog(heading, `<div class="hs-gallery">${cardsHtml}</div>`, true, closeLabel);

  // --- Shared pieces of the screens between fights ---------------------------
  const heading = (words, extra = '') => `<h2 class="hs-heading ${extra}"><span>${esc(words)}</span></h2>`;
  const proceed = (label, extra = 'hs-hot') => `<button type="button" class="hs-turn hs-go ${extra}" data-action="leave-stop"><span>${esc(label)}</span></button>`;
  const toastHtml = toast => (toast ? `<div class="hs-toast" role="status">${esc(toast)}</div>` : '');
  const wallet = (run, note = '') => `<div class="hs-wallet" title="Dough Coins"><i class="hs-coin"></i><b>${run.coins}</b>${note ? `<small>${note}</small>` : ''}</div>`;
  const vitals = run => `<span class="hs-life" title="Chef health"><b>❤️ ${run.playerHp}</b><i>/ ${run.playerMaxHp}</i><span class="hs-life-bar"><i style="width:${percent((100 * run.playerHp) / run.playerMaxHp)}%"></i></span></span>`;

  function hud(run) {
    return `<div class="hs-hud">
        ${relics(run)}
        ${wallet(run)}
        <div class="hs-hud-side">
          ${vitals(run)}
          <button type="button" class="hs-btn" data-action="toggle-deck">Deck (${run.deck.length})</button>
          <button type="button" class="hs-restart" data-action="abandon-run" title="Start a new run" aria-label="Start a new run">↺</button>
        </div>
      </div>`;
  }

  // A choice laid out as a plaque: what it is, and exactly what it does.
  const option = (action, label, detail, { id = '', off = false, icon: glyph = '' } = {}) => `
      <button type="button" class="hs-option" data-action="${action}"${id ? ` data-id="${esc(id)}"` : ''} ${off ? 'disabled' : ''}>
        ${glyph ? icon(glyph) : ''}<b>${esc(label)}</b><span>${esc(detail)}</span>
      </button>`;

  const relicPlaque = (id, extra = '') => {
    const relic = RELICS[id];
    return `<span class="hs-prize hs-${esc(relic.rarity)} ${extra}">
        <span class="hs-relic hs-${esc(relic.rarity)}"><span class="hs-relic-icon">${relic.icon}</span></span>
        <span class="hs-ware-text"><b>${esc(relic.name)}</b><span>${esc(relic.desc)}</span></span>
      </span>`;
  };

  // --- The road --------------------------------------------------------------
  // Positions on the map as percentages. A wide table walks left to right (wx,
  // wy); a phone walks top to bottom (tx, ty). Stops sit a little off their grid
  // so the roads look hand drawn, the same way every time.
  function place(node) {
    let seed = 0;
    for (const ch of node.id) seed = (seed * 31 + ch.charCodeAt(0)) % 9973;
    const jitter = node.type === 'boss' ? [0, 0] : [((seed % 7) - 3) * .045, ((Math.floor(seed / 7) % 7) - 3) * .05];
    const along = ((node.floor + .5 + jitter[0]) * 100) / (FLOORS + 1);
    const across = ((node.lane + .5 + jitter[1]) * 100) / engine.LANES;
    return { wx: along, wy: across, tx: across, ty: along };
  }
  const pct = n => `${n.toFixed(2)}%`;

  function map(m) {
    const { run, open } = m;
    const act = ACTS[run.actIndex];
    const nodes = run.map.nodes.concat(run.map.boss);
    const byId = new Map(nodes.map(n => [n.id, n]));
    const walked = new Set(run.path);
    // Everything that can still be reached from where the chef stands.
    const ahead = new Set();
    const queue = open.slice();
    while (queue.length) {
      const id = queue.pop();
      if (ahead.has(id)) continue;
      ahead.add(id);
      queue.push(...byId.get(id).next);
    }
    const state = id => (id === run.nodeId ? 'here' : open.includes(id) ? 'open' : walked.has(id) ? 'visited' : ahead.has(id) ? 'ahead' : 'closed');
    const roads = [];
    for (const from of nodes) {
      for (const to of from.next) {
        const i = run.path.indexOf(from.id);
        const kind = i >= 0 && run.path[i + 1] === to ? 'walked'
          : from.id === run.nodeId && open.includes(to) ? 'open'
            : ahead.has(to) && (ahead.has(from.id) || from.id === run.nodeId) ? 'idle' : 'lost';
        roads.push({ a: place(from), b: place(byId.get(to)), kind });
      }
    }
    const order = { lost: 0, idle: 1, walked: 2, open: 3 };
    roads.sort((x, y) => order[x.kind] - order[y.kind]);
    const lines = (x, y) => `<svg class="hs-roads hs-roads-${x === 'wx' ? 'wide' : 'tall'}" aria-hidden="true">${roads.map(r => {
      const at = `x1="${pct(r.a[x])}" y1="${pct(r.a[y])}" x2="${pct(r.b[x])}" y2="${pct(r.b[y])}"`;
      return `<line class="hs-road-edge hs-road-${r.kind}" ${at}/><line class="hs-road hs-road-${r.kind}" ${at}/>`;
    }).join('')}</svg>`;
    const stops = nodes.map(node => {
      const info = STOPS[node.type];
      const where = state(node.id);
      const at = place(node);
      const boss = node.type === 'boss';
      const name = boss ? `${act.boss.name}, ${act.boss.shop}` : info.name;
      const note = { here: 'You are here', open: 'Travel here', visited: 'Visited', ahead: 'Further on', closed: 'No road from here' }[where];
      return `<button type="button" class="hs-node hs-stop-${node.type} hs-${where}" data-action="travel" data-id="${esc(node.id)}"
          style="--wx:${pct(at.wx)};--wy:${pct(at.wy)};--tx:${pct(at.tx)};--ty:${pct(at.ty)}"
          title="${esc(`${name}: ${info.tip}`)}" aria-label="${esc(`${name}. ${note}. ${info.tip}`)}" aria-disabled="${where !== 'open'}">
          <span class="hs-node-face">${boss ? art(`foe:${act.boss.sprite}`) : icon(STOP_ICONS[node.type])}</span>
          ${where === 'here' ? '<span class="hs-you">You</span>' : ''}
        </button>`;
    }).join('');
    const legend = ['fight', 'elite', 'event', 'shop', 'rest', 'treasure']
      .map(type => `<span title="${esc(STOPS[type].tip)}">${icon(STOP_ICONS[type])}${esc(STOPS[type].name)}</span>`).join('');
    const bossSpec = { art: `foe:${act.boss.sprite}`, name: act.boss.name, color: 'marinara', kind: 'boss', rarity: 'rare', cost: null, hp: null, kw: [], rule: act.boss.passive, flavor: act.boss.shop, enh: [], tribe: 'Rival' };
    return `<div class="hs-table hs-map">
        ${hud(run)}
        <div class="hs-act">
          ${heading(`Act ${run.actIndex + 1} · ${act.name}`)}
          <p>${esc(act.blurb)}</p>
          <button type="button" class="hs-rival"${specAttr(bossSpec)}>👑 At the end of the road: <b>${esc(act.boss.name)}</b> of ${esc(act.boss.shop)}</button>
        </div>
        ${toastHtml(m.toast)}
        <div class="hs-map-board" data-here="${esc(`${run.actIndex}:${run.path.length}`)}">
          ${lines('wx', 'wy')}${lines('tx', 'ty')}
          ${stops}
        </div>
        <div class="hs-legend">${legend}</div>
        ${m.modal}
      </div>`;
  }

  // --- Spoils ----------------------------------------------------------------
  function reward(m) {
    const { run } = m;
    const r = run.reward;
    const boss = r.kind === 'boss';
    const relicPick = !boss || !r.relicChoices.length ? '' : `
        <h3 class="hs-sub">${r.relicTaken ? 'Chef Joker claimed' : 'Choose a Chef Joker'}</h3>
        <div class="hs-wares hs-choose">${r.relicChoices.map(id => {
          const taken = r.relicTaken === id;
          return `<button type="button" class="hs-pickrelic${taken ? ' hs-taken' : ''}" data-action="reward-relic" data-id="${esc(id)}" ${r.relicTaken ? 'disabled' : ''}>${relicPlaque(id)}</button>`;
        }).join('')}</div>`;
    const found = r.relic ? `<h3 class="hs-sub">The elite dropped a Chef Joker</h3>${relicPlaque(r.relic, 'hs-found')}` : '';
    const next = boss ? `Travel to Act ${run.actIndex + 2}` : r.cardTaken ? 'Back to the map' : 'Skip';
    return `<div class="hs-table hs-screen hs-reward">
        ${hud(run)}
        ${heading(boss ? 'Pizzeria Conquered!' : 'Victory!')}
        <div class="hs-chips">
          <span>${esc(r.foeName)} defeated</span><span>+${r.coins} 🪙${r.interest ? ` (${r.interest} interest)` : ''}</span>
          ${r.healed ? `<span>+${r.healed} ❤️</span>` : ''}${boss ? '<span>Max ❤️ up</span>' : ''}${r.relicCoins ? `<span>+${r.relicCoins} 🪙 (Joker tray full)</span>` : ''}
        </div>
        ${found}${relicPick}
        ${toastHtml(m.toast)}
        <h3 class="hs-sub">${r.cardTaken ? 'Added to your deck' : 'Add a card to your deck'}</h3>
        <div class="hs-singles hs-spoils">${m.cardsHtml}</div>
        ${proceed(next, boss || r.cardTaken ? 'hs-hot' : '')}
        ${m.modal}
      </div>`;
  }

  // --- Break room ------------------------------------------------------------
  function rest(m) {
    const { run } = m;
    const r = run.rest;
    const season = ENHANCEMENTS[r.seasoning];
    const nap = Math.min(run.playerMaxHp - run.playerHp, Math.ceil(run.playerMaxHp * engine.REST_HEAL));
    const body = r.done
      ? `<p class="hs-tale">${esc(r.result)}</p>${proceed('Back to work')}`
      : `<p class="hs-tale">The kettle is on. There is time for one thing before the next rush.</p>
         <div class="hs-options">
           ${option('rest-nap', 'Take a nap', nap ? `Heal ${nap} ❤️` : 'You are already at full health', { icon: 'fire' })}
           ${option('rest-season', 'Season a card', `${season.name}: ${season.desc}`, { icon: 'quest' })}
           ${option('rest-toss', 'Throw one out', run.deck.length > MIN_DECK ? 'Remove a card from your deck' : 'Your deck is already thin', { icon: 'skull', off: run.deck.length <= MIN_DECK })}
         </div>
         <button type="button" class="hs-btn hs-pass" data-action="leave-stop">Just move on</button>`;
    return `<div class="hs-table hs-screen hs-rest">
        ${hud(run)}
        ${heading('The Break Room')}
        <span class="hs-emblem">${art('hero:chef')}<i class="hs-gloss"></i></span>
        ${toastHtml(m.toast)}
        ${body}
        ${m.modal}
      </div>`;
  }

  // --- Mystery orders --------------------------------------------------------
  function event(m) {
    const { run } = m;
    const found = EVENTS.find(e => e.id === run.event.id) || EVENTS[0];
    const result = run.event.result;
    const body = result
      ? `<p class="hs-tale ${result.won === true ? 'hs-lucky' : result.won === false ? 'hs-unlucky' : ''}">${esc(result.text)}</p>
         ${result.gains.length ? `<div class="hs-chips">${result.gains.map(g => `<span>${esc(g)}</span>`).join('')}</div>` : ''}
         ${proceed('Back to the map')}`
      : `<p class="hs-tale">${esc(found.text)}</p>
         <div class="hs-options">${found.choices.map(c => option('event-choice', c.label, c.cost > run.coins ? `${c.detail} (need ${c.cost} 🪙)` : c.detail, { id: c.id, off: c.cost > run.coins })).join('')}</div>`;
    return `<div class="hs-table hs-screen hs-event">
        ${hud(run)}
        ${heading(found.title)}
        <span class="hs-emblem">${art(found.art)}<i class="hs-gloss"></i></span>
        ${toastHtml(m.toast)}
        ${body}
        ${m.modal}
      </div>`;
  }

  // --- The walk-in fridge ------------------------------------------------------
  function treasure(m) {
    const { run } = m;
    const t = run.treasure;
    return `<div class="hs-table hs-screen hs-treasure">
        ${hud(run)}
        ${heading('The Walk-in Fridge')}
        <span class="hs-hoard">${icon('chest')}</span>
        <p class="hs-tale">${t.relic ? 'Behind the dough trays, something glitters.' : 'Your Joker tray is full, so you take the petty cash instead.'}</p>
        ${t.relic ? relicPlaque(t.relic, 'hs-found') : `<div class="hs-chips"><span>+${t.coins} 🪙</span></div>`}
        ${toastHtml(m.toast)}
        ${proceed('Back to the map')}
        ${m.modal}
      </div>`;
  }

  // --- Title -----------------------------------------------------------------
  function title(pausedAtMap, customDecks = []) {
    if (pausedAtMap) {
      return `<div class="hs-table hs-title hs-resume">
        <h2 class="hs-heading"><span>Magic Pizza Cats</span></h2>
        <button type="button" class="hs-turn hs-hot" data-action="resume-run"><span>Resume Run</span></button>
      </div>`;
    }
    const decks = [...STARTER_DECKS, ...customDecks].map(d => `
      <button type="button" class="hs-deck ${hue(d.colors[0])}" data-action="start-run" data-starter="${esc(d.id)}" style="${vars(d.colors[0])}">
        <span class="hs-box">
          <span class="hs-fan">${d.preview.map((id, i) => `<span class="hs-fan-card hs-fan-${i} ${hue(CARDS[id] && CARDS[id].color)}" style="${vars(CARDS[id] ? CARDS[id].color : 'iron')}">${art(`card:${id}`)}</span>`).join('')}</span>
          <span class="hs-deck-name">${esc(d.name)}</span>
          <span class="hs-orbs">${d.colors.map(c => `<i class="${hue(c)}" title="${esc(tone(c).name)}">${tone(c).icon}</i>`).join('')}</span>
          ${d.desc ? `<span class="hs-deck-desc">${esc(d.desc)}</span>` : ''}
          <span class="hs-play">Play</span>
        </span>
      </button>`).join('');
    return `<div class="hs-table hs-title">
        <h2 class="hs-heading"><span>Magic Pizza Cats</span></h2>
        <div class="hs-decks">${decks}</div>
      </div>`;
  }

  // --- Combat ----------------------------------------------------------------
  // What should be joined to what: drawn as targeting arrows after mounting.
  // A declared block points from the blocker to the attacker it stops, and each
  // clash keeps the number (and colour) its two cards wear.
  function arrowsFor({ c, inBlock, inReact, inBoss, declared, selectedHandUid, aimUid, selectedBlockerUid, selectedIncomingUid }) {
    const arrows = [];
    let clash = 0;
    if (inReact) {
      for (const p of c.attackPairings || []) {
        if (p.blockerUid) arrows.push({ from: p.attackerUid, to: p.blockerUid, kind: 'clash', pair: ++clash });
        else arrows.push({ from: p.attackerUid, to: p.targetUid || 'boss', kind: 'attack' });
      }
    } else if (inBlock || (inBoss && (c.incomingAttackers || []).length)) {
      for (const e of c.incomingAttackers || []) {
        if (e.blockerUid) arrows.push({ from: e.blockerUid, to: e.attackerUid, kind: 'block', pair: ++clash });
        else arrows.push({ from: e.attackerUid, to: e.walkerUid || 'chef', kind: 'threat' });
      }
    } else {
      for (const uid of declared) arrows.push({ from: uid, to: (c.declaredTargets || {})[uid] || 'boss', kind: 'attack' });
    }
    if (selectedHandUid || aimUid) arrows.push({ from: selectedHandUid || aimUid, to: 'pointer', kind: 'aim' });
    if (inBlock && selectedBlockerUid) arrows.push({ from: selectedBlockerUid, to: 'pointer', kind: 'aim' });
    if (inBlock && selectedIncomingUid) arrows.push({ from: selectedIncomingUid, to: 'pointer', kind: 'aim' });
    return arrows;
  }

  // One big button says what happens next; the small ones only change the picks.
  function actionsHtml(m) {
    const button = (action, label, extra = '') => `<button type="button" class="hs-btn ${extra}" data-action="${action}">${label}</button>`;
    const big = (action, label, extra = '') => `<button type="button" class="hs-turn ${extra}" data-action="${action}"><span>${label}</span></button>`;
    const stack = (...items) => `<span class="hs-secondary">${items.join('')}</span>`;
    if (m.inBoss) return stack() + big('pass-priority', m.c.stack.length ? 'Let it resolve' : 'Pass priority', 'hs-hot');
    if (m.inReact) return stack() + big('resolve-attack', 'Deal Damage', 'hs-hot');
    if (m.inBlock) {
      return stack(button('auto-block', 'Suggest'), m.blocks ? button('clear-blocks', 'Clear') : '')
        + big('confirm-blocks', m.blocks ? `Block (${m.blocks})` : 'No Blocks', 'hs-hot');
    }
    const picked = m.declared.length;
    return stack(
      m.canMulligan ? button('mulligan', 'Redraw') : '',
      m.hasReadyAttackers && !m.allDeclared ? button('attack-all', 'All Attack') : '',
      picked ? button('clear-attackers', 'Cancel') : '',
    ) + (picked ? big('commit-attack', `Attack (${picked})`, 'hs-hot') : big('end-turn', 'End Turn', m.idle ? 'hs-done' : ''));
  }

  // What the combat as it stands would do to a hero.
  function omen(damage, heal, fatal, note) {
    if (!damage && !heal && !fatal) return '';
    return `<span class="hs-omen${damage || fatal ? '' : ' hs-mend'}"><b>${fatal ? 'Lethal' : damage ? `-${damage}` : `+${heal}`}</b>${note ? `<small>${note}</small>` : ''}</span>`;
  }

  function combat(m) {
    const { run, c } = m;
    const sprite = c.bossSprite || c.bossId;
    // One crystal per point of maximum Heat; a mana cat can lift what is on hand above it.
    const pools = MANA_COLORS.flatMap(color => Array(c.mana?.[color] || 0).fill(color));
    if (c.mana?.wild) pools.unshift(...Array(c.mana.wild).fill('wild'));
    const crystals = Array.from({ length: Math.max(c.maxHeat, c.heat) }, (_, index) => {
      const color = pools[index];
      const manaClass = color === 'wild' ? ' hs-mana-wild' : color ? ' hs-mana-colored' : '';
      const style = color && color !== 'wild' ? ' style="--mana-color:' + tone(color).hex + '" title="' + tone(color).name + '"' : '';
      return '<i class="hs-crystal' + (index < c.heat ? ' hs-full' : '') + manaClass + (index >= c.maxHeat ? ' hs-over' : '') + '"' + style + '></i>';
    }).join('');
    const stackHtml = m.inBoss ? `<div class="hs-stack" aria-live="polite"><b class="hs-stack-head">${c.stack.length ? 'On the stack' : 'Priority'}</b>${
      c.stack.length ? c.stack.slice().reverse().map(item => `<span class="hs-stack-item"><i>${esc(c.bossName)}</i><b>${esc(item.name)}</b><small>${esc(item.text)}</small></span>`).join('') : `<span class="hs-stack-item"><small>${esc(engine.STOP_TEXT[c.stop] || 'Your turn to respond')}</small></span>`}</div>` : '';
    const stopLabel = { all: 'All', key: 'Key', off: 'Off' }[m.stopMode] || 'All';
    const bossSpec = { art: `foe:${sprite}`, name: c.bossName, color: 'marinara', kind: 'boss', rarity: 'rare', cost: null, hp: c.bossHp, kw: [], rule: c.bossPassive, flavor: '', enh: [], tribe: c.bossTag || 'Boss' };
    const aim = m.bossTargetable ? `<span class="hs-aim">${m.handCard ? '🎯 Hit the boss' : `⚔️ Attack (${m.declared.length})`}</span>` : '';
    const f = m.forecast;
    const bossOmen = f ? omen(f.bossDamage, f.bossHeal, f.lethal, m.declared.length && !m.inReact && !m.inBlock ? 'if open' : '') : '';
    const chefOmen = f ? omen(f.playerDamage, f.playerHeal, f.fatal, '') : '';
    return `<div class="hs-table hs-combat hs-fight-${esc(c.kind)}${c.phase2 ? ' hs-phase2' : ''}${m.inBlock ? ' hs-blocking' : ''}${m.inReact ? ' hs-reacting' : ''}${m.inBoss ? ' hs-priority' : ''}" data-arrows="${esc(JSON.stringify(arrowsFor(m)))}">
        <div class="hs-top">
          ${relics(run)}
          <div class="hs-boss${m.bossTargetable ? ' hs-target' : ''}" role="button" tabindex="0" data-action="tap-boss" data-anchor="boss"
            aria-label="${esc(`${c.bossName}, ${c.bossHp} health`)}"${list('links', m.bossLinks)}${specAttr(bossSpec)}>
            <span class="hs-portrait">${art(`foe:${sprite}`)}<i class="hs-gloss"></i></span>
            <span class="hs-hp hs-hp-hero"><b>${c.bossHp}</b></span>
            ${bossOmen}${aim}
          </div>
          <div class="hs-boss-info">
            <b class="hs-boss-name">${c.kind === 'fight' ? '' : `<small class="hs-foe-tag">${esc(c.bossTag)}</small>`}${esc(c.bossName)}</b>
            <span class="hs-boss-passive">${esc(c.bossPassive)}</span>
            <span class="hs-boss-bar"><i style="width:${percent((100 * c.bossHp) / c.bossMaxHp)}%"></i><em>${c.bossHp} / ${c.bossMaxHp}</em></span>
          </div>
          <button type="button" class="hs-restart" data-action="abandon-run" title="Start a new run" aria-label="Start a new run">↺</button>
        </div>
        <div class="hs-lane hs-lane-enemy">${m.enemyUnits}</div>
        <div class="hs-mid">
          <span class="hs-status">${esc(m.statusText)}</span>
          ${stackHtml}
          <div class="hs-actions">${actionsHtml(m)}</div>
          ${actionBar(m.actions, (m.enchants || []).length)}
        </div>
        <div class="hs-lane hs-lane-ally" style="--wn:${(c.walkers || []).length}">${enchantShelf(m.enchants)}${m.walkerUnits || ''}${m.allyUnits}</div>
        <div class="hs-bottom">
          <div class="hs-chef" data-anchor="chef"${list('links', m.chefLinks)}>
            <span class="hs-portrait">${art('hero:chef')}<i class="hs-gloss"></i></span>
            <span class="hs-hp hs-hp-hero"><b>${run.playerHp}</b></span>
            ${chefOmen}
          </div>
          <div class="hs-hand hs-layout-${esc(m.layout)}" style="--n:${Math.max(1, c.hand.length)}">${m.handHtml}</div>
          <div class="hs-side">
            <div class="hs-mana${m.pantryReady ? ' hs-hungry' : ''}" title="Oven Heat: ${c.heat} of ${c.maxHeat}">
              <b>${c.heat}/${c.maxHeat}</b><span class="hs-crystals">${crystals}</span>
            </div>
            <div class="hs-side-row">
              <button type="button" class="hs-deckpile" data-action="toggle-deck" aria-label="Look through your deck" title="${c.drawPile.length} to draw, ${c.discardPile.length} discarded">
                ${art('back')}<b>${c.drawPile.length}</b>
              </button>
              <button type="button" class="hs-btn hs-layout-toggle" data-action="toggle-hand-layout">${m.layout === 'grid' ? '↔ Row' : '▦ All'}</button>
              <button type="button" class="hs-btn hs-stops" data-action="cycle-stops" title="Stops: where the game pauses for you on the Boss's turn when you could respond (All, Key or Off)">Stops: ${stopLabel}</button>
            </div>
          </div>
        </div>
        ${m.walkerSheet || ''}${m.modal}
      </div>`;
  }

  // --- Shop ------------------------------------------------------------------
  function shop(m) {
    const { run, s } = m;
    const packs = s.packs.map((p, i) => `
      <button type="button" class="hs-pack${p.bought ? ' hs-sold' : ''}" data-action="open-pack" data-id="${esc(p.id)}" ${p.bought || run.coins < p.cost ? 'disabled' : ''}>
        <span class="hs-pack-art">${art(`pack:${i}`)}<i class="hs-gloss"></i></span>
        <span class="hs-pack-name">${esc(p.name)}</span>
        <span class="hs-pack-sub">${esc(p.sub)}</span>
        ${priceHtml(p.bought ? 'Opened' : `${p.cost}🪙`)}
      </button>`).join('');
    const wares = s.relics.map(slot => {
      const r = RELICS[slot.id];
      return `
        <button type="button" class="hs-ware hs-${esc(r.rarity)}${slot.sold ? ' hs-sold' : ''}" data-action="buy-relic" data-id="${esc(slot.id)}" ${slot.sold || run.coins < slot.cost ? 'disabled' : ''}>
          <span class="hs-relic hs-${esc(r.rarity)}"><span class="hs-relic-icon">${r.icon}</span></span>
          <span class="hs-ware-text"><b>${esc(r.name)}</b><span>${esc(r.desc)}</span></span>
          ${priceHtml(slot.sold ? 'Sold' : `${slot.cost}🪙`)}
        </button>`;
    }).join('');
    const work = (action, label, price, off) => `<button type="button" class="hs-btn" data-action="${action}" ${off ? 'disabled' : ''}>${label}${price ? ` <small>${price}</small>` : ''}</button>`;
    const coins = n => `${n}<i class="hs-coin"></i>`;
    let pack = '';
    if (s.openPack) {
      pack = s.openPack.type === 'topping'
        ? dialog('Topping Pack: choose a card', `<div class="hs-gallery hs-reveal">${s.openPack.choices.map(ch => {
          const inst = { uid: ch.uid, id: ch.cardId, enhancements: ch.enhancements };
          return card(inst, engine.cardStats(inst, run), { action: 'pick-topping', extraClass: 'is-pickable' });
        }).join('')}</div>`, false)
        : dialog('Foil & Seal Pack: choose a stamp', `<div class="hs-gallery hs-reveal">${s.openPack.choices.map(id => {
          const e = ENHANCEMENTS[id];
          return `<button type="button" class="hs-stamp hs-ed-${esc(id)}" data-action="pick-recipe" data-id="${esc(id)}">
              <span class="hs-stamp-icon">${e.icon}</span><b>${esc(e.name)}</b><span>${esc(e.desc)}</span></button>`;
        }).join('')}</div>`, false);
    }
    return `<div class="hs-table hs-shop">
        <div class="hs-shop-top">
          ${relics(run)}
          ${wallet(run)}
          <div class="hs-hud-side">
            ${vitals(run)}
            ${proceed('Back to the road')}
          </div>
        </div>
        ${heading('The Cast Iron Tavern')}
        ${toastHtml(m.toast)}
        <div class="hs-counter">
          <div class="hs-singles">${m.cardsHtml}</div>
          <div class="hs-packs">${packs}</div>
        </div>
        <div class="hs-lower">
          <div class="hs-wares">${wares}</div>
          <div class="hs-workshop">
            ${work('reroll', 'Reroll', run.freeRerolls > 0 ? 'free' : coins(s.rerollCost), run.freeRerolls <= 0 && run.coins < s.rerollCost)}
            ${work('start-clone', 'Clone a card', s.cloneUsed ? '✓' : coins(s.cloneCost), s.cloneUsed || run.coins < s.cloneCost)}
            ${work('start-trim', 'Trim a card', s.trimUsed ? '✓' : coins(s.trimCost), s.trimUsed || run.coins < s.trimCost || run.deck.length <= MIN_DECK)}
            ${work('buy-heal', 'Heal 10', s.healUsed ? '✓' : coins(s.healCost), s.healUsed || run.coins < s.healCost || run.playerHp >= run.playerMaxHp)}
            ${work('toggle-deck', `My deck (${run.deck.length})`, '', false)}
          </div>
        </div>
        ${pack}${m.modal}
      </div>`;
  }

  // --- Victory and defeat ----------------------------------------------------
  function end({ run }) {
    const won = run.phase === 'victory';
    const foe = run.combat ? run.combat.bossSprite || run.combat.bossId : 'ratking';
    const clears = run.actClears || [];
    const where = ACTS[run.actIndex].name;
    return `<div class="hs-table hs-end ${won ? 'hs-win' : 'hs-loss'}">
        <div class="hs-result">
          <i class="hs-sunburst"></i>
          <span class="hs-emblem">${art(won ? 'hero:chef' : `foe:${foe}`)}<i class="hs-gloss"></i></span>
          <h2 class="hs-heading hs-verdict"><span>${won ? 'Victory' : 'Run Over'}</span></h2>
          <p>${won ? 'Every rival pizzeria has fallen. Cast Iron Champion!' : esc(`${run.combat ? run.combat.bossName : 'The kitchen'} got the better of you in ${where}.`)}</p>
          <div class="hs-chips"><span>${esc(run.deckName)}</span><span>${clears.length}/${ACTS.length} acts cleared</span><span>${run.fightsWon} ${run.fightsWon === 1 ? 'fight' : 'fights'} won</span><span>Biggest hit ${run.maxHit}</span></div>
          <button type="button" class="hs-turn hs-hot" data-action="new-run"><span>Play Again</span></button>
        </div>
      </div>`;
  }

  // --- Inspecting ------------------------------------------------------------
  // The big card (and what its words mean) shown on hover or a long press.
  function preview(spec) {
    if (spec.relic) {
      return `<div class="hs-tips hs-tips-solo"><div class="hs-tip"><b>${spec.icon} ${esc(spec.name)}</b><span>${esc(spec.rule)}</span></div></div>`;
    }
    const notes = [
      ...(spec.status || []),
      ...(spec.kw || []).map(k => KEYWORDS[k] && [`${KEYWORDS[k].icon} ${KEYWORDS[k].label}`, KEYWORDS[k].tip]),
      ...(spec.enh || []).map(id => ENHANCEMENTS[id] && [`${ENHANCEMENTS[id].icon} ${ENHANCEMENTS[id].name}`, ENHANCEMENTS[id].desc]),
    ].filter(Boolean);
    const tips = notes.map(([head, body]) => `<div class="hs-tip"><b>${esc(head)}</b><span>${esc(body)}</span></div>`);
    if (spec.flavor) tips.push(`<div class="hs-tip hs-flavor"><span>${esc(spec.flavor)}</span></div>`);
    const kind = spec.kind === 'boss' ? 'hs-kind-boss' : `hs-kind-${spec.kind}`;
    return `<div class="${classes('hs-card', 'hs-big', kind, `hs-${spec.rarity}`, hue(spec.color), (spec.enh || []).map(id => `hs-ed-${id}`))}" style="${vars(spec.color)}">${face(spec)}</div>
      ${tips.length ? `<div class="hs-tips">${tips.join('')}</div>` : ''}`;
  }

  return { actionBar, card, cardSpec, unit, walker, walkerSheet, relics, title, combat, map, reward, rest, event, treasure, shop, end, deckModal, preview, arrowsFor, enchantShelf, loyaltyStrip };
}
