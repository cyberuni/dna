# A1: Data models of agent coordination tools

Date: 2026-12-16
Scope: beads, beads_rust, mcp_agent_mail, Gas Town. Read at source (shallow clones, not built or run).
Commits read:
- beads `4c21ddec803fe9c9c36e23d4605b0eade98af753`
- beads_rust `0b7e4f71375b4a71346a778f1b77dc0b2f5c18a1`
- mcp_agent_mail `564ec94affffeca4c3988a8a99004ea26f6dbd5f`
- gastown `94cc82289d2ead275a62e1db4ef1d4ada4a1f98e`

Base URLs: `https://github.com/gastownhall/beads/blob/4c21dde/`, `https://github.com/Dicklesworthstone/beads_rust/blob/0b7e4f7/`, `https://github.com/Dicklesworthstone/mcp_agent_mail/blob/564ec94/`, `https://github.com/gastownhall/gastown/blob/94cc822/`.

## Summary per tool

### beads (Go, Dolt)

| Aspect | Finding |
|---|---|
| IDs | `<prefix>-<base36 hash>`, e.g. `bd-a1b2`. SHA-256 of title, description, creator, nanosecond timestamp, nonce. Length grows with database size (4 to 8). Collision on insert retries with nonce+1. Children are `parent.N` from a local counter. |
| Relation types | Open string (up to 32 chars). 19 built-in: `blocks`, `parent-child`, `conditional-blocks`, `waits-for`, `related`, `discovered-from`, `replies-to`, `relates-to`, `duplicates`, `supersedes`, `authored-by`, `assigned-to`, `approved-by`, `attests`, `tracks`, `until`, `caused-by`, `validates`, `delegated-from`. Only four affect ready work. |
| Direction, inverse | Directed rows. No stored inverse. The reverse view is a query (`--direction=up`). `relates-to` is written as two rows (both directions) by `bd dep relate`. |
| Home of relation | The source end: `dependencies(issue_id, target)`, primary key `(issue_id, depends_on_id)`, foreign key from `issue_id` only. Target is one of three columns: issue, wisp, or `external:<project>:<capability>`. |
| Removal | Hard row delete, edges cascade. The old tombstone/soft-delete system was removed. Dolt history is the recovery path. A newer opt-in retention sweep writes permanent `id_tombstones(id, closed_at)`. |
| Threads | `replies-to` edge plus a `thread_id` column on the edge. Messages are issues of `type=message`. |
| Sync | Dolt remotes (`bd dolt push/pull`), history under `refs/dolt/data`. JSONL is an export only. Cell-level merge, last-write-wins on status. |
| External refs | `external_ref` string on an issue (e.g. `gh-9`). Tracker integrations (GitHub, GitLab, Jira, Linear, ADO) pull and push metadata, and copy it into beads. `external:<project>:<capability>` edges resolve at query time against another beads store. |
| Left out | Webhooks, cross-tracker orchestration, attachments, comment/thread mirroring, credential vaults, UI parity. Orchestration concepts stay out of core. Storage engine stays out of beads code. |

### beads_rust (`br`, Rust, SQLite + JSONL)

| Aspect | Finding |
|---|---|
| IDs | Same family: `<prefix>-<base36 hash>`, adaptive length 3 to 8, collision probability cap 0.25. Default prefix `br`. Its content hashes differ from bd on purpose. |
| Relation types | 11 named plus `Custom(String)`: `blocks`, `parent-child`, `conditional-blocks`, `waits-for`, `related`, `discovered-from`, `replies-to`, `relates-to`, `duplicates`, `supersedes`, `caused-by`. |
| Home of relation | Source end. `dependencies` primary key is `(issue_id, depends_on_id, type)`. bd uses `(issue_id, depends_on_id)`. The target foreign key is dropped on purpose "to allow external issue references". |
| Removal | `Status::Tombstone` plus `deleted_at` and a retention TTL. Comments are "logically" deleted so the marker survives sync. |
| Sync | SQLite is working store. `.beads/issues.jsonl` is the git-tracked form. Manual `br sync` (flush, import, three-way `--merge` with a base snapshot). No daemon, no auto commit. |
| External refs | `external:<project>:<id>` dependency ids resolved through `external_projects` paths and `routes.jsonl`. No Linear or Jira sync. |
| Difference from beads | Frozen on the "classic" SQLite+JSONL design. Conformance pinned to bd v0.46.0. Dolt backend, daemon, tracker sync are listed as unsupported. It adds tables and columns (`source_system`, coordination and gate tables). It is not a schema-compatible copy of today's beads. Interchange is JSONL. |
| Left out | Auto commits, git hooks, daemon, Dolt, Linear/Jira sync, web UI, automatic multi-repo sync, real-time collaboration. |

### mcp_agent_mail (Python, SQLite + git archive)

| Aspect | Finding |
|---|---|
| IDs | Integer autoincrement `messages.id` per database. `agents.id` integer. Agent names are adjective+noun, unique per project. Project has a slug. `thread_id` is a free string (max 128). |
| Relation types | Few and fixed in the schema: message to project, sender, recipients (`to`/`cc`/`bcc` with `read_ts`, `ack_ts`), `reply_to` (parent message id), `thread_id`, `agent_links` (directed contact request with status), product-project link. |
| Home of relation | On the child or the row itself: `messages.reply_to`, `messages.thread_id`, `message_recipients` as a join table. |
| Removal | No message delete tool. Agents are retired (`retired_at`). File reservations are released by timestamp (`released_ts`). Projects archive or hard-delete under a capability token. |
| Threads | `thread_id` string groups a conversation. A reply inherits it, or sets it to the original message id. Convention: use the beads id (`bd-123`) as `thread_id`. Not enforced. |
| Sync | One SQLite database plus a git repo of markdown files with JSON frontmatter (`messages/YYYY/MM/<id>.md`, per-agent inbox and outbox copies). Single host server. Serialised by file locks. Database can be rebuilt from the archive. |
| External refs | By string convention only (`thread_id`, subject prefix `[bd-123]`, reservation `reason`). No link table. |
| Left out | Task tracking ("Don't create or manage tasks in Mail"). Beads is the status authority. |

### Gas Town (Go, on beads)

| Aspect | Finding |
|---|---|
| IDs | Uses beads ids. One Dolt database per rig and one for the town, each with its prefix (`hq-`, `gt-`, `bd-`). `routes.jsonl` maps prefix to database. Agent beads have role-derived ids (`hq-mayor`, `gt-<rig>-polecat-<name>`). Mail ids: `msg-<12 hex>`, thread ids `thread-<12 hex>`. |
| Relation types | Beads types. Convoy uses `tracks` (non-blocking, cross-rig). Mail threading is not an edge: `thread:` and `reply-to:` are labels on the message bead. |
| Home of relation | Beads' source end for edges. Mail threading lives on the message bead as labels. |
| Removal | Mail "delete" is "acknowledge and close". Wisps (ephemeral beads) are hard-deleted with no tombstone. Dolt history keeps old commits. |
| Sync | One Dolt SQL server per town. JSONL is only a 15-minute disaster-recovery export. Federation across towns is "partially implemented". |
| External refs | Planned `hop://` and `beads://` URI schemes, not implemented. Cross-reference links "not yet implemented". |
| Left out, known problems | Open issue "The Fragility of Beads in Gas Town": beads is used as runtime state, so loss or schema change breaks agents. Every `gt mail send` is a Dolt commit, so docs push agents to `gt nudge` (no storage) for routine messages. |

## Evidence

## Claim A1-01

Date: 2026-12-16
Status: supports  (relative to: "DNA as a connection layer with a native store is a sound design")
Confidence: high
Source:
- Label: beads Project Charter, scope boundaries
- URL: https://github.com/gastownhall/beads/blob/4c21dde/engdocs/PROJECT_CHARTER.md
- Type: official docs
Notes:
- The charter says "Beads should not know about orchestration layers built on top of it." Orchestration owns routing, assignment, retries, scheduling.
- Per-issue data an orchestrator needs goes into issue `metadata` first. First-class schema only when the field "has broad, durable meaning for beads itself".
- Storage boundary: "Beads should not become a storage engine." Dolt owns storage, sync, merge, crash safety. A lint rule (`depguard`) forbids Dolt imports outside the storage packages.
- Lesson: the layering "core graph, app on top, storage below" is stated and enforced by tooling in the closest prior art. cynapse on DNA matches this shape. The charter also shows the pressure to put app concepts in core is constant.

## Claim A1-02

Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: beads hash ID generator
- URL: https://github.com/gastownhall/beads/blob/4c21dde/internal/idgen/hash.go
- Type: code
Notes:
- `GenerateHashID(prefix, title, description, creator, timestamp, length, nonce)` hashes `title|description|creator|UnixNano|nonce` with SHA-256, encodes base36, keeps the low digits.
- Length 4 uses 3 bytes (24 bits), length 6 uses 4 bytes (32 bits), length 8 uses 5 bytes (40 bits). So 8 chars carry about 40 bits.
- The ID is content-seeded, not purely random. The nonce is the collision escape.

## Claim A1-03

Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: beads collision maths and adaptive length
- URL: https://github.com/gastownhall/beads/blob/4c21dde/engdocs/COLLISION_MATH.md
- Type: official docs
Notes:
- Birthday formula over 36^length. Length grows when collision probability exceeds 25% (`max_collision_prob`).
- 4 chars safe to about 500 issues. 5 chars to about 1,500. 6 chars to about 10,000.
- "Automatically retried with +1 nonce" on a local collision. This only detects collisions the writer can see. Two offline clones can still mint the same id.
- Lesson: short ids with a small length are a human-address choice, and they tie id length to database size.

## Claim A1-04

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: beads issue 7259, "ids serve both identity and address"
- URL: https://github.com/gastownhall/beads/issues/7259
- Type: issue thread
Notes:
- Hierarchical ids `parent.N` come from a local counter, so two offline clones mint the same id for different beads.
- Repair renumbers one side. Verified on bd 1.3.0: edges and labels follow a rename, text fields follow only on a full-id match. `close_reason`, comment text, the bead's own text and short-form refs do not follow.
- The reporter's answer: a durable, globally unique id "minted once and never rewritten", and a separate human-visible number derived from parentage.
- Lesson for DNA: keep identity separate from address. A rename or merge must not orphan references. This supports DNA owning identities and stating relations by identity.

## Claim A1-05

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: beads dependency table, first and split migrations
- URL: https://github.com/gastownhall/beads/blob/4c21dde/internal/storage/schema/migrations/0002_create_dependencies.up.sql
- URL: https://github.com/gastownhall/beads/blob/4c21dde/internal/storage/schema/migrations/0041_split_dependencies_target.up.sql
- Type: schema
Notes:
- Original: `dependencies(issue_id, depends_on_id, type, created_at, created_by, metadata JSON, thread_id)`, primary key `(issue_id, depends_on_id)`, foreign key only on `issue_id` with `ON DELETE CASCADE`.
- Migration 0041 splits the target into `depends_on_issue_id`, `depends_on_wisp_id`, `depends_on_external`, with `CHECK (exactly one is set)`. `depends_on_id` becomes a stored generated column (`COALESCE`).
- So an edge lives with its source. The target can be local, ephemeral, or an external string. A typed target column replaced one overloaded string.
- Lesson: they had to split "target kind" out of an untyped id string. DNA's "home end" plus an explicit target-kind matches where beads ended up.
- Side effect: schema churn broke a consumer. Gas Town issue 4495: "table wd does not have column depends_on_id" after the split.

## Claim A1-06

Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: beads types.go, dependency types
- URL: https://github.com/gastownhall/beads/blob/4c21dde/internal/types/types.go
- Type: code
Notes:
- Lines about 1499 to 1590. `DependencyType` is a string. `IsValid` accepts any non-empty string up to 32 chars, so custom types are allowed. `IsWellKnown` marks the 19 built-ins.
- `AffectsReadyWork` is true only for `blocks`, `parent-child`, `conditional-blocks`, `waits-for`.
- Types are grouped in comments: workflow, association, graph link, entity (`authored-by`, `assigned-to`, `approved-by`, `attests`), convoy tracking, reference, delegation.
- No inverse names exist in the type list. Direction is by row. The `Dependency` struct has a free `Metadata` JSON blob "type-specific edge data (similarity scores, approval details)".
- Lesson: one table holds hard (scheduling) edges and soft (weighted) edges, with metadata for the weight. DNA splits these into stated relations and associations. Beads shows the single-table path and that it needs a flag (`AffectsReadyWork`) to tell them apart.

## Claim A1-07

Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: beads graph links doc
- URL: https://github.com/gastownhall/beads/blob/4c21dde/docs/core-concepts/graph-links.md
- Type: official docs
Notes:
- `relates-to` is symmetric and stored on both issues. `bd dep unrelate` "removes link in both directions".
- `duplicates` and `supersedes` close the source issue and store `duplicate_of` or `superseded_by`.
- `replies-to` makes message threads. Mail creation is done by "orchestrator mail" commands, not by core beads.
- Lesson: symmetric relations are stored twice and removed twice. A single record with a symmetric flag avoids the double write. Also a relation with a side effect (auto-close) mixes a fact with a policy.

## Claim A1-08

Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: beads issue 1343, "Deletion semantics"
- URL: https://github.com/gastownhall/beads/issues/1343
- Type: issue thread
Notes:
- In the JSONL era, deleted issues "ping-ponged": an export dropped them and `bd sync` restored them. A commenter explained that without a tombstone "other clones ... would likely resurrect it".
- The maintainer's reply: the "old tombstone/soft-delete system was removed (commit 7eed8b8a)". On Dolt, deletion is a row delete with full version history. Deleted issues "can be recovered via `dolt_diff` queries".
- CHANGELOG lines mention tombstone-wins-over-closed merge rules and TTL purges from the earlier design.
- Lesson: tombstones were needed for file-based merge, and were dropped when the store became a versioned database. DNA stores facts in other systems (GitHub, Asana), so it cannot lean on one store's history. This supports DNA's explicit removals (retractions) as first-class records.

## Claim A1-09

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: beads migration 0074, permanent id tombstones
- URL: https://github.com/gastownhall/beads/blob/4c21dde/internal/storage/schema/migrations/0074_create_id_tombstones.up.sql
- Type: schema
Notes:
- `id_tombstones(id, closed_at)`: written in the same transaction as a sweep delete. After that, "no bd write path commits a row with that id again". A create naming it gets HTTP 410 `idempotency_expired`. Id generators treat it as taken.
- "Compact and deterministic": the same tombstone written on two clones is the same row, so it merges without conflict. Never updated or deleted: "a tombstone is permanent".
- Two tables match two planes: versioned `id_tombstones` and clone-local `wisp_id_tombstones`.
- A version bump makes older binaries that ignore tombstones refuse to open the database.
- Lesson: beads re-added tombstones for one reason, id reuse by late retries. This is the retraction case: a removal record keeps a retired id from being reborn. Strong support for DNA's removals, and for keeping them as small deterministic rows.

## Claim A1-10

Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: beads issue 6284, forwarding tombstone proposal
- URL: https://github.com/gastownhall/beads/issues/6284
- Type: issue thread
Notes:
- After `bd purge` or `bd prune`, `bd show <id>` says "not found" and "no trace left in the live database". Three durable beads still cite the purged id as provenance.
- Proposal (open, triaged p3): a `tombstones` table with id, type, title, closed_at, close_reason, parent, superseded_by, purged_at, purged_by. `bd show` prints "PURGED ... was X; see Y" with a distinct exit code from "never existed".
- A commenter wants "gone" answers to match a graph-store plan, so two layers answer the same question the same way.
- Lesson: users need to tell "never existed" from "removed, here is why and where it went". DNA retractions should carry reason and forward pointer.

## Claim A1-11

Date: 2026-12-16
Status: contradicts
Confidence: medium
Source:
- Label: beads issue 7783, sync last-write-wins on status
- URL: https://github.com/gastownhall/beads/issues/7783
- Type: issue thread
Notes:
- Two clones on one Dolt remote. Clone b closes bead Y. Clone a claims Y later and runs `bd sync`. Result: exit 0, status settles last-write-wins, close and `close_reason` are gone, "Nothing says close was undone".
- A note-versus-note conflict does halt (exit 2). Status-only conflicts do not.
- Open, triaged `kind/bug` p1. `bd sync --help` documents last-write-wins, so it may be by design.
- Lesson: cell-level merge of a mutable record loses facts. A fact stored once, at one home, with retractions as separate records (DNA) avoids silent overwrite. Counter-evidence for DNA: beads gets this far with no extra layer.

## Claim A1-12

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: beads sync concepts
- URL: https://github.com/gastownhall/beads/blob/4c21dde/docs/core-concepts/sync-concepts.md
- Type: official docs
Notes:
- "Beads issue data lives in Dolt." Sync uses Dolt remotes. For git-hosted projects the Dolt remote can be the same `origin`, under `refs/dolt/data`.
- `.beads/issues.jsonl` "is an export ... not the canonical cross-machine sync channel". "JSONL import is upsert-only; it cannot infer that records absent from an export were deleted".
- Export is rate-limited (default 60s minimum) and "can lag the database indefinitely". `bd doctor --check=export` detects missing ids.
- Lesson: a plain-file export cannot carry deletions. If DNA wants a file form, it needs explicit removal records, or it must treat the file as a view only.

## Claim A1-13

Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: beads Integration Charter
- URL: https://github.com/gastownhall/beads/blob/4c21dde/engdocs/INTEGRATION_CHARTER.md
- Type: official docs
Notes:
- Tracker integrations are an "adoption bridge, not a product". Polled bidirectional sync of metadata (title, status, assignee, priority, labels) and dependencies, with last-write-wins, beads-wins, or tracker-wins.
- This is a copy model: tracker data is mapped into beads fields. It is the opposite of "link without copying content".
- Explicit non-goals: webhooks, cross-tracker orchestration, attachment sync, "Full Comment / Thread Mirroring", credential vaults, UI parity. Reason given for no mirroring: duplicate notifications and attribution problems.
- Code: `internal/tracker/engine.go` keeps `external_ref` on the local issue and matches pulls by exact ref, then by identity key.
- Lesson: the nearest tool chose to copy, and then listed mirroring of conversation as out of scope. It also has no concept of "home end" for a cross-store relation. DNA's no-copy stance is a real departure, not a known-good pattern.

## Claim A1-14

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: beads design note, external capability dependencies
- URL: https://github.com/gastownhall/beads/blob/4c21dde/engdocs/design/external-capability-dependencies.md
- Type: official docs
Notes:
- Target form `external:<project>:<capability>`. Satisfied only when the foreign store has a closed issue labelled `provides:<capability>`.
- Resolved at query time: "There is deliberately no schema migration and no attempt to persist foreign status in the local Dolt database."
- Fail closed: malformed refs, missing config, unavailable projects count as unsatisfied. One warning per unavailable project.
- "Resolution cannot be atomic across two independent project databases." A concurrent foreign change takes effect on the next query.
- `parent-child` external edges are rejected: hierarchy "has no foreign lifecycle semantics".
- Lesson: this is the link-without-copy pattern, in beads itself. It chose not to cache foreign state, accepted non-atomic reads, and restricted which relation kinds may cross a boundary. DNA can reuse all three decisions.

## Claim A1-15

Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: beads provenance event log ADR
- URL: https://github.com/gastownhall/beads/blob/4c21dde/engdocs/adr/0003-provenance-event-log.md
- Type: official docs
Notes:
- Status "Proposed". Append-only `provenance_events`, no update or delete verb. Bound to the issue by `ON DELETE CASCADE`.
- Producers had been forced to "overload labels, comments, or `external_ref`" to bind an issue to a git sha, PR, or transcript. A typed `kind` / `ref_kind` replaced this.
- `actor` and `ref` are opaque strings. Only `kind` and `ref_kind` are checked, against closed sets. Principle: "bd validates structure, never meaning".
- Event id is a content hash of `source:issue:kind:(ref or occurred_at)` with `INSERT IGNORE`, so a repeated producer is a no-op. `occurred_at` is separate from `created_at`.
- A reserved source `ingest-backfill` marks reconstructed events so readers can filter them.
- Lesson: a single `external_ref` string was not enough. Typed refs, idempotent ids, and a flag for derived rows match DNA's identities, associations (derived), and retractions.

## Claim A1-16

Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: beads multi-repo routing, and beads_rust routes
- URL: https://github.com/gastownhall/beads/blob/4c21dde/docs/multi-agent/routing.md
- URL: https://github.com/Dicklesworthstone/beads_rust/blob/0b7e4f7/README.md
- Type: official docs
Notes:
- The id prefix is the routing key. `routes.jsonl` lines like `{"prefix":"api-","path":"../api"}` map a prefix to a workspace. Reads fall back to the routed repo when an id is not local.
- br says routes are "a local dispatch table for explicit cross-workspace operations", not multi-repo sync.
- Prefix collisions across workspaces are not handled by the format. The prefix must be unique per town by configuration.
- Lesson: an id that carries the store address works for a small closed set of stores. DNA's open set of stores (GitHub, Asana, Linear) needs an explicit store or namespace component and a registry.

## Claim A1-17

Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: beads_rust model and schema
- URL: https://github.com/Dicklesworthstone/beads_rust/blob/0b7e4f7/src/model/mod.rs
- URL: https://github.com/Dicklesworthstone/beads_rust/blob/0b7e4f7/src/storage/schema.rs
- Type: code
Notes:
- `DependencyType` has 11 named variants and `Custom(String)`. Names are lower-cased on read.
- `Status` has `Tombstone` and `Pinned` plus `Custom`. `is_terminal` is true for `Closed` and `Tombstone`.
- `dependencies` primary key is `(issue_id, depends_on_id, type)`, so two edges of different types between the same pair are allowed. The schema comment says the `depends_on_id` foreign key was "intentionally removed to allow external issue references".
- Lesson: whether one pair may hold several relation types is a real design choice. bd and br differ on it. DNA should state the rule.

## Claim A1-18

Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: beads_rust README, why it exists, limitations, migration
- URL: https://github.com/Dicklesworthstone/beads_rust/blob/0b7e4f7/README.md
- URL: https://github.com/Dicklesworthstone/beads_rust/blob/0b7e4f7/docs/TEST_HARNESS.md
- Type: README
Notes:
- br is "frozen at the 'classic' SQLite + JSONL architecture". The author says the hybrid design "is being replaced" in beads.
- "Limitations" table: no auto commits, no git hooks, no daemon, no Dolt backend, no Linear/Jira sync, no web UI, no automatic multi-repo sync, no real-time collaboration.
- Migration: "Use JSONL interchange rather than assuming the two tools can share an identical live database schema." Conformance is checked against bd v0.46.0. Plain-text output and list JSON shape differ.
- Schema differences: br-only tables (capacity, close_metadata, gate results), bd-only tables (compaction_snapshots, issue_snapshots, repo_mtimes), br-only columns (`source_system`, `agent_context`, `events.agent_name`).
- Lesson: one data model produced a fork when the storage model changed. The shared contract that survived is the JSONL record shape and the id format, not the database. A neutral record format outlives storage choices.

## Claim A1-19

Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: beads_rust sync merge rules
- URL: https://github.com/Dicklesworthstone/beads_rust/blob/0b7e4f7/README.md
- URL: https://github.com/Dicklesworthstone/beads_rust/blob/0b7e4f7/docs/SYNC_SAFETY.md
- Type: README
Notes:
- `br sync --merge` does a three-way merge of a saved base snapshot, SQLite, and JSONL. Comments merge by portable identity and revision ancestry. "Redaction and deletion markers suppress older text regardless of clocks".
- Id collision: "Two clones can also mint the same id for different issues (child ids such as `<parent>.1` come from each database's own counter)". The merge treats a different `created_at` as a different issue: the earlier keeps the id, the other is renumbered "with its relations", and a warning is printed.
- "Timestamps cannot prove ancestry; br does not obtain one from Git."
- Sync never runs git, never commits, never talks to the network.
- Lesson: a file-based model needs a base snapshot, collision renumbering, and delete markers. This is the work DNA avoids if the connection layer sits on a database with one writer. It is the work DNA takes on if it wants git-file sync.

## Claim A1-20

Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: mcp_agent_mail data model
- URL: https://github.com/Dicklesworthstone/mcp_agent_mail/blob/564ec94/src/mcp_agent_mail/models.py
- Type: schema
Notes:
- `Message`: integer `id`, `project_id`, `sender_id`, `thread_id` (string, max 128, indexed), `reply_to` (foreign key to `messages.id`, a "direct parent-child reply edge ... distinct from `thread_id` which groups a whole conversation"), `topic`, `subject`, `body_md`, `importance`, `ack_required`, `created_ts`, `attachments` JSON.
- `MessageRecipient(message_id, agent_id, kind, read_ts, ack_ts)`: read and ack state are per recipient, on the join row.
- `Agent`: unique `(project_id, name)`, `retired_at`, `contact_policy`, `registration_token`.
- `AgentLink`: directed contact request `(a_project, a_agent) -> (b_project, b_agent)` with `status` pending, approved, blocked.
- `FileReservation`: `agent_id` nullable "so a reservation can outlive its owning agent". `released_ts` marks release.
- Lesson: for mail, the two relations (thread grouping, reply parent) are different and both kept. Per-recipient state sits on the edge to the recipient. DNA's native message store needs both, and recipient state as a record on the relation, not on the message.

## Claim A1-21

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: mcp_agent_mail Beads integration section
- URL: https://github.com/Dicklesworthstone/mcp_agent_mail/blob/564ec94/README.md
- Type: README
Notes:
- "Single source of truth: Use Beads for task status/priority/dependencies; use Agent Mail for conversation, decisions, and attachments." "Don't create or manage tasks in Mail".
- "Shared identifiers: Use the Beads issue id (e.g., `bd-123`) as the Mail `thread_id`". "Always include `bd-###` in message `thread_id` to avoid ID drift across tools."
- The mapping cheat-sheet ties thread id, subject prefix, reservation reason and commit message to one id by convention. Nothing stores or checks the link.
- Lesson: two tools, each with a home for its own facts, joined by a shared id string. That is DNA's idea done by hand. The cost: the link has no owner, no type, no retraction, and breaks silently if the issue id changes (see A1-04).

## Claim A1-22

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: mcp_agent_mail issue 247, reconstruct renumbers agent row ids
- URL: https://github.com/Dicklesworthstone/mcp_agent_mail/issues/247
- Type: issue thread
Notes:
- On `reconstruct-from-archive`, agent row ids change (7 to 2, 71 to 80). Inboxes resolve by numeric row id, so "every message addressed [to] the old id becomes invisible". `fetch_inbox` returns `[]` while the archive is intact.
- File-reservation leases keyed on the agent row "also evaporate", so two agents can each hold the same exclusive lease.
- Reporter asks for a stable identity key (name plus `inception_ts`, or a registration-time UUID persisted in the archive) and re-mapping on rebuild. Closed.
- Lesson: an integer database key is not an identity once the database can be rebuilt from files. Identities must be minted and stored in the durable form. Strong support for DNA owning identities as first-class records.

## Claim A1-23

Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: mcp_agent_mail on-disk layout and data model
- URL: https://github.com/Dicklesworthstone/mcp_agent_mail/blob/564ec94/README.md
- Type: README
Notes:
- Layout: `projects/<slug>/agents/<Name>/{inbox,outbox}/YYYY/MM/<msg-id>.md`, `messages/YYYY/MM/<msg-id>.md`, `file_reservations/<sha1-of-path>.json`, attachments `attachments/<xx>/<sha1>.webp` (content-addressed).
- Message file: Markdown with `---json` frontmatter carrying `id`, `thread_id`, `project`, `from`, `to`, `cc`, `created`, `importance`, `ack_required`, `attachments`.
- Concurrency: per-project `.archive.lock`, repo-level `.commit.lock`. Artifacts are written first, then committed. Stale locks after a crash are a documented trouble case.
- SQLite holds FTS (`fts_messages`) and is the query index. The git repo is the audit trail.
- Lesson: this is the "native store plus retrieval index" split DNA plans: durable files as record, SQLite as index. Message ids in the frontmatter are per-database integers, which is the weak point (A1-22). Also single server on one host: no multi-writer design.

## Claim A1-24

Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: mcp_agent_mail thread behaviour
- URL: https://github.com/Dicklesworthstone/mcp_agent_mail/blob/564ec94/README.md
- Type: README
Notes:
- "Replies inherit `thread_id` from the original; if missing, the reply sets `thread_id` to the original message id." So the thread id is either a caller string or the root message's integer id as text.
- `summarize_thread` and `macro_prepare_thread` work on the string. `resource://thread/{thread_id}` lists messages.
- Lesson: a thread is a named group, not a record with its own identity or state. Archive, rename, or merge of a thread is not defined.

## Claim A1-25

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Gas Town mail protocol and hygiene
- URL: https://github.com/gastownhall/gastown/blob/94cc822/docs/design/mail-protocol.md
- Type: official docs
Notes:
- "Mail uses `type=message` beads with routing handled by `gt mail`." Protocol messages (POLECAT_DONE, MERGE_READY, MERGED, MERGE_FAILED, REWORK_REQUEST, RECOVERED_BEAD) carry `Issue:`, `Branch:`, `MR:` in the body as text.
- "Every `gt mail send` creates a wisp bead in Dolt ... with its own commit". 4 agents x 15 patrols x 2 mails is 120 commits a day. "These commits live in the git history forever, even after mail rows are deleted".
- Two channels: `gt nudge` (tmux only, no storage, lost if the session is dead) and `gt mail send` (persistent). Rule: "Default to `gt nudge`".
- Lesson: putting messages in the same versioned store as work items gave write amplification. A message store with a different retention and history cost looks justified. This supports DNA having a native store for messages, separate from the connection records. It also shows ephemeral signals need a lane with no record at all.

## Claim A1-26

Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: Gas Town mail types
- URL: https://github.com/gastownhall/gastown/blob/94cc822/internal/mail/types.go
- URL: https://github.com/gastownhall/gastown/blob/94cc822/internal/mail/mailbox.go
- Type: code
Notes:
- Message ids `msg-<12 hex>` from 6 random bytes. Thread ids `thread-<12 hex>`. Fallback is a time-based hex id.
- Beads-mode messages are beads with `type=message`. Metadata is in labels: `from:`, `thread:`, `reply-to:`, `msg-type:`, `cc:`, `queue:`, `channel:`, `claimed-by:`, `claimed-at:`.
- Thread and reply links are labels, not `replies-to` edges, although beads has that edge type.
- "Read" means `status == closed` or a `read` label. `Delete(id)` in beads mode just calls `MarkRead` ("just acknowledge/close"). `Archive` appends to an archive then closes. A message whose bead was garbage collected is treated as nothing to archive.
- Lesson: a typed relation (`replies-to`) existed and was not used. Teams put links in string labels when the typed path is awkward. A string-label link has no owner and no validation. DNA should make the typed path the easy one.

## Claim A1-27

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Gas Town ID and routing layout
- URL: https://github.com/gastownhall/gastown/blob/94cc822/docs/design/architecture.md
- URL: https://github.com/gastownhall/gastown/blob/94cc822/docs/design/dolt-storage.md
- URL: https://github.com/gastownhall/gastown/blob/94cc822/internal/beads/agent_ids.go
- Type: official docs
Notes:
- One Dolt SQL server per town, one database per rig (`hq`, `gastown`, `beads`, `wyvern`, `sky`). "There is no embedded mode and no SQLite."
- `routes.jsonl` maps prefix to rig path (`{"prefix":"gt-","path":"gastown/mayor/rig"}`). Role and agent beads have derived ids: `hq-mayor`, `hq-dog-<name>`, `<prefix>-<rig>-polecat-<name>`.
- JSONL is only a disaster-recovery export every 15 minutes.
- Agent identity strings (`BD_ACTOR`) are slash paths: `gastown/crew/joe`. They are used for attribution on commits and on `created_by`.
- Lesson: durable agent identity is a record with a deterministic id (not a session id). Sessions are ephemeral. DNA identities for agents should be stable across sessions in the same way.

## Claim A1-28

Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Gas Town issue 764, "The Fragility of Beads in Gas Town"
- URL: https://github.com/gastownhall/gastown/issues/764
- Type: issue thread
Notes:
- Summary: "beads was designed as a git-backed issue tracker, but gastown relies on it for critical runtime state (roles, molecules, convoys, merge requests, events, routing)". "When an issue tracker loses a ticket, it's annoying. When operational infrastructure loses state, the factory explodes."
- Examples: role beads can be closed or deleted. Wisps are hard-deleted without tombstones "by design". Tombstone TTL of 30 days means deleted beads vanish. Convoy completion depends on a polling patrol.
- Open issue. Author is not the maintainers. The tombstone facts cite older beads docs (DELETIONS.md), now removed.
- Lesson: an app that stores runtime state in a tool built as a tracker inherits the tracker's deletion and lifecycle rules. This supports giving cynapse its own native store on DNA, with deletion rules chosen for it, and warns that DNA must not let a "delete" on a shared record break an app.

## Claim A1-29

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Gas Town convoy `tracks` relation
- URL: https://github.com/gastownhall/gastown/blob/94cc822/docs/concepts/convoy.md
- URL: https://github.com/gastownhall/beads/blob/4c21dde/internal/types/types.go
- Type: official docs
Notes:
- A convoy bead (`hq-cv-*`, in town beads) tracks issues in many rig databases (`gt-*`, `bd-*`). The `tracks` relation is "Non-blocking", "Additive", "Cross-rig".
- Beads comment on `DepTracks`: "Convoy tracking (non-blocking cross-project references)".
- Home: the convoy end. The tracked issue holds nothing.
- Lesson: the cross-store relation is recorded at one end, the group end, and the target is not changed. This is DNA's "home end" in a working system. Cross-store links are kept non-blocking so a foreign store cannot stall local work.

## Claim A1-30

Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Gas Town federation design
- URL: https://github.com/gastownhall/gastown/blob/94cc822/docs/design/federation.md
- Type: official docs
Notes:
- Status banner: "Partially implemented". URI scheme, cross-workspace queries, delegation "are not yet implemented".
- Planned reference forms: `hop://entity/chain/rig/issue-id` and `beads://platform/org/repo/issue-id` (for example `beads://github/acme/backend/ac-123`). Short forms inside a workspace: `gp-xyz`, `greenplace/gp-xyz`, `./gp-xyz`.
- Planned relations: employment, cross-reference (`depends_on` across workspaces), delegation.
- Lesson: the closest tool that names GitHub in a URI scheme has not built it. The design is a URI with a platform component, which resembles DNA identities. No data on whether it works.

## Claim A1-31

Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: beads roadmap, versioned beads and graph preview
- URL: https://github.com/gastownhall/beads/blob/4c21dde/ROADMAP.md
- URL: https://github.com/gastownhall/beads/issues/6703
- Type: official docs
Notes:
- Roadmap 1.4 lists "Beads Graph Preview 2": "the generic Bead-and-Link graph model", plus versioned history with `expectedRevision` compare-and-swap.
- Open issue 6703 is a draft Graph CLI spec. Issue 6051 is "BDP: a draft protocol contract for versioning, memory, and federation".
- So beads itself is moving from "issue plus dependency" toward "bead plus link" as a generic graph, with memory as a bead kind.
- Lesson: the reference tool is generalising toward the same shape as DNA (generic nodes and typed links). I did not read these specs in depth. See gaps.

## Contradictions and gaps

- Direction of travel: beads copies tracker data into its own store (A1-13) and lists comment mirroring as out of scope. DNA says "without copying content". No tool studied links to GitHub or Asana by identity only. The no-copy design has no direct precedent here. External capability edges (A1-14) are the nearest case, and they link only to another beads store.
- Inverses: none of the four tools stores a named inverse. beads answers the reverse view with a query. I did not verify whether any tool names inverse labels in its UI (e.g. "blocked by"). Not checked in the CLI text.
- Tombstone history in beads: the docs I read say the soft-delete system was removed (A1-08). CHANGELOG also lists new retention tombstones (A1-09). I did not trace the commit `7eed8b8a` or check whether JSONL import still honours old `status=tombstone` rows.
- beads_rust tombstone TTL and purge rules: I confirmed the status and the TTL check in `model/mod.rs`. I did not read `COMPACTION_RETENTION.md` for exact semantics.
- mcp_agent_mail multi-machine: I found no documented multi-writer or multi-machine sync. It is a single-server design with file locks. I did not search the code for merge logic in the git archive.
- mcp_agent_mail `reply_to` and `thread_id` rules came from README text. I did not read `app.py` to confirm behaviour in code.
- Gas Town mail: I read types and mailbox code only. I did not check whether `replies-to` edges are ever written in other code paths. The `thread:` label path is confirmed.
- Gas Town issue 764 cites a beads file `DELETIONS.md` that is not in the beads clone I read. I did not verify the quote at its source.
- beads Graph Preview 2 specs (issues 6703, 6051, 7170) and the `PROPOSAL-pluggable-storage-backends.md` were not read in depth. They may bear directly on DNA.
- beads `bd mail` or message handling in core was not read. Core docs say orchestrators own mail. I only confirmed `TypeMessage` exists.
- Issue counts and states were read on 2026-12-16 from the GitHub API and may change.
- The beads repo moved from `steveyegge/beads` to `gastownhall/beads`, and Gas Town from `steveyegge/gastown` to `gastownhall/gastown`. Some docs and Go imports still use the old owner. I used the current owner in URLs.
