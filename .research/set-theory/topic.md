# Set theory and DNA (December 2026)

## Question

How do set theory and its neighbours map to DNA, and are its model, architecture and commands aligned with them?

The owner, on 2026-12-29: "we should do a study on set theory and how does all the relationships map to DNA. I want to make sure that the commands and
the idea that we have, or the architecture and design of DNA, aligned with it." It came up with the merge of two lists, which became D302 and D303.
Their basis was given without sources, so this study checks it.

## Scope

In: every relationship and operation of the model; the verbs of the commands; the laws and which of them are tested; what should change.
Neighbours as far as they help: order and lattices, semigroups, relational algebra, description logic and "same as", formal concept analysis, CRDTs.

Out: a proof of anything, speed, and new features that only mathematics asks for. Category theory was studied in
[dna-pure-store](../dna-pure-store/conclusion.md) (F7), and merging between stores there too (F3).

## Source angles

- The model: `spec.md`, the specs under `packages/dna/.agents/spec/store/`, and the decisions up to D303, on the branch `feat/commands` at 5657c9c2.
- The program: the debug build in that worktree, tried on 2026-12-29. It was built some minutes before that commit, which changed only the decision log.
- The code, where a case and a text disagreed: `src/ask/reader.rs`, `src/ask/newest.rs`, `src/ask/holding.rs`.
- The random tests in `packages/dna/tests`.
- The issues of the repository, for uses that ask for an operation.
- Outside sources for each law, in [evidence.md](evidence.md).

## Where each part is

| File | What it has |
| --- | --- |
| [conclusion.md](conclusion.md) | The answer, readable by itself |
| [map.md](map.md) | Each relationship, its law, whether DNA keeps it, and where DNA differs |
| [evidence.md](evidence.md) | Sources, and what the cases showed |
| [trial.sh](trial.sh) | The cases, to be run again: `trial.sh <dna program> <empty folder>` |

## Open questions

- No random test was written or run, so the laws of a merge are known from single cases and from reading the code.
- Whether people at work want "on both lists". Nobody asked yet, and nobody was asked.
- What a merged group is when two stores are brought together. Sharing a store is out of scope of DNA for now (N11).
