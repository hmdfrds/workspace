#!/usr/bin/env bash
# One live test again and again with a real opencode in a home made for it: live.sh TIMES NAME [LOAD]. LOAD processes keep the cores busy meanwhile.
set -uo pipefail
TIMES=$1 NAME=$2 LOAD=${3:-0}
H=$(mktemp -d); OC=$(readlink -f /usr/bin/opencode); NODE=$(dirname "$(mise which node 2>/dev/null || command -v node)")
export HOME=$H XDG_STATE_HOME=$H/state XDG_DATA_HOME=$H/data XDG_CONFIG_HOME=$H/config XDG_CACHE_HOME=$H/cache PATH="$NODE:$PATH"
export WORKSPACE_LIVE=1 WORKSPACE_ENGINE=$OC OPENCODE_CONFIG=$PWD/pkg/opencode/standin.json STANDIN_KEY=none BLOOD_NO_VERDICT_CACHE=1
unset OPENCODE_SERVER_PASSWORD
opencode --version
node pkg/opencode/standin.mjs 47611 > /dev/null & S=$!
curl -sS --retry 60 --retry-connrefused --retry-delay 1 http://127.0.0.1:47611/v1/models; echo
opencode service set port 47613; opencode service start
for ((i = 0; i < LOAD; i++)); do (while :; do :; done) & done
bad=0
for ((i = 1; i <= TIMES; i++)); do
  out=$(blood test pkg/opencode -k "$NAME" --timeout 300 --slowest 3 2>&1) || { bad=$((bad + 1)); echo "== $i"; echo "$out" | grep -v "^ok" | head -20; }
  echo "$out" | grep "picked=\|ms  opencode" | tr '\n' ' '; echo
done
echo "$bad of $TIMES red"
opencode service stop; kill $S $(jobs -p) 2> /dev/null
