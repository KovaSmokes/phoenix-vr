// Tries to break the party server the way a stranger could. It runs a copy of party/worker.js right here and never
// talks to the real server. Every line says what was tried; the run fails when one of them gets through.
import { readFileSync } from 'node:fs';
import { Miniflare } from 'miniflare';
import WebSocket from 'ws';

const script = readFileSync(new URL('../../party/worker.js', import.meta.url), 'utf8');
const mf = new Miniflare({ modules: true, script, compatibilityDate: '2025-06-01', durableObjects: { PARTY: { className: 'Party', useSQLite: true }, SPOT: { className: 'Spot', useSQLite: true } } });
const web = (await mf.ready).toString().replace(/\/$/, '');
const rest = (ms) => new Promise((r) => setTimeout(r, ms));
let who = 0;
// Every visitor gets an address of their own, unless a test wants the same one again.
const from = (ip) => ({ headers: { 'CF-Connecting-IP': ip || `198.51.100.${++who % 250}` } });
const make = async (ip) => { const r = await fetch(web + '/new', { method: 'POST', ...from(ip) }); return { status: r.status, code: r.ok ? (await r.json()).code : '' }; };
const join = async (code, ip) => {
  const s = new WebSocket(`${web.replace('http', 'ws')}/ws/${code}`, from(ip)); s.got = []; s.shut = 0;
  s.on('message', (m) => s.got.push(JSON.parse(m.toString()))); s.on('close', (c) => { s.shut = c || 1; }); s.on('error', () => { s.shut = s.shut || 1; });
  await new Promise((r) => { s.on('open', r); s.on('error', r); }); await rest(60); return s;
};
const say = (s, m) => { if (s.readyState === WebSocket.OPEN) s.send(typeof m === 'string' ? m : JSON.stringify(m)); };
const last = (s) => s.got.filter((m) => m.t === 'room').at(-1);
const party = async (...names) => { const { code } = await make(); const all = []; for (const name of names) { const s = await join(code); say(s, { t: 'me', name }); await rest(120); all.push(s); } return { code, all }; };

const tests = {
  'one address cannot open parties without end': async () => { let n = 0; for (let i = 0; i < 100; i++) if ((await make('203.0.113.1')).status === 200) n++; return n < 100; },
  'silent connections cannot fill a party': async () => { const { code } = await make(); const all = []; for (let i = 0; i < 30; i++) all.push(await join(code, '203.0.113.2')); await rest(3200); const f = await join(code); say(f, { t: 'me', name: 'Friend' }); await rest(300); return !!last(f); },
  'a party takes twelve people and no more': async () => { const { all } = await party(...Array.from({ length: 12 }, (_, i) => 'P' + i)); const x = await join(last(all[0]).code); say(x, { t: 'me', name: 'Late' }); await rest(300); return last(all[0]).people.length === 12 && !last(x); },
  'people who never say a name are not shown or waited for': async () => { const { code, all: [h] } = await party('Host'); await join(code); await rest(200); return last(h).people.length === 1; },
  'normal use is never slowed down': async () => { for (let i = 0; i < 5; i++) { const { code } = await make('203.0.113.9'); const s = await join(code, '203.0.113.9'); say(s, { t: 'me', name: 'Me' }); await rest(60); if (!last(s)) return false; } for (let i = 0; i < 12; i++) { const r = await fetch(web + '/near', { method: 'POST', body: JSON.stringify({ lobby: 'a'.repeat(32) }), ...from('203.0.113.9') }); if (r.status !== 200) return false; } return true; },
  'junk counts for the speed limit': async () => { const { all: [a] } = await party('A'); for (let i = 0; i < 300; i++) say(a, 'junk'); await rest(600); return a.shut === 4001; },
  'fast messages get cut off': async () => { const { all: [a] } = await party('A'); for (let i = 0; i < 60; i++) say(a, { t: 'x' }); await rest(400); return a.shut === 4001; },
  'huge messages get cut off': async () => { const { all: [a] } = await party('A'); say(a, 'x'.repeat(13000)); await rest(300); return a.shut === 4001; },
  'codes cannot be guessed without end': async () => { let n = 0; for (let i = 0; i < 200; i++) if ((await fetch(`${web}/AAAA${'BCDEFGHJKM'[i % 10]}${'BCDEFGHJKM'[Math.floor(i / 10) % 10]}`, from('203.0.113.3'))).status !== 429) n++; return n < 200; },
  'a guest cannot change the party': async () => { const { all: [h, g] } = await party('Host', 'Guest'); say(g, { t: 'set', same: false, together: false, light: { x: 1 } }); await rest(300); const r = last(h); return r.same === true && r.together === true && r.light === null; },
  'a guest cannot let people in': async () => { const { all: [, g] } = await party('Host', 'Guest'); return last(g).door.length === 0; },
  'nobody starts for somebody else': async () => { const { all: [h, g] } = await party('Host', 'Guest'); say(h, { t: 'me', name: 'Host', state: 'idle', ready: true }); await rest(400); return ![h, g].some((s) => s.got.some((m) => m.t === 'go')); },
  'a name cannot carry code into the page': async () => { const { code } = await party('<img src=x onerror=1>'); const t = await (await fetch(`${web}/${code}`, from())).text(); return !t.includes('<img'); },
};
let bad = 0;
for (const [name, run] of Object.entries(tests)) {
  let ok = false; let why = '';
  try { ok = await run(); } catch (e) { why = ` (${e.message})`; }
  if (!ok) bad++;
  console.log(`${ok ? 'ok  ' : 'FAIL'}  ${name}${why}`);
}
console.log(bad ? `\n${bad} got through` : '\nNothing got through');
await mf.dispose();
process.exit(bad ? 1 : 0);
