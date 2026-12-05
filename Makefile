# The one contract between people, CI and the deployment pipeline.
# CI calls these targets and nothing else, so `make verify` on a laptop is the same check
# CI runs. Replace each TODO with your stack's commands. A target left as TODO fails on
# purpose: an unconfigured pipeline must not look green.

SHELL := /bin/bash
.SHELLFLAGS := -euo pipefail -c
.DEFAULT_GOAL := help

IMAGE       ?= app:local
ENV         ?= local
BASE_URL    ?= http://localhost:8080
HEALTH_PATH ?= /health

.PHONY: help verify up build migrate deploy smoke

help: ## List the targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  %-8s %s\n", $$1, $$2}'

COVERAGE_MIN ?= 80

verify: ## Format, lint, test, licence/advisory check and the coverage gate. Keep it under ~10 minutes
	cargo fmt --all --check
	cargo clippy --workspace --all-targets --locked -- -D warnings
	cargo deny --locked check
	cargo llvm-cov --workspace --locked --fail-under-lines $(COVERAGE_MIN) --ignore-filename-regex 'src/main\.rs$$'

up: ## Start the local stack (Kafka, Schema Registry, PostgreSQL, the app)
	docker compose up -d --build --wait

build: ## Build the image once. The same image is promoted to every environment
	docker build --pull --label org.opencontainers.image.revision="$$(git rev-parse HEAD)" -t "$(IMAGE)" .

migrate: ## One-off admin process: apply pending migrations to ENV (expand/contract only)
	@echo "TODO: no schema yet; sqlx migrate run against $(ENV) arrives with the decisions table (sprint 4.3)"; exit 1

deploy: ## Release IMAGE (a digest) to ENV
	@test -n "$(IMAGE)" || { echo "IMAGE is required"; exit 1; }
	@echo "TODO: no deployment in v1 (docs/decisions/0003-defer-deployment-to-phase-2.md); release $(IMAGE) to $(ENV) in phase 2"; exit 1

smoke: ## After a deploy: the health endpoint answers within about a minute
	curl --fail --silent --show-error --retry 10 --retry-delay 6 --retry-all-errors --max-time 10 "$(BASE_URL)$(HEALTH_PATH)"
