#!/bin/zsh
# Deploys quiet.md (the Worker quiet-md-site, public/ as its assets). public/demo/ is a build output
# git ignores (web/build.sh, the libraries from web/bundle.py): a checkout without it once deployed
# the site with no demo, /demo/ a 404 for everyone (12-18). So this refuses to deploy unless the
# demo is there, and checks the site answers after.
# usage: site/deploy.sh   (from anywhere; extra arguments go to wrangler deploy)
set -e
here=${0:A:h}
cd "$here"
demo=public/demo
missing=()
for f in index.html quiet_md.js quiet_md_bg.wasm guides.bin assets-late.bin; do [ -s "$demo/$f" ] || missing+=("$demo/$f"); done
libs=("$demo"/libraries/*.qmdb(N))
(( ${#libs} )) || missing+=("$demo/libraries/*.qmdb")
for q in $libs; do [ -d "${q%.qmdb}" ] || missing+=("${q%.qmdb}/ (its pictures)"); done
if (( ${#missing} )); then
  print -u2 "site/deploy.sh: the demo is incomplete, not deploying:"; for m in $missing; print -u2 "  missing $m"
  print -u2 "Build it with web/build.sh site/public/demo and put the libraries in site/public/demo/libraries/ (web/README.md, Example libraries)."
  exit 1
fi
lockf /tmp/quiet-cloud-deploy.lock npx -y wrangler@4.173.1 deploy "$@"
# after: what a visitor opens first
sleep 5
bad=0
for u in / /demo/ /demo/quiet_md_bg.wasm "/demo/?lib=han-meimei"; do
  code=$(curl -s -L -o /dev/null -w '%{http_code}' "https://quiet.md$u")
  print "$code https://quiet.md$u"; [ "$code" = 200 ] || bad=1
done
(( bad == 0 )) || { print -u2 "site/deploy.sh: a page above did not answer 200; roll back with npx wrangler@4.173.1 rollback --name quiet-md-site"; exit 1; }
