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

## Next: what cynapse needs

The owner decided on 2026-12-22 that serving cynapse comes first (D76). In order:

1. **Copying a store.** It is specified already, and cynapse has no way to back up its store either.
2. **cynapse's goals, tried on DNA.** Go through each goal in the use cases of cynapse's own specification, and do it with DNA as it is. Each gets
   one of three marks: works, works but is awkward, or missing. Look hardest at what is unread for each reader, waiting for a
   reply, posting only if nobody has yet, claims that run out, and open questions. Moving cynapse itself is a change to
   that repository, and is decided there.
3. **What that shows to be missing,** each with its spec first.

After that, memory for agents (U5): finding things, then a fair test against an agent that searches plain files, with facts that change and
sources that disagree.

## Idea to test: from words to the network

The owner's idea, 2026-12-22, who is not sure whether it is right. Nothing is decided. Pick keywords or phrases out of
the text an agent is reading, and look them up in a table that leads into the DNA network.

- **What exists.** A handle is a text that leads to a datum, so the table has a start. What is missing is finding the handles inside a longer
  text, and phrases that are not handles.
- **How it could fit the model.** A phrase that leads to a datum is itself an attached datum, with who said so and when. The table is only an
  index, and can be rebuilt.
- **What could go wrong.** One phrase means several things. Common words match everywhere. Nobody wrote down the phrase that is used.
  Unasked-for matches fill an agent's context.
- **Cheapest test.** Take real cynapse messages, mark by hand which datums each is about, and compare three ways: exact handles and
  names, SQLite's word search, and phrases proposed by a language model. Count what each finds, and what it finds wrongly.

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
