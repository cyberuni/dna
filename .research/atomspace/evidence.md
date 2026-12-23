# Evidence

All entries were gathered on 22 December 2026. Repository revisions are listed in [topic.md](topic.md).

## Claim E01: Classic atoms are identified by content

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Link.cc and AtomTable.cc
- URL: https://github.com/opencog/atomspace/blob/master/opencog/atomspace/AtomTable.cc
- Type: source code

Notes:
- `Link::operator==` compares hash, type and outgoing set. `AtomSpace::add` first calls `check`, and returns the existing atom when one is found, copying Values onto it.
- Read at cf3ef45d5c. Not run.
- Supports F1. Agrees with [dna-prior-art E43](../dna-prior-art/evidence.md).

## Claim E02: Classic is AGPL with a linking exception, and stores queries as graphs

Date: 2026-12-22
Status: mixed
Confidence: high

Source:
- Label: AtomSpace README and LICENSE
- URL: https://github.com/opencog/atomspace/blob/master/LICENSE
- Type: licence, official docs

Notes:
- The exception permits linking with independent modules under other licences. A modified library stays AGPL. This is a reading, not legal advice.
- The README says searches can be stored and that DualLink finds the queries an answer satisfies. Supports F4. Documentation only.

## Claim E03: Why atoms are immutable, why UUIDs are rejected, and why Values exist

Date: 2026-12-22
Status: mixed
Confidence: high

Source:
- Label: Vepstas, Graphs, Metagraphs, RAM, CPU, sections 6.2, 7 and 9.4
- URL: https://github.com/opencog/atomspace/blob/master/opencog/sheaf/docs/ram-cpu.pdf
- Type: paper

Notes:
- Section 6.2 objects to UUIDs on collision, central issue, hash size and the mapping service.
- Section 7 argues that editing a shared tree forces a decision for every tree that contains it, and that immutable trees can be read without locks.
- Section 9.4 says attributes regain mutability and save memory by dropping back pointers, and that they "are no longer searchable" except by brute force.
- Author's reasoning, not a measurement. Supports F2 and F3.

## Claim E04: The RocksDB backend is single-process and writes without batches

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: atomspace-rocks README and RocksIO.cc
- URL: https://github.com/opencog/atomspace-rocks/blob/master/opencog/persist/rocks/RocksIO.cc
- Type: source code, official docs

Notes:
- README: "only one running AtomSpace executable can connect to it at any given moment". It claims use on tens of millions of atoms in at least one major project.
- Every write uses default `WriteOptions()`. A search for WriteBatch, Transaction and sync options found none. By RocksDB's defaults this means the log is not synced on each write.
- `writeAtom` puts the `l@` and `a@` records, then recurses to write `i@` incoming entries. If the `l@` record exists it returns early. `checkdb` looks for orphaned Values and frame faults, not missing incoming entries.
- The lost reverse entry after a crash is inferred. It was not reproduced. Supports F6.
- The Postgres backend is marked deprecated in its own README.

## Claim E05: StateLink deletes the old state, and change signals were removed

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: StateLink.cc, state.scm and git log
- URL: https://github.com/opencog/atomspace/blob/master/opencog/atoms/grant/StateLink.cc
- Type: source code

Notes:
- `StateLink::install` swaps in the new link and extracts the old one.
- The example shows a stored query with a variable appearing beside the real state.
- Commits of 19 May 2022 remove the last of the add and remove signals.

## Claim E06: Frames are layered change sets with known traversal gaps

Date: 2026-12-22
Status: mixed
Confidence: high

Source:
- Label: README-DeepSpace.md, AtomTable.cc and space-frames.scm
- URL: https://github.com/opencog/atomspace/blob/master/opencog/atomspace/README-DeepSpace.md
- Type: design notes, source code

Notes:
- The notes ask for stacks of at least 3,000 layers. They say lookup should be constant in depth and is not. `lookupHide` walks the layers and returns the shallowest copy.
- An atom covered in an upper layer has an empty incoming set there. The notes call this a surprise left to the user, because fixes cost too much speed.
- The example warns that frames can have a significant effect on performance. Supports F5.

## Claim E07: Classic needs a source build and shares data through CogServer

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: pyproject.toml, atomspace-cog and CogServer READMEs
- URL: https://github.com/opencog/atomspace-cog
- Type: official docs

Notes:
- Building needs cogutil, Boost, Guile, CMake and cxxtest. No packaged build was found.
- The CMake file has a macOS section. No mention of Windows was found.
- CogServer offers JSON over WebSocket and an MCP interface. The network storage client lacks frame support.

## Claim E08: Hyperon is MIT, installs easily and has been quiet since February 2026

Date: 2026-12-22
Status: mixed
Confidence: high

Source:
- Label: PyPI and GitHub
- URL: https://pypi.org/project/hyperon/
- Type: package registry, commit history

Notes:
- 0.2.10 was uploaded on 11 February 2026, with wheels for Linux, macOS and Windows. It installed cleanly with uv.
- The last commit on `main` is the same day. 192 issues and pull requests are open.
- `hyperon`, `hyperon-space` and `hyperon-atom` are not on crates.io.
- The README calls the project "active pre-alpha".

## Claim E09: Hyperon counts equal atoms but does not distinguish them

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Our test of hyperon 0.2.10, and trie.rs
- URL: https://github.com/trueagi-io/hyperon-experimental/blob/main/hyperon-space/src/index/trie.rs
- Type: own test, source code

Notes:
- Adding `(cites A B)` twice returned it twice. Removing it once left one. The code keeps a duplicate counter on a leaf.
- `(author (cites A B) agent1)` attaches to the content, not to a copy.
- With wrappers `(d id1 ...)` and `(d id2 ...)` both stayed, and an author attached to id1 only.
- A pattern stored as `(query q1 ...)` was read back and run, and returned both datums.
- Run on 22 December 2026 with Python 3.11. Supports F1 and F4.

## Claim E10: Hyperon's space aborts at under 1,000 atoms

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Our test, and hyperon-experimental issues 1076 and 1079
- URL: https://github.com/trueagi-io/hyperon-experimental/issues/1076
- Type: own test, issue thread

Notes:
- Panic: `trie.rs:179:71`, `Option::unwrap()` on a `None` value. It aborts the Python process.
- Datums shaped `(d id (about x) (role r))`: a reverse query worked at 400 and aborted at 700, 1,000 and 10,000. A lookup by full ID prefix kept working at 10,000.
- Flat four-symbol atoms: `atom_count` worked at 300 and aborted at 350. A different nested shape worked at 500 and aborted at 1,000. So the limit depends on shape.
- 0.2.8 and 0.2.9 also aborted.
- Before the abort, reverse query time rose from 0.125 ms at 100 datums to 0.325 ms at 400. Machine: Ryzen 9 5900XT, 32 GB, WSL2.
- [Issue 1079](https://github.com/trueagi-io/hyperon-experimental/issues/1079) reports a 14% undercount at 1,500 atoms from Rust. Both issues are open. Supports F7.

## Claim E11: Hyperon's space is in memory with in-process observers

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: hyperon-space source
- URL: https://github.com/trueagi-io/hyperon-experimental/blob/main/hyperon-space/src/lib.rs
- Type: source code

Notes:
- Observers receive add, remove and replace events. They use `Rc` and `RefCell`, so they are not shared across threads. There is no revision number.
- A search of the space code for persistence found none.
- [Issue 901](https://github.com/trueagi-io/hyperon-experimental/issues/901) asks for forkable spaces, so Hyperon has no equal of frames.

## Claim E12: MORK is an in-memory path set with explicit snapshots

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: MORK README and kernel/src/space.rs
- URL: https://github.com/trueagi-io/MORK/blob/main/kernel/src/space.rs
- Type: source code

Notes:
- Atoms are byte paths with an empty value, so equal expressions are one path.
- `backup_tree` and `restore_tree` dump and reload whole trees. A search of the kernel for a write-ahead log or fsync found none.
- It needs a nightly compiler. The HTTP server is on a `server` branch last changed on 8 May 2026.
- The README's speedup is worded as potential.

## Claim E13: MORK has no licence on main and cuts long symbols

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: MORK issues 2 and 155, and repository files
- URL: https://github.com/trueagi-io/MORK/issues/155
- Type: issue thread, source code

Notes:
- A maintainer closed [issue 2](https://github.com/trueagi-io/MORK/issues/2) in May 2025 saying it is under MIT. A user then asked for the licence on `main`. None is there. An Apache 2.0 file exists on `old_main`.
- PathMap, its trie library, is MIT and published on crates.io.
- Issue 155 shows two names merging after 63 bytes. The maintainer says longer symbols are unsupported. At f54d73a458 a debug build asserts, and a release build cuts and counts.

## Claim E14: MORK is slow when only a late argument is known

Date: 2026-12-22
Status: supports
Confidence: medium

Source:
- Label: MeTTa-MORK README
- URL: https://github.com/MesTTo/MeTTa-MORK
- Type: benchmark

Notes:
- Instruction counts against a native space, 28 August 2026: writes 2.2 to 2.3 times; first argument bound about 10 times; last argument bound 47, 134 and 612 times at 500, 2,000 and 8,000 atoms.
- One author, who also maintains rival engines. The numbers include the cost of the bridge. The README lines we read name no hardware.

## Claim E15: DAS is a group of services

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: DAS README and das-cli README
- URL: https://github.com/singnet/das
- Type: official docs

Notes:
- `das-cli db start` starts Redis and MongoDB. An attention broker and query engine also run. The other agents are optional.
- The tools need Docker for the commands that use containers. The licence is Apache-2.0.

## Claim E16: DAS names atoms by MD5 and assumes one writer when merging

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: expression_hasher.cc and AtomDB.h
- URL: https://github.com/singnet/das/blob/master/src/atomdb/AtomDB.h
- Type: source code

Notes:
- Handles are MD5 hashes of type and content.
- Adding an atom that exists replaces it unless a merger is given.
- The interface says merge-enabled adds "assume a single writer per handle", and that part of a batch may already be applied when an error is thrown.
- It has `query_for_incoming_set`.

## Claim E17: Classic benchmark logs

Date: 2026-12-22
Status: mixed
Confidence: medium

Source:
- Label: opencog/benchmark diaries
- URL: https://github.com/opencog/benchmark/blob/master/atomspace/diary.txt
- Type: benchmark

Notes:
- 15 December 2026, Ryzen 9 9950X: addNode 1,310, addLink 229 and getIncomingSet 11,000 thousand operations per second. Best of five.
- 25 August 2025, 5,545,812 atoms: 852 bytes per atom with `std::set`, 759 with shared locks and a sparse set.
- 2 October 2015: removing UUIDs from handles took addLink from 84.3 to 73.5 thousand per second. The author suggests comparing UUIDs had been cheaper.
- December 2026, query-loop diary: 681 triangle queries in 19.8 to 21.4 s; 4.92 times speedup at 8 threads and 5.68 at 48.
- The same diary traces a 1.6 times slowdown to a commit of 20 October 2025.
- All by the author. Another diary in the repository warns that its micro-benchmarks are wrong, so we did not use those.

## Claim E18: DAS was tried with 300 million atoms

Date: 2026-12-22
Status: supports
Confidence: low

Source:
- Label: OpenCog Hyperon paper
- URL: https://arxiv.org/abs/2310.18318
- Type: paper

Notes:
- Five servers: three for Redis, one for MongoDB, one for DAS. It says response time for typical queries was "encouraging" and gives no figure.

## Claim E19: Commit activity and maintainers

Date: 2026-12-22
Status: mixed
Confidence: high

Source:
- Label: Git history of each repository
- URL: https://github.com/opencog/atomspace/commits/master
- Type: commit history

Notes:
- Counts are for 22 December 2025 to 22 December 2026 on the default branch, merges included.
- Classic: 665, of which 664 are by Linas Vepstas under two spellings. 185 fall in December 2026, many named as numbered bug fixes.
- TruthValues were removed in October 2025.

## Claim E20: MeTTaScript is a TypeScript MeTTa with versioned spaces

Date: 2026-12-22
Status: mixed
Confidence: medium

Source:
- Label: MeTTaScript README and persistent-space.ts
- URL: https://github.com/MesTTo/MeTTaScript
- Type: source code

Notes:
- MIT, pure TypeScript, version 3.4.0 of 5 August 2026. First commit 28 June 2026. One author.
- `PersistentSpace` makes each version an immutable value with a constant-time snapshot. Here "persistent" means shared structure in memory, not disk.
- Each stored atom gets an ID that is never reused, a small sign that minted IDs and MeTTa can live together (inferred).
- Read only, not run.
