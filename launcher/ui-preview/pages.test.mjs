// SPDX-License-Identifier: GPL-3.0-or-later
// `node ui-preview/pages.test.mjs <options.json>`: draws every page of the window with the engine's present
// options (the launcher's test `every_option_is_on_a_page_of_the_window` writes them and runs this) and checks
// that each option is reached, that nothing lacks its words, and that a choice asks for what it should.
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';
import { Element_, makeDocument } from './dom.mjs';

const at = (path) => fileURLToPath(new URL(path, import.meta.url));
const text = (path) => readFileSync(at(path), 'utf8');
const rows = JSON.parse(readFileSync(process.argv[2] || at('options.json'), 'utf8'));

/** A window with the scripts loaded and a home that answers as `query` says (mock.js). */
async function open(query) {
  const document = makeDocument();
  const copied = [];
  const clipboard = { writeText: async (t) => { if (query.includes('noclipboard')) throw new Error('refused'); copied.push(t); } };
  const context = vm.createContext({ document, console, URLSearchParams, structuredClone, setTimeout, clearTimeout, CSS: { escape: (s) => s }, navigator: { language: 'es', clipboard }, location: { search: query }, localStorage: { getItem: () => null, setItem() {} }, Image: class { decode() { return Promise.resolve(); } } });
  context.window = context;
  context.addEventListener = () => {};
  context.SuspectMotion = { capture() {}, mount() {} };
  context.PREVIEW_OPTIONS = rows;
  for (const id of ['nav', 'main', 'toasts', 'modal', 'vs-settings', 'tb-version', 'music-key', 'music-box', 'splash', 'splash-text', 'btn-min', 'btn-max', 'btn-close']) {
    const el = new Element_('div');
    el.id = id;
    document.body.append(el);
  }
  const run = (name, source = text(name)) => vm.runInContext(source, context, { filename: name });
  run('mock.js');
  for (const name of ['i18n.js', 'options.js', 'locales.js', 'picture.js', 'settings.js', 'share.js', 'tools.js', 'prepare.js']) run(`../ui/${name}`);
  // The window's own start needs its page; here each part is asked for by itself.
  run('../ui/app.js', `${text('../ui/app.js').split('\nstart().catch(')[0]}\nglobalThis.app = { S, PAGES, ORDER, TOML_ONLY, TEXT, OPTION_TEXT, WORD_TEXT, KEY_TEXT, REASON_TEXT, framesWord, pageOf, pageThere, go, draw, reload, prep, prepareEnded, countTo, playText, playButton, checkLine, doPlay, initMusic, applyLanguage, errorText, loadView, placeOf, offered, modeSize };`);
  const missing = new Set();
  const words = context.TEXT;
  context.TEXT = new Proxy(words, { get: (o, k) => { if (!(k in o)) missing.add(String(k)); return o[k]; } });
  const { app } = context;
  app.S.musicInit = true;
  await app.reload();
  return { ...app, app, missing, document, copied, words, locales: context.SUSPECT_LOCALES, calls: context.PREVIEW_CALLS, main: document.getElementById('main'), use: (lang) => { context.PREVIEW_LANG = lang; app.applyLanguage(lang); } };
}
const drawn = (main) => main.querySelectorAll('[data-option]').map((el) => el.getAttribute('data-option'));

// ---- every option is reached ----

const later = await open('?later&menu&bad&updates');
assert.equal(later.S.boot.settings_file, 'suspect.toml');
later.S.raw = true;
const place = new Map();
for (const page of later.ORDER) {
  await later.go(page);
  assert.equal(later.S.page, page);
  assert.ok(later.main.textContent.length > 40, `${page} is empty`);
  if (page === 'options') {
    assert.deepEqual([...drawn(later.main)].sort(), rows.filter(later.offered).map((r) => r.id).sort(), 'every option is in the search');
    continue;
  }
  for (const id of drawn(later.main)) {
    assert.ok(!place.has(id), `${id} is on ${place.get(id)} and on ${page}`);
    place.set(id, page);
  }
}
// The graphics presets are a list of their own, with what each one is.
const lost = rows.filter((r) => later.offered(r) && !place.has(r.id) && r.id !== 'meta.profile').map((r) => r.id);
assert.deepEqual(lost, [], 'options on no page');
for (const r of rows) assert.ok(later.pageThere(later.placeOf(r)[0]) && later.ORDER.includes(later.placeOf(r)[0]), `${r.id}: a page that is there`);
// One that this window does not know yet is on the page of its group.
assert.deepEqual([...later.placeOf({ id: 'graphics.something_new', group: 'graphics' })], ['graphics', 'more']);
assert.deepEqual([...later.placeOf({ id: 'other.thing', group: 'a new group' })], ['options', 'more']);

// ---- words ----

for (const r of rows.filter(later.offered)) {
  const words = later.OPTION_TEXT[r.id];
  assert.ok(words?.[0] && words[2] && (words[1] || r.about), `${r.id} lacks its name or words in ui/options.js`);
  for (const w of r.choices) {
    const plain = /^[-+]?[\d./]+(x\d*|%)?$/.test(w) || /^\d+x\d+$/.test(w) || /^([A-Z\d]|[LR]B|F\d+)$/.test(w);
    assert.ok(plain || later.WORD_TEXT[w] || later.WORD_TEXT[`${r.id}=${w}`], `${r.id}: the word "${w}" lacks its text in ui/options.js`);
  }
}
// What changes nothing in the engine, and what only the other edition has, is offered on no page.
const offeredBy = text('../../engine/crates/suspect-settings-core/src/offered.rs').split('const WORDS')[0];
const hidden = [...offeredBy.matchAll(/^\s*\("([\w.]+)", "(\w+)"\),$/gm)].map((m) => `${m[1]}.${m[2]}`);
assert.ok(hidden.includes('graphics.shader_replace') && hidden.length >= 10, 'the options left out were not found');
for (const id of hidden) {
  assert.ok(!rows.some((r) => r.id === id), `${id}: not offered`);
  assert.ok(!text('../ui/settings.js').includes(`'${id}'`), `${id} is on no page`);
}
// The achievements' own switch has its words for when the engine keeps them.
for (const id of Object.keys(later.OPTION_TEXT)) assert.ok(rows.some((r) => r.id === id) || id === 'achievements.enabled', `${id} is not offered any more`);
// What the engine has nothing for among the keys is no option, and has a name for the line that says it.
const keyboard = text('../../engine/crates/suspect-settings-core/src/keyboard.rs').split('#[cfg(test)]')[0];
const unused = [...keyboard.split('not_there! {')[1].split('\n}')[0].matchAll(/^\s*"([\w.]+)" "(\w+)",$/gm)].map((m) => `${m[1]}.${m[2]}`);
assert.ok(unused.includes('controls.bindings.walk') && unused.length >= 20, 'the keys left out were not found');
unused.push(...[...keyboard.matchAll(/lost\.push\("([\w.]+)"\)/g)].map((m) => m[1]));
assert.ok(unused.includes('controls.prompts') && unused.includes('controls.wheel_invert'));
assert.ok(!rows.find((r) => r.id === 'controls.prompts').choices.includes('steam'));
for (const id of unused) {
  assert.ok(id === 'controls.prompts' || !rows.some((r) => r.id === id), `${id}: not offered`);
  assert.ok(later.KEY_TEXT[id.split('.').at(-1)]?.every(Boolean), `${id} lacks its name in ui/options.js`);
}
const resolver = text('../../engine/crates/suspect-settings-core/src/pipeline.rs').split('#[cfg(test)]')[0];
const reasons = [...resolver.matchAll(/^\s*(?:Some\(|\(?.*, Some\(|return FeatureTruth::blocked\(requested, )?"([A-Z][^"]{20,})"/gm)].map((m) => m[1]);
assert.ok(reasons.length >= 5, 'the reasons of the resolver were not found');
for (const r of reasons) assert.ok(later.REASON_TEXT[r], `the reason "${r}" lacks its text in ui/options.js`);
// Nothing in the window speaks of what only an NVIDIA card has. What is for that card is said in its own words alone.
const elsewhere = /DLSS|Reflex|Frame Warp|Ray Reconstruction|G-SYNC|\bRTX\b|\bGTX\b|NVAPI|MFG|Streamline|\bNIS\b/i;
const maker = new Set(['c_nvidia_pc', 'e_nvidia_pc', 'e_other_edition', 'nv_get']);
const everything = [...Object.entries(later.words).map(([k, pair]) => [k, pair.join(' ')]), ...Object.entries(later.locales).flatMap(([lang, texts]) => Object.entries(texts).map(([k, t]) => [k, `${lang}: ${t}`])),
  ...[later.OPTION_TEXT, later.WORD_TEXT, later.REASON_TEXT].flatMap((list) => Object.entries(list).map(([k, t]) => [k, t.join(' ')]))];
for (const [k, t] of everything) assert.ok(!elsewhere.test(t) && (!/nvidia/i.test(t) || maker.has(k)), `${k}: ${t}`);
for (const [k, pair] of Object.entries(later.words)) assert.ok(Array.isArray(pair) && pair.length === 2 && pair.every((t) => typeof t === 'string' && t), `${k}: English and Spanish`);
// The other languages have the same texts each, none that the window does not know, with the same places to fill.
const translated = Object.keys(later.locales.fr).sort();
const fills = (t) => [...new Set(t.match(/\{\d\}/g))].sort().join();
for (const [lang, texts] of Object.entries(later.locales)) {
  assert.deepEqual(Object.keys(texts).sort(), translated, lang);
  for (const [k, t] of Object.entries(texts)) assert.ok(t && later.words[k] && fills(t) === fills(later.words[k][0]), `${lang} ${k}`);
}

// The codes the program answers a failure with.
const rust = '../src-tauri/src/';
const sources = ['community.rs', 'community/kerosene.rs', 'community/packages.rs', 'mods.rs', 'old_keys.rs', 'settings.rs', 'settings/share.rs', 'toml_start.rs', 'toml_start/ready.rs', ...readdirSync(at(`${rust}tools`)).filter((f) => f.endsWith('.rs')).map((f) => `tools/${f}`)];
// (with vehicles of Vehicle Workshop the page says why VISE stays, `mm_needed`)
const inside = new Set(['no folder', 'encoding', 'no name', 'vise_cars']);
for (const file of sources) {
  const code = text(rust + file).split('#[cfg(test)]')[0];
  for (const m of code.matchAll(/(?:Err|ok_or|map_err\(\|\w*\|)\s*\(?\s*(?:format!\()?"([a-z][a-z_ ]+?)(?::\{?[^"]*)?"/g)) {
    if (!inside.has(m[1])) assert.ok(`e_${m[1]}` in later.words, `${file}: the error "${m[1]}" has no text`);
  }
}

// ---- languages, and the engines of before ----

for (const query of ['?later&menu&rich&updates&stable', '?later&card=9070&dlc&pair', '?later&card=nvidia', '?later&card=none&release=', '?later&running', '?later&shaders=none', '?later&shaders=partly', '?menu&bad&stable', '?new', '?new&updates', '?card=6600&uw&release=25.1.1']) {
  const w = await open(query);
  for (const lang of ['en', 'es', 'ar']) {
    w.use(lang);
    for (const page of w.ORDER.filter(w.pageThere)) {
      await w.go(page);
      assert.equal(w.S.page, page, `${query} ${lang}`);
      const said = w.main.textContent;
      assert.ok(!/undefined|\[object|NaN|\{\d\}/.test(said), `${query} ${lang} ${page}: ${said.match(/.{0,60}(undefined|\[object|NaN|\{\d\}).{0,60}/)?.[0]}`);
    }
  }
  assert.deepEqual([...w.missing].filter((k) => k !== 'undefined'), [], `${query}: keys without a text`);
  if (!query.includes('later')) {
    // (with no engine yet they are there, and say that they wait for one)
    for (const page of w.TOML_ONLY) assert.equal(w.pageThere(page), query.includes('new'), `${page} is of the later engines`);
    await w.go('graphics');
    assert.equal(drawn(w.main).length, 0);
    const old = w.main.textContent.includes(w.words.o_heat_haze[1]) || w.main.textContent.includes(w.words.o_heat_haze[0]) || w.main.querySelectorAll('.g-row').length > 0;
    assert.equal(old, !query.includes('new'), `${query}: the rows of the earlier engines only with one of them`);
  }
}
{
  // No row of the earlier engines beside the later ones' options.
  await later.go('performance');
  assert.ok(!later.main.textContent.includes(later.words.exp[1]) && !later.main.textContent.includes(later.words.vram_guard[1]));
}

// ---- a PC without a Radeon ----

for (const [query, there] of [['?later&card=nvidia', true], ['?later&card=none', true], ['?new&card=nvidia', true], ['?new&updates&card=none', true], ['?later', false], ['?new', false]]) {
  const w = await open(query);

  for (const lang of ['en', 'es', 'fr', 'pt', 'ru', 'de', 'ro', 'ar', 'it', 'tr', 'pl', 'zh', 'ja']) {
    w.use(lang);
    await w.go('play');
    const words = ['nv_none', 'nv_get'].map((k) => w.locales[lang]?.[k] || w.words[k][lang === 'es' ? 1 : 0]);
    const box = w.document.createElement('div');
    box.append(...w.playButton());
    const button = box.querySelector('.vs-nvidia');
    assert.equal(!!button, there, `${query} ${lang}`);
    if (!there) continue;
    assert.equal(box.querySelectorAll('button').length, 1, `${query} ${lang}: nothing else to press`);
    for (const text of words) assert.ok(button.textContent.includes(text), `${query} ${lang}: ${text}`);
    assert.equal(w.playText(), words[0]);
    const before = w.calls.length;
    await button.fire('click');
    assert.equal([...w.calls].slice(before).filter((c) => c[0] === 'open_link').map((c) => c[1].which).join(), 'nvidia', `${query} ${lang}`);
    // The list of what is checked before the start has the same way out.
    const line = w.checkLine(w.S.checks.find((c) => ['nvidia_pc', 'no_radeon'].includes(c.code)));
    assert.equal(line.querySelector('button').textContent, words[1], `${query} ${lang}`);
  }
}
// ---- the page of the Radeon ----

for (const query of ['?later', '?', '?later&card=6600']) {
  const w = await open(query);
  w.use('en');
  await w.go('radeon');
  const words = w.main.querySelectorAll('option').map((o) => o.textContent);
  assert.ok(words.some((t) => /FSR/.test(t)), `${query}: FSR`);
  // The shaders of a later engine are made in its own window.
  await w.go('settings');
  assert.equal(w.main.textContent.includes(w.words.sc_prepare_note[0]), !query.includes('later'), `${query}: a preparation before the start`);
}
{
  // The first list names the generator beside each multiplier, but not the one that the engine takes by itself: FSR, which makes 2x.
  const w = await open('?later');
  w.use('en');
  await w.go('radeon');
  const row = w.S.view.rows.find((r) => r.id === 'graphics.fg_multiplier');
  const shown = (generator) => row.choices.map((word) => w.framesWord(word, generator));
  assert.deepEqual([...shown('auto')], ['Off', '2×']);
  assert.deepEqual([...shown('mvfg')].at(-1), 'MVFG 2×');
}
// What is said of the driver: the release that AMD's installer noted, else Windows' number and no guess.
for (const [query, code, ...fill] of [['?later&bad', 'driver', '26.12.1'], ['?later&release=25.1.1', 'driver_low', '25.1.1', '26.12.1'], ['?later&release=', 'driver_unknown', '32.0.23027.1002', '26.12.1']]) {
  const w = await open(query);
  w.use('en');
  await w.go('play');
  const said = fill.reduce((t, v, i) => t.replace(`{${i}}`, v), w.words[`c_${code}`][0]);
  assert.ok(w.main.textContent.includes(said), `${query}: ${said}`);
}

// ---- the copies of the saved games ----

{
  const w = await open('?later&menu&rich&bad');
  w.use('en');
  await w.go('saves');
  const days = w.main.querySelectorAll('tbody');
  const lines = days.map((d) => d.querySelectorAll('tr').slice(1).map((r) => r.querySelector('td').textContent));
  const [played, automatic] = [w.words.saves_played[0], w.words.saves_auto[0]];
  assert.deepEqual(lines, [[played, `Before choosing another saved game${automatic}`], [played, 'Before the bank'], [played], [`Before update${automatic}`]], 'by day, the newest first');
  const titles = days.map((d) => d.querySelector('th').textContent);
  assert.deepEqual(titles.slice(0, 2), [w.words.saves_today[0], w.words.saves_yesterday[0]]);
  assert.ok(titles.slice(2).every((t) => new RegExp(`\\b20\\d\\d$`).test(t)), `older days by their date: ${titles}`);
  assert.ok(w.main.textContent.includes('(os error 112)'), 'why the last one could not be made');

  // Going back is asked first, says of when the copy is, and hands over that one.
  const back = days[1].querySelector('button');
  assert.equal(back.textContent, w.words.saves_back[0]);
  const answered = back.fire('click');
  const modal = w.document.getElementById('modal');
  assert.match(modal.textContent, new RegExp(`${played}, .*20\\d\\d.*\\d:\\d\\d`));
  await modal.querySelectorAll('button').at(-1).fire('click');
  await answered;
  assert.deepEqual(JSON.parse(JSON.stringify(w.calls.filter(([name]) => name === 'saves_do'))), [['saves_do', { what: 'restore', id: 'play-2-0' }]]);

  await w.go('play');
  assert.ok(w.main.textContent.includes('11\u00a0GB free and the game takes about 18\u00a0GB'), 'the memory that is left and what the game takes');
  const none = await open('?new');
  await none.go('saves');
  assert.equal(none.main.querySelectorAll('tbody').length, 0);
}

// ---- the menu in the game ----

{
  const words = later.words;
  const mods = async (query) => {
    const w = await open(query);
    w.use('en');
    await w.go('mods');
    const menu = () => w.main.querySelector('section.panel');
    return { ...w, menu, state: () => menu().querySelector('[role=status]')?.textContent ?? '', put: () => menu().querySelectorAll('button').find((b) => b.textContent === words.mm_put[0]) };
  };
  const held = 'vise_shared:VISE conflict: xinput1_4.dll';
  for (const [query, state, offered] of [
    ['?later&menu&vise', words.mm_ready[0], false],
    ['?later&menu', words.mm_next[0], true],
    [`?later&menu&menuproblem=${held}`, words.e_vise_shared[0].replace('{0}', 'VISE conflict: xinput1_4.dll'), true],
    // The menu of before is still there: this one waits.
    ['?later&menu&menuproblem=mods:in use', words.e_mods[0].replace('{0}', 'in use'), false],
    ['?later&vise&radio&menuproblem=mod_changed', words.mm_needed[0], false],
    ['?later&vise&radio=off&menuproblem=mod_changed', words.mm_stuck[0], false],
    ['?later&vise&kerosene&menuproblem=mod_changed', words.mm_needed[0], false],
    ['?later&vise&kerosene&keroown', words.mm_needed[0], false],
    ['?later&vise&kerosene=off', '', false],
    ['?later&vise', '', false],
    ['?later', '', false],
    ['?new&menu', '', false],
  ]) {
    const w = await mods(query);
    assert.equal(w.state(), state, query);
    assert.equal(!!w.put(), offered, query);
    assert.deepEqual(w.main.querySelectorAll('h2').map((t) => t.textContent), ['SUSPECT Menu', ...['cm_title', 'mo_title', 'clean_title', 'cm_setup', 'mm_credits'].map((k) => words[k][0])], query);
    assert.equal(w.main.querySelectorAll('button').some((b) => b.textContent === words.mm_licences[0]), query.includes('&vise'), `${query}: its licences once they are there`);
  }
  // The button puts it there now; the switch is only noted, for the next start.
  const w = await mods('?later&menu');
  const asked = (name) => [...w.calls].filter((c) => c[0] === name).map((c) => JSON.parse(JSON.stringify(c[1])));
  await w.put().fire('click');
  assert.deepEqual(asked('community_bundle'), [{ tag: 'v2.0.0', action: 'shared' }]);
  assert.deepEqual([w.state(), w.put()], [words.mm_ready[0], undefined]);
  const box = w.menu().querySelector('input');
  box.checked = false;
  await box.fire('change');
  assert.deepEqual([asked('save_config').at(-1).config.mod_menu, asked('community_bundle').length, w.state()], [false, 1, '']);
}

// ---- preparing the shaders, and the PC turned off afterwards ----

{
  const words = later.words;
  const calls = (w, name) => [...w.calls].filter((c) => c[0] === name).map((c) => JSON.parse(JSON.stringify(c[1] ?? null)));
  const press = (el, label) => el.querySelectorAll('button').find((b) => b.textContent === label);
  const tick = () => new Promise((r) => setTimeout(r));
  const start = async (query, after) => {
    const w = await open(query);
    w.use('en');
    await w.go('play');
    const modal = w.document.getElementById('modal');
    const asking = press(w.main, words.prepare_now[0]).fire('click');
    await tick();
    const picks = modal.querySelectorAll('[data-after]');
    if (picks.length) {
      // Asked every time, with none of them chosen beforehand.
      assert.deepEqual(picks.map((b) => b.getAttribute('data-after')), ['tell', 'off', 'nothing']);
      assert.ok(picks.every((b) => b.getAttribute('aria-pressed') == null && !b.classList.contains('primary')));
      assert.equal(w.document.activeElement.textContent, words.cancel[0], 'Enter alone starts nothing');
      await (after ? picks.find((b) => b.getAttribute('data-after') === after) : press(modal, words.cancel[0])).fire('click');
    }
    await asking;
    return w;
  };
  const end = async (w, more) => {
    const ended = w.prepareEnded({ payload: { after: 'tell', made: 0, missing: null, error: '', off: false, ...more } });
    const box = w.document.getElementById('poweroff');
    if (more.off) {
      assert.ok(box, 'the countdown is on the screen before it is asked for');
      w.countTo({ payload: 41 });
      assert.equal(w.document.getElementById('poweroff-left').textContent, '41');
      const cancel = w.document.getElementById('poweroff-stop');
      assert.equal(cancel.textContent, words.poweroff_stop[0]);
      assert.ok(cancel.classList.contains('prep-stop'));
    } else assert.equal(box, null);
    await ended;
    w.S.engine = { state: 'idle' };
    await w.go('play');
    return w.main.querySelector('[role=status]')?.querySelector('span').textContent ?? '';
  };

  // A cancelled question starts nothing, and what was picked goes with that one preparation.
  let w = await start('?later&shaders=none', '');
  assert.equal(calls(w, 'prepare').length, 0);
  for (const after of ['off', 'nothing', 'tell']) {
    w = await start('?later&shaders=none', after);
    assert.deepEqual(calls(w, 'prepare'), [{ after }]);
    assert.equal(calls(w, 'save_config').length, 0, 'kept in no setting');
    assert.equal(w.playText(), words.prepare_running[0]);
    assert.equal(!!press(w.main, words.prepare_keep_on[0]), after === 'off');
  }
  // The PC can be left on while the shaders are still being made.
  w = await start('?later&shaders=partly', 'off');
  await press(w.main, words.prepare_keep_on[0]).fire('click');
  assert.deepEqual([calls(w, 'poweroff_cancel').length, w.prep.after, !!press(w.main, words.prepare_keep_on[0])], [1, 'tell', false]);

  // How it ended, and the countdown only when the program says so.
  w = await start('?later&shaders=none', 'tell');
  assert.equal(await end(w, { made: 60619, missing: 0 }), words.prepared_done[0].replace('{0}', '60,619'));
  assert.equal(calls(w, 'poweroff_count').length, 0);
  w = await start('?later&shaders=none', 'off');
  assert.equal(await end(w, { after: 'off', made: 60619, missing: 7 }), `${words.prepared_missing[0].replace('{0}', '60,619').replace('{1}', '7')} ${words.poweroff_stays[0]}`);
  assert.equal(calls(w, 'poweroff_count').length, 0);
  w = await start('?later&shaders=none', 'off');
  assert.ok((await end(w, { after: 'off', error: 'prepare_failed:0x00000001' })).endsWith(words.poweroff_stays[0]));
  assert.equal(calls(w, 'poweroff_count').length, 0);
  w = await start('?later&shaders=none', 'off');
  assert.equal(await end(w, { after: 'off', error: 'cancelled' }), '', 'who stopped it needs no word on it');
  assert.ok(w.main.textContent.includes(words.shaders_none[0]));
  assert.equal(calls(w, 'poweroff_count').length, 0);
  for (const [answer, said] of [['cancelled', 'poweroff_stays'], ['start', 'poweroff_busy'], ['game', 'poweroff_busy'], ['download', 'poweroff_busy'], ['work', 'poweroff_busy'], ['launcher', 'poweroff_launcher'], ['refused', 'poweroff_refused']]) {
    w = await start(`?later&shaders=none&poweroff=${answer}`, 'off');
    assert.ok((await end(w, { after: 'off', made: 9, missing: 0, off: true })).endsWith(words[said][0]), answer);
    assert.deepEqual([calls(w, 'poweroff_count').length, w.document.getElementById('poweroff')], [1, null]);
  }
  // Its large Cancel, and Escape.
  w = await start('?later&shaders=none', 'off');
  const counting = w.prepareEnded({ payload: { after: 'off', made: 9, missing: 0, error: '', off: true } });
  const stopped = w.document.getElementById('poweroff-stop').fire('click');
  for (const f of w.document.listeners.keydown) f({ key: 'Escape' });
  await Promise.all([counting, stopped]);
  assert.ok(calls(w, 'poweroff_cancel').length >= 2);

  // The game's window closed halfway: not prepared, whatever had been made.
  w = await start('?later&shaders=none', 'off');
  assert.equal(await end(w, { after: 'off', error: 'prepare_closed' }), `${words.prepared_failed[0].replace('{0}', words.e_prepare_closed[0])} ${words.poweroff_stays[0]}`);
  // The PC slept while they were being made: it stays on, and the window says when they are ready.
  w = await start('?later&shaders=none', 'off');
  w.countTo({ payload: null });
  assert.deepEqual([w.prep.after, !!press(w.main, words.prepare_keep_on[0])], ['tell', false]);

  // What was picked goes with that preparation alone: the game started after it says nothing of it.
  const said = () => [w.playText(), !!press(w.main, words.prepare_keep_on[0]), w.main.textContent.includes(words.prepare_then_off[0])];
  w = await start('?later&shaders=none', 'off');
  assert.deepEqual(said(), [words.prepare_running[0], true, true]);
  w.S.engine = { state: 'idle' };
  await w.doPlay(false);
  assert.deepEqual(said(), [words.play_build[0], false, false], 'an earlier preparation that never said how it ended');
  w = await start('?later&shaders=none&rich', 'off');
  await end(w, { after: 'off', error: 'prepare_closed' });
  await w.doPlay(false);
  assert.equal(w.prep.ended, null, 'and what is said of the last one goes away');
  w = await start('?later&shaders=none', 'off');
  w.S.engine = { state: 'idle' };
  await w.go('bench');
  await press(w.main, words.bench_run[0].replace('{0}', '4').replace('{1}', '4')).fire('click');
  assert.deepEqual(said(), [words.play_build[0], false, false], 'a run of a comparison neither');
  assert.match(text('../ui/app.js'), /S\.engine = \{ state: 'idle' \};\r?\n\s*prep\.after = '';\r?\n\s*S\.quick = null;/, 'the end of whatever ran ends it');

  // The engines from before 2.1.0 do not say whether everything was saved: the PC would stay on, so it is not offered.
  w = await open('?later&shaders=none&before210');
  w.use('en');
  await w.go('play');
  const modal = w.document.getElementById('modal');
  const asking = press(w.main, words.prepare_now[0]).fire('click');
  await tick();
  const off = modal.querySelector('[data-after=off]');
  assert.ok(off.disabled && off.textContent.includes(words.prepare_off_old[0]) && !off.textContent.includes(words.prepare_off_about[0]));
  await off.fire('click');
  assert.ok(!modal.hidden, 'pressing it chooses nothing');
  assert.ok(!modal.querySelector('[data-after=tell]').disabled);
  await modal.querySelector('[data-after=tell]').fire('click');
  await asking;
  assert.deepEqual(calls(w, 'prepare'), [{ after: 'tell' }]);
  // No text of the first page promises steps that the engine does not take.
  for (const key of ['shaders_none', 'prepare_first']) {
    for (const t of [...words[key], ...Object.values(w.locales).map((l) => l[key])]) assert.ok(!/\btwo\b|dos pasos|deux|duas|два|zwei|doi pa|خطوتين|due passi|iki|dwóch|两步|2つ/i.test(t), `${key}: ${t}`);
  }
  // One that did start in steps says what is left, on the first page.
  w = await open('?later&shaders=partly');
  w.use('en');
  await w.go('play');
  const left = w.main.querySelectorAll('.callout').find((c) => c.textContent.includes(words.shaders_partly[0]));
  assert.ok(press(left, words.prepare_now[0]));

  // An engine of before has its own preparation, followed by nothing.
  w = await open('?later&shaders=none');
  w.use('en');
  w.S.boot.shaders = '';
  await w.go('play');
  assert.ok(!w.main.querySelector('.callout')?.textContent.includes(words.shaders_none[0]), 'nothing to say about a cache like any other');
  assert.ok(press(w.main, words.prepare_now[0]), 'and it can be asked for all the same');
  w = await open('?menu');
  w.use('en');
  w.S.boot.prepared = false;
  await w.go('play');
  await press(w.main, words.prepare_now[0]).fire('click');
  assert.deepEqual(calls(w, 'prepare'), [{ after: 'nothing' }]);

  // The first of two steps says so, without a time; no other start does.
  const line = (e) => { w.S.engine = { state: 'preparing', stage: 'making', done: 10, total: 400, eta_s: null, ...e }; const box = w.document.createElement('div'); box.append(...w.playButton()); return box.querySelector('.note').textContent; };
  assert.equal(line({ step: 1 }), `${words.step_first[0]}: 10 / 400`);
  assert.equal(line({ step: 0 }), `${words.stage_making[0]}: 10 / 400`);
  for (const key of ['step_first', 'prepare_about', 'prepare_first', 'shaders_none', 'shaders_partly', 'play_first', 'play_build', 'prepare_running']) {
    for (const t of [...words[key], ...Object.values(w.locales).map((l) => l[key])]) assert.ok(!/\d+\s*(min|мин|dakik|دق|分|h\b|hour|hora)/i.test(t), `${key} promises no time: ${t}`);
  }
}

// ---- Kerosene ----

{
  const words = later.words;
  const mods = async (query) => {
    const w = await open(query);
    w.use('en');
    await w.go('mods');
    const panel = () => w.main.querySelectorAll('section.panel').find((p) => p.querySelector('h2')?.textContent === words.cm_title[0]);
    const button = (label) => panel().querySelectorAll('button').filter((b) => b.textContent === label);
    const modal = async (answer, label) => {
      const asks = w.document.getElementById('modal');
      const said = asks.textContent;
      await asks.querySelectorAll('button').find((b) => b.textContent === label).fire('click');
      await answer;
      return said;
    };
    const asked = (name) => [...w.calls].filter((c) => c[0] === name).map((c) => JSON.parse(JSON.stringify(c[1])));
    return { ...w, panel, button, modal, asked, box: () => panel().querySelectorAll('input') };
  };
  const off = (b) => !!b.disabled;

  // It is asked for, with the key that opens it, and goes in turned off.
  let w = await mods('?later&menu&vise');
  assert.equal(w.button(words.cm_get[0]).length, 3);
  assert.equal(w.button(words.cm_kero_remove[0]).length, 0);
  const said = await w.modal(w.button(words.cm_get[0])[2].fire('click'), words.cm_get[0]);
  assert.ok(said.includes(words.cm_kero_info[0].split('10 MB. ')[1].replace('{0}', 'F4')), said);
  assert.deepEqual(w.asked('community_install'), [{ tag: 'v2.0.0', which: 'kerosene' }]);
  assert.deepEqual([w.box().length, w.button(words.cm_kero_remove[0]).length], [1, 1]);
  assert.ok(!w.panel().textContent.includes(words.cm_kero_keys[0].split('{0}')[1]), 'off: no keys to say');
  w.box()[0].checked = true;
  await w.box()[0].fire('change');
  assert.deepEqual(w.asked('community_set'), [{ tag: 'v2.0.0', which: 'kerosene', loader: 'VISE', enable: true }]);
  assert.ok(w.panel().textContent.includes(words.cm_kero_keys[0].replace('{0}', 'F4')));
  const gone = await w.modal(w.button(words.cm_kero_remove[0])[0].fire('click'), words.cm_kero_remove[0]);
  assert.ok(gone.includes(words.cm_kero_remove_q[0]));
  assert.deepEqual(w.asked('community_remove'), [{ tag: 'v2.0.0', which: 'kerosene' }]);
  assert.deepEqual([w.box().length, w.button(words.cm_get[0]).length], [0, 3]);

  // Not without VISE, and not with the game open.
  w = await mods('?later&menu');
  assert.ok(w.button(words.cm_get[0]).every(off) && w.panel().textContent.includes(words.e_vise_first[0]));
  w = await mods('?later&vise&kerosene');
  w.S.boot.running = 'suspect';
  await w.draw(false);
  assert.ok(off(w.box()[0]) && w.button(words.cm_kero_remove[0]).every(off));
  // The NVIDIA edition's game has a folder of its own, and these files are not in it.
  w.S.boot.running = 'other';
  await w.draw(false);
  assert.ok(!off(w.box()[0]) && !w.button(words.cm_kero_remove[0]).some(off));
  // One of the player's own is only shown.
  w = await mods('?later&vise&kerosene&keroown');
  assert.ok(off(w.box()[0]) && w.panel().textContent.includes(words.cm_own[0]) && w.button(words.cm_kero_remove[0]).length === 0);
  // What is missing of ours is put back; what keeps it from working is said.
  w = await mods('?later&vise&kerosene=off&kerostate=bridge');
  assert.deepEqual([w.panel().textContent.includes(words.cm_bridge[0]), w.button(words.cm_get[0]).length, w.box().length], [true, 3, 0]);
  w = await mods('?later&vise&kerosene&kerohidden&kerooutside');
  assert.ok(w.panel().textContent.includes(words.cm_kero_hidden[0]) && w.panel().textContent.includes('mods\\ViceHook.dll'));
  assert.deepEqual([...w.missing].filter((k) => k !== 'undefined'), []);
}

// ---- mods of another engine ----

for (const query of ['?later&menu', '?later&menu&elsewhere']) {
  const w = await open(query);
  await w.go('mods');
  const [, there] = w.words.cm_elsewhere;
  assert.equal(w.main.textContent.includes(there.replace('{0}', 'v2.0.1')), query.includes('elsewhere'), query);
}

// ---- the settings as a short code ----

for (const query of ['?later&rich', '?later&running', '?later&noclipboard']) {
  const w = await open(query);
  w.use('en');
  await w.go('presets');
  const panel = () => w.main.querySelectorAll('section.panel').filter((s) => !s.classList.contains('o-news'))[0];
  const press = (key, ...fill) => panel().querySelectorAll('button').find((b) => b.textContent === w.words[key][0].replace('{0}', fill[0]));
  const said = (name) => [...w.calls].filter((c) => c[0] === name).map((c) => JSON.parse(JSON.stringify(c[1] ?? null)));
  assert.ok(panel().textContent.includes(w.words.share_title[0]) && panel().textContent.includes(w.words.share_bring[0]), 'in the first of its page');

  // The code is on the panel whether or not the clipboard takes it.
  await press('share_copy').fire('click');
  const code = panel().querySelector('pre').textContent;
  assert.match(code, /^VR1[0-9A-Z]+$/);
  assert.deepEqual(w.copied, query.includes('noclipboard') ? [] : [code]);
  assert.equal(w.document.getElementById('toasts').textContent.includes(code), !query.includes('noclipboard'));
  assert.equal(panel().textContent.includes('HUD scale'), query.includes('rich'), 'an option of F10 alone by its name');

  // Another player's: a whole message goes to the program as it was pasted.
  const look = async (text) => {
    const done = press('share_paste').fire('click');
    const modal = w.document.getElementById('modal');
    const field = modal.querySelector('input');
    assert.ok(Number(field.getAttribute('maxlength')) >= text.length, 'the field cuts nothing');
    field.value = text;
    await modal.querySelectorAll('button').at(-1).fire('click');
    await done;
  };
  const message = `${'try mine, '.repeat(29)}VR1CF7`.padEnd(300, '!');
  await look(message);
  assert.deepEqual(said('share_look'), [{ text: message }]);
  const list = panel().querySelectorAll('li').map((l) => l.textContent);
  assert.equal(list.length, 3);
  assert.ok(list[0].startsWith('Upscaler: ') || list[0].startsWith(`${w.OPTION_TEXT['graphics.upscaler'][3] || rows.find((r) => r.id === 'graphics.upscaler').label}: `), list[0]);
  assert.equal(list[0].includes('SUSPECT_UPSCALER'), query.includes('rich'), 'a variable that wins over it is said');
  assert.equal(list[2], 'HUD placement: Default → Screen edges');
  assert.ok(!/undefined|\{\d\}|graphics\./.test(panel().textContent), panel().textContent);
  assert.equal(panel().querySelector('pre'), null, 'one thing at a time');

  // With the game open it can only be looked at.
  assert.equal(!!press('apply').disabled, query.includes('running'));
  assert.equal(w.main.textContent.includes(w.words.opt_running[0]), query.includes('running'));
  if (query.includes('running')) continue;
  await press('apply').fire('click');
  assert.deepEqual(said('share_use'), [{ text: message }]);
  assert.equal(panel().querySelectorAll('li').length, 0);
  await press('opt_undo_do', w.words.share_undo[0]).fire('click');
  assert.equal(said('settings_undo').length, 1);

  // The same settings, a wrong code, and no code at all.
  await look(code);
  // With something of it left out, the player does not have the settings of the code.
  const [here, other] = query.includes('rich') ? ['share_no_change', 'share_same'] : ['share_same', 'share_no_change'];
  assert.ok(panel().textContent.includes(w.words[here][0]) && !panel().textContent.includes(w.words[other][0]) && !press('apply'));
  await press('ok').fire('click');
  assert.ok(!panel().textContent.includes(w.words[here][0]));
  await look('hello');
  assert.ok(w.document.getElementById('toasts').textContent.includes(w.words.e_share_none[0]));
  const looked = said('share_look').length;
  await look('  ');
  assert.equal(said('share_look').length, looked);

  // A code made before a change is not shown after it.
  await press('share_copy').fire('click');
  await w.main.querySelectorAll('button').find((b) => b.textContent === w.words.apply[0]).fire('click');
  assert.equal(panel().querySelector('pre'), null);
}

// ---- what a picture mode does with the player's resolution ----

{
  const changes = (w, from, to) => w.words.p_size[0].replace('{0}', from).replace('{1}', to);
  const keeps = (w, size) => w.words.p_size_own[0].replace('{0}', size);
  const said = (w) => Object.fromEntries(w.main.querySelectorAll('.card').filter((c) => c.getAttribute('data-focus')?.startsWith('picture-')).map((c) => [c.getAttribute('data-focus').slice(8), c.querySelector('.p-size')?.textContent ?? '']));
  const pick = async (w, mode) => {
    const list = w.main.querySelectorAll('.g-row').map((r) => r.querySelector('select')).filter(Boolean)[0];
    list.value = mode;
    await list.fire('change');
    return w.main.querySelector('.g-notes').textContent;
  };
  const sized = ['1080p-to-1440p', '1080p-upscaled', 'native-1440p'];
  for (const [query, change, keep] of [
    // The player's own size, on a monitor of 1920 × 1080.
    ['?later&size=1680x1050', ['1680 × 1050', '2560 × 1440'], '1680 × 1050'],
    // The monitor's, in pixels: a size nobody chose is not said to stay.
    ['?later', ['1920 × 1080', '2560 × 1440'], ''],
    // What it writes is what there is.
    ['?later&size=2560x1440', null, '2560 × 1440'],
  ]) {
    const w = await open(query);
    w.use('en');
    await w.go('graphics');
    const cards = said(w);
    for (const mode of sized) assert.equal(cards[mode], change ? changes(w, ...change) : '', `${query} ${mode}`);
    for (const mode of ['series-s', 'series-s-upscaled', 'series-x']) assert.equal(cards[mode], keep ? keeps(w, keep) : '', `${query} ${mode}`);
    assert.deepEqual([cards.custom, cards['ps5-pro']], ['', ''], `${query}: they say nothing of the size`);
    // In the first list it is said before "Apply".
    assert.equal(w.main.querySelector('.g-notes').textContent, '');
    assert.equal(await pick(w, 'native-1440p'), change ? changes(w, ...change) : '', query);
    assert.equal(await pick(w, 'series-x'), keep ? keeps(w, keep) : '', query);
    assert.equal(w.calls.filter((c) => c[0] === 'settings_change').length, 0, 'said before anything is written');
    // Beside its list among all the options, by what each one does.
    w.S.draft = null;
    await w.go('options');
    const line = w.main.querySelector('[data-option=suspect.picture_mode]').textContent;
    const names = (modes) => modes.map((m) => w.words[`p_${m}`][0]).join(' · ');
    if (change) assert.ok(line.includes(`${names(sized)}. ${changes(w, ...change)}`), line);
    assert.equal(line.includes(keep ? `${names(['series-s-upscaled', 'series-s', 'series-x'])}. ${keeps(w, keep)}` : w.words.p_size_own[0].split('{0}')[0]), !!keep, line);
    for (const lang of [...Object.keys(w.locales), 'es']) {
      w.use(lang);
      await w.go('graphics');
      const own = said(w)['series-x'];
      assert.ok(!keep || (own.includes(keep) && !own.includes('{0}')), `${lang}: ${own}`);
    }
  }
  // The main monitor, as the engine takes it.
  const w = await open('?later');
  w.use('en');
  await w.go('graphics');
  const { monitors, rows: options } = w.S.view;
  monitors[0] = { ...monitors[0], width: 3840, height: 2160 };
  monitors[1] = { ...monitors[1], width: 2560, height: 1440 };
  assert.equal(w.modeSize('native-1440p')[0], changes(w, '3840 × 2160', '2560 × 1440'));
  monitors[0] = { ...monitors[1], primary: true };
  assert.equal(w.modeSize('native-1440p'), null, 'it has 2560 × 1440 already');
  // Any screen has its own size, or with the ultrawide sizes off the largest of the game's that fits (`output` of engine_map.rs).
  const ultrawide = options.find((r) => r.id === 'suspect.ultrawide');
  for (const [width, height, drawn] of [
    [1366, 768, '1280 × 720'], [1600, 900, '1280 × 720'], [2880, 1620, '2560 × 1440'], [5120, 2880, '3840 × 2160'], [2256, 1504, '1920 × 1080'],
    [1024, 768, '1280 × 720'], [2560, 1600, '2560 × 1440'], [1920, 1200, '1920 × 1080'], [3440, 1440, '2560 × 1440'], [1680, 945, '1664 × 936'],
  ]) {
    monitors[0] = { ...monitors[0], width, height };
    for (const [word, size] of [['auto', `${width} × ${height}`], ['off', drawn]]) {
      ultrawide.value = word;
      assert.equal(w.modeSize('native-1440p')?.[0], size === '2560 × 1440' ? undefined : changes(w, size, '2560 × 1440'), `${width}x${height}, ultrawide ${word}`);
    }
  }
}

// ---- what a press asks for ----
const asked = (name) => later.calls.filter((c) => c[0] === name).map((c) => JSON.parse(JSON.stringify(c[1])));
const button = (label) => later.main.querySelectorAll('button').find((b) => b.textContent === label);
{
  later.use('en');
  await later.go('graphics');
  const line = later.main.querySelector('[data-option=graphics.vignette]');
  const box = line.querySelector('input');
  box.checked = false;
  await box.fire('change');
  assert.deepEqual(asked('settings_change').at(-1), { changes: [{ id: 'graphics.vignette', value: 'off' }] });
  // Its default is no choice: the key leaves the file.
  const again = later.main.querySelector('[data-option=graphics.vignette]').querySelector('input');
  again.checked = true;
  await again.fire('change');
  assert.deepEqual(asked('settings_change').at(-1), { changes: [{ id: 'graphics.vignette', value: null }] });
  // But an add-on's off is said: without its key one that is in the game folder comes back on.
  await later.go('settings');
  const addon = later.main.querySelector('[data-option=addons.ultimate_edition]').querySelector('input');
  addon.checked = false;
  await addon.fire('change');
  assert.deepEqual(asked('settings_change').at(-1), { changes: [{ id: 'addons.ultimate_edition', value: 'off' }] });
  const more = later.main.querySelector('[data-option=addons.extra_ids]').querySelector('input');
  more.value = '';
  await more.fire('change');
  assert.deepEqual(asked('settings_change').at(-1), { changes: [{ id: 'addons.extra_ids', value: null }] });
  await later.go('graphics');

  // The first list of a page is written with one press, together.
  const before = asked('settings_change').length;
  const list = later.main.querySelectorAll('.g-row').map((r) => r.querySelector('select')).filter(Boolean);
  list[0].value = 'series-s';
  await list[0].fire('change');
  assert.equal(asked('settings_change').length, before, 'not before it is applied');
  assert.deepEqual({ ...later.S.draft }, { 'suspect.picture_mode': 'series-s' });
  await button(later.words.pro_apply[0]).fire('click');
  assert.deepEqual(asked('settings_change').at(-1), { changes: [{ id: 'suspect.picture_mode', value: 'series-s' }] });
  assert.equal(later.S.draft, null);

  // The search leaves what it finds.
  later.S.raw = false;
  await later.go('options');
  const find = later.main.querySelector('#o-find');
  find.value = 'motion blur';
  await find.fire('input');
  const left = later.main.querySelectorAll('.o-line').filter((l) => !l.hidden).map((l) => l.getAttribute('data-option'));
  assert.deepEqual(left.sort(), ['graphics.motion_blur', 'graphics.motion_blur_limit', 'graphics.motion_blur_scale']);
  assert.ok(!drawn(later.main).some((id) => id.startsWith('raw_block.')), 'the raw fields wait for their switch');
  later.use('es');
  await later.go('options');
  const spanish = later.main.querySelector('#o-find');
  spanish.value = 'nivel de NEGRO hdr';
  await spanish.fire('input');
  assert.deepEqual(later.main.querySelectorAll('.o-line').filter((l) => !l.hidden).map((l) => l.getAttribute('data-option')), ['suspect.game_hdr_black_level']);
  spanish.value = 'videos';
  await spanish.fire('input');
  assert.ok(later.main.querySelectorAll('.o-line').filter((l) => !l.hidden).some((l) => l.getAttribute('data-option') === 'graphics.movies'), 'with or without accents');
  later.use('en');

  // A number stays within its range.
  await later.go('performance');
  const limit = later.main.querySelector('[data-option=display.frame_rate]').querySelector('input');
  limit.value = '5000';
  await limit.fire('change');
  assert.deepEqual(asked('settings_change').at(-1), { changes: [{ id: 'display.frame_rate', value: '1000' }] });

  // The standard keys come back from the page of the keys, with a question and a way back beside them.
  await later.go('controls');
  assert.equal(button(later.words.opt_undo[0]), undefined, 'the last change was no key');
  const restored = button(later.words.keys_default_do[0]).fire('click');
  const question = later.document.getElementById('modal');
  assert.ok(question.textContent.includes(later.words.keys_default_q[0]));
  await question.querySelectorAll('button').at(-1).fire('click');
  await restored;
  assert.deepEqual(asked('settings_reset').at(-1), { ids: ['controls.preset'], every: false });
  await button(later.words.opt_undo[0]).fire('click');
  assert.equal(later.calls.filter((c) => c[0] === 'settings_undo').length, 1);
  // The keys of the player's file that the engine has nothing for are said in one line, and nothing where there are none.
  for (const [lang, line] of [['en', 'Of your keys, this engine does not use: Walk · Horn.'], ['es', 'De tus teclas, este motor no usa: Caminar · Claxon.']]) {
    for (const query of ['?later&rich', '?later']) {
      const w = await open(query);
      w.use(lang);
      await w.go('controls');
      assert.equal(w.main.textContent.includes(line), query.includes('rich'), `${query}: ${line}`);
      assert.equal(w.main.textContent.includes(line.split(':')[0]), query.includes('rich'), query);
    }
  }
  // Those of 1.x: which setting the game had is asked only when it decided them.
  for (const [query, buttons, about, pads] of [
    ['?later&rich', ['keys_old_default', 'keys_old_classic'], ['keys_old_sub'], ['default', 'classic']],
    ['?later&rich&ownkeys', ['keys_old_do'], ['keys_old_own', 'keys_old_part'], ['classic']],
    ['?later&rich&badkeys', [], ['keys_old_unread'], []],
    ['?later', [], [], []],
  ]) {
    const w = await open(query);
    w.use('en');
    await w.go('controls');
    const words = ['keys_old_default', 'keys_old_classic', 'keys_old_do', 'keys_old_sub', 'keys_old_own', 'keys_old_part', 'keys_old_unread', 'keys_old'];
    const shown = words.filter((k) => w.main.querySelectorAll('.opt').some((o) => o.textContent.includes(w.words[k][0])));
    assert.deepEqual(shown, words.filter((k) => [...buttons, ...about, ...(about.length ? ['keys_old'] : [])].includes(k)), query);
    for (const [at, label] of buttons.entries()) {
      const answered = w.main.querySelectorAll('button').find((b) => b.textContent === w.words[label][0]).fire('click');
      const modal = w.document.getElementById('modal');
      assert.ok(modal.textContent.includes(w.words.keys_old_q[0]), label);
      await modal.querySelectorAll('button').at(-1).fire('click');
      await answered;
      assert.deepEqual(JSON.parse(JSON.stringify(w.calls.filter((c) => c[0] === 'old_keys_bring').at(-1)[1])), { pad: pads[at] });
      assert.ok(w.main.querySelectorAll('button').some((b) => b.textContent === w.words.opt_undo[0]), 'and it can be undone there');
    }
  }
  // The settings the engine played well with can be put back: from Diagnostics, and beside the notice of a crash.
  const kept = await open('?later&bad&stable');
  kept.use('en');
  for (const page of ['diag', 'play']) {
    await kept.go(page);
    const press = kept.main.querySelectorAll('button').find((b) => b.textContent === kept.words.stable_go[0]);
    assert.ok(press && press.getAttribute('disabled') == null, `${page}: the way back to the stable settings`);
    const answered = press.fire('click');
    const modal = kept.document.getElementById('modal');
    assert.ok(modal.textContent.includes(kept.words.stable_q_later[0].split('{0}')[1]), `${page}: it says where the present ones stay`);
    await modal.querySelectorAll('button').at(-1).fire('click');
    await answered;
  }
  assert.equal(kept.calls.filter(([name]) => name === 'stable_restore').length, 2);

  await later.go('pc');
  assert.equal(asked('large_pages_allow').length + asked('pagefile_fix').length, 0, 'looking at a page changes nothing of Windows');
}

// ---- comparisons, the curve of a session, Intel's files ----

{
  const w = await open('?later&xess');
  w.use('en');
  const words = w.words;
  const button = (label) => w.main.querySelectorAll('button').find((b) => b.textContent === label);
  const field = (label) => w.main.querySelectorAll('.opt').find((o) => o.querySelector('.name')?.textContent === label).querySelector('select');
  const choose = async (label, value) => { const list = field(label); list.value = value; await list.fire('change'); };
  const made = () => JSON.parse(JSON.stringify(w.calls.filter(([name]) => name === 'bench_new').at(-1)[1].plan.variants));
  await w.go('bench');
  const listed = field(words.bench_option[0]).querySelectorAll('option').map((o) => o.value);
  for (const id of ['suspect.fps_mode', 'suspect.ray_tracing', 'suspect.ultrawide', 'suspect.anisotropy']) {
    assert.ok(listed.includes(id), `${id} can be compared`);
    await w.go('bench');
    await choose(words.bench_option[0], id);
    const row = rows.find((r) => r.id === id);
    const other = row.choices.at(-1) === row.default ? row.choices[0] : row.choices.at(-1);
    await choose('A', row.default);
    await choose('B', other);
    await button(words.bench_create[0]).fire('click');
    // The option by its id, that the launcher writes in the file of each side's runs: no variable stands for it.
    assert.deepEqual(made(), [{ name: 'A', set: {}, options: { [id]: row.default }, engine: '' }, { name: 'B', set: {}, options: { [id]: other }, engine: '' }], id);
  }
  // Sets of other options, and what does not change the measure, are not offered.
  for (const id of listed) assert.ok(!/picture_mode|game_hdr_|suspect\.monitor$/.test(id), `${id} says nothing in a comparison`);

  // The curve wears the colours of the window.
  await w.go('diag');
  const drawing = w.main.querySelector('.chart').querySelector('svg');
  assert.equal(drawing.querySelector('path').getAttribute('stroke'), 'var(--red-line)');
  const styles = readdirSync(at('../ui')).filter((f) => f.endsWith('.css')).map((f) => text(`../ui/${f}`)).join('\n');
  for (const mark of drawing.querySelectorAll('path,line')) {
    for (const paint of ['stroke', 'fill'].map((k) => mark.getAttribute(k)).filter((v) => v && v !== 'none')) {
      const name = /^var\((--[\w-]+)\)$/.exec(paint)?.[1];
      assert.ok(name && new RegExp(`${name}\\s*:`).test(styles), `${paint} is no colour of the window`);
    }
  }

  // Where Intel's files go is said only of an engine that lacks some.
  for (const [query, said] of [['?later&xess', false], ['?later', true]]) {
    const r = await open(query);
    r.use('en');
    await r.go('radeon');
    assert.equal(r.main.textContent.includes(words.xess_note[0]), said, query);
  }
  assert.deepEqual([...w.missing].filter((k) => k !== 'undefined'), []);
}
console.log(`${rows.length} options on ${new Set(place.values()).size} pages`);
