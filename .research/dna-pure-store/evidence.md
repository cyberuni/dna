# Evidence

Merged from the angle reports in [`angles/`](angles/). The original ID is in brackets after the angle.

Status is relative to the claim each angle tested, named at the top of its report. "Reread at source" means the main session fetched the source on 2026-12-16 and found the quoted text. Every other entry rests on the subagent's reading.

## Claim E001

Angle: B1 immutable fact stores [B1-01]
Date: 2026-12-16
Status: supports  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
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
- Reread at source on 2026-12-16 by the main session: the data-model page has "immutable atomic fact" and "point-in-time, immutable value".

## Claim E002

Angle: B1 immutable fact stores [B1-02]
Date: 2026-12-16
Status: supports  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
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

## Claim E003

Angle: B1 immutable fact stores [B1-03]
Date: 2026-12-16
Status: supports  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
Confidence: medium
Source:
- Label: Datomic data model reference (transaction entities)
- URL: https://docs.datomic.com/whatis/data-model.html
- Type: official docs
Notes:
- Quote: "Transaction ids are themselves entity ids, so transactions can have datoms that describe them."
- Quote: "a system might record domain-specific provenance information associated with each transaction"
- The page's example uses `:correction/for` to mark one tx as fixing another. Useful for author, reason and "this edit replaces that one" metadata; matches the cynapse "refers to the old one" idea. Whether a retraction-plus-assert pair (the 5th "added" flag) is a single logical edit is a convention, not enforced.

## Claim E004

Angle: B1 immutable fact stores [B1-04]
Date: 2026-12-16
Status: supports  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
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

## Claim E005

Angle: B1 immutable fact stores [B1-05]
Date: 2026-12-16
Status: mixed  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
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

## Claim E006

Angle: B1 immutable fact stores [B1-06]
Date: 2026-12-16
Status: mixed  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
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
- Reread at source on 2026-12-16 by the main session: the capacity page has "a common modeling mistake is to assume that everything temporal belongs in Datomic–particularly high volume, non-transactional operational logs", "Put your records in Datomic, and put your operational logs somewhere else", and "at least 3 times".

## Claim E007

Angle: B1 immutable fact stores [B1-07]
Date: 2026-12-16
Status: contradicts  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
Confidence: high
Source:
- Label: Datomic schema reference (noHistory) and excision reference
- URL: https://docs.datomic.com/schema/schema-reference.html ; https://docs.datomic.com/reference/excision.html
- Type: official docs
Notes:
- Quote: "The purpose of `:db/noHistory` is to conserve storage, not to make semantic guarantees about removing information."
- Quote: "Excision cannot guarantee full removal of all datoms with a :db/noHistory attribute from index and log." (reflected in the schema page as "If you need this guarantee, do not use `:db/noHistory`.")
- noHistory breaks the "fold over all facts" property: past values are dropped at indexing time, but may remain in the log. Tonsky's guide says noHistory changes "are silently dropped" on index rebuild (B1-11). I did not open the Log API docs to confirm what the log keeps; stays unconfirmed.
- Reread at source on 2026-12-16 by the main session: the excision page mentions noHistory in its limitations.

## Claim E008

Angle: B1 immutable fact stores [B1-08]
Date: 2026-12-16
Status: mixed  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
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
- Reread at source on 2026-12-16 by the main session: the excision page has "complete removal", "outside the timeline", "irrevocable", "not transactional", "lossy", and "Large excisions can trigger indexing jobs whose execution time is proportional to the size of the entire database, leading to back pressure and reduced write availability. Try to avoid excising more than a few thousand datoms at a time on a live system."

## Claim E009

Angle: B1 immutable fact stores [B1-09]
Date: 2026-12-16
Status: mixed  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
Confidence: medium
Source:
- Label: Datomic forum thread "Excision is very slow for huge number of entities"; Val Waeselynck on GDPR
- URL: https://forum.datomic.com/t/excision-is-very-slow-for-huge-number-of-entities/1874 ; https://vvvvalvalval.github.io/posts/2018-05-01-making-a-datomic-system-gdpr-compliant.html
- Type: issue thread; blog
Notes:
- Forum: a user excising "1 million of such entities" saw "only one CPU of 8 is used" and "after 7 hours went, the excision process is still running" (dev H2 storage, so not representative). In Feb 2025 he reported an excised entity "still appeared in the history DB" on Postgres too. Support: excision should be "an extremely infrequent operation"; "excise attributes themselves are protected from excision". No confirmed fix in the thread.
- Val Waeselynck (Datomic user): "using Excision can be very costly in performance and therefore operationnally constraining"; it "can trigger massive rewrites of Datomic indexes"; "effectively make you system unavailable for writes for some time". Remedy: "store to privacy-sensitive values in a complementary, mutable KV store" with keys referenced from Datomic.
- Practitioner pain is real; the forum report is a single user and the history-leak claim is unresolved.

## Claim E010

Angle: B1 immutable fact stores [B1-10]
Date: 2026-12-16
Status: contradicts  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
Confidence: medium
Source:
- Label: Datomic Cloud "Moving to Cloud" and forum, via web search results
- URL: https://docs.datomic.com/operation/moving-to-cloud.html ; https://forum.datomic.com/t/support-for-excision-or-similar/323
- Type: official docs; issue thread
Notes:
- Search summary only (I did not open these pages): the Moving to Cloud page has a section "No Excision" saying Cloud does not support excision; the forum says the error is ":db.error/unsupported Excision is not supported in Datomic Cloud." A Datomic team member on Slack (2021): excision "is not available in Cloud"; common advice is "encryption + throw away the key" with personal data stored elsewhere. A 2022 Slack answer: in Cloud "retractEntity does not delete it makes it hidden."
- Evidence from a search summary, not a page I read; flagged as second-hand. If accurate: a product built on this model shipped without hard delete.

## Claim E011

Angle: B1 immutable fact stores [B1-11]
Date: 2026-12-16
Status: mixed  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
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

## Claim E012

Angle: B1 immutable fact stores [B1-12]
Date: 2026-12-16
Status: context  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
Confidence: medium
Source:
- Label: Lobste.rs thread on Datomic; HN Datomic threads, via web search results
- URL: https://lobste.rs/s/39lb1s/datomic_look_at_all_things_i_m_not_doing
- Type: issue thread
Notes:
- Search summary only: Michael Nygard (self-declared possibly biased) said excision "does require a full scan of the log, plus a full index job" and that the transactor cannot do anything else while it runs. Not opened; treat as unverified. The Datomic docs (B1-08) independently say excision cost scales with whole-database indexing.

## Claim E013

Angle: B1 immutable fact stores [B1-13]
Date: 2026-12-16
Status: mixed  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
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

## Claim E014

Angle: B1 immutable fact stores [B1-14]
Date: 2026-12-16
Status: mixed  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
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
- Reread at source on 2026-12-16 by the main session: the XTDB 2 transactions reference has `ERASE FROM` and "Irrevocably erases" across "all valid-time" and system time.

## Claim E015

Angle: B1 immutable fact stores [B1-15]
Date: 2026-12-16
Status: contradicts  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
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

## Claim E016

Angle: B1 immutable fact stores [B1-16]
Date: 2026-12-16
Status: mixed  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
Confidence: medium
Source:
- Label: Greg Young "Versioning in an Event Sourced System" (index and secondary summaries); Microsoft Azure event sourcing pattern, via web search results
- URL: https://leanpub.com/read/esversioning/ ; https://learn.microsoft.com/en-us/azure/architecture/patterns/event-sourcing
- Type: blog; official docs
Notes:
- Search results only (I did not open these pages): Young's book has chapters "Why can't I update an event?", "Weak Schema", "Copy and Replace" (a migration that rewrites the stream, described in notes as "the nuclear-option of versioning"). Microsoft lists upcasting and in-place migration, and for GDPR advises storing personal data outside the event store, with crypto-shredding when that is impossible.
- Flag: crypto-shredding legal status is disputed per search summary (encrypted personal data may still be personal data); second-hand.
- Even event-sourcing's canon treats "never edit an event" as a rule whose escape hatch is rewriting the log (copy-replace) or reading through transforms (upcast): the pure fold needs a version-aware fold.

## Claim E017

Angle: B1 immutable fact stores [B1-17]
Date: 2026-12-16
Status: contradicts  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
Confidence: low
Source:
- Label: Web search on per-keystroke events (ruminate PR 186; code-editor repo; DEV.to editor design)
- URL: https://github.com/finnformica/ruminate/pull/186 ; https://github.com/hrushi2003/code-editor ; https://dev.to/arghya_majumder/google-docs-real-time-collaborative-editor-v2-3af6
- Type: blog; code
Notes:
- Search summary only (pages not opened). Reported patterns: an event is "what one push changed in one row (~2s of typing)"; "A typing run coalesces to its last event"; operations "batched before DB writes" with compaction "every 10 minutes or when a file is opened"; a design doc keeps raw operations 30 days with a snapshot every 100 operations.
- Low-quality, hobby-level sources. They show the practice (coalesce or debounce, then compact) but I found no authoritative source for storing each keystroke as a permanent fact. T1 therefore points to a write-side rule (a save is one fact; typing collapses before it becomes one), not a property of fact stores.

## Claim E018

Angle: B1 immutable fact stores [B1-18]
Date: 2026-12-16
Status: mixed  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
Confidence: high
Source:
- Label: Confluent "Kafka Log Compaction"; Kleppmann "Turning the database inside out"
- URL: https://docs.confluent.io/kafka/design/log_compaction.html ; https://martin.kleppmann.com/2015/03/04/turning-the-database-inside-out.html
- Type: official docs; talk/blog
Notes:
- Kleppmann: "A materialized view is just a cached subset of the log, and you could rebuild it from the log at any time." "think of a database as an always-growing collection of immutable facts". "Kafka supports compaction, which is a kind of garbage collection process that runs in the background." (The article does not use "log/table duality" or "fold".)
- Confluent: "Compaction in Kafka does not guarantee there is only one record with the same key at any one time." "There may be multiple records with the same key, including the tombstone, because compaction timing is non-deterministic." "it is possible for a consumer to miss delete markers if it lags by more than `delete.retention.ms`." Ordering and offsets are preserved.
- Compaction is how a log keeps "latest per key" cheaply (supports T1, T2 by forgetting intermediate versions), but it is best-effort: not a deterministic hard delete (T4), and it gives up the as-of view for compacted ranges. The Apache Kafka docs page itself returned only a redirect stub, so I relied on Confluent's mirror. I did not open DDIA.

## Claim E019

Angle: B1 immutable fact stores [B1-19]
Date: 2026-12-16
Status: supports  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
Confidence: medium
Source:
- Label: Tarides "Introducing irmin-pack"; Irmin README
- URL: https://tarides.com/blog/2020-09-01-introducing-irmin-pack/ ; https://raw.githubusercontent.com/mirage/irmin/main/README.md
- Type: maintainer write-up; official docs
Notes:
- Quote (Tarides): Tezos on LMDB, "after only a year of activity led to `250 GB` disk space usage, with a monthly growth of `25 GB`"; irmin-pack "manages to reduce the storage size from `250 Gb` down to `25 Gb`, with a monthly growth rate of `2 Gb`". The pack is "an append-only file containing the serialized data".
- Quote (README): "Irmin is an OCaml library for building mergeable, branchable distributed data stores." "allows the users to define custom merge functions." "Tezos started using Irmin in 2017 to store the ledger state." "Irmin is not, strictly speaking, a complete database engine."
- Immutable versions of a whole tree are cheap when consecutive versions share structure (a whole-state-per-commit, Merkle model), supporting the "database as a value" idea at scale. A search summary (not read in full) reports "a commit's tree shares more than 99.9% of its disk space with the preceding commit's tree". This is the vendor's own account of a blockchain workload with block-rate commits, not keystroke-rate.

## Claim E020

Angle: B1 immutable fact stores [B1-20]
Date: 2026-12-16
Status: contradicts  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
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

## Claim E021

Angle: B1 immutable fact stores [B1-21]
Date: 2026-12-16
Status: context  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
Confidence: low
Source:
- Label: Irmin mergeable data types (Farinier, Gazagnaire, Madhavapeddy, JFLA 2015)
- URL: https://anil.recoil.org/papers/2015-jfla-irmin.pdf
- Type: paper
Notes:
- The PDF was not readable by the fetch tool (compressed streams), so I cannot quote it. From a web-search summary only: queues and ropes extended with a three-way merge; "an extension of CRDTs and a generalization of Concurrent Revisions"; cost "very reasonable" through purely functional structures and hash-consing. Treat as unverified.
- Relevance: a three-way merge over immutable versions is the alternative to a single order owner for concurrent field or text edits (T1, T2). I found no production evidence of Irmin merge functions used on user-edited text, and no account of the cost of writing a merge function per data type. Gap.

## Claim E022

Angle: B1 immutable fact stores [B1-22]
Date: 2026-12-16
Status: context  (relative to: "An immutable fact store (datoms as entity, attribute, value, transaction, added) reconciles immutability with per-field edits: a field edit is a new fact, the current state is a pure fold over facts, and the database is a value that can be read as of any point.")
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

## Claim E023

Angle: B2 category theory [B2-01]
Date: 2026-12-16
Status: supports  (relative to: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory.")
Confidence: high
Source:
- Label: Spivak, Functorial Data Migration (arXiv 1009.1166)
- URL: https://arxiv.org/abs/1009.1166
- Type: paper
Notes:
- Quote: "A database schema is a small category and an instance is a set-valued functor on it."
- Quote (paraphrase by fetch tool, abstract): mappings between schemas give rise to three "data migration functors", which can replace conjunctive and disjunctive queries; the paper also links databases to functional programming.
- Delta/Sigma/Pi names are not on the abstract page; they come from the paper body and Spivak & Wisnesky (see B2-02). Confirms the tested claim's first half. It is a theory paper.

## Claim E024

Angle: B2 category theory [B2-02]
Date: 2026-12-16
Status: supports  (relative to: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory.")
Confidence: high
Source:
- Label: Spivak & Wisnesky, Relational Foundations for Functorial Data Migration (arXiv 1212.5303)
- URL: https://arxiv.org/abs/1212.5303
- Type: paper
Notes:
- Quote: "A schema $S$ is a finitely-presented category, and the collection of all $S$-instances forms a category."
- A functor F: S -> T gives three adjoint functors: Sigma_F and Pi_F move instances S to T, Delta_F moves T back to S. The derived algebra FQL is closed under composition and equivalent to SPCU plus key generation. This is the strongest "sound" evidence: the categorical language is exactly as expressive as a known relational fragment, so it is not a vacuous re-description. It stays within conjunctive/union queries.

## Claim E025

Angle: B2 category theory [B2-03]
Date: 2026-12-16
Status: mixed  (relative to: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory.")
Confidence: medium
Source:
- Label: search extract of Spivak & Wisnesky Figure 2 and Spivak 1009.1166 (Example 2.2.5)
- URL: https://arxiv.org/pdf/1212.5303v6 ; https://arxiv.org/pdf/1009.1166
- Type: paper
Notes:
- Quote (from the extract): after Sigma_F, N holds rows like "a | Alice | $100 | null1" and "d null4 | null5 | 20" (labeled nulls for missing columns). Also: "each data migration functor is a kind of tool for schema evolution."
- For T3: a task joining a project is a schema morphism from the old task schema into one with the project's extra fields. Sigma_F pushes forward the existing instance, new fields get labeled nulls. So yes, T3 is a Sigma-shaped operation at schema level.
- Caveat 1: this is a whole-instance migration. T3 in DNA is per-task, at run time, in a store where tasks of different projects coexist with different field sets. The functor model fits "one schema per instance". A per-entry schema would need a family of schemas over the entries (a fibration/indexed structure); I found no source in this angle that works that out for databases.
- Caveat 2: Pi vs Sigma choice (join-like vs union-like) matters and is not obvious to an implementer.
- The extract was produced by a search tool, not read from the PDF; the figure text is secondary.

## Claim E026

Angle: B2 category theory [B2-04]
Date: 2026-12-16
Status: contradicts  (relative to: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory.")
Confidence: high
Source:
- Label: CQL home page
- URL: https://categoricaldata.net/
- Type: official docs (project's own claim; weak as evidence of adoption, strong as evidence of scope)
Notes:
- Quote: "CQL is not a database management system: it neither stores nor updates data."
- Quote: "Open-source CQL is production-ready for single-node in-memory data processing workloads"
- Quote: "a canonical functional programming language and IDE whose scalability is similar to that of SQL and chase engines."
- The flagship tool of the approach is explicitly not a store. It does batch transformation of immutable inputs to outputs. This undercuts "usable foundation for a store" (as opposed to a migration/integration layer). It also fits a pure model: CQL is pure because it never updates.
- Reread at source on 2026-12-16 by the main session: the CQL home page has "not a database management system", "neither stores nor updates data" and "single-node".

## Claim E027

Angle: B2 category theory [B2-05]
Date: 2026-12-16
Status: mixed  (relative to: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory.")
Confidence: medium
Source:
- Label: Conexus, Financial Reporting Data Warehousing with CQL (2019)
- URL: https://conexus.com/financial-reporting-data-warehousing-with-cql
- Type: blog / white paper
Notes:
- Quote: CQL allows "the early identification of and solution to many common data warehousing problems"
- Page uses "a simplified financial reporting example"; no data volumes, no customer, no metrics, no stated limitations (fetch tool's reading). This is the main "industrial case study" listed for finance. Context only; weak evidence.

## Claim E028

Angle: B2 category theory [B2-06]
Date: 2026-12-16
Status: mixed  (relative to: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory.")
Confidence: medium
Source:
- Label: Conexus AI home page (fetched 2026-12-16; page dated July 2026)
- URL: https://conexus.com
- Type: official docs / marketing
Notes:
- Fetch tool summary: Conexus now calls itself "a formal-verification company for enterprise data and documents"; products include Project Integrity, Migration Assurance, Query Intelligence, Litigation Intelligence; "No customers are named" except an unnamed "Fortune 50 financial institution"; CQL is not mentioned anywhere on the page; funding not mentioned.
- Post-mid-2026 page, verify. So the company is active but has pivoted its public positioning towards verification/AI; CQL is not front and centre. The company claim "one mapping per source" ("Eleven sources, eleven mappings. Not 110.") is the integration-by-pushout idea marketed. No independent confirmation.

## Claim E029

Angle: B2 category theory [B2-07]
Date: 2026-12-16
Status: mixed  (relative to: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory.")
Confidence: medium
Source:
- Label: CategoricalData/CQL GitHub repository
- URL: https://github.com/CategoricalData/CQL
- Type: code
Notes:
- Fetch tool summary: 382 commits, 59 open issues, 366 stars, 34 forks, Java/Gradle; copyright Conexus AI, Inc.; license BSD-3 but "for non-commercial use and exploratory/evaluative commercial use; contact us for other licenses." Last commit date could not be read. README lists related projects: archived FQL, CatColab, AlgebraicJulia, a Haskell CQL port; has an AI-contribution policy.
- So CQL is maintained in some form, small community, and its licence is not open source for production commercial use. The earlier FQL tool is archived. Licence wording is the fetch tool's paraphrase plus one quote; verify against the LICENSE file.

## Claim E030

Angle: B2 category theory [B2-08]
Date: 2026-12-16
Status: mixed  (relative to: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory.")
Confidence: high
Source:
- Label: Spivak & Kent, Ologs (PLoS ONE 2012)
- URL: https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0024274
- Type: paper
Notes:
- Quote: "The objects represent types of things"; arrows "represent functional relationships"; "Note that in type theory, what we here call aspects are called functions."
- Quote: "There are many relationships that are not functional, and these cannot be considered aspects."
- Quote: "arrows in a semantic network need not indicate functions; they can be relations."
- Quote: each element "must have precisely one arrow emanating from it."
- In an olog, arrows are not objects. A non-functional relation is drawn as its own box: a subset of a product, with arrows to the participants (person/paper/journal example: the relation box "represents a proper subset of" the full product). That is reification of relations as objects and is a close match to DNA's relation-as-datum for relations with their own identity. It does not give the other direction: an arrow cannot be a datum while staying an arrow. Only the first 100,000 characters of the page were read.
- Ologs insist on single-valued arrows, so "a task has many labels" must become a box, not a field. This is a design discipline DNA would have to adopt or not.

## Claim E031

Angle: B2 category theory [B2-09]
Date: 2026-12-16
Status: context  (relative to: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory.")
Confidence: medium
Source:
- Label: Spivak & Kent (above) and Schultz, Spivak, Vasilakopoulou, Wisnesky, Algebraic Databases
- URL: https://arxiv.org/pdf/1602.03501 ; https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0024274
- Type: paper
Notes:
- Categorically, an n-ary relation is a span (or n-fold wide span) A <- R -> B with R an object, i.e. a reified datum with identity; cospans/pushouts appear for gluing and integration. In the categorical database model a many-to-many relation is exactly a table with foreign keys, which is a node with outgoing edges. This is established standard category theory; the olog quote in B2-08 shows Spivak uses the same move. I did not find a source arguing for "relations of relations" (higher arrows, 2-categories) in databases; the olog text keeps arrows and objects separate. Wide-span claim is my own categorical gloss, not a read quote.

## Claim E032

Angle: B2 category theory [B2-10]
Date: 2026-12-16
Status: mixed  (relative to: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory.")
Confidence: medium
Source:
- Label: Johnson, Rosebrugh, Wood, Lenses, fibrations and universal translations (Math. Struct. Comp. Sci. 2012) and related; search extracts
- URL: https://mta.ca/~rrosebru/articles/lfut.pdf ; https://researchers.mq.edu.au/en/publications/algebras-and-update-strategies/
- Type: paper
Notes:
- Quote: they "show that these two theories of database view updatability are linked by the notion of 'lens' which is an algebra for a monad."
- Quote: "constant complement view updating strategy also corresponds to a lens for a categorical database model."
- Quote: "universal view updating is more general than constant complement updating."
- Relevance to DNA: views composed on read, and edit-through-view, is the view-update problem. Category theory gives a clean statement and conditions (lens laws, put-put, fibrations) under which edit-through-view is well defined. It also shows the problem has no general solution without extra structure (constant complement or universality). I could only read search extracts, not the papers; no implementation was found.

## Claim E033

Angle: B2 category theory [B2-11]
Date: 2026-12-16
Status: mixed  (relative to: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory.")
Confidence: medium
Source:
- Label: Diskin, Xiong, Czarnecki delta lenses; Boomerang / Augeas
- URL: https://link.springer.com/chapter/10.1007/978-3-642-24485-8_22 ; https://www.seas.upenn.edu/~harmony/ ; https://www.cs.cornell.edu/~jnfoster/papers/jnfoster-dissertation.pdf
- Type: paper / maintainer write-up
Notes:
- Quote (Diskin et al., abstract): "A bidirectional transformation (BX) keeps a pair of interrelated models synchronized."
- Quote (via search extract of Foster's dissertation): "Our design for Boomerang has recently been adopted in industry" (Augeas, Red Hat); Augeas lenses exist for "nearly all of the standard configuration file formats usually found in a Linux system." Boomerang last stable release 0.2, September 2009.
- Delta lenses propagate edits (deltas) rather than states, which is the closest match to DNA's edit stream and "edits happen everywhere continuously". The search found no practical use of delta lenses for database view updates; applications were model-driven engineering and a machine-learning paper. Augeas is a genuine tool, but on text/trees, not stores. The dissertation PDF could not be read as text, so the Foster quote is from a search summary.

## Claim E034

Angle: B2 category theory [B2-12]
Date: 2026-12-16
Status: mixed  (relative to: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory.")
Confidence: medium
Source:
- Label: Categorical Approach to Semantic Interoperability across Building Lifecycle (arXiv 2601.16663)
- URL: https://arxiv.org/html/2601.16663
- Type: paper (post-mid-2026? posted January 2026; verify)
Notes:
- Quote: "proof-of-concept examples address only IFC-BRICK-REC integration"; "empirical validation on realistic building models is needed."
- Quote: "theory extension specification currently requires knowledge beyond typical building science education"; "performance benchmarking against current SPARQL implementations remains future work."
- In CQL code: sigma pushes sources into a combined schema, delta pulls chased result back to each source. Most recent independent-ish use of CQL I found: five rooms, simplified schemas, hand-written instances, no benchmarks, first-order-logic knowledge required. Evidence of usability limits and of the "still proof of concept in 2026" state. Only 100,000 characters of the page were read.

## Claim E035

Angle: B2 category theory [B2-13]
Date: 2026-12-16
Status: context  (relative to: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory.")
Confidence: low
Source:
- Label: Spivak, Functorial Data Migration abstract; CQL home page
- URL: https://arxiv.org/abs/1009.1166 ; https://categoricaldata.net/
- Type: paper / official docs
Notes:
- Quote: the paper "links databases to functional programming through a functor from the schema to the language's category of types" (fetch tool paraphrase).
- Quote: CQL "perfect provenance: every row in the output of an CQL program contains a lineage" (via search extract).
- Purity in this literature is definitional: an instance is a value (a functor), migration is a pure function between instance categories, provenance falls out because outputs are computed from inputs. Nothing in what I read treats updates, effects or monads for state in the database sense (the monad appears only in the lens papers, B2-10). Monads-for-effects is standard functional-programming theory (Moggi) but I did not read a source applying it to a database in this angle; mark as not covered.

## Claim E036

Angle: B2 category theory [B2-14]
Date: 2026-12-16
Status: mixed  (relative to: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory.")
Confidence: medium
Source:
- Label: Hacker News thread "Applied Category Theory (2019) [video]"
- URL: https://news.ycombinator.com/item?id=23048149
- Type: blog (comments)
Notes:
- Skeptic: "never seen anyone actually use any of this stuff to make a deliverable piece of software that is notably better than what developers can readily produce using traditional procedural languages."
- Reply from a person who says they are on the CQL team: "We're using applied category theory quite heavily in the design and implementation of the categorical query language CQL"; category theory gave "algorithms that are missing from SQL (such as for left Kan extensions)" and compile-time checking of queries against integrity constraints.
- Another comment (item 16676614): the Haskell Postgres library Opaleye was inspired by Spivak's work.
- Practitioner voice is thin: one skeptic, one team member, one inspired-library author. The honest reading: category theory contributed algorithms and checking inside CQL and ideas to other libraries; no widely used store rests on it. Comments via search extract, unverified in context.

## Claim E037

Angle: B2 category theory [B2-15]
Date: 2026-12-16
Status: mixed  (relative to: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory.")
Confidence: medium
Source:
- Label: Catlab/acsets paper and CatColab announcement
- URL: https://arxiv.org/pdf/2106.04703 ; https://topos.institute/blog/2024-10-02-introducing-catcolab/
- Type: paper / maintainer write-up
Notes:
- From search extracts: acsets are "an efficient in-memory implementation of categorical databases" and "a joint generalization of graphs and data frames"; 2022 slides claim Catlab.Graphs has performance comparable with LightGraphs.jl; CatColab announced as "the first pre-alpha release of our new software CatColab 0.1: Hummingbird" (October 2024), with instances still the planned next step; Catlab docs say more work is needed before dynamic acsets replace static acsets.
- This is the other working line: in-memory categorical data structures for scientific computing (Petri nets, stock-flow), not a persistent multi-user store. Status after 2024 not verified.

## Claim E038

Angle: B3 algebra of merging [B3-01]
Date: 2026-12-16
Status: supports  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: medium
Source:
- Label: Shapiro et al., "Conflict-free Replicated Data Types" (SSS 2011), as summarised by a search result; PDF text unreadable
- URL: https://asc.di.fct.unl.pt/~nmp/pubs/sss-2011.pdf
- Type: paper
Notes:
- Quote (search-result summary, not the PDF): "State-based (CvRDT): the successive states of an object should form a monotonic semilattice, with merge computing a least upper bound. Theorem 1 says that assuming eventual delivery and termination, any state-based object that satisfies the monotonic semilattice property is SEC."
- Quote (same summary): "Op-based (CmRDT): concurrent operations should commute."
- I could not read the PDF (compressed streams). The text above is from a web search summary, so confidence is medium. The theorem needs eventual delivery, so "no coordination" means no ordering or locking, not no delivery guarantee.

## Claim E039

Angle: B3 algebra of merging [B3-02]
Date: 2026-12-16
Status: supports  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: high
Source:
- Label: Almeida, Shoker, Baquero, "Efficient State-based CRDTs by Delta-Mutation"
- URL: https://arxiv.org/html/1410.2803
- Type: paper
Notes:
- Quote: "The main weakness of state-based CRDTs is the cost of dissemination of updates, as the full state is sent."
- Quote: "a delta is just a state, that can be joined possibly several times without requiring exactly-once delivery"
- Delta CRDTs keep the lattice property, so a delta is itself a small state. This fits "everything is a datum": a delta is a datum you can join. The idempotence is what removes the delivery-ordering requirement that op-based CRDTs have.

## Claim E040

Angle: B3 algebra of merging [B3-03]
Date: 2026-12-16
Status: supports  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: medium
Source:
- Label: Kleppmann & Beresford, "A Conflict-Free Replicated JSON Datatype"
- URL: https://arxiv.org/abs/1608.03960
- Type: paper
Notes:
- Quote: "It supports arbitrarily nested list and map types, which can be modified by insertion, deletion and assignment."
- Quote: "automatically resolves concurrent modifications such that no updates are lost"
- Only the abstract was read. A CRDT exists for nested maps/lists with delete, so the per-field and structural cases are solvable; the abstract says nothing of the cost or of what "no updates are lost" means for a deleted-vs-updated field.

## Claim E041

Angle: B3 algebra of merging [B3-04]
Date: 2026-12-16
Status: context  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: high
Source:
- Label: Hellerstein & Alvaro, "Keeping CALM" (arXiv v1)
- URL: https://arxiv.org/html/1901.01930v1
- Type: paper
Notes:
- Quote: "A program has a consistent, coordination-free distributed implementation if and only if it is expressible in monotonic logic."
- Quote: "A program P is monotonic if for any input sets S,T where S⊆T, P(S)⊆P(T)."
- CALM is about programs (queries/outputs), not about stored facts. A grow-only set of immutable entries is monotonic; a question asked of it may not be.

## Claim E042

Angle: B3 algebra of merging [B3-05]
Date: 2026-12-16
Status: supports  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: high
Source:
- Label: Hellerstein & Alvaro, "Keeping CALM"
- URL: https://arxiv.org/html/1901.01930v1
- Type: paper
Notes:
- Quote: "deletes are not monotonic and seem to cause consistency trouble"
- Quote: "insertions are allowable, but in general updates and deletions are not"
- Quote: "Therefore they cannot proceed until they know all information has arrived, requiring them to coordinate."
- Quote: "Garbage is identified by the non-existence of a path." and "previous “answers” may need to be retracted!"
- This is the "the algebra tells which operations need coordination" half of the claim, and it does hold: negation, set difference, universal quantifiers, and garbage collection are the named non-monotonic cases. The fetch tool reported that aggregation is not named as an example in the text, so my "counts" point rests on the general definition (a count can shrink or change an earlier answer when S grows), not on a quote.
- Reread at source on 2026-12-16 by the main session: the arXiv HTML has "deletes are not monotonic and seem to cause consistency trouble: if instructions to add item I and delete item I arrive in different orders at different machines, the machines may disagree", and "insertions are allowable".

## Claim E043

Angle: B3 algebra of merging [B3-06]
Date: 2026-12-16
Status: supports  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: medium
Source:
- Label: Hellerstein & Alvaro, "Keeping CALM" (CACM 2020, via search summary)
- URL: https://cacm.acm.org/research/keeping-calm/
- Type: paper
Notes:
- Quote (search summary): "A problem has a consistent, coordination-free distributed implementation if and only if it is monotonic."
- The same summary notes CALM "is not a constructive result": it says when coordination can be avoided, not how to write the program. The CACM page itself returned 403; the quote is from a search-result summary.
- Implication for DNA: "all members of X" and "count of members" are non-monotonic reads, so a view that shows them as final needs a coordination point (or must be labelled "as of seq N"). Deletion likewise.

## Claim E044

Angle: B3 algebra of merging [B3-07]
Date: 2026-12-16
Status: contradicts  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: medium
Source:
- Label: Figma, "How Figma's multiplayer technology works"
- URL: https://www.figma.com/blog/how-figmas-multiplayer-technology-works/
- Type: maintainer write-up
Notes:
- Quote: "Figma isn't using true CRDTs though."
- Quote: "CRDTs are designed for decentralized systems where there is no single central authority"
- Quote: "we don't need a timestamp because the server can define the order of events."
- Quote: "Removing an object deletes all data about it from the server including all of its properties."
- A production store chose a server-ordered per-property LWW map rather than a true CRDT, because a central authority is available. This supports the claim that order owners (as in cynapse's per-channel seq) are a legitimate alternative to a lattice. Note it is the split the owner rejected, so it is evidence about trade-offs, not a proposal. Notably, deletion there removes data, i.e. it is not a monotonic store.

## Claim E045

Angle: B3 algebra of merging [B3-08]
Date: 2026-12-16
Status: contradicts  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: medium
Source:
- Label: Kevin Jahns, "Are CRDTs suitable for shared editing?"
- URL: https://blog.kevinjahns.de/are-crdts-suitable-for-shared-editing
- Type: maintainer write-up
Notes:
- Quote: "Deleting an `Item` only marks it as deleted. I.e `item.deleted = true`."
- Quote: "The `Item` doesn't need to retain the content for doing conflict resolution."
- Quote: "Yjs doesn't perform a garbage collection scheme that would result in convergence issues."
- Shows that the order structure (the identity and position of each item) must be retained forever for merge to stay correct, while the content can be dropped. Identity and body separate; merge needs the first, not the second. That is directly relevant to T4 and to ADR-0014's tombstone shape (id, seq, author, parent stay; body goes).

## Claim E046

Angle: B3 algebra of merging [B3-09]
Date: 2026-12-16
Status: mixed  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: high
Source:
- Label: Joseph Gentle, "CRDTs go brrr"
- URL: https://josephg.com/blog/crdts-go-brrr/
- Type: benchmark
Notes:
- Quote: "The editing trace has 260 000 edits, and the final document size is about 100 000 characters."
- Quote: "automerge takes a little under 5 minutes to process this trace" and "automerge is using 880 MB of RAM. Whoa! That's 10kb of ram per key press."
- Quote: "using spans reduces the number of array entries by 14x. (180k entries down to 12k)."
- Quote: "we can process all 260k edits in this editing trace in just 56 milliseconds"
- Table from the post: Automerge 291 s / 880 MB; reference-crdts 31 s / 28 MB; Yjs 0.97 s / 3.3 MB; diamond native 0.056 s / 1.1 MB.
- The same keystroke-rate workload (T1) differs by 5,000x depending on implementation. The gain comes mostly from collapsing runs of consecutive keystrokes into one span, i.e. from not treating each keystroke as its own entry. Caveat: the post reports no on-disk size, and the trace is one author typing one paper (the "B4" trace), which is favourable to run-length merging.
- Reread at source on 2026-12-16 by the main session: the post has "260 000" edits, "880 MB", "14x" and "56 milliseconds".

## Claim E047

Angle: B3 algebra of merging [B3-10]
Date: 2026-12-16
Status: mixed  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: high
Source:
- Label: Automerge 2.0 announcement
- URL: https://automerge.org/blog/automerge-2/
- Type: maintainer write-up
Notes:
- Quote: "encoding a full history for the document with only 30% overhead. That's less than one additional byte per character!"
- Quote: "The naive JSON encoding often used circa Automerge 0.14 could exceed 1,300 bytes per character."
- Quote: "our goal is to retain the full history of any document and allow an author to reconstruct any point in time on demand."
- Table: Automerge 2.0 129,062 bytes vs plain text 107,121 bytes vs Automerge 0.14 146,406,415 bytes. Load of about 260k ops: 593 ms (2.0.1).
- Full per-keystroke history can be stored at 30% overhead with a columnar, compressed encoding. The cost is in the format (columns and run-length), not in the data model. Note the stated goal of full history retention, which collides with T4. Vendor announcement, so treat the figures as a vendor benchmark on the one trace.
- Reread at source on 2026-12-16 by the main session: the announcement has "30% overhead", "1,300 bytes" and the full-history goal.

## Claim E048

Angle: B3 algebra of merging [B3-11]
Date: 2026-12-16
Status: mixed  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: high
Source:
- Label: Kevin Jahns, "Are CRDTs suitable for shared editing?"
- URL: https://blog.kevinjahns.de/are-crdts-suitable-for-shared-editing
- Type: benchmark
Notes:
- Quote: "The editing trace consists of 182,315 single-character insertions and 77,463 single-character deletions."
- Quote: "The encoded document has a size of roughly 160 kB." (B4 trace, `docSize: 159,927 bytes`)
- Quote: "In Yjs, the complete document structure consists of only 11k `Item` objects." (5,172 of the items are deleted and carry no content)
- B4 x100: `docSize` 15,989,245 bytes and `parseTime` 1952 ms.
- Yjs: about 160 kB for a roughly 100 kB final document, and about 20 ms parse. Size grows linearly with edit count, not with live content (the x100 case). Self-reported by the Yjs author; no independent replication read.

## Claim E049

Angle: B3 algebra of merging [B3-12]
Date: 2026-12-16
Status: mixed  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: medium
Source:
- Label: Gentle & Kleppmann, "Collaborative Text Editing with Eg-walker" (EuroSys 2025), abstract page
- URL: https://arxiv.org/abs/2409.14252
- Type: paper
Notes:
- Quote (fetch-tool paraphrase of abstract, not a verbatim copy): CRDTs are "slow to load and consume a lot of memory"; eg-walker "consumes an order of magnitude less memory in the steady state" and "loading a document from disk is orders of magnitude faster."
- The best current design stores an append-only log of immutable events (the operation history) and builds the CRDT-style structure only temporarily while merging. That is evidence FOR keeping immutable entries as the source of truth, and AGAINST keeping a live CRDT structure with tombstones as the resident state. Only the abstract page was read; the page did not state anything about deleted content retention or on-disk size.

## Claim E050

Angle: B3 algebra of merging [B3-13]
Date: 2026-12-16
Status: supports  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: high
Source:
- Label: Automerge docs, Conflicts
- URL: https://automerge.org/docs/reference/documents/conflicts/
- Type: official docs
Notes:
- Quote: "Automerge picks one of the concurrently written values as the “winner”" and "it ensures that this winner is the same on all nodes".
- Quote: "the other values are not lost. They are merely relegated to a conflicts object."
- Quote: "“last writer wins” here is based on the internal ID of the operation, not a wall clock time"
- Answers T2: per-field LWW (a multi-value register with a deterministic pick) converges without coordination, and can keep the losing values. The loss is a policy choice made by the algebra, not a failure. The page does not cover delete-vs-update of one key.

## Claim E051

Angle: B3 algebra of merging [B3-14]
Date: 2026-12-16
Status: contradicts  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: medium
Source:
- Label: Figma blog; Automerge conflicts docs (same two sources as B3-07, B3-13)
- URL: https://www.figma.com/blog/how-figmas-multiplayer-technology-works/
- Type: maintainer write-up
Notes:
- Quote: "the document will just end up with the last value that was sent to the server." and "the end result will be either AB or BC but never ABC."
- The Figma "never ABC" remark shows why the merge unit matters: LWW on a whole text property keeps one writer's edit and drops the other's, while a sequence CRDT keeps both. The same stored facts give different convergent results depending on the merge function. So immutability of entries does not decide the outcome; the chosen algebra (per-field LWW vs sequence merge) does. This is the main evidence against "immutable datum is sufficient".

## Claim E052

Angle: B3 algebra of merging [B3-15]
Date: 2026-12-16
Status: mixed  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: medium
Source:
- Label: Ink & Switch, Cambria
- URL: https://www.inkandswitch.com/cambria/
- Type: maintainer write-up
Notes:
- Quote: "Automerge has different logic for handling concurrent edits on a scalar value and an array." and "But what happens if the concurrent edits are applied to an array in one schema, and a scalar value in another?"
- Quote: "they struggled to handle tricky situations like a write happening concurrently with a new schema being registered"
- Quote: "we do not pretend to have delivered a fully formed, production-quality solution"
- T3: adding a field is a monotonic insert and needs no coordination. Changing a field's shape or meaning is not, and no production-quality answer exists in this source. Cambria translates patches by the writer's saved schema, which is a way to make schema a datum on each write. A second-hand source (HLD Handbook, via search summary) reports an old client replaying edits can bring back a renamed field as "zombie data". The Cambria paper's section on CRDT semantics across lenses was not read.
- Reread at source on 2026-12-16 by the main session: the essay says write-time translation "struggled to handle tricky situations like a write happening concurrently with a new schema being registered in the document", so they switched to "a log of raw writes"; it disclaims a "production-quality" solution.

## Claim E053

Angle: B3 algebra of merging [B3-16]
Date: 2026-12-16
Status: contradicts  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: medium
Source:
- Label: Offline Protocol, "How do you delete data in a local-first app?"
- URL: https://www.offlineprotocol.com/learning/local-first/how-do-you-delete-data-in-a-local-first-app
- Type: blog
Notes:
- Quote: "CRDTs tend to become inefficient over time as tombstones accumulate."
- Quote: "the set of replicas must be known and all of them reachable."
- Quote: "So 'removed from the document' and 'gone from the bytes on disk' are not the same thing."
- Quote: "Devices that are offline, or belong to other people, may never apply the deletion."
- Secondary blog from a vendor in this space, not a primary source. It states the standard position: truly purging history needs agreement on the replica set, which is coordination. Consistent with CALM (B3-05).

## Claim E054

Angle: B3 algebra of merging [B3-17]
Date: 2026-12-16
Status: contradicts  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: medium
Source:
- Label: Yjs README (via search summary) and Kevin Jahns's blog
- URL: https://github.com/yjs/yjs
- Type: official docs
Notes:
- Quote (README, via search summary): "We can't garbage collect deleted structs (tombstones) while ensuring a unique order of the structs."
- Quote (README, via search summary): "When a struct that contains content (e.g. ItemString) is deleted, the struct will be replaced with an ItemDeleted that does not contain content anymore."
- Quote (README, via search summary): `doc.gc = false` lets you "restore old content".
- Yjs can erase content (bytes of the secret) at the cost of leaving a deletion marker with length and position. That is the closest fit to ADR-0014's tombstone. But the erasure happens per replica when it applies the delete; a replica that already has the content and never applies the delete keeps it. The README was read via a search summary, not fetched directly. A DEV.to benchmark (Dec 2026, post-mid-2026, verify) is reported to show gc off keeping 933 KB where gc on keeps 30 bytes; I did not open it.
- Reread at source on 2026-12-16 by the main session: fetched the README directly (raw GitHub). It says "We can't garbage collect deleted structs (tombstones) while ensuring a unique order of the structs", that a deleted struct with content is replaced by an `ItemDeleted` that "does not contain content anymore", and that `doc.gc = false` lets you "restore old content". The three quotes are confirmed; the DEV.to benchmark was not opened.

## Claim E055

Angle: B3 algebra of merging [B3-18]
Date: 2026-12-16
Status: contradicts  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: medium
Source:
- Label: Loro shallow snapshot behaviour (search summary of Loro docs and PR #1090)
- URL: https://github.com/loro-dev/loro/pull/1090
- Type: issue thread
Notes:
- Quote (search summary of Loro docs): shallow snapshots "preserve the current state but completely eliminate all history before a specified point, similar to Git's shallow clone functionality" and "your application must distribute the sanitized document to all peers."
- Quote (PR #1090, via search summary, Sep 2026, post-mid-2026, verify): shallow snapshots "cannot preserve arbitrary offline forks that diverged before the root."
- History trimming is a global, out-of-band operation. A peer older than the cut point cannot merge. This is the explicit price of erasing history in a lattice store. I could not open loro.dev directly (403) or the PR, so these come from a search summary.

## Claim E056

Angle: B3 algebra of merging [B3-19]
Date: 2026-12-16
Status: contradicts  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: low
Source:
- Label: Hacker News threads (via search summary): "Automerge 2.0" and item 35887830
- URL: https://news.ycombinator.com/item?id=35887830
- Type: issue thread
Notes:
- Quote (search summary of HN, May 2023): "I want users to be able to permanently delete inserted text. If I accidentally paste an AWS key into a document, I don't want that key in the document history forever."
- Suggested answers in that thread were to "regenerate the whole history with that string redacted" or to replace deleted characters with a null insert. A Swift Forums reply says "reset" the history by copying current state into a new Automerge document, which "wipes out the ability for any earlier copy to seamlessly merge".
- This is T4 verbatim, and the thread shows no standard answer. Low confidence because these are forum comments seen only via search summaries; the Automerge GitHub issues were not searched, so I cannot say whether Automerge has added a redaction feature.

## Claim E057

Angle: B3 algebra of merging [B3-20]
Date: 2026-12-16
Status: context  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: medium
Source:
- Label: Mimram & Di Giusto, "A Categorical Theory of Patches"
- URL: https://arxiv.org/abs/1311.3903
- Type: paper
Notes:
- Quote (abstract page, via fetch tool): merging "two coinitial patches is defined by pushout." Because two patches can be incompatible, "such a pushout does not necessarily exist in the category."
- Quote (same): the answer comes from "the free completion of the category of files under finite colimits", whose objects are "finite sets labeled by lines equipped with a transitive relation" and whose morphisms are "partial functions respecting labeling and relations".
- Merge as pushout is total only after you enlarge the value type so a conflicted file is a legal value. That is the categorical form of "conflicts as first-class data", and it is the same move CRDT multi-value registers make (B3-13). The cost is that every reader must handle a value that is a partial order, not a single string.

## Claim E058

Angle: B3 algebra of merging [B3-21]
Date: 2026-12-16
Status: mixed  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: medium
Source:
- Label: Pijul FAQ
- URL: https://pijul.org/faq
- Type: official docs
Notes:
- Quote: "Pijul works in time logarithmic in the size of history for all non-conflicting patches"
- Quote: "and never exceeds linear time in conflicting cases."
- Quote: "The only caveat is that Pijul does not yet have an equivalent of `darcs replace`."
- Vendor-side performance claims with no benchmark given on that page. The page makes no claim on maturity or production use and does not mention unrecord. I did not find independent evidence of Pijul at scale (see Thin evidence).

## Claim E059

Angle: B3 algebra of merging [B3-22]
Date: 2026-12-16
Status: mixed  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: low
Source:
- Label: HN comment by Pijul's author (via search summary), and Wikipedia on Darcs
- URL: https://news.ycombinator.com/item?id=22021743
- Type: issue thread
Notes:
- Quote (search summary): the Darcs patch application algorithm "runs in O(2^n) time in the worst case, where n is the number of patches since the repository began" and, asked about current Darcs, "Conflict fights are still exponential, and happen sometimes."
- Quote (search summary of Wikipedia): Darcs 2.0 "aimed at minimizing exponential merge conflicts" and the problem "still wasn't fully solved".
- Darcs's commuting-patch algebra was too expensive on conflicts in practice. The claim comes from a competitor's author and the thread was read only through a search summary, so confidence is low. A related claim in the search results, "Conflicting changes always commute in Pijul and never commute in Darcs," is from the same secondary context.

## Claim E060

Angle: B3 algebra of merging [B3-23]
Date: 2026-12-16
Status: mixed  (relative to: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination.")
Confidence: medium
Source:
- Label: Jujutsu docs, conflicts
- URL: http://docs.jj-vcs.dev/latest/technical/conflicts/
- Type: official docs
Notes:
- Quote: "it is recorded as an ordered list of tree objects linked from the commit (instead of the usual single tree per commit)."
- Quote: "If the commit has trees A, B, C, D, and E it means that the contents should be calculated as A+(C-B)+(E-D)."
- Quote: "The automatic conflict resolution we do is lossy in terms of conflict algebra."
- Quote: "moving a commit onto one that already contains the same changes (or some of them) and then moving it back "will lose changes" (see bug #6369)."
- Jujutsu stores conflicts as first-class values with an add/remove algebra over immutable trees, and it admits the algebra is not exact in practice (it chooses a lossy same-change rule for usability). The page makes no claim of commutativity or associativity of merge. It is the nearest production example of the DNA model (immutable objects + operation log), but is built for a single user's repository, not for continuous multi-writer keystroke-rate edits.

## Claim E061

Angle: B4 purity against practice [B4-01]
Date: 2026-12-16
Status: supports  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: high
Source:
- Label: Figma, Making multiplayer more reliable (journal)
- URL: https://www.figma.com/blog/making-multiplayer-more-reliable/
- Type: maintainer write-up
Notes:
- Quote: "multiplayer periodically writes the state of the file to storage every 30 to 60 seconds" (before the journal); "clients send updates every 33ms (30 FPS)"; "the journal handles >2.2B received changes per day, persists 95% of changes within ~600ms"; "The entries in the journal are the _incremental_ changes that users are making to the file"; "Each change is assigned a _sequence number_".
- Figma persists coalesced incremental changes with a sequence number, plus periodic checkpoints. Journal entries span ranges ("start_sequence_number and end_sequence_number"), so they are batches, not one-per-event. 2.2B changes/day shows continuous editing is affordable at scale when batched and applied to current state.
- Caveat: this is a journal of changes plus checkpoints for recovery, not a store of immutable versions that users can read back.
- Reread at source on 2026-12-16 by the main session: the post has "33ms", "2.2B", "600ms" and "sequence number".

## Claim E062

Angle: B4 purity against practice [B4-02]
Date: 2026-12-16
Status: mixed  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: high
Source:
- Label: Figma, How Figma's multiplayer technology works
- URL: https://www.figma.com/blog/how-figmas-multiplayer-technology-works/
- Type: maintainer write-up
Notes:
- Quote: "Figma's multiplayer servers keep track of the latest value that any client has sent for a given property on a given object."; "Figma doesn't store any properties of deleted objects on the server."; "That data is instead stored in the undo buffer of the client that performed the delete."; "This helps keep long-lived documents from continuing to grow in size as they are edited."
- Figma chose a mutable current-state model (a map of object to property to value), and explicitly drops history to stop growth. This is evidence AGAINST keeping every version in the hot store: the builders who needed continuous edits chose not to. The owner has rejected the Figma-style split, so the point is only the cost signal.
- Page fetched through a summarizer; quotes are as returned.
- Reread at source on 2026-12-16 by the main session: the post has "latest value", "doesn't store any properties of deleted objects", the client's "undo buffer", and "grow in size".

## Claim E063

Angle: B4 purity against practice [B4-03]
Date: 2026-12-16
Status: mixed  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: high
Source:
- Label: Notion Help Center, version history
- URL: https://www.notion.com/help/duplicate-delete-and-restore-content
- Type: official docs
Notes:
- Quote: "A new version of a particular page will be recorded every 10 minutes as you actively edit it."; "Two minutes after you've made your last edit on a page, we will record another version."; "7 days if you're on a Free Plan"; "30 days if you're on a Plus Plan"; "90 days if you're on a Business Plan"; "Any number of days if you're on an Enterprise Plan."
- The user-visible version granularity is minutes, and retention is a priced limit. Coalesce plus expire is the practice.
- Reread at source on 2026-12-16 by the main session: the help page says "a new version of a particular page will be recorded every 10 minutes you actively edit it. Two minutes after you've made the last edit on a page, we will record another version."

## Claim E064

Angle: B4 purity against practice [B4-04]
Date: 2026-12-16
Status: context  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: medium
Source:
- Label: Notion, The data model behind Notion's flexibility
- URL: https://www.notion.com/blog/data-model-behind-notion
- Type: maintainer write-up
Notes:
- Quote: "operations are batched into transactions that are committed (or rejected) by the server as a group."; "Usually, TransactionQueue sits empty, so the transaction to create the block is sent to Notion's server right away"; "we schedule version history snapshots and indexing block text for Quick Find." (history is background work after commit).
- Notion's live model is mutable block records updated by transactions; history is a separate snapshot job. The post does NOT say whether each keystroke is its own transaction; I could not find a primary source on typing granularity. Do not claim per-keystroke or per-save.

## Claim E065

Angle: B4 purity against practice [B4-05]
Date: 2026-12-16
Status: mixed  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: medium
Source:
- Label: Notion, Building and scaling Notion's data lake
- URL: https://www.notion.com/blog/building-and-scaling-notions-data-lake
- Type: maintainer write-up
Notes:
- Quote: "90% of Notion upserts are updates."; "more than two hundred billion blocks—a data volume of hundreds of terabytes, even when compressed"; "All this block data has been doubling every 6 to 12 months"; "Iceberg and Delta Lake, on the other hand, weren't optimized for our update-heavy workload"; "minimize write amplification (i.e., the number of files updated per batched ingestion run)".
- Real work is update-dominated, not append-dominated. The Postgres source of truth is mutable rows; the lake replicates state. Storage engines built around immutable files (Iceberg, Delta) were a poor fit for update-heavy block data, and Notion paid for a different engine (Hudi copy-on-write). Write amplification from immutable files is the named cost. The post gives no per-day update count; I derived none.

## Claim E066

Angle: B4 purity against practice [B4-06]
Date: 2026-12-16
Status: mixed  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: medium
Source:
- Label: Google Docs Editors Help, version history
- URL: https://support.google.com/docs/answer/190843
- Type: official docs
Notes:
- Quote: "The revisions for your file may occasionally be merged."; "You can create a named version to track your version history and make sure your versions aren't merged."; "You can add up to 40 named versions per document."
- Merge is the compaction step and it is lossy by design. Named versions exempt a revision, capped at 40. Google gives no merge schedule or retention in the page text I received (the fetch may have been truncated). Claims that Docs records per-keystroke revisions come only from third-party blogs (duey.ai and similar) and I treat them as unverified.

## Claim E067

Angle: B4 purity against practice [B4-07]
Date: 2026-12-16
Status: supports  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: medium
Source:
- Label: Automerge 2.0 announcement
- URL: https://automerge.org/blog/automerge-2/
- Type: maintainer write-up
Notes:
- Quote: the binary format ends up "encoding a full history for the document with only 30% overhead" ("less than one additional byte per character!"); data is Kleppmann's recorded keystrokes for an academic paper, 129,062 bytes vs 107,121 bytes of plain text.
- Full keystroke history of one text field is small after columnar, run-length encoding. Earlier naive JSON encoding was far worse (about 55 bytes per op, from the automerge-perf columnar README as returned by search; not opened directly). The storage is cheap only if the format is a purpose-built text-op encoding, not one immutable entry per keystroke with an id, author, parent and timestamp.
- Evidence is one trace, one field type. Does not show cost for many small datoms with ids and relations.

## Claim E068

Angle: B4 purity against practice [B4-08]
Date: 2026-12-16
Status: supports  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: medium
Source:
- Label: Dolt, How Dolt stores table data (prolly trees)
- URL: https://www.dolthub.com/blog/2020-04-01-how-dolt-stores-table-data/
- Type: maintainer write-up
Notes:
- Quote: prolly trees approach "close to the optimal copy-on-write performance of just replacing the single leaf and the internal nodes" along the "spline from the leaf to the root"; "Dolt necessarily writes more blocks than even a copy-on-write B-tree implementation."; average block "currently 4KB"; sharing "should not depend on the sequence of edits which built either map."
- One-field edit (T2): about one chunk per tree level rewritten, rest shared. Cost: variable chunks, content-addressed pointers, lookups "never as fast as having a file offset". No exact chunk count given in the post.

## Claim E069

Angle: B4 purity against practice [B4-09]
Date: 2026-12-16
Status: supports  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: high
Source:
- Label: Clojure reference, data structures
- URL: https://clojure.org/reference/data_structures
- Type: official docs
Notes:
- Quote: "the Clojure collections support efficient creation of 'modified' versions, by utilizing structural sharing"; "Hash maps provide faster access (log32N hops)".
- The page states lookup bounds only, no update complexity. I did not open Bagwell's HAMT paper; the update cost of "log32 N" is from general knowledge, not from a source I read. Treat as uncited.

## Claim E070

Angle: B4 purity against practice [B4-10]
Date: 2026-12-16
Status: mixed  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: high
Source:
- Label: Pro Git, Packfiles
- URL: https://git-scm.com/book/en/v2/Git-Internals-Packfiles
- Type: official docs
Notes:
- Quote: "although you added only a single line to the end of a 400-line file, Git stored that new content as a completely new object"; "You have two nearly identical 22K objects on your disk (each compressed to approximately 7K)"; after gc "the new packfile is only 7K"; the newest version is stored whole and older as deltas "because you're most likely to need faster access to the most recent version".
- Immutable objects cost a full copy per edit until a background repack deduplicates by delta. Affordability depends on a compaction pass, and the delta direction (newest whole) is a read-path choice. Git's unit is a file, so a small edit to a large datum is costly until packed.

## Claim E071

Angle: B4 purity against practice [B4-11]
Date: 2026-12-16
Status: contradicts  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: high
Source:
- Label: Datomic docs, excision
- URL: https://docs.datomic.com/reference/excision.html
- Type: official docs
Notes:
- Quote: "Excision is the complete removal of a set of datoms matching a predicate."; "Excision is irrevocable."; "Excision puts a substantial burden on background indexing."; "Try to avoid excising more than a few thousand datoms at a time on a live system."; "Every excision creates a permanent record."; "Complete removal of :db/noHistory datoms is not guaranteed."; intended for "Removing data for privacy reasons".
- The flagship immutable database provides true erasure only as an out-of-model operation that rewrites the log and indexes asynchronously (T4). It is possible but costly and bounded. A pasted secret is a small excision, within the stated size.

## Claim E072

Angle: B4 purity against practice [B4-12]
Date: 2026-12-16
Status: contradicts  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: low
Source:
- Label: wal.sh, Forgetting and Attribution (third-party, dated 2026-09-04)
- URL: https://wal.sh/research/2026-forgetting-and-attribution/
- Type: blog
Notes:
- Quote: "Datomic Cloud ships no excision at all."; "the recommended path is encryption with key destruction, or keeping personal data outside Datomic entirely."
- Post-mid-2026, verify. The author says the forum thread is cited only in a tooltip, and reports no hands-on use. If true, the vendor's own cloud product left erasure to crypto-shredding. Do not lean on it before checking the Datomic forum.

## Claim E073

Angle: B4 purity against practice [B4-13]
Date: 2026-12-16
Status: contradicts  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: high
Source:
- Label: GitHub Docs, Removing sensitive data from a repository
- URL: https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/removing-sensitive-data-from-a-repository
- Type: official docs
Notes:
- Quote: "first revoke or rotate the secret."; old commits remain "Directly via their commit hashes in cached views on GitHub."; "If the commit that introduced the sensitive data exists in any forks, it will continue to be accessible there."; "You cannot remove sensitive data from other users' clones of your repository"; "Once you move on to the next step, the rewrite becomes irreversible."
- For T4: the production answer for a hash-linked immutable history is "treat it as leaked; rotate". True removal needs a history rewrite plus support action, and still misses forks and clones. Applies to any DNA entry that has been replicated or cached.
- Reread at source on 2026-12-16 by the main session: the GitHub page says "first revoke or rotate the secret. Once the secret has been revoked or rotated and can no longer be used for access, you generally don't need to rewrite the repository history", and that after a rewrite the data may remain "In any clones or forks", "Directly via their commit hashes in cached views on GitHub" and "Through any pull requests that reference them".

## Claim E074

Angle: B4 purity against practice [B4-14]
Date: 2026-12-16
Status: mixed  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: low
Source:
- Label: git-filter-repo README
- URL: https://github.com/newren/git-filter-repo
- Type: code
Notes:
- Quote: commit messages that cite older commits by sha1 "will now refer to commits that are no longer part of the history."; a design goal is "mapping from old to new hashes with refs/replace/ references."
- Content-addressed ids: rewriting one commit changes every descendant id, and references by hash dangle unless a mapping is kept. I did not find an explicit "all hashes change" sentence in the README as returned; the consequence is from the two quotes plus general knowledge of git. Nothing on sensitive-data guidance in this page.

## Claim E075

Angle: B4 purity against practice [B4-15]
Date: 2026-12-16
Status: mixed  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: medium
Source:
- Label: Confluent docs, Kafka log compaction
- URL: https://docs.confluent.io/kafka/design/log_compaction.html
- Type: official docs
Notes:
- Quote: "A message with a key and a null payload" "will be treated as a delete from the log."; "These null payload messages are also called tombstones."; "Compaction in Kafka does not guarantee there is only one record with the same key at any one time."; "The `max.compaction.lag.ms` deadline is not a hard guarantee"; "The active segment will not be compacted"; consumers lagging past `delete.retention.ms` can "miss delete markers".
- Tombstone-then-compact is an eventual, non-deterministic erase, and a lagging reader can miss the delete and keep stale data. For T4 the erasure is not a point in time. The Apache page itself returned only a redirect stub, so I used Confluent's copy of the design text.

## Claim E076

Angle: B4 purity against practice [B4-16]
Date: 2026-12-16
Status: mixed  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: medium
Source:
- Label: Verraes, Forgettable Payloads
- URL: https://verraes.net/2019/05/eventsourcing-patterns-forgettable-payloads/
- Type: blog
Notes:
- Quote: "Store the sensitive payload of an event in a separate store to control access and removal."; it "breaks the concept of an Event Store as the Single Source of Truth in an eventsourced system."; a person can still be identified through relationships: "The `Forgettable Payloads` pattern offers no solution here."
- A practitioner's answer to T4 is to keep immutable events free of secrets by keeping the body in a deletable store. That reintroduces a mutable store, and it is incompatible with "one pure, immutable model" unless the payload store is itself a datum store with delete. The relationship leak matters in a relation-heavy system like DNA.
- Reread at source on 2026-12-16 by the main session: the post says the pattern stores the sensitive payload "in a separate store" and lists as a weakness that it "breaks the concept of the Event Store as the Single Source of Truth".

## Claim E077

Angle: B4 purity against practice [B4-17]
Date: 2026-12-16
Status: mixed  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: low
Source:
- Label: Search-result synthesis of practitioner write-ups on crypto-shredding (Cratis docs, sota.io Chatto post, a Medium post; not individually opened)
- URL: https://www.cratis.io/concepts/event-sourcing-gdpr/ (also https://sota.io/blog/chatto-crypto-shredding-gdpr-article-17-right-to-erasure-self-hosted-implementation-2026)
- Type: blog
Notes:
- Quote (search summary, not verified against the pages): backups that include keys "silently defeat" crypto-shredding; derived plaintext copies are untouched; residual metadata such as timestamps and event types survive; under EU law "encrypted personal data is still considered personal data" is disputed.
- I did not open these pages. This is secondary evidence of the standard weaknesses. All are vendor docs or blogs, none are postmortems or regulators. Practitioner advice in the same results: one key per data subject, keep keys out of data backups, keep PII out of event metadata, and treat a forgotten payload as a valid terminal state in replays.
- Reread at source on 2026-12-16 by the main session: the Cratis page was opened; it describes crypto-shredding ("encrypt personal values under a key per subject, then destroy the key") alongside data segregation and retention. The sota.io post was not opened.

## Claim E078

Angle: B4 purity against practice [B4-18]
Date: 2026-12-16
Status: contradicts  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: medium
Source:
- Label: Mozilla Mentat wiki, compacting or rolling up history
- URL: https://github.com/mozilla/mentat/wiki/Thoughts:-compacting-or-rolling-up-history
- Type: maintainer write-up
Notes:
- Quote: "Preserving all history won't always be practical."; heavy-write consumers "will grow their space consumption more than linearly in the number of extant datoms."; rolling up means "Querying of states prior to S is impossible: that history has been flattened completely."; "Careful documentation (and coordination between consumers!) will be needed."
- A Datomic-inspired project's own design note concludes full history is unaffordable for high-churn data. Note: this is a design note, not an operated system; Mentat was archived (I did not verify its status). Supports the "compacted" half of the claim only by dropping "every version".
- Reread at source on 2026-12-16 by the main session: the Mentat wiki page (2017) opens "Preserving all history won't always be practical" for write-heavy, cardinality-one data.

## Claim E079

Angle: B4 purity against practice [B4-19]
Date: 2026-12-16
Status: context  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: low
Source:
- Label: Datomic docs search results (noHistory) and Clean Coders post
- URL: https://docs.datomic.com/schema/schema-reference.html ; https://cleancoders.com/blog/2023-10-13-squaring-the-circle
- Type: official docs
Notes:
- Quote (from search summary, not opened): "The purpose of :db/noHistory is to conserve storage, not to make semantic guarantees about removing information."; "high churn attributes" are the intended use.
- Datomic's own mitigation for churn is to switch history off per attribute, so the immutable model has an opt-out for exactly continuous edits (T1). It does not reclaim space already written. No growth numbers were found in any source; "none of these sources give concrete numbers" on history cost in practice.

## Claim E080

Angle: B4 purity against practice [B4-20]
Date: 2026-12-16
Status: context  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: medium
Source:
- Label: Reverse engineering of Linear's sync engine (wzhudev), SUMMARY
- URL: https://github.com/wzhudev/reverse-linear-sync-engine/blob/main/SUMMARY.md
- Type: code
Notes:
- Quote: "schedules timers (sometimes triggering them immediately) to send the queued transactions to the server in **batches**"; "When a property is assigned, the system records the property name and its prior value" (summary paraphrase); conflicts resolved with "last-writer-wins"; each sync action carries a sync id.
- Third-party reverse engineering, not Linear's own account. Per-field changes, batched, ordered by a global id: closest in shape to an entry log with seq. No retention or compaction policy is stated; Linear's own scaling talk page contained no detail. Treat Linear's per-keystroke versus per-save behaviour as unknown.

## Claim E081

Angle: B4 purity against practice [B4-21]
Date: 2026-12-16
Status: context  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: low
Source:
- Label: Asana LunaDb and WorldStore posts (search results only)
- URL: https://blog.asana.com/2020/09/worldstore-distributed-caching-reactivity-part-1/
- Type: maintainer write-up
Notes:
- Quote (search summary): writes "are also routed through LunaDb"; storage is "a MySQL-backed persistence layer called OKVStore"; changes tracked by an "invalidator tails the replication log of the database".
- Asana's own architecture is a mutable MySQL store with a replication-log invalidator. I found no Asana post on how a task description is saved while typing. T1 as stated for Asana cannot be answered from sources; I did not open these pages.

## Claim E082

Angle: B4 purity against practice [B4-22]
Date: 2026-12-16
Status: contradicts  (relative to: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased.")
Confidence: low
Source:
- Label: Delegated content erasure in IPFS, and search synthesis on content addressing
- URL: https://www.sciencedirect.com/science/article/abs/pii/S0167739X19323003
- Type: paper
Notes:
- Quote (search summary, paper not opened): "by design, IPFS does not support any content deletion mechanism."; enforcing erasure across the network is "currently infeasible"; the paper proposes spreading an erasure request, in effect "a tombstone".
- In a content-addressed store the address is the content, so erase and rename are the same act: the address can no longer be derived or verified. Practice: keep only hashes or pointers in the immutable layer and the content off-layer. Evidence is secondary and about a public network; it is weaker for a private store with one owner.

## Claim E083

Angle: B5 incremental computation [B5-01]
Date: 2026-12-16
Status: contradicts  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
Confidence: high
Source:
- Label: Salsa overview (inputs and setters)
- URL: https://salsa-rs.github.io/salsa/overview.html
- Type: official docs
Notes:
- Quote: "you can also modify the value of an input field by using the setter method."
- Quote: "The mutation of inputs always happens outside of `your_program`, as part of this master loop."
- Salsa, the engine behind rust-analyzer, has mutable inputs. A setter needs `&mut` to the database because of "potentially invalidating data derived from it". So incremental maintenance here does not use immutable inputs; it uses explicit, serialized input changes plus a revision counter.

## Claim E084

Angle: B5 incremental computation [B5-02]
Date: 2026-12-16
Status: supports  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
Confidence: high
Source:
- Label: Salsa overview (purity requirement)
- URL: https://salsa-rs.github.io/salsa/overview.html
- Type: official docs
Notes:
- Quote: "a purely deterministic function of its inputs, or else this whole setup makes no sense."
- Quote: "it is not possible to modify inputs during a tracked function!"
- The purity half of the claim is a hard requirement. Memoization and cutoff are only sound if derived functions are pure. Purity applies to derived functions, not to the input store.
- Reread at source on 2026-12-16 by the main session: the Salsa overview has "a purely deterministic function of its inputs, or else the whole setup makes no sense" and that inputs cannot be modified during a tracked function.

## Claim E085

Angle: B5 incremental computation [B5-03]
Date: 2026-12-16
Status: mixed  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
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

## Claim E086

Angle: B5 incremental computation [B5-04]
Date: 2026-12-16
Status: mixed  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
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

## Claim E087

Angle: B5 incremental computation [B5-05]
Date: 2026-12-16
Status: mixed  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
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

## Claim E088

Angle: B5 incremental computation [B5-06]
Date: 2026-12-16
Status: mixed  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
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
- Reread at source on 2026-12-16 by the main session: the post has "space-time tradeoff" and "JOINs, DISTINCTs, and aggregates generally need state proportional to the size of their inputs".

## Claim E089

Angle: B5 incremental computation [B5-07]
Date: 2026-12-16
Status: supports  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
Confidence: medium
Source:
- Label: Feldera and Auth0, 7 billion permission checks
- URL: https://www.feldera.com/blog/auth0-and-feldera-incrementally-computing-7-billion-permission-checks
- Type: maintainer write-up (customer case, "initial results", early access)
Notes:
- Quote: "depends only on the portion of the graph that changes, not on the graph's total size."
- Quote (as reported): "applies updates with sub-second latency"; figures from the page: average update latency 194.57 ms, worst case 5.46 s; peak 58 GB RAM and 11.8 TB storage for about 7.1B index entries.
- A production-scale example of exact, cost-proportional-to-change maintenance over a relation graph, which is DNA-shaped. Costs: 11.8 TB of state, and the page gives no speedup number against recomputation. Marketing-adjacent; weight accordingly.

## Claim E090

Angle: B5 incremental computation [B5-08]
Date: 2026-12-16
Status: contradicts  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
Confidence: high
Source:
- Label: Feldera, Z-sets representing database changes
- URL: https://www.feldera.com/blog/z-sets-representing-database-changes
- Type: maintainer write-up
Notes:
- Quote: "can be represented as deletions followed by insertions of modified records."
- Quote: "If a weight becomes 0, the corresponding row is removed."
- This is the answer to the key question for T2. An update is a change value (-1 old, +1 new) applied to a mutable-looking collection. The engine's state is the integral of the changes, which is a consolidated set; entries cancel and vanish. The model is "changes are first-class group elements", not "stored entries are immutable".

## Claim E091

Angle: B5 incremental computation [B5-09]
Date: 2026-12-16
Status: mixed  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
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

## Claim E092

Angle: B5 incremental computation [B5-10]
Date: 2026-12-16
Status: supports  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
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
- Reread at source on 2026-12-16 by the main session: the algorithm page has "revision is incremented", backdating, and durability.

## Claim E093

Angle: B5 incremental computation [B5-11]
Date: 2026-12-16
Status: mixed  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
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
- Reread at source on 2026-12-16 by the main session: the post says that before durability "any change to src/lib.rs necessitates checking all the queries related to standard library (which adds up to about 300ms)", and has "shields".

## Claim E094

Angle: B5 incremental computation [B5-12]
Date: 2026-12-16
Status: mixed  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
Confidence: medium
Source:
- Label: Salsa docs.rs and tracked-structs plumbing (via search results; pages not individually opened)
- URL: https://salsa-rs.github.io/salsa/plumbing/tracked_structs.html
- Type: official docs (search snippets)
Notes:
- Quote (search snippet): "A setter always records its field as changed; Salsa does not compare the old and new values first."
- Quote (search snippet): "If a tracked field's value has not changed, then other tracked functions that only read that field will not be re-executed."
- Granularity is per field for tracked structs (T2 supported) and the input setter is coarse: it always marks changed, and cutoff happens one level down. Open Salsa issues #1339 and #1340 show that cancellation and tracked-struct identity across revisions still have correctness bugs (snippet only; not opened). Evidence on keystroke-rate T1 is indirect: rust-analyzer applies each edit as a new file text input.

## Claim E095

Angle: B5 incremental computation [B5-13]
Date: 2026-12-16
Status: mixed  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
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

## Claim E096

Angle: B5 incremental computation [B5-14]
Date: 2026-12-16
Status: mixed  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
Confidence: low
Source:
- Label: "Position: GDPR Compliance by Construction" and Materialize persist design doc (search snippets only)
- URL: https://par.nsf.gov/servlets/purl/10129002 ; https://github.com/MaterializeInc/materialize/blob/main/doc/developer/design/20220330_persist.md
- Type: paper (position) ; design doc
Notes:
- Quote (search summary, not opened): the position paper argues that dataflow models allow "additions, updates, and removals of user shards as incremental computations", with revocation messages that "remove derived data."
- Derived views follow a retraction automatically if they were derived by diff-based operators from the erased source, so derived data is erased "by construction" in the logical sense. Physical removal of history, caches, logs and any derived view not built with these operators is not covered. A position paper, not a field report. I did not open either page. Treat as a pointer.

## Claim E097

Angle: B5 incremental computation [B5-15]
Date: 2026-12-16
Status: contradicts  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
Confidence: medium
Source:
- Label: Materialize docs, absorbing upstream schema changes (via search results)
- URL: https://materialize.com/docs/ingest-data/patterns/upstream-schema-changes/
- Type: official docs (search snippet)
Notes:
- Quote (search summary): adding an upstream column does not disturb an existing table, which "keeps replicating and ignores the new column"; the pattern is "create a new table from the source."
- Running dataflows do not reshape; a new field means a new dataflow that hydrates from history. Release notes (v26.x, post-mid-2026, verify) show that even Materialize's own ALTER TABLE ... ADD COLUMN still had races and panics fixed. For T3, no system found handles a growing schema inside an existing derived view. A schema-less (datum-with-relations) model would avoid the question for storage but not for views built over fixed columns.

## Claim E098

Angle: B5 incremental computation [B5-16]
Date: 2026-12-16
Status: context  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
Confidence: low
Source:
- Label: Adapton PLDI 2014 abstract (via search results; paper PDF unreadable)
- URL: https://dl.acm.org/doi/10.1145/2666356.2594324
- Type: paper (search snippet)
Notes:
- Quote (search summary): "tracking changes in a hierarchical fashion in a novel demanded computation graph"; "mutable state" is a primitive, and inputs are references; mutation "marks the computations that depend on it as dirty".
- Adapton is the same pattern as Salsa: mutable inputs, pure thunks, dirtying, demand-driven repair. Self-adjusting computation has an old, known overhead: the dependency graph itself costs memory (I could not open "Incremental Computation with Names" to quote its overhead numbers).

## Claim E099

Angle: B5 incremental computation [B5-17]
Date: 2026-12-16
Status: context  (relative to: "When inputs are immutable and derived things are pure functions of them, a store can maintain every derived view incrementally and invalidate exactly what a change affects, so purity pays for itself in cheaper derived views.")
Confidence: low
Source:
- Label: McSherry, differential dataflow progress report 2017-02-11
- URL: https://github.com/frankmcsherry/blog/blob/master/posts/2017-02-11.md
- Type: maintainer write-up
Notes:
- Quote: "Compaction happens as a byproduct of merging, and as long as we keep adding data to the trace we will keep compacting it."
- Quote: "16 bytes for each node and 32 bytes for each edge," about "8x larger" than an adjacency list.
- Shared arrangements cut duplicate state but shared indexes still run several times the size of a compact structure in a common case. The memory multiplier is a documented cost of keeping change history indexed.

## Claim E100

Angle: B6 Datomic compared with DNA
Date: 2026-12-17
Status: context  (relative to: "Datomic's model differs from DNA's in identity, relations, types, order and access, and shares its everything-is-an-entity base")
Confidence: high
Source:
- Label: Datomic data model reference; Datomic index model
- URL: https://docs.datomic.com/whatis/data-model.html ; https://docs.datomic.com/indexes/index-model.html
- Type: official docs
Notes:
- Quote: "It has no tables; instead it has a universal schema of user-defined attributes, in which any entity can possess any attribute."
- Quote (index model): EAVT is like row access "except that entities can possess arbitrary attributes rather than being limited to a predefined set of columns."
- An entity carries no type of its own. What it is follows from the attributes it holds. DNA gives each datum one type from its owning store and any number of perceived types.
- Reread at source on 2026-12-17 by the main session.

## Claim E101

Angle: B6 Datomic compared with DNA
Date: 2026-12-17
Status: context  (relative to: "Datomic's model differs from DNA's in identity, relations, types, order and access, and shares its everything-is-an-entity base")
Confidence: high
Source:
- Label: Datomic identity and uniqueness; Datomic partitions
- URL: https://docs.datomic.com/schema/identity.html ; https://docs.datomic.com/transactions/partitions.html
- Type: official docs
Notes:
- Quote: "All entities have database-unique entity ids" and "Entity ids are assigned by the transactor, and never change."
- Quote: "Unique identities allow transactions to work with domain keys instead of entity ids." A lookup ref names an entity by a unique attribute and value.
- Quote (partitions): "The partition is encoded via high bits in the entity ID."
- An entity ID is minted inside one database and means nothing outside it. A unique identity attribute is how an external key, such as a GitHub `node_id`, would enter. DNA instead identifies a datum by its store and native ID, and a move adds an alias. Datomic has no notion of an alias; a second key would be a second unique attribute value on the same entity.
- Reread at source on 2026-12-17 by the main session.

## Claim E102

Angle: B6 Datomic compared with DNA
Date: 2026-12-17
Status: context  (relative to: "Datomic's model differs from DNA's in identity, relations, types, order and access, and shares its everything-is-an-entity base")
Confidence: high
Source:
- Label: Datomic index model (VAET); Datomic pull reference
- URL: https://docs.datomic.com/indexes/index-model.html ; https://docs.datomic.com/query/query-pull.html
- Type: official docs
Notes:
- Quote: VAET holds "only datoms whose attribute has a :db/valueType of :db.type/ref" and is "also known as the reverse index".
- Quote (pull): an attribute name takes an "optional leading underscore on the name part of the keyword to reverse the direction of navigation".
- A relation is written once, on one entity, as a reference attribute. The other direction comes from an index inside the same database, and it has no name of its own (`:release/_artists`). DNA writes both ends, each in its own store, each named from its own side, because no single index spans GitHub and Asana.
- Reread at source on 2026-12-17 by the main session.

## Claim E103

Angle: B6 Datomic compared with DNA
Date: 2026-12-17
Status: context  (relative to: "Datomic's model differs from DNA's in identity, relations, types, order and access, and shares its everything-is-an-entity base")
Confidence: high
Source:
- Label: Datomic transaction data reference (reified transactions)
- URL: https://docs.datomic.com/transactions/transaction-data-reference.html
- Type: official docs
Notes:
- Quote: "When the transactor processes a transaction, it creates a transaction entity to represent it."
- Quote: extra attributes on it can record "the provenance of the data it added, or the user who caused it to execute".
- A transaction is an entity that carries information about a change. That is DNA's "a relation that carries information is itself a datum", and the spec's own example (a changeset relates a user to files and says why) maps onto it.
- Reread at source on 2026-12-17 by the main session.

## Claim E104

Angle: B6 Datomic compared with DNA
Date: 2026-12-17
Status: context  (relative to: "Datomic's model differs from DNA's in identity, relations, types, order and access, and shares its everything-is-an-entity base")
Confidence: high
Source:
- Label: Datomic schema reference (entity specs)
- URL: https://docs.datomic.com/schema/schema-reference.html
- Type: official docs
Notes:
- Quote: "An entity spec is a Datomic entity having one or more of" an ident, required attributes and entity predicates.
- Quote: ":db/ensure is a virtual attribute. It is not added in the database; instead, it triggers checks based on the named entity."
- An entity spec is a check run when a transaction asserts `:db/ensure`, not a type the entity keeps. The nearest thing to a type is not stored on the entity. It is closer to a perceived type applied at write time than to DNA's owner type.
- Reread at source on 2026-12-17 by the main session.

## Claim E105

Angle: B6 Datomic compared with DNA
Date: 2026-12-17
Status: context  (relative to: "Datomic's model differs from DNA's in identity, relations, types, order and access, and shares its everything-is-an-entity base")
Confidence: high
Source:
- Label: Datomic processing transactions; Datomic database filters
- URL: https://docs.datomic.com/transactions/transaction-processing.html ; https://docs.datomic.com/reference/filters.html
- Type: official docs
Notes:
- Quote: "The transactor queues transactions and processes them serially."
- Quote: "Filters take a database value and return a new database value that exposes only datoms that satisfy a predicate." A filter can remove datoms that are "not available for security reasons".
- One writer orders every fact in a database, so every read sees one consistent order. DNA has no such writer across stores: the two ends of a relation are not written atomically, and cynapse gives only each channel an order owner.
- Access in Datomic is a filter over one database value, chosen by the reader's code. DNA's unit of access is the context, which the owning store enforces. The pages read do not describe per-entity permissions; that is an absence in what was read, not a documented limit.
- Reread at source on 2026-12-17 by the main session.
