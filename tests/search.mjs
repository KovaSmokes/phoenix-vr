// The search and the help answers, without a window: node tests/search.mjs
import fs from 'node:fs'; import vm from 'node:vm'; import assert from 'node:assert/strict';
const html = () => ''; const c = vm.createContext({ console, html, addEventListener() {}, window: { htmPreact: { html, render() {}, Component: class {} }, addEventListener() {} }, document: { createElement: () => ({}), head: { append() {}, appendChild: (x) => x }, documentElement: { style: {} } }, navigator: {} });
for (const f of ['app', 'kit', 'pages/home', 'pages/find']) vm.runInContext(fs.readFileSync(new URL(`../ui/${f}.js`, import.meta.url), 'utf8'), c, { filename: f });
const get = (n) => vm.runInContext(n, c); const plain = (x) => JSON.parse(JSON.stringify(x));
const rank = get('findRank'); const score = get('findScore'); const match = get('helpMatch'); const HELP = get('HELP'); const checks = get('homeChecks');
const n = (name, note = 'Look', words = '') => ({ name, note, words }); const names = (q, all) => plain(rank(all, q)).flatMap((g) => g.items.map((x) => x.name));
// Name start, then word start, then somewhere inside, then the hidden words.
assert.deepEqual(names('art', [n('Smart lines'), n('Colors', 'Look', 'artist'), n('Show the artist'), n('Artist first')]), ['Artist first', 'Show the artist', 'Smart lines', 'Colors']);
assert.equal(score(n('Heart rate'), 'heart rate'), 0); assert.equal(score(n('My heart rate'), 'heart ra'), 1); assert.equal(score(n('Heart rate'), 'rate heart'), 3); assert.equal(score(n('Heart rate'), 'heart zebra'), -1); assert.equal(score(n('Heart rate'), '  '), -1);
// Pages come first when two match as well. Groups follow their best match. Nothing shows twice.
const all = [n('Music', 'Settings'), n('Music', 'Page'), n('Music', 'Page'), n('Skip this song', 'Action', 'next music'), n('The music is gone', 'Help')];
assert.deepEqual(plain(rank(all, 'music')).map((g) => [g.name, g.items.length]), [['Pages', 1], ['Settings', 1], ['Answers', 1], ['Do it now', 1]]);
// A slip of the finger is fine, but only when nothing fits exactly. Accents and quotes don't matter.
assert.deepEqual(names('lyrisc', [n('Lyrics'), n('Look')]), ['Lyrics']); assert.deepEqual(names('wether', [n('Weather')]), ['Weather']); assert.deepEqual(names('cafe', [n('Café')]), ['Café']); assert.deepEqual(names('xqzw', [n('Weather')]), []); assert.deepEqual(names('((', [n('Weather')]), []);
assert.ok(plain(rank(Array.from({ length: 900 }, (_, i) => n('Line ' + i, 'Settings')), 'line'))[0].items.length <= 8);
// Questions the way people type them.
const first = (q) => (plain(match(HELP, q))[0] || {}).id;
for (const [q, id] of Object.entries({ 'why is my song not showing?': 'song', 'nothing shows in vrchat': 'osc', 'osc not working': 'osc', 'how do i connect my garmin watch': 'heart', 'my friends cant see my chatbox': 'others', 'text keeps flickering': 'replace', 'too long': 'room', 'lyrics are too late': 'timing', 'no lyrics': 'lyrics', 'do i need spotify premium': 'spotify', 'how to go afk': 'afk', 'hotkey for mute': 'hotkeys', 'weather in celsius': 'weather', 'change order of lines': 'order', 'quest without pc': 'quest', 'square boxes instead of emoji': 'boxes', 'is it private': 'private', 'dark theme': 'theme', 'start with windows': 'start', 'it crashed': 'crash', 'tiktok viewers': 'tiktok', 'mute button doesn’t work': 'mic', 'fps not showing': 'gear', 'new version': 'update', 'spotfy': 'spotify', 'too slow': 'slow', 'big buttons': 'simple', 'write my own message': 'messages' })) assert.equal(first(q), id, `${q} gave ${first(q)}`);
assert.equal(match(HELP, 'the of my').length, 0); assert.equal(match(HELP, 'zxqv').length, 0); assert.equal(new Set(plain(HELP).map((h) => h.id)).size, HELP.length); assert.equal(HELP.filter((h) => h.guide).length, 5); assert.ok(HELP.every((h) => h.text || h.steps));
// The checks on Home.
const ok = () => ({ s: { sending: true, features: [{ id: 'status', on: true }], status: { sets: [{ messages: ['hi'] }] }, weather: { label: '' }, heart: { address: '' } }, l: { vrchat: true, dropped: [], hr: { state: 'off', bpm: null }, spot: {}, keys: { bad: [] }, update: { phase: 'latest' } } });
const see = (fn) => { const o = ok(); fn && fn(o.s, o.l); return plain(checks({}, o.s, o.l)).map((x) => x.id); };
assert.deepEqual(see(), []); assert.deepEqual(see((s) => { s.sending = false; }), ['off']); assert.deepEqual(see((s) => { s.features[0].on = false; }), ['empty']); assert.deepEqual(see((s, l) => { l.other = true; l.away = true; l.dropped = ['music']; }), ['other', 'away', 'full']); assert.deepEqual(see((s) => { s.features.push({ id: 'heart', on: true }, { id: 'weather', on: true }); }), ['town', 'heart']); assert.deepEqual(see((s, l) => { l.vrchat = false; l.quest = true; }), []); assert.deepEqual(see((s, l) => { l.x = { hub: { rest: { due: true }, water: { due: false } } }; }), ['rest']); assert.deepEqual(see((s, l) => { delete l.keys; l.quest = true; }), []);
console.log('search, help and checks: fine');
