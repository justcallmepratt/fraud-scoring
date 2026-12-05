# Agent instructions

<!-- From the ci-baseline kit. Keep this short: it goes into every agent session, and an
     agent follows a short file more reliably than a long one. Facts and rules, not essays.
     CLAUDE.md imports this file, so Claude Code and other agents read the same rules. -->

`fraud-scoring` scores synthetic card transactions from Kafka in real time and pushes
alerts to an analyst console. Project 2 of the owner's Fintech Projects Wiki and a public
portfolio piece. v1 runs locally only (Docker Compose); there is no hosted deploy
(docs/decisions/0003). Decisions live in `docs/decisions/`.

## Layout

| Path | What | Stack |
|------|------|-------|
| `crates/fraud-scoring/` | The one service binary: HTTP API (health now; alerts and decisions later) and, from sprint 2, the stream runtime | Rust 1.100.1 (edition 2024), Tokio 1.53 LTS, axum |
| `docker-compose.yml` | Local stack: Kafka 4.3 (KRaft), Schema Registry 8.3, PostgreSQL 17, the app | Docker Compose |
| `docs/decisions/` | ADRs | Markdown |

Planned crates (Delivery Plan): `generator` (load driver binary, sprint 1.3), stream
runtime and rules inside `fraud-scoring` (sprints 2 and 3), `web/` Angular console (sprint 4).

## Checks

Run before every PR. CI runs the same targets:

```bash
make verify                                  # fmt, clippy -D warnings, cargo deny, tests + 80% line coverage gate
make up && make smoke                        # local stack starts and /health answers
node .ci-baseline/bin/ci-baseline.mjs check  # config, Docker and CI hygiene
```

## Rules

- **One logical change per PR.** The PR title is the squash commit's subject:
  `type(scope): do the thing`, 72 characters or fewer, imperative.
- **Every fix or feature comes with tests.** Show the failing test before the fix when you can.
- **Config is env vars** (docs/CI_CD.md). Secrets have no defaults anywhere, and never go
  into code, docs, commits, logs or prompts.
- **Never read `.env` files or run `make deploy` / `make migrate`.** Those belong to the pipeline.
- **Migrations expand only.** Dropping or renaming waits for a later release.
- **Keep APIs backward compatible** for one release. Other services deploy separately.
- **Don't add a dependency without saying why** in the PR. Prefer what the project already uses.
- **Never push to `main`,** merge, or approve. A person does that.
- **The repo is public.** Synthetic data only: no real card numbers, emails, phone numbers
  or tokens anywhere, including tests and commits. Commits use the GitHub no-reply address.
- **Rust rules:** no `unsafe` (forbidden at workspace level); no `unwrap`/`expect` outside
  tests (clippy denies them); `thiserror` in library modules, `anyhow` at the binary edge.
- **Money is never floating point:** integer minor units (`i64` newtype), ISO 4217 currency.
- **Time is UTC and event time** comes from the transaction, never the wall clock.
- **Toolchain:** pinned in `rust-toolchain.toml`; bump every second stable release in its
  own PR. Tokio stays on an LTS line. Other new majors wait about three months.
- **Every outbound call has a timeout** (HTTP requests: `REQUEST_TIMEOUT`, 5 s).
- **Design (console, sprint 4):** Neo Militarism design bible. Fraud and Decline are solid
  yellow #F3E600 + ✕, Approve is teal #55EAD4 + ✓, red #C5003C is brand only and never
  means fraud. No glow or flicker on live alerts; respect `prefers-reduced-motion`.

## Reviews

None yet. When a review file lands (docs/*_REVIEW*.md), check its open "Ask" items before
changing that area and don't repeat its findings.

ECC harness for this repo: skills `rust-patterns`, `rust-testing`, `docker-patterns`,
`benchmark-methodology`; reviewers `rust-reviewer`, `security-reviewer`,
`performance-optimizer`; `rust-build-resolver` for build failures.

## Working with AI

docs/AI_ENGINEERING.md: how reviews by agents are run and checked, and the rules for
features that call a model.
