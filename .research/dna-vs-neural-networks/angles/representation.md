# DNA vs neural networks and LLMs: the representational contrast

Date: 2026-12-14. Fetched = I opened the page this session. "Search-confirmed" = seen in search results only.
Details marked "unverified" come from memory.

## Core contrast
DNA stores knowledge as identified units (D6) joined by named, explicit, reified relations (D3, D4).
A neural network stores it as distributed weights. No unit corresponds to a datum, and no weight or
edge corresponds to a relation. Every source below is a way of getting at that gap.

## Sources

| # | Source | Year | Who | URL | Bears on | Kind |
|---|---|---|---|---|---|---|
| R1 | Quillian, "Semantic Memory" | 1968 | M. R. Quillian (in Minsky, ed.) | https://philpapers.org/rec/QUISN (search-confirmed; also bibliographic pages) | D3, D5 | (a), common ancestor |
| R2 | Fodor & Pylyshyn, "Connectionism and cognitive architecture" | 1988 | Fodor, Pylyshyn | https://www.sciencedirect.com/science/article/abs/pii/0010027788900315 (search-confirmed) | D2, D3, D7 | (a), (b) |
| R3 | Smolensky, "Tensor product variable binding..." | 1990 | P. Smolensky | https://dl.acm.org/doi/10.1016/0004-3702(90)90007-M (search-confirmed) | D3, D6 | (c) |
| R4 | Greff et al., "On the Binding Problem in ANNs" | 2020 | Greff, van Steenkiste, Schmidhuber | https://arxiv.org/abs/2012.05208 (fetched) | D6, D2 | (a), (b) |
| R5 | Kautz, "The third AI summer" (Engelmore lecture) | 2020 talk / 2022 article | H. Kautz | https://onlinelibrary.wiley.com/doi/full/10.1002/aaai.12036 (search-confirmed; AAAI page blocked) | all | (c) |
| R6 | Garcez & Lamb, "Neurosymbolic AI: the 3rd wave" | 2020 | Garcez, Lamb | https://arxiv.org/abs/2012.05876 (fetched) | all | (c) |
| R7 | Battaglia et al., "Relational inductive biases, deep learning, and graph networks" | 2018 | Battaglia + 26 (DeepMind) | https://arxiv.org/abs/1806.01261 (fetched) | D3, D4 | (c) |
| R8 | Bordes et al., TransE | 2013 | Bordes, Usunier, Garcia-Duran, Weston, Yakhnenko | https://papers.nips.cc/paper/2013/hash/1cecc7a77928ca8133fa24680a88d2f9-Abstract.html (fetched) | D3, D4 | (a) |
| R9 | Sun et al., RotatE | 2019 | Sun, Deng, Nie, Tang | https://arxiv.org/abs/1902.10197 (fetched) | D3, D4 | (a), (c) |
| R10 | Nickel & Kiela, Poincare embeddings | 2017 | Nickel, Kiela | https://arxiv.org/abs/1705.08039 (fetched) | D5 | (a) |
| R11 | Hernandez et al., "Linearity of relation decoding" | 2023 | Hernandez, ..., Andreas, Belinkov, Bau | https://arxiv.org/abs/2308.09124 (fetched) | D3, D7 | (a) |
| R12 | Elhage et al., "Toy models of superposition" | 2022 | Elhage, ..., Amodei, Olah (Anthropic) | https://arxiv.org/abs/2209.10652 (fetched) | D6 | (a) |
| R13 | Berglund et al., "The Reversal Curse" | 2023 | Berglund, ..., Evans | https://arxiv.org/abs/2309.12288 (fetched) | D4, D3 | (b) |
| R14 | Woydt et al., "Fodor and Pylyshyn's legacy" | 2025 | Woydt, ..., Kersting | https://arxiv.org/abs/2506.01820 (fetched) | D2, D3 | (b) |
| R15 | Pan et al., "Unifying LLMs and knowledge graphs: a roadmap" | 2023/24 | Pan, Luo, Wang, Chen, Wang, Wu | https://arxiv.org/abs/2306.08302 (fetched) | D1, D3, D9 | (c) |

## Evidence

## Claim R1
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

## Claim R2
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

## Claim R3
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

## Claim R4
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

## Claim R5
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

## Claim R6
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

## Claim R7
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

## Claim R8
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

## Claim R9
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

## Claim R10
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

## Claim R11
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

## Claim R12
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

## Claim R13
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

## Claim R14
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

## Claim R15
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

## Map to DNA features

| DNA | Neural counterpart | Finding |
|---|---|---|
| D6 identity | Superposition, binding problem (R4, R12) | No unit = datum in weights. Identity must be supplied from outside. DNA gives the model a stable referent. |
| D3 reified relations | Relation vectors (R8, R9), role/filler tensors (R3), linear relation maps (R11) | Neural relations are anonymous vectors/maps, partial, not listable or editable. DNA relations are named objects, and can be data themselves. |
| D4 two-ended | RotatE inversion (R9), Reversal Curse (R13) | LLMs fail inverses; embeddings learn them. DNA states both. |
| D5 hierarchy as view | Poincare geometry (R10) | Hierarchy is recoverable from relations. Agrees with "view, not identity". |
| D7 perceived types | Heterogeneous relation encoding (R11) | Not found: no source on consumer-specific types in networks. A model's "type" of a datum is implicit in context. Gap. |
| D2 / D9 | F&P systematicity (R2, R14), GNN node/edge split (R7) | Splitting self-information from relational information mirrors the graph-network design. |
| D1 / read time | KG+LLM roadmap (R15), Kautz types (R5) | DNA is an external symbolic layer an LLM reads. Neuro[Symbolic] pattern. |

## Gaps and cautions
- No source tests DNA-like two-ended, multi-store links against a neural baseline. Everything above is analogy.
- Nothing found on perceived types (D7) in neural models. Do not claim a result.
- F&P (R2) and Quillian (R1) are search-confirmed only, so I give no direct quotes.
- Scaling Monosemanticity (Anthropic 2024) and the TransE symmetry limit are from memory: unverified.
