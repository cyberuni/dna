# Building DNA: the plan

The goal is a working DNA that people and agents use every day, and that other applications
are built on. The model being built is in
[the specification](../../../spec.md).

## Who it must be useful to

DNA succeeds if these work well, so each is also an acceptance test.

- U1 **Agents talking (cynapse).** Agents post to a thread. The owner watches ongoing threads,
  posts messages and gives directions. This is the first real application.
- U2 **Writing fiction.** The use DNA was invented for. Characters, relationships and events, and
  "who is Ann at chapter 10?" It tests world time, author corrections and scope best.
- U3 **Work across tools (project-tracker).** A GitHub issue, an Asana task and a Linear ticket
  about one piece of work, related and found from any side.
- U4 **What went stale (cyber-truss, cyber-sdd).** A source changes, and DNA names what was
  derived from it.
- U5 **Memory for agents and people.** Record a fact, who said it and why, then ask what is
  believed now, what was believed last week, and what disagrees.

## Stages

Each stage ends with something that can be checked.

On 2026-12-22, stages 1 to 3 are done. Stages 4 to 8 are built for capturing, asking, following and forgetting, on Linux.
Still to come: copying a store, which is specified; sets by rule; staleness (U4); and outside stores (U3), of which only an
example that reads GitHub exists.

1. **Research.** HyperGraphDB, AtomSpace, and the databases DNA could sit on, all scored
   against S1 to S16. Done when each has a verdict and
   the engine is chosen on evidence.
2. **Model.** Rewrite `spec.md` around "everything is a datum, and anything can be attached to
   a datum by attaching another". Work U1 to U5 through it by hand first. Done when all five can be
   written down with no special case.
3. **Requirements.** Finish the sdd spec in `packages/dna/.agents/spec/`, judged and ready.
4. **Core.** Built as decision D18 says: capability folders, with the engine behind a port. Datums, connections, queries, as of, sets, change feed, erasure, and later staleness. Done
   when property tests hold the model's laws and U1 to U5 pass as tests.
5. **Ways in.** A library, a CLI, a local service, and an MCP endpoint for agents.
6. **Dashboard.** Browse any datum and everything attached to it, move through time, watch the
   change feed, and read and post to threads.
7. **Applications.** A cynapse thread view and a small fiction example, both on public
   interfaces only. The GitHub connection follows.
8. **Proof.** Benchmarks at the expected scale, crash and concurrent-writer tests, a tutorial and
   reference on the docs site.

## Later: attention and consolidation

Agreed by the owner on 2026-12-22 (D75). Not designed yet, and it gets a spec before any code.

- **Attention.** What matters comes up first, and the rest fades into the background. How much something matters, or how often it
  is used, is information attached to it, and a question chooses whether to go by that.
- **Consolidation.** Many small facts are gathered into a summary, which is a datum that names what it came from. When one of those facts is corrected,
  the summary is reported as in doubt or stale.
- Nothing is lost by either. They change what is shown first, not what is kept. This is not `dna drop`, which removes replaced facts.
- They serve U5 first. Consolidation needs staleness (U4). Attention needs a way to record use that does not turn every question into a
  capture, which is the first thing to settle.

## Laws the tests must hold

- A datum never changes after it is written, except by erasure or a drop, which leaves a record.
- The same query over the same record gives the same answer.
- Attaching to a datum never changes that datum.
- Any datum can be attached to, including connections, types, roles and recordings.
- Rebuilding every index and stored answer from the record gives the same results.
- An answer as of a past point does not change when later datums arrive, unless content was erased or dropped.
