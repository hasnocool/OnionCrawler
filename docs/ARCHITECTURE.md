# OnionCrawler Architecture

## Scope

OnionCrawler is an Internet-observatory research platform. The repository's runnable crawler is restricted to explicitly approved local/fixture HTTP targets. A future transport adapter must preserve the same policy boundary and must not become an arbitrary dark-web discovery mechanism.

## Planes

```text
                    +----------------------+
                    |       CLI / API       |
                    +----------+-----------+
                               |
                    +----------v-----------+
                    |     Policy Engine     |
                    +----------+-----------+
                               |
                    +----------v-----------+
                    |    Crawl Frontier     |
                    | queue + dedupe + TTL  |
                    +----------+-----------+
                               |
                    +----------v-----------+
                    |    Fetch Adapter      |
                    | bounded async I/O     |
                    +----------+-----------+
                               |
                    +----------v-----------+
                    |    Normalizer         |
                    | HTML + links + hash   |
                    +----------+-----------+
                               |
              +----------------+----------------+
              |                                 |
       +------v------+                    +-----v------+
       | PostgreSQL  |                    | OpenSearch |
       | source data |                    | search     |
       +-------------+                    +------------+
```

## Domain model

### Service

Represents an origin. Fields include stable service identifier, first/last seen timestamps, status, policy profile, and aggregate statistics.

### Page

Represents a canonical URL within a service. A page can have many versions.

### DocumentVersion

Immutable normalized content snapshot identified by content hash and crawl timestamp.

### CrawlAttempt

Records start/end time, status, response class, byte count, and failure reason. It never stores secrets.

### Link

A directed relationship between canonical pages. Links discovered by parsing are treated as untrusted input and passed through policy before entering the frontier.

## Crawl state machine

```text
DISCOVERED
    |
    v
POLICY_CHECK --reject--> BLOCKED
    |
    v
QUEUED
    |
    v
FETCHING --timeout/error--> FAILED --> BACKOFF --> QUEUED
    |
    v
NORMALIZING
    |
    +--> DUPLICATE
    |
    v
STORED
    |
    v
LINKS_EXTRACTED
    |
    v
SCHEDULED
```

## Safety boundaries

1. Only explicit allowlisted origins are crawlable.
2. Default policy permits loopback fixture hosts only.
3. Response bodies have hard byte limits.
4. Crawl depth and pages-per-run are bounded.
5. Redirects are limited and re-evaluated by policy.
6. JavaScript is not executed.
7. Downloads are not interpreted as executables or archives.
8. Forms are never submitted.
9. Authentication material is never collected.
10. Concurrency is bounded with asynchronous semaphores rather than blocking worker threads.

## Storage roadmap

PostgreSQL is the source of truth. OpenSearch is a derived search projection. The system should use an outbox/event table so a failed search-index update can be retried without losing the canonical crawl result.

Recommended tables:

- services
- pages
- document_versions
- crawl_attempts
- links
- crawl_queue
- crawl_events
- indexing_outbox

## Search roadmap

The OpenSearch document should contain URL, title, headings, normalized text, service ID, first/last seen timestamps, content hash, language, quality score, and policy classification. Search ranking should combine BM25 with freshness, authority, quality, and duplicate penalties.

## Async design

All network operations use Tokio/Reqwest asynchronous APIs. The crawler must never call blocking filesystem/network APIs from an async task. CPU-heavy parsing or fingerprinting should be moved to bounded blocking pools only when profiling demonstrates the need.

## Scaling

The first version is single-process. The frontier abstraction is intentionally separable so a later deployment can replace the in-memory queue with PostgreSQL, Redis, NATS, or another durable queue without changing the fetcher or normalizer.
