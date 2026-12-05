# 2. One deployable for v1

- Status: accepted
- Date: 2026-12-04

## Context

The original plan split the work into `fraud-streams` and `alert-service`. The baseline is
monolith-first: split only when a measured need appears.

## Decision

One binary, `fraud-scoring`, runs the stream task and the `axum` HTTP server as separate
Tokio tasks. The transaction generator is a second binary used only as a load driver and
test-data source; it is not deployed.

The platform tier (kind + Helm, Terraform, Keycloak) is built after v1.0, in phase 2.

## Consequences

- One image, one health check, one set of metrics.
- The stream task and the HTTP server share a process, so a slow handler must never block
  the stream loop: they communicate only through channels, and handlers have timeouts.
- If load tests (gate G3) show the two need to scale apart, split them then, with an ADR.
