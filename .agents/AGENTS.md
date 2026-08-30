# OnionCrawler Agent Rules

## Mission

Build a defensive/research-oriented onion-web observatory using safe, explicit authorization boundaries.

## Hard boundaries

1. Never add seed lists for illicit marketplaces or restricted goods.
2. Never implement credential harvesting, account creation, purchasing, payments, messaging, or access-control bypasses.
3. Never add code intended to evade service/operator restrictions.
4. Never execute JavaScript, binaries, macros, archives, or other active content retrieved from a crawl target.
5. Default to an explicit allowlist. A missing allowlist means zero network targets.
6. Tests must use localhost fixtures or synthetic onion hostnames and must not depend on live onion services.
7. Keep collection minimal. Prefer metadata, text, hashes, and provenance over raw-content retention.
8. Treat every remote response as hostile input.

## Engineering rules

- Rust 1.98.0 / Edition 2024.
- Async I/O must remain non-blocking.
- Do not use blocking filesystem/network operations inside async request paths.
- Bound concurrency with semaphores or queues.
- Every network operation requires a timeout and response-size limit.
- Every URL must pass policy validation before network access.
- Preserve source provenance for every indexed document.
- Add deterministic unit tests for new behavior.
- Update architecture/security docs when changing trust boundaries.
- Keep public APIs small and explicit.

## Change workflow

1. Read `docs/architecture/ARCHITECTURE.md`.
2. Read `docs/security/THREAT_MODEL.md` and `docs/security/CONTENT_SAFETY.md`.
3. Make the smallest coherent change.
4. Add tests.
5. Run `cargo fmt --all`, `cargo check --workspace`, `cargo test --workspace`, and Clippy.
6. Update docs and changelog when behavior changes.
