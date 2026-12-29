const { render, Component } = window.htmPreact;
// Streamer mode swaps names and places for dots in everything that is drawn. What people type and what gets sent stays as it is.
let MASK = null; const SPOTS = new WeakMap();
const spots = (st) => { let tag = false, q = ''; return st.map((x) => { for (const c of x) { if (q) { if (c === q) q = ''; } else if (tag && (c === '"' || c === "'")) q = c; else if (c === '<') tag = true; else if (c === '>') tag = false; } return !tag || /\stitle=["']?[^"'=]*$/.test(x); }); };
const html = (st, ...v) => { if (MASK) { let t = SPOTS.get(st); if (!t) SPOTS.set(st, (t = spots(st))); const m = (x) => (typeof x === 'string' ? MASK(x) : x); v = v.map((x, i) => (!t[i] ? x : Array.isArray(x) ? x.map(m) : m(x))); } return window.htmPreact.html(st, ...v); };
const ICON = {
  status: 'M4 5h16v11H10l-5 4v-4H4z', heart: 'M12 20S4 15 4 9a4 4 0 0 1 8-1.5A4 4 0 0 1 20 9c0 6-8 11-8 11z',
  music: 'M9 18V5l11-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM20 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z', pc: 'M7 7h10v10H7zM9 3v4M15 3v4M9 17v4M15 17v4M3 9h4M3 15h4M17 9h4M17 15h4',
  time: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 7v5l3 3', app: 'M3 5h18v14H3zM3 9h18', world: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM3 12h18M12 3c4 5 4 13 0 18M12 3c-4 5-4 13 0 18',
  lyrics: 'M4 5h16M4 10h10M4 15h13M4 20h7', battery: 'M3 8h15v8H3zM21 11v2M6 11v2M10 11v2', fps: 'M4 18a9 9 0 1 1 16 0M12 14l4-5', weather: 'M7 18a4 4 0 0 1 0-8 5 5 0 0 1 10 0 4 4 0 0 1 0 8z',
  net: 'M8 20V5M4 9l4-4 4 4M16 4v15M12 15l4 4 4-4', sound: 'M4 10v4h4l5 4V6L8 10zM17 9a4 4 0 0 1 0 6', voice: 'M12 15a3 3 0 0 0 3-3V6a3 3 0 0 0-6 0v6a3 3 0 0 0 3 3zM6 11a6 6 0 0 0 12 0M12 17v4',
  tiktok: 'M7 3h10v18H7zM11 9v5l4-2.5z'
};
const C = 'M12 22a10 10 0 1 0 0-20 10 10 0 0 0 0 20z';
const ART = {
  status: ['M4 4h16a1 1 0 0 1 1 1v11a1 1 0 0 1-1 1h-8l-5 4v-4H4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z', 'M7 8.5h10M7 12.5h6'],
  heart: ['M12 21S3 15 3 8.500A4.700 4.700 0 0 1 12 6.500a4.700 4.700 0 0 1 9 2C21 15 12 21 12 21z', 'M6 12h3l1.500-3 3 6 1.500-3h3'],
  app: ['M3 4h18v14H3z', 'M3 8h18M9 21.500h6M12 18v3M7 11.500h4v3H7z'], music: ['M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0zM21 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0z', 'M9 18V5l12-2v13M9 9l12-2'],
  spotify: [C, 'M7.500 10.500v3M10.500 7.500v9M13.500 9.500v5M16.500 8.500v7'],
  pc: ['M6 6h12v12H6z', 'M9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4M10 10h4v4h-4z'],
  time: [C, 'M12 7v5l3.500 2'], weather: ['M7 17a4 4 0 0 1 0-8 5 5 0 0 1 10 0 4 4 0 0 1 0 8z', 'M8 20v1.500M12 20v2M16 20v1.500M18.500 4l1-1M20.500 7.500H22'],
  dabs: ['M9 21h6M8 21c-1.500-2-2-4-1.500-6.500L8.500 8h7l2 6.500c.5 2.500 0 4.500-1.500 6.500', 'M10 8V4.500h4V8M7 14h10'],
  world: [C, 'M12 12l4.500-5M12 17a5 5 0 1 1 1.500-9.800M8 14.500h.01M15.500 15.500h.01'], fps: ['M3 9h18v9h-5l-2-2h-4l-2 2H3z', 'M5 6a9 9 0 0 1 14 0M12 6.500l2.500-3M7.500 12.500h2M14.500 12.500h2'],
  battery: ['M2 7h17v10H2z', 'M22 10.500v3M5.500 10v4M9 10v4M12.500 10v4'], net: ['M7.500 3L13 9.500h-3.300V18H5.300V9.500H2z', 'M17 21l-4-5h2.500V8h3v8H21z'],
  tiktok: ['M7 2h10a1 1 0 0 1 1 1v18a1 1 0 0 1-1 1H7a1 1 0 0 1-1-1V3a1 1 0 0 1 1-1z', 'M10.500 8v6l5-3zM10.500 19h3'],
  sound: ['M3 9h4l6-5v16l-6-5H3z', 'M16.500 8.500a5 5 0 0 1 0 7M19.500 5.500a9 9 0 0 1 0 13'], voice: ['M12 15a3.500 3.500 0 0 0 3.500-3.500v-5a3.500 3.500 0 0 0-7 0v5A3.500 3.500 0 0 0 12 15z', 'M5 11a7 7 0 0 0 14 0M12 18v4M8.500 22h7']
};
// Outlines shared by devices of the same shape.
const SHAPE = {
  band: 'M9 3h6v18H9zM9 9h6M9 15h6M12 11v2', round: 'M12 18a6 6 0 1 0 0-12 6 6 0 0 0 0 12zM9 6l1-4h4l1 4M9 18l1 4h4l1-4M12 9v3l2 1', square: 'M6 8a2 2 0 0 1 2-2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2zM9 6l1-4h4l1 4M9 18l1 4h4l1-4M20 10v3',
  strapband: 'M7 8h10v8H7zM9 8V3h6v5M9 16v5h6v-5M10 12h4', chest: 'M2 10h6M16 10h6M2 14h6M16 14h6M8 8h8v8H8zM12 11v2', arm: 'M12 16a4 4 0 1 0 0-8 4 4 0 0 0 0 8zM4 6q8-5 16 0M4 18q8 5 16 0M4 6v12M20 6v12', any: 'M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18zM12 8v8M8 12h8'
};
const D = (group, id, name, shape, models, steps, words = '') => ({ group, id, name, icon: SHAPE[shape], models, steps, words });
const FIND = (n) => `Press Find my device and pick your ${n}.`;
const DEVICES = [
  D('Bands', 'whoop', 'Whoop', 'strapband', '', ['In the Whoop app, open Device Settings.', 'Turn on Heart Rate Broadcast.', FIND('Whoop')]),
  D('Bands', 'fitbit', 'Fitbit Air', 'band', '', ['In the Google Health app, open Connections, then Fitbit Air.', 'Turn on Share heart rate.', FIND('Fitbit')], 'google'),
  D('Bands', 'charge6', 'Fitbit Charge 6', 'band', '', ['Swipe down on the band and tap HR on equipment.', FIND('Charge 6'), 'Tap Share on the band when it asks.'], 'google'),
  D('Bands', 'helio', 'Amazfit Helio', 'strapband', 'Helio Strap and Helio Strap Pro', ['In the Zepp app, open Device, then your Helio Strap.', 'Open Health Monitoring and turn on Heart Rate Push.', FIND('Helio')], 'zepp'),
  D('Bands', 'xiaomi', 'Xiaomi Band', 'band', 'Smart Band 10 series', ['On the band, open Settings and look for heart rate broadcast.', 'Turn it on.', FIND('band')], 'mi redmi'),
  D('Bands', 'huaweiband', 'Huawei Band', 'band', 'Models with HR Data Broadcasts in Settings', ['On the band, open Settings, then HR Data Broadcasts.', 'Turn it on.', FIND('band')]),
  D('Watches', 'apple', 'Apple Watch', 'square', 'With a free app on your iPhone and watch', ['Install a free heart rate broadcast app, such as HeartCast, on your iPhone and watch.', 'Press Start on the watch.', FIND('iPhone')], 'iphone'),
  D('Watches', 'pixel', 'Pixel Watch', 'round', 'Pixel Watch 2 and newer', ['Swipe down on the watch and tap Connected Fitness.', FIND('Pixel Watch'), 'Tap Connect on the watch when it asks.'], 'google'),
  D('Watches', 'galaxy', 'Galaxy Watch', 'round', 'Galaxy Watch 4 and newer', ['On the watch, install Heart for Bluetooth from the Play Store.', 'Open it and leave it running.', FIND('watch')], 'samsung'),
  D('Watches', 'wear', 'Other Wear OS', 'round', 'OnePlus, TicWatch, Fossil and others', ['On the watch, install Heart for Bluetooth from the Play Store.', 'Open it and leave it running.', FIND('watch')], 'android oppo mobvoi'),
  D('Watches', 'garmin', 'Garmin', 'round', 'Forerunner 245 and newer, Fenix 6 and newer, Venu 2 and newer, Vivoactive 4 and 5, Epix, Enduro and more', ['Hold the menu button and open Settings, then Wrist Heart Rate.', 'Pick Broadcast Heart Rate and press Start.', FIND('Garmin')], 'marq tactix'),
  D('Watches', 'coros', 'COROS', 'round', '', ['Turn off Bluetooth on your phone first. The watch can only talk to one device at a time.', 'Hold the Back button and pick Broadcast HR.', FIND('COROS')], 'pace apex vertix'),
  D('Watches', 'polar', 'Polar watch', 'round', 'Vantage, Grit X, Pacer, Ignite and others', ['Open Start training, pick a sport and open its Settings.', 'Pick Share HR with other devices, then Heart rate visible to all.', FIND('Polar')]),
  D('Watches', 'suunto', 'Suunto', 'round', 'Race, Race S, Race 2 and Vertical 2, with the latest update', ['Update the watch in the Suunto app.', 'Start an activity with heart rate broadcast on.', FIND('Suunto')]),
  D('Watches', 'amazfit', 'Amazfit watch', 'square', 'Watches on Zepp OS 3 or newer', ['On the watch or in the Zepp app, turn on Heart Rate Push.', 'Some models only share during a workout, so start one if nothing shows up.', FIND('Amazfit')], 'zepp bip gtr gts balance t-rex cheetah'),
  D('Watches', 'huawei', 'Huawei Watch', 'round', 'Models with HR Data Broadcasts in Settings', ['On the watch, open Settings, then HR Data Broadcasts.', 'Turn it on.', FIND('watch')], 'gt fit'),
  D('Straps and armbands', 'strap', 'Chest strap', 'chest', 'Polar H9 and H10, Garmin HRM, Wahoo TICKR, Coospo, Magene, Decathlon and most others', ['Put the strap on so it wakes up.', 'Close any phone app that is using it.', FIND('strap')], 'bluetooth'),
  D('Straps and armbands', 'arm', 'Armband', 'arm', 'Polar Verity Sense, Scosche Rhythm, Coospo and most others', ['Put the armband on and turn it on.', 'Close any phone app that is using it.', FIND('armband')], 'bluetooth optical'),
  D('Anything else', 'other', 'Not listed', 'any', 'Any device that uses the standard Bluetooth heart rate signal', ['Look for a setting called heart rate broadcast, push or share, and turn it on.', FIND('device')], 'generic')
];
// Asked about often, but they can't send a live heart rate.
const CANT = [['fitbit flex 2 alta ace one zip', 'Fitbit Flex, Flex 2 and Alta have no heart rate sensor.'], ['fitbit versa sense inspire luxe charge 5 4 3 2', 'Fitbit Versa, Sense, Inspire, Luxe and older Charge bands measure heart rate but don’t share it live.'], ['samsung galaxy fit', 'Galaxy Fit bands don’t share heart rate live and can’t run apps.'], ['oura ultrahuman ringconn smart ring', 'Smart rings don’t share heart rate live.']];
const F = {
  status: ['Personal status', '#c9b8ff', '#f5ce6e', 'Your own messages, rotating on a timer, with an away mode.'],
  heart: ['Heart rate', '#ff94b8', '#f3f1ea', 'Your live pulse from a watch, band or strap. Free, no subscription.'],
  app: ['Window activity', '#86c8f7', '#ff9f88', 'What you have open right now. Apps you mark private never show.', ['mode', 'app']],
  music: ['Media player', '#ff9f88', '#c9b8ff', 'Shows what is playing on this PC, including Spotify and YouTube. No sign-in.', ['song', 'artist', 'album', 'time', 'lyric'], [['Lyrics', 'l_on'], ['Album', 'm_alb'], ['Shuffle', 'm_shuf'], ['Repeat', 'm_rep'], ['Only on change', 'm_brief']]],
  spotify: ['Spotify', '#7fd99a', '#f3f1ea', 'The song playing in Spotify. No sign-in.', ['song', 'artist', 'album', 'time', 'time left', 'progress bar', 'percent', 'shuffle', 'repeat', 'lyric', 'favorite', 'liked', 'explicit', 'volume', 'device', 'up next'], [['Lyrics', 'sp_ly'], ['Album', 'sp_alb'], ['Shuffle', 'sp_shuf'], ['Repeat', 'sp_rep']]],
  pc: ['PC stats', '#7ab8ff', '#8bddb5', 'How hard your CPU, graphics card and memory are working.', ['cpu', 'gpu', 'gpu temp', 'vram', 'ram'], [['CPU', 'p_cpu'], ['GPU', 'p_gpu'], ['VRAM', 'p_vram'], ['RAM', 'p_ram']]],
  time: ['Time', '#f5ce6e', '#ff9f88', 'Your local time, with your time zone if you want it.', ['time', 'zone'], [['Zone', 't_z']]],
  weather: ['Weather', '#7fdfe0', '#f5ce6e', 'Temperature and sky for the town you type in.', ['temp', 'feels like', 'icon', 'sky', 'wind', 'humidity']],
  world: ['VRChat radar', '#8bddb5', '#ff94b8', 'The world you are in, how full it is, and who joins or leaves.', ['world', 'people', 'room size', 'type', 'region', 'room', 'names', 'last joined', 'last left', 'last event']],
  fps: ['VR performance', '#f2b56b', '#86c8f7', 'Frame rate and dropped frames, straight from SteamVR.', ['fps', 'dropped']],
  battery: ['VR gear battery', '#b7e36f', '#f3f1ea', 'Charge left in your headset, controllers and trackers.', ['headset', 'left', 'right', 'waist']],
  net: ['Network', '#a9b8ff', '#ff94b8', 'Your download and upload speed, live.', ['down', 'up']],
  tiktok: ['TikTok', '#f7a8cf', '#7fdfe0', 'Your viewers, gifts and new followers while you are live.', ['viewers', 'likes', 'new follower', 'gift'], [['Viewers', 'tt_v'], ['Likes', 'tt_l'], ['Gifts', 'tt_g'], ['Followers', 'tt_f']]],
  dabs: ['Dab counter', '#ff9f88', '#c9b8ff', 'How many dabs you had today, counted by your Peak Pro.', []],
  sound: ['Soundpad', '#ff9d9d', '#f5ce6e', 'The last sound clip you played.', ['sound']],
  voice: ['Voicemod', '#8fd9c4', '#c9b8ff', 'The voice you are using, plus your sounds one click away.']
};
// Ready-made themes. Every other shade is worked out from these four colors.
const THEMES = [
  ['graphite', 'Graphite', '#17181b', '#1d1e22', '#ededf0', '#c9b8ff'], ['black', 'Blackout', '#000000', '#0e0e10', '#f5f5f7', '#f5f5f7'], ['midnight', 'Midnight', '#1a2133', '#212a40', '#f3f1ea', '#f5ce6e'],
  ['ember', 'Ember', '#1a1311', '#241a17', '#f7ece6', '#ff8a5c'], ['sakura', 'Sakura', '#1d151a', '#281d24', '#f8ebf1', '#ff94b8'],
  ['ocean', 'Ocean', '#0f1a20', '#15242c', '#e6f2f5', '#6fd3e3'], ['grape', 'Grape', '#181326', '#211a34', '#efeaf9', '#a98bff'], ['cherry', 'Cherry', '#190f12', '#24161a', '#f8eaec', '#ff5f6d'],
  ['day', 'Daylight', '#f4f5f7', '#ffffff', '#15171c', '#3d5afe'], ['rose', 'Rose', '#fbf1f4', '#ffffff', '#2b1620', '#c2255c'], ['mint', 'Mint', '#eff7f3', '#ffffff', '#10241c', '#0b7a55'],
  ['forest', 'Forest', '#101a14', '#17241c', '#e8f3ec', '#7fd08a'], ['dusk', 'Dusk', '#1b1626', '#261f35', '#f4eef8', '#ffa06b'], ['slate', 'Slate', '#1b2127', '#232b33', '#e9eef2', '#8fb8de'], ['cocoa', 'Cocoa', '#1c1613', '#28201b', '#f5ece4', '#e0b080'], ['toxic', 'Toxic', '#10130c', '#191e12', '#eef5e2', '#b6f03c'],
  ['arcade', 'Arcade', '#0c0b1e', '#15132c', '#ecebff', '#ff5ad1'], ['ice', 'Ice', '#0e1722', '#152130', '#e8f3fc', '#a5dcff'], ['lilac', 'Lilac', '#f5f2fb', '#ffffff', '#1f1733', '#6b3fd1'], ['sand', 'Sand', '#f7f2e8', '#fffdf8', '#2a2113', '#8f5a0a'], ['sky', 'Sky', '#eef5fb', '#ffffff', '#12212e', '#0a6bb5']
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
const skin = document.head.appendChild(document.createElement('style'));
const dress = (s) => {
  const key = JSON.stringify([s.theme, s.mono_icons]); if (key === look.key) return;
  // Every color goes in at once, so no half of an old theme can stay behind.
  const light = lum(s.theme.bg) > 0.35; skin.textContent = `:root{color-scheme:${light ? 'light' : 'dark'};${Object.entries(paint(s.theme)).map(([k, v]) => `--${k}:${v}`).join(';')}}`;
  Object.assign(look, { key, mono: s.mono_icons, accent: s.theme.accent, text: light ? '#ffffff' : s.theme.text });
};
const tint = (id) => (look.mono ? look.accent : F[id] ? F[id][1] : look.accent);
// The people who tried Phoenix VR first. The tab shows after seven clicks on the logo.
const FLAME = 'M12 3c3.500 3 5.500 6 5.500 9.500a5.500 5.500 0 0 1-11 0C6.500 10.500 7.500 9 9 7.500c.3 1.700 1 2.700 2 3.200C10.700 8 11 5.500 12 3z';
const CREW = [['swag1500', 'Early tester'], ['magicman', 'Early tester'], ['Wraith', 'Early tester'], ['glitchedking', 'Early tester'], ['drew710', 'Early tester'], ['MRWEED', 'Early tester'], ['Valkoz', 'Early tester'], ['Ｐｒｏｐｈｅｔ', 'Early tester'], ['ᵖᵘˡˢᵒᶦᵈ ⁵⁹', 'Early tester'], ['Akari/Robby', 'Early tester'], ['FertileFupa', 'Early tester'], ['k9paws', 'Early tester']];
const mmss = (n) => Math.floor(n / 60) + ':' + String(Math.round(n) % 60).padStart(2, '0');
// Colors and lights for the Puffco page.
const RG = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16));
const hexOf = (a) => '#' + a.map((v) => Math.round(Math.max(0, Math.min(255, v))).toString(16).padStart(2, '0')).join('');
const hsv = (h) => { const [r, g, b] = RG(h).map((v) => v / 255); const m = Math.max(r, g, b); const d = m - Math.min(r, g, b); let a = d ? (m === r ? ((g - b) / d) % 6 : m === g ? (b - r) / d + 2 : (r - g) / d + 4) * 60 : 0; if (a < 0) a += 360; return [a, m ? d / m : 0, m]; };
const unhsv = (h, s, v) => { const f = (n) => { const k = (n + h / 60) % 6; return 255 * (v - v * s * Math.max(0, Math.min(k, 4 - k, 1))); }; return hexOf([f(5), f(3), f(1)]); };
const lin = (v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }; const unlin = (v) => 255 * (v <= 0.0031308 ? 12.92 * v : 1.055 * Math.max(0, v) ** (1 / 2.4) - 0.055);
const lab = (h) => { const [r, g, b] = RG(h).map(lin); const l = Math.cbrt(0.4122 * r + 0.5363 * g + 0.0514 * b), m = Math.cbrt(0.2119 * r + 0.6807 * g + 0.1074 * b), s = Math.cbrt(0.0883 * r + 0.2817 * g + 0.63 * b); return [0.2105 * l + 0.7936 * m - 0.0041 * s, 1.978 * l - 2.4286 * m + 0.4506 * s, 0.0259 * l + 0.7828 * m - 0.8087 * s]; };
const unlab = ([L, a, b]) => { const l = (L + 0.3963 * a + 0.2158 * b) ** 3, m = (L - 0.1056 * a - 0.0639 * b) ** 3, s = (L - 0.0895 * a - 1.2915 * b) ** 3; return hexOf([4.0767 * l - 3.3077 * m + 0.231 * s, -1.2684 * l + 2.6098 * m - 0.3413 * s, -0.0042 * l - 0.7034 * m + 1.7076 * s].map(unlin)); };
const EACH0 = () => Array(20).fill(0); const HEX = /^#[0-9a-f]{6}$/i; const lim = (v, a, b, d) => (Number.isFinite(+v) && v !== null && v !== '' ? Math.min(b, Math.max(a, +v)) : d);
const DISCO = [15360, 18773, 1707, 5120, 8533, 11947, 15360, 10240, 10240, 5120, 2844, 1138, 853, 19627, 19342, 17636, 0, 0, 0, 0]; const FILL = [20480, 20480, 20480, 20480, 20480, 20480, 15930, 9100, 11835, 15930, 0, 0, 6825, 6825, 0, 0, 20480, 20480, 20480, 20480];
const SPLIT = (n) => { const k = n <= 2 ? 25600 : n <= 4 ? 46080 : 66560; const c = Math.max(2, n) * 20480; const a = k - 12800; const b = k - 7680; return [0, 0, 0, 0, 0, 0, 7680, k, 15360, 7680, a, a, b, b, a, a, 15360, 15360, 15360, 15360].map((v) => (v / c) * 100); };
const ONE = [0, 0, 0, 0, 0, 0, 65536, 0, 0, 65536, 0, 0, 65536, 65536, 0, 0, 65536, 65536, 65536, 0];
const STYLES = ['Steady', 'Fade', 'Breathe', 'Spin', 'Disco', 'Split', 'Fill', 'Lava lamp', 'Confetti', 'Your own']; const PART = ['Lava lamp', 'Confetti'];
const MOVES = [['Flow', 1], ['Breathe', 5], ['Rise', 6], ['Circle', 7], ['Slow circle', 21]];
// Sets a light up the way that animation normally looks. Everything can be changed after that.
const dress2 = (g, style) => {
  const n = Math.max(1, g.stops.length); g.style = style; g.back = false; g.each = EACH0(); g.anim = 1; g.hold = 0; g.speed = 40;
  if (['Fade', 'Breathe', 'Spin'].includes(style)) g.hold = 30; if (style === 'Breathe') g.anim = 5; if (style === 'Spin') { g.anim = 7; g.speed = 64; }
  if (style === 'Disco') g.each = DISCO.map((v) => (v / 20480) * 100); if (style === 'Split') g.each = SPLIT(n); if (style === 'Fill') g.each = FILL.map((v) => (v / 20480 / n) * 100);
  if (style === 'Lava lamp') Object.assign(g, { pace: 50, few: 2, many: 4, short: 4, long: 8, often: 0.5, glow: 67, soft: 3 }); if (style === 'Confetti') Object.assign(g, { pace: 50, few: 6, many: 10, short: 2, long: 4, often: 5, glow: 50, soft: 3 });
  g.rest = Math.round(g.speed / 4); g.pull = Math.min(255, g.speed * 2); return g;
};
const evenly = (cs) => cs.map((c, i) => ({ c, at: i / cs.length }));
const fresh = (cs, style, name) => dress2({ name: name || '', stops: evenly(cs), bright: 255, inhale: false, pace: 50, few: 2, many: 4, short: 4, long: 8, often: 0.5, glow: 67, soft: 3 }, style);
// Whatever arrives from a code or a file is checked piece by piece.
const tidy = (o) => { try { return checked(o); } catch { return null; } };
const checked = (o) => {
  if (!o || !Array.isArray(o.stops)) return null; const stops = o.stops.filter((q) => q && typeof q.c === 'string' && HEX.test(q.c)).slice(0, 32).map((q) => ({ c: q.c.toLowerCase(), at: lim(q.at, 0, 0.995, 0) })); if (!stops.length) return null;
  const g = { name: String(o.name || '').slice(0, 30), style: STYLES.includes(o.style) ? o.style : 'Your own', stops, hold: lim(o.hold, 0, 100, 0), speed: lim(o.speed, 0, 255, 40), rest: lim(o.rest, 0, 255, 10), pull: lim(o.pull, 0, 255, 80), bright: lim(o.bright, 0, 255, 255), anim: MOVES.some((m) => m[1] === o.anim) ? o.anim : 1, back: !!o.back, inhale: !!o.inhale, each: EACH0().map((_, i) => lim((o.each || [])[i], 0, 100, 0)),
    pace: lim(o.pace, 0, 100, 50), few: lim(o.few, 1, 12, 2), many: lim(o.many, 1, 16, 4), short: lim(o.short, 1, 16, 4), long: lim(o.long, 1, 24, 8), often: lim(o.often, 0.1, 10, 1), glow: lim(o.glow, 0, 100, 50), soft: lim(o.soft, 0.5, 6, 3) };
  if (typeof o.raw === 'string' && /^([0-9a-f]{2}){1,4096}$/.test(o.raw)) g.raw = o.raw; return g;
};
// The color steps the Peak plays in a loop. Five for each color is what its own lights use, and 32 is the most it has room for.
const table = (g) => {
  if (g.style === 'Steady') return [g.stops[0].c]; let st = [...g.stops].sort((a, b) => a.at - b.at); if (PART.includes(g.style)) return st.map((q) => q.c); if (st.length === 1) st = evenly([st[0].c, '#000000']);
  const n = st.length; const even = st.every((q, i) => Math.abs(q.at - i / n) < 0.002); const N = n > 30 ? n : even ? (n <= 6 ? n * 5 : Math.floor(30 / n) * n) : 30; if (even && N === n) return st.map((q) => q.c); const h = Math.min(0.999, g.hold / 100); const L = st.map((q) => lab(q.c));
  return Array.from({ length: N }, (_, i) => { const p = i / N; let j = st.findIndex((q) => q.at > p + 1e-6); if (j < 0) j = 0; const k = (j + n - 1) % n; const w = (st[j].at - st[k].at + 1) % 1 || 1; let q = ((p - st[k].at + 1) % 1) / w; if (q > 0.9999) q = 0; q = q <= h / 2 ? 0 : q >= 1 - h / 2 ? 1 : (q - h / 2) / (1 - h); q = q * q * (3 - 2 * q); return q === 0 ? st[k].c : q === 1 ? st[j].c : unlab(L[k].map((v, m) => v + (L[j][m] - v) * q)); });
};
const lampOf = (g) => {
  if (g.raw) return { raw: g.raw }; let tb = table(g);
  if (PART.includes(g.style)) { const lava = g.style === 'Lava lamp'; const sp = ((g.pace / 100) * 0.9 + 0.1) ** 2 * (lava ? 4 : 20); return { kind: 'particles', lava, table: tb, speed: sp, rest: sp * (lava ? 0.5 : 0.25), pull: sp * (lava ? 3 : 2), inhale: g.inhale, few: g.few, many: Math.max(g.few, g.many), short: g.short, long: Math.max(g.short, g.long), often: g.often, glow: g.glow / 100, soft: g.soft }; }
  if (g.style === 'Steady') return { kind: 'steps', table: tb, offset: ONE, speed: 64, rest: 16, pull: 128, bright: g.bright, anim: 1, num: 0, den: 1, inhale: false };
  if (g.back) tb = [...tb].reverse(); const round = [7, 21].includes(g.anim); const loop = tb.length * 4096;
  return { kind: 'steps', table: tb, offset: g.each.map((v) => Math.round((((g.back ? 100 - v : v) % 100) / 100) * loop)), speed: g.speed, rest: g.rest, pull: g.pull, bright: g.bright, anim: g.anim, num: round ? 1 : 0, den: round ? Math.max(1, g.stops.length) : g.speed ? 0 : 1, inhale: g.inhale };
};
// Opens a light that came from the Peak. Until something is changed, saving it puts back the exact copy.
const fromPeak = (li, name) => {
  if (!li) return null; const m = li.made; const style = li.style === 'Custom' ? 'Your own' : li.style; const cs = style === 'Your own' && m && m.table.length ? m.table : li.colors.length ? li.colors : ['#ffffff'];
  const g = fresh(cs.slice(0, 32), style, name); if (m) { const n = (v, d) => (v === null || v === undefined ? d : v);
    if (m.kind === 'particles') { const k = m.lava ? 4 : 20; Object.assign(g, { pace: Math.round(lim(((Math.sqrt(n(m.speed, 1) / k) - 0.1) / 0.9) * 100, 0, 100, 50)), few: n(m.few, 2), many: n(m.many, 4), short: n(m.short, 4), long: n(m.long, 8), often: n(m.often, 1), glow: Math.round(n(m.glow, 0.5) * 100), soft: n(m.soft, 3) }); }
    else if (style !== 'Steady') Object.assign(g, { speed: n(m.speed, 40), rest: n(m.rest, 10), pull: n(m.pull, 80), anim: MOVES.some((q) => q[1] === m.anim) ? m.anim : 1, each: EACH0().map((_, i) => (((m.offset || [])[i] || 0) / (m.table.length * 4096)) * 100 % 100) }); g.bright = n(m.bright, 255); g.inhale = !!m.inhale; }
  g.raw = li.raw; return tidy(g);
};
const codeOf = (g) => { const { raw, ...o } = g; return 'PHX1-' + btoa(unescape(encodeURIComponent(JSON.stringify(raw && g.unread ? g : o)))); };
const fromCode = (t) => { try { const q = t.trim().replace(/\s/g, ''); if (!q.startsWith('PHX1-') || q.length > 20000) return null; const g = tidy(JSON.parse(decodeURIComponent(escape(atob(q.slice(5)))))); if (g) delete g.raw; return g; } catch (e) { return null; } };
const LOOKS = [['Phoenix', ['#ff2a00', '#ff7a00', '#ffc400', '#ff3d6e'], 'Lava lamp'], ['Northern lights', ['#12e2a3', '#00b4ff', '#5b3bff', '#c03bff'], 'Split'], ['Deep sea', ['#0040ff', '#00b4ff', '#00ffd0'], 'Fade'], ['Grape soda', ['#7a1fff', '#ff5ad1'], 'Disco'], ['Toxic', ['#8fff00', '#00c46a'], 'Spin'], ['Cherry', ['#ff1744'], 'Breathe'], ['Ice', ['#d9f6ff', '#4aa8ff'], 'Fill'], ['Party', ['#ff0055', '#ffd000', '#00e0ff', '#7b2bff'], 'Confetti']];
// In the headset only the big one in the light editor moves, about 24 to 30 times a second, so VRChat keeps its power.
class Glow extends Component {
  componentDidMount() { this.t = 0; this.last = 0; this.draw(); const go = (now) => { if (!this.props.run || (window.INVR && !(QUEST && this.props.big && !document.hidden))) { this.w = setTimeout(() => { this.f = requestAnimationFrame(go); }, 500); return; } if (QUEST) this.w = setTimeout(() => { this.f = requestAnimationFrame(go); }, 30); else { this.f = requestAnimationFrame(go); if (now - this.last < (this.props.big ? 13 : 33)) return; } const d = Math.min(0.1, (now - this.last) / 1000); this.last = now; const g = this.props.g; const p = PART.includes(g.style); this.now = this.now === undefined ? 0 : this.now + ((this.props.pull ? 1 : 0) - this.now) * (1 - Math.exp(-d * 3.9)); const v = p ? (g.pace / 100) * (g.inhale ? 0.5 + this.now * 2 : 1) * 24 : g.inhale ? g.rest + (g.pull - g.rest) * this.now : g.speed; this.t += d * v / 4; this.draw(); }; this.f = requestAnimationFrame(go); }
  componentWillUnmount() { cancelAnimationFrame(this.f); clearTimeout(this.w); }
  componentDidUpdate() { this.draw(); }
  draw() {
    const c = this.base; const g = this.props.g; const { flat, n = 20 } = this.props; const W = (c.clientWidth || 200) * 2; if (c.width !== W) c.width = W; const H = c.height; const k = c.getContext('2d'); k.clearRect(0, 0, W, H); if (this.g !== g) { this.g = g; this.s = table(g); } const s = this.s; const N = s.length; const w = W / n; const p = PART.includes(g.style);
    for (let i = 0; i < n; i++) {
      let a = 1; let at; const e = Math.floor((i * 20) / n); if (flat) at = (i / n) * N; else if (g.style === 'Steady') at = 0; else if (p) { const q = Math.sin(i * 1.7 + this.t * 0.23) + Math.sin(i * 0.6 - this.t * 0.17 + 2); at = ((q + 2) / 4) * N * 0.999; a = g.style === 'Confetti' ? (Math.sin(i * 7.3 + this.t * 0.9) > 0.1 ? 1 : g.glow / 100) : 0.55 + 0.45 * Math.sin(i * 0.8 + this.t * 0.13) * (1 - g.glow / 200); }
      else { at = (g.back ? N * 1e4 - this.t : this.t) + (g.each[e] / 100) * N; if (g.anim === 7 || g.anim === 21) at += (i / n) * N; if (g.anim === 6) at += (i / n) * N * 0.5; if (g.anim === 5 && this.props.run) a = 0.12 + 0.88 * (0.5 - 0.5 * Math.cos((this.t / 5) * Math.PI)); if (g.anim === 21) at -= this.t * 0.6; }
      k.fillStyle = s[((Math.floor(at) % N) + N) % N]; a *= 0.12 + 0.88 * (g.bright / 255); if (flat) { k.fillRect(Math.floor(i * w), 0, Math.ceil(w) + 1, H); continue; }
      const r = Math.min(w * 0.34, H * 0.3); const x = (i + 0.5) * w; k.globalAlpha = a * 0.16; for (const m of [2.3, 1.8, 1.4]) { k.beginPath(); k.arc(x, H / 2, r * m, 0, 7); k.fill(); } k.globalAlpha = a; k.beginPath(); k.arc(x, H / 2, r, 0, 7); k.fill(); k.globalAlpha = 1;
    }
  }
  render({ h, flat, label }) { return html`<canvas height=${h * 2} role="img" aria-label=${label || 'Light preview'} style=${`width:100%;height:${h}px;display:block;${flat ? 'border-radius:6px' : ''}`}></canvas>`; }
}
const drag = (fn) => (e) => { const el = e.currentTarget; const go = (q) => { const r = el.getBoundingClientRect(); fn(Math.min(1, Math.max(0, (q.clientX - r.left) / r.width)), Math.min(1, Math.max(0, (q.clientY - r.top) / r.height))); }; e.preventDefault(); go(e); const up = () => { removeEventListener('pointermove', go); removeEventListener('pointerup', up); }; addEventListener('pointermove', go); addEventListener('pointerup', up); };
const HOT = [['afk', 'Go AFK', 'Press again to come back'], ['mic', 'Toggle mic', 'Mutes and unmutes you in VRChat'], ['next', 'Next status', 'Skips to your next status message'], ['send', 'Chatbox on or off', 'Stops sending to VRChat, or starts again'], ['play', 'Play or pause', 'Whatever is playing on your PC'], ['skip', 'Skip song', 'Goes to the next song'], ['fav', 'Favorite song', 'Adds or removes a heart on the song in Spotify'], ['look', 'Next look', 'Goes to the next look for your chatbox'], ['clear', 'Clear', 'Takes away what you sent, and ends AFK'], ['body_next', 'Next pose', 'Full body: goes to the next pose'], ['body_back', 'Pose before', 'Full body: goes one pose back'], ['body_auto', 'Automatic pose', 'Full body: finds out by itself again'], ['body_lock', 'Lock my body', 'Full body: hips and legs stay where they are'], ['body_bed', 'In or out of bed', 'Full body: your bed is the floor']];
// The names of keys, the same ones the program knows. Windows and the browser use the same numbers for them.
const KEYS = { 32: 'Space', 33: 'Page up', 34: 'Page down', 35: 'End', 36: 'Home', 37: 'Left', 38: 'Up', 39: 'Right', 40: 'Down', 45: 'Insert', 46: 'Delete', 19: 'Pause', 145: 'Scroll lock', 106: 'Num *', 107: 'Num +', 109: 'Num -', 110: 'Num .', 111: 'Num /', 186: ';', 187: '=', 188: ',', 189: '-', 190: '.', 191: '/', 192: '`', 219: '[', 220: '\\', 221: ']', 222: "'" };
const keyName = (k) => ((k >= 65 && k <= 90) || (k >= 48 && k <= 57) ? String.fromCharCode(k) : k >= 96 && k <= 105 ? 'Num ' + (k - 96) : k >= 112 && k <= 135 ? 'F' + (k - 111) : KEYS[k]);
const VRONLY = ['fps', 'battery'];
const SECTION = { fps: 'gear', battery: 'gear' };
const LATER = { voice: 4 };
const SCENES = [
  ['hang', 'Hanging out', ['status', 'heart', 'app', 'music', 'pc', 'time']],
  ['dance', 'Dancing', ['heart', 'music', 'battery']],
  ['chill', 'Just chatting', ['status', 'music', 'time']],
  ['heart', 'Just heart rate', ['heart']]
];
// Icons for the option tabs that are not features themselves.
Object.assign(F, { look: ['', '#f5ce6e', '#c9b8ff'], away: ['', '#b9a5ff', '#f5ce6e'], lyrics: ['', '#ffb86b', '#ff94b8'], gear: ['', '#f2b56b', '#b7e36f'], sys: ['', '#ff9f88', '#f5ce6e'], hotkeys: ['', '#8fd3ff', '#f5ce6e'] });
Object.assign(ART, {
  hotkeys: ['M4 6h16a1.500 1.500 0 0 1 1.500 1.500v9A1.500 1.500 0 0 1 20 18H4a1.500 1.500 0 0 1-1.500-1.500v-9A1.500 1.500 0 0 1 4 6z', 'M6.500 10h.01M10 10h.01M13.500 10h.01M17 10h.01M8 14.500h8'],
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
const ICONS = [['heart', 'i_heart'], ['app', 'i_app'], ['music', 'm_play'], ['spotify', 'sp_i'], ['pc', 'i_pc'], ['time', 'i_time'], ['weather', 'i_weather'], ['net', 'i_net']];
const SEPS = [['New line', '\n'], ['Bar', ' | '], ['Space', '   ']];
// The headset version has no PC next to it, so anything that needs one is left out.
let QUEST = false;
const NO_PC = ['z_vr', 'g_fps', 'g_drop', 'g_con', 'g_trk', 'l_own', 'l_dir', 'l_dk', 'l_vr', 'm_who'];
const forQuest = (all, s) => all.filter((x) => !x.soon && (!x.feats.length || x.feats.some((f) => s.features.some((y) => y.id === f)))).map((x) => ({ ...x, name: x.id === 'gear' ? 'Headset' : x.name, group: x.group === 'Your PC' ? 'Your headset' : x.group, feats: x.feats.filter((f) => s.features.some((y) => y.id === f)), groups: x.groups.map((g) => ({ ...g, help: g.name === 'VR performance' ? 'Read from the headset by itself. Nothing to set up.' : (g.help || '').replace('this PC', 'this headset'), items: g.items.filter((i) => !NO_PC.includes(i.k)).map((i) => (i.k === 'sp_vol' ? { ...i, label: 'Volume ★' } : i)) })).filter((g) => g.items.length) }));
const wearHeadset = () => {
  if (QUEST) return; QUEST = true;
  document.body.classList.add('hs');
  F.battery[0] = 'Headset battery'; F.battery[3] = 'The charge left in your headset.'; F.battery[4] = ['headset'];
  F.fps = ['Headset performance', F.fps[1], F.fps[2], 'Headset temperature, memory in use, and a warning when it runs hot.', ['temp', 'memory']];
  window.PEAKPIC = 'peakpic/';
  F.spotify[3] = 'The song playing in Spotify. No sign-in.';
  F.music[3] = 'Shows what is playing on this headset, including Spotify.';
  if (window.ipc && window.ipc.copy) Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText: (x) => { window.ipc.copy(x); return Promise.resolve(); } } });
};
const send = (cmd, x) => { const m = JSON.stringify({ cmd, ...x }); if (window.ipc) window.ipc.postMessage(m); };
const Svg = ({ d, size = 20, color = 'currentColor', w = 2 }) => html`<svg aria-hidden="true" width=${size} height=${size} viewBox="0 0 24 24" fill="none" stroke=${color} stroke-width=${w} stroke-linecap="round" stroke-linejoin="round" style="flex:none"><path d=${d} /></svg>`;
const Switch = ({ on, label, onClick, disabled }) => html`<button class="sw" role="switch" aria-checked=${String(!!on)} aria-label=${label} disabled=${disabled} onClick=${onClick}><i><b></b></i></button>`;
const Check = ({ on, onChange, children, disabled }) => html`<label class="check"><span>${children}</span><input type="checkbox" checked=${on} disabled=${disabled} onChange=${(e) => onChange(e.target.checked)} /></label>`;

// Two people changed the same thing: what only one of them changed is kept, and the program wins the rest.
const both = (was, mine, now) => {
  const t = JSON.stringify; const o = (x) => x && typeof x === 'object' && !Array.isArray(x);
  if (t(mine) === t(was)) return now; if (t(now) === t(was)) return mine; if (!o(was) || !o(mine) || !o(now)) return now;
  const r = {}; for (const k of new Set([...Object.keys(now), ...Object.keys(mine)])) { const v = both(was[k], mine[k], now[k]); if (v !== undefined) r[k] = v; } return r;
};

class App extends Component {
  constructor() {
    super(); window.APP = this;
    this.state = { s: null, l: null, tab: 'home', sec: 'look', open: '', reorder: false, themeName: '', draft: '', test: 96, town: '', layName: '', newIcon: '', fancy: 'phoenix squad', copied: false };
    window.phx = (l) => { window.INVR = !!l.vrInfo; // Nothing moves on the PC screen while somebody is in VR.

      const n = { l };
      if (l.quest) wearHeadset();
      if (l.news) { this.news = l.news; delete l.news; }
      // The first thing to show after an update is what changed.
      if (l.update.phase === 'updated' && !this.told) { this.told = true; n.tab = 'updates'; }
      // An older copy can arrive just after a change. It is asked for again instead of undoing that change.
      // When the program changed something itself, what was just typed here is put on top of that.
      if (l.settings) { const [rev, seen] = l.rev || [0, 0]; const busy = this.state.s && Date.now() - (this.edited || 0) < 500; if (busy) { clearTimeout(this.rt); this.rt = setTimeout(() => send('ready'), 600); } if (!busy || rev !== this.rev) n.s = this.take(l.settings, rev, seen); delete l.settings; }
      addonsHide(l, n.s || this.state.s);
      if (l.schema) { this.schema = l.schema.filter((x) => !x.hidden); if (l.quest) this.schema = forQuest(this.schema, n.s || this.state.s); if (!l.quest) this.schema = this.schema.map((x) => ({ ...x, groups: x.groups.map((g) => ({ ...g, items: g.items.filter((i) => !i.q) })) })); if (!l.quest) this.schema.splice(this.schema.findIndex((x) => x.id === 'away') + 1, 0, { id: 'hotkeys', name: 'Hotkeys', group: 'You', groups: [], feats: [] }); this.schema.push(...addonsSections(l.quest)); this.def = {}; l.schema.forEach((x) => x.groups.forEach((g) => g.items.forEach((i) => { this.def[i.k] = i.v; }))); delete l.schema; }
      // A party link was clicked: show what it is about.
      if (l.party && l.party.asked && l.party.asked !== this.asked && !this.state.g) { n.tab = 'peak'; n.ptab = 'party'; } if (l.party && !this.state.g) this.asked = l.party.asked;
      // A lost connection, or anything else that ends a light being shown live, turns that switch off, on whatever page this is.
      const k = l.peak; const lit = !!(k && k.live); if (this.state.live && (!k || k.state !== 'on' || (this.lit && !lit))) { n.live = false; clearTimeout(this.lt); if (k && k.state === 'on') this.act('calm'); } else if (lit && this.lit === undefined) this.act('calm'); /* It was left on when the page was closed. */ if (k) this.lit = lit;
      this.setState(n);
    };
    // The secret tab is only there until the app is closed, also when closing only sends it to the tray.
    window.back = () => { window.SHUT = false; };
    window.shut = () => { window.SHUT = true; this.setState({ found: false, lit: false, tab: this.state.tab === 'crew' ? 'home' : this.state.tab }); };
    send('ready');
  }
  o(k, s = this.state.s) { return s.opts[k] !== undefined ? s.opts[k] : this.def[k]; }
  // The newer areas: x(m) are the choices of one, xl(m) what it is doing now, setX changes only what is named, doX asks it to do something.
  x(m) { return this.state.s.x[m]; }
  xl(m) { return this.state.l.x[m]; }
  // Changes can come faster than the screen is drawn, so each one builds on the last.
  now() { return JSON.parse(JSON.stringify(this.next || this.state.s)); }
  put(s) { this.next = s; this.edited = Date.now(); this.setState({ s }, () => { if (this.next === s) this.next = null; }); }
  setX(m, patch) {
    const s = this.now(); Object.assign(s.x[m], patch); this.put(s); this.wait = this.wait || {}; const w = this.wait[m] = this.wait[m] || { p: {} }; Object.assign(w.p, patch);
    clearTimeout(w.t); w.t = setTimeout(() => this.flushX(m), 120);
  }
  flushX(m) { const w = this.wait && this.wait[m]; if (!w) return; clearTimeout(w.t); delete this.wait[m]; send('x', { m, cfg: w.p }); }
  doX(m, what, more) { this.flushX(m); send('x', { m, do: what, ...more }); }
  setO(k, v) { this.edit((s) => { s.opts[k] = v; }); }
  // Every change goes through here: update the screen, then tell the program.
  edit(fn) {
    const s = this.now();
    fn(s);
    this.put(s);
    this.tell();
  }
  // Each copy says which settings of the program it was made from (rev), and has its own number (n) to know which one arrived last.
  tell() {
    clearTimeout(this.t);
    this.t = setTimeout(() => { this.edited = Date.now(); const s = this.now(); const n = Math.max(Date.now(), (this.num || 0) + 1); this.num = n; this.sent = [...(this.sent || []).slice(-5), { n, s }]; send('settings', { settings: s, rev: this.rev, n }); }, 120);
  }
  // Settings from the program, with the changes made here that it does not know yet.
  take(now, rev, seen) {
    let s = now;
    if (this.state.s) {
      const mine = this.now(); const last = (this.sent || []).find((x) => x.n === seen); s = both(last ? last.s : this.got, mine, now);
      for (const m in this.wait || {}) s.x[m] = { ...s.x[m], ...this.wait[m].p };
      if (JSON.stringify(s) !== JSON.stringify(now)) this.tell();
      // Another chatbox is on: the box somebody was typing in holds something else now.
      if (mine.x.preset.now !== now.x.preset.now && /INPUT|TEXTAREA/.test((document.activeElement || {}).tagName)) document.activeElement.blur();
    }
    this.next = null; this.sent = []; this.got = JSON.parse(JSON.stringify(now)); this.rev = rev; return s;
  }
  feat(id, fn, keep) { this.edit((s) => { fn(s.features.find((f) => f.id === id)); if (!keep) s.scene = ''; }); }
  move(id, d) {
    this.edit((s) => {
      const live = s.features.filter((f) => f.on && (f.id !== 'dabs' || (s.peak && s.peak.on))); const n = live[live.findIndex((f) => f.id === id) + d];
      if (!n) return;
      const a = s.features; const i = a.findIndex((f) => f.id === id); const j = a.indexOf(n); [a[i], a[j]] = [a[j], a[i]];
    });
  }
  render(_, { s, l, tab }) {
    if (!s || !l) return html`<div style="display:grid;place-items:center;height:100%"><img src="logo.png" alt="Phoenix VR is starting" width="80" /></div>`;
    dress(s);
    return html`<${Shell} app=${this} s=${s} l=${l} />`;
  }
  features(s, l) {
    const here = s.features.filter((f) => f.id !== 'dabs' || s.peak.on); const off = here.filter((f) => !f.on && !LATER[f.id]); const live = here.filter((f) => f.on && !LATER[f.id]); const later = s.features.filter((f) => LATER[f.id]);
    return html`
      <section class="feats">${live.map((f) => this.row(f, s, l))}${!live.length && html`<p class="muted">Nothing is on. Turn on a feature below.</p>`}</section>
      ${off.length > 0 && html`<section><h2 class="quiet">Off</h2><div class="offs">${off.map((f) => html`<div class="feat in" key=${f.id}><span style="opacity:.6;display:flex"><${Art} id=${f.id} /></span><span class="grow muted">${F[f.id][0]}</span><button class="link" aria-label=${'Options for ' + F[f.id][0]} onClick=${() => this.more(f.id)}>Options</button><${Switch} on=${false} label=${F[f.id][0]} onClick=${() => this.flip(f.id)} /></div>`)}</div></section>`}
      ${later.length > 0 && html`<section><h2 class="quiet">Coming soon</h2><div class="row wrap muted" style="gap:10px 28px">${later.map((f) => html`<span class="row" key=${f.id}><span style="opacity:.5;display:flex"><${Art} id=${f.id} size=${22} /></span>${F[f.id][0]}</span>`)}</div></section>`}
      <section class="foot"><div class="row wrap"><span class="cap">Quick setups</span><div class="seg">${SCENES.map(([id, name, use]) => html`<button aria-pressed=${s.scene === id} onClick=${() => this.edit((n) => { n.scene = id; n.features.forEach((f) => { f.on = use.includes(f.id) || (f.id === 'spotify' && f.on && use.includes('music')); if (f.on) f.hidden = false; }); })}>${name}</button>`)}</div></div>
        <div class="row wrap"><span class="cap">Between features</span><div class="seg">${SEPS.map(([n, v]) => html`<button aria-pressed=${s.sep === v} onClick=${() => this.edit((x) => { x.sep = v; })}>${n}</button>`)}</div></div></section>`;
  }
  flip(id) { this.feat(id, (y) => { y.on = !y.on; if (y.on) y.hidden = false; }); }
  more(id) { this.setState(id === 'dabs' ? { tab: 'peak', ptab: 'peak' } : id === 'heart' || id === 'status' ? { tab: id } : { tab: 'options', sec: SECTION[id] || id }); }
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
        <div class="row wrap">${QUEST ? '' : VRONLY.includes(f.id) ? html`<span class="muted">Only shows while you are in VR</span>` : html`<div class="seg" role="group" aria-label="When to show it">${where.map(([n, d, v]) => html`<button aria-pressed=${f.desk === d && f.vr === v} onClick=${() => this.feat(f.id, (y) => { y.desk = d; y.vr = v; }, true)}>${n}</button>`)}</div>`}
          <button class="btn" style="margin-left:auto" aria-label=${'More options for ' + name} onClick=${() => this.more(f.id)}>More options</button></div>
        ${(chips.length > 0 || f.id === 'app') && html`<div class="quick">${chips.map(([n, k]) => html`<${Check} on=${!!this.o(k)} onChange=${(v) => this.setO(k, v)}>${n}<//>`)}${f.id === 'app' && html`<${Check} on=${s.force_vr} onChange=${(v) => this.edit((x) => { x.force_vr = v; })}>Always say I'm in VR<//>`}</div>`}</div>`}
    </div>`;
  }
  themes(s) { return addonsThemes(this, s); }
  why(id, s, l) {
    if (id === 'heart') return l.hr.msg && l.hr.state !== 'connected' ? l.hr.msg : l.hr.state === 'connected' ? 'Connected, waiting for a reading' : 'No device yet. Add one on the Heart rate page';
    if (id === 'world' && QUEST && !l.world) return l.lognote === 'access' ? 'Open Friends, Here now, to let it read VRChat’s log' : l.lognote === 'full' ? 'Turn on VRChat’s full log, see Friends, Here now' : 'Waiting for VRChat to load a world';
    if (id === 'world') return l.vrchat ? (l.world ? '' : 'Waiting for VRChat to load a world') : 'VRChat is not open';
    if (id === 'fps' || id === 'battery') return QUEST ? (id === 'battery' ? 'Reading the battery' : l.head && !l.head.hot && (this.o('g_quiet') || l.head.temp || l.head.mem) ? 'All good' : 'Reading your headset') : !l.vrInfo ? 'Waiting for SteamVR' : id === 'battery' ? (l.gear ? 'Nothing is low' : 'No batteries found') : 'All good';
    if (id === 'sound') return 'Waiting for a sound'; if (id === 'dabs') return 'None today';
    if (id === 'tiktok') return { none: 'Open TikFinity on this PC', open: 'Connected, waiting for your live', live: 'Live, waiting for viewers' }[l.tiktok];
    if (id === 'spotify') return this.o('sp_both') === 'Media player only' ? 'Set to show in Media player' : !l.spot.title ? 'Nothing playing in Spotify' : !l.spot.playing ? 'Paused' : this.o('sp_hide') ? 'Hidden for now' : 'Waiting for the next song';
    if (id === 'music' && l.quest && !l.access) return 'Needs music access, see Options';
    if (id === 'music') return l.spot.playing && this.o('sp_both') === 'Spotify only' && s.features.some((f) => f.id === 'spotify' && f.on) ? 'Waiting while Spotify plays' : l.media.title ? (l.media.playing ? 'Waiting for the next song' : 'Paused') : 'Nothing playing';
    if (id === 'weather') return !s.weather.label ? 'Pick your town in Edit, More options' : l.wx || 'Checking the weather';
    if (id === 'status') return 'No messages yet';
    if (id === 'app') return 'Nothing to show';
    return '';
  }
  // Takes the next keys pressed and asks Windows for them.
  pick(id) {
    this.drop && this.drop(true);
    const held = (e) => ['Ctrl', 'Alt', 'Shift'].filter((_, i) => [e.ctrlKey, e.altKey, e.shiftKey][i]);
    const down = (e) => {
      e.preventDefault(); e.stopPropagation();
      if (e.keyCode === 27) return this.drop();
      if ([16, 17, 18, 91, 92, 93, 229].includes(e.keyCode)) return this.setState({ held: held(e) });
      if (e.repeat) return;
      const k = keyName(e.keyCode); this.drop(true); send('key_set', { id, keys: [...held(e), k || 'Unknown'].join(' + ') });
    };
    const up = (e) => { e.preventDefault(); this.setState({ held: held(e) }); };
    const off = () => this.drop();
    const late = setTimeout(off, 15000);
    this.drop = (kept) => { clearTimeout(late); removeEventListener('keydown', down, true); removeEventListener('keyup', up, true); removeEventListener('blur', off); this.drop = null; this.setState({ pick: '', held: [] }); if (!kept) send('key_wait', { on: false }); };
    addEventListener('keydown', down, true); addEventListener('keyup', up, true); addEventListener('blur', off);
    this.setState({ pick: id, held: [] }); send('key_wait', { on: true });
  }
  keys(id, k, l, gone) {
    const name = `${gone ? 'message' : (HOT.find((x) => x[0] === id) || [0, addonsKeyName(this.state.s, id)])[1]}`;
    if (this.state.pick === id) return html`<span class="keys" role="status">${(this.state.held || []).length ? this.state.held.join(' + ') + ' +' : 'Press the keys you want'}</span><button class="btn" onClick=${() => this.drop()}>Cancel</button>`;
    return html`${k ? html`<button class="btn keyb" title="Change this hotkey" aria-label=${`Change the hotkey for ${name}, now ${k}`} onClick=${() => this.pick(id)}>${k}</button>` : html`<button class="btn line" aria-label=${'Set a hotkey for ' + name} onClick=${() => this.pick(id)}>Set hotkey</button>`}${(k || gone) && html`<button class="btn sq line" title="Remove" aria-label=${'Remove the ' + (gone ? 'message' : 'hotkey for ' + name)} onClick=${gone || (() => send('key_set', { id, keys: '' }))}><${Svg} d="M6 6l12 12M18 6L6 18" size=${16} /></button>`}
      ${l.keys.msg && l.keys.at === id ? html`<p class="warn" role="status">${l.keys.msg}</p>` : l.keys.bad.includes(id) && html`<p class="warn" role="status">Another app is using ${k} right now, so it does nothing here.</p>`}`;
  }
  extra(id, s, l) {
    if (id === 'hotkeys') return html`
      <section class="optcard"><h3>Your hotkeys</h3><p class="muted small">They work anywhere, even inside VRChat. Press a hotkey here to change it.</p>
        ${HOT.map(([a, n, h]) => html`<div class="hk" key=${a}><span class="grow"><b>${n}</b><small>${h}</small></span>${this.keys(a, s.keys[a], l)}</div>`)}</section>${addonsKeys(this, s, l)}
      <section class="optcard"><h3>Say your own message</h3><p class="muted small">Shows your words in the chatbox for 30 seconds, instead of your features.</p>
        ${s.says.map((m) => html`<div class="hk" key=${m.id}><input type="text" class="grow" maxlength="144" aria-label="Message" placeholder="Grabbing water, one sec" value=${m.text} onInput=${(e) => { const v = e.target.value; this.edit((x) => { x.says.find((y) => y.id === m.id).text = v; }); }} />${this.keys('say:' + m.id, m.keys, l, () => this.edit((x) => { x.says = x.says.filter((y) => y.id !== m.id); }))}</div>`)}
        <button class="btn light" style="margin-top:14px" onClick=${() => this.edit((x) => { x.says.push({ id: Math.random().toString(36).slice(2, 10), text: '', keys: '' }); })}>Add a message</button></section>`;
    if (id === 'gear' && l.quest && l.head) return html`<div class="pfr">${[['Temperature', l.head.temp || '--'], ['Memory in use', l.head.mem || '--'], ['Heat', l.head.hot ? 'Running hot' : 'Fine']].map(([a, b]) => html`<div><b>${b}</b><small>${a}</small></div>`)}</div>`;
    if (id === 'music' && l.quest && !l.access) return html`<div><h3>Let Phoenix VR see your music</h3><p class="muted small" style="margin:4px 0 12px">Android only shares the song with apps that have notification access. Phoenix VR never reads your notifications.</p><button class="btn gold" onClick=${() => send('music_access')}>Open the setting</button></div>`;
    if (id === 'music') return html`<div class="row wrap"><span class="soft grow">${l.media.title ? l.media.title + (l.media.artist ? ' by ' + l.media.artist : '') : 'Nothing playing right now'}</span>
      ${[['prev', 'Back'], ['play', l.media.playing ? 'Pause' : 'Play'], ['next', 'Skip']].map(([d, n]) => html`<button class="btn" disabled=${!l.media.title} onClick=${() => send('media', { do: d })}>${n}</button>`)}</div>`;
    if (id === 'tiktok') { const on = s.features.find((f) => f.id === 'tiktok').on; return html`<div><h3>Connect your live</h3>
      <div role="status" style=${`margin:4px 0 8px;font-weight:600;color:var(--${on && l.tiktok !== 'none' ? 'good' : 'dim'})`}>${!on ? 'TikTok is off' : { none: 'Looking for TikFinity on this PC', open: 'Connected to TikFinity, waiting for your live', live: 'Connected, you are live' }[l.tiktok]}</div>
      <ol class="muted" style="margin:0 0 12px;padding-left:20px"><li>Get the TikFinity desktop app. It is free, and made by someone else.</li><li>Open it on this PC and connect your TikTok username.</li><li>Go live. Phoenix VR connects by itself.</li></ol>
      <div class="row wrap">${!on && html`<button class="btn gold" onClick=${() => this.flip('tiktok')}>Turn on TikTok</button>`}<button class="btn" onClick=${() => send('tikfinity')}>Get TikFinity</button></div></div>`; }
    if (id === 'spotify') { const p = l.spot; const on = p.state === 'on'; const used = s.features.find((f) => f.id === 'spotify').on; const mm = (x) => Math.floor(x / 60) + ':' + String(Math.floor(x % 60)).padStart(2, '0'); const idle = !p.title; const setup = this.state.setup === undefined ? !!s.spotify_id || p.state === 'error' || p.state === 'opening' : this.state.setup || p.state === 'opening';
      const go = (d) => () => send('spot', { do: d });
      return html`<div>${!used && html`<div class="row wrap" style="margin-bottom:18px"><span class="muted grow">Spotify is off, so its songs show in Media player.</span><button class="btn gold" onClick=${() => this.flip('spotify')}>Turn on Spotify</button></div>`}
      <div class="row wrap"><div class="grow" style="flex-basis:220px"><strong style="font-size:17px">${p.title || 'Nothing playing'}</strong><div class="muted">${idle ? 'Play something in the Spotify app on ' + (l.quest ? 'this headset' : 'this PC') + ' and it shows here. No sign-in needed.' : [p.artist, p.album].filter(Boolean).join(', ')}${this.o('sp_pd') && p.device && !idle ? ', on ' + p.device : ''}</div></div>${!idle && html`<button title=${p.fav ? 'Remove from favorites' : 'Add to favorites'} aria-label="Favorite" class=${'btn sq fav' + (p.fav ? ' on' : '')} aria-pressed=${String(!!p.fav)} onClick=${() => send('fav')}><${Svg} d="M12 20s-7.500-4.700-9-9.200C1.900 7.300 4.200 4.500 7.200 4.500c2 0 3.700 1.100 4.800 2.900 1.100-1.800 2.800-2.900 4.800-2.900 3 0 5.300 2.800 4.200 6.300C19.500 15.300 12 20 12 20z" size=${18} /></button>`}${this.o('sp_pb') && [['prev', 'Back'], ['play', p.playing ? 'Pause' : 'Play'], ['next', 'Skip']].map(([d, n]) => html`<button class="btn" disabled=${idle} onClick=${go(d)}>${n}</button>`)}</div>
      ${this.o('sp_pp') && p.dur > 1 && html`<div class="row small muted" style="margin-top:12px"><span>${mm(p.pos)}</span><div class="grow" style="height:6px;border-radius:3px;background:var(--rail)"><div style=${`width:${Math.min(100, (p.pos / p.dur) * 100)}%;height:6px;border-radius:3px;background:${tint('spotify')}`}></div></div><span>${mm(p.dur)}</span></div>`}
      ${this.o('sp_pv') && p.volume !== null && html`<label class="row" style="margin-top:4px"><span class="muted small">Volume</span><input type="range" min="0" max="100" value=${this.state.vol === undefined ? p.volume : this.state.vol} onInput=${(e) => this.setState({ vol: +e.target.value })} onChange=${(e) => { send('spot_volume', { to: +e.target.value }); setTimeout(() => this.setState({ vol: undefined }), 1500); }} /><span class="small" style="width:40px">${this.state.vol === undefined ? p.volume : this.state.vol}%</span></label>`}
      <h3 style="margin-top:26px">Extra: your real Spotify likes and what plays next</h3>
      ${on ? html`<div class="row"><span class="grow" role="status"><span style="font-weight:600;color:var(--good)">Connected</span>${p.msg && html`<span class="small" style="display:block;color:var(--bad)">${p.msg}</span>`}</span><button class="btn line" onClick=${() => send('spot_off')}>Disconnect</button></div>`
      : !setup ? html`<div class="row wrap"><p class="muted small grow" style="flex-basis:300px">Everything else on this page works without it. This takes a few minutes to set up and needs Spotify Premium.</p><button class="btn" onClick=${() => this.setState({ setup: true })}>Set it up</button></div>` : html`<div class="row wrap"><p class="muted small grow" style="flex-basis:300px">Everything else on this page works without it. Needs Spotify Premium.</p><button class="btn" onClick=${() => this.setState({ setup: false })}>Hide</button></div>
      <ol class="muted" style="margin:10px 0 12px;padding-left:20px;line-height:1.7"><li>Open Spotify's developer page, sign in and make an app. Any name works. If it asks, pick Web API. Spotify only allows one, so if you already have an app, use that.</li><li>Paste this return address in as the redirect URI.</li><li>Copy the Client ID it gives you and paste it below. Never the client secret.</li></ol>
      <div class="opt"><span>Return address</span><span style="flex:none;user-select:text">${p.back}</span><button class="btn" onClick=${() => navigator.clipboard.writeText(p.back).then(() => { this.setState({ backed: true }); setTimeout(() => this.setState({ backed: false }), 1500); })}>${this.state.backed ? 'Copied' : 'Copy'}</button></div>
      <label class="opt"><span>Client ID</span><input type="text" placeholder="Paste it here" value=${s.spotify_id} style="width:300px" onInput=${(e) => { const v = e.target.value.trim(); this.edit((x) => { x.spotify_id = v; }); }} /></label>
      ${p.msg && html`<p role="status" style="margin-top:10px;font-weight:600;color:var(--bad)">${p.msg}</p>`}
      <div class="row wrap" style="margin-top:14px">${p.state === 'opening' ? html`<span class="grow" role="status" style="font-weight:600">Say yes on the Spotify page in your browser</span><button class="btn" onClick=${() => send('spot_off')}>Cancel</button>` : html`<button class="btn gold" disabled=${!s.spotify_id} onClick=${() => { clearTimeout(this.t); send('settings', { settings: this.state.s }); send('spot_connect'); }}>Connect Spotify</button><button class="btn" onClick=${() => send('spot_page')}>Open developer page</button>`}</div>
      <div class="tip"><b>Is Spotify's page stuck loading?</b><ul><li>Open it in a private window or another browser, with your ad blocker off.</li><li>Check that the clock on your PC is right.</li><li>Or make the app on your phone, then paste the Client ID here.</li></ul></div>`}</div>`; }
    if (id === 'lyrics') { const mine = l.spot.playing && s.features.some((f) => f.id === 'spotify' && f.on) ? l.spot : l.media; const n = this.o('l_ms'); const by = (d) => () => this.setO('l_ms', d === 0 ? 0 : Math.max(-10000, Math.min(10000, n + d)));
      return html`<div><p class="soft" style="margin-bottom:14px">${!mine.title ? 'Nothing playing right now' : mine.has ? 'Lyrics found for ' + mine.title : mine.lyrics || 'No lyrics yet for ' + mine.title}</p><h3>Nudge the timing</h3><p class="muted small">Press these while a song plays until the words line up. Plus shows them sooner.</p><div class="row wrap" style="gap:8px;margin-top:8px">${[-500, -100, 0, 100, 500].map((d) => html`<button class="btn" onClick=${by(d)}>${d === 0 ? 'Reset' : (d > 0 ? '+' : '') + d}</button>`)}<span class="muted" role="status" style="margin-left:6px">${n === 0 ? 'In sync' : Math.abs(n) / 1000 + ' seconds ' + (n > 0 ? 'sooner' : 'later')}</span></div></div>`; }
    if (id === 'app') {
      const rule = (n) => s.apps.find((a) => a.name === n) || { name: n, title: false, private: false, alias: '' };
      const put = (n, k, v) => this.edit((x) => { const a = x.apps.find((y) => y.name === n); if (a) a[k] = v; else x.apps.push({ name: n, title: false, private: false, alias: '', [k]: v }); x.apps = x.apps.filter((y) => y.title || y.private || y.alias); });
      return html`<div><h3 style="font-size:17px">Your apps</h3><p class="muted small" style="margin-bottom:8px">Apps show up here after you open them.</p><table><thead><tr><th>App</th><th>Show title</th><th>Private</th><th>Call it instead</th></tr></thead><tbody>${[...new Set([...l.apps, ...s.apps.map((a) => a.name)])].map((n) => { const a = rule(n); return html`<tr key=${n}><td style="font-weight:600">${n}</td><td><input type="checkbox" aria-label=${'Show title of ' + n} checked=${a.title} onChange=${(e) => put(n, 'title', e.target.checked)} /></td><td><input type="checkbox" aria-label=${n + ' is private'} checked=${a.private} onChange=${(e) => put(n, 'private', e.target.checked)} /></td><td><input type="text" aria-label=${'Call ' + n + ' something else'} value=${a.alias} onChange=${(e) => put(n, 'alias', e.target.value.trim())} style="width:100%" /></td></tr>`; })}</tbody></table></div>`;
    }
    if (id === 'look') return html`<div><h3 style="font-size:17px">Make fancy text</h3><p class="muted small">Type normally, then copy the result into any of your messages.</p><div class="row wrap" style="margin-top:8px"><input class="grow" type="text" aria-label="Your text" value=${this.state.fancy} onInput=${(e) => this.setState({ fancy: e.target.value, copied: false })} style="flex-basis:200px" /><span class="grow" style="font-size:18px;user-select:text;flex-basis:160px">${small(this.state.fancy)}</span><button class="btn light" onClick=${() => { navigator.clipboard.writeText(small(this.state.fancy)).then(() => this.setState({ copied: true })); }}>${this.state.copied ? 'Copied' : 'Copy'}</button></div></div>`;
    if (id === 'sys' && l.quest) return html`<div><${Check} on=${s.peak.on} onChange=${(v) => { send('peak_show', { on: v }); this.keep((k) => { k.on = v; }); }}>Show the My Puffco page, for a Peak Pro or New Proxy<//><${Check} on=${!window.ipc || !window.ipc.keeps || window.ipc.keeps()} onChange=${(v) => { window.ipc.keep(v); this.setState({}); }}>Keep running while VRChat is open<//><p class="muted small" style="margin:0 0 12px">This stops Phoenix VR and clears your chatbox.</p><button class="btn line" onClick=${() => send('quit')}>Stop Phoenix VR</button></div>`;
    if (id === 'sys') return html`<div><${Check} on=${s.start_windows} onChange=${(v) => this.edit((x) => { x.start_windows = v; })}>Start with Windows<//><${Check} on=${s.close_to_tray} onChange=${(v) => this.edit((x) => { x.close_to_tray = v; })}>Close to tray<//>${addonsRevive(this)}
      <${Check} on=${s.peak.on} onChange=${(v) => { send('peak_show', { on: v }); this.keep((k) => { k.on = v; }); }}>Show the My Puffco page, for a Peak Pro or New Proxy<//><button class="btn" style="margin-top:8px" onClick=${() => send('logs')}>Open the settings and log folder</button></div>`;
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
  // part: 'lines' for what goes around the text, 'icons' for the icons, nothing for both.
  layouts(s, l, part) {
    const y = s.layout; const lines = ['💬 Come say hi~', '🎵 Night Drive', '🕐 12:49 AM'];
    const pick = (x) => this.edit((n) => { n.layout = { ...x }; });
    const set = (k) => (e) => { const v = e.target.value; this.edit((n) => { n.layout[k] = v; n.layout.id = 'edit'; }); };
    const box = (label, k) => html`<label class="field">${label}<input type="text" maxlength="40" value=${y[k]} onInput=${set(k)} /></label>`;
    const save = () => { const name = this.state.layName.trim() || 'My layout'; this.edit((n) => { const x = { ...n.layout, id: 'mine-' + Date.now(), name }; n.my_layouts.unshift(x); n.layout = { ...x }; }); this.setState({ layName: '' }); };
    const add = (list) => { const a = list.map((x) => x.trim()).filter(Boolean); if (a.length) this.edit((n) => { n.status_icons.push(...a.map((x) => x.slice(0, 16))); }); };
    const card = (x, mine) => html`<div class="laycard" key=${x.id}><button class=${'lay' + (y.id === x.id ? ' on' : '')} aria-pressed=${y.id === x.id} onClick=${() => pick(x)}><span class="laylook">${wrapY(x, lines)}</span><span class="row" style="justify-content:space-between;padding:0 6px"><span style="font-weight:600;overflow-wrap:anywhere">${x.name}</span><span class="small muted" style="flex:none">${costY(x, 3) ? '+' + costY(x, 3) + ' letters' : 'No extra'}</span></span></button>${mine && html`<button class="mini ghost" aria-label=${'Delete ' + x.name} onClick=${() => this.edit((n) => { n.my_layouts = n.my_layouts.filter((z) => z.id !== x.id); if (n.layout.id === x.id) n.layout.id = 'edit'; })}>Delete</button>`}</div>`;
    const lays = () => html`
      ${s.my_layouts.length > 0 && html`<section><h2>Your layouts</h2><div class="lays">${s.my_layouts.map((x) => card(x, true))}</div></section>`}
      <section><h2>${s.my_layouts.length ? 'Ready-made layouts' : 'Pick a layout'}</h2><div class="lays">${LAYS.map((x) => card(x))}</div></section>
      <section class="optcard"><h2 style="margin-bottom:0">Make it yours</h2><p class="muted" style="margin:2px 0 14px">Change anything here, then save it as your own layout. Type or paste any symbol you like.</p>
        <div class="fields">${box('Line on top', 'top')}${box('Line at the bottom', 'bot')}${box('Before each line', 'l')}${box('After each line', 'r')}</div>
        <${Boxes} t=${[y.top, y.bot, y.l, y.r]} />
        <${Check} on=${this.o('give')} onChange=${(v) => this.setO('give', v)}>If the layout still can't fit, drop parts of it before any feature<//>
        <div class="row wrap" style="margin-top:6px"><input class="grow" type="text" maxlength="30" aria-label="Layout name" placeholder="Name your layout" value=${this.state.layName} onInput=${(e) => this.setState({ layName: e.target.value })} onKeyDown=${(e) => e.key === 'Enter' && save()} style="flex-basis:200px" /><button class="btn light" onClick=${save}>Save as my layout</button></div></section>`;
    const icons = () => html`
      <section class="optcard"><h2 style="margin-bottom:0">Icons for your status</h2><p class="muted" style="margin:2px 0 12px">Each one takes a turn, with a new one every time your message changes. Click one to remove it.</p>
        <div class="row wrap" style="gap:8px">${s.status_icons.map((x, i) => html`<button key=${i + x} class="icon" aria-label=${'Remove ' + x} style=${i === l.icon ? 'box-shadow:inset 0 0 0 2px var(--accent)' : ''} onClick=${() => this.edit((n) => { n.status_icons.splice(i, 1); })}><span style="font-size:22px">${x}</span><${Svg} d="M5 5l14 14M19 5L5 19" size=${14} color="var(--dim)" w=${3} /></button>`)}${!s.status_icons.length && html`<span class="soft">No icon in front of your status.</span>`}</div><${Boxes} t=${[...s.status_icons, this.state.newIcon]} />
        <div class="row wrap" style="margin-top:12px"><input type="text" aria-label="New icon" placeholder="Paste an icon" value=${this.state.newIcon} onInput=${(e) => this.setState({ newIcon: e.target.value })} onKeyDown=${(e) => { if (e.key === 'Enter') { add(this.state.newIcon.split(/[\s,]+/)); this.setState({ newIcon: '' }); } }} style="width:180px" /><button class="btn" onClick=${() => { add(this.state.newIcon.split(/[\s,]+/)); this.setState({ newIcon: '' }); }}>Add icon</button></div>
        <div class="row wrap" style="gap:6px;margin-top:12px">${PICKS.map((x) => html`<button class="pick" aria-label=${'Add ' + x} onClick=${() => add([x])}>${x}</button>`)}</div></section>
      <section class="optcard"><h2 style="margin-bottom:0">Icons for everything else</h2><p class="muted" style="margin:2px 0 12px">Leave one empty for no icon.</p><div class="fields">${ICONS.map(([id, k]) => html`<label class="row" key=${k} style="gap:12px"><${Art} id=${id} size=${28} /><span class="grow" style="font-weight:600">${F[id][0]}</span><input type="text" maxlength="12" value=${this.o(k)} onInput=${(e) => this.setO(k, e.target.value)} style="width:76px;text-align:center;font-size:18px" /></label>`)}</div><${Boxes} t=${ICONS.map((x) => this.o(x[1]) || '')} /></section>`;
    return part === 'lines' ? lays() : part === 'icons' ? icons() : html`${lays()}${icons()}`;
  }
  options(s, l, only) {
    const sec = only || this.state.sec;
    const cur = this.schema.find((x) => x.id === sec) || this.schema[0];
    const groups = [...new Set(this.schema.map((x) => x.group))];
    const name = (id) => (F[id] ? id : 'sys');
    const lines = (cur.id === 'look' ? [] : cur.feats).filter((f) => l.notes[f]).map((f) => l.notes[f]);
    const own = !['heart', 'status'].includes(cur.id) && !cur.soon && cur.id !== 'lyrics' ? cur.feats : [];
    const item = (i) => {
      const v = this.o(i.k);
      if (i.t === 'check') return html`<${Check} key=${i.k} on=${v} onChange=${(x) => this.setO(i.k, x)}>${i.label}<//>`;
      return html`<label class="opt" key=${i.k}><span>${i.label}</span>${i.t === 'text' ? html`<input type="text" placeholder=${i.ph} value=${v} style=${i.k === 'sp_pline' ? 'width:360px' : ''} onInput=${(e) => this.setO(i.k, e.target.value)} />${i.k === 'l_dir' && html`<button class="btn" onClick=${(e) => { e.preventDefault(); send('browse_lyrics'); }}>Browse</button>`}`
        : i.t === 'num' ? html`<input type="number" min=${i.min} max=${i.max} value=${v} onChange=${(e) => { const x = parseInt(e.target.value, 10); if (x >= i.min && x <= i.max) this.setO(i.k, x); else e.target.value = v; }} />`
        : html`<select value=${v} onChange=${(e) => this.setO(i.k, e.target.value)}>${i.opts.map((x) => html`<option value=${x} selected=${x === v}>${x}</option>`)}</select>`}</label>`;
    };
    const reset = () => this.edit((x) => { cur.groups.forEach((g) => g.items.forEach((i) => { delete x.opts[i.k]; })); own.forEach((id) => { const f = x.features.find((y) => y.id === id); if (f) f.tpl = ''; }); });
    const extra = this.extra(cur.id, s, l);
    return html`<div class="optpage">
      ${!only && html`<nav class="optnav" aria-label="Option sections">${groups.map((g) => html`<div><div class="optgroup">${g}</div>${this.schema.filter((x) => x.group === g).map((x) => html`<button class=${x.id === cur.id ? 'on' : ''} title=${x.name} aria-current=${x.id === cur.id ? 'true' : 'false'} onClick=${() => this.setState({ sec: x.id })}><${Art} id=${name(x.id)} size=${24} /><span>${x.name}</span></button>`)}</div>`)}</nav>`}
      <div class="optbody" key=${cur.id}>
        <div class="row"><${Art} id=${name(cur.id)} size=${36} /><h2 class="grow" style="margin:0;font-size:26px">${cur.name}</h2>${cur.groups.length > 0 && html`<button class="btn line" onClick=${reset}>Reset these</button>`}</div>
        ${cur.soon ? html`<div class="panel soft">${cur.name} is coming in a later version.</div>` : html`
        ${lines.length > 0 ? html`<div class="sample" >${lines.map((x) => html`<div class="row"><span class="grow" style="white-space:pre-wrap;overflow-wrap:anywhere">${x}</span><span class="small muted">${x.length} of 144</span></div>`)}</div>` : cur.feats.length > 0 && html`<div class="sample soft" style="font-size:15px">${this.why(cur.feats[0], s, l) || 'Nothing to show right now'}</div>`}
        ${cur.own ? cur.own(this, s, l) : cur.id === 'hotkeys' ? extra : (extra && ['tiktok', 'spotify', 'lyrics', 'gear'].includes(cur.id) || (l.quest && cur.id === 'music' && !l.access)) && html`<section class="optcard">${extra}</section>`}
        ${cur.groups.map((g) => html`<section class="optcard" key=${g.name}><h3>${g.name}</h3>${g.help && html`<p class="muted small">${g.help}</p>`}${g.items.map(item)}</section>`)}
        ${extra && !(['hotkeys', 'gear', 'tiktok', 'spotify', 'lyrics'].includes(cur.id) || (l.quest && cur.id === 'music' && !l.access)) && html`<section class="optcard">${extra}</section>`}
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
    const q = (this.state.dq || '').trim().toLowerCase(); const hit = (x) => q.split(/\s+/).every((w) => x.toLowerCase().includes(w));
    const list = DEVICES.filter((d) => !q || hit([d.name, d.models, d.group, d.words].join(' '))); const lost = !list.length; const no = q.length > 2 && lost ? CANT.filter((x) => hit(x[0])) : [];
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
        ${(() => { const l = list; return html`<input type="text" aria-label="Search devices" placeholder="Search for your watch, band or strap" value=${this.state.dq || ''} onInput=${(e) => this.setState({ dq: e.target.value })} style="width:100%" />
          ${[...new Set(l.map((d) => d.group))].map((g) => html`<h3 class="muted" style="font-size:14px;font-weight:500;margin:16px 0 8px">${g}</h3><div class="devs">${l.filter((d) => d.group === g).map((d) => html`<button class=${'dev' + (c.kind === d.id ? ' on' : '')} aria-pressed=${c.kind === d.id} onClick=${() => this.edit((x) => { x.heart.kind = d.id; })}><${Svg} d=${d.icon} size=${26} color="var(--heart)" w=${1.6} /><span>${d.name}</span></button>`)}</div>`)}
          ${no.map((x) => html`<p class="warn">${x[1]}</p>`)}${!l.length && !no.length && html`<p class="muted" style="margin-top:12px">Not in the list, but it may still work. <button class="link" style="color:var(--ink);min-height:0" onClick=${() => { this.setState({ dq: '' }); this.edit((x) => { x.heart.kind = 'other'; }); }}>Try Not listed</button></p>`}`; })()}
        <div class="panel" style=${`margin-top:10px;display:${lost ? "none" : "flex"};flex-direction:column;gap:14px`}>
          <div class="row wrap" style="gap:14px 24px"><div style="flex:1 1 320px;min-width:0"><h3 style="font-size:17px;margin-bottom:6px">Connect ${dev.id === 'other' ? 'another device' : dev.name}</h3>${dev.models && html`<p class="muted small" style="margin-bottom:6px">${dev.models}</p>`}<ol style="margin:0;padding-left:20px;color:var(--dim)">${dev.steps.map((p) => html`<li style="padding:2px 0">${p}</li>`)}</ol></div>
          <div class="row">${h.state === 'scanning' ? html`<button class="btn" onClick=${() => send('stop_scan')}>Stop searching</button>` : html`<button class="btn pink" disabled=${h.state === 'connecting'} onClick=${() => send('scan')}>${c.address ? 'Find another device' : 'Find my device'}</button>`}${(c.address || h.state === 'connected') && !busy && html`<button class="btn line" onClick=${() => send('forget')}>Disconnect</button>`}</div></div>
          ${h.state !== 'off' && html`<div role="status" style=${`font-weight:600;color:${h.state === 'connected' ? 'var(--good)' : h.state === 'error' || h.state === 'lost' ? 'var(--bad)' : 'var(--ink)'}`}>${h.state === 'scanning' ? (h.found.length ? 'Pick your device' : 'Searching. Keep it close to ' + (l.quest ? 'your headset' : 'this PC') + '') : h.state === 'connected' ? 'Connected to ' + h.msg : h.msg}</div>`}
          ${h.state === 'scanning' && h.found.length > 0 && html`<${Nearby} sets=${[['Sharing heart rate', likely], ['Everything else nearby', others]].map(([t, l]) => [t, l.map((f) => [f.address, f.name || 'Heart rate sensor'])])} pick=${(a) => send('connect', h.found.find((f) => f.address === a))} />${likely.length === 0 && html`<p class="soft">None of these are sharing heart rate yet. Follow the steps above, and it will move to the top when it is ready.</p>`}`}
        </div>
      </section>
      <section><h2 style="margin-bottom:4px">What your chatbox says</h2><p class="muted" style="margin-bottom:12px">{bpm} becomes your heart rate. The slider only tries it out here and is not sent to VRChat.</p>
        <label class="row wrap" style="gap:8px 14px;margin-bottom:14px"><span style="font-weight:600">Try ${t} bpm</span><input type="range" min="50" max="180" value=${t} onInput=${(e) => this.setState({ test: +e.target.value })} /><span style="min-width:170px;font-weight:600">${{ rest: c.t_rest, act: c.t_act, high: c.t_high }[lv(t)].replaceAll('{bpm}', t)}</span></label>
        ${level('rest', 'Resting', 'Below', 't_rest', 'low')}${level('act', 'Active', 'In between', 't_act')}${level('high', 'High', 'Above', 't_high', 'high')}
      </section>
      <section class="row wrap"><span class="soft grow">Arrows, averages, sensor fixes and more are in Settings.</span><button class="btn" onClick=${() => this.setState({ tab: 'options', sec: 'heart' })}>Heart rate options</button></section>`;
  }
  tap() {
    if (this.state.found) return;
    const now = Date.now(); this.taps = now - (this.tapped || 0) < 1500 ? this.taps + 1 : 1; this.tapped = now;
    if (this.taps < 7) return;
    this.taps = 0; this.setState({ found: true, lit: true }); setTimeout(() => this.setState({ lit: false }), 5000);
  }
  // The Puffco page keeps its own few settings, and the program only takes them from here.
  keep(fn) { const s = JSON.parse(JSON.stringify(this.state.s)); fn(s.peak); this.setState({ s }); send('peak_keep', { lights: s.peak.lights, colors: s.peak.colors, quiet: !!s.peak.quiet, alone: !!s.peak.alone, lobby: !!s.peak.lobby, no_dabs: !!s.peak.no_dabs, no_inhale: !!s.peak.no_inhale, no_sparks: !!s.peak.no_sparks, heat: s.peak.heat || '', adult: !!s.peak.adult, nick: s.peak.nick || '', wrist: s.peak.wrist, bars: s.peak.bars }); }
  // The light that is on right now: the party's during its round, otherwise the one of the profile. The same object as long as nothing changed.
  heatLight(k) { const c = k.copy; if (!c) return null; const n = k.now; const i = n && n.profile >= 0 && n.profile < 4 ? n.profile : 0; const r = this.state.l.party && this.state.l.party.state === 'in' && this.state.l.party.room; const party = r && r.phase === 'run' && r.same && r.light && r.light.recipe; const from = party || (c.profiles[i] && c.profiles[i].light); const key = JSON.stringify([!!party, from]); if (key !== this.hk) { this.hk = key; this.hg = party ? tidy(party) : from ? fromPeak(from) : null; } return this.hg; }
  // How the picture moves while it heats up, with a way to see it without heating anything.
  heats(k, name, photo) {
    const on = this.state.s.peak.heat || 'rise'; const g = this.heatLight(k) || (this.plain = this.plain || fresh(LOOKS[0][1], LOOKS[0][2], LOOKS[0][0])); const it = HEATS.find((h) => h[0] === on) || HEATS[0]; const play = (id) => { if (id !== undefined) this.keep((q) => { q.heat = id; }); this.setState({ heatPlay: id === 'none' ? 0 : Date.now() }); };
    return html`<section><h2>Heat-up animation</h2><p class="muted small">Moves the picture on this page while it heats up, in the colors of your light.</p><div class="pkheat"><${HeatRig} name=${name} glow=${this.peakGlow(k)} photo=${photo} h=${150} g=${g} how=${on} play=${this.state.heatPlay || 0} label=${'Sample of ' + it[1]} /><div class="grow"><div class="anims">${HEATS.map(([id, n]) => html`<button aria-pressed=${String(id === on)} onClick=${() => play(id)}>${n}</button>`)}</div><p class="muted small" role="status" style="margin:12px 0">${it[2]}</p>${on !== 'none' && html`<button class="btn sm" onClick=${() => play()}>Play sample</button>`}</div></div></section>`;
  }
  // One bar of the session in the chatbox: how it looks, how long it is, and the signs of an own one. The sample comes from the program.
  bar(id, name, sample, usual, none) {
    const all = this.state.s.peak.bars; if (!all) return null; const b = all[id]; const on = b.look || usual; const set = (x) => this.keep((q) => { q.bars[id] = { ...q.bars[id], ...x }; });
    const sign = (k, t, d) => html`<label class="row" style="gap:8px"><span class="muted small">${t}</span><input type="text" maxlength="2" aria-label=${name + ', ' + t} placeholder=${d} value=${b[k]} onInput=${(e) => set({ [k]: e.target.value })} style="width:64px;text-align:center" /></label>`;
    return html`<div class="pkbars"><div class="row wrap"><b class="grow">${name}</b><span class="barnow" role="img" aria-label=${name + ' sample'}>${sample || ''}</span></div>
      <div class="anims">${[['blocks', 'Blocks', '▓▓▓░░'], ['smooth', 'Smooth', '██▌░░'], ['squares', 'Squares', '■■■□□'], ['dots', 'Dots', '●●●○○'], ['hearts', 'Hearts', '♥♥♥♡♡'], ['stars', 'Stars', '★★★☆☆'], ['thin', 'Thin', '━━━──'], ['slider', 'Slider', '━━●──'], ['own', 'Your own', (b.full || '=').repeat(2) + b.mark + (b.empty || '-').repeat(2)], ['none', none, '']].map(([k, n, t]) => html`<button aria-pressed=${String(k === on)} onClick=${() => set({ look: k })}><span aria-hidden="true">${t}</span>${n}</button>`)}</div>
      ${on === 'own' && html`<div class="row wrap" style="gap:10px 18px;margin-top:12px">${sign('full', 'Full', '=')}${sign('empty', 'Empty', '-')}${sign('mark', 'Marker', '')}<span class="muted small">Any sign or emoji. The marker can stay empty.</span></div>`}
      ${on !== 'none' && this.range('Length', b.long || 10, 4, 14, String(b.long || 10), (v) => set({ long: v }), 'Shorter when the row in VRChat is full')}</div>`;
  }
  // The panel in VR: a switch, which wrist, and where it sits.
  wrist(k) {
    const w = this.state.s.peak.wrist; if (!w || QUEST) return null; const set = (x) => this.keep((q) => { q.wrist = { ...q.wrist, ...x }; }); const cm = (v) => (v > 0 ? '+' : '') + v + ' cm'; const is = { on: 'It is on your wrist', controller: 'Turn on both controllers', steamvr: 'Waiting for SteamVR', error: 'SteamVR would not show it. Restart SteamVR and try again.' }[k.wrist] || 'One moment';
    return html`<section><h2>Wrist panel in VR</h2>${!w.on ? html`<div class="row wrap" style="gap:12px 18px"><button class="btn pink" onClick=${() => set({ on: true })}>Put it on my wrist</button><span class="muted small" style="flex:1 1 260px">Heat up, stop and change the temperature by touch, inside VR. It needs SteamVR, and only you can see it.</span></div>`
      : html`<div class="row wrap" style="gap:12px 18px"><b class="grow" role="status">${is}</b><button class="btn" onClick=${() => set({ on: false })}>Take it off</button></div>
        <p class="muted small" style="margin-top:6px">Raise your wrist like you are checking a watch, and touch the small tag with your other controller to open it. A pink dot shows where you touch. Heat up needs a touch of about a second, Stop is instant.</p>
        <div class="lr"><span><b>Wrist</b></span><div style="grid-column:span 2">${this.segs(['Left', 'Right'], w.right ? 'Right' : 'Left', (x) => set({ right: x === 'Right' }))}</div></div>
        ${this.range('Size', w.wide, 6, 30, w.wide + ' cm', (v) => set({ wide: v }))}${this.range('Along your arm', w.arm, -10, 30, w.arm + ' cm', (v) => set({ arm: v }), 'Higher is closer to your elbow')}${this.range('Off your wrist', w.off, 0, 20, w.off + ' cm', (v) => set({ off: v }), 'Higher floats further above your skin')}${this.range('Across your arm', w.across, -15, 15, cm(w.across), (v) => set({ across: v }), 'Higher is closer to your little finger')}${this.range('Around your arm', w.roll, -180, 180, w.roll + '°', (v) => set({ roll: v }), 'Higher turns it toward your thumb', 5)}${this.range('Touch point', w.reach, 0, 15, w.reach + ' cm', (v) => set({ reach: v }), 'How far in front of your other controller the dot is')}
        <div class="row wrap" style="margin-top:12px;gap:10px"><button class="btn" onClick=${() => set({ turn: ((w.turn || 0) + 1) % 4 })}>Turn the picture</button><button class="btn line" onClick=${() => set({ wide: 12, arm: 12, off: 5, across: 2, roll: 10, turn: 0, reach: 5 })}>Back to normal position</button></div>`}</section>`;
  }
  act(what, x) { send('peak_do', { do: what, ...x }); }
  range(name, v, min, max, show, fn, help, step) { return html`<div class="lr"><span><b>${name}</b>${help && html`<small>${help}</small>`}</span><input type="range" min=${min} max=${max} step=${step || 1} value=${v} aria-label=${name} onInput=${(e) => fn(+e.target.value)} /><em>${show}</em></div>`; }
  segs(names, on, fn) { return html`<div class="seg">${names.map((x) => html`<button aria-pressed=${String(x === on)} onClick=${() => fn(x)}>${x}</button>`)}</div>`; }
  // Changes the light in the editor. Quick changes to the same thing count as one step for Undo.
  gset(key, fn) {
    const g = JSON.parse(JSON.stringify(this.state.g)); const now = Date.now(); const past = this.state.past || []; const same = this.gk === key && now - this.gt < 700; this.gk = key; this.gt = now;
    const n = JSON.parse(JSON.stringify(g)); fn(n); if (key !== 'name') delete n.raw; this.setState({ g: n, past: same ? past : [...past.slice(-60), g] }, () => this.show());
  }
  show() { if (!this.state.live || !this.state.g) return; clearTimeout(this.lt); this.lt = setTimeout(() => this.act('show', { light: lampOf(this.state.g) }), 180); }
  edit2(g, to, id) { this.setState({ g: tidy(g), to, gid: id, sel: 0, past: [], live: false, preset: null }); }
  leave() { clearTimeout(this.lt); if (this.state.live) this.act('calm'); this.setState({ g: null, live: false, past: [] }); }
  componentDidUpdate() { this.looks(); this.panelPic(); }
  // And the picture of the Peak, for the same reason.
  panelPic() {
    const p = this.state.s && this.state.s.peak; const k = this.state.l && this.state.l.peak; if (QUEST || !p || !p.wrist || !p.wrist.on || !k || !k.known) return; const d = k.known.find((x) => x.address === k.whose) || k.known[0]; const name = rigName(d, k.copy); const photo = rigPhoto(d, name); const glow = this.peakGlow(k);
    const key = JSON.stringify([!!d, name, photo, glow]); if (key === this.pk) return; this.pk = key; if (d || k.copy) rigPanel(name, glow, photo).catch(() => {});
  }
  peakGlow(k) { const c = k.copy; if (!c) return null; const n = k.now; const i = n && n.profile >= 0 && n.profile < 4 ? n.profile : 0; const g = c.profiles[i] && fromPeak(c.profiles[i].light); return g ? g.stops.map((q) => q.c).slice(0, 8) : null; }
  // Hands the lights to the wrist panel, already worked out, because it cannot do that itself: the ones made here, the ones on the
  // Peak itself, how those were the first time, and then the ready made ones. The same light is only there once.
  looks() {
    const p = this.state.s && this.state.s.peak; const k = this.state.l && this.state.l.peak; if (QUEST || !p || !p.wrist || !p.wrist.on || !p.lights) return;
    const on = (c, w) => (c ? c.profiles : []).filter((x) => x.light && x.light.raw).map((x) => [x.light, w + x.name]); const peak = [...on(k && k.copy, 'On '), ...on(k && k.first, 'First ')];
    const key = JSON.stringify([p.lights, peak.map(([a, n]) => [a.raw, n])]); if (key === this.lk) return; this.lk = key; const seen = new Set(); const list = [];
    const put = (g, light) => { if (!g) return; const id = JSON.stringify([g.style, g.stops.map((q) => q.c)]); if (seen.has(id)) return; seen.add(id); list.push({ name: g.name || g.style, colors: g.stops.map((q) => q.c), light: light || lampOf(g) }); };
    p.lights.map(tidy).forEach((g) => put(g)); peak.forEach(([a, n]) => put(fromPeak(a, n), { raw: a.raw })); LOOKS.forEach(([a, cs, st]) => put(fresh(cs, st, a))); send('peak_looks', { looks: list });
  }
  puffco(s, l) {
    const k = l.peak; if (!k) return html`<p class="muted">One moment</p>`; const ptab = this.state.ptab || 'peak'; const on = k.state === 'on';
    if (this.first === undefined) this.first = k.note[0]; if (k.note[0] !== this.seen && k.note[0] !== this.first) { this.seen = k.note[0]; this.till = Date.now() + (k.note[1] ? 4000 : 9000); if (!k.note[1] && this.state.live) setTimeout(() => { this.act('calm'); this.setState({ live: false }); }); }
    const note = this.seen === k.note[0] && Date.now() < this.till ? html`<div class=${'pknote' + (k.note[1] ? '' : ' bad')} role="status">${k.note[2]}</div>` : null;
    if (this.state.g) return html`<div class="pk">${this.studio(s, k, on)}${note}</div>`;
    return html`<div class="pk">${k.copy && html`<div class="seg swap" style="margin-bottom:18px">${[['peak', k.copy.proxy ? 'Proxy' : 'Peak'], ['lights', 'Lights'], ['party', 'Party']].map(([id, n]) => html`<button aria-pressed=${String(ptab === id)} onClick=${() => { this.setState({ ptab: id }); if (id === 'party') send('party_look'); }}>${n}${id === 'party' && ptab !== 'party' && l.party && ((l.party.near || []).length || (l.party.door || []).length) ? html`<i class="pkdot" role="img" aria-label=${(l.party.door || []).length ? 'Somebody wants to join' : 'A party is open'}></i>` : ''}</button>`)}</div>`}${ptab === 'party' && k.copy ? this.party(s, k, l.party, on) : ptab === 'lights' && k.copy ? this.lights(s, k, on) : this.peak(k, on)}${note}</div>`;
  }
  peak(k, up) {
    const c = k.copy; const px = !!(c && c.proxy); const It = px ? 'Proxy' : 'Peak'; const n = k.now; const on = up || k.state === 'reading'; const busy = k.state === 'scanning' || k.state === 'connecting'; const d = this.state.preset; const open = d ? d.i : n && n.profile >= 0 && n.profile < 4 ? n.profile : 0;
    const look = (g) => (g ? g.style : 'Not shared'); const line = (a, b) => (b === null || b === undefined || b === '' ? null : html`<div class="pkl"><span>${a}</span><b>${b}</b></div>`);
    const start = (i) => { const p = c.profiles[i]; this.setState({ preset: { i, name: p.name, f: p.f, secs: p.secs === null ? null : Math.round(p.secs), vapor: p.vapor, boost: p.boost === null ? null : Math.round(p.boost), boost_secs: p.boost_secs === null ? null : Math.round(p.boost_secs) } }); };
    const was = d && c && c.profiles[d.i]; const now = was && { name: was.name, f: was.f, secs: was.secs === null ? null : Math.round(was.secs), vapor: was.vapor, boost: was.boost === null ? null : Math.round(was.boost), boost_secs: was.boost_secs === null ? null : Math.round(was.boost_secs) };
    const diff = now ? Object.keys(now).filter((x) => now[x] !== d[x]) : []; const set = (x) => (v) => this.setState({ preset: { ...this.state.preset, [x]: v } });
    const mine = (k.known || []).find((x) => x.address === k.whose); const what = c && html`<p class="rigword">${(on && n ? (c.name || 'Your ' + It) + ', ' : '') + rigSays(rigName(mine, c))}</p>`;
    const twins = k.found.map((f) => f[1]); const near = k.found.length > 0 && html`<${Nearby} sets=${[['Looks like a Peak or Proxy', k.found.filter((f) => f[2])], ['Everything else nearby', k.found.filter((f) => !f[2])]].map(([t, l]) => [t, l.map(([a, m]) => [a, m + (twins.filter((x) => x === m).length > 1 ? ' ' + a.slice(-5).replace(':', '') : '')])])} pick=${(a) => send('peak_pick', { address: a, name: k.found.find((f) => f[0] === a)[1] })} />`;
    const more = k.adding && html`<section class="pktop has" style="margin-top:0"><div class="grow"><div role="status" style=${`font-weight:600;font-size:19px;${k.state === 'error' ? 'color:var(--bad)' : ''}`}>${k.state === 'error' ? 'Nothing added' : near ? 'Pick the one to add' : 'Looking for another Peak or Proxy'}</div>
      ${k.state === 'error' ? html`<p style="margin-top:6px;max-width:60ch">${px ? k.msg.replace(/Peak(?! Pro)/g, 'Proxy') : k.msg}</p>` : near ? near : html`<ol class="soft" style="margin:10px 0 0;padding-left:20px;line-height:1.7"><li>Close the Puffco app on every phone that uses it.</li><li>Hold the button on the Peak or Proxy until it glows blue.</li><li>Keep it close to ${QUEST ? 'your headset' : 'this PC'}.</li></ol>`}</div>
      <div class="pkgo">${k.state === 'error' && html`<button class="btn light" onClick=${() => send('peak_add')}>Search again</button>`}<button class="btn" onClick=${() => send('peak_off')}>${k.state === 'error' ? 'Close' : 'Cancel'}</button></div></section>`;
    return html`
      ${more || html`<section class=${cx('pktop', c && 'has')} style="margin-top:0">${c && html`<${HeatRig} name=${rigName(mine, c)} glow=${this.peakGlow(k)} photo=${rigPhoto(mine, rigName(mine, c))} h=${168} g=${this.heatLight(k)} how=${this.state.s.peak.heat || 'rise'} picked=${!!this.state.s.peak.heat} now=${on ? n : null} goal=${(c.profiles[n && n.profile >= 0 && n.profile < 4 ? n.profile : 0] || {}).f} />`}${on && n ? html`<div class="grow"><div class="pktemp">${n.f === null ? '--' : n.f}<small>°F</small></div><div style=${`font-weight:600;font-size:17px;margin-top:6px;${n.hot ? 'color:var(--heart)' : ''}`}>${n.is}</div>
          ${what}<p class="muted small" style="margin-top:2px">${[n.battery !== null ? 'Battery ' + n.battery + '%' : '', n.charge, n.hot && n.all ? mmss(Math.max(0, n.all - (n.gone || 0))) + ' left' : ''].filter(Boolean).join(', ')}</p></div>
          <div class="pkgo">${n.hot ? html`<button class="btn light big2" onClick=${() => this.act('stop')}>Stop</button>${!px && html`<button class="btn big2" onClick=${() => this.act('longer')}>+ 15 sec</button><button class="btn big2" onClick=${() => this.act('hotter')}>+ 10°</button>`}` : html`<button class="btn pink big2" disabled=${!up} onClick=${() => this.act('heat', { i: open })}>Heat up ${c.profiles[open].name}</button>`}</div>`
        : html`<div class="grow"><div role="status" style=${`font-weight:600;font-size:19px;${k.state === 'error' ? 'color:var(--bad)' : ''}`}>${k.state === 'scanning' ? (k.found.length ? 'Pick your ' + It : 'Looking for your ' + It) : k.state === 'connecting' || k.state === 'reading' ? k.msg : k.state === 'error' ? 'Not connected' : c ? (c.name || 'Your ' + It) + ' is not connected' : 'Connect your Peak Pro'}</div>
          ${what}${k.state === 'error' && html`<p style="margin-top:6px;max-width:60ch">${px ? k.msg.replace(/Peak(?! Pro)/g, 'Proxy') : k.msg}</p>`}
          ${(k.state === 'scanning' || (!c && k.state === 'off')) && html`<ol class="soft" style="margin:10px 0 0;padding-left:20px;line-height:1.7"><li>Close the Puffco app on your phone. The ${It} talks to one app at a time.</li><li>Hold the button on your ${It} until it glows blue.</li><li>Keep it close to ${QUEST ? 'your headset' : 'this PC'}${k.state === 'off' ? ', then press Connect' : ''}.</li></ol>`}</div>
          <div class="pkgo">${k.lostHot && html`<button class="btn pink" onClick=${() => send('peak_do', { do: 'stop' })}>Stop heating</button>`}${busy || k.state === 'reading' ? html`<button class="btn" onClick=${() => send('peak_off')}>Cancel</button>` : k.wrong ? html`<button class="btn pink" disabled=${k.lostHot} onClick=${() => send('peak_add')}>Back to the list</button><button class="btn line" onClick=${() => send('peak_off')}>Close</button>` : html`<button class="btn pink" onClick=${() => send('peak_connect')}>Connect</button>${k.state === 'error' && html`<button class="btn line" onClick=${() => send('peak_again')}>Pair again</button>`}`}</div>`}</section>`}
      ${c && html`<div class='pkchat'><${Check} on=${!this.state.s.peak.quiet} onChange=${(v) => { this.keep((q) => { q.quiet = !v; }); }}>Show my session in the chatbox<//></div><div class='pkchat'><${Check} on=${!this.state.s.peak.no_inhale} onChange=${(v) => this.keep((q) => { q.no_inhale = !v; })}>Count the seconds I inhale in it (newer Peaks and the New Proxy)<//></div>${!this.state.s.peak.no_inhale && html`<div class='pkchat'><${Check} on=${!this.state.s.peak.no_sparks} onChange=${(v) => this.keep((q) => { q.no_sparks = !v; })}>Sparks when I hit a blinker (10 seconds in one inhale)<//>${!this.state.s.peak.no_sparks && k.bars && html`<p class="barnow" role="img" aria-label="Sparks sample">${k.bars.spark}</p>`}</div>`}`}
      ${c && !d && this.state.s.peak.bars && k.bars && html`<section><h2>Bars in the chatbox</h2>${this.bar('heat', 'Heating up', k.bars.heat, 'blocks', 'No bar')}${this.bar('time', 'Time left', k.bars.time, 'blocks', 'Only the time')}</section>`}
      ${c && !d && this.heats(k, rigName(mine, c), rigPhoto(mine, rigName(mine, c)))}
      ${!k.adding && k.state === 'scanning' && near}
      ${!d && html`<${PeakDevices} app=${this} k=${k} />`}
      ${c && !d && this.wrist(k)}
      ${c && html`<section><h2>Dab counter</h2><div class="cnt">${[['Today', k.dabs.today], ['Last 7 days', k.dabs.week], ['All time', k.dabs.all], ['Best day', k.dabs.best]].map(([a, b]) => html`<div><b>${b === null ? '--' : b.toLocaleString('en-US')}</b><small>${a}</small></div>`)}</div><${Check} on=${!this.state.s.peak.no_dabs} onChange=${(v) => this.keep((q) => { q.no_dabs = !v; })}>Show it in the chatbox during a session<//><${Check} on=${(this.state.s.features.find((f) => f.id === 'dabs') || {}).on} onChange=${() => this.flip('dabs')}>Show it in my normal chatbox too<//></section>
      <section><h2>Heat profiles</h2><p class="muted small">Click one to change it.</p><div class="pkp">${c.profiles.map((p, i) => { const g = fromPeak(p.light); return html`<button class=${i === open ? 'on' : ''} aria-pressed=${String(!!d && d.i === i)} onClick=${() => (d && d.i === i ? this.setState({ preset: null }) : start(i))}><b>${p.name}</b><strong>${p.f === null ? '--' : p.f + '°F'}</strong><span>${p.secs === null ? '' : mmss(p.secs)}${p.vapor ? ', ' + p.vapor : ''}</span>${g && html`<${Glow} g=${g} h=${8} flat n=${32} />`}</button>`; })}</div>
        ${d && was && html`<div class="pkedit"><div class="row"><h2 class="grow" style="margin:0">Edit ${was.name}</h2><span class="small muted">${diff.length ? 'Changed, not on your ' + It + ' yet' : up ? '' : 'Connect your ' + It + ' to save'}</span></div>
          <div class="lr"><span><b>Name</b></span><input type="text" maxlength="20" aria-label="Name" value=${d.name} onInput=${(e) => set('name')(e.target.value)} style="grid-column:span 2" /></div>
          ${d.f !== null && this.range('Temperature', d.f, 400, px ? 600 : 620, d.f + '°F', set('f'))}${d.secs !== null && this.range('Time', d.secs, 15, 120, mmss(d.secs), set('secs'))}
          ${d.vapor && html`<div class="lr"><span><b>Vapor</b>${d.vapor === 'Extreme' && html`<small>Made for the 3D XL chamber</small>`}</span><div style="grid-column:span 2">${this.segs(['Smooth', 'Bold', 'Intense', 'Extreme'], d.vapor, set('vapor'))}</div></div>`}
          ${d.boost !== null && this.range('Boost', d.boost, 1, 36, '+' + d.boost + '°', set('boost'), 'Extra heat when you boost')}${d.boost_secs !== null && this.range('Boost time', d.boost_secs, 1, 60, d.boost_secs + ' sec', set('boost_secs'))}
          ${was.light && html`<div class="lr"><span><b>Light</b><small>${look(was.light)}</small></span><${Glow} g=${fromPeak(was.light)} h=${28} run /><button class="btn" onClick=${() => this.edit2(fromPeak(was.light, was.name + ' light'), d.i)}>Edit light</button></div>`}
          <div class="row wrap" style="margin-top:18px;gap:10px"><button class="btn pink" disabled=${!up || !diff.length || (n && n.hot)} onClick=${() => { const x = { i: d.i }; diff.forEach((q) => { x[q] = d[q]; }); this.act('profile', x); }}>Save to ${It}</button><button class="btn" disabled=${!diff.length} onClick=${() => start(d.i)}>Undo changes</button><span class="grow"></span>
            <select aria-label="Copy this to another preset" value="" disabled=${!up || (n && n.hot)} style="width:auto" onChange=${(e) => { const to = +e.target.value; if (e.target.value === '') return; const { i, name, ...o } = d; this.act('profile', { i: to, ...o }); if (was.light) this.act('light', { to: [to], light: { raw: was.light.raw } }); e.target.value = ''; }}><option value="">Copy to another preset</option>${c.profiles.map((p, i) => i !== d.i && html`<option value=${i}>${p.name}</option>`)}</select></div></div>`}</section>
      <section><h2>Lights</h2>${this.zones(c, up)}${c.stealth !== null && html`<${Check} on=${c.stealth} disabled=${!up} onChange=${(v) => this.act('stealth', { on: v })}>Stealth mode<//>`}
        ${c.lantern && html`<div class="lr"><span><b>Lantern</b><small>${look(c.lantern)}</small></span><${Glow} g=${fromPeak(c.lantern)} h=${28} run /><button class="btn" onClick=${() => this.edit2(fromPeak(c.lantern, 'Lantern light'), 'lantern')}>Edit light</button></div><div class="row wrap" style="gap:10px;margin:6px 0 10px"><button class="btn" disabled=${!up} onClick=${() => this.act('lantern', { on: true })}>Lantern on</button><button class="btn" disabled=${!up} onClick=${() => this.act('lantern', { on: false })}>Lantern off</button><span class="grow"></span>${c.lantern_secs !== null && html`<label class="row" style="gap:10px"><span class="muted small">Turns off after</span><select aria-label="Lantern turns off after" value=${Math.round(c.lantern_secs)} disabled=${!up} style="width:auto" onChange=${(e) => this.act('lantern_time', { secs: +e.target.value })}>${[...new Set([600, 1800, 3600, 7200, 14400, 28800, Math.round(c.lantern_secs)])].sort((a, b) => a - b).map((q) => html`<option value=${q} selected=${q === Math.round(c.lantern_secs)}>${q < 3600 ? Math.round(q / 60) + ' minutes' : +(q / 3600).toFixed(1) + (q === 3600 ? ' hour' : ' hours')}</option>`)}</select></label>`}</div>`}</section>
      <section><h2>Your ${It}</h2>${line('Name', c.name)}${line('Model', px ? 'New Proxy' : ['Peak Pro', c.model].filter(Boolean).join(' '))}${line('Chamber', c.chamber)}${line('Software', c.firmware)}${line('Ready mode', c.ready === null ? null : c.ready < 0 ? 'Off' : (c.profiles[c.ready] || {}).name)}${line('Charges up to', c.limit && Math.round(c.limit) + '%')}${line('Dabs a day', c.daily)}${line('Dabs left on this charge', c.left)}</section>
      ${px && html`<p class="muted small" style="margin-top:20px">Proxy support is new. Adding time or heat during a session, boost and vapor do not work on it yet.</p>`}
      ${c.missing.length > 0 && html`<p class="muted small" style="margin-top:20px">Your ${It} did not share: ${c.missing.join(', ')}.</p>`}
      <div class="row wrap" style="margin-top:20px"><p class="muted small grow">Read from your ${It} on ${c.at}.</p>${on && html`<button class="btn sm" disabled=${!up || (n && n.hot)} onClick=${() => send('peak_read')}>Read again</button><button class="btn line sm" onClick=${() => send('peak_off')}>Disconnect</button>`}</div>`}`;
  }
  party(s, k, p, up) {
    const c = k.copy; const me = s.peak; const nick = p.vrc || (me.nick || '').trim(); const Name = p.vrc ? html`<div class="lr"><span><b>Your name</b><small>Your VRChat name</small></span><b style="grid-column:span 2;overflow-wrap:anywhere">${p.vrc}</b></div>` : html`<div class="lr"><span><b>Your name</b><small>${QUEST ? 'What the others see' : 'Until VRChat says your name'}</small></span><input type="text" maxlength="24" aria-label="Your name" placeholder="Name" value=${me.nick || ''} onInput=${(e) => { const v = e.target.value; this.keep((q) => { q.nick = v; }); }} style="grid-column:span 2" /></div>`;
    const Box = html`<${Check} on=${!me.alone} onChange=${(v) => this.keep((q) => { q.alone = !v; })}>Show the party in my chatbox<//>`;
    if (!p.setup) return html`<section style="margin-top:0"><div style="font-weight:600;font-size:22px">Smoke together</div><p class="soft" style="margin-top:6px;max-width:52ch">Parties are built, but the server they meet on is not switched on in this version yet.</p></section>`;
    if (!me.adult) return html`<section style="margin-top:0"><div style="font-weight:600;font-size:22px">Smoke together</div><p class="soft" style="margin:6px 0 16px;max-width:52ch">Parties are for adults. ${p.asked ? 'Somebody sent you a link to one.' : ''}</p><button class="btn pink" onClick=${() => this.keep((q) => { q.adult = true; })}>I'm 18 or older</button></section>`;
    const needName = () => { const e = document.querySelector('input[aria-label="Your name"]'); if (e) { e.focus(); e.scrollIntoView({ block: 'center' }); } this.setState({ noName: true }); };
    const join = (code) => { if (p.state !== 'off' && p.state !== 'error') send('party_leave'); send('party_join', { code }); this.setState({ pcode: '' }); };
    const asked = p.asked && p.asked !== p.code && html`<div class="pkedit" style="margin:0 0 20px"><div class="row wrap" style="gap:10px"><div class="grow"><b style="font-size:17px">Join party ${p.asked}?</b><p class="muted small" style="margin-top:3px">${nick ? 'You opened a party link. The others will see you as ' + nick + '.' : 'You opened a party link. Type your name below first.'}</p></div><button class="btn pink" onClick=${() => (nick ? join(p.asked) : needName())}>Join</button><button class="btn line" onClick=${() => send('party_no')}>No thanks</button></div></div>`;
    // While this is on screen, the program looks around for open parties more often.
    if (Date.now() - (this.lookAt || 0) > 5000) { this.lookAt = Date.now(); send('party_look'); }
    const near = (p.near || []).length > 0 && p.state !== 'joining' && html`<section class="pknear" style="margin-top:0"><h2>Open now</h2><div class="who">${p.near.map((q) => html`<div key=${q.id}><span class="grow"><b>${q.name}</b><small>In your lobby, ${q.count === 1 ? '1 person' : q.count + ' people'}${q.full ? ', full' : '. They have to let you in'}</small></span><button class="btn pink" aria-label=${'Join ' + q.name} disabled=${q.full} onClick=${() => (nick ? send('party_near', { id: q.id }) : needName())}>Join</button></div>`)}</div></section>`;
    const missing = !me.lobby || p.here ? '' : !QUEST ? html` <b>Phoenix VR does not know your lobby yet. It reads it from VRChat on this PC, once you are in a world.</b>` : p.needs === 'access' ? html`<b>Phoenix VR needs to read VRChat's log to know your lobby. It reads nothing else.</b>` : p.needs === 'full' ? html`<b>Turn on VRChat's full log once: in VRChat, open the menu, then Settings, Debug, and set Logging to Full. Then go to a world.</b>` : html`<b>Phoenix VR does not know your lobby yet. Go to a world, or to another one if you are in one.</b>`;
    const Find = html`<section><h2>Who can find your party</h2><${Check} on=${!!me.lobby} onChange=${(v) => { this.keep((q) => { q.lobby = v; }); if (QUEST && v && p.needs === 'access') send('files'); }}>People in my VRChat lobby<//><p class="muted small" style="margin:2px 0 10px;max-width:60ch">They see your party and can ask to join, and you see theirs. You say yes or no to each one. Both of you need this on.${QUEST ? '' : missing}</p>${QUEST && missing && html`<p class="small" role="status" style="margin:0 0 12px;max-width:60ch">${missing}</p>${p.needs === 'access' && html`<button class="btn pink" onClick=${() => send('files')}>Allow</button>`}`}</section>`;
    if (p.state !== 'in') return html`${asked}${near}<section class="pktop" style=${near ? '' : 'margin-top:0'}><div class="grow"><div style="font-weight:600;font-size:22px">Smoke together</div><p class="soft" style="margin-top:6px;max-width:52ch">Start a party, send your friends the link, and every Peak heats up at the same time.</p></div>${p.state === 'joining' ? html`<button class="btn" onClick=${() => send('party_leave')}>Cancel</button>` : html`<button class="btn pink big2" onClick=${() => (nick ? send('party_new') : needName())}>Start a party</button>`}</section>
      ${p.state === 'joining' && html`<p role="status" style="margin-top:14px;font-weight:600">${p.msg || 'Connecting'}</p>`}${p.state === 'error' && html`<p class="warn" role="status" style="margin-top:14px">${p.msg}</p>`}
      <section><h2>Join a party</h2><form class="row wrap" style="gap:10px;margin-top:8px" onSubmit=${(e) => { e.preventDefault(); if (!nick) needName(); else if ((this.state.pcode || '').trim()) join(this.state.pcode); }}><input type="text" class="grow" aria-label="Party link or code" placeholder="Paste a link or type a code" value=${this.state.pcode || ''} onInput=${(e) => this.setState({ pcode: e.target.value })} style="max-width:420px" /><button class="btn" type="submit" disabled=${p.state === 'joining'}>Join</button></form></section>
      ${Find}
      <section><h2>How you show up</h2>${Name}${Box}${this.bar('party', 'Party bar', (k.bars || {}).party, 'none', 'Only words')}</section>${!nick && html`<p class=${this.state.noName ? 'warn' : 'muted small'} role="status" style="margin-top:10px">Type a name first, then start or join.</p>`}
      <p class="muted small" style="margin-top:20px">Only people with the link and people you let in can join. While you are in it, they see your ${p.vrc ? 'VRChat name' : 'name'}, preset, temperatures, dab count, whether you are in and what your Peak is doing. Nobody can heat your Peak but you: it starts only after you press I'm in, and Stop always works.</p>`;
    const r = p.room; const ppl = r.people || []; const you = ppl.find((q) => q.id === r.you) || {}; const host = !!you.host; const set = (o) => send('party_set', o); const n = k.now || {}; const hot = !!n.hot; const run = r.phase === 'run'; const inn = ppl.filter((q) => q.ready).length; const both = ppl.filter((q) => q.ready || ['heat', 'ready', 'cool'].includes(q.state)).length; const done = ppl.filter((q) => q.state === 'ready' || q.state === 'cool').length; const late = ppl.filter((q) => !q.ready).map((q) => q.name); const together = ppl.reduce((n, q) => n + (q.dabs || 0), 0);
    const title = p.zero ? p.zero : run && p.start ? 'Your turn in ' + p.start : run ? done + ' of ' + both + ' ready' : ((ppl.find((q) => q.host) || {}).name || 'Your') + "'s party"; const word = { heat: 'Heating up', ready: 'Ready', cool: 'Cooling down', idle: 'Not heating', away: 'No Peak connected' };
    const sub = p.zero ? 'Every Peak starts when this hits zero' : run && p.start ? 'The others heat up slower, so they went first' : run ? (done === both ? 'Cheers!' : 'Heating up together') : ppl.length < 2 ? 'Send the link to your friends. It takes at least two.' : inn === 0 ? 'It counts down once everyone is in.' : late.length === 1 ? 'Waiting for ' + late[0] : inn + ' of ' + ppl.length + ' are in. It counts down once everyone is.';
    const light = tidy(r.light && r.light.recipe); const pick = p.preset || 0;
    const door = (p.door || []).length > 0 && html`<div class="pkedit" role="status" style="margin:0 0 20px">${p.door.map((q) => html`<div key=${q.id} class="row wrap" style="gap:10px;padding:4px 0"><div class="grow"><b style="font-size:17px;overflow-wrap:anywhere">${q.seen || q.name} wants to join</b><p class="muted small" style="margin-top:3px">${q.seen ? 'In your lobby' + (q.seen !== q.name ? ', and goes by ' + q.name + ' here' : '') + '.' : 'Not seen in your lobby. Only let them in if you know them.'}</p></div><button class="btn pink" aria-label=${'Let in ' + (q.seen || q.name)} onClick=${() => send('party_let', { id: q.id, ok: true })}>Let in</button><button class="btn line" aria-label=${'Not now, ' + (q.seen || q.name)} onClick=${() => send('party_let', { id: q.id, ok: false })}>Not now</button></div>`)}</div>`;
    return html`${asked}${door}<section class="pktop" style="margin-top:0"><div class="grow"><div role="status" class=${p.zero || run ? 'pktemp' : ''} style=${p.zero ? '' : run ? 'font-size:46px' : 'font-weight:600;font-size:22px;overflow-wrap:anywhere'}>${title}</div><p class="muted" style="margin-top:6px">${p.msg || sub}</p></div>
        <div class="pkgo">${hot ? html`<button class="btn light big2" onClick=${() => this.act('stop')}>Stop mine</button>` : p.ready ? html`<button class="btn light big2" onClick=${() => send('party_ready', { on: false })}>${p.zero || p.start ? 'Wait, not me' : "I'm in ✓"}</button>` : html`<button class="btn pink big2" disabled=${!up || run} onClick=${() => send('party_ready', { on: true })}>I'm in</button>`}<button class="btn line big2" onClick=${() => send('party_leave')}>Leave</button></div></section>
      ${!up && html`<p class="warn" style="margin-top:14px">Your Peak is not connected. <button class="link" style="color:inherit;min-height:0" onClick=${() => { this.setState({ ptab: 'peak' }); send('peak_connect'); }}>Connect it</button> to be in.</p>`}
      ${!run && !p.zero && html`<div class="pkedit" style="margin-top:20px"><div class="row wrap" style="gap:10px"><div class="grow"><b style="font-size:17px;overflow-wrap:anywhere;user-select:text">${p.link.replace(/^https?:\/\//, '')}</b><p class="muted small" style="margin-top:3px">Opens Phoenix VR and asks to join. Already in VR? They can type ${p.code}.</p></div><button class="btn pink" onClick=${() => { navigator.clipboard.writeText(p.link); this.setState({ linkOk: true }); setTimeout(() => this.setState({ linkOk: false }), 2000); }}>${this.state.linkOk ? 'Copied' : 'Copy link'}</button></div></div>`}
      <section><div class="row"><h2 class="grow" style="margin:0">Who's here</h2>${together > 0 && html`<b>${together} ${together === 1 ? 'dab' : 'dabs'} together</b>`}</div><div class="who">${ppl.map((q) => html`<div key=${q.id}><span class="grow"><b>${q.name}${q.id === r.you ? html`<small> you</small>` : q.host ? html`<small> started it</small>` : ''}</b><small>${run || q.state === 'away' || q.state === 'cool' || q.state === 'heat' || q.state === 'ready' ? word[q.state] : (q.preset || 'Picking a preset') + (q.goal ? ', ' + Math.round(q.goal) + '°F' : '')}</small></span>${q.dabs > 0 && html`<span class="dabs">${q.dabs} ${q.dabs === 1 ? 'dab' : 'dabs'}</span>`}${['heat', 'ready', 'cool'].includes(q.state) && q.f !== null ? html`<em>${Math.round(q.f)}${q.goal ? html`<small>/${Math.round(q.goal)}°F</small>` : '°F'}</em><div class="pbar"><i style=${`width:${q.goal ? lim(((q.f - 75) / (q.goal - 75)) * 100, 0, 100, 0) : 0}%`}></i></div>` : html`<span class=${q.ready ? 'yes' : 'muted'}>${q.ready ? "I'm in" : 'Not yet'}</span>`}</div>`)}</div></section>
      <section><h2>Your round</h2><div class="lr"><span><b>Your preset</b>${p.ready && html`<small>Step out to change it</small>`}</span><div class="seg" style="grid-column:span 2">${c.profiles.map((q, i) => html`<button aria-pressed=${String(i === pick)} disabled=${p.ready || hot} onClick=${() => send('party_preset', { i })}>${q.name}</button>`)}</div></div>${Box}${this.bar('party', 'Party bar', (k.bars || {}).party, 'none', 'Only words')}</section>
      ${host && Find}
      <section><h2>For everyone</h2>${!host && html`<p class="muted small">Picked by ${(ppl.find((q) => q.host) || {}).name || 'the host'}.</p>`}<${Check} on=${!!r.together} disabled=${!host || run || !!p.zero} onChange=${(v) => set({ together: v })}>Slower Peaks start first, so everyone is hot together<//><${Check} on=${!!r.same} disabled=${!host || run || !!p.zero} onChange=${(v) => set({ same: v })}>Same light on every Peak<//>
        ${r.same && html`<div class="lr"><span><b>Party light</b><small>${light ? light.name || light.style : 'None yet'}</small></span>${light ? html`<${Glow} g=${light} h=${28} run />` : html`<span class="muted small">Everyone keeps their own until one is picked</span>`}<span></span></div>${host && !run && !p.zero && html`<div class="row wrap" style="gap:8px">${[...s.peak.lights.map(tidy).filter(Boolean), ...LOOKS.map(([a, cs, st]) => fresh(cs, st, a))].slice(0, 24).map((g) => html`<button class="btn sm" aria-pressed=${String(!!light && light.name === g.name)} style=${light && light.name === g.name ? 'outline:2px solid var(--accent)' : ''} onClick=${() => { const o = JSON.parse(JSON.stringify(g)); delete o.raw; set({ light: { recipe: o, lamp: lampOf(o) } }); }}>${g.name || g.style}</button>`)}</div>`}<p class="muted small" style="margin-top:10px">It is only for this session. Your preset keeps its own light.</p>`}</section>`;
  }
  zones(c, up) {
    if (!c.bright || c.proxy) return null; const b = this.state.zb || c.bright; const set = (i) => (v) => { const all = [...b]; all[i] = v; this.setState({ zb: all }); clearTimeout(this.zt); this.zt = setTimeout(() => { this.act('bright', { all }); setTimeout(() => this.setState({ zb: null }), 1500); }, 150); };
    return html`<div style=${up ? '' : 'opacity:.55;pointer-events:none'}>${[['Glass', 2], ['Middle', 1], ['Base', 0], ['Logo', 3]].map(([n, i]) => this.range(n, b[i], 0, 255, Math.round(b[i] / 2.55) + '%', set(i)))}</div>`;
  }
  lights(s, k, up) {
    const c = k.copy; const mine = s.peak.lights.map(tidy).map((g, i) => [g, i]).filter((q) => q[0]); const pick = this.state.lib; const cur = pick !== undefined && pick !== null && mine.find((q) => q[1] === pick); const hot = k.now && k.now.hot;
    const put = (g, name) => html`<p class="muted small" style="margin:14px 0 8px">Put it on</p><div class="row wrap" style="gap:8px">${[...c.profiles.map((p, i) => [p.name, [i]]), ['All four', [0, 1, 2, 3]], ['Lantern', ['lantern']]].map(([n, to]) => html`<button class="btn sm" disabled=${!up || hot} onClick=${() => this.act('light', { to, light: lampOf(g) })}>${n}</button>`)}</div>`;
    const card = (g, name, sub, on, fn) => html`<button class=${on ? 'on' : ''} aria-pressed=${String(on)} onClick=${fn}><${Glow} g=${g} h=${44} n=${12} run=${on} /><b>${name}</b><small>${sub}</small></button>`;
    const say = (g) => g.style + ', ' + g.stops.length + (g.stops.length === 1 ? ' color' : ' colors'); const add = (g) => { this.keep((p) => { p.lights.unshift(g); }); this.setState({ lib: 0 }); };
    // The lights on the connected one, ready to keep and use on any other.
    const It = c.proxy ? 'Proxy' : 'Peak'; const seen = new Set(); const same = (g) => g.style + g.stops.map((q) => q.c); const have = new Set(mine.map((q) => same(q[0]))); const theirs = [...c.profiles.map((p) => [p.light, p.name]), [c.lantern, 'Lantern']].map(([li, n]) => [li && li.colors.length ? fromPeak(li, li.name || n) : null, n]).filter((q) => q[0]);
    const todo = theirs.map((q) => q[0]).filter((g) => !have.has(same(g)) && !seen.has(same(g)) && seen.add(same(g))); const take = (gs) => { this.keep((p) => { p.lights.unshift(...gs); }); this.setState({ lib: null }); };
    return html`<div class="row wrap" style="gap:10px"><button class="btn pink" onClick=${() => this.edit2(fresh(['#12e2a3', '#5b3bff', '#ff4fa3'], 'Fade', 'New light'), 'lib')}>Make a new light</button><button class="btn" onClick=${() => { const n = 2 + Math.floor(Math.random() * 5); const h = Math.random() * 360; const step = [30, 45, 60, 120, 150][Math.floor(Math.random() * 5)]; const st = STYLES.slice(1, 9); this.edit2(fresh(Array.from({ length: n }, (_, i) => unhsv((h + i * step) % 360, 0.65 + Math.random() * 0.35, 1)), st[Math.floor(Math.random() * st.length)], 'Surprise'), 'lib'); }}>Surprise me</button></div>
      <form class="row wrap" style="gap:10px;margin-top:12px" onSubmit=${(e) => { e.preventDefault(); const g = fromCode(this.state.code || ''); if (g) { add(g); this.setState({ code: '', codeBad: false }); } else this.setState({ codeBad: true }); }}><input class="grow" type="text" aria-label="Light code" placeholder="Paste a light code" value=${this.state.code || ''} onInput=${(e) => this.setState({ code: e.target.value, codeBad: false })} style="max-width:420px" /><button class="btn" type="submit">Add it</button></form>${this.state.codeBad && html`<p class="warn" role="status">That is not a Phoenix VR light code. It starts with PHX1-.</p>`}
      <section><h2>My lights</h2>${mine.length ? html`<div class="lib">${mine.map(([g, i]) => card(g, g.name || 'No name', say(g), pick === i, () => this.setState({ lib: pick === i ? null : i })))}</div>` : html`<p class="muted">Nothing here yet. Make a light, or start from one below.</p>`}
        ${cur && html`<div class="pkedit"><div class="row wrap"><h2 class="grow" style="margin:0">${cur[0].name || 'No name'}</h2><button class="btn sm" onClick=${() => this.edit2(cur[0], 'lib', cur[1])}>Edit</button><button class="btn sm" onClick=${() => { navigator.clipboard.writeText(codeOf(cur[0])); this.setState({ codeOk: Date.now() }); setTimeout(() => this.setState({ codeOk: 0 }), 2000); }}>${this.state.codeOk ? 'Copied' : 'Copy light code'}</button><button class="btn line sm" onClick=${() => { this.keep((p) => { p.lights.splice(cur[1], 1); }); this.setState({ lib: null }); }}>Delete</button></div>${put(cur[0])}</div>`}</section>
      ${theirs.length > 0 && html`<section><div class="row wrap"><h2 class="grow" style="margin:0">On your ${It} now</h2><button class="btn sm" disabled=${!todo.length} onClick=${() => take(todo)}>${todo.length ? 'Copy all to My lights' : 'All in My lights'}</button></div><p class="muted small">Click one to copy it to My lights. ${c.proxy ? 'From there it goes on any Proxy or Peak.' : 'From there it goes on any Peak.'}</p>
        <div class="lib">${theirs.map(([g, n]) => { const got = have.has(same(g)); return html`<button disabled=${got} onClick=${() => take([g])}><${Glow} g=${g} h=${44} n=${12} /><b>${n}</b><small>${got ? 'In My lights' : g.name !== n ? g.name : say(g)}</small></button>`; })}</div></section>`}
      <section><h2>Ready made</h2><div class="lib">${LOOKS.map(([n, cs, st]) => { const g = (this.ready = this.ready || {})[n] || (this.ready[n] = fresh(cs, st, n)); return card(g, n, say(g), false, () => this.edit2(g, 'lib')); })}</div></section>
      ${k.first && html`<section><h2>How your lights were</h2><p class="muted small">Copied on ${k.first.at}, the first time your ${It} connected. Click one to put it back.</p><div class="lib">${k.first.profiles.map((p, i) => { const g = fromPeak(p.light); return g && html`<button disabled=${!up || hot} onClick=${() => this.act('light', { to: [i], light: { raw: p.light.raw } })}><${Glow} g=${g} h=${44} n=${12} /><b>${p.name}</b><small>Put back</small></button>`; })}</div></section>`}`;
  }
  studio(s, k, up) {
    // A Proxy has 12 lights, so some of the 20 go together there.
    const { g, to, live, past = [] } = this.state; const c = k.copy; const It = c.proxy ? 'Proxy' : 'Peak'; const N = c.proxy ? 12 : 20; const which = (i) => Math.floor((i * N) / 20); const first = (i) => !i || which(i) !== which(i - 1); const sel = Math.min(this.state.sel || 0, g.stops.length - 1); const cur = g.stops[sel]; const hs = hsv(cur.c); if (this.hk && unhsv(...this.hk) === cur.c) { hs[0] = this.hk[0]; hs[1] = this.hk[1]; } const [h, sa, va] = hs; const [r, gg, b] = RG(cur.c); const part = PART.includes(g.style); const still = g.style === 'Steady'; const hot = k.now && k.now.hot;
    const col = (v) => this.gset('c' + sel, (x) => { x.stops[sel].c = v; }); const hv = (a, q, v) => { this.hk = [a, q, v]; col(unhsv(a, q, v)); }; const own = (x) => { if (!PART.includes(x.style)) x.style = 'Your own'; };
    const ops = { 'Add color': (x) => { const st = [...x.stops].sort((p, q) => p.at - q.at); let best = 0; let gap = -1; st.forEach((q, i) => { const w = (st[(i + 1) % st.length].at - q.at + 1) % 1 || 1; if (w > gap) { gap = w; best = i; } }); const q = st[best]; const even = st.every((z, i) => Math.abs(z.at - i / st.length) < 0.002); const n = { c: unhsv((hsv(q.c)[0] + 40) % 360, Math.max(0.6, hsv(q.c)[1]), Math.max(0.8, hsv(q.c)[2])), at: (q.at + gap / 2) % 1 }; if (even) { x.stops = evenly([...st.map((z) => z.c), n.c]); this.next = x.stops.length - 1; } else { x.stops.push(n); this.next = x.stops.length - 1; } },
      Duplicate: (x) => { x.stops.push({ c: cur.c, at: Math.min(0.995, cur.at + 0.04) }); this.next = x.stops.length - 1; }, Remove: (x) => { x.stops.splice(sel, 1); this.next = Math.max(0, sel - 1); }, Reverse: (x) => { const st = [...x.stops].sort((p, q) => p.at - q.at); const cs = st.map((q) => q.c).reverse(); x.stops = st.map((q, i) => ({ c: cs[i], at: q.at })); }, Shuffle: (x) => { const cs = x.stops.map((q) => q.c); for (let i = cs.length - 1; i > 0; i--) { const j = Math.floor(Math.random() * (i + 1)); [cs[i], cs[j]] = [cs[j], cs[i]]; } x.stops.forEach((q, i) => { q.c = cs[i]; }); }, 'Space evenly': (x) => { x.stops = evenly([...x.stops].sort((p, q) => p.at - q.at).map((q) => q.c)); } };
    const shape = { Together: () => 0, Wave: (i) => i * 5, Mirror: (i) => Math.abs(i - 9.5) * 10, Swirl: (i) => (i * 15) % 100, Sparkle: (i) => (i * 61.8) % 100, Random: () => Math.random() * 100 };
    const picture = (e) => { const f = e.target.files[0]; e.target.value = ''; if (!f) return; const im = new Image(); im.onload = () => { const q = document.createElement('canvas'); q.width = q.height = 48; const x = q.getContext('2d'); x.drawImage(im, 0, 0, 48, 48); URL.revokeObjectURL(im.src); const d = x.getImageData(0, 0, 48, 48).data; const bins = {}; for (let i = 0; i < d.length; i += 4) { if (d[i + 3] < 128) continue; const [a, u, v] = hsv(hexOf([d[i], d[i + 1], d[i + 2]])); if (v < 0.15) continue; const key = u < 0.15 ? 'w' + Math.round(v * 2) : Math.round(a / 24) % 15; const z = (bins[key] = bins[key] || [0, 0, 0, 0]); const w = 0.2 + u * v; z[0] += w; z[1] += d[i] * w; z[2] += d[i + 1] * w; z[3] += d[i + 2] * w; } const cs = Object.values(bins).sort((p, q) => q[0] - p[0]).slice(0, 6).map((z) => { const [a, u, v] = hsv(hexOf([z[1] / z[0], z[2] / z[0], z[3] / z[0]])); return unhsv(a, Math.min(1, u * 1.25), Math.max(0.75, v)); }); if (cs.length) { this.gset('pic' + Date.now(), (x2) => { x2.stops = evenly(cs); if (x2.style === 'Steady' && cs.length > 1) dress2(x2, 'Fade'); }); this.setState({ sel: 0 }); } }; im.onerror = () => URL.revokeObjectURL(im.src); im.src = URL.createObjectURL(f); };
    const num = (n, v, max, fn) => html`<label><span>${n}</span><input type="number" min="0" max=${max} value=${Math.round(v)} onChange=${(e) => fn(lim(e.target.value, 0, max, v))} /></label>`;
    const save = () => { const x = tidy(g); this.keep((p) => { if (to === 'lib' && this.state.gid !== undefined) p.lights[this.state.gid] = x; else p.lights.unshift(x); }); if (to !== 'lib' || this.state.gid === undefined) this.setState({ gid: 0, to: 'lib', from: to, saved: Date.now() }); else this.setState({ saved: Date.now() }); setTimeout(() => this.setState({ saved: 0 }), 2000); };
    const target = to === 'lib' ? this.state.from : to; const where = target === 'lantern' ? 'the lantern' : typeof target === 'number' ? c.profiles[target].name : '';
    return html`<div class="row wrap" style="gap:10px;margin-bottom:14px"><button class="btn sm" onClick=${() => { this.leave(); this.setState({ from: undefined }); }}>Back</button><input type="text" maxlength="30" aria-label="Light name" value=${g.name} placeholder="Name this light" onInput=${(e) => this.gset('name', (x) => { x.name = e.target.value; })} style="flex:1 1 200px;max-width:300px" /><span class="grow"></span><button class="btn sm" disabled=${!past.length} onClick=${() => { const p = [...past]; const q = p.pop(); this.gk = ''; this.setState({ g: q, past: p, sel: 0 }, () => this.show()); }}>Undo</button></div>
      <div class="stage"><${Glow} big g=${g} h=${84} run=${!this.state.paused} pull=${this.state.pull} label="How your light looks" /><div class="row wrap" style="gap:10px"><button class="btn sm" onClick=${() => this.setState({ paused: !this.state.paused })}>${this.state.paused ? 'Play' : 'Pause'}</button>${g.inhale && html`<button class="btn sm" onPointerDown=${() => { this.setState({ pull: true }); addEventListener('pointerup', () => this.setState({ pull: false }), { once: true }); }}>Hold to inhale</button>`}<span class="grow"></span><${Check} on=${!!live} disabled=${!up || hot} onChange=${(v) => { this.setState({ live: v }, () => (v ? this.show() : this.act('calm'))); }}>Show it live on my ${It}<//></div></div>
      ${c.plain && html`<p class="warn" style="margin-top:12px">${c.proxy ? 'A Proxy takes one plain color per preset here.' : "Your Peak's software takes one plain color per preset. Update it in the Puffco app for the rest."}</p>`}
      <section><h2>Animation</h2><div class="anims">${STYLES.map((n) => html`<button aria-pressed=${String(n === g.style)} disabled=${(c.plain && n !== 'Steady') || (PART.includes(n) && c.api < 27 && !c.proxy)} onClick=${() => this.gset('style' + Date.now(), (x) => { if (n === 'Your own') x.style = n; else dress2(x, n); })}>${n}</button>`)}</div></section>
      <section><div class="row wrap"><h2 class="grow" style="margin:0">Colors</h2><span class="small muted">${still ? 'Steady uses the first color' : g.stops.length + (g.stops.length === 1 ? ' color' : ' colors') + ', up to 32'}</span></div>
        <div class="track" onDblClick=${(e) => { if (g.stops.length >= 32 || still) return; const w = e.currentTarget.getBoundingClientRect(); const at = lim((e.clientX - w.left) / w.width, 0, 0.995, 0); const tb = table(g); this.gset('add' + Date.now(), (x) => { x.stops.push({ c: tb[Math.floor(at * tb.length)], at }); }); this.setState({ sel: g.stops.length }); }}><${Glow} g=${{ ...g, bright: 255 }} h=${40} flat n=${part || still ? g.stops.length : 60} label="Color bar" />
          ${g.stops.map((q, i) => html`<button class=${i === sel ? 'on' : ''} aria-label=${'Color ' + (i + 1) + ', ' + q.c} style=${`left:${(part ? (i + 0.5) / g.stops.length : q.at) * 100}%;background:${q.c}`} onKeyDown=${(e) => { const d = { ArrowLeft: -0.01, ArrowRight: 0.01 }[e.key]; if (d && !part) { e.preventDefault(); this.gset('at' + i, (x) => { x.stops[i].at = lim(q.at + d, 0, 0.995, 0); }); } if (e.key === 'Delete' && g.stops.length > 1) this.gset('del' + Date.now(), (x) => { x.stops.splice(i, 1); }); }}
            onPointerDown=${(e) => { e.preventDefault(); this.setState({ sel: i }); if (part || still) return; const w = e.currentTarget.parentElement.getBoundingClientRect(); const x0 = e.clientX; let on = false; const go = (m) => { if (!on && Math.abs(m.clientX - x0) < 4) return; on = true; this.gset('at' + i, (x) => { x.stops[i].at = lim((m.clientX - w.left) / w.width, 0, 0.995, 0); }); }; const off = () => { removeEventListener('pointermove', go); removeEventListener('pointerup', off); }; addEventListener('pointermove', go); addEventListener('pointerup', off); }}></button>`)}</div>
        <div class="row wrap" style="gap:8px;margin-top:40px">${Object.keys(ops).map((n) => html`<button class="btn sm" disabled=${(['Add color', 'Duplicate'].includes(n) && g.stops.length >= 32) || (!['Add color', 'Duplicate'].includes(n) && g.stops.length < 2) || (still && n !== 'Remove')} onClick=${() => { this.next = undefined; this.gset(n + Date.now(), ops[n]); if (this.next !== undefined) this.setState({ sel: this.next }); }}>${n}</button>`)}</div></section>
      <section class="pkpick"><div><div class="pksv" style=${`background:linear-gradient(to top,#000,transparent),linear-gradient(to right,#fff,hsl(${h} 100% 50%))`} onPointerDown=${drag((x, y) => hv(h, x, 1 - y))}><i style=${`left:${sa * 100}%;top:${(1 - va) * 100}%;background:${cur.c}`}></i></div><div class="pkhue" onPointerDown=${drag((x) => hv(Math.min(359.9, x * 360), sa || 1, va || 1))}><i style=${`left:${h / 3.6}%`}></i></div></div>
        <div class="pknum"><label class="pkw"><span>Hex</span><input type="text" maxlength="7" value=${cur.c.toUpperCase()} onChange=${(e) => { let v = e.target.value.trim(); if (!v.startsWith('#')) v = '#' + v; if (HEX.test(v)) col(v.toLowerCase()); else e.target.value = cur.c.toUpperCase(); }} /></label>${num('Red', r, 255, (v) => col(hexOf([v, gg, b])))}${num('Green', gg, 255, (v) => col(hexOf([r, v, b])))}${num('Blue', b, 255, (v) => col(hexOf([r, gg, v])))}${num('Hue', h, 359, (v) => hv(v, sa, va))}${num('Saturation', sa * 100, 100, (v) => hv(h, v / 100, va))}${num('Brightness', va * 100, 100, (v) => hv(h, sa, v / 100))}
          ${window.EyeDropper && html`<button class="btn sm pkw" onClick=${() => new window.EyeDropper().open().then((q) => { const m = q.sRGBHex.startsWith('#') ? q.sRGBHex : hexOf(q.sRGBHex.match(/\d+/g).map(Number)); col(m.toLowerCase()); }).catch(() => {})}>Pick from my screen</button>`}${!QUEST && html`<label class="btn sm pkw pkfile">Use colors from a picture<input type="file" accept="image/*" onChange=${picture} /></label>`}</div></section>
      <section><h2>Goes well with it</h2><div class="pkcol">${[...new Set([15, 30, 60, 120, 150, 180, 210, 240, 300, 330].map((d) => unhsv((h + d) % 360, sa, va)))].map((q) => html`<button title=${q} aria-label=${'Use ' + q} style=${'background:' + q} onClick=${() => col(q)}></button>`)}</div>
        <h2 style="margin-top:18px">My colors</h2><div class="pkcol">${s.peak.colors.map((q) => html`<button title=${QUEST ? q : q + '. Right-click to remove'} aria-label=${'Use ' + q} style=${'background:' + q} onClick=${() => col(q)} onContextMenu=${(e) => { e.preventDefault(); this.keep((p) => { p.colors = p.colors.filter((z) => z !== q); }); }}></button>`)}<button class="btn sm pksave" disabled=${s.peak.colors.includes(cur.c)} onClick=${() => this.keep((p) => { p.colors.push(cur.c); })}>Save this color</button>${QUEST && s.peak.colors.includes(cur.c) && html`<button class="btn sm" onClick=${() => this.keep((p) => { p.colors = p.colors.filter((z) => z !== cur.c); })}>Remove this color</button>`}</div>${s.peak.colors.length > 0 && !QUEST && html`<p class="muted small" style="margin-top:8px">Right-click a saved color to remove it.</p>`}</section>
      ${!still && html`<section><h2>Movement</h2>${part ? html`${this.range('Speed', g.pace, 0, 100, g.pace + '%', (v) => this.gset('pace', (x) => { x.pace = v; }))}${this.range('Fewest at once', g.few, 1, 12, g.few, (v) => this.gset('few', (x) => { x.few = v; x.many = Math.max(v, x.many); }))}${this.range('Most at once', g.many, 1, 16, g.many, (v) => this.gset('many', (x) => { x.many = v; x.few = Math.min(v, x.few); }))}${this.range('Shortest', g.short, 1, 16, g.short, (v) => this.gset('short', (x) => { x.short = v; x.long = Math.max(v, x.long); }))}${this.range('Longest', g.long, 1, 24, g.long, (v) => this.gset('long', (x) => { x.long = v; x.short = Math.min(v, x.short); }))}${this.range('New ones appear', g.often, 0.1, 10, +g.often.toFixed(1), (v) => this.gset('often', (x) => { x.often = v; }), 'Higher means more often', 0.1)}${this.range('Glow behind it', g.glow, 0, 100, Math.round(g.glow) + '%', (v) => this.gset('glow', (x) => { x.glow = v; }))}${this.range('Softness', g.soft, 0.5, 6, +g.soft.toFixed(1), (v) => this.gset('soft', (x) => { x.soft = v; }), '', 0.1)}`
        : html`${this.range('Speed', g.speed, 0, 255, Math.round(g.speed), (v) => this.gset('speed', (x) => { x.speed = v; }), 'Zero stands still')}${this.range('Blend', 100 - g.hold, 0, 100, Math.round(100 - g.hold) + '%', (v) => this.gset('hold', (x) => { x.hold = 100 - v; own(x); }), 'Hard cuts or a smooth melt')}<div class="lr"><span><b>Pattern</b></span><div style="grid-column:span 2">${this.segs(MOVES.map((m) => m[0]), (MOVES.find((m) => m[1] === g.anim) || MOVES[0])[0], (n) => this.gset('anim' + n, (x) => { x.anim = MOVES.find((m) => m[0] === n)[1]; own(x); }))}</div></div><${Check} on=${g.back} onChange=${(v) => this.gset('back', (x) => { x.back = v; own(x); })}>Play it backwards<//>`}</section>
      <section><h2>When you inhale</h2><${Check} on=${g.inhale} onChange=${(v) => this.gset('inhale', (x) => { x.inhale = v; })}>React to my inhale<//>${g.inhale && !part && html`${this.range('Speed at rest', g.rest, 0, 255, Math.round(g.rest), (v) => this.gset('rest', (x) => { x.rest = v; }))}${this.range('Speed on a full pull', g.pull, 0, 255, Math.round(g.pull), (v) => this.gset('pull', (x) => { x.pull = v; }))}`}</section>
      ${!part && html`<section><h2>Each light</h2><p class="muted small">All ${N} lights play the same colors. Drag one up to start it later, and waves and swirls appear.${live ? ' Click a number to see which light it is.' : ''}</p>
        <div class="row wrap" style="gap:8px;margin:12px 0 14px">${Object.keys(shape).map((n) => html`<button class="btn sm" onClick=${() => this.gset('shape' + Date.now(), (x) => { x.each = x.each.map((_, i) => shape[n](i)); own(x); })}>${n}</button>`)}</div>
        <div class="each" style=${`grid-template-columns:repeat(${N},1fr)`} onPointerDown=${(e) => { if (e.target.closest('small')) return; drag((x, y) => { const i = Math.min(N - 1, Math.floor(x * N)); this.gset('each', (z) => { z.each = z.each.map((q, j) => (which(j) === i ? Math.round((1 - y) * 100) : q)); own(z); }); })(e); }}>${g.each.filter((_, i) => first(i)).map((v) => html`<span><i style=${`height:${Math.max(4, v)}%`}></i></span>`)}</div><div class="eachn" style=${`grid-template-columns:repeat(${N},1fr)`}>${g.each.slice(0, N).map((_, i) => html`<button disabled=${!live} aria-label=${'Find light ' + (i + 1)} onClick=${() => this.act('show', { light: { kind: 'steps', table: [...Array(5).fill('#ffffff'), ...Array(5).fill('#000000')], offset: EACH0().map((q, j) => (which(j) === i ? 0 : 20480)), speed: 0, rest: 0, pull: 0, anim: 1, num: 0, den: 1, bright: 255 } })}>${i + 1}</button>`)}</div></section>`}`}
      <section><h2>Brightness</h2>${!part && this.range('This light', g.bright, 0, 255, Math.round(g.bright / 2.55) + '%', (v) => this.gset('bright', (x) => { x.bright = v; }))}${this.zones(c, up)}<p class="muted small" style="margin-top:8px">${c.proxy ? '' : 'Glass, middle, base and logo count for every light on your Peak.'}</p></section>
      <div class="pkbar">${where && html`<button class="btn pink" disabled=${!up || hot} onClick=${() => { this.setState({ live: false }); this.act('light', { to: [target], light: lampOf(g) }); }}>Save to ${where}</button>`}<button class=${where ? 'btn' : 'btn pink'} onClick=${save}>${this.state.saved ? 'Saved' : to === 'lib' && this.state.gid !== undefined ? 'Save' : 'Save to My lights'}</button><span class="grow"></span>${!up && html`<span class="muted small">Connect your ${It} to put lights on it</span>`}</div>`;
  }
  crew() {
    return html`
      <section style="max-width:760px"><p style="font-size:17px;line-height:1.55;max-width:60ch">You found it. These are the people who flew with Phoenix VR first. They tried the early builds, found the bugs and made it better for everyone after them.</p></section>
      <section style="max-width:760px"><div class="crew">${CREW.map(([n, w]) => html`<div><${Svg} d=${FLAME} size=${22} w=${1.7} color="var(--accent)" /><span><b>${n}</b><small>${w}</small></span></div>`)}</div></section>
      <section style="max-width:760px"><p class="muted">Made by KovaSmokes. Thank you for being early.</p></section>`;
  }
  updates(s, l) {
    const u = l.update; const mb = (n) => (n / 1048576).toFixed(1); const busy = u.phase === 'checking' || u.phase === 'downloading' || u.phase === 'installing'; const next = u.phase === 'downloading' || u.phase === 'installing' || u.phase === 'ready';
    const ago = u.ago < 60 ? 'just now' : u.ago < 3600 ? Math.floor(u.ago / 60) + ' min ago' : Math.floor(u.ago / 3600) + ' h ago';
    const [title, sub, tone] = {
      checking: ['Checking for updates', 'Asking GitHub for the newest version'],
      latest: ['You have the latest version', u.msg || 'Checked ' + ago, 'good'],
      downloading: ['Updating to ' + u.to, QUEST ? 'Your headset asks before it installs. Your settings are kept.' : 'Phoenix VR will close and open again by itself. Your settings are kept.'],
      installing: ['Updating to ' + u.to, 'Phoenix VR will close and open again by itself. Your settings are kept.'],
      ready: [`Version ${u.to} is ready`, u.msg || 'Your Quest asks before it installs an app. Press Update there, then open Phoenix VR again.', u.msg ? 'bad' : ''],
      updated: ['Updated to ' + l.version, QUEST ? 'Your settings were kept.' : 'The old version is gone and your settings were kept.', 'good'],
      error: ['Could not update', (u.msg || 'Something went wrong') + '. Nothing was changed, and this version still works.', 'bad']
    }[u.phase] || ['Not checked yet', 'Press Check for updates to look for a new version'];
    const groups = []; let g = null;
    for (const x of ((next ? u.notes : this.news) || '').split(/\r?\n/)) { const h = /^###\s+(.+)/.exec(x); const b = /^[-*]\s+(.+)/.exec(x); if (h) { if (h[1].trim() === 'Download') break; g = [h[1].trim(), []]; groups.push(g); } else if (b && g) g[1].push(b[1].replace(/[`*]/g, '')); }
    return html`
      <section style="max-width:760px">
        <div class="row wrap" style="gap:20px"><div class="grow"><div class="muted small">Installed</div><div style="font-size:44px;line-height:1.15;font-weight:600">${l.version}</div></div>
          ${u.phase === 'ready' ? html`<button class="btn pink" onClick=${() => send('update_install')}>Install</button>` : !next && html`<button class="btn" disabled=${busy} onClick=${() => send('update_check')}>${u.phase === 'error' ? 'Try again' : 'Check for updates'}</button>`}</div>
        <div role="status"><div style=${`margin-top:16px;font-size:17px;font-weight:600${tone ? `;color:var(--${tone})` : ''}`}>${title}</div><p class="muted" style="margin-top:4px">${sub}</p></div>
        ${(u.phase === 'downloading' || u.phase === 'installing') && html`<div style="margin-top:18px"><div role="progressbar" aria-label="Download" aria-valuenow=${Math.round(100 * u.done / (u.total || 1))} style="height:6px;border-radius:3px;overflow:hidden;background:var(--rail)"><div style=${`height:100%;width:${100 * u.done / (u.total || 1)}%;background:var(--accent)`}></div></div><div class="row small muted" style="margin-top:10px"><span class="grow">${u.phase === 'installing' ? 'Replacing the old version' : 'Downloading'}</span><span>${mb(u.done)} of ${mb(u.total)} MB</span></div></div>`}
        <div style="margin-top:22px;border-top:1px solid var(--line);padding-top:14px"><${Check} on=${s.auto_update} onChange=${(v) => this.edit((x) => { x.auto_update = v; })}>${QUEST ? 'Look for updates automatically' : 'Update automatically'}<//><p class="muted small" style="margin-top:2px">${QUEST ? 'Looks each time Phoenix VR opens. Your Quest still asks before installing.' : 'Also looks for updates each time Phoenix VR opens.'}</p></div>
      </section>
      ${groups.some((x) => x[1].length) && html`<section style="max-width:760px"><h2>What's new in ${next ? u.to : l.version}</h2>${groups.filter((x) => x[1].length).map(([h, a]) => html`<h3 class="muted" style="font-size:14px;font-weight:500;margin:14px 0 6px">${h}</h3><ul style="margin:0;padding-left:20px;line-height:1.7">${a.map((x) => html`<li>${x}</li>`)}</ul>`)}</section>`}`;
  }
  // The Messages page. The cards themselves are in pages/chatbox.js.
  sets(s, l) { return html`<${CbMessages} app=${this} s=${s} l=${l} />`; }
  status(s, l) { return html`<${CbAway} app=${this} s=${s} l=${l} />`; }
}
