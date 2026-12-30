// The meeting point for Phoenix VR parties. It passes names, readiness and temperatures between the people in one
// party and says when to start. It cannot heat anything: every Phoenix VR decides that for its own Peak.
import { DurableObject } from 'cloudflare:workers';

const LETTERS = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789'; // Nothing that is easy to mix up.
const CODE = /^[A-HJKMNP-Z2-9]{6}$/;
const MOST = 12; // People in one party.
const COUNT = 5000; // The countdown, in milliseconds.
const KEEP = 2 * 60 * 1000; // How long an empty party waits for somebody to come back.
const OLD = 12 * 60 * 60 * 1000; // No party lasts longer than this.

const HEX = /^[0-9a-f]{32}$/; // Lobbies, mailboxes and keys are all scrambled numbers of this shape.
const PALS = 20; // Party friends who hear about one party.
const QUIET = 12; // Connections in one party that have not said who they are yet.
const SHY = 3000; // How long such a connection is left alone when others want in.
const PACE = { new: 10, ws: 40, knock: 20, near: 60, page: 40 }; // What one address may ask for in a minute.

const key32 = () => [...crypto.getRandomValues(new Uint8Array(16))].map((x) => x.toString(16).padStart(2, '0')).join('');
const scramble = async (s) => [...new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(s)))].slice(0, 16).map((x) => x.toString(16).padStart(2, '0')).join('');
const num = (v, lo, hi, or = null) => (typeof v === 'number' && Number.isFinite(v) ? Math.min(hi, Math.max(lo, v)) : or);
const words = (v, n) => (typeof v === 'string' ? [...v.replace(/[\p{C}\p{Zl}\p{Zp}]/gu, '').trim()].slice(0, n).join('') : '');
const safe = (t) => t.replace(/[&<>"']/g, (c) => '&#' + c.charCodeAt(0) + ';');
const json = (v, status = 200) => new Response(JSON.stringify(v), { status, headers: { 'content-type': 'application/json', 'cache-control': 'no-store' } });

// One home connection counts as one address. With IPv6 that is the first half. The address itself is never written down.
const home = (ip) => (ip.includes(':') ? ip.split('::')[0].split(':').slice(0, 4).join(':') : ip);
const slow = async (req, env, what) => {
  const spot = env.SPOT.get(env.SPOT.idFromName('pace:' + (await scramble('pace:' + home(req.headers.get('cf-connecting-ip') || '')))));
  return (await spot.pace(what, PACE[what])) ? null : json({ error: 'slow down' }, 429);
};

export default {
  async fetch(req, env) {
    const url = new URL(req.url);
    const [, a, b, c] = url.pathname.split('/');
    // The app's own pages of this address have six letters, so everything else is a no without any work.
    const what = a === 'new' || a === 'near' ? req.method === 'POST' && a : a === 'ws' || a === 'knock' ? a : CODE.test((a || '').toUpperCase()) && 'page';
    const wait = what && (await slow(req, env, what));
    if (wait) return wait;
    if (a === 'new' && req.method === 'POST') {
      for (let i = 0; i < 5; i++) {
        const code = [...crypto.getRandomValues(new Uint8Array(6))].map((x) => LETTERS[x % LETTERS.length]).join('');
        if (await env.PARTY.get(env.PARTY.idFromName(code)).open(code)) return json({ code });
      }
      return json({ error: 'busy' }, 503);
    }
    if (a === 'ws' && CODE.test(b || '')) {
      if (req.headers.get('upgrade') !== 'websocket') return new Response('This address is for the app.', { status: 426 });
      return env.PARTY.get(env.PARTY.idFromName(b)).fetch(req);
    }
    // Which open parties are in this lobby, and which of my party friends have one. A mailbox can only be read by who knows
    // the secret it is made from, and a lobby only gives scrambled names, so somebody who is not in it learns nobody's name.
    if (a === 'near' && req.method === 'POST') {
      let q;
      try { const raw = await req.text(); q = raw.length < 500 ? JSON.parse(raw) : null; } catch { q = null; }
      if (!q || typeof q !== 'object') return json({ error: 'not understood' }, 400);
      const list = (name) => env.SPOT.get(env.SPOT.idFromName(name)).list(name);
      const [lobby, pals] = await Promise.all([HEX.test(q.lobby) ? list('lobby:' + q.lobby) : [], HEX.test(q.me) ? scramble('box:' + q.me).then((x) => list('box:' + x)) : []]);
      return json({ lobby: lobby.map(({ door, who, count, full }) => ({ door, who, count, full })), pals: pals.map(({ key, code, count, full }) => ({ key, code, count, full })) });
    }
    // Asking to be let in, by somebody who saw the party in their lobby and has no code.
    if (a === 'knock' && HEX.test(b || '') && HEX.test(c || '')) {
      if (req.headers.get('upgrade') !== 'websocket') return new Response('This address is for the app.', { status: 426 });
      const code = await env.SPOT.get(env.SPOT.idFromName('lobby:' + b)).behind(c);
      return env.PARTY.get(env.PARTY.idFromName(code || 'nowhere')).fetch(req);
    }
    if (req.method !== 'GET') return new Response('Not here.', { status: 405 });
    const code = (a || '').toUpperCase();
    if (!CODE.test(code)) return page(null, null);
    return page(code, await env.PARTY.get(env.PARTY.idFromName(code)).look());
  },
};

// A place where open parties are written down: one for each lobby, and one mailbox for each person with party friends.
export class Spot extends DurableObject {
  async all() { return (await this.ctx.storage.get('all')) || []; }
  async put(e) {
    const all = (await this.all()).filter((x) => x.code !== e.code);
    await this.ctx.storage.put('all', [...all, e].slice(-20));
    await this.ctx.storage.setAlarm(Date.now() + OLD);
  }
  async drop(code) { await this.ctx.storage.put('all', (await this.all()).filter((x) => x.code !== code)); }
  // Every party is asked if it is still open here, so nothing old is ever shown.
  async list(name) {
    const all = await this.all();
    if (!all.length) return [];
    const now = await Promise.all(all.map((e) => this.env.PARTY.get(this.env.PARTY.idFromName(e.code)).near(name)));
    const dead = all.filter((_, i) => !now[i]).map((e) => e.code);
    if (dead.length) await this.ctx.storage.put('all', (await this.all()).filter((x) => !dead.includes(x.code)));
    return all.map((e, i) => now[i] && { ...e, ...now[i] }).filter(Boolean);
  }
  // Counts what one address asks for. Only in memory: nothing about it is kept.
  async pace(what, most) {
    const now = Date.now();
    this.seen = this.seen || {};
    const e = this.seen[what] && now - this.seen[what].at < 60000 ? this.seen[what] : (this.seen[what] = { at: now, n: 0 });
    return ++e.n <= most;
  }
  async behind(door) { return ((await this.all()).find((e) => e.door === door) || {}).code || null; }
  async alarm() { await this.ctx.storage.deleteAll(); }
}

export class Party extends DurableObject {
  constructor(ctx, env) {
    super(ctx, env);
    // Answers "still there?" without waking the party up.
    ctx.setWebSocketAutoResponse(new WebSocketRequestResponsePair('ping', 'pong'));
  }

  async open(code) {
    if (await this.ctx.storage.get('room')) return false;
    await this.ctx.storage.put('room', { code, made: Date.now(), at: 0, round: 0, together: true, same: true, light: null });
    await this.ctx.storage.setAlarm(Date.now() + KEEP);
    return true;
  }

  async look() {
    const room = await this.ctx.storage.get('room');
    if (!room) return null;
    const all = this.people();
    return { host: (all.find((p) => p.host) || all[0] || {}).name || '', count: all.length };
  }

  // How it looks from one lobby or mailbox, or nothing when it is not open there any more.
  async near(name) {
    const room = await this.ctx.storage.get('room');
    const count = this.people().length;
    return room && count && (room.spots || []).includes(name) ? { count, full: count >= MOST } : null;
  }

  // Writes this party down in the places its host picked, and takes it away everywhere else.
  async announce(room, want) {
    const was = room.spots || [];
    room.spots = Object.keys(want);
    await this.ctx.storage.put('room', room);
    const at = (n) => this.env.SPOT.get(this.env.SPOT.idFromName(n));
    await Promise.allSettled([...was.filter((n) => !want[n]).map((n) => at(n).drop(room.code)), ...Object.entries(want).map(([n, e]) => at(n).put({ ...e, code: room.code }))]);
  }

  waiting() { return this.ctx.getWebSockets().filter((w) => { const p = w.deserializeAttachment(); return w.readyState === WebSocket.OPEN && p && p.id && p.wait; }); }
  refuse(ws, why) { this.send(ws, { t: 'no', why }); try { ws.close(4000, why); } catch { /* It is already gone. */ } }

  people(skip) {
    return this.ctx.getWebSockets().filter((w) => w !== skip && w.readyState === WebSocket.OPEN).map((w) => w.deserializeAttachment()).filter((p) => p && p.id && !p.wait).sort((a, b) => a.since - b.since);
  }

  async fetch(req) {
    const room = await this.ctx.storage.get('room');
    const wait = new URL(req.url).pathname.startsWith('/knock/');
    const [mine, theirs] = Object.values(new WebSocketPair());
    // People at the door do not take up a place, and only a few can stand there.
    const all = this.ctx.getWebSockets().filter((w) => w.readyState === WebSocket.OPEN).map((w) => [w, w.deserializeAttachment() || {}]).filter(([, p]) => !!p.wait === wait);
    const same = all.filter(([, p]) => p.id).length;
    // Somebody who never says who they are has no place to keep. The one that was silent the longest makes room.
    const quiet = all.filter(([, p]) => !p.id).sort((x, y) => x[1].since - y[1].since);
    const crowd = quiet.length >= QUIET;
    if (crowd && Date.now() - quiet[0][1].since > SHY) { try { quiet[0][0].close(4002, 'silent'); } catch { /* It is already gone. */ } quiet.length = 0; }
    const no = !room || (wait && !this.people().length) ? 'gone' : same >= (wait ? 8 : MOST) || (wait && this.people().length >= MOST) || (crowd && quiet.length) ? 'full' : '';
    if (no) { theirs.accept(); theirs.send(JSON.stringify({ t: 'no', why: no })); theirs.close(4000, no); return new Response(null, { status: 101, webSocket: mine }); }
    this.ctx.acceptWebSocket(theirs);
    theirs.serializeAttachment({ id: '', since: Date.now(), wait });
    return new Response(null, { status: 101, webSocket: mine });
  }

  async webSocketMessage(ws, raw) {
    if (typeof raw !== 'string' || raw.length > 12000) return ws.close(4001, 'too much');
    const now = Date.now();
    const me = ws.deserializeAttachment() || { since: now };
    // Nobody needs more than a few messages a second.
    if (now - (me.tick || 0) > 1000) { me.tick = now; me.n = 0; }
    if (++me.n > 12) return ws.close(4001, 'too fast');
    ws.serializeAttachment(me); // Counted before it is read, so nonsense counts as well.
    let m;
    try { m = JSON.parse(raw); } catch { return; }
    if (!m || typeof m !== 'object') return;
    const room = await this.ctx.storage.get('room');
    if (!room) return ws.close(4000, 'gone');
    let change = false;
    if (me.wait) {
      // At the door nothing counts but a name, until the host says yes.
      if (m.t === 'me') {
        if (!me.id && this.waiting().length >= 8) return this.refuse(ws, 'full');
        me.id = me.id || crypto.randomUUID().slice(0, 8); me.name = words(m.name, 24) || 'Someone'; me.who = HEX.test(m.who) ? m.who : '';
        ws.serializeAttachment(me); this.send(ws, { t: 'wait' }); return this.show(room, this.people());
      }
      return ws.serializeAttachment(me);
    }
    if (m.t === 'me') {
      if (!me.id && this.people(ws).length >= MOST) return this.refuse(ws, 'full');
      if (!me.id) { me.id = crypto.randomUUID().slice(0, 8); me.host = !this.people(ws).some((p) => p.host); if (this.people(ws).length === 0) await this.ctx.storage.setAlarm(room.made + OLD); }
      me.name = words(m.name, 24) || 'Someone';
      me.preset = words(m.preset, 24);
      me.goal = num(m.goal, 0, 700); me.f = num(m.f, -50, 800); me.need = num(m.need, 0, 90, 25); me.dabs = num(m.dabs, 0, 999, 0);
      me.state = ['away', 'idle', 'heat', 'ready', 'cool'].includes(m.state) ? m.state : 'away';
      me.ready = m.ready === true && me.state === 'idle';
      if (room.at && now < room.at && !me.ready) { room.at = 0; change = true; this.tell({ t: 'stop', who: me.name }); }
    } else if (m.t === 'set' && me.host) {
      if (typeof m.together === 'boolean') room.together = m.together;
      if (typeof m.same === 'boolean') room.same = m.same;
      if (m.light === null || (m.light && typeof m.light === 'object' && !Array.isArray(m.light))) room.light = m.light;
      change = true;
    } else if (m.t === 'open' && me.host) {
      // Where the host wants this party to be found: the lobby they are in, and their party friends.
      if (now - (me.opened || 0) < 1000) return ws.serializeAttachment(me);
      me.opened = now; ws.serializeAttachment(me);
      const want = {};
      if (HEX.test(m.lobby) && HEX.test(m.who)) want['lobby:' + m.lobby] = { door: key32(), who: m.who };
      for (const p of Array.isArray(m.pals) ? m.pals.slice(0, PALS) : []) if (p && HEX.test(p.box) && HEX.test(p.key)) want['box:' + p.box] = { key: p.key };
      return this.announce(room, want);
    } else if (m.t === 'let' && me.host) {
      ws.serializeAttachment(me);
      const w = this.waiting().find((x) => x.deserializeAttachment().id === m.id);
      if (!w) return this.show(room, this.people());
      if (m.ok !== true) this.refuse(w, 'shut');
      else if (this.people().length >= MOST) this.refuse(w, 'full');
      else w.serializeAttachment({ ...w.deserializeAttachment(), wait: false, host: false, state: 'away', ready: false, need: 25, since: now });
      return this.next(room, true);
    } else if (m.t === 'pal' && me.id && HEX.test(m.box)) {
      // Two people become party friends only when both of them asked.
      const w = this.ctx.getWebSockets().find((x) => { const p = x.deserializeAttachment(); return x !== ws && p && p.id && p.id === m.id && !p.wait; });
      if (!w) return ws.serializeAttachment(me);
      const you = w.deserializeAttachment();
      me.box = m.box;
      if ((you.likes || []).includes(me.id)) {
        const key = key32();
        you.likes = you.likes.filter((x) => x !== me.id); w.serializeAttachment(you);
        me.likes = (me.likes || []).filter((x) => x !== you.id);
        this.send(w, { t: 'pal', name: me.name, box: me.box, key }); this.send(ws, { t: 'pal', name: you.name, box: you.box, key });
      } else me.likes = [...new Set([...(me.likes || []), you.id])].slice(-MOST);
      ws.serializeAttachment(me);
      return this.show(room, this.people());
    } else return ws.serializeAttachment(me);
    ws.serializeAttachment(me);
    await this.next(room, change);
  }

  // Starts the countdown once everybody is in, and opens the next round when the last Peak is done.
  async next(room, change, skip) {
    const now = Date.now();
    const all = this.people(skip);
    if (room.at && now > room.at + room.wait + 8000 && !all.some((p) => p.state === 'heat' || p.state === 'ready')) { room.at = 0; change = true; }
    if (!room.at && all.length > 1 && all.every((p) => p.ready)) {
      const slow = Math.max(...all.map((p) => p.need));
      room.at = now + COUNT; room.round++; change = true;
      room.wait = room.together ? (slow - Math.min(...all.map((p) => p.need))) * 1000 : 0;
      for (const w of this.ctx.getWebSockets()) { const p = w.deserializeAttachment(); if (p && p.id && !p.wait) this.send(w, { t: 'go', round: room.round, in: COUNT, wait: room.together ? Math.round((slow - p.need) * 1000) : 0, count: all.length }); }
    }
    if (change) await this.ctx.storage.put('room', room);
    this.show(room, all);
  }

  show(room, all) {
    const now = Date.now();
    const door = this.waiting().map((w) => w.deserializeAttachment()).map(({ id, name, who }) => ({ id, name, who }));
    for (const w of this.ctx.getWebSockets()) {
      const p = w.deserializeAttachment();
      if (!p || !p.id || p.wait) continue;
      // asks: they want to be party friends. liked: you asked them.
      const people = all.map(({ id, name, host, preset, goal, f, state, ready, dabs, likes }) => ({ id, name, host: !!host, preset, goal, f, state, ready: !!ready, dabs, asks: (likes || []).includes(p.id), liked: (p.likes || []).includes(id) }));
      this.send(w, { t: 'room', code: room.code, you: p.id, people, door: p.host ? door : [], together: room.together, same: room.same, light: room.light, phase: !room.at ? 'lobby' : now < room.at ? 'count' : 'run', in: room.at ? room.at - now : 0 });
    }
  }

  send(w, m) { try { w.send(JSON.stringify(m)); } catch { /* It is already gone. */ } }
  tell(m) { for (const w of this.ctx.getWebSockets()) if (!(w.deserializeAttachment() || {}).wait) this.send(w, m); }

  async webSocketClose(ws, code) {
    const me = ws.deserializeAttachment();
    try { ws.close(code === 1005 || code === 1006 ? 1000 : code); } catch { /* It closed first. */ }
    const room = await this.ctx.storage.get('room');
    if (!room) return;
    if (me && me.wait) return this.show(room, this.people(ws));
    const left = this.people(ws);
    // Without its host a party is not open to anybody new. The next host's app decides that again.
    if (!left.length || (me && me.host)) for (const w of this.waiting()) this.refuse(w, 'gone');
    if (!left.length) return this.ctx.storage.setAlarm(Date.now() + KEEP);
    if (me && me.host) for (const w of this.ctx.getWebSockets()) { const p = w.deserializeAttachment(); if (w !== ws && p && p.id === left[0].id) w.serializeAttachment({ ...p, host: true }); }
    // Somebody leaving during the countdown calls it off for everybody.
    if (me && me.id && room.at && Date.now() < room.at) { room.at = 0; this.tell({ t: 'stop', who: me.name }); await this.ctx.storage.put('room', room); }
    await this.next(room, true, ws);
    if (me && me.host && (room.spots || []).length) await this.announce(room, {});
  }
  async webSocketError(ws) { await this.webSocketClose(ws, 1006); }

  // An empty party is forgotten, and so is one that has been open all day.
  async alarm() {
    const room = await this.ctx.storage.get('room');
    if (room && this.people().length && Date.now() < room.made + OLD - 1000) return this.ctx.storage.setAlarm(room.made + OLD);
    for (const w of this.ctx.getWebSockets()) try { w.close(4000, 'gone'); } catch { /* It is already gone. */ }
    await this.ctx.storage.deleteAll();
  }
}

function page(code, room) {
  const title = room ? `${room.host || 'A friend'} wants you in the party` : code ? 'This party is over' : 'Phoenix VR parties';
  const text = room ? `${room.count === 1 ? '1 person is' : room.count + ' people are'} in. You need a Peak Pro or New Proxy, and Phoenix VR on a PC or Quest.` : code ? 'Ask your friend for a new link.' : 'Open the link your friend sent you.';
  const body = `<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex"><title>${safe(title)}</title><style>
body{margin:0;min-height:100vh;display:grid;place-items:center;background:#17181b;color:#ededf0;font:18px/1.5 system-ui,sans-serif}main{width:min(440px,calc(100vw - 40px));text-align:center;padding:32px 0}
h1{font-size:30px;line-height:1.2;margin:0 0 8px;overflow-wrap:anywhere}p{color:#b3b3bc;margin:0}a{display:block;margin:26px 0 12px;background:#c9b8ff;color:#17181b;font-weight:600;padding:16px;border-radius:12px;text-decoration:none}a:focus-visible{outline:3px solid #fff;outline-offset:3px}a.b{background:#2b2c32;color:#ededf0;margin:0 0 22px}b{color:#ededf0;letter-spacing:.08em}</style>
<main><h1>${safe(title)}</h1><p>${safe(text)}</p>${room ? `<a href="phoenixvr://join/${code}">I'm 18 or older, join</a>` : ''}<a class="b"${room ? '' : ' style="margin-top:26px"'} href="https://github.com/KovaSmokes/phoenix-vr/releases/latest">Get Phoenix VR</a>${room ? `<p>Nothing happened? Type <b>${code}</b> in Phoenix VR, under My Puffco, Party.</p>` : ''}</main></html>`;
  return new Response(body, { status: room || !code ? 200 : 404, headers: { 'content-type': 'text/html; charset=utf-8', 'cache-control': 'no-store', 'referrer-policy': 'no-referrer', 'x-content-type-options': 'nosniff', 'content-security-policy': "default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'" } });
}
