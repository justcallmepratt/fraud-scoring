# Production readiness

A checklist for any service that talks over a network. This file came from the
`ci-baseline` kit. Tick what holds for this project, and record why when something
deliberately doesn't apply.

The checklist is built around the
[fallacies of distributed computing](https://en.wikipedia.org/wiki/Fallacies_of_distributed_computing):
the network is not reliable, latency is not zero, bandwidth is not infinite, the network
is not secure, topology changes, there is more than one administrator, transport has a
cost, and the network is not homogeneous.

## Every network call

- [ ] **Has a timeout:** connect and read, on HTTP clients, database drivers, SMTP and
      queues. Many libraries default to waiting forever.
- [ ] **Retries only if it is idempotent,** with exponential backoff, jitter and a cap. A
      retried non-idempotent call carries an idempotency key the server checks.
- [ ] **Has a budget:** total time across retries stays below the caller's own timeout.
- [ ] **Fails visibly:** the error is logged with context, and the caller gets a clear status.
      Nothing is swallowed.
- [ ] **Has a circuit breaker or a fallback** where a dependency's outage should not take
      this service down with it.

## State and concurrency

- [ ] **No shared state in process memory:** sessions, rate limits, caches others must see
      and locks live in a shared store (database, Redis), or the limits are documented as
      per-instance.
- [ ] **Jobs that must run once take a lock:** cron and scheduled jobs use a database lock
      (Postgres advisory lock, ShedLock), or run as a separate one-off process.
- [ ] **Writes are idempotent or deduplicated:** a message or request delivered twice has
      no double effect. Assume at-least-once delivery.
- [ ] **Concurrent updates are safe:** optimistic locking (a version column) or a consistent
      lock order. No read-modify-write without one.
- [ ] **Time is UTC end to end:** timestamps with a time zone (`timestamptz`, `Instant`). No
      logic depends on two machines' clocks agreeing.

## Lifecycle

- [ ] **Health endpoints:** liveness (the process is up) is separate from readiness (it
      can serve: its dependencies answer). The platform routes traffic on readiness.
- [ ] **Graceful shutdown:** on SIGTERM, stop accepting work, finish in-flight requests
      within a deadline, close pools, then exit.
- [ ] **Starts fast, and fails fast** on missing config or an incompatible schema, so a bad
      release never takes traffic.
- [ ] **Survives a restart at any moment:** no work is lost that was acknowledged.

## Observability

- [ ] **Structured logs to stdout,** one event per line, with a request or correlation ID
      passed between services.
- [ ] **Metrics:** request rate, error rate and latency (RED) per endpoint, plus saturation
      of pools and queues.
- [ ] **Alerts on symptoms users feel** (errors, latency), not on every cause.
- [ ] **No secrets or personal data in logs.**

## Documentation

- [ ] **The README matches what shipped:** quick start ends in output a reader can check,
      the architecture diagram matches what is deployed, `make` commands and links work,
      and any performance targets and results are current. A change is not done until it does.
- [ ] **docs/architecture.md** describes the deployed system, not the planned one.

## Security

- [ ] Secrets come from the platform. None are in the repo, the image or the logs.
- [ ] The container runs as a non-root user.
- [ ] Every input from outside is validated at the edge. Every call outward has an allowlist
      where the target comes from user input (SSRF).
- [ ] Dependencies are updated on a schedule (Dependabot, with a cooldown), and image and
      code scanning run in CI.
- [ ] Third-party actions are pinned to full commit SHAs, workflow tokens start with
      `permissions: {}` or `contents: read`, and lockfiles are installed with
      `--frozen-lockfile` or `npm ci`.
- [ ] `SECURITY.md` says how to report a vulnerability privately, without an email address
      or phone number.

## Cost

See the baseline wiki's Hosting cost page for the why and the platform details.

- [ ] **Each deployable part builds and deploys only when its own files change**
      (`ignoreCommand` per Vercel project, `watchPatterns` per Railway service, path
      filters in CI), and bot branches don't get preview builds.
- [ ] **Runtimes are sized to the service:** a fixed heap (`-Xmx`) or worker count, not a
      percentage of a container limit that is really the plan's maximum.
- [ ] **Retention really deletes:** short retention comes with a segment roll (Kafka), a TTL
      or a scheduled purge, and someone has checked what is actually removed.
- [ ] **Pages are static or cached** where they can be; nothing is dynamic by accident.
- [ ] **Bots are stopped at the edge** (firewall, challenge, rate limit) before a function
      or the database.
- [ ] **Every platform has a spending limit,** and the team knows what happens when it is
      reached (paused, offline, or billed anyway).
