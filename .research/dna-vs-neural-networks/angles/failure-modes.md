# Angle: documented LLM failure modes vs DNA principles

Date: 2026-12-14. Method: arXiv abstract pages fetched (WebFetch) unless marked "search-confirmed" (seen in WebSearch results only) or "unverified". Abstract-level reading only; no full papers read.

## Source table

| # | Source | Year | Authors | URL | D-features | Type |
|---|---|---|---|---|---|---|
| S1 | The Reversal Curse | 2023 | Berglund, Tong, Kaufmann, Balesni, Stickland, Korbak, Evans | https://arxiv.org/abs/2309.12288 | D4 | (b) |
| S2 | BICO / Reverse training / SPT / Illusion of Latent Generalization | 2023-2026 | Lv et al.; Coda-Forno, Wang, Chaudhry | https://arxiv.org/abs/2604.04943 ; https://arxiv.org/abs/2311.07468 | D4 | (b), later weakening |
| S3 | Language Models as Knowledge Bases? | 2019 | Petroni et al. | https://arxiv.org/abs/1909.01066 | D1, D9 | (a) |
| S4 | ROME | 2022 | Meng, Bau, Andonian, Belinkov | https://arxiv.org/abs/2202.05262 | D2, D9 | (a) |
| S5 | MEMIT | 2022 | Meng, Sharma, Andonian, Belinkov, Bau | https://arxiv.org/abs/2210.07229 | D9 | (a) |
| S6 | RippleEdits | 2023 | Cohen, Biran, Yoran, Globerson, Geva | https://arxiv.org/abs/2307.12976 | D2, D3, D9 | (b) |
| S7 | MQuAKE | 2023 | Zhong, Wu, Manning, Potts, Chen | https://arxiv.org/abs/2305.14795 | D2, D3, D9 | (b), (c) |
| S8 | Physics of LMs 3.1 | 2023 | Allen-Zhu, Li | https://arxiv.org/abs/2309.14316 | D9, D4 | (a) |
| S9 | Compositionality gap / self-ask | 2022 | Press et al. | https://arxiv.org/abs/2210.03350 | D3, D5 | (b), (c) |
| S10 | Lessons from Studying Two-Hop Latent Reasoning | 2024 | Balesni, Korbak, Evans | https://arxiv.org/abs/2411.16353 | D3, D5 | (b) |
| S11 | Using ChatGPT for Entity Matching | 2023 | Peeters, Bizer | https://arxiv.org/abs/2305.03423 | D6, D8 | (c) |
| S12 | OpenSanctions Pairs | 2026 | (not captured) | https://arxiv.org/html/2603.11051v1 (search-confirmed) | D6, D8 | (c) |
| S13 | Fabrication and errors in bibliographic citations by ChatGPT | 2023 | Walters, Wilder | https://www.nature.com/articles/s41598-023-41032-5 (search-confirmed) | D6, D7 | (b) |
| S14 | ALCE | 2023 | Gao, Yen, Yu, Chen | https://arxiv.org/abs/2305.14627 | D1, D7 | (b), (c) |
| S15 | REASONS (Abstention vs Hallucination) | 2024 | Tilwani et al. | https://arxiv.org/abs/2405.02228 | D1, D7 | (b) |
| S16 | Good and Bad of RAG privacy | 2024 | Zeng et al. | https://arxiv.org/abs/2402.16893 | D10, D1 | (b) |
| S17 | Access Denied Inc | 2025 | Fazlija, Orlov, Sikdar | https://arxiv.org/abs/2506.00964 | D10 | (b) |
| S18 | Securing the Agent (multitenant retrieval) | 2026 | (not captured) | https://arxiv.org/html/2605.05287 (search-confirmed) | D10 | (b), (c) |
| S19 | ConfusedPilot | 2024 | RoyChowdhury et al. | https://arxiv.org/pdf/2408.04870v3 (search-confirmed) | D10 | (b) |

## Claims

## Claim F1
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

## Claim F2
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

## Claim F3
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Allen-Zhu and Li, Physics of Language Models 3.1
- URL: https://arxiv.org/abs/2309.14316
- Type: paper
Notes:
- Without paraphrase augmentation in pretraining, facts can be memorized yet unextractable (0% accuracy). Knowledge extraction depends on how the fact was expressed in training. Contrast with D9/D1: a symbolic store returns a fact by key regardless of phrasing. Synthetic biographies on small models; pretraining-level result.

## Claim F4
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

## Claim F5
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

## Claim F6
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Press et al., Compositionality Gap; Balesni et al., Two-Hop Latent Reasoning
- URL: https://arxiv.org/abs/2210.03350 ; https://arxiv.org/abs/2411.16353
- Type: paper
Notes:
- Press 2022: GPT-3 family single-hop accuracy grows faster than multi-hop, so the gap persists with scale; chain of thought and self-ask narrow it, and self-ask lets a search engine answer sub-questions. Balesni 2024: Llama 3 8B and GPT-4o fine-tuned on two synthetic facts fail to compose them without chain of thought, yet succeed when one fact is natural; the authors conclude latent two-hop ability exists but depends on setup. Multi-hop over explicit relations (D3, D5 hierarchy as viewpoint) is traversal in DNA and a prompt-decomposition problem in an LLM. Mixed on weakening: later work shows capability depends on training conditions, so "LLMs cannot do two hops" is too strong.

## Claim F7
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Peeters and Bizer, Using ChatGPT for Entity Matching; OpenSanctions Pairs
- URL: https://arxiv.org/abs/2305.03423 ; https://arxiv.org/html/2603.11051v1
- Type: paper
Notes:
- ChatGPT zero-shot reaches 82.35% F1 on a hard matching benchmark (matches RoBERTa trained on 2,000 examples). OpenSanctions Pairs (search-confirmed): LLMs up to 98.95% F1 vs 91.33% for the rule-based production matcher; gap grew from about 2 to over 7 F1 points between early 2023 and late 2025. So LLMs are a strong duplicate detector, which fits D8 (merge relates the duplicate, "superseded by") as a proposer-plus-record workflow. It does not settle DNA's semantic-uniqueness question: matching is a probabilistic judgment, so DNA's identity (D6, store plus native ID) should stay non-semantic and let an LLM propose D8 relations that a human or rule confirms. Not 100%, so unreviewed auto-merge is risky.

## Claim F8
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Walters and Wilder, fabricated citations
- URL: https://www.nature.com/articles/s41598-023-41032-5
- Type: paper
Notes:
- (search-confirmed) 636 citations across 84 generated reviews: 55% fabricated with GPT-3.5, 18% with GPT-4; for GPT-4 book chapters 70% fabricated; fabrications often combine real author names with invented titles. Later audits (arXiv 2603.03299, 2505.18059, titles only from search) report rates falling across generations but nonzero. LLMs generate plausible identifiers; DNA identity (D6) is store plus native ID, taken from the store at first reference, so an identifier that does not resolve is detectably dangling. Strong support for "never mint identity by generation"; weakening: rate dropped with model generation, not eliminated.

## Claim F9
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Gao et al., ALCE; Tilwani et al., REASONS
- URL: https://arxiv.org/abs/2305.14627 ; https://arxiv.org/abs/2405.02228
- Type: benchmark
Notes:
- ALCE (2023): best models lack complete citation support 50% of the time on ELI5. REASONS (v5 2026): advanced RAG cut hallucination 87.6% to 65.4% but abstention fell 5% to 0%; with misleading metadata several systems hallucinated over 85%. LLM provenance is reconstructed text, not a stored link. DNA records the owner store and the relation that carries a fact (D4, D7), so provenance is structural. Relevant to D1: "read from source" keeps the origin attached. Caveat: both measure cited text from retrieved passages, not typed owner of a datum; the mapping to D7 is by analogy.

## Claim F10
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

## Gaps
- No fetched test of current frontier models (2025-2026) on the reversal curse or two-hop with natural facts.
- Entity-conflation (ambiguous names) benchmarks not located beyond entity matching.
- Localization claims in ROME and later critiques not fetched.
