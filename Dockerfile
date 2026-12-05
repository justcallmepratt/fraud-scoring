# Multi-stage build: compile with the pinned toolchain, run on distroless as non-root.
# Base images are pinned by digest; Dependabot (docker ecosystem) proposes bumps.

FROM rust:1.100.1-slim-trixie@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578 AS build
WORKDIR /src
COPY rust-toolchain.toml Cargo.toml Cargo.lock ./
COPY crates ./crates
# No BuildKit cache mounts, so the image also builds with the classic builder.
RUN cargo build --release --locked -p fraud-scoring \
    && cp target/release/fraud-scoring /fraud-scoring

FROM gcr.io/distroless/cc-debian13:nonroot@sha256:29ee70762214fe8190cea04ef1c0a84a8365879e047ce8f911ae5a5ab2355fa2
COPY --from=build /fraud-scoring /usr/local/bin/fraud-scoring
USER nonroot:nonroot
ENV PORT=8080
EXPOSE 8080
HEALTHCHECK --interval=10s --timeout=3s --start-period=5s --retries=3 \
  CMD ["/usr/local/bin/fraud-scoring", "healthcheck"]
ENTRYPOINT ["/usr/local/bin/fraud-scoring"]
