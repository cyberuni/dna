# DNA compared to neural networks and LLMs (December 2026)

## Question

How does DNA (Datum Network Architecture, `spec.md`) compare to neural networks and large
language models: how do they differ as ways of representing connected information, which
known LLM failure modes do DNA's principles address, and how are the two combined in practice?

## Scope

In scope: representation (explicit symbolic network vs distributed weights), LLM failure
modes that map to DNA features D1–D10 (listed below), and systems that combine explicit
graphs with LLMs (GraphRAG, graph agent memory, LLM-built graphs, MCP).

Out of scope: biological DNA; neural network training methods unrelated to representing
relations; implementation advice for DNA or cynapse.

### DNA features compared (D1–D10)

- D1 Datum is a concept; heterogeneous existing stores materialize it; one network spans stores; views across stores are composed at read time and never stored ("read from source, keep no copy").
- D2 A datum holds only information about itself; information about two or more datums lives in a relation.
- D3 Relations are first-class and explicit; a relation that carries information is itself a datum (reified).
- D4 Relations recorded on both ends, each end in its own store, each end naming the relation from its own side ("blocks"/"blocked by"); either end alone is enough; not atomic.
- D5 Hierarchy is a viewpoint (a relation seen from one side), never identity; groups and ordered lists are views over relations.
- D6 Identity = store + native ID at first reference; a readable name is only a handle; a move adds an alias and the datum keeps its identity.
- D7 One owner type from the owning store; any number of "perceived types" each recorded by a consumer as a relation; roles that hold only along one relation.
- D8 Splitting keeps the original and relates the new datums (split into / split from); merging relates the duplicate (superseded by).
- D9 Each fact has one home; where a store lacks a capability (e.g. ordering), another store holds that fact.
- D10 Context = the store's access-control unit; a datum lives in exactly one context but can appear in views across contexts.

## Source angles

- A1 Representation: symbolic vs connectionist, neuro-symbolic taxonomies, GNNs, KG embeddings, interpretability
- A2 LLM failure modes mapped to DNA principles: reversal curse, knowledge editing ripple effects, entity identity, provenance, multi-hop
- A3 Combination in practice: KG+LLM roadmap, GraphRAG, graph agent memory, LLM-built graphs, MCP

## Findings

Per-angle detail is in `angles/representation.md`, `angles/failure-modes.md` and
`angles/combination.md`; claims are merged in `evidence.md` (E01–E41); the synthesis is in
`conclusion.md`.

- Representation: no unit of a network corresponds to a datum (E04, E11, E12). DNA is
  classical-symbolic by construction (E02, E03, E14).
- Failure modes: reversal curse (E16), non-propagating edits (E20, E41), fabricated
  identifiers (E23), weak attribution (E24) and access leakage (E25) each map to a DNA
  principle (D4, D9, D6, D1/D7, D10). All mappings are analogies, untested.
- Combination: GraphRAG mixed (E27–E30); graph memory benchmarks disputed and vendor-run
  (E32, E33); LLM-extracted graphs noisy (E34–E36); LLM entity matching strong (E22, E37);
  MCP cross-context access is a confused-deputy risk (E38).

## Contradictions

- Reversal curse is real (E16) but mitigable by reverse training (E17).
- Two-hop composition fails on synthetic facts but succeeds when one fact is natural (E21).
- Graph memory reported to help (E32) versus plain files doing as well (E33).

## Open questions

- Does an authored, ID-stable cross-store graph help agents more than LLM-extracted memory?
- Could an LLM propose `superseded by` relations to answer the spec's semantic-uniqueness question?
- How should cross-context views gate access per reader when the reader is an agent?

## Sources consulted

See the Source fields in `evidence.md`.
