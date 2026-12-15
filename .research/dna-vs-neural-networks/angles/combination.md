# Angle: how explicit graphs and LLMs are combined in practice (DNA as substrate for LLM agents)

Date: 2026-12-14. All URLs below were fetched or returned by search in this session unless marked unverified.

## Sources

| Source | Year | Who | URL | D-features | Kind |
|---|---|---|---|---|---|
| Unifying LLMs and KGs: A Roadmap | 2023 (v3 2024, TKDE) | Pan, Luo, Wang, Chen, Wang, Wu | https://arxiv.org/abs/2306.08302 | D1, D3 | (c) |
| From Local to Global: Graph RAG | 2024 (v2 2025) | Edge et al., Microsoft | https://arxiv.org/abs/2404.16130 | D3, D1 | (c), cost |
| LightRAG | 2024 | Guo et al., HKU | https://arxiv.org/abs/2410.05779 | D3 | (c) |
| RAG vs GraphRAG: systematic evaluation | 2025 | Han et al. | https://arxiv.org/abs/2502.11371 | D3 | (b) |
| When to use Graphs in RAG (GraphRAG-Bench) | 2025 | Xiang et al. | https://arxiv.org/abs/2506.05690 | D3 | (b) |
| Zep / Graphiti | 2025 | Rasmussen et al., Zep AI (vendor) | https://arxiv.org/abs/2501.13956 (HTML https://arxiv.org/html/2501.13956) | D8, D3, D6 | (c) |
| Mem0 | 2025 | Chhikara et al., Mem0 (vendor) | https://arxiv.org/abs/2504.19413 | D3, D8 | (c) |
| A-MEM | 2025 (NeurIPS 2025) | Xu et al. | https://arxiv.org/abs/2502.12110 | D3, D5, D8 | (c) |
| MemGPT | 2023 | Packer et al. | https://arxiv.org/abs/2310.08560 | D1, D9 | (a)(c) |
| Zep rebuttal to Mem0 | 2025 | Zep (vendor) | https://www.getzep.com/blog/lies-damn-lies-statistics-is-mem0-really-sota-in-agent-memory/ | n/a | critique |
| Letta filesystem benchmark | 2025 | Letta (vendor) | secondary: https://signals.aktagon.com/articles/2026/02/benchmarking-ai-agent-memory-is-a-filesystem-all-you-need/ (letta.com returned 403) | D1 | critique |
| HEAMS | 2026 | Goel et al. | https://arxiv.org/abs/2611.20144 | D10 | benchmark |
| KG construction papers | 2024-26 | various | see C9-C11 | D7, D8 | benchmark |
| LLM entity matching | 2023-26 | Peeters & Bizer; others | see C12-C13 | D8 | benchmark |
| MCP authorization spec | 2025 | MCP project | https://modelcontextprotocol.io/specification/2025-06-18/basic/authorization | D1, D10 | official docs |
| Invariant Labs GitHub MCP exploit | 2025 | Invariant Labs | https://invariantlabs.ai/blog/mcp-github-vulnerability | D10, D1 | builder write-up |

## Claims

## Claim C1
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

## Claim C2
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

## Claim C3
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

## Claim C4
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

## Claim C5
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

## Claim C6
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

## Claim C7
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

## Claim C8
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

## Claim C9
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

## Claim C10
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

## Claim C11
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

## Claim C12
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

## Claim C13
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

## Claim C14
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

## Claim C15
Date: 2026-12-14
Status: supports
Confidence: low
Source:
- Label: MemGPT (Packer et al.)
- URL: https://arxiv.org/abs/2310.08560
- Type: paper
Notes:
- Tiered memory managed by the LLM itself (OS-style paging between context and external storage). Contrast (a): the LLM decides what to keep; DNA stores decide, by D9 each fact has one home. MemGPT's DMR result could not be reproduced by Zep (C6), so its numbers are contested. Abstract only.

## Synthesis by D-feature

- D1 (read from source, no copy): GraphRAG/LightRAG/Zep/Mem0 all build and hold a derived copy, with LLM extraction cost (C2, C5) and staleness risk (Zep's community drift, C6). MCP is the live-read route (C13). No source found that benchmarks "live read through MCP" against a built graph index; open gap.
- D3/D4 (explicit authored relations): LLM-extracted graphs show duplicates, wrong relations, wrong types (C9, C10), and often do not beat vector RAG (C3, C4). Gains cluster on multi-hop. No study tests human/tool-authored relations versus extracted ones; that would be the direct test of DNA's bet.
- D6/D8 (identity, merge, supersede): the closest practice is Graphiti invalidation and LLM entity resolution (C6, C12). They agree on keeping history and disagree on who decides and how visible it is.
- D7 (perceived types): matches the observed unreliability of LLM-assigned types (C10), but untested as a design.
- D10 (context/ACL): the live risk is the agent as confused deputy across stores (C13), and memory-system privacy gaps (C14).
- Benchmarks caveat: nearly every memory/graph result is vendor-run, on models from 2024-25, with disputed baselines (C8).
