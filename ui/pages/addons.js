// The add-ons page, themes, the background, streamer mode, and the settings about the window itself.
const ADDONS_SAY = { status: 'Your own messages', heart: 'Your live pulse', app: 'What you have open', music: 'What is playing', spotify: 'Song, likes and more', pc: 'CPU, graphics, memory', time: 'Your local time', weather: 'Outside, in your town', world: 'World, people, who joins', fps: 'Frame rate in VR', battery: 'Headset, hands, trackers', net: 'Down and up', tiktok: 'Viewers and gifts', dabs: 'Counted by your Peak', sound: 'Last clip you played', date: 'Today, your way', countdown: 'Until something nice', uptime: 'How long this has run', counter: 'Deaths, hugs, anything', vrtime: 'Which app, how long', posture: 'Standing, sitting, lying', steps: 'Taken in VR today', lastfm: 'Your listening numbers', volume: 'How loud your PC is' };
const ADDONS_NAME = { status: 'Messages', app: 'Active window', world: 'World and people', battery: 'Batteries', tiktok: 'TikTok Live', music: 'Now playing' };
const ADDONS_GROUPS = [['In VR', []], ['Sound', []], ['Chatbox', ['status', 'heart', 'time', 'weather', 'world', 'posture', 'steps', 'counter', 'countdown', 'date', 'uptime', 'tiktok', 'sound', 'dabs']], ['Music', ['music', 'spotify']], ['Your PC', ['pc', 'battery', 'fps', 'net', 'app', 'vrtime', 'volume']]];
// Tools with a page of their own. m is the area, and keys are the names its switch may have. A `part` only shows when its switch exists.
const ADDONS_TOOLS = [
  { id: 'body', art: 'body', t: 'Full body', d: 'Legs without trackers', group: 'In VR', page: 'body', m: 'body', keys: ['on'] },
  { id: 'watch', art: 'watch', t: 'Wrist watch', d: 'Time, music and buttons', group: 'In VR', page: 'watch', m: 'watch', keys: ['on'] },
  { id: 'alert', art: 'bell', t: 'Alerts', d: 'Cards when someone joins', group: 'In VR', page: 'watch', m: 'alert', keys: ['on'] },
  { id: 'dash', art: 'fps', t: 'SteamVR panel', d: 'Buttons in your dashboard', group: 'In VR', page: 'overlay', m: 'overlay', keys: ['dash', 'dash_on', 'dashboard', 'panel_on'], part: true },
  { id: 'glide', art: 'hand', t: 'Move around', d: 'Pull and turn the world', group: 'In VR', page: 'glide', m: 'glide', keys: ['on'] },
  { id: 'fly', art: 'bolt', t: 'Fly button', d: 'For avatars with flying', group: 'In VR', page: 'glide', m: 'glide', keys: ['fly', 'fly_on'], part: true },
  { id: 'overlay', art: 'app', t: 'Game overlay', d: 'Chatbox over your game', group: 'In VR', page: 'overlay', m: 'overlay', keys: ['on'] },
  { id: 'read', art: 'voice', t: 'Read aloud', d: 'Speaks your messages', group: 'Sound', page: 'voice', m: 'voice', keys: ['on'] },
  { id: 'board', art: 'sound', t: 'Soundboard', d: 'Clips in one tap', group: 'Sound', page: 'voice', m: 'voice', keys: ['board', 'sounds_on', 'board_on', 'soundboard'], part: true },
  { id: 'hear', art: 'voice', t: 'Talk to type', d: 'Your voice, as text', group: 'Sound', page: 'voice', m: 'voice', keys: ['talk', 'talk_on', 'hear', 'hear_on', 'listen'], part: true },
  { id: 'translate', art: 'status', t: 'Translate', d: 'Your messages, another language', group: 'Chatbox', page: 'voice', m: 'voice', keys: ['translate', 'translate_on', 'tr_on'], part: true }
];
const addonsHas = (id) => PX.pages.some((p) => p.id === id);
// Where the options of a part are.
const addonsOptions = (app, id) => { const to = { date: 'chatbox', countdown: 'chatbox', uptime: 'chatbox', counter: 'chatbox', vrtime: 'myvr', posture: 'glide', steps: 'glide' }[id]; if (to) app.setState({ tab: addonsHas(to) ? to : 'chatbox' }); else app.more(id); };
const addonsCard = ({ id, art, t, d, on, flip, open }) => html`<div class="adcard" key=${id}><button class="adopen" aria-label=${t + ', options'} onClick=${open}><${Art} id=${art} size=${26} /><span><b>${t}</b><small title=${d}>${d}</small></span></button>${flip ? html`<${Switch} on=${on} label=${t} onClick=${flip} />` : html`<button class="btn sm" aria-label=${'Open ' + t} onClick=${open}>Open</button>`}</div>`;
const addonsAll = (app, s, l) => {
  const parts = s.features.filter((f) => F[f.id] && ADDONS_SAY[f.id] && !LATER[f.id]).filter((f) => f.id !== 'dabs' || s.peak.on).map((f) => { const now = f.on && (l.notes[f.id] || '').split('\n')[0]; return { id: f.id, art: f.id, t: QUEST ? F[f.id][0] : ADDONS_NAME[f.id] || F[f.id][0], d: now || ADDONS_SAY[f.id], words: F[f.id].slice(3, 4) + ' ' + F[f.id][0], group: (ADDONS_GROUPS.find((g) => g[1].includes(f.id)) || ['Chatbox'])[0], on: f.on, flip: () => app.flip(f.id), open: () => addonsOptions(app, f.id) }; });
  const tools = l.quest ? [] : ADDONS_TOOLS.filter((x) => addonsHas(x.page) && s.x[x.m]).map((x) => { const k = x.keys.find((y) => typeof s.x[x.m][y] === 'boolean'); return !k && x.part ? null : { ...x, words: '', on: k && s.x[x.m][k], flip: k && (() => app.setX(x.m, { [k]: !app.x(x.m)[k] })), open: () => app.setState({ tab: x.page }) }; }).filter(Boolean);
  if (!l.quest) tools.push({ id: 'z_vr', art: 'bolt', t: 'Start with SteamVR', d: 'Opens by itself', words: 'auto', group: 'Your PC', on: app.o('z_vr'), flip: () => app.setO('z_vr', !app.o('z_vr')), open: () => app.setState({ tab: 'options', sec: 'sys' }) });
  return ADDONS_GROUPS.map(([g, order]) => [g, [...tools.filter((x) => x.group === g && x.id !== 'z_vr' && x.id !== 'translate'), ...parts.filter((x) => x.group === g).sort((a, b) => order.indexOf(a.id) - order.indexOf(b.id)), ...tools.filter((x) => x.group === g && ['z_vr', 'translate'].includes(x.id))]]);
};
PX.page({ id: 'addons', name: 'Add-ons', art: 'addons', group: 'Your chatbox', order: 12, sub: 'Turn on what you like', words: 'extras overlay sound', view: (app, s, l) => {
  const [m, set] = PX.mem(app, 'addons', { q: '' }); const q = m.q.trim().toLowerCase();
  const got = addonsAll(app, s, l).map(([g, v]) => [g, v.filter((x) => !q || `${x.t} ${x.words} ${ADDONS_SAY[x.id] || x.d} ${g}`.toLowerCase().includes(q))]).filter((x) => x[1].length);
  return html`<input type="search" class="adfind" aria-label="Search add-ons" placeholder="Search add-ons" maxlength="60" value=${m.q} onInput=${(e) => set({ q: e.target.value })} />
    ${got.map(([g, v]) => html`<section key=${g}><h2>${g}</h2><div class="adgrid">${v.map(addonsCard)}</div></section>`)}
    ${!got.length && html`<${Empty} act="Clear the search" fn=${() => set({ q: '' })}>Nothing is called “${m.q.trim()}”.<//>`}`;
} });
PX.css(`.adfind{min-height:44px;border:0;border-radius:10px;background:var(--field);padding:0 12px;user-select:text;width:100%}
.adgrid{display:grid;grid-template-columns:repeat(auto-fill,minmax(270px,1fr));gap:12px}
.adcard{display:flex;align-items:center;gap:8px;min-height:68px;padding:0 16px 0 0;border-radius:14px;background:var(--panel);box-shadow:inset 0 0 0 1px var(--line);min-width:0}.adcard:hover{background:var(--field)}
.adopen{flex:1;min-width:0;display:flex;align-items:center;gap:14px;text-align:left;align-self:stretch;padding:10px 0 10px 16px;border-radius:14px}.adopen>span:last-child{min-width:0}.adopen b,.adopen small{display:block;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}.adopen small{color:var(--dim);font-size:14px}
.compact .adcard{min-height:56px}
.thlook{position:relative}.adwarn{margin:0}.adcode{flex:1 1 220px;max-width:460px}
.adback{position:fixed;inset:0;z-index:-1;overflow:hidden;pointer-events:none}.adback img,.adback canvas{position:absolute;inset:0;width:100%;height:100%;display:block}.adback .pic{object-fit:cover}.adback i{position:absolute;inset:0;background:var(--bg)}
.pic-on .page{text-shadow:0 0 8px var(--bg),0 0 3px var(--bg),0 0 1px var(--bg)}.pic-on .page :is(.card,.adcard,.tile,.btn,.optnav,.lookbox,.thlook,.warn,.empty,.stage,.seg button[aria-pressed=true],.tabs button[aria-selected=true]){text-shadow:none}
.pic-on .page>.muted,.pic-on .head p,.pic-on .tabs button:not([aria-selected=true]){color:var(--ink)}.pic-on .optpage{background:color-mix(in srgb,var(--bg) var(--solid),transparent);text-shadow:none}
.pic-on .nav{background:color-mix(in srgb,var(--bg) var(--solid),transparent)}
.glass :is(.side,.card,.adcard,.tile,.empty,.pill,.mode,.findbtn){background:color-mix(in srgb,var(--panel) var(--solid),transparent)}
.ringed .bubble{box-shadow:0 0 0 2px var(--accent)}
.hiding input:is([aria-label*="address" i],[aria-label*="world" i],[aria-label*="person" i],[aria-label*="code" i],[aria-label*="town" i],[aria-label*="your name" i],[aria-label*="nick" i],[aria-label*="key" i],[aria-label*="client id" i]){-webkit-text-security:disc}
.adsc{display:grid;grid-template-columns:repeat(auto-fill,minmax(140px,1fr));gap:12px}.adsc button{text-align:left}.adsc span{display:block;height:84px;border-radius:12px;border:2px solid var(--line);overflow:hidden;background:var(--bg)}.adsc [aria-pressed=true] span{border-color:var(--accent)}.adsc canvas{width:100%;height:100%;display:block}.adsc b{display:block;font-weight:500;padding:7px 2px 0}
.adlog{max-height:52vh;overflow:auto;background:var(--box);color:var(--box-ink);border-radius:12px;padding:12px 14px;font:13px/1.55 Consolas,ui-monospace,monospace;white-space:pre-wrap;overflow-wrap:anywhere;user-select:text}
.adports{display:flex;flex-wrap:wrap;gap:8px;align-items:center}.adports input{width:110px}.adbar{position:fixed;left:50%;bottom:26px;transform:translateX(-50%);z-index:31;display:flex;align-items:center;gap:14px;background:var(--panel);box-shadow:0 0 0 1px var(--line),0 10px 40px #0008;padding:10px 12px 10px 18px;border-radius:14px;max-width:92vw}
.hs .adfind{min-height:50px}`);

// Themes.
const addonsB64 = (o) => btoa(unescape(encodeURIComponent(JSON.stringify(o)))).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
const addonsUn64 = (t) => JSON.parse(decodeURIComponent(escape(atob(t.replace(/-/g, '+').replace(/_/g, '/')))));
const addonsName = (t) => [...String(t || '')].filter((c) => c >= ' ' && c !== '\x7f').join('').trim().slice(0, 24);
const addonsThemeCode = (t) => 'PHX-T1-' + addonsB64({ n: addonsName(t.name), c: [t.bg, t.panel, t.text, t.accent] });
// Nothing in a code is trusted: four real colors and a short name, or nothing.
const addonsThemeRead = (code) => { try { const q = String(code).replace(/\s/g, ''); if (!q.startsWith('PHX-T1-') || q.length > 600) return null; const o = addonsUn64(q.slice(7)); if (!o || !Array.isArray(o.c) || o.c.length !== 4 || !o.c.every((c) => typeof c === 'string' && HEX.test(c))) return null; const [bg, panel, text, accent] = o.c.map((c) => c.toLowerCase()); return { name: addonsName(typeof o.n === 'string' ? o.n : '') || 'Shared theme', bg, panel, text, accent }; } catch { return null; } };
// What would be hard to read, in plain words. The first one matters most.
const addonsPoor = (t) => (Math.min(ratio(t.text, t.bg), ratio(t.text, t.panel)) < 4.5 ? 'The text will be hard to read on these backgrounds. Make it lighter or darker.' : Math.min(ratio(t.accent, t.bg), ratio(t.accent, t.panel)) < 2 ? 'The accent nearly disappears on these backgrounds, so switches will be hard to see.' : (lum(t.bg) > 0.35) !== (lum(t.panel) > 0.35) ? 'One background is light and the other dark, so some icons may be hard to see.' : '');
const addonsNote = (app, at) => { const x = app.xl('shell'); return x.msg && x.at === at && html`<p class=${x.ok ? 'muted small' : 'warn'} role="status">${x.msg}</p>`; };
const ADDONS_SCENES = [['none', 'Nothing'], ['petals', 'Petals'], ['snow', 'Snow'], ['embers', 'Embers'], ['bubbles', 'Bubbles'], ['stars', 'Stars'], ['night', 'Night sky'], ['meteors', 'Meteors']];
const addonsThemes = (app, s) => {
  const [m, set] = PX.mem(app, 'themes', { tab: 'ready', name: '', code: '', bad: '' }); const t = s.theme; const x = s.x.shell; const quest = app.state.l.quest;
  const pick = (y) => app.edit((n) => { n.theme = { ...y }; }); const setS = (p) => app.setX('shell', p);
  const keep = (y, name) => { if (s.my_themes.length >= 60) return PX.toast(app, 'You have 60 themes. Delete one first.'); app.edit((n) => { const z = { id: 'mine-' + Date.now(), name, bg: y.bg, panel: y.panel, text: y.text, accent: y.accent }; n.my_themes.push(z); n.theme = { ...z }; }); PX.toast(app, `Saved as ${name}`); };
  const save = () => { keep(t, addonsName(m.name) || 'My theme'); set({ name: '' }); };
  const read = () => { const y = addonsThemeRead(m.code); if (!y) return set({ bad: 'That is not a theme code. They start with PHX-T1.' }); set({ code: '', bad: '' }); keep(y, y.name); };
  const card = (y, mine) => html`<div class="thcard" key=${y.id}><button class=${'th' + (t.id === y.id ? ' on' : '')} aria-pressed=${String(t.id === y.id)} onClick=${() => pick(y)}><span class="thlook" aria-hidden="true" style=${'background:' + y.bg}><span class="a"><b style=${'color:' + y.text}>Aa</b><span class="row" style="gap:8px"><i style=${'flex:1;height:5px;background:' + mix(y.panel, y.text, 0.25)}></i><i style=${'width:22px;height:13px;background:' + y.accent}></i></span></span><span style=${'width:36%;background:' + y.panel}></span></span><span class="thname">${y.name}</span></button>${mine && html`<button class="link del" title="Delete" aria-label=${'Delete ' + y.name} onClick=${() => app.edit((n) => { n.my_themes = n.my_themes.filter((z) => z.id !== y.id); if (n.theme.id === y.id) n.theme.id = 'edit'; })}><${Svg} d="M6 6l12 12M18 6L6 18" size=${16} /></button>`}</div>`;
  const poor = addonsPoor(t);
  return html`<${Tabs} label="Parts of Themes" of=${[['ready', 'Themes'], ['own', 'Your colors'], ['back', 'Background']]} on=${m.tab} fn=${(v) => set({ tab: v })} />
    ${m.tab === 'ready' && html`${s.my_themes.length > 0 && html`<section><h2>Your themes</h2><div class="ths">${s.my_themes.map((y) => card(y, true))}</div></section>`}
      <section>${s.my_themes.length > 0 && html`<h2>Ready-made themes</h2>`}<div class="ths">${THEMES.map((y) => card(y))}</div></section>`}
    ${m.tab === 'own' && html`<${Card} t="Colors" d="Every other shade is worked out from these four."><div class="cols">${[['Background', 'bg'], ['Panels', 'panel'], ['Text', 'text'], ['Accent', 'accent']].map(([n, k]) => html`<label class="col" key=${k}><input type="color" aria-label=${n + ' color'} value=${t[k]} onInput=${(e) => { const v = e.target.value; app.edit((y) => { y.theme[k] = v; y.theme.id = 'edit'; }); }} /><span><b>${n}</b><span class="small muted">${t[k]}</span></span></label>`)}</div>
        ${poor && html`<p class="warn" role="status">${poor}</p>`}
        <div class="row wrap" style="margin-top:14px"><input type="text" maxlength="24" aria-label="Theme name" placeholder="Name your theme" value=${m.name} onInput=${(e) => set({ name: e.target.value })} onKeyDown=${(e) => e.key === 'Enter' && save()} style="flex:1 1 200px;max-width:320px" /><button class="btn gold" onClick=${save}>Save theme</button></div><//>
      <${Card} t="Share" d="A code holds the colors and the name, nothing else."><${Row} t="These colors" d="Send the code to a friend"><button class="btn" onClick=${() => copy(app, addonsThemeCode(t), 'Theme code copied')}>Copy code</button><//>
        <div class="row wrap" style="margin-top:10px"><input type="text" class="adcode" maxlength="600" aria-label="Theme code" placeholder="Paste a code here" value=${m.code} onInput=${(e) => set({ code: e.target.value, bad: '' })} onKeyDown=${(e) => e.key === 'Enter' && read()} /><button class="btn" disabled=${!m.code.trim()} onClick=${read}>Add theme</button></div>${m.bad && html`<p class="warn" role="status">${m.bad}</p>`}<//>
      <${Card} t="Icons"><${Row} t="Icon colors" d="Their own colors, or all in your accent"><${Seg} label="Icon colors" of=${[[false, 'Own colors'], [true, 'Accent']]} on=${s.mono_icons} fn=${(v) => app.edit((y) => { y.mono_icons = v; })} /><//><//>`}
    ${m.tab === 'back' && html`${!quest && html`<${Card} t="Picture" d="A picture or GIF behind the window, 8 MB at most. It stays on this PC."><div class="row wrap"><button class="btn" onClick=${() => app.doX('shell', 'picture')}>${x.picture ? 'Change picture' : 'Choose a picture'}</button>${x.picture && html`<button class="btn line" onClick=${() => app.doX('shell', 'no_picture')}>Remove</button>`}</div>${addonsNote(app, 'picture')}
        ${x.picture && html`<${Slide} t="Fade" d="Higher is easier to read" v=${x.dim} min=${0} max=${90} step=${5} show=${x.dim + '%'} fn=${(v) => setS({ dim: v })} /><${Slide} t="Blur" v=${x.blur} min=${0} max=${30} show=${x.blur ? x.blur + ' px' : 'Off'} fn=${(v) => setS({ blur: v })} />`}<//>`}
      <${Card} t="Moving scene" d="Rests by itself while you are in VR, playing, or away from this window."><div class="adsc">${ADDONS_SCENES.map(([id, n]) => html`<button key=${id} aria-pressed=${String(x.scene === id)} onClick=${() => setS({ scene: id })}><span><${AddonsStill} scene=${id} theme=${t} /></span><b>${n}</b></button>`)}</div><//>
      ${(x.picture || x.scene !== 'none') && html`<${Card} t="Panels"><${Slide} t="Solid" d="Lower lets the background through" v=${x.solid} min=${40} max=${100} step=${5} show=${x.solid + '%'} fn=${(v) => setS({ solid: v })} /><//>`}`}`;
};

// The moving scenes. Everything is worked out from the time and a few numbers per speck, so a still picture is just one moment.
const ADDONS_CALM = matchMedia('(prefers-reduced-motion: reduce)');
const addonsRests = (l) => !!(document.hidden || window.SHUT || window.INVR || ADDONS_CALM.matches || (l && l.vrchat && !document.hasFocus()));
const addonsRnd = (n) => { const v = Math.sin(n * 127.1 + 311.7) * 43758.5453; return v - Math.floor(v); };
const addonsPaint = (k, W, H, scene, th, t, few) => {
  k.clearRect(0, 0, W, H); if (scene === 'none') return; const light = lum(th.bg) > 0.35; const pale = light ? mix(th.bg, th.text, 0.38) : '#ffffff'; const n = few || Math.min(60, Math.round((W * H) / 26000)); const wrap = (v, m) => ((v % m) + m) % m;
  const dot = (x, y, r, c, a) => { k.globalAlpha = a; k.fillStyle = c; k.beginPath(); k.arc(x, y, r, 0, 7); k.fill(); };
  const sky = (m) => { for (let i = 0; i < m; i++) dot(addonsRnd(i) * W, addonsRnd(i + 90) * H, (few ? 1 : 0) + 0.6 + addonsRnd(i + 40) * 1.1, pale, 0.18 + 0.5 * (0.5 + 0.5 * Math.sin(t * (0.4 + addonsRnd(i + 7)) + i * 2))); };
  if (scene === 'stars') sky(n * 2);
  else if (scene === 'night') { sky(Math.round(n * 1.4)); const r = Math.min(W, H) * (few ? 0.17 : 0.075); const x = W * 0.76, y = H * 0.2 + r; k.globalAlpha = 0.1; k.fillStyle = light ? th.accent : '#fff3cf'; for (const g of [1.9, 1.45]) { k.beginPath(); k.arc(x, y, r * g, 0, 7); k.fill(); } k.globalAlpha = 0.75; k.beginPath(); k.arc(x, y, r, 0.6, 4.3); k.arc(x + r * 0.42, y - r * 0.2, r * 0.86, 3.95, 0.95, true); k.fill(); }
  else if (scene === 'meteors') { sky(n); const m = few ? 2 : 3; for (let i = 0; i < m; i++) { const every = 7 + i * 4; const p = few ? 0.5 : wrap(t + i * 3.1, every); if (p > 1.3) continue; const turn = few ? i : Math.floor((t + i * 3.1) / every) + i * 50; const x = addonsRnd(turn) * W * 0.8 + W * 0.2 - p * W * 0.32, y = addonsRnd(turn + 5) * H * 0.4 + p * W * 0.2; const len = W * 0.1; const g = k.createLinearGradient(x, y, x + len, y - len * 0.62); g.addColorStop(0, pale); g.addColorStop(1, pale + '00'); k.globalAlpha = 0.8 * Math.sin((Math.min(p, 1.3) / 1.3) * Math.PI); k.strokeStyle = g; k.lineWidth = 1.8; k.beginPath(); k.moveTo(x, y); k.lineTo(x + len, y - len * 0.62); k.stroke(); } }
  else for (let i = 0; i < n; i++) {
    const a = addonsRnd(i), b = addonsRnd(i + 50), c = addonsRnd(i + 110); const s = few ? 2 : 1;
    if (scene === 'snow') dot(wrap(a * W + Math.sin(t * 0.4 + i) * 18, W), wrap(b * (H + 20) + t * (12 + c * 22), H + 20) - 10, (1 + c * 2.2) * s, pale, 0.25 + c * 0.5);
    else if (scene === 'petals') { const x = wrap(a * W + t * (8 + c * 14) + Math.sin(t * 0.7 + i) * 24, W + 40) - 20, y = wrap(b * (H + 40) + t * (14 + c * 20), H + 40) - 20; k.save(); k.translate(x, y); k.rotate(t * (0.3 + a) + i); k.scale(1, 0.45 + 0.35 * Math.sin(t * 0.9 + i)); k.globalAlpha = 0.35 + c * 0.35; k.fillStyle = light ? '#e0709a' : '#ffb3cc'; const r = (4 + c * 4) * s; k.beginPath(); k.moveTo(0, r); k.quadraticCurveTo(r * 1.3, -r * 0.3, 0, -r); k.quadraticCurveTo(-r * 1.3, -r * 0.3, 0, r); k.fill(); k.restore(); }
    else if (scene === 'embers') { const p = wrap(b + t * (0.03 + c * 0.05), 1); const x = a * W + Math.sin(t * 0.8 + i * 3) * 16, y = H * (1.02 - p * 0.95); const f = Math.sin(p * Math.PI) * (0.65 + 0.35 * Math.sin(t * 5 + i)); const e = light ? '#d9480f' : '#ff9147'; dot(x, y, (3.4 + c * 2) * s, e, f * 0.14); dot(x, y, (1 + c * 1.3) * s, e, f * 0.8); }
    else if (scene === 'bubbles') { const r = (4 + c * 13) * s; const x = a * W + Math.sin(t * 0.5 + i) * 14, y = H + r - wrap(b * (H + r * 2) + t * (10 + (1 - c) * 18), H + r * 2); k.globalAlpha = 0.18 + c * 0.2; k.strokeStyle = light ? th.accent : mix(th.accent, '#ffffff', 0.35); k.lineWidth = 1.2; k.beginPath(); k.arc(x, y, r, 0, 7); k.stroke(); k.beginPath(); k.arc(x, y, r * 0.68, 3.5, 4.5); k.stroke(); }
  }
  k.globalAlpha = 1;
};
class AddonsStill extends Component {
  componentDidMount() { this.draw(); } componentDidUpdate() { this.draw(); }
  shouldComponentUpdate(p) { const f = (x) => x.scene + x.theme.bg + x.theme.text + x.theme.accent; return f(p) !== f(this.props); }
  draw() { addonsPaint(this.base.getContext('2d'), 300, 150, this.props.scene, this.props.theme, 7.3, 18); }
  render() { return html`<canvas width="300" height="150" aria-hidden="true"></canvas>`; }
}
class AddonsScene extends Component {
  componentDidMount() {
    this.t = 40; this.last = 0;
    const go = (now) => {
      const { scene, theme } = this.props; const key = scene + theme.bg + theme.text + theme.accent; const rest = scene === 'none' || addonsRests(APP.state.l);
      const c = this.base; const W = innerWidth, H = innerHeight; const size = c.width !== W || c.height !== H;
      if (rest) { if (key !== this.key || size) this.draw(W, H, key); this.last = 0; this.w = setTimeout(() => { this.f = requestAnimationFrame(go); }, 500); return; }
      this.f = requestAnimationFrame(go); if (now - this.last < 32 && !size) return; this.t += Math.min(0.1, this.last ? (now - this.last) / 1000 : 0.03); this.last = now; this.draw(W, H, key);
    };
    this.f = requestAnimationFrame(go);
  }
  componentWillUnmount() { cancelAnimationFrame(this.f); clearTimeout(this.w); }
  draw(W, H, key) { const c = this.base; if (c.width !== W) c.width = W; if (c.height !== H) c.height = H; this.key = key; AddonsScene.drawn = (AddonsScene.drawn || 0) + 1; addonsPaint(c.getContext('2d'), W, H, this.props.scene, this.props.theme, this.t); }
  render() { return html`<canvas aria-hidden="true"></canvas>`; }
}
// The picture. A GIF is swapped for one still frame whenever things should rest.
class AddonsPicture extends Component {
  constructor() { super(); this.state = { gone: '', shot: '' }; }
  shouldComponentUpdate(p, st) { return ['name', 'blur', 'rest'].some((k) => p[k] !== this.props[k]) || st.gone !== this.state.gone || st.shot !== this.state.shot; }
  render({ name, blur, rest }, { gone, shot }) {
    if (gone === name) return null; const move = name.endsWith('.gif'); const css = blur ? `filter:blur(${blur}px);transform:scale(${1 + blur / 200})` : ''; const src = 'picture/' + name;
    const still = (e) => { if (!move) return; const c = document.createElement('canvas'); const i = e.target; const k = Math.min(1, 1600 / i.naturalWidth); c.width = Math.max(1, i.naturalWidth * k); c.height = Math.max(1, i.naturalHeight * k); try { c.getContext('2d').drawImage(i, 0, 0, c.width, c.height); this.setState({ shot: c.toDataURL('image/jpeg', 0.85) }); } catch { /* it just keeps moving */ } };
    return html`<img class="pic" key=${name} alt="" src=${move && rest && shot && this.of === name ? shot : src} style=${css} onLoad=${(e) => { if (!e.target.src.startsWith('data:') && this.of !== name) { this.of = name; still(e); } }} onError=${() => this.setState({ gone: name })} />`;
  }
}
const addonsBack = (app, s, l) => {
  const x = s.x.shell; const c = document.body.classList; const st = document.body.style; const pic = !!x.picture && !l.quest; const any = pic || x.scene !== 'none';
  for (const [k, v] of [['pic-on', pic], ['glass', any && x.solid < 100], ['ringed', x.ring && s.sending], ['hiding', x.hide]]) if (c.contains(k) !== !!v) c.toggle(k, !!v);
  if (st.getPropertyValue('--solid') !== x.solid + '%') st.setProperty('--solid', x.solid + '%');
  return any && html`<div class="adback">${pic && html`<${AddonsPicture} name=${x.picture} blur=${x.blur} rest=${addonsRests(l)} /><i style=${`opacity:${x.dim / 100}`}></i>`}${x.scene !== 'none' && html`<${AddonsScene} scene=${x.scene} theme=${s.theme} />`}</div>`;
};
PX.over.push(addonsBack);

// A soft tick for every button, made on the spot.
let addonsAir = null;
const addonsClick = () => { try { addonsAir = addonsAir || new AudioContext(); const a = addonsAir; if (a.state === 'suspended') a.resume(); const o = a.createOscillator(), g = a.createGain(); const t = a.currentTime; o.type = 'triangle'; o.frequency.setValueAtTime(1500, t); o.frequency.exponentialRampToValueAtTime(700, t + 0.03); g.gain.setValueAtTime(0.05, t); g.gain.exponentialRampToValueAtTime(0.0001, t + 0.05); o.connect(g).connect(a.destination); o.start(t); o.stop(t + 0.06); } catch { /* no sound device */ } };
addEventListener('click', (e) => { const s = window.APP && APP.state.s; if (s && s.x.shell.click && !window.INVR && e.target.closest && e.target.closest('button,input[type=checkbox],select')) addonsClick(); }, true);

// Streamer mode: finds names, places, addresses and codes in what the program sent, and hides them wherever they are drawn.
const ADDONS_SECRET = /^(world|worlds|who|person|people|player|players|friend|friends|nick|host|town|towns|names|met|members|code|address|osc_host|spotify_id|by|author|server)$/;
const addonsSecrets = (v, to, all, deep = 0) => { if (deep > 9 || to.size > 3000) return; if (typeof v === 'string') { if (all && v.trim().length > 1 && v.length < 400) to.add(v.trim()); return; } if (!v || typeof v !== 'object') return; if (Array.isArray(v)) return v.forEach((x) => addonsSecrets(x, to, all, deep + 1)); for (const k in v) addonsSecrets(v[k], to, ADDONS_SECRET.test(k) || (all && ['name', 'label', 'id'].includes(k)), deep + 1); };
// Styled letters count as the plain ones, so a name in bubble letters is found too.
const addonsPlain = (t) => { const c = [], at = []; let i = 0; for (const ch of t) { if (!/\p{M}/u.test(ch)) for (const p of ch.normalize('NFKD').replace(/\p{M}/gu, '').toLowerCase()) { c.push(p); at.push([i, i + ch.length]); } i += ch.length; } return [c, at]; };
const addonsMask = (words) => {
  const list = [...new Set([...words].map((w) => addonsPlain(w)[0].join('')))].filter((w) => w.length > 1 && !/^[\d\s.:%]{1,4}$/.test(w)).sort((a, b) => b.length - a.length); const seen = new Map(); const letter = (c) => c !== undefined && /[\p{L}\p{N}]/u.test(c);
  return (t) => {
    if (t.length < 2) return t; const old = seen.get(t); if (old !== undefined) return old; const [c, at] = addonsPlain(t); const s = c.map((x) => (x.length === 1 ? x : '\u0001')).join(''); const cuts = [];
    for (const w of list) { const u = w.replace(/[\ud800-\udbff][\udc00-\udfff]/g, '\u0001'); if (!u.replace(/\u0001/g, '').trim()) continue; for (let i = s.indexOf(u); i >= 0; i = s.indexOf(u, i + u.length)) { if ((letter(s[i]) && letter(s[i - 1])) || (letter(s[i + u.length - 1]) && letter(s[i + u.length]))) continue; cuts.push([at[i][0], at[i + u.length - 1][1]]); } }
    cuts.sort((a, b) => a[0] - b[0]); let r = '', p = 0; for (const [a, b] of cuts) { if (a < p) { p = Math.max(p, b); continue; } r += t.slice(p, a) + '•••'; p = b; } r += t.slice(p);
    r = r.replace(/(^|\n)([^\n]*\S) (joined|left)(?=\n|$)/g, '$1••• $3'); if (seen.size > 4000) seen.clear(); seen.set(t, r); return r;
  };
};
const addonsHide = (l, s) => {
  if (!s || !s.x || !s.x.shell.hide) { MASK = null; addonsHide.key = ''; return; }
  const w = new Set(); addonsSecrets({ world: l.world, towns: l.towns, x: { ...l.x, vrc: 0 }, party: l.party, hr: { address: (l.hr.found || []).map((f) => f.name) } }, w); addonsSecrets({ osc_host: s.osc_host === '127.0.0.1' ? '' : s.osc_host, spotify_id: s.spotify_id, town: s.weather.label, address: [s.heart.address, s.heart.name], nick: s.peak.nick, person: s.x.looks.name, x: { ...s.x, shell: 0, style: 0, looks: 0 } }, w);
  if (l.x.vrc) { const add = (r) => { for (const k of ['n', 'in']) if (r && typeof r[k] === 'string' && r[k].trim().length > 1) w.add(r[k].trim()); }; add(l.x.vrc.me); (l.x.vrc.all || []).forEach(add); Object.entries(l.x.vrc.lists || {}).forEach(([k, x]) => { if (/^(here|friends|invites|offline|groups|star_users|star_worlds|(users|user|members|requests|bans|group|rooms|worlds):.*)$/s.test(k)) x.rows.forEach(add); }); }
  for (const x of [...w]) if (x.includes(', ')) { const a = x.split(', ')[0]; if (a.length > 2) w.add(a); }
  const key = [...w].join('\n'); if (key !== addonsHide.key) { addonsHide.key = key; MASK = addonsMask(w); }
};

// More pages for Settings.
PX.icon('winset', 'M3 5h18v14H3z', 'M3 9h18M6 7h.01M9 7h.01M7 13h6M7 16h10', '#86c8f7', '#ff94b8');
PX.icon('sending', 'M3 11L21 3l-7 18-3-7z', 'M11 14l5-6', '#8bddb5', '#f5ce6e');
PX.icon('files', 'M4 7h6l2 2h8v11H4z', 'M12 12v5M9.500 14.500L12 17l2.500-2.500', '#f5ce6e', '#86c8f7');
PX.icon('loglist', 'M5 3h14v18H5z', 'M8 8h8M8 12h8M8 16h5', '#c9b8ff', '#8bddb5');
const addonsSection = (t, d, ...kids) => html`<section class="optcard"><h3>${t}</h3>${d && html`<p class="muted small">${d}</p>`}${kids}</section>`;
const addonsFlip = (app, k, t, d) => html`<${Flip} t=${t} d=${d} on=${app.x('shell')[k]} fn=${(v) => app.setX('shell', { [k]: v })} />`;
const addonsWindow = (app, s, l) => html`
  ${addonsSection('Streaming', '', addonsFlip(app, 'hide', 'Streamer mode', 'Hides names, worlds, towns, addresses and codes in this window'))}
  ${app.x('shell').hide && html`<p class="muted small">Only this window is covered. People in VRChat still see your chatbox, and very decorated letters can slip through, so have a look before you go live.</p>`}
  ${addonsSection('Look and feel', '', addonsFlip(app, 'compact', 'Compact', 'Less space, so more fits'), addonsFlip(app, 'ring', 'Ring around the chatbox', 'Lights up while Phoenix VR is sending'), addonsFlip(app, 'click', 'Click sound', 'A soft tick when you press something'), html`<${Row} t="Colors and background" d="Themes, a picture, moving scenes"><button class="btn" onClick=${() => app.setState({ tab: 'themes' })}>Open Themes</button><//>`)}`;
const addonsIsIp = (t) => t === 'localhost' || (/^\d{1,3}(\.\d{1,3}){3}$/.test(t) && t.split('.').every((n) => +n < 256));
const addonsSending = (app, s) => {
  const [m, set] = PX.mem(app, 'sending', { host: null, port: '', bad: '' }); const x = app.x('shell');
  const host = () => { if (m.host === null) return; const v = m.host.trim() || '127.0.0.1'; if (!addonsIsIp(v)) return set({ bad: 'host' }); set({ host: null, bad: '' }); app.edit((y) => { y.osc_host = v; }); };
  const add = () => { const v = parseInt(m.port, 10); if (!(v > 0 && v < 65536) || v === s.osc_port || x.ports.includes(v)) return set({ bad: 'port' }); set({ port: '', bad: '' }); app.setX('shell', { ports: [...x.ports, v] }); };
  return html`${addonsSection('Where it goes', 'Change these only to send to a headset or another PC.', html`
      <label class="opt"><span>Address</span><input type="text" aria-label="Address" maxlength="45" value=${m.host === null ? s.osc_host : m.host} onInput=${(e) => set({ host: e.target.value })} onBlur=${host} onKeyDown=${(e) => e.key === 'Enter' && host()} /></label>${m.bad === 'host' && html`<p class="warn" role="status">Type the numbers, like 192.168.1.20.</p>`}
      <label class="opt"><span>Port</span><input type="number" min="1" max="65535" value=${s.osc_port} onChange=${(e) => { const v = parseInt(e.target.value, 10); if (v > 0 && v < 65536) app.edit((y) => { y.osc_port = v; }); else e.target.value = s.osc_port; }} /></label>
      ${(s.osc_host !== '127.0.0.1' || s.osc_port !== 9000) && html`<button class="btn line" style="margin-top:8px" onClick=${() => { set({ host: null, bad: '' }); app.edit((y) => { y.osc_host = '127.0.0.1'; y.osc_port = 9000; }); }}>Back to normal</button>`}`)}
    ${addonsSection('Extra ports', 'Sends the chatbox to other apps on the same address too. Up to four.', html`<div class="adports" style="margin-top:8px">${x.ports.map((p) => html`<span class="chip row" key=${p} style="gap:8px">${p}<button aria-label=${'Remove port ' + p} onClick=${() => app.setX('shell', { ports: x.ports.filter((q) => q !== p) })}><${Svg} d="M6 6l12 12M18 6L6 18" size=${14} /></button></span>`)}${x.ports.length < 4 && html`<input type="number" min="1" max="65535" aria-label="Another port" placeholder="9001" value=${m.port} onInput=${(e) => set({ port: e.target.value, bad: '' })} onKeyDown=${(e) => e.key === 'Enter' && add()} /><button class="btn" onClick=${add}>Add</button>`}</div>${m.bad === 'port' && html`<p class="warn" role="status">Use a number from 1 to 65535 that is not in use here yet.</p>`}`)}
    ${addonsSection('How often', '', html`<${Slide} t="Between sends" d="VRChat drops anything faster than 1.6 seconds" v=${x.gap} min=${1600} max=${5000} step=${100} show=${(x.gap / 1000).toFixed(1) + ' s'} fn=${(v) => app.setX('shell', { gap: v })} />`)}`;
};
const addonsFiles = (app) => {
  const x = app.xl('shell');
  return html`${addonsSection('Backup', 'One file with your messages, looks, themes and choices. Keys and sign-ins are left out, so on a new PC you connect those again.', html`<div class="row wrap" style="margin-top:12px"><button class="btn light" onClick=${() => app.doX('shell', 'backup')}>Save a backup</button><button class="btn" onClick=${() => app.doX('shell', 'restore')}>Open a backup</button>${x.undo && html`<button class="btn line" onClick=${() => app.doX('shell', 'restore_undo')}>Undo the last one</button>`}</div>${addonsNote(app, 'backup')}`)}
    ${addonsSection('Coming from MagicChatbox?', 'Brings over your status messages as a new set. Nothing else is read, and your own messages stay.', html`<div class="row wrap" style="margin-top:12px"><button class="btn" onClick=${() => app.doX('shell', 'import')}>Bring my messages</button></div>${addonsNote(app, 'import')}`)}`;
};
class AddonsLog extends Component {
  constructor() { super(); this.state = { v: null }; }
  componentDidMount() { const ask = () => { if (!document.hidden) this.props.app.doX('shell', 'log'); }; ask(); this.i = setInterval(ask, 3000); }
  componentWillUnmount() { clearInterval(this.i); }
  componentDidUpdate() { const n = this.props.app.xl('shell').log; if (n && JSON.stringify(n) !== JSON.stringify(this.v)) { this.v = n; const b = this.box; const end = !b || b.scrollHeight - b.scrollTop - b.clientHeight < 40; this.setState({ v: n }, () => { if (end && this.box) this.box.scrollTop = this.box.scrollHeight; }); } }
  render({ app }, { v }) { return html`${addonsSection('What happened lately', 'Handy when something does not work. Have a look through it before you share it.', html`<div class="adlog" tabindex="0" aria-label="Activity log" ref=${(e) => { this.box = e; }} style="margin-top:10px">${!v ? 'One moment' : v.length ? v.join('\n') : 'Nothing yet.'}</div>
    <div class="row wrap" style="margin-top:12px"><button class="btn" disabled=${!v || !v.length} onClick=${() => copy(app, v.join('\n'), 'Log copied')}>Copy</button><button class="btn line" onClick=${() => send('logs')}>${app.state.l.quest ? 'Share the log' : 'Open the folder'}</button></div>`)}`; }
}
const addonsSections = (quest) => [{ id: 'winset', name: 'Window', own: addonsWindow }, !quest && { id: 'sending', name: 'Sending', own: addonsSending }, !quest && { id: 'files', name: 'Backup', own: addonsFiles }, { id: 'loglist', name: 'Activity log', own: (app) => html`<${AddonsLog} app=${app} />` }].filter(Boolean).map((x) => ({ group: 'App', groups: [], feats: [], ...x }));
PX.find((app, s, l) => { const go = (sec) => () => app.setState({ tab: 'options', sec }); const [w, n, b] = ['winset', 'sending', 'files']; const th = (tab) => () => { app.setState((st) => ({ tab: 'themes', m_themes: { ...(st.m_themes || {}), tab } })); };
  return [['Streamer mode', w, 'hide names privacy'], ['Compact', w, 'small dense'], ['Click sound', w, 'tick'], ['Ring around the chatbox', w, ''], ...(l.quest ? [] : [['Close to tray', 'sys', 'x exit'], ['Address and port', n, 'osc ip'], ['Extra ports', n, 'osc router'], ['Time between sends', n, 'speed interval'], ['Backup and restore', b, 'export import save'], ['Bring messages from MagicChatbox', b, 'import'], ['Open VRChat again after a crash', 'sys', 'restart reopen']]), ['Activity log', 'loglist', 'error debug']].map(([name, sec, words]) => ({ name, note: 'Settings', words, go: go(sec) }))
    .concat([['Background picture', 'back', 'gif wallpaper'], ['Moving scene', 'back', 'snow petals stars animated'], ['Your own colors', 'own', 'theme'], ['Theme code', 'own', 'share']].map(([name, tab, words]) => ({ name, note: 'Themes', words, go: th(tab) }))); });

// VRChat after a crash: a switch in Settings, and a moment to say no.
const addonsRevive = (app) => html`<div><${Check} on=${app.x('shell').revive} onChange=${(v) => app.setX('shell', { revive: v })}>Open VRChat again after a crash<//><p class="muted small">Only when it did not close the normal way, through Steam, and three times an hour at most.</p>${addonsNote(app, 'revive')}</div>`;
PX.over.push((app, s, l) => l.x.shell.left && html`<div class="adbar" role="alert"><span>VRChat closed by accident. Opening it again in ${l.x.shell.left} s.</span><button class="btn sm" onClick=${() => app.doX('shell', 'stay')}>Leave it closed</button></div>`);
PX.over.push((app, s, l) => { const a = l.x.shell.ask; if (!a) return null; const no = () => app.doX('shell', 'restore_no'); const n = (v, one, many) => `${v} ${v === 1 ? one : many}`;
  return html`<${Sheet} t=${a.back ? 'Undo the last one?' : 'Use this backup?'} close=${no} small><p class="muted">${a.made ? `Made ${a.made}${a.version ? ', with version ' + a.version : ''}.` : a.back ? 'The settings from before.' : 'A settings file.'} ${a.back ? 'They have' : 'It has'} ${n(a.parts, 'part', 'parts')} turned on, ${n(a.messages, 'message', 'messages')}, ${n(a.presets, 'preset', 'presets')} and the theme ${a.theme || 'Graphite'}.</p><p>${a.back ? 'They take' : 'It takes'} the place of everything you have now. You can undo it afterwards.</p><div class="row wrap"><button class="btn light" onClick=${() => { clearTimeout(app.t); app.doX('shell', 'restore_yes'); }}>${a.back ? 'Go back' : 'Use it'}</button><button class="btn" onClick=${no}>Keep what I have</button></div><//>`; });

// Hotkeys for things people made themselves.
const addonsMade = (s) => [...s.x.talk.phrases.map((p) => ['phrase:' + p.id, p.text, 'Quick phrase']), ...s.x.preset.list.map((p) => ['preset:' + p.id, p.name, 'Preset']), ...(Array.isArray(s.x.voice.sounds) ? s.x.voice.sounds : []).filter((x) => x && x.id).map((x) => ['sound:' + x.id, x.name || 'Sound', 'Sound'])];
const addonsKeyName = (s, id) => (addonsMade(s).find((x) => x[0] === id) || [0, 'this'])[1];
const addonsKeys = (app, s, l) => {
  const [m, set] = PX.mem(app, 'madekeys', { more: [] }); const all = addonsMade(s); const keyOf = (id) => id.startsWith('sound:') ? (s.x.voice.sounds.find((x) => 'sound:' + x.id === id) || {}).keys : s.keys[id]; const on = all.filter((x) => keyOf(x[0]) || m.more.includes(x[0])); const rest = all.filter((x) => !on.includes(x)); const kinds = [...new Set(rest.map((x) => x[2]))];
  return html`<section class="optcard"><h3>Phrases, presets and sounds</h3><p class="muted small">Give any of yours a hotkey.</p>
    ${on.map(([id, n, k]) => html`<div class="hk" key=${id}><span class="grow"><b>${n}</b><small>${k}</small></span>${app.keys(id, keyOf(id), l)}</div>`)}
    ${rest.length ? html`<select aria-label="Add a hotkey" style="margin-top:12px;max-width:360px" value="" onChange=${(e) => { const v = e.target.value; e.target.value = ''; if (v) set({ more: [...m.more, v] }); }}><option value="">Add one</option>${kinds.map((k) => html`<optgroup label=${k + 's'}>${rest.filter((x) => x[2] === k).map(([id, n]) => html`<option value=${id}>${n}</option>`)}</optgroup>`)}</select>` : !all.length && html`<p class="muted small" style="margin-top:10px">Make a quick phrase or a preset first, on the Chatbox page.</p>`}</section>`;
};
