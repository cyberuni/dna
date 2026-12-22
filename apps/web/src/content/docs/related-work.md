---
title: Related work
description: How DNA compares to OSLC, Linked Data, dataspaces, Hyper-G and Topic Maps, to immutable and bitemporal stores, and to neural networks and language models.
---

This page summarises three research notes kept in the repository. Each claim here is argued there, with its sources:

- [Prior art similar to DNA](https://github.com/cyberuni/dna/blob/main/.research/dna-prior-art/conclusion.md)
- [A pure store: what immutability buys and costs](https://github.com/cyberuni/dna/blob/main/.research/dna-pure-store/conclusion.md)
- [DNA compared to neural networks and LLMs](https://github.com/cyberuni/dna/blob/main/.research/dna-vs-neural-networks/conclusion.md)

## Prior art

No single earlier design matches DNA as a whole. Most of its parts have precedents in four fields: hypertext, the semantic web, cross-tool integration, and data modeling theory.

### Nearest relatives

| Design | What it shares with DNA | Note |
| --- | --- | --- |
| OSLC | Artifacts stay in their own tools and are linked across tools by URI. | It chose against storing a relation on both ends. |
| Linked Data (Berners-Lee, 2006) | Things are identified where they live, related across servers, and read from the source. | Its design note says a link must be repeated on both ends to be browsable both ways, and that this stores the same data twice. |
| Dataspaces and mediator systems | Sources stay where they are, and views are composed at query time. | TSIMMIS fills a capability gap in the mediator, not in another store. |
| Hyper-G (1995) | Links live outside documents, are bidirectional and first-class, and a collection can have several parents. | It kept links consistent only because every update went through its own servers. |
| Topic Maps (ISO/IEC 13250) | Associations are first-class, each member plays a named role, and a scope says where a statement holds. | Topics that share an identifier are merged automatically. |

### Events with roles

Topic Maps treat an association as first-class and give each member a named role. That is the nearest standard to DNA's [events](/dna/concepts/events/) and to its roles per relation. The prior-art research lists it among the closest relatives.

### Hypergraphs

A datum that joins any number of others, and can itself be joined, makes DNA a hypergraph in which links can point to links. HyperGraphDB and OpenCog's AtomSpace have the same shape, and TypeDB has named roles. DNA adds that nothing changes, that time and scope are part of asking, and that a correction is attached and never overwrites. The research on [HyperGraphDB](https://github.com/cyberuni/dna/blob/main/.research/hypergraphdb/conclusion.md), [AtomSpace](https://github.com/cyberuni/dna/blob/main/.research/atomspace/conclusion.md) and [TypeDB](https://github.com/cyberuni/dna/blob/main/.research/typedb/conclusion.md) says why DNA has a store of its own.

### Two choices with no direct precedent

1. **Identity borrowed from the owning store, with a move recorded as an alias.** Most systems mint a stable ID of their own or resolve centrally.
2. **A merge that keeps the duplicate and connects it.** Wikidata collapses a merged item into a redirect.

## Immutable and bitemporal stores

DNA's [facts](/dna/concepts/facts-and-edits/) and [time](/dna/concepts/time/) follow stores that keep facts and never overwrite them. The [pure-store research](https://github.com/cyberuni/dna/blob/main/.research/dna-pure-store/conclusion.md) judges what that model buys and costs.

- **Datomic** has run the model in production for a decade. A field edit is a new fact about one attribute, and the database can be read as of any time (F1).
- **XTDB** is bitemporal. It stores transaction time and valid time, which are DNA's author time and world time. It keeps whole document versions, so a field edit writes a new document (F1, and E013 in the research's evidence).
- **Concurrent edits.** Immutable facts merge by union, but what a reader sees depends on the merge function. The CALM theorem says which operations need coordination: removal, negation, "all" and counts. CRDT libraries such as Automerge solve concurrent edits to one field (F3).
- **Erasure.** Every store that tried has an erase step outside its timeline, such as Datomic's excision and XTDB's `ERASE` (F5).
- **Keystrokes.** No product studied keeps every keystroke as a permanent fact. Figma, Notion and Google all coalesce (F4).

Purity does not decide how concurrent edits merge, does not make derived views cheap, and cannot express erasure. DNA answers the keystroke case with a rule of its own: [typing is not capturing](/dna/concepts/facts-and-edits/#capturing).

## Neural networks and language models

DNA and a neural network are both networks. They do different jobs, and they are not alternatives.

| | A neural network | DNA |
| --- | --- | --- |
| Unit | None. Knowledge is spread across weights. | The datum, with an identity fixed at first reference. |
| Relations | Cannot be named or listed. | Named, and recorded on purpose. |
| Strength | Inference, generalisation and language understanding. | Facts that can be checked at their source. |

### Failures that DNA rules out

Some measured failures of language models are things DNA's rules prevent by construction.

| Failure of a language model | DNA rule |
| --- | --- |
| It answers a relation in one direction and fails in the reverse direction. | A connection is a datum that is found from every end. |
| An edited fact does not update the facts that depend on it. | A fact has one home, and dependent facts are views composed when read. |
| It invents identifiers such as citations. | A store plus a native ID can be checked. |
| It reconstructs where a fact came from as text. | A recording says who said it, and from where. |

### What language models add

DNA has no inference. Three of its open problems are tasks that language models are measured to do well: detecting duplicates before a merge, assigning perceived types, and extracting relations from text.

cynapse is to combine the two: language-model agents communicating over a DNA network. Today it works on a store of its own.

The evidence from combined systems is mixed, and none of it tests DNA's own choice. Every system studied uses a graph that a language model extracted and copied. DNA's graph is authored, borrows each store's IDs, and is read from the source. No study compares the two.
