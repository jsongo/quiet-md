// node --test services/stats/test.mjs
import test from 'node:test';
import assert from 'node:assert/strict';
import { classify, offRow, sampled } from './src/index.js';
import count, { active, begins } from './src/count.js';

const ctx = () => { const waits = []; return { waits, waitUntil: (p) => waits.push(p), passThroughOnException() {} }; };
const db = () => { const rows = []; return { rows, prepare: () => ({ bind: (...v) => v }), batch: async (l) => rows.push(...l) }; };

test('an active ping is a 200 answered here, counted by its flags', async () => {
  const DB = db(), c = ctx();
  const res = await count.fetch(new Request('https://download.quiet.md/latest/a/macos-arm64/dw/policy.json'), { DB }, c);
  await Promise.all(c.waits);
  assert.equal(res.status, 200);
  assert.deepEqual(DB.rows.map((r) => [r[1], r[2]]), [['own.active_daily', '{"platform":"macos-arm64"}'], ['own.active_weekly', '{"platform":"macos-arm64"}']]);
  assert.equal(active(classify('/latest/a/windows-x64/dwm/policy.json')).length, 3);
});

test('a broken database costs a download nothing', async () => {
  const real = globalThis.fetch, log = console.error;
  globalThis.fetch = async () => new Response('file'); console.error = () => {};
  globalThis.caches = { default: { match: async () => { throw new Error('down'); } } };
  try {
    const c = ctx();
    const res = await count.fetch(new Request('https://download.quiet.md/latest/quiet-md-macos-arm64.dmg'), {}, c);
    await Promise.all(c.waits);
    assert.equal(await res.text(), 'file');
    assert.equal(c.waits.length, 1);
  } finally { globalThis.fetch = real; console.error = log; delete globalThis.caches; }
});

test('only the first piece of a download begins it', () => {
  const req = (range) => new Request('https://x/', { headers: range ? { range } : {} });
  assert.ok(begins(req(), { status: 200 }) && begins(req('bytes=0-99'), { status: 206 }));
  assert.ok(!begins(req('bytes=100-'), { status: 206 }) && !begins(req(), { status: 304 }) && !begins(req(), { status: 404 }));
});

test('the sampled share', () => {
  assert.equal(sampled([]), 0);
  assert.equal(sampled([{ count: 30, dimensions: { sampleInterval: 1 } }, { count: 10, dimensions: { sampleInterval: 10 } }]), 0.25);
});

test('a switched-off report takes no other field', () => {
  const ok = { v: 1, switch: 'usage', age: 'new', version: '0.2.19', os: 'macos' };
  assert.deepEqual(offRow(ok), { switch: 'usage', age: 'new', version: '0.2.19', os: 'macos' });
  for (const bad of [{ ...ok, id: 'x' }, { ...ok, switch: 'x' }, { ...ok, age: 7 }, null]) assert.equal(offRow(bad), null);
});
