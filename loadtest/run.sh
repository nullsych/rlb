#!/usr/bin/env bash

# usage: ./run.sh [algorithm] [seconds] [connections]
# env:   SLOW_MS=50  -> backend :9003 answers slowly
#        CLOSE=1     -> wrk opens a new connection per request

set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."  # repo root: paths below are relative to it
ALGO=${1:-round_robin}; DUR=${2:-10}; CONNS=${3:-100}
SLOW_MS=${SLOW_MS:-0}
NODELAY=${NODELAY:-true}

pids=()
trap 'kill "${pids[@]:-}" 2>/dev/null || true' EXIT

# add tcp_nodelay here
cat > /tmp/rlb-test.toml <<EOF
listen = "127.0.0.1:8080"
algorithm = "$ALGO"
tcp_nodelay = $NODELAY

[[backend]]
addr = "127.0.0.1:9001"
weight = 1

[[backend]]
addr = "127.0.0.1:9002"
weight = 3

[[backend]]
addr = "127.0.0.1:9003"
weight = 1
EOF

python3 loadtest/backend.py --port 9001 & pids+=($!)
python3 loadtest/backend.py --port 9002 & pids+=($!)
python3 loadtest/backend.py --port 9003 --delay-ms "$SLOW_MS" & pids+=($!)

cargo build --release -q -p rlb-proxy
./target/release/rlb-proxy /tmp/rlb-test.toml & pids+=($!)
sleep 1

HDR=()
[ "${CLOSE:-0}" = 1 ] && HDR=(-H "Connection: close")
wrk -t2 -c"$CONNS" -d"${DUR}s" --latency "${HDR[@]}" http://127.0.0.1:8080/

echo "--- per backend:"
for port in 9001 9002 9003; do curl -s "http://127.0.0.1:$port/stats"; echo; done
