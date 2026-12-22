# Shared brief: what DNA needs from a store (December 2026)

Every store topic scores its candidate against this file, so the results compare. The model
below is a working draft agreed in discussion with the owner. It is ahead of `spec.md`,
which still says "an identity with a series of values".

## The model

> A datum is an identity, some content, and the datums it connects, each in a named role.
> It never changes. Everything else about it is attached by other datums.

- **Everything is a datum**: a piece of data, a message, a relation, an event, a type, a
  recording. The owner calls this the key point.
- **Open and closed.** Anyone can attach to any datum without changing it or asking its
  owner. What is attached is a datum too, so it can be attached to in turn.
- **Nothing attached is special.** When and by whom something was recorded (author time),
  when it held (world time), scope, source and type are all attached.
- **State is a query.** Capture and reading are separate. "Latest", "as of", history,
  hierarchy and rule-defined sets are queries over what was captured. A query cannot recover
  a difference that was not captured, so an event and a correction differ at capture.
- **A stored answer is a derived datum.** It records what it read and goes stale when that changes.
- **Identity is minted or native**, never a hash of content. A datum in GitHub, Asana or
  Linear keeps its store's native ID. DNA caches it as an observation with a version stamp.

Choices taken as recommended, open to the owner's correction:

- A plain field such as a title is an attached datum in the model. A store may keep it
  inline until something refers to it (O54).
- A datum's connections are fixed when it is created. A participant learned later is
  attached by a new datum (O56).
- A role name is itself a datum (Q39).

## Requirements to score

Score each: native, buildable (say how), or blocked (say why).

- S1 Links that join any number of datums and can themselves be linked to.
- S2 Named roles on link ends.
- S3 Reverse lookup: everything attached to X, by role.
- S4 Immutable datums with minted identity; two datums with equal content stay distinct.
- S5 Latest value of a field, resolving corrections.
- S6 As of a point in author time, in world time, and in both at once.
- S7 List-defined and rule-defined sets, with stratified rules.
- S8 What was derived from X, and whether it is fresh, stale or unknown.
- S9 A change feed from revision R.
- S10 Real erasure of content that leaves a tombstone.
- S11 Aliases, and external datums with version stamps.
- S12 Several instances in one store, each with its own schema.
- S13 Embeds in, or is easily run beside, a CLI and a local service on Linux, macOS and
  Windows, with no server for a person to administer.
- S14 Several processes on one machine write at once, as agents do. Say what sharing across
  machines would take.
- S15 Usable from TypeScript or Rust.
- S16 Licence allows embedding and redistribution in an open source tool.

## Expected scale

The owner confirmed 10 million as a minimum on 2026-12-22; atomic knowledge networks may need much more. The rest is an
estimate, not a measurement: one person and dozens of agents, up to about 10 million
datums, writes in bursts of hundreds per second, reads that should return in under 50 ms for
one thread or one datum's state.

## Questions each topic answers

1. How does it work: data model, storage, indexes, queries, transactions?
2. How well does it perform? Give numbers with their source, date and hardware. Say who measured.
3. How healthy is it: last release, commit activity, maintainers, known users, open data-loss bugs?
4. How close is its model to DNA's, and where does it differ?
5. Can DNA be built on it? Score S1 to S16 and name what would block it.
6. If DNA builds its own store, what should it copy, and what should it avoid?
