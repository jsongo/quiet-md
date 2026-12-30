#!/bin/zsh
# Deploys quiet-md-count (src/count.js), then makes its routes fail open: past the plan's daily requests
# Cloudflare then serves downloads as if there were no worker, where the default is an error page.
# usage: services/stats/deploy-count.sh   (wrangler logged in)
set -e
cd "${0:A:h}"
npx -y wrangler@4 deploy --config wrangler.count.jsonc
npx -y wrangler@4 auth token 2>/dev/null | tail -1 | node --input-type=module -e '
let token = ""; for await (const c of process.stdin) token += c;
const base = "https://api.cloudflare.com/client/v4/zones/411c824a5a3ea80fcfd2d5551529366b/workers/routes";
const api = async (path, init) => { const b = await (await fetch(base + path, { ...init, headers: { authorization: `Bearer ${token.trim()}`, "content-type": "application/json" } })).json(); if (!b.success) throw new Error(JSON.stringify(b.errors)); return b.result; };
for (const r of (await api("")).filter((r) => r.script === "quiet-md-count")) await api("/" + r.id, { method: "PUT", body: JSON.stringify({ pattern: r.pattern, script: r.script, request_limit_fail_open: true }) });
const now = (await api("")).filter((r) => r.script === "quiet-md-count");
for (const r of now) console.log(r.pattern, r.request_limit_fail_open ? "fail open" : "FAIL CLOSED");
if (!now.length || now.some((r) => !r.request_limit_fail_open)) process.exit(1);'
