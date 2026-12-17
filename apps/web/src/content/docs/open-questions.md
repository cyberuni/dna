---
title: Open questions
description: The questions the DNA specification leaves open, what the research says about each, and the changes to the draft that are under review.
---

The specification is a draft from December 2026. It lists six open questions. Research in the repository has also proposed changes to some of its rules, and some of those are not yet in the specification.

This page lists both, so you know which parts of this site may change.

## Open in the specification

### Semantic uniqueness

The 2014 notes required each datum to be unique to its author and its consumers, as well as to the system. How a duplicate is detected before it is merged is still open.

The [prior-art research](https://github.com/cyberuni/dna/blob/main/.research/dna-prior-art/conclusion.md) found methods that detect duplicates, each trading precision, recall or scale against the others. None of them works before the duplicate is written, which is what the specification asks for.

The [cynapse research](https://github.com/cyberuni/dna/blob/main/.research/cynapse-on-dna/conclusion.md) reads the question differently. An agent can judge whether two datums mean the same thing. So uniqueness can be a step that agents run, and need not be a property the system enforces.

### A shared vocabulary of relation names

Is there one set of names shared across stores, or does each store's convention name its own?

The precedents agree here. Every system that spans independent parties ended up with three things: a small core of paired names, extensions named by a prefix or a URI, and an inverse name that is declared explicitly.

### Repairing a relation recorded on one end only

Readers tolerate a missing end, but nothing restores it.

Automatic repair is not obviously right. A repair that restores a missing end can undo a removal that is in progress: the remover deletes one end, the repairer sees the other end alone and restores the first.

### Erasure

May erasure remove content from the record of values, or must the record stay untouched and erasure destroy a per-datum key instead? The [pure-store research](https://github.com/cyberuni/dna/blob/main/.research/dna-pure-store/conclusion.md) says every store that tried has an erase step outside its timeline, and none reaches copies already handed out (F5). Question Q21 there lists the two choices.

### History detail

When an instance keeps history, is one value a save, a burst closed by idle time, or every burst with older ones thinned later? No product studied keeps every keystroke as a permanent fact (dna-pure-store F4). Options O30 and O31 there name the two shapes that fit.

### Membership and assertion

Belonging to a set does not say whether a datum is claimed there, as a story's event is, or only referred to, as the sun is.

## Changes under review

The cynapse research asked whether cynapse can be built on DNA. Its answer is yes, with one rule changed and two tightened. The revised specification has since settled two of its proposals. The tightening of "write through, keep no copy" is in the specification: a cache is allowed when it flows one way, names its source, records a version stamp and can be rebuilt. The "group is the only kind of set" proposal is replaced by [sets and scope](/dna/concepts/sets-and-scope/).

The proposals below are not in the specification yet.

| Rule in the draft | Proposal | Reason given |
| --- | --- | --- |
| A relation is recorded on both ends, and either end is enough. | Name a home for each relation, and stop requiring the second end. Keep the second end as a backlink wherever it can be written. | The second end often cannot be written at all. With two equal ends, removal is unreliable, and a disagreement between the ends has no defined answer. |
| A datum is identified by its store and its native ID. | Tighten the rule. | GitHub has two valid IDs for an older object. A reference that holds only an ID cannot be resolved after an issue transfer. |
| A datum lives in exactly one context. | Let a datum sit in several contexts. | An Asana task can sit in several projects. |
| Nothing is said about removing a relation. | Record a retraction wherever a store can keep one. | Adding a relation needs no coordinator. Removing one does. |

The full argument is in the research [conclusion](https://github.com/cyberuni/dna/blob/main/.research/cynapse-on-dna/conclusion.md) and its [plan](https://github.com/cyberuni/dna/blob/main/.research/cynapse-on-dna/plan.md).

## In the specification

[Open questions](https://github.com/cyberuni/dna/blob/main/spec.md#open-questions).
