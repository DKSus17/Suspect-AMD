// SPDX-License-Identifier: GPL-3.0-or-later
// The options of an engine with suspect.toml: its pages are made from the list the engine's own tables give
// (settings_view), never from a list of here. An option this file does not know goes to the page of its group,
// and every one is in "All options".
'use strict';

/** Whether the engine chosen has its settings in suspect.toml. */
const toml = () => S.boot?.settings_file === 'suspect.toml';

/** Where the options go: page, sections in their order, and their options; `*` ends a common beginning. */
const OPTION_PAGES = {
  graphics: [
    ['picture', ['suspect.picture_mode', 'meta.console', 'suspect.ultrawide', 'graphics.scaling_mode', 'graphics.taa', 'display.gamma']],
    ['detail', ['graphics.texture_detail', 'graphics.lod_scale', 'graphics.water_quality', 'graphics.reflection_quality', 'graphics.volumetrics_quality']],
    ['shadows', ['graphics.directional_shadow_quality', 'graphics.local_shadow_quality', 'graphics.soft_shadows', 'graphics.hair_tile_shadows']],
    ['rt', ['suspect.ray_tracing', 'suspect.host_ray_tracing', 'graphics.rt_gi_ultra']],
    ['effects', ['graphics.motion_blur*', 'graphics.depth_of_field', 'graphics.vignette', 'graphics.aim_vignette', 'suspect.dark_edges', 'graphics.heatwave']],
    ['fixes', ['graphics.weather_fix', 'graphics.rain_fix', 'graphics.water_disturber_order']],
    ['raw', ['raw_block.*']],
  ],
  display: [
    ['screen', ['display.resolution', 'display.window_mode']],
    ['hdr', ['display.hdr', 'display.hdr_*', 'suspect.game_hdr_*']],
  ],
  radeon: [
    ['upscaling', ['graphics.upscaler', 'graphics.upscaler_mode', 'suspect.fsr_version', 'graphics.sharpening', 'graphics.sharpen_mode']],
    ['fg', ['graphics.fg_multiplier', 'graphics.fg_backend', 'suspect.anti_lag']],
    ['filtering', ['suspect.anisotropy', 'graphics.aniso_16', 'graphics.texture_bias']],
  ],
  performance: [
    ['limits', ['display.frame_rate', 'display.vsync', 'display.no_tearing']],
    ['world', ['suspect.fps_mode', 'suspect.draw_scale', 'suspect.crowd_density', 'suspect.traffic_density']],
    ['memory', ['graphics.vram_limit', 'graphics.card_budget', 'graphics.stream_budget', 'suspect.kept_textures_mb', 'graphics.low_memory']],
    ['shaders', ['graphics.prewarm_tier']],
  ],
  controls: [
    ['keyboard', ['controls.kbm_enabled', 'controls.preset', 'controls.keyboard_driving', 'controls.prompts', 'suspect.native_*']],
    ['camera', ['controls.first_person', 'controls.first_person_fov']],
    ['controller', ['controls.ds_*', 'suspect.ds_*']],
    ['sticks', ['suspect.left_stick_*', 'suspect.right_stick_*']],
    ['pad', ['suspect.swap_face_buttons']],
  ],
  overlay: [
    ['monitor', ['suspect.monitor', 'suspect.monitor_*']],
    ['interface', ['ui.language']],
  ],
  achievements: [['notices', ['achievements.*']]],
  settings: [
    ['start', ['graphics.movies']],
    ['addons', ['addons.*']],
  ],
  presets: [['presets', ['meta.profile']]],
};
/** The page of an option none of the lists above names, by its group in the engine's table. */
const GROUP_PAGE = { graphics: 'graphics', display: 'display', controls: 'controls', overlay: 'overlay', experimental: 'graphics', before_start: 'settings', advanced: 'graphics', achievements: 'achievements', monitor: 'overlay', game: 'settings', performance: 'performance', ray_tracing: 'graphics', controller: 'controls', picture: 'graphics', memory: 'performance' };

/** The options of each page's first list, chosen together and applied with one press. */
const QUICK_OPTIONS = {
  graphics: ['suspect.picture_mode', 'graphics.texture_detail', 'suspect.ray_tracing', 'graphics.local_shadow_quality', 'graphics.motion_blur'],
  display: ['display.resolution', 'display.window_mode', 'suspect.ultrawide', 'display.hdr', 'display.hdr_peak_nits', 'display.hdr_paper_white'],
  radeon: ['graphics.upscaler', 'graphics.upscaler_mode', 'graphics.sharpening', 'graphics.fg_multiplier', 'suspect.anisotropy'],
  performance: ['display.frame_rate', 'display.vsync', 'graphics.vram_limit'],
  overlay: ['suspect.monitor', 'suspect.monitor_corner', 'suspect.monitor_opacity'],
};
/** Those of a first list with their words side by side, and those with a bar; a number's has its lowest, highest and step. */
const SIDE_BY_SIDE = ['suspect.ray_tracing', 'display.window_mode', 'suspect.ultrawide', 'graphics.fg_multiplier', 'suspect.monitor'];
const BARS = { 'graphics.sharpening': null, 'suspect.monitor_opacity': null, 'display.hdr_peak_nits': [0, 2000, 100], 'display.hdr_paper_white': [80, 500, 1] };
/** The frame rates a first list offers for the limit, besides the player's own. */
const FRAME_RATES = ['0', '30', '40', '60', '75', '90', '120', '144', '165', '240'];

/** Whether there is something to choose: an option whose only choice is its default is not shown. */
const offered = (row) => !(row.kind === 'choice' && row.choices.length < 2 && row.default !== '');

const matches = (pattern, id) => (pattern.endsWith('*') ? id.startsWith(pattern.slice(0, -1)) : pattern === id);

/** [page, section] of an option. */
function placeOf(row) {
  for (const exact of [true, false]) {
    for (const [page, sections] of Object.entries(OPTION_PAGES)) {
      for (const [section, ids] of sections) if (ids.some((p) => p.endsWith('*') !== exact && matches(p, row.id))) return [page, section];
    }
  }
  return [GROUP_PAGE[row.group] || 'options', 'more'];
}

/** The options of a page as [section, rows], in the order of the lists above. */
function sectionsOf(page, rows = S.view.rows) {
  const found = new Map((OPTION_PAGES[page] || []).map(([section]) => [section, []]));
  for (const row of rows) {
    const [at, section] = placeOf(row);
    if (at !== page || !offered(row)) continue;
    if (!found.has(section)) found.set(section, []);
    found.get(section).push(row);
  }
  for (const [section, ids] of OPTION_PAGES[page] || []) {
    const order = (row) => ids.findIndex((p) => matches(p, row.id));
    found.get(section).sort((a, b) => order(a) - order(b));
  }
  return [...found].filter(([, list]) => list.length);
}

// ---- words ----

const spanish = () => lang === 'es';
const optionById = (id) => S.view?.rows.find((r) => r.id === id);
// The engine's own names say "(Experimental)" where the page has a mark for it.
const optionName = (row) => OPTION_TEXT[row.id]?.[spanish() ? 0 : 3] || row.label.replace(/ \(Experimental\)$/, '');
const optionAbout = (row) => (spanish() ? OPTION_TEXT[row.id]?.[2] : OPTION_TEXT[row.id]?.[1]) || (row.about || '').replace(' (vanilla)', '').replaceAll("'", '’');
/** The name of an option by its id; the id itself when there is none. */
function nameOf(id) {
  const row = optionById(id);
  return row ? optionName(row) : (OPTION_TEXT[id] ? OPTION_TEXT[id][spanish() ? 0 : 3] : GAME_TEXT[id]?.[spanish() ? 1 : 0]) || id;
}
/** The unit as it is written beside a number. */
const unitOf = (row) => ({ fps: 'FPS', refreshes: '' }[row.unit] ?? row.unit);
function wordOf(row, word) {
  if (word === '') return say('opt_games');
  const text = WORD_TEXT[`${row.id}=${word}`] || WORD_TEXT[word];
  if (text) return text[spanish() ? 1 : 0];
  if (row.id === 'display.resolution') return word.replace('x', ' × ');
  if (row.id === 'graphics.sharpening') return percent(100 * word);
  if (row.unit === '%' || (row.id === 'graphics.vram_limit' && /^\d+$/.test(word))) return percent(word);
  if (/^\d+%$/.test(word)) return percent(word.slice(0, -1));
  const decimal = /^([-+]?)\d+\.(\d+)$/.exec(word);
  const figure = decimal ? (decimal[1] === '+' ? '+' : '') + num(word, decimal[2].length) : word;
  const unit = row.kind === 'number' ? unitOf(row) : '';
  return unit ? `${figure}${unit === '°' ? '' : ' '}${unit}` : figure;
}
const reasonOf = (why) => REASON_TEXT[why]?.[spanish() ? 1 : 0] || why;

// ---- the file ----

/** The options as they are, or null with the error said. */
async function loadView(again) {
  if (again || !S.view) S.view = (await attempt('settings_view')) || null;
  return S.view;
}
/** Runs a command that answers the options as they are after it. */
async function settingsDo(command, args) {
  const view = await attempt(command, args);
  if (view) S.view = view;
  await draw();
  return !!view;
}
// The default is said by taking the key out, but not an add-on's: without its key one found in the game folder is on.
const setOption = (row, word) => settingsDo('settings_change', { changes: [{ id: row.id, value: word === row.default && !(row.section === 'addons' && row.kind === 'switch') ? null : word }] });

// ---- one option ----

/** The word for "on" of an option that is only on or off; '' for the others. */
const switchOn = (row) => (row.kind === 'switch' ? 'on' : row.choices?.join() === 'hardware,off' ? 'hardware' : '');
/** The words of an option, with the game's own first where that is its default. */
const wordsOf = (row) => [...(row.default === '' ? [''] : []), ...row.choices];
/** The control of an option. `pick(word)` gets what is chosen; `list`: always a list, never buttons side by side. */
function optionControl(row, now, pick, list) {
  const on = switchOn(row);
  if (on) return h('input', { type: 'checkbox', class: 'switch', checked: now === on, onchange: (e) => pick(e.target.checked ? on : 'off') });
  if (row.kind === 'text') return h('input', { type: 'text', value: now, maxlength: 512, placeholder: say('opt_none'), onchange: (e) => pick(e.target.value.trim()) });
  if (row.kind === 'number') {
    const fit = (text) => {
      const n = Math.round(Number(text));
      if (row.choices.includes(String(n))) return String(n);
      return String(Math.min(row.max, Math.max(row.min, row.min + Math.round(((Number.isFinite(n) ? n : row.min) - row.min) / row.step) * row.step)));
    };
    if (!row.choices.length && (row.max - row.min) / row.step <= 120) {
      const out = h('output', null, wordOf(row, now));
      const slider = h('input', { type: 'range', min: row.min, max: row.max, step: row.step, 'aria-valuetext': wordOf(row, now), oninput: (e) => { out.textContent = wordOf(row, e.target.value); e.target.setAttribute('aria-valuetext', out.textContent); }, onchange: (e) => pick(fit(e.target.value)) });
      slider.value = now;
      return h('span', { class: 'g-range o-range' }, slider, out);
    }
    // A 0 that stands for something is said in words: the box is empty then.
    const none = WORD_TEXT[`${row.id}=0`] && wordOf(row, '0');
    return h('span', { class: 'o-number' }, h('input', { type: 'number', min: Math.min(row.min, ...row.choices.map(Number)), max: row.max, step: row.step, value: none && now === '0' ? '' : now, placeholder: none, onchange: (e) => pick(fit(e.target.value)) }), unitOf(row) && h('span', { class: 'note' }, unitOf(row)));
  }
  const words = wordsOf(row);
  // Buttons side by side, unless their words would not fit in the row.
  if (!list && words.length <= 4 && words.map((w) => wordOf(row, w)).join('').length <= 60) {
    const seg = h('div', { class: 'seg', role: 'group' });
    seg.append(...words.map((w) => h('button', { type: 'button', 'aria-pressed': String(w === now), onclick: () => pick(w) }, wordOf(row, w))));
    return seg;
  }
  return h('select', { onchange: (e) => pick(e.target.value) }, words.map((w) => h('option', { value: w, selected: w === now }, wordOf(row, w))));
}

/** A text as the search compares it: without capitals, accents or the keys' underscores. */
const plain = (text) => text.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().replaceAll('_', ' ').replaceAll('’', "'");

/** The part of a control that takes the name and the focus. */
const inner = (control) => (control.matches('input,select,.seg') ? control : control.querySelector('input'));

/** What an option says besides what it does: [text, warning] each. */
function optionNotes(row) {
  const notes = [];
  if (row.refused != null) notes.push([say('opt_refused', row.refused, wordOf(row, row.default)), true]);
  if (row.overridden_by) notes.push([say('opt_overridden', row.overridden_by), true]);
  if (row.no_use) notes.push([say(`opt_no_use_${row.no_use}`), true]);
  else if (row.idle) {
    const other = optionById(row.idle[0]);
    notes.push([say('opt_idle', nameOf(row.idle[0]), other ? wordOf(other, row.idle[1]) : row.idle[1]), false]);
  }
  if (row.id === PICTURE_MODE) notes.push(...modeSizes());
  if (row.set && row.default !== 'default' && row.kind !== 'text' && !switchOn(row)) notes.push([say('opt_default', wordOf(row, row.default)), false]);
  return notes;
}

/** Until when a change waits: "" for one that is seen at once. */
const optionWhen = (row) => (row.launcher_only || row.when === 'restart' ? 'opt_restart' : row.when === 'frame_reset' ? 'opt_reset' : '');

function optionLine(row, extra) {
  const control = optionControl(row, row.value, (word) => setOption(row, word));
  const to = inner(control);
  to.setAttribute('aria-label', optionName(row));
  to.dataset.focus = row.id;
  const when = optionWhen(row);
  const name = h('div', { class: 'name' }, optionName(row), when && [' ', h('span', { class: 'tag', title: say(`${when}_t`) }, say(when))],
    row.tier === 'experimental' && [' ', h('span', { class: 'tag warn' }, say('opt_experimental'))]);
  const about = optionAbout(row) === `${optionName(row)}.` ? '' : optionAbout(row);
  const line = h('div', { class: `opt o-line ${row.set ? 'set' : ''} ${row.idle || row.no_use ? 'idle' : ''}`, 'data-option': row.id },
    h('div', null, name, about && h('div', { class: 'hint' }, about),
      optionNotes(row).map(([text, warn]) => h('div', { class: `hint o-note ${warn ? 'warn-t' : ''}` }, text)), extra),
    h('div', { class: 'o-control' }, control, row.set && h('button', { type: 'button', class: 'o-back', title: say('opt_back'), 'aria-label': `${say('opt_back')}: ${optionName(row)}`, onclick: () => settingsDo('settings_reset', { ids: [row.id], every: false }) }, '↺')));
  line.search = plain(`${optionName(row)} ${row.label} ${row.id} ${optionAbout(row)}`);
  return line;
}

/** Rows that wait while the game is open: the engine is the one that writes the file then. */
const optionRows = (rows, extra = {}) => h('fieldset', { class: 'o-rows', disabled: S.view.running }, rows.map((row) => optionLine(row, extra[row.id])));

const sectionTitle = (section) => say(`sec_${section}`);
/** A page's sections as panels; `below`: what goes under the rows of one ({section: nodes}). */
function optionPanelsOf(page, below = {}) {
  // The picture mode has its cards (picturePanel).
  return sectionsOf(page, S.view.rows.filter((r) => r.id !== PICTURE_MODE)).map(([section, rows]) => (section === 'raw' ? rawPanel(rows) : panel(sectionTitle(section), has(`sec_${section}_sub`) && say(`sec_${section}_sub`), optionRows(rows), below[section])));
}

/** The game's own fields, behind a switch: most were never tried, and some do nothing. */
function rawPanel(rows) {
  const set = rows.filter((r) => r.set).length;
  const open = !!S.raw;
  return panel(sectionTitle('raw'), say('sec_raw_sub'),
    optionRow(say('opt_show_raw'), set ? say('opt_raw_set', set) : null, h('input', { type: 'checkbox', class: 'switch', checked: open, 'data-focus': 'raw', onchange: (e) => { S.raw = e.target.checked; draw(); } })),
    open && optionRows(rows));
}

const optionReset = (page) => btn(say('reset_page'), () => {
  S.draft = null;
  return settingsDo('settings_reset', { ids: sectionsOf(page).flatMap(([, rows]) => rows.map((r) => r.id)), every: false });
}, 'quiet', { disabled: S.view.running });

const runningNote = () => h('div', { class: 'callout', role: 'status', style: 'margin-bottom:2vh' }, say('opt_running'));
/** What has to be said before the options: the game is open (`said`: the page says so already), or its menu changed some of them. */
function optionNews(said) {
  const v = S.view;
  const line = (o) => {
    const row = optionById(o.id);
    const keys = o.id.startsWith('controls.bindings');
    // A key that the file does not name is the one the action had from the start.
    const word = (w) => (row ? wordOf(row, w) : keys && w.toLowerCase() === 'none' ? say('opt_no_key') : WORD_TEXT[w.toLowerCase()]?.[spanish() ? 1 : 0] || w || say(keys ? 'v_default' : 'opt_games'));
    return h('li', { class: 'info-c' }, icon('info'), h('span', null, `${row ? optionName(row) : keys ? say('opt_key_of', KEY_TEXT[o.label.toLowerCase()]?.[spanish() ? 1 : 0] || o.label) : o.label}: ${word(o.before)} → ${word(o.after)}`));
  };
  return [v.running && !said && h('div', { class: 'callout', role: 'status' }, say('opt_running')),
    v.outside.length > 0 && h('section', { class: 'panel o-news' }, h('h2', null, say('opt_outside')), h('ul', { class: 'checks' }, v.outside.slice(0, 12).map(line)),
      v.outside.length > 12 && h('p', { class: 'note' }, say('opt_and_more', v.outside.length - 12)), h('div', { style: 'margin-top:12px' }, btn(say('ok'), () => settingsDo('settings_seen'))))];
}

// ---- the first list of a page ----

/** Buttons side by side that show what is chosen by themselves: the page is not drawn again. */
function segment(values, now, pick) {
  const seg = h('div', { class: 'seg', role: 'group' });
  seg.append(...values.map(([v, text]) => h('button', { type: 'button', 'aria-pressed': String(v === now), onclick: (e) => {
    for (const b of seg.children) b.setAttribute('aria-pressed', String(b === e.currentTarget));
    pick(v);
  } }, text)));
  return seg;
}

/** A bar: over the words of a choice, or over a number. */
function barControl(row, now, pick) {
  const range = BARS[row.id];
  const word = (at) => (range ? String(at) : row.choices[at]);
  const out = h('output', null, wordOf(row, now));
  const slider = h('input', { type: 'range', min: range ? range[0] : 0, max: range ? Math.max(range[1], Number(now)) : row.choices.length - 1, step: range ? range[2] : 1, 'aria-valuetext': wordOf(row, now),
    oninput: (e) => { out.textContent = wordOf(row, word(e.target.value)); e.target.setAttribute('aria-valuetext', out.textContent); }, onchange: (e) => pick(word(e.target.value)) });
  slider.value = range ? now : Math.max(0, row.choices.indexOf(now));
  return h('span', { class: 'g-range' }, slider, out);
}

/** The generator that makes the frames with these choices, "FSR 2×"; which one Auto takes goes by the engine's files. */
function framesWord(word, generator) {
  if (word === 'off') return say('v_off');
  const name = { fsr: 'FSR', xess: 'XeSS', mvfg: 'MVFG' }[generator] || '';
  return `${name} ${word.replace('x', '×')}`.trim();
}

/** `now(id)`: the word of another option as it is chosen on this page. */
function quickControl(row, word, pick, now) {
  if (row.id in BARS) return barControl(row, word, pick);
  const text = (w) => (row.id === 'graphics.fg_multiplier' ? framesWord(w, now('graphics.fg_backend')) : wordOf(row, w));
  if (row.id === 'display.frame_rate') {
    const rates = [...new Set([...FRAME_RATES, word])].sort((a, b) => a - b);
    return h('select', { onchange: (e) => pick(e.target.value) }, rates.map((n) => h('option', { value: n, selected: n === word }, wordOf(row, n))));
  }
  const words = wordsOf(row);
  if (SIDE_BY_SIDE.includes(row.id) && words.map(text).join('').length <= 36) return segment(words.map((w) => [w, text(w)]), word, pick);
  return optionControl(row, word, pick, true);
}

const quickName = (row, now) => (row.id === 'graphics.upscaler_mode' && now('graphics.upscaler') === 'fsr' ? say('q_fsr_quality') : optionName(row));

/** A row of a first list. */
function quickRow(row, word, pick, now = (id) => optionById(id)?.value) {
  const control = quickControl(row, word, pick, now);
  const name = h('span', null, quickName(row, now));
  inner(control).setAttribute('aria-label', name.textContent);
  // The name of a row of buttons is not a label: pressing it would press the first one.
  const line = h(control.matches('.seg') ? 'div' : 'label', { class: 'g-row' }, name, control);
  line.again = () => { name.textContent = quickName(row, now); };
  return line;
}
/** Rows like those, each kept as it is chosen. */
const quickRows = (...ids) => h('fieldset', { class: 'quick-rows', disabled: S.view.running }, ids.map(optionById).filter(Boolean).map((row) => {
  const line = quickRow(row, row.value, (word) => setOption(row, word));
  inner(line.childNodes[1]).dataset.focus = row.id;
  return line;
}));

/** The settings for this PC by what the player puts first: which, what they change, and the button that puts them. */
function tuning() {
  const all = S.boot.pc.card ? Object.fromEntries(S.boot.suggestions) : {};
  const orders = ['balanced', 'quality', 'performance'].filter((p) => all[p]?.settings.length);
  if (!orders.length) return null;
  const differs = () => all[S.first].settings.filter(([id, word]) => optionById(id) && optionById(id).value !== word);
  if (!orders.includes(S.first)) S.first = orders[0];
  const note = h('small', { 'aria-live': 'polite' });
  const press = btn(say('tune_do'), async () => {
    S.draft = null;
    if (await settingsDo('settings_change', { changes: all[S.first].settings.map(([id, value]) => ({ id, value })) })) toast(say('applied'));
  }, 'primary');
  const show = () => {
    const list = differs();
    note.textContent = list.length ? list.map(([id, word]) => `${nameOf(id)}: ${wordOf(optionById(id), word)}`).join(' · ') : say('share_same');
    press.disabled = !list.length;
  };
  show();
  return { press, rows: [h('h2', null, say('tune_title')), h('p', { class: 'sub' }, say('tune_sub')),
    h('label', { class: 'g-row' }, h('span', null, say('tune_first'), note), h('select', { 'aria-label': say('tune_first'), onchange: (e) => { S.first = e.target.value; show(); } }, orders.map((p) => h('option', { value: p, selected: p === S.first }, say(`tune_${p}`)))))] };
}

/** The main options of a page, chosen together: nothing is written until "Apply". */
function optionEditor(page) {
  const draft = (S.draft ??= {});
  const rows = QUICK_OPTIONS[page].map(optionById).filter(Boolean);
  const now = (id) => draft[id] ?? optionById(id)?.value;
  const tune = page === 'performance' ? tuning() : null;
  const note = h('div', { class: 'g-notes', 'aria-live': 'polite' });
  const notes = () => {
    const { width, height } = S.boot.screen;
    const [w, y] = String(now('display.resolution') ?? '').split('x').map(Number);
    const mode = !draft['display.resolution'] && draft[PICTURE_MODE];
    note.textContent = page === 'display' && width && (w > width || y > height) ? say('pro_driver') : (mode && modeSize(mode)?.[0]) || '';
  };
  const lines = rows.map((row) => quickRow(row, now(row.id), (word) => {
    if (word === row.value) delete draft[row.id];
    else draft[row.id] = word;
    S.draft = Object.keys(draft).length ? draft : null;
    for (const line of lines) line.again();
    notes();
    ready();
  }, now));
  const apply = async () => {
    const changes = Object.entries(draft).map(([id, word]) => ({ id, value: word === optionById(id)?.default ? null : word }));
    const view = changes.length ? await attempt('settings_change', { changes }) : S.view;
    if (!view) return;
    [S.view, S.draft] = [view, null];
    await draw();
    toast(say('done'));
  };
  // It lights up with the first change.
  const press = btn(say('pro_apply'), apply, tune ? '' : 'primary');
  const ready = () => { press.disabled = !Object.keys(draft).length; };
  notes();
  ready();
  if (press.disabled) S.draft = null;
  return h('fieldset', { class: 'quick-rows', disabled: S.view.running }, tune?.rows, lines, note,
    h('div', { class: 'g-actions' }, tune?.press, press, optionReset(page)));
}

// ---- pages ----

const PAGES_TOML = {};

function noOptions(page) {
  return [head(page), h('div', { class: 'stack' }, panel(null, null, h('p', { class: 'note', style: 'margin-bottom:1.5vh' }, say('opt_unread')), btn(say('refresh'), async () => { await loadView(true); draw(); })))];
}
/** A page of options: `more` gives its own panels, before the sections, below one of them and at the end. */
const optionPage = (page, more = () => ({})) => async () => {
  if (!(await loadView())) return noOptions(page);
  const { before, below, end } = await more();
  return [head(page), h('div', { class: 'stack' }, optionNews(page in QUICK_OPTIONS), before, optionPanelsOf(page, below), end)];
};

/** What the card and the player's files make of the choices, as the engine will. */
function givesPanel() {
  const cls = { on: 'on', off: '', adjusted: 'warn', blocked: 'bad', override: 'warn' };
  // "fsr 2x": the generator and how many times.
  const word = (text) => text.split(' ').map((w) => WORD_TEXT[w]?.[spanish() ? 1 : 0] || w).join(' ');
  return panel(say('gives'), say('gives_sub'), h('div', { class: 'tw' }, h('table', null, S.view.pipeline.map((f) => h('tr', null, h('td', null, say(`gives_${f.key}`)),
    h('td', null, h('span', { class: `tag ${cls[f.state]}` }, say(`gives_is_${f.state}`)), !['off', 'blocked'].includes(f.state) && !['on', 'off'].includes(f.gives) && ` ${word(f.gives)}`,
      f.why && h('div', { class: 'note' }, f.state === 'override' ? say('opt_overridden', f.why) : reasonOf(f.why))))))));
}

function picturePanel() {
  const row = optionById(PICTURE_MODE);
  if (!row) return null;
  const sizeNote = (mode) => {
    const [text, changes] = modeSize(mode) ?? [];
    return text && h('span', { class: `p-size ${changes ? 'warn-t' : ''}` }, text);
  };
  const cards = row.choices.filter((p) => p !== 'ps5-pro' || S.boot.pc.features.ray_tracing).map((p) => h('button', { type: 'button', class: 'card', 'data-focus': `picture-${p}`, disabled: S.view.running, 'aria-pressed': String(p === row.value), onclick: () => setOption(row, p) }, h('b', null, say(`p_${p}`)), h('span', null, say(`pd_${p}`)), sizeNote(p)));
  return panel(optionName(row), optionAbout(row), h('div', { class: 'cards', 'data-option': row.id }, cards));
}

PAGES_TOML.graphics = optionPage('graphics', () => ({ before: picturePanel() }));
PAGES_TOML.display = optionPage('display');
PAGES_TOML.radeon = optionPage('radeon', () => ({ before: [givesPanel(), fsrProviderPanel(), optiScalerPanel()], end: xessPanel() }));
PAGES_TOML.performance = optionPage('performance');
PAGES_TOML.overlay = optionPage('overlay');

/** The way back to the standard keys, and to those of 1.x. */
function keysPanels() {
  const { undo, running, old_keys: old } = S.view;
  const keys = (id) => id === 'controls.preset' || id.startsWith('controls.bindings.');
  const restore = async () => {
    if (await ask(say('keys_default_q'), { yes: say('keys_default_do'), danger: true }) && await settingsDo('settings_reset', { ids: ['controls.preset'], every: false })) toast(say('done'));
  };
  const bring = (label, pad) => btn(say(label), async () => {
    if (await ask(say('keys_old_q'), { yes: say('keys_old_do'), danger: true }) && await settingsDo('old_keys_bring', { pad })) toast(say('keys_old_done'));
  }, '', { disabled: running, 'data-focus': `keys-old-${pad}` });
  // 1.x moved the keys with the game's own setting, which this window does not know.
  const about = old && (!old.read ? say('keys_old_unread') : [say(old.follows ? 'keys_old_sub' : 'keys_old_own'), !old.whole && say('keys_old_part')].filter(Boolean).join(' '));
  return [actionsRow(btn(say('keys_default_do'), restore, '', { disabled: running, title: say('keys_default_sub'), 'data-focus': 'keys-default' }),
    undo?.[1].some(keys) && btn(say('opt_undo'), () => settingsDo('settings_undo'), 'quiet', { disabled: running, 'data-focus': 'keys-undo' })),
  old && fold('old-keys', say('keys_old'), optionRow(say('keys_old'), about, h('div', { class: 'row-flex' },
    old.read && (old.follows ? [bring('keys_old_default', 'default'), bring('keys_old_classic', 'classic')] : bring('keys_old_do', 'classic')))))];
}
/** Which of the player's keys the engine has nothing for: the engine's own list says it. */
function unusedKeys() {
  const names = S.view.unused_keys.map((id) => KEY_TEXT[id.split('.').at(-1)]?.[spanish() ? 1 : 0] || id);
  return names.length > 0 && h('p', { class: 'note', style: 'margin-top:12px' }, say('keys_unused', names.join(' · ')));
}
PAGES_TOML.controls = async () => {
  if (!(await loadView())) return noOptions('controls');
  return [head('controls'), h('div', { class: 'stack' }, optionNews(),
    rowsPanel(null, null, quickRows('controls.kbm_enabled', 'controls.keyboard_driving', 'controls.prompts', 'controls.ds_haptics'),
      // VISE's own key, which it keeps in its file: it is not an option of the engine's.
      optionRow(say('mm_key'), cfg().mod_menu ? null : say('cm_off'), h('kbd', null, 'Insert')), keysPanels(), unusedKeys()),
    fold('more', say('pro_more'), optionPanelsOf('controls')))];
};

/** The engine's own options of the first page of Settings, under the launcher's. */
function startPanels() {
  const b = S.boot;
  const why = (a) => (a.state === 'installed' ? say('dlc_found_in', a.folder) : !b.game_ok && a.state === 'not_found' ? say('dlc_why_no_game') : say(`dlc_why_${a.state}`));
  const ids = { ultimate: 'addons.ultimate_edition', vice_city: 'addons.vice_city_pack' };
  const extra = Object.fromEntries(b.addons.map((a) => [ids[a.key], h('div', { class: 'hint o-note' }, why(a))]));
  return sectionsOf('settings').map(([section, rows]) => panel(sectionTitle(section), has(`sec_${section}_sub`) && say(`sec_${section}_sub`), optionRows(rows, extra), section === 'addons' && h('p', { class: 'note', style: 'margin-top:12px' }, say('dlc_licence'))));
}

// ---- every option, presets and copies ----

/** Shows only what the search and the filter leave, without drawing the page again: the box keeps its focus. */
function filterOptions(root) {
  const words = plain(S.find || '').split(/\s+/).filter(Boolean);
  let shown = 0;
  for (const section of root.querySelectorAll('[data-section]')) {
    let some = 0;
    for (const line of section.querySelectorAll('.o-line')) {
      const on = words.every((w) => line.search.includes(w)) && (S.only !== 'set' || line.classList.contains('set'));
      line.hidden = !on;
      some += on;
    }
    section.hidden = !some;
    shown += some;
  }
  root.querySelector('#o-count').textContent = shown ? say(shown === 1 ? 'opt_count_1' : 'opt_count', shown) : say(words.length ? 'opt_no_match' : 'opt_no_changes');
  for (const news of root.querySelectorAll('.o-news')) news.hidden = words.length > 0;
}

PAGES_TOML.options = async () => {
  if (!(await loadView())) return noOptions('options');
  const v = S.view;
  const box = h('div', { class: 'stack' });
  const raw = (row) => row.tier === 'raw';
  const listed = v.rows.filter((row) => S.raw || !raw(row) || row.set);
  const search = h('input', { type: 'text', id: 'o-find', 'data-focus': 'find', value: S.find || '', placeholder: say('opt_find'), 'aria-label': say('opt_find'), oninput: (e) => { S.find = e.target.value; filterOptions(box); } });
  const only = h('div', { class: 'seg', role: 'group' }, [['', 'opt_all'], ['set', 'opt_changed']].map(([k, text]) => h('button', { type: 'button', 'aria-pressed': String((S.only || '') === k), onclick: () => { S.only = k; draw(); } }, say(text))));
  const lists = [...Object.keys(OPTION_PAGES), 'options'].flatMap((page) => sectionsOf(page, listed).map(([section, rows]) => h('section', { class: 'panel', 'data-section': section }, h('h2', null, say(`nav_${page}`).includes(sectionTitle(section)) ? sectionTitle(section) : `${say(`nav_${page}`)} · ${sectionTitle(section)}`), optionRows(rows))));
  box.append(...[optionNews(), h('section', { class: 'panel' }, h('div', { class: 'o-find' }, search, only), h('div', { class: 'spread', style: 'margin-top:10px' }, h('span', { class: 'note', id: 'o-count', role: 'status' }), h('label', { class: 'row-flex note' }, say('opt_show_raw'), h('input', { type: 'checkbox', class: 'switch', checked: !!S.raw, 'data-focus': 'raw', onchange: (e) => { S.raw = e.target.checked; draw(); } }))),
      undoRow()), lists, variablesPanel()].flat(3).filter(Boolean));
  filterOptions(box);
  return [head('options'), box];
};

function undoButton() {
  const { undo, running } = S.view;
  const what = undo && (undo[0] === 'share' ? say('share_undo') : undo[0].startsWith('preset:') ? say('undo_preset', presetName(undo[0].slice(7))) : undo[1].length === 1 ? nameOf(undo[1][0]) : undo[0] === 'keys' ? say('keys_old') : say('undo_many', undo[1].length));
  return btn(undo ? say('opt_undo_do', what) : say('opt_undo'), () => settingsDo('settings_undo'), '', { disabled: !undo || running, 'data-focus': 'undo' });
}
function undoRow() {
  const { running, path } = S.view;
  return h('div', { class: 'row-flex', style: 'margin-top:12px' }, undoButton(),
    btn(say('opt_reset_all'), async () => {
      if (await ask(say('opt_reset_all_q'), { yes: say('pro_reset'), danger: true })) await settingsDo('settings_reset', { ids: [], every: true });
    }, 'quiet', { disabled: running }), btn(say('opt_file'), () => attempt('settings_file_show'), 'quiet', { title: path }));
}

/** The engine's variables that win over the options, for what has no option. */
function variablesPanel() {
  const { variables, running } = S.view;
  const set = (name, value) => settingsDo('settings_variable', { name, value });
  const name = h('input', { type: 'text', placeholder: 'SUSPECT_…', maxlength: 80, 'aria-label': say('var_name') });
  const value = h('input', { type: 'text', placeholder: say('var_value'), maxlength: 1024, 'aria-label': say('var_value') });
  return h('details', { class: 'panel', open: variables.length > 0 }, h('summary', null, h('h2', { style: 'display:inline' }, say('var_title'))), h('p', { class: 'sub', style: 'margin:8px 0' }, say('var_sub')),
    h('fieldset', { class: 'o-rows', disabled: running }, variables.map(([k, v]) => h('div', { class: 'opt' }, h('div', null, h('div', { class: 'name path' }, k), h('div', { class: 'hint' }, v === '' ? say('var_empty') : v)), btn(say('var_remove'), () => set(k, null), 'quiet'))),
      h('div', { class: 'o-find', style: 'margin-top:12px' }, name, value, btn(say('var_add'), () => { if (name.value.trim()) set(name.value.trim(), value.value.trim()); }))));
}

/** What a copy or a code changes: each option with its word now and the one it would have. */
function differences(all) {
  const one = (d) => {
    const row = optionById(d.key);
    const word = (w) => (w === '' ? say('v_default') : wordOf(row || { id: d.key }, { true: 'on', false: 'off' }[w] ?? w));
    return h('li', null, `${nameOf(d.key)}: ${word(d.now)} → ${word(d.then)}`, row?.overridden_by && ` · ${say('opt_overridden', row.overridden_by)}`);
  };
  return h('ul', { class: 'o-diff' }, all.slice(0, 40).map(one), all.length > 40 && h('li', null, say('opt_and_more', all.length - 40)));
}

const presetName = (name) => (has(`prn_${name}`) ? say(`prn_${name}`) : WORD_TEXT[name] ? WORD_TEXT[name][spanish() ? 1 : 0] : name);

PAGES_TOML.presets = async () => {
  if (!(await loadView())) return noOptions('presets');
  const v = S.view;
  const copies = (await attempt('snapshots_list')) || [];
  const again = async (command, args, done) => {
    const got = await attempt(command, args);
    if (got === undefined) return;
    if (done) toast(typeof done === 'function' ? done(got) : done);
    await loadView(true);
    await draw();
  };
  const use = (p) => btn(say(v.preset === p.name ? 'opt_in_use' : 'apply'), () => settingsDo('preset_apply', { name: p.name }), v.preset === p.name ? 'quiet' : '', { disabled: v.running || v.preset === p.name });
  const engines = v.presets.filter((p) => p.kind === 'builtin');
  const own = v.presets.filter((p) => p.kind === 'own');
  const more = sectionsOf('presets').flatMap(([section, rows]) => (section === 'presets' ? rows.filter((r) => r.id !== 'meta.profile') : rows));
  const save = async () => {
    const name = await dialog(say('preset_name'), { input: '' });
    if (name) await again('preset_save', { name }, (got) => say('preset_saved', got.name));
  };
  const bring = async () => {
    const path = await T.dialog.open({ filters: [{ name: 'TOML', extensions: ['toml'] }] });
    if (path) await again('preset_import', { path }, (got) => `${say('preset_saved', got.name)}${got.left.length ? ` ${say('preset_left', got.left.length)}` : ''}`);
  };
  const give = async () => {
    const path = await T.dialog.save({ defaultPath: 'VIctory-Suspect.toml', filters: [{ name: 'TOML', extensions: ['toml'] }] });
    if (path && (await attempt('preset_export', { name: path.split(/[\\/]/).pop().replace(/\.toml$/i, ''), path })) !== undefined) toast(say('done'));
  };
  const chosen = v.presets.some((p) => p.name === v.preset) ? v.preset : 'custom';
  const active = h('select', { 'aria-label': say('presets_active'), 'data-focus': 'preset', disabled: v.running, onchange: (e) => (e.target.value === 'custom' ? draw() : settingsDo('preset_apply', { name: e.target.value })) },
    [...(chosen === 'custom' ? [['custom', say('p_custom')]] : []), ...v.presets.map((p) => [p.name, presetName(p.name)])].map(([name, text]) => h('option', { value: name, selected: name === chosen }, text)));
  return [head('presets'), h('div', { class: 'stack' }, optionNews(),
    rowsPanel(say('presets_title'), say('presets_text'), optionRow(say('presets_active'), null, active), shareRows(),
      optionRow(say('presets_local'), own.length ? say('presets_count', own.length) : say('presets_none'), goesTo(say('open_folder'), () => attempt('open_folder', { which: 'presets' }))),
      actionsRow(btn(say('preset_save'), save, 'primary'), btn(say('preset_import'), bring, 'quiet'), btn(say('preset_export'), give, 'quiet'))),
    fold('more', say('pro_more'),
    panel(say('presets_engine'), say('presets_engine_sub'), engines.map((p) => optionRow(presetName(p.name), has(`prd_${p.name}`) && say(`prd_${p.name}`), use(p)))),
    own.length > 0 && panel(say('presets_own'), say('presets_own_sub'), own.map((p) => optionRow(p.name, say(p.options === 1 ? 'preset_options_1' : 'preset_options', p.options), h('div', { class: 'row-flex' }, use(p), btn(say('yes_delete'), async () => { if (await ask(say('preset_q', p.name), { yes: say('yes_delete'), danger: true })) await settingsDo('preset_forget', { name: p.name }); }, 'quiet danger'))))),
    more.length > 0 && panel(sectionTitle('more'), null, optionRows(more)),
    panel(say('copies'), say('copies_sub'), h('div', { class: 'row-flex', style: 'margin-bottom:12px' }, btn(say('copy_make'), async () => {
      const note = await dialog(say('copy_note'), { input: '' });
      if (note != null) await again('snapshot_make', { note }, say('done'));
    }, 'primary')),
      copies.map((c) => h('div', { class: 'opt' }, h('div', null, h('div', { class: 'name' }, when(c.made), ' ', h('span', { class: 'tag' }, say(`copy_${c.kind}`))), h('div', { class: 'hint' }, [c.note, c.differs.length ? say(c.differs.length === 1 ? 'copy_differs_1' : 'copy_differs', c.differs.length) : say('copy_same')].filter(Boolean).join(' · ')),
        c.differs.length > 0 && h('details', { class: 'hint' }, h('summary', null, say('copy_see')), differences(c.differs))),
        h('div', { class: 'row-flex' }, btn(say('copy_use'), async () => { if (await ask(say('copy_q'), { yes: say('copy_use') })) await again('snapshot_restore', { id: c.id }, say('done')); }, '', { disabled: v.running || !c.differs.length }), btn(say('yes_delete'), async () => { if (await ask(say('copy_delete_q'), { yes: say('yes_delete'), danger: true })) await again('snapshot_remove', { id: c.id }); }, 'quiet danger')))),
      !copies.length && h('p', { class: 'note' }, say('copies_none'))),
    broughtPanel()))];
};

/** What came from the settings of the earlier engines, once, and what has no place in the new file. */
function broughtPanel() {
  const r = S.view.brought;
  if (!r || (!r.brought.length && !r.left.length)) return null;
  const old = (o) => (has(`o_${o.old}`) ? say(`o_${o.old}`) : has(`x_${o.old}`) ? say(`x_${o.old}`) : o.old);
  const row = (b) => optionById(b.id);
  return h('details', { class: 'panel' }, h('summary', null, h('h2', { style: 'display:inline' }, say('brought'))), h('p', { class: 'sub', style: 'margin:8px 0' }, say('brought_sub', when(r.at))),
    r.left.length > 0 && h('div', null, h('h3', { class: 'o-h3' }, say('brought_left')), h('ul', { class: 'checks' }, r.left.map((l) => h('li', { class: 'warn-c' }, icon('info'), h('span', null, `${old(l)}${l.value ? `: ${value(l.value)}` : ''} · ${say(`left_${l.why}`)}`))))),
    r.brought.length > 0 && h('div', null, h('h3', { class: 'o-h3' }, say('brought_here')), h('ul', { class: 'o-diff' }, r.brought.map((b) => h('li', null, `${nameOf(b.id)}: ${row(b) ? wordOf(row(b), b.word) : b.word}`)))),
    r.copies && h('p', { class: 'path', style: 'margin-top:10px' }, r.copies));
}
