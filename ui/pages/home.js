// Home, simple mode and the first set-up.
const homeHi = (h) => (h >= 5 && h < 12 ? 'Good morning' : h >= 12 && h < 18 ? 'Good afternoon' : 'Good evening');
const homeSee = (a, s, l) => findPages(a, s, l).filter((p) => p.id !== 'home');
const homeLine = (l, id) => (l.notes[id] || '').replace(/\s*\n\s*/g, '  ');
// Only values the program really has. Anything unknown stays empty.
const homeToken = (a, k) => { const t = ((a.xl('talk') || {}).tokens || []).find((x) => x.key === k); return t && t.now ? String(t.now) : ''; };
const homeLong = (n) => (n < 60 ? 'under a minute' : (n >= 3600 ? Math.floor(n / 3600) + ' h ' : '') + (Math.floor(n / 60) % 60) + ' min');
const homeParts = (s) => s.features.filter((f) => F[f.id] && !LATER[f.id] && !f.id.startsWith('blank') && (f.id !== 'dabs' || (s.peak && s.peak.on)));
const homeSong = (l) => (l.media.title ? { ...l.media, cmd: 'media' } : l.spot.title ? { ...l.spot, cmd: 'spot' } : null);
const homeSay = (app, s, text) => { app.doX('talk', 'say', { text }); PX.toast(app, s.sending ? 'Sent' : 'Sending is off. Turn on Send to VRChat first.'); };
const homeCount = (n, one, many) => `${n} ${n === 1 ? one : many}`;

// What stands between the person and a working chatbox. c is the color of the dot, and hide says whether it can be put away.
const homeChecks = (app, s, l) => {
  const on = (id) => findOn(s, id); const tab = (tab, more) => () => app.setState({ tab, ...more }); const n = [];
  const add = (id, c, t, d, act, fn, hide) => n.push({ id, c, t, d, act, fn, hide });
  if (!s.sending) add('off', 'bad', 'Sending is off', 'Nobody sees your chatbox', 'Turn on', () => app.edit((x) => { x.sending = true; }));
  if (l.other && s.sending) add('other', 'bad', 'MagicChatbox is open too', 'The two keep replacing each other', 'What to do', () => app.setState({ ask: 'id:replace' }));
  if (!s.features.some((f) => f.on)) add('empty', 'bad', 'Your chatbox is empty', 'Nothing is turned on yet', 'Pick parts', () => findGo(app, 'chatbox'));
  if (l.away) add('away', 'warnc', 'You are shown as away', '', 'I’m back', () => send('away', { on: false }));
  if (l.dropped.length) add('full', 'warnc', 'Your chatbox is full', l.dropped.map((d) => (F[d] || [d])[0]).join(', ') + ' left out', 'Make room', () => findGo(app, 'chatbox'));
  if (on('music') && l.quest && !l.access) add('access', 'bad', 'Your music needs a permission', '', 'Open the setting', () => send('music_access'));
  if (on('status') && !s.status.sets.some((x) => x.messages.some((m) => m.trim()))) add('words', 'warnc', 'You have no messages yet', '', 'Write one', () => findGo(app, 'status'));
  if (on('weather') && !s.weather.label) add('town', 'warnc', 'The weather needs your town', '', 'Pick it', tab('options', { sec: 'weather' }));
  if (on('heart') && l.hr.state !== 'connected' && !l.hr.bpm) { if (!s.heart.address) add('heart', 'warnc', 'No heart rate device yet', '', 'Add one', () => findGo(app, 'heart'), true); else if (['lost', 'error', 'off'].includes(l.hr.state)) add('heartlost', 'warnc', 'Heart rate is not connected', l.hr.msg, 'Look', () => findGo(app, 'heart'), true); }
  if (on('spotify') && l.spot.state === 'error') add('spot', 'warnc', 'Spotify needs a look', l.spot.msg, 'Open', tab('options', { sec: 'spotify' }), true);
  if (l.keys && l.keys.bad.length) add('keys', 'warnc', homeCount(l.keys.bad.length, 'hotkey is', 'hotkeys are') + ' taken', 'Another app uses the same keys', 'Change', tab('options', { sec: 'hotkeys' }), true);
  const hub = (l.x && l.x.hub) || {}; [['rest', 'Time to stretch', 'I took one'], ['water', 'Time for some water', 'I had some']].forEach(([w, t, d]) => { if (hub[w] && hub[w].due) add(w, 'heart', t, '', d, () => app.doX('hub', 'took', { what: w })); });
  if (l.update.phase === 'ready') add('update', 'good', 'Version ' + l.update.to + ' is ready', '', 'See it', () => { send('update_tab'); app.setState({ tab: 'updates' }); });
  if (!l.quest && !l.vrchat) add('vrchat', 'off', 'VRChat is closed', 'Your chatbox shows once it is open', '', null, true);
  return n;
};

// The big buttons. Pages use their own name and picture, and these say it more like a person would.
const HOMESAY = { appearance: 'Change my look', chatbox: 'Build my chatbox', watch: 'Wrist watch', avatars: 'Find avatars', heart: 'Heart rate', options: 'Settings' };
const HOMESUB = {
  appearance: (a, s) => { const n = ((a.xl('looks') || {}).list || []).length; const f = ((a.xl('frame') || {}).list || []).length; return n && f ? `${n} looks, ${f} frames` : s.layout.id === 'plain' ? 'Looks and text' : s.layout.name; },
  chatbox: (a, s) => homeCount(homeParts(s).filter((f) => f.on).length, 'part on', 'parts on'),
  music: (a, s, l) => { const m = homeSong(l); return m ? m.title : 'Nothing playing'; },
  heart: (a, s, l) => (l.hr.bpm ? l.hr.bpm + ' bpm' : s.heart.address ? 'Not connected' : 'No device yet'),
  watch: (a) => ((a.x('watch') || {}).on ? 'On' : 'Off'),
  themes: (a, s) => s.theme.name || 'Your own', updates: (a, s, l) => (l.update.phase === 'ready' ? 'A new one is ready' : 'Version ' + l.version),
  addons: (a, s) => homeCount(homeParts(s).filter((f) => !f.on).length, 'more to turn on', 'more to turn on'), options: () => 'Every option', peak: () => 'Your Peak Pro', photos: () => 'Where you have been', myvr: () => 'Your time in VR'
};
// Buttons that do something at once instead of opening a page.
const HOMEDO = [
  ['do:afk', 'away', (l) => (l.away ? 'I’m back' : 'Go AFK'), (l) => (l.away ? 'You are away' : 'Away message'), (a, s, l) => send('away', { on: !l.away })],
  ['do:next', 'style', () => 'Next look', () => 'Try another one', (a) => a.doX('looks', 'next')], ['do:mic', 'voice', () => 'Mute mic', () => 'In VRChat', () => send('mic')],
  ['do:send', 'status', () => 'Chatbox on or off', (l, s) => (s.sending ? 'On' : 'Off'), (a) => a.edit((x) => { x.sending = !x.sending; })],
  ['do:play', 'music', (l) => (homeSong(l) && homeSong(l).playing ? 'Pause' : 'Play'), (l) => (homeSong(l) || { title: 'Nothing playing' }).title, (a, s, l) => { const m = homeSong(l); if (m) send(m.cmd, { do: 'play' }); else PX.toast(a, 'Nothing is playing'); }],
  ['do:skip', 'music', () => 'Skip song', () => 'The next one', (a, s, l) => { const m = homeSong(l); if (m) send(m.cmd, { do: 'next' }); else PX.toast(a, 'Nothing is playing'); }],
  ['do:clear', 'status', () => 'Clear', () => 'What I sent', () => send('clear')]
];
const HOMEUSUAL = ['appearance', 'chatbox', 'glide', 'watch', 'avatars', 'friends', 'myvr', 'photos', 'music', 'addons', 'heart', 'themes'];
const homeTiles = (app, s, l) => {
  const hide = app.x('shell').hide; const pages = homeSee(app, s, l).filter((p) => p.side !== false).map((p) => ({ id: p.id, art: p.art, t: HOMESAY[p.id] || p.name, d: HOMESUB[p.id] ? HOMESUB[p.id](app, s, l) : typeof p.sub === 'string' ? p.sub : '', fn: () => app.setState({ tab: p.id }) }));
  return [...pages, ...HOMEDO.map(([id, art, t, d, fn]) => ({ id, art, t: t(l), d: d(l, s), fn: () => fn(app, s, l) }))].map((x) => (hide && ['do:play', 'music'].includes(x.id) ? { ...x, d: 'Your player' } : x));
};
const homeQuick = (app, all) => { const own = app.x('shell').quick.map((id) => all.find((x) => x.id === id)).filter(Boolean); return own.length ? own : HOMEUSUAL.map((id) => all.find((x) => x.id === id)).filter(Boolean).slice(0, 8); };

const HomeQuick = ({ app, s, l }) => {
  const [m, set] = PX.mem(app, 'home', { edit: false, off: [], hid: [] }); const all = homeTiles(app, s, l); const mine = homeQuick(app, all); const ids = mine.map((x) => x.id); const save = (quick) => app.setX('shell', { quick }); const move = (i, d) => { const n = [...ids]; [n[i], n[i + d]] = [n[i + d], n[i]]; save(n); };
  const rest = all.filter((x) => !ids.includes(x.id)); const full = ids.length >= 12;
  return html`<section class="hm"><div class="row wrap"><h2 class="grow">What do you want to do?</h2>${m.edit && app.x('shell').quick.length > 0 && html`<button class="btn line sm" onClick=${() => save([])}>Back to usual</button>`}<button class=${m.edit ? 'btn light sm' : 'link'} aria-pressed=${String(m.edit)} onClick=${() => set({ edit: !m.edit })}>${m.edit ? 'Done' : 'Change buttons'}</button></div>
    ${!m.edit ? html`<div class="tiles hmtiles">${mine.map((x) => html`<${Tile} key=${x.id} art=${x.art} t=${x.t} d=${x.d} fn=${x.fn} />`)}</div>` : html`
    <div class="tiles hmtiles">${mine.map((x, i) => html`<div class="tile hmedit" key=${x.id}><${Art} id=${x.art} size=${28} /><b>${x.t}</b><div class="row">${[[-1, 'M15 5l-7 7 7 7', 'earlier', i === 0], [1, 'M9 5l7 7-7 7', 'later', i === mine.length - 1]].map(([d, p, w, no]) => html`<button class="btn sq" disabled=${no} aria-label=${`Move ${x.t} ${w}`} onClick=${() => move(i, d)}><${Svg} d=${p} size=${16} /></button>`)}<button class="btn sq" disabled=${ids.length < 2} aria-label=${'Remove ' + x.t} onClick=${() => save(ids.filter((k) => k !== x.id))}><${Svg} d="M6 6l12 12M18 6L6 18" size=${16} /></button></div></div>`)}</div>
    <div class="card"><b>${full ? 'Twelve is the most. Remove one to add another.' : 'Tap to add'}</b><div class="chips">${rest.map((x) => html`<button class="chip hmadd" key=${x.id} disabled=${full} onClick=${() => save([...ids, x.id])}><${Art} id=${x.art} size=${18} />${x.t}</button>`)}</div></div>`}</section>`;
};
const HomeNow = ({ app, s, l }) => {
  const hide = app.x('shell').hide; const song = homeSong(l); const where = l.vrchat && l.world; const here = homeToken(app, 'here'); const vr = homeVr(app, l);
  const facts = [where && here && /^\d+$/.test(here) && ['people', homeCount(+here, 'person', 'people') + ' here'], vr.app && !hide && ['fps', vr.app], song && [song.cmd === 'spot' ? 'spotify' : 'music', hide ? 'A song is playing' : song.title + (song.artist ? ' by ' + song.artist : '')], l.hr.bpm && ['heart', l.hr.bpm + ' bpm']].filter(Boolean);
  return html`<section class="card hmnow"><div class="grow"><span class="muted small">Right now</span><h2 class="hmbig">${where ? (hide ? 'In a world' : l.world) : l.quest ? 'On your Quest' : l.vrchat ? 'VRChat is open' : l.vrInfo ? 'In SteamVR' : 'VRChat is closed'}</h2>
    ${facts.length ? html`<div class="hmfacts">${facts.map(([art, t]) => html`<span key=${art}><${Art} id=${art} size=${17} />${t}</span>`)}</div>` : html`<p class="muted small">${l.vrchat ? 'Waiting for the world to load' : 'Your world, song and heart rate show here'}</p>`}</div>
    ${vr.secs > 0 && html`<div class="hmclock"><b>${Math.floor(vr.secs / 3600)}:${String(Math.floor(vr.secs / 60) % 60).padStart(2, '0')}</b><small>in VR</small></div>`}</section>`;
};
// The VR app and its time, once the My VR page counts them.
const homeVr = (app, l) => { const h = app.xl('hub') || {}; const n = h.now && typeof h.now === 'object' ? h.now : h; const secs = [n.secs, n.seconds].find((x) => Number.isFinite(x)) || 0; return { app: l.vrInfo && typeof n.app === 'string' ? n.app : '', secs: l.vrInfo ? secs : 0 }; };
const HomeParts = ({ app, s, l }) => {
  const [m, set] = PX.mem(app, 'home', { edit: false, off: [], hid: [] }); const all = homeParts(s); const list = all.filter((f) => f.on || m.off.includes(f.id)); const show = list.slice(0, 6);
  const flip = (id) => { if (!m.off.includes(id)) set({ off: [...m.off, id] }); app.flip(id); };
  return html`<${Card} t="In your chatbox" end=${html`<button class="link" onClick=${() => findGo(app, 'chatbox')}>${list.length > show.length ? `All ${list.length}` : 'Add more'}</button>`}>${show.map((f) => { const lost = l.dropped.includes(f.id); const now = !f.on ? 'Off' : lost ? 'Left out, no space' : homeLine(l, f.id) || app.why(f.id, s, l) || 'Nothing to show right now';
    return html`<div class="line" key=${f.id}><${Art} id=${f.id} size=${24} /><div class="grow"><b>${F[f.id][0]}</b><small class="hmcut" title=${now} style=${lost ? 'color:var(--bad)' : ''}>${now}</small></div><button class="link" aria-label=${'Edit ' + F[f.id][0]} onClick=${() => app.more(f.id)}>Edit</button><${Switch} on=${f.on} label=${F[f.id][0]} onClick=${() => flip(f.id)} /></div>`; })}
    ${!list.length && html`<p class="muted">Nothing is on yet. Your messages, the time and your music are a good start.</p><button class="btn light" style="margin-top:12px" onClick=${() => findGo(app, 'chatbox')}>Pick parts</button>`}<//>`;
};
const HomeLook = ({ app, s, l }) => {
  const [m, set] = PX.mem(app, 'home', { edit: false, off: [], hid: [] }); const list = homeChecks(app, s, l).filter((x) => !m.hid.includes(x.id)); const sent = homeSent(app);
  return html`<${Card} t="To look at">${list.map((x) => html`<div class="line" key=${x.id}><i class="hmdot" style=${`background:var(--${x.c === 'warnc' ? 'accent' : x.c})`}></i><div class="grow"><b>${x.t}</b>${x.d && html`<small>${x.d}</small>`}</div>${x.act && html`<button class="btn line sm" onClick=${x.fn}>${x.act}</button>`}${x.hide && (x.act ? html`<button class="btn sq hmx" title="Hide this until next time" aria-label=${'Hide: ' + x.t} onClick=${() => set({ hid: [...m.hid, x.id] })}><${Svg} d="M6 6l12 12M18 6L6 18" size=${14} /></button>` : html`<button class="btn line sm" onClick=${() => set({ hid: [...m.hid, x.id] })}>Hide</button>`)}</div>`)}
    ${!list.length && html`<div class="line"><i class="hmdot" style="background:var(--good)"></i><div class="grow"><b>Everything looks good</b><small>${l.vrchat ? 'Your chatbox is on its way to VRChat' : 'Open VRChat to show your chatbox'}</small></div></div>`}
    <h3 class="hmsub">You sent lately</h3>${sent.slice(0, 3).map((t, i) => html`<div class="line" key=${i + t}><span class="grow hmsaid">${t}</span><button class="link" aria-label=${'Send again: ' + t} onClick=${() => homeSay(app, s, t)}>Send again</button></div>`)}${!sent.length && html`<p class="muted small" style="margin-top:4px">Nothing yet. Type in the box on the right to say something.</p>`}<//>`;
};
const homeSent = (app) => ((app.xl('talk') || {}).sent || []).map((x) => (typeof x === 'string' ? x : (x && x.text) || '')).filter(Boolean);
const HomeGuides = ({ app, l }) => html`<${Card} t="Short guides" cls="hmguides"><div class="hits">${helpFor(l).filter((h) => h.guide).map((h) => html`<button key=${h.id} onClick=${() => app.setState({ ask: 'id:' + h.id })}><span class="grow">${h.guide}</span><${Svg} d="M9 5l7 7-7 7" size=${15} color="var(--dim)" /></button>`)}</div><//>`;

// Simple mode: big buttons with what is going on right under them. AFK, mic, looks and phrases are in the bar on the right.
const HomeSimple = ({ app, s, l }) => {
  const hide = app.x('shell').hide; const song = homeSong(l); const has = (id) => homeSee(app, s, l).some((p) => p.id === id); const go = (id) => () => findGo(app, id); const status = (s.status.sets.find((x) => x.name === s.status.active) || s.status.sets[0] || { messages: [] }).messages.filter((x) => x.trim());
  const tiles = [['style', 'Look', HOMESUB.appearance(app, s), go('appearance')], ['status', 'Messages', homeCount(status.length, 'message', 'messages'), go('status')], ['bolt', 'Say something', l.say ? 'Showing now' : 'Shows for a moment', () => app.setState({ homesay: true })],
    ['music', 'Music', song ? (hide ? 'Playing' : song.title) : 'Nothing playing', go('music')], ['heart', 'Heart rate', HOMESUB.heart(app, s, l), go('heart')], has('watch') && ['watch', 'Wrist watch', HOMESUB.watch(app), go('watch')],
    has('photos') && ['world', 'Who is here', !l.vrchat ? 'VRChat is closed' : homeToken(app, 'here') ? homeCount(+homeToken(app, 'here') || 0, 'person', 'people') : l.world && !hide ? l.world : 'Your world', go('photos')], ['themes', 'Themes', HOMESUB.themes(app, s), go('themes')], !has('watch') && ['settings', 'Settings', 'Every option', go('options')], ['addons', 'Everything else', 'All pages', () => app.setState({ homeall: true })]].filter(Boolean);
  return html`<h1 class="hmsr">Phoenix VR</h1><div class="hmtop">
      <div class="hmbar"><i class="hmdot" style=${`background:var(--${l.vrchat ? 'good' : 'off'})`}></i><b>${l.quest ? 'Running on your Quest' : l.vrchat ? 'VRChat is open' : 'VRChat is closed'}</b></div>
      <button class="hmbar" aria-pressed=${String(s.sending)} onClick=${() => app.edit((x) => { x.sending = !x.sending; })}><i class="hmdot" style=${`background:var(--${s.sending ? 'good' : 'bad'})`}></i><b class="grow">Chatbox is ${s.sending ? 'on' : 'off'}</b><small>${s.sending ? 'Turn off' : 'Turn on'}</small></button>
      <div class="hmbar"><i class="hmdot" style=${`background:var(--${l.hr.bpm ? 'heart' : 'off'})`}></i><b>${l.hr.bpm ? 'Heart rate ' + l.hr.bpm : 'No heart rate'}</b></div></div>
    ${song && html`<div class="hmbar hmsong"><${Art} id="music" size=${26} /><div class="grow"><b class="hmcut">${hide ? 'A song is playing' : song.title}</b>${song.artist && !hide && html`<small class="hmcut">${song.artist}</small>`}</div>${[['prev', 'Back'], ['play', song.playing ? 'Pause' : 'Play'], ['next', 'Skip']].map(([d, n]) => html`<button class="btn" onClick=${() => send(song.cmd, { do: d })}>${n}</button>`)}</div>`}
    <div class="hmgrid">${tiles.map(([art, t, d, fn]) => html`<${Tile} key=${t} art=${art} t=${t} d=${d} fn=${fn} />`)}</div>`;
};
PX.over.push((app, s, l) => app.state.homeall && html`<${Sheet} t="Everything else" close=${() => app.setState({ homeall: false })}><div class="hmall">${homeSee(app, s, l).filter((p) => p.side !== false).map((p) => html`<button key=${p.id} onClick=${() => app.setState({ homeall: false, tab: p.id })}><${Art} id=${p.art} size=${24} /><span>${p.name}</span></button>`)}</div>
  <div class="row wrap"><button class="btn" onClick=${() => { app.doX('talk', 'say', { text: 'Phoenix VR is working!' }); PX.toast(app, s.sending ? 'Sent. Look above your head in VRChat.' : 'Sending is off. Turn it on first.'); }}>Send a test</button><button class="btn" onClick=${() => app.setState({ homeall: false, wizard: 1 })}>Set up again</button><button class="btn light" onClick=${() => { app.setState({ homeall: false }); app.setX('shell', { simple: false }); }}>Show the normal view</button></div><//>`);
const HomeSay = ({ app, s, l }) => {
  const { useState, useEffect, useRef } = window.htmPreact; const [t, setT] = useState(''); const box = useRef(null); useEffect(() => { const was = document.activeElement; box.current && box.current.focus(); return () => was && was.isConnected && was.focus(); }, []); const close = () => app.setState({ homesay: false });
  const say = (x) => { if (x.trim()) { homeSay(app, s, x.trim()); close(); } }; const talk = app.x('talk'); const sent = homeSent(app).filter((x) => !talk.phrases.some((p) => p.text === x)).slice(0, 5);
  return html`<${Sheet} t="Say something" close=${close}><div class="row"><input ref=${box} class="grow hmtall" type="text" maxlength="144" aria-label="Your message" placeholder="Type your message" value=${t} onInput=${(e) => setT(e.target.value)} onKeyDown=${(e) => e.key === 'Enter' && say(t)} /><button class="btn light hmtall" disabled=${!t.trim()} onClick=${() => say(t)}>Send</button></div>
    ${l.say && html`<div class="row"><span class="grow muted">Showing: ${l.say}</span><button class="btn hmtall" onClick=${() => send('clear')}>Clear</button></div>`}
    ${talk.phrases.length > 0 && html`<div><b>Quick phrases</b><div class="chips hmlarge">${talk.phrases.slice(0, 24).map((p) => html`<button class="chip" key=${p.id} onClick=${() => say(p.text)}>${p.text}</button>`)}</div></div>`}
    ${sent.length > 0 && html`<div><b>You sent lately</b><div class="chips hmlarge">${sent.map((x) => html`<button class="chip" key=${x} onClick=${() => say(x)}>${x}</button>`)}</div></div>`}<//>`;
};
PX.over.push((app, s, l) => app.state.homesay && html`<${HomeSay} app=${app} s=${s} l=${l} />`);

PX.page({ id: 'home', name: 'Home', art: 'home', group: '', order: 0, words: 'start overview guides',
  title: (a, s) => { const n = a.x('shell').hide ? '' : ((a.x('looks') || {}).name || '').trim(); return homeHi(new Date().getHours()) + (n ? ', ' + n : ''); },
  sub: (a, s, l) => { const v = homeVr(a, l); return v.secs >= 60 ? 'In VR for ' + homeLong(v.secs) : l.quest ? 'Running on your Quest' : !l.vrchat ? 'VRChat is closed' : l.world && !a.x('shell').hide ? 'In ' + l.world : 'VRChat is open'; },
  view: (app, s, l) => (app.x('shell').simple ? html`<${HomeSimple} app=${app} s=${s} l=${l} />` : html`<${HomeNow} app=${app} s=${s} l=${l} /><${HomeQuick} app=${app} s=${s} l=${l} /><div class="hmpair hmtopd"><${HomeParts} app=${app} s=${s} l=${l} /><${HomeLook} app=${app} s=${s} l=${l} /></div><${HomeGuides} app=${app} l=${l} />`) });

// The first set-up, five steps. app.state.wizard is the step, and every step can be skipped.
const HOMESTEPS = ['Welcome', 'Connect to VRChat', 'Pick what shows', 'Make it yours', 'All set'];
const HOMESTART = ['status', 'time', 'music', 'heart', 'world', 'weather', 'app', 'pc', 'battery', 'fps', 'spotify', 'date'];
const HomeWizard = ({ app, s, l }) => {
  const { useState, useEffect, useRef } = window.htmPreact; const n = Math.min(5, Math.max(1, app.state.wizard)); const [test, setTest] = useState(''); const head = useRef(null);
  useEffect(() => { head.current && head.current.focus(); }, [n]); useEffect(() => { const was = document.activeElement; return () => was && was.isConnected && was.focus(); }, []);
  const to = (k) => app.setState({ wizard: k }); const end = (more) => { app.setX('shell', { setup_done: true, ...more }); app.setState({ wizard: 0 }); };
  const line = (ok, t, act, fn) => html`<div class="line"><i class="hmdot" style=${`background:var(--${ok ? 'good' : 'off'})`}></i><b class="grow">${t}</b>${act && html`<button class="btn light sm" onClick=${fn}>${act}</button>`}</div>`;
  const preview = html`<div class="bubble hmprev"><div aria-label="Your chatbox">${l.text || html`<span style="opacity:.75">Nothing to show yet</span>`}</div></div>`;
  const set = s.status.sets.findIndex((x) => x.name === s.status.active); const at = set < 0 ? 0 : set; const first = ((s.status.sets[at] || {}).messages || [])[0] || ''; const frames = ((app.xl('frame') || {}).list || []).filter((f) => !f.moves).slice(0, 7); const fid = (app.x('frame') || {}).id || '';
  const write = (v) => app.edit((x) => { const q = x.status.sets[at]; if (!q) return; if (q.messages.length) q.messages[0] = v; else q.messages.push(v); const f = x.features.find((y) => y.id === 'status'); if (f && v.trim()) f.on = true; });
  const step = [
    () => html`<p>Phoenix VR writes above your head in VRChat: your words, your music, your heart rate and more. This takes about two minutes, and you can change everything later.</p>
      <div class="tiles hmtwo">${[[false, 'addons', 'Show me everything', 'All pages in a list'], [true, 'bolt', 'Keep it simple', 'Only big buttons']].map(([v, art, t, d]) => html`<button class=${cx('tile', app.x('shell').simple === v && 'hmon')} aria-pressed=${String(app.x('shell').simple === v)} onClick=${() => app.setX('shell', { simple: v })}><${Art} id=${art} size=${28} /><b>${t}</b><small>${d}</small></button>`)}</div>`,
    () => html`<p>VRChat has a switch called OSC that lets apps write in your chatbox. It is off at first.</p>
      <ol class="hmol"><li>In VRChat, open the round Action Menu. In VR, hold the menu button. On desktop, press R.</li><li>Pick Options, then OSC, then Enabled.</li></ol>
      <div>${!l.quest && line(l.vrchat, l.vrchat ? 'VRChat is open' : 'Waiting for VRChat to open')}${line(s.sending, s.sending ? 'Sending is on' : 'Sending is off', !s.sending && 'Turn on', () => app.edit((x) => { x.sending = true; }))}${l.other && line(false, 'Close MagicChatbox, or the two will replace each other')}</div>
      <p class="muted small">We can’t see the OSC switch from here, so send a test and look above your head or in a mirror.</p>
      ${test !== 'ask' && html`<div class="row wrap"><button class="btn light" disabled=${!s.sending} onClick=${() => { app.doX('talk', 'say', { text: 'Phoenix VR is working!' }); setTest('ask'); }}>${test ? 'Send it again' : 'Send a test'}</button>${test === 'yes' && html`<b role="status" style="color:var(--good)">Great, you are connected</b>`}</div>`}
      ${test === 'ask' && html`<div class="row wrap" role="status"><b class="grow">Did a hello show up?</b><button class="btn light" onClick=${() => setTest('yes')}>Yes</button><button class="btn" onClick=${() => setTest('no')}>No</button></div>`}
      ${test === 'no' && html`<div class="helpnow"><span>Turn OSC off and on again. Then try Reset Config in the same menu, restart VRChat, and send another test.</span></div>`}`,
    () => html`<p class="muted">Turn on what you like. You can change the order later.</p><div class="hmpick">${homeParts(s).filter((f) => HOMESTART.includes(f.id)).sort((a, b) => HOMESTART.indexOf(a.id) - HOMESTART.indexOf(b.id)).map((f) => html`<button key=${f.id} class=${cx('chip', f.on && 'hmon')} aria-pressed=${String(f.on)} onClick=${() => app.flip(f.id)}><${Art} id=${f.id} size=${22} /><span class="grow">${F[f.id][0]}</span>${f.on && html`<${Svg} d="M5 12l5 5 9-10" size=${16} color="var(--accent)" />`}</button>`)}</div>
      ${findOn(s, 'weather') && !s.weather.label && html`<p class="muted small">The weather needs your town. Set it later under Settings, Weather.</p>`}${findOn(s, 'heart') && !s.heart.address && html`<p class="muted small">Heart rate shows once you add your watch or band on its page.</p>`}${preview}`,
    () => html`<label class="field">Your first message<input type="text" maxlength="144" placeholder="Come say hi" value=${first} onInput=${(e) => write(e.target.value)} onChange=${() => send('show', { i: 0 })} /></label>
      <div class="field">Lines around it<div class="looks hmframes">${frames.length ? [{ id: '', name: 'None', preview: first || 'Come say hi' }, ...frames].map((f) => html`<${Look} key=${f.id} on=${fid === f.id} name=${f.name} text=${f.preview} fn=${() => app.setX('frame', { id: f.id })} />`) : LAYS.slice(0, 8).map((y) => html`<${Look} key=${y.id} on=${s.layout.id === y.id} name=${y.name} text=${wrapY(y, ['Come say hi'])} fn=${() => app.edit((x) => { x.layout = { ...y }; })} />`)}</div></div>${preview}`,
    () => html`<p>This is what people see above your head.</p>${preview}<ul class="hmol"><li>The bar on the right always shows your chatbox, and lets you say something quickly.</li><li>${l.quest ? 'Find anything jumps to any option.' : 'Press Ctrl K to jump to any option.'}</li></ul>`
  ][n - 1];
  return html`<div class="shade" onKeyDown=${(e) => e.key === 'Escape' && end()}><div class="sheet hmwiz" role="dialog" aria-modal="true" aria-labelledby="hmwt"><div class="row"><h2 id="hmwt" class="grow" tabindex="-1" ref=${head}>${n === 1 ? 'Welcome to Phoenix VR' : HOMESTEPS[n - 1]}</h2><span class="muted small">Step ${n} of 5</span><button class="btn sq" aria-label="Close" onClick=${() => end()}><${Svg} d="M6 6l12 12M18 6L6 18" size=${16} /></button></div>
    <div class="hmdots" aria-hidden="true">${HOMESTEPS.map((_, i) => html`<i class=${i < n ? 'on' : ''}></i>`)}</div>${step()}
    <div class="row wrap hmend">${n > 1 && html`<button class="btn line" onClick=${() => to(n - 1)}>Back</button>`}<span class="grow"></span>${n < 5 && html`<button class="link" onClick=${() => (n === 1 ? end() : to(n + 1))}>${n === 1 ? 'Not now' : 'Skip'}</button>`}<button class="btn light" onClick=${() => { if (n === 4) send('show', { i: 0 }); if (n < 5) to(n + 1); else { end(); app.setState({ tab: 'home' }); } }}>${n === 1 ? 'Start' : n === 5 ? 'Done' : 'Next'}</button></div></div></div>`;
};
let homeAsked = false;
PX.over.push((app, s, l) => {
  // Only for somebody new. Settings that came from an older version arrive with setup_done already on.
  if (!homeAsked) { homeAsked = true; if (!app.x('shell').setup_done && app.state.wizard === undefined) setTimeout(() => app.setState({ wizard: 1 }), 0); }
  return app.state.wizard > 0 && html`<${HomeWizard} app=${app} s=${s} l=${l} />`;
});
PX.css(`.hm{display:grid;gap:10px}.hm h2,.hmsub{margin:0}.hm .link{min-height:40px}.hmpair{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,330px),1fr));gap:14px}.hmtopd{align-items:start}.hmtopd .card>.row{min-height:32px;margin-bottom:4px}.hmtopd .card>.row .link{min-height:32px}
.hmnow{display:flex;align-items:center;gap:16px}.hmbig{font-size:21px!important;line-height:1.3;overflow-wrap:anywhere}.hmfacts{display:flex;flex-wrap:wrap;gap:4px 16px;margin-top:4px;color:var(--dim);font-size:14px}.hmfacts span{display:inline-flex;align-items:center;gap:6px;min-width:0;overflow-wrap:anywhere}.hmfacts .art{padding:0;background:none}.hmclock{text-align:right;flex:none}.hmclock b{display:block;font-size:30px;line-height:1.1}.hmclock small{color:var(--dim)}
.hmcut{display:block;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}.hmdot{width:9px;height:9px;border-radius:5px;flex:none}.hmx{width:32px;min-height:32px;background:none;color:var(--dim)}.hmsub{margin-top:14px;font-size:14px;font-weight:500;color:var(--dim)}.hmsaid{overflow-wrap:anywhere;white-space:pre-wrap}
.hmtiles{grid-template-columns:repeat(4,minmax(0,1fr))}.hmedit .row{gap:6px;margin-top:6px}.hmedit .btn.sq{width:38px;min-height:38px}.hmadd{display:inline-flex;align-items:center;gap:8px}.hmadd:disabled{opacity:.5}
.hmguides .hits{grid-template-columns:repeat(auto-fit,minmax(min(100%,270px),1fr));gap:2px 14px;margin:6px -12px 0}.hmguides .hits button:hover{background:var(--field)}
.hmsr{position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%)}.simple .page:has(.hmgrid)>.head{display:none}
.hmtop,.hmgrid{display:grid;grid-template-columns:repeat(3,minmax(0,1fr));gap:14px}.hmbar{display:flex;align-items:center;gap:13px;min-height:58px;padding:0 18px;border-radius:14px;background:var(--panel);box-shadow:inset 0 0 0 1px var(--line);text-align:left;min-width:0;font-size:16px}button.hmbar:hover{background:var(--field)}.hmbar small{color:var(--dim);font-size:14px}.hmsong{padding:10px 18px;flex-wrap:wrap}.hmsong .grow{flex:1 1 140px}.hmsong .btn{min-height:52px}
.hmgrid .tile{align-content:center;padding:20px 12px 24px;min-height:150px}.hmgrid .tile>b,.hmgrid .tile>small{max-width:100%;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.simple .side .btn,.simple .side .chip,.simple .side input,.simple .side .sw,.simple .mode button,.simple .findbtn,.simple .btn.sq,.simple .page .btn,.simple .sheet .btn{min-height:48px}.simple .side .two .btn{min-height:62px;font-size:16px}.simple .side .chip{padding:0 15px}.simple .btn.sq{width:48px}
.hmall{display:grid;grid-template-columns:repeat(auto-fill,minmax(170px,1fr));gap:8px}.hmall button{display:flex;align-items:center;gap:12px;min-height:56px;padding:0 14px;border-radius:11px;background:var(--field);font-weight:500;text-align:left}.hmall button:hover{background:var(--press)}.hmtall{min-height:52px!important}.hmlarge .chip{min-height:48px;padding:0 15px}
.hmwiz{width:min(100%,600px)}.hmwiz h2{font-size:21px;outline:none}.hmdots{display:grid;grid-template-columns:repeat(5,1fr);gap:6px}.hmdots i{height:4px;border-radius:2px;background:var(--rail)}.hmdots .on{background:var(--accent)}.hmol{margin:0;padding-left:22px;display:grid;gap:7px}.hmend{padding-top:4px}.hmprev{min-height:112px;padding:12px 10px}
.hmtwo{grid-template-columns:1fr 1fr}.hmtwo .tile,.simple .hmtwo .tile{background:var(--field);padding:16px 18px}.hmon{box-shadow:inset 0 0 0 2px var(--accent)!important}.hmpick{display:grid;grid-template-columns:repeat(auto-fill,minmax(165px,1fr));gap:8px}.hmpick .chip{display:flex;align-items:center;gap:10px;min-height:48px;text-align:left}.hmframes{grid-template-columns:repeat(auto-fill,minmax(120px,1fr));max-height:270px;overflow-y:auto;font-weight:400;padding:2px}.hmframes .lookbox{min-height:78px;font-size:13px}
@media(max-width:1100px){.hmtiles{grid-template-columns:1fr 1fr}.hmtop .hmbar{padding:0 12px;gap:9px;font-size:14.5px}.hmtop small{display:none}}`);
