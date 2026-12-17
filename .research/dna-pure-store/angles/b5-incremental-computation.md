# B5: Incremental computation over immutable inputs

Tested claim: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views."

Method note: pages were read through WebFetch, which returns excerpts via a summarizing model. Quotes below are the excerpts it returned (each under 125 characters); I did not see the full page text, so treat the quotes as reliable but not as verified against the source layout. Several PDFs (Adapton, Build Systems a la Carte, Incremental Computation with Names) returned binary and could not be read.

## Summary

- Key question answered: none of the systems needs immutable storage. They need changes to be explicit values. Salsa has mutable inputs (setters that bump a revision). Adapton has mutable references. Differential dataflow and DBSP take a stream of signed diffs (+1/-1) and never see "the old value" as a stored immutable object. What they require is that every change be stated as a value (a diff, or "input X changed in revision N") and that derived computations be pure. Immutability of the stored record is neither used nor required (B5-01, B5-02, B5-08).
- Purity of the derived function is what is load-bearing. Salsa states the program must be "a purely deterministic function of its inputs, or else this whole setup makes no sense" (B5-02).
- Exact invalidation is real but has a price: state. Linear operators (map, filter) are stateless in DBSP; joins, distinct and aggregates need state proportional to input size ("IVM is fundamentally a space-time tradeoff"). In production this reached 58 GB RAM and 11.8 TB storage for a 7B-entry index (B5-05, B5-06, B5-07).
- "Every derived view" is overstated. DBSP claims any program built from its operators incrementalizes, but the gain assumes changes are small relative to the dataset, non-linear operators carry state, and backfill is best done as one big batch, so an IVM engine "also needs to be a capable batch engine" (B5-03, B5-05, B5-09).
- Early cutoff (the DNA F9 idea of stopping when a recomputed value hashes the same) is a proven technique: Salsa calls it backdating; rust-analyzer says AST computation "shields" later code. It is not free: dependency walking itself cost about 300 ms until durability levels were added (B5-10, B5-11).
- Granularity: Salsa invalidates per input field and per tracked field, and an edit is O(1) (bump a counter); the work happens lazily on demand. Whole-file inputs still re-run the parse; keystroke-rate edits are handled by treating the new text as a new input value and cutting off downstream (B5-10, B5-12). This supports T1/T2 in a demand-driven design; differential dataflow handles T2 as a -1/+1 pair.
- T4 erasure: in a diff system a delete is a -1 record appended to history, and the +1 stays until compaction merges them. Erasure is therefore a compaction-and-retention problem, not a free property of the model. Derived data is erased only if the derived views are recomputed and their history compacted too (B5-13, B5-14). Evidence on real GDPR practice in these engines is thin.
- T3 schema growth: running dataflows do not change shape. Materialize's guidance is to create a new table or view (a new dataflow) and let it hydrate; Salsa and DBSP have no run-time schema growth in the evidence found (B5-15).
- Time-travel is the cost of history: differential dataflow keeps per-time history until the frontier lets it compact; the retained history is what lets late or out-of-order changes be handled (B5-04).
- Overall verdict: mixed. The claim is right that purity plus explicit changes enables incremental maintenance and precise invalidation. It is wrong that this needs immutable stored inputs, and "pays for itself" depends on workload: state and history cost memory, and none of these systems is cheaper than recomputation when changes are large.

## Claims

### B5-01
Date: 2026-12-16
Status: contradicts
Confidence: high
Source:
- Label: Salsa overview (inputs and setters)
- URL: https://salsa-rs.github.io/salsa/overview.html
- Type: official docs
Notes:
- Quote: "you can also modify the value of an input field by using the setter method."
- Quote: "The mutation of inputs always happens outside of `your_program`, as part of this master loop."
- Salsa, the engine behind rust-analyzer, has mutable inputs. A setter needs `&mut` to the database because of "potentially invalidating data derived from it". So incremental maintenance here does not use immutable inputs; it uses explicit, serialized input changes plus a revision counter.

### B5-02
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Salsa overview (purity requirement)
- URL: https://salsa-rs.github.io/salsa/overview.html
- Type: official docs
Notes:
- Quote: "a purely deterministic function of its inputs, or else this whole setup makes no sense."
- Quote: "it is not possible to modify inputs during a tracked function!"
- The purity half of the claim is a hard requirement. Memoization and cutoff are only sound if derived functions are pure. Purity applies to derived functions, not to the input store.

### B5-03
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: DBSP paper (Budiu, McSherry, Ryzhyk, Tannen), arXiv HTML
- URL: https://arxiv.org/html/2203.16684 (abstract page: https://arxiv.org/abs/2203.16684)
- Type: paper
Notes:
- Quote: "Since ℤ is an abelian ring, ℤ[A] is also an abelian ring (and thus a group)."
- Quote: "negative values will only be used to represent changes to ℤ-sets. Negative weights “remove” elements from a set."
- Quote (abstract, via fetch summary): "a general algorithm for solving the incremental view maintenance problem for arbitrary DBSP programs."
- Quote: "to incrementalize a composite query you can incrementalize each sub-query independently."
- The algebraic base is a group of changes, not immutable data. Deletion is a negative weight. The claim "any program built from DBSP operators incrementalizes" is supported by the paper; it does not say everything about a store is incrementalizable, only queries in the language. The paper "omits most proofs" (they are in a companion report I did not open).

### B5-04
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: McSherry, Managing memory with differential dataflow (Materialize blog)
- URL: https://materialize.com/blog/managing-memory-with-differential-dataflow/
- Type: maintainer write-up
Notes:
- Quote: "differential dataflow is carefully prepared for you to make any modification to the input at all."
- Quote: "the number of records associated with that key increases unboundedly."
- Quote: "we have to reconsider all prior updates."
- Because any past input might be retracted, the engine keeps history. Without explicit self-compaction (feeding negated outputs back to retract inputs that no longer matter), memory and per-update latency grow. The generality that makes "any change" incremental is what costs memory.

### B5-05
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: DBSP paper, operator costs and limits
- URL: https://arxiv.org/html/2203.16684
- Type: paper
Notes:
- Quote: "The space complexity of linear operators is 0 (zero), since they store no data persistently."
- Quote: "The space complexity of (↑distinct)Δ and join is O(R[t])."
- Quote: "the changes to a dataset are much smaller than the dataset itself."
- Quote: "the use of unbounded data domains (like integers with arithmetic) does not guarantee convergence for all programs."
- Incrementalization is cheap for linear operators and costs state for join, distinct, and (per Feldera) aggregates. The benefit assumes small deltas. Recursion works (semi-naive evaluation as a special case) but convergence is not guaranteed on unbounded domains. I read only the first 100,000 of 122,332 characters, so the aggregate section (7.2) is unread.

### B5-06
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Feldera, "Your Streaming Analytics Use Case Needs More State Than You Think"
- URL: https://www.feldera.com/blog/streaming-needs-storage
- Type: maintainer write-up
Notes:
- Quote: "IVM is fundamentally a space-time tradeoff."
- Quote: "`JOIN`s, `DISTINCT`s, and aggregates generally need state proportional to the size of their inputs."
- Quote: "potentially surpassing the size of input tables and the size of available memory by a large factor."
- Vendor blog, but written by the engine's builders about their own system. It directly contradicts "purity pays for itself" if "pays" means cheap: derived views trade recomputation for stored state, sometimes more than the inputs.

### B5-07
Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Feldera and Auth0, 7 billion permission checks
- URL: https://www.feldera.com/blog/auth0-and-feldera-incrementally-computing-7-billion-permission-checks
- Type: maintainer write-up (customer case, "initial results", early access)
Notes:
- Quote: "depends only on the portion of the graph that changes, not on the graph's total size."
- Quote (as reported): "applies updates with sub-second latency"; figures from the page: average update latency 194.57 ms, worst case 5.46 s; peak 58 GB RAM and 11.8 TB storage for about 7.1B index entries.
- A production-scale example of exact, cost-proportional-to-change maintenance over a relation graph, which is DNA-shaped. Costs: 11.8 TB of state, and the page gives no speedup number against recomputation. Marketing-adjacent; weight accordingly.

### B5-08
Date: 2026-12-16
Status: contradicts
Confidence: high
Source:
- Label: Feldera, Z-sets representing database changes
- URL: https://www.feldera.com/blog/z-sets-representing-database-changes
- Type: maintainer write-up
Notes:
- Quote: "can be represented as deletions followed by insertions of modified records."
- Quote: "If a weight becomes 0, the corresponding row is removed."
- This is the answer to the key question for T2. An update is a change value (-1 old, +1 new) applied to a mutable-looking collection. The engine's state is the integral of the changes, which is a consolidated set; entries cancel and vanish. The model is "changes are first-class group elements", not "stored entries are immutable".

### B5-09
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Feldera, "The Dirty Secret of Incremental View Maintenance: You Still Need Batch"
- URL: https://www.feldera.com/blog/backfill-explained
- Type: maintainer write-up
Notes:
- Quote: "a good IVM engine also needs to be a capable batch engine."
- Quote: "The most efficient way to process historical data is as one giant delta."
- Quote: "when ingesting in smaller chunks, much of that work is wasted."
- Feeding history as many small changes wastes work: later updates overwrite earlier ones. Relevant to T1: a keystroke stream pushed through derived views one change at a time does wasted work; batching to one revision is what makes it cheap.

### B5-10
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Salsa algorithm reference (revisions, backdating, durability)
- URL: https://salsa-rs.github.io/salsa/reference/algorithm.html
- Type: official docs
Notes:
- Quote: "Each time you set an input, the revision is incremented."
- Quote: "there are many changes to the source text that still produce the same AST"
- Quote: "If it's the same as last time, we can backdate the result"
- Quote: "the notion of how often some piece of tracked data changes."
- Backdating is the same idea as DNA F9 early cutoff: recompute, compare, and if equal keep the old revision stamp so dependents stay valid. Salsa compares values, not hashes by default; the DNA hash stamp is a design choice not shown here. Salsa is demand-driven (recompute on read), whereas DNA F9 marks "may be stale" eagerly and lets content not travel; the evidence fits both but they differ in who pays when.

### B5-11
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: rust-analyzer blog, "Durable Incrementality" (2023-07-24)
- URL: https://rust-analyzer.github.io/blog/2023/07/24/durable-incrementality.html
- Type: maintainer write-up
Notes:
- Quote: "even just the graph of queries can be pretty large!"
- Quote: "checking all the queries related to standard library (which adds up to about 300ms)."
- Quote: "the work for tracking invalidation is done when a fresh result for a query is request[ed]." (fetch paraphrase of laziness; the blog's own wording may differ)
- Quote: "AST computation 'shields' the code higher in the stack from changes in the source code."
- Early cutoff works, but verifying "nothing changed" costs a walk of the dependency graph, which reached 300 ms per edit until durability levels let Salsa skip entire subgraphs. Precise invalidation needs tuning hints (durability) beyond the pure model. Applying this to DNA: a "may be stale" mark per dependent is eager work proportional to dependents; Salsa chose O(1) writes and lazy checks.

### B5-12
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Salsa docs.rs and tracked-structs plumbing (via search results; pages not individually opened)
- URL: https://salsa-rs.github.io/salsa/plumbing/tracked_structs.html
- Type: official docs (search snippets)
Notes:
- Quote (search snippet): "A setter always records its field as changed; Salsa does not compare the old and new values first."
- Quote (search snippet): "If a tracked field's value has not changed, then other tracked functions that only read that field will not be re-executed."
- Granularity is per field for tracked structs (T2 supported) and the input setter is coarse: it always marks changed, and cutoff happens one level down. Open Salsa issues #1339 and #1340 show that cancellation and tracked-struct identity across revisions still have correctness bugs (snippet only; not opened). Evidence on keystroke-rate T1 is indirect: rust-analyzer applies each edit as a new file text input.

### B5-13
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Materialize, Building Differential Dataflow from Scratch
- URL: https://materialize.com/blog/differential-from-scratch/
- Type: maintainer write-up
Notes:
- Quote: "we previously compacted all versions `<=` the frontier to the minimum version allowed by the frontier."
- Quote: "('elephant', -4), ('elephant', 4)" contributes nothing to the collection.
- Quote: "map from `key -> versions -> list of values`"
- A delete is a -1 record; it cancels its +1 only when compaction merges them to a common time. Until then the old content is still in the index. For T4 this means erasure equals "retract plus force compaction past every time that saw the content", not an automatic effect. Whether Materialize does physical erasure of persisted blobs after compaction is not shown here (persist design doc says reference-counted batches are eventually physically deleted; I saw only a search snippet).

### B5-14
Date: 2026-12-16
Status: mixed
Confidence: low
Source:
- Label: "Position: GDPR Compliance by Construction" and Materialize persist design doc (search snippets only)
- URL: https://par.nsf.gov/servlets/purl/10129002 ; https://github.com/MaterializeInc/materialize/blob/main/doc/developer/design/20220330_persist.md
- Type: paper (position) ; design doc
Notes:
- Quote (search summary, not opened): the position paper argues that dataflow models allow "additions, updates, and removals of user shards as incremental computations", with revocation messages that "remove derived data."
- Derived views follow a retraction automatically if they were derived by diff-based operators from the erased source, so derived data is erased "by construction" in the logical sense. Physical removal of history, caches, logs and any derived view not built with these operators is not covered. A position paper, not a field report. I did not open either page. Treat as a pointer.

### B5-15
Date: 2026-12-16
Status: contradicts
Confidence: medium
Source:
- Label: Materialize docs, absorbing upstream schema changes (via search results)
- URL: https://materialize.com/docs/ingest-data/patterns/upstream-schema-changes/
- Type: official docs (search snippet)
Notes:
- Quote (search summary): adding an upstream column does not disturb an existing table, which "keeps replicating and ignores the new column"; the pattern is "create a new table from the source."
- Running dataflows do not reshape; a new field means a new dataflow that hydrates from history. Release notes (v26.x, post-mid-2026, verify) show that even Materialize's own ALTER TABLE ... ADD COLUMN still had races and panics fixed. For T3, no system found handles a growing schema inside an existing derived view. A schema-less (datum-with-relations) model would avoid the question for storage but not for views built over fixed columns.

### B5-16
Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: Adapton PLDI 2014 abstract (via search results; paper PDF unreadable)
- URL: https://dl.acm.org/doi/10.1145/2666356.2594324
- Type: paper (search snippet)
Notes:
- Quote (search summary): "tracking changes in a hierarchical fashion in a novel demanded computation graph"; "mutable state" is a primitive, and inputs are references; mutation "marks the computations that depend on it as dirty".
- Adapton is the same pattern as Salsa: mutable inputs, pure thunks, dirtying, demand-driven repair. Self-adjusting computation has an old, known overhead: the dependency graph itself costs memory (I could not open "Incremental Computation with Names" to quote its overhead numbers).

### B5-17
Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: McSherry, differential dataflow progress report 2017-02-11
- URL: https://github.com/frankmcsherry/blog/blob/master/posts/2017-02-11.md
- Type: maintainer write-up
Notes:
- Quote: "Compaction happens as a byproduct of merging, and as long as we keep adding data to the trace we will keep compacting it."
- Quote: "16 bytes for each node and 32 bytes for each edge," about "8x larger" than an adjacency list.
- Shared arrangements cut duplicate state but shared indexes still run several times the size of a compact structure in a common case. The memory multiplier is a documented cost of keeping change history indexed.

## Contradictions

- Sources agree on mechanism but disagree with the tested claim's premise: Salsa and Adapton use mutable inputs; DBSP and differential dataflow use signed diffs. No system found relies on immutable stored inputs (B5-01, B5-03, B5-08).
- Differential dataflow's generality ("prepared for any modification") versus its memory growth (B5-04): the same property that gives exact incrementality causes unbounded history unless the user adds retractions.
- DBSP says "almost all relational and Datalog queries are based on linear operators" (stateless), while Feldera's blog says joins, distinct and aggregates, which most real views need, require state proportional to input (B5-05, B5-06).
- Salsa is lazy (O(1) write, check on read); DNA F9 as described marks dependents eagerly. Different cost profile, not a conflict in sources.

## Thin evidence and open questions

- No source measured the cost of incremental maintenance against plain recomputation for a store like DNA (many small edits, mostly small views). The Auth0 case gives latency but no recomputation baseline.
- T1: no source describes keystroke-rate input through a derived-view engine. B5-09 (wasted work on small chunks) and Salsa's per-edit revision are indirect.
- T4: the retention and physical erasure behavior of compaction in Materialize or Feldera is not documented in anything I opened. B5-14 is search-snippet only.
- T3: no evidence for schema growth inside an existing derived view; only "build a new one."
- Hash-stamped dependencies (DNA F9) as an alternative to revision counters: Salsa uses revision numbers and value comparison; I found no source on content-hash stamps beyond what Build Systems a la Carte calls constructive traces (unread).
- Did not read DBSP section 7 (aggregates, recursion details), the DBSP proofs, or Feldera's aggregate posts beyond part 1 (which says nothing on MIN/MAX).
- Build Systems a la Carte taxonomy (scheduler x rebuilder, early cutoff, constructive vs verifying traces) is background from memory only; not cited.

## Sources that could not be opened

- Build Systems a la Carte (Mokhov, Mitchell, Peyton Jones): PDFs at microsoft.com returned 404 or binary.
- Adapton PLDI 2014 PDF (matthewhammer.org): binary; only search-result summaries seen.
- "Incremental Computation with Names" (arXiv 1503.07792): binary.
- https://www.cs.umd.edu/~hammer/adapton/: 404.
- DBSP PDF at arxiv.org/pdf: binary; the HTML version was used instead (last 22,332 characters unread).
- Position: GDPR Compliance by Construction, Materialize persist design doc, Materialize schema-change docs: seen only in search-result summaries.
