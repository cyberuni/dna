# B1: Immutable fact stores

Tested claim: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point."

## Summary

- The model part of the claim holds. Datomic defines a datom as an immutable fact with E, A, V, Tx and an added/retracted flag; a field edit is a new datom (plus a retraction of the old one); the db is "a point-in-time, immutable value"; as-of, since and history views exist (B1-01, B1-02, B1-03). Per-field edits (T2) fit naturally.
- Schema as data holds in Datomic: attributes are entities installed by an ordinary transaction (B1-04). This fits T3 (a task gaining a project's fields) at the schema level. Datomic does not offer per-entity schema; attributes are global. XTDB (no schema, per-document keys) fits T3 even more loosely (B1-13, B1-14).
- The "pure fold" is real for state reads (db-before to tx-data is declared pure) but has documented breaks: transaction functions run inside the single serialized transactor, noHistory attributes leave no history, and excision is "outside the timeline" and rewrites past states (B1-05, B1-07, B1-09).
- T4 is the weak point. Datomic excision truly removes datoms, but it is background, asynchronous, "irrevocable", puts "a substantial burden on background indexing", can make a live system write-unavailable, cannot guarantee removal for noHistory attributes, does not erase fulltext, and is unsupported in Datomic Cloud (B1-07, B1-08, B1-09, B1-10). The common practitioner answer is to keep sensitive values outside the fact store, or encrypt and drop the key (B1-10, B1-12).
- XTDB reached the same split from the other side: v1 keeps an immutable hash-only tx log and a separate evictable document store "for eviction" (B1-13); v2 gives an ERASE statement that removes data across all valid and system time (B1-14).
- T1 (keystroke-rate): no fact store source recommends one permanent fact per keystroke. Datomic's own docs call high-volume operational logs a "common modeling mistake" and suggest noHistory for churn attributes, which conflicts with a pure history (B1-06). Event-sourcing and editor practitioners coalesce or debounce before writing (B1-17). This is the largest gap in the tested claim.
- Write volume: Datomic has a single transactor, stores each datom at least 3 times, and the FAQ says performance degrades beyond about 10 billion total datoms including history (B1-06, B1-11). Practitioner reports agree (B1-11).
- Event sourcing shows the same costs in another form: event schema drift, GDPR deletion, and replay rebuild time (B1-15, B1-16). Compaction (Kafka) is the log answer to "current state" but gives no hard delete guarantee (B1-18).
- Irmin shows structural sharing keeps a git-like immutable store cheap per commit, but Tezos still needed a garbage collector and snapshots because an append-only pack file cannot shed dead data (B1-19, B1-20). Evidence on Irmin's three-way merge in production is thin.
- Net: the claim is supported for T2 and T3, supported with strong costs for T4, and not supported for T1 as stated (every edit a permanent fact).

## Claims

### B1-01
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Datomic data model reference
- URL: https://docs.datomic.com/whatis/data-model.html
- Type: official docs
Notes:
- Quote: "A datom is an immutable atomic fact"
- Quote: "the addition or retraction of a relation between an entity, an attribute, a value, and a transaction"
- Quote: "a boolean (Op) indicating whether the datom is being added or retracted"
- Quote: "A db is a point-in-time, immutable value and will never change."
- Shows the five-part datom and database-as-value. Official docs; the definition is what the tested claim states. The fetch tool paraphrased the page into short fragments, so the quotes are fragments, not full sentences.

### B1-02
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Datomic filters (as-of, since, history)
- URL: https://docs.datomic.com/reference/filters.html
- Type: official docs
Notes:
- Quote: "history" db "includes the present and the unfiltered past, including retractions."
- Quote (since): "returns a value of the database that includes only datoms added by transactions after that point in time."
- Quote: "an entity is a point-in-time view and cannot be created from a `history` database."
- Limits: a since filter may not see identifying attributes set in an entity's first transaction; as-of cannot branch the past; time-only questions over as-of/since need "a filtering scan of the entire database" and the log is the better tool. The unfiltered current db "pay[s] no penalty for history."
- Time views are real, but each has restrictions; history is not a normal db value.

### B1-03
Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Datomic data model reference (transaction entities)
- URL: https://docs.datomic.com/whatis/data-model.html
- Type: official docs
Notes:
- Quote: "Transaction ids are themselves entity ids, so transactions can have datoms that describe them."
- Quote: "a system might record domain-specific provenance information associated with each transaction"
- The page's example uses `:correction/for` to mark one tx as fixing another. Useful for author, reason and "this edit replaces that one" metadata; matches the cynapse "refers to the old one" idea. Whether a retraction-plus-assert pair (the 5th "added" flag) is a single logical edit is a convention, not enforced.

### B1-04
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Datomic schema reference
- URL: https://docs.datomic.com/schema/schema-reference.html
- Type: official docs
Notes:
- Quote: "attributes are themselves defined by entities with associated attributes and are added to the database using d/transact"
- Quote: "Because schema is composed of ordinary Datomic data, the schema grammar is a specialization of the transaction grammar."
- Quote: ":db.cardinality/many – the attribute is multi-valued, it associates a set of values with an entity."
- T3: a new attribute is a transaction, so schema growth at run time is data, no migration. Caveat: attributes are global to the database, not per entity or per project; "which fields does this task have" is entity-level and is not answered by schema alone. Also cardinality has no default and many-cardinality attributes cannot be unique.

### B1-05
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Datomic transaction functions
- URL: https://docs.datomic.com/transactions/transaction-functions.html
- Type: official docs
Notes:
- Quote: "A transaction function is a pure function `[db-before, args] -> tx-data`"
- Quote: "transaction functions and entity predicates run inside the serialized pipeline of transactions for a database"
- Quote: "Datomic transactions would have order semantics and no longer be declarative!"
- Purity is real for the function, but it is evaluated against the db value at the head of a single serialized pipeline on the transactor. Writes are therefore totally ordered by one process. The fold is pure; the write path is not parallel. A "read-modify-write" such as a counter needs `:db/cas` or a function, i.e. conflicts are resolved by the single writer.

### B1-06
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Datomic capacity planning
- URL: https://docs.datomic.com/operation/capacity.html
- Type: official docs
Notes:
- Quote: "If your system stores information whose past values are unimportant, declare those attributes as noHistory."
- Quote: "a common modeling mistake is to assume that everything temporal belongs in Datomic"
- Quote: "Expect every datom to be stored at least 3 times" (transaction log, EAVT index, AEVT index)
- T1: the vendor's own advice for churn is to opt out of history, which gives up the "readable as of any point" property for that attribute. Per-keystroke facts are not a use case the docs endorse. Operational logs belong elsewhere.

### B1-07
Date: 2026-12-16
Status: contradicts
Confidence: high
Source:
- Label: Datomic schema reference (noHistory) and excision reference
- URL: https://docs.datomic.com/schema/schema-reference.html ; https://docs.datomic.com/reference/excision.html
- Type: official docs
Notes:
- Quote: "The purpose of `:db/noHistory` is to conserve storage, not to make semantic guarantees about removing information."
- Quote: "Excision cannot guarantee full removal of all datoms with a :db/noHistory attribute from index and log." (reflected in the schema page as "If you need this guarantee, do not use `:db/noHistory`.")
- noHistory breaks the "fold over all facts" property: past values are dropped at indexing time, but may remain in the log. Tonsky's guide says noHistory changes "are silently dropped" on index rebuild (B1-11). I did not open the Log API docs to confirm what the log keeps; stays unconfirmed.

### B1-08
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Datomic excision reference
- URL: https://docs.datomic.com/reference/excision.html
- Type: official docs
Notes:
- Quote: "Excision is the complete removal of a set of datoms matching a predicate."
- Quote: "excision is a special operation that happens outside the timeline of Datomic history."
- Quote: "Excision is irrevocable."
- Quote: "Excision puts a substantial burden on background indexing."
- Quote: "Large excisions can trigger indexing jobs whose execution time is proportional to the size of the entire database."
- Quote: "Try to avoid excising more than a few thousand datoms at a time on a live system."
- Quote: "the excision operation is not transactional" (the request is; the effect happens "during the first indexing job"; `sync-excise` waits for it).
- Quote: "Schema datoms and datoms that are part of Datomic's bootstrap cannot be excised." Also "Excision does not affect the memory database" and ":db/fulltext" excision "is not supported".
- Quote: "Excision is lossy." and "Every excision creates a permanent record" of the predicate.
- T4: excision does remove content for real, from all past states and the log, but it is an exception outside the model, expensive, and leaves a record that something was forgotten. This matches cynapse ADR-0014 (tombstone stays) in spirit.

### B1-09
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Datomic forum thread "Excision is very slow for huge number of entities"; Val Waeselynck on GDPR
- URL: https://forum.datomic.com/t/excision-is-very-slow-for-huge-number-of-entities/1874 ; https://vvvvalvalval.github.io/posts/2018-05-01-making-a-datomic-system-gdpr-compliant.html
- Type: issue thread; blog
Notes:
- Forum: a user excising "1 million of such entities" saw "only one CPU of 8 is used" and "after 7 hours went, the excision process is still running" (dev H2 storage, so not representative). In Feb 2025 he reported an excised entity "still appeared in the history DB" on Postgres too. Support: excision should be "an extremely infrequent operation"; "excise attributes themselves are protected from excision". No confirmed fix in the thread.
- Val Waeselynck (Datomic user): "using Excision can be very costly in performance and therefore operationnally constraining"; it "can trigger massive rewrites of Datomic indexes"; "effectively make you system unavailable for writes for some time". Remedy: "store to privacy-sensitive values in a complementary, mutable KV store" with keys referenced from Datomic.
- Practitioner pain is real; the forum report is a single user and the history-leak claim is unresolved.

### B1-10
Date: 2026-12-16
Status: contradicts
Confidence: medium
Source:
- Label: Datomic Cloud "Moving to Cloud" and forum, via web search results
- URL: https://docs.datomic.com/operation/moving-to-cloud.html ; https://forum.datomic.com/t/support-for-excision-or-similar/323
- Type: official docs; issue thread
Notes:
- Search summary only (I did not open these pages): the Moving to Cloud page has a section "No Excision" saying Cloud does not support excision; the forum says the error is ":db.error/unsupported Excision is not supported in Datomic Cloud." A Datomic team member on Slack (2021): excision "is not available in Cloud"; common advice is "encryption + throw away the key" with personal data stored elsewhere. A 2022 Slack answer: in Cloud "retractEntity does not delete it makes it hidden."
- Evidence from a search summary, not a page I read; flagged as second-hand. If accurate: a product built on this model shipped without hard delete.

### B1-11
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Datomic FAQ; Tonsky "Unofficial guide to Datomic internals"; HN thread item 16170955
- URL: https://www.datomic.com/faq.html ; https://tonsky.me/blog/unofficial-guide-to-datomic-internals/ ; https://news.ycombinator.com/item?id=16170955
- Type: official docs; blog; issue thread
Notes:
- FAQ: "While there is no explicit limit, database performance will degrade beyond approximately 10 billion total datoms." Cloud FAQ: "running databases with a total history of more than 10 billion datoms may introduce a number of operational considerations." Datomic is "not a good fit for applications that need unlimited write scalability."
- Tonsky: "EAVT and AEVT store every datom"; "VAET ... stores all datoms with reference attributes"; "AVET ... stores datoms with attributes marked as `unique` or `index`" and "is the most problematic index in practice"; "Segment is an array of datoms"; "Segments are immutable, and, once written, cannot be changed"; "Changes in attributes marked as `noHistory` are silently dropped."
- HN practitioner (two years of On-Prem): avoid for systems that write a lot, because Datomic "has a single writer thread and does quite a bit of indexing"; poor fit for "10 billion datoms or ... high peaks of write throughput." One HN commenter's single-source view, but consistent with the FAQ.
- Search summary (not opened): a 2015 Cognitect comment said more than 1 billion datoms/day is achievable on well-tuned hardware, with soft limits. Arithmetic: 10 billion over a year is about 317 datoms/s, so a continuous-edit workload with many datoms per edit reaches the soft limit in months, not years. This arithmetic is mine.
- No Cognitect or Nubank source on high-churn attribute behaviour beyond "use noHistory" was found; Nubank material was not searched, thin.

### B1-12
Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: Lobste.rs thread on Datomic; HN Datomic threads, via web search results
- URL: https://lobste.rs/s/39lb1s/datomic_look_at_all_things_i_m_not_doing
- Type: issue thread
Notes:
- Search summary only: Michael Nygard (self-declared possibly biased) said excision "does require a full scan of the log, plus a full index job" and that the transactor cannot do anything else while it runs. Not opened; treat as unverified. The Datomic docs (B1-08) independently say excision cost scales with whole-database indexing.

### B1-13
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: XTDB 1 docs "What is XTDB?"; XTDB blog "The XTDB Document Store"
- URL: https://v1-docs.xtdb.com/concepts/what-is-xtdb/ ; https://xtdb.com/blog/xtdb-doc-store
- Type: official docs; maintainer write-up
Notes:
- Quote: "XTDB is ultimately a store of versioned EDN documents." Fields are "automatically indexed as Entity-Attribute-Value triples". "XTDB does not enforce any schema."
- Quote: "The main transaction log contains only hashes and is immutable." "All document content is stored in a dedicated document store which supports eviction."
- Blog: reason for the split is "We do this for eviction"; "we only need to forget the content of the document and the transaction log can stay immutable."
- XT1 stores whole documents per version (the page does not say so outright; inference from "versioned documents"), so a one-field edit writes a new document version. Datoms and documents differ here. Bitemporal: "stores transaction time and valid time histories for all data". Splitting content from the log to allow erasure is the same pattern as Val's KV-store advice (B1-09).

### B1-14
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: XTDB 2 SQL transactions reference; XTDB 2 early access post; 2.0.0-beta release notes via web search
- URL: https://docs.xtdb.com/reference/main/sql/txs.html ; https://xtdb.com/blog/2x-early-access
- Type: official docs; maintainer write-up
Notes:
- Quote: "Irrevocably erases documents from a table, for all valid-time, for all system-time." and "This operation removes data such that even queries as of a previous system-time no longer return the erased data." Syntax `ERASE FROM <table name> WHERE <predicate>`.
- Quote: PATCH "Documents are currently merged at the granularity of individual keys".
- Quote: UPDATE/DELETE default "now to the end of time" valid time, "an XTDB deviation" from SQL:2011.
- v2 changes (from the early-access post, partly via search summary of release notes): tables replace the free document pool; Arrow columnar storage; storage and compute separated; the post says the design "reduces operational costs when retaining large volumes of historical data." An XTDB developer on HN (2023, search summary, not opened) said v2 sacrifices "some of our graph capabilities" for "low-cost retention of history and vectorized processing."
- Reading: the maintainers moved away from a triple-style graph index toward columnar tables mainly for history cost and analytics. I did not find a source saying whether a one-column edit in v2 rewrites the row; the docs page does not say. Thin.

### B1-15
Date: 2026-12-16
Status: contradicts
Confidence: medium
Source:
- Label: "Event Sourcing: The Four Ways It Goes Wrong" (arika.dev)
- URL: https://www.arika.dev/blog/architecture/event-sourcing-failures/
- Type: blog
Notes:
- Quote: "events live forever in their original shape."
- Quote: "Six months after launch, your `OrderCreated` event has evolved through seven incompatible versions"
- Quote: "An append-only, immutable event store is structurally hostile to erasure."
- Quote: "I have seen a rebuild of 50 million events take 14 hours and raise p99 query latency by 40x on the shared database."
- Single practitioner blog, no named system, so weak as evidence of frequency. The failure modes (schema drift, deletion, rebuild time) match independent sources in B1-16. Not a Datomic-style fact store, but "current state is a fold over the log" is the shared premise.

### B1-16
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Greg Young "Versioning in an Event Sourced System" (index and secondary summaries); Microsoft Azure event sourcing pattern, via web search results
- URL: https://leanpub.com/read/esversioning/ ; https://learn.microsoft.com/en-us/azure/architecture/patterns/event-sourcing
- Type: blog; official docs
Notes:
- Search results only (I did not open these pages): Young's book has chapters "Why can't I update an event?", "Weak Schema", "Copy and Replace" (a migration that rewrites the stream, described in notes as "the nuclear-option of versioning"). Microsoft lists upcasting and in-place migration, and for GDPR advises storing personal data outside the event store, with crypto-shredding when that is impossible.
- Flag: crypto-shredding legal status is disputed per search summary (encrypted personal data may still be personal data); second-hand.
- Even event-sourcing's canon treats "never edit an event" as a rule whose escape hatch is rewriting the log (copy-replace) or reading through transforms (upcast): the pure fold needs a version-aware fold.

### B1-17
Date: 2026-12-16
Status: contradicts
Confidence: low
Source:
- Label: Web search on per-keystroke events (ruminate PR 186; code-editor repo; DEV.to editor design)
- URL: https://github.com/finnformica/ruminate/pull/186 ; https://github.com/hrushi2003/code-editor ; https://dev.to/arghya_majumder/google-docs-real-time-collaborative-editor-v2-3af6
- Type: blog; code
Notes:
- Search summary only (pages not opened). Reported patterns: an event is "what one push changed in one row (~2s of typing)"; "A typing run coalesces to its last event"; operations "batched before DB writes" with compaction "every 10 minutes or when a file is opened"; a design doc keeps raw operations 30 days with a snapshot every 100 operations.
- Low-quality, hobby-level sources. They show the practice (coalesce or debounce, then compact) but I found no authoritative source for storing each keystroke as a permanent fact. T1 therefore points to a write-side rule (a save is one fact; typing collapses before it becomes one), not a property of fact stores.

### B1-18
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Confluent "Kafka Log Compaction"; Kleppmann "Turning the database inside out"
- URL: https://docs.confluent.io/kafka/design/log_compaction.html ; https://martin.kleppmann.com/2015/03/04/turning-the-database-inside-out.html
- Type: official docs; talk/blog
Notes:
- Kleppmann: "A materialized view is just a cached subset of the log, and you could rebuild it from the log at any time." "think of a database as an always-growing collection of immutable facts". "Kafka supports compaction, which is a kind of garbage collection process that runs in the background." (The article does not use "log/table duality" or "fold".)
- Confluent: "Compaction in Kafka does not guarantee there is only one record with the same key at any one time." "There may be multiple records with the same key, including the tombstone, because compaction timing is non-deterministic." "it is possible for a consumer to miss delete markers if it lags by more than `delete.retention.ms`." Ordering and offsets are preserved.
- Compaction is how a log keeps "latest per key" cheaply (supports T1, T2 by forgetting intermediate versions), but it is best-effort: not a deterministic hard delete (T4), and it gives up the as-of view for compacted ranges. The Apache Kafka docs page itself returned only a redirect stub, so I relied on Confluent's mirror. I did not open DDIA.

### B1-19
Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Tarides "Introducing irmin-pack"; Irmin README
- URL: https://tarides.com/blog/2020-09-01-introducing-irmin-pack/ ; https://raw.githubusercontent.com/mirage/irmin/main/README.md
- Type: maintainer write-up; official docs
Notes:
- Quote (Tarides): Tezos on LMDB, "after only a year of activity led to `250 GB` disk space usage, with a monthly growth of `25 GB`"; irmin-pack "manages to reduce the storage size from `250 Gb` down to `25 Gb`, with a monthly growth rate of `2 Gb`". The pack is "an append-only file containing the serialized data".
- Quote (README): "Irmin is an OCaml library for building mergeable, branchable distributed data stores." "allows the users to define custom merge functions." "Tezos started using Irmin in 2017 to store the ledger state." "Irmin is not, strictly speaking, a complete database engine."
- Immutable versions of a whole tree are cheap when consecutive versions share structure (a whole-state-per-commit, Merkle model), supporting the "database as a value" idea at scale. A search summary (not read in full) reports "a commit's tree shares more than 99.9% of its disk space with the preceding commit's tree". This is the vendor's own account of a blockchain workload with block-rate commits, not keystroke-rate.

### B1-20
Date: 2026-12-16
Status: contradicts
Confidence: medium
Source:
- Label: Tarides "Towards Minimal Disk-Usage for Tezos Bakers"
- URL: https://tarides.com/blog/2022-11-10-towards-minimal-disk-usage-for-tezos-bakers/
- Type: maintainer write-up
Notes:
- Quote: "The `pack` file is append-only: existing objects are never updated." "As rolling nodes execute, the `pack` file grows larger and larger, and no old data is discarded."
- Quote: "it is impossible to "delete" regions corresponding to dead objects and reclaim the space." Operators "periodically export snapshots ... delete the old data", then re-import.
- Quote: GC "requires ~35GB of disk for storing 6 cycles in the upper layer"; "each subsequent pruning run needs an additional 40GB"; "the disk and memory are doubled in size during the asynchronous execution of the GC worker."
- Even the cheap-sharing design needed a copying GC with doubled disk and memory, built three years after launch. Immutability moved the cost from update time to garbage collection time. Does not cover T4 (secrets in old commits are removed only when unreachable and compacted).

### B1-21
Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: Irmin mergeable data types (Farinier, Gazagnaire, Madhavapeddy, JFLA 2015)
- URL: https://anil.recoil.org/papers/2015-jfla-irmin.pdf
- Type: paper
Notes:
- The PDF was not readable by the fetch tool (compressed streams), so I cannot quote it. From a web-search summary only: queues and ropes extended with a three-way merge; "an extension of CRDTs and a generalization of Concurrent Revisions"; cost "very reasonable" through purely functional structures and hash-consing. Treat as unverified.
- Relevance: a three-way merge over immutable versions is the alternative to a single order owner for concurrent field or text edits (T1, T2). I found no production evidence of Irmin merge functions used on user-edited text, and no account of the cost of writing a merge function per data type. Gap.

### B1-22
Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: Martin Fowler "Event Sourcing"
- URL: https://martinfowler.com/eaaDev/EventSourcing.html
- Type: blog
Notes:
- Quote: "Capture all changes to an application state as a sequence of events."
- Quote: "how to deal with external systems that don't follow this approach (and most don't)."
- Quote: "external systems don't know the difference between real processing and replays."
- Quote: "Events handle changes to data, what about changes to code?" (bug fixes: fix and reprocess; temporal logic in the domain model); bitemporal: "don't go down this path unless you really need to."
- Relevance to DNA: GitHub/Asana/Linear cached content are external systems, so a replayable fold over them needs a gateway that records query answers. The fold is pure only if everything it reads is in the log. Snapshots: "New snapshots can be made at any time in parallel".

## Contradictions

- Datomic's data model says history is complete and recoverable, while its schema docs endorse noHistory for churn and say removal in that case is not guaranteed (B1-01 vs B1-06, B1-07). Which attributes keep history is a per-attribute choice, so "readable as of any point" is not uniform.
- Cognitect-era comments cite more than 1 billion datoms/day as feasible while the FAQ says performance degrades past about 10 billion total datoms and practitioners advise against write-heavy use (B1-11). The first is a soft 2015 estimate seen only through a search summary.
- Datomic docs call excision "irrevocable" and "complete removal", while the forum report says an excised entity still showed in history on one setup (B1-08 vs B1-09). Unresolved; single report.
- Kleppmann presents compaction as a benign background GC; Confluent documents that compaction is non-deterministic and tombstones can be missed (B1-18).
- Irmin shares more than 99.9% of storage between commits per one summary, yet Tezos needed GC with doubled disk and memory (B1-19 vs B1-20). Compatible, but the first number is a search summary.

## Thin evidence and open questions

- No source reports a fact store handling keystroke-rate edits to one text field. Sources only show coalescing before write. Open: what unit is a fact for long text (whole value, or a diff)? Datomic stores a full string value per assert, so each saved description is a whole new string datom (inference from the datom model, not a source).
- Datomic noHistory and the transaction log: unconfirmed whether the log retains noHistory datoms.
- Nubank and Cognitect first-hand scale write-ups were not found; the limits evidence is the FAQ, Capacity page and one HN commenter.
- XTDB v2 internals on per-column versus per-row versioning on update were not found.
- Irmin 3-way merge in production, and its per-type merge-function cost, not found. Brassaia/newer Octez storage work after May 2023 not searched.
- Event-sourcing failure reports are mostly blogs; few named postmortems. Greg Young's book was not opened.
- No source tested T3 per entity (a task gaining fields from a second project) in a fact store; Datomic's attributes are global and any per-entity "applies to" rule would be application data.
- Kafka, Datomic Cloud excision, Lobste.rs, Tezos 99.9% sharing, XTDB v2 HN comment: second-hand through search summaries; re-open before relying on them.
- DDIA's compaction text not opened.

## Sources that could not be opened

- https://kafka.apache.org/documentation/#compaction (and versioned /41/ variant): returned only a "Redirecting..." stub. Used Confluent's mirror instead.
- https://anil.recoil.org/papers/2015-jfla-irmin.pdf: PDF text unreadable by the fetch tool.
- https://irmin.org/tutorial/mergeable-data-types: HTTP 404.
- Not fetched, only seen as search results: Datomic Cloud "Moving to Cloud" page, forum thread 323, Lobste.rs thread, Greg Young's Leanpub book, Microsoft Azure pattern page, ruminate PR 186, DEV.to editor design, xtdb 2.0 release notes, HN item 37392015, Tarides 2023 archive-node post.
