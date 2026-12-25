// The meeting point for Phoenix VR parties. It passes names, readiness and temperatures between the people in one
// party and says when to start. It cannot heat anything: every Phoenix VR decides that for its own Peak.
import { DurableObject } from 'cloudflare:workers';

const LETTERS = 'ABCDEFGHJKMNPQRSTUVWXYZ23456789'; // Nothing that is easy to mix up.
const CODE = /^[A-HJKMNP-Z2-9]{6}$/;
const MOST = 12; // People in one party.
const COUNT = 5000; // The countdown, in milliseconds.
const KEEP = 2 * 60 * 1000; // How long an empty party waits for somebody to come back.
const OLD = 12 * 60 * 60 * 1000; // No party lasts longer than this.

const num = (v, lo, hi, or = null) => (typeof v === 'number' && Number.isFinite(v) ? Math.min(hi, Math.max(lo, v)) : or);
const words = (v, n) => (typeof v === 'string' ? [...v.replace(/[\p{C}\p{Zl}\p{Zp}]/gu, '').trim()].slice(0, n).join('') : '');
const safe = (t) => t.replace(/[&<>"']/g, (c) => '&#' + c.charCodeAt(0) + ';');
const json = (v, status = 200) => new Response(JSON.stringify(v), { status, headers: { 'content-type': 'application/json', 'cache-control': 'no-store' } });

export default {
  async fetch(req, env) {
    const url = new URL(req.url);
    const [, a, b] = url.pathname.split('/');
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
    if (req.method !== 'GET') return new Response('Not here.', { status: 405 });
    const code = (a || '').toUpperCase();
    if (!CODE.test(code)) return page(null, null);
    return page(code, await env.PARTY.get(env.PARTY.idFromName(code)).look());
  },
};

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

  people(skip) {
    return this.ctx.getWebSockets().filter((w) => w !== skip && w.readyState === WebSocket.OPEN).map((w) => w.deserializeAttachment()).filter((p) => p && p.id).sort((a, b) => a.since - b.since);
  }

  async fetch() {
    const room = await this.ctx.storage.get('room');
    const [mine, theirs] = Object.values(new WebSocketPair());
    const no = room ? (this.ctx.getWebSockets().length >= MOST ? 'full' : '') : 'gone';
    if (no) { theirs.accept(); theirs.send(JSON.stringify({ t: 'no', why: no })); theirs.close(4000, no); return new Response(null, { status: 101, webSocket: mine }); }
    this.ctx.acceptWebSocket(theirs);
    theirs.serializeAttachment({ id: '', since: Date.now() });
    return new Response(null, { status: 101, webSocket: mine });
  }

  async webSocketMessage(ws, raw) {
    if (typeof raw !== 'string' || raw.length > 12000) return ws.close(4001, 'too much');
    const now = Date.now();
    const me = ws.deserializeAttachment() || { since: now };
    // Nobody needs more than a few messages a second.
    if (now - (me.tick || 0) > 1000) { me.tick = now; me.n = 0; }
    if (++me.n > 12) return ws.close(4001, 'too fast');
    let m;
    try { m = JSON.parse(raw); } catch { return; }
    if (!m || typeof m !== 'object') return;
    const room = await this.ctx.storage.get('room');
    if (!room) return ws.close(4000, 'gone');
    let change = false;
    if (m.t === 'me') {
      if (!me.id) { me.id = crypto.randomUUID().slice(0, 8); me.host = !this.people(ws).some((p) => p.host); if (this.people(ws).length === 0) await this.ctx.storage.setAlarm(room.made + OLD); }
      me.name = words(m.name, 24) || 'Someone';
      me.preset = words(m.preset, 24);
      me.goal = num(m.goal, 0, 700); me.f = num(m.f, -50, 800); me.need = num(m.need, 0, 90, 25);
      me.state = ['away', 'idle', 'heat', 'ready', 'cool'].includes(m.state) ? m.state : 'away';
      me.ready = m.ready === true && me.state === 'idle';
      if (room.at && now < room.at && !me.ready) { room.at = 0; change = true; this.tell({ t: 'stop', who: me.name }); }
    } else if (m.t === 'set' && me.host) {
      if (typeof m.together === 'boolean') room.together = m.together;
      if (typeof m.same === 'boolean') room.same = m.same;
      if (m.light === null || (m.light && typeof m.light === 'object' && !Array.isArray(m.light))) room.light = m.light;
      change = true;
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
      for (const w of this.ctx.getWebSockets()) { const p = w.deserializeAttachment(); if (p && p.id) this.send(w, { t: 'go', round: room.round, in: COUNT, wait: room.together ? Math.round((slow - p.need) * 1000) : 0, count: all.length }); }
    }
    if (change) await this.ctx.storage.put('room', room);
    this.show(room, all);
  }

  show(room, all) {
    const now = Date.now();
    const people = all.map(({ id, name, host, preset, goal, f, state, ready }) => ({ id, name, host: !!host, preset, goal, f, state, ready: !!ready }));
    for (const w of this.ctx.getWebSockets()) {
      const p = w.deserializeAttachment();
      if (p && p.id) this.send(w, { t: 'room', code: room.code, you: p.id, people, together: room.together, same: room.same, light: room.light, phase: !room.at ? 'lobby' : now < room.at ? 'count' : 'run', in: room.at ? room.at - now : 0 });
    }
  }

  send(w, m) { try { w.send(JSON.stringify(m)); } catch { /* It is already gone. */ } }
  tell(m) { for (const w of this.ctx.getWebSockets()) this.send(w, m); }

  async webSocketClose(ws, code) {
    const me = ws.deserializeAttachment();
    try { ws.close(code === 1005 || code === 1006 ? 1000 : code); } catch { /* It closed first. */ }
    const room = await this.ctx.storage.get('room');
    if (!room) return;
    const left = this.people(ws);
    if (!left.length) return this.ctx.storage.setAlarm(Date.now() + KEEP);
    if (me && me.host) for (const w of this.ctx.getWebSockets()) { const p = w.deserializeAttachment(); if (w !== ws && p && p.id === left[0].id) w.serializeAttachment({ ...p, host: true }); }
    // Somebody leaving during the countdown calls it off for everybody.
    if (me && me.id && room.at && Date.now() < room.at) { room.at = 0; this.tell({ t: 'stop', who: me.name }); await this.ctx.storage.put('room', room); }
    await this.next(room, true, ws);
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
  const text = room ? `${room.count === 1 ? '1 person is' : room.count + ' people are'} in. You need a Peak Pro and Phoenix VR on a PC.` : code ? 'Ask your friend for a new link.' : 'Open the link your friend sent you.';
  const body = `<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex"><title>${safe(title)}</title><style>
body{margin:0;min-height:100vh;display:grid;place-items:center;background:#17181b;color:#ededf0;font:18px/1.5 system-ui,sans-serif}main{width:min(440px,calc(100vw - 40px));text-align:center;padding:32px 0}
h1{font-size:30px;line-height:1.2;margin:0 0 8px;overflow-wrap:anywhere}p{color:#b3b3bc;margin:0}a{display:block;margin:26px 0 12px;background:#c9b8ff;color:#17181b;font-weight:600;padding:16px;border-radius:12px;text-decoration:none}a:focus-visible{outline:3px solid #fff;outline-offset:3px}a.b{background:#2b2c32;color:#ededf0;margin:0 0 22px}b{color:#ededf0;letter-spacing:.08em}</style>
<main><h1>${safe(title)}</h1><p>${safe(text)}</p>${room ? `<a href="phoenixvr://join/${code}">I'm 18 or older, join</a>` : ''}<a class="b"${room ? '' : ' style="margin-top:26px"'} href="https://github.com/KovaSmokes/phoenix-vr/releases/latest">Get Phoenix VR</a>${room ? `<p>Nothing happened? Type <b>${code}</b> in Phoenix VR, under My Puffco, Party.</p>` : ''}</main></html>`;
  return new Response(body, { status: room || !code ? 200 : 404, headers: { 'content-type': 'text/html; charset=utf-8', 'cache-control': 'no-store', 'referrer-policy': 'no-referrer', 'x-content-type-options': 'nosniff', 'content-security-policy': "default-src 'none'; style-src 'unsafe-inline'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'" } });
}
