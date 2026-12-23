const { html, render, Component } = window.htmPreact;
const ICON = {
  status: 'M4 5h16v11H10l-5 4v-4H4z', heart: 'M12 20S4 15 4 9a4 4 0 0 1 8-1.5A4 4 0 0 1 20 9c0 6-8 11-8 11z',
  music: 'M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z', pc: 'M7 7h10v10H7zM9 3v4M15 3v4M9 17v4M15 17v4M3 9h4M3 15h4M17 9h4M17 15h4',
  time: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3 3', app: 'M3 5h18v14H3zM3 9h18', world: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c4 5 4 13 0 18M12 3c-4 5-4 13 0 18',
  lyrics: 'M4 5h16M4 10h10M4 15h13M4 20h7', battery: 'M3 8h15v8H3zM21 11v2M6 11v2M10 11v2', fps: 'M4 18a9 9 0 1 1 16 0M12 14l4-5', weather: 'M7 18a4 4 0 0 1 0-8 5 5 0 0 1 10 0 4 4 0 0 1 0 8z',
  spotify: 'M5 10v4M9 6v12M13 9v6M17 5v14M21 10v4', net: 'M8 20V5M4 9l4-4 4 4M16 4v15M12 15l4 4 4-4', sound: 'M4 10v4h4l5 4V6L8 10zM17 9a4 4 0 0 1 0 6', voice: 'M12 15a3 3 0 0 0 3-3V6a3 3 0 0 0-6 0v6a3 3 0 0 0 3 3zM6 11a6 6 0 0 0 12 0M12 17v4',
  discord: 'M4 15v-3a8 8 0 0 1 16 0v3M4 14h3v6H4zM17 14h3v6h-3z', twitch: 'M12 13a1 1 0 1 0 0-2 1 1 0 0 0 0 2zM8 16a6 6 0 0 1 0-8M16 8a6 6 0 0 1 0 8M5 19a10 10 0 0 1 0-14M19 5a10 10 0 0 1 0 14', tiktok: 'M7 3h10v18H7zM11 9v5l4-2.5z'
};
const C = 'M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z';
const ART = {
  status: ['M4 4h16a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1h-8l-5 4v-4H4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z', 'M7 8.5h10M7 12.5h6'],
  heart: ['M12 21S3 15 3 8.500A4.700 4.700 0 0 1 12 6.500a4.700 4.700 0 0 1 9 2C21 15 12 21 12 21z', 'M6 12h3l1.500-3 3 6 1.500-3h3'],
  app: ['M3 4h18v14H3z', 'M3 8h18M9 21.500h6M12 18v3M7 11.500h4v3H7z'], music: ['M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM21 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z', 'M9 18V5l12-2v13M9 9l12-2'],
  spotify: [C, 'M7.500 10.500v3M10.500 7.500v9M13.500 9.500v5M16.500 8.500v7'], pc: ['M6 6h12v12H6z', 'M9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4M10 10h4v4h-4z'],
  time: [C, 'M12 7v5l3.500 2'], weather: ['M7 17a4 4 0 0 1 0-8 5 5 0 0 1 10 0 4 4 0 0 1 0 8z', 'M8 20v1.500M12 20v2M16 20v1.500M18.500 4l1-1M20.500 7.500H22'],
  world: [C, 'M12 12l4.500-5M12 17a5 5 0 1 1 1.500-9.800M8 14.500h.01M15.500 15.500h.01'], fps: ['M3 9h18v9h-5l-2-2h-4l-2 2H3z', 'M5 6a9 9 0 0 1 14 0M12 6.500l2.500-3M7.500 12.500h2M14.500 12.500h2'],
  battery: ['M2 7h17v10H2z', 'M22 10.500v3M5.500 10v4M9 10v4M12.500 10v4'], net: ['M7.500 3L13 9.500h-3.300V18H5.300V9.500H2z', 'M17 21l-4-5h2.500V8h3v8H21z'],
  discord: ['M4 12h3v8H5a2 2 0 0 1-2-2v-5a1 1 0 0 1 1-1zM20 12h-3v8h2a2 2 0 0 0 2-2v-5a1 1 0 0 0-1-1z', 'M4.500 12a7.500 7.500 0 0 1 15 0M10 21.500h4'],
  twitch: ['M3 9h12v10H3zM15 13l6-4v10l-6-4z', 'M5 5.500q4-3 8 0M7 14h4'], tiktok: ['M7 2h10a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1z', 'M10.500 8v6l5-3zM10.500 19h3'],
  sound: ['M3 9h4l6-5v16l-6-5H3z', 'M16.500 8.500a5 5 0 0 1 0 7M19.500 5.500a9 9 0 0 1 0 13'], voice: ['M12 15a3.500 3.500 0 0 0 3.500-3.500v-5a3.500 3.500 0 0 0-7 0v5A3.500 3.500 0 0 0 12 15z', 'M5 11a7 7 0 0 0 14 0M12 18v4M8.500 22h7']
};
const DEVICES = [
  { id: 'whoop', name: 'Whoop', icon: 'M7 8h10v8H7zM9 8V3h6v5M9 16v5h6v-5M10 12h4', steps: ['In the Whoop app, open Device Settings.', 'Turn on Heart Rate Broadcast.', 'Press Find my device and pick your Whoop.'] },
  { id: 'fitbit', name: 'Fitbit Air', icon: 'M9 3h6v18H9zM9 9h6M9 15h6M12 11v2', steps: ['In the Google Health app, open Connections, then Fitbit Air.', 'Turn on Share heart rate.', 'Press Find my device and pick your Fitbit.'] },
  { id: 'apple', name: 'Apple Watch', icon: 'M6 8a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2zM9 6l1-4h4l1 4M9 18l1 4h4l1-4M20 10v3', steps: ['Install a free heart rate broadcast app, such as HeartCast, on your iPhone and watch.', 'Press Start on the watch.', 'Press Find my device and pick your iPhone.'] },
  { id: 'wear', name: 'Wear OS', icon: 'M12 18a6 6 0 1 0 0-12 6 6 0 0 0 0 12zM9 6l1-4h4l1 4M9 18l1 4h4l1-4M12 9v3l2 1', steps: ['On the watch, install Heart for Bluetooth from the Play Store.', 'Open it and leave it running.', 'Press Find my device and pick your watch.'] },
  { id: 'strap', name: 'Chest strap', icon: 'M2 10h6M16 10h6M2 14h6M16 14h6M8 8h8v8H8zM12 11v2', steps: ['Put the strap on so it wakes up.', 'Press Find my device and pick your strap.'] }
];
const F = {
  status: ['Personal status', '#c9b8ff', '#f5ce6e', 'Your own messages, rotating on a timer, with an away mode.'],
  heart: ['Heart rate', '#ff94b8', '#f3f1ea', 'Your live pulse from a watch, band or strap. Free, no subscription.'],
  app: ['Window activity', '#86c8f7', '#ff9f88', 'What you have open right now. Apps you mark private never show.', ['mode', 'app']],
  music: ['Media player', '#ff9f88', '#c9b8ff', 'Shows what is playing on this PC, including Spotify and YouTube. No sign-in.', ['song', 'artist', 'time', 'lyric'], [['Lyrics', 'l_on'], ['Only on change', 'm_brief']]],
  spotify: ['Spotify', '#7fd99a', '#f3f1ea', 'More than the song name: liked, shuffle, queue and device.'],
  pc: ['PC stats', '#7ab8ff', '#8bddb5', 'How hard your CPU, graphics card and memory are working.', ['cpu', 'gpu', 'gpu temp', 'vram', 'ram'], [['CPU', 'p_cpu'], ['GPU', 'p_gpu'], ['VRAM', 'p_vram'], ['RAM', 'p_ram']]],
  time: ['Time', '#f5ce6e', '#ff9f88', 'Your local time, with your time zone if you want it.', ['time', 'zone'], [['Zone', 't_z']]],
  weather: ['Weather', '#7fdfe0', '#f5ce6e', 'Temperature and sky for the town you type in.', ['temp', 'feels like', 'icon', 'sky', 'wind', 'humidity']],
  world: ['VRChat radar', '#8bddb5', '#ff94b8', 'The world you are in, how full it is, and who joins or leaves.', ['world', 'people', 'type', 'region']],
  fps: ['VR performance', '#f2b56b', '#86c8f7', 'Frame rate and dropped frames, straight from SteamVR.', ['fps', 'dropped']],
  battery: ['VR gear battery', '#b7e36f', '#f3f1ea', 'Charge left in your headset, controllers and trackers.', ['headset', 'left', 'right', 'waist']],
  net: ['Network', '#a9b8ff', '#ff94b8', 'Your download and upload speed, live.', ['down', 'up']],
  discord: ['Discord', '#9db4f5', '#8bddb5', 'Your voice channel and who is talking in it.'],
  twitch: ['Twitch', '#d5a0ff', '#ff9f88', 'Your viewers and category while you are live.'],
  tiktok: ['TikTok', '#f7a8cf', '#7fdfe0', 'Your followers, plus gifts and follows during a live.'],
  sound: ['Soundpad', '#ff9d9d', '#f5ce6e', 'The last sound clip you played.', ['sound']],
  voice: ['Voicemod', '#8fd9c4', '#c9b8ff', 'The voice you are using, plus your sounds one click away.']
};
// Ready-made themes. Every other shade is worked out from these four colors.
const THEMES = [
  ['graphite', 'Graphite', '#17181b', '#1d1e22', '#ededf0', '#c9b8ff'], ['black', 'Blackout', '#000000', '#0e0e10', '#f5f5f7', '#f5f5f7'], ['midnight', 'Midnight', '#1a2133', '#212a40', '#f3f1ea', '#f5ce6e'],
  ['ember', 'Ember', '#1a1311', '#241a17', '#f7ece6', '#ff8a5c'], ['sakura', 'Sakura', '#1d151a', '#281d24', '#f8ebf1', '#ff94b8'],
  ['ocean', 'Ocean', '#0f1a20', '#15242c', '#e6f2f5', '#6fd3e3'], ['grape', 'Grape', '#181326', '#211a34', '#efeaf9', '#a98bff'], ['cherry', 'Cherry', '#190f12', '#24161a', '#f8eaec', '#ff5f6d'],
  ['day', 'Daylight', '#f4f5f7', '#ffffff', '#15171c', '#3d5afe'], ['rose', 'Rose', '#fbf1f4', '#ffffff', '#2b1620', '#c2255c'], ['mint', 'Mint', '#eff7f3', '#ffffff', '#10241c', '#0b7a55']
].map(([id, name, bg, panel, text, accent]) => ({ id, name, bg, panel, text, accent }));
const rgb = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
const mix = (a, b, k) => { const x = rgb(a), y = rgb(b); return '#' + x.map((v, i) => Math.round(v + (y[i] - v) * k).toString(16).padStart(2, '0')).join(''); };
const lum = (h) => { const [r, g, b] = rgb(h).map((v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
const ratio = (a, b) => { const x = lum(a), y = lum(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
const inkFor = (h) => (ratio(h, '#111214') >= ratio(h, '#ffffff') ? '#111214' : '#ffffff');
const paint = (t) => {
  const light = lum(t.bg) > 0.35; const field = mix(t.bg, t.text, 0.08);
  let k = 0.42; while (k > 0 && Math.min(...[t.bg, t.panel, field].map((b) => ratio(mix(t.text, t.bg, k), b))) < 4.6) k -= 0.03;
  return { bg: t.bg, panel: t.panel, ink: t.text, 'ink-on': inkFor(t.text), dim: mix(t.text, t.bg, Math.max(0, k)), line: mix(t.bg, t.text, 0.1), field, press: mix(t.bg, t.text, 0.15), box: light ? '#15171c' : mix(t.bg, '#000000', 0.4), 'box-ink': light ? '#f5f6f8' : t.text,
    accent: t.accent, 'accent-on': inkFor(t.accent), off: mix(t.bg, t.text, light ? 0.42 : 0.2), knob: light ? '#ffffff' : t.text, rail: mix(t.panel, t.text, 0.12), tile: light ? '#1f222a' : 'transparent', pad: light ? '6px' : '0px',
    good: light ? '#0b7a55' : '#8bddb5', bad: light ? '#b3261e' : '#ffc2a8', heart: light ? '#c2255c' : '#ff94b8' };
};
// What the icons need to know about the theme in use.
const look = { mono: false, accent: '#c9b8ff', text: '#ffffff', key: '' };
const dress = (s) => {
  const key = JSON.stringify([s.theme, s.mono_icons]); if (key === look.key) return;
  const root = document.documentElement.style; const light = lum(s.theme.bg) > 0.35;
  Object.entries(paint(s.theme)).forEach(([k, v]) => root.setProperty('--' + k, v)); root.colorScheme = light ? 'light' : 'dark';
  Object.assign(look, { key, mono: s.mono_icons, accent: s.theme.accent, text: light ? '#ffffff' : s.theme.text });
};
const tint = (id) => (look.mono ? look.accent : F[id] ? F[id][1] : look.accent);
const PAGES = [['blocks', 'Features', 'M4 6h16M4 12h16M4 18h16'], ['heart', 'Heart rate', ICON.heart], ['status', 'Status', ICON.status], ['layouts', 'Layouts', 'M4 4h16v6H4zM4 14h7v6H4zM15 14h5v6h-5z'], ['themes', 'Themes', 'M12 3a9 9 0 1 0 0 18c1.500 0 2-1 1.500-2.200-.6-1.500.4-2.800 2-2.800H18a3 3 0 0 0 3-3c0-5.500-4-10-9-10zM7.500 11.500h.01M10 7.500h.01M15 7.500h.01'], ['options', 'Options', 'M4 7h9M17 7h3M4 17h3M11 17h9M15 4.500v5M9 14.500v5']];
const VRONLY = ['fps', 'battery'];
const SECTION = { fps: 'gear', battery: 'gear' };
const LATER = { spotify: 3, discord: 3, twitch: 3, tiktok: 3, voice: 3 };
const SCENES = [
  ['hang', 'Hanging out', ['status', 'heart', 'app', 'music', 'pc', 'time']],
  ['dance', 'Dancing', ['heart', 'music', 'battery']],
  ['chill', 'Just chatting', ['status', 'music', 'time']],
  ['heart', 'Just heart rate', ['heart']]
];
// Icons for the option tabs that are not features themselves.
Object.assign(F, { look: ['', '#f5ce6e', '#c9b8ff'], away: ['', '#b9a5ff', '#f5ce6e'], lyrics: ['', '#ffb86b', '#ff94b8'], gear: ['', '#f2b56b', '#b7e36f'], sys: ['', '#ff9f88', '#f5ce6e'] });
Object.assign(ART, {
  look: ['M3 20L9.500 4h2L18 20h-3.200l-1.300-3.500h-6L6.200 20zM8.600 13.500h3.800l-1.900-5.200z', 'M19.500 3v5M17 5.500h5'],
  away: ['M20 15A8.500 8.500 0 0 1 9 4 8.500 8.500 0 1 0 20 15z', 'M14 4h4l-4 4.500h4M19.500 9.500h2.500l-2.500 3h2.500'],
  lyrics: ['M12 15a3.500 3.500 0 1 1-7 0 3.500 3.500 0 0 1 7 0z', 'M12 15V4.500q1 3 5 3.500M15.500 13H21M15.500 17H21M4 21h17'],
  gear: ['M3 8h18v9h-5.500L13.500 15h-3l-2 2H3z', 'M7 11.500h3M14 11.500h3M6 5h12M8 20.500h8'],
  sys: ['M12 21c-4.500 0-7-2.800-7-6.500 0-3 2-4.500 3-7 1.500 1 2 2 2.200 3.200C12 8.500 12.500 6 12 3c4 2 7 6.500 7 11.500 0 3.700-2.500 6.500-7 6.500z', 'M12 21c-1.800 0-3-1.300-3-3s1.500-2.300 3-4.500c1.500 2.200 3 2.800 3 4.500s-1.200 3-3 3z']
});
const Art = ({ id, size = 26 }) => { const a = look.mono ? look.accent : F[id][1]; const b = look.mono ? look.text : F[id][2]; return html`<span class="art" aria-hidden="true"><svg width=${size} height=${size} viewBox="0 0 24 24" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"><path d=${ART[id][0]} fill=${a + '44'} fill-rule="evenodd" stroke=${a} /><path d=${ART[id][1]} fill="none" stroke=${b} /></svg></span>`; };
const small = (t) => { const a = 'abcdefghijklmnoprstuvwxyz0123456789%+-'; const b = [...'ᵃᵇᶜᵈᵉᶠᵍʰⁱʲᵏˡᵐⁿᵒᵖʳˢᵗᵘᵛʷˣʸᶻ⁰¹²³⁴⁵⁶⁷⁸⁹﹪⁺⁻']; return [...t.toLowerCase()].map((c) => (a.includes(c) ? b[a.indexOf(c)] : c)).join(''); };
const Y = (id, name, top, bot, l, r) => ({ id, name, top, bot, l, r });
const LAYS = [
  Y('plain', 'Plain', '', '', '', ''), Y('stars', 'Starlight', '〜〜〜〜〜〜', '〜〜〜〜〜〜', '★ ', ' ★'), Y('phoenix', 'Phoenix', '🔥━━━━━━🔥', '🔥━━━━━━🔥', '', ''),
  Y('smoke', 'Smoke sesh', '☁～～～～☁', '☁～～～～☁', '~ ', ' ~'), Y('hearts', 'Sweetheart', '♡･･♥･･♡', '♡･･♥･･♡', '♥ ', ' ♥'), Y('moon', 'Moonlit', '🌙･☆･🌙', '🌙･☆･🌙', '☆ ', ' ☆'),
  Y('box', 'Framed', '╭────────╮', '╰────────╯', '', ''), Y('neon', 'Club lights', '■□■□■□■', '■□■□■□■', '♫ ', ' ♫'), Y('royal', 'Royal', '👑══════👑', '👑══════👑', '', ''),
  Y('spark', 'Sparkle', '✨･ﾟ･☆･ﾟ･✨', '✨･ﾟ･☆･ﾟ･✨', '', ''), Y('arrows', 'Arrows', '', '', '» ', ' «'), Y('bracket', 'Brackets', '', '', '【', '】')
];
const wrapY = (y, lines) => [y.top, ...lines.map((x) => y.l + x + y.r), y.bot].filter((x) => x.trim()).join('\n');
const costY = (y, n) => (y.top ? y.top.length + 1 : 0) + (y.bot ? y.bot.length + 1 : 0) + n * (y.l.length + y.r.length);
// Which symbols VRChat can't draw. It shows a small box in their place.
const DRAWS = (() => { let at = 0; const r = []; const n = (window.GLYPHS || '').split(',').map((x) => parseInt(x, 36)); for (let i = 0; i + 1 < n.length; i += 2) { const a = at + n[i]; at = a + n[i + 1]; r.push([a, at]); } return r; })();
const cantDraw = (...t) => { if (!DRAWS.length) return []; return [...new Set(t.join(''))].filter((ch) => { const c = ch.codePointAt(0); return c > 126 && c !== 0xfe0f && c !== 0x200d && !DRAWS.some(([a, b]) => c >= a && c <= b); }); };
const Boxes = ({ t }) => { const x = cantDraw(...t); return x.length > 0 && html`<p class="warn" role="status">VRChat can't draw ${x.join(' ')} and will likely show a small box instead. Try another symbol.</p>`; };
const PICKS = [...'💬🔥💨🍃🌙⭐💀👾🎮🎧😈🖤💚🐉👑✨'];
const ICONS = [['heart', 'i_heart'], ['app', 'i_app'], ['music', 'm_play'], ['pc', 'i_pc'], ['time', 'i_time'], ['weather', 'i_weather'], ['net', 'i_net']];
const SEPS = [['New line', '\n'], ['Bar', ' | '], ['Space', '   ']];
const send = (cmd, x) => { const m = JSON.stringify({ cmd, ...x }); if (window.ipc) window.ipc.postMessage(m); };
const Svg = ({ d, size = 20, color = 'currentColor', w = 2 }) => html`<svg aria-hidden="true" width=${size} height=${size} viewBox="0 0 24 24" fill="none" stroke=${color} stroke-width=${w} stroke-linecap="round" stroke-linejoin="round" style="flex:none"><path d=${d} /></svg>`;
const Switch = ({ on, label, onClick, disabled }) => html`<button class="sw" role="switch" aria-checked=${String(!!on)} aria-label=${label} disabled=${disabled} onClick=${onClick}><i><b></b></i></button>`;
const Check = ({ on, onChange, children, disabled }) => html`<label class="check"><span>${children}</span><input type="checkbox" checked=${on} disabled=${disabled} onChange=${(e) => onChange(e.target.checked)} /></label>`;

class App extends Component {
  constructor() {
    super();
    this.state = { s: null, l: null, tab: 'blocks', sec: 'look', open: '', reorder: false, themeName: '', draft: '', test: 96, town: '', layName: '', newIcon: '', fancy: 'phoenix squad', copied: false };
    window.phx = (l) => {
      const n = { l };
      if (l.settings) { n.s = l.settings; delete l.settings; }
      if (l.schema) { this.schema = l.schema.filter((x) => !x.hidden); this.def = {}; l.schema.forEach((x) => x.groups.forEach((g) => g.items.forEach((i) => { this.def[i.k] = i.v; }))); delete l.schema; }
      this.setState(n);
    };
    send('ready');
  }
  o(k, s = this.state.s) { return s.opts[k] !== undefined ? s.opts[k] : this.def[k]; }
  setO(k, v) { this.edit((s) => { s.opts[k] = v; }); }
  // Every change goes through here: update the screen, then tell the program.
  edit(fn) {
    const s = JSON.parse(JSON.stringify(this.state.s));
    fn(s);
    this.setState({ s });
    clearTimeout(this.t);
    this.t = setTimeout(() => send('settings', { settings: this.state.s }), 120);
  }
  feat(id, fn, keep) { this.edit((s) => { fn(s.features.find((f) => f.id === id)); if (!keep) s.scene = ''; }); }
  move(id, d) {
    this.edit((s) => {
      const live = s.features.filter((f) => f.on); const n = live[live.findIndex((f) => f.id === id) + d];
      if (!n) return;
      const a = s.features; const i = a.findIndex((f) => f.id === id); const j = a.indexOf(n); [a[i], a[j]] = [a[j], a[i]];
    });
  }
  render(_, { s, l, tab }) {
    if (!s || !l) return html`<div style="display:grid;place-items:center;height:100%"><img src="logo.png" alt="Phoenix VR is starting" width="80" /></div>`;
    dress(s);
    return html`<div class="shell">
      <nav class="nav" aria-label="Pages"><div class="brand"><span class="art"><img src="logo.png" alt="" /></span><strong>Phoenix VR</strong></div>
        ${PAGES.map(([id, name, d]) => html`<button class=${tab === id ? 'on' : ''} title=${name} aria-current=${tab === id ? 'page' : 'false'} onClick=${() => this.setState({ tab: id })}><${Svg} d=${d} size=${18} w=${1.8} /><span>${name}</span>${id === 'heart' && html`<em class="beta">Beta</em>`}</button>`)}</nav>
      <main class=${tab === 'options' ? 'page split' : 'page'} key=${tab}>${tab !== 'options' && html`<h1>${PAGES.find((p) => p[0] === tab)[1]}${tab === 'heart' && html` <em class="beta">Beta</em>`}</h1>`}${tab === 'blocks' ? this.features(s, l) : tab === 'heart' ? this.heart(s, l) : tab === 'status' ? this.status(s, l) : tab === 'layouts' ? this.layouts(s, l) : tab === 'themes' ? this.themes(s) : this.options(s, l)}</main>
      ${this.side(s, l)}
    </div>`;
  }
  features(s, l) {
    const off = s.features.filter((f) => !f.on && !LATER[f.id]); const live = s.features.filter((f) => f.on && !LATER[f.id]); const later = s.features.filter((f) => LATER[f.id]);
    return html`
      <section class="feats">${live.map((f) => this.row(f, s, l))}${!live.length && html`<p class="muted">Nothing is on. Turn on a feature below.</p>`}</section>
      ${off.length > 0 && html`<section><h2 class="quiet">Off</h2><div class="offs">${off.map((f) => html`<div class="feat in" key=${f.id}><span style="opacity:.6;display:flex"><${Art} id=${f.id} /></span><span class="grow muted">${F[f.id][0]}</span><button class="link" aria-label=${'Options for ' + F[f.id][0]} onClick=${() => this.more(f.id)}>Options</button><${Switch} on=${false} label=${F[f.id][0]} onClick=${() => this.flip(f.id)} /></div>`)}</div></section>`}
      <section><h2 class="quiet">Coming soon</h2><div class="row wrap muted" style="gap:10px 28px">${later.map((f) => html`<span class="row" key=${f.id}><span style="opacity:.5;display:flex"><${Art} id=${f.id} size=${22} /></span>${F[f.id][0]}</span>`)}</div></section>
      <section class="foot"><div class="row wrap"><span class="cap">Quick setups</span><div class="seg">${SCENES.map(([id, name, use]) => html`<button aria-pressed=${s.scene === id} onClick=${() => this.edit((n) => { n.scene = id; n.features.forEach((f) => { f.on = use.includes(f.id); if (f.on) f.hidden = false; }); })}>${name}</button>`)}</div></div>
        <div class="row wrap"><span class="cap">Between features</span><div class="seg">${SEPS.map(([n, v]) => html`<button aria-pressed=${s.sep === v} onClick=${() => this.edit((x) => { x.sep = v; })}>${n}</button>`)}</div></div></section>`;
  }
  flip(id) { this.feat(id, (y) => { y.on = !y.on; if (y.on) y.hidden = false; }); }
  more(id) { this.setState(id === 'heart' || id === 'status' ? { tab: id } : { tab: 'options', sec: SECTION[id] || id }); }
  row(f, s, l) {
    const { reorder } = this.state; const [name, , , desc, , chips = []] = F[f.id];
    const lost = l.dropped.includes(f.id); const open = this.state.open === f.id && !reorder;
    const now = lost ? 'Left out, no space' : (l.notes[f.id] || this.why(f.id, s, l)).replace(/\n/g, '   ');
    const where = [['Always', true, true], ['Desktop only', true, false], ['VR only', false, true]];
    return html`<div class="feat" key=${f.id}>
      <div class="in"><${Art} id=${f.id} /><span class="name">${name}</span><span class="now" title=${now} style=${lost ? 'color:var(--bad)' : ''}>${now}</span>
        ${reorder ? html`<div class="row" style="gap:6px"><button class="btn sq" aria-label=${'Move ' + name + ' up'} onClick=${() => this.move(f.id, -1)}><${Svg} d="M12 19V5M6 11l6-6 6 6" size=${18} /></button><button class="btn sq" aria-label=${'Move ' + name + ' down'} onClick=${() => this.move(f.id, 1)}><${Svg} d="M12 5v14M6 13l6 6 6-6" size=${18} /></button></div>`
        : html`<button class="link" aria-expanded=${open} aria-label=${(open ? 'Close ' : 'Edit ') + name} onClick=${() => this.setState({ open: open ? '' : f.id })}>${open ? 'Close' : 'Edit'}</button><${Switch} on=${true} label=${name} onClick=${() => this.flip(f.id)} />`}</div>
      ${open && html`<div class="open"><p class="muted">${desc}</p>
        <div class="row wrap">${VRONLY.includes(f.id) ? html`<span class="muted">Only shows while you are in VR</span>` : html`<div class="seg" role="group" aria-label="When to show it">${where.map(([n, d, v]) => html`<button aria-pressed=${f.desk === d && f.vr === v} onClick=${() => this.feat(f.id, (y) => { y.desk = d; y.vr = v; }, true)}>${n}</button>`)}</div>`}
          <button class="btn" style="margin-left:auto" aria-label=${'More options for ' + name} onClick=${() => this.more(f.id)}>More options</button></div>
        ${(chips.length > 0 || f.id === 'app') && html`<div class="quick">${chips.map(([n, k]) => html`<${Check} on=${!!this.o(k)} onChange=${(v) => this.setO(k, v)}>${n}<//>`)}${f.id === 'app' && html`<${Check} on=${s.force_vr} onChange=${(v) => this.edit((x) => { x.force_vr = v; })}>Always say I'm in VR<//>`}</div>`}</div>`}
    </div>`;
  }
  themes(s) {
    const t = s.theme; const pick = (x) => this.edit((n) => { n.theme = { ...x }; });
    const save = () => { const name = this.state.themeName.trim() || 'My theme'; this.edit((n) => { const x = { ...n.theme, id: 'mine-' + Date.now(), name }; n.my_themes.push(x); n.theme = { ...x }; }); this.setState({ themeName: '' }); };
    const poor = Math.min(ratio(t.text, t.bg), ratio(t.text, t.panel)) < 4.5;
    const card = (x, mine) => html`<div class="thcard" key=${x.id}><button class=${'th' + (t.id === x.id ? ' on' : '')} aria-pressed=${t.id === x.id} onClick=${() => pick(x)}><span class="thlook" aria-hidden="true" style=${'background:' + x.bg}><span class="a"><b style=${'color:' + x.text}>Aa</b><span class="row" style="gap:8px"><i style=${'flex:1;height:5px;background:' + mix(x.panel, x.text, 0.25)}></i><i style=${'width:22px;height:13px;background:' + x.accent}></i></span></span><span style=${'width:36%;background:' + x.panel}></span></span><span class="thname">${x.name}</span></button>${mine && html`<button class="link del" aria-label=${'Delete ' + x.name} onClick=${() => this.edit((n) => { n.my_themes = n.my_themes.filter((z) => z.id !== x.id); if (n.theme.id === x.id) n.theme.id = 'edit'; })}><${Svg} d="M6 6l12 12M18 6L6 18" size=${16} /></button>`}</div>`;
    return html`
      ${s.my_themes.length > 0 && html`<section><h2>Your themes</h2><div class="ths">${s.my_themes.map((x) => card(x, true))}</div></section>`}
      <section>${s.my_themes.length > 0 && html`<h2>Ready-made themes</h2>`}<div class="ths">${THEMES.map((x) => card(x))}</div></section>
      <section><h2>Make your own</h2><div class="cols">${[['Background', 'bg'], ['Side panel', 'panel'], ['Text', 'text'], ['Accent', 'accent']].map(([n, k]) => html`<label class="col"><input type="color" value=${t[k]} onInput=${(e) => { const v = e.target.value; this.edit((x) => { x.theme[k] = v; x.theme.id = 'edit'; }); }} /><span><b>${n}</b><span class="small muted">${t[k]}</span></span></label>`)}</div>
        ${poor && html`<p class="warn" role="status">This text will be hard to read on that background. Try a lighter or darker one.</p>`}
        <div class="row wrap" style="margin-top:16px"><span class="cap">Feature icons</span><div class="seg">${[['Original colors', false], ['Accent color', true]].map(([n, v]) => html`<button aria-pressed=${s.mono_icons === v} onClick=${() => this.edit((x) => { x.mono_icons = v; })}>${n}</button>`)}</div></div>
        <div class="row wrap" style="margin-top:16px"><input type="text" maxlength="24" aria-label="Theme name" placeholder="Name your theme" value=${this.state.themeName} onInput=${(e) => this.setState({ themeName: e.target.value })} onKeyDown=${(e) => e.key === 'Enter' && save()} style="flex:1 1 200px;max-width:320px" /><button class="btn gold" onClick=${save}>Save theme</button></div></section>`;
  }
  why(id, s, l) {
    if (id === 'heart') return l.hr.msg && l.hr.state !== 'connected' ? l.hr.msg : l.hr.state === 'connected' ? 'Connected, waiting for a reading' : 'No device yet. Add one on the Heart rate page';
    if (id === 'world') return l.vrchat ? (l.world ? '' : 'Waiting for VRChat to load a world') : 'VRChat is not open';
    if (id === 'fps' || id === 'battery') return !l.vrInfo ? 'Waiting for SteamVR' : id === 'battery' ? (l.gear ? 'Nothing is low' : 'No batteries found') : 'All good';
    if (id === 'sound') return 'Waiting for a sound';
    if (id === 'music') return l.media.title ? (l.media.playing ? 'Waiting for the next song' : 'Paused') : 'Nothing playing';
    if (id === 'weather') return !s.weather.label ? 'Pick your town in Edit, More options' : l.wx || 'Checking the weather';
    if (id === 'status') return 'No messages yet';
    if (id === 'app') return 'Nothing to show';
    return '';
  }
  extra(id, s, l) {
    if (id === 'music') return html`<div class="row wrap"><span class="soft grow">${l.media.title ? l.media.title + (l.media.artist ? ' by ' + l.media.artist : '') : 'Nothing playing right now'}</span>
      ${[['prev', 'Back'], ['play', l.media.playing ? 'Pause' : 'Play'], ['next', 'Skip']].map(([d, n]) => html`<button class="btn" disabled=${!l.media.title} onClick=${() => send('media', { do: d })}>${n}</button>`)}</div>`;
    if (id === 'lyrics') return html`<p class="soft">${!l.media.title ? 'Nothing playing right now' : l.media.has ? 'Lyrics found for ' + l.media.title : l.media.lyrics || 'No lyrics yet for ' + l.media.title}</p>`;
    if (id === 'app') {
      const rule = (n) => s.apps.find((a) => a.name === n) || { name: n, title: false, private: false, alias: '' };
      const put = (n, k, v) => this.edit((x) => { const a = x.apps.find((y) => y.name === n); if (a) a[k] = v; else x.apps.push({ name: n, title: false, private: false, alias: '', [k]: v }); x.apps = x.apps.filter((y) => y.title || y.private || y.alias); });
      return html`<div><h3 style="font-size:17px">Your apps</h3><p class="muted small" style="margin-bottom:8px">Apps show up here after you open them.</p><table><thead><tr><th>App</th><th>Show title</th><th>Private</th><th>Call it instead</th></tr></thead><tbody>${[...new Set([...l.apps, ...s.apps.map((a) => a.name)])].map((n) => { const a = rule(n); return html`<tr key=${n}><td style="font-weight:600">${n}</td><td><input type="checkbox" aria-label=${'Show title of ' + n} checked=${a.title} onChange=${(e) => put(n, 'title', e.target.checked)} /></td><td><input type="checkbox" aria-label=${n + ' is private'} checked=${a.private} onChange=${(e) => put(n, 'private', e.target.checked)} /></td><td><input type="text" aria-label=${'Call ' + n + ' something else'} value=${a.alias} onChange=${(e) => put(n, 'alias', e.target.value.trim())} style="width:100%" /></td></tr>`; })}</tbody></table></div>`;
    }
    if (id === 'look') return html`<div><h3 style="font-size:17px">Make fancy text</h3><p class="muted small">Type normally, then copy the result into any of your messages.</p><div class="row wrap" style="margin-top:8px"><input class="grow" type="text" aria-label="Your text" value=${this.state.fancy} onInput=${(e) => this.setState({ fancy: e.target.value, copied: false })} style="flex-basis:200px" /><span class="grow" style="font-size:18px;user-select:text;flex-basis:160px">${small(this.state.fancy)}</span><button class="btn light" onClick=${() => { navigator.clipboard.writeText(small(this.state.fancy)).then(() => this.setState({ copied: true })); }}>${this.state.copied ? 'Copied' : 'Copy'}</button></div></div>`;
    if (id === 'sys') return html`<div><${Check} on=${s.start_windows} onChange=${(v) => this.edit((x) => { x.start_windows = v; })}>Start with Windows<//><${Check} on=${s.close_to_tray} onChange=${(v) => this.edit((x) => { x.close_to_tray = v; })}>Close to tray<//>
      <h3 style="font-size:17px;margin-top:12px">Sending to VRChat</h3><p class="muted small">Change these only to send to a Quest or another PC.</p>
      <label class="opt"><span>Address</span><input type="text" value=${s.osc_host} onChange=${(e) => { const v = e.target.value.trim() || '127.0.0.1'; this.edit((x) => { x.osc_host = v; }); }} /></label><label class="opt"><span>Port</span><input type="number" min="1" max="65535" value=${s.osc_port} onChange=${(e) => { const v = parseInt(e.target.value, 10); if (v > 0 && v < 65536) this.edit((x) => { x.osc_port = v; }); }} /></label>
      <button class="btn" style="margin-top:8px" onClick=${() => send('logs')}>Open the settings and log folder</button></div>`;
    if (id === 'weather') {
      const find = () => this.state.town.trim() && send('town', { name: this.state.town.trim() });
      return html`<div style="display:flex;flex-direction:column;gap:10px">
        <div class="soft">${s.weather.label ? 'Showing ' + s.weather.label : 'Type your town, for example Austin, TX. Only the town is looked up.'}</div>
        <div class="row"><input class="grow" type="text" aria-label="Town" placeholder="Town" value=${this.state.town} onInput=${(e) => this.setState({ town: e.target.value })} onKeyDown=${(e) => e.key === 'Enter' && find()} /><button class="btn light" onClick=${find}>Find town</button></div>
        ${l.townMsg && html`<div class="soft">${l.townMsg}</div>`}
        ${l.towns.length > 0 && html`<div class="row wrap">${l.towns.map((t) => html`<button class="btn line" onClick=${() => { this.edit((x) => { Object.assign(x.weather, t); }); send('town_done'); this.setState({ town: '' }); }}>${t.label}</button>`)}</div>`}
      </div>`;
    }
    return null;
  }
  layouts(s, l) {
    const y = s.layout; const lines = ['💬 Come say hi~', '🎵 Night Drive', '🕐 12:49 AM'];
    const pick = (x) => this.edit((n) => { n.layout = { ...x }; });
    const set = (k) => (e) => { const v = e.target.value; this.edit((n) => { n.layout[k] = v; n.layout.id = 'edit'; }); };
    const box = (label, k) => html`<label class="field">${label}<input type="text" maxlength="40" value=${y[k]} onInput=${set(k)} /></label>`;
    const save = () => { const name = this.state.layName.trim() || 'My layout'; this.edit((n) => { const x = { ...n.layout, id: 'mine-' + Date.now(), name }; n.my_layouts.unshift(x); n.layout = { ...x }; }); this.setState({ layName: '' }); };
    const add = (list) => { const a = list.map((x) => x.trim()).filter(Boolean); if (a.length) this.edit((n) => { n.status_icons.push(...a.map((x) => x.slice(0, 16))); }); };
    const card = (x, mine) => html`<div class="laycard" key=${x.id}><button class=${'lay' + (y.id === x.id ? ' on' : '')} aria-pressed=${y.id === x.id} onClick=${() => pick(x)}><span class="laylook">${wrapY(x, lines)}</span><span class="row" style="justify-content:space-between;padding:0 6px"><span style="font-weight:600;overflow-wrap:anywhere">${x.name}</span><span class="small muted" style="flex:none">${costY(x, 3) ? '+' + costY(x, 3) + ' letters' : 'No extra'}</span></span></button>${mine && html`<button class="mini ghost" aria-label=${'Delete ' + x.name} onClick=${() => this.edit((n) => { n.my_layouts = n.my_layouts.filter((z) => z.id !== x.id); if (n.layout.id === x.id) n.layout.id = 'edit'; })}>Delete</button>`}</div>`;
    return html`
      ${s.my_layouts.length > 0 && html`<section><h2>Your layouts</h2><div class="lays">${s.my_layouts.map((x) => card(x, true))}</div></section>`}
      <section><h2>${s.my_layouts.length ? 'Ready-made layouts' : 'Pick a layout'}</h2><div class="lays">${LAYS.map((x) => card(x))}</div></section>
      <section class="optcard"><h2 style="margin-bottom:0">Make it yours</h2><p class="muted" style="margin:2px 0 14px">Change anything here, then save it as your own layout. Type or paste any symbol you like.</p>
        <div class="fields">${box('Line on top', 'top')}${box('Line at the bottom', 'bot')}${box('Before each line', 'l')}${box('After each line', 'r')}</div>
        <${Boxes} t=${[y.top, y.bot, y.l, y.r]} />
        <${Check} on=${this.o('give')} onChange=${(v) => this.setO('give', v)}>If the layout still can't fit, drop parts of it before any feature<//>
        <div class="row wrap" style="margin-top:6px"><input class="grow" type="text" maxlength="30" aria-label="Layout name" placeholder="Name your layout" value=${this.state.layName} onInput=${(e) => this.setState({ layName: e.target.value })} onKeyDown=${(e) => e.key === 'Enter' && save()} style="flex-basis:200px" /><button class="btn light" onClick=${save}>Save as my layout</button></div></section>
      <section class="optcard"><h2 style="margin-bottom:0">Icons for your status</h2><p class="muted" style="margin:2px 0 12px">Each one takes a turn, with a new one every time your message changes. Click one to remove it.</p>
        <div class="row wrap" style="gap:8px">${s.status_icons.map((x, i) => html`<button key=${i + x} class="icon" aria-label=${'Remove ' + x} style=${i === l.icon ? 'box-shadow:inset 0 0 0 2px var(--accent)' : ''} onClick=${() => this.edit((n) => { n.status_icons.splice(i, 1); })}><span style="font-size:22px">${x}</span><${Svg} d="M5 5l14 14M19 5L5 19" size=${14} color="var(--dim)" w=${3} /></button>`)}${!s.status_icons.length && html`<span class="soft">No icon in front of your status.</span>`}</div><${Boxes} t=${[...s.status_icons, this.state.newIcon]} />
        <div class="row wrap" style="margin-top:12px"><input type="text" aria-label="New icon" placeholder="Paste an icon" value=${this.state.newIcon} onInput=${(e) => this.setState({ newIcon: e.target.value })} onKeyDown=${(e) => { if (e.key === 'Enter') { add(this.state.newIcon.split(/[\s,]+/)); this.setState({ newIcon: '' }); } }} style="width:180px" /><button class="btn" onClick=${() => { add(this.state.newIcon.split(/[\s,]+/)); this.setState({ newIcon: '' }); }}>Add icon</button></div>
        <div class="row wrap" style="gap:6px;margin-top:12px">${PICKS.map((x) => html`<button class="pick" aria-label=${'Add ' + x} onClick=${() => add([x])}>${x}</button>`)}</div></section>
      <section class="optcard"><h2 style="margin-bottom:0">Icons for everything else</h2><p class="muted" style="margin:2px 0 12px">Leave one empty for no icon.</p><div class="fields">${ICONS.map(([id, k]) => html`<label class="row" key=${k} style="gap:12px"><${Art} id=${id} size=${28} /><span class="grow" style="font-weight:600">${F[id][0]}</span><input type="text" maxlength="12" value=${this.o(k)} onInput=${(e) => this.setO(k, e.target.value)} style="width:76px;text-align:center;font-size:18px" /></label>`)}</div><${Boxes} t=${ICONS.map((x) => this.o(x[1]) || '')} /></section>`;
  }
  options(s, l) {
    const { sec } = this.state;
    const cur = this.schema.find((x) => x.id === sec) || this.schema[0];
    const groups = [...new Set(this.schema.map((x) => x.group))];
    const name = (id) => (F[id] ? id : 'sys');
    const lines = (cur.id === 'look' ? [] : cur.feats).filter((f) => l.notes[f]).map((f) => l.notes[f]);
    const own = !['heart', 'status'].includes(cur.id) && !cur.soon && cur.id !== 'lyrics' ? cur.feats : [];
    const item = (i) => {
      const v = this.o(i.k);
      if (i.t === 'check') return html`<${Check} key=${i.k} on=${v} onChange=${(x) => this.setO(i.k, x)}>${i.label}<//>`;
      return html`<label class="opt" key=${i.k}><span>${i.label}</span>${i.t === 'text' ? html`<input type="text" placeholder=${i.ph} value=${v} onInput=${(e) => this.setO(i.k, e.target.value)} />`
        : i.t === 'num' ? html`<input type="number" min=${i.min} max=${i.max} value=${v} onChange=${(e) => { const x = parseInt(e.target.value, 10); if (x >= i.min && x <= i.max) this.setO(i.k, x); else e.target.value = v; }} />`
        : html`<select value=${v} onChange=${(e) => this.setO(i.k, e.target.value)}>${i.opts.map((x) => html`<option value=${x} selected=${x === v}>${x}</option>`)}</select>`}</label>`;
    };
    const reset = () => this.edit((x) => { cur.groups.forEach((g) => g.items.forEach((i) => { delete x.opts[i.k]; })); own.forEach((id) => { const f = x.features.find((y) => y.id === id); if (f) f.tpl = ''; }); });
    const extra = this.extra(cur.id, s, l);
    return html`<div class="optpage">
      <nav class="optnav" aria-label="Option sections">${groups.map((g) => html`<div><div class="optgroup">${g}</div>${this.schema.filter((x) => x.group === g).map((x) => html`<button class=${x.id === cur.id ? 'on' : ''} title=${x.name} aria-current=${x.id === cur.id ? 'true' : 'false'} onClick=${() => this.setState({ sec: x.id })}><${Art} id=${name(x.id)} size=${24} /><span>${x.name}</span></button>`)}</div>`)}</nav>
      <div class="optbody" key=${cur.id}>
        <div class="row"><${Art} id=${name(cur.id)} size=${36} /><h2 class="grow" style="margin:0;font-size:26px">${cur.name}</h2>${cur.groups.length > 0 && html`<button class="btn line" onClick=${reset}>Reset these</button>`}</div>
        ${cur.soon ? html`<div class="panel soft">${cur.name} is coming in a later version.</div>` : html`
        ${lines.length > 0 ? html`<div class="sample" >${lines.map((x) => html`<div class="row"><span class="grow" style="white-space:pre-wrap;overflow-wrap:anywhere">${x}</span><span class="small muted">${x.length} of 144</span></div>`)}</div>` : cur.feats.length > 0 && html`<div class="sample soft" style="font-size:15px">${this.why(cur.feats[0], s, l) || 'Nothing to show right now'}</div>`}
        ${cur.groups.map((g) => html`<section class="optcard" key=${g.name}><h3>${g.name}</h3>${g.help && html`<p class="muted small">${g.help}</p>`}${g.items.map(item)}</section>`)}
        ${extra && html`<section class="optcard">${extra}</section>`}
        ${own.map((id) => { const f = s.features.find((x) => x.id === id); return html`<section class="optcard" key=${'own' + id}><h3>Write your own line${own.length > 1 ? ' for ' + F[id][0] : ''}</h3><p class="muted small">Leave empty to use the choices above.</p>
          <input type="text" aria-label="Your own line" value=${f.tpl} onInput=${(e) => { const v = e.target.value; this.feat(id, (y) => { y.tpl = v; }, true); }} style="width:100%;margin:8px 0" /><div class="row wrap" style="gap:8px">${F[id][4].map((k) => html`<button class="btn line" onClick=${() => this.feat(id, (y) => { y.tpl = (y.tpl + ' {' + k + '}').trim(); }, true)}>Add ${k}</button>`)}</div></section>`; })}`}
      </div></div>`;
  }
  heart(s, l) {
    const h = l.hr; const c = s.heart; const t = this.state.test;
    const set = (k) => (e) => { const v = e.target.value; this.edit((x) => { x.heart[k] = v; }); };
    const num = (k) => (e) => { const v = parseInt(e.target.value, 10); if (v > 0 && v < 250) this.edit((x) => { x.heart[k] = v; }); };
    const lv = (b) => (b < c.low ? 'rest' : b > c.high ? 'high' : 'act');
    const dev = DEVICES.find((d) => d.id === c.kind) || DEVICES[0];
    const max = Math.max(150, h.max + 10); const lo = Math.min(50, (h.min || 60) - 10);
    let path = ''; let pen = false;
    h.graph.forEach((v, i) => { if (!v) { pen = false; return; } path += (pen ? 'L' : 'M') + ((i / 119) * 600).toFixed(1) + ' ' + (125 - ((v - lo) / (max - lo)) * 120).toFixed(1); if (!pen) path += 'h0.1'; pen = true; });
    const busy = h.state === 'connecting' || h.state === 'scanning';
    const likely = h.found.filter((f) => f.hr); const others = h.found.filter((f) => !f.hr);
    const level = (id, name, rule, k, n) => html`<div class=${'level' + ((h.bpm ? lv(h.bpm) : lv(t)) === id ? ' on' : '')}><span style="width:72px;font-weight:600">${name}</span><span class="soft row" style="width:160px;gap:8px">${rule}${n && html`<input type="number" aria-label=${name + ' limit'} value=${c[n]} onChange=${num(n)} style="width:78px" />`}</span><input class="grow" type="text" aria-label=${name + ' text'} value=${c[k]} onInput=${set(k)} style="flex-basis:200px" /></div>`;
    return html`
      <section class="panel row wrap" style="gap:20px 36px">
        <div><div class="big">${h.bpm || '--'}</div><div style="font-size:17px;margin-top:6px">${h.bpm ? 'bpm, ' + { rest: 'resting', act: 'active', high: 'high' }[lv(h.bpm)] : 'No reading yet'}</div></div>
        <div style="flex:1 1 280px;min-width:0"><svg viewBox="0 0 600 130" preserveAspectRatio="none" role="img" aria-label="Heart rate over the last 10 minutes" style="display:block;width:100%;height:130px"><path d="M0 129H600" stroke="var(--line)" stroke-width="1" vector-effect="non-scaling-stroke" />${path && html`<path d=${path} fill="none" stroke="var(--heart)" stroke-width="3" vector-effect="non-scaling-stroke" stroke-linejoin="round" stroke-linecap="round" />`}</svg><div class="row small muted" style="justify-content:space-between"><span>10 minutes ago</span><span>Now</span></div></div>
        <dl style="margin:0;display:grid;grid-template-columns:auto auto;gap:8px 18px;font-size:16px">${[['Average', h.avg], ['Lowest', h.min], ['Highest', h.max], h.battery ? ['Battery', h.battery + '%'] : null].filter(Boolean).map(([n, v]) => html`<dt class="muted">${n}</dt><dd style="margin:0;font-weight:600">${v || '--'}</dd>`)}</dl>
      </section>
      <section><h2>Your device</h2><p class="muted" style="margin:-6px 0 12px">Heart rate is still being tested, so some devices may not connect yet.</p>
        <div class="devs">${DEVICES.map((d) => html`<button class=${'dev' + (c.kind === d.id ? ' on' : '')} aria-pressed=${c.kind === d.id} onClick=${() => this.edit((x) => { x.heart.kind = d.id; })}><${Svg} d=${d.icon} size=${44} color="var(--heart)" w=${1.5} />${d.name}</button>`)}</div>
        <div class="panel" style="margin-top:10px;display:flex;flex-direction:column;gap:14px">
          <div class="row wrap" style="gap:14px 24px"><div style="flex:1 1 320px;min-width:0"><h3 style="font-size:17px;margin-bottom:6px">Connect ${dev.name}</h3><ol style="margin:0;padding-left:20px;color:var(--dim)">${dev.steps.map((p) => html`<li style="padding:2px 0">${p}</li>`)}</ol></div>
          <div class="row">${h.state === 'scanning' ? html`<button class="btn" onClick=${() => send('stop_scan')}>Stop searching</button>` : html`<button class="btn pink" disabled=${h.state === 'connecting'} onClick=${() => send('scan')}>${c.address ? 'Find another device' : 'Find my device'}</button>`}${(c.address || h.state === 'connected') && !busy && html`<button class="btn line" onClick=${() => send('forget')}>Disconnect</button>`}</div></div>
          ${h.state !== 'off' && html`<div role="status" style=${`font-weight:600;color:${h.state === 'connected' ? 'var(--good)' : h.state === 'error' || h.state === 'lost' ? 'var(--bad)' : 'var(--ink)'}`}>${h.state === 'scanning' ? (h.found.length ? 'Pick your device' : 'Searching. Keep it close to this PC') : h.state === 'connected' ? 'Connected to ' + h.msg : h.msg}</div>`}
          ${h.state === 'scanning' && html`<div class="row wrap">${likely.map((f) => html`<button key=${f.address} class="btn pink" onClick=${() => send('connect', f)}>${f.name || 'Heart rate sensor'}</button>`)}</div>
            ${likely.length === 0 && others.length > 0 && html`<p class="soft">None of these are sharing heart rate yet. Follow the steps above, and it will move to the top when it is ready.</p>`}
            ${others.length > 0 && html`<div class="row wrap">${others.slice(0, 10).map((f) => html`<button key=${f.address} class="btn line" onClick=${() => send('connect', f)}>${f.name}</button>`)}</div>`}`}
        </div>
      </section>
      <section><h2 style="margin-bottom:4px">What your chatbox says</h2><p class="muted" style="margin-bottom:12px">{bpm} becomes your heart rate. The slider only tries it out here and is not sent to VRChat.</p>
        <label class="row wrap" style="gap:8px 14px;margin-bottom:14px"><span style="font-weight:600">Try ${t} bpm</span><input type="range" min="50" max="180" value=${t} onInput=${(e) => this.setState({ test: +e.target.value })} /><span style="min-width:170px;font-weight:600">${{ rest: c.t_rest, act: c.t_act, high: c.t_high }[lv(t)].replaceAll('{bpm}', t)}</span></label>
        ${level('rest', 'Resting', 'Below', 't_rest', 'low')}${level('act', 'Active', 'In between', 't_act')}${level('high', 'High', 'Above', 't_high', 'high')}
      </section>
      <section class="row wrap"><span class="soft grow">Arrows, averages, sensor fixes and more are on the Options page.</span><button class="btn" onClick=${() => this.setState({ tab: 'options', sec: 'heart' })}>Heart rate options</button></section>`;
  }
  status(s, l) {
    const say = () => { const t = this.state.draft.trim(); if (t) { send('say', { text: t }); this.setState({ draft: '' }); } };
    let idx = -1;
    return html`
      <section><h2>Say something now</h2><div class="row"><input class="grow" type="text" maxlength="144" aria-label="Message to say now" placeholder="Shows instead of your features for 30 seconds" value=${this.state.draft} onInput=${(e) => this.setState({ draft: e.target.value })} onKeyDown=${(e) => e.key === 'Enter' && say()} /><button class="btn light" onClick=${say}>Say it</button>${l.say && html`<button class="btn" onClick=${() => send('say', { text: '' })}>Clear</button>`}</div></section>
      ${s.status.sets.map((set, i) => {
        const live = !s.status.active || s.status.active === set.name;
        return html`<section key=${i}><div class="row" style="margin-bottom:10px"><input type="text" aria-label="Set name" value=${set.name} style="font-weight:600;width:220px" onChange=${(e) => { const v = e.target.value.trim(); if (!v || s.status.sets.some((x, j) => j !== i && x.name === v)) { this.setState({}); e.target.value = set.name; return; } this.edit((x) => { if (x.status.active === set.name) x.status.active = v; x.status.sets[i].name = v; }); }} /><span class="muted grow">${live ? 'In use' : 'Not in use. Pick it in the panel on the right'}</span>${s.status.sets.length > 1 && html`<button class="btn line" onClick=${() => this.edit((x) => { if (x.status.active === set.name) x.status.active = ''; x.status.sets.splice(i, 1); })}>Delete set</button>`}</div>
          ${set.messages.map((m, j) => { const at = live && m.trim() ? ++idx : -1; return html`<div class="row" key=${j} style="gap:8px;margin-bottom:8px"><input class="grow" type="text" maxlength="144" aria-label="Message" value=${m} style=${at >= 0 && at === l.cur ? 'box-shadow:inset 0 0 0 2px var(--accent)' : ''} onInput=${(e) => { const v = e.target.value; this.edit((x) => { x.status.sets[i].messages[j] = v; }); }} /><button class="btn" disabled=${at < 0} onClick=${() => send('show', { i: at })}>Show now</button><button class="btn line" onClick=${() => this.edit((x) => { x.status.sets[i].messages.splice(j, 1); })}>Delete</button></div>`; })}
          <button class="btn light" onClick=${() => this.edit((x) => { x.status.sets[i].messages.push(''); })}>Add message</button></section>`;
      })}
      <section class="row wrap"><button class="btn" onClick=${() => this.edit((x) => { let n = x.status.sets.length + 1; while (x.status.sets.some((y) => y.name === 'Set ' + n)) n++; x.status.sets.push({ name: 'Set ' + n, messages: [''] }); })}>Add a set</button><label class="row">Switch message every <input type="number" min="2" value=${s.status.every} style="width:80px" onChange=${(e) => { const v = parseInt(e.target.value, 10); if (v >= 2) this.edit((x) => { x.status.every = v; }); }} /> seconds</label></section>
      <section><h2>Away messages</h2>${s.away.messages.map((m, j) => html`<div class="row" key=${j} style="gap:8px;margin-bottom:8px"><input class="grow" type="text" maxlength="144" aria-label="Away message" value=${m} onInput=${(e) => { const v = e.target.value; this.edit((x) => { if (x.away.msg === m) x.away.msg = v; x.away.messages[j] = v; }); }} />${s.away.messages.length > 1 && html`<button class="btn line" onClick=${() => this.edit((x) => { x.away.messages.splice(j, 1); if (x.away.msg === m) x.away.msg = x.away.messages[0]; })}>Delete</button>`}</div>`)}
        <div class="row wrap"><button class="btn light" onClick=${() => this.edit((x) => { x.away.messages.push('AFK'); })}>Add away message</button><button class="btn" onClick=${() => this.setState({ tab: 'options', sec: 'away' })}>Away options</button></div></section>`;
  }
  side(s, l) {
    const nl = s.sep === '\n'; const n = s.status.sets.filter((x) => !s.status.active || x.name === s.status.active).reduce((a, x) => a + x.messages.filter((m) => m.trim()).length, 0);
    const where = !s.sending ? 'Paused' : !l.vrchat ? 'VRChat is not open' : l.vr ? 'Running in VR' : 'Running on desktop';
    const say = () => { const t = this.state.draft.trim(); if (l.say) send('say', { text: '' }); else if (t) { send('say', { text: t }); this.setState({ draft: '' }); } };
    const auto = l.awayAuto ? 'Away until you move' : l.away ? 'You are away' : !this.o('a_on') || (l.vr && !this.o('a_vr')) ? 'Auto away is off' + (l.vr && this.o('a_on') ? ' in VR' : '') : 'On its own after ' + (this.o('a_sec') >= 120 ? Math.round(this.o('a_sec') / 60) + ' min' : this.o('a_sec') + 's');
    return html`<aside class="side" aria-label="Chatbox and quick controls">
      <div class="row"><div class="grow"><strong>Send to VRChat</strong><div class="small" style=${`color:var(--${s.sending && l.vrchat ? 'good' : 'dim'})`}>${where}</div></div><${Switch} on=${s.sending} label="Send to VRChat" onClick=${() => this.edit((x) => { x.sending = !x.sending; })} /></div>
      ${l.other && s.sending && html`<div class="warn small">MagicChatbox is open too. Close it, or the two will keep replacing each other’s text.</div>`}
      <div class="bubble" style=${s.sending ? '' : 'opacity:.5'}><div>${l.parts.length ? l.parts.map((p, i) => html`<span style=${nl || p.id === 'top' || p.id === 'bot' ? 'display:block' : ''}>${p.text}</span>${!nl && p.id !== 'top' && i < l.parts.length - 1 && l.parts[i + 1].id !== 'bot' && html`<span style="opacity:.6">${s.sep}</span>`}`) : html`<span style="opacity:.75">Turn on a feature to fill your chatbox</span>`}</div></div>
      <div><div class="meter" role="img" aria-label=${l.count + ' of 144 characters'}>${l.parts.map((p) => html`<span style=${`flex:none;width:${(p.n / 144) * 100}%;background:${tint(p.id)}`}></span>`)}</div>
        <div class="row small muted" style="margin-top:8px"><span class="grow">${l.away ? 'Showing your away message' : l.say ? 'Showing your message' : l.dropped.length ? 'Left out: ' + l.dropped.map((d) => F[d][0]).join(', ') : 'Everything fits'}</span><span>${l.count} / 144</span></div></div>
      <div class="row" style="gap:8px"><input class="grow" type="text" maxlength="144" aria-label="Say something in VRChat" placeholder="Say something" value=${this.state.draft} onInput=${(e) => this.setState({ draft: e.target.value })} onKeyDown=${(e) => e.key === 'Enter' && !l.say && say()} /><button class="btn light" onClick=${say}>${l.say ? 'Clear' : 'Send'}</button></div>
      <hr />
      <section><div class="row"><div class="grow"><strong>Status set</strong><div class="small muted">${n === 1 ? '1 message' : n + ' messages'}${n > 1 ? (s.status.cycle ? ', every ' + s.status.every + 's' : ', staying on one') : ''}</div></div><${Switch} on=${s.status.cycle} label="Change messages by itself" onClick=${() => this.edit((x) => { x.status.cycle = !x.status.cycle; })} /></div>
        <select aria-label="Status set" value=${s.status.active} onChange=${(e) => { const v = e.target.value; this.edit((x) => { x.status.active = v; }); }}><option value="" selected=${!s.status.active}>Every set</option>${s.status.sets.map((x) => html`<option value=${x.name} selected=${s.status.active === x.name}>${x.name}</option>`)}</select></section>
      <section><div class="row"><div class="grow"><strong>Away</strong><div class="small muted">${auto}</div></div><button class=${'btn' + (l.away ? ' gold' : '')} disabled=${l.awayAuto} onClick=${() => send('away', { on: !l.away })}>${l.away ? 'I’m back' : 'Go AFK'}</button></div>
        <select aria-label="Away message" value=${s.away.msg} onChange=${(e) => { const v = e.target.value; this.edit((x) => { x.away.msg = v; }); }}>${s.away.messages.map((m) => html`<option value=${m} selected=${m === s.away.msg}>${m}</option>`)}</select></section>
      <div class="two"><button class=${'btn' + (this.state.reorder ? ' gold' : '')} aria-pressed=${this.state.reorder} onClick=${() => this.setState({ reorder: !this.state.reorder, tab: 'blocks', open: '' })}><${Svg} d=${ICON.net} size=${18} w=${1.8} />${this.state.reorder ? 'Done' : 'Reorder'}</button><button class="btn" onClick=${() => send('mic')}><${Svg} d=${ICON.voice} size=${18} w=${1.8} />Toggle mic</button></div>
      <hr />
      <div class="ends"><${Check} on=${this.o('z_vr')} onChange=${(v) => this.setO('z_vr', v)}>Start with SteamVR<//><${Check} on=${s.close_to_tray} onChange=${(v) => this.edit((x) => { x.close_to_tray = v; })}>Close to tray<//></div>
      <div class="row small muted" style="margin-top:auto"><span class="grow">Version ${l.version}</span><button class="link" style="color:var(--ink)" onClick=${() => send('logs')}>Open log</button></div>
    </aside>`;
  }
}
render(html`<${App} />`, document.getElementById('app'));
