# DNA as a system: conclusion

## Last updated

December 2026

## Where this stands (2026-12-22)

The choices left open here were made on 2026-12-22, in the [decision log](../../packages/dna/docs/decisions.md): DNA keeps everything, connections included, in SQLite (D31, D40), and no log in git. [ADR-0001](../../docs/adr/0001-what-dna-owns.md) says what DNA owns.

## Question

The owner has decided that DNA becomes a system (shape O12): a connection layer that owns
identities, stated relations, removals, associations and retrieval indexes, plus a native
store for datums with no other home, a metadata cache, and a repair worker. What should
that system own, store and do, judged against tools that already do part of it? The answer
feeds the framing ADR, "DNA is a system: what it owns and what it doesn't".

## Verdict

The evidence supports O12. The closest prior art, beads, states the same layering and
enforces it with tooling: a core graph, applications on top, and storage below (F1). The
repair worker is sound only if it is level-triggered and includes a scheduled full pass,
because every store's webhooks lose events (F6). Dependency-driven invalidation, the
mechanism behind Docker's build cache and behind keeping agent context fresh, belongs in
DNA. It is P4 ("a copy is never a home") extended with version stamps, and it runs on the
same three triggers as the repair worker (F9).

Two results narrow the design. First, the tools closest to DNA mirror content: beads and
Vercel Board copy it both ways, so each fact gets a second home (F4). The owner's answer
is that DNA caches instead. A cache flows one way, names its source, and can be dropped.
No tool studied does exactly that, so it is what DNA must prove. Second, each change
to DNA's data is a new fact, but the state those facts describe is edited all the time.
The facts merge by union, and each field needs a merge rule for its state. Content must stay erasable, so it does
not belong in a log in git: once pushed, it cannot be taken back. A log in git still fits
relation entries that hold no content. The native store needs an engine that can delete,
and which one is left to the store-fit research (F5, F10).

The owner's sense that DNA relates to new agent version control holds in a narrow form
(F8). Anthropic's Scion and OpenAI's Pando are storage for code. Both identify content by
its hash, which is the opposite of DNA's identity rule. Vercel Board is the one real
overlap: it links work across Slack, GitHub and Linear, keeps tombstones, and gives
claims on a lease. It is prior art, and a store DNA could link to.

The findings below are this topic's. Cite them as "dna-as-system F1" to keep them apart
from the cynapse-on-dna findings.

### F1 The layering is right, and the native store must be cheap per write

beads' charter says beads "should not know about orchestration layers built on top of it"
and "should not become a storage engine". A lint rule enforces the storage boundary
([E001](evidence.md#claim-e001)). This is O12's shape: DNA in the middle, cynapse on top,
a storage engine below. The charter also shows that pressure to pull application concepts
into the core never stops.

Gas Town keeps mail in beads, so each message becomes a Dolt commit. Its own docs steer
agents to `gt nudge`, which stores nothing, for routine messages, and an open issue calls
beads "fragile" as runtime state ([E025](evidence.md#claim-e025),
[E028](evidence.md#claim-e028)). DNA's native store will hold agent messages. It must not
make every message a versioned commit.

### F2 Identity must be separate from address, and a retired ID must stay retired

In beads, IDs serve as both identity and address, so collision repair orphans references
([E004](evidence.md#claim-e004)). mcp_agent_mail rebuilds its database from an archive,
renumbers agent rows, and mail addressed to an old ID is silently lost
([E022](evidence.md#claim-e022)). Both support DNA's rule that identity is not a handle,
and plan P2 and P3.

beads now writes a permanent tombstone for each ID it deletes, so a late retry cannot
create the row again ([E009](evidence.md#claim-e009)). An open proposal asks that a purged
ID say what it was and where it went ([E010](evidence.md#claim-e010)). DNA's native store
needs both: IDs that are never reused, and an alias or forwarding record on a move.

### F3 Relations live at one end, and removal by overwrite loses data

Every tool studied records a relation at its source end and answers the reverse direction
with a query. None stores a named inverse ([E005](evidence.md#claim-e005) to
[E007](evidence.md#claim-e007), [E017](evidence.md#claim-e017)). beads resolves
cross-store edges at query time and never caches them ([E014](evidence.md#claim-e014)).
This matches plan P1: one home, and any other statement of the relation is a derived
backlink.

beads first removed tombstones, then added small permanent ones back
([E008](evidence.md#claim-e008), [E009](evidence.md#claim-e009)). Its sync settles a
status conflict last-write-wins, so a claim made after a remote close silently reopens the
issue ([E011](evidence.md#claim-e011)). This is the failure P15 guards against: a removal
recorded only as an overwrite can be undone by a stale write. P15's retraction, which
names the assertions it removes, does not have this failure.

### F4 The closest tools mirror content; DNA caches it

beads syncs GitHub, GitLab, Jira and Linear data both ways, and settles conflicts by
last-write-wins or by a fixed winner ([E013](evidence.md#claim-e013)). Vercel Board copies
messages, edits and deletes between its threads and Slack, GitHub and Linear. Vercel's API
holds the records of which message is which ([E076](evidence.md#claim-e076) to
[E078](evidence.md#claim-e078)). Board's link records sit in one place, as a relation
datum does in plan P1's third kind of home.

A mirror that syncs both ways gives a fact two homes, which DNA's fifth principle forbids.
The owner's position (2026-12-16) is that DNA caches instead. A cache can be called a
copy, but it differs in direction and authority. A cache entry stays a cache while it:

- names its source,
- carries its fetch time and version stamp,
- is never edited as the truth,
- can be dropped without losing anything,
- is checked at the source before any action is taken on it.

It becomes a forbidden copy when anyone can edit it, or when it is the only place a fact
lives. This is P4 stated for the cache. No tool studied caches by these rules across
stores. Nothing shows the approach failing, and nothing shows it working at scale.

### F5 Dolt fits P15's model, and costs a lot to run

What fits: writes are local and become visible elsewhere after a push and a pull. Dolt can
use a plain git repository as a remote, under `refs/dolt/data`
([E034](evidence.md#claim-e034)). A relation log could therefore be shared over the git
remote a project already has, without a hub. That changes P15's limit, "visible on one
machine until the hub exists". Rows that are only inserted, each with a unique ID, merge
without conflict, and a retraction written as its own row avoids the conflict that a
delete racing an edit causes ([E036](evidence.md#claim-e036),
[E038](evidence.md#claim-e038)).

What costs: every beads write is a commit, and history grows to gigabytes for a few
thousand issues. `dolt gc` cannot reclaim it. The fix rewrites history, and every other
clone must clone again ([E045](evidence.md#claim-e045), [E046](evidence.md#claim-e046)).
Only Go can embed Dolt. A TypeScript tool runs a `dolt sql-server` process or calls the
CLI ([E041](evidence.md#claim-e041), [E042](evidence.md#claim-e042)). beads pins one exact
Dolt version ([E047](evidence.md#claim-e047)), and bugs in git remotes were still being
fixed in December 2026 ([E035](evidence.md#claim-e035)). beads keeps its ephemeral data
(the event table and short-lived "wisp" issues) in clone-local tables that are never
versioned or pushed ([E043](evidence.md#claim-e043)). P4's derived copies, which can be
rebuilt, could be kept the same way.

The same "share over the git remote" property is available from an append-only file of
entries committed to git. That is the baseline. Dolt is worth its cost only if DNA needs
SQL queries over the log's history, or cell-level merge of rows that change. F10 compares
the other options.

### F10 Changes merge as facts, state is edited, and content must stay erasable

An earlier version of this finding said DNA's data is a set that only grows, so storage
needs no merge engine. The owner corrected that premise: cynapse messages can be edited,
and editing is continuous (a task saves as it is typed, and gains fields when it joins a
project). The replacement comes from
[dna-pure-store F8](../dna-pure-store/conclusion.md#f8-what-this-changes-in-dna-as-system-f10):

- **The facts merge by union.** A change is a fact with a unique ID. Relation entries and
  retractions (plan P15) already have this shape, and so can a field edit.
- **The state needs a merge rule for each field.** Last writer wins, with the losing values
  kept, needs no coordination. Text that two writers type into at once needs a sequence
  CRDT (Q20). Removal, "all" and counts need one party to set the order (dna-pure-store
  F3).
- **The log does not grow without bound.** Coalescing, thinning older history and erasure
  all remove facts (dna-pure-store F2, F4, F5).
- **A log in git cannot erase pushed content.** Clones, forks and cached views keep it.
  Content stays out of git, or is encrypted per datum so that destroying the key erases it
  (dna-pure-store F5).

What this leaves of the storage recommendation:

- **Relation log:** the beads_rust design still fits ([E106](evidence.md#claim-e106)), an
  append-only log in git with a local SQLite index built from it, as long as an entry holds
  identities and a relation type and no content. Write one immutable file per entry, or one
  file per writer per day. A single shared file conflicts when two machines append to it.
  Shard directories: GitHub recommends at most 3,000 entries in one directory, and at most
  10 GB per repository ([E107](evidence.md#claim-e107)). No source gives the object count
  where git itself slows down.
- **Native store:** an engine that can really delete, outside git. Local SQLite is the
  simplest candidate, along with the cache, the indexes and the change feed. `node:sqlite`
  removes the native addon, but it is stable only from Node v27. Node v26 still marks it a
  release candidate ([E108](evidence.md#claim-e108)). Whether local is enough depends on
  whether several machines edit the same datum (Q18).
- **Dolt:** no longer only a fallback. Its cell-level merge (F5) is one of the ways to merge
  edited state (O21). Its running costs in F5 still apply, and one of them bears on erasure:
  removing old history means rewriting it, and every other clone must then clone again.

One precedent counts against a log in git for edited rows. beads removed its JSONL-in-git
sync and moved to Dolt (cynapse claims PR03 to PR05, in cynapse's
`.research/agent-messaging-architecture/`). Its JSONL was an export of mutable rows, not a
log of facts, and beads never gave its reason, so the precedent is weak.

The engine is not chosen here. The store's requirements come first, then research that
scores engines against them.

Watch: Turso's Rust rewrite of SQLite is pre-1.0, and its sync needs Turso Cloud and
settles conflicts by "last push wins" ([E109](evidence.md#claim-e109)). iroh-docs has the
right set-union model but no current Node package ([E116](evidence.md#claim-e116)).
The CRDT libraries ([E115](evidence.md#claim-e115)) are needed only if two writers type
into the same text at once (Q20, O22).

Rejected:

- No recent release: cr-sqlite, whose last release is from January 2024
  ([E111](evidence.md#claim-e111)), and CozoDB, sled and Kuzu
  ([E113](evidence.md#claim-e113)).
- They replicate a database but do not merge one: Litestream and LiteFS
  ([E112](evidence.md#claim-e112)).
- They need a server: TerminusDB ([E114](evidence.md#claim-e114)), ElectricSQL and
  PowerSync.
- No Node binding found: redb and fjall (the comparison table in
  [`angles/a6-storage-options.md`](angles/a6-storage-options.md)).

Speed does not decide. An embedded SQLite query is a function call, not a network round
trip ([E105](evidence.md#claim-e105)). A remote store's API takes far longer. redb's own
benchmark, run by redb's author, puts SQLite last on durable writes, at 142 transactions a
second ([E110](evidence.md#claim-e110)). That is still far above thousands of messages a
day, and batching writes into one transaction raises it. No source measures a workload
like DNA's, so a prototype must.

### F6 The repair worker must be level-triggered, with a scheduled full pass

Dynamo and Cassandra layer read repair, hinted handoff and scheduled repair. Cassandra
says the first two are "not an alternative to performing full repair"
([E053](evidence.md#claim-e053) to [E056](evidence.md#claim-e056)). Kubernetes says a
controller is "level driven, not edge driven" ([E057](evidence.md#claim-e057)). DNA's three
triggers (on read, on events, on a schedule) follow this layering.

Webhooks are lossy in all three stores. Asana's are "designed for at-most-once delivery".
GitHub "does not automatically redeliver failed webhook deliveries". Linear retries three
times and may then disable the hook ([E061](evidence.md#claim-e061) to
[E063](evidence.md#claim-e063)). Events can only speed the worker up. Sync tools that
read by cursor cannot see deletes, so each adds a full listing. They mark a record
deleted only after a full listing that succeeded, never after a partial one
([E064](evidence.md#claim-e064), [E065](evidence.md#claim-e065)). DNA needs the same
pass to find moved and deleted datums.

A conditional request that returns 304 does not count against GitHub's primary rate limit
([E060](evidence.md#claim-e060)). The docs of Asana and Linear do not mention conditional
requests. The cheap freshness check is documented for GitHub only.

Three repair paths can touch one cache entry, so updates to it need one serialization
point, such as a compare-and-set on its version stamp.

### F7 cyber-truss's controllers are a related pattern, not the same one

cyber-truss takes its controllers from Kubernetes. Its audit loop is a scheduled pass, and
a strain is a reported drift (`controller.mdx` lines 30 to 31, `connections.md` lines 160
to 172, `glossary.md` lines 258 to 262, in the cyber-truss repository). Both systems also
share one rule: a conflict is settled by a recorded decision, never by writing
(`controller.mdx` lines 98 to 100, `join.md` lines 89 to 120). DNA's worker reports a
disputed relation and does not settle it.

They differ in what they write. A truss controller changes an artifact toward declared
criteria, and workflows call it on request. DNA's worker keeps observed state. It writes
only DNA's own cache and indexes, has no desired state, and runs on its own triggers. The
ADR should not call the worker a controller. Details are in
[`angles/a3-cache-repair.md`](angles/a3-cache-repair.md).

### F8 The new agent version control is mostly about code, and Vercel Board overlaps

Anthropic's Scion is used only inside Anthropic. Its unit is a changeset, "an entry in a
write-ahead log", with content-addressed pointers. A ref moves by compare-and-swap on one
row, and the post says Scion is "by no means a suitable replacement for git for general
use" ([E068](evidence.md#claim-e068) to [E070](evidence.md#claim-e070)). OpenAI's Pando
keeps git and replaces its server ([E072](evidence.md#claim-e072),
[E073](evidence.md#claim-e073)). Vercel has no version control system. Its Board is an
experimental message and task store, with tasks claimed under a lease, tombstones on
delete, and sync to Slack, GitHub and Linear ([E076](evidence.md#claim-e076) to
[E079](evidence.md#claim-e079)).

Scion and Pando identify content by its hash. DNA does not, and its spec set content IDs
aside. Neither links anything across stores. Two ideas carry over. Scion's "derived data"
is computed from the changesets by one generic mechanism and is never the truth, as DNA's
retrieval indexes are meant to be ([E069](evidence.md#claim-e069)). jj's change ID, which
survives a rewrite, is the nearest published model of identity kept separate from content
([E082](evidence.md#claim-e082), secondary source).

### F9 Dependency-driven invalidation belongs in DNA, and is P4 with version stamps

Docker's classic build cache is a linear chain: one changed step rebuilds every later
step. BuildKit stores the build as a graph keyed by each step's inputs, so unrelated
branches survive ([E086](evidence.md#claim-e086), [E087](evidence.md#claim-e087)). Prompt
caching has the linear shape: any change invalidates everything after it
([E094](evidence.md#claim-e094), [E095](evidence.md#claim-e095)). Build systems record
what each output was built from, check it on demand, and stop when a rebuilt output is
unchanged ("early cutoff"; [E089](evidence.md#claim-e089) to
[E091](evidence.md#claim-e091)).

No source uses the name "agentic context slice invalidation". The closest work is
Concord. It links each observation in an agent's context to its source, version and
range. When the source changes, it updates, annotates or suppresses the stale context
before it is reused ([E099](evidence.md#claim-e099)). It does not revise summaries or
plans built from stale context ([E100](evidence.md#claim-e100)). Invalidation Contracts
puts a version stamp on each cached item, and found that evicting single rows works while
evicting whole tables does harm ([E101](evidence.md#claim-e101)).

For DNA this is one mechanism. Each derived thing (a backlink, a cache entry, an index
entry, a context slice) records the datums it was built from, the part of each it used,
and the version stamp it saw. DNA keeps a reverse index from datum to derived things, a
feed of changes, and an API that answers fresh, stale or unknown. Its triggers are the
repair worker's: events mark things stale, a read verifies before use, and a schedule
sweeps what events missed. The repair worker and invalidation should be one design.

DNA cannot know that an agent's reasoning used a datum. cynapse must record that use, as a
derivation record, when it builds a slice.

The owner's reading (2026-12-16), still exploratory: an agent harness invalidates context
like Docker's steps, where an invalidated turn invalidates every turn after it. The
evidence agrees: a provider's prompt cache keys each block on everything before it
([E094](evidence.md#claim-e094)). In DNA terms a conversation is an ordered list (a view),
and the prompt cache is a derived thing whose inputs are every earlier turn in order. The
chain is the general graph's strictest case.

The owner also sees the spread of invalidation as similar to cyber-truss. That holds for
the spread, not for the repair (F7). A change that makes connected relations "not
currently hold" is close to a truss strain. It fits the settled rule that content does not
travel under DNA, because only a "may be stale" mark travels; checking it and reading the
content happen at read time.

Version stamps and timestamps do different jobs, and the cache rule already asks for
both. A stamp answers "did it change?" and is compared only for equality: the store's
ETag, its `updated_at` used as a token, or a hash of the fields DNA reads. A fetch time
answers "how old is this?" and drives freshness bounds. A timestamp alone is a weak stamp:
clocks drift between machines, and two edits inside the store's timestamp resolution look
the same. For its own changes, DNA can keep one counter that rises with every change, as
Salsa does ([E090](evidence.md#claim-e090)), so "has anything changed since revision R"
is one comparison.

## Reference material

### What the evidence suggests each part owns

The ADR decides this. The table states what the evidence supports.

| Concern | DNA | cynapse and other applications | The source store | Evidence |
| --- | --- | --- | --- | --- |
| Identity, aliases, forwarding of moved and retired IDs | Owns | Uses | Mints the native ID | F2 |
| Stated relations, their home, retractions | Owns the record and the rules | Writes through DNA | Holds the home when it is a store link or an end | F3, plan P1, P15 |
| Associations | Owns storage and indexes | Computes them | None | checkpoint Q10 |
| Content of a datum with another home | Caches it one way, under P4; never mirrors it | Reads through DNA or from the store | Owns | F4 |
| Content of a datum with no other home (messages, notes) | Native store, as facts per change; editable and erasable; how much history is kept is set per instance | Defines the message types | None | F1, F10 |
| Cache, retrieval indexes, backlinks | Owns; stored apart from versioned data | Reads | None | F5, F6 |
| Repair worker | Owns; level-triggered, three triggers, one serialization point per entry | None | Sends events, which can be lost | F6 |
| Version stamps, derivation records, reverse index, change feed, staleness API | Owns | Registers what it derives | Gives `updated_at` or an ETag where it can | F9 |
| What a context slice is, what to do when it goes stale, prompt layout | None | Owns | None | F9 |
| Settling a disputed relation | Reports it | A person or an agent decides | None | F7, plan P1 |
| Orchestration: routing, assignment, claims | None | Owns | None | F1 |
| Storage engine | Relation log without content: append-only files in git. Native store: an engine that can delete, not chosen. Cache, indexes: local SQLite | None | None | F5, F10 |

### Repair and invalidation triggers

| Trigger | Repairs | Required? | Source pattern |
| --- | --- | --- | --- |
| On read | The entry being read; blocks only before an action | Yes | Read repair, stale-while-revalidate |
| On store event | Latency | No: an optimization, since events are lost | Watches, webhooks |
| On schedule | Everything events missed, deletes and moves | Yes | Anti-entropy, Kubernetes resync, full listing |

## Confidence

Medium-high overall.

- High: the layering (F1), the identity lessons (F2), the lossy webhooks and the need for
  a scheduled pass (F6), and the facts about Scion, Pando and Board (F8). The main session
  reread these at the source.
- Medium: the storage shortlist (F10). The fit argument is from the data's shape, and its
  first version got that shape wrong. No engine was run, and the only benchmark found is one engine author's own.
- Medium: Dolt's fit and costs (F5). The model claims come from Dolt's own docs. The costs
  come from beads, one heavy user. There are no published numbers for a git remote.
- Medium: invalidation (F9). The build-system theory is well established, but the
  "Build Systems à la Carte" claim rests on a search summary. The agent-context papers are
  recent, small, and from workshops or preprints.

## Strongest support

- beads' charter states DNA's layering and enforces it with a lint rule
  ([E001](evidence.md#claim-e001)).
- Kubernetes: "level driven, not edge driven" ([E057](evidence.md#claim-e057)). Cassandra:
  hints and read repair are not an alternative to full repair
  ([E056](evidence.md#claim-e056)).
- Webhooks are lossy in all three stores, by their own docs ([E061](evidence.md#claim-e061)
  to [E063](evidence.md#claim-e063)).
- Two separate tools lost references when IDs doubled as addresses
  ([E004](evidence.md#claim-e004), [E022](evidence.md#claim-e022)).
- Concord, built for agents, uses the derivation-record mechanism and pairs it with
  handling policies ([E099](evidence.md#claim-e099), [E100](evidence.md#claim-e100)).

## Strongest counterevidence

- No tool studied links without copying (F4). The tools closest to DNA chose to copy.
- beads moved to Dolt and now runs a history-squash runbook for its growth
  ([E045](evidence.md#claim-e045)). A versioned store for messages costs more than it
  looks.
- Gas Town's own docs steer agents away from storing routine messages
  ([E025](evidence.md#claim-e025)). Not every message may deserve a home in the native
  store.
- Concord admits it loses events and does not revise reasoning built from stale context
  ([E100](evidence.md#claim-e100)). Invalidation cannot reach what was never recorded.

## Not supported

- That Anthropic, OpenAI or Vercel is replacing git for general use. Anthropic says the
  opposite, OpenAI kept git, and Vercel has no version control system (F8).
- That any of these projects uses identity separate from content, as DNA does. Only jj does,
  and only for code changes.
- That a published algorithm called "agentic context slice invalidation" exists.
- That Dolt's git remote performs well. No numbers were found.
- That conditional requests are free on Asana or Linear. Their docs do not say.

## Thin evidence

- No measured staleness, missed-event or repair-cost data for GitHub, Asana or Linear.
- No numbers for Dolt over a git remote, and the history-growth figure is beads' alone.
- beads' Graph Preview 2 specs and its pluggable-storage proposal were not read
  ([E031](evidence.md#claim-e031)). They may bear on DNA directly.
- "Build Systems à la Carte", Adapton and Skip were read only through summaries.
- Vercel Board's lease length differs between its docs (up to 5 minutes) and its blog
  example (1 hour) ([E079](evidence.md#claim-e079)).
- The Kubernetes sections on `410 Gone` and bookmarks were not read in full
  ([E058](evidence.md#claim-e058)).

## Recheck triggers

- beads ships Graph Preview 2 or pluggable storage backends.
- Vercel Board leaves its experimental status, or publishes how it maps platform IDs.
- Anthropic or OpenAI release Scion, Pando or Code Storage to users.
- Dolt publishes figures for git remotes, or embedding beyond Go.
- A store DNA targets changes its webhook delivery guarantee.
- A prototype measures the growth of the relation log over a real month of use, and of the
  fact log under edits at save rate.
- Messages must be shared across machines, which reopens the native store's engine (F10).
- Node v27 reaches LTS, or Turso's database reaches 1.0 with sync that needs no cloud.
