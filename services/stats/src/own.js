// Counts taken as a request arrives, added straight to its UTC day in `metrics` (source `own`):
// nothing is sampled and there is no collector to wait for, unlike what index.js reads back from
// Cloudflare's analytics. Used by count.js (download.quiet.md) and site/src/index.js (quiet.md).
//
// No IP is stored. Where a device should count once a day, a hash of day, address and browser is
// remembered in the edge cache until midnight UTC (each data centre has its own, so moving between
// them counts again); it never reaches the database.

export const CRAWLER = /bot|crawl|spider|slurp|curl|wget|python|go-http|java\/|headless|preview|monitor|scan/i;

/// Dimensions as JSON with sorted keys, so one breakdown always has one key.
export function key(o) {
  return JSON.stringify(Object.fromEntries(Object.keys(o).sort().map((k) => [k, o[k]])));
}

/// One more of each [metric, dims] today.
export async function add(env, rows, now = new Date()) {
  if (!rows.length) return;
  const at = now.toISOString(), day = at.slice(0, 10);
  const one = env.DB.prepare(`INSERT INTO metrics (day, metric, dims, value, source, collected_at) VALUES (?, ?, ?, 1, 'own', ?)
    ON CONFLICT (day, metric, dims) DO UPDATE SET value = value + 1, collected_at = excluded.collected_at`);
  await env.DB.batch(rows.map(([metric, dims]) => one.bind(day, metric, key(dims), at)));
}

/// Whether this address and browser asks for `what` for the first time today, as far as this data centre knows.
export async function firstToday(req, what, now = new Date()) {
  const day = now.toISOString().slice(0, 10);
  const who = [day, what, req.headers.get('cf-connecting-ip'), req.headers.get('user-agent')].join('\n');
  const hash = [...new Uint8Array(await crypto.subtle.digest('SHA-256', new TextEncoder().encode(who)))].map((x) => x.toString(16).padStart(2, '0')).join('');
  const seen = new Request(new URL(`/.seen/${hash}`, req.url));
  if (await caches.default.match(seen)) return false;
  const left = Math.max(1, Math.ceil((Date.parse(`${day}T00:00:00Z`) + 86400e3 - now.getTime()) / 1000));
  await caches.default.put(seen, new Response('1', { headers: { 'cache-control': `public, max-age=${left}` } }));
  return true;
}
