# Store fit, general databases: conclusion

## Last updated

December 2026

## Question

Which general database or embedded engine should DNA sit on, scored against S1 to S16 in [`brief.md`](brief.md), and should DNA be written in TypeScript or Rust? HyperGraphDB, AtomSpace and TypeDB are other topics.

## Verdict

**Build DNA on SQLite, version 3.51.3 or later, pinned by DNA.** It is the only candidate that passed every hard requirement, has full-text search and recursive queries built in, and was shown here to erase content fully. No engine studied gives DNA's model ready-made. On all of them, datums, roles and time are tables and queries that DNA writes (F1, F2).

**Write it in Rust with rusqlite.** On 2026-12-22 the owner answered the question that this research left open: DNA must run on machines without Node (D38 in the [decision log](../../packages/dna/docs/decisions.md)). Rust wins clearly on that, because it ships one file (F9). Speed did not decide it.

This replaces the first verdict of the same day, TypeScript with better-sqlite3. That was a judgement that a changing model is cheaper to change in TypeScript, and it said to choose Rust if users without Node matter. DNA is now built in Rust, with SQLite 3.55.0 compiled in. Programs in TypeScript use it through its service and a small client.

Five rules come with the choice:

1. Take a commit's revision inside `BEGIN IMMEDIATE`, and never wait on anything else while holding that lock (F3, F4).
2. Erase with the full sequence in F5, and do not report it done until the checkpoint succeeds.
3. Refuse a store on `/mnt/c`, on other shared mounts and on network drives. A Windows process and a WSL process must share through one service (F6).
4. Never copy, replace or delete the database file by hand while it is in use (F6).

5. Let one service own the file and group the writes of all callers into shared commits. On a real disk, each flushed commit took about 3 ms, and one of eight competing processes starved the others ([E040](evidence.md#claim-e040)).

The strongest case against SQLite is field reports from tools much like this one: many agents, one file, and corruption, sometimes on versions that have the known fix (F6).

## Reference material

### Finalists against S1 to S16

N is native, B is buildable, X is blocked. SQLite, PostgreSQL and redb were run here. LMDB is scored from its documentation.

| | SQLite | PostgreSQL, bundled | redb | LMDB |
| --- | --- | --- | --- | --- |
| S1 Links of any size, linkable | B tables | B tables | B by hand | B by hand |
| S2 Named roles | B role column | B role column | B key part | B key part |
| S3 Reverse lookup by role | B index | B index | B second table | B second table |
| S4 Immutable, minted identity | B | B | B | B |
| S5 Latest value | B query | B query | B code | B code |
| S6 As of, both times | B query | B query | B code | B code |
| S7 Sets, stratified rules | B SQL plus an evaluator | B SQL plus an evaluator | B all in code | B all in code |
| S8 Derived from, freshness | B | B | B | B |
| S9 Feed from revision R | B simple | B, needs care | B | B |
| S10 Real erasure | B, shown | B, shown, heavy | B, timing not shown | B, not tested |
| S11 Aliases, external datums | B | B | B | B |
| S12 Several instances | B | B | B | B |
| S13 Embeds, no administrator | N | B, runs a hidden server | N | N |
| S14 Many processes write | N, one at a time | N, truly concurrent | N, new in 4.5 | N, one at a time |
| S15 TypeScript or Rust | N both | N both | N Rust only | N both |
| S16 Licence | N public domain | N PostgreSQL | N MIT or Apache | N OpenLDAP |
| Full text (not in S1 to S16) | N | N | none | none |

For S1 to S12 the scores rest on ordinary tables or keys. Only S3, S5, S6, S7 (SQL part), S9 and S10 were run, and S6 and S9 only on SQL engines. The rest is inferred.

### Screened out

| Candidate | Failed on | Evidence |
| --- | --- | --- |
| XTDB 2 | S13: a server, documented through Docker | [E031](evidence.md#claim-e031) |
| Datomic Local | S14, S15: one process, JVM | [E030](evidence.md#claim-e030) |
| Datalevin | S13: its Node binding needs Java 21; wrong-answer bugs open | [E029](evidence.md#claim-e029) |
| DataScript | S14: in memory, in one process | [E039](evidence.md#claim-e039) |
| CozoDB | Health: last release December 2023 | [E035](evidence.md#claim-e035) |
| TerminusDB | S13: a server, installed through Docker | [E036](evidence.md#claim-e036) |
| Oxigraph | S14: reading beside a writing process is undefined | [E033](evidence.md#claim-e033) |
| SurrealDB | S16: Business Source License until 2030 | [E032](evidence.md#claim-e032) |
| Kuzu, LadybugDB, Vela's fork | Health (Kuzu archived, Vela quiet), S14 (LadybugDB) | [E034](evidence.md#claim-e034) |
| Dolt | S15: only Go embeds it; erasing rewrites history | dna-as-system F5 |
| Turso Database | S14: loses commits in its experimental multi-process mode | [E023](evidence.md#claim-e023) |
| libSQL | Health: its owner is replacing it with Turso Database | [E037](evidence.md#claim-e037) |
| DuckDB | S14: one writing process unless run as a server | [E027](evidence.md#claim-e027) |
| PGlite | S14: one process holds the database | [E028](evidence.md#claim-e028) |
| RocksDB, fjall | S14: one writing process | [E038](evidence.md#claim-e038), [E025](evidence.md#claim-e025) |

A single DNA service in front would lift S14 for the in-process engines. The brief asks for several processes writing, so they were screened on what they do alone. RocksDB, fjall and DuckDB would come back if the owner chose service-only access.

### Measured here

On a Ryzen 9 5900XT under WSL2, 2026-12-22, by this research. **Storage was memory (tmpfs), so no figure shows the cost of flushing to a disk.** Times are median / 99th percentile in ms. Reads are from a warm process.

| | SQLite, Node, 1M | SQLite, Node, 10M | SQLite, Rust, 1M | redb, 1M | PostgreSQL, 1M |
| --- | --- | --- | --- | --- | --- |
| Load, datums/s | 124,000 | 76,000 | 211,000 | 146,000 | 49,000 |
| File size | 153 MB | 1,551 MB | not recorded | 285 MB | 408 MB |
| One datum per commit | 0.03 / 0.72 | 0.03 / 0.09 | 0.02 / 0.64 | 0.08 / 0.13 | 0.22 / 0.34 |
| 100 datums per commit | 1.4 / 10.9 | 1.1 / 3.9 | 1.4 / 4.2 | 1.3 / 3.6 | not run |
| Everything attached to X | 0.03 / 0.12 | 0.05 / 0.21 | 0.01 / 0.07 | 0.01 / 0.05 | 0.39 / 0.95 |
| Latest value of a field | 0.03 / 0.07 | 0.04 / 0.10 | 0.01 / 0.04 | 0.01 / 0.02 | 5.0 / 9.6 |
| As of both times | 0.03 / 0.08 | 0.05 / 0.11 | not run | not run | not run |
| Walk 1,000 replies | 0.8 / 3.7 | 1.3 / 1.5 | 0.8 / 1.0 | 1.0 / 1.9 | 4.5 / 5.5 |

| Many writers, one datum per commit | Commits/s | Longest wait |
| --- | --- | --- |
| SQLite, 16 processes, no pause (two runs) | 7,168 and 3,575 | 1.1 s |
| SQLite, 32 processes, no pause (two runs) | 3,348 and 6,783 | 2.9 s and 2.3 s |
| SQLite, 32 processes, 30 writes/s each | about 960 offered | 19 ms, p99 3.4 ms |
| redb, 32 processes, no pause | 2,551 | 0.9 s |
| PostgreSQL, 32 clients in one process, no pause | 15,779 | 7 ms |

## Findings

### F1 No engine gives DNA's model, so the choice rests on the hard requirements

The engines whose models come nearest (XTDB, Datomic, Datalevin, CozoDB, TerminusDB) all failed on shipping, processes or health. What remains is general storage. In the test, two tables were enough: `datum`, and `link(src, role, pos, dst)` with an index on `(dst, role, src)`.

### F2 SQLite is fast enough at 10 million datums, with two slow spots

Point reads stayed under 0.3 ms at 10 million datums, far inside the 50 ms goal ([E001](evidence.md#claim-e001)). Two cases grow with the data and need a design:

- Reading every field of a datum with 10,000 edits took about 5 to 7 ms, because it reads all of them. A stored current value fixes this, and DNA's model already has derived datums.
- Ranked full-text search for two common words took 220 ms over 2 million messages. It ranks every match. Rare terms took 0.03 ms.

### F3 Many processes can write, one at a time, but the lock is not fair

Up to 32 processes wrote with no error and no lost row. At the brief's rate, waits stayed under 20 ms. When all of them wrote without pause, one waited 2.9 s ([E002](evidence.md#claim-e002)). DNA needs a long busy timeout and short transactions. 480 killed writers lost no acknowledged commit ([E004](evidence.md#claim-e004)).

On a real disk the limit is the flush. One author measured about 770 durable commits/s with one flush each and 15,000 when commits share a flush, on NVMe ([E011](evidence.md#claim-e011)). Only a process that sees many writes can share flushes. That is the performance reason for a service, and hundreds of writes per second do not yet need it.

### F4 A change feed is simple on SQLite and has a trap on PostgreSQL

In SQLite the writer holds the only write lock when it takes the next ID, so ID order is commit order. A reader asks for `id > R`. It saw every row in every run, with no gap. To learn that something changed, a reader can poll `PRAGMA data_version` ([E018](evidence.md#claim-e018)); that was not tested. An erased datum must keep its row, or the ID could be used again.

PostgreSQL hands out IDs before commit. The same reader silently missed 11 of 8,000 rows and 3 of 16,000 ([E007](evidence.md#claim-e007)). It would need a rule that waits for open transactions, or logical decoding.

### F5 SQLite can truly remove bytes, but only with every step

By default an erased secret stayed in the file and in the write-ahead log. This sequence left no trace ([E005](evidence.md#claim-e005)):

1. `PRAGMA secure_delete=ON` on every connection that erases.
2. The FTS5 `secure-delete` option on the full-text table.
3. The erase, in one transaction.
4. `PRAGMA wal_checkpoint(TRUNCATE)`, repeated until it reports not busy.

One open reader blocked step 4, and the secret stayed in the log until the reader ended. So an erasure has a pending state, and DNA must record it. Backups, disk snapshots and freed blocks on the drive are out of reach. The limits in dna-pure-store F5 still apply.

PostgreSQL needed `VACUUM FULL`, which locks the table, and a log switch. redb left the bytes until a later commit reused the page ([E010](evidence.md#claim-e010)).

### F6 The real risk is corruption when many agents share one file

- A bug in every SQLite from 2010 to 3.51.2 can corrupt a file in WAL mode. Tailscale hit it 19 times, with only one process ([E013](evidence.md#claim-e013), [E014](evidence.md#claim-e014)). DNA must pin the version.
- At least four agent tools reported corrupted files in 2026. One traced it to its own restore code, which replaced the file under live writers. Others, on fixed versions, have no proven cause ([E015](evidence.md#claim-e015)).
- One tool held the write lock while waiting on something else and blocked every new process ([E015](evidence.md#claim-e015)).
- Windows and WSL2 processes on one file under `/mnt/c` failed every time and corrupted it once ([E016](evidence.md#claim-e016)). This was not reproduced here.

This argues for one library that owns all access, a routine integrity check, and backups through `VACUUM INTO` or the backup API ([E017](evidence.md#claim-e017)).

### F7 SQL covers part of the rules, and DNA must evaluate the rest

SQLite ran a transitive closure through a cycle and then negation over the result. It rejected mutual recursion and rules that use themselves twice ([E006](evidence.md#claim-e006)). DNA can sort rules into strata, run each simple one as a recursive query, and loop over a temporary table for the others. That design is inferred, not built. No maintained engine that takes rules at run time and works over SQLite was found.

### F8 Sharing across machines is a separate layer on every finalist

SQLite, redb and LMDB files belong to one machine. PostgreSQL can be shared as a server, which someone must then run. Datums never change, so copying them between machines is a union, as dna-pure-store F3 describes. What it would take:

- IDs unique everywhere, plus a local revision per machine. The feed's R is then local, and each peer keeps its own cursor.
- A transport, which could be the local service reached over the network.
- Erasures sent as datums that every peer must carry out.

None of this was tested. Ready-made SQLite sync tools need a vendor's cloud or a server, or are dormant (dna-as-system F10).

### F9 Rust ships better, TypeScript costs less, and speed does not decide

| | TypeScript with better-sqlite3 | Rust with rusqlite |
| --- | --- | --- |
| Command start, one read | 29 ms | 1.4 ms |
| Read speed | about 2 times slower, still under 0.3 ms | faster |
| SQLite version | pinned by the package | pinned by the build |
| Ship through npm | one package with prebuilt binaries, no install script needed | one package per platform, built by DNA's CI |
| Ship as one file | hard: Node marks it "active development", and a native addon must be unpacked first | natural: the test binary was 3.7 MB |
| Needs Node | yes | no |
| Long queries | block the process; the service needs worker threads | threads |
| Changing the model | quicker to change (judgement) | slower to change (judgement) |

Evidence: [E001](evidence.md#claim-e001), [E008](evidence.md#claim-e008), [E022](evidence.md#claim-e022). Do not use `node:sqlite` for the product yet. Its SQLite version follows the user's Node, and some Node 24 releases carry the corrupting bug ([E020](evidence.md#claim-e020)).

Users without Node matter to the owner, so the choice is Rust (D38). What it costs: npm needs one package per platform, and changing the model may be slower.

## Confidence

- **High:** the screening of single-process engines, SQLite's erasure steps, the PostgreSQL feed trap, and the SQLite version floor.
- **Medium:** SQLite as the choice. Speed and process tests passed, but in memory, on Linux only, and for seconds, not days.
- **High:** Rust over TypeScript, now that running without Node is a requirement. On speed of change alone, TypeScript is still the judgement.

## Strongest support

- The local runs at 1 and 10 million datums, with 32 writers and 480 kills ([E001](evidence.md#claim-e001), [E002](evidence.md#claim-e002), [E004](evidence.md#claim-e004)).
- The byte search after erasure ([E005](evidence.md#claim-e005)).

## Strongest counterevidence

- The unexplained corruption reports from agent tools ([E015](evidence.md#claim-e015)). They would hurt DNA most, because it holds the only copy of its native datums.
- PostgreSQL handled 32 writers with a far shorter longest wait ([E007](evidence.md#claim-e007)). Its cost is a hidden server, 60 to 115 MB per platform, and an npm package whose releases are all marked beta.
- redb now has multi-process writing on all three systems ([E024](evidence.md#claim-e024)). It is seven weeks old, and DNA would have to write its own indexes, joins, rules and text search.

## Not supported

- Any claim about durable write speed from these runs.
- That Rust is needed for speed.
- That one service alone prevents corruption. Tailscale had one process.

## Thin evidence

- Windows and macOS: nothing was run there.
- LMDB: not run.
- PostgreSQL ran untuned, so its 5 ms latest-value query may improve.
- Power loss, disk-full and long-running behaviour were not tested.

## Recheck triggers

- Turso Database reaches 1.0 with multi-process access that is not experimental.
- Node 27 becomes the long-term release, which makes `node:sqlite` worth another look.
- A cause is found for the corruption reports on SQLite 3.53 and later.
- DNA must be shared across machines.
- Running without Node stops being a requirement.
