# AtomSpace as a basis for DNA (December 2026)

## Question

Can DNA be built on OpenCog's AtomSpace, classic or Hyperon, and if not, what should it learn?

## Scope

In scope: the classic C++ AtomSpace with its storage backends, and Hyperon's in-process space,
MORK and the Distributed AtomSpace (DAS). Each is scored against S1 to S16 in
[the shared brief](../dna-store-fit/brief.md).

Out of scope: AI features such as attention allocation, and choosing DNA's final store. Known
background is in [dna-prior-art](../dna-prior-art/conclusion.md), entry E43.

## Source angles

- Source code of each candidate, cloned on 22 December 2026
- The author's design notes and paper
- Benchmark logs, with their machines and dates
- Issue trackers, releases and commit history
- Small tests of the released Hyperon package

## Findings

F1 to F8 are in [conclusion.md](conclusion.md). This section answers the six questions.

### 1. How each works

- **Classic.** Atoms live in memory. A Node has a type and a name. A Link has a type and an
  ordered list of atoms. Each atom keeps an incoming set and a mutable key-value map of Values.
  A type index finds atoms by content ([E01], [E03]). Queries are links, run by a graph walk that
  starts anywhere, thanks to incoming sets. Operations are thread-safe one at a time. There are
  no transactions. Storage is a separate step, through a StorageNode ([E04]).
- **Hyperon.** A space holds expressions in a trie, in memory. Queries unify patterns. A counter
  marks duplicates ([E09], [E11]).
- **MORK.** A space is a set of byte paths in a PathMap trie. Programs are pattern and template
  transforms over it. Disk use is explicit backup and restore ([E12]).
- **DAS.** Several services around an AtomDB, usually Redis for indexes and MongoDB for atoms.
  Handles are MD5 hashes ([E15], [E16]).

### 2. Performance

See the table in the conclusion. Every number found was measured by an author of the software or
of a rival, except our own Hyperon test.

### 3. Health

See the table in the conclusion. Data-integrity items worth knowing:

- Hyperon [#1076](https://github.com/trueagi-io/hyperon-experimental/issues/1076) and
  [#1079](https://github.com/trueagi-io/hyperon-experimental/issues/1079): crash and undercount, open.
- MORK [#155](https://github.com/trueagi-io/MORK/issues/155): symbols over 63 bytes cut silently,
  so different names merge. Closed on 17 December 2026. The code we read still cuts them in
  release builds, and now counts how many ([E13]).
- DAS [#1333](https://github.com/singnet/das/issues/1333): possible incomplete records under
  concurrent loading. Open and unconfirmed.
- DAS [#926](https://github.com/singnet/das/issues/926) and
  [#927](https://github.com/singnet/das/issues/927): point-in-time and disaster recovery, open
  with no text.

### 4. Closeness to DNA's model

| DNA | AtomSpace |
| --- | --- |
| Everything is a datum | Everything structural is an atom, but Values are not |
| Minted or native identity | Identity is the content |
| A datum never changes | Same for atoms, not for Values |
| Named roles | Positions |
| Anyone can attach to anything | Same, through links |
| Connections fixed at creation | Same |
| Queries and answers are datums | Queries are atoms; answers are usually Values |
| Events and corrections differ at capture | Not addressed |

Acyclic containment is required by the paper and follows from content identity: an atom cannot
exist before its parts do. DNA gets the same property from fixing connections at creation.

### 5. Can DNA be built on it

No. Scores and blockers are in the conclusion.

### 6. What to copy and avoid

In the conclusion.

## Contradictions

- Classic's README for the core says Values are mutable. Its design notes say each Value object is
  immutable and the key-value map changes. Both hold: a reader sees a value change under a key.
- Hyperon issue 1079 reports a silent undercount through the Rust API. Our Python test aborted
  instead. Both start at about the same size and in the same index, so we treat them as related
  (inferred).
- A maintainer said MORK is "now under MIT". The only licence file in its history is Apache 2.0,
  on a branch called `old_main`. `main` has none ([E13]).

## Open questions

- Does a crash in the middle of a classic RocksDB store really leave a link missing from reverse
  lookup? This needs a source build.
- What does the classic linking exception allow for a tool that talks to CogServer?
- How fast are RocksDB store and load? No published number was found.

## Sources consulted

- https://github.com/opencog/atomspace (cf3ef45d5c)
- https://github.com/opencog/atomspace-rocks (a5e7f282b9)
- https://github.com/opencog/atomspace-pgres, https://github.com/opencog/atomspace-cog,
  https://github.com/opencog/cogserver
- https://github.com/opencog/benchmark (e8787c1d3e)
- https://github.com/trueagi-io/hyperon-experimental (3f76dc460d)
- https://github.com/trueagi-io/MORK (f54d73a458)
- https://github.com/singnet/das (8a5b28a269), https://github.com/singnet/das-toolbox
- https://github.com/MesTTo/MeTTa-MORK (97a4186521), https://github.com/MesTTo/MeTTaScript (abe1343919)
- https://pypi.org/project/hyperon/
- https://arxiv.org/abs/2310.18318
- Vepstas, "Graphs, Metagraphs, RAM, CPU", from local text
