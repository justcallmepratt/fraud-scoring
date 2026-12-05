# 1. Rust, with a hand-built stream runtime

- Status: accepted
- Date: 2026-12-04

## Context

The plan first used Java 21, Spring Boot and Kafka Streams. The owner chose Rust instead,
to show stream processing built from first principles and a skill the other portfolio
projects do not cover. Kafka Streams is a Java library and Rust has no mature equivalent.

The engineering baseline asks for LTS lines. Rust has none: a stable release ships every
six weeks.

## Decision

- The whole backend is Rust (edition 2024). Kafka access uses `rdkafka` (librdkafka).
- Windows, keyed state stores (RocksDB), changelog topics, restore and exactly-once
  processing (Kafka transactions, `read_committed`, offsets committed in the transaction)
  are built in this repository.
- Toolchain pinned in `rust-toolchain.toml` (1.100.1 today) and bumped every second stable
  release in its own PR, with `rust-version` raised to match.
- Tokio stays on an LTS minor line (1.53.x today, supported until September 2027).
  Dependabot ignores Tokio minor bumps; moving to the next LTS is a deliberate PR.
- Other new crate majors wait about three months, as for every project.

## Consequences

- A dedicated sprint for the stream runtime (Delivery Plan sprint 2, 18 points).
- Exactly-once and restore must be proven by our own tests (kill mid-transaction, replay)
  instead of being inherited from Kafka Streams.
- The write-up maps each part of the runtime to the Kafka Streams concept it replaces.
