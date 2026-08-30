# OnionCrawler

OnionCrawler is a security-conscious research and archival platform for indexing **explicitly permitted, publicly reachable Tor onion services**. It is designed as an Onion Internet Observatory: a searchable corpus, crawl-history store, change detector, and link graph for legitimate research, censorship-resistance studies, software research, privacy research, and Internet history.

> **Safety boundary:** OnionCrawler is deliberately allowlist-first. It does not ship with marketplace seeds, illicit-content discovery lists, credential collection, transaction tooling, or features intended to facilitate restricted or illegal activity. Operators are responsible for local law, authorization, retention, and content-handling policy.

## Goals

- High-performance asynchronous crawling in Rust.
- Strict per-service and global resource limits.
- Tor SOCKS proxy support without embedding Tor into the crawler process.
- Explicit allowlists and crawl-policy enforcement.
- URL canonicalization and onion v3 validation.
- Content hashing, near-duplicate detection, and historical versions.
- Search-ready normalized documents.
- Structured crawl events for PostgreSQL/OpenSearch adapters.
- Safe-by-default handling of untrusted HTML and downloaded content.
- Deterministic tests and local development fixtures.
- Extensible scheduler/worker architecture for later distributed deployment.

## Non-goals

- Marketplace search or transaction facilitation.
- Authentication bypass or access to private onion services.
- Credential harvesting.
- Automated account creation or interaction with forms.
- Circumventing operator access controls.
- Executing JavaScript, downloaded programs, archives, or active content.
- Bulk collection of sensitive personal information.

## Architecture

```text
                    ┌─────────────────────────┐
                    │       CLI / API          │
                    └────────────┬────────────┘
                                 │
                    ┌────────────▼────────────┐
                    │       Scheduler         │
                    │ priority + backoff      │
                    └────────────┬────────────┘
                                 │
                    ┌────────────▼────────────┐
                    │      Crawl Workers      │
                    │ async HTTP + policy     │
                    └────────────┬────────────┘
                                 │ SOCKS5
                    ┌────────────▼────────────┐
                    │       Tor gateway       │
                    └────────────┬────────────┘
                                 │
                         permitted onions
                                 │
                    ┌────────────▼────────────┐
                    │    Extract / Normalize  │
                    └────────────┬────────────┘
                                 │
              ┌──────────────────┼──────────────────┐
              ▼                  ▼                  ▼
         PostgreSQL          OpenSearch          Object store
         metadata/history    full-text/vector    optional raw data
```

## Repository layout

```text
crates/
  onioncrawler-core/       URL, policy, model, fingerprint primitives
  onioncrawler-crawler/    async fetch/extraction pipeline
  onioncrawler-cli/        operator CLI
  onioncrawler-fixtures/   deterministic local fixture helpers

docs/
  architecture/            system design
  security/                threat model and isolation
  operations/              deployment and runbooks
  research/                methodology and ethics
  api/                     future service contracts

config/
  policy.toml              safe example policy
  seeds.example.txt        intentionally non-operational placeholder

skills/
  ...                      agent-facing project skills
.agents/
  ...                      project agent instructions
.github/
  workflows/               CI
```

## Current status

The initial repository establishes the contracts and safe local crawler foundation. Production-scale crawling, persistence, OpenSearch, graph storage, and distributed workers are intentionally staged behind documented interfaces.

## Development

The project targets Rust 1.98.0 / Edition 2024. Rust 1.98.0 is the current stable release as of August 20, 2026.

```bash
rustup update stable
cargo fmt --all
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets --all-features -- -D warnings
```

For local integration testing, use a normal HTTP fixture server first. Tor integration should be enabled only against an operator-controlled or explicitly authorized test onion.

## Security model

See:

- `docs/security/THREAT_MODEL.md`
- `docs/security/CONTENT_SAFETY.md`
- `docs/operations/TOR.md`
- `docs/architecture/ARCHITECTURE.md`

The crawler treats all retrieved content as hostile input. It applies response-size, redirect, timeout, content-type, and crawl-depth limits before parsing.

## License

TBD. Do not assume a license has been granted until one is added to the repository.