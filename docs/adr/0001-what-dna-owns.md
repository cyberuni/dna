# ADR-0001: DNA is a system: what it owns and what it doesn't

## Status

Working position, adopted by the agent on 2026-12-22 (D41, D42). The same day the owner accepted the recommendations on
Q1 to Q5 below, from a summary of each. The owner has not read the full record.

[`spec.md`](../../spec.md) and the [decision log](../../packages/dna/docs/decisions.md) win wherever this
record disagrees with them. Decisions are cited as "D31".

## Context

DNA began as a specification that each store implemented for itself. On 2026-12-16 the owner chose to make it
a system, with cynapse as an application on it. On 2026-12-19 the owner said it has two stores (D8): a meta-store
for datums that live elsewhere, and a native store for datums with no other home.

The [dna-as-system research](../../.research/dna-as-system/conclusion.md) then judged that shape against existing tools
and proposed who owns what. Its table used an older model, in which relations, content and cached copies
were different things with different storage. The model has since changed. Everything is a datum, and anything can be
attached to a datum by attaching another datum (D1). This record brings the table in line with that.

Without a stated boundary, two failures are likely. DNA takes on what its applications should decide, such as who
works on what. Or each application rebuilds identity, connections and staleness for itself, as cynapse's
accepted records do today.

## Decision

**DNA owns what is true of every datum, whatever it is about.** It captures datums, connects them, answers questions
about them, and says when a kept answer can no longer be trusted. **An application owns what its datums mean and
what to do about them.** **Another store stays the home of its own datums.**

A test for a new concern: if a story, a thread and an issue would all need it, and in the same way, it belongs to DNA.
If only one of them needs it, it belongs to the application.

### Who owns what

| Concern | DNA | Application | Another store | Basis |
| --- | --- | --- | --- | --- |
| Identity | Mints it for native datums; keeps aliases and merges | Uses it | Mints the native ID | spec "Identity", D7 |
| Connections | Holds them as datums, in either DNA store | Captures them, and names its own roles | Holds its own links, such as "closes" | spec "A datum", "Datums in other stores" |
| Corrections, removals included | Captures replacements and withdrawals, and applies them when asked | Says which kind an ordinary edit is | Changes its own datums | spec "Capturing", D37 |
| Datums with no other home | The native store is their home | Defines their types and fields | None | D8 |
| Datums that live elsewhere | Keeps observations: what was seen, at which version, and when | Reads them through DNA or from the store | Is their home | spec "Datums in other stores" |
| Asking | Answers by author time, world time, scope and voices | Chooses the settings | None | spec "Asking", D19 |
| How a field is read, whose voices count, what is dropped | Applies the rules | States them in its schema | None | spec "Instances", D23 |
| Staleness | Reports a kept answer as fresh, stale or unknown | Registers what it derived; decides what to do when it is stale | Gives a version where it can | spec "Kept answers and staleness", D22 |
| Disagreement | Shows it | A person or an agent settles it, by capturing a correction | None | spec "Asking" |
| Erasure | Removes the content everywhere DNA controls, and records it | Asks for it; may allow more people to | Erases its own | spec "Forgetting", D25 |
| Storage engine, indexes, durability | Owns them: SQLite, behind one local service | Goes through the service | None | D26, D30 to D33 |
| Routing, assignment, claims on work | None | Owns them | May hold an assignee | dna-as-system F1 |
| What goes into an agent's context, and prompt layout | None | Owns it | None | dna-as-system F9 |
| Settling change across artifacts | None; it holds the datums and their staleness | cyber-truss owns it | None | spec "Applications" |

### What DNA doesn't do

- It does not become the home of an issue that GitHub owns. Even when it writes a change there, the store confirms the change
  first, and DNA then observes it.
- It does not decide who is right. It returns the disagreement.
- It does not close the network. A schema guides, and a datum it never mentioned can still be attached.
- It does not have a separate kind of record for relations, messages, caches or logs. All of them are datums.

### Questions the owner answered

The specification and the decision log did not settle these. On 2026-12-22 the owner was given a one-line summary of each
question with its recommendation, and answered "yes to all your recommendations". The details are the agent's.

- **Q1. Does DNA refresh observations itself?** Yes, as a capability of its own that is built after reading works. Until
  then DNA reports staleness. It needs a scheduled full pass as well as events, because the webhooks of GitHub, Asana and
  Linear lose events (dna-as-system F6). It never settles a disagreement.
- **Q2. Who holds the credentials for other stores?** DNA uses the access the person running it already has, such as `gh`'s
  login, and stores no token.
- **Q3. Who may read a connection between a private datum and a public one?** Only someone who may read both, and in
  general everything the datum connects.
- **Q4. Where do computed associations fit,** such as "these two look related"? A program that proposes one is a
  voice, and its proposal is a kept answer. It counts only for a reader who counts that voice.
- **Q5. Is DNA shared between machines?** Not for now. A store is one machine's, because one local service owns the file (D32)
  and that store assigns author time. Sharing is designed before anyone relies on two stores. The draft requirements (Q13)
  still recommend that the meta-store be the same everywhere, and need to follow this answer.

## Considered options

- **DNA stays a specification.** Nothing to run. Rejected by the owner's choice of 2026-12-16. Each application would keep building its own
  identity and connections.
- **DNA holds only connections between stores.** Smaller, but agents' messages would have no home in DNA. The owner's
  two stores (D8) rule it out.
- **DNA mirrors the content of other stores, both ways.** beads and Vercel Board do this (dna-as-system F4). Rejected because
  each fact would have two homes, against rule 6 of the specification.
- **DNA also routes and assigns work.** Rejected because it holds for work and not for a story. beads keeps the same
  line between its graph and the applications above it (dna-as-system F1).

## Consequences

- The research's separate log of relations in git is not needed. A connection is a datum in the same SQLite
  file as every other (D31).
- cynapse can drop the parts of its ADR-0010 to ADR-0012 that implement DNA, and its ADR-0003 differs from DNA on edits
  (D21). Those are cynapse's to decide. The [revised plan](../../.research/cynapse-on-dna/plan.md) lists them.
- Applications depend on a running local service. It must start itself (D32).
- DNA can report only what it saw. A change made and undone in GitHub between two observations is lost.
- The decision log records this as D42.

## Related

- [North Star](../../NORTH-STAR.md): the drift check was run on this record. Nothing here adds a second kind of thing.
- [dna-as-system](../../.research/dna-as-system/conclusion.md), F1, F4, F6 and F9, and its ownership table.
- [Draft requirements](../../packages/dna/.agents/spec/store/README.md), whose Q12, Q11 and Q13 bear on
  Q1, Q3 and Q5 here.
