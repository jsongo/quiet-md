// quiet-md-count: stands before the few addresses of download.quiet.md that are worth counting
// (wrangler.count.jsonc has the routes) and counts them into quiet-md-stats itself; README "Own counts".
//
//   /latest/a/<platform>/<flags>/policy.json   a copy's first look of the day (src/update.rs active_ping):
//     answered here. The answer must be a 200: up to 0.2.19 a Mac's curl (8.7.1, HTTP/2) reports the 404
//     it got before as a broken transfer (56, not 22), so the copy never noted the day and pinged every hour.
//     own.active_daily, own.active_weekly, own.active_monthly   {platform}
//   packages under /latest/ and /v<x.y.z>/     passed on untouched, counted after:
//     own.downloads        first of the day per address, browser and package  {platform, version, channel, country}
//     own.download_starts  every download begun; the later pieces of a resumed or segmented one don't count  {platform, version, channel}
//
// A download never depends on the counting: whatever throws here, Cloudflare serves the file as if there
// were no worker (passThroughOnException), and so it does past the plan's daily requests (the routes fail open).
import { classify } from './index.js';
import { add, firstToday } from './own.js';

export default {
  async fetch(req, env, ctx) {
    ctx.passThroughOnException();
    const c = req.method === 'GET' ? classify(new URL(req.url).pathname, req.headers.get('user-agent')) : null;
    if (c?.kind === 'active') {
      ctx.waitUntil(add(env, active(c)).catch(log));
      return new Response('{}', { headers: { 'content-type': 'application/json', 'cache-control': 'no-store' } });
    }
    const res = await fetch(req);
    if (c?.kind === 'download' && begins(req, res)) ctx.waitUntil(download(req, env, c).catch(log));
    return res;
  },
};

const log = (e) => console.error(e);

export function active(c) {
  return [['d', 'own.active_daily'], ['w', 'own.active_weekly'], ['m', 'own.active_monthly']].filter(([f]) => c.flags.includes(f)).map(([, m]) => [m, { platform: c.platform }]);
}

/// The file from its first byte: whole, or the piece that starts it.
export function begins(req, res) {
  return res.status === 200 || res.status === 206 && /^bytes=0-/.test(req.headers.get('range') || '');
}

async function download(req, env, c) {
  const of = { platform: c.platform, version: c.version, channel: c.channel };
  const rows = [['own.download_starts', of]];
  if (await firstToday(req, new URL(req.url).pathname)) rows.push(['own.downloads', { ...of, country: req.cf?.country || 'XX' }]);
  await add(env, rows);
}
