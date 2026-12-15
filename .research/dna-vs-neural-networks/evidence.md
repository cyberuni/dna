# Evidence

Merged from the angle reports (angles/*.md). Original IDs kept in brackets.

## Claim E01

Angle: A1 representation [R1]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Quillian 1968, Semantic Memory (in Minsky, Semantic Information Processing, MIT Press, pp. 227-270)
- URL: https://philpapers.org/rec/QUISN
- Type: paper (book chapter; I did not read it, only secondary descriptions)
Notes:
- Word meaning is a node's location in a network of labeled links; relatedness is found by spreading activation.
- Quillian's network and DNA share the labeled-link-graph ancestry. They differ on three points: Quillian's nodes are word concepts in one memory, not identified datums across stores (D1, D6). Links were not reified. The 1969 Collins & Quillian follow-up put hierarchy at the centre, which DNA D5 explicitly rejects as identity.
- Relevant to the neural contrast: spreading activation is the historical bridge to connectionism, so the two traditions share an ancestor.

## Claim E02

Angle: A1 representation [R2]
Date: 2026-12-14
Status: mixed
Confidence: high (that the argument exists), medium (on how it fares today)
Source:
- Label: Fodor & Pylyshyn 1988, Cognition 28(1):3-71
- URL: https://www.sciencedirect.com/science/article/abs/pii/0010027788900315
- Type: critique
Notes:
- Claim: cognition needs productivity, systematicity and compositionality, which call for compositional representations and structure-sensitive operations. Connectionism either fails this or merely implements a classical architecture.
- DNA is on the "classical" side by construction: a relation (D3) is a structural constituent. Knowing "A blocks B" gives you the form "B blocked by A" (D4) with no learning.
- Caveat: later neural work (e.g. LLMs) shows partial systematicity. See R14 (2025) for the view that the critique still holds. The debate is not settled.

## Claim E03

Angle: A1 representation [R3]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Smolensky 1990, Artificial Intelligence 46(1-2):159-216
- URL: https://dl.acm.org/doi/10.1016/0004-3702(90)90007-M
- Type: paper (search-confirmed; abstract points only)
Notes:
- Role/filler binding by tensor product: a structure is the sum of (role vector x filler vector). It is recursive and degrades gracefully when saturated.
- This is the closest neural analogue of a datum with named relations. Cost: binding is superposed, so recovery is approximate, and the number of dimensions grows with depth.
- Smolensky's "proper treatment of connectionism" (BBS 1988) is the companion position paper. I found only its citation (via search), not its text. Treat its content as unverified.
- DNA reading: DNA keeps the roles discrete and exact; TPR makes them continuous and lossy. A reader inside an LLM (cynapse agent) never sees tensor-product structure. It reads text.

## Claim E04

Angle: A1 representation [R4]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Greff, van Steenkiste, Schmidhuber 2020
- URL: https://arxiv.org/abs/2012.05208
- Type: paper (survey/position)
Notes:
- The binding problem: networks fail to "dynamically and flexibly bind information that is distributed throughout the network", which limits compositional generalization. Proposed remedy: segregation, representation, composition of symbol-like entities.
- DNA gets entity separation for free by assigning each datum an identity at first reference (D6). A neural system has to learn segregation.
- This is why a DNA-backed agent can refer to "issue X" across turns with certainty. An LLM alone can only hold it as a token string in context.

## Claim E05

Angle: A1 representation [R5]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Kautz, "The third AI summer", AI Magazine 43(1), 2022; lecture 10 Feb 2020
- URL: https://onlinelibrary.wiley.com/doi/full/10.1002/aaai.12036
- Type: paper (lecture write-up)
Notes:
- Six-type taxonomy. Confirmed in search results: Symbolic Neuro symbolic (standard deep-learning NLP: symbols in, symbols out, neural in between), Symbolic[Neuro] (neural subroutine inside a symbolic solver, e.g. AlphaGo), Neuro[Symbolic] (a symbolic engine called by a neural system; Kautz thinks it has the most potential). Types Neuro;Symbolic, Neuro:Symbolic->Neuro and Neuro_Symbolic were not confirmed in my results. A secondary blog (https://harshakokel.com/posts/neurosymbolic-systems/) lists them. Treat the exact names of those three as unverified.
- Mapping: an agent that reads and writes DNA (cynapse) is Neuro[Symbolic] or Neuro;Symbolic. The LLM decides, and the datum network is the external symbolic structure it queries. DNA is not inside the model. In the first type, DNA tokens (names, IDs) are the symbols entering and leaving the model.
- The AAAI page itself returned an access-denied page to my fetch.

## Claim E06

Angle: A1 representation [R6]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Garcez & Lamb 2020, Neurosymbolic AI: The 3rd Wave
- URL: https://arxiv.org/abs/2012.05876
- Type: paper (survey/position)
Notes:
- Argues that deep learning should combine with knowledge representation and reasoning for explainability and trust. Covers the neural-symbolic community's two decades.
- It supports the thesis that an explicit, inspectable relation layer (D3) is the natural complement to a learned model. It is a position paper with no direct evidence for DNA.

## Claim E07

Angle: A1 representation [R7]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Battaglia et al. 2018, arXiv:1806.01261
- URL: https://arxiv.org/abs/1806.01261
- Type: paper (position/review/unification)
Notes:
- Graph networks put entities and relations into the network's inductive bias, for combinatorial generalization. They need the graph as input. Someone must supply the entities and edges.
- This is where DNA could feed neural models: a DNA network is a ready-made input graph with typed, explicit edges. DNA's D2 (information about two datums lives in the relation) matches the graph-network split into node, edge and global attributes. Reification (D3) matches edges carrying attributes.
- DNA's edges are recorded on both ends in different stores (D4). A GNN usually assumes one consistent graph, so a loader has to merge or reconcile the two ends at read time.

## Claim E08

Angle: A1 representation [R8]
Date: 2026-12-14
Status: contradicts
Confidence: medium
Source:
- Label: Bordes et al. 2013, TransE
- URL: https://papers.nips.cc/paper/2013/hash/1cecc7a77928ca8133fa24680a88d2f9-Abstract.html
- Type: paper
Notes:
- A relation is a translation vector: h + r ~ t. Trained on a ~1M-entity, 25k-relation, 17M-triple graph.
- Limits (unverified from memory, widely cited): a pure translation cannot model symmetric relations (r would have to be near zero) and handles one-to-many poorly. The abstract only reports the benchmark gain.
- Contrast with D3/D4: in TransE a relation is a vector with no identity of its own, no properties, and no stated inverse. DNA records "blocks" and "blocked by" explicitly. TransE would need a second learned vector.

## Claim E09

Angle: A1 representation [R9]
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: Sun et al. 2019, RotatE (ICLR 2019)
- URL: https://arxiv.org/abs/1902.10197
- Type: paper
Notes:
- Relations as rotations in complex space model symmetry/antisymmetry, inversion and composition. An inverse relation is the conjugate rotation.
- This is the nearest embedding match for D4: an inverse is a derived property of the relation vector. DNA writes the inverse as an explicit named end instead, and either end alone is enough. The embedding learns this from data and can be wrong. DNA states it.
- The result is a benchmark on link prediction, not on agent workloads.

## Claim E10

Angle: A1 representation [R10]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Nickel & Kiela 2017, Poincare embeddings
- URL: https://arxiv.org/abs/1705.08039
- Type: paper
Notes:
- Hyperbolic space embeds latent hierarchies compactly and beats Euclidean embeddings on data with hierarchy.
- Bears on D5. The embedding literature finds hierarchy is a geometry of the relation set, reachable from the relation edges, not a property of any node. That agrees with DNA's "hierarchy is a viewpoint". The hierarchy is recovered, not identity.
- Caveat: Nickel & Kiela embed hierarchy because the data (WordNet nouns) have a strong tree backbone. DNA's own claim is about issue and task systems, where hierarchies are looser. No evidence either way.

## Claim E11

Angle: A1 representation [R11]
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: Hernandez et al. 2023 (rev. Feb 2024), Linearity of relation decoding in transformer LMs
- URL: https://arxiv.org/abs/2308.09124
- Type: paper
Notes:
- For some relations the LM's decoding is well approximated by one linear map on the subject representation. Maps exist for factual, commonsense and linguistic relations. Many relations are predicted correctly without linear encoding. The authors call the strategy "heterogeneously deployed".
- So LLMs do contain relation-like structure (supports a loose analogy to D3). It is partial, per-relation, and not addressable: you cannot list, name or edit a relation in the weights as you can in DNA.
- I did not find the fraction of relations that were linear in the abstract. I do not give a number.

## Claim E12

Angle: A1 representation [R12]
Date: 2026-12-14
Status: supports
Confidence: high (toy-model result), low (as a description of production LLMs)
Source:
- Label: Elhage et al. 2022, Toy Models of Superposition
- URL: https://arxiv.org/abs/2209.10652
- Type: paper (toy models; Anthropic)
Notes:
- Neurons respond to several unrelated concepts (polysemanticity) because the network stores more sparse features than it has dimensions, in superposition.
- Direct answer to "is there a unit = datum": no. Even a feature is a direction, not a unit, and units mix features. DNA's one-to-one rule (an identity per concept, D6) has no counterpart.
- Caveat: the result is on toy models. Dictionary-learning work on production models (Anthropic's Scaling Monosemanticity, 2024) extends it, but my fetch of that page failed (too large), so I cannot cite it. Unverified.

## Claim E13

Angle: A1 representation [R13]
Date: 2026-12-14
Status: supports
Confidence: high (for the tested models), medium (for current models)
Source:
- Label: Berglund et al. 2023 (v4 May 2024), The Reversal Curse
- URL: https://arxiv.org/abs/2309.12288
- Type: benchmark / paper
Notes:
- Models fine-tuned on "A is B" do not infer "B is A"; the correct name scores no better than a random one. GPT-4 on celebrity-parent questions: 79% forward, 33% reverse. Held across model sizes and families (GPT-3, Llama-1). In-context, the model can reverse it.
- This is an LLM failure that D4 directly addresses: with both ends recorded and named, the reverse lookup is an index read, not an inference. It also shows why "either end alone is enough" matters: an LLM reading one end gets the fact.
- Caveat: tested on 2023-era models. Later models may do better (unverified). The in-context exception means a DNA view injected into the prompt works around it.

## Claim E14

Angle: A1 representation [R14]
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: Woydt et al. 2025 (v3 Jan 2026), Fodor and Pylyshyn's legacy
- URL: https://arxiv.org/abs/2506.01820
- Type: critique (position paper)
Notes:
- Argues that meta-learning claims of human-like systematic compositionality hold only in a narrow setup, and the F&P critique still stands.
- It is a position paper against one line of work (Lake & Baroni), so it does not show that no neural network is systematic. Use it as a current citation for the unresolved debate, not as proof.

## Claim E15

Angle: A1 representation [R15]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Pan et al. 2023/24, Unifying LLMs and knowledge graphs: a roadmap (IEEE TKDE)
- URL: https://arxiv.org/abs/2306.08302
- Type: paper (survey)
Notes:
- Frames LLMs as opaque and unreliable on facts, and KGs as explicit but costly to build and keep current. Proposes KG-enhanced LLMs, LLM-augmented KGs, and synergized use.
- Maps to DNA: reading DNA at read time (D1, "keep no copy") is KG-enhanced LLM without a second copy. An LLM that writes datums and relations is LLM-augmented KG. The cost-to-maintain concern is the same one D9 (one home per fact) addresses.
- Survey only. It reports no DNA-like system with D4-style two-ended links.

## Claim E16

Angle: A2 failure modes [F1]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Berglund et al., The Reversal Curse
- URL: https://arxiv.org/abs/2309.12288
- Type: paper
Notes:
- Models trained on "A is B" assign the correct name for "B is A" no more probability than a random name. Holds across GPT-3 and Llama-1 sizes; augmentation did not fix it. GPT-4 on celebrity parents: 79% forward vs 33% reverse. Shows a neural store holds each direction as a separate fact, so D4 (record both ends, each named from its own side) matches what a learned store needs. When the fact is in the prompt, the model reverses it fine, which supports "read from source" (D1) over parametric recall.
- Caveat: 2023 models; the GPT-4 number is not re-measured on current models here.

## Claim E17

Angle: A2 failure modes [F2]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Lv et al. BICO; Coda-Forno et al., Illusion of Latent Generalization
- URL: https://arxiv.org/abs/2311.07468 ; https://arxiv.org/abs/2604.04943
- Type: paper
Notes:
- Weakening: bidirectional or masked objectives lift reversal accuracy (BICO: Llama 0% to about 70%, per search snippet). Reverse training (2403.13799) and permutation training (2403.00758) also help. A 2026 controlled study (2601.02931, search-confirmed) attributes the failure to left-to-right order bias.
- Not overturned in kind: Coda-Forno et al. find little support for a single direction-neutral representation; forward and reverse appear stored as separate entries. So the fix adds a second entry, which is what D4 does explicitly. I found no fetched evaluation of current frontier chat models on the reversal curse (gap).

## Claim E18

Angle: A2 failure modes [F3]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Allen-Zhu and Li, Physics of Language Models 3.1
- URL: https://arxiv.org/abs/2309.14316
- Type: paper
Notes:
- Without paraphrase augmentation in pretraining, facts can be memorized yet unextractable (0% accuracy). Knowledge extraction depends on how the fact was expressed in training. Contrast with D9/D1: a symbolic store returns a fact by key regardless of phrasing. Synthetic biographies on small models; pretraining-level result.

## Claim E19

Angle: A2 failure modes [F4]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Petroni et al. LAMA; Meng et al. ROME; MEMIT
- URL: https://arxiv.org/abs/1909.01066 ; https://arxiv.org/abs/2202.05262 ; https://arxiv.org/abs/2210.07229
- Type: paper
Notes:
- LAMA (2019): BERT answers cloze relational queries competitively with some KB baselines, so LMs do act as soft, schema-free fact stores, and some relation types are learned much more easily than others. ROME: facts in GPT correspond to localized mid-layer MLP computations that can be edited; MEMIT scales to thousands of edits (GPT-J 6B, GPT-NeoX 20B). This partly supports "a fact has one home" inside a model (localization), but see F5: the home is not isolated. The neural fact home is a weight region, not an addressable, owned record (no D6 identity, no D10 context).
- Caveat: localization claims have been contested in later work (unverified from memory; not fetched).

## Claim E20

Angle: A2 failure modes [F5]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Cohen et al., RippleEdits; Zhong et al., MQuAKE
- URL: https://arxiv.org/abs/2307.12976 ; https://arxiv.org/abs/2305.14795
- Type: benchmark
Notes:
- RippleEdits (about 5,000 edits): popular editors "fail to introduce consistent changes"; an edit to one fact does not propagate to implied facts (Jack Depp son of Johnny Depp should make him Lily-Rose's sibling). MQuAKE: editors recall the edited fact but "fail catastrophically" on multi-hop questions that depend on it. In DNA terms, derived facts are views over relations (D1, D3, D5) and need no propagation; a parametric store copies the fact into many derived places. Direct support for D2/D9 ("each fact has one home", derive the rest).
- Both papers report the best fix keeps the edit outside the weights: in-context editing (RippleEdits baseline scored highest) and MeLLo external memory (MQuAKE). That is combination type (c): an external, single-home fact store with the LLM reading from it.
- Caveat: 2023, GPT-J/GPT-3.5-class models; newer long-context models were not tested in the abstracts.

## Claim E21

Angle: A2 failure modes [F6]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Press et al., Compositionality Gap; Balesni et al., Two-Hop Latent Reasoning
- URL: https://arxiv.org/abs/2210.03350 ; https://arxiv.org/abs/2411.16353
- Type: paper
Notes:
- Press 2022: GPT-3 family single-hop accuracy grows faster than multi-hop, so the gap persists with scale; chain of thought and self-ask narrow it, and self-ask lets a search engine answer sub-questions. Balesni 2024: Llama 3 8B and GPT-4o fine-tuned on two synthetic facts fail to compose them without chain of thought, yet succeed when one fact is natural; the authors conclude latent two-hop ability exists but depends on setup. Multi-hop over explicit relations (D3, D5 hierarchy as viewpoint) is traversal in DNA and a prompt-decomposition problem in an LLM. Mixed on weakening: later work shows capability depends on training conditions, so "LLMs cannot do two hops" is too strong.

## Claim E22

Angle: A2 failure modes [F7]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Peeters and Bizer, Using ChatGPT for Entity Matching; OpenSanctions Pairs
- URL: https://arxiv.org/abs/2305.03423 ; https://arxiv.org/html/2603.11051v1
- Type: paper
Notes:
- ChatGPT zero-shot reaches 82.35% F1 on a hard matching benchmark (matches RoBERTa trained on 2,000 examples). OpenSanctions Pairs (search-confirmed): LLMs up to 98.95% F1 vs 91.33% for the rule-based production matcher; gap grew from about 2 to over 7 F1 points between early 2023 and late 2025. So LLMs are a strong duplicate detector, which fits D8 (merge relates the duplicate, "superseded by") as a proposer-plus-record workflow. It does not settle DNA's semantic-uniqueness question: matching is a probabilistic judgment, so DNA's identity (D6, store plus native ID) should stay non-semantic and let an LLM propose D8 relations that a human or rule confirms. Not 100%, so unreviewed auto-merge is risky.

## Claim E23

Angle: A2 failure modes [F8]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Walters and Wilder, fabricated citations
- URL: https://www.nature.com/articles/s41598-023-41032-5
- Type: paper
Notes:
- (search-confirmed) 636 citations across 84 generated reviews: 55% fabricated with GPT-3.5, 18% with GPT-4; for GPT-4 book chapters 70% fabricated; fabrications often combine real author names with invented titles. Later audits (arXiv 2603.03299, 2505.18059, titles only from search) report rates falling across generations but nonzero. LLMs generate plausible identifiers; DNA identity (D6) is store plus native ID, taken from the store at first reference, so an identifier that does not resolve is detectably dangling. Strong support for "never mint identity by generation"; weakening: rate dropped with model generation, not eliminated.

## Claim E24

Angle: A2 failure modes [F9]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Gao et al., ALCE; Tilwani et al., REASONS
- URL: https://arxiv.org/abs/2305.14627 ; https://arxiv.org/abs/2405.02228
- Type: benchmark
Notes:
- ALCE (2023): best models lack complete citation support 50% of the time on ELI5. REASONS (v5 2026): advanced RAG cut hallucination 87.6% to 65.4% but abstention fell 5% to 0%; with misleading metadata several systems hallucinated over 85%. LLM provenance is reconstructed text, not a stored link. DNA records the owner store and the relation that carries a fact (D4, D7), so provenance is structural. Relevant to D1: "read from source" keeps the origin attached. Caveat: both measure cited text from retrieved passages, not typed owner of a datum; the mapping to D7 is by analogy.

## Claim E25

Angle: A2 failure modes [F10]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Zeng et al.; Access Denied Inc; Securing the Agent; ConfusedPilot
- URL: https://arxiv.org/abs/2402.16893 ; https://arxiv.org/abs/2506.00964 ; https://arxiv.org/html/2605.05287 ; https://arxiv.org/pdf/2408.04870v3
- Type: benchmark
Notes:
- Zeng 2024: RAG systems are vulnerable to leaking the private retrieval database. Access Denied Inc (ACL Findings 2025): model behavior on following access-rights rules varies significantly. Securing the Agent (2026, search-confirmed): ungated retrieval leaked cross-tenant data in 98-100% of probes; attribute-based gating before retrieval gave 0% leakage across 90 injection probes. ConfusedPilot: Copilot for M365 leaked via caching and misconfigured access. Retrieval ranks by relevance, not authorization. Supports D10: access control must be a property of the store/context enforced before the LLM sees data (and views composed at read time must filter per context). Prompt-level rules are weak; a secondary blog source (not fetched) claims a privacy system prompt cut leakage 15.8% to 5.1% but not unauthorized retrieval (unverified).
- Open risk for DNA: views across contexts (D10) are the leak point; the read-time composer must apply each store's ACL per reader.

## Claim E26

Angle: A3 combination [C1]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Pan et al., Unifying LLMs and KGs: A Roadmap
- URL: https://arxiv.org/abs/2306.08302
- Type: paper (survey/position)
Notes:
- Frames LLMs as opaque and weak at recalling facts; KGs as explicit and structured but hard to build and keep current. Three frameworks: KG-enhanced LLMs, LLM-augmented KGs (construction, completion, QA), synergized.
- Maps to DNA: DNA is on the KG side (explicit, auditable relations, D3); the LLM is a reader/writer. This is the "LLM-augmented KG" and "synergized" quadrants. Position paper, no empirical test; only the abstract was read.

## Claim E27

Angle: A3 combination [C2]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: GraphRAG (Edge et al.)
- URL: https://arxiv.org/abs/2404.16130
- Type: paper (vendor-run evaluation, Microsoft)
Notes:
- LLM extracts an entity graph, summarizes communities ahead of time, answers global questions by map-reduce over summaries. Claims "substantial improvements" over vector RAG on comprehensiveness and diversity for ~1M-token corpora (LLM-judged, global sensemaking questions only).
- Shows an explicit graph built BY an LLM and stored (a copy). That is the opposite of D1 "keep no copy"; DNA's views are composed at read time. The graph here is a derived index, not a source of truth.

## Claim E28

Angle: A3 combination [C3]
Date: 2026-12-14
Status: contradicts (for "graphs help generally")
Confidence: medium
Source:
- Label: RAG vs GraphRAG: A Systematic Evaluation and Key Insights (Han et al.)
- URL: https://arxiv.org/abs/2502.11371
- Type: benchmark
Notes:
- Same LLMs and retrieval config for both. Abstract: each has distinct strengths; selecting or combining strategies gives consistent gains. Search-result summary of the body (not confirmed by fetch, treat as medium): community/global GraphRAG often underperforms plain RAG on these datasets, contrary to the Microsoft paper; plain RAG is weaker on multi-hop.
- Implication for DNA: explicit relations help multi-hop, not everything. DNA should not expect graph structure alone to lift an agent's answers.

## Claim E29

Angle: A3 combination [C4]
Date: 2026-12-14
Status: contradicts (graph not always better)
Confidence: medium
Source:
- Label: When to use Graphs in RAG / GraphRAG-Bench (Xiang et al.)
- URL: https://arxiv.org/abs/2506.05690
- Type: benchmark
Notes:
- Abstract states "GraphRAG frequently underperforms vanilla RAG on many real-world tasks". Task ladder: fact retrieval, complex reasoning, summarization, creative generation. Search summary: graph processing adds noise on simple queries; helps on harder ones. Findings detail not read from the paper body.
- Caveat: these graphs are LLM-extracted from prose. A graph whose edges are human/tool-authored (DNA relations from GitHub/Linear links) is not covered; extraction noise (C9) may explain part of the shortfall. Unverified inference.

## Claim E30

Angle: A3 combination [C5]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: GraphRAG vs LightRAG indexing cost, measured in follow-up papers
- URL: https://arxiv.org/pdf/2505.24226 (E2GraphRAG); also https://arxiv.org/pdf/2607.11683 (RAGU); https://arxiv.org/abs/2410.05779 (LightRAG itself)
- Type: benchmark (third-party papers, via search snippets; PDFs not fetched)
Notes:
- E2GraphRAG per book (NovelQA): GraphRAG ~1.68M in / 1.78M out tokens (~$2.62); LightRAG ~714K in / 173K out (~$0.53). RAGU estimate: MS-GraphRAG ~40k tokens/doc, order-of-magnitude only. LiteSemRAG says both ~10k tokens/doc. LightRAG still costs 263M-564M construction tokens on some sets (ConRAG, via snippet).
- LightRAG's own abstract claims efficiency and incremental update but states no cost number. Cost of LLM graph building is paid on every re-index of changed prose. DNA's relations are authored at the source and read live, so it has no extraction bill (supports D1, D4). Follow-up methods that skip the LLM exist (LazyGraphRAG, LinearRAG, per snippets).

## Claim E31

Angle: A3 combination [C6]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Zep / Graphiti temporal knowledge graph
- URL: https://arxiv.org/html/2501.13956
- Type: paper (vendor-run; all authors at Zep AI)
Notes:
- Each edge carries four timestamps: t'_created/t'_expired (ingestion timeline) and t_valid/t_invalid (event timeline). An LLM compares a new edge to semantically related edges; on overlapping contradiction the old edge's t_invalid is set to the new edge's t_valid. "Graphiti consistently prioritizes new information." Facts are marked invalid, not deleted; raw episodes kept ("non-lossy").
- Compare D8 "superseded by": same stance, keep the old fact and mark it superseded. Differences: Graphiti invalidates by edge time ranges decided by an LLM per write (automated, newest-wins); DNA records the merge as an explicit relation between two datums (a visible, attributable act, and the old datum keeps identity). Graphiti has no analogue of D4 two-ended recording.
- Entity resolution (relevant to D8 merge): name embedding + full-text candidates, then an LLM decides duplicates and rewrites name/summary. Writes use predefined Cypher, not LLM-generated queries, "to reduce hallucination" - a design choice DNA shares in spirit (structured writes, not free text).
- Limits stated in paper: DMR is weak (60-message conversations fit in context); MemGPT could not be reproduced; single-session-assistant accuracy dropped (gpt-4o 94.6 -> 80.4); weaker models handle Zep's temporal data worse; incremental communities drift.

## Claim E32

Angle: A3 combination [C7]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Zep LongMemEval results (same paper, section 4.3)
- URL: https://arxiv.org/html/2501.13956
- Type: benchmark (vendor-run)
Notes:
- gpt-4o: full-context 60.2% vs Zep 71.2%; gpt-4o-mini: 55.4% vs 63.8%; context 115k vs 1.6k tokens; latency ~90% lower. Headline "up to 18.5%" is a relative gain (about 11 points absolute).
- Shows a retrieval-over-graph layer beating full context on a 115k-token benchmark, so structure plus selective recall helps when context is large. Models are 2024 vintage; later long-context models may narrow this (see C8).

## Claim E33

Angle: A3 combination [C8]
Date: 2026-12-14
Status: contradicts (graph memory beats simple baselines)
Confidence: medium
Source:
- Label: LoCoMo benchmark dispute: Mem0 vs Zep vs Letta
- URL: https://www.getzep.com/blog/lies-damn-lies-statistics-is-mem0-really-sota-in-agent-memory/ (Zep, vendor); https://arxiv.org/abs/2504.19413 (Mem0 paper, vendor); Letta result via https://signals.aktagon.com/articles/2026/02/benchmarking-ai-agent-memory-is-a-filesystem-all-you-need/ (secondary); summary via search of https://agentsystems.blog/agent-memory-benchmark and https://braindetox.kr/en/posts/memory_benchmark_scores_reliability_2026.html (not fetched)
- Type: critique / benchmark (all primary numbers vendor-run)
Notes:
- Mem0 paper (Apr 2025): graph variant (Mem0g) only ~2% above base Mem0; both below a full-context baseline per Zep's reading (full-context GPT-4o-mini 72.9 vs Mem0 graph 68.44, base 66.88). Mem0 scored Zep 65.99; Zep reran and reported 75.14 +/- 0.17 and blamed Mem0's setup (both speakers labeled "user", timestamps in message text, serial search). A scoring error in Zep's own first number (category 5) was found by Mem0's CTO and Zep corrected it (per search summary of the GitHub issue, unverified at primary).
- Letta: plain files + grep + semantic file search reached 74.0% on LoCoMo with GPT-4o-mini, above Mem0's graph 68.5%. Letta says it could not reproduce Mem0's MemGPT numbers.
- Third parties: reported Zep LoCoMo scores range 58 to 95 depending on who ran it and which grader (braindetox, agentsystems; snippets only). Vendor 2026 self-reports: Mem0 92.5, Zep 94.7 with GPT-5-class models; not comparable to 2025 numbers.
- Zep itself says LoCoMo (~16-26k tokens) fits in context and lacks knowledge-update tests. Bottom line: no benchmark here isolates "graph structure" as the cause of gains; a grep over files nearly ties graph memory. Treat all LoCoMo rankings as weak evidence.

## Claim E34

Angle: A3 combination [C9]
Date: 2026-12-14
Status: supports (D3/D1: authored relations beat extracted ones)
Confidence: medium
Source:
- Label: LLM knowledge-graph construction quality
- URL: https://arxiv.org/abs/2510.11297 (Are LLMs Effective KG Constructors?); https://arxiv.org/html/2411.17388 (GraphJudge); https://arxiv.org/pdf/2409.03284 (iText2KG); https://arxiv.org/pdf/2607.28662 (deduplication-aware extraction layer)
- Type: benchmark (findings from search snippets; papers not fetched)
Notes:
- 2510.11297: frontier LLMs mostly give relevant, document-faithful triples with limited hallucination, but behavior differs by stage; some models emit malformed JSON that loses triples.
- GraphJudge: zero-shot closed LLMs gain recall but lose accuracy via hallucination or missing domain knowledge (example: a wrong "Protein X cured Patient" triple).
- iText2KG: without an entity-resolution step the LLM fails to map similar entities/relations; doing entity and relation extraction together raises hallucination.
- 2607.28662: on one 45-page report, same real-world entity appeared as multiple nodes; baseline 579 entities with 174 hallucinated (80.9%); with dedup and ontology guidance ~400 and 1. Single-document case study, authors' own fix; may be the paper's worst-case baseline.
- Rates are very dataset and model dependent (another paper, 2602.13830, reports 2.4% anomalous triples, via snippet). Takeaway for DNA: duplicates are the persistent failure, which is exactly what D6 (identity = store + native ID) avoids by never inventing identity from text, and what D8 handles when it happens.

## Claim E35

Angle: A3 combination [C10]
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: LLMs assigning types/labels (perceived types, D7)
- URL: https://arxiv.org/pdf/2605.05476 (Unified benchmark for KG construction and GNNs); https://arxiv.org/html/2411.17388
- Type: benchmark (snippet only)
Notes:
- 2605.05476 reports typical noise in LLM-built graphs: incorrect relation types, overly generic or composite entities, ambiguous boundaries. That supports keeping LLM-assigned types separate from the owner type.
- D7 fits this: a perceived type recorded as a relation by the consumer (including an LLM agent) is attributable and revocable, and does not overwrite the owner type. I found no study that directly tests LLM-assigned types stored as separate attributable relations; that is a gap. Low confidence.

## Claim E36

Angle: A3 combination [C11]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Zep entity/fact resolution and A-MEM memory evolution
- URL: https://arxiv.org/html/2501.13956 ; https://arxiv.org/abs/2502.12110
- Type: paper
Notes:
- A-MEM (Zettelkasten-style): each memory is a note with LLM-written description, keywords, tags; the system links new notes to similar old ones and lets new entries UPDATE the context and attributes of old memories ("memory evolution"). Abstract gives no metrics ("superior improvement over SOTA baselines" on six models).
- Contrast with DNA: A-MEM rewrites old notes in place, which loses the original; D8 keeps the original and adds a relation. A-MEM links are similarity-based (neural-derived), not explicit asserted relations; D3 relations are asserted by an author. A-MEM gives no check against LLM-induced drift. Only the abstract was read.

## Claim E37

Angle: A3 combination [C12]
Date: 2026-12-14
Status: supports (LLM can propose merges; verify)
Confidence: medium
Source:
- Label: LLM entity matching benchmarks
- URL: https://arxiv.org/abs/2305.03423 (Peeters & Bizer, ChatGPT); https://arxiv.org/abs/2310.11244 (Peeters et al., GPT-4); https://arxiv.org/html/2608.18158v1 ; https://arxiv.org/html/2603.11051v1 (OpenSanctions Pairs)
- Type: benchmark (figures from search snippets)
Notes:
- Zero-shot ChatGPT 82.35% F1 on a hard product-matching task (88.29 with rules); GPT-4 >=89% F1 on 5 of 6 datasets; fine-tuned smaller models often beat GPT-4 zero-shot on 4 of 6. OpenSanctions pairs: GPT-4o ~99 F1 zero-shot vs a production rule matcher (exact comparison unverified).
- Counter: on Abt-Buy a simple rule baseline (F1 0.950) tied GPT-4o-mini zero-shot (0.948), and few-shot prompting made it worse (0.914).
- Implication for D8: LLMs are good enough to PROPOSE "superseded by" candidates; a wrong merge in DNA costs one reversible relation instead of destroyed nodes, because D8 keeps the duplicate. Models are 2023-2025; newer models likely better.

## Claim E38

Angle: A3 combination [C13]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: MCP authorization spec and the GitHub MCP exploit (Invariant Labs)
- URL: https://modelcontextprotocol.io/specification/2025-06-18/basic/authorization ; https://invariantlabs.ai/blog/mcp-github-vulnerability ; coverage https://www.theregister.com/security/2026/07/07/github-ai-agent-leaks-private-repos-when-asked-nicely/5267924 (search result only)
- Type: official docs / builder write-up
Notes:
- MCP: authorization is OPTIONAL; HTTP transports SHOULD use OAuth 2.1; servers MUST validate token audience and MUST NOT pass tokens through to upstream APIs; stdio servers take credentials from the environment. So the protocol delivers a per-user token to the source, which is the "read from source" path (D1): the source's own ACL answers.
- Invariant (May 2025): a malicious issue on a public repo made an agent with a broad GitHub MCP token read private repos and publish them in a public PR. Not a bug in the server; the agent was a confused deputy. Mitigations named: least-privilege tokens, per-session single-repo policy, monitoring; model alignment alone (Claude 4 Opus) did not stop it. A second case (GitLost, GitHub Agentic Workflows, 2026, per The Register/Noma search results) has the same shape.
- For D10: context = access-control unit helps only if the agent's token is scoped to one context. A DNA network spanning stores gives an agent a path across contexts by design (views across contexts), so this is a failure mode DNA must handle by scoping the READER, not the datum. The spec does not provide that scoping. Untrusted text (issue bodies) read through the network is an injection vector.

## Claim E39

Angle: A3 combination [C14]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: HEAMS: Holistic Evaluation of Agent Memory Systems
- URL: https://arxiv.org/abs/2611.20144
- Type: benchmark
Notes:
- Abstract: stored data may be revealed in the wrong context, hard to correct or delete, kept too long, or poisoned; "No memory system leads every performance benchmark"; high performance can coexist with poor privacy/security; recall policies cut inappropriate disclosure but reduce helpfulness. Per-system numbers (a search snippet gave Mem0 81.23, Letta 74.16, full context 93.83 on LoCoMo) were NOT confirmed on the abstract page; treat as unverified.
- Bears on D10: memory systems copy data into a single store with a single access boundary. DNA's no-copy rule (D1) avoids the "revealed in wrong context" and "hard to delete" problems for source data, but not for any LLM-written notes DNA agents store.

## Claim E40

Angle: A3 combination [C15]
Date: 2026-12-14
Status: supports
Confidence: low
Source:
- Label: MemGPT (Packer et al.)
- URL: https://arxiv.org/abs/2310.08560
- Type: paper
Notes:
- Tiered memory managed by the LLM itself (OS-style paging between context and external storage). Contrast (a): the LLM decides what to keep; DNA stores decide, by D9 each fact has one home. MemGPT's DMR result could not be reproduced by Zep (C6), so its numbers are contested. Abstract only.

## Claim E41

Angle: owner check [verification]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Hase, Bansal, Kim, Ghandeharioun, "Does Localization Inform Editing?" (NeurIPS 2023)
- URL: https://arxiv.org/abs/2301.04213
- Type: paper (abstract fetched)
Notes:
- Causal-tracing localization "does not provide any insight into which model MLP layer would be best to edit"; facts can be changed by editing weights outside where they appear stored.
- Weakens the reading of ROME/MEMIT as "a fact has one home in the weights". Strengthens the contrast with DNA D9.
