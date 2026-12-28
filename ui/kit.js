// Shared pieces for every page. Pages live in pages/ and register themselves with PX.page().
const PX = {
  pages: [], over: [], finders: [], dockers: [],
  // { id, name, sub (text or function), art, group, order, words, hide (function), split, view(app, s, l) }
  page(p) { const i = PX.pages.findIndex((x) => x.id === p.id); if (i >= 0) PX.pages[i] = { ...PX.pages[i], ...p }; else PX.pages.push(p); PX.pages.sort((a, b) => (a.order || 0) - (b.order || 0)); },
  // A new icon: two outlines and two colors, in the style of the others.
  icon(id, a, b, c = '#c9b8ff', d = '#f3f1ea') { ART[id] = [a, b]; if (!F[id]) F[id] = ['', c, d]; },
  // Styles that only one page needs.
  css(t) { const e = document.createElement('style'); e.textContent = t; document.head.append(e); },
  // Things the search can jump to: PX.find((app, s, l) => [{ name, note, words, go }]).
  find(fn) { PX.finders.push(fn); },
  // Something small to remember while the app is open. const [m, set] = PX.mem(app, 'music', { tab: 0 }).
  mem(app, id, first) { const k = 'm_' + id; return [{ ...first, ...(app.state[k] || {}) }, (x) => app.setState((st) => ({ [k]: { ...(st[k] || {}), ...x } }))]; },
  toast(app, text) { clearTimeout(PX.tt); app.setState({ toast: text }); PX.tt = setTimeout(() => app.setState({ toast: '' }), 2600); },
  // Roughly how wide VRChat draws a line. About 29 is a full row.
  wide(t) { let n = 0; for (const c of t) { const x = c.codePointAt(0); n += x === 0xfe0f || x === 0x200d || (x >= 0x300 && x < 0x370) || (x >= 0xe0000 && x < 0xe0080) ? 0 : (x >= 0x2070 && x <= 0x209f) || (x >= 0x1d2c && x <= 0x1dbf) || (x >= 0x2b0 && x <= 0x2ff) || [0xb2, 0xb3, 0xb9, 0xfe6a].includes(x) ? 0.6 : (x >= 0x2600 && x <= 0x27bf) || (x >= 0x3000 && x <= 0xff60) || x >= 0x1f000 ? 1.9 : 1; } return n; },
  id: () => Math.random().toString(36).slice(2, 10)
};
const cx = (...a) => a.filter(Boolean).join(' ');
const Card = ({ t, d, end, children, cls, wide }) => html`<section class=${cx('card', cls, wide && 'wide')}>${(t || end) && html`<div class="row"><h2 class="grow">${t}</h2>${end}</div>`}${d && html`<p class="muted small cd">${d}</p>`}${children}</section>`;
// One setting on a line: name and note on the left, whatever changes it on the right.
const Row = ({ t, d, art, children, tag }) => html`<div class="line">${art && html`<${Art} id=${art} size=${24} />`}<div class="grow"><b>${t}</b>${tag}${d && html`<small>${d}</small>`}</div>${children}</div>`;
const Flip = ({ t, d, art, on, fn, off }) => html`<${Row} t=${t} d=${d} art=${art}><${Switch} on=${on} label=${t} disabled=${off} onClick=${() => fn(!on)} /><//>`;
const pair = (o) => (Array.isArray(o) ? o : [o, o]);
const Seg = ({ of, on, fn, label }) => html`<div class="seg" role="group" aria-label=${label}>${of.map(pair).map(([v, n]) => html`<button key=${String(v)} aria-pressed=${String(v === on)} onClick=${() => fn(v)}>${n}</button>`)}</div>`;
const Tabs = ({ of, on, fn, label }) => html`<div class="tabs" role="tablist" aria-label=${label || 'Parts of this page'}>${of.map(pair).map(([v, n]) => html`<button key=${String(v)} role="tab" aria-selected=${String(v === on)} onClick=${() => fn(v)}>${n}</button>`)}</div>`;
const Pick = ({ of, on, fn, label }) => html`<select aria-label=${label} value=${on} onChange=${(e) => fn(e.target.value)}>${of.map(pair).map(([v, n]) => html`<option value=${v} selected=${v === on}>${n}</option>`)}</select>`;
const Tile = ({ art, t, d, fn }) => html`<button class="tile" onClick=${fn}><${Art} id=${art} size=${28} /><b>${t}</b>${d && html`<small>${d}</small>`}</button>`;
const Pill = ({ c = 'good', children }) => html`<span class="pill"><i style=${`background:var(--${c})`}></i>${children}</span>`;
const Gauge = ({ t, v, max, show }) => html`<div class="gauge"><span>${t}</span><span class="rail" role="img" aria-label=${`${t}: ${show}`}><i class=${v > max ? 'over' : ''} style=${`width:${Math.min(100, (v / max) * 100)}%`}></i></span><em>${show}</em></div>`;
// A little chatbox to tap: the picture of a look or a frame.
const Look = ({ text, on, name, note, fn, children }) => html`<button class=${cx('look', on && 'on')} aria-pressed=${String(!!on)} onClick=${fn}><span class="lookbox"><span>${children || text}</span></span><span class="lookname">${name}${note && html`<small>${note}</small>`}</span></button>`;
const Slide = ({ t, d, v, min, max, step = 1, show, fn }) => html`<div class="lr"><span><b>${t}</b>${d && html`<small>${d}</small>`}</span><input type="range" min=${min} max=${max} step=${step} value=${v} aria-label=${t} onInput=${(e) => fn(+e.target.value)} /><em>${show === undefined ? v : show}</em></div>`;
const Text = ({ v, fn, label, hint, max = 144, grow, onEnter }) => html`<input type="text" class=${grow ? 'grow' : ''} maxlength=${max} aria-label=${label} placeholder=${hint} value=${v} onInput=${(e) => fn(e.target.value)} onKeyDown=${(e) => e.key === 'Enter' && onEnter && onEnter()} />`;
const Empty = ({ children, act, fn }) => html`<div class="empty"><p>${children}</p>${act && html`<button class="btn" onClick=${fn}>${act}</button>`}</div>`;
const Stat = ({ t, v }) => html`<div class="stat"><small>${t}</small><b>${v}</b></div>`;
// A window over the page. Escape and the shade close it.
const Sheet = ({ t, close, children, small }) => html`<div class="shade" onClick=${(e) => e.target === e.currentTarget && close()} onKeyDown=${(e) => e.key === 'Escape' && close()}><div class=${cx('sheet', small && 'small')} role="dialog" aria-modal="true" aria-label=${t}><div class="row"><h2 class="grow">${t}</h2><button class="btn sq" aria-label="Close" onClick=${close}><${Svg} d="M6 6l12 12M18 6L6 18" size=${16} /></button></div>${children}</div></div>`;
// Copy with a word about it.
const copy = (app, text, said = 'Copied') => navigator.clipboard.writeText(text).then(() => PX.toast(app, said));

PX.icon('home', 'M4 11l8-7 8 7v9H4z', 'M10 20v-6h4v6');
PX.icon('style', 'M4 4h16v16H4z', 'M8 16l4-9 4 9M9.500 13h5', '#ff94b8', '#f5ce6e');
PX.icon('addons', 'M4 4h7v7H4zM13 13h7v7h-7z', 'M16.500 4v7M13 7.500h7M4 13h7v7H4z', '#ff9f88', '#c9b8ff');
PX.icon('themes', 'M12 3a9 9 0 1 0 0 18c1.500 0 2-1 1.500-2.200-.6-1.500.4-2.800 2-2.800H18a3 3 0 0 0 3-3c0-5.500-4-10-9-10z', 'M7.500 11.500h.01M10 7.500h.01M15 7.500h.01', '#f5ce6e', '#ff94b8');
PX.icon('settings', C, 'M8 9h8M8 15h8M14 7v4M10 13v4', '#a9b8ff');
PX.icon('update', C, 'M12 7v8M8.500 12l3.500 3.500 3.500-3.500', '#8bddb5');
PX.icon('photo', 'M3 5h18v14H3z', 'M4 17l5-6 4 4 3-3 4 5M16 9h.01', '#7fdfe0', '#ff9f88');
PX.icon('watch', 'M6 7h12v10H6z', 'M8 7l1-4h6l1 4M8 17l1 4h6l1-4M12 10v2.500l2 1', '#86c8f7', '#c9b8ff');
PX.icon('bell', 'M6 17V11a6 6 0 0 1 12 0v6l2 2H4z', 'M10 21.500h4', '#f2b56b');
PX.icon('hand', 'M7 12V6h3v5V4h3v7V5h3v8l2-1v5q-2 5-6 5t-5-5z', 'M3 3h3M18 3h3', '#8bddb5', '#86c8f7');
PX.icon('bolt', 'M13 2L5 13h6l-1 9 9-12h-6z', 'M3 20h3', '#f5ce6e');
PX.icon('body', 'M12 7a2.500 2.500 0 1 0 0-5 2.500 2.500 0 0 0 0 5zM9 9h6v6H9z', 'M9 10l-4 4M15 10l4 4M10.500 15l-1 7M13.500 15l1 7', '#8bddb5');
PX.icon('people', 'M9 11a3.500 3.500 0 1 0 0-7 3.500 3.500 0 0 0 0 7z', 'M2.500 20q.5-6 6.500-6t6.500 6M16 4.500a3.500 3.500 0 0 1 0 6.500M18 14.500q3.500 1 3.500 5.500', '#ff94b8', '#86c8f7');
PX.icon('crew', 'M12 21c-4.500 0-7-2.800-7-6.500 0-3 2-4.500 3-7 1.500 1 2 2 2.200 3.200C12 8.500 12.500 6 12 3c4 2 7 6.500 7 11.500 0 3.700-2.500 6.500-7 6.500z', 'M12 21v-5', '#ff9f88', '#f5ce6e');
// Parts that came with version 2.
Object.entries({ date: ['Date', 'time', 'Today, the way you like to write it.'], countdown: ['Countdown', 'time', 'How long until a birthday, a stream or an event.'], uptime: ['Time online', 'time', 'How long Phoenix VR has been running.'], counter: ['Counters', 'bolt', 'Things you count, like deaths or hugs.'], vrtime: ['VR app and time', 'fps', 'Which VR app you are in, and for how long.'], posture: ['Posture', 'body', 'Standing, sitting or lying down.'], steps: ['Steps', 'body', 'Steps you took in VR today.'], lastfm: ['Last.fm', 'music', 'Your listening numbers.'], volume: ['Volume', 'sound', 'How loud your PC is.'], blank: ['Empty line', 'app', 'A little space between parts.'], blank2: ['Empty line 2', 'app', 'A little space between parts.'], blank3: ['Empty line 3', 'app', 'A little space between parts.'] }).forEach(([id, [name, art, about]]) => { F[id] = [name, F[art][1], F[art][2], about, []]; ART[id] = ART[art]; });

// Pages from before version 2 that keep working as they are.
PX.page({ id: 'heart', name: 'Heart rate', art: 'heart', group: 'Your chatbox', order: 15, tag: 'Beta', sub: 'Your watch, band or strap', words: 'pulse bpm watch strap', view: (a, s, l) => a.heart(s, l) });
PX.page({ id: 'themes', name: 'Themes', art: 'themes', group: 'Phoenix VR', order: 40, sub: 'How Phoenix VR itself looks', words: 'color dark light', view: (a, s) => a.themes(s) });
PX.page({ id: 'options', name: 'Settings', art: 'settings', group: 'Phoenix VR', order: 41, split: true, sub: 'Every option, feature by feature', words: 'options', view: (a, s, l) => a.options(s, l) });
PX.page({ id: 'updates', name: 'Updates', art: 'update', group: 'Phoenix VR', order: 42, sub: 'New versions, and what changed', view: (a, s, l) => a.updates(s, l) });
PX.page({ id: 'peak', name: 'My Puffco', art: 'dabs', group: 'Phoenix VR', order: 43, sub: 'Your Peak or Proxy', words: 'puffco peak proxy dab', hide: (a, s, l) => !s.peak || !s.peak.on, view: (a, s, l) => a.puffco(s, l) });
PX.page({ id: 'crew', name: 'First flight', art: 'crew', group: 'Phoenix VR', order: 44, sub: 'The people who tried it first', hide: (a) => !a.state.found, view: (a) => a.crew() });
// Reached from other pages, so they are not in the sidebar.
PX.page({ id: 'status', name: 'Messages', art: 'status', side: false, from: 'chatbox', sub: 'Your status messages and away messages', words: 'status afk away', view: (a, s, l) => html`${a.sets(s, l)}${a.status(s, l)}` });
PX.page({ id: 'layouts', name: 'Layouts and icons', art: 'style', side: false, from: 'appearance', sub: 'Lines and symbols around your text', words: 'icons border', view: (a, s, l) => a.layouts(s, l) });
PX.find((a) => a.schema.flatMap((x) => [{ name: x.name, note: 'Settings', words: '', go: () => a.setState({ tab: 'options', sec: x.id }) }, ...x.groups.flatMap((g) => g.items.map((i) => ({ name: i.label, note: x.name, words: g.name, go: () => a.setState({ tab: 'options', sec: x.id }) })))]));

// Everything around the page: sidebar, header and the chatbox on the right.
const Shell = ({ app, s, l }) => {
  const see = PX.pages.filter((p) => !(p.hide && p.hide(app, s, l)) && !(l.quest && p.pc)); const at = see.find((p) => p.id === app.state.tab) || see.find((p) => p.id === 'home') || see[0]; const simple = app.x('shell').simple; const [, go] = [0, (id) => { app.setState({ tab: id }); if (id === 'updates') send('update_tab'); }];
  const mode = html`<div class="mode" role="group" aria-label="How much to show">${[['Normal', false], ['Simple', true]].map(([n, v]) => html`<button aria-pressed=${String(simple === v)} onClick=${() => { app.setX('shell', { simple: v }); app.setState({ tab: 'home' }); }}>${n}</button>`)}</div>`;
  const brand = html`<div class="brand" onClick=${() => app.tap()}><span class=${'art' + (app.state.lit ? ' lit' : '')}><img src="logo.png" alt="" /></span><strong>Phoenix VR</strong></div>`;
  const find = html`<button class="findbtn" title="Find anything (Ctrl K)" onClick=${() => app.setState({ find: true })}><${Svg} d="M11 18a7 7 0 1 0 0-14 7 7 0 0 0 0 14zM20 20l-4-4" size=${17} /><span class="grow">Find anything</span><kbd>Ctrl K</kbd></button>`;
  const groups = [...new Set(see.filter((p) => p.side !== false).map((p) => p.group || ''))].sort((a, b) => ['', 'Your chatbox', 'In VR', 'VRChat', 'Phoenix VR'].indexOf(a) - ['', 'Your chatbox', 'In VR', 'VRChat', 'Phoenix VR'].indexOf(b));
  const title = at.id === 'peak' && app.state.g ? app.state.g.name || 'New light' : at.title ? at.title(app, s, l) : typeof at.name === 'function' ? at.name(app, s, l) : at.name; const sub = typeof at.sub === 'function' ? at.sub(app, s, l) : at.sub; const back = at.from || (simple && at.id !== 'home' ? 'home' : '');
  return html`<div class=${cx('shell', !l.vrInfo && 'moves', simple && 'simple', app.x('shell').compact && 'compact')}>
    ${!simple && html`<nav class="nav" aria-label="Pages">${mode}${brand}${find}
      ${groups.map((g) => html`<div class="navgroup" key=${g}>${g && html`<div class="navname">${g}</div>`}${see.filter((p) => p.side !== false && (p.group || '') === g).map((p) => html`<button key=${p.id} class=${p.id === at.id || p.id === at.from ? 'on' : ''} title=${p.name} aria-current=${p.id === at.id ? 'page' : 'false'} onClick=${() => go(p.id)}><${Art} id=${p.art} size=${21} /><span>${p.name}</span>${p.tag && html`<em class="beta">${p.tag}</em>`}${p.id === 'updates' && l.update.phase === 'ready' && html`<em class="beta">New</em>`}</button>`)}</div>`)}</nav>`}
    <main class=${cx('page', at.split && 'split')} key=${at.id}>
      ${simple && html`<div class="row simpletop">${brand}<span class="grow"></span>${find}${mode}</div>`}
      <header class="head">${back && html`<button class="btn sq" aria-label="Back" onClick=${() => go(back)}><${Svg} d="M15 5l-7 7 7 7" size=${18} /></button>`}<div class="grow"><h1>${title}${at.tag && html` <em class="beta">${at.tag}</em>`}</h1>${sub && html`<p class="muted">${sub}</p>`}</div>
        <div class="pills">${!l.quest && html`<${Pill} c=${l.vrchat ? 'good' : 'off'}>${l.vrchat ? 'VRChat' : 'VRChat is closed'}<//>`}${!l.quest && html`<${Pill} c=${l.vrInfo ? 'good' : 'off'}>${l.vrInfo ? 'SteamVR' : 'SteamVR is off'}<//>`}${l.hr.bpm && html`<${Pill} c="heart">${l.hr.bpm} bpm<//>`}</div>
        <button class="btn line sm" title="Shows a short hello in your chatbox" onClick=${() => { app.doX('talk', 'say', { text: 'Phoenix VR is working!' }); PX.toast(app, s.sending ? 'Sent. Look above your head in VRChat.' : 'Sending is off. Turn on Send to VRChat first.'); }}>Test</button><button class="btn line sm" onClick=${() => app.setState({ setup: undefined, wizard: 1 })}>Set up</button></header>
      ${at.view(app, s, l)}
    </main>
    <${Dock} app=${app} s=${s} l=${l} />
    ${PX.over.map((f, i) => html`<div key=${'o' + i} style="display:contents">${f(app, s, l)}</div>`)}
    ${app.state.toast && html`<div class="toast" role="status">${app.state.toast}</div>`}
    ${app.state.lit && html`<div class="egg" role="status"><${Svg} d=${FLAME} size=${20} w=${1.8} color="var(--accent)" />Secret tab found</div>`}
  </div>`;
};
const Dock = ({ app, s, l }) => {
  const st = app.state; const text = l.text || ''; const rows = text ? text.split('\n') : []; const broad = Math.max(0, ...rows.map(PX.wide)); const talk = app.x('talk');
  const where = !s.sending ? 'Paused' : l.quest ? 'Running on your Quest' : !l.vrchat ? 'VRChat is not open' : l.vr ? 'Running in VR' : 'Running on desktop';
  const say = () => { const t = st.draft.trim(); if (l.say && !t) send('clear'); else if (t) { app.doX('talk', 'say', { text: t }); app.setState({ draft: '' }); } };
  const note = l.session ? 'Showing your Puffco session' : l.away ? 'Showing your away message' : l.say ? 'Showing your message' : l.dropped.length ? 'Left out: ' + l.dropped.map((d) => (F[d] || [d])[0]).join(', ') : l.x.style.note || 'Everything fits';
  return html`<aside class="side" aria-label="Chatbox and quick controls">
    <div class="row"><div class="grow"><strong>Send to VRChat</strong><div class="small" style=${`color:var(--${s.sending && l.vrchat ? 'good' : 'dim'})`}>${where}</div></div><${Switch} on=${s.sending} label="Send to VRChat" onClick=${() => app.edit((x) => { x.sending = !x.sending; })} /></div>
    ${l.other && s.sending && html`<div class="warn small">MagicChatbox is open too. Close it, or the two will keep replacing each other’s text.</div>`}
    <div class="bubble" style=${s.sending ? '' : 'opacity:.5'}><div aria-label="Your chatbox">${text || html`<span style="opacity:.75">Turn on a part to fill your chatbox</span>`}</div></div>
    <div class="gauges"><${Gauge} t="Lines" v=${rows.length} max=${9} show=${rows.length + ' of 9'} /><${Gauge} t="Widest line" v=${broad} max=${29} show=${Math.round(broad) + ' of 29'} /><${Gauge} t="Characters" v=${l.count} max=${144} show=${l.count + ' of 144'} /><p class="small muted" role="status">${note}</p></div>
    <div class="row" style="gap:8px"><input class="grow" type="text" maxlength="144" aria-label="Say something in VRChat" placeholder="Say something" value=${st.draft} onInput=${(e) => app.setState({ draft: e.target.value })} onKeyDown=${(e) => e.key === 'Enter' && say()} /><button class="btn light" onClick=${say}>${l.say && !st.draft.trim() ? 'Clear' : 'Send'}</button></div>
    <div class="two"><button class=${'btn' + (l.away ? ' gold' : '')} disabled=${l.awayAuto} onClick=${() => send('away', { on: !l.away })}>${l.away ? 'I’m back' : 'Go AFK'}</button><button class="btn" onClick=${() => send('mic')}>Mute mic</button><button class="btn" onClick=${() => send('next')}>Next message</button><button class="btn" onClick=${() => { send('clear'); send('away', { on: false }); }}>Clear</button></div>
    ${app.x('looks').id && html`<div class="row" style="gap:8px"><span class="grow small">Look: <b>${(((app.xl('looks') || {}).list || []).find((x) => x.id === app.x('looks').id) || {}).name || ''}</b></span><button class="btn sm" onClick=${() => app.doX('looks', 'wear', { id: '' })}>Take it off</button></div>`}
    ${PX.dockers.map((f) => f(app, s, l))}
    ${talk.phrases.length > 0 && html`<section><strong>Quick phrases</strong><div class="chips">${talk.phrases.slice(0, 14).map((p) => html`<button key=${p.id} class="chip" onClick=${() => app.doX('talk', 'say', { text: p.text })}>${p.text}</button>`)}</div></section>`}
  </aside>`;
};
// What a tab opens slides in softly. Not in VR, and not when Windows' own animations are off. Clicking the open tab again does nothing.
addEventListener('click', (e) => { const b = e.target.closest && e.target.closest('.tabs button,.optnav button,.swap button'); if (!b || window.INVR || matchMedia('(prefers-reduced-motion:reduce)').matches || b.matches('.on,[aria-selected=true],[aria-pressed=true]')) return;
  requestAnimationFrame(() => setTimeout(() => { if (!b.isConnected) return; const bar = b.closest('.tabs,.optnav,.swap'); for (let n = bar.nextElementSibling; n; n = n.nextElementSibling) n.animate([{ opacity: 0, transform: 'translateY(8px)' }, { opacity: 1, transform: 'none' }], { duration: 200, easing: 'cubic-bezier(.2,.7,.3,1)' }); })); }, true);
// Ctrl K from anywhere, and no surprise from Escape in a text box.
addEventListener('keydown', (e) => { if (e.ctrlKey && !e.shiftKey && !e.altKey && e.key.toLowerCase() === 'k' && window.APP && !window.APP.drop) { e.preventDefault(); window.APP.setState({ find: true }); } });
