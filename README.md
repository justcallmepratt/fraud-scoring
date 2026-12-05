# fraud-scoring

Real-time card fraud scoring on Kafka, in Rust. Portfolio project, synthetic data only.

[![CI/CD](https://github.com/justcallmepratt/fraud-scoring/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/justcallmepratt/fraud-scoring/actions/workflows/ci.yml)
![Licence: not chosen yet](https://img.shields.io/badge/licence-not%20chosen%20yet-lightgrey)

> **Demo:** TODO. There is no hosted demo in v1 ([ADR 3](docs/decisions/0003-defer-deployment-to-phase-2.md)).
> **Screenshot / GIF:** TODO. Added when the analyst console ships (sprint 4).

> [!NOTE]
> **Fintech notice.** Every card transaction here is synthetic: fake card tokens, fake
> merchants, fake locations. No real card numbers, no real issuer or card network, and no real
> payments are made or blocked. This is an educational portfolio project, not financial or
> fraud-prevention advice, and it is not PCI DSS compliant.

## Contents

- [What and why](#what-and-why)
- [Quick start](#quick-start)
- [Architecture](#architecture)
- [Key decisions](#key-decisions)
- [Tech stack](#tech-stack)
- [Run it locally](#run-it-locally)
- [Testing and quality](#testing-and-quality)
- [Performance](#performance)
- [Data sources and terms](#data-sources-and-terms)
- [Where to look](#where-to-look)
- [Limitations, what I learned, what's next](#limitations-what-i-learned-whats-next)
- [Licence](#licence)

## What and why

`fraud-scoring` will score every card transaction on a Kafka topic within 500 ms (p95). It
applies three rules (velocity, impossible travel, amount spike) and sends risky ones to a live
analyst console, where they can be approved or declined. It exists to show stateful stream
processing (event-time windows, state stores, changelog restore and exactly-once processing)
built from first principles in Rust instead of borrowed from Kafka Streams. It is project 2 of
a fintech portfolio and reads the event feed of project 1,
[ledger-core](https://github.com/justcallmepratt/ledger-demo).

**Status: in progress, sprint 1 of 5.** What exists today is the service shell: a health
endpoint, config from the environment, JSON logs, a hardened container, the local Kafka stack
and CI. The schemas, generator, stream runtime, rules and console are **planned** and are
marked that way below.

## Quick start

Needs Docker with Compose v2, and local ports 8080, 8081, 5432 and 9092 free (another Kafka
or PostgreSQL already running will clash).

```bash
git clone https://github.com/justcallmepratt/fraud-scoring.git && cd fraud-scoring
cp .env.example .env        # then set POSTGRES_PASSWORD to any local value
make up                     # Kafka, Schema Registry, PostgreSQL and the service; waits until healthy
make smoke                  # calls GET http://localhost:8080/health
```

`make smoke` prints:

```json
{"status":"UP"}
```

`docker compose ps` shows all four services as `(healthy)`. Stop the stack with
`docker compose down`.

## Architecture

```mermaid
flowchart LR
  gen["generator<br/>(planned, synthetic data)"] -- Avro --> raw[(txn.raw)]
  ledger["ledger-core<br/>ledger.transfers.v1<br/>(planned adapter, demo data)"] --> raw
  subgraph svc["fraud-scoring (one Rust binary)"]
    stream["stream task<br/>(planned): windows, state, rules"]
    http["axum HTTP<br/>/health today"]
  end
  raw --> stream
  stream --> scored[(txn.scored)]
  stream --> alerts[(fraud.alerts)]
  alerts --> http
  http -. "WebSocket (planned)" .-> ui["Angular console<br/>(planned)"]
  http -. "decisions (planned)" .-> pg[(PostgreSQL)]
```

Only the HTTP shell and the Compose stack exist today. The deep dive, including the
exactly-once design, is in [docs/architecture.md](docs/architecture.md).

## Key decisions

- **Rust, with a hand-built stream runtime.** Rust has no Kafka Streams, so windows, RocksDB
  state stores, changelogs and exactly-once are built here. The toolchain is pinned and Tokio
  stays on its LTS line ([ADR 1](docs/decisions/0001-rust-stream-runtime.md)).
- **One deployable.** The stream task and the HTTP server share one binary; the generator is
  only a load driver ([ADR 2](docs/decisions/0002-single-deployable.md)).
- **No hosted deploy in v1.** The decision API has no authentication until phase 2, so v1
  runs locally and CI smoke-tests the Compose stack
  ([ADR 3](docs/decisions/0003-defer-deployment-to-phase-2.md)).

## Tech stack

| Layer | Choice | Version | Why |
| --- | --- | --- | --- |
| Language | Rust, edition 2024 | 1.100.1, pinned in `rust-toolchain.toml` | Predictable latency, no GC. Rust has no LTS, so the pin is bumped every second stable release (ADR 1) |
| Async runtime | Tokio | 1.53.x (LTS until Sept 2027) | Standard runtime with LTS lines |
| HTTP | axum + tower-http | 0.8 / 0.7 | Small, typed, timeouts as a layer |
| Logs | tracing + tracing-subscriber | 0.1 / 0.3 | Structured JSON to stdout |
| Messaging | Apache Kafka (KRaft) | 4.3.2 | Same feed as ledger-core. 4.4 waits about three months, per the LTS rule |
| Schemas | Confluent Schema Registry | 8.3.3 | BACKWARD compatibility checks for Avro (schemas planned for sprint 1.2) |
| Database | PostgreSQL | 17.12 | Analyst decisions and audit (planned for sprint 4) |
| Planned | `rdkafka`, `rocksdb`, `apache-avro`, `sqlx`, Angular 22 | — | Stream runtime, state, serdes, decisions, console |
| Container | distroless `cc-debian13`, non-root | pinned by digest | Small image (about 59 MB), no shell |

## Run it locally

Prerequisites: Docker with Compose v2. For development, also
[rustup](https://rustup.rs) (the pinned toolchain installs itself on the first `cargo`
command), then `cargo install cargo-deny cargo-llvm-cov` once.

Copy `.env.example` to `.env`. It lists every setting: `PORT` (default 8080), `LOG_LEVEL`
(default `info`) and `POSTGRES_PASSWORD` (no default; Compose refuses to start without it).

| Command | What it does |
| --- | --- |
| `make verify` | `cargo fmt --check`, `clippy -D warnings`, `cargo deny check`, then the tests with an 80% line-coverage gate. The same check CI runs |
| `make up` | Builds the image and starts the local stack, waiting for every health check |
| `make build` | Builds the release image once (`IMAGE=app:local` by default) |
| `make smoke` | Calls `$(BASE_URL)/health` with retries (default `http://localhost:8080`) |
| `make migrate` | Fails on purpose: there is no schema yet (the decisions table arrives in sprint 4) |
| `make deploy` | Fails on purpose: no hosted deploy in v1 (ADR 3) |

## Testing and quality

- **What the tests cover today:** the health endpoint, 404 for unknown paths, config parsing
  (default port, env override, a bad value is an error and not a silent default) and the
  container health probe against the real app. There are 8 tests and line coverage is 88%,
  against an 80% gate.
- **Run them:** `make verify`, or `cargo test` for the tests alone.
- **CI** ([ci.yml](.github/workflows/ci.yml)): the PR title is checked against Conventional
  Commits, then the baseline hygiene check, `make verify`, a smoke job that runs `make up`
  and `make smoke`, and the image build. On `main` the image is pushed to GHCR by digest.
- **Guards:** `unsafe` is forbidden in the workspace; `unwrap` and `expect` are denied
  outside tests; `cargo deny` checks advisories, licences and sources; CodeQL scans the Rust
  code and the workflows; every action is pinned to a commit SHA; Dependabot covers Cargo,
  Docker, Compose and Actions with a 7-day cooldown (security fixes are not delayed).
- **Security reports:** see [SECURITY.md](SECURITY.md).
- **Planned:** property tests for windows and rules (`proptest`), Testcontainers Kafka tests
  for restore and exactly-once, and a replay test that must produce identical output.

## Performance

Targets for gate G3, on laptop-class hardware with synthetic data:

| Path | p95 | p99 | Throughput |
| --- | --- | --- | --- |
| `txn.raw` → `txn.scored` | under 500 ms | under 900 ms | 1,000 txn/s; sustain 2,000 txn/s for 10 min with no lag growth |
| `fraud.alerts` → shown in console | under 1 s | — | 100 console clients at once |
| Decision and rule-config REST API | under 100 ms | under 250 ms | 50 req/s, error rate under 0.1% |

SLO: 99% of transactions scored within 500 ms over a rolling hour.

**Latest results: none yet.** The stream path does not exist yet. The load suite and
`docs/PERFORMANCE.md` arrive in sprint 5.

## Data sources and terms

| Source | Status | Terms |
| --- | --- | --- |
| Built-in transaction generator | Planned (sprint 1.3) | Synthetic data only, from a fixed seed |
| ledger-core `ledger.transfers.v1` | Planned (sprint 1.4) | Demo data from project 1; CloudEvents 1.0, de-duplicated on the event `id` |
| ULB credit card fraud dataset ([Zenodo mirror](https://zenodo.org/records/7395559)) | Optional, planned | Used only to shape amount distributions. The Zenodo mirror is CC BY 4.0 (credit the authors); the file is never committed |

No paid or real-time card data is used. No data provider endorses this project.

## Where to look

| Feature | Source |
| --- | --- |
| HTTP app, `/health`, request timeout | [crates/fraud-scoring/src/lib.rs](crates/fraud-scoring/src/lib.rs) |
| Config from the environment | [crates/fraud-scoring/src/config.rs](crates/fraud-scoring/src/config.rs) |
| Container health probe (`fraud-scoring healthcheck`) | [crates/fraud-scoring/src/probe.rs](crates/fraud-scoring/src/probe.rs) |
| JSON logs | [crates/fraud-scoring/src/telemetry.rs](crates/fraud-scoring/src/telemetry.rs) |
| Startup and graceful shutdown | [crates/fraud-scoring/src/main.rs](crates/fraud-scoring/src/main.rs) |
| Image | [Dockerfile](Dockerfile) |
| Local stack | [docker-compose.yml](docker-compose.yml) |
| Make contract | [Makefile](Makefile) |
| Rules for contributors and agents | [AGENTS.md](AGENTS.md) |

## Limitations, what I learned, what's next

**Limitations today:** it does not score anything yet. There are no schemas, generator,
stream runtime, rules or console, no hosted demo, and no authentication (phase 2).

**What I learned so far:**

- Rust's lack of an LTS line conflicts with an "LTS only" rule. Pinning the toolchain,
  keeping Tokio on its LTS line and writing the exception down (ADR 1) resolves it.
- A distroless image has no curl for `HEALTHCHECK`, so the binary probes its own `/health`.
  The Schema Registry image has no curl either; its Compose health check uses bash's
  `/dev/tcp`.

**What's next** (from the Delivery Plan):

1. Sprint 1: Avro schemas with a compatibility check in CI, the seeded generator, the
   ledger adapter.
2. Sprint 2: the stream runtime (transactional consume-process-produce, RocksDB state with
   changelog restore, event-time windows).
3. Sprint 3: velocity, geo and amount rules, plus the score combiner behind a `Scorer` trait.
4. Sprint 4: the alert API and the Angular console; decisions to PostgreSQL.
5. Sprint 5: load tests, a replay and exactly-once test, accessibility, the write-up.

## Licence

Not chosen yet (TODO). Until a licence is added, all rights are reserved by default.
