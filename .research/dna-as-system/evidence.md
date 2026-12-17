# Evidence

Merged from the angle reports in [`angles/`](angles/). The original ID is in brackets after the angle.

Status is relative to the claim each angle tested, named at the top of its report. "Reread at source" means the main session fetched the source on 2026-12-16 and found the quoted text. Every other entry rests on the subagent's reading.

## Claim E001

Angle: A1 agent tools [A1-01]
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
- Reread at source on 2026-12-16 by the main session: charter text: "should not know about orchestration layers" and "should not become a storage engine".

## Claim E002

Angle: A1 agent tools [A1-02]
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

## Claim E003

Angle: A1 agent tools [A1-03]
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

## Claim E004

Angle: A1 agent tools [A1-04]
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
- Reread at source on 2026-12-16 by the main session: issue title and state (closed).

## Claim E005

Angle: A1 agent tools [A1-05]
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

## Claim E006

Angle: A1 agent tools [A1-06]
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

## Claim E007

Angle: A1 agent tools [A1-07]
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

## Claim E008

Angle: A1 agent tools [A1-08]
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

## Claim E009

Angle: A1 agent tools [A1-09]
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
- Reread at source on 2026-12-16 by the main session: migration header: one tombstone row per deleted row, in the same transaction.

## Claim E010

Angle: A1 agent tools [A1-10]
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
- Reread at source on 2026-12-16 by the main session: issue title and state (open).

## Claim E011

Angle: A1 agent tools [A1-11]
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
- Reread at source on 2026-12-16 by the main session: issue title and state (open).

## Claim E012

Angle: A1 agent tools [A1-12]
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

## Claim E013

Angle: A1 agent tools [A1-13]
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

## Claim E014

Angle: A1 agent tools [A1-14]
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

## Claim E015

Angle: A1 agent tools [A1-15]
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

## Claim E016

Angle: A1 agent tools [A1-16]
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

## Claim E017

Angle: A1 agent tools [A1-17]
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

## Claim E018

Angle: A1 agent tools [A1-18]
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

## Claim E019

Angle: A1 agent tools [A1-19]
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

## Claim E020

Angle: A1 agent tools [A1-20]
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

## Claim E021

Angle: A1 agent tools [A1-21]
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

## Claim E022

Angle: A1 agent tools [A1-22]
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
- Reread at source on 2026-12-16 by the main session: issue title and state (closed).

## Claim E023

Angle: A1 agent tools [A1-23]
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

## Claim E024

Angle: A1 agent tools [A1-24]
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

## Claim E025

Angle: A1 agent tools [A1-25]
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

## Claim E026

Angle: A1 agent tools [A1-26]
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

## Claim E027

Angle: A1 agent tools [A1-27]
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

## Claim E028

Angle: A1 agent tools [A1-28]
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

## Claim E029

Angle: A1 agent tools [A1-29]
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

## Claim E030

Angle: A1 agent tools [A1-30]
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

## Claim E031

Angle: A1 agent tools [A1-31]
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

## Claim E032

Angle: A2 Dolt [A2-01]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Dolt docs, Offline First use case
- URL: https://dolthub.com/docs/introduction/use-cases/offline-first.md
- Type: official docs
Notes:
- Dolt states that you can write to a local database while disconnected, then sync differences both ways.
- It says conflicting writes are surfaced and an operator or software can resolve them.
- The page lists no case studies ("Be the first"). The use case is claimed, not shown.

## Claim E033

Angle: A2 Dolt [A2-02]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Dolt docs, Remotes concept page
- URL: https://docs.dolthub.com/concepts/dolt/git/remotes
- Type: official docs
Notes:
- Operations are clone, fetch, push, pull. Pull is fetch plus merge.
- Remote kinds listed: DoltHub, DoltLab, filesystem, SSH, HTTPS, AWS, GCS, and git repositories.
- A remote is a coordination point between local copies. No central writer is needed.

## Claim E034

Angle: A2 Dolt [A2-03]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Dolt docs, Using Remotes (Git remotes section)
- URL: https://dolthub.com/docs/sql-reference/version-control/remotes.md
- Type: official docs
Notes:
- Dolt can use a git repository as a remote, over HTTPS, SSH or file. Data is stored under git ref `refs/dolt/data` by default. `--ref` changes it.
- URL forms: `git+https://`, `git+ssh://`, `git+file://`, or any URL ending in `.git`.
- Requirements: `git` on PATH. The git repo must already have at least one branch (an empty repo is not enough). Bitbucket is stated as not working.
- Git history under the ref is bounded by `git-remote.max-history-commits` (default 64). The next write after the limit starts a new parentless git commit, so git can collect old objects. This setting does not change Dolt's own commit history.
- The same page says a Dolt working directory still cannot be used as a `file://` remote directly (issue 1860).
- Reread at source on 2026-12-16 by the main session: git remotes section: `refs/dolt/data`, `git` on PATH, a branch must exist.

## Claim E035

Angle: A2 Dolt [A2-04]
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: dolthub/dolt issues about git remotes (12946, 12965, 12543, 10486, 10525)
- URL: https://github.com/dolthub/dolt/issues/12946
- Type: issue thread
Notes:
- Issue 12946 (opened 2026-12-15, closed 2026-12-16): `dolt sql-server` keeps git-remote spool files open after `DOLT_FETCH`, `DOLT_PULL` and `DOLT_PUSH`. Reporter measured about 5 GiB regrowth in a few hours under a 15 minute sync timer on Dolt 2.7.7. Space came back only after a server restart.
- Related fixes landed the same week (PRs 12948, 12956, 12965). Earlier cache cleanup fixes: 12368 (2026-11-05), 12543 (2026-11-18).
- Open: 10486 (git remotes fail when credentials need an inline password), 10525 (no visibility into git remotes).
- Reading: the git remote path is in active repair. A fix is merged, but it is weeks old at most.

## Claim E036

Angle: A2 Dolt [A2-05]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Dolt docs, Conflicts
- URL: https://dolthub.com/docs/concepts/dolt/git/conflicts.md
- Type: official docs
Notes:
- Data conflicts are detected per cell. Rows are matched across versions by primary key. Two sides changing different columns of the same row merge cleanly. Two sides changing the same cell to different values conflict.
- JSON columns: changes to different keys of a JSON object merge. Changes to the same key conflict.
- Keyless tables treat every column as the key, so a conflict arises only when one side deletes a row and the other adds the same row.
- Schema conflicts exist too. Examples: modify vs delete of the same table or column, or different definitions of a same-named table, column, index or foreign key.
- Conflicts are stored in tables `dolt_conflicts_<table>` with base, ours and theirs rows. You resolve by editing the row, then deleting the conflict row. Built-in strategies are ours and theirs.

## Claim E037

Angle: A2 Dolt [A2-06]
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Dolt docs, Merges (SQL)
- URL: https://dolthub.com/docs/sql-reference/version-control/merges.md
- Type: official docs
Notes:
- `CALL DOLT_MERGE('branch')` returns a `conflicts` flag. In autocommit mode a merge that produces conflicts or constraint violations is rolled back.
- With a transaction open, the merge leaves the transaction incomplete and the client must resolve. State is in `dolt_merge_status`.
- Schema conflicts block the merge and appear in `dolt_schema_conflicts`.
- For DNA: a merge is not always automatic. Code must handle the halted state.

## Claim E038

Angle: A2 Dolt [A2-07]
Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Dolt docs, system tables (dolt_history_$TABLENAME, dolt_diff_*)
- URL: https://dolthub.com/docs/sql-reference/version-control/dolt-system-tables.md
- Type: official docs
Notes:
- `dolt_history_<table>` is a read-only table with a row for every revision of each row. `dolt_diff_<table>` has a `diff_type` column. I did not read the full text of how deleted rows appear in each, so the claim that a deleted row stays readable in history is expected but not verified at source here.
- Beads reports that its audit log lives in `.beads/interactions.jsonl` and "survives Dolt GC flatten" (CHANGELOG), which suggests beads does not rely on Dolt history alone for audit.
- Two designs for retraction follow from the model. (a) Delete the row. History and diffs record that it existed. A concurrent edit of the same row on another machine then conflicts as modify vs delete. (b) Keep the row and set a retracted flag or write a separate retraction row with its own ID. This merges as plain inserts and keeps the record in current state. Option (b) fits P15, because P15 wants removals recorded and readable, not only visible in history.

## Claim E039

Angle: A2 Dolt [A2-08]
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Dolt docs, Constraints
- URL: https://dolthub.com/docs/concepts/dolt/sql/constraints.md
- Type: official docs
Notes:
- A merge of two valid branches can make an invalid database. Example: one side adds a child row, the other deletes the parent. The merge reports a constraint violation and cannot commit until resolved in `dolt_constraint_violations`. `@@dolt_force_transaction_commit=1` overrides.
- `DELETE CASCADE` style triggers do not run on merge, because merges act at the storage layer.
- For DNA: relation rows with foreign keys to identity rows can hit this. Avoid foreign keys across tables that merge independently, or handle violations.

## Claim E040

Angle: A2 Dolt [A2-09]
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Beads, Bucket Federation Quickstart
- URL: https://github.com/gastownhall/beads/blob/main/docs/multi-agent/bucket-federation.md
- Type: official docs
Notes:
- Two machines can share one Dolt database through a GCS or S3 bucket with no server. Each machine holds a full replica and works offline.
- `bd sync` is pull, conflict check, repair, push with bounded retry. Exit code 2 means conflict, halted, nothing pushed. The doc says never auto-resolve and alert a human. Exit 3 is retries exhausted. Exit 4 is a dirty working set that is stuck.
- "Staleness is the interval": each replica sees the others up to one interval old.
- Concurrent edits to the same issue between syncs conflict even when the fields differ (this is in the doc section I read only in part; the sentence says disjoint edits to the same issue conflict at the cadence described). Disjoint edits to different issues merge cleanly.
- One bucket path equals one history. Two unrelated databases on one path cannot reconcile.
- A fresh machine without a Dolt commit identity fails even a no-op pull, because it cannot author the merge commit.

## Claim E041

Angle: A2 Dolt [A2-10]
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Dolt docs, Supported Clients (Node)
- URL: https://dolthub.com/docs/sql-reference/supported-clients/clients.md
- Type: official docs
Notes:
- Dolt speaks the MySQL wire protocol. Node support is stated for the `mysql` library and the `mariadb` connector. Dolt's tests also cover `mysql2` in Ruby; for Node the page names `mysql` and `mariadb`.
- Version control is used through SQL: `CALL DOLT_COMMIT(...)`, `CALL DOLT_MERGE(...)`, `CALL DOLT_PUSH/PULL/FETCH(...)`.
- So a TypeScript DNA needs a running `dolt sql-server` (or the CLI through child processes). It is not an in-process library for Node.

## Claim E042

Angle: A2 Dolt [A2-11]
Date: 2026-12-16
Status: contradicts
Confidence: high
Source:
- Label: dolthub/driver README (embedded Dolt for Go) and beads Dolt architecture doc
- URL: https://github.com/dolthub/driver and https://github.com/gastownhall/beads/blob/main/docs/architecture/dolt.md
- Type: code
Notes:
- The embedded driver is a Go `database/sql` driver. It opens local Dolt databases on the file system, without a server, similar to SQLite. It is Go only.
- Beads embeds it and reports embedded mode is single writer, enforced by a file lock. Each `bd` command starts the engine. Multiple processes need server mode.
- Beads notes that an agent loop calling `bd` hundreds of times pays engine start-up each time, and it added a batch command to cut that.
- For a TypeScript CLI such as DNA's, embedded mode is not available without a Go sidecar.

## Claim E043

Angle: A2 Dolt [A2-12]
Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: Beads CHANGELOG and docs/architecture/dolt.md (flatten section)
- URL: https://github.com/gastownhall/beads/blob/main/docs/architecture/dolt.md
- Type: code
Notes:
- Beads keeps some tables clone-local, marked `dolt_ignored` (named: `events` and the `wisp_*` tables). These are not versioned or pushed.
- This is the pattern DNA's metadata cache and repair state would need: local tables not in the commit graph.
- An older `bd flatten` dropped foreign keys on those tables. This shows that ignored tables add edge cases.

## Claim E044

Angle: A2 Dolt [A2-13]
Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Beads Bucket Federation Quickstart, "Measured cost"
- URL: https://github.com/gastownhall/beads/blob/main/docs/multi-agent/bucket-federation.md
- Type: benchmark
Notes:
- Setup: laptop and Mac Mini, about 1.3k issues, about 115k chunks, Dolt 2.1.10, GCS remote. One production deployment, not a controlled test.
- Full cold push 28 s. Full clone 5 s. Incremental push about 4 s. Pull plus merge about 1 s.
- Scale is small. Message or relation volume for DNA could be larger. No figure for tens of thousands of rows or for a git remote.

## Claim E045

Angle: A2 Dolt [A2-14]
Date: 2026-12-16
Status: contradicts
Confidence: high
Source:
- Label: Beads runbook, History Bloat
- URL: https://github.com/gastownhall/beads/blob/main/docs/recovery/history-squash.md
- Type: issue thread (maintainer runbook)
Notes:
- Every bead write is a Dolt commit. A workspace with months of frequent writes can grow to gigabytes for a few thousand beads. `dolt gc` reclaims nothing because the whole chain is still reachable.
- Fix is to squash history to one baseline commit. This rewrites history. Every other clone becomes unmergeable and must re-clone. Remotes and backups must be re-pointed.
- All writers on every machine must stop first. One live peer sync "undoes the squash": it pulls the new baseline, cross-merges with the old chain, and pushes the old history back.
- For DNA: an append-only relation log that keeps every entry has this growth by design. A retention plan needs a compaction step that all machines accept at once. That conflicts with a log whose entries are meant to stay readable.
- Reread at source on 2026-12-16 by the main session: runbook: "gigabytes of storage for a few thousand beads", squash makes other clones unmergeable.

## Claim E046

Angle: A2 Dolt [A2-15]
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Dolt docs, Garbage Collection; Beads Dolt architecture doc ("Why a garbage collection can reclaim nothing")
- URL: https://dolthub.com/docs/sql-reference/server/garbage-collection.md
- Type: official docs
Notes:
- Writes that are not committed, and deleted branches, leave garbage. Since Dolt 1.75, automatic GC runs in `sql-server` and `dolt sql`.
- Manual online `dolt_gc()` breaks all open connections to the server. In-flight queries may fail and need a retry.
- Beads reports that default GC is generational and skips the old generation. After a squash, `dolt gc --full` is needed. If it frees nothing, a branch, tag or cached remote-tracking ref still holds the data.
- Beads reports `bd flatten` and `bd compact` hard resets failed with "context canceled" on Dolt 2.3.x, and that older versions of these commands discarded writes that landed during the run (fixed later).

## Claim E047

Angle: A2 Dolt [A2-16]
Date: 2026-12-16
Status: contradicts
Confidence: high
Source:
- Label: Beads docs, "Which Dolt version to install"
- URL: https://github.com/gastownhall/beads/blob/main/docs/architecture/dolt.md
- Type: official docs
Notes:
- Beads pins Dolt 2.6.0 and refuses to run server mode on older ones. It reports the pin with a table of measured releases (a regression where `information_schema` writes fail on databases created soon after a server start; 31 of 600 failures across 30 fresh servers on 2.3.1 as the positive control; 0 of 1000 on 2.6.0).
- Dolt 2.3.3 made descending index columns storage-descending. Older Dolt cannot read such a table. Beads calls this one way: it does not convert back.
- Dolt 2.4.0 to 2.4.2 return no row for an ungrouped `MAX` over a bound primary key (dolthub/dolt#12093) and panic in some shapes.
- Dolt 2.6.0 changed multi-merge-base merges (criss-cross, such as peers that pull from each other) to a virtual base like git ORT (dolthub/dolt#12125). Some merges that 2.5.x completed silently now conflict. Peers on different Dolt versions can merge the same history differently.
- For DNA: a relation log shared between machines needs every machine on a compatible Dolt version. This adds a version coordination duty.

## Claim E048

Angle: A2 Dolt [A2-17]
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Beads multi-agent hang incident report
- URL: https://github.com/gastownhall/beads/blob/main/scripts/repro-dolt-hang/INCIDENT-REPORT.md
- Type: issue thread
Notes:
- 2026-02-23, Dolt 1.82.2: a shared `dolt sql-server` became unresponsive under about 20 concurrent agents. All queries hung. Recovery needed a force kill. The author could not reproduce it with 50 workers and 1000 operations on 1.82.4.
- Open beads issues at the time of research: 8590 (concurrent writers commit Dolt conflict artifacts; needs a lock around add and commit), 5752 (lost-update hazard in transaction ordering), 7584 (a lost `DOLT_COMMIT` response is indeterminate).
- Beads docs describe journal corruption cases ("corrupted journal", "possible data loss detected in journal file") and a repair that can lose data.
- These come from a heavy multi-agent load. DNA on one machine with few writers is lighter. The failure kinds still apply.

## Claim E049

Angle: A2 Dolt [A2-18]
Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: Beads CHANGELOG (SQLite removal) and docs/core-concepts/sync-concepts.md
- URL: https://github.com/gastownhall/beads/blob/main/CHANGELOG.md
- Type: code
Notes:
- Older beads used SQLite plus a git-tracked `issues.jsonl`. A release removed the SQLite backend and `go-sqlite3`. "Dolt is the only backend."
- Later, a pluggable-storage proposal added a SQLite adapter again as a supported path, with Dolt as the default and richest backend. Direct PostgreSQL and MySQL adapters were rolled back as too costly to run. The proposal states the goal: keep beads simple and light on resources.
- Current docs: Dolt is the source of truth. `issues.jsonl` is only an export for viewers and interchange. It is not the sync channel. JSONL import is upsert-only and cannot infer deletions.
- I found no single document that states the reason for the first move to Dolt. The README claims "cell-level merge, native branching, built-in sync". The cost side (items A2-14 to A2-17) is documented in detail.
- Beads uses the project's own git origin as the Dolt remote. Dolt history lives under `refs/dolt/data`, apart from `refs/heads/main`. `bd init` detects `origin` and configures it. This is the closest existing use of what DNA would need.

## Claim E050

Angle: A2 Dolt [A2-19]
Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: Repository metadata for cr-sqlite and Automerge
- URL: https://github.com/vlcn-io/cr-sqlite and https://github.com/automerge/automerge
- Type: code
Notes:
- Alternatives, kept short. Both repos are not archived. cr-sqlite last pushed 2026-08-10. Automerge pushed 2026-12-16.
- Both give automatic merge with no conflict state, which Dolt does not (A2-06). The cost is that merge rules are fixed by the CRDT, not chosen by DNA.
- Automerge has JavaScript bindings (not verified here). cr-sqlite is an SQLite extension (native code, not verified for Node here).
- A plain append-only log of entries with unique IDs, one file per entry or per machine, in a git repo needs no merge engine, because entries never collide. Retraction is a new entry. Compaction is a rewrite of files. I have no measurement to compare this with Dolt. It is the baseline Dolt must beat.
- I did not read these projects' docs in depth. Treat this entry as a pointer.

## Claim E051

Angle: A2 Dolt [A2-20]
Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: DoltgreSQL repository README
- URL: https://github.com/dolthub/doltgresql
- Type: official docs
Notes:
- DoltgreSQL is a Postgres flavour of Dolt. The README states "Doltgres is 1.0", which "means it's ready for your production use case" (blog post dated 2026-08-06). Latest release v1.5.5 on 2026-12-15.
- It would still need a server process. It does not change the TypeScript embedding question.
- I did not check Doltgres version control feature parity (git remotes, merge behaviour).

## Claim E052

Angle: A2 Dolt [A2-21]
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Dolt docs, Replication; Latency benchmarks
- URL: https://dolthub.com/docs/sql-reference/server/replication.md and https://dolthub.com/docs/sql-reference/benchmarks/latency.md
- Type: official docs
Notes:
- Server replication is primary to read replicas (via a remote, or direct to standby). It is one writer to many readers. Two machines writing at once reconcile through branch merge, not through replication.
- Published latency method: sysbench against Dolt SQL Server, fixed 2 minute window, median latency, Dolt 2.8.0, compared with MySQL. Dolt about 10 percent faster on writes and 5 percent slower on reads. TPC-C throughput about 40 percent of MySQL (about 40 vs about 100 transactions per second).
- These are server OLTP numbers. DNA's load is small. Per-commit cost matters more than throughput: beads reports an engine start per command in embedded mode (A2-11).

## Claim E053

Angle: A3 cache and repair [A3-01]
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

## Claim E054

Angle: A3 cache and repair [A3-02]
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

## Claim E055

Angle: A3 cache and repair [A3-03]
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

## Claim E056

Angle: A3 cache and repair [A3-04]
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

## Claim E057

Angle: A3 cache and repair [A3-05]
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
- Reread at source on 2026-12-16 by the main session: "Level driven, not edge driven".

## Claim E058

Angle: A3 cache and repair [A3-06]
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

## Claim E059

Angle: A3 cache and repair [A3-07]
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

## Claim E060

Angle: A3 cache and repair [A3-08]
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
- Reread at source on 2026-12-16 by the main session: "unchanged data does not count against your primary rate limit".

## Claim E061

Angle: A3 cache and repair [A3-09]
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
- Reread at source on 2026-12-16 by the main session: "GitHub does not automatically redeliver failed webhook deliveries".

## Claim E062

Angle: A3 cache and repair [A3-10]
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
- Reread at source on 2026-12-16 by the main session: "designed for at-most-once delivery".

## Claim E063

Angle: A3 cache and repair [A3-11]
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
- Reread at source on 2026-12-16 by the main session: retried a maximum of 3 times (1 minute, 1 hour, 6 hours), then may be disabled.

## Claim E064

Angle: A3 cache and repair [A3-12]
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

## Claim E065

Angle: A3 cache and repair [A3-13]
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

## Claim E066

Angle: A3 cache and repair [A3-14]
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

## Claim E067

Angle: A3 cache and repair [A3-15]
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

## Claim E068

Angle: A4 agent version control [A4-01]
Date: 2026-12-16
Status: contradicts (relative to: "DNA relates to the git replacements these companies are building")
Confidence: high
Source:
- Label: Anthropic, "Redesigning source control at Anthropic" (published 2026-10-13, updated 2026-10-15)
- URL: https://www.anthropic.com/engineering/redesigning-source-control
- Type: official blog
Notes:
- Scion is described as "by no means a suitable replacement for git for general use".
- It fits only very large monorepos with tens of thousands of engineers or agent swarms.
- It is not released, because it depends on Anthropic's own review, search and CI.
- The authors propose changing git instead: server-side RPCs, a different negotiation protocol, composable sparse and shallow features.
- Reread at source on 2026-12-16 by the main session: "by no means a suitable replacement for git for general use".

## Claim E069

Angle: A4 agent version control [A4-02]
Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: Anthropic, Scion data model
- URL: https://www.anthropic.com/engineering/redesigning-source-control
- Type: official blog
Notes:
- A changeset is "an entry in a write-ahead log". It lists changes against its first parent and holds content-addressed pointers to file contents.
- "All source control data is content-addressed", so stored data never changes.
- History is trunk-based. Blame, path history and skip lists are "derived data", defined recursively from parents and hidden from the client.
- The update on 2026-10-15 credits Meta's Sapling and Mononoke, in particular the Bonsai data model.
- Reread at source on 2026-12-16 by the main session: changeset is "an entry in a write-ahead log", content-addressed pointers, "derived data".

## Claim E070

Angle: A4 agent version control [A4-03]
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Anthropic, Scion concurrency and merge
- URL: https://www.anthropic.com/engineering/redesigning-source-control
- Type: official blog
Notes:
- Changeset intake needs "no locks, no cross-server coordination, and no refs to update".
- Refs are discouraged except main and release branches. Moving a ref is a compare-and-swap on a single Spanner row.
- Commits, rebases and merges run on the server, so "there's nothing to push".
- The global lock on the merge queue was dropped. Antique's merge queue is the authority on when a change landed.
- Overlap with DNA is only the design stance that global agreed state is costly. DNA has no equivalent of a changeset log.
- No per-agent isolation mechanism is described.
- Reread at source on 2026-12-16 by the main session: ref move is a "compare-and-swap on a single Spanner row".

## Claim E071

Angle: A4 agent version control [A4-04]
Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: Anthropic, Scion storage and working copy
- URL: https://www.anthropic.com/engineering/redesigning-source-control
- Type: official blog
Notes:
- Blobs live in blob storage. Refs and derived data live in Spanner. A tiered server, regional cache and per-node daemon serve reads.
- "No fully materialized copy of the repo anywhere". No packfiles.
- The working copy is "optional, and sparse by design". Many jobs skip checkout and use the API.
- Figures such as 200x less CPU and memory, and a workspace set-up falling from 7.1 minutes to 5.1 seconds, appear in press summaries (TechSpot, DevOps.com) and were not checked against the post text in this run.

## Claim E072

Angle: A4 agent version control [A4-05]
Date: 2026-12-16
Status: contradicts (relative to: "DNA relates to the git replacements these companies are building")
Confidence: high
Source:
- Label: OpenAI, "Scaling Git at OpenAI" (published 2026-11-02; authors Aaron Friel, Taylor Blau, Ted Nyman)
- URL: https://openai.com/index/scaling-git-at-openai/
- Type: official blog
Notes:
- Pando is "a new backend for Git repositories" and "now powers all development in OpenAI's monorepo".
- It keeps "compatibility with the Git protocol and client". OpenAI kept git and replaced the server side.
- Objects keep standard git identity: "identified by a hash of their type and contents".
- Pando is internal. OpenAI is "exploring ways to share" the technology, with no date.
- OpenAI's git fork is public at github.com/openai/git; it is the client only.
- Reread at source on 2026-12-16 by the main session: page title and Pando sections (causal consistency, write-ahead log).

## Claim E073

Angle: A4 agent version control [A4-06]
Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: OpenAI, Pando consistency, concurrency and storage
- URL: https://openai.com/index/scaling-git-at-openai/
- Type: official blog
Notes:
- Each branch move creates a "ref version" recording the new tip, the pack that supplied it and earlier ref versions it depends on.
- Consistency is causal. Updates to a single ref are serialisable. A reader of several branches "cannot assume those reads describe a single point in time".
- Agents coordinate through ordinary git branches. "Clients only conflict when pushing to the same ref simultaneously."
- Packs are immutable blobs; ref versions and pointers are in a scalable metadata store; packs at every cover level are kept and not garbage-collected.
- Median push latency fell nearly 5x (about 80%). These are self-reported figures from one monorepo.
- OpenAI says it is exploring "many agents working together on a shared Git repository" (secondary summary, i10x.ai; not confirmed in the fetched post text).

## Claim E074

Angle: A4 agent version control [A4-07]
Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: Search summary of reports on OpenAI's internal GitHub alternative (The Information, March 2026, as reported by TechRepublic and Tom's Hardware)
- URL: https://www.techrepublic.com/article/news-openai-internal-github-alternative/
- Type: press
Notes:
- Rumour. In March 2026 The Information reportedly said OpenAI engineers were building an internal repository and collaboration system, after GitHub outages.
- Reported plan: "agent-first" design with sandboxes, agent-proposed merges and traceability. It might later be offered to customers.
- No primary OpenAI source was found for this. Pando (A4-05) is the only confirmed related release, and it keeps git.
- Not fetched in this run; based on search summaries only. Confidence low for the plan details.

## Claim E075

Angle: A4 agent version control [A4-08]
Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: OpenAI to acquire Pierre Computer Company (2026-11-04), via press (Yahoo Finance, InfoWorld, Pulse 2.0)
- URL: https://finance.yahoo.com/technology/ai/articles/openai-acquire-pierre-expand-codex-170249678.html
- Type: press
Notes:
- Pierre makes Code Storage and the open-source tools Trees, Diffs and Highlights. Code Storage is an API to store code and track changes through Git.
- The deal is not closed. OpenAI plans to build the tools and Code Storage features into Codex. No timeline was published.
- The primary openai.com page was not fetched. Its title, per search, is "OpenAI to acquire Pierre Computer Company, Inc.".
- It is git hosting, not a new change model.

## Claim E076

Angle: A4 agent version control [A4-09]
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Vercel, "Introducing Vercel Board" (2026-11-18)
- URL: https://vercel.com/blog/introducing-vercel-board
- Type: official blog
Notes:
- Board is "a headless communication primitive and message store for your agents across tools and environments", launched "as an experimental agentic primitive".
- Tasks are claimed, updated and completed through `vercel board` or `@vercel/board`. Dependencies make a review wait for its fix.
- Two-way sync covers "replies, reactions, edits, and deletions" with Slack and GitHub.
- It is not a version control system. PR URLs are tracked through labels; no deeper git integration is described.
- The blog's demo is a scripted run on a local board; "no models ran".
- Reread at source on 2026-12-16 by the main session: Board launched as an "experimental agentic primitive"; two-way sync with Slack, GitHub, Linear.

## Claim E077

Angle: A4 agent version control [A4-10]
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Vercel docs, Board overview and data model
- URL: https://vercel.com/docs/board
- Type: official docs
Notes:
- Data model: Team, Board, Channel (a path), Thread, Message. Messages carry text, labels, reactions, attachments and data. A message ID "is also a cursor".
- "Each board keeps one ordered log of events".
- An actor is who wrote a message. A profile (such as `fx`) "has no access of its own".
- "Deleting a message leaves a tombstone, and its synced copies are deleted on a best-effort basis."
- SDK and CLI are open source in github.com/vercel/board. A board can run on Postgres or SQLite. Board is "Experimental" and may change.
- Reread at source on 2026-12-16 by the main session: "Deleting a message leaves a tombstone, and its synced copies are deleted on a best-effort basis".

## Claim E078

Angle: A4 agent version control [A4-11]
Date: 2026-12-16
Status: supports (partially; relates to DNA's problem space, not to git replacement)
Confidence: high
Source:
- Label: Vercel docs, Sync in Vercel Board
- URL: https://vercel.com/docs/board/concepts/sync
- Type: official docs
Notes:
- Sync connects a board thread with a Slack thread, a GitHub pull request or issue, or a Linear issue.
- "Vercel's API keeps sync's records, such as which message is which platform message." The link lives in one place, not on both ends.
- "A platform thread syncs with one board thread only"; a second attempt fails with `already_synced`.
- GitHub state is kept as labels on the root, such as `pr=owner/repo#123`, `state=merged`, `head=<sha>`. GitHub sync goes into the board only by default.
- Messages are copied across. "Labels never sync out" and "A task's state doesn't sync."
- The docs warn that "a synced channel is as readable as the platform channel it syncs with". Copies cause access leaks, which is a cost DNA's no-copy principle avoids.

## Claim E079

Angle: A4 agent version control [A4-12]
Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: Vercel docs, Tasks in Vercel Board
- URL: https://vercel.com/docs/board/concepts/tasks
- Type: official docs
Notes:
- "A task is a Board thread that someone's agents are to do." The board keeps the state. The state is also a reserved label, `board.task`.
- States: waiting, ready, claimed, blocked, completed, failed, canceled.
- "A claim is a lease." It lasts "up to 5 minutes". When it runs out the task is ready for another worker. A claim that is over "can't change the task" and fails with `claim_lost`.
- When two workers claim the same task, "one claim succeeds"; the other gets `task_claimed`.
- Third-party coverage gives other lease lengths (a DEV Community post says 15 minutes; the blog example renews for 1 hour). The docs value is used here.

## Claim E080

Angle: A4 agent version control [A4-13]
Date: 2026-12-16
Status: contradicts (relative to: "DNA relates to the git replacements these companies are building")
Confidence: medium
Source:
- Label: Search results for Vercel version control for agents (no Vercel VCS found); Vercel CTO interview, The New Stack
- URL: https://thenewstack.io/the-container-is-dying-says-vercels-cto-blame-the-flood-of-ai-found-cves/
- Type: press
Notes:
- Searches for a Vercel git replacement found none. Vercel's agent products found: Board, eve 1.0 framework, Sandbox, Drives.
- Vercel CTO quote (as reported, December 2026): "We have a lot of software now that didn't come through Git".
- eve 1.0 uses git for pull request workflows (per the search summary of the Vercel blog; not fetched).
- Absence of evidence: a Vercel announcement could exist that search did not surface.

## Claim E081

Angle: A4 agent version control [A4-14]
Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: Vercel KB, "How Vercel Drives work and how to use them" (published 2026-10-15, last updated 2026-12-16)
- URL: https://vercel.com/kb/guide/vercel-drives
- Type: official docs
Notes:
- A drive is "a single directory of persistent storage" attached to a sandbox. `fork()` creates a new writable drive. `parentDriveId` and `rootDriveId` record lineage.
- "Forks store their own changes and never merge back into the source drive."
- "One writer at a time" per read-write mount. Many sandboxes may mount a snapshot.
- Branching without merge. Not a git replacement.
- The page does not state a GA date; one secondary source says GA on 2026-10-15, which matches the publish date only.

## Claim E082

Angle: A4 agent version control [A4-15]
Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: wal.sh, "Source Control When Most Writers Are Agents" (market scan, October 2026)
- URL: https://wal.sh/research/2026-agentic-source-control/
- Type: press
Notes:
- Lists jj (v0.46.0, 2026-10-07, pre-1.0) with a lock-free operation log, merged racing operations, conflicts stored in commits and workspaces.
- Lists GitButler GA at 0.23.0 on 2026-10-27, and compares Scion, GitLab Next-Gen SCM, Sapling, Perforce P4, Zed Delta, Dolt and gitoxide.
- Advises versioning non-code agent state (databases, sessions) with a tool built for it, not git. This is an adjacent point to DNA's claim that datums are not code.
- The page was read through a search summary only, not fetched.

## Claim E083

Angle: A4 agent version control [A4-16]
Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: Press on Entire (ex-GitHub CEO Thomas Dohmke) git forge launch, 2026-10-26
- URL: https://thenewstack.io/entire-trails-agentic-code-review/
- Type: press
Notes:
- Reported: "Trails" replace pull requests with automated evaluations on every push; "Continuous Memory" stores agent sessions in the repository; distributed git hosting.
- Earlier product Checkpoints (February 2026) stores agent context in git alongside commits.
- Page returned 403 to fetch; claims rest on search summaries. Entire's own post (entire.io/news) was not read.
- Entire is not one of the three companies the owner named.

## Claim E084

Angle: A4 agent version control [A4-17]
Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: Press on Cursor Origin (announced 2026-06-16; early beta since 2026-08-17)
- URL: https://forum.cursor.com/t/origin-code-hosting/168670
- Type: forum
Notes:
- Reported as a git forge with repos, PRs and two-way GitHub review sync; standard git remotes.
- One search result says the trade name is now "Grok Build (formerly Cursor)"; unconfirmed, single source.
- Not fetched. Not one of the three companies the owner named.

## Claim E085

Angle: A4 agent version control [A4-18]
Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: Third-party guides on Claude Code parallel agents and worktrees (no Anthropic docs page read)
- URL: https://www.signadot.com/blog/running-coding-agents-in-parallel/
- Type: press
Notes:
- Claude Code isolates parallel agents with git worktrees (`--worktree`, subagent `isolation: worktree`). Worktrees "isolate file edits"; ports and databases are still shared.
- Agent teams are reported as experimental and not worktree-isolated by default.
- This uses git; it is not a git replacement. Not verified at code.claude.com.

## Claim E086

Angle: A5 invalidation [A5-01]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Docker docs, Build cache invalidation
- URL: https://docs.docker.com/build/cache/invalidation/
- Type: official docs
Notes:
- The builder compares each instruction with the cached layer. If no cached layer matches exactly, the cache is invalidated.
- For RUN, only the command string is used to find a match. The container filesystem is not inspected.
- For ADD, COPY and RUN --mount=type=bind, a checksum is computed from file metadata. A change in metadata rejects the cache. A change in mtime alone does not.
- Build arguments invalidate the cache. Secret contents are not part of the cache. Secret IDs and mount paths are.
- "Once the cache is invalidated, all subsequent Dockerfile commands generate new images and the cache isn't used." The page gives the rule, not the reason.
- The page gives no formal key algorithm. It says to order instructions from least to most frequently changed.

## Claim E087

Angle: A5 invalidation [A5-02]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: moby/buildkit, solver design notes
- URL: https://raw.githubusercontent.com/moby/buildkit/master/docs/dev/solver.md
- Type: code
Notes:
- A build is a content-addressable graph. Each vertex digest covers the definition graph up to that vertex, including all inputs.
- Each operation supplies a CacheMap. Its digest is combined with the cache keys of its inputs.
- Selectors adjust an input's key. LLB uses them to record which files of an input snapshot are used.
- Content-based cache: after an input finishes, a ComputeDigestFunc hashes file contents. If a copy's source path changed but contents did not, the cached result is reused.
- Content hashing is postponed to a "cache-slow" state because hashing every step is too slow.
- Root vertices need a stable digest, such as an image manifest digest or a git commit SHA. A name like `alpine:latest` is only valid within one solver run.
- The solver supports partial cache chains.

## Claim E088

Angle: A5 invalidation [A5-03]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Docker docs, Cache storage backends
- URL: https://docs.docker.com/build/cache/backends/
- Type: official docs
Notes:
- Backends: inline, registry, local, gha (beta), s3 and azblob (experimental).
- Export uses `--cache-to` and import uses `--cache-from`. Both must be explicit.
- Mode `min` caches only layers in the final image. Mode `max` caches all layers, including intermediate steps, and tends to get more hits.
- The page says nothing about cache mounts. I did not find a primary source on cache mounts in this pass.
- The solver notes (A5-02) say remote cache data is loaded only for the final node that matches.

## Claim E089

Angle: A5 invalidation [A5-04]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Build Systems à la Carte (ICFP 2018) and JFP 2020 version, via search summary of the paper text
- URL: https://www.microsoft.com/en-us/research/uploads/prod/2018/03/build-systems.pdf
- Type: paper
Notes:
- I could not read the PDF text directly. The points below come from a search summary quoting the paper, so confidence in exact wording is lower. The ideas are well established.
- A build system is a scheduler plus a rebuilder.
- Verifying traces record hashes of the dependency values used last time. If any differs, the key is dirty. They support dynamic dependencies, minimality and early cutoff.
- Constructive traces also store the resulting value. Bazel and CloudBuild use this. In practice the trace store holds hashes and a separate content-addressable store holds the values.
- Deep constructive traces (Buck, Nix) record only hashes of terminal inputs and cannot support early cutoff.
- Early cutoff: if a task's result is unchanged, dependents need not run. Make and Excel lack it. Shake and Bazel have it.
- A dirty-bit rebuilder can be minimal and support early cutoff if it clears the bit when a recomputed result is unchanged.
- The paper's conclusion: a suspending scheduler with constructive traces would be minimal and support early cutoff and dynamic dependencies.

## Claim E090

Angle: A5 invalidation [A5-05]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Salsa book, the algorithm
- URL: https://salsa-rs.github.io/salsa/reference/algorithm.html
- Type: official docs
Notes:
- The database keeps one global revision. Each input write increments it. Each input records the revision in which it last changed.
- Each tracked function stores its result, its dependencies, and the revisions when those dependencies last changed.
- Verification happens on demand, when the function is called again in a newer revision. If no dependency changed, the cached value is returned.
- Backdating: if a function is re-run and its output equals the old output, the old change revision is kept, so dependents stay valid.
- Durability: inputs are tagged by how often they change. Salsa records the last revision per durability level. A function that depends only on high-durability inputs is valid if only a low-durability input changed.
- The page does not define `verified_at`. It links to a separate page that I did not read.

## Claim E091

Angle: A5 invalidation [A5-06]
Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Bazel, Remote caching
- URL: https://bazel.build/remote/caching
- Type: official docs
Notes:
- An action has inputs, output names, a command line and environment variables. Only allowlisted environment variables are part of the definition.
- The action cache (AC) maps action hashes to result metadata. The CAS holds output files by hash. Result metadata lists output names and content hashes.
- Tools outside the workspace are not tracked. Two users with different compilers in `/usr/bin` can wrongly share hits.
- The page does not state outright that input file digests are hashed into the key. That is implied, not quoted.
- Lesson: a key is only as good as the list of inputs. An unrecorded input gives a wrong hit.

## Claim E092

Angle: A5 invalidation [A5-07]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Nix manual, content-addressing derivations
- URL: https://nix.dev/manual/nix/latest/store/derivation/outputs/content-address
- Type: official docs
Notes:
- With input addressing, changing only a fetch URL changes the output paths of the derivation and all derivations depending on it. For a core dependency such as Glibc this means massive rebuilds for a change that "cannot have a real effect".
- A content-addressed output depends only on the store object itself.
- Floating content-addressed derivations are experimental. Only fixed-output content addressing is stable.
- The page does not mention early cutoff or realisations by name. The link to A5-04 is my inference.

## Claim E093

Angle: A5 invalidation [A5-08]
Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: Adapton and Skip/Reactive
- URL: none read
- Type: paper
Notes:
- I did not fetch primary sources for Adapton or Skip in this pass. Do not rely on this angle for them. Salsa (A5-05) covers the same ground: dependency recording, dirty checking, reuse.

## Claim E094

Angle: A5 invalidation [A5-09]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Anthropic docs, Prompt caching
- URL: https://platform.claude.com/docs/en/build-with-claude/prompt-caching
- Type: official docs
Notes:
- Caching covers the prefix in order: tools, system, messages, up to the block marked with `cache_control`.
- The hash is cumulative. Changing any block at or before the breakpoint gives a different hash next request.
- A change at one level invalidates that level and all later ones. A tool change invalidates everything. A system change keeps tools. A message change keeps tools and system.
- Hits need 100 percent identical segments. Key order in JSON must be stable.
- A breakpoint on a block with a timestamp or the new user message never hits. Put the breakpoint on the last block that is identical across requests.
- Default lifetime is 5 minutes, refreshed on each hit.
- To change instructions without invalidating, append a system message to `messages` on supported models. The cached prefix stays.
- Same shape as Docker's linear chain (A5-01), with the same remedy: put stable things first.

## Claim E095

Angle: A5 invalidation [A5-10]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: OpenAI docs, Prompt caching
- URL: https://developers.openai.com/api/docs/guides/prompt-caching
- Type: official docs
Notes:
- "Cache reuse requires the entire rendered prefix to match." A change before a breakpoint breaks the match from that point on.
- The cache stores KV tensors, not tokens. Entries live on individual machines. Routing uses a hash of the initial tokens and an optional `prompt_cache_key`.
- Caches are not shared across organizations and cannot be cleared manually.
- Retention is 30 minutes or 12 hours on GPT-5.6+, with a stated write surcharge.

## Claim E096

Angle: A5 invalidation [A5-11]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Manus, Context Engineering for AI Agents
- URL: https://manus.im/blog/Context-Engineering-for-AI-Agents-Lessons-from-Building-Manus
- Type: blog (builder write-up)
Notes:
- The author calls KV-cache hit rate "the single most important metric for a production-stage AI agent".
- Input to output ratio is about 100 to 1. With Claude Sonnet, cached input costs 0.30 USD per million tokens and uncached 3 USD, a 10x difference (the author's figure for that model at the time).
- Practices: stable prefix, no timestamp at the start of the system prompt, append-only context, deterministic JSON serialization, explicit breakpoints.
- Do not change the tool list mid-task, because tools sit early in the context. Manus masks token logits instead.
- This is cache-hit tuning for the provider. It is not source-change invalidation. It shows a tension: edits in place break the prefix cache, so fresh data should be appended, not patched in earlier blocks.

## Claim E097

Angle: A5 invalidation [A5-12]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Cursor, Securely indexing large codebases
- URL: https://cursor.com/blog/secure-codebase-indexing
- Type: blog (builder write-up)
Notes:
- A Merkle tree holds a hash of each file and each folder, derived from children. An edit changes the file hash and its ancestors' hashes.
- Client and server compare trees and walk only branches whose hashes differ.
- A 50,000-file workspace is about 3.2 MB of names and hashes.
- Embeddings are cached by chunk content, so unchanged chunks are not re-embedded. This is early cutoff at chunk level.
- A simhash of the tree finds a similar existing index to reuse. P99 time to first query fell from 4.03 hours to 21 seconds (the author's figure).
- No sync interval is given.

## Claim E098

Angle: A5 invalidation [A5-13]
Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: Aider, Repository map
- URL: https://aider.chat/docs/repomap.html
- Type: official docs
Notes:
- The map is built from a file dependency graph, ranked, and fitted to a token budget (default 1k tokens).
- A map is sent with each change request and is sized by the state of the chat.
- The page names no invalidation trigger and does not mention caching. Aider re-derives per request. This is not an invalidation design.

## Claim E099

Angle: A5 invalidation [A5-14]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Liu, Fang, Qian, "When Agent Context Goes Stale: Incoherence in Volatile Agent Context" (arXiv 2610.05281, AgenticOS Workshop at SOSP 2026)
- URL: https://arxiv.org/abs/2610.05281
- Type: paper
Notes:
- Proposes Concord, a context coherence framework. The authors compare the problem to cache coherence.
- Each tool result becomes a source-linked context block with a stable ID, source ID, observed version, and selector or range. Links run both ways: block to sources and source to blocks. In the file prototype the version is the SHA-256 of file contents.
- This is the nearest match to "agentic context slice invalidation". The paper's own terms are "context block" and "source-linked context block". It does not use "context slice".
- Result: 40 of 40 staged tasks consistent with the restored workspace, and 46.4% fewer tokens than the strongest non-oracle baseline. Evaluation is narrow: 40 HotpotQA-derived tasks, local files only, three frontier models.
- Reread at source on 2026-12-16 by the main session: arXiv abstract: Concord links each observation to its source and updates, annotates or suppresses stale context.

## Claim E100

Angle: A5 invalidation [A5-15]
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Concord design and limits (HTML version of arXiv 2610.05281v2)
- URL: https://arxiv.org/html/2610.05281v2
- Type: paper
Notes:
- Detection is mainly push: adapters capture change events through hooks or polling. Changes are not checked lazily at reuse.
- A block is invalidated only if the changed range overlaps the range it observed.
- Policies: refresh, annotate with a stale warning, suppress from prompts, or force a re-read. Small edits are patched in place. Larger drift drops the block and adds a notice.
- Limits stated by the authors: the prototype sees only writes routed through `apply_patch`; out-of-band edits need broader detection; polling may miss rapid updates.
- It "does not revise summaries, plans, or decisions derived from stale observations". This is the boundary in the last section above.
- Supports the DNA claim (the recording and reverse index are generic). It also shows the policy layer is agent-specific.

## Claim E101

Angle: A5 invalidation [A5-16]
Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Wu, Canedo, "Invalidation Contracts for Cross-Episode Agent Memory" (arXiv 2609.00243)
- URL: https://arxiv.org/abs/2609.00243
- Type: paper
Notes:
- Cached fixes learned from API errors can fail silently when server data changes. The protocol attaches a version stamp and a cacheability hint to each suggestion.
- About 9,400 episodes, seven models, two domains.
- Row-level invalidation had eviction precision 1.00 on every model. Table-level invalidation wiped co-located entries and dropped first-try rates to 0% on five of seven models.
- Overhead is about 15% added to the response payload.
- Lesson: invalidation granularity matters. Coarse invalidation is harmful. This argues for per-datum and per-selector records in DNA, not per-store epochs.
- The search summary also mentioned a "structured diff on schema reload". The abstract page did not confirm it.
- Reread at source on 2026-12-16 by the main session: arXiv abstract: version stamps on every cached recovery suggestion.

## Claim E102

Angle: A5 invalidation [A5-17]
Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: vitali87/code-graph-rag PR 3318, context_slice.py
- URL: https://github.com/vitali87/code-graph-rag/pull/3318
- Type: code
Notes:
- `codebase_rag/context_slice.py` builds "a slice of code around a target symbol within a token budget": the target source, callers and reaching tests, with a reason for each piece. This is the only place I found "context slice" as a name, and it is a code-context feature, not an invalidation algorithm.
- A review found a cache of decoded file lines keyed by path, mtime and size. A same-size replacement with preserved mtime would return stale lines, so slices "quote stale code even after the graph is refreshed".
- The fix added inode and change time to the key.
- Lesson: a weak version stamp (mtime and size) misses real changes. Use content hashes or store-native versions.

## Claim E103

Angle: A5 invalidation [A5-18]
Date: 2026-12-16
Status: mixed
Confidence: low
Source:
- Label: "A Contract-Centered Architecture for Scalable and Manageable Agentic Runtimes" (arXiv 2608.27086), and ContextWeaver (arXiv 2604.23069)
- URL: https://arxiv.org/abs/2608.27086
- Type: paper
Notes:
- These come from a search summary. I confirmed 2608.27086 exists, with its title and authors. The abstract page did not mention invalidation, epochs or slicing. I did not read the full text.
- The search summary says the paper compares a conservative registry-wide epoch with a fine-grained dependency graph, says graph traversal is standard dependency maintenance, and warns that hidden dependencies (SQL views, shared prompts, model updates, mutable aliases) break completeness. Treat as unverified.
- The summary also says ContextWeaver builds a dependency graph over an agent's interaction history and retrieves ancestors as context, like a backward slice. This is slicing of history for selection, not invalidation. Not verified in the paper.
- Relevant if true: dependency completeness is the failure mode. DNA must make unrecorded dependencies hard to create.

## Claim E104

Angle: A5 invalidation [A5-19]
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Search results on stale context in agent memory (Microsoft waza issue 1025, DEV Community, Atlan, FutureAGI)
- URL: https://github.com/microsoft/waza/issues/1025
- Type: blog (builder write-up)
Notes:
- waza issue 1025: an evaluation cache key does not fingerprint skill or context contents, so edits can return stale cached results. Same lesson as A5-06: the key must cover every input.
- Vendor and community posts recommend event-driven invalidation (mark possibly stale, invalidate affected cache records, re-retrieve before execution) and TTLs. I did not read them in full. Treat them as opinion, not evidence.

## Claim E105

Angle: A6 storage options [A6-01]
Date: 2026-12-16
Status: context  (relative to: "an option better fitted than Dolt exists for DNA's storage")
Confidence: high
Source:
- Label: SQLite, "Many Small Queries Are Efficient In SQLite"
- URL: https://www.sqlite.org/np1queryprob.html
- Type: official docs
Notes:
- The page states the SQLite website's dynamic pages do about 200 SQL statements each.
- For a 50-entry timeline the latency is "usually less than 25 milliseconds".
- "Profiling shows that few of those milliseconds were spent inside the database engine."
- Embedded queries involve "only a function call", with no message round trip.
- The page gives no per-query microsecond figure. Capture date 2016-09-16. A per-statement bound of about 125 microseconds is my division, not a source claim.

## Claim E106

Angle: A6 storage options [A6-02]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: beads_rust README
- URL: https://github.com/Dicklesworthstone/beads_rust
- Type: code
Notes:
- Design: SQLite for local queries, JSONL (`issues.jsonl`) for git-friendly collaboration.
- Mutating commands update SQLite and auto-flush the JSONL. Changed JSONL is imported back before normal commands.
- The tool never commits, pushes or pulls. Git operations are the user's job.
- It ships `br sync --merge` to merge divergent DB and JSONL edits using a saved base snapshot, and a rebuild of SQLite from the JSONL after corruption.
- The README says the hybrid design is "frozen" as the classic architecture and is being replaced in upstream beads.
- v0.7.6 released 2026-10-15, repository pushed 2026-12-16, 1,187 stars.

## Claim E107

Angle: A6 storage options [A6-03]
Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: GitHub Docs, repository limits
- URL: https://docs.github.com/en/repositories/creating-and-managing-repositories/repository-limits
- Type: official docs
Notes:
- Recommended repository size is 10 GB at most. Recommended directory width is 3,000 entries at most.
- The page gives no overall cap on total files or objects.
- Pushes: 6 per minute per repository recommended. Hard limits are 100 MB per object and 2 GB per push.
- Most figures are recommendations, not hard caps.
- These bound the git-log baseline for file-per-entry layouts. A sharded layout stays under the width limit.

## Claim E108

Angle: A6 storage options [A6-04]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Node.js docs, `node:sqlite`
- URL: https://github.com/nodejs/node/blob/main/doc/api/sqlite.md
- Type: official docs
Notes:
- The module is marked "Stability: 2 - Stable". Its changelog shows SQLite became stable in v27.0.0-alpha.0.2.0, after release-candidate status in v25.7.0 and v24.15.0.
- This removes the native-addon requirement for SQLite on current Node. On older Node versions it is still experimental.
- better-sqlite3 v13.2.0 was released 2026-11-14.
- Reread at source on 2026-12-16 by the main session: `doc/api/sqlite.md` on `main` says "Stability: 2 - Stable". The published docs for the current release, v26.15.0, still say 1.2, release candidate. Stable needs the v27 line.

## Claim E109

Angle: A6 storage options [A6-05]
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Turso Database README, manual and sync docs
- URL: https://github.com/tursodatabase/turso and https://docs.turso.tech/sync/usage
- Type: official docs
Notes:
- Rust in-process database compatible with SQLite. Node package `@tursodatabase/database` 0.8.4 (2026-12-14). Latest GitHub release v0.8.4 (2026-11-20), with 0.9.0 pre-releases through 2026-12-07.
- The README says it "runs in production today" for several organizations, and also that it "has not yet reached 1.0" and that some features are experimental. It advises independent backups.
- MVCC and `BEGIN CONCURRENT` give row-level conflict detection with `SQLITE_BUSY` on write-write conflict. Listed MVCC limits include foreign keys not protected across concurrent transactions.
- The docs say Turso Database "replaces libSQL" as the intended direction. The libSQL server's last release was 2025-02-14.
- Turso sync is explicit `push()` and `pull()` between a local file and the Turso Cloud. The strategy on conflict is "last push wins". The page shows no hub-free setup.
- Last-push-wins is the overwrite behaviour the dna-as-system conclusion warns against for retractions (F3).
- Reread at source on 2026-12-16 by the main session: the sync docs say "on conflicts the strategy is “last push wins”". The latest tag is v0.9.0-pre.9 (2026-12-07), a pre-release.

## Claim E110

Angle: A6 storage options [A6-06]
Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: redb README benchmark table
- URL: https://github.com/cberner/redb
- Type: benchmark
Notes:
- Method: the repository's `lmdb_benchmark.rs`, run on a Ryzen 9950X3D with a Samsung 9100 PRO NVMe. The benchmark is written by the redb author, so treat the ranking with care.
- Random reads, one thread (keys/s): redb 1.18M, LMDB 1.59M, RocksDB 423K, fjall 360K, SQLite 370K.
- Individual durable writes (txn/s): redb 1.11K, LMDB 620, RocksDB 408, fjall 414, SQLite 142.
- Nosync writes (txn/s): fjall 595K, RocksDB 382K, LMDB 125K, redb 88.9K, SQLite 58.3K.
- Compacted size: RocksDB 459 MiB, SQLite 562 MiB, redb 651 MiB, LMDB 742 MiB, fjall 1.85 GiB. Uncompacted redb is 4.00 GiB.
- redb v5.0.1 was released 2026-12-02. The README says "Stable and maintained" and the file format is stable.
- These are throughput numbers for a large dataset, not lookup latency. No DNA-shaped numbers exist.

## Claim E111

Angle: A6 storage options [A6-07]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: cr-sqlite repository and README
- URL: https://github.com/vlcn-io/cr-sqlite
- Type: code
Notes:
- Per-column CRDTs through `crsql_as_crr` and a `crsql_changes` table. The README describes a "history-free" design that keeps current state only.
- Last release v0.16.3 on 2024-01-17. npm `@vlcn.io/crsqlite` 0.16.3 is dated the same day.
- Last commit 2026-08-10 (build fixes for macOS, Android, iOS).
- You supply the transport. Nothing in it uses a git remote.
- Reread at source on 2026-12-16 by the main session: the latest release is v0.16.3, dated 2024-01-17.

## Claim E112

Angle: A6 storage options [A6-08]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Litestream and LiteFS repositories
- URL: https://github.com/benbjohnson/litestream and https://github.com/superfly/litefs
- Type: code
Notes:
- Litestream "tracks changes in the SQLite write-ahead log, and replicates them incrementally" to a file or remote store. It is a disaster-recovery tool, with a beta badge in the README. v0.5.21 released 2026-12-15.
- LiteFS is archived. Last release v0.5.14 on 2025-04-22.
- Neither merges writes from several machines.

## Claim E113

Angle: A6 storage options [A6-09]
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: CozoDB, sled, Kuzu repositories
- URL: https://github.com/cozodb/cozo , https://github.com/spacejam/sled , https://github.com/kuzudb/kuzu
- Type: code
Notes:
- CozoDB: last release v0.7.6 on 2023-12-11, last push 2024-12-04. `cozo-node` 0.7.6 dated 2023-12-11.
- sled: last release v0.34.7 on 2021-09-12. Its README says beta, unstable, and that the on-disk format will change and need manual migration before 1.0. It advises SQLite when reliability matters.
- Kuzu: repository archived, last release v0.11.3 on 2025-10-10.

## Claim E114

Angle: A6 storage options [A6-10]
Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: SurrealDB, TerminusDB, Grafeo repositories
- URL: https://github.com/surrealdb/surrealdb , https://github.com/terminusdb/terminusdb , https://github.com/GrafeoDB/grafeo
- Type: code
Notes:
- SurrealDB v4.0.2 (2026-12-04). Rust. Runs embedded or as a server. Licence BSL 1.1. A Node SDK with an embedded engine exists. No local-first merge or git sync is described.
- TerminusDB v12.0.9 (2026-10-28). Git-like push, pull and clone of deltas. Installed by Docker or snap, so it runs as a server. The Node client on npm was last published in 2022.
- Grafeo v0.6.3 (2026-11-15), 889 stars, embeddable graph database in Rust with JS and WASM packages. No sync described.
- I did not run or benchmark any of them.

## Claim E115

Angle: A6 storage options [A6-11]
Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Automerge and Loro repositories
- URL: https://github.com/automerge/automerge , https://github.com/loro-dev/loro
- Type: code
Notes:
- Automerge: Rust core compiled to WASM for JS. JS package 3.5.0 (2026-09-16 release, npm modified 2026-12-16). Provides CRDTs, a compression format and a sync protocol.
- Loro: Rust, JS bindings, `loro-crdt` 1.21.1 (2026-12-14). It keeps the full DAG history and offers a shallow snapshot that "works like Git shallow clone" to trim history.
- Both are built for concurrent editing of documents. An insert-only set of immutable entries needs none of that, and they keep history per document. This is a judgement from the README feature lists, not a measured result.

## Claim E116

Angle: A6 storage options [A6-12]
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: iroh, iroh-docs, p2panda repositories
- URL: https://github.com/n0-computer/iroh , https://github.com/n0-computer/iroh-docs , https://github.com/p2panda/p2panda
- Type: code
Notes:
- iroh v1.7.0 (2026-12-10), 13.3k stars. iroh-docs v0.100.0 (2026-05-27) syncs key-value entries by range-based set reconciliation, which is set union. Entries are signed. Only the hash of content is held in the replica.
- The npm package `iroh` is 0.3.0, last modified 2022, so there is no current Node path found. Rust-first.
- p2panda v0.8.3 (2026-12-08). Its README says the library is under active development and APIs are "not yet considered stable for production use". Bindings outside Rust are experimental.
- Willow (willow-rs) had its last push on 2025-10-23.
- I found no source showing production use of any of the three for a tool like DNA. The task asked to include them only on such evidence, so they are on the watch list at most.

## Claim E117

Angle: A6 storage options [A6-13]
Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: Irmin and prolly-tree searches
- URL: https://github.com/mirage/irmin
- Type: code
Notes:
- Irmin (OCaml, "A distributed database built on the same principles as Git") 3.11.0 released 2025-06-19. No Node binding. Last push 2026-12-11.
- A GitHub search for "prolly tree" returned no maintained Rust prolly-tree library with a recent release that I could verify. The search was shallow.
- Dolt remains the maintained product built on prolly trees.

## Claim E118

Angle: A6 storage options [A6-14]
Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: SQLite, "35% Faster Than The Filesystem"
- URL: https://sqlite.org/fasterthanfs.html
- Type: benchmark
Notes:
- Method: kvtest.c, 100,000 random blobs of 8 to 12 KB (about 1 GB), random-order reads in one transaction, first run discarded. Measured the week of 2017-06-05 on five systems, including a 2009 laptop with a hard drive.
- Result: SQLite reads were about 35% faster than separate files, and the database used about 20% less space.
- Writes were 5 to 15 times slower than reads for both. With fsync per file, direct file writes were about 10 times or more slower than SQLite.
- Relevance: file-per-entry in a working tree is slower to scan than a SQLite file. That supports keeping a SQLite index and not reading the git tree on each lookup.
- Caveat on the page: SQLite can lose its advantage with a cold filesystem cache, and a transaction per read or write makes it "much slower, and uncompetitive".
