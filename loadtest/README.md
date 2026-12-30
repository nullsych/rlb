# load balancing test

The bench starts three three `backend.py` processes on localhost (`:9001`, `:9002`, `:9003`), the load balancer itself (`rlb-proxy`), and drives traffic through it with `wrk -t2 -c<connections> -d<seconds>s --latency` against `http://127.0.0.1:8080/`.

Then it queries stats on every backend directly (bypassing the proxy) and prints the result. This shows how the algorithm really spread the traffic.

On exit (including on error) kills every process it started.

## Layout

```
wrk  ->  rlb-proxy 127.0.0.1:8080  ->  backend :9001
                                       backend :9002
                                       backend :9003
```

Each backend counts its own connections and requests and returns them on `GET /stats`.

## Files

| File | What it does |
|---|---|
| `backend.py` | HTTP backend with counters. Options: `--port`, `--delay-ms` (artificial response delay). |
| `run.sh` | Starts everything, runs `wrk`, prints the stats, cleans up after itself. |

## Requirements

- Rust (release build of `rlb-proxy`).
- Python 3.
- `wrk` (`sudo apt install wrk`).
- `curl`.

Run it from the folder that contains `backend.py` and `run.sh`, at the root of the workspace (the script builds `rlb-proxy` with `cargo build`).

## Usage

```bash
./run.sh [algorithm] [seconds] [connections]
```

| Argument | Default | Meaning |
|---|---|---|
| algorithm | `round_robin` | value of `algorithm` in the config: `round_robin` or `least_connections` |
| seconds | `10` | load duration |
| connections | `100` | number of `wrk` connections (`-c`) |

Environment variables:

| Variable | Meaning |
|---|---|
| `SLOW_MS=50` | backend `:9003` answers with a 50 ms delay |
| `CLOSE=1` | `wrk` sends `Connection: close`: a new connection for every request |
| `NODELAY=false` | Nagle's algorithm is on (so could affect latency). See [About Nagle](#about-nagle). |

Examples:

```bash
./run.sh                                       # baseline, round robin
./run.sh round_robin 3 4                       # smoke: short and light
NODELAY=false ./loadtest/run.sh round_robin 10 100  # Nagle is on
```

## About Nagle 

### Nagle is OFF (`TCP_NODELAY = true`), default in this LB

Small writes can be sent immediately without waiting for ACKs:

```
SENDER                         RECEIVER
  |                              |
 send("A")                       |
  |                              |
  +-------- [A] ---------------->|
  |                              |
 send("B")                       |
  |                              |
  +-------- [B] ---------------->|
  |                              |
 send("C")                       |
  |                              |
  +-------- [C] ---------------->|
  |                              |
  |<----------- ACK -------------+
  |                              |
```
### Nagle ON (TCP_NODELAY = false)

Small writes are buffered while previous data is unacknowledged:

```
SENDER                         RECEIVER
  |                              |
send("A")                        |
  |                              |
  +-------- [A] ---------------->|
  |                              |
send("B")                        |
  |                              |
  +---- BUFFER [B]               |
  |                              |
send("C")                        |
  |                              |
  +---- BUFFER [B,C]             |
  |                              |
  |<----------- ACK -------------+
  |                              |
  +-------- [B,C] -------------->|
  |                              |
  |<----------- ACK -------------+
  |                              |
```

## What a backend counts

- `connections`: how many TCP connections it accepted. This is what an L4 balancer really chooses.
- `requests`: how many HTTP requests it handled (requests to `/stats` are not counted).

One is subtracted from `connections`: the connection used to ask for `/stats` is counted when it is accepted.

## Results interpretation

- **`connections`** shows the algorithm's decisions: how the proxy spread the connections.
- **`requests`** shows how the load was actually distributed: with keep-alive one connection carries many requests, and backends may process them at different speeds.
- In the `wrk` output look at `Requests/sec` and the `Latency Distribution` block (`50%` and `99%`).
- Compare algorithms on the **same** scenario and parameters.
