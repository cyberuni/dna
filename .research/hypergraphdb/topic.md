# HyperGraphDB as a basis for DNA (December 2026)

## Question

Can DNA reuse HyperGraphDB, and what should DNA learn from it? The six questions and S1 to
S16 come from [the shared brief](../dna-store-fit/brief.md).

## Scope

In: the paper, the source, storage backends, transactions, removal and replace, queries,
performance, health, licence, users, and use from TypeScript or Rust. Out: TypeDB,
AtomSpace and other hypergraph stores, except where they share people with this one. The
[prior-art topic](../dna-prior-art/conclusion.md) already names HyperGraphDB as precedent
for first-class relations. That is not repeated here.

## Source angles

- The 2010 paper, in full
- Source code at commit 1252311d, 2026-10-24
- Independent benchmarks
- Issue tracker and mailing list
- Releases, licence and package registries

## Findings

### Where each question is answered

| Question | Answer |
| --- | --- |
| 1 How it works | [F1 to F5](conclusion.md#findings) |
| 2 Performance | [F8](conclusion.md#f8-bulk-loading-is-its-measured-weakness) |
| 3 Health | [F9](conclusion.md#f9-the-project-is-alive-but-thin) |
| 4 Closeness to DNA | [F1](conclusion.md#f1-the-model-matches-dnas-shape-but-not-its-rules), F2, F3 |
| 5 Can DNA be built on it | [Scores](conclusion.md#scores) |
| 6 Copy and avoid | [Copy](conclusion.md#what-dna-should-copy), [avoid](conclusion.md#what-dna-should-avoid) |

## Contradictions

- Benchmarks could not load a million nodes in 24 hours, yet a fork reports 6.1 billion
  entries. The fork uses another engine and reworked storage. No source measured the
  difference.
- The maintainer said in 2013 that the native Berkeley DB offers snapshot isolation and
  that he thought the Java Edition did too. The code comment in BJEConfig says it does not.
  The code is taken as right.
- The licence file says Apache 2.0 and core/LicensingInformation says LGPL 3. The maintainer
  confirmed Apache 2.0.

## Open questions

- Do issues 10, 55, 121, 132 and 133 still occur on master?
- How fast is master on JE 18.3.12 for DNA's workload?
- Does JE's log keep erased bytes until its cleaner runs, and can a caller force that?

## Sources consulted

Listed with links in [evidence.md](evidence.md), E01 to E30.
