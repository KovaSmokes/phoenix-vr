const { html, render, Component } = window.htmPreact;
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
  world: ['VRChat radar', '#8bddb5', '#ff94b8', 'The world you are in, how full it is, and who joins or leaves.', ['world', 'people', 'type', 'region']],
  fps: ['VR performance', '#f2b56b', '#86c8f7', 'Frame rate and dropped frames, straight from SteamVR.', ['fps', 'dropped']],
  battery: ['VR gear battery', '#b7e36f', '#f3f1ea', 'Charge left in your headset, controllers and trackers.', ['headset', 'left', 'right', 'waist']],
  net: ['Network', '#a9b8ff', '#ff94b8', 'Your download and upload speed, live.', ['down', 'up']],
  tiktok: ['TikTok', '#f7a8cf', '#7fdfe0', 'Your viewers, gifts and new followers while you are live.', ['viewers', 'likes', 'new follower', 'gift'], [['Viewers', 'tt_v'], ['Likes', 'tt_l'], ['Gifts', 'tt_g'], ['Followers', 'tt_f']]],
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
const PAGES = [['blocks', 'Features', 'M4 6h16M4 12h16M4 18h16'], ['heart', 'Heart rate', ICON.heart], ['status', 'Status', ICON.status], ['layouts', 'Layouts', 'M4 4h16v6H4zM4 14h7v6H4zM15 14h5v6h-5z'], ['themes', 'Themes', 'M12 3a9 9 0 1 0 0 18c1.500 0 2-1 1.500-2.200-.6-1.500.4-2.800 2-2.800H18a3 3 0 0 0 3-3c0-5.500-4-10-9-10zM7.500 11.500h.01M10 7.500h.01M15 7.500h.01'], ['options', 'Options', 'M4 7h9M17 7h3M4 17h3M11 17h9M15 4.500v5M9 14.500v5'], ['updates', 'Updates', 'M20 11a8 8 0 0 0-14.300-4L4 9M4 4v5h5M4 13a8 8 0 0 0 14.300 4L20 15M20 20v-5h-5']];
// The people who tried Phoenix VR first. The tab shows after seven clicks on the logo.
const FLAME = 'M12 3c3.500 3 5.500 6 5.500 9.500a5.500 5.500 0 0 1-11 0C6.500 10.500 7.500 9 9 7.500c.3 1.700 1 2.700 2 3.200C10.700 8 11 5.500 12 3z';
const CREW = [['swag1500', 'Early tester'], ['magicman', 'Early tester'], ['Wraith', 'Early tester'], ['glitchedking', 'Early tester']];
const SECRET = ['crew', 'First flight', FLAME];
const HOT = [['afk', 'Go AFK', 'Press again to come back'], ['mic', 'Toggle mic', 'Mutes and unmutes you in VRChat'], ['next', 'Next status', 'Skips to your next status message'], ['send', 'Chatbox on or off', 'Stops sending to VRChat, or starts again'], ['play', 'Play or pause', 'Whatever is playing on your PC'], ['skip', 'Skip song', 'Goes to the next song'], ['fav', 'Favorite song', 'Adds or removes a heart on the song in Spotify']];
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
const NO_PC = ['z_vr', 'g_fps', 'g_drop', 'g_quiet', 'g_con', 'g_trk', 'l_own', 'l_dir', 'l_dk', 'l_vr', 'm_who'];
const forQuest = (all, s) => all.filter((x) => !x.soon && (!x.feats.length || x.feats.some((f) => s.features.some((y) => y.id === f)))).map((x) => ({ ...x, name: x.id === 'gear' ? 'Headset battery' : x.name, feats: x.feats.filter((f) => s.features.some((y) => y.id === f)), groups: x.groups.map((g) => ({ ...g, help: (g.help || '').replace('this PC', 'this headset'), items: g.items.filter((i) => !NO_PC.includes(i.k)).map((i) => (i.k === 'sp_vol' ? { ...i, label: 'Volume ★' } : i)) })).filter((g) => g.items.length) }));
const wearHeadset = () => {
  if (QUEST) return; QUEST = true;
  document.body.classList.add('hs');
  F.battery[0] = 'Headset battery'; F.battery[3] = 'The charge left in your headset.'; F.battery[4] = ['headset'];
  F.spotify[3] = 'The song playing in Spotify. No sign-in.';
  F.music[3] = 'Shows what is playing on this headset, including Spotify.';
  if (window.ipc && window.ipc.copy) Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText: (x) => { window.ipc.copy(x); return Promise.resolve(); } } });
};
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
      if (l.quest) wearHeadset();
      if (l.news) { this.news = l.news; delete l.news; }
      // The first thing to show after an update is what changed.
      if (l.update.phase === 'updated' && !this.told) { this.told = true; n.tab = 'updates'; }
      if (l.settings) { n.s = l.settings; delete l.settings; }
      if (l.schema) { this.schema = l.schema.filter((x) => !x.hidden); if (l.quest) this.schema = forQuest(this.schema, n.s || this.state.s); if (!l.quest) this.schema.splice(this.schema.findIndex((x) => x.id === 'away') + 1, 0, { id: 'hotkeys', name: 'Hotkeys', group: 'You', groups: [], feats: [] }); this.def = {}; l.schema.forEach((x) => x.groups.forEach((g) => g.items.forEach((i) => { this.def[i.k] = i.v; }))); delete l.schema; }
      this.setState(n);
    };
    // The secret tab is only there until the app is closed, also when closing only sends it to the tray.
    window.shut = () => this.setState({ found: false, lit: false, tab: this.state.tab === 'crew' ? 'blocks' : this.state.tab });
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
      <nav class="nav" aria-label="Pages"><div class="brand" onClick=${() => this.tap()}><span class=${"art" + (this.state.lit ? " lit" : "")}><img src="logo.png" alt="" /></span><strong>Phoenix VR</strong></div>
        ${(this.state.found ? [...PAGES, SECRET] : PAGES).map(([id, name, d]) => html`<button class=${tab === id ? 'on' : ''} title=${name} aria-current=${tab === id ? 'page' : 'false'} onClick=${() => { this.setState({ tab: id }); if (id === 'updates') send('update_tab'); }}><${Svg} d=${d} size=${18} w=${1.8} /><span>${name}</span>${id === 'heart' && html`<em class="beta">Beta</em>`}${id === 'updates' && l.update.phase === 'ready' && html`<em class="beta">New</em>`}</button>`)}</nav>
      <main class=${tab === 'options' ? 'page split' : 'page'} key=${tab}>${tab !== 'options' && html`<h1>${[...PAGES, SECRET].find((p) => p[0] === tab)[1]}${tab === 'heart' && html` <em class="beta">Beta</em>`}</h1>`}${tab === 'blocks' ? this.features(s, l) : tab === 'heart' ? this.heart(s, l) : tab === 'status' ? this.status(s, l) : tab === 'layouts' ? this.layouts(s, l) : tab === 'themes' ? this.themes(s) : tab === 'updates' ? this.updates(s, l) : tab === 'crew' ? this.crew() : this.options(s, l)}</main>
      ${this.side(s, l)}
      ${this.state.lit && html`<div class="egg" role="status"><${Svg} d=${FLAME} size=${20} w=${1.8} color="var(--accent)" />Secret tab found</div>`}
    </div>`;
  }
  features(s, l) {
    const off = s.features.filter((f) => !f.on && !LATER[f.id]); const live = s.features.filter((f) => f.on && !LATER[f.id]); const later = s.features.filter((f) => LATER[f.id]);
    return html`
      <section class="feats">${live.map((f) => this.row(f, s, l))}${!live.length && html`<p class="muted">Nothing is on. Turn on a feature below.</p>`}</section>
      ${off.length > 0 && html`<section><h2 class="quiet">Off</h2><div class="offs">${off.map((f) => html`<div class="feat in" key=${f.id}><span style="opacity:.6;display:flex"><${Art} id=${f.id} /></span><span class="grow muted">${F[f.id][0]}</span><button class="link" aria-label=${'Options for ' + F[f.id][0]} onClick=${() => this.more(f.id)}>Options</button><${Switch} on=${false} label=${F[f.id][0]} onClick=${() => this.flip(f.id)} /></div>`)}</div></section>`}
      ${later.length > 0 && html`<section><h2 class="quiet">Coming soon</h2><div class="row wrap muted" style="gap:10px 28px">${later.map((f) => html`<span class="row" key=${f.id}><span style="opacity:.5;display:flex"><${Art} id=${f.id} size=${22} /></span>${F[f.id][0]}</span>`)}</div></section>`}
      <section class="foot"><div class="row wrap"><span class="cap">Quick setups</span><div class="seg">${SCENES.map(([id, name, use]) => html`<button aria-pressed=${s.scene === id} onClick=${() => this.edit((n) => { n.scene = id; n.features.forEach((f) => { f.on = use.includes(f.id) || (f.id === 'spotify' && f.on && use.includes('music')); if (f.on) f.hidden = false; }); })}>${name}</button>`)}</div></div>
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
        <div class="row wrap">${QUEST ? '' : VRONLY.includes(f.id) ? html`<span class="muted">Only shows while you are in VR</span>` : html`<div class="seg" role="group" aria-label="When to show it">${where.map(([n, d, v]) => html`<button aria-pressed=${f.desk === d && f.vr === v} onClick=${() => this.feat(f.id, (y) => { y.desk = d; y.vr = v; }, true)}>${n}</button>`)}</div>`}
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
    if (id === 'fps' || id === 'battery') return QUEST ? 'Reading the battery' : !l.vrInfo ? 'Waiting for SteamVR' : id === 'battery' ? (l.gear ? 'Nothing is low' : 'No batteries found') : 'All good';
    if (id === 'sound') return 'Waiting for a sound';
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
    const name = `${gone ? 'message' : HOT.find((x) => x[0] === id)[1]}`;
    if (this.state.pick === id) return html`<span class="keys" role="status">${(this.state.held || []).length ? this.state.held.join(' + ') + ' +' : 'Press the keys you want'}</span><button class="btn" onClick=${() => this.drop()}>Cancel</button>`;
    return html`${k ? html`<button class="btn keyb" title="Change this hotkey" aria-label=${`Change the hotkey for ${name}, now ${k}`} onClick=${() => this.pick(id)}>${k}</button>` : html`<button class="btn line" aria-label=${'Set a hotkey for ' + name} onClick=${() => this.pick(id)}>Set hotkey</button>`}${(k || gone) && html`<button class="btn sq line" title="Remove" aria-label=${'Remove the ' + (gone ? 'message' : 'hotkey for ' + name)} onClick=${gone || (() => send('key_set', { id, keys: '' }))}><${Svg} d="M6 6l12 12M18 6L6 18" size=${16} /></button>`}
      ${l.keys.msg && l.keys.at === id ? html`<p class="warn" role="status">${l.keys.msg}</p>` : l.keys.bad.includes(id) && html`<p class="warn" role="status">Another app is using ${k} right now, so it does nothing here.</p>`}`;
  }
  extra(id, s, l) {
    if (id === 'hotkeys') return html`
      <section class="optcard"><h3>Your hotkeys</h3><p class="muted small">They work anywhere, even inside VRChat. Press a hotkey here to change it.</p>
        ${HOT.map(([a, n, h]) => html`<div class="hk" key=${a}><span class="grow"><b>${n}</b><small>${h}</small></span>${this.keys(a, s.keys[a], l)}</div>`)}</section>
      <section class="optcard"><h3>Say your own message</h3><p class="muted small">Shows your words in the chatbox for 30 seconds, instead of your features.</p>
        ${s.says.map((m) => html`<div class="hk" key=${m.id}><input type="text" class="grow" maxlength="144" aria-label="Message" placeholder="Grabbing water, one sec" value=${m.text} onInput=${(e) => { const v = e.target.value; this.edit((x) => { x.says.find((y) => y.id === m.id).text = v; }); }} />${this.keys('say:' + m.id, m.keys, l, () => this.edit((x) => { x.says = x.says.filter((y) => y.id !== m.id); }))}</div>`)}
        <button class="btn light" style="margin-top:14px" onClick=${() => this.edit((x) => { x.says.push({ id: Math.random().toString(36).slice(2, 10), text: '', keys: '' }); })}>Add a message</button></section>`;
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
    if (id === 'sys' && l.quest) return html`<div><p class="muted small" style="margin:0 0 12px">This stops Phoenix VR and clears your chatbox.</p><button class="btn line" onClick=${() => send('quit')}>Stop Phoenix VR</button></div>`;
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
      return html`<label class="opt" key=${i.k}><span>${i.label}</span>${i.t === 'text' ? html`<input type="text" placeholder=${i.ph} value=${v} style=${i.k === 'sp_pline' ? 'width:360px' : ''} onInput=${(e) => this.setO(i.k, e.target.value)} />${i.k === 'l_dir' && html`<button class="btn" onClick=${(e) => { e.preventDefault(); send('browse_lyrics'); }}>Browse</button>`}`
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
        ${cur.id === 'hotkeys' ? extra : (['tiktok', 'spotify', 'lyrics'].includes(cur.id) || (l.quest && cur.id === 'music' && !l.access)) && html`<section class="optcard">${extra}</section>`}
        ${cur.groups.map((g) => html`<section class="optcard" key=${g.name}><h3>${g.name}</h3>${g.help && html`<p class="muted small">${g.help}</p>`}${g.items.map(item)}</section>`)}
        ${extra && !(['hotkeys', 'tiktok', 'spotify', 'lyrics'].includes(cur.id) || (l.quest && cur.id === 'music' && !l.access)) && html`<section class="optcard">${extra}</section>`}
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
  tap() {
    if (this.state.found) return;
    const now = Date.now(); this.taps = now - (this.tapped || 0) < 1500 ? this.taps + 1 : 1; this.tapped = now;
    if (this.taps < 7) return;
    this.taps = 0; this.setState({ found: true, lit: true }); setTimeout(() => this.setState({ lit: false }), 5000);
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
    const where = !s.sending ? 'Paused' : l.quest ? 'Running on your Quest' : !l.vrchat ? 'VRChat is not open' : l.vr ? 'Running in VR' : 'Running on desktop';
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
        <select aria-label="Away message" value=${s.away.msg} onChange=${(e) => { const v = e.target.value; this.edit((x) => { x.away.msg = v; }); }}>${s.away.messages.map((m) => html`<option value=${m} selected=${m === s.away.msg}>${m}</option>`)}</select>${!l.quest && html`<div class="row hkside"><span class="grow small muted">AFK hotkey</span>${this.keys('afk', s.keys.afk, l)}</div>`}</section>
      <div class="two"><button class=${'btn' + (this.state.reorder ? ' gold' : '')} aria-pressed=${this.state.reorder} onClick=${() => this.setState({ reorder: !this.state.reorder, tab: 'blocks', open: '' })}><${Svg} d=${ICON.net} size=${18} w=${1.8} />${this.state.reorder ? 'Done' : 'Reorder'}</button><button class="btn" onClick=${() => send('mic')}><${Svg} d=${ICON.voice} size=${18} w=${1.8} />Toggle mic</button></div>
      <hr />
      <div class="ends">${l.quest ? html`<${Check} on=${!window.ipc || !window.ipc.keeps || window.ipc.keeps()} onChange=${(v) => { window.ipc.keep(v); this.setState({}); }}>Keep running while VRChat is open<//>` : html`<${Check} on=${this.o('z_vr')} onChange=${(v) => this.setO('z_vr', v)}>Start with SteamVR<//><${Check} on=${s.close_to_tray} onChange=${(v) => this.edit((x) => { x.close_to_tray = v; })}>Close to tray<//>`}</div>
      <div class="row small muted" style="margin-top:auto"><span class="grow">Version ${l.version}</span><button class="link" style="color:var(--ink)" onClick=${() => send('logs')}>Open log</button></div>
    </aside>`;
  }
}
render(html`<${App} />`, document.getElementById('app'));
