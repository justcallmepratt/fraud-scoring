# Architecture

The README has the one-screen picture. This page is the deep dive. Parts marked
**planned** do not exist yet; the Delivery Plan sprint is given for each.

## Today (sprint 1.1)

One Rust binary, `fraud-scoring` ([crates/fraud-scoring](../crates/fraud-scoring)):

- `axum` HTTP server with `GET /health`, wrapped in a 5 s request timeout and HTTP tracing.
- Config from environment variables only (`PORT`, `LOG_LEVEL`); a bad value stops startup.
- JSON logs to stdout; graceful shutdown on SIGINT or SIGTERM.
- `fraud-scoring healthcheck` probes its own `/health`, because the distroless image has
  no shell or curl.

Local stack ([docker-compose.yml](../docker-compose.yml)): Kafka 4.3.2 in KRaft mode
(automatic topic creation off), Schema Registry 8.3.3 with BACKWARD compatibility,
PostgreSQL 17.12, and the app. Every image is pinned by digest and every port is bound to
localhost.

## Target design

```mermaid
flowchart TB
  gen["generator binary (planned 1.3)<br/>seeded synthetic swipes + injected fraud"] -- Avro --> raw[(txn.raw)]
  ledger[(ledger.transfers.v1<br/>ledger-core CloudEvents)] --> adapter["ledger adapter (planned 1.4)<br/>dedupe on event id"] --> raw
  raw -. "fails deserialisation" .-> dlq[(txn.raw.dlq)]
  subgraph bin["fraud-scoring binary"]
    direction TB
    loop["stream task (planned 2.1)<br/>Kafka transaction per batch"]
    state["RocksDB stores per partition (planned 2.2)<br/>velocity window, last location, card profile"]
    rules["rules + Scorer trait (planned 3.x)<br/>R-VEL, R-GEO, R-AMT → score 0–100"]
    api["axum (health today; alerts + decisions planned 4.1)"]
    loop <--> state
    loop --> rules
  end
  raw --> loop
  state <-. changelog .-> cl[(compacted changelog topics)]
  rules --> scored[(txn.scored)]
  rules -- "score ≥ 70" --> alerts[(fraud.alerts)]
  alerts --> api
  api -- WebSocket --> ui["Angular console (planned 4.2)"]
  api -- decisions --> pg[(PostgreSQL)] --> dec[(fraud.decisions.v1)]
```

### Keys and partitions

Every record on `txn.raw` is keyed by card token, so one card's transactions stay on one
partition and in order. Each partition owns its own state store, so no store is shared
between consumer threads.

### Exactly-once (planned, sprint 2)

For each batch the stream task:

1. Begins a Kafka transaction on a transactional, idempotent producer.
2. Applies the batch to the state stores and writes each state change to the store's
   compacted changelog topic.
3. Writes `txn.scored` and `fraud.alerts` records.
4. Sends the consumed offsets with `send_offsets_to_transaction`, then commits.

Consumers read with `read_committed`, so an aborted batch is never seen. On start or
rebalance, a store is rebuilt from its changelog (or from a local checkpoint plus the
changelog tail). The proof is a replay test, plus a kill in the middle of a transaction,
both of which must give identical `txn.scored` output.

### Time

Windows use event time from the transaction, never the wall clock. Hopping windows have a
grace period for late records; the exact late-record policy is settled in sprint 2.3.

### Why not Kafka Streams

Kafka Streams is a Java library. This project is Rust by choice, so it implements the same
model directly. See [ADR 1](decisions/0001-rust-stream-runtime.md) and
[ADR 2](decisions/0002-single-deployable.md).
