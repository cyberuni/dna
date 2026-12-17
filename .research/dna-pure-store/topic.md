# A pure store: what purity and immutability buy DNA (December 2026)

## Question

The owner's view, stated on 2026-12-16: "The core idea of dna is that everything is a
datum. A piece of data, a message, a relation between two (or more) datums. What
immutability buys is pureness like in functional programming." The owner asked to "dive
in to [category theory] to see how pureness could impact a data store / database."

What do purity and immutability, and the category theory behind them, buy a store in
which everything is a datum, and what do they cost? Judge it against stores that tried it.

Test cases, from the owner and from cynapse:

- T1 Save as you type: Asana saves a task's description continuously while it is edited.
- T2 Edit one field: fields of a task change one at a time.
- T3 Join another project: a task added to a second project gains that project's fields.
- T4 Erase a pasted secret: cynapse ADR-0014 erases an entry's content and keeps a
  tombstone in its place.

The answer feeds the rewrite of dna-as-system F10, whose premise ("a set that only
grows") the owner corrected: DNA is not mostly read-only, and cynapse messages can be
edited. It also bears on whether cynapse ADR-0003 ("an edit is a new entry that refers
to the old one") fits continuous editing.

## Scope

In scope:

- Immutable fact stores and how they handle an edit, an as-of read, and an erasure.
- Category theory applied to databases, judged by what it delivered in practice.
- The algebra of merging: when concurrent edits commute and need no coordination.
- The costs of immutability in practice: write rate, storage growth, compaction, erasure.
- Incremental computation over immutable inputs, as it bears on dependency-driven
  invalidation (dna-as-system F9).

Out of scope: deciding anything. The research does not change `spec.md`, cynapse's ADRs or
the dna-as-system findings. It only proposes. The rejected option O28 (store immutable
entries and mutable field maps separately, by kind) is not proposed again.

## Source angles

- B1 Immutable fact stores: Datomic (datoms, the database as a value, as-of queries,
  excision), XTDB (bitemporal), event sourcing and the log/table duality, Irmin.
- B2 Category theory applied to databases: Spivak's functorial data model, CQL and
  Conexus, ologs, lenses and bidirectional transformations.
- B3 The algebra of merging: CRDTs as join-semilattices, the CALM theorem and Bloom, patch
  theory in Darcs and Pijul, and the categorical theory of patches.
- B4 Purity against practice: write rate and storage growth under keystroke-rate edits,
  coalescing, snapshots, compaction, erasure under immutability, persistent data
  structures.
- B5 Incremental computation over immutable inputs: differential dataflow, DBSP, Salsa.
- B6 Datomic compared with DNA's model, added on 2026-12-17 at the owner's request:
  identity, relations, types, order and access, read in Datomic's documentation.

The per-angle reports are in [`angles/`](angles/). Claims a conclusion leans on are
reread at the source and recorded in [`evidence.md`](evidence.md).

## Findings

Claims are in [`evidence.md`](evidence.md) (E001 to E105), merged from the angle reports:
B1 is E001 to E022, B2 is E023 to E037, B3 is E038 to E060, B4 is E061 to E082, and B5 is
E083 to E099. B6 is E100 to E105, read by the main session. The main session reread 22 of
the others at the source. The verdict and findings F1 to F9 are in
[`conclusion.md`](conclusion.md).

### Per angle

- **B1:** the datom model fits T2 and fits T3 at the level of schema. The pure fold holds
  for reads. Excision is the weak point, and no fact store keeps one fact per keystroke.
- **B2:** the mathematics is sound for schemas, migration and reified relations, but CQL
  "neither stores nor updates data", and the adoption evidence is thin.
- **B3:** convergence comes from the merge algebra, not from immutability. CALM puts
  removal, negation, "all" and counts on the side that needs coordination, and erasure
  fails in every CRDT studied.
- **B4:** every product coalesces typing. Structural sharing makes one-field edits cheap.
  Erasure needs an operation outside the log, or content kept outside it.
- **B5:** incremental views need changes as values and pure derivations, not immutable
  storage. They cost state in memory.
- **B6:** Datomic shares DNA's base (everything is an entity, a transaction carries
  information about a change) and differs above it, because one writer owns all its data.
  It fits DNA's native store, not the connection layer.

## Contradictions

- Datomic says history is complete, yet it recommends `noHistory` for values that churn
  ([E006](evidence.md#claim-e006), [E007](evidence.md#claim-e007)).
- Datomic calls excision irrevocable, while one forum user saw an excised entity in
  history ([E008](evidence.md#claim-e008), [E009](evidence.md#claim-e009)). It is a single
  report and is unresolved.
- Yjs says tombstones need not be collected, while others say they cost memory
  ([E054](evidence.md#claim-e054)). Both agree that the content can be dropped and the
  marker stays.
- Automerge aims to keep full history, while Yjs and Loro offer ways to drop it
  ([E047](evidence.md#claim-e047), [E055](evidence.md#claim-e055)).
- The tested premise of B5 (immutable inputs) against every engine studied, which runs on
  mutable inputs or diffs ([E083](evidence.md#claim-e083),
  [E090](evidence.md#claim-e090)).
- Notion's Business plan keeps history for 90 days by its help page and 30 days by a
  third party. The help page wins.

## Open questions

- Q21 to Q23 and options O29 to O33, in the conclusion's reference material.
- How Asana saves a description as it is typed (T1): no source found.
- A schema that grows per datum inside a store or a derived view (T3): no source found.
- Crypto-shredding in production at scale, and postmortems of erasure under immutability:
  none found.
- Loro's shallow snapshots and PR #1090 are dated after mid-2026 and still need
  verifying.

## Sources consulted

See [`evidence.md`](evidence.md) and the angle reports.
