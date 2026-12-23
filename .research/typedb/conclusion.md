# TypeDB as a basis for DNA: conclusion

## Last updated

December 2026

## Question

Should DNA reuse TypeDB 3 instead of its own layer on SQLite, and what should it learn from TypeDB either way? Scored against S1 to S16 in [the shared brief](../dna-store-fit/brief.md).

## Verdict

**Do not build DNA on TypeDB 3.15. Keep DNA's own layer on SQLite.** TypeDB's links are the closest match to DNA's of any living database found. Four things block reuse today:

1. **It always runs as a server.** The Linux server program is 74 MB, and DNA must ship as one file (D38). TypeDB's makers say they aim for an embedded version by the end of 2026. None was found ([E13](evidence.md#claim-e13)).
2. **Erased content stays on disk.** A deleted secret was still in the write-ahead log after cleanup and a restart (F5).
3. **The schema closes the network.** A role or type that was never declared cannot be used. DNA promises that it can (F3).
4. **It gave wrong answers here, without an error.** Two known bugs were reproduced on 3.15.0. One is in "not", which DNA needs for every correction (F4).

The first may change soon. The second and third are design choices in TypeDB, so an embedded release alone would not reverse this verdict.

## Reference material

### Scores against S1 to S16

N is native, B is buildable, X is blocked.

| | Score | Why |
| --- | --- | --- |
| S1 Links of any size, linkable | N | Shown. A link with no players is silently dropped (F2) |
| S2 Named roles | N | Role names are schema types, not data. Roles as datums must be built |
| S3 Reverse lookup by role | N | Shown, 1.2 ms median at 1 million facts |
| S4 Immutable, minted identity | B | Equal facts stay distinct. DNA must add its own ID and enforce "never changes" |
| S5 Latest value | B | Query, 0.9 ms median |
| S6 As of, both times | B | Query over DNA's own time fields. TypeDB's internal versions cannot be asked for |
| S7 Sets, stratified rules | B | Recursion and stratification are native, but "not" returned wrong answers (F4) |
| S8 Derived from, freshness | B | Links plus DNA's logic. Not run |
| S9 Feed from revision R | B | No native feed. DNA numbers its writes and must order them itself |
| S10 Real erasure | X | The log keeps the content, and no way to purge it was found |
| S11 Aliases, external datums | B | Ordinary links. Not run |
| S12 Several instances | B | One schema per database, and no links between databases |
| S13 Embeds, no administrator | B | A hidden server beside DNA. Fails D38's "one file" as released |
| S14 Many processes write | N | Through the server, truly concurrent |
| S15 TypeScript or Rust | N | Rust over gRPC, TypeScript over HTTP |
| S16 Licence | N | MPL 2.0, with a duty to point to the source |
| Full text (not in S1 to S16) | none | [Requested since 2024](https://github.com/typedb/typedb/issues/6996) |

PostgreSQL scored the same B on S13 for the same reason, in [dna-store-fit](../dna-store-fit/conclusion.md).

### Measured here

TypeDB CE 3.15.0 on a Ryzen 9 5900XT under WSL2, 2026-12-22, by this research. **Storage was memory (tmpfs), so no figure shows the cost of flushing to a disk.** The server was held to 4 logical CPUs. Other work kept the machine busy (load average 8 to 33). Times are from a Python client and include the trip to the server.

| Median / 99th percentile, ms | 1 million facts | 3 million facts |
| --- | --- | --- |
| Everything attached to X, by role (10 rows) | 1.21 / 3.05 | 1.48 / 4.50 |
| Latest value of a field | 0.85 / 2.11 | 1.09 / 3.59 |
| Latest value as of a revision | 0.71 / 1.69 | 1.62 / 4.94 |
| State with "not corrected" | 1.15 / 2.64 | 2.39 / 6.18 |
| Page of 1,000 changes | 14.5 / 21.2 | 30.5 / 55.7 |
| Newest fact on a field used by 5% of all facts | 306 / 351 | 1,258 / 1,459 |

| Load and writes | Result |
| --- | --- |
| Load 1 million facts, 6 connections | 57 s, 17,600 facts/s, 817 MB after also loading 100,000 notes |
| Load 3 million facts, 6 connections | 128 s, 23,400 facts/s |
| Load 300,000 facts, 1 connection | 9,900 facts/s |
| One fact per commit, 1, 8 and 32 clients | 303, 1,192 and 2,038 commits/s, longest wait 113, 22 and 71 ms, no errors, none lost |
| 8 clients changing the same value | 169 commits/s, 9,637 of 11,326 attempts refused |
| 8 clients attaching to the same datum | 1,577 commits/s, none refused |
| Walk 1,000 replies in one chain | 49 / 58 ms |
| Start the server | 0.7 to 1.5 s |
| Kill the server under 8 writers | none of 2,640 confirmed commits lost |

SQLite on the same machine read everything attached to X in 0.03 ms and loaded 124,000 datums/s, in one process with a different data shape ([dna-store-fit](../dna-store-fit/conclusion.md)). Treat the gap as rough: TypeDB's times include a client and server, and its CPUs were capped.

## Findings

### F1 Relations match DNA's links, and equal facts stay distinct

Two facts with the same subject, field and content kept separate identities. A note attached to a fact, and a note attached to that note, both worked. Asking for everything attached to a fact returned the role as well ([E01](evidence.md#claim-e01)).

**Values are different.** An attribute is identified by its value, so both facts pointed at one shared "red". An attribute cannot own anything or play a role. This does no harm if every fact is a relation, and it rules out storing a DNA value as something to attach to.

TypeDB's own ID for an instance cannot be chosen by the writer. DNA would add its own key.

### F2 A link can be changed later, and can vanish without an error

Players can be added to or removed from an existing relation. DNA forbids that (O56) and would have to enforce it itself.

A relation with no players was accepted, the commit succeeded, and the relation was gone. Deleting the only thing a note was about deleted the note too ([E02](evidence.md#claim-e02)). So a DNA datum with no connections must be an entity, and one kind of thing becomes two.

### F3 The schema must come first, and adding a role is costly

Undeclared types and roles were refused ([E03](evidence.md#claim-e03)). Adding a new type took 5 to 23 ms. Adding a role to a relation with 1 million facts took 8 to 10 s in three runs. In the two runs with a second writer, it waited about 8 s. Changing a value type with data present was refused.

A generic schema would avoid this, with one relation joining a datum, a role datum and a target. It would also give up the type checking and role lookup that make TypeDB worth using. That is a judgement; it was not measured.

### F4 Two silent wrong answers were reproduced on the current release

- **"Not" dropped a correct row.** With 65 or more linked rows, a query with `not` over two relations returned nothing where one row was right. It answered correctly just after the commit and wrongly a second later. A fix reached the main branch on 2026-12-17. It is in no release, nor in the 3.16.0-rc1 preview ([E04](evidence.md#claim-e04)).
- **Two writers left a link half found.** Each added a different player to the same relation. Both commits succeeded. Asking for both players together then missed the relation, 20 times out of 20. The maintainers marked it a blocker on 2026-12-18, and it is open ([E05](evidence.md#claim-e05)).

DNA writes a link once, so it should not meet the second bug (inferred). It would meet the first: "facts with no correction by a voice that counts" is a `not` over several links.

### F5 Deleted content stays in the log

With cleanup turned on, a deleted 32-character secret was still in the write-ahead log after 212 seconds and a restart, in four 8-byte pieces. Its first 8 characters were also in the storage files and checkpoints. The code only ever cuts the log's newest end, during recovery. The remaining route is to export to a new database and delete the old one, which was not tested ([E06](evidence.md#claim-e06)).

### F6 Rules are the part to copy

TypeDB 3 replaced rules with functions. It refuses a function that reaches itself through a `not` or a count, when the function is defined, and names the cycle ([E07](evidence.md#claim-e07)). DNA's spec has the same rule. Recursion runs with remembered partial answers, so cycles in the data end. Deep recursion can still overflow the stack and stop the server ([typedb#7659](https://github.com/typedb/typedb/issues/7659)).

### F7 History exists inside, but cannot be asked for

Every key carries a commit number, and old versions are kept unless cleanup is turned on. No query can open an earlier version; users [asked for it in 2025](https://github.com/typedb/typedb/issues/7554). There is no change feed ([typedb#8019](https://github.com/typedb/typedb/issues/8019)). TypeDB's own [December 2026 article](https://typedb.com/blog/bitemporal-relations-in-typedb-generalizing-to-relationships) models both kinds of time with ordinary fields on the relation, as DNA would ([E08](evidence.md#claim-e08)).

### F8 Concurrent writing is good, with weaker isolation than SQLite

Writers did not block each other, and shared flushes. Isolation is snapshot only: two transactions that each checked the other's flag both committed and cleared both ([E09](evidence.md#claim-e09)). A rule such as "a correction may name only earlier datums" would need care. SQLite's single writer does not have this problem.

### What DNA should copy

- The check for cycles through "not" and counts when a rule is saved, with an error that names the cycle.
- Remembering partial answers when a rule is recursive.
- Lookup by role as a first-class index, with the role in the key.
- One shared flush for many commits, which D32 already plans.
- Naming which roles identify a timeline, from its article on two kinds of time.

### What DNA should avoid

- Dropping a datum that connects nothing.
- Making roles part of a schema that must be changed first.
- Keeping a second index that a concurrent write can leave incomplete (D30 already guards this).
- Letting timing choose between query plans without testing that they agree. DNA should run each question two ways in its tests.
- Usage and error reports on by default, and listening on every network address by default. TypeDB does both.

## Confidence

- **High:** the wrong answers, the dropped relations, the refused undeclared roles, the content left in the log, and that 3.15.0 ships as a server.
- **Medium:** the speed figures. The machine was busy, and storage was memory.
- **Medium:** that an embedded version would not change the verdict. It rests on F3 and F5 staying as they are.

## Strongest support

- Local runs of 3.15.0: [E02](evidence.md#claim-e02), [E04](evidence.md#claim-e04), [E05](evidence.md#claim-e05), [E06](evidence.md#claim-e06).

## Strongest counterevidence

- TypeDB answers every small question in a few milliseconds, well inside the 50 ms goal, and handled 32 writers better than SQLite's longest waits did.
- Its links, role lookup and stratified recursion are finished work that DNA must write.
- Bugs are fixed quickly: the "not" bug took five weeks from report to fix.
- An embedded version is a stated aim ([E13](evidence.md#claim-e13)).

## Not supported

- Any claim about writes on a real disk.
- Any claim about 10 million facts or more. The largest run here was 3 million.
- That TypeDB is slower than SQLite by a given factor.

## Thin evidence

- The full PERA paper could not be read. The publisher refused the download. Its abstract and TypeDB's own course were used ([E12](evidence.md#claim-e12)).
- No independent production report of TypeDB 3 was found.
- Windows and macOS builds exist but were not run.
- TypeDB's Rust code is split into libraries that might be linked directly. They are not published as packages, and this was not built or tried.

## Recheck triggers

- An embedded TypeDB is released.
- A release can purge content from the log.
- A role can be used without a schema change.
- The fixes for [typedb#8061](https://github.com/typedb/typedb/issues/8061) and [typedb#8122](https://github.com/typedb/typedb/issues/8122) are released.
