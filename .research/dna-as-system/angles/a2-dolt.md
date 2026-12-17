# A2: Dolt as a storage engine for DNA's native store and relation log

Date: 2026-12-16
Question: is Dolt a good storage engine for DNA's native store (agent messages, notes) and for the P15 relation log ("visible on one machine until the hub exists")?

## Summary

Dolt matches the shape of P15 closely. It has local writes, a commit graph, git-style push and pull, and a cell-level three-way merge. It can use a plain git repository as a remote, under the ref `refs/dolt/data`. That means DNA could share a relation log over the same git remote it already has, with no hub.

The main costs are operational, not model fit. The engine is Go. DNA is TypeScript, so DNA would run a `dolt sql-server` process and talk MySQL wire protocol, or shell out to the `dolt` CLI. The embedded mode is a Go library only. Every write is a commit by convention in beads, and that history grows. Reclaiming it means rewriting history, which breaks every other clone. Beads, the largest known user, reports many Dolt-specific bugs and pins an exact Dolt version.

Verdict: a credible candidate for a relation log shared between a few machines. It is a heavy choice for a TypeScript tool unless DNA already accepts a server process. Test the git remote path and the history growth before choosing it. A plain append-only log in git is the cheaper baseline to compare against.

## Fit table

| Requirement (from P15 and the native store) | What Dolt offers | Caveat |
|---|---|---|
| Local-first writes, visible elsewhere later | Full local replica. Work offline, then `push`. Other machines `pull`. (A2-01, A2-02) | Visibility is only after an explicit push and pull. Staleness equals the sync interval (A2-09). |
| No hub required | Remotes can be a directory, S3, GCS, or a plain git repo (A2-03). | Git remote needs `git` on PATH and a repo with at least one branch. Git remote support is recent and still collecting bug fixes (A2-04). |
| Mergeable history from concurrent writers | Three-way merge at cell level, keyed by primary key (A2-05). | Two edits to the same cell of the same row conflict. Merge halts and a human or rule must resolve (A2-06, A2-09). |
| Append-only relation entries with minted IDs | Insert-only rows with unique IDs never conflict, because distinct primary keys merge cleanly (A2-05). | This works only if IDs are collision-free. Keyless tables conflict on delete vs add only (A2-05). |
| Retraction | Two options: delete the row (history keeps it in `dolt_history_*` and `dolt_diff_*`) or write a tombstone row (A2-07). | A delete on one side and an edit on the other conflicts. A tombstone row avoids that and stays queryable. Foreign keys can break across a merge (A2-08). |
| Embedding in a TypeScript tool | `mysql2` and `mariadb` connectors work against `dolt sql-server` (A2-10). | Needs a server process. The embedded driver is Go only and single writer (A2-11). |
| Cache of remote metadata, repair worker | Ordinary SQL tables, indexes, transactions. | A cache that is rebuilt often should not be in versioned tables. Beads uses clone-local ignored tables for this (A2-12). |
| Small footprint, many tiny machines | Fast clone and incremental push at beads scale (A2-13). | Version history grows with every commit. GC does not reclaim reachable history (A2-14, A2-15). |
| Stability across upgrades | Dolt releases often (v2.8.4 on 2026-12-15). | Storage format and engine bugs have forced exact version pins (A2-16). |
| Alternatives | See A2-17 to A2-19. | Each moves the cost elsewhere. |

## Evidence

## Claim A2-01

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

## Claim A2-02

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

## Claim A2-03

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

## Claim A2-04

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

## Claim A2-05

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

## Claim A2-06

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

## Claim A2-07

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

## Claim A2-08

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

## Claim A2-09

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

## Claim A2-10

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

## Claim A2-11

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

## Claim A2-12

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

## Claim A2-13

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

## Claim A2-14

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

## Claim A2-15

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

## Claim A2-16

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

## Claim A2-17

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

## Claim A2-18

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

## Claim A2-19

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

## Claim A2-20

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

## Claim A2-21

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

## Contradictions and gaps

- Model fit is strong (A2-01, A2-05). Operational cost is high (A2-14, A2-16, A2-17). The sources agree on both. The question for the owner is which weighs more for DNA.
- "Merge is automatic" is only partly true. Dolt halts on same-cell conflicts and on constraint violations (A2-06, A2-08). Beads tells operators never to auto-resolve conflicts (A2-09). The relation log design must make conflicts impossible by construction (insert-only, unique IDs).
- A2-09 says concurrent edits to the same issue conflict even for different fields. Dolt's own docs say different columns of one row merge cleanly (A2-05). The beads note may come from how beads stores whole-row updates or from the timestamp columns it touches on each update. I did not verify the cause.
- Gap: no published numbers for a git remote (clone time, push time, size over time). The only timing data is for GCS (A2-13). Issue 12946 shows a 5 GiB disk regrowth under a 15 minute timer on that path (A2-04).
- Gap: how a deleted row appears in `dolt_history_*` was not read in full (A2-07).
- Gap: whether a relation log with `max-history-commits` limits survives a machine that was offline longer than the git ref window. Not tested, not documented.
- Gap: I found no stated reason from the beads authors for the first move to Dolt, only the current rationale (A2-18).
- Gap: I did not read Dolt source code for the merge algorithm. Claims come from docs and issues. I did not install or run Dolt.
- Gap: Node client coverage names `mysql` and `mariadb`. Whether `mysql2` is supported for DNA's use was not checked at source.
- Gap: licence is Apache-2.0 for Dolt (GitHub metadata). I did not check the licence of every dependency.
