# Content Safety Policy

OnionCrawler is a research indexing project, not a mechanism for locating or facilitating restricted activity.

## Default policy

- No live target is enabled by default.
- Only operator-supplied allowlist entries are eligible for crawling.
- Tests use localhost fixtures and synthetic `.onion` hostnames.
- No marketplace seed lists are stored in the repository.
- No credentials, authentication tokens, private keys, or session cookies are collected.
- Forms are not submitted by the crawler.
- JavaScript is not executed.
- Active downloads are not executed.
- Raw response retention is disabled by default.

## Data minimization

Prefer storing:

- canonical URL
- onion service identifier
- title
- extracted text required for the research objective
- timestamps
- HTTP status
- content type
- cryptographic fingerprint
- provenance
- crawl outcome

Avoid collecting:

- passwords
- private messages
- payment information
- authentication cookies
- private keys
- unnecessary personal data

## Restricted material

If a response is identified as outside the operator's approved research scope, the crawler should stop processing it, record a minimal policy event, and avoid retaining the content. Classification is a safety signal, not permission to continue crawling.

## Human review

Automated classification must never be used as the sole mechanism for deciding that sensitive material should be retained. When a policy decision is ambiguous, stop and request operator review.

## Takedown / suppression

The future API should support a suppression record keyed by canonical URL, service, or content fingerprint. Suppressed content must not be returned by search projections even if an older index contains it.

## Incident handling

Any accidental collection of clearly out-of-scope material should result in:

1. stop the affected crawl job;
2. disable the associated seed;
3. remove unnecessary retained data;
4. record a minimal incident identifier;
5. review the policy rule that allowed the event;
6. add a regression test before re-enabling the job.
