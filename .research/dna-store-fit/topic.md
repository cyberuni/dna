# Store fit, general databases (December 2026)

## Question

Which general database or embedded engine should DNA sit on, and in which language, judged against S1 to S16 in [`brief.md`](brief.md)?

## Scope

In scope: XTDB 2, Datomic Local, CozoDB, TerminusDB, Oxigraph, SurrealDB, DataScript, Datalevin, Kuzu and its forks, Dolt, libSQL, Turso Database, DuckDB, PGlite, PostgreSQL, SQLite, RocksDB, redb, fjall and LMDB. LadybugDB was added because it is the active fork of Kuzu.

Out of scope: HyperGraphDB, AtomSpace and TypeDB, which are other topics. Datomic's model, erasure in general and Dolt's costs are in [dna-pure-store](../dna-pure-store/conclusion.md) and [dna-as-system](../dna-as-system/conclusion.md).

## Source angles

- Local tests of the finalists
- Official documentation, changelogs and licences
- Issue threads and one postmortem from tools with many writers
- Release and commit data from GitHub, npm and crates.io

## Findings

The findings are F1 to F9 in [`conclusion.md`](conclusion.md). The six questions of the brief, for SQLite:

1. **How it works.** B-trees in one file, a write-ahead log beside it, one writer at a time, many readers. F1 and F3.
2. **How it performs.** The tables in the conclusion. Measured by this research, on 2026-12-22, in memory.
3. **Health.** Version 3.55.0 on 2026-12-07. A corruption bug present since 2010 was fixed in March 2026. F6.
4. **How close its model is.** Not close. It stores tables, and DNA supplies the model. F1.
5. **Can DNA be built on it.** Yes. Nothing in S1 to S16 is blocked.
6. **What to copy or avoid if DNA builds its own store.** Copy one write lock with IDs taken inside it, which makes the feed simple (F4). Copy an erase that includes the log and the text index (F5). Avoid a lock without fairness (F3), and file access that other code can bypass (F6).

## Contradictions

- One owning process against many: SQLite's documents allow many processes, and the tests here passed. Reports from agent tools show corruption in both shapes. Tailscale had one process. No source shows which shape is safer.
- dna-as-system F10 set redb aside for lacking a Node binding. Since 4.5.0 it has multi-process writing, so it is a real option for a Rust build.
- redb's own benchmark puts SQLite at 142 durable commits/s, and the wamux author measured about 770. Disks and methods differ.

## Open questions

- Must DNA work for users without Node? This decides the language more than anything measured.
- Do commands open the file directly, or always go through the service? Both work on SQLite. The second would let commits share flushes, and is the only safe way between Windows and WSL2.
- How does the feed behave under load on a real disk, on Windows and on macOS?
- Does DNA keep a stored current value per field, and when is it refreshed (F2)?

## Sources consulted

Every source is listed with its URL in [`evidence.md`](evidence.md).
