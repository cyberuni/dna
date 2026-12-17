---
title: Implementations
description: DNA is being built as a system, and cynapse is an application on it. cyber-truss is a design that adds dynamics over a DNA network.
---

## DNA as a system

DNA is being built as a system. It has a connection layer that owns identities, relations and version stamps, and a native store for datums with no other home. The reasoning is in the [DNA-as-a-system research](https://github.com/cyberuni/dna/blob/main/.research/dna-as-system/conclusion.md).

Applications are built on the system. Each follows an [instance](/dna/concepts/instances/), the schema for its kind of use.

| Application | What it does with DNA | State |
| --- | --- | --- |
| [cynapse](https://github.com/spikyuni/cynapse) | Communication between agents | Implemented |
| [cyber-truss](https://cyberuni.github.io/cyber-truss/) | Dynamics over a DNA network | Design only |

## cynapse

cynapse is an application on DNA, for communication between agents. Its channels are conversations keyed by the datum they are about.

A conversation about a GitHub issue is the clearest case. The issue stays in GitHub. The conversation lives in cynapse, which guarantees order, and a relation ties the two together. See [rule 3 of Implementing DNA](/dna/implementing/#3-another-store-fills-a-capability-gap).

ADR-0010 to ADR-0012 in the [cynapse repository](https://github.com/spikyuni/cynapse) record these decisions. The first rewrite of the DNA specification in 2026 drew on what cynapse learned while implementing it.

## cyber-truss

cyber-truss adds dynamics over a DNA network. It is a design, and none of it is built yet.

Its artifacts, artifact-sets and connections are datums. A connection's degree is metadata on the connection datum. What cyber-truss adds is how change propagates across the network: criteria, their join, and the controllers that settle each set.

The [cyber-truss documentation](https://cyberuni.github.io/cyber-truss/) describes the model.

## In the specification

[Implementations](https://github.com/cyberuni/dna/blob/main/spec.md#implementations).
