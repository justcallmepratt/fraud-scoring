# 3. Defer hosted deployment to phase 2

- Status: accepted
- Date: 2026-12-04

## Context

The baseline asks for a staging and a production deploy on day one. `fraud-scoring` v1 is
scoped as local only: authentication is a phase-2 item (BRD section 5), and the decision
API will let anyone approve or decline alerts. Exposing that on a public host, even with
synthetic data, would publish an open write endpoint. The reference project (ledger-core,
its ADR 0008) made the same call.

## Decision

v1 is not deployed. Until phase 2:

- `make deploy` and `make migrate` stay as TODO targets that fail on purpose.
- CI keeps verify, build and a smoke job that starts the Compose stack and runs
  `make smoke` against it; the kit's staging and production jobs are removed and come back
  in phase 2.
- The SLO (99% of transactions scored within 500 ms over a rolling hour, BRD NFR-9) is
  measured on the local stack and in the gate G3 benchmark; its alert is wired once there
  is a hosted environment.

## Consequences

- No hosting cost and no public attack surface in v1.
- Reviewers try it by cloning and running `make up`.
- Before the first deploy: authentication, a target platform, `sqlx migrate` as a one-off
  `make migrate`, and the staging and production jobs restored in `ci.yml`.
