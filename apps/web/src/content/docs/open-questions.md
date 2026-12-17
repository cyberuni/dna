---
title: Open questions
description: The questions the DNA specification leaves open, what the research says about each, and the changes to the draft that are under review.
---

The specification is a draft from October 2026. It lists three open questions. Research in the repository has since proposed changes to several of its rules.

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

## Changes under review

The cynapse research asked whether cynapse can be built on DNA. Its answer is yes, with one rule changed and two tightened. A second pass added two more points.

None of the proposals below is in the specification yet.

| Rule in the draft | Proposal | Reason given |
| --- | --- | --- |
| A relation is recorded on both ends, and either end is enough. | Name a home for each relation, and stop requiring the second end. Keep the second end as a backlink wherever it can be written. | The second end often cannot be written at all. With two equal ends, removal is unreliable, and a disagreement between the ends has no defined answer. |
| A datum is identified by its store and its native ID. | Tighten the rule. | GitHub has two valid IDs for an older object. A reference that holds only an ID cannot be resolved after an issue transfer. |
| Write through, keep no copy. | Tighten the rule. | Tools already keep derived copies and stay correct, because each copy can be rebuilt from its home. |
| A datum lives in exactly one context. | Let a datum sit in several contexts. | An Asana task can sit in several projects. |
| A group is the only kind of set. | Add the kinds of set that cyber-truss uses, and a rule for what a relation on a set means for its members. | The specification has one kind of set, and three are in use. |
| Nothing is said about removing a relation. | Record a retraction wherever a store can keep one. | Adding a relation needs no coordinator. Removing one does. |

The full argument is in the research [conclusion](https://github.com/cyberuni/dna/blob/main/.research/cynapse-on-dna/conclusion.md) and its [plan](https://github.com/cyberuni/dna/blob/main/.research/cynapse-on-dna/plan.md).

## In the specification

[Open questions](https://github.com/cyberuni/dna/blob/main/spec.md#open-questions).
