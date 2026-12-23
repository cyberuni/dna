# DNA compared to neural networks and LLMs: conclusion

## Last updated

December 2026

## Where this stands (2026-12-22)

"The specification" and labels such as D4 mean the draft of October 2026. [`spec.md`](../../spec.md) was rewritten on 2026-12-22, and the [decision log](../../packages/dna/docs/decisions.md) numbers its decisions anew. cynapse still works on a store of its own. Moving it to DNA is planned.

## Question

How does DNA (Datum Network Architecture, `spec.md`) compare to neural networks and large
language models: how do they differ as ways of representing connected information, which
known LLM failure modes do DNA's principles address, and how are the two combined in practice?

## Verdict

DNA and neural networks are both networks, but they sit at opposite ends of the old
symbolic-versus-connectionist divide, and they do different jobs. They are not
alternatives.

- **A neural network has no datum.** Its knowledge is spread across weights in
  superposition, so a single neuron carries many unrelated features ([E12]). Networks
  struggle to bind information into separate entities, the binding problem ([E04]). Some
  relations decode through a single linear map and many do not ([E11]), so a model's
  relations cannot be named or listed. DNA's unit is the opposite: an identity fixed at
  first reference, an owner type, and relations named and recorded on purpose. The
  compositionality debate between the two camps (Fodor and Pylyshyn against Smolensky) is
  still unresolved ([E02], [E03], [E14]). DNA sits on the classical side by construction.
- **Several well-measured LLM failures are what DNA's principles rule out by
  construction.**
  - Reversal curse (D4). GPT-4 answers a celebrity's parent 79% of the time but the
    parent's child only 33% ([E13], [E16]). The model stores each direction as a separate
    fact. DNA records both ends on purpose, so the reverse question becomes a lookup.
  - Edits that do not ripple (D9, D2). Editing a fact in the weights does not update the
    facts that depend on it ([E20]), and where a fact appears to be stored does not predict
    where an edit works ([E41]). In DNA a fact has one home, and dependent facts are views
    composed when read.
  - Invented identifiers (D6). GPT-3.5 fabricated 55% of its citations and GPT-4 18%
    ([E23]). A store plus a native ID can be checked; a generated one cannot.
  - Provenance (D1, D7). The best models lack full citation support about half the time
    ([E24]). An LLM reconstructs provenance as text; in DNA every datum is read from its
    owning store.
  - Access leakage (D10). Retrieval without access gating leaked across tenants in almost
    every probe, and gating before retrieval stopped it ([E25]).
- **LLMs do what DNA cannot, and the open questions in the spec are where they fit.** DNA
  has no inference, generalisation or language understanding. Three of its open problems
  are tasks LLMs are measured to do well:
  - Detecting duplicates before a merge (semantic uniqueness). Zero-shot entity matching
    reaches 82–99% F1, and a rule baseline ties on some datasets ([E22], [E37]).
  - Assigning perceived types.
  - Extracting relations from text.

  Kautz's taxonomy names the combination Neuro[Symbolic]: a neural agent calling an
  external symbolic structure ([E05]). That is what cynapse already is: LLM agents
  communicating over a DNA network.
- **Evidence from combined systems is mixed, and none of it tests DNA's distinctive
  choice.**
  - GraphRAG beats vector RAG on global summary questions, but independent studies find it
    often does worse on real tasks ([E27]–[E30]).
  - Graph agent memories (Zep/Graphiti, Mem0) report gains on benchmarks that are disputed
    and run by the vendors. A plain-files-plus-grep agent beat Mem0's graph variant
    ([E32], [E33]).
  - Graphs that LLMs extract from text are full of duplicated and invented entities
    ([E34]–[E36]).

  Every one of these systems uses an LLM-extracted, copied graph. DNA's graph is authored,
  borrows the store's IDs, and is read from the source. No study compares the two, and that
  is the main gap.

## Reference material

### DNA against neural networks and LLMs

| Aspect | DNA | Neural network / LLM |
| --- | --- | --- |
| Unit | Datum with an identity, type, relations | None; features in superposition across neurons ([E12]) |
| Where a fact lives | One home, in its owning store (D9) | Spread across weights; edits do not ripple ([E20], [E41]) |
| Relations | Named, reified, recorded on both ends (D3, D4) | Implicit; some linearly decodable, many not ([E11]); one direction at a time ([E13]) |
| Identity | Store plus native ID; handle is not identity (D6) | Names in text; entity binding is weak ([E04]); identifiers can be invented ([E23]) |
| Hierarchy | A view over relations (D5) | Recoverable from geometry, e.g. Poincaré embeddings ([E10]) |
| Types | Owner type plus perceived types (D7) | No studied counterpart (gap) |
| Provenance and access | Owning store and its context (D1, D10) | Reconstructed as text ([E24]); leaks without gating ([E25]) |
| Learning and generalisation | None | Core strength |
| Fuzzy matching, language | None | Strong: entity matching 82–99% F1 ([E22], [E37]) |

### LLM failure modes and the DNA principle that addresses each

| Failure | Measured | DNA principle | Caveat |
| --- | --- | --- | --- |
| Reversal curse | GPT-4 79% forward, 33% reverse ([E16]) | D4 both ends | Reverse training raises Llama from 0% to about 70% ([E17]); in-context reversal works |
| Edits do not ripple | RippleEdits, MQuAKE ([E20]) | D9 one home, D2 | Best fix is in-context editing, i.e. reading an external store ([E20]) |
| Facts stored but unextractable | Physics of LMs 3.1 ([E18]) | D1 read by key | Training-data augmentation fixes it in the model |
| Invented identifiers | 55% (GPT-3.5), 18% (GPT-4) fabricated citations ([E23]) | D6 native ID | Rates fall with newer models |
| Weak attribution | Best models lack full citation support about half the time ([E24]) | D1, D7 | |
| Cross-tenant leakage | 98–100% of probes without gating ([E25]) | D10 context | DNA's cross-context views need the same gating per reader ([E38]) |
| Two-hop composition | Compositionality gap ([E21]) | D3, D5 | Chain of thought narrows it; "can't do two hops" is too strong ([E21]) |

### Where an LLM fits into a DNA network

| Role | DNA feature | Evidence |
| --- | --- | --- |
| Proposes "superseded by" for duplicates | D8; spec open question on semantic uniqueness | LLM entity matching ([E22], [E37]); a wrong merge is reversible because DNA keeps the duplicate (our reading) |
| Records perceived types as a consumer | D7 | No direct study |
| Reads across stores through MCP | D1, D10 | MCP authorization is optional; the GitHub MCP prompt-injection leak ([E38]) |
| Builds relations from text | D3 | Extraction errors and duplicates ([E34]–[E36]) |
| Invalidates instead of deleting | D8 | Graphiti's invalidation, automated and newest-wins ([E31]) |

## Confidence

High on the representational contrast: it is textbook material, and the interpretability
results agree with it. Medium on the failure-mode mapping. Each failure is well measured,
but its link to a DNA principle is an analogy that nobody has tested. Low on whether DNA's
authored graph beats an LLM-extracted one for agents, because no study exists.

## Strongest support

- [E16] / [E13] Reversal curse, abstract checked: the clearest measured case of an LLM
  lacking what D4 provides.
- [E20] RippleEdits, checked, and [E41] Hase et al., checked: edits in the weights do not
  propagate, and location does not predict where an edit works.
- [E12] Superposition: no unit in a network corresponds to a datum.
- [E38] Invariant Labs' GitHub MCP leak, checked: an agent reading across contexts with a
  broad token leaked private data through a public issue. It is the concrete risk for D10.

## Strongest counterevidence

- **The failures are shrinking.** Reverse training mitigates the reversal curse ([E17]).
  Fabricated-citation rates fall with each model generation ([E23]). Two-hop failures are
  overstated ([E21]). An argument for DNA that rests on LLM weaknesses will weaken as
  models improve. The argument that rests on ownership, access and one home will not.
- **Graph structure has not been shown to help agents.** Graph memory gains are disputed
  and vendor-run, and plain files plus grep did as well or better ([E33]). GraphRAG often
  underperforms vanilla RAG ([E28]).
- **LLMs are already good at the matching DNA leaves open** ([E22], [E37]), so the spec's
  semantic-uniqueness question may be answered by a model, not by the architecture.

## Not supported

- That DNA is a kind of neural network, or a competitor to one. The shared word "network"
  is the only overlap.
- That a DNA network makes an LLM agent measurably better. Untested.
- That neural models have any counterpart to perceived types (D7). None was found.
- Kautz's full six-type taxonomy. Only three type names were confirmed ([E05]).

## Thin evidence

- Many papers were read at abstract level only: A-MEM, MemGPT, GraphRAG-Bench, LightRAG,
  Quillian, Fodor and Pylyshyn, and Smolensky. The figures on LLM knowledge-graph
  construction come from search snippets.
- Most results are on 2023–2025 models. No current frontier model was tested on the
  reversal curse.
- No study compares authored, ID-stable graphs against LLM-extracted ones.

## Recheck triggers

- A benchmark that gives agents an authored cross-store graph against extracted memory.
- cynapse reports on whether agents use the two-ended relations, or rebuild them.
- A frontier-model result showing the reversal curse or ripple-effect failures gone.
- An access-control standard for MCP that makes per-reader gating required.
