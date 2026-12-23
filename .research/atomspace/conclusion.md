# AtomSpace as a basis for DNA: conclusion

## Last updated

December 2026

## Question

Can DNA be built on OpenCog's AtomSpace, in its classic form or in its Hyperon forms? If not,
what should DNA learn from it? The model and the requirements S1 to S16 are in
[the shared brief](../dna-store-fit/brief.md).

## Verdict

Learn only, for all four candidates. DNA should not be built on any of them.

| Candidate | Verdict | Main blocker |
| --- | --- | --- |
| Classic AtomSpace (C++) | Learn only | No packaged install, one process per database file, no transactions, content identity |
| Hyperon, in-process space (Rust, `hyperon` on PyPI) | Learn only | No persistence, and it aborts on ordinary queries at under 1,000 atoms |
| MORK (Rust) | Learn only | No licence file on `main`, no durable writes, set semantics |
| Distributed AtomSpace, DAS (C++) | Learn only | Needs Redis, MongoDB and several services |

The model is the closest part. AtomSpace shows that links to links, an incoming index and
queries stored as data work together in one store. The identity rule is the opposite of
DNA's. DNA can get round it, but then the store's main feature works against DNA.

The strongest reasons not to reuse are practical. They would hold even if the models matched.

## Reference material

### Scores

N is native, B is buildable, X is blocked. The notes under the table say how or why.

| | Requirement | Classic | Hyperon in-process | MORK | DAS |
| --- | --- | --- | --- | --- | --- |
| S1 | Links to links, any arity | N | N | N | N |
| S2 | Named roles | B | B | B | B |
| S3 | Reverse lookup by role | N, role is B | B, scans | B, extra copies | N, role is B |
| S4 | Minted identity, equals distinct | B, by wrapper | B, by wrapper | B, by wrapper | B, by wrapper |
| S5 | Latest value | B | B | B | B |
| S6 | As of, two times | B, no time index | B, no time index | B, no time index | B, no time index |
| S7 | Sets and stratified rules | B | B | B | B |
| S8 | Derived-from and freshness | B | B | B | B |
| S9 | Change feed from revision R | B, own log | B, own log | B, own log | B, own log |
| S10 | Erasure with a tombstone | B | B, no disk copy | B | B |
| S11 | Aliases and version stamps | B | B | B | B |
| S12 | Several instances and schemas | B | B | B | B |
| S13 | Embeds, three systems, no server | X | X | X | X |
| S14 | Several processes write at once | B, through a server | X | B, through a server | B, single writer per atom |
| S15 | TypeScript or Rust | B, WebSocket | B, Rust by git | N, Rust nightly | B, services |
| S16 | Licence | B, needs advice | N, MIT | X | N, Apache-2.0 |

Where the scores come from. A B that cites no evidence is our reading of the model, not
something we built.

- **S1.** All four hold an expression as a child of another expression.
- **S2.** Children are positional. A role has to be a wrapper such as `(from A)`, or a
  predicate atom. We tested the wrapper form in Hyperon ([E09]).
- **S3.** Classic keeps an incoming set for each atom, grouped by type ([E01], [E03]). DAS has
  an incoming-set query ([E16]). The Hyperon and MORK tries start at the first child, so a
  lookup by a later child widens into a scan ([E10], [E14]). MORK would need each datum
  written again in another order.
- **S4.** See F1.
- **S5.** Classic's `StateLink` gives the latest value, but it removes the old link ([E05]).
  DNA would keep every value and query for the newest.
- **S6.** Times can be atoms. We found no time or range index in any of the four. Frames give
  one line of versions, not two time axes ([E06]).
- **S7.** All have rules and pattern queries. We found no stratification check, so DNA would
  add it.
- **S8.** The links are easy. Nothing tracks freshness.
- **S9.** Classic removed its add and remove signals in 2022 ([E05]). Hyperon has in-process
  observers with no revision number ([E11]). DNA would write its own log.
- **S10.** Deletion works, but content identity means the ID and the content are one thing. A
  tombstone needs the wrapper from S4. Bytes stay in RocksDB files until compaction.
- **S11, S12.** Plain modelling on top of links and separate spaces.
- **S13.** Classic is built from source with cogutil, Guile and RocksDB ([E07]). Hyperon
  installs easily on all three systems but stores nothing on disk ([E08], [E11]). MORK needs
  a nightly compiler and writes snapshots ([E12]). DAS needs Docker, Redis and MongoDB ([E15]).
- **S14.** RocksDB storage allows one executable at a time; CogServer shares it over a network
  ([E04], [E07]). DAS says merging adds assume one writer for each atom ([E16]).
- **S15.** Hyperon's crates are not on crates.io ([E08]). CogServer offers JSON over WebSocket.
- **S16.** Classic is AGPL with a linking exception ([E02]). MORK's `main` has no licence file
  ([E13]).

Sharing across machines: classic does it with CogServer and storage proxies, DAS with its
service bus. Content identity helps both, because two machines name equal atoms the same way
with no coordination. DNA would need IDs that do not collide, such as random or
machine-prefixed ones, and a rule for merging logs.

### Findings

**F1. Two equal links cannot be told apart in any of the four.**

- Classic compares links by content, and adding a duplicate returns the first one ([E01]).
- MORK is a set of paths. DAS names an atom by the MD5 of its content ([E12], [E16]).
- Hyperon looks different but is not. It keeps a duplicate counter on one stored atom. We added
  the same link twice and got it back twice, but a datum attached to "it" attached to the
  content, not to either copy ([E09]).

The workaround works in all of them: put a minted ID inside the content, as in
`(d id1 (cites (from A) (to B)))`. We tested this in Hyperon. Two equal claims stayed distinct,
and an author was attached to only one ([E09]). The cost is an extra level on every datum and
every pattern. The store also no longer removes duplicates for you.

A second classic workaround is to put equal links in different frames. It fails for DNA,
because a lookup returns only the shallowest copy ([E06]).

**F2. The case against minted IDs is about coordination, and DNA can answer it.** Vepstas
gives four objections: ID collisions, a central issuer, a mapping service, and hash size
([E03]). Random 128-bit IDs remove the first two in practice (our inference). The mapping is
the store itself. The part that holds is that independent writers of the same fact do not
converge. DNA wants that, because two people making the same claim are two events. DNA still
needs a content hash as an index, to find likely duplicates.

**F3. The split between Atoms and Values was made for cost, and it cost queryability.** The
stated reasons are that an immutable atom is awkward for changing numbers, and that a back
pointer for every number wastes memory. The stated price is that Values can be searched only by
brute force ([E03]). Values are also overwritten with no history. For DNA:

- A value kept inline must still be a datum in the model. The inline form is a storage choice,
  as the brief says (O54).
- Decide which fields get an index when they are stored inline. AtomSpace shows what happens
  when none do.
- Do not give inline fields a second, mutable set of rules.

**F4. Queries as data work.** Classic stores queries as links and can also search for the
queries that match a given answer ([E02]). In Hyperon we stored a pattern as an atom, read it
back, and ran it ([E09]). DNA can copy this. Two cautions:

- Query variables must be marked as variables. In classic, a stored state query shows up beside
  the real state ([E05]).
- No candidate records what a stored answer read. DNA has to add that for S8.

**F5. Frames are the best idea here for scope, and a poor fit for as-of reads.** A frame is a
layer of additions, changes and deletions over one or more parents. RocksDB stores the whole
graph of layers ([E04], [E06]). It suits scope and drafts. It does not suit time:

- Lookup walks down the layers, so its cost grows with depth.
- The incoming set of an atom covered in an upper layer comes back empty.
- One chain is one time axis, and DNA needs two.

**F6. The RocksDB backend shows the danger of many separate writes.** Storing one link is
several independent `Put` calls, with no batch, no transaction and no synced write. The link
record goes in before its reverse index entries. A later store finds the link and returns
early ([E04]). So a crash between those writes would leave a link that reverse lookup never
finds, and storing it again would not repair it. That failure is inferred from the code. We did
not reproduce it. DNA should write a datum and all its index entries in one transaction.

**F7. The released Hyperon space fails far below DNA's scale.** On a clean install of `hyperon`
0.2.10, a reverse query aborted the Python process at 700 datums, and still worked at 400.
Counting atoms aborted at 350 in another data shape. Versions 0.2.8 and 0.2.9 failed in the
same way ([E10]). Two public issues report the same area, open since March and May 2026. The
repository has had no commit since 11 February 2026 ([E08], [E10]).

**F8. A trie needs one ordering for each way you read.** MORK is fast on a known prefix. A
third-party bridge measured a query on the last argument at 47 times native cost with 500 atoms
and 612 times with 8,000 ([E14]). DNA reads mostly in reverse, so it needs a reverse index,
not one clever order.

### What to copy and what to avoid

| Copy | Avoid |
| --- | --- |
| An incoming index for every datum, grouped by role | Content as identity |
| Immutable datums, so readers need no locks | A second, mutable kind of data beside them |
| Queries stored as ordinary datums | "Latest" kept by deleting the previous value |
| Layers over a base, for scope and drafts | Layers as the way to read the past |
| RocksDB key prefixes that keep one datum's facts together | Index entries written outside the datum's transaction |
| A small storage interface with several backends | Silent limits, such as MORK cutting symbols at 63 bytes |

### Performance numbers

| Number | Who, when, hardware |
| --- | --- |
| Classic, in memory: 1.31 million node adds, 229,000 link adds and 11.0 million incoming-set reads per second | Vepstas, 15 December 2026, Ryzen 9 9950X, 128 GB. Best of five, micro-benchmark ([E17]) |
| Classic, in memory: 852 bytes per atom, cut to about 759 by sharing locks | Vepstas, 25 August 2025, 5.5 million atoms, machine "fanny" ([E17]) |
| Classic: 681 gene triangle queries in 19.8 s total | Vepstas, December 2026, Ryzen 9 9950X ([E17]) |
| Classic: eight threads give 4.9 times one thread, 48 give 5.7 times | Same log and machine, a related benchmark. Vepstas blames contention on shared reference counts ([E17]) |
| Hyperon 0.2.10: 7.8 ms to add 400 datums; reverse query 0.125 ms at 100 datums and 0.325 ms at 400 | This research, December 2026, Ryzen 9 5900XT, WSL2, through Python ([E10]) |
| MORK against a native space: 2.2 times on writes, 10 times on first argument, 612 times on last argument at 8,000 atoms | MesTTo, 28 August 2026, instruction counts, hardware not noted ([E14]) |
| DAS: 300 million atoms on five servers | Hyperon paper, 2023. Only says response times were "encouraging" ([E18]) |

We found no published figure for RocksDB store or load rates, for crash recovery, or for DAS
latency. MORK's "thousands to millions of times" is a statement of potential, not a
measurement ([E12]).

DNA's estimate of 10 million datums would need more than 7.6 GB of memory in classic at 759
bytes per atom. That is inferred, and low, because one DNA datum becomes several atoms.

### Health

| | Last commit | Commits in the past year | Last release | Who |
| --- | --- | --- | --- | --- |
| Classic core | 19 December 2026 | 665 | Tag v5.0.3-stable, no GitHub release | One person made 664 |
| Classic RocksDB backend | 15 December 2026 | 47 | README says 1.6.1 | One person |
| Hyperon | 11 February 2026 | 63 | 0.2.10, 11 February 2026 | Two people |
| MORK | 17 December 2026 | 181 | None | Eleven commit names, several of them aliases |
| DAS | 18 December 2026 | 1,467 | 1.5.1-1, 18 December 2026 | A funded team |

The core moves fast. It removed TruthValues, once a central feature, in October 2025, and one
October 2025 commit made a query benchmark 1.6 times slower until December 2026 ([E17], [E19]).

## Confidence

High on the verdicts. Each rests on source code, licence files or a crash we reproduced.
High on F1 and F7. Medium-high on F3 and F5, which rest on the author's own design notes.
Medium on F6, whose failure case is inferred. Medium on the B scores, which we did not build.

## Strongest support

- [E10]: the Hyperon abort, reproduced here on three releases and reported by two other users.
- [E01], [E09], [E12], [E16]: identity by content, read in the code of all four and tested in one.
- [E04]: single-process RocksDB storage, stated in its README, and unbatched writes, read in code.
- [E13]: MORK's missing licence, checked against its files and its issue tracker.

## Strongest counterevidence

- Classic is mature and active, and its in-memory speed is far beyond DNA's needs ([E17]).
- The ID wrapper works, so content identity alone does not block DNA ([E09]).
- The classic README says RocksDB storage has processed tens of millions of atoms in at least
  one major project ([E04]).
- MeTTaScript, a pure TypeScript MeTTa under MIT, removes the language barrier and has a space
  whose versions are values. It is in memory, about six months old, and by one author ([E20]).

## Not supported

- That any candidate loses data in practice. We found no such report, and F6 is inferred.
- That content identity is wrong in general. It suits shared knowledge, where equal facts should
  merge.
- That AGPL blocks DNA. The linking exception may allow it. That is a question for a lawyer.

## Thin evidence

- Real users. We found no independent production user of any candidate. The classic RocksDB README
  mentions "at least one major project" without naming it.
- The OpenCog wiki did not resolve, and the archive could not be reached. Classic claims rest on
  the repositories instead.
- Classic, MORK and DAS were read, not run.
- MORK's bridge numbers come from one outside author who also writes a competing engine.

## Recheck triggers

- MORK's `main` gains a licence and durable writes.
- Hyperon releases a version after 0.2.10 that fixes issues 1076 and 1079.
- Classic ships packaged builds, or its RocksDB backend adopts write batches.
- DNA drops minted identity, which would remove F1 as a cost.
