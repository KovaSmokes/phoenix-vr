// How the chatbox looks to everyone. Every choice here shows at once in the chatbox on the right.
PX.css(`.ap{display:contents}.ap>*{flex:none}.ap .looks{gap:12px;margin-top:4px}.ap .apfive{grid-template-columns:repeat(auto-fit,minmax(150px,1fr))}
.ap .lookbox{container-type:inline-size;flex:none;min-height:94px}.ap .appic{display:block;white-space:pre;line-height:1.4}.ap .look:hover .lookname,.ap .look.on .lookname{color:var(--ink)}
.aprows{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,400px),1fr));gap:0 26px;margin-top:8px}.aprow{display:grid;grid-template-columns:92px 1fr;gap:12px;align-items:center;min-height:50px;padding:5px 0;border-bottom:1px solid var(--line)}.aprow b{font-weight:500}
.apown{display:flex;flex-direction:column;gap:6px}.apown .look{flex:1}.apacts{display:flex;flex-wrap:wrap;gap:4px}.apnote{display:flex;flex-wrap:wrap;align-items:center;gap:10px 14px;padding:10px 14px;border-radius:11px;background:var(--field);margin:12px 0 0}.apnote p{flex:1 1 220px}
.apcode{overflow-wrap:anywhere;user-select:text;background:var(--field);border-radius:10px;padding:10px 12px;font-size:14px;max-height:110px;overflow-y:auto}.apbig{display:grid;place-items:center;min-height:150px;padding:14px;border-radius:12px;background:var(--box);color:var(--box-ink);white-space:pre;line-height:1.15;overflow:auto;text-align:center}
.ap .card>.optcard+.optcard{margin-top:22px}.ap .card .fields{margin-top:10px}
.borders{display:grid;gap:20px}.borders section>h2{margin-bottom:10px}.borders .laylook{font-size:12.5px;min-height:120px}.borders .lay .row{flex-wrap:wrap;gap:0 6px}.ap .card>.aprow:last-child{border-bottom:0}
.apicons .fields{grid-template-columns:repeat(auto-fit,minmax(215px,1fr))}.apacts .mini{padding:0 7px}
.hs .apacts .mini{min-height:48px}.hs .aprow{min-height:58px}`);

const AP_TABS = [['looks', 'Looks'], ['text', 'Text'], ['frames', 'Frames'], ['big', 'Big text'], ['long', 'Long messages'], ['icons', 'Icons']];
const AP_OFF = ['off', 'Off'];
// Every text choice: field, name, words for each value, and what else to call it in the search.
const AP_TEXT = {
  align: ['Line up', [['center', 'Center'], ['left', 'Left'], ['right', 'Right'], ['spread', 'Spread']], 'align position'],
  first: ['First line', [['same', 'Same'], ['center', 'Center'], ['left', 'Left'], ['right', 'Right']], 'align title'],
  space: ['Empty line', [['none', 'None'], ['above', 'Above'], ['below', 'Below'], ['both', 'Both']], 'blank gap'],
  divider: ['Divider', [AP_OFF, ['first', 'First'], ['all', 'All']], 'line between'],
  divider_look: ['Its line', [['thin', 'Thin'], ['heavy', 'Heavy'], ['double', 'Double'], ['dashed', 'Dashed']], 'divider style'],
  on: ['Use it on', [['every', 'Every line'], ['first', 'First line'], ['last', 'Last line']], 'which line marks'],
  bold: ['Bold', [AP_OFF, ['bold', 'On'], ['extra', 'Extra']], 'thick'],
  underline: ['Underline', [AP_OFF, ['thin', 'Thin'], ['thick', 'Thick'], ['wavy', 'Wavy']], 'line under'],
  overline: ['Line above', [AP_OFF, ['thin', 'Thin'], ['wavy', 'Wavy']], 'overline'],
  strike: ['Crossed out', [AP_OFF, ['thin', 'Thin'], ['dashed', 'Dashed']], 'strike through'],
  spacing: ['Spacing', [['normal', 'Normal'], ['airy', 'Airy'], ['wide', 'Wide']], 'letter gap'],
  caps: ['Capitals', [['typed', 'As typed'], ['upper', 'UPPER'], ['lower', 'lower'], ['title', 'Each Word']], 'uppercase lowercase'],
  effect: ['Letters', [['none', 'Normal'], ['small', 'Small'], ['bubble', 'Bubble'], ['wide', 'Wide'], ['bold', 'Bold'], ['tiny', 'Tiny'], ['flip', 'Upside down']], 'font effect'],
  moving: ['Moving', [['none', 'Off'], ['rainbow', 'Rainbow'], ['sparkle', 'Sparkle'], ['stars', 'Stars'], ['neon', 'Neon'], ['wave', 'Wave'], ['bounce', 'Bounce']], 'animated effect'],
  speed: ['Speed', [['slow', 'Slow'], ['normal', 'Normal'], ['fast', 'Fast']], 'fast slow']
};
const AP_MOVES = AP_TEXT.moving[1].slice(1).map((x) => x[0]);
// What a quick pick sets. Anything a pick does not name goes back to plain, and long messages are left alone.
const AP_PLAIN = { align: 'center', first: 'same', space: 'none', divider: 'off', divider_look: 'thin', on: 'every', bold: 'off', underline: 'off', overline: 'off', strike: 'off', pair: false, glitch: false, spacing: 'normal', caps: 'typed', effect: 'none' };
const AP_PICKS = [
  ['Plain', {}], ['Headline', { divider: 'first', divider_look: 'heavy', bold: 'bold', on: 'first' }], ['Shout', { bold: 'bold', caps: 'upper' }], ['Ripple', { underline: 'wavy' }], ['Static', { glitch: true }],
  ['Edges', { align: 'spread', pair: true }], ['Whisper', { effect: 'small', caps: 'lower' }], ['Bubble wrap', { effect: 'bubble' }], ['Slow breath', { spacing: 'airy', caps: 'lower' }], ['Notebook', { align: 'left', underline: 'thin' }], ['Rows', { divider: 'all' }], ['Changed my mind', { strike: 'thin', on: 'last' }]
];
const apSame = (y, pick) => Object.entries({ ...AP_PLAIN, ...pick }).every(([k, v]) => y[k] === v);
const AP_LONG = [
  ['fit', 'Leave parts out', '🎵 Night Drive\n12:39 AM', 'Whole parts wait until there is room. This is how it has always worked.'], ['turns', 'Take turns', '🎵 Night Drive\n⇅\n12:39 AM', 'Every part gets a moment.'], ['shorten', 'Shorten', 'Night Drive\n12:39 AM\ncome sa…', 'Icons go first, then the ends of long lines.'],
  ['ticker', 'Moving line', '…Drive · 12:39…', 'One long line passes by.'], ['pages', 'Pages', '🎵 Night Drive\n12:39 AM\n(1/3)', 'A page at a time.'], ['whole', 'Send it all', '🎵 Night Drive\n12:39 AM\ncome say h', 'Cut only where VRChat stops.']
];
const AP_KINDS = [['banner', 'Two lines'], ['emoji', 'Symbols'], ['above', 'Line on top'], ['both', 'Box']];
const AP_WALK = [...'🐈🐕🐢🐇🦊🦆🐌🐉🚗🚀'];

const apWide = (t) => Math.max(1, ...String(t).split('\n').map((x) => PX.wide(x) + [...x].filter((c) => c >= '\u2500' && c <= '\u25ff').length * 0.6));
// Big when there is little to show, small when there are many rows.
const apPx = (t) => { const n = String(t).split('\n').length; return n <= 2 && apWide(t) <= 5 ? 23 : Math.min(14, Math.round(80 / n)); };
// Shrinks a picture until its widest line fits the card.
const ApPic = ({ text, style = '' }) => html`<span class="appic" style=${`font-size:min(${apPx(text)}px,calc(88cqw / ${(apWide(text) * 0.6).toFixed(2)}));${style}`}>${text}</span>`;
const apBubble = (t) => t.replace(/[a-z]/g, (c) => String.fromCodePoint(0x24d0 + c.charCodeAt(0) - 97)).replace(/[A-Z]/g, (c) => String.fromCodePoint(0x24b6 + c.charCodeAt(0) - 65)).replace(/[1-9]/g, (c) => String.fromCodePoint(0x2460 + +c - 1)).replace(/0/g, '⓪');
// The same letters the program uses: VRChat has no bold, so bold is a letter on a solid circle.
const apSolid = (t) => t.replace(/[a-z]/gi, (c) => String.fromCodePoint(0x1f150 + c.toUpperCase().charCodeAt(0) - 65)).replace(/[1-9]/g, (c) => String.fromCodePoint(0x2775 + +c)).replace(/0/g, '⓿');
const apCaps = (t) => t.replace(/[a-z]/gi, (c) => [...'ᴀʙᴄᴅᴇꜰɢʜɪᴊᴋʟᴍɴᴏᴘǫʀꜱᴛᴜᴠᴡxʏᴢ'][c.toLowerCase().charCodeAt(0) - 97]);
// A picture of a quick pick. The chatbox on the right shows the real thing.
const ApSample = ({ pick }) => {
  const y = { ...AP_PLAIN, ...pick }; let rows = ['12:39 AM', 'come say hi~'];
  if (y.caps === 'upper') rows = rows.map((x) => x.toUpperCase()); if (y.caps === 'lower') rows = rows.map((x) => x.toLowerCase());
  if (y.effect === 'small') rows = rows.map(apCaps); if (y.effect === 'bubble') rows = rows.map(apBubble);
  if (y.bold !== 'off') rows = rows.map((x, i) => (y.on === 'first' && i > 0 ? x : apSolid(x)));
  if (y.glitch) rows = rows.map((x) => [...x].map((c, i) => (c === ' ' ? c : c + ['\u0337', '\u0334', '\u0338'][i % 3])).join(''));
  const at = y.align === 'spread' ? 'center' : y.align; const line = { thin: '─', heavy: '━', double: '═', dashed: '╌' }[y.divider_look].repeat(6);
  const css = (i) => (y.on === 'first' && i > 0) || (y.on === 'last' && i === 0) ? '' : [y.underline !== 'off' && `text-decoration:underline ${y.underline === 'wavy' ? 'wavy' : 'solid'} 1px;text-underline-offset:3px`, y.strike !== 'off' && 'text-decoration:line-through'].filter(Boolean).join(';');
  if (y.align === 'spread') return html`<span class="appic" style="font-size:min(14px,7cqw);width:88cqw;display:flex;justify-content:space-between;gap:6px">${rows.map((x) => html`<span>${x}</span>`)}</span>`;
  return html`<span class="appic" style=${`font-size:min(14px,calc(88cqw / ${(Math.max(14, apWide(rows.join('\n'))) * 0.66).toFixed(2)}));text-align:${at};letter-spacing:${y.spacing === 'airy' ? '.14em' : y.spacing === 'wide' ? '.3em' : 'normal'}`}>${rows.map((x, i) => html`<span style=${css(i)}>${x}</span>${(i === 0 && y.divider !== 'off') || (i > 0 && y.divider === 'all') ? '\n' + line : ''}${i < rows.length - 1 ? '\n' : ''}`)}</span>`;
};
// Keeps only what big text can draw, 8 at most. A heart counts as one.
const apBig = (t) => { const v = t.toUpperCase().replace(/[♥♡❤]\ufe0f?/g, '<3').match(/<3|<$|[A-Z0-9!?.\-: ]/g) || []; return v.slice(0, 8).join(''); };
// What an own frame looks like until the program has drawn it.
const apMine = (m, rows = ['come say hi~']) => {
  if (m.kind === 'emoji') { const top = m.top ? Array(5).fill(m.top).join(m.space ? ' ' : '') : ''; return [top, ...rows.map((x) => [m.side, x, m.side].filter(Boolean).join(' ')), top].filter(Boolean).join('\n'); }
  if (m.kind === 'banner') return [m.top, ...rows, m.bot].filter(Boolean).join('\n');
  const line = (a, b) => a + (m.line || ' ').repeat(8) + b; return [line(m.tl, m.tr), ...rows, m.kind === 'both' && line(m.bl, m.br)].filter(Boolean).join('\n');
};
const apList = (app, m) => { const a = (app.xl(m) || {}).list; return Array.isArray(a) ? a : []; };
const apMem = (app) => PX.mem(app, 'appearance', { tab: 'looks', all: false, group: '', edit: '', shared: '', code: '', tried: false, big: '' });
const apGo = (app, tab, more) => () => { apMem(app)[1]({ tab, ...more }); app.setState({ tab: 'appearance' }); };
const apWear = (app, id) => {
  // Show the choice at once. The program keeps the old one for Undo and sends the settings back.
  app.setState((st) => { const s = JSON.parse(JSON.stringify(st.s)); s.x.looks.was = s.x.looks.id; s.x.looks.id = id; return { s }; }); app.doX('looks', 'wear', { id });
};
const apFrame = (app, id) => app.setX('frame', { id: app.x('frame').id === id ? '' : id });
// What a look still misses before it can show: words, a button and what the button does.
const apLack = (app, s, l, x) => {
  if (!x || !x.needs || x.ready === true) return null; const to = (tab) => () => app.setState({ tab });
  if (x.needs === 'name') return app.x('looks').name.trim() ? null : ['Type your name under “Make it yours”.'];
  if (x.needs === 'music' && (l.media.title || l.spot.title)) return null; if (x.needs === 'heart' && l.hr.bpm) return null;
  const f = s.features.find((y) => y.id === x.needs); const n = F[x.needs] ? F[x.needs][0] : ''; if (!f || !n) return null;
  if (!f.on) return [`It needs ${n}, which is off.`, 'Turn it on', () => app.flip(x.needs)];
  if (x.needs === 'status') return ['Write a message first.', 'Open Messages', to('status')];
  if (x.needs === 'music') return ['Play a song and it will show.', 'Open Music', to('music')]; if (x.needs === 'heart') return ['It is waiting for your heart rate.', 'Open Heart rate', to('heart')]; return null;
};
const AP_NEED = { music: 'Needs a song', heart: 'Needs a heart rate', name: 'Needs your name', status: 'Needs a message', battery: 'Needs a battery' };
// The small words under a look. When it can't show yet, its picture is only an example.
const apUnder = (app, s, l, x) => { const v = [x.ready === false && 'Example', apLack(app, s, l, x) ? AP_NEED[x.needs] || 'Needs ' + (F[x.needs] || [''])[0] : x.moves && 'Moves'].filter(Boolean); return v.map((w, i) => (i ? w.toLowerCase() : w)).join(', '); };

const ApRow = ({ app, k, few, note }) => {
  const y = app.x('style'); const [t, of] = AP_TEXT[k]; const field = k === 'moving' ? 'effect' : k; let v = y[field]; let show = few ? of.slice(0, few).concat(of.slice(few).filter((o) => o[0] === v)) : of;
  if (k === 'moving' && !AP_MOVES.includes(v)) v = 'none'; if (k === 'effect' && AP_MOVES.includes(v)) { v = ''; if (few) show = show.concat([AP_TEXT.moving[1].find((o) => o[0] === y.effect)]), v = y.effect; }
  return html`<div class="aprow"><span><b>${t}</b>${note && html`<small class="muted small">${note}</small>`}</span><${Seg} label=${t} of=${show} on=${v} fn=${(n) => app.setX('style', { [field]: n })} /></div>`;
};
const ApPicks = ({ app, n }) => { const y = app.x('style'); return html`<div class=${cx('looks', n && 'apfive')}>${AP_PICKS.slice(0, n || 99).map(([name, p]) => html`<${Look} key=${name} name=${name} on=${apSame(y, p)} fn=${() => app.setX('style', { ...AP_PLAIN, ...p })}><${ApSample} pick=${p} /><//>`)}</div>`; };
const ApNote = ({ app }) => { const n = (app.xl('style') || {}).note; return n && html`<div class="apnote" role="status"><p>${n}</p></div>`; };

const ApLooks = ({ app, s, l }) => {
  const [m, set] = apMem(app); const me = app.x('looks'); const all = apList(app, 'looks'); const groups = [...new Set(all.map((x) => x.group).filter(Boolean))]; const worn = all.find((x) => x.id === me.id); const lack = apLack(app, s, l, worn); const note = worn && ((app.xl('looks') || {}).note || (lack && lack[0]));
  let see = m.all ? all.filter((x) => !m.group || x.group === m.group) : all.slice(0, 6); if (!m.all && worn && !see.includes(worn)) see = [...see.slice(0, 5), worn];
  const end = all.length > 0 && html`<div class="row wrap" style="gap:8px">${me.was !== me.id && html`<button class="btn sm" onClick=${() => app.doX('looks', 'undo')}>Undo</button>`}${me.id && html`<button class="btn sm" onClick=${() => apWear(app, '')}>Take it off</button>`}${all.length > 6 && html`<button class="btn sm" aria-expanded=${String(m.all)} onClick=${() => set({ all: !m.all, group: '' })}>${m.all ? 'Show fewer' : 'Show all ' + all.length}</button>`}</div>`;
  return html`<${Card} t="Looks" d="A look changes only its own part, like your song or the clock. Everything else in your chatbox stays." end=${end}>
    ${m.all && groups.length > 1 && html`<div style="margin-bottom:10px"><${Seg} label="Kind of look" of=${[['', 'All'], ...groups]} on=${m.group} fn=${(group) => set({ group })} /></div>`}
    ${all.length ? html`<div class="looks">${see.map((x) => html`<${Look} key=${x.id} name=${x.name} note=${apUnder(app, s, l, x)} on=${x.id === me.id} fn=${() => apWear(app, x.id === me.id ? '' : x.id)}><${ApPic} text=${x.preview || x.name} /><//>`)}</div>` : html`<${Empty}>There are no looks to show right now. Your own chatbox works as usual.<//>`}
    ${note && html`<div class="apnote" role="status"><p><b>${worn.name}</b> is not showing yet. ${note.replace(/\.?$/, '.')}</p>${lack && lack[1] && html`<button class="btn light sm" onClick=${lack[2]}>${lack[1]}</button>`}</div>`}<//>`;
};
const ApYours = ({ app }) => {
  const me = app.x('looks'); const put = (k) => (v) => app.setX('looks', { [k]: v });
  return html`<${Card} t="Make it yours" d="Some looks use these."><div class="fields">
    <label class="field">Your name<${Text} v=${me.name} fn=${put('name')} label="Your name in looks" hint="Kova" max=${24} /></label><label class="field">A few words<${Text} v=${me.words} fn=${put('words')} label="Words in looks" hint="good vibes" max=${60} /></label></div>
    <div class="row wrap" style="margin-top:12px;gap:6px"><b class="cap" style="min-width:0">Who walks</b>${AP_WALK.map((x) => html`<button key=${x} class="pick" aria-label=${'Walk with ' + x} aria-pressed=${String(me.walker === x)} style=${me.walker === x ? 'box-shadow:inset 0 0 0 2px var(--accent)' : ''} onClick=${() => put('walker')(x)}>${x}</button>`)}<span style="width:90px;display:flex"><${Text} grow v=${me.walker} fn=${put('walker')} label="Your own walker" max=${16} /></span></div>
    <${Boxes} t=${[me.name, me.words, me.walker]} /><//>`;
};
const apTop = () => { const e = document.querySelector('main.page'); if (e) e.scrollTop = 0; };
const apNew = (app) => {
  const x = app.x('frame'); if (x.mine.length >= 40) { PX.toast(app, 'That is 40 frames. Delete one first.'); return; }
  const m = { id: PX.id(), name: 'My frame ' + (x.mine.length + 1), kind: 'banner', top: '･ﾟ☆ﾟ･', bot: '･ﾟ☆ﾟ･', side: '', tl: '╭', tr: '╮', bl: '╰', br: '╯', line: '─', space: false };
  app.setX('frame', { mine: [...x.mine, m], id: m.id }); apMem(app)[1]({ tab: 'frames', edit: m.id }); apTop();
};
const ApFrameCard = ({ app, x }) => html`<${Look} name=${x.name + (x.cost ? ', ' + x.cost : '')} note=${x.moves && 'Moves'} on=${app.x('frame').id === x.id} fn=${() => apFrame(app, x.id)}><${ApPic} text=${x.preview || x.name} /><//>`;
const ApMake = ({ app }) => html`<${Look} name="Make your own" fn=${() => apNew(app)}><span style="font-size:28px" aria-hidden="true">+</span><//>`;

// The frame being made is worn right away, so the chatbox on the right shows it while you type.
const ApEdit = ({ app, m }) => {
  const [, set] = apMem(app); const all = app.x('frame').mine; const put = (p) => app.setX('frame', { mine: all.map((x) => (x.id === m.id ? { ...x, ...p } : x)) });
  const f = (t, k, max) => html`<label class="field">${t}<${Text} v=${m[k]} fn=${(v) => put({ [k]: v })} label=${t} max=${max} /></label>`; const used = m.kind === 'banner' ? ['top', 'bot'] : m.kind === 'emoji' ? ['top', 'side'] : m.kind === 'above' ? ['tl', 'line', 'tr'] : ['tl', 'line', 'tr', 'bl', 'br'];
  const names = { top: m.kind === 'emoji' ? 'Above and below' : 'Line on top', bot: 'Line at the bottom', side: 'On both sides', tl: 'Top left', tr: 'Top right', bl: 'Bottom left', br: 'Bottom right', line: 'The line' };
  return html`<${Card} t="Your frame" d="It shows in your chatbox while you work on it." end=${html`<button class="btn light sm" onClick=${() => set({ edit: '' })}>Done</button>`}>
    <div class="fields">${f('Name', 'name', 40)}</div><div class="row wrap" style="margin:12px 0"><${Seg} label="Kind of frame" of=${AP_KINDS} on=${m.kind} fn=${(kind) => put({ kind })} /></div>
    <div class="fields">${used.map((k) => f(names[k], k, k === 'top' || k === 'bot' ? 40 : 8))}</div><${Boxes} t=${used.map((k) => m[k])} />
    <${Flip} t="Leave some space" d="A little air between the frame and your words" on=${m.space} fn=${(space) => put({ space })} /><//>`;
};
const ApFrames = ({ app, s, l }) => {
  const [m, set] = apMem(app); const x = app.x('frame'); const lv = app.xl('frame') || {}; const own = new Set(x.mine.map((y) => y.id)); const list = apList(app, 'frame'); const ready = list.filter((y) => !own.has(y.id)); const edit = x.mine.find((y) => y.id === m.edit);
  const drop = (id) => { app.setX('frame', { mine: x.mine.filter((y) => y.id !== id), ...(x.id === id ? { id: '' } : {}) }); if (m.edit === id) set({ edit: '' }); if (m.shared === id) set({ shared: '' }); };
  const share = (id) => { set({ shared: '' }); app.doX('frame', 'share', { id }); setTimeout(() => set({ shared: id }), 700); }; const read = () => { const code = m.code.trim(); if (!code) return; const had = x.mine.length; app.doX('frame', 'read', { code }); setTimeout(() => { if (app.x('frame').mine.length > had) { set({ code: '', tried: false }); PX.toast(app, 'Frame added'); } else set({ tried: true }); }, 700); };
  return html`
    ${edit && html`<${ApEdit} app=${app} m=${edit} />`}
    <${Card} t="Ready-made frames" d="The number is how many characters it uses.">${ready.length ? html`<div class="looks"><${Look} name="No frame" on=${!x.id} fn=${() => app.setX('frame', { id: '' })}><${ApPic} text="come say hi~" /><//>${ready.map((y) => html`<${ApFrameCard} key=${y.id} app=${app} x=${y} />`)}</div>` : html`<${Empty}>There are no ready-made frames right now. You can still make your own below.<//>`}<//>
    <${Card} t="Your frames"><div class="looks">${x.mine.map((y) => html`<div class="apown" key=${y.id}><${ApFrameCard} app=${app} x=${{ preview: apMine(y), ...(list.find((z) => z.id === y.id) || {}), id: y.id, name: y.name || 'My frame' }} /><div class="apacts"><button class="mini" aria-label=${'Edit ' + y.name} onClick=${() => { app.setX('frame', { id: y.id }); set({ edit: y.id }); apTop(); }}>Edit</button><button class="mini" aria-label=${'Share ' + y.name} onClick=${() => share(y.id)}>Share</button><button class="mini" aria-label=${'Delete ' + y.name} onClick=${() => drop(y.id)}>Delete</button></div></div>`)}<${ApMake} app=${app} /></div>
      ${m.shared && lv.code && html`<div class="apnote"><p class="apcode">${lv.code}</p><button class="btn light sm" onClick=${() => copy(app, lv.code, 'Code copied')}>Copy code</button><button class="btn sm" onClick=${() => set({ shared: '' })}>Close</button></div>`}
      <div class="row wrap" style="margin-top:14px"><${Text} grow v=${m.code} fn=${(code) => set({ code, tried: false })} label="Frame code from a friend" hint="Paste a frame code from a friend" max=${2100} onEnter=${read} /><button class="btn" disabled=${!m.code.trim()} onClick=${read}>Add frame</button></div>${m.tried && lv.msg && html`<p class="small" style="margin-top:8px" role="status">${lv.msg}</p>`}<//>
    <${Card} t="How frames sit"><div class="aprows"><div class="aprow"><b>Line up</b><${Seg} label="Where the frame lines go" of=${[['left', 'Left'], ['center', 'Center']]} on=${x.align} fn=${(align) => app.setX('frame', { align })} /></div></div>
      <${Flip} t="Wrap long lines" d="They go on inside the frame" on=${x.wrap} fn=${(wrap) => app.setX('frame', { wrap })} /><${Flip} t="Show … when a line is cut" on=${x.dots} fn=${(dots) => app.setX('frame', { dots })} />
      <div class="fields"><label class="field">Symbol above and below<${Text} v=${x.top} fn=${(top) => app.setX('frame', { top })} label="Symbol above and below" max=${16} /></label><label class="field">Symbol on the sides<${Text} v=${x.side} fn=${(side) => app.setX('frame', { side })} label="Symbol on the sides" max=${16} /></label></div><p class="muted small" style="margin-top:8px">For the ready-made frame “${(ready.find((y) => y.id === 'emoji') || { name: 'Your symbol' }).name}”.</p><${Boxes} t=${[x.top, x.side]} /><//>
    <${Card} t="Borders" d="These go around your parts, inside the frame."><div class="borders">${app.layouts(s, l, 'lines')}</div><//>`;
};
const ApBig = ({ app, s, l }) => {
  const [m, set] = apMem(app); const x = app.x('frame'); const lv = app.xl('frame') || {}; const word = m.big.trim(); const pic = word ? lv.big || '' : ''; const rows = pic ? pic.split('\n').length : 0; const fits = pic.length > 0 && pic.length <= 144 && rows <= 9;
  const draw = (big) => { set({ big }); app.doX('frame', 'big', { text: big.trim() }); }; const cfg = (p) => { app.setX('frame', p); if (word) app.doX('frame', 'big', { text: word }); }; const go = () => { if (!fits) return; app.doX('frame', 'big_send', { text: word }); PX.toast(app, s.sending ? 'Sent' : 'Sending is off. Turn on Send to VRChat first.'); };
  return html`<${Card} t="Big text" d="One word, drawn large. It takes over your chatbox for a moment, then everything comes back."><div class="row wrap"><${Text} grow v=${m.big} fn=${(t) => draw(apBig(t))} label="Big word" hint="HI <3" max=${12} onEnter=${go} /><button class="btn light" disabled=${!fits} onClick=${go}>Send</button></div>
    <p class="muted small" style="margin:8px 0 12px">Up to 8 letters or numbers. ! ? . - : work too, and <span aria-label="less than, three">${'<3'}</span> makes a heart.</p>
    <div class="apbig" role="img" aria-label=${pic ? 'The word ' + word + ', drawn large' : 'Preview'}>${pic || html`<span style="opacity:.75">${word ? lv.msg || 'Drawing…' : 'Type a word to see it here'}</span>`}</div>
    ${pic && html`<div class="gauges" style="margin-top:12px;max-width:420px"><${Gauge} t="Lines" v=${rows} max=${9} show=${rows + ' of 9'} /><${Gauge} t="Characters" v=${pic.length} max=${144} show=${pic.length + ' of 144'} /></div>`}${pic && !fits && html`<p class="warn" role="status">That is too big for VRChat. Try a shorter word or the compact size.</p>`}
    <div class="aprow" style="margin-top:12px"><b>Size</b><${Seg} label="Size of big text" of=${[['compact', 'Compact'], ['chunky', 'Chunky']]} on=${x.big_look} fn=${(big_look) => cfg({ big_look })} /></div><${Slide} t="Show it for" v=${x.big_secs} min=${2} max=${60} show=${x.big_secs + ' s'} fn=${(big_secs) => cfg({ big_secs })} />
    ${l.say && html`<div class="apnote"><p>Your message is up right now.</p><button class="btn sm" onClick=${() => send('clear')}>Take it down</button></div>`}<//>`;
};
const ApText = ({ app }) => {
  const y = app.x('style'); const moves = AP_MOVES.includes(y.effect); const flip = (k) => (v) => app.setX('style', { [k]: v });
  return html`<${Card} t="Quick picks" d="A whole mix in one tap. Change anything below it."><${ApPicks} app=${app} /><${ApNote} app=${app} /><//>
    <div class="cards"><${Card} t="Where it sits">${['align', 'first', 'space', 'divider', ...(y.divider === 'off' ? [] : ['divider_look'])].map((k) => html`<${ApRow} key=${k} app=${app} k=${k} />`)}${y.align === 'spread' && html`<${Flip} t="Share a row" d="Two short lines sit side by side" on=${y.pair} fn=${flip('pair')} />`}<//>
    <${Card} t="Letters">${['spacing', 'caps', 'effect', 'moving', ...(moves ? ['speed'] : [])].map((k) => html`<${ApRow} key=${k} app=${app} k=${k} />`)}<p class="muted small" style="margin-top:10px">Emoji and links always stay as they are. Moving letters change each time your chatbox is sent.</p><//>
    <${Card} t="Marks" d="Most use one more character for each letter. Without room they are left off, never your words. VRChat has no bold letters, so Bold puts them on solid circles and Extra on squares." wide><div class="aprows">${['bold', 'underline', 'overline', 'strike', 'on'].map((k) => html`<${ApRow} key=${k} app=${app} k=${k} />`)}</div><${Flip} t="Static" d="Small scratches over the letters" on=${y.glitch} fn=${flip('glitch')} /><//></div>`;
};
const ApLong = ({ app, s, l }) => {
  const y = app.x('style'); const put = (k) => (v) => app.setX('style', { [k]: v }); const rolls = y.long === 'ticker' || y.long_line === 'scroll'; const out = l.dropped.map((d) => (F[d] || [d])[0]); const on = s.features.filter((f) => f.on && F[f.id] && !f.id.startsWith('blank'));
  return html`<${Card} t="When it does not fit" d="VRChat shows 144 characters and 9 lines at most."><div class="looks">${AP_LONG.map(([id, name, text, note]) => html`<${Look} key=${id} name=${name} note=${note} on=${y.long === id} fn=${() => put('long')(id)}><${ApPic} text=${text} /><//>`)}</div>
    <div class="apnote" role="status"><p>${l.session || l.away || l.say ? 'You will see this once your usual chatbox is back.' : out.length ? 'Left out right now: ' + out.join(', ') + '.' : 'Everything fits right now, so you may not see a change yet.'}</p></div>
    ${(rolls || y.long === 'turns' || y.long === 'pages') && html`<${ApRow} app=${app} k="speed" />`}${y.long === 'pages' && html`<${Flip} t="Show the page number" d="Like (1/3)" on=${y.count} fn=${put('count')} />`}${rolls && html`<${Flip} t="Hold icons still" d="Only the words move" on=${y.hold_icons} fn=${put('hold_icons')} />`}
    ${y.long === 'ticker' && html`<div style="margin-top:10px"><b style="font-weight:500">Keep these still</b><p class="muted small">They are cut short and do not move.</p><div class="chips">${on.map((f) => { const has = y.still.includes(f.id); return html`<button key=${f.id} class="chip" aria-pressed=${String(has)} style=${has ? 'background:var(--ink);color:var(--ink-on)' : ''} onClick=${() => put('still')(has ? y.still.filter((i) => i !== f.id) : [...y.still, f.id])}>${F[f.id][0]}</button>`; })}</div></div>`}<//>
    <div class="cards"><${Card} t="One long line" d="Like a long song or world name."><${Seg} label="One long line" of=${[['fit', 'Shorten it'], ['scroll', 'Let it move'], ['wrap', 'Use two rows']]} on=${y.long_line} fn=${put('long_line')} /><//>
    <${Card} t="Make more room"><${Flip} t="Joined letters" d="Pairs become one letter that looks the same" on=${y.squeeze} fn=${put('squeeze')} />
      <div class="aprow" style="border:0"><b>Bubble</b><${Seg} label="Size of the bubble" of=${[['normal', 'Normal'], ['slim', 'Slim'], ['tiny', 'Tiny']]} on=${y.bubble} fn=${put('bubble')} /></div><p class="muted small">Slim and Tiny may stop working, because VRChat can change this at any time.</p><//></div>`;
};
const ApHome = ({ app, s, l }) => {
  const [, set] = apMem(app); const id = app.x('frame').id; const all = apList(app, 'frame'); const worn = all.find((x) => x.id === id); let four = all.slice(0, 4); if (worn && !four.includes(worn)) four = [...four.slice(0, 3), worn];
  return html`<${ApLooks} app=${app} s=${s} l=${l} />
    ${(app.x('looks').id || apMem(app)[0].all) && html`<${ApYours} app=${app} />`}
    <${Card} t="Text" end=${html`<button class="btn sm" onClick=${() => set({ tab: 'text' })}>More</button>`}><${ApPicks} app=${app} n=${5} /><div class="aprows">${['align', 'bold', 'underline', 'spacing', 'divider', 'effect'].map((k) => html`<${ApRow} key=${k} app=${app} k=${k} few=${k === 'effect' ? 4 : 0} />`)}</div><//>
    <${Card} t="Frames" d="The number is how many characters it uses." end=${html`<div class="row" style="gap:8px">${id && html`<button class="btn sm" onClick=${() => app.setX('frame', { id: '' })}>No frame</button>`}<button class="btn sm" onClick=${() => set({ tab: 'frames' })}>${all.length > 4 ? 'Show all ' + all.length : 'More'}</button></div>`}><div class=${cx('looks', four.length > 0 && 'apfive')}>${four.map((x) => html`<${ApFrameCard} key=${x.id} app=${app} x=${x} />`)}<${ApMake} app=${app} /></div><//>`;
};
PX.page({ id: 'appearance', name: 'Appearance', art: 'style', group: 'Your chatbox', order: 11, sub: 'How your chatbox looks to everyone', words: 'look frame bold big text layout style font effect long icons', view: (app, s, l) => {
  const [m, set] = apMem(app); const View = { looks: ApHome, text: ApText, frames: ApFrames, big: ApBig, long: ApLong }[m.tab];
  return html`<div class="ap"><${Tabs} of=${AP_TABS} on=${m.tab} fn=${(tab) => { set({ tab }); apTop(); }} label="Parts of Appearance" />${View ? html`<${View} app=${app} s=${s} l=${l} />` : html`<${Card} cls="apicons">${app.layouts(s, l, 'icons')}<//>`}</div>`;
} });
PX.find((app) => [
  ...AP_TABS.map(([id, name]) => ({ name, note: 'Appearance', words: 'chatbox', go: apGo(app, id) })),
  ...Object.entries(AP_TEXT).map(([k, [name, of, words]]) => ({ name, note: 'Text', words: words + ' ' + of.map((o) => o[1]).join(' '), go: apGo(app, 'text') })),
  ...[['Static letters', 'glitch marks', 'text'], ['Your name in looks', 'walker words', 'looks'], ['Make your own frame', 'border code share', 'frames'], ['Borders', 'layout lines around', 'frames'], ['When it does not fit', 'ticker scroll pages turns shorten cut', 'long'], ['One long line', 'scroll wrap song', 'long'], ['Joined letters', 'squeeze shorter room', 'long'], ['Bubble size', 'slim tiny', 'long'], ['Status icons', 'emoji message', 'icons']].map(([name, words, tab]) => ({ name, note: 'Appearance', words, go: apGo(app, tab) })),
  ...apList(app, 'looks').map((x) => ({ name: x.name, note: 'Look', words: x.group || '', go: () => { apGo(app, 'looks', { all: true, group: '' })(); apWear(app, x.id); } })),
  ...apList(app, 'frame').map((x) => ({ name: x.name, note: 'Frame', words: 'border', go: () => { apGo(app, 'frames')(); app.setX('frame', { id: x.id }); } }))
]);
