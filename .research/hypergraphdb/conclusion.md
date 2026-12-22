# HyperGraphDB as a basis for DNA: conclusion

## Last updated

December 2026

## Question

Can DNA be built on HyperGraphDB, and if not, what should DNA's own store learn from it?

## Verdict

**Learn only.** Do not build DNA on HyperGraphDB.

Its model is the closest to DNA's of the systems this topic read. Everything is an atom, a link can join any
number of atoms, a link can be linked to, and types are atoms too. But the fit stops at the
shape of the data. Three things block reuse:

1. **It runs only inside a Java process, and one process at a time may write.** DNA wants
   TypeScript or Rust, and several agents writing at once. A service around it would solve
   both, but DNA would have to write that service, its protocol and its client (F5, F6).
2. **It has no history.** Replace overwrites, and remove cascades. Author time, world time,
   the change feed and staleness would all be DNA's own code (F2, F3, F7).
3. **The project is one person in slow maintenance, and correctness bugs in core were still
   being fixed in October 2026.** The last release was in 2016 (F9).

What would be left to reuse is an incidence index over a key-value store. That part is
small, and the paper describes it well enough to copy.

## Reference material

### Scores

| Item | Score | How, or why not |
| --- | --- | --- |
| S1 Links of any size, linkable | Native | Atoms with target tuples ([E01](evidence.md#claim-e01)) |
| S2 Named roles | Buildable | Targets have positions, not names. Fix a position per role in the link type, or make the role a target |
| S3 Reverse lookup by role | Buildable | "All links to X" is native. By position it filters the whole set, unless an index is registered per link type and position ([E04](evidence.md#claim-e04)) |
| S4 Immutable, minted identity | Buildable | UUIDs and distinct equal atoms are native. Immutability needs listeners that refuse replace and remove, and cascades skip the veto ([E05](evidence.md#claim-e05)) |
| S5 Latest value | Buildable | A datum per change plus a custom index |
| S6 Author and world time | Buildable | Nothing built in. Needs time datums and DNA's own indexes and queries |
| S7 Lists and rules | Buildable | Lists are links or subgraphs. Rules with stratified negation need an engine. The Prolog module does not work with concurrent transactions |
| S8 Derived and stale | Buildable | Links record what was read. The freshness logic is DNA's |
| S9 Change feed | Buildable | Events are in-process, are not stored, and may fire before commit. Needs a revision datum per transaction |
| S10 Erasure with tombstone | Buildable | Replace the value and keep the atom. Equal values share bytes, and the log keeps old bytes until it is cleaned (the last point is inferred) |
| S11 Aliases, external versions | Buildable | Ordinary atoms and links with an index on the native ID |
| S12 Several instances | Buildable | One database each, or subgraphs. Schema per subgraph is not enforced |
| S13 Embeds, no administration | Buildable | No server to run, but a Java 11 runtime must ship with DNA |
| S14 Several writing processes | Blocked | The default backend allows one writing process. Only a service in front of it helps. Sharing across machines has no finished replication |
| S15 TypeScript or Rust | Blocked | Java only, with no server protocol or client found. Only a service DNA writes would help |
| S16 Licence | Native | Apache 2.0. A stale LGPL file in core should be cleared up first |

Two native, twelve buildable, two blocked. "Buildable" here mostly means "DNA writes it".

### Findings

#### F1 The model matches DNA's shape, but not its rules

Atoms, n-ary links, links on links, and types as atoms all match
([E01](evidence.md#claim-e01)). Three rules differ. An atom's value and targets can be
replaced. Targets are ordered, not named by role. A type is built into every atom record,
where DNA attaches it. HyperGraphDB also separates an atom from its value, so two atoms can
share one value record ([E07](evidence.md#claim-e07)).

#### F2 Removing an atom silently changes or deletes what refers to it

By default, removal deletes every link to the atom, then every link to those links. The
other mode cuts the target out and shifts the later targets down, so a position no longer
means what it did ([E05](evidence.md#claim-e05)). A listener can refuse a removal, but the
cascade does not ask it. For DNA this is the strongest lesson: attached datums are the
history, so erasing content must never touch them, and roles must not depend on position.

#### F3 Replace keeps identity and loses history

The handle and incoming links survive, and the old value is gone
([E06](evidence.md#claim-e06)). It has had side effects too: replacing an atom could delete
another atom it referred to, or null the instances of a type
([E22](evidence.md#claim-e22)). A private fork added auditing and branching by changing how
every query, save and delete works ([E25](evidence.md#claim-e25)). History added later
reached into everything.

#### F4 Reads are index joins with a simple planner

Queries are condition trees built in Java, joined over sorted ID sets
([E02](evidence.md#claim-e02), [E03](evidence.md#claim-e03)). This suits "everything
attached to X of type T". There is no query language, no time dimension and no recursion
beyond traversal APIs. The planner orders by index size only.

#### F5 One process writes, and writers in it contend

The default backend, Berkeley DB Java Edition, permits one writing process
([E10](evidence.md#claim-e10)). Inside it, every commit takes one lock and conflicts are
retried ([E09](evidence.md#claim-e09)). A user with six writer threads in 2012 saw commits
grow from 1 to 3 ms to about 60 s, and one writer was about three times faster
([E19](evidence.md#claim-e19)). The code has changed since, and no newer figure was found.

Default durability survives a process crash but can lose recent commits when the operating
system or machine crashes ([E08](evidence.md#claim-e08)).

#### F6 It cannot be used from TypeScript or Rust without a new service

No client was found ([E29](evidence.md#claim-e29)). Running it beside DNA means shipping a
Java runtime and designing a protocol for atoms that are Java objects.

#### F7 There is no change feed and no working replication

Events are callbacks in the same process ([E22](evidence.md#claim-e22)). The peer to peer
log in the paper is unfinished in the source ([E26](evidence.md#claim-e26)).

#### F8 Bulk loading is its measured weakness

| Measured by | Date, version | Hardware | Result |
| --- | --- | --- | --- |
| UPC, independent ([E12](evidence.md#claim-e12)) | 2010 | 2 × Xeon E5410, 11 GB | 1k nodes loaded in 376.9 s (Neo4j 19.30 s). 32k and 1M nodes not loaded in 24 h |
| De Abreu et al., independent ([E13](evidence.md#claim-e13)) | 2013, 1.2 | 2 × Opteron 2218, 16 GB | Berlin10M not loaded in 24 h. Adjacency at least 10 times slower than the others |
| User ([E14](evidence.md#claim-e14)) | 2013 | i7-3840QM, 32 GB | About 7.15M edges after 16 h, tuned, transactions off |
| User ([E15](evidence.md#claim-e15)) | 2014 | Not given | 10M edges in over 10 h, 16 GB, then hung on open |
| Maintainer ([E17](evidence.md#claim-e17)) | 2015, 1.3 snapshot | Not given | 600k atoms in 2 min |
| Fork user ([E16](evidence.md#claim-e16)) | 2017, LMDB fork | Not given | 6.1 billion entries in production. No speed given |

No benchmark was found for version 1.3 or later by an outside party, for the LMDB or
RocksDB backends, or for DNA's own case of short writes with reads under 50 ms.

#### F9 The project is alive but thin

Master had 38 commits in 2023, none in 2025, and 4 in October 2026, not counting merges
([E23](evidence.md#claim-e23)). Those four fixed an incidence set that could return a link
belonging to another atom, backward joins that missed results, and a storage engine bug
that could invalidate the environment ([E21](evidence.md#claim-e21)). The fixes are good
news and also show how long such bugs stayed. The latest release is 1.3 from 2016
([E24](evidence.md#claim-e24)). The default storage engine has had no newer version on
Maven Central since 2018 ([E27](evidence.md#claim-e27)).

Known production users are the maintainer and Alain Picard's company, on a private fork
([E25](evidence.md#claim-e25)). The maintainer went on to lead the first version of Grakn,
now TypeDB, which is the nearest thing to a successor by the same person.

### What DNA should copy

- An incidence index as a required part of the store, kept in the same transaction as the
  link. Add the role to its key: (target, role, type) to link.
- Identity made locally, separate from content.
- Types, and index definitions, stored as ordinary datums.
- Small sorted ID sets, intersected smallest first.
- A narrow storage interface, so the engine can be changed.

### What DNA should avoid

- Delete by cascade, and roles by position.
- Overwriting in place, with history to be added later.
- Sharing stored bytes between equal values, because it complicates erasure.
- Binding stored data to one language's classes.
- An in-memory transaction layer above the engine's own. It ties correctness to one
  process, and several bugs above came from it.
- Unbounded retries, and events that fire before commit.
- One write per attached fact without batching. The slow loads suggest this cost, but no
  source isolated it (inferred).

## Confidence

High on the verdict. It rests on the source code, Oracle's documentation of the single
writer, and the maintainer's own words. High on the S14 and S15 blocks. Medium on
performance: the independent numbers agree but are 13 to 16 years old. Low on how the
current master behaves, because it was not run.

## Strongest support

- [E05](evidence.md#claim-e05), [E06](evidence.md#claim-e06): remove and replace, in code.
- [E10](evidence.md#claim-e10): one writing process.
- [E12](evidence.md#claim-e12), [E13](evidence.md#claim-e13): two independent benchmarks.
- [E25](evidence.md#claim-e25): "slow maintenance mode", in the maintainer's words.

## Strongest counterevidence

- A fork ran 6.1 billion entries in commercial production for years
  ([E16](evidence.md#claim-e16)). The model can scale with another engine and heavy work.
- Development resumed in October 2026 with careful fixes and tests
  ([E21](evidence.md#claim-e21)).
- DNA's one-service design would remove the multi-process block, at the price of a Java
  runtime and a protocol.

## Not supported

- That HyperGraphDB corrupts data on a crash. The best-known report was traced to the
  reporter's own code ([E20](evidence.md#claim-e20)). The other loss found had transactions
  switched off ([E18](evidence.md#claim-e18)).
- That it is abandoned.
- That the hypergraph model itself is slow. The benchmarks measured this implementation on
  ordinary graphs.

## Thin evidence

- No current benchmark, and none run here.
- The LMDB and RocksDB backends: read in outline only.
- Windows and macOS: not checked.
- The mailing list was searched by keyword, not read in full.

## Recheck triggers

- Version 2.0 is released, or a server or non-Java client appears.
- The fork with branching and auditing is published.
- DNA accepts a Java service as its core.
