// The chatbox over the game on the PC's screen, and the quick panel in the SteamVR dashboard.
PX.css(`.ovl .lr{grid-template-columns:1fr auto;gap:4px 12px;min-height:58px;padding:7px 0}.ovl .lr input{grid-row:2;grid-column:1/-1}.ovl .lr em{grid-row:1;grid-column:2}.ovl .line select{width:auto;max-width:62%}
.ovl-screen{position:relative;height:320px;border-radius:12px;overflow:hidden;background:linear-gradient(#5b7fa6,#a9b7c4 58%,#5f7a58 58%,#45603f);margin-top:12px}
.ovl-screen>div{position:absolute;box-sizing:border-box;overflow:hidden;font-family:"Segoe UI","Geist",sans-serif;line-height:1.33;max-height:calc(100% - 16px)}
.ovl-screen p{margin:0;overflow-wrap:anywhere}.ovl-screen .cut p{white-space:pre;overflow:hidden;text-overflow:ellipsis}.ovl-screen p{white-space:pre-wrap}
.ovl-screen .none{inset:0;display:grid;place-items:center;text-align:center;padding:20px;color:#fff;background:#0008}
.ovl-spots{display:grid;grid-template-columns:repeat(3,1fr);gap:6px;padding:6px;border-radius:12px;background:var(--field);margin:4px 0 8px}.ovl-spots button{min-height:46px;padding:4px 8px;border-radius:8px;font-size:14px;background:var(--panel)}.ovl-spots button:hover{background:var(--press)}.ovl-spots button[aria-pressed=true]{background:var(--ink);color:var(--ink-on);font-weight:500}
.ovl-cols{display:flex;flex-wrap:wrap;gap:14px;padding:10px 0 2px}.ovl-cols label{display:flex;align-items:center;gap:8px}.ovl-cols input{width:44px;height:36px;padding:2px;border-radius:8px}
.hs .ovl-spots button{min-height:48px}`);
const ovlSpots = [['top-left', 'Top left'], ['top', 'Top middle'], ['top-right', 'Top right'], ['bottom-left', 'Bottom left'], ['bottom', 'Bottom middle'], ['bottom-right', 'Bottom right']];
const ovlShows = [['chat', 'status', 'Your chatbox', 'What everyone sees over your head'], ['song', 'music', 'Song', 'Title and artist while it plays'], ['lyrics', 'lyrics', 'Lyrics', 'The line being sung, when the song has synced words'], ['world', 'world', 'World', 'The name of the world you are in'], ['people', 'people', 'People here', 'Names from VRChat’s own log on this PC']];
// What the overlay says now, at its real size, in the corner it sits in.
const OvlPreview = ({ c, s, bits, hidden }) => {
  const [back, ink, accent] = c.own ? [c.back, c.ink, c.accent] : [s.theme.bg, s.theme.text, s.theme.accent]; const side = c.corner.endsWith('left') ? 'left' : c.corner.endsWith('right') ? 'right' : 'center'; const top = c.corner.startsWith('top'); const group = { chat: 0, song: 1, artist: 1, lyric: 2, world: 3, count: 4, person: 4, more: 4 };
  const at = `${top ? 'top' : 'bottom'}:${Math.min(c.gap_y, 80)}px;${side === 'center' ? 'left:50%;transform:translateX(-50%)' : `${side}:${Math.min(c.gap_x, 120)}px`}`; const dim = `color-mix(in srgb, ${ink} 66%, ${back})`;
  return html`<div class="ovl-screen" role="img" aria-label=${bits.length ? 'Preview of the overlay: ' + bits.map((b) => b.t).join(', ') : 'Preview of the overlay, empty for now'}>${bits.length ? html`<div class=${c.wrap ? '' : 'cut'} style=${`${at};max-width:min(${c.wide}px, 96%);padding:${c.pad}px;border-radius:8px;opacity:${c.solid};font-size:${c.size}px;color:${ink};${c.panel ? `background:${back}` : 'text-shadow:0 0 2px #000,0 1px 1px #000,1px 0 1px #000'}`}>
    ${bits.map((b, i) => html`<p key=${i} style=${`text-align:${b.k === 'chat' ? 'center' : side};margin-top:${!i ? 0 : group[b.k] === group[bits[i - 1].k] ? '.1em' : '.6em'};font-weight:${c.bold || b.k === 'song' || b.k === 'world' ? 600 : 400};${b.k === 'lyric' ? `color:${accent}` : ['artist', 'count', 'more'].includes(b.k) ? `color:${dim};font-size:.92em` : ''}`}>${b.t}</p>`)}</div>` : html`<div class="none">${hidden}</div>`}</div>`;
};
PX.page({ id: 'overlay', name: 'Game overlay', art: 'app', group: 'In VR', order: 24, pc: true, sub: 'Your chatbox over the game, and a panel in SteamVR', words: 'screen desktop corner steamvr dashboard panel people world lyrics', view: (app, s, l) => {
  const c = app.x('overlay'); const now = app.xl('overlay'); const set = (k) => (v) => app.setX('overlay', { [k]: v }); const bits = now.bits || []; const any = ovlShows.some((x) => c[x[0]]); const hide = app.x('shell').hide;
  const word = !c.on ? ['off', 'Off'] : { on: ['good', 'On your screen'], empty: ['off', 'Nothing to show yet'], away: ['off', c.when === 'front' ? 'Waiting for VRChat to be in front' : 'Waiting for VRChat'], error: ['bad', 'Windows would not show it. Trying again.'] }[now.state] || ['off', 'One moment'];
  const panel = !c.dash ? null : now.dash === 'on' ? ['good', 'In your SteamVR menu'] : now.dash === 'error' ? ['bad', 'SteamVR would not add it. Trying again.'] : l.vrInfo ? ['off', 'One moment'] : ['off', 'Waiting for SteamVR'];
  return html`<div class="cards ovl">
    <${Card} wide t="Game overlay" end=${html`<${Pill} c=${word[0]}>${word[1]}<//>`}>
      <${Flip} art="app" t="Show it on my screen" d="It always stays on top, and clicks go right through it to your game" on=${c.on} fn=${set('on')} />
      <${OvlPreview} c=${c} s=${s} bits=${bits} hidden=${!any ? 'Pick something to show below.' : s.sending ? 'Nothing to show yet. It fills up by itself when there is.' : 'Sending to VRChat is off, so your chatbox is empty.'} />
      <p class="muted small" style="margin-top:10px">It is a normal window and never touches VRChat itself. It can’t show over a game in exclusive full screen: pick windowed or borderless there. You won’t see it inside your headset.</p>
    <//>
    <${Card} t="What it shows">
      ${ovlShows.map(([k, art, t, d]) => html`<${Flip} key=${k} art=${art} t=${t} d=${hide && (k === 'world' || k === 'people') ? 'Hidden while names are hidden in Settings' : d} on=${c[k]} fn=${set(k)} />`)}
      ${c.people && html`<${Slide} t="Names at most" d="The rest is counted" v=${c.most} min=${1} max=${20} fn=${set('most')} />`}
    <//>
    <${Card} t="Where it sits">
      <div class="ovl-spots" role="group" aria-label="Corner">${ovlSpots.map(([v, n]) => html`<button key=${v} aria-pressed=${String(c.corner === v)} onClick=${() => set('corner')(v)}>${n}</button>`)}</div>
      ${!['top', 'bottom'].includes(c.corner) && html`<${Slide} t="From the side" v=${c.gap_x} min=${0} max=${600} step=${5} show=${c.gap_x + ' px'} fn=${set('gap_x')} />`}
      <${Slide} t=${c.corner.startsWith('top') ? 'From the top' : 'From the bottom'} v=${c.gap_y} min=${0} max=${600} step=${5} show=${c.gap_y + ' px'} fn=${set('gap_y')} />
      <${Row} t="Follow"><${Pick} label="Follow" of=${[['game', 'VRChat’s window'], ['main', 'My main screen']]} on=${c.screen} fn=${set('screen')} /><//>
      <${Row} t="Show it"><${Pick} label="Show it" of=${[['always', 'All the time'], ['open', 'While VRChat is open'], ['front', 'Only when VRChat is in front']]} on=${c.when} fn=${set('when')} /><//>
    <//>
    <${Card} t="How it looks">
      <${Slide} t="Text size" v=${c.size} min=${10} max=${32} fn=${set('size')} />
      <${Slide} t="How solid" d="Lower lets more of the game through" v=${Math.round(c.solid * 100)} min=${30} max=${100} step=${5} show=${Math.round(c.solid * 100) + '%'} fn=${(v) => set('solid')(v / 100)} />
      <${Slide} t="Widest" v=${c.wide} min=${160} max=${900} step=${10} show=${c.wide + ' px'} fn=${set('wide')} />
      <${Slide} t="Space around the text" v=${c.pad} min=${0} max=${40} show=${c.pad + ' px'} fn=${set('pad')} />
      <${Flip} t="Bold text" on=${c.bold} fn=${set('bold')} />
      <${Flip} t="Wrap long lines" d="Off ends them with dots" on=${c.wrap} fn=${set('wrap')} />
      <${Flip} t="Box behind the text" d="Off gives the letters a dark edge" on=${c.panel} fn=${set('panel')} />
      <${Flip} t="Own colors" d="Off uses your theme" on=${c.own} fn=${set('own')} />
      ${c.own && html`<div class="ovl-cols">${[['back', 'Box'], ['ink', 'Text'], ['accent', 'Lyrics']].map(([k, n]) => html`<label key=${k}><input type="color" value=${c[k]} onInput=${(e) => set(k)(e.target.value)} />${n}</label>`)}</div>`}
    <//>
    <${Card} t="SteamVR panel">
      <${Flip} art="fps" t="Quick panel in SteamVR" d="Big buttons for your chatbox, right in the headset" on=${c.dash} fn=${set('dash')} />
      ${panel && html`<div style="margin-top:12px"><${Pill} c=${panel[0]}>${panel[1]}<//></div>`}
      <p class="muted small" style="margin-top:10px">Open the SteamVR menu and pick Phoenix VR at the bottom. You get your chatbox, sending on or off, AFK, next look, mute, your song and your quick phrases.</p>
      <div class="row" style="margin-top:10px"><button class="btn" onClick=${() => app.setState({ tab: 'chatbox' })}>Edit quick phrases</button></div>
    <//></div>`;
} });
PX.find((app, s, l) => l.quest ? [] : [['Game overlay on or off', 'show screen'], ['Overlay corner and distance', 'where position'], ['Overlay text size and colors', 'solid see-through bold'], ['People here on the overlay', 'names list'], ['SteamVR quick panel', 'dashboard headset']].map(([name, words]) => ({ name, note: 'Game overlay', words, go: () => app.setState({ tab: 'overlay' }) })));
