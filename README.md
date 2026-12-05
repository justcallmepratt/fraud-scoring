# fraud-scoring

Real-time card fraud scoring on Kafka, written in Rust. Synthetic card transactions are
scored by velocity, impossible-travel and amount-spike rules within 500 ms (p95), and
alerts go to a live analyst console. Windows, state stores and exactly-once processing are
built here rather than borrowed from Kafka Streams
([ADR 1](docs/decisions/0001-rust-stream-runtime.md)).

Status: sprint 1. The service shell (health endpoint, config, logs, container, CI) is in
place; schemas, the generator and the stream runtime come next.

## Run it

Needs Docker and, for development, [rustup](https://rustup.rs) (the toolchain in
`rust-toolchain.toml` installs itself).

```bash
cp .env.example .env        # then set POSTGRES_PASSWORD
make up                     # Kafka, Schema Registry, PostgreSQL and the service
make smoke                  # GET http://localhost:8080/health
make verify                 # what CI runs: fmt, clippy, cargo deny, tests, coverage gate
```

`make verify` needs `cargo install cargo-deny cargo-llvm-cov` once.

## Docs

- [Agent and contributor rules](AGENTS.md)
- [Decisions](docs/decisions/)
- [CI/CD](docs/CI_CD.md), [production readiness](docs/PRODUCTION_READINESS.md)

All data is synthetic. This is a portfolio project, not a regulated system.
