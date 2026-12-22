# TypeDB as a basis for DNA (December 2026)

## Question

Should DNA reuse TypeDB 3 instead of its own layer on SQLite, and what should it learn from TypeDB either way?

## Scope

In scope: TypeDB Community Edition 3.15.0, the latest stable release on 2026-12-22, scored against S1 to S16 in [the shared brief](../dna-store-fit/brief.md).

Out of scope: TypeDB 2, TypeDB Cloud and Enterprise except where they show a limit of the Community Edition, and the general databases in [dna-store-fit](../dna-store-fit/conclusion.md).

## Source angles

- Local tests of the official Linux release
- The source code at tag 3.15.0, and the main branch
- Issues, release notes and commit history
- Documentation, for what TypeDB claims to be
- Vendor benchmarks and articles, ranked low

## Findings

F1 to F8 are in [conclusion.md](conclusion.md). This section answers the six questions.

### 1. How it works

- **Model.** Entities, relations and attributes, all typed. A relation joins players in named roles and may itself be a player. An attribute is identified by its value and shared by its owners.
- **Schema.** Required before data. Data that does not fit is refused.
- **Storage.** RocksDB, with TypeDB's own versioned keys on top and its own write-ahead log. Values up to 16 bytes sit in the key. Longer strings are stored under an 8-byte prefix and a hash.
- **Indexes.** Ownership and role links are stored in both directions. A further index joins pairs of players, for relations with low limits on players per role.
- **Queries.** TypeQL, compiled by a cost-based planner that uses statistics refreshed after commits.
- **Transactions.** Snapshot isolation. A conflict appears at commit, and the client must retry. A schema change excludes all writers. Commits share a flush, at most about one per millisecond ([E09](evidence.md#claim-e09)).

### 2. How well it performs

Local figures are in the conclusion and [E10](evidence.md#claim-e10). Figures by others:

| Who measured | What | Result |
| --- | --- | --- |
| Vendor, 2025-09-29, 8 vCPU, 16 GB, NVMe, 3.4.1 | TPC-C workloads finished in 10 minutes, one thread, 1 and 400 warehouses | TypeDB 22,886 and 14,495; Neo4j 59,846 and 8,295 |
| Vendor engineer's repository, 2026-09-30, 10 CPU arm64, 3.13.6 | Load 1 million two-player relations | 28,437/s |
| Vendor, 3.15.0 release notes, hardware not given | Bulk import | up to 100,000 relations/s |

No independent benchmark with a published method was found. Sources are in [E11](evidence.md#claim-e11).

### 3. How healthy it is

- 3.0 came out on 2024-12-20 and 3.15.0 on 2026-11-16, with a stable release most months. The main branch changed the day before this research.
- Four people wrote nearly all commits of the last six months, all apparently staff (inferred).
- 3.11 refused clients older than 3.11. Version 2 data needs an export and import.
- One open report of a corrupted file that stopped the server from starting ([typedb#7921](https://github.com/typedb/typedb/issues/7921)). No cause is given.
- Many open reports are of a query stopping the whole server.

### 4. How close its model is to DNA's

| DNA | TypeDB |
| --- | --- |
| One kind of thing | Three kinds. Attributes cannot be attached to |
| A datum may connect nothing | A relation with no players is dropped |
| A role is a datum | A role belongs to one relation type in the schema |
| Connections never change | Players can be added and removed |
| Anyone can attach anything | Only what the schema allows |
| Equal content stays distinct | Yes for relations, no for attribute values |
| Rules may not use "not" on themselves | The same, checked on definition |

### 5. Can DNA be built on it

The scores and blockers are in the conclusion.

### 6. What to copy and avoid

In the conclusion, after F8.

## Contradictions

- TypeDB's documentation says recursion is made safe by remembering partial answers. An open issue shows recursion that overflows the stack. Both hold: remembering stops cycles in the data, not deep calls.
- One maintainer wrote in May 2026 that an embedded version was being explored, and in September that it was an aim for the end of the year. No release was found by 2026-12-22.

## Open questions

- Would an embedded TypeDB keep the log's contents, and could it ship inside one file?
- Does adding a role take longer as the data grows? Only 1 million facts was tried.
- Do exports keep TypeDB's own instance IDs? Not checked.

## Sources consulted

- [Source code, tag 3.15.0](https://github.com/typedb/typedb/tree/3.15.0)
- [Releases](https://github.com/typedb/typedb/releases)
- [Documentation](https://typedb.com/docs/)
- [Issues](https://github.com/typedb/typedb/issues)
- [First look at TypeDB 3 benchmarks](https://typedb.com/blog/first-look-at-typedb-3-benchmarks)
- [Loading baseline](https://github.com/flyingsilverfin/typedb-loading-baseline)
- [TypeQL paper, abstract only](https://doi.org/10.1145/3651611)
