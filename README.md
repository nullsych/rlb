# rlb

Load balancer in Rust, built on Tokio (L4 currently).

> Early stage: not ready for production.

## Quick start

Requires Rust 1.85+ (edition 2024).

```sh
cargo run --release -p rlb-proxy -- crates/rlb-proxy/backend_example.toml
```

The only argument is the path to the config. Without it, `backend_example.toml` is looked up in the current directory.

## Configuration

```toml
listen = "127.0.0.1:8080"
algorithm = "round_robin"
tcp_nodelay = true

[[backend]]
addr = "127.0.0.1:9001"
weight = 1

[[backend]]
addr = "127.0.0.1:9002"
weight = 1
```

| Field | Required | Meaning |
|---|---|---|
| `listen` | yes | `IP:port` to accept connections on |
| `algorithm` | yes | only `round_robin` works for now |
| `tcp_nodelay` | no, default `true` | disables Nagle's algorithm on both the client and backend sockets |
| `backend.addr` | yes | backend `IP:port`, must be unique |
| `backend.weight` | yes | must be above zero, **currently has no effect** |

Unknown fields are rejected. At least one backend is required.

## Tests

```sh
cargo test
./loadtest/run.sh
```
