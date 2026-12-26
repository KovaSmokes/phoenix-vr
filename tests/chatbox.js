// The logic of the Chatbox page. Run: node tests/chatbox.js
const fs = require('fs'); const vm = require('vm'); const path = require('path'); const assert = require('assert');
const src = fs.readFileSync(path.join(__dirname, '../ui/pages/chatbox.js'), 'utf8');
const F = new Proxy({}, { get: (_, k) => (typeof k === 'string' && k !== 'nope' ? [k] : undefined) });
const got = vm.runInNewContext(src + ';({cbOrder,cbMoved,cbCarry,cbSetExtra,cbTurn,cbFill,cbGroups,cbWhen,cbParts})', { F, SCENES: [], PX: { over: [], css() {}, page() {}, find() {} }, addEventListener() {}, document: {}, html: () => '' });
const eq = (a, b) => assert.deepStrictEqual(JSON.parse(JSON.stringify(a)), b);
const f = (t) => t.split(' ').map((x) => ({ id: x.replace('-', ''), on: !x.includes('-') }));
eq(got.cbOrder(f('a b- c d'), ['d', 'a', 'c']).map((x) => x.id), ['d', 'b', 'a', 'c']);
eq(got.cbOrder(f('a b'), ['b', 'gone', 'b', 'a']).map((x) => x.id), ['b', 'a']);
eq(got.cbMoved(['a', 'b', 'c'], 'a', 2), ['b', 'c', 'a']); eq(got.cbMoved(['a', 'b'], 'a', -5), ['a', 'b']); eq(got.cbMoved(['a', 'b'], 'x', 0), ['a', 'b']);
// Typing through the words of another message takes nothing from it.
const was = { hi: { secs: 8, weight: 0 }, hello: { secs: 3, weight: 1 } };
eq(got.cbCarry(was, 'hello', 'hi', ['hi']), { hi: was.hi }); eq(got.cbCarry(was, 'hello', 'hi you', ['hi']), { hi: was.hi, 'hi you': was.hello }); eq(got.cbCarry(was, 'hello', '', ['hi']), { hi: was.hi }); eq(got.cbCarry(was, 'hi', 'hi!', ['hi', 'hello']), { ...was, 'hi!': was.hi });
eq(got.cbSetExtra({}, 'a', { secs: 4 }), { a: { secs: 4, weight: 0 } }); eq(got.cbSetExtra({ a: { secs: 4, weight: 0 } }, 'a', { secs: 0 }), {});
const st = { active: '', sets: [{ name: 'A', messages: ['one', ' ', 'two'] }, { name: 'B', messages: ['three'] }] };
eq([got.cbTurn(st, 0, 0), got.cbTurn(st, 0, 1), got.cbTurn(st, 0, 2), got.cbTurn(st, 1, 0)], [0, -1, 1, 2]); eq([got.cbTurn({ ...st, active: 'B' }, 1, 0), got.cbTurn({ ...st, active: 'B' }, 0, 0)], [0, -1]);
eq(got.cbFill('{time} by {artist} {nope} {count:Deaths}', [{ key: 'time', now: '12:39' }, { key: '{artist}', now: '' }], [{ name: 'Deaths', n: 3 }]), '12:39 by {nope} 3');
eq(got.cbGroups([{ text: 'a', group: '' }, { text: 'b', group: 'Z' }, { text: 'c', group: 'A ' }]).map((x) => x[0]), ['A', 'Z', '']);
eq(got.cbWhen({ world: 'Club', days: [6, 5], from: '22:00', to: '03:00' }), ['in Club', 'on Fri, Sat, 22:00 to 03:00']); eq(got.cbWhen({ days: [0, 1, 2, 3, 4, 5, 6] }), ['every day']); eq(got.cbWhen({}), []); eq(got.cbWhen({ to: '09:00' }), ['until 09:00']);
eq(got.cbParts({ data: null }), ''); eq(got.cbParts({ data: { features: 'x' } }), ''); eq(got.cbParts({ data: { features: [{ id: 'song', on: true }, null, { id: 'blank', on: true }, { id: 'heart', on: false }] } }), 'song');
eq(got.cbFill('{TIME} {Count: deaths } {count:}', [{ key: 'time', now: '1:00' }], [{ name: 'Deaths', n: 3 }, { name: '', n: 9 }]), '1:00 3 {count:}');
console.log('chatbox page: all good');
