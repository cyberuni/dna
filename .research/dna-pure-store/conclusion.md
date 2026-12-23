# A pure store: conclusion

## Last updated

December 2026

## Where this stands (2026-12-22)

"The spec" means the draft of October 2026. [`spec.md`](../../spec.md) was rewritten on 2026-12-22, and now has history, erasing and dropping.

## Question

The owner holds that everything in DNA is a datum (a piece of data, a message, a relation
between two or more datums) and that "what immutability buys is pureness like in
functional programming". What do purity and immutability, and the category theory behind
them, buy such a store, and what do they cost, judged against stores that tried it? Four
test cases anchor the answer: T1 save as you type, T2 edit one field, T3 a task joins
another project and gains its fields, T4 erase a pasted secret.

## Verdict

Purity is worth having, and DNA can have it in the sense the owner means. Every change is
a value, the state of a datum at any point is a pure fold over those values, and anything
derived is a pure function of the values it read. Datomic has run this model in production
for a decade. A field edit is a new fact about one attribute, not a new copy of the datum,
and the database is a value that can be read as of any time (F1). That answers T2 directly
and T3 at the level of schema, because a new attribute is itself data.

Purity does not buy three things one might expect from it.

1. **It does not decide how concurrent edits merge.** Immutable facts form a set that only
   grows, and such a set merges by union. But what a reader sees is a field's value, a
   text, "all members" or a count, and each comes from a merge function over the facts.
   The algebra of that function decides whether edits converge and what is lost. The CALM
   theorem says which operations need coordination: removal, negation, "all" and counts
   (F3).
2. **It does not make derived views cheap.** Incremental maintenance needs changes stated
   as values and derived functions that are pure. It does not need immutable storage:
   Salsa and DBSP both run on mutable inputs. Exact invalidation costs state in memory,
   and early cutoff costs graph walks (F6).
3. **It cannot express erasure.** Every store that tried has an erase step outside its
   timeline: Datomic's excision, XTDB's `ERASE`, git history rewriting, crypto-shredding,
   and Yjs's content garbage collection. None of them is cheap, and none reaches copies
   already handed out (F5). For T4 the honest design is a recorded, non-pure operation:
   the content goes, and its identity, its place and the record of the erasure stay. That
   is cynapse ADR-0014's tombstone.

T1 needs a rule the model does not give. No product studied keeps every keystroke as a
permanent fact. Figma batches every 33 ms, Notion records a version every 10 minutes
while someone edits, and Google merges revisions. Automerge keeps full keystroke history
for text at about 30% overhead, but only through an encoding built for text. DNA must say
what one fact is: a save, a burst closed by idle time, not a keystroke (F4).

Category theory is sound for reasoning about schemas and relations, but it is not a
foundation to build a store on. T3 is a schema morphism, ologs turn a relation that
carries information into its own object (DNA's "a relation is a datum"), and lenses frame
editing through a view. The one reference implementation, CQL, says of itself that it
"neither stores nor updates data". The categorical literature says nothing about
continuous edits or erasure (F7).

One result bears directly on dna-as-system F10. An append-only log in git cannot erase
content once it has been pushed. GitHub's advice for a leaked secret is to rotate it,
because clones, forks and cached views keep the old commits. If content lives in a log
in git, T4 has no answer. Content must stay out of git, or be encrypted per datum so
that erasing it means destroying a key (F5, F8).

Datomic, the store whose model F1 borrows, fits DNA's native store but not the connection
layer, because its guarantees rest on one writer that sees every fact (F9).

The findings below are this topic's. Cite them as "dna-pure-store F1" to keep them apart
from dna-as-system's and cynapse-on-dna's findings.

## Reference material

### What purity buys and costs, per test case

| Test case | What fits | What it costs | Evidence |
| --- | --- | --- | --- |
| T1 Save as you type | A fact per save, typing coalesced before it is written | A write-side rule; history detail is dropped or thinned by policy | F4 |
| T2 Edit one field | A fact per field change; structural sharing rewrites about one chunk per tree level | Concurrent writes to one field need a merge rule; last writer wins loses an edit unless losers are kept | F1, F3 |
| T3 Join another project | Attributes are data, so a new field is a new fact; categorically a schema morphism | Which fields a datum has is per datum, not global; no system studied grows a derived view's schema in place | F1, F7 |
| T4 Erase a secret | A tombstone: content gone, identity and place kept, the erasure recorded | A non-pure, coordinated step; derived copies must be erased too; clones and peers that already hold it keep it | F5 |

### Findings

#### F1 A fact per field change reconciles immutability with editing

A Datomic datom is "an immutable atomic fact": entity, attribute, value, transaction, and
whether it was added or retracted. A database is "a point-in-time, immutable value", and
as-of, since and history views read the past ([E001](evidence.md#claim-e001),
[E002](evidence.md#claim-e002)). A field edit retracts the old value and adds the new one.
It does not copy the entity. Attributes are themselves entities, added by an ordinary
transaction, so a schema grows at run time without a migration
([E004](evidence.md#claim-e004)).

The fold is pure for reads. Writes still pass through one serialized transactor
([E005](evidence.md#claim-e005)). Datomic itself warns against storing high-volume
operational logs, offers `noHistory` for values that churn, and stores every datom at least
three times ([E006](evidence.md#claim-e006), [E007](evidence.md#claim-e007)). XTDB 1 keeps
whole document versions instead of facts, so a field edit writes a new document
([E013](evidence.md#claim-e013)).

For DNA: a message, a relation and a task are all datums, and each of their fields is
changed by facts. This is one model for every kind of datum, not a split by kind.

#### F2 Immutability moves cost from update time to collection time

Structural sharing keeps a version cheap. Dolt's prolly trees rewrite about one chunk per
level on a one-field edit ([E068](evidence.md#claim-e068)). But the dead versions pile up.
Tezos's Irmin store needed a garbage collector three years after launch, and it doubled
disk and memory while it ran ([E020](evidence.md#claim-e020)). Mozilla's Mentat, a Datomic
design, wrote in 2017 that "preserving all history won't always be practical"
([E078](evidence.md#claim-e078)). Keeping everything forever is a choice with a cost that
grows. It is not a free property of the model.

#### F3 The merge algebra, not immutability, decides what converges

A join-semilattice or a set of commuting operations converges without coordination
([E038](evidence.md#claim-e038)). CALM states the general rule: a program has a coordination-free implementation "if and only if it is expressible in monotonic logic" ([E041](evidence.md#claim-e041)). The same immutable facts
give different results under different merge functions. Figma's last-value-per-property
keeps "AB or BC but never ABC", while a sequence CRDT keeps both edits
([E051](evidence.md#claim-e051)). Automerge picks a deterministic winner per field and
keeps the losers in a conflicts object ([E050](evidence.md#claim-e050)).

CALM marks the boundary: "deletes are not monotonic", and removal, negation and garbage
collection need the parties to coordinate ([E042](evidence.md#claim-e042)). That matches
the earlier DNA finding that "all" and counts change when a member is added. Adding a
field merges freely, but changing what a field means does not. Ink & Switch's Cambria
struggled with "a write happening concurrently with a new schema being registered"
([E052](evidence.md#claim-e052)).

For DNA: per field, last writer wins with the losers kept is the coordination-free
default. Text that two writers type into at once needs a sequence CRDT (Q20). Removal,
erasure, "all" and counts need one order owner, which is what cynapse ADR-0003 already
gives each channel.

#### F4 The affordable unit of history is a coalesced change, not a keystroke

Figma clients send changes every 33 ms, and its journal takes over 2.2 billion changes a
day ([E061](evidence.md#claim-e061)). Notion records a page version every 10 minutes while
someone edits, and another two minutes after the last edit
([E063](evidence.md#claim-e063)). Google says revisions "may occasionally be merged"
([E066](evidence.md#claim-e066)). Linear batches per-field changes and orders them by a
global ID ([E080](evidence.md#claim-e080)). Where full keystroke history is kept, the cost
is the implementation's. On a trace of 260,000 edits, Automerge 1 used 880 MB, while span
merging brought later engines to 56 ms ([E046](evidence.md#claim-e046)). Automerge 2
encodes full history at "only 30% overhead" ([E047](evidence.md#claim-e047)).

For DNA: the write side needs a rule for what one fact is. Two shapes fit. Either typing
is coalesced before it is written (O30), or every burst is written and older history is
thinned by policy (O31). Both drop detail, which is what every product studied does.

#### F5 Erasure is the one operation purity cannot express

- **Datomic:** excision is "complete removal", "outside the timeline", "irrevocable" and
  "not transactional". Large excisions slow the whole database, and Datomic advises
  against excising "more than a few thousand datoms at a time on a live system"
  ([E008](evidence.md#claim-e008)).
- **XTDB:** XTDB 1 kept its transaction log as hashes only and put content in a separate
  store "for eviction" ([E013](evidence.md#claim-e013)). XTDB 2 has `ERASE`, which
  "irrevocably erases" across all valid time and system time
  ([E014](evidence.md#claim-e014)).
- **Yjs:** Yjs drops the content of a deleted item and keeps a marker, because it "can't
  garbage collect deleted structs (tombstones) while ensuring a unique order"
  ([E054](evidence.md#claim-e054)).
- **Loro:** a shallow snapshot cuts history, but peers older than the cut point can no
  longer merge ([E055](evidence.md#claim-e055)).
- **Diff engines:** in differential dataflow, a delete is a -1 record. The old content
  stays until compaction cancels it ([E095](evidence.md#claim-e095)).
- **Event sourcing:** forgettable payloads and crypto-shredding move content out of the
  log into a mutable store or a key store. This "breaks the concept of the Event Store as
  the Single Source of Truth" ([E076](evidence.md#claim-e076),
  [E077](evidence.md#claim-e077)).

GitHub's advice for a leaked secret is to "first revoke or rotate" it. After a history
rewrite, the data stays "in any clones or forks", in cached views and in pull requests
([E073](evidence.md#claim-e073)).

For DNA: erasure is a recorded operation that removes the content facts from the log, the
cache and every derived value. A tombstone keeps the identity, the place and who erased
what, when. This only works because identity is not a content hash, which settled Q12
already ensures. Derived things read the erased content, so their stamps go stale through
dna-as-system F9's mechanism, and they must be recomputed or erased in turn. Content a
peer or a clone already holds is out of reach. Only a key that was never shared can be
destroyed (O32, O33).

#### F6 Incremental views need changes as values, not immutable storage

Salsa, the engine behind rust-analyzer, has mutable inputs. A setter bumps a revision,
and a tracked function must be "a purely deterministic function of its inputs, or else the
whole setup makes no sense" ([E083](evidence.md#claim-e083),
[E084](evidence.md#claim-e084)). DBSP and differential dataflow take signed diffs, and an
update is a -1 and a +1 ([E090](evidence.md#claim-e090)). Early cutoff, which Salsa calls
backdating, is proven ([E092](evidence.md#claim-e092)). But walking the dependency graph
cost rust-analyzer about 300 ms per edit until durability levels let it skip whole
subgraphs ([E093](evidence.md#claim-e093)). "IVM is fundamentally a space-time tradeoff":
joins, distinct and aggregates need state proportional to their inputs
([E088](evidence.md#claim-e088)). Running dataflows do not change shape when a field
appears. The pattern is to build a new one ([E097](evidence.md#claim-e097)).

For DNA: the purity that pays here is "a change is a value, and a derivation is a pure
function". A log of facts gives the first for free. Salsa checks lazily on read, at O(1)
cost per write, while dna-as-system F9 marks dependents eagerly. That is a cost choice for
the build session, not a conflict.

#### F7 Category theory is a sound vocabulary, not a store

A schema is a category and an instance is a functor. A schema morphism yields three
migration functors (Delta, Sigma, Pi), and their algebra equals
select-project-product-union with key generation ([E023](evidence.md#claim-e023),
[E024](evidence.md#claim-e024)). T3 is Sigma-shaped: the new fields arrive as labeled
nulls. But the functor migrates a whole instance at once, and no source covers a schema
that grows per datum ([E025](evidence.md#claim-e025)). In an olog, an arrow must be a
function. A relation that is not a function, or that has more than two ends, becomes its
own box with arrows to its participants ([E030](evidence.md#claim-e030)). That is DNA's
"a relation that carries information is itself a datum", with a stricter discipline. Lens
theory shows when editing through a view is well defined ([E032](evidence.md#claim-e032),
[E033](evidence.md#claim-e033)). CQL "is not a database management system: it neither
stores nor updates data" ([E026](evidence.md#claim-e026)). Adoption evidence is a vendor
example with no scale and proofs of concept ([E027](evidence.md#claim-e027) to
[E029](evidence.md#claim-e029), [E034](evidence.md#claim-e034)).

For DNA: use category theory to check a design. Does a migration compose? Is a relation
reified? Is a view's update well defined? Do not use it as an engine.

#### F8 What this changes in dna-as-system F10

F10 assumed DNA's data is "a set that only grows". The owner corrected that, and this
research gives the replacement:

- **The log grows, the state changes.** The facts form a set that only grows, and it merges
  by union. The state they describe changes, and each field needs a merge rule (F3).
- **The log does not grow without bound.** Coalescing (F4), thinning older history (F2)
  and erasure (F5) all remove facts.
- **A log in git cannot erase pushed content.** Content in such a log needs per-datum
  encryption, or it must stay out of git, in the local store and its sync (F5).

The prototype in Remaining step 6 should measure the fact log's growth under edits at
save rate, not only the relation log's growth.

#### F9 Datomic is a model for DNA's native store, not for DNA

Datomic and DNA share their base. In Datomic everything is an entity: an attribute is an
entity added by a transaction ([E004](evidence.md#claim-e004)), and each transaction is an
entity that can carry "the provenance of the data it added, or the user who caused it to
execute" ([E103](evidence.md#claim-e103)). That is DNA's "a relation that carries
information is itself a datum". Neither derives identity from a place in a hierarchy, and
both treat a change as a fact (F1).

Above that base they differ, because Datomic owns all its data and DNA does not.

| | Datomic | DNA |
| --- | --- | --- |
| Scope | One database holds every fact | Connects datums across stores; content stays in its home store |
| Identity | Entity IDs "assigned by the transactor", unique only in that database; external keys enter as unique attributes ([E101](evidence.md#claim-e101)) | The store plus the native ID it had when first referenced; a move adds an alias |
| Relations | A reference attribute on one entity; the reverse comes from an index and has no name of its own ([E102](evidence.md#claim-e102)) | Written on both ends, each in its own store, each named from its own side; either end is enough |
| Types | None on the entity: "any entity can possess any attribute" ([E100](evidence.md#claim-e100)); an entity spec is a check at write time, not stored ([E104](evidence.md#claim-e104)) | One type from the owning store, plus perceived types from consumers |
| Order | One transactor "processes them serially" ([E105](evidence.md#claim-e105)) | No global order; the two ends of a relation are not written atomically; cynapse orders each channel |
| Access | A filter over a database value, applied by the reader's code ([E105](evidence.md#claim-e105)) | The context, enforced by the owning store |
| History | As-of, since and history by transaction time ([E002](evidence.md#claim-e002)) | Not in the spec |
| Erasure | Excision, outside the timeline ([E008](evidence.md#claim-e008)) | Not in the spec; cynapse ADR-0014's tombstone |

Each difference comes from one cause. Datomic's guarantees rest on a single writer that
sees every fact. DNA spans stores that no single writer sees, so it needs identities that
survive outside one database, relations written where each end lives, and access decided
by each store.

For DNA: Datomic fits the native store, the part that holds datums with no other home.
There one writer per store can order facts, and a datum's fields can be facts. Two
Datomic choices fit DNA's rules there as well. External IDs can be unique attributes, so a
store's native ID resolves to the datum. A transaction entity can record who changed what
and why. Datomic does not fit the connection layer. Its reverse index assumes both ends
are in one database, and its one writer cannot order facts across GitHub, Asana and the
native store.

### Options and questions this research raises

Options continue from O28 and questions from Q20. They are inputs to decisions, not
decisions.

- **O29 A log of facts for every datum.** Each change is a fact: datum, field, value,
  change ID, added or retracted. Messages, relations and tasks all take this shape. A
  message edit becomes a fact on the message's body, not a new entry that refers to the
  old one. This would amend cynapse ADR-0003, which is cynapse's to decide.
- **O30 Coalesce before writing.** One fact per save: a burst closed by idle time, as
  Notion does two minutes after the last edit.
- **O31 Write every burst, thin history later.** Keep recent facts in full and keep fewer
  of the older ones, as Notion's 7 to 90 days and Google's merged revisions do.
- **O32 Erasure as a recorded excision.** Remove the content facts from the log, the cache
  and derived values. Keep a tombstone, and log the erasure as a datum. This is ADR-0014
  generalized.
- **O33 Crypto-shredding.** Encrypt each datum's content under its own key, and erase by
  destroying the key. The log stays untouched, but the key store is mutable. Backups that
  hold keys and derived plaintext copies are its known gaps.
- **Q21** May erasure be the one non-pure operation, recorded as a datum (O32)? Or must
  the log stay untouched, leaving crypto-shredding (O33) as the only route?
- **Q22** Is one fact about a long text the whole new value or a diff? Datomic stores the
  whole value, and Automerge stores operations. This decides T1's storage cost.
- **Q23** How long is fine-grained history kept before it is thinned?

## Confidence

- **High:** erasure is never pure (F5). The unit of history is a coalesced change (F4).
  Merging depends on the algebra, and removal needs coordination (F3). Incremental views
  need changes as values, not immutable storage (F6). Each rests on several independent
  sources, and the main session reread the quotes they lean on.
- **Medium:** a fact per field change is the right model for DNA (F1). It rests mainly on
  Datomic, one family of systems, plus Linear and Figma's per-field change logs.
- **High** for what Datomic's model is (F9), read in its documentation. **Medium** for
  where it fits DNA: that is this research's reading of the spec against it, not a result
  anyone has tested.
- **Low:** category theory paying off in a store (F7). The practical evidence is thin.

## Strongest support

- Datomic's documentation of datoms, database values and excision
  ([E001](evidence.md#claim-e001), [E006](evidence.md#claim-e006),
  [E008](evidence.md#claim-e008)), reread at source.
- Gentle's editing-trace benchmark and Automerge 2's measurements
  ([E046](evidence.md#claim-e046), [E047](evidence.md#claim-e047)), reread at source.
- Figma's journal and Notion's version cadence ([E061](evidence.md#claim-e061),
  [E063](evidence.md#claim-e063)), reread at source.
- CALM on deletes ([E042](evidence.md#claim-e042)), Salsa on purity
  ([E084](evidence.md#claim-e084)) and GitHub on leaked secrets
  ([E073](evidence.md#claim-e073)), reread at source.

## Strongest counterevidence

- Automerge keeps every keystroke at about 30% overhead ([E047](evidence.md#claim-e047)).
  Full history is affordable for text with the right encoding, which weakens "nobody keeps
  every keystroke" into "nobody keeps every keystroke as a separate fact".
- Datomic recommends `noHistory` for churn ([E006](evidence.md#claim-e006),
  [E007](evidence.md#claim-e007)). Its own designers drop history where it costs too much,
  which cuts against "everything is kept".
- One forum report says excised data still showed in history on one setup
  ([E009](evidence.md#claim-e009)). It is a single, unresolved report.

## Not supported

- That immutability alone gives coordination-free merging (F3).
- That incremental maintenance requires immutable storage (F6).
- That category theory has delivered a working store, or a model of continuous edits or
  erasure (F7).
- That any production system keeps one permanent fact per keystroke as its record (F4).
- That crypto-shredding has been tested at scale in production. The sources describe it
  as a pattern, not from experience ([E077](evidence.md#claim-e077)).

## Thin evidence

- How Asana saves a description as it is typed: no source found (T1).
- A schema that grows per datum (T3): no system or paper found handles it inside a store or
  a derived view.
- Postmortems of erasure under immutability: none found.
- Production experience with Pijul, and how often Darcs's exponential merge actually hit:
  second-hand only.
- Several PDFs could not be read: Shapiro 2011, Build Systems à la Carte, Adapton, and the
  olog paper. Their claims come from HTML versions or search summaries, and the evidence
  entries say so.

## Recheck triggers

- cynapse decides on O29 against ADR-0003, or the owner answers Q21.
- A Datomic or XTDB release changes excision or erase.
- Loro's shallow snapshots, or Automerge, add erasure that works across peers (Loro PR
  #1090 is dated after mid-2026 and still needs verifying).
- A source appears on how Asana or Linear persist edits as they are typed.
