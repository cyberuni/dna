# A6: storage engine options for DNA's relation log, native store and cache

Date: 2026-12-16
Question: is there an option better fitted than Dolt for DNA's storage, in Rust or otherwise, given that traffic should be fast?

## Summary

Yes, for most of the workload. No single engine covers all of it, and none needs to.

- Speed is not the deciding factor. Remote API calls take hundreds of milliseconds. An embedded SQLite lookup is a function call, and SQLite's own site does about 200 queries per page in under 25 ms (A6-01). Any engine below answers a local lookup in well under a millisecond. Judge the options on sync, merge, history growth, Node support and upkeep instead.
- The relation log is an insert-only set with unique IDs. Union is its merge. A plain append-only log committed to git, with a local SQLite index rebuilt from it, needs no sync engine at all. Git already syncs, works offline and needs no hub. This is the baseline, and it is what beads_rust does (A6-02). It breaks first on file count or file size, not on speed (A6-03).
- The native store and the cache are local concerns. SQLite (through `node:sqlite`, now stable, or better-sqlite3) fits both and has no sync or version-pinning cost (A6-04, A6-05).
- Most "sync layer on SQLite" and "Rust engine" options fail one test. cr-sqlite has had no release since January 2024. Turso sync needs the Turso Cloud. Litestream and LiteFS replicate, they do not merge. CozoDB, sled, Kuzu and LiteFS are dormant, archived or unstable.
- Recommended shortlist: (1) git log plus SQLite index, (2) the same with the native store in SQLite and an optional later move of the log to Turso Database, (3) Dolt only if cell-level merge of mutable rows is needed. See the shortlist section.

## Workload assumptions

These are assumptions. No measured DNA traffic exists yet.

- Relation log and retractions: small immutable entries (a few hundred bytes), each with a unique ID. Insert-only. State is the set of entries, so merge is union. Perhaps tens to low hundreds of entries per day per project. Shared across a few machines (two to five). Should sync over the project's existing git remote and work offline.
- Native store: agent messages and notes. Immutable once written. Thousands per day per project. Needs retention and erasure, so deletion must be real.
- Cache and indexes: rebuildable, never synced. Read-heavy. Lookups by identity, reverse lookup ("what relates to X"), and "what derived things depend on X". A single-digit number of reads per user action.
- Change feed: ordered local log of "datum D moved from stamp S1 to S2". Append-only, local, consumed in order.
- Node (TypeScript) is the host. A native addon is acceptable. A required server process is a cost. Peers may run different tool versions.

## Does speed decide? No.

- Remote store calls take hundreds of milliseconds (given in the task). An embedded engine adds microseconds to low milliseconds on top.
- SQLite's own documentation: embedded queries are function calls with no round trip, a 50-entry timeline page runs about 200 statements in under 25 ms total, and "few of those milliseconds were spent inside the database engine" (A6-01). The page gives no per-query figure. An upper bound of about 125 microseconds per statement follows by division, and that is my inference.
- Published engine benchmarks (A6-06) show random reads from 0.36M to 1.59M keys/s on one thread for SQLite, LSM and B-tree engines on a fast desktop. These are throughput numbers on a warm, in-memory-friendly dataset, not latency, and not DNA's workload.
- Writes are where engines differ, and only when each write is fsynced. In the same benchmark, individual durable writes run from 142 (SQLite) to 1,110 (redb) transactions per second. DNA's native store at thousands of writes per day is about 0.05 per second on average. Batch the burst case and no engine is a limit.
- Conclusion: pick on sync, merge, history growth, Node embedding and maintenance. Measure latency in the prototype, but do not expect it to separate the candidates.

## Comparison table

Status date is the last release found on GitHub or npm as of 2026-12-16. "Union fit" means fit for an insert-only set merged by union.

| Option | Language | Embed from Node | Sync / merge model | Relation log | Native store | Cache | History growth | Status | Verdict |
|---|---|---|---|---|---|---|---|---|---|
| Append-only JSONL (or file per entry) in git + SQLite index | Any | Native: `node:sqlite` (stable) or better-sqlite3 | Git. Union by file content, with merge=union attribute or file-per-entry | Good. Union is trivial. Merge conflicts only on one-file layout | Poor for volume in git. Fine if the store is local SQLite and not in git | Good (the SQLite index) | Git history grows with every entry and is never trimmed. Packfile delta helps | node:sqlite v27 stable, better-sqlite3 v13.2.0 (2026-11-14), beads_rust v0.7.6 (2026-10-15) | Best baseline. Shortlist 1 |
| SQLite (`node:sqlite`, better-sqlite3) | C | Native, in-process | None built in | As local index only | Good: real DELETE, VACUUM | Best | None beyond the file | Active (sqlite repo pushed 2026-12-16) | Use for native store and cache |
| Turso Database (Rust rewrite of SQLite) | Rust | npm `@tursodatabase/database` 0.8.4 (2026-12-14), native and WASM | Local file. Turso Cloud sync with "last push wins" | Possible, no hub-free sync | Possible. MVCC `BEGIN CONCURRENT` exists | Possible | Same as SQLite | v0.8.4 (2026-11-20), pre-1.0, some features experimental, 0.9.0 pre-releases weekly | Watch. Not needed yet |
| libSQL | C (SQLite fork) | `@libsql/client` | Embedded replicas to a Turso server | Needs server | Same as SQLite | Same | Same | Last server release 2025-02-14. Turso says Turso Database replaces it as intended direction | Skip. Superseded |
| DuckDB | C++ | `@duckdb/node-api` 2.0.1 (2026-11-20) | None | Poor: OLAP, weak single-row insert and point lookup | Poor | Poor | n/a | v2.0.1 (2026-11-20) | Skip. Built for analytics scans, not small writes and point lookups |
| cr-sqlite | Rust (SQLite extension) | `@vlcn.io/crsqlite` 0.16.3 (native extension) | Per-column CRDT, history-free, changeset table `crsql_changes` | Works (inserts merge) but needs your own transport | Same as SQLite | Not needed | Keeps no history, only current state plus clock metadata | Last release 2024-01-17. Last commit 2026-08-10 (build fixes) | Skip. No release for 3 years, no transport |
| Litestream | Go | Separate process | One-way replication of the WAL to a file or object store. Not a merge | No (single writer) | Backup only | No | n/a | v0.5.21 (2026-12-15), README badge says beta | Skip for sync. Possible backup only |
| LiteFS | Go | Separate process (FUSE) | Primary/replica replication | No | No | No | n/a | Repo archived. Last release 2025-04-22 | Skip. Archived |
| ElectricSQL / PGlite | TypeScript, Postgres in WASM | PGlite via npm | Electric syncs from a Postgres server (read path) | No hub-free path | Possible | Possible | Postgres WAL | Both active, no release gap | Skip. Needs a Postgres server for sync |
| PowerSync | TypeScript, Rust core | SDK + service | Server-mediated sync to a backend DB | No hub-free path | No | No | n/a | service v1.31.1 (2026-12-07) | Skip. Needs a service |
| redb | Rust | No npm binding found by name (not exhaustive). Would need own napi wrapper | None | Local KV only | Fine: ACID, pure Rust | Fine | Compaction needed. Uncompacted 4 GiB vs 651 MiB in their bench | v5.0.1 (2026-12-02), "stable and maintained" | Skip. No Node binding, no SQL, no gain over SQLite |
| fjall | Rust (LSM) | No npm binding found | None | Local only | Good for append volume | Fine | LSM compaction | 3.1.13 (2026-10-25), stable disk format | Skip. Same reasons as redb |
| sled | Rust | None | None | n/a | n/a | n/a | n/a | Last release v0.34.7 (2021-09-12). README: beta, format will change | Skip. Unmaintained as a release |
| LMDB (`lmdb` npm) | C | `lmdb` 3.5.12 (2026-12-02), native | None | Local KV | Fine. Map-size limits | Fine | Copy-on-write, file does not shrink | npm active, upstream repo quiet since Oct 2026 push | Optional. Useful if SQL is not wanted. No gain here |
| RocksDB | C++ | Third-party bindings only | None | Local KV | Heavy | Heavy | LSM | v11.14.0 (2026-12-02) | Skip. Heavy for this scale |
| CozoDB | Rust (Datalog) | `cozo-node` 0.7.6 (2023-12-11) | None | Datalog fits graph queries | Possible | Possible | n/a | Last release 2023-12-11. Last commit 2024-12-04 | Skip. Dormant |
| Kuzu | C++ graph DB | npm exists | None | n/a | n/a | n/a | n/a | Archived. Last release v0.11.3 (2025-10-10) | Skip. Archived |
| SurrealDB | Rust | Embedded Node SDK (`@surrealdb/node`) | None built in for local-first | No | Possible | Possible | n/a | v4.0.2 (2026-12-04), BSL 1.1 license | Skip. Large, BSL licence, no git-like sync |
| TerminusDB | Prolog + Rust storage | Server process only | Git-like push/pull of deltas | Fits the model, needs a server | Needs a server | Needs a server | Delta layers grow | v12.0.9 (2026-10-28), npm client last 2022 | Skip. Server, Docker/snap install |
| Grafeo | Rust graph DB | `@grafeo-db/js` (0.6.3, 2026-12-08), WASM | None | No sync | Possible | Graph reads fit | n/a | v0.6.3 (2026-11-15), 889 stars, young | Watch only. Young, no sync |
| Automerge | Rust core, JS via WASM | `@automerge/automerge` 3.5.0 (2026-12-16) | CRDT documents, sync protocol, full history | Overkill: a set needs no text or list CRDT | Poor: history per doc grows | No | Keeps full change history | Active | Skip for set. Overkill |
| Loro | Rust | `loro-crdt` 1.21.1 (2026-12-14) | CRDT, version control, shallow snapshot to trim history | Overkill | Poor | No | Full DAG, trimmable by shallow snapshot | Active | Skip for set. Overkill |
| Yjs / yrs | JS / Rust | `yjs` v13.6.33 (2026-09-23) | CRDT | Overkill | Poor | No | Garbage-collects deleted content | Active | Skip. Overkill |
| iroh / iroh-docs | Rust | Rust-first. npm `iroh` stale (0.3.0, 2022) | Range-based set reconciliation over p2p, signed entries | Set union semantics match well | Content stored separately | n/a | Entries per key, last write wins by timestamp | iroh v1.7.0 (2026-12-10). iroh-docs last release v0.100.0 (2026-05-27). | Watch. Right shape, no Node path |
| p2panda | Rust | Experimental bindings only | Signed append-only logs, p2p sync | Good shape | n/a | n/a | Append-only | v0.8.3 (2026-12-08). README: APIs not stable | Skip. Not stable |
| Willow (willow-rs) | Rust | None | Willow protocol | n/a | n/a | n/a | n/a | Last push 2025-10-23 | Skip. Quiet |
| Irmin | OCaml | None | Git-like store | n/a | n/a | n/a | n/a | 3.11.0 (2025-06-19) | Skip. OCaml, no Node path |
| prollytree crates / Noms | Rust / Go | Rust only | Prolly-tree git-like | n/a | n/a | n/a | n/a | No maintained release found in a search by name | Skip. Dolt is the maintained prolly-tree product |
| Dolt (from A2) | Go | `dolt sql-server` + mysql2 | Git-like push/pull over a git remote, cell-level merge | Good fit | Costly: a commit per write | Fine | Unbounded, rewrite breaks clones | v2.8.4 (2026-12-15), active | Keep as fallback |

## Recommended shortlist

### P1: Append-only git log plus a rebuildable SQLite index

- Relation log and retractions: one immutable entry per file, named by its unique ID, or one JSONL file per author and day. Retractions are entries that name the assertions they remove.
- Why file-per-entry or file-per-author: a single shared JSONL file takes merge conflicts when two machines append at the same end. Two machines adding different files never conflict, and a `merge=union` attribute on a single JSONL file is a second option. beads_rust keeps a single `issues.jsonl` and ships its own `br sync --merge` to cope with divergence (A6-02). That is evidence that one file needs tooling.
- What breaks first: (a) the one-file layout on concurrent appends, (b) the number of entries in one directory, since GitHub recommends 3,000 per directory at most (A6-03), so shard by date or ID prefix, (c) repository size, recommended at 10 GB at most, (d) the 6-push-per-minute guidance if a worker pushes on every write. At tens to hundreds of entries per day, none of these appears for years. I could not find a published figure for total object count where git itself slows down, so measure it.
- Index: SQLite rebuilt from the log, never synced. This also gives the cache and reverse-lookup tables.

### P2: P1 plus SQLite for the native store and the change feed

- Agent messages and notes in a local SQLite file, not in git. Real `DELETE` gives erasure. No history is kept unless DNA writes it.
- Messages are local to one machine in this layout. If peers must see them, that is a separate sync question, and it is the case where Dolt or a hub would return. The task says only the relation log needs sharing, so this stays out of scope.
- Use `node:sqlite` (stable in Node v27) or better-sqlite3. node:sqlite avoids a native addon (A6-04).

### P3: Dolt, only if cell-level merge of mutable rows becomes a real need

- Keep the A2 findings: it works, it costs a server process, exact-version pinning, and unbounded history.
- Do not choose it for an insert-only set. Git already gives that for less.

Watch list, not for now: Turso Database (pre-1.0, Rust, good Node packages, MVCC; its sync needs the Turso Cloud, A6-05) and iroh-docs (right set-union model, no Node path).

## What a prototype should measure

1. Merge: two clones append 1,000 entries each offline in both layouts (one JSONL, file-per-entry), then merge. Count conflicts and time.
2. Git cost: after 100,000 entries as files, measure clone time, `git status` time, `git gc` time, object count and pack size. Repeat with sharded directories.
3. Index rebuild: time to rebuild SQLite from 100,000 entries, and time to apply an incremental pull.
4. Lookup latency at p50 and p99 for identity lookup, reverse lookup and "what depends on X" over the rebuilt index, with a cold and a warm file cache.
5. Native store: sustained insert rate with fsync per message and batched, DELETE plus VACUUM time for erasure, and file size after retention.
6. Concurrency: two Node processes writing to one SQLite file (WAL), checking for `SQLITE_BUSY`.
7. Retraction: a retraction arriving before the assertion it names (out-of-order union) resolves correctly.
8. Optional: the same log in Dolt, for a direct comparison on history growth and push time.

## Evidence

## Claim A6-01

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

## Claim A6-02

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

## Claim A6-03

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

## Claim A6-04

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

## Claim A6-05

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

## Claim A6-06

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

## Claim A6-07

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

## Claim A6-08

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

## Claim A6-09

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

## Claim A6-10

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

## Claim A6-11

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

## Claim A6-12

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

## Claim A6-13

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

## Claim A6-14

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

## Contradictions and gaps

- No published number exists for DNA's workload. The latency and throughput figures above come from other workloads (A6-01, A6-06, A6-14). They support "speed does not decide", not any ranking.
- The redb benchmark is by the redb author. SQLite appears there with unspecified settings. Treat its rankings as indicative.
- I found no npm binding for redb or fjall by name. A wider search of community wrappers may find one. It would not change the verdict, since neither offers sync.
- The page I fetched for Turso sync does not say whether it is beta or GA, and shows only a Cloud setup. A hub-free path may exist and be undocumented there.
- The git baseline: I found no source for the total object count where git slows. A6-03 gives only hosting recommendations. The prototype must measure it.
- I did not check how `merge=union` behaves for concurrent appends in practice, or whether beads' own history documents the conflict rate of one JSONL file. A2 and the beads findings in the conclusion cover related ground.
- The npm version lines for PGlite and surrealdb returned values that I could not reconcile with their GitHub releases. I left them out of the table.
- Maintenance judgments use the latest release date and last push only. I did not read issue threads for incidents on each engine, except for those already in A2.
- The native store's cross-machine sharing is undecided. P2 keeps messages local. If DNA needs them on several machines, the choice reopens, and the shortlist changes.
