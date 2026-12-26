// Time in the headset, reminders and what changes by game.
PX.css(`.vrnow{display:flex;align-items:center;gap:16px}.vrnow h2{font-size:21px}.vrnow time{font-size:31px;font-weight:600;font-variant-numeric:tabular-nums;white-space:nowrap}
.vrstats{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:12px}@media(max-width:1180px){.vrstats{grid-template-columns:repeat(2,minmax(0,1fr))}}
.vrpair{align-items:stretch}.vrpair .card{display:flex;flex-direction:column}.card.vrflip>.row .sw{margin:-10px 0}
.vrweek{display:flex;gap:8px;align-items:stretch;height:168px;margin-top:12px}.vrweek button{flex:1 1 0;min-width:0;display:flex;flex-direction:column;justify-content:flex-end;gap:6px;text-align:center;font-size:14px;color:var(--dim);border-radius:7px}.vrweek i{display:block;border-radius:7px 7px 0 0;min-height:3px;background:color-mix(in srgb,var(--accent) 32%,var(--panel))}.vrweek button:hover i{background:color-mix(in srgb,var(--accent) 55%,var(--panel))}.vrweek button[aria-pressed=true]{color:var(--ink)}.vrweek button[aria-pressed=true] i{background:var(--accent)}
.vrgoes{display:grid;gap:11px;margin-top:12px}.vrgoes .rail{margin-top:5px}.vrgoes .rail i{background:var(--accent)}.vrgoes b{font-weight:500;overflow-wrap:anywhere}
.vrask{border-bottom:1px solid var(--line);padding:4px 0 10px}.vrask:last-child{border-bottom:0;padding-bottom:0}.vrask .line:not(.btn){border:0;flex-wrap:wrap}.vrask .line>.grow{flex:1 1 150px}.vrask .seg{gap:2px}.vrask .seg button{padding:0 9px}.vrask .lr{display:flex;gap:12px}.vrask .lr>span{flex:none;width:auto}.vrask .lr input{flex:1 1 60px;min-width:0}.vrask .lr em{flex:none;width:auto;min-width:28px}
.vrlog{display:grid;max-height:300px;overflow-y:auto}.vrlog .line:not(.btn){min-height:44px;flex:none}.vrlog b{overflow-wrap:anywhere}`);
const myvrSpan = (n) => { const m = Math.floor((n || 0) / 60); return m < 60 ? m + ' min' : Math.floor(m / 60) + ' h' + (m % 60 ? ' ' + (m % 60) + ' min' : ''); };
const myvrClock = (n) => { const p = (x) => String(x).padStart(2, '0'); return Math.floor(n / 3600) + ':' + p(Math.floor(n / 60) % 60) + ':' + p(n % 60); };
// The program sends the PC's own local time, so nothing may be moved by a time zone here.
const myvrAt = (app, n) => new Date(n * 1000).toLocaleTimeString('en-US', { timeZone: 'UTC', hour: 'numeric', minute: '2-digit', hour12: !app.o('t_24') });
const myvrDay = (d, how) => new Date(d * 864e5).toLocaleDateString('en-US', { timeZone: 'UTC', weekday: how });
const myvrWhen = (app, n, today) => { const d = Math.floor(n / 86400); return (d === today ? 'Today' : d === today - 1 ? 'Yesterday' : new Date(n * 1000).toLocaleDateString('en-US', { timeZone: 'UTC', month: 'short', day: 'numeric' })) + ', ' + myvrAt(app, n); };
const myvrMem = (app) => PX.mem(app, 'myvr', { day: -1, own: {}, game: null, clear: false });

const MyvrNow = ({ app, l, h }) => {
  const sub = !h.app ? (l.vrInfo ? 'Open a VR app and the timer starts by itself.' : 'Time counts for apps that run through SteamVR.') : (h.resting ? 'Paused while nobody wears the headset' : h.start ? 'Since ' + myvrAt(app, h.start) : 'Just started') + (h.link && h.link !== 'SteamVR' ? ', over ' + h.link : '');
  return html`<${Card}><div class="vrnow"><${Art} id="fps" size=${40} /><div class="grow"><h2>${h.app || (l.vrInfo ? 'No VR app is open' : 'SteamVR is off')}</h2><span class="muted">${sub}</span></div>${h.app && html`<time aria-label=${'Time in ' + h.app}>${myvrClock(h.secs)}</time>`}</div><//>`;
};
const MyvrWeek = ({ app, sum }) => {
  const [m, set] = myvrMem(app); const top = Math.max(1, ...sum.week); const at = m.day < 0 ? 6 : m.day; const n = sum.week.reduce((a, b) => a + b, 0);
  return html`<${Card} t="This week" end=${html`<span class="muted small" role="status">${n ? (at === 6 ? 'Today' : myvrDay(sum.day - 6 + at, 'long')) + ', ' + myvrSpan(sum.week[at]) : ''}</span>`}>
    <div class="vrweek" role="group" aria-label="Time in VR on each of the last 7 days">${sum.week.map((v, i) => html`<button key=${i} aria-pressed=${String(i === at)} aria-label=${myvrDay(sum.day - 6 + i, 'long') + ', ' + myvrSpan(v)} title=${myvrSpan(v)} onClick=${() => set({ day: i })}><i style=${`height:${Math.round((v / top) * 130)}px`}></i><span>${myvrDay(sum.day - 6 + i, 'short')}</span></button>`)}</div><//>`;
};
const MyvrGoes = ({ sum }) => html`<${Card} t="Where it goes" end=${html`<span class="muted small">Last 30 days</span>`}>${sum.apps.length ? html`<div class="vrgoes">${sum.apps.slice(0, 5).map((a) => html`<div key=${a.app}><div class="row"><b class="grow">${a.app}</b><span class="muted small">${myvrSpan(a.secs)}</span></div><span class="rail" aria-hidden="true"><i style=${`width:${Math.max(1, (a.secs / sum.apps[0].secs) * 100)}%`}></i></span></div>`)}</div>` : html`<p class="muted" style="margin-top:8px">Your apps show here after a few minutes in VR.</p>`}<//>`;

const MyvrCare = ({ app, h }) => {
  const c = app.x('hub'); const [m, set] = myvrMem(app); const cards = app.x('alert').on && app.x('alert').breaks !== false; const alerts = !cards && PX.pages.some((p) => p.id === 'watch');
  const one = (k, t, of, now, did) => { const v = c[k]; const own = m.own[k] || (v > 0 && !of.includes(v)); const n = h[k] || {}; const go = (x) => { if (x === 'own') { set({ own: { ...m.own, [k]: true } }); if (!v) app.setX('hub', { [k]: 45 }); } else { set({ own: { ...m.own, [k]: false } }); app.setX('hub', { [k]: x }); } };
    return html`<div class="vrask"><${Row} t=${t} d=${!v ? '' : n.due ? now : n.left ? (h.app && !h.resting ? 'Next in ' + n.left + ' min' : 'Waits until you are in VR') : ''}>${v > 0 && html`${cards && html`<button class="btn sm" onClick=${() => { app.doX('hub', 'test', { what: k }); PX.toast(app, 'Look in your headset'); }}>Try it</button>`}${n.due && html`<button class="btn sm" onClick=${() => app.doX('hub', 'later', { what: k })}>10 more minutes</button>`}${(n.due || h.app) && html`<button class=${'btn sm' + (n.due ? ' light' : '')} onClick=${() => app.doX('hub', 'took', { what: k })}>${did}</button>`}`}<//>
      <${Seg} label=${t} on=${own ? 'own' : v} fn=${go} of=${[[0, 'Off'], ...of.map((x) => [x, x < 60 ? x + ' min' : x === 60 ? '1 hour' : x / 60 + ' hours']), ['own', 'Other']]} />
      ${own && html`<${Slide} t="Minutes" v=${v} min=${10} max=${240} step=${5} fn=${(x) => app.setX('hub', { [k]: x })} />`}</div>`; };
  return html`<${Card} t="Look after yourself" d="A quiet card in your headset. Taking it off for 5 minutes counts as a stretch.">${one('rest', 'Stretch every', [30, 60, 120], 'Time to stretch', 'I stretched')}${one('water', 'Drink water every', [30, 60], 'Time for some water', 'I had some')}
    ${alerts && (c.rest > 0 || c.water > 0) && html`<div class="row wrap" style="margin-top:8px"><span class="grow small muted">Alerts are off, so the cards only show here.</span><button class="btn sm" onClick=${() => app.setX('alert', 'breaks' in app.x('alert') ? { on: true, breaks: true } : { on: true })}>Turn on alerts</button></div>`}<//>`;
};
const MyvrGames = ({ app }) => {
  const p = app.x('preset'); const [, set] = myvrMem(app); const rows = p.list.filter((x) => x.app);
  return html`<${Card} cls="vrflip" t="Change preset by game" d="Your chatbox changes when you open the game." end=${rows.length > 0 && html`<${Switch} on=${p.by_app} label="Change preset by game" onClick=${() => app.setX('preset', { by_app: !p.by_app })} />`}>
    ${rows.map((x) => html`<${Row} key=${x.id} t=${x.app} d=${p.by_app ? '' : 'Off'}><span class="muted">${x.name}</span><button class="btn sm" aria-label=${'Change ' + x.app} onClick=${() => set({ game: { app: x.app, id: x.id, was: x.app } })}>Change</button><//>`)}
    <div style="margin-top:10px"><button class="btn" onClick=${() => set({ game: { app: app.xl('hub').app || '', id: (p.list.find((x) => !x.app) || p.list[0] || {}).id || '', was: '' } })}>Add a game</button></div><//>`;
};
const MyvrGame = ({ app }) => {
  const p = app.x('preset'); const h = app.xl('hub'); const [m, set] = myvrMem(app); const g = m.game; const put = (x) => set({ game: { ...g, ...x } }); const close = () => set({ game: null }); const { useState } = window.htmPreact; const [name, setName] = useState('');
  const known = [...new Set([h.app, ...((h.sum && h.sum.apps) || []).map((a) => a.app)].filter(Boolean))]; const same = (a, b) => a.trim().toLowerCase() === b.trim().toLowerCase(); const id = p.list.some((x) => x.id === g.id) ? g.id : (p.list[0] || {}).id; const to = p.list.find((x) => x.id === id); const moved = to && to.app && !same(to.app, g.was || '') && !same(to.app, g.app);
  // A preset belongs to one game, and a game to one preset.
  const save = (on) => { const name = g.app.trim(); app.setX('preset', { list: p.list.map((x) => (on && x.id === id ? { ...x, app: name } : x.app && (same(x.app, name) || (g.was && same(x.app, g.was))) ? { ...x, app: '' } : x)), ...(on ? { by_app: true } : {}) }); close(); };
  if (!p.list.length) return html`<${Sheet} t="Add a game" close=${close} small><p>A preset is your whole chatbox, saved. Save the one you have now as your first.</p><div class="row"><${Text} v=${name} fn=${setName} label="Name for the preset" hint="Everyday" max=${40} grow /><button class="btn light" disabled=${!name.trim()} onClick=${() => app.doX('preset', 'keep', { name: name.trim() })}>Save</button></div><//>`;
  return html`<${Sheet} t=${g.was ? 'Change ' + g.was : 'Add a game'} close=${close} small>
    <label class="col"><span class="muted">Game</span><${Text} v=${g.app} fn=${(v) => put({ app: v })} label="Game" hint="Beat Saber" max=${60} /></label>
    ${known.length > 0 && html`<div class="chips" style="margin:0">${known.map((a) => html`<button key=${a} class="chip" onClick=${() => put({ app: a })}>${a}</button>`)}</div>`}
    <label class="col"><span class="muted">Preset</span><${Pick} label="Preset" on=${id} of=${p.list.map((x) => [x.id, x.name || 'No name'])} fn=${(v) => put({ id: v })} /></label>
    ${moved && html`<p class="small muted">${to.name || 'This preset'} is used for ${to.app} now. It moves to this game.</p>`}
    <div class="row wrap"><button class="btn light" disabled=${!g.app.trim()} onClick=${() => save(true)}>Save</button>${g.was && html`<button class="btn" onClick=${() => save(false)}>Remove</button>`}</div><//>`;
};
// The wrist watch has its own page. Here are the switches people want most.
const MyvrWatch = ({ app }) => {
  const w = app.x('watch'); const two = (k, t, a, b) => typeof w[k] === 'boolean' && html`<${Row} t=${t}><${Seg} label=${t} of=${[[false, a], [true, b]]} on=${w[k]} fn=${(v) => app.setX('watch', { [k]: v })} /><//>`;
  return html`<${Card} cls="vrflip" t="Wrist watch" d="Time, batteries, music and people on your wrist." end=${html`<${Switch} on=${w.on} label="Wrist watch" onClick=${() => app.setX('watch', { on: !w.on })} />`}>${two('right', 'Wrist', 'Left', 'Right')}${two('inside', 'Side', 'Top', 'Inside')}<div style="margin-top:8px"><button class="btn" onClick=${() => app.setState({ tab: 'watch' })}>All watch options</button></div><//>`;
};
const MyvrPart = ({ app, s, l }) => { const f = s.features.find((x) => x.id === 'vrtime'); const c = app.x('hub'); if (!f) return null; return html`<${Card} t="In your chatbox"><${Flip} t="VR app and time" d=${l.notes.vrtime || 'Shows while a VR app is open'} on=${f.on} fn=${() => app.flip('vrtime')} />${f.on && html`<${Row} t="What it says"><${Seg} label="What it says" of=${[['both', 'App and time'], ['app', 'App'], ['time', 'Time']]} on=${c.show} fn=${(v) => app.setX('hub', { show: v })} /><//>`}<//>`; };
const MyvrLog = ({ app, h, sum }) => {
  const c = app.x('hub'); const [, set] = myvrMem(app); const some = sum && sum.count > 0;
  return html`<${Card} t="History"><${Flip} t="Keep my time in VR" d="It stays on this PC only." on=${c.on} fn=${(v) => app.setX('hub', { on: v })} />
    ${some && html`<div class="vrlog" tabindex="0" role="group" aria-label="Last sessions">${sum.recent.map((x) => html`<${Row} key=${x.start + x.app} t=${x.app} d=${myvrWhen(app, x.start, sum.day)}><span class="muted">${myvrSpan(x.secs)}</span><//>`)}</div>
    <div class="row wrap" style="margin-top:12px"><button class="btn" onClick=${() => app.doX('hub', 'export')}>Save as a table</button><button class="btn" onClick=${() => set({ clear: true })}>Clear history</button><span class="small muted" role="status">${h.msg}</span></div>`}<//>`;
};
PX.page({ id: 'myvr', name: 'My VR', art: 'fps', group: 'In VR', order: 20, pc: true, sub: 'Your time in the headset', words: 'time break water stretch watch wrist hub session history streak', view: (app, s, l) => {
  const h = app.xl('hub'); const c = app.x('hub'); const sum = h.sum && h.sum.week ? h.sum : null;
  return html`<${MyvrNow} app=${app} l=${l} h=${h} />
    ${sum ? html`<div class="vrstats">${[['Today', myvrSpan(sum.today)], ['Last 7 days', myvrSpan(sum.week.reduce((a, b) => a + b, 0))], ['Days in a row', sum.row], ['Longest', myvrSpan(sum.longest)]].map(([t, v]) => html`<${Card} key=${t}><${Stat} t=${t} v=${v} /><//>`)}</div>
    <div class="cardpair vrpair"><${MyvrWeek} app=${app} sum=${sum} /><${MyvrGoes} sum=${sum} /></div>` : !c.on && html`<${Empty} act="Keep my time" fn=${() => app.setX('hub', { on: true })}>See how long you play each day, week and game. It stays on this PC only.<//>`}
    <div class="cardpair vrpair"><${MyvrCare} app=${app} h=${h} /><${MyvrGames} app=${app} /></div>
    ${PX.pages.some((p) => p.id === 'watch') && html`<${MyvrWatch} app=${app} />`}
    <div class="cardpair"><${MyvrPart} app=${app} s=${s} l=${l} />${(c.on || sum) && html`<${MyvrLog} app=${app} h=${h} sum=${sum} />`}</div>`;
} });
PX.over.push((app, s, l) => app.state.tab === 'myvr' && !l.quest && myvrMem(app)[0].game && html`<${MyvrGame} app=${app} />`);
PX.over.push((app, s, l) => { if (app.state.tab !== 'myvr' || l.quest) return null; const [m, set] = myvrMem(app); const close = () => set({ clear: false }); return m.clear && html`<${Sheet} t="Clear your VR history?" close=${close} small><p>Every session on this PC is deleted. This can’t be undone. Save it as a table first if you want to keep it.</p><div class="row wrap"><button class="btn light" onClick=${close}>Keep it</button><button class="btn" onClick=${() => { app.doX('hub', 'clear'); close(); }}>Clear history</button></div><//>`; });
PX.find((app, s, l) => (l.quest ? [] : [['Time in VR', 'session history streak week days'], ['Stretch reminder', 'break rest care health'], ['Water reminder', 'drink care health'], ['Change preset by game', 'app automatic switch'], ['VR app and time in the chatbox', 'part feature'], ['Save my VR time as a table', 'export csv file']].map(([name, words]) => ({ name, note: 'My VR', words, go: () => app.setState({ tab: 'myvr' }) }))));
