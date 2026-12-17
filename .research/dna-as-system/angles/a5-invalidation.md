# A5: dependency-driven invalidation

Date: 2026-12-16

## Summary

Docker step invalidation and "agentic context slice invalidation" are two instances of one mechanism. A derived thing records which inputs it was built from, with a version stamp for each. When an input changes, the derived thing is marked stale or is checked before reuse. Optionally, if the rebuilt output is unchanged, propagation stops (early cutoff).

- Docker's classic cache is a linear chain. Each step is matched by its instruction text and its parent layer, plus file checksums for COPY/ADD. One miss invalidates every later step. BuildKit stores the work as a DAG, where each vertex is keyed by its inputs, so unrelated branches survive.
- Prompt caching (Anthropic, OpenAI) has the same linear shape. The cache is a prefix hash, so any change at or before a breakpoint invalidates everything after it.
- "Agentic context slice invalidation algorithm" does not exist under that name. I found no source that uses the phrase. The closest real work is Concord (arXiv 2610.05281): it links each piece of agent context to a source and version, and it invalidates on source change events. Second closest: "Invalidation Contracts for Cross-Episode Agent Memory" (arXiv 2609.00243), which uses version stamps. A code-graph-rag module is literally named `context_slice.py`, and its PR shows a stale-cache bug. See A5-14 to A5-18.
- The general theory is Build Systems à la Carte: a scheduler plus a rebuilder, with traces. Salsa adds revisions and backdating.

For DNA, the mechanism fits as a system capability. DNA already owns identities, relations and a metadata cache, and P4 says every derived copy names its home. Dependency-driven invalidation is P4 plus two more things: a version stamp on each datum, and a change feed. It stops at one point. DNA cannot know that an agent's reasoning used a datum unless the slice records the use.

## Table

| Mechanism | Keyed or recorded | Trigger | Push or pull | Early cutoff | Lesson for DNA |
| --- | --- | --- | --- | --- | --- |
| Docker classic layer cache | Instruction text, parent layer, COPY/ADD file metadata checksum, build args | Any mismatch in order | Pull (checked at build) | No. Later steps rebuild | Linear chain over-invalidates. Do not model derived things as a sequence |
| BuildKit solver (LLB DAG) | Vertex digest over its inputs; selectors name which files of an input are used | Digest or content-checksum change | Pull | Yes, content-based: same content after a path change reuses the cache | Record per-input selectors, not whole inputs. Content hash after the cheap check |
| BuildKit remote cache | Same keys, exported as manifests to registry, local dir, S3, gha | Explicit `--cache-from` | Pull | Same as solver | A derived index can live outside the home store if keys travel with it |
| Bazel action cache | Action digest (command, allowed env, input digests) maps to output hashes; files in CAS | Input digest change | Pull | Yes | Separate "what it was built from" (AC) from "what it holds" (CAS) |
| Nix input-addressed | Hash of the derivation and its inputs | Any input change, even inert | Pull | No | Identity by inputs makes a harmless change ripple through all dependents |
| Nix content-addressed (experimental) | Hash of output content | Output content change | Pull | Yes, by design | Identity by content enables cutoff |
| Make / Excel dirty bit | A dirty flag per node | Input change | Push | Only if the flag is cleared when output is unchanged | Push is cheap but needs an explicit clear step for cutoff |
| Shake / Ninja verifying traces | Hashes of dependency values from last run | Hash differs | Pull | Yes | Record dependency values or hashes, not only names |
| CloudBuild / Bazel constructive traces | Same, plus the value itself | Hash differs | Pull | Yes | Can restore a value without recomputing |
| Salsa (rust-analyzer) | Global revision, `changed_at` per value, dependency list per query, durability | Revision moved and a dependency's change revision is newer | Pull (verify on demand) | Yes, "backdating" | Version stamps plus on-demand verification. Durability skips walks over stable data |
| Prompt cache (Anthropic, OpenAI) | Cumulative hash of tools, system, messages up to a breakpoint; KV tensors | Any earlier byte differs, or TTL | Pull (hash at request) | No | Order stable content first. A moving field early in the prefix kills reuse |
| Cursor index | Merkle tree of file and folder hashes; embeddings cached by chunk content | Hash differs at a node | Pull on sync (tree diff) | Yes, per chunk content | A tree of hashes finds the changed part cheaply |
| Aider repo map | File dependency graph ranked within a token budget | Rebuilt per request (docs state no finer trigger) | Pull | Not documented | Not an invalidation design. It re-derives |
| Concord (arXiv 2610.05281) | Context block linked to source ID, observed version, range; links both ways | Source change event, with range overlap | Push, polling optional | No (range overlap is a filter, not cutoff) | Closest to the owner's phrase. Needs a change feed and a reverse index |
| Invalidation contracts (arXiv 2609.00243) | Version stamp on each cached recovery fix | Version stamp differs | Pull (checked by client) | Not applicable | Row-level eviction beats table-level. Precision matters |

## What DNA would own vs what cynapse would own

DNA would own, as general capabilities that do not know about agents:

1. **Version stamp per datum.** A value that changes when the datum's content or relations change. For stores that give no stamp, DNA computes a hash of the fields it cares about. Sources: native `updated_at`, ETag, or a content hash.
2. **Derivation record.** For each derived thing (backlink, cache entry, index entry, a stored slice): its home, plus the list of `(datum identity, selector, version stamp seen)` it was derived from. The selector says which part of the datum was used, as BuildKit selectors and Concord ranges do. This is P4 extended with versions and selectors.
3. **Relations as dependency edges.** A stated relation or association is itself a derivation input. A derived thing that depends on "all children of X" depends on X's relation set, so the record must name the relation and not only the datums.
4. **Reverse index.** From datum to the derived things that depend on it. Needed for push.
5. **Change feed.** An ordered log of "datum D moved from stamp S1 to S2", fed by store webhooks, polling and DNA's own writes. A global revision counter (the Salsa idea) gives readers a cheap "has anything changed since revision R" test.
6. **Staleness API.** For a derivation record, answer `fresh`, `stale`, or `unknown`, and say which inputs moved. Two modes: check on read (pull) and subscribe (push).
7. **Early cutoff.** When a rebuild produces an output with the same content hash, keep the old stamp on the derived thing so its own dependents stay fresh. This only works if derived things have stamps too, which means derived things are datums or datum-like.
8. **Repair worker policy.** Push marks stale and queues repair. Pull verifies on read. A schedule sweeps what events missed. All three are needed because events can be lost (A5-17).
9. **Alias handling.** A moved datum keeps its identity and gains an alias. Records must key on identity, not on handle, or a transfer will look like a deletion.

Cynapse would own:

1. **What a slice is.** Which datums, which selectors, and in what order the agent saw them.
2. **Registering the slice.** Writing the derivation record for each context block it hands to an agent, through the DNA API.
3. **Handling policy.** On stale: refresh, annotate, suppress, or force a re-read (the Concord policies). This is agent-facing and depends on the model and the task.
4. **Prompt layout.** Putting stable blocks first so the provider prefix cache survives (A5-09, A5-10). DNA cannot see the prompt.
5. **Reasoning dependence.** Summaries, plans and decisions an agent derived from a stale block. Concord states it does not revise these (A5-15). Cynapse can store each summary as a derived thing with a derivation record, so DNA can mark it stale. It cannot be inferred.

The boundary: DNA answers "which of the things derived from these datums are out of date, and why". Cynapse decides what to do about it and whether an agent's output counts as derived from a datum.

## Push vs pull fit

- **On read (pull):** simplest and always correct if stamps are reliable. Cost is a stamp lookup per input. Salsa and Bazel work this way. Good for the metadata cache.
- **On events (push):** needed for low latency and for agents that hold context for a long time. Needs the reverse index. Fails silently when events are lost or edits happen out of band (A5-15).
- **On schedule:** the sweep that closes gaps in push. A Merkle-style summary per store (Cursor, A5-12) makes the sweep cheap.
- Suggested fit: push to mark, pull to verify before use, schedule to repair. This is the Build Systems à la Carte "dirty bit plus verifying trace" combination, which keeps early cutoff.

## Evidence

## Claim A5-01

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Docker docs, Build cache invalidation
- URL: https://docs.docker.com/build/cache/invalidation/
- Type: official docs
Notes:
- The builder compares each instruction with the cached layer. If no cached layer matches exactly, the cache is invalidated.
- For RUN, only the command string is used to find a match. The container filesystem is not inspected.
- For ADD, COPY and RUN --mount=type=bind, a checksum is computed from file metadata. A change in metadata rejects the cache. A change in mtime alone does not.
- Build arguments invalidate the cache. Secret contents are not part of the cache. Secret IDs and mount paths are.
- "Once the cache is invalidated, all subsequent Dockerfile commands generate new images and the cache isn't used." The page gives the rule, not the reason.
- The page gives no formal key algorithm. It says to order instructions from least to most frequently changed.

## Claim A5-02

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: moby/buildkit, solver design notes
- URL: https://raw.githubusercontent.com/moby/buildkit/master/docs/dev/solver.md
- Type: code
Notes:
- A build is a content-addressable graph. Each vertex digest covers the definition graph up to that vertex, including all inputs.
- Each operation supplies a CacheMap. Its digest is combined with the cache keys of its inputs.
- Selectors adjust an input's key. LLB uses them to record which files of an input snapshot are used.
- Content-based cache: after an input finishes, a ComputeDigestFunc hashes file contents. If a copy's source path changed but contents did not, the cached result is reused.
- Content hashing is postponed to a "cache-slow" state because hashing every step is too slow.
- Root vertices need a stable digest, such as an image manifest digest or a git commit SHA. A name like `alpine:latest` is only valid within one solver run.
- The solver supports partial cache chains.

## Claim A5-03

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Docker docs, Cache storage backends
- URL: https://docs.docker.com/build/cache/backends/
- Type: official docs
Notes:
- Backends: inline, registry, local, gha (beta), s3 and azblob (experimental).
- Export uses `--cache-to` and import uses `--cache-from`. Both must be explicit.
- Mode `min` caches only layers in the final image. Mode `max` caches all layers, including intermediate steps, and tends to get more hits.
- The page says nothing about cache mounts. I did not find a primary source on cache mounts in this pass.
- The solver notes (A5-02) say remote cache data is loaded only for the final node that matches.

## Claim A5-04

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Build Systems à la Carte (ICFP 2018) and JFP 2020 version, via search summary of the paper text
- URL: https://www.microsoft.com/en-us/research/uploads/prod/2018/03/build-systems.pdf
- Type: paper
Notes:
- I could not read the PDF text directly. The points below come from a search summary quoting the paper, so confidence in exact wording is lower. The ideas are well established.
- A build system is a scheduler plus a rebuilder.
- Verifying traces record hashes of the dependency values used last time. If any differs, the key is dirty. They support dynamic dependencies, minimality and early cutoff.
- Constructive traces also store the resulting value. Bazel and CloudBuild use this. In practice the trace store holds hashes and a separate content-addressable store holds the values.
- Deep constructive traces (Buck, Nix) record only hashes of terminal inputs and cannot support early cutoff.
- Early cutoff: if a task's result is unchanged, dependents need not run. Make and Excel lack it. Shake and Bazel have it.
- A dirty-bit rebuilder can be minimal and support early cutoff if it clears the bit when a recomputed result is unchanged.
- The paper's conclusion: a suspending scheduler with constructive traces would be minimal and support early cutoff and dynamic dependencies.

## Claim A5-05

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Salsa book, the algorithm
- URL: https://salsa-rs.github.io/salsa/reference/algorithm.html
- Type: official docs
Notes:
- The database keeps one global revision. Each input write increments it. Each input records the revision in which it last changed.
- Each tracked function stores its result, its dependencies, and the revisions when those dependencies last changed.
- Verification happens on demand, when the function is called again in a newer revision. If no dependency changed, the cached value is returned.
- Backdating: if a function is re-run and its output equals the old output, the old change revision is kept, so dependents stay valid.
- Durability: inputs are tagged by how often they change. Salsa records the last revision per durability level. A function that depends only on high-durability inputs is valid if only a low-durability input changed.
- The page does not define `verified_at`. It links to a separate page that I did not read.

## Claim A5-06

Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Bazel, Remote caching
- URL: https://bazel.build/remote/caching
- Type: official docs
Notes:
- An action has inputs, output names, a command line and environment variables. Only allowlisted environment variables are part of the definition.
- The action cache (AC) maps action hashes to result metadata. The CAS holds output files by hash. Result metadata lists output names and content hashes.
- Tools outside the workspace are not tracked. Two users with different compilers in `/usr/bin` can wrongly share hits.
- The page does not state outright that input file digests are hashed into the key. That is implied, not quoted.
- Lesson: a key is only as good as the list of inputs. An unrecorded input gives a wrong hit.

## Claim A5-07

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Nix manual, content-addressing derivations
- URL: https://nix.dev/manual/nix/latest/store/derivation/outputs/content-address
- Type: official docs
Notes:
- With input addressing, changing only a fetch URL changes the output paths of the derivation and all derivations depending on it. For a core dependency such as Glibc this means massive rebuilds for a change that "cannot have a real effect".
- A content-addressed output depends only on the store object itself.
- Floating content-addressed derivations are experimental. Only fixed-output content addressing is stable.
- The page does not mention early cutoff or realisations by name. The link to A5-04 is my inference.

## Claim A5-08

Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: Adapton and Skip/Reactive
- URL: none read
- Type: paper
Notes:
- I did not fetch primary sources for Adapton or Skip in this pass. Do not rely on this angle for them. Salsa (A5-05) covers the same ground: dependency recording, dirty checking, reuse.

## Claim A5-09

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Anthropic docs, Prompt caching
- URL: https://platform.claude.com/docs/en/build-with-claude/prompt-caching
- Type: official docs
Notes:
- Caching covers the prefix in order: tools, system, messages, up to the block marked with `cache_control`.
- The hash is cumulative. Changing any block at or before the breakpoint gives a different hash next request.
- A change at one level invalidates that level and all later ones. A tool change invalidates everything. A system change keeps tools. A message change keeps tools and system.
- Hits need 100 percent identical segments. Key order in JSON must be stable.
- A breakpoint on a block with a timestamp or the new user message never hits. Put the breakpoint on the last block that is identical across requests.
- Default lifetime is 5 minutes, refreshed on each hit.
- To change instructions without invalidating, append a system message to `messages` on supported models. The cached prefix stays.
- Same shape as Docker's linear chain (A5-01), with the same remedy: put stable things first.

## Claim A5-10

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: OpenAI docs, Prompt caching
- URL: https://developers.openai.com/api/docs/guides/prompt-caching
- Type: official docs
Notes:
- "Cache reuse requires the entire rendered prefix to match." A change before a breakpoint breaks the match from that point on.
- The cache stores KV tensors, not tokens. Entries live on individual machines. Routing uses a hash of the initial tokens and an optional `prompt_cache_key`.
- Caches are not shared across organizations and cannot be cleared manually.
- Retention is 30 minutes or 12 hours on GPT-5.6+, with a stated write surcharge.

## Claim A5-11

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Manus, Context Engineering for AI Agents
- URL: https://manus.im/blog/Context-Engineering-for-AI-Agents-Lessons-from-Building-Manus
- Type: blog (builder write-up)
Notes:
- The author calls KV-cache hit rate "the single most important metric for a production-stage AI agent".
- Input to output ratio is about 100 to 1. With Claude Sonnet, cached input costs 0.30 USD per million tokens and uncached 3 USD, a 10x difference (the author's figure for that model at the time).
- Practices: stable prefix, no timestamp at the start of the system prompt, append-only context, deterministic JSON serialization, explicit breakpoints.
- Do not change the tool list mid-task, because tools sit early in the context. Manus masks token logits instead.
- This is cache-hit tuning for the provider. It is not source-change invalidation. It shows a tension: edits in place break the prefix cache, so fresh data should be appended, not patched in earlier blocks.

## Claim A5-12

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Cursor, Securely indexing large codebases
- URL: https://cursor.com/blog/secure-codebase-indexing
- Type: blog (builder write-up)
Notes:
- A Merkle tree holds a hash of each file and each folder, derived from children. An edit changes the file hash and its ancestors' hashes.
- Client and server compare trees and walk only branches whose hashes differ.
- A 50,000-file workspace is about 3.2 MB of names and hashes.
- Embeddings are cached by chunk content, so unchanged chunks are not re-embedded. This is early cutoff at chunk level.
- A simhash of the tree finds a similar existing index to reuse. P99 time to first query fell from 4.03 hours to 21 seconds (the author's figure).
- No sync interval is given.

## Claim A5-13

Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: Aider, Repository map
- URL: https://aider.chat/docs/repomap.html
- Type: official docs
Notes:
- The map is built from a file dependency graph, ranked, and fitted to a token budget (default 1k tokens).
- A map is sent with each change request and is sized by the state of the chat.
- The page names no invalidation trigger and does not mention caching. Aider re-derives per request. This is not an invalidation design.

## Claim A5-14

Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Liu, Fang, Qian, "When Agent Context Goes Stale: Incoherence in Volatile Agent Context" (arXiv 2610.05281, AgenticOS Workshop at SOSP 2026)
- URL: https://arxiv.org/abs/2610.05281
- Type: paper
Notes:
- Proposes Concord, a context coherence framework. The authors compare the problem to cache coherence.
- Each tool result becomes a source-linked context block with a stable ID, source ID, observed version, and selector or range. Links run both ways: block to sources and source to blocks. In the file prototype the version is the SHA-256 of file contents.
- This is the nearest match to "agentic context slice invalidation". The paper's own terms are "context block" and "source-linked context block". It does not use "context slice".
- Result: 40 of 40 staged tasks consistent with the restored workspace, and 46.4% fewer tokens than the strongest non-oracle baseline. Evaluation is narrow: 40 HotpotQA-derived tasks, local files only, three frontier models.

## Claim A5-15

Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Concord design and limits (HTML version of arXiv 2610.05281v2)
- URL: https://arxiv.org/html/2610.05281v2
- Type: paper
Notes:
- Detection is mainly push: adapters capture change events through hooks or polling. Changes are not checked lazily at reuse.
- A block is invalidated only if the changed range overlaps the range it observed.
- Policies: refresh, annotate with a stale warning, suppress from prompts, or force a re-read. Small edits are patched in place. Larger drift drops the block and adds a notice.
- Limits stated by the authors: the prototype sees only writes routed through `apply_patch`; out-of-band edits need broader detection; polling may miss rapid updates.
- It "does not revise summaries, plans, or decisions derived from stale observations". This is the boundary in the last section above.
- Supports the DNA claim (the recording and reverse index are generic). It also shows the policy layer is agent-specific.

## Claim A5-16

Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Wu, Canedo, "Invalidation Contracts for Cross-Episode Agent Memory" (arXiv 2609.00243)
- URL: https://arxiv.org/abs/2609.00243
- Type: paper
Notes:
- Cached fixes learned from API errors can fail silently when server data changes. The protocol attaches a version stamp and a cacheability hint to each suggestion.
- About 9,400 episodes, seven models, two domains.
- Row-level invalidation had eviction precision 1.00 on every model. Table-level invalidation wiped co-located entries and dropped first-try rates to 0% on five of seven models.
- Overhead is about 15% added to the response payload.
- Lesson: invalidation granularity matters. Coarse invalidation is harmful. This argues for per-datum and per-selector records in DNA, not per-store epochs.
- The search summary also mentioned a "structured diff on schema reload". The abstract page did not confirm it.

## Claim A5-17

Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: vitali87/code-graph-rag PR 3318, context_slice.py
- URL: https://github.com/vitali87/code-graph-rag/pull/3318
- Type: code
Notes:
- `codebase_rag/context_slice.py` builds "a slice of code around a target symbol within a token budget": the target source, callers and reaching tests, with a reason for each piece. This is the only place I found "context slice" as a name, and it is a code-context feature, not an invalidation algorithm.
- A review found a cache of decoded file lines keyed by path, mtime and size. A same-size replacement with preserved mtime would return stale lines, so slices "quote stale code even after the graph is refreshed".
- The fix added inode and change time to the key.
- Lesson: a weak version stamp (mtime and size) misses real changes. Use content hashes or store-native versions.

## Claim A5-18

Date: 2026-12-16
Status: mixed
Confidence: low
Source:
- Label: "A Contract-Centered Architecture for Scalable and Manageable Agentic Runtimes" (arXiv 2608.27086), and ContextWeaver (arXiv 2604.23069)
- URL: https://arxiv.org/abs/2608.27086
- Type: paper
Notes:
- These come from a search summary. I confirmed 2608.27086 exists, with its title and authors. The abstract page did not mention invalidation, epochs or slicing. I did not read the full text.
- The search summary says the paper compares a conservative registry-wide epoch with a fine-grained dependency graph, says graph traversal is standard dependency maintenance, and warns that hidden dependencies (SQL views, shared prompts, model updates, mutable aliases) break completeness. Treat as unverified.
- The summary also says ContextWeaver builds a dependency graph over an agent's interaction history and retrieves ancestors as context, like a backward slice. This is slicing of history for selection, not invalidation. Not verified in the paper.
- Relevant if true: dependency completeness is the failure mode. DNA must make unrecorded dependencies hard to create.

## Claim A5-19

Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Search results on stale context in agent memory (Microsoft waza issue 1025, DEV Community, Atlan, FutureAGI)
- URL: https://github.com/microsoft/waza/issues/1025
- Type: blog (builder write-up)
Notes:
- waza issue 1025: an evaluation cache key does not fingerprint skill or context contents, so edits can return stale cached results. Same lesson as A5-06: the key must cover every input.
- Vendor and community posts recommend event-driven invalidation (mark possibly stale, invalidate affected cache records, re-retrieve before execution) and TTLs. I did not read them in full. Treat them as opinion, not evidence.

## Contradictions and gaps

- **No named algorithm.** "Agentic context slice invalidation algorithm" is not a published name that I could find. Searches for the exact phrase and for "context slice" with invalidation, staleness and agent returned only the code-graph-rag module (A5-17) and, indirectly, Concord (A5-14). The owner may mean Concord's registration, invalidation and reconciliation, or something from outside the public record. Ask the owner which one.
- **Linear chain is not the whole Docker story.** Classic Docker and prompt caching are linear. BuildKit's DAG and content hashing relax it. A5-01 and A5-02 differ on this, so DNA should copy the BuildKit model, not the classic one.
- **Push vs pull disagree across sources.** Build systems mostly verify on demand (pull). Concord mostly pushes. Concord admits lost events. Both modes are needed (see the push vs pull section).
- **Early cutoff needs stamps on derived things.** Nix input addressing and Concord lack it. Whether DNA derived things get stamps is a design choice for the owner.
- **Gaps in reading.** I could not read Build Systems à la Carte directly (PDF text unreadable here), so A5-04 relies on a search summary. I did not read Adapton, Skip, Bazel's key-computation code, BuildKit cache mounts, the Anthropic "Effective context engineering" post, or the full text of arXiv 2608.27086 and 2604.23069. A5-08 and A5-18 are marked low confidence for this reason.
- **Not found:** any benchmark of invalidation in a multi-store linking system like DNA; any paper naming "context slice" as a unit of agent context with version-based invalidation.
- **Measured numbers are the authors' own** (Manus cost ratio, Cursor timings, Concord token savings) and come from narrow set-ups. They show direction, not general rates.
