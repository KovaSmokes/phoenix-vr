"use strict";
const $ = (id) => document.getElementById(id);

/* The chatbox. The limits and layouts are the app's own: 144 characters, 9 lines. */
const LIMIT = 144;
const LAYOUTS = [
  ["Plain", "", "", ""],
  ["Starlight", "〜〜〜〜〜〜", "★ ", " ★"],
  ["Phoenix", "🔥━━━━━━🔥", "", ""],
  ["Smoke sesh", "☁～～～～☁", "~ ", " ~"],
  ["Sweetheart", "♡･･♥･･♡", "♥ ", " ♥"],
  ["Moonlit", "🌙･☆･🌙", "☆ ", " ☆"],
  ["Framed", "╭────────╮", "", "", "╰────────╯"],
  ["Club lights", "■□■□■□■", "♫ ", " ♫"],
  ["Royal", "👑══════👑", "", ""],
  ["Sparkle", "✨･ﾟ･☆･ﾟ･✨", "", ""],
  ["Arrows", "", "» ", " «"],
  ["Brackets", "", "【", "】"]
].map(([name, top, left, right, bottom = top]) => ({ name, top, bottom, left, right }));

let bpm = 88, cpu = 31, gpu = 48;
const clock = () => new Date().toLocaleTimeString("en-US", { hour: "numeric", minute: "2-digit" });
/* Each line lists its wordings from longest to shortest. */
const LINES = [
  { id: "say", name: "Message", color: "--lav", on: true, text: () => [`💬 ${$("msg").value.trim()}`] },
  { id: "heart", name: "Heart rate", color: "--pink", on: true, text: () => [`${bpm % 2 ? "♡" : "♥"} ${bpm} ᵇᵖᵐ`] },
  { id: "music", name: "Music", color: "--coral", on: true, text: () => ["🎵 Night Drive ᵇʸ Sample Artist", "🎵 Night Drive"] },
  { id: "lyrics", name: "Lyrics", color: "--sky", on: false, text: () => ["♪ we keep the speakers turned down low", "♪ we keep the speakers"] },
  { id: "stats", name: "PC stats", color: "--yellow", on: false, text: () => [`ᶜᵖᵘ ${cpu}% ¦ ᵍᵖᵘ ${gpu}% ¦ ʳᵃᵐ 18.3ᵍᵇ`, `ᶜᵖᵘ ${cpu}% ¦ ᵍᵖᵘ ${gpu}%`] },
  { id: "time", name: "Time", color: "--mint", on: true, text: () => [`🕐 ${clock()}`] }
];
let layout = LAYOUTS[0], shown = new Set(LINES.filter((l) => l.on).map((l) => l.id));

function compose() {
  const rows = LINES.filter((l) => l.on && (l.id !== "say" || $("msg").value.trim())).map((l) => ({ l, words: l.text(), step: 0 }));
  const text = (r) => layout.left + r.words[r.step] + layout.right;
  const total = () => {
    const parts = rows.map(text);
    if (rows.length) { if (layout.top) parts.unshift(layout.top); if (layout.bottom) parts.push(layout.bottom); }
    return parts.join("\n").length;
  };
  let note = rows.length ? "Everything fits" : "Nothing is switched on";
  while (total() > LIMIT) {
    const long = rows.filter((r) => r.step < r.words.length - 1).sort((a, b) => text(b).length - text(a).length)[0];
    if (long) { long.step++; note = "Wording shortened to fit"; continue; }
    const cut = rows.findIndex((r) => r.l.id === "lyrics");
    const [gone] = rows.splice(cut < 0 ? rows.length - 1 : cut, 1);
    note = `${gone.l.name} left out to fit`;
  }
  return { rows: rows.map((r) => ({ id: r.l.id, color: r.l.color, text: text(r) })), total: total(), note };
}

function draw() {
  const { rows, total, note } = compose();
  const line = (text, fresh) => { const d = document.createElement("div"); d.textContent = text; if (fresh) d.className = "new"; return d; };
  const out = rows.map((r) => line(r.text, !shown.has(r.id)));
  if (rows.length) { if (layout.top) out.unshift(line(layout.top)); if (layout.bottom) out.push(line(layout.bottom)); }
  else out.push(line("…"));
  $("bubble").replaceChildren(...out);
  shown = new Set(rows.map((r) => r.id));
  $("count").textContent = `${total} / ${LIMIT}`;
  if ($("note").textContent !== note) $("note").textContent = note;
  for (const l of LINES) {
    const r = rows.find((x) => x.id === l.id);
    l.seg.style.width = r ? `${(r.text.length / LIMIT) * 100}%` : "0";
  }
}

for (const l of LINES) {
  l.seg = document.createElement("i"); l.seg.style.background = `var(${l.color})`; $("bar").append(l.seg);
  const b = document.createElement("button");
  b.type = "button"; b.textContent = l.name; b.style.setProperty("--c", `var(${l.color})`); b.setAttribute("aria-pressed", l.on);
  b.onclick = () => { l.on = !l.on; b.setAttribute("aria-pressed", l.on); draw(); };
  $("toggles").append(b);
}
LAYOUTS.forEach((y, i) => {
  const label = document.createElement("label"), input = document.createElement("input"), span = document.createElement("span");
  input.type = "radio"; input.name = "layout"; input.checked = !i; span.textContent = y.name;
  input.onchange = () => { layout = y; draw(); };
  label.append(input, span); $("layouts").append(label);
});
$("msg").oninput = draw;
$("controls").hidden = false;
draw();


/* Motion. It follows the system setting until someone presses the button. */
const root = document.documentElement, clamp = (v, a = 0, b = 1) => Math.max(a, Math.min(b, v)), all = (q) => [...document.querySelectorAll(q)];
let saved = null; try { saved = localStorage.getItem("motion"); } catch { /* private mode */ }
let calm = saved ? saved === "off" : matchMedia("(prefers-reduced-motion: reduce)").matches;

/* Headlines are cut into letters that spring in and dodge the pointer. */
const heads = all(".fly").map((h) => {
  h.setAttribute("aria-label", h.textContent); if (h.tagName === "H1" || h.tagName === "H2") h.setAttribute("role", "heading"), h.setAttribute("aria-level", h.tagName[1]);
  const letters = [];
  h.replaceChildren(...h.textContent.split(" ").flatMap((w, i) => {
    const word = document.createElement("span"); word.className = "word"; word.setAttribute("aria-hidden", "true");
    for (const ch of w) { const s = document.createElement("span"); s.className = "ch"; s.textContent = ch; word.append(s); letters.push({ s, x: 0, y: 0, vx: 0, vy: 0, a: 0, va: 0, r: Math.random() - .5 }); }
    return i ? [" ", word] : [word];
  }));
  return { h, letters, seen: 0 };
});
const sung = $("lyric").textContent.split(" ").map((w) => { const s = document.createElement("span"); s.textContent = w; return s; });
$("lyric").replaceChildren(...sung.flatMap((s, i) => (i ? [" ", s] : [s])));

const sky = $("sky"), bird = sky.querySelector(".bird"), led = sky.querySelector(".led"), head = sky.querySelector(".head"), chick = sky.querySelector(".chick"), egg = sky.querySelector(".egg"), whole = sky.querySelector(".whole"), pow = sky.querySelector(".pow"), shard = sky.querySelector(".shard"), shelf = $("features"), track = shelf.querySelector(".track"), hi = $("hi");
const eyes = all(".pupil").map((g) => ({ g, reach: g.closest(".panel") ? 11 : 9, x: 0, y: 0 })), spins = all(".spin"), runs = all(".run"), toys = all(".toy");
const nav = document.querySelector(".nav"), bar = () => nav.offsetHeight;
let vh = 0, vw = 0, travel = 0;
function measure() {
  vh = innerHeight; vw = innerWidth;
  const slide = !calm && vw > 820; shelf.classList.toggle("slide", slide);
  travel = slide ? track.scrollWidth - vw : 0; shelf.style.height = slide ? `${travel + vh - bar()}px` : ""; if (!slide) track.style.transform = "";
  wake();
}

const ptr = { x: innerWidth / 2, y: innerHeight / 2, sx: 0, sy: 0, in: false };
addEventListener("pointermove", (e) => { ptr.x = e.clientX; ptr.y = e.clientY; ptr.in = true; }, { passive: true });
document.addEventListener("pointerleave", () => { ptr.in = false; });
addEventListener("pointerup", (e) => { if (e.pointerType !== "mouse") ptr.in = false; });

/* The egg starts whole. Three knocks from inside spread the cracks, then the shell bursts and the chick is out.
   It plays when the page opens, again at the end, and when someone clicks the egg. */
const KNOCKS = [.8, 1.65, 2.4], BURST = 3.4, LAND = .98, cracks = all(".cracks path");
const add = (cls, d, fill, line) => { const e = document.createElementNS("http://www.w3.org/2000/svg", "path"); e.setAttribute("class", cls); e.setAttribute("d", d); e.style.fill = `var(${fill})`; e.setAttribute("stroke-width", line); return e; };
for (let i = 0; i < 16; i++) { const a = i / 16 * 6.283, s = 5 + Math.random() * 9; sky.querySelector(".shell").append(add("piece", `M${200 + Math.cos(a) * 95} ${175 + Math.sin(a) * 90}l${s} ${-s * .7} ${s * .8} ${s} ${-s * 1.3} ${s * .6}z`, i % 4 ? "--cream" : "--pink", 3.5)); }
const fluff = Array.from({ length: 8 }, (_, i) => { const el = add("fluff", "M2-3C10-14 36-17 58-2 50 1 47 5 41 8L37 5 35 11C24 14 10 12 2 3zM-12 1Q20-2 48-2M14-1L20-9M25-2L31-10M37-2L42-8M14 0L21 7M25-1L31 6", ["--coral", "--peach", "--butter"][i % 3], 3); sky.querySelector(".bird .art").insertBefore(el, egg); return { el, x: (i % 2 ? 1 : -1) * (120 + i * 17 + Math.random() * 20), rise: 90 + Math.random() * 110, fall: 32 + Math.random() * 22, ph: Math.random() * 6 }; });
const pieces = all(".piece").map((el, i) => { const b = el.getBBox(), dx = b.x + b.width / 2 - 200, dy = b.y + b.height / 2 - 215, d = Math.hypot(dx, dy) || 1, k = (i < 6 ? 440 : 640) * (.75 + Math.random() * .6); return { el, vx: dx / d * k * .85, vy: dy / d * k * .7 - 320, spin: (Math.random() - .5) * 1100 }; });
const ease = (v) => 1 - (1 - clamp(v)) ** 3;
let act = 0, up = 0, upV = 0, atEnd = false, playing = false;
function hatch(dt, end) {
  const top = hi.getBoundingClientRect().top / vh, seen = end ? top < .5 : scrollY < vh * .5, away = end ? top > .9 : scrollY > vh * .85;
  if (end !== atEnd || away) { atEnd = end; act = 0; up = upV = 0; playing = false; }
  if (seen) playing = true; if (playing) act += dt;
  let tilt = 0, hop = 0; KNOCKS.forEach((k, i) => { const t = act - k; if (t > 0 && t < .4) { const f = Math.exp(-t * 11) * (1 + i * .5); tilt += Math.sin(t * 52) * 5.5 * f * (i % 2 ? -1 : 1); hop += Math.sin(Math.min(1, t * 5) * Math.PI) * 7 * (1 + i * .4); } });
  const strain = act < BURST ? clamp((act - BURST + .75) / .75) : 0; tilt += Math.sin(act * 74) * 2.4 * strain;
  const swell = strain ** 3, open = act >= BURST, t = act - BURST;
  if (open) { upV = (upV + ((end ? 1.24 : 1.14) - up) * 210 * dt) * Math.exp(-dt * 9); up += upV * dt; }
  /* The leap, and the thump as he lands back in the shell. */
  const air = open ? clamp((t - .05) / (LAND - .05)) : 0, leap = 4 * air * (1 - air) * (vw / vh > 1.25 || end ? 96 : 84), thump = t > LAND ? Math.exp(-(t - LAND) * 7) * Math.sin((t - LAND) * 21) : 0;
  whole.style.opacity = open ? 0 : 1; shard.style.opacity = open ? clamp((t - .9) * 3) : 0;
  const grow = (from, len) => clamp((act - from) / len);
  [grow(KNOCKS[0], .12) * .45 + grow(KNOCKS[1], .14) * .55, grow(KNOCKS[1], .22), grow(KNOCKS[2], .16), grow(KNOCKS[2], .14), grow(KNOCKS[2] + .06, .18), grow(KNOCKS[2] + .1, .18)].forEach((v, i) => { cracks[i].style.strokeDashoffset = (1 - v).toFixed(3); cracks[i].style.opacity = v ? 1 : 0; });
  egg.style.transform = `translateY(${(-hop).toFixed(1)}px) rotate(${(tilt + ptr.sx * 2).toFixed(2)}deg) scale(${(1 + swell * .09 + thump * .09).toFixed(3)},${(1 - swell * .06 - thump * .11).toFixed(3)})`;
  chick.style.transform = `translateY(${((1 - up) * 124 - leap).toFixed(1)}px)`;
  sky.style.setProperty("--w", (end ? ease((t - .05) * 3.5) : ease((t - .05) * 3.5) * (1 - ease((t - 1.7) * 2))).toFixed(3));
  pow.style.opacity = open && t < .7 ? clamp((.7 - t) * 4) : 0; pow.style.transform = `scale(${(.35 + ease(t * 3.4) * .95).toFixed(3)}) rotate(${(t * 26).toFixed(1)}deg)`;
  for (const p of pieces) { const on = open && t < 1.8; p.el.style.opacity = on ? clamp((1.8 - t) * 3) : 0; if (on) p.el.style.transform = `translate(${(p.vx * t).toFixed(1)}px,${(p.vy * t + 520 * t * t).toFixed(1)}px) rotate(${(p.spin * t).toFixed(0)}deg)`; }
  for (const f of fluff) { const on = open && t < 7; f.el.style.opacity = on ? clamp(t * 6) * clamp((7 - t) * .8) : 0; if (on) f.el.style.transform = `translate(${(200 + f.x * ease(t * .9) + Math.sin(t * 1.9 + f.ph) * 18).toFixed(1)}px,${(170 - f.rise * ease(t * 1.3) + f.fall * Math.max(0, t - .5)).toFixed(1)}px) rotate(${(Math.sin(t * 1.9 + f.ph + 1) * 38 + f.x * .3).toFixed(1)}deg)`; }
}
sky.querySelector(".bird").addEventListener("click", () => { if (act > BURST + 1.3) { act = .3; up = upV = 0; } });

let raf = 0, last = 0, oldY = scrollY, vel = 0, roll = 0, slip = 0, tx = 0;
function frame(now) {
  raf = 0; if (calm) return;
  const dt = Math.min(.04, (now - last) / 1000 || .016); last = now;
  vel += (clamp((scrollY - oldY) / dt / 1600, -2.5, 2.5) - vel) * (1 - Math.exp(-dt * 7)); oldY = scrollY;
  const k = 1 - Math.exp(-dt * 8); ptr.sx += ((ptr.x / vw - .5) * 2 - ptr.sx) * k; ptr.sy += ((ptr.y / vh - .5) * 2 - ptr.sy) * k;

  /* The sky stays behind the page, and shows through again at the end. */
  const end = hi.getBoundingClientRect().top < vh, down = clamp(scrollY / vh);
  if (end || scrollY < vh * 1.1) {
    sky.style.setProperty("--mx", ptr.sx.toFixed(3)); sky.style.setProperty("--my", ptr.sy.toFixed(3)); sky.style.setProperty("--p", (end ? 0 : down).toFixed(3));
    led.style.transform = `translate(${(ptr.sx * 24).toFixed(1)}px,${(ptr.sy * 12).toFixed(1)}px)`;
    head.style.transform = `translate(${(ptr.sx * 9).toFixed(1)}px,${(ptr.sy * 7).toFixed(1)}px) rotate(${(ptr.sx * 5 + vel * 5).toFixed(2)}deg)`;
    hatch(dt, end);
  }
  sky.classList.toggle("end", end);

  slip = (slip + dt * (46 + Math.abs(vel) * 420)); roll += dt * (70 + vel * 700);
  runs.forEach((r, i) => { const w = r.scrollWidth / 3, x = slip % w; r.style.transform = `translateX(${(i ? x - w : -x).toFixed(1)}px) skewX(${(vel * -7).toFixed(2)}deg)`; });
  spins.forEach((s) => { s.style.transform = `rotate(${roll.toFixed(1)}deg)`; });

  const box = shelf.getBoundingClientRect(), near = box.top < vh && box.bottom > 0;
  if (near) {
    if (travel) { const want = clamp(bar() - box.top, 0, travel); tx += (want - tx) * (1 - Math.exp(-dt * 12)); if (Math.abs(want - tx) < .2) tx = want; track.style.transform = `translate3d(${(-tx).toFixed(1)}px,0,0)`; }
    const rects = toys.map((t) => t.getBoundingClientRect());
    toys.forEach((t, i) => { const c = rects[i], off = travel ? (c.left + c.width / 2 - vw / 2) / vw : (c.top + c.height / 2 - vh / 2) / vh; t.style.setProperty("--off", clamp(off, -1.2, 1.2).toFixed(3)); });
    const l = $("lyric").getBoundingClientRect(), t = (travel ? clamp((vw * .72 - l.left) / (vw * .75)) : clamp((vh * .85 - l.top) / (vh * .55))) * (sung.length + 1);
    sung.forEach((w, j) => { w.classList.toggle("on", j < t); w.classList.toggle("now", j < t && j + 1 >= t); });
    const spots = eyes.map((e) => e.g.getBoundingClientRect());
    eyes.forEach((e, i) => { const r = spots[i], dx = ptr.x - r.left - r.width / 2, dy = ptr.y - r.top - r.height / 2, d = Math.hypot(dx, dy) || 1, m = Math.min(1, d / 160) * e.reach; e.x += (dx / d * m - e.x) * k; e.y += (dy / d * m - e.y) * k; e.g.style.transform = `translate(${e.x.toFixed(1)}px,${e.y.toFixed(1)}px)`; });
  }

  for (const H of heads) {
    const b = H.h.getBoundingClientRect(), inView = b.top < vh * .9 && b.bottom > 0 && b.left < vw * .8 && b.right > 0;
    if (inView && !H.seen) H.seen = now; else if (!inView && (b.top > vh || b.left > vw)) H.seen = 0;
    if (!H.seen && !H.hid) { for (const l of H.letters) { l.y = 90; l.a = l.r * 120; l.vx = l.vy = l.va = 0; l.s.style.transform = "scale(0)"; } H.hid = true; }
    if (!H.seen) continue; H.hid = false;
    const R = Math.min(100, vw * .11), close = ptr.in && ptr.x > b.left - R && ptr.x < b.right + R && ptr.y > b.top - R && ptr.y < b.bottom + R;
    if (close || !H.home) H.home = H.letters.map((l) => { let x = l.s.offsetWidth / 2, y = l.s.offsetHeight / 2, n = l.s; while (n && n !== H.h) { x += n.offsetLeft; y += n.offsetTop; n = n.offsetParent; } return [x, y]; });
    H.letters.forEach((l, i) => {
      if (now - H.seen < i * 28) return;
      let fx = 0, fy = 0;
      if (close) { const dx = b.left + H.home[i][0] - ptr.x, dy = b.top + H.home[i][1] - ptr.y, d = Math.hypot(dx, dy) || 1, f = d < R ? (1 - d / R) ** 2 * 30 : 0; fx = dx / d * f; fy = dy / d * f; }
      const drag = Math.exp(-dt * 11); l.vx = (l.vx + (fx - l.x) * 260 * dt) * drag; l.vy = (l.vy + (fy - l.y) * 260 * dt) * drag; l.va = (l.va + (fx * .3 - l.a) * 200 * dt) * drag; l.x += l.vx * dt; l.y += l.vy * dt; l.a += l.va * dt;
      l.s.style.transform = Math.abs(l.x) + Math.abs(l.y) + Math.abs(l.a) + Math.abs(l.vy) < .1 ? "" : `translate(${l.x.toFixed(1)}px,${l.y.toFixed(1)}px) rotate(${l.a.toFixed(1)}deg)`;
    });
  }
  if (!document.hidden) wake();
}
function wake() { if (!raf && !calm) raf = requestAnimationFrame(frame); }

/* Poke a character and it squashes and throws a few symbols. */
for (const t of toys) t.addEventListener("pointerdown", (e) => {
  if (calm) return; const art = t.querySelector(".art"), r = t.getBoundingClientRect();
  art.animate([{ scale: "1 1" }, { scale: "1.16 .8" }, { scale: ".92 1.1" }, { scale: "1.04 .97" }, { scale: "1 1" }], { duration: 520, easing: "ease-out" });
  for (let i = 0; i < 7; i++) {
    const s = document.createElement("i"); s.className = "bit"; s.textContent = t.dataset.pop; s.style.left = `${e.clientX - r.left}px`; s.style.top = `${e.clientY - r.top}px`; t.append(s);
    const a = Math.PI * (1.1 + .8 * i / 6), d = 90 + Math.random() * 60, x = Math.cos(a) * d, y = Math.sin(a) * d;
    s.animate([{ transform: "translate(-50%,-50%) scale(.2)" }, { transform: `translate(calc(-50% + ${x}px),calc(-50% + ${y}px)) scale(1.1) rotate(${x / 3}deg)`, offset: .45 }, { transform: `translate(calc(-50% + ${x * 1.3}px),calc(-50% + ${y + 190}px)) scale(.5) rotate(${x}deg)`, opacity: 0 }], { duration: 900 + Math.random() * 300, easing: "cubic-bezier(.2,.7,.5,1)" }).onfinish = () => s.remove();
  }
});

function setCalm(on) {
  calm = on; root.classList.toggle("calm", on); $("motion").textContent = on ? "Start motion" : "Stop motion";
  if (on) { cancelAnimationFrame(raf); raf = 0; sky.classList.remove("end"); act = 0; up = upV = 0; sky.style.removeProperty("--w"); for (const e of [whole, pow, shard, ...pieces.map((p) => p.el), ...fluff.map((f) => f.el)]) { e.style.opacity = ""; e.style.transform = ""; } for (const e of [led, head, chick, egg, track, ...runs, ...spins, ...eyes.map((x) => x.g), ...heads.flatMap((H) => H.letters.map((l) => l.s))]) e.style.transform = ""; for (const t of toys) t.style.removeProperty("--off"); for (const v of ["--mx", "--my", "--p"]) sky.style.removeProperty(v); for (const H of heads) { H.seen = 0; H.hid = false; } }
  measure();
}
$("motion").hidden = false;
$("motion").onclick = () => { setCalm(!calm); try { localStorage.setItem("motion", calm ? "off" : "on"); } catch { /* private mode */ } };
addEventListener("resize", () => { for (const H of heads) H.home = null; measure(); }); addEventListener("scroll", () => { if (calm) sky.classList.toggle("end", hi.getBoundingClientRect().top < vh); wake(); }, { passive: true }); document.addEventListener("visibilitychange", wake);
document.fonts.ready.then(measure); setCalm(calm);

const tell = () => { for (const e of all(".bpm")) e.textContent = bpm; for (const e of all(".gpu")) e.textContent = gpu; for (const e of all(".clock")) e.textContent = clock(); root.style.setProperty("--beat", `${(60 / bpm).toFixed(2)}s`); };
tell();
setInterval(() => {
  if (calm || document.hidden) return;
  bpm = clamp(bpm + Math.round(Math.random() * 6 - 3), 78, 99); cpu = 27 + Math.round(Math.random() * 9); gpu = 44 + Math.round(Math.random() * 9); draw(); tell();
}, 1600);

/* The trailer opens over the page. Links straight to a folded section open it. */
const film = $("film"), reel = film.querySelector("video");
const play = () => { film.showModal(); reel.play().catch(() => {}); };
$("trailer").onclick = (e) => { e.preventDefault(); play(); };
film.onclose = () => reel.pause(); film.onclick = (e) => { if (e.target === film) film.close(); };
const unfold = () => { const el = location.hash.length > 1 && $(location.hash.slice(1)); if (el && el.tagName === "DETAILS") { el.open = true; el.scrollIntoView(); } };
addEventListener("hashchange", unfold); unfold(); if (location.hash === "#trailer") play();

/* Links follow whichever GitHub account the page is published from. */
let owner = "KovaSmokes", repo = "phoenix-vr";
if (location.hostname.endsWith(".github.io")) {
  owner = location.hostname.split(".")[0]; repo = location.pathname.split("/")[1] || repo;
  const home = `https://github.com/${owner}/${repo}`, set = (k, url) => document.querySelectorAll(`[data-${k}]`).forEach((a) => { a.href = url; });
  set("repo", home); set("zip", `${home}/releases/latest/download/PhoenixVR.zip`); set("apk", `${home}/releases/latest/download/PhoenixVR-Quest.apk`);
}
fetch(`https://api.github.com/repos/${owner}/${repo}/releases/latest`)
  .then((r) => (r.ok ? r.json() : Promise.reject()))
  .then((r) => { $("rel").textContent = `The latest version is ${r.tag_name.replace(/^v/, "")}, released ${new Date(r.published_at).toLocaleDateString([], { dateStyle: "long" })}.`; })
  .catch(() => {});
