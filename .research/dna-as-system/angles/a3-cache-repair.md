# A3: cache and repair-worker patterns

Date: 2026-12-16
Claim under test: "DNA's cache plus repair worker (on read, on events, on schedule) is a sound design."

## Summary

The design matches well-documented practice. Four findings matter most.

1. Read-repair, event-driven repair and scheduled full repair are three separate mechanisms in Dynamo and Cassandra. Each leaves gaps that the next one covers. Cassandra's docs say hints and read repair "are best effort and not an alternative to performing full repair" (A3-03, A3-04). DNA's three triggers follow the same layering.
2. Kubernetes states the rule directly: controllers are "level driven, not edge driven", and "watches ... are all merely optimizations" (A3-05). Webhooks alone are not enough. Every vendor's own docs agree (A3-09 to A3-12), and Asana says its delivery is at-most-once.
3. HTTP caching gives a vocabulary for the cache rules DNA already settled (A3-07). GitHub REST conditional requests with a 304 do not count against the primary rate limit (A3-08). Asana and Linear docs do not document conditional requests at all (A3-10, A3-11). So the "cheap freshness check" is available for GitHub only.
4. Every sync system that works against third-party APIs adds a full re-list pass, because cursors cannot see deletes (A3-13 to A3-15). DNA needs one for moved and deleted datums.

cyber-truss controllers are a related idea but not the same pattern. They are invoked by workflows and settle criteria. They are not a loop over observed state. See the cyber-truss section.

## Pattern table

| Pattern | What it repairs | Trigger | Cost | Fit for DNA's repair worker |
| --- | --- | --- | --- | --- |
| Read repair (Dynamo, Cassandra) | Stale replicas that a read happens to touch | A read | Adds latency if blocking; touches only data that is read | High. This is DNA's "on read". Run it in the background (stale-while-revalidate), and block only for reads that lead to an action. It never fixes data nobody reads. |
| Hinted handoff | Writes missed while a replica was down | Replica returns | Small, but bounded by a window (3h default in Cassandra) | Medium. Analogue: a queue of failed cache writes or failed back-end writes. Needs a window and a fallback to a full pass. |
| Anti-entropy with Merkle trees | Any divergence, including never-read data | Schedule | Heavy disk and network IO; tree rebuild when ranges change | Concept high, mechanism low. DNA cannot hash a third-party store. Use a cheaper stand-in: ETag per entity, or a cursor-ordered re-list. |
| Level-triggered reconcile loop (Kubernetes) | Any drift between desired and observed state, including missed events | Event, plus periodic resync, plus restart | Re-reads state each pass; cheap if state is cached and diffs are idempotent | High. Make the worker level-triggered: each pass recomputes from current state and does not depend on which event came. |
| Watch plus periodic re-list (informer) | Gaps in a change stream | Stream break, or watch version too old | One full list per gap | High. Webhook = watch. Cursor too old or webhook gap = re-list. |
| HTTP stale-while-revalidate / stale-if-error (RFC 5861) | Latency of refresh; outages of the source | A read after expiry; a 5xx from the source | Serves stale data with an explicit age | High for the cache read path. Matches the settled rule that reads record fetch time and that actions need a freshness bound. |
| Conditional request (ETag, If-None-Match) | Detects "unchanged" cheaply | Any revalidation | GitHub REST: free against primary limit on 304. Asana, Linear: not documented | High for GitHub, unknown for others. Store an ETag per cache entry. |
| Webhooks | Latency of change news | Store event | Needs a public endpoint and a fast ack | Necessary, not sufficient. Delivery is best effort in all three stores. |
| Cursor incremental sync (Airbyte, Nango) | New and modified records since a cursor | Schedule | Cheap per run | Medium. Misses deletes and cursor-silent edits. Needs a periodic full diff. |
| Full re-list with delete diff (Nango trackDeletes) | Deletes, missed edits | Schedule | One full read; risk of false deletes if the read is partial | Needed, with a guard: never mark deleted from a partial read. |
| Own change log with a monotone sync ID (Linear sync engine) | Gaps in the client's view | Reconnect | Cheap: fetch missing range | Not available to DNA, since it does not own the stores. Shows the ideal that DNA approximates by polling. |

## Evidence

## Claim A3-01

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: DeCandia et al., "Dynamo: Amazon's Highly Available Key-value Store", SOSP 2007, section 4.5
- URL: https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf (text extracted locally with Ghostscript)
- Type: paper
Notes:
- Read repair: if a read returns stale versions, the coordinator updates those nodes with the latest version. The paper says it "repairs replicas that have missed a recent update at an opportunistic time and relieves the anti-entropy protocol from having to do it."
- It is opportunistic. It repairs only the replicas that the read contacts.
- Read repair is described as a load reducer for the slower protocol, not a replacement for it.

## Claim A3-02

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Dynamo paper, sections 4.6 and 4.7
- URL: https://www.allthingsdistributed.com/files/amazon-dynamo-sosp2007.pdf
- Type: paper
Notes:
- Hinted handoff: when a node is down, another node accepts the write with a hint naming the intended recipient. The hint is kept in a separate local database "scanned periodically", and delivered when the node recovers.
- Section 4.7: "Hinted handoff works best if the system membership churn is low and node failures are transient." Hinted replicas can become unavailable before they are returned. That is why anti-entropy exists.
- Anti-entropy uses Merkle trees, one per key range. Nodes compare roots, then descend only into branches that differ.
- Cost: "many key ranges change when a node joins or leaves the system thereby requiring the tree(s) to be recalculated." Section 6.2 adds that recalculation is "a non-trivial operation to perform on a production system".
- Failure mode for DNA to note: Merkle trees need both sides to hash the same data. DNA cannot make GitHub or Asana keep a hash tree.

## Claim A3-03

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Apache Cassandra docs, Read Repair
- URL: https://cassandra.apache.org/doc/latest/cassandra/managing/operating/read_repair.html
- Type: official docs
Notes:
- "Read Repair is the process of repairing data replicas during a read request." It runs only when replicas disagree.
- Default mode is blocking: the response waits until repair finishes. This costs latency.
- Background read repair (`read_repair_chance`) was removed in Cassandra 4.0.
- Limits: only replicas involved in the read are repaired; at consistency ONE no repair happens; only the data the query selects is repaired.
- "Read repair is not an alternative for other kind of repairs such as full repairs."
- "The data returned even after a read repair has been performed may not be the most up-to-date data."
- Lesson for DNA: on-read repair alone leaves cold data stale forever. A schedule is required.

## Claim A3-04

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Apache Cassandra docs, Hints and Repair
- URL: https://cassandra.apache.org/doc/latest/cassandra/managing/operating/hints.html and https://cassandra.apache.org/doc/latest/cassandra/managing/operating/repair.html
- Type: official docs
Notes:
- Hints: "Hints, like read-repair, are best effort and not an alternative to performing full repair." They "do not guarantee eventual consistency like anti-entropy repair does."
- `max_hint_window` is 3h by default. If the node is down longer, "the destination replica will be permanently out of sync" until a repair runs.
- Repair compares data with Merkle trees. "Since repair can result in a lot of disk and network io, it's not run automatically by Cassandra."
- Repair must run within the gc grace period. Otherwise "deleted data could reappear". Default grace is 10 days; the docs advise repairing every node at least every 7 days.
- Lesson for DNA: deletes are the hard case. A cache that misses a delete can resurrect a datum. DNA needs a tombstone or "last confirmed present" rule, and a re-check interval shorter than any tombstone lifetime.

## Claim A3-05

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Kubernetes community, "Writing Controllers"
- URL: https://raw.githubusercontent.com/kubernetes/community/master/contributors/devel/sig-api-machinery/controllers.md
- Type: official docs (project design guidance)
Notes:
- Rule: "Level driven, not edge driven."
- A controller "may be off for an indeterminate amount of time before running again", so "you can't count on having seen it turn from `false` to `true`, only that you now observe it being `true`."
- "Watches, etc, are all merely optimizations of this logic" (the logic being: compare desired and current state).
- "Even an API watch suffers from this problem." Distinct watches update independently, with "no guarantee of ordering amongst those resources."
- "Just because you haven't changed an object doesn't mean that somebody else hasn't."
- "Informers can periodically 'resync'": this replays the update handler over the informer's local cache. The text describes resync as a replay of cache, not a re-list from the server.
- Advice: record in status what information a decision was based on, so a later pass can tell if it is stale.
- Even with leader election, "it is still possible ... that multiple copies of your controller may be active." The worker must be safe to run twice.

## Claim A3-06

Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: Kubernetes docs, Controllers; and API concepts
- URL: https://kubernetes.io/docs/concepts/architecture/controller/ and https://kubernetes.io/docs/reference/using-api/api-concepts/
- Type: official docs
Notes:
- Controller definition: a non-terminating loop that moves "current state closer to the desired state." The state can be external: controllers "communicate directly with an external system" and "report the current state back."
- "Your cluster could be changing at any point ... potentially, your cluster never reaches a stable state." This is a design stance, not a defect. DNA should likewise not promise convergence at a point in time.
- API concepts page: "Kubernetes also provides consistent list operations so that API clients can effectively cache, track, and synchronize the state of resources." The list-then-watch and the 410 Gone re-list rule are in sections the fetch tool truncated. I did not verify them in this run. They are widely known behavior and should be checked at the page before being cited.

## Claim A3-07

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: RFC 5861 and RFC 9111
- URL: https://www.rfc-editor.org/rfc/rfc5861 and https://www.rfc-editor.org/rfc/rfc9111.html
- Type: paper (IETF specification)
Notes:
- RFC 5861 is "Informational", an Independent Submission, not a standard.
- stale-while-revalidate: a cache MAY serve a stale response for the given seconds and SHOULD revalidate "without blocking".
- stale-if-error: on a 500, 502, 503 or 504, a stale response MAY be used. The value is "the upper limit to staleness". Stale responses "SHOULD still be visibly stale" (Age header).
- RFC 9111 section 4.2.4: a cache must not serve stale unless disconnected or permitted by client or origin. It mentions RFC 5861 extensions as such a permission. RFC 9111 itself does not define the two directives.
- RFC 9111 section 4.3: validation uses entity tags with If-None-Match. A 304 lets the cache reuse its stored copy.
- Mapping to DNA: cache entry = stored response; fetch time = Date/Age; version stamp = ETag; "freshness bound before an action" = max-age or must-revalidate for that read. DNA can reuse the standard words.
- Difference: HTTP caches serve the same bytes to many clients and have one origin. DNA's cache entries may hold derived data (backlinks, associations) that no single origin response carries. The HTTP model covers the cached copy, not the derived index.

## Claim A3-08

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: GitHub Docs, Best practices for using the REST API
- URL: https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api
- Type: official docs
Notes:
- Verified: "Making a conditional request does not count against your primary rate limit if a `304` response is returned." The request must carry a valid `Authorization` header.
- "Most endpoints return an `etag` header, and many endpoints return a `last-modified` header." Send the saved value in `if-none-match` (or `if-modified-since`).
- "A conditional request only saves you time and rate limit if the endpoint returns `304 Not Modified`." Not all endpoints do.
- Not supported for unsafe methods (POST, PUT, PATCH, DELETE).
- GitHub says: "You should subscribe to webhook events instead of polling the API for data." If polling, honor `x-poll-interval`.
- The rate-limits page (https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api) gives 5,000 requests per hour per user or installation (more with Enterprise Cloud and with scaling for large installations), and secondary limits of 100 concurrent requests and 900 points per minute for REST. That page does not mention 304.
- Gap: the page is about REST. I did not verify that GraphQL queries support ETag revalidation. Treat it as unverified.

## Claim A3-09

Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: GitHub Docs, Handling failed webhook deliveries; Best practices for webhooks; webhook events and payloads
- URL: https://docs.github.com/en/webhooks/using-webhooks/handling-failed-webhook-deliveries ; https://docs.github.com/en/webhooks/using-webhooks/best-practices-for-using-webhooks ; https://docs.github.com/en/webhooks/webhook-events-and-payloads
- Type: official docs
Notes:
- "GitHub does not automatically redeliver failed deliveries." You can redeliver by hand, or with a script that lists deliveries with status other than OK.
- Timeout: respond with 2XX within 10 seconds, or the delivery is a failure. Docs advise queuing work.
- Redelivery keeps the same `X-GitHub-Delivery` header. The docs do not use the word idempotency, but the header allows dedupe (inference).
- The docs do not state a redelivery retention window and do not state any ordering guarantee.
- Payloads over 25 MB are not delivered at all.
- The `issues` event has a `transferred` action ("An issue was transferred to another repository") and a `deleted` action. The documented payload for `transferred` lists `changes` and `issue`. DNA can use this event to add an alias. That event can itself be lost, so the on-read check (old handle resolves to a new native ID) stays as the backstop.
- Result: GitHub is at-most-once unless the integrator builds redelivery. That supports the need for a scheduled repair pass.

## Claim A3-10

Date: 2026-12-16
Status: contradicts
Confidence: high
Source:
- Label: Asana Developers, Webhooks guide; Rate limits; Events
- URL: https://developers.asana.com/docs/webhooks-guide ; https://developers.asana.com/docs/rate-limits ; https://developers.asana.com/docs/get-events-on-a-resource
- Type: official docs
Notes:
- The guide says: "This system is designed for at-most-once delivery, meaning in exceptional circumstances we may fail to deliver events." Webhooks "cannot be replayed once delivered."
- Retries: after no 2xx within 10 seconds, Asana retries with exponential backoff for up to 24 hours, then deletes the webhook. A heartbeat goes out every 8 hours; no response for 24 hours also deletes it. A removed resource deletes the webhook after 72 hours.
- Asana recommends: for use cases that cannot tolerate misses, "build a fallback polling system". Payloads are minimal, so integrations "make additional requests to the API to retrieve the latest state".
- Latency: under a minute on average, usually within 10 minutes, sometimes longer.
- Events API: a sync token gives events from the point it was made. One token covers up to 100 events. Tokens expire after at most 24 hours. On expiry the API returns 412 with a fresh token, and "you must fetch the full dataset for this query now". This is the level-triggered fallback built into the API.
- Rate limits: 150 per minute (free) or 1,500 per minute (paid) per token, plus concurrency limits (GET 50, writes 15) and an unpublished cost limit.
- The docs do not mention ETag or conditional requests. No cheap "unchanged" check is documented.
- Webhooks can also be deleted by Asana. The worker must notice a dead subscription and recreate it.

## Claim A3-11

Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Linear Developers, Webhooks; Rate limiting
- URL: https://linear.app/developers/webhooks ; https://linear.app/developers/rate-limiting
- Type: official docs
Notes:
- Failure = unavailable, slower than 5 seconds, or non-200. Retry at most 3 times: after 1 minute, 1 hour, and 6 hours. A continually failing webhook "might be disabled" and "must be re-enabled again manually".
- The page does not state a delivery guarantee, does not discuss duplicates, and does not state ordering. A `Linear-Delivery` UUID header exists; the page does not say whether it repeats on retry.
- `webhookTimestamp` is for replay protection (within a minute).
- Rate limits: 2,500 requests per hour per API key; 5,000 per hour per OAuth user; 3,000,000 or 2,000,000 complexity points per hour; 10,000 points per single query. HTTP 429 with `Retry-After`.
- Linear says: "One thing that we especially discourage is polling the API to fetch updates." So the schedule pass must be light on Linear and lean on webhooks plus an occasional bounded sweep.
- The rate-limit page does not mention ETag or conditional requests.
- Webhook disabling means silent loss until someone re-enables it. A repair worker should detect a disabled webhook (for example, no events for a long time) and report it.

## Claim A3-12

Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Nango blog, "Best two-way data sync tools for API integrations"; Nango docs, Deletion detection; Nango Data Sync page
- URL: https://nango.dev/blog/best-two-way-data-sync-tools-for-api-integrations/ ; https://nango.dev/docs/guides/functions/syncs/deletion-detection ; https://nango.dev/platform/data-sync
- Type: blog (builder write-up) and official docs (vendor; the vendor sells this product)
Notes:
- "Webhooks can arrive twice, out of order, or not at all, so you cannot trust them blindly." Recommended: idempotent writes keyed by a stable ID.
- The Data Sync page describes webhooks for speed backed by periodic polling that reconciles missed changes (search summary; not fetched in full).
- Merge rule: Nango can be set to ignore older updates, so a slow poll does not overwrite a newer webhook update. DNA needs the same rule: compare version stamps before overwrite.
- Deletion: incremental syncs cannot detect deletes unless the API offers a deleted-records endpoint or a flag. Full syncs compute deletes by diff.
- False-delete guard: Nango runs the delete diff only if the sync run "completes successfully without any uncaught exceptions". A partial read gives false deletes. The docs advise against irreversible actions based only on reported deletes.
- Vendor claims, no measurements given.

## Claim A3-13

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Airbyte docs, Incremental Sync - Append; Linear connector page; Resumability page
- URL: https://docs.airbyte.com/platform/using-airbyte/core-concepts/sync-modes/incremental-append ; https://docs.airbyte.com/integrations/sources/linear ; https://docs.airbyte.com/platform/understanding-airbyte/resumability
- Type: official docs (from a web search summary; pages not fetched in full)
Notes:
- Incremental sync is `WHERE cursor_field >= last max cursor`. If a record changes without moving the cursor, it is missed.
- Airbyte gives an at-least-once guarantee for incremental replication. Sources "should prefer resending data if the cursor field is ambiguous." Duplicates are expected.
- Deleted records are not removed from the destination for Linear (and several other sources). The documented fix is a full refresh and diff.
- Full refresh is the fallback when no cursor exists.
- Lesson: at-least-once with idempotent apply is the accepted contract. DNA's repair must be idempotent.

## Claim A3-14

Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: wzhudev, "Reverse Linear Sync Engine" (endorsed by Linear's CTO per search summary)
- URL: https://github.com/wzhudev/reverse-linear-sync-engine
- Type: blog (builder write-up; reverse engineering, not official)
Notes:
- Every server change gets a monotone sync ID that spans the database. The author calls it the "version number of the database".
- Client compares its `lastSyncId` with the server's. If lower, it knows it missed deltas and requests the missing range.
- Bootstrap is full when there is no local state or models are outdated; otherwise the client catches up with deltas.
- The author states there is no affiliation with Linear and "there may be inaccuracies". It is based on minified frontend code.
- Lesson: the strongest repair is a gap detector over a total order. Third-party APIs usually do not give DNA one. Asana's sync token is the closest (A3-10). GitHub offers none for issues, only ETag and timestamps.
- This is Linear's client-to-server sync. It is not a public API that DNA can use.

## Claim A3-15

Date: 2026-12-16
Status: supports
Confidence: low
Source:
- Label: Nango blog, "How to build a real-time Google Calendar API integration"
- URL: https://nango.dev/blog/how-to-build-a-real-time-google-calendar-api-integration/
- Type: blog (builder write-up; vendor)
Notes:
- Reported only from a search summary; page not fetched.
- Conclusion given: push notifications give speed, a scheduled incremental sync (for example hourly) gives reliability.
- Same shape as DNA's on-event plus on-schedule split. Low confidence because I did not read the page. No measurements were seen.

## cyber-truss: same pattern or not

Judgment: related in family, not the same pattern. Treat truss controllers as the writers of declared state, and treat DNA's repair worker as a maintainer of observed state. Do not reuse the word "controller" for the worker without saying so.

What matches:
- The docs name the source. "The name follows established use. A Kubernetes controller reconciles one kind of resource toward desired state, and a controller does the same for one artifact-set." (`/home/unional/code/cyberuni/cyber-truss/apps/web/src/content/docs/model/controller.mdx` lines 30-31.)
- A controller "holds" one set consistent (same file, lines 12-15, 88-90). Existing tools such as tsc and Biome are called controllers (lines 25-28).
- Settling is not required to be final: a scheduled "audit loop" runs "outside normal operation" and reads across sets (`connections.md` lines 160-172). That is the closest thing to a periodic level-triggered pass.
- A strain is "a connection whose relation does not currently hold" (`glossary.md` lines 258-262). That is a drift report, like DNA's reported disputes.
- A conflict is not resolved by writing: "When no state of a set can meet the joined criteria, the controller cannot resolve it by writing, and a conflict needs a recorded decision" (`controller.mdx` lines 98-100). `join.md` lines 89-120 state the same: conflict is resolved by decision, not replay. This matches DNA's rule that the worker never settles a disputed relation and only reports it.

What differs:
1. Source of truth. In truss the desired state is declared criteria (specification) and the controller changes the artifact to meet them. In DNA the stores own the facts and the worker changes only DNA's own cache and indexes. DNA's worker never writes the desired state; it has none. Truss controllers write to the set they hold (`controller.mdx` lines 82-83: "The workflow hands each write to the set's controller. The controller writes.").
2. Trigger. Truss controllers are called by workflows through three calls, Ask, Write and Reconcile (`controller.mdx` lines 109-121). They are request-driven, not a continuous loop. Only the audit loop is scheduled. DNA's worker has three triggers by design. The truss model has no equivalent of a webhook or of resync, and its docs say nothing on missed events.
3. Observed state and caching. Truss has no cache and no staleness window for observed state. `glossary.md` line 253 uses "Staleness" for artifacts left inconsistent by a change, not for cache age.
4. Judgment. Truss controllers range from agents to deterministic code (`controller.mdx` lines 17-23) and may derive criteria. DNA's worker should be deterministic and idempotent. Putting an agent in the repair loop would break the "dropped and rebuilt" rule.
5. Scope. A truss set has exactly one controller (`controller.mdx` lines 88-90). A DNA entry may be touched by read-path, webhook-path and scheduled-path repairs. These need a single serialisation point (for example a per-datum lock or version-stamp compare-and-set).
6. Status. Truss is design only: "Nothing described here is built" (`controller.mdx` lines 8-10). It gives no measured evidence on loops.

Where truss helps DNA: it offers a vocabulary for the dispute path. A DNA relation that both ends contradict is a strain or conflict. The report-and-decide rule is already worked out there (`join.md` lines 89-120).

Open point: the decision "who wins on dispute" is owner-level in both. Truss says a recorded decision. DNA's spec says a relation is present if either end records it (`spec.md` lines 72-76), so "disputed" for DNA means something narrower, such as two ends naming different targets. That definition is not in the spec.

## Contradictions and gaps

Contradictions:
- The premise says "at-least-once" is a typical store guarantee. Asana's docs say at-most-once (A3-10). GitHub redelivers only on request (A3-09). Linear retries three times then may disable (A3-11). Treat every webhook as lossy.
- Merkle-tree anti-entropy is the headline Dynamo and Cassandra repair, but DNA cannot use it as is: it needs both sides to maintain hash trees (A3-02). Per-entity ETags and cursor re-lists are the practical equivalent.
- Linear's sync engine is the best "keep a cache current" model found, but it is Linear's own client protocol (A3-14). It does not transfer to DNA.

Gaps (not verified in this run):
- Whether GitHub GraphQL supports conditional requests or 304. Only REST was checked.
- Whether Asana or Linear support ETag or If-None-Match. Their docs do not mention it. A live probe of the API with `curl -I` would settle it. I did not run one, because that needs credentials.
- GitHub webhook redelivery retention window and ordering: not stated in the docs read.
- Whether Linear's `Linear-Delivery` ID repeats on retry.
- Kubernetes 410 Gone and bookmark behavior (A3-06): the relevant page sections were truncated. Needs a re-fetch of the exact section.
- Airbyte and Nango Calendar claims (A3-13, A3-15) come from search summaries.
- No builder write-up with measurements (staleness rates, missed-event rates, repair cost) was found for any of the three stores. Numbers in this file are documented limits, not measured behavior.
- GitHub node ID change on issue transfer is asserted in the spec; I did not check it here. The `transferred` webhook exists (A3-09).
- How DNA detects a deleted datum in a store with no deleted-records feed is open. Nango's rule (diff over a full, successful read) is the known answer (A3-12).
