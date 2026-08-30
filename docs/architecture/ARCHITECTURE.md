# OnionCrawler Architecture

## 1. Design objective

OnionCrawler is a controlled indexing platform for authorized onion-web research. It separates URL policy, network retrieval, parsing, persistence, search, and analytics so each layer can be independently audited.

## 2. Trust boundaries

```text
                         TRUSTED CONTROL PLANE
┌────────────────────────────────────────────────────────────────┐
│ Operator config → policy engine → scheduler → job metadata     │
└───────────────────────────────┬────────────────────────────────┘
                                │ validated request only
                                ▼
                    UNTRUSTED NETWORK PLANE
┌────────────────────────────────────────────────────────────────┐
│ Tor/SOCKS gateway → remote service → HTTP response              │
└───────────────────────────────┬────────────────────────────────┘
                                │ bounded bytes
                                ▼
                     UNTRUSTED PARSER PLANE
┌────────────────────────────────────────────────────────────────┐
│ MIME sniff → HTML parser → text/link extraction → fingerprints  │
└───────────────────────────────┬────────────────────────────────┘
                                │ normalized records
                                ▼
                       TRUSTED DATA PLANE
┌────────────────────────────────────────────────────────────────┐
│ PostgreSQL metadata │ search index │ optional object storage     │
└────────────────────────────────────────────────────────────────┘
```

## 3. Pipeline

1. Operator supplies an allowlist.
2. Scheduler validates every candidate URL against the allowlist.
3. A bounded worker acquires the job.
4. The HTTP client connects through an operator-managed proxy.
5. Response headers are checked before body processing.
6. Body bytes are capped while streaming.
7. The parser extracts title, text, and links without executing scripts.
8. URLs are canonicalized and filtered through the same policy.
9. A document fingerprint is generated.
10. Metadata and normalized content are emitted to storage adapters.
11. Crawl statistics are recorded.
12. The scheduler applies success/failure backoff.

## 4. Components

### Core

Pure deterministic contracts. It must not perform network access.

### Crawler

Owns asynchronous HTTP retrieval, bounded streaming, parser integration, and crawl events.

### Scheduler

Maintains a priority queue and per-service budgets. A future distributed implementation can replace the in-memory queue with NATS, Redis Streams, or another durable queue without changing the core contracts.

### Persistence

PostgreSQL is the system of record for services, URLs, crawl attempts, document versions, policy decisions, and provenance. Search indexes are derived data and can be rebuilt.

### Search

OpenSearch is a derived projection. Recommended fields include `title`, `body`, `onion`, `language`, `first_seen`, `last_seen`, `content_hash`, and classification metadata.

### Graph

Start with relational edges (`source_page_id`, `target_onion`, `target_url`). Move to a dedicated graph store only when query patterns demonstrate the need.

## 5. Data model

```text
OnionService
  id
  hostname
  first_seen
  last_seen
  status
  policy_class

Page
  id
  service_id
  canonical_url
  title
  text
  content_type
  first_seen
  last_seen
  current_hash

DocumentVersion
  id
  page_id
  fetched_at
  content_hash
  text_hash
  byte_length
  parser_version

Link
  source_page_id
  target_url
  target_service
  discovered_at

CrawlAttempt
  id
  url
  started_at
  finished_at
  status
  response_bytes
  failure_class
  policy_decision
```

## 6. Scheduling model

Each service receives a budget. The scheduler computes a next-attempt time from the previous outcome.

```text
success + changed     → shorter interval
success + unchanged   → longer interval
transient failure     → exponential backoff
policy rejection      → no retry
resource rejection    → cooldown + operator review
```

No scheduler should retry indefinitely after a policy rejection.

## 7. Backpressure

All queues are bounded. A producer must await capacity instead of allocating an unbounded list. Worker concurrency is controlled by a semaphore. Parser queues are separately bounded so a burst of large responses cannot exhaust memory.

## 8. Content lifecycle

```text
received
  ↓
validated
  ↓
bounded
  ↓
parsed
  ↓
normalized
  ↓
fingerprinted
  ↓
policy-filtered
  ↓
indexed
```

Raw responses are optional and disabled by default.

## 9. Search ranking

The first implementation uses conventional lexical ranking. Later versions can add:

- freshness
- link authority
- duplicate-cluster penalties
- document quality
- semantic vectors

AI-generated labels must never override operator safety policy.

## 10. Historical indexing

A page is immutable at the version level. A current-page projection points to the latest acceptable version. This supports change detection without rewriting history.

## 11. Deployment progression

### Stage A

Single process + local fixture + SQLite/PostgreSQL-compatible repository abstraction.

### Stage B

Separate crawler and API processes + PostgreSQL + OpenSearch.

### Stage C

Multiple workers + durable queue + metrics.

### Stage D

Horizontal workers, object storage, graph analytics, and dedicated ingestion clusters.

Do not adopt distributed infrastructure until measured throughput requires it.