# Store fit, general databases: evidence

Read or run on 2026-12-22. "Local" entries are this research's own measurements.

## Claim E001

claim_id: E001
Date: 2026-12-22
Status: supports SQLite
Confidence: high for shape, none for disk durability
Source:
- Label: Local benchmark: single process, SQLite
- URL: local, scripts at the end of this file
- Type: benchmark, run by this research
Notes:
- 1 million datums, 1.89 million links. node:sqlite 3.54.0 on Node 26.13.0: load 124,000 datums/s, file 153 MB. better-sqlite3 13.2.0 (SQLite 3.54.1): 122,000/s. rusqlite 0.44.0 (SQLite 3.55.0): 211,000/s.
- 10 million datums, 18.9 million links, node:sqlite: load 130.9 s (76,000/s), file 1,551 MB, 1,656 MB with full text.
- Median / p99 in ms at 1M node, 1M better-sqlite3, 1M Rust, 10M node. Reverse lookup of everything on a datum (about 11 rows): 0.026/0.121, 0.029/0.127, 0.014/0.067, 0.047/0.208. Latest value of one field: 0.025/0.068, 0.034/0.108, 0.012/0.037, 0.041/0.103. As of both times: 0.030/0.083, 0.039/0.100, not run, 0.051/0.108.
- All fields of a datum with 10,000 edits: 4.8/5.5, 5.2/17.7, 3.3/4.4, 6.5/7.1. Walk 1,000 replies with a recursive query: 0.84/3.7, 0.78/1.0, 0.78/0.99, 1.28/1.50. Feed page of 1,000: 0.33/0.78, 0.21/0.39, not run, 0.35/0.73.
- One datum and two links per transaction, median / p99: 0.027/0.72, 0.028/0.79, 0.022/0.64, 0.030/0.087. 100 datums per transaction: 1.4/10.9, 1.8/4.5, 1.4/4.2, 1.1/3.9. These used synchronous=FULL, but on tmpfs, where fsync is free.
- Full text, two common words, ranked, top 20: 21.6 ms at 200,000 messages and 220 ms at 2 million. A rare term: 0.03 ms.

## Claim E002

claim_id: E002
Date: 2026-12-22
Status: supports SQLite
Confidence: medium
Source:
- Label: Local test: many processes, SQLite WAL
- URL: local, scripts at the end of this file
- Type: benchmark, run by this research
Notes:
- Unpaced: every process writes 500 single transactions back to back, with BEGIN IMMEDIATE and a 60 s busy timeout. Zero errors in every run, quick_check ok, and a reader tailing `id > R` saw every row in order with no gap.
- First run, 1, 4, 16 and 32 processes: 13,514, 3,831, 7,168 and 3,348 transactions/s. Longest single wait: 1.6 ms, 337 ms, 1,056 ms, 2,858 ms. better-sqlite3 at 16: 6,849/s, 1,032 ms.
- Repeat at 16 and 32: 3,575 and 6,783/s, longest wait 1,131 and 2,332 ms. Throughput varies about twofold between runs. SQLite's lock is not fair, so the tail is long when every process writes without pause.
- Paced, closer to agents: 8 processes at 25/s, 32 at 10/s, 32 at 30/s. Median 0.22, 0.15, 0.13 ms. p99 2.0, 1.3, 3.4 ms. Longest 4.2, 4.0, 19.1 ms.
- All on tmpfs. On a disk each FULL commit also waits for a flush while it holds the lock.

## Claim E003

claim_id: E003
Date: 2026-12-22
Status: invalid run, kept for the record
Confidence: none
Source:
- Label: Local test failure: runaway processes
- URL: local, scripts at the end of this file
- Type: incident in this research
Notes:
- A bug in paced.mjs let each child run the parent's code, so processes multiplied to about 1,800 between roughly 02:35 and 02:39 local time on 2026-12-22. Load average passed 500. This research caused it, stopped its own processes, and fixed the script.
- Discarded: a paced run (32 processes, 92 s, 25 s longest wait) and a first set of startup timings. The database was rebuilt and those tests were run again. Integrity after the storm was not checked, because the file was deleted.
- E001, E004 to E007 and E009, and the first run in E002, finished before the bug could fire. The repeats in E002 and all of E008 ran afterwards, while load was still falling. The redb erasure test in E010 ran during the tail of the storm; it does not depend on timing.

## Claim E004

claim_id: E004
Date: 2026-12-22
Status: supports SQLite
Confidence: medium
Source:
- Label: Local test: killed writers
- URL: local, scripts at the end of this file
- Type: benchmark, run by this research
Notes:
- 60 rounds of 8 writers killed with SIGKILL at random moments: 480 kills, 244,893 rows. No acknowledged row lost, no datum without its link, integrity_check ok every time.
- This shows process crashes only. Power loss was not tested.

## Claim E005

claim_id: E005
Date: 2026-12-22
Status: conditional
Confidence: high
Source:
- Label: Local test: erasure in SQLite
- URL: local, scripts at the end of this file
- Type: benchmark, run by this research
Notes:
- A secret was set to NULL and its full-text entry deleted, then the raw files were searched.
- Defaults: the secret stays in the database file and in the -wal file. secure_delete alone: still in the database file until a checkpoint. secure_delete plus wal_checkpoint(TRUNCATE): gone from the text, but its token remains in the FTS5 index.
- secure_delete, FTS5 'secure-delete' and wal_checkpoint(TRUNCATE) together: no trace. FTS5 optimize, VACUUM and TRUNCATE together: no trace.
- With another connection holding a read transaction, TRUNCATE returned busy=1 and the secret stayed in the -wal file. It went after the reader ended and TRUNCATE ran again.

## Claim E006

claim_id: E006
Date: 2026-12-22
Status: conditional
Confidence: high
Source:
- Label: Local test: rules in SQLite SQL
- URL: local, scripts at the end of this file
- Type: benchmark, run by this research
Notes:
- Works: transitive closure through a cycle, then negation over the finished result (one stratum on top of another).
- Fails: mutual recursion ('circular reference'), a rule that uses itself twice ('multiple references to recursive table'), negation through recursion. Mutual recursion works when folded into one query with a tag column.

## Claim E007

claim_id: E007
Date: 2026-12-22
Status: mixed
Confidence: medium
Source:
- Label: Local benchmark: PostgreSQL 18.7 from the embedded-postgres npm package
- URL: local, scripts at the end of this file
- Type: benchmark, run by this research
Notes:
- 1M datums: load 20.6 s, 408 MB. Over loopback from Node, median / p99 ms: single write 0.22/0.34, reverse lookup 0.39/0.95, latest value 5.0/9.6, 1,000-reply walk 4.5/5.5. Default settings, no tuning, so the latest-value figure may improve.
- 1, 4, 16, 32 clients in one Node process: 4,732, 12,776, 14,672, 15,779 transactions/s. Longest wait 7.8 ms. Better tail than SQLite.
- A reader tailing `id > R` missed 11 of 8,000 rows at 16 clients and 3 of 16,000 at 32. Sequence numbers are taken before commit, so rows appear out of order.
- Erasure: the secret stayed in the table file after UPDATE and CHECKPOINT, and in pg_wal after VACUUM. It was gone after VACUUM FULL, pg_switch_wal() and CHECKPOINT.
- initdb 472 ms, start 26 ms. The Linux binaries take 60 MB unpacked. npm lists 115 MB for Windows.

## Claim E008

claim_id: E008
Date: 2026-12-22
Status: weakly supports Rust
Confidence: high
Source:
- Label: Local test: command start time and size
- URL: local, scripts at the end of this file
- Type: benchmark, run by this research
Notes:
- Open the database, read one row, exit. Median of 40: Rust 1.4 ms, node:sqlite 23.4 ms, better-sqlite3 29.1 ms, bare Node 21.0 ms. Through the mise shim, Node took 330 to 354 ms.
- The Rust test binary with SQLite and redb linked in is 3.7 MB. Measured while machine load was still falling.
- better-sqlite3 13.2.0 installed and ran with npm install scripts blocked. Its package is 27.8 MB unpacked.

## Claim E009

claim_id: E009
Date: 2026-12-22
Status: mixed
Confidence: medium
Source:
- Label: Local benchmark: redb 5.0.1
- URL: local, scripts at the end of this file
- Type: benchmark, run by this research
Notes:
- 1M datums in four hand-kept tables. Exclusive mode: load 146,000/s, 285 MB; single durable write 0.084/0.132 ms. MultiWriter mode: 135,000/s, 570 MB; 0.194/0.263 ms.
- MultiWriter with 1, 4, 16, 32 processes writing 500 each: 6,250, 5,037, 2,821, 2,551 transactions/s. Longest wait 0.6, 71, 276, 888 ms. No process failed.
- Reads: latest value 0.006 to 0.007 ms, reverse lookup 0.009 to 0.010 ms, 1,000-reply walk 0.7 to 1.0 ms. Every index and every join was written by hand.

## Claim E010

claim_id: E010
Date: 2026-12-22
Status: conditional
Confidence: medium
Source:
- Label: Local test: erasure in redb 5.0.1
- URL: local, scripts at the end of this file
- Type: benchmark, run by this research
Notes:
- After remove() and commit the bytes were still in the file. They were gone after 200 later commits, once the page was reused. Nothing guarantees when. compact() ran after that point, so its effect alone was not shown.

## Claim E011

claim_id: E011
Date: 2026-12-22
Status: limits every write figure here
Confidence: high
Source:
- Label: wamux issue 169: group commit on a real disk
- URL: https://github.com/LLawli/wamux/issues/169
- Type: issue with measurements, 2026-10-10
Notes:
- NVMe with btrfs on LUKS, measured by the project's author, CPU not stated. Raw write plus fsync: 0.9 ms p50, 9.5 ms p99.
- 100 accounts writing, SQLite: NORMAL 11,396 writes/s (p99 16.8 ms). FULL with one flush each 768/s (p99 158 ms). FULL with group commit 15,015/s (p99 12.6 ms).
- It says of tmpfs that FULL and NORMAL come out the same because fsync is free. That applies to this file's runs too.

## Claim E012

claim_id: E012
Date: 2026-12-22
Status: context
Confidence: low, vendor benchmark
Source:
- Label: redb README benchmark
- URL: https://github.com/cberner/redb
- Type: vendor benchmark, read 2026-12-22
Notes:
- Ryzen 9950X3D, Samsung 9100 PRO, measured by redb's author. Durable single writes/s: redb 1,110, lmdb 620, fjall 414, rocksdb 408, sqlite 142. Random reads/s: lmdb 1.59M, redb 1.18M, rocksdb 423K, sqlite 370K, fjall 360K.

## Claim E013

claim_id: E013
Date: 2026-12-22
Status: supports SQLite with a version floor
Confidence: high
Source:
- Label: SQLite WAL documentation
- URL: https://www.sqlite.org/wal.html
- Type: official docs
Notes:
- "there can only be one writer at a time." "WAL does not work over a network filesystem."
- The WAL-reset bug is "likely present in all version of SQLite from 3.7.0 (2010-07-21) through 3.51.2 (2026-01-09)", fixed in 3.51.3, with backports 3.44.6 and 3.50.7. It needs two connections that write or checkpoint at the same instant, and it corrupts the file.

## Claim E014

claim_id: E014
Date: 2026-12-22
Status: weakens SQLite, bounded by version
Confidence: high
Source:
- Label: Tailscale: the WAL-reset bug
- URL: https://tailscale.com/blog/sqlite-wal-reset-bug
- Type: postmortem, 2026-08-12
Notes:
- "19 separate instances of database corruption over six months", in a single Go process with aggressive manual checkpoints. Four months without an incident after the fix was confirmed.
- So one owning process does not by itself avoid the bug. The version does.

## Claim E015

claim_id: E015
Date: 2026-12-22
Status: weakens SQLite
Confidence: medium, user reports
Source:
- Label: Agent tools with corrupted SQLite files
- URL: https://github.com/NousResearch/hermes-agent/issues/90950
- Type: issue threads
Notes:
- hermes-agent 90950: corruption recurred on SQLite 3.53.1, which has the fix. Maintainers traced a cause to their own restore code, which replaced the file and its -wal under live writers. Closed.
- hermes-agent 98077 (https://github.com/NousResearch/hermes-agent/issues/98077): corruption with 3.50.4 on WSL2's own disk, and further reports on 3.53.1, including native Linux ext4. No single cause was proven.
- openclaw 143556 (https://github.com/openclaw/openclaw/issues/143556): index-only corruption through node:sqlite on macOS, one gateway with five subagents. Open, cause unknown.
- claude-mem 3179 (https://github.com/thedotmack/claude-mem/issues/3179): repeated corruption under concurrent sessions on ext4 with bun:sqlite. Closed.
- oh-my-pi 21953 (https://github.com/can1357/oh-my-pi/issues/21953): one session held the write lock across an await that never settled, so every new process failed to start. Fixed.

## Claim E016

claim_id: E016
Date: 2026-12-22
Status: limits SQLite on Windows with WSL
Confidence: medium, user reports
Source:
- Label: SQLite shared between Windows and WSL2
- URL: https://github.com/kirodotdev/KiroCrew/issues/56285
- Type: issue threads
Notes:
- Windows and WSL2 processes on one file under /mnt/c: every later WSL write failed with a disk I/O error in all three runs, and the file was corrupted in one of two timings (2026-12-20).
- beads 920 (https://github.com/gastownhall/beads/issues/920): turning on WAL under /mnt/c fails with 'locking protocol'.
- Not reproduced here. Doing so meant writing outside the allowed test directory.

## Claim E017

claim_id: E017
Date: 2026-12-22
Status: constrains use
Confidence: high
Source:
- Label: How to corrupt an SQLite database
- URL: https://www.sqlite.org/howtocorrupt.html
- Type: official docs
Notes:
- Opening and closing the database file outside SQLite drops the process's locks. Two copies of SQLite in one process can do the same. Replacing the file, or copying it without its journal, can corrupt it. VACUUM INTO and the backup API are the safe ways to copy.

## Claim E018

claim_id: E018
Date: 2026-12-22
Status: supports SQLite erasure
Confidence: high
Source:
- Label: SQLite pragma and FTS5 documentation
- URL: https://www.sqlite.org/pragma.html
- Type: official docs
Notes:
- secure_delete overwrites deleted content with zeros, but only in ordinary tables; FTS5 shadow tables may keep traces.
- FTS5 (https://www.sqlite.org/fts5.html) has its own 'secure-delete' option and a trigram tokenizer. Without the option, deleted rows can be rebuilt from the index.
- data_version changes when another connection, in any process, commits. A reader can poll it.

## Claim E019

claim_id: E019
Date: 2026-12-22
Status: limits rules in SQLite
Confidence: high
Source:
- Label: SQLite WITH documentation
- URL: https://www.sqlite.org/lang_with.html
- Type: official docs
Notes:
- The recursive table "must appear exactly once in the FROM clause" and not in a subquery. No aggregates or window functions in the recursive part. UNION stops cycles.

## Claim E020

claim_id: E020
Date: 2026-12-22
Status: weakens node:sqlite
Confidence: high
Source:
- Label: Node.js sqlite documentation and source
- URL: https://nodejs.org/docs/latest/api/sqlite.html
- Type: official docs
Notes:
- Node 26.15.1 docs: "Stability: 1.2 - Release candidate." The main branch marks it stable from v27.0.0-alpha.0.2.0 (2026-11-26). All calls are synchronous.
- SQLite's version follows the user's Node. Third-party threads put 24.11.0 to 24.14.1 on versions with the WAL-reset bug, fixed in 24.15.0 (https://github.com/nodejs/node/pull/62256, https://github.com/bastani-inc/atomic/pull/6579). Checked here: Node 24.24.0 has 3.54.1, Node 26.13.0 has 3.54.0.

## Claim E021

claim_id: E021
Date: 2026-12-22
Status: context
Confidence: medium
Source:
- Label: better-sqlite3 issue 1522
- URL: https://github.com/WiseLibs/better-sqlite3/issues/1522
- Type: benchmark by a user, 2026-09-15
Notes:
- Ryzen 7 7800X3D, Node 26.8.2. 100-row reads/s: better-sqlite3 36,904, node:sqlite 23,015. Single inserts: 20,368 against 20,695.

## Claim E022

claim_id: E022
Date: 2026-12-22
Status: weakens a TypeScript single binary
Confidence: high
Source:
- Label: Node.js single executable applications
- URL: https://nodejs.org/api/single-executable-applications.html
- Type: official docs
Notes:
- "Stability: 1.1 - Active development". A native addon must be written to a temporary file before loading. macOS x64 is not supported in tests, and Alpine is excluded.

## Claim E023

claim_id: E023
Date: 2026-12-22
Status: screens out Turso for now
Confidence: high
Source:
- Label: Turso Database
- URL: https://github.com/tursodatabase/turso
- Type: official docs and issues
Notes:
- 0.8.4 stable, 0.9.0-pre.10 newest. The README says it has not reached 1.0. Multi-process WAL is listed as experimental.
- Issue 11383 (https://github.com/tursodatabase/turso/issues/11383), open: with that feature, 200 writers lost up to 224 of 4,000 commits that had returned Ok, and indexes were corrupted. 20 and 50 writers were clean.
- Issue 12302 (https://github.com/tursodatabase/turso/issues/12302), open: a stock sqlite3 client can delete the live WAL. COMPAT.md: secure_delete and FTS5 not supported, in-place VACUUM experimental.

## Claim E024

claim_id: E024
Date: 2026-12-22
Status: supports redb as the key-value fallback
Confidence: high
Source:
- Label: redb changelog and ConcurrencyMode documentation
- URL: https://docs.rs/redb/latest/redb/enum.ConcurrencyMode.html
- Type: official docs
Notes:
- 4.5.0 (2026-11-05) made multi-process modes a normal feature on Linux, Apple platforms and Windows. MultiWriter allows one write transaction at a time.
- 4.6.0 and 5.0.0 fixed several MultiWriter bugs. The unreleased 5.0.2 notes fix writes that "could silently overwrite neighboring entries" when a fixed-width type encodes to the wrong length.
- This corrects dna-as-system F10, which looked at redb only for a Node binding.

## Claim E025

claim_id: E025
Date: 2026-12-22
Status: screens out
Confidence: high
Source:
- Label: fjall README
- URL: https://github.com/fjall-rs/fjall
- Type: official docs
Notes:
- "A single database may **not** be loaded in parallel from separate *processes*."

## Claim E026

claim_id: E026
Date: 2026-12-22
Status: supports LMDB with limits
Confidence: medium
Source:
- Label: LMDB header and lmdb-js README
- URL: https://github.com/kriszyp/lmdb-js
- Type: official docs
Notes:
- lmdb-js supports many processes and threads. LMDB's header (https://github.com/LMDB/lmdb) says not to use it on remote filesystems, and that long read transactions and stale readers make the file grow. OpenLDAP Public License; lmdb-js and heed are MIT. Not run here.

## Claim E027

claim_id: E027
Date: 2026-12-22
Status: screens out DuckDB in-process
Confidence: high
Source:
- Label: DuckDB 2.0 concurrency
- URL: https://duckdb.org/docs/2.0/connect/concurrency.html
- Type: official docs
Notes:
- In-process, one process writes. Writing from several processes goes through its Quack protocol, "which turns DuckDB into a client-server database".

## Claim E028

claim_id: E028
Date: 2026-12-22
Status: screens out PGlite
Confidence: high
Source:
- Label: PGlite socket documentation
- URL: https://pglite.dev/docs/pglite-socket
- Type: official docs
Notes:
- "Multiple concurrent connections are supported through a multiplexer over the single conn, therefore not all cases might be covered." It is Postgres in one process, so several processes need a server in front.

## Claim E029

claim_id: E029
Date: 2026-12-22
Status: screens out Datalevin, narrowly
Confidence: high
Source:
- Label: Datalevin README and Node bindings
- URL: https://github.com/datalevin/datalevin
- Type: official docs
Notes:
- The closest higher-level fit: Datalog with recursive rules, full text, LMDB storage, a server mode. Version 1.2.13, 2026-12-16, EPL-2.0.
- The Node binding needs Java 21 or later. It keeps no history of its own; the README contrasts itself with Datomic there. One author has most commits (3,859 against 399 for the next).
- Open issues 400, 402 and 403 (December 2026) report wrong query answers in 1.2.x, including in `not`.

## Claim E030

claim_id: E030
Date: 2026-12-22
Status: screens out Datomic Local
Confidence: high
Source:
- Label: Datomic Local
- URL: https://docs.datomic.com/datomic-local.html
- Type: official docs
Notes:
- "best suited for small, single-process applications". Apache licensed. Needs a JVM.

## Claim E031

claim_id: E031
Date: 2026-12-22
Status: screens out XTDB 2
Confidence: medium
Source:
- Label: XTDB installation
- URL: https://docs.xtdb.com/intro/installation-via-docker.html
- Type: official docs
Notes:
- Documented as a server started from a Docker image. Version 2.2.1, 2026-11-26, MPL-2.0. That it needs a JVM is from general knowledge, not this page. See also dna-pure-store F5 for its erase.

## Claim E032

claim_id: E032
Date: 2026-12-22
Status: screens out SurrealDB
Confidence: high
Source:
- Label: SurrealDB licence
- URL: https://github.com/surrealdb/surrealdb/blob/main/LICENSE
- Type: licence text
Notes:
- Business Source License 1.1, "not an Open Source license", until 2030-01-01. The file on main names SurrealDB 3.0, while releases are at 4.x.

## Claim E033

claim_id: E033
Date: 2026-12-22
Status: screens out Oxigraph
Confidence: high
Source:
- Label: Oxigraph Store documentation
- URL: https://docs.rs/oxigraph/latest/oxigraph/store/struct.Store.html
- Type: official docs
Notes:
- "Opening as read-only while having an other process writing the database is undefined behavior."

## Claim E034

claim_id: E034
Date: 2026-12-22
Status: screens out Kuzu and its forks
Confidence: high
Source:
- Label: LadybugDB concurrency
- URL: https://docs.ladybugdb.com/concurrency/
- Type: official docs
Notes:
- Kuzu was archived on 2025-10-10. LadybugDB is the active fork (0.24.0, 2026-12-20, MIT). It forbids a READ_WRITE database object beside any other object on the same file. The Vela fork had no commits in 90 days.

## Claim E035

claim_id: E035
Date: 2026-12-22
Status: screens out CozoDB
Confidence: high
Source:
- Label: CozoDB repository
- URL: https://github.com/cozodb/cozo
- Type: repository data
Notes:
- Last release 0.7.6, 2023-12-11. Last push 2024-12-04.

## Claim E036

claim_id: E036
Date: 2026-12-22
Status: screens out TerminusDB
Confidence: medium
Source:
- Label: TerminusDB README
- URL: https://github.com/terminusdb/terminusdb
- Type: official docs
Notes:
- Installed through Docker Compose, on Windows too. Active: 12.1.0-rc9, 2026-12-15.

## Claim E037

claim_id: E037
Date: 2026-12-22
Status: supporting data
Confidence: high
Source:
- Label: Release and licence survey
- URL: https://api.github.com, https://crates.io, https://registry.npmjs.org
- Type: registry data, 2026-12-22
Notes:
- rusqlite 0.44.0 (2026-12-10, MIT, 100 or more commits in 90 days). better-sqlite3 13.2.0 (2026-11-14, MIT, 11 commits). redb 5.0.1 (2026-12-02, MIT or Apache-2.0). lmdb-js 3.5.12 (2026-12-02). heed 0.23.1. rocksdb crate 0.25.0 (2026-08-16). DataScript 1.8.1 (2026-08-15, EPL-1.0). libSQL server last released 2025-02-14. SQLite 3.55.0 (2026-12-07), public domain.
- embedded-postgres versions are all tagged beta (19.0.0-beta.20). Datalog in Rust: ascent 0.8.1 (2026-08-29, MIT) compiles rules at build time.

## Claim E038

claim_id: E038
Date: 2026-12-22
Status: screens out RocksDB
Confidence: high
Source:
- Label: RocksDB FAQ
- URL: https://github.com/facebook/rocksdb/wiki/RocksDB-FAQ
- Type: official docs
Notes:
- One process may open a database read-write. Others may open it read-only or as secondaries.

## Claim E039

claim_id: E039
Date: 2026-12-22
Status: screens out DataScript
Confidence: medium
Source:
- Label: DataScript README
- URL: https://github.com/tonsky/datascript
- Type: official docs
Notes:
- An in-memory Datalog database held by one process. No commits in the 90 days before 2026-12-22.

## Test setup

- AMD Ryzen 9 5900XT, 16 cores, 32 threads. 31 GB of memory visible to WSL2.
- Ubuntu 26.04.1 on WSL2, kernel 6.18.58.1-microsoft-standard-WSL2.
- **Storage was tmpfs, which is memory.** The allowed test directory is on it. Flushes to disk cost nothing there, so no figure here shows durable write speed. The machine was shared with other work.
- Node 26.13.0, rustc 1.98.1, npm packages better-sqlite3 13.2.0, embedded-postgres 18.7.0-beta.19, pg.
- SQLite settings: WAL, 256 MB cache, busy_timeout 60000, page size 4096. FULL in the process tests. The Rust runs also used a 256 MB cache for redb.
- Data: 10% entities, about 63% field values, 18% messages, 9% three-way relations. The Rust generator follows the same shape with other random numbers.
- Queries reuse a warm connection. Bulk load ran 10,000 datums per transaction.

## Commands

```sh
npm i better-sqlite3@13.2.0 embedded-postgres@18.7.0-beta.19 pg   # package.json needs "type": "module"
(cd node_modules/@embedded-postgres/linux-x64 && node scripts/hydrate-symlinks.js)
D=../../data; mkdir -p $D/er
node bench.mjs node 1000000 $D/node.db; node bench.mjs bs3 1000000 $D/bs3.db; node bench.mjs node 10000000 $D/big.db
for p in 1 4 16 32; do CHK=1 node mp.mjs node $D/node.db $p 500 FULL; done
node paced.mjs $D/node.db 8 25 10; node paced.mjs $D/node.db 32 10 10; node paced.mjs $D/node.db 32 30 10
node kill.mjs; node erase.mjs; node rules.mjs; node pg.mjs 1000000
cd ../rs && cargo build --release && S=target/release/sf
$S sqlite 1000000 $D/r.db; $S redb 1000000 $D/r.redb excl; rm $D/r.redb; $S redb 1000000 $D/r.redb multi
for p in 1 4 16 32; do $S mp $D/r.redb $p 500; done; $S rerase $D/e.redb; python3 -I ../t.py
```

The paced script below is the fixed one. See E003.

## Scripts

### js/common.mjs

```js
// deterministic generator shared by every engine
export const ROLE={of:1,field:2,in:3,replyTo:4,from:5,to:6,because:7}, F0=11, NF=5, FIRST=21;
export function rng(a){return()=>{a|=0;a=a+0x6D2B79F5|0;let t=Math.imul(a^a>>>15,1|a);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296}}
const W='store query agent thread token schema index reader writer project release secret review change field datum relation message source branch commit merge parser worker cache stamp alias author world time'.split(' ');
export const text=r=>{let s='';for(let i=0;i<12;i++)s+=(i?' ':'')+W[r()*W.length|0];return s+' n'+(r()*1e6|0)};
export const entities=N=>Math.floor(N*0.1);
export function uid(i,r){const b=Buffer.allocUnsafe(16);b.writeUIntBE(1766300000000+i,0,6);for(let k=6;k<16;k++)b[k]=r()*256;return b}
// datum i -> {kind,author,at,world,value,links:[[role,dst]]}
export function gen(i,N,r){
  const E=entities(N),e=()=>FIRST+(r()*E|0);
  const d={id:i,uid:uid(i,r),kind:0,author:1+(r()*30|0),at:1.7663e12+i*10-(r()*5000|0),world:1.7663e12+i*10-(r()*1e8|0),value:null,links:[]};
  if(i<FIRST){d.kind=9;d.value='meta'+i;return d}
  if(i<FIRST+E){d.kind=1;return d}
  const k=i%10;
  if(k<7){d.kind=2;d.value='v'+(r()*1e6|0);d.links=[[1,e()],[2,F0+(r()*NF|0)]]}
  else if(k<9){d.kind=3;d.value=text(r);d.links=[[3,FIRST+(r()*Math.max(1,E/20)|0)]];if(i>FIRST+E+10)d.links.push([4,i-10])}
  else{d.kind=4;d.links=[[5,e()],[6,e()],[7,e()]]}
  return d}
export const pct=a=>{a.sort((x,y)=>x-y);const q=p=>+a[Math.min(a.length-1,a.length*p|0)].toFixed(3);return{p50:q(.5),p99:q(.99),max:+a[a.length-1].toFixed(3),mean:+(a.reduce((x,y)=>x+y,0)/a.length).toFixed(3)}};
export const now=()=>performance.now();
```

### js/sqlite.mjs

```js
import {createRequire} from 'node:module';const require=createRequire(import.meta.url);
export function open(driver,file,sync='NORMAL'){
  let db;if(driver==='node'){const{DatabaseSync}=require('node:sqlite');db=new DatabaseSync(file)}else{db=new(require('better-sqlite3'))(file)}
  db.exec(`PRAGMA busy_timeout=60000;PRAGMA journal_mode=WAL;PRAGMA synchronous=${sync};PRAGMA cache_size=-262144;PRAGMA temp_store=MEMORY`);return db}
export const SCHEMA=`
CREATE TABLE datum(id INTEGER PRIMARY KEY, uid BLOB NOT NULL UNIQUE, kind INT, author INT, at INT, world INT, value TEXT);
CREATE TABLE link(src INT, role INT, pos INT, dst INT, PRIMARY KEY(src,role,pos)) WITHOUT ROWID;
CREATE INDEX link_rev ON link(dst,role,src);`;
export const Q={
 rev:`SELECT l.role,d.id,d.value FROM link l JOIN datum d ON d.id=l.src WHERE l.dst=?`,
 revRole:`SELECT d.id,d.value FROM link l JOIN datum d ON d.id=l.src WHERE l.dst=? AND l.role=1`,
 latest:`SELECT d.id,d.value FROM link l JOIN link f ON f.src=l.src AND f.role=2 AND f.dst=? JOIN datum d ON d.id=l.src WHERE l.dst=? AND l.role=1 ORDER BY l.src DESC LIMIT 1`,
 asof:`SELECT d.id,d.value FROM link l JOIN link f ON f.src=l.src AND f.role=2 AND f.dst=? JOIN datum d ON d.id=l.src WHERE l.dst=? AND l.role=1 AND d.at<=? AND d.world<=? ORDER BY d.world DESC,d.id DESC LIMIT 1`,
 state:`SELECT f.dst,d.value,max(d.id) FROM link l JOIN link f ON f.src=l.src AND f.role=2 JOIN datum d ON d.id=l.src WHERE l.dst=? AND l.role=1 GROUP BY f.dst`,
 chain:`WITH RECURSIVE c(id,n) AS (SELECT ?,0 UNION ALL SELECT l.dst,n+1 FROM c JOIN link l ON l.src=c.id AND l.role=4 WHERE n<1000) SELECT count(*) n,sum(length(d.value)) s FROM c JOIN datum d USING(id)`,
 thread:`SELECT d.id,d.author,d.value FROM link l JOIN datum d ON d.id=l.src WHERE l.dst=? AND l.role=3`,
 feed:`SELECT id,kind,value FROM datum WHERE id>? ORDER BY id LIMIT 1000`};
```

### js/bench.mjs

```js
import {gen,rng,pct,now,entities,FIRST,F0,NF,text} from './common.mjs';import {open,SCHEMA,Q} from './sqlite.mjs';import fs from 'node:fs';
const [,,driver,Ns,file]=process.argv,N=+Ns;for(const s of['','-wal','-shm'])fs.rmSync(file+s,{force:true});
const out={driver,N,node:process.version};let db=open(driver,file);out.sqlite=db.prepare('select sqlite_version() v').get().v;db.exec(SCHEMA);
let d1=db.prepare('INSERT INTO datum VALUES(?,?,?,?,?,?,?)'),l1=db.prepare('INSERT INTO link VALUES(?,?,?,?)');
const put=d=>{d1.run(d.id,d.uid,d.kind,d.author,d.at,d.world,d.value);const p={};for(const[r,t]of d.links){l1.run(d.id,r,p[r]=(p[r]??-1)+1,t)}};
let r=rng(1),t=now();for(let i=1;i<=N;){db.exec('BEGIN IMMEDIATE');for(const e=Math.min(N,i+9999);i<=e;i++)put(gen(i,N,r));db.exec('COMMIT')}
out.load_s=+((now()-t)/1000).toFixed(1);out.load_per_s=Math.round(N/(now()-t)*1000);
db.exec('PRAGMA wal_checkpoint(TRUNCATE)');out.size_MB=Math.round(fs.statSync(file).size/1e6);out.links=db.prepare('select count(*) c from link').get().c;
let id=N;const E=entities(N);const fv=(ent)=>{id++;return{id,uid:gen(id,N,r).uid,kind:2,author:1,at:1.7663e12+id*10,world:1.7663e12+id*10,value:'w'+id,links:[[1,ent??FIRST+(r()*E|0)],[2,F0+(r()*NF|0)]]}};
for(const sync of['NORMAL','FULL']){db.exec('PRAGMA synchronous='+sync);let a=[];for(let k=0;k<3000;k++){t=now();db.exec('BEGIN IMMEDIATE');put(fv());db.exec('COMMIT');a.push(now()-t)}out['single_ms_'+sync]=pct(a);
a=[];for(let k=0;k<200;k++){t=now();db.exec('BEGIN IMMEDIATE');for(let j=0;j<100;j++)put(fv());db.exec('COMMIT');a.push(now()-t)}out['batch100_ms_'+sync]=pct(a)}
const hot=FIRST+3;db.exec('BEGIN');for(let k=0;k<10000;k++)put(fv(hot));db.exec('COMMIT');
const q=(name,sql,args,n=2000)=>{const s=db.prepare(sql);let a=[],rows=0;for(let k=0;k<n;k++){const x=args();t=now();const o=s.all(...x);a.push(now()-t);rows+=o.length}out[name]={...pct(a),rows:+(rows/n).toFixed(1)}};
const e=()=>FIRST+10+(r()*(E-10)|0);
q('reverse_all',Q.rev,()=>[e()]);q('reverse_role',Q.revRole,()=>[e()]);q('latest',Q.latest,()=>[F0+(r()*NF|0),e()]);q('state',Q.state,()=>[e()]);q('asof_both',Q.asof,()=>[F0+(r()*NF|0),e(),1.7663e12+r()*N*10,1.7663e12+r()*N*10]);
q('hot10k_latest',Q.latest,()=>[F0+(r()*NF|0),hot],200);q('hot10k_state',Q.state,()=>[hot],50);q('thread',Q.thread,()=>[FIRST+(r()*Math.max(1,E/20)|0)],500);
const msg=()=>{let i=Math.floor(N*0.2+r()*N*0.79);return i-i%10+7};q('recursive1000',Q.chain,()=>[msg()],200);q('feed1000',Q.feed,()=>[r()*N|0],500);
t=now();db.exec(`CREATE VIRTUAL TABLE fts USING fts5(value,content='datum',content_rowid='id');INSERT INTO fts(rowid,value) SELECT id,value FROM datum WHERE kind=3`);out.fts_build_s=+((now()-t)/1000).toFixed(1);
q('fts_rare_term',`SELECT rowid FROM fts WHERE fts MATCH ? LIMIT 20`,()=>['n'+(r()*1e6|0)],500);
q('fts_2common_ranked20',`SELECT rowid FROM fts WHERE fts MATCH ? ORDER BY rank LIMIT 20`,()=>['secret AND merge'],10);
db.exec('PRAGMA wal_checkpoint(TRUNCATE)');out.size_with_fts_MB=Math.round(fs.statSync(file).size/1e6);out.rss_MB=Math.round(process.memoryUsage().rss/1e6);console.log(JSON.stringify(out));db.close();
```

### js/mp.mjs

```js
// many processes, one file. node mp.mjs driver file procs txns sync
import {open} from './sqlite.mjs';import {spawn} from 'node:child_process';import {pct,now,FIRST,F0,NF} from './common.mjs';import {randomBytes} from 'node:crypto';
const [,,driver,file,P,T,sync,child]=process.argv;
const db=open(driver,file,sync);
if(child){const d1=db.prepare('INSERT INTO datum(uid,kind,author,at,world,value) VALUES(?,2,?,?,?,?)'),l1=db.prepare('INSERT INTO link VALUES(?,?,0,?)');let a=[],err=0;
 while(Date.now()<+child);
 for(let k=0;k<+T;k++){const t=now();try{db.exec('BEGIN IMMEDIATE');const id=Number(d1.run(randomBytes(16),process.pid,Date.now(),Date.now(),'p'+k).lastInsertRowid);l1.run(id,1,FIRST+(Math.random()*1000|0));l1.run(id,2,F0+(k%NF));db.exec('COMMIT')}catch(e){err++;try{db.exec('ROLLBACK')}catch{}}a.push(now()-t)}
 process.send({a,err});db.close();process.exit(0)}
const R=db.prepare('select max(id) m,count(*) c from datum').get(),start=Date.now()+1500;let all=[],err=0,last=0;
// tail the feed while writers run
let rev=R.m,seen=0,gaps=0;const f=db.prepare('SELECT id FROM datum WHERE id>? ORDER BY id LIMIT 1000');const tail=()=>{for(const x of f.all(rev)){if(x.id!==rev+1)gaps++;rev=x.id;seen++}};const iv=setInterval(tail,5);
await Promise.all(Array.from({length:+P},()=>new Promise((ok,no)=>{const c=spawn(process.execPath,['mp.mjs',driver,file,P,T,sync,start],{stdio:['ignore','inherit','inherit','ipc'],serialization:'advanced'});c.on('message',m=>{all.push(...m.a);err+=m.err;last=Date.now()});c.on('exit',x=>x?no(x):ok())})));
clearInterval(iv);for(let i=0;i<1000;i++)tail();const n=P*T;
console.log(JSON.stringify({driver,P:+P,T:+T,sync,txn_per_s:Math.round(n/(last-start)*1000),lat_ms:pct(all),err,rows:db.prepare('select count(*) c from datum').get().c-R.c,feed_seen:seen,feed_gaps:gaps,integrity:process.env.CHK?Object.values(db.prepare('pragma quick_check').get())[0]:undefined}));
```

### js/paced.mjs

```js
// P processes, each writing at a steady rate; total rate = P*rate. Mimics agents.
import {open} from './sqlite.mjs';import {spawn} from 'node:child_process';import {pct,now} from './common.mjs';import {randomBytes} from 'node:crypto';
const [,,f,P,rate,secs,ch]=process.argv;if(ch){const db=open('node',f,'FULL');const a=db.prepare('INSERT INTO datum(uid,kind,at,value) VALUES(?,2,?,?)'),l=db.prepare('INSERT INTO link VALUES(?,?,0,?)');let r=[];const n=rate*secs;for(let k=0;k<n;k++){await new Promise(o=>setTimeout(o,-Math.log(1-Math.random())*1000/rate));const t=now();db.exec('BEGIN IMMEDIATE');const i=a.run(randomBytes(16),Date.now(),'x').lastInsertRowid;l.run(i,1,40+(k%900));l.run(i,2,11);db.exec('COMMIT');r.push(now()-t)}db.close();await new Promise(o=>process.send(r,o));process.exit(0)}
let all=[];const t=now();await Promise.all(Array.from({length:+P},()=>new Promise(o=>{const c=spawn(process.execPath,['paced.mjs',f,P,rate,secs,'c'],{stdio:['ignore','inherit','inherit','ipc']});c.on('message',m=>all.push(...m));c.on('exit',o)})));console.log(JSON.stringify({P:+P,per_proc_rate:+rate,writes:all.length,secs:+((now()-t)/1000).toFixed(1),lat_ms:pct(all)}));
```

### js/kill.mjs

```js
// 60 rounds: 8 writers, SIGKILL them at random moments, reopen, check.
import {spawn} from 'node:child_process';import {open,SCHEMA} from './sqlite.mjs';import fs from 'node:fs';import {randomBytes} from 'node:crypto';
const f='../../data/kill.db';if(process.argv[2]){const db=open('node',f,'FULL');const a=db.prepare('INSERT INTO datum(uid,kind) VALUES(?,2)'),l=db.prepare('INSERT INTO link VALUES(?,1,0,30)');for(;;){db.exec('BEGIN IMMEDIATE');const i=a.run(randomBytes(16)).lastInsertRowid;l.run(i);db.exec('COMMIT');fs.writeSync(1,i+'\n')}}
for(const s of['','-wal','-shm'])fs.rmSync(f+s,{force:true});const db=open('node',f);db.exec(SCHEMA);let bad=0,lost=0,acked=0;
for(let r=0;r<60;r++){let ack=[];const c=Array.from({length:8},()=>{const p=spawn(process.execPath,['kill.mjs','w']);p.stdout.on('data',b=>ack.push(b.toString()));return p});await new Promise(o=>setTimeout(o,250+Math.random()*250));await Promise.all(c.map(p=>new Promise(o=>{p.on('close',o);p.kill('SIGKILL')})));
 const mx=Math.max(0,...ack.join('').split('\n').filter(Boolean).map(Number).filter(x=>x<1e9));const m=db.prepare('select max(id) m,count(*) c,(select count(*) from link) l from datum').get();if(m.m<mx||m.c!==m.l||m.c!==m.m)lost++;if(db.prepare('pragma integrity_check').get().integrity_check!=='ok')bad++;acked=m.c}
console.log(JSON.stringify({rounds:60,kills:480,rows:acked,rounds_with_loss_or_tear:lost,rounds_corrupt:bad}));
```

### js/erase.mjs

```js
import fs from 'node:fs';import {DatabaseSync} from 'node:sqlite';const D='../../data/er';
const S='SECRETZQXJ7731TOKEN',has=(f,b=S)=>fs.existsSync(f)&&fs.readFileSync(f).includes(b);
const where=(f)=>Object.fromEntries(['','-wal'].map(s=>[s||'db',has(f+s)]).concat([['fts_term_anywhere',['','-wal'].some(s=>fs.existsSync(f+s)&&fs.readFileSync(f+s).toString('latin1').toLowerCase().includes('zqxj7731'))]]));
for(const [name,sd,fsd,ck,vac] of [['default',0,0,0,0],['default+truncate',0,0,1,0],['secure_delete',1,0,0,0],['secure_delete+truncate',1,0,1,0],['secure_delete+fts secure-delete+truncate',1,1,1,0],['no secure_delete, fts optimize+VACUUM+truncate',0,0,1,1]]){
 fs.mkdirSync(D,{recursive:true});const f=D+'/e.db';for(const s of['','-wal','-shm'])fs.rmSync(f+s,{force:true});const db=new DatabaseSync(f);
 db.exec(`PRAGMA journal_mode=WAL;PRAGMA secure_delete=${sd};CREATE TABLE d(id INTEGER PRIMARY KEY,v TEXT);CREATE VIRTUAL TABLE fts USING fts5(v,content='d',content_rowid='id');`);if(fsd)db.exec(`INSERT INTO fts(fts,rank) VALUES('secure-delete',1)`);
 const i=db.prepare('INSERT INTO d VALUES(?,?)'),j=db.prepare('INSERT INTO fts(rowid,v) VALUES(?,?)');
 for(let k=1;k<=5000;k++){const v=k===2500?'my key is '+S+' ok':k===2501?'big '+(S+' ').repeat(2000):'note number '+k+' about stores';i.run(k,v);j.run(k,v)}
 const before=where(f);db.exec('BEGIN');for(const k of[2500,2501]){const v=db.prepare('SELECT v FROM d WHERE id=?').get(k).v;db.prepare(`INSERT INTO fts(fts,rowid,v) VALUES('delete',?,?)`).run(k,v);db.prepare('UPDATE d SET v=NULL WHERE id=?').run(k)}db.exec('COMMIT');
 if(vac)db.exec(`INSERT INTO fts(fts) VALUES('optimize');VACUUM`);let c;if(ck)c=db.prepare('PRAGMA wal_checkpoint(TRUNCATE)').get();
 console.log(name,JSON.stringify({before,after:where(f),ck:c?.busy}));
 if(name.startsWith('secure_delete+fts')){ // open reader blocks the truncate
  const v='again '+S;i.run(9001,v);const r=new DatabaseSync(f);r.exec('BEGIN');r.prepare('SELECT count(*) FROM d').get();db.prepare('UPDATE d SET v=NULL WHERE id=9001').run();db.exec('PRAGMA busy_timeout=200');const a=db.prepare('PRAGMA wal_checkpoint(TRUNCATE)').get();console.log('  with a reader open: busy='+a.busy,JSON.stringify(where(f)));r.exec('COMMIT');r.close();db.prepare('PRAGMA wal_checkpoint(TRUNCATE)').get();console.log('  after reader ends',JSON.stringify(where(f)))}
 db.close()}
```

### js/rules.mjs

```js
import {DatabaseSync} from 'node:sqlite';const db=new DatabaseSync(':memory:');const t=(n,s)=>{try{console.log(n,JSON.stringify(db.prepare(s).all()))}catch(e){console.log(n,'ERROR',e.message)}};
db.exec(`CREATE TABLE dep(a,b);CREATE TABLE open(x);INSERT INTO dep VALUES(1,2),(2,3),(3,1),(4,5),(6,7);INSERT INTO open VALUES(1),(2),(3),(4),(6),(7)`);
t('stratified: ready = open and not transitively blocked by an open task',`WITH RECURSIVE r(a,b) AS (SELECT a,b FROM dep UNION SELECT r.a,d.b FROM r JOIN dep d ON d.a=r.b) SELECT x FROM open o WHERE NOT EXISTS(SELECT 1 FROM r JOIN open p ON p.x=r.b WHERE r.a=o.x)`);
t('mutual recursion',`WITH RECURSIVE e(x) AS (SELECT 1 UNION SELECT b FROM o JOIN dep ON a=x), o(x) AS (SELECT b FROM e JOIN dep ON a=x) SELECT * FROM e`);
t('mutual recursion folded with a tag column',`WITH RECURSIVE m(p,x) AS (SELECT 'e',1 UNION SELECT CASE p WHEN 'e' THEN 'o' ELSE 'e' END,b FROM m JOIN dep ON a=x) SELECT * FROM m`);
t('non-linear recursion',`WITH RECURSIVE r(a,b) AS (SELECT a,b FROM dep UNION SELECT x.a,y.b FROM r x JOIN r y ON y.a=x.b) SELECT count(*) FROM r`);
t('negation through recursion',`WITH RECURSIVE r(a) AS (SELECT 1 UNION SELECT b FROM dep JOIN r ON r.a=dep.a WHERE b NOT IN (SELECT a FROM r)) SELECT * FROM r`);
```

### js/pg.mjs

```js
import EP from 'embedded-postgres';import pg from 'pg';import {gen,rng,pct,now,entities,FIRST,F0,NF} from './common.mjs';import fs from 'node:fs';import {execSync} from 'node:child_process';
const N=+process.argv[2],dir=fs.realpathSync('../../data')+'/pg';fs.rmSync(dir,{recursive:true,force:true});const e=new EP({databaseDir:dir,user:'t',password:'t',port:55439,persistent:true,onLog(){},onError(x){if(process.env.V)console.error(x)}});
let t=now();await e.initialise();console.log('initdb_ms',Math.round(now()-t));t=now();await e.start();console.log('start_ms',Math.round(now()-t));
const cl=async()=>{const c=new pg.Client({host:'127.0.0.1',port:55439,user:'t',password:'t',database:'postgres'});await c.connect();return c};const c=await cl();const v=(await c.query('show server_version')).rows[0].server_version;
await c.query(`CREATE TABLE datum(id bigserial PRIMARY KEY,uid uuid NOT NULL UNIQUE,kind int,author int,at bigint,world bigint,value text);CREATE TABLE link(src bigint,role int,pos int,dst bigint,PRIMARY KEY(src,role,pos));CREATE INDEX link_rev ON link(dst,role,src)`);
let r=rng(1);t=now();for(let i=1;i<=N;){const a=[[],[],[],[],[],[],[]],l=[[],[],[]];for(const e=Math.min(N,i+9999);i<=e;i++){const d=gen(i,N,r);[d.id,d.uid.toString('hex'),d.kind,d.author,d.at,Math.round(d.world),d.value].forEach((x,k)=>a[k].push(x));for(const[ro,ds]of d.links){l[0].push(d.id);l[1].push(ro);l[2].push(ds)}}
await c.query('INSERT INTO datum SELECT * FROM unnest($1::bigint[],$2::uuid[],$3::int[],$4::int[],$5::bigint[],$6::bigint[],$7::text[])',a);await c.query('INSERT INTO link SELECT a,b,0,c FROM unnest($1::bigint[],$2::int[],$3::bigint[]) x(a,b,c)',l)}
console.log(JSON.stringify({pg:v,N,load_s:+((now()-t)/1000).toFixed(1)}));await c.query(`SELECT setval('datum_id_seq',${N})`);await c.query('VACUUM ANALYZE');console.log('size',(await c.query(`select pg_size_pretty(pg_database_size('postgres')) s`)).rows[0].s);
const E=entities(N),ent=()=>FIRST+(r()*E|0);const hex=()=>crypto.randomUUID();
const W=`WITH d AS (INSERT INTO datum(uid,kind,at,value) VALUES($1,2,$2,'x') RETURNING id) INSERT INTO link SELECT id,x.r,0,x.d FROM d,(VALUES(1,$3::bigint),(2,$4::bigint)) x(r,d)`;
let a=[];for(let k=0;k<3000;k++){t=now();await c.query({name:'w',text:W,values:[hex(),Date.now(),ent(),F0+(r()*NF|0)]});a.push(now()-t)}console.log('single_ms',JSON.stringify(pct(a)));
const q=async(n,s,g,k=1000)=>{let a=[];for(let i=0;i<k;i++){const x=g();t=now();await c.query({name:n,text:s,values:x});a.push(now()-t)}console.log(n,JSON.stringify(pct(a)))};
await q('reverse_all','SELECT l.role,d.id,d.value FROM link l JOIN datum d ON d.id=l.src WHERE l.dst=$1',()=>[ent()]);
await q('latest','SELECT d.id,d.value FROM link l JOIN link f ON f.src=l.src AND f.role=2 AND f.dst=$1 JOIN datum d ON d.id=l.src WHERE l.dst=$2 AND l.role=1 ORDER BY l.src DESC LIMIT 1',()=>[F0+(r()*NF|0),ent()]);
await q('recursive1000',`WITH RECURSIVE c(id,n) AS (SELECT $1::bigint,0 UNION ALL SELECT l.dst,n+1 FROM c JOIN link l ON l.src=c.id AND l.role=4 WHERE n<1000) SELECT count(*) n,sum(length(d.value)) s FROM c JOIN datum d USING(id)`,()=>{let i=Math.floor(N*0.2+r()*N*0.79);return[i-i%10+7]},100);
for(const P of[1,4,16,32]){const cs=await Promise.all(Array.from({length:P},cl));let rev=+(await c.query('select max(id) m from datum')).rows[0].m,base=rev,seen=0,on=true,a=[];const tail=(async()=>{while(on){const z=(await c.query('SELECT id FROM datum WHERE id>$1 ORDER BY id LIMIT 1000',[rev])).rows;for(const x of z){rev=+x.id;seen++}await new Promise(o=>setTimeout(o,1))}})();
 t=now();await Promise.all(cs.map(async x=>{for(let k=0;k<500;k++){const s=now();await x.query({name:'w',text:W,values:[hex(),Date.now(),30+(k%900),F0+(k%NF)]});a.push(now()-s)}}));const el=now()-t;await new Promise(o=>setTimeout(o,200));on=false;await tail;console.log(JSON.stringify({clients:P,txn_per_s:Math.round(P*500/el*1000),lat:pct(a),feed_expected:P*500,feed_seen:seen}));await Promise.all(cs.map(x=>x.end()))}
const S='SECRETZQXJ7731TOKEN',g=()=>execSync(`grep -rlaF ${S} ${dir} | sed 's,${dir}/,,' || true`).toString().trim().split('\n').join(' ');
await c.query(`CREATE TABLE er(id int,v text);INSERT INTO er VALUES(1,'k ${S} x');CHECKPOINT`);console.log('before',g());await c.query('UPDATE er SET v=NULL');await c.query('CHECKPOINT');console.log('after UPDATE+CHECKPOINT:',g());await c.query('VACUUM er');await c.query('CHECKPOINT');console.log('after VACUUM:',g());await c.query('VACUUM FULL er');await c.query('SELECT pg_switch_wal()');await c.query('CHECKPOINT');console.log('after VACUUM FULL, switch wal, checkpoint:',g());
console.log('rss_total_MB',execSync(`ps -eo rss,args | grep -F '${dir}' | grep -v grep | awk '{s+=$1}END{print s/1000}'`).toString().trim());await c.end();await e.stop();
```

### js/cli.mjs

```js
import {DatabaseSync} from 'node:sqlite';const d=new DatabaseSync('../../data/node.db');console.log(d.prepare('select max(id) m from datum').get().m)
```

### js/clib.mjs

```js
import D from 'better-sqlite3';const d=new D('../../data/node.db');console.log(d.prepare('select max(id) m from datum').get().m)
```

### t.py

```python
import subprocess,time,statistics as s,os
os.chdir('/tmp/claude-1000/s/676025575739/scratchpad/storefit/bench/js')
for n,c in [('node -e 0',['/home/unional/.local/share/mise/installs/node/26.13.0/bin/node','-e','0']),('node:sqlite cli',['/home/unional/.local/share/mise/installs/node/26.13.0/bin/node','cli.mjs']),('better-sqlite3 cli',['/home/unional/.local/share/mise/installs/node/26.13.0/bin/node','clib.mjs']),('rust cli',['../rs/target/release/sf','one','../../data/node.db'])]:
    a=[]
    for i in range(40):
        t=time.perf_counter();subprocess.run(c,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,check=True);a.append((time.perf_counter()-t)*1e3)
    print(n,'median ms',round(s.median(a),1),'max',round(max(a),1))
```

### rs/Cargo.toml

```toml
[package]
name="sf"
version="0.1.0"
edition="2021"
[dependencies]
rusqlite={version="0.44",features=["bundled"]}
redb="5"
[profile.release]
opt-level=3
lto=true
strip=true
```

### rs/src/main.rs

```rust
// rusqlite and redb, same data shape as common.mjs (different random stream).
use std::{time::Instant,fs};
use rusqlite::{Connection,params};
use redb::{Database,TableDefinition,ReadableDatabase,ReadableTable,Durability,ConcurrencyMode};
const FIRST:i64=21;const F0:i64=11;const NF:u64=5;
struct R(u64);impl R{fn n(&mut self)->u64{self.0^=self.0<<13;self.0^=self.0>>7;self.0^=self.0<<17;self.0}fn b(&mut self,m:u64)->u64{self.n()%m}}
const W:[&str;30]=["store","query","agent","thread","token","schema","index","reader","writer","project","release","secret","review","change","field","datum","relation","message","source","branch","commit","merge","parser","worker","cache","stamp","alias","author","world","time"];
struct D{id:i64,uid:[u8;16],kind:i64,author:i64,at:i64,world:i64,value:Option<String>,links:Vec<(i64,i64,i64)>}
fn uid(i:i64,r:&mut R)->[u8;16]{let mut b=[0u8;16];b[..6].copy_from_slice(&(1766300000000i64+i).to_be_bytes()[2..]);b[6..14].copy_from_slice(&r.n().to_le_bytes());b[14..].copy_from_slice(&r.n().to_le_bytes()[..2]);b}
fn gen(i:i64,n:i64,r:&mut R)->D{let e=n/10;let mut d=D{id:i,uid:uid(i,r),kind:0,author:1+r.b(30) as i64,at:1766300000000+i*10-r.b(5000) as i64,world:1766300000000+i*10-r.b(100000000) as i64,value:None,links:vec![]};
 if i<FIRST{d.kind=9;d.value=Some(format!("meta{i}"));return d}if i<FIRST+e{d.kind=1;return d}
 let mut en=||FIRST+r.b(e as u64) as i64;
 match i%10{0..=6=>{let x=en();d.kind=2;d.value=Some(format!("v{}",r.b(1000000)));d.links=vec![(1,0,x),(2,0,F0+r.b(NF) as i64)]}
 7|8=>{d.kind=3;let mut s=String::new();for _ in 0..12{s.push_str(W[r.b(30) as usize]);s.push(' ')}s.push_str(&format!("n{}",r.b(1000000)));d.value=Some(s);d.links=vec![(3,0,FIRST+r.b((e as u64/20).max(1)) as i64)];if i>FIRST+e+10{d.links.push((4,0,i-10))}}
 _=>{let(a,b,c)=(en(),en(),en());d.kind=4;d.links=vec![(5,0,a),(6,0,b),(7,0,c)]}}d}
fn fv(id:i64,n:i64,r:&mut R,h:Option<i64>)->D{let e=h.unwrap_or(FIRST+r.b(n as u64/10) as i64);D{id,uid:uid(id,r),kind:2,author:1,at:1766300000000+id*10,world:1766300000000+id*10,value:Some(format!("w{id}")),links:vec![(1,0,e),(2,0,F0+r.b(NF) as i64)]}}
fn p(name:&str,mut a:Vec<f64>,rows:usize){a.sort_by(|x,y|x.total_cmp(y));let n=a.len();println!("  {name}: p50 {:.3} p99 {:.3} max {:.3} ms rows {:.1}",a[n/2],a[n*99/100],a[n-1],rows as f64/n as f64)}
fn put(c:&Connection,d:&D){c.prepare_cached("INSERT INTO datum VALUES(?,?,?,?,?,?,?)").unwrap().execute(params![d.id,&d.uid[..],d.kind,d.author,d.at,d.world,d.value]).unwrap();let mut s=c.prepare_cached("INSERT INTO link VALUES(?,?,?,?)").unwrap();for l in &d.links{s.execute(params![d.id,l.0,l.1,l.2]).unwrap();}}
fn sqlite(n:i64,f:&str){for s in["","-wal","-shm"]{let _=fs::remove_file(format!("{f}{s}"));}let c=Connection::open(f).unwrap();
 c.execute_batch("PRAGMA journal_mode=WAL;PRAGMA synchronous=NORMAL;PRAGMA cache_size=-262144;CREATE TABLE datum(id INTEGER PRIMARY KEY, uid BLOB NOT NULL UNIQUE, kind INT, author INT, at INT, world INT, value TEXT);CREATE TABLE link(src INT, role INT, pos INT, dst INT, PRIMARY KEY(src,role,pos)) WITHOUT ROWID;CREATE INDEX link_rev ON link(dst,role,src);").unwrap();
 let mut r=R(42);let t=Instant::now();let mut i=1;while i<=n{c.execute_batch("BEGIN IMMEDIATE").unwrap();for _ in 0..10000{if i>n{break}put(&c,&gen(i,n,&mut r));i+=1}c.execute_batch("COMMIT").unwrap();}
 println!("rusqlite {} N={n} load {:.1}s {:.0}/s",rusqlite::version(),t.elapsed().as_secs_f64(),n as f64/t.elapsed().as_secs_f64());
 let mut id=n;for(k,nm)in[(1,"single"),(100,"batch100")]{for s in["NORMAL","FULL"]{c.execute_batch(&format!("PRAGMA synchronous={s}")).unwrap();let mut a=vec![];for _ in 0..(if k==1{3000}else{200}){let t=Instant::now();c.execute_batch("BEGIN IMMEDIATE").unwrap();for _ in 0..k{id+=1;put(&c,&fv(id,n,&mut r,None))}c.execute_batch("COMMIT").unwrap();a.push(t.elapsed().as_secs_f64()*1e3)}p(&format!("{nm} {s}"),a,0)}}
 c.execute_batch("BEGIN").unwrap();for _ in 0..10000{id+=1;put(&c,&fv(id,n,&mut r,Some(FIRST+3)))}c.execute_batch("COMMIT").unwrap();
 let mut q=|nm:&str,sql:&str,k:usize,mk:&mut dyn FnMut(&mut R)->Vec<i64>|{let mut s=c.prepare(sql).unwrap();let mut a=vec![];let mut rows=0;for _ in 0..k{let x=mk(&mut r);let t=Instant::now();let mut it=s.query(rusqlite::params_from_iter(x)).unwrap();while let Some(w)=it.next().unwrap(){let _:rusqlite::types::Value=w.get(1).unwrap();rows+=1}drop(it);a.push(t.elapsed().as_secs_f64()*1e3)}p(nm,a,rows)};
 let e=n as u64/10;
 q("reverse_all","SELECT l.role,d.id,d.value FROM link l JOIN datum d ON d.id=l.src WHERE l.dst=?",2000,&mut|r|vec![FIRST+10+r.b(e-10) as i64]);
 let la="SELECT d.id,d.value FROM link l JOIN link f ON f.src=l.src AND f.role=2 AND f.dst=? JOIN datum d ON d.id=l.src WHERE l.dst=? AND l.role=1 ORDER BY l.src DESC LIMIT 1";
 q("latest",la,2000,&mut|r|vec![F0+r.b(NF) as i64,FIRST+10+r.b(e-10) as i64]);q("hot10k_latest",la,200,&mut|r|vec![F0+r.b(NF) as i64,FIRST+3]);
 q("hot10k_state","SELECT f.dst,d.value,max(d.id) FROM link l JOIN link f ON f.src=l.src AND f.role=2 JOIN datum d ON d.id=l.src WHERE l.dst=? AND l.role=1 GROUP BY f.dst",50,&mut|_|vec![FIRST+3]);
 q("recursive1000","WITH RECURSIVE c(id,n) AS (SELECT ?,0 UNION ALL SELECT l.dst,n+1 FROM c JOIN link l ON l.src=c.id AND l.role=4 WHERE n<1000) SELECT count(*) n,sum(length(d.value)) s FROM c JOIN datum d USING(id)",200,&mut|r|{let i=(n as u64/5+r.b(n as u64*79/100)) as i64;vec![i-i%10+7]});}
const DT:TableDefinition<u64,&[u8]>=TableDefinition::new("d");const UI:TableDefinition<&[u8],u64>=TableDefinition::new("u");const LF:TableDefinition<(u64,u64,u64),u64>=TableDefinition::new("f");const LR:TableDefinition<(u64,u64,u64),()>=TableDefinition::new("r");
fn enc(d:&D)->Vec<u8>{let mut v=vec![d.kind as u8,d.author as u8];v.extend(d.uid);v.extend(d.at.to_le_bytes());v.extend(d.world.to_le_bytes());if let Some(s)=&d.value{v.extend(s.as_bytes())}v}
fn rput(tx:&redb::WriteTransaction,ds:&[D]){let mut a=tx.open_table(DT).unwrap();let mut u=tx.open_table(UI).unwrap();let mut f=tx.open_table(LF).unwrap();let mut b=tx.open_table(LR).unwrap();for d in ds{a.insert(d.id as u64,&enc(d)[..]).unwrap();u.insert(&d.uid[..],d.id as u64).unwrap();for l in &d.links{f.insert((d.id as u64,l.0 as u64,l.1 as u64),l.2 as u64).unwrap();b.insert((l.2 as u64,l.0 as u64,d.id as u64),()).unwrap();}}}
fn opn(f:&str,m:&str)->Database{let mut b=Database::builder();b.set_cache_size(256<<20);b.set_concurrency_mode(if m=="multi"{ConcurrencyMode::MultiWriter}else{ConcurrencyMode::ExclusiveWriter});b.create(f).unwrap()}
fn rdb(n:i64,f:&str,m:&str){let _=fs::remove_file(f);let db=opn(f,m);let mut r=R(42);let t=Instant::now();let mut i=1;while i<=n{let ds:Vec<D>=(i..=(i+9999).min(n)).map(|k|gen(k,n,&mut r)).collect();i+=10000;let tx=db.begin_write().unwrap();rput(&tx,&ds);tx.commit().unwrap()}
 println!("redb {m} N={n} load {:.1}s {:.0}/s size {}MB",t.elapsed().as_secs_f64(),n as f64/t.elapsed().as_secs_f64(),fs::metadata(f).unwrap().len()/1000000);
 let mut id=n;for(k,nm)in[(1,"single"),(100,"batch100")]{for s in[Durability::None,Durability::Immediate]{let l=format!("{nm} {s:?}");let mut a=vec![];for _ in 0..(if k==1{3000}else{200}){let ds:Vec<D>=(0..k).map(|_|{id+=1;fv(id,n,&mut r,None)}).collect();let t=Instant::now();let mut tx=db.begin_write().unwrap();if m!="multi"{tx.set_durability(match s{Durability::None=>Durability::None,_=>Durability::Immediate}).unwrap();}rput(&tx,&ds);tx.commit().unwrap();a.push(t.elapsed().as_secs_f64()*1e3)}p(&l,a,0)}}
 let tx=db.begin_write().unwrap();let ds:Vec<D>=(0..10000).map(|_|{id+=1;fv(id,n,&mut r,Some(FIRST+3))}).collect();rput(&tx,&ds);tx.commit().unwrap();
 let rt=db.begin_read().unwrap();let(d,lf,lr)=(rt.open_table(DT).unwrap(),rt.open_table(LF).unwrap(),rt.open_table(LR).unwrap());let e=n as u64/10;
 let mut a=vec![];let mut rows=0;for _ in 0..2000{let x=FIRST as u64+10+r.b(e-10);let t=Instant::now();for k in lr.range((x,0,0)..(x+1,0,0)).unwrap(){let k=k.unwrap().0.value();let _=d.get(k.2).unwrap().unwrap().value().len();rows+=1}a.push(t.elapsed().as_secs_f64()*1e3)}p("reverse_all",a,rows);
 for(nm,h,k)in[("latest",0,2000),("hot10k_latest",FIRST as u64+3,200)]{let mut a=vec![];let mut rows=0;for _ in 0..k{let x=if h>0{h}else{FIRST as u64+10+r.b(e-10)};let fl=F0 as u64+r.b(NF);let t=Instant::now();for k in lr.range((x,1,0)..(x,2,0)).unwrap().rev(){let s=k.unwrap().0.value().2;if lf.get((s,2,0)).unwrap().map(|v|v.value())==Some(fl){let _=d.get(s).unwrap().unwrap().value().len();rows+=1;break}}a.push(t.elapsed().as_secs_f64()*1e3)}p(nm,a,rows)}
 let mut a=vec![];for _ in 0..200{let i=n as u64/5+r.b(n as u64*79/100);let mut c=i-i%10+7;let t=Instant::now();for _ in 0..1000{let _=d.get(c).unwrap().unwrap().value().len();match lf.get((c,4,0)).unwrap(){Some(v)=>c=v.value(),None=>break}}a.push(t.elapsed().as_secs_f64()*1e3)}p("recursive1000 (hand loop)",a,0)}
fn mp(f:&str,procs:usize,txns:usize){use std::process::*;let exe=std::env::current_exe().unwrap();let start=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis()+1000;
 let ch:Vec<_>=(0..procs).map(|_|Command::new(&exe).args(["child",f,&txns.to_string(),&start.to_string()]).stdout(Stdio::piped()).spawn().unwrap()).collect();let mut a=vec![];let mut bad=0;for c in ch{let o=c.wait_with_output().unwrap();if !o.status.success(){bad+=1}for l in String::from_utf8_lossy(&o.stdout).lines(){a.push(l.parse::<f64>().unwrap())}}
 let el=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis()-start;println!("redb multi P={procs} {} txn/s failed_procs={bad}",a.len() as u128*1000/el);p("lat",a,0)}
fn child(f:&str,t:usize,start:u128){let db=opn(f,"multi");let mut r=R(std::process::id() as u64*7919);while std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis()<start{std::hint::spin_loop()}let mut o=String::new();for _ in 0..t{let q=Instant::now();let tx=db.begin_write().unwrap();let id=tx.open_table(DT).unwrap().last().unwrap().unwrap().0.value() as i64+1;rput(&tx,&[fv(id,10000,&mut r,None)]);tx.commit().unwrap();o+=&format!("{}\n",q.elapsed().as_secs_f64()*1e3)}print!("{o}")}
fn main(){let a:Vec<String>=std::env::args().collect();match a[1].as_str(){"sqlite"=>sqlite(a[2].parse().unwrap(),&a[3]),"redb"=>rdb(a[2].parse().unwrap(),&a[3],&a[4]),"mp"=>mp(&a[2],a[3].parse().unwrap(),a[4].parse().unwrap()),"one"=>{let c=Connection::open(&a[2]).unwrap();println!("{}",c.query_row("select max(id) from datum",[],|r|r.get::<_,i64>(0)).unwrap())},"rerase"=>rerase(&a[2]),"child"=>child(&a[2],a[3].parse().unwrap(),a[4].parse().unwrap()),_=>{}}}

fn rerase(f:&str){let _=fs::remove_file(f);let mut db=opn(f,"excl");let has=||{let b=fs::read(f).unwrap();b.windows(19).filter(|w|*w==b"SECRETZQXJ7731TOKEN").count()};
 let w=|db:&Database,k:u64,v:Option<&[u8]>|{let tx=db.begin_write().unwrap();{let mut t=tx.open_table(DT).unwrap();match v{Some(v)=>{t.insert(k,v).unwrap();}None=>{t.remove(k).unwrap();}}}tx.commit().unwrap()};
 for i in 0..3000{w(&db,i,Some(format!("note {i} about stores").as_bytes()))}w(&db,1500,Some(b"k SECRETZQXJ7731TOKEN"));println!("redb copies before {}",has());w(&db,1500,None);println!("after remove {}",has());for i in 0..200{w(&db,5000+i,Some(b"later"))}println!("after 200 later commits {}",has());db.compact(redb::CompactionMode::Balanced).unwrap();println!("after compact {}",has());drop(db);println!("after close {}",has())}
```

## Claim E040

- Date: 2026-12-22
- Status: measured once by the reviewing session, not by the researcher
- Confidence: medium. Other work was running (load average 7.7, falling from 78), which can slow flushes.
- Source label: local test on a real disk (ext4, WSL2), SQLite 3.54.1, better-sqlite3, Node 24.24.0
- Source type: benchmark
- Notes: 4 seconds per case. One datum with two connections per insert. Median and p99 in ms.

| Setting | Datums per commit | Commits/s | Datums/s | Median | p99 |
| --- | --- | --- | --- | --- | --- |
| synchronous=FULL | 1 | 223 | 223 | 3.25 | 69.98 |
| synchronous=FULL | 100 | 161 | 16,125 | 3.32 | 72.83 |
| synchronous=NORMAL | 1 | 7,101 | 7,101 | 0.02 | 0.16 |
| synchronous=NORMAL | 100 | 329 | 32,850 | 0.76 | 82.42 |

Eight processes, FULL, one datum per commit, no pause: 194 commits/s in total. One process made 770 of
the 777 commits. All 777 were present afterwards and `integrity_check` was ok.

Script, with the module path and work folder shortened:

```js
const DB=require('better-sqlite3'),{fork}=require('child_process'),{performance:P}=require('perf_hooks')
const q=(a,p)=>a.sort((x,y)=>x-y)[Math.floor(a.length*p)].toFixed(2)
const open=(f,s)=>{const d=new DB(f,{timeout:10000});d.pragma('journal_mode=WAL');d.pragma('synchronous='+s);d.exec('create table if not exists datum(id integer primary key,content);create table if not exists conn(datum,role,target);create index if not exists ix on conn(target,role,datum)');return d}
const run=(d,ms,batch)=>{const a=d.prepare('insert into datum(content) values(?)'),c=d.prepare('insert into conn values(?,?,?)');const t=d.transaction(()=>{for(let i=0;i<batch;i++){const id=a.run('hello world').lastInsertRowid;c.run(id,1,id%1000);c.run(id,2,7)}});const L=[],e=P.now()+ms;while(P.now()<e){const s=P.now();t.immediate();L.push(P.now()-s)}return L}
if(process.argv[2]==='w'){const d=open(process.argv[3],process.argv[4]);const L=run(d,4000,1);process.send({n:L.length,p50:q(L,.5),p99:q(L,.99),max:q(L,.9999)});d.close()}
else (async()=>{const d=new DB(':memory:');console.log('sqlite',d.prepare('select sqlite_version() v').get().v)
for(const s of ['FULL','NORMAL'])for(const b of [1,100]){const f='WORK/'+s+b+'.db';const x=open(f,s);const L=run(x,4000,b);console.log(s,'batch',b,'commits/s',Math.round(L.length/4),'datums/s',Math.round(L.length*b/4),'p50',q(L,.5),'p99',q(L,.99));x.close()}
const f='WORK/multi.db';open(f,'FULL').close();const r=await Promise.all([...Array(8)].map(()=>new Promise(k=>fork(__filename,['w',f,'FULL']).on('message',k))));console.log('8 procs FULL total commits/s',Math.round(r.reduce((a,x)=>a+x.n,0)/4),JSON.stringify(r[0]));const c=new DB(f);console.log('rows',c.prepare('select count(*) n from datum').get().n,'acked',r.reduce((a,x)=>a+x.n,0),c.pragma('integrity_check')[0].integrity_check)})()
```
