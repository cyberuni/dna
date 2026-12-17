# B4: Purity against practice

Tested claim: "Keeping every version immutable is affordable at the edit rates of real work (continuous, field-by-field editing) once edits are coalesced, snapshotted and compacted, and content can still be truly erased."

## Summary

- No product I could verify keeps one durable immutable version per keystroke as its primary record. Each one coalesces: Figma batches into a journal (client sends every 33 ms, journal written "every so often"), Notion records a page version every 10 minutes while editing, Google Docs "may occasionally" merge revisions. The affordable unit is a coalesced change, not a keystroke (T1).
- The products that do coalesce also drop fidelity on purpose: merged Google revisions are gone, Notion keeps history 7 to 90 days by plan, Figma deletes a removed object's properties from the server. Affordability is bought by deleting history, which the claim allows ("compacted") but which means the "every version" part of the claim is not what practice does.
- Where full keystroke history is kept (Automerge CRDT), practice shows it is cheap in bytes: about 30% over plain text for 260k edits after columnar encoding (about 129 KB vs 107 KB). The cost is the encoding work and memory, not raw storage (T1). One source set, one trace; it is a text CRDT, not a general datum store.
- Structural sharing makes a one-field edit (T2) cost about one chunk per tree level (path-copy), not a whole-datum copy. Git and Dolt confirm it, with caveats: git's loose blobs store whole files until repacked (22K file plus one line = two 22K objects), and prolly trees write somewhat more than a plain copy-on-write B-tree.
- Linear and Figma both persist per-field/property changes as small records in an ordered log (Linear delta packets with a global sync id, Figma journal entries with sequence ranges). This matches ADR-0003's shape (entry plus seq), but both are per-field changes applied to mutable current state, not new immutable whole entries. Direct evidence on Linear retention is thin.
- Erasure (T4) is the weak half of the claim. Practice never makes it free: Datomic excision is "irrevocable", runs in the background indexer, and "puts a substantial burden" on it, with a documented cap of "a few thousand datoms at a time"; Datomic Cloud reportedly has no excision (third-party post, verify). Git/GitHub: rotate the secret first; rewritten commits stay visible by SHA, in forks and in cached views.
- Crypto-shredding and forgettable payloads are the workable patterns, and both move data out of the pure log: the key store or payload store becomes mutable, and the practitioners list the same gaps (backups with keys, derived copies, metadata, legal status disputed).
- Content addressing makes erasure worse: if a version id is a hash over content, erasing content changes the hash, so every dependent hash changes (git rewrites all descendant commit ids) or the hash survives as a dangling name. A tombstone that keeps id, seq, author, parent (ADR-0014) fits only if identity is not a content hash.
- Verdict per test: T1 affordable with coalescing, not per keystroke. T2 affordable via structural sharing or per-field entries. T3 not covered by this angle's sources. T4 not affordable as "pure"; needs a mutable erase step or encrypted payloads.

## Claims

### B4-01
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Figma, Making multiplayer more reliable (journal)
- URL: https://www.figma.com/blog/making-multiplayer-more-reliable/
- Type: maintainer write-up
Notes:
- Quote: "multiplayer periodically writes the state of the file to storage every 30 to 60 seconds" (before the journal); "clients send updates every 33ms (30 FPS)"; "the journal handles >2.2B received changes per day, persists 95% of changes within ~600ms"; "The entries in the journal are the _incremental_ changes that users are making to the file"; "Each change is assigned a _sequence number_".
- Figma persists coalesced incremental changes with a sequence number, plus periodic checkpoints. Journal entries span ranges ("start_sequence_number and end_sequence_number"), so they are batches, not one-per-event. 2.2B changes/day shows continuous editing is affordable at scale when batched and applied to current state.
- Caveat: this is a journal of changes plus checkpoints for recovery, not a store of immutable versions that users can read back.

### B4-02
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Figma, How Figma's multiplayer technology works
- URL: https://www.figma.com/blog/how-figmas-multiplayer-technology-works/
- Type: maintainer write-up
Notes:
- Quote: "Figma's multiplayer servers keep track of the latest value that any client has sent for a given property on a given object."; "Figma doesn't store any properties of deleted objects on the server."; "That data is instead stored in the undo buffer of the client that performed the delete."; "This helps keep long-lived documents from continuing to grow in size as they are edited."
- Figma chose a mutable current-state model (a map of object to property to value), and explicitly drops history to stop growth. This is evidence AGAINST keeping every version in the hot store: the builders who needed continuous edits chose not to. The owner has rejected the Figma-style split, so the point is only the cost signal.
- Page fetched through a summarizer; quotes are as returned.

### B4-03
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Notion Help Center, version history
- URL: https://www.notion.com/help/duplicate-delete-and-restore-content
- Type: official docs
Notes:
- Quote: "A new version of a particular page will be recorded every 10 minutes as you actively edit it."; "Two minutes after you've made your last edit on a page, we will record another version."; "7 days if you're on a Free Plan"; "30 days if you're on a Plus Plan"; "90 days if you're on a Business Plan"; "Any number of days if you're on an Enterprise Plan."
- The user-visible version granularity is minutes, and retention is a priced limit. Coalesce plus expire is the practice.

### B4-04
Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: Notion, The data model behind Notion's flexibility
- URL: https://www.notion.com/blog/data-model-behind-notion
- Type: maintainer write-up
Notes:
- Quote: "operations are batched into transactions that are committed (or rejected) by the server as a group."; "Usually, TransactionQueue sits empty, so the transaction to create the block is sent to Notion's server right away"; "we schedule version history snapshots and indexing block text for Quick Find." (history is background work after commit).
- Notion's live model is mutable block records updated by transactions; history is a separate snapshot job. The post does NOT say whether each keystroke is its own transaction; I could not find a primary source on typing granularity. Do not claim per-keystroke or per-save.

### B4-05
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Notion, Building and scaling Notion's data lake
- URL: https://www.notion.com/blog/building-and-scaling-notions-data-lake
- Type: maintainer write-up
Notes:
- Quote: "90% of Notion upserts are updates."; "more than two hundred billion blocks—a data volume of hundreds of terabytes, even when compressed"; "All this block data has been doubling every 6 to 12 months"; "Iceberg and Delta Lake, on the other hand, weren't optimized for our update-heavy workload"; "minimize write amplification (i.e., the number of files updated per batched ingestion run)".
- Real work is update-dominated, not append-dominated. The Postgres source of truth is mutable rows; the lake replicates state. Storage engines built around immutable files (Iceberg, Delta) were a poor fit for update-heavy block data, and Notion paid for a different engine (Hudi copy-on-write). Write amplification from immutable files is the named cost. The post gives no per-day update count; I derived none.

### B4-06
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Google Docs Editors Help, version history
- URL: https://support.google.com/docs/answer/190843
- Type: official docs
Notes:
- Quote: "The revisions for your file may occasionally be merged."; "You can create a named version to track your version history and make sure your versions aren't merged."; "You can add up to 40 named versions per document."
- Merge is the compaction step and it is lossy by design. Named versions exempt a revision, capped at 40. Google gives no merge schedule or retention in the page text I received (the fetch may have been truncated). Claims that Docs records per-keystroke revisions come only from third-party blogs (duey.ai and similar) and I treat them as unverified.

### B4-07
Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Automerge 2.0 announcement
- URL: https://automerge.org/blog/automerge-2/
- Type: maintainer write-up
Notes:
- Quote: the binary format ends up "encoding a full history for the document with only 30% overhead" ("less than one additional byte per character!"); data is Kleppmann's recorded keystrokes for an academic paper, 129,062 bytes vs 107,121 bytes of plain text.
- Full keystroke history of one text field is small after columnar, run-length encoding. Earlier naive JSON encoding was far worse (about 55 bytes per op, from the automerge-perf columnar README as returned by search; not opened directly). The storage is cheap only if the format is a purpose-built text-op encoding, not one immutable entry per keystroke with an id, author, parent and timestamp.
- Evidence is one trace, one field type. Does not show cost for many small datoms with ids and relations.

### B4-08
Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Dolt, How Dolt stores table data (prolly trees)
- URL: https://www.dolthub.com/blog/2020-04-01-how-dolt-stores-table-data/
- Type: maintainer write-up
Notes:
- Quote: prolly trees approach "close to the optimal copy-on-write performance of just replacing the single leaf and the internal nodes" along the "spline from the leaf to the root"; "Dolt necessarily writes more blocks than even a copy-on-write B-tree implementation."; average block "currently 4KB"; sharing "should not depend on the sequence of edits which built either map."
- One-field edit (T2): about one chunk per tree level rewritten, rest shared. Cost: variable chunks, content-addressed pointers, lookups "never as fast as having a file offset". No exact chunk count given in the post.

### B4-09
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Clojure reference, data structures
- URL: https://clojure.org/reference/data_structures
- Type: official docs
Notes:
- Quote: "the Clojure collections support efficient creation of 'modified' versions, by utilizing structural sharing"; "Hash maps provide faster access (log32N hops)".
- The page states lookup bounds only, no update complexity. I did not open Bagwell's HAMT paper; the update cost of "log32 N" is from general knowledge, not from a source I read. Treat as uncited.

### B4-10
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Pro Git, Packfiles
- URL: https://git-scm.com/book/en/v2/Git-Internals-Packfiles
- Type: official docs
Notes:
- Quote: "although you added only a single line to the end of a 400-line file, Git stored that new content as a completely new object"; "You have two nearly identical 22K objects on your disk (each compressed to approximately 7K)"; after gc "the new packfile is only 7K"; the newest version is stored whole and older as deltas "because you're most likely to need faster access to the most recent version".
- Immutable objects cost a full copy per edit until a background repack deduplicates by delta. Affordability depends on a compaction pass, and the delta direction (newest whole) is a read-path choice. Git's unit is a file, so a small edit to a large datum is costly until packed.

### B4-11
Date: 2026-12-16
Status: contradicts
Confidence: high
Source:
- Label: Datomic docs, excision
- URL: https://docs.datomic.com/reference/excision.html
- Type: official docs
Notes:
- Quote: "Excision is the complete removal of a set of datoms matching a predicate."; "Excision is irrevocable."; "Excision puts a substantial burden on background indexing."; "Try to avoid excising more than a few thousand datoms at a time on a live system."; "Every excision creates a permanent record."; "Complete removal of :db/noHistory datoms is not guaranteed."; intended for "Removing data for privacy reasons".
- The flagship immutable database provides true erasure only as an out-of-model operation that rewrites the log and indexes asynchronously (T4). It is possible but costly and bounded. A pasted secret is a small excision, within the stated size.

### B4-12
Date: 2026-12-16
Status: contradicts
Confidence: low
Source:
- Label: wal.sh, Forgetting and Attribution (third-party, dated 2026-09-04)
- URL: https://wal.sh/research/2026-forgetting-and-attribution/
- Type: blog
Notes:
- Quote: "Datomic Cloud ships no excision at all."; "the recommended path is encryption with key destruction, or keeping personal data outside Datomic entirely."
- Post-mid-2026, verify. The author says the forum thread is cited only in a tooltip, and reports no hands-on use. If true, the vendor's own cloud product left erasure to crypto-shredding. Do not lean on it before checking the Datomic forum.

### B4-13
Date: 2026-12-16
Status: contradicts
Confidence: high
Source:
- Label: GitHub Docs, Removing sensitive data from a repository
- URL: https://docs.github.com/en/authentication/keeping-your-account-and-data-secure/removing-sensitive-data-from-a-repository
- Type: official docs
Notes:
- Quote: "first revoke or rotate the secret."; old commits remain "Directly via their commit hashes in cached views on GitHub."; "If the commit that introduced the sensitive data exists in any forks, it will continue to be accessible there."; "You cannot remove sensitive data from other users' clones of your repository"; "Once you move on to the next step, the rewrite becomes irreversible."
- For T4: the production answer for a hash-linked immutable history is "treat it as leaked; rotate". True removal needs a history rewrite plus support action, and still misses forks and clones. Applies to any DNA entry that has been replicated or cached.

### B4-14
Date: 2026-12-16
Status: mixed
Confidence: low
Source:
- Label: git-filter-repo README
- URL: https://github.com/newren/git-filter-repo
- Type: code
Notes:
- Quote: commit messages that cite older commits by sha1 "will now refer to commits that are no longer part of the history."; a design goal is "mapping from old to new hashes with refs/replace/ references."
- Content-addressed ids: rewriting one commit changes every descendant id, and references by hash dangle unless a mapping is kept. I did not find an explicit "all hashes change" sentence in the README as returned; the consequence is from the two quotes plus general knowledge of git. Nothing on sensitive-data guidance in this page.

### B4-15
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Confluent docs, Kafka log compaction
- URL: https://docs.confluent.io/kafka/design/log_compaction.html
- Type: official docs
Notes:
- Quote: "A message with a key and a null payload" "will be treated as a delete from the log."; "These null payload messages are also called tombstones."; "Compaction in Kafka does not guarantee there is only one record with the same key at any one time."; "The `max.compaction.lag.ms` deadline is not a hard guarantee"; "The active segment will not be compacted"; consumers lagging past `delete.retention.ms` can "miss delete markers".
- Tombstone-then-compact is an eventual, non-deterministic erase, and a lagging reader can miss the delete and keep stale data. For T4 the erasure is not a point in time. The Apache page itself returned only a redirect stub, so I used Confluent's copy of the design text.

### B4-16
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Verraes, Forgettable Payloads
- URL: https://verraes.net/2019/05/eventsourcing-patterns-forgettable-payloads/
- Type: blog
Notes:
- Quote: "Store the sensitive payload of an event in a separate store to control access and removal."; it "breaks the concept of an Event Store as the Single Source of Truth in an eventsourced system."; a person can still be identified through relationships: "The `Forgettable Payloads` pattern offers no solution here."
- A practitioner's answer to T4 is to keep immutable events free of secrets by keeping the body in a deletable store. That reintroduces a mutable store, and it is incompatible with "one pure, immutable model" unless the payload store is itself a datum store with delete. The relationship leak matters in a relation-heavy system like DNA.

### B4-17
Date: 2026-12-16
Status: mixed
Confidence: low
Source:
- Label: Search-result synthesis of practitioner write-ups on crypto-shredding (Cratis docs, sota.io Chatto post, a Medium post; not individually opened)
- URL: https://www.cratis.io/concepts/event-sourcing-gdpr/ (also https://sota.io/blog/chatto-crypto-shredding-gdpr-article-17-right-to-erasure-self-hosted-implementation-2026)
- Type: blog
Notes:
- Quote (search summary, not verified against the pages): backups that include keys "silently defeat" crypto-shredding; derived plaintext copies are untouched; residual metadata such as timestamps and event types survive; under EU law "encrypted personal data is still considered personal data" is disputed.
- I did not open these pages. This is secondary evidence of the standard weaknesses. All are vendor docs or blogs, none are postmortems or regulators. Practitioner advice in the same results: one key per data subject, keep keys out of data backups, keep PII out of event metadata, and treat a forgotten payload as a valid terminal state in replays.

### B4-18
Date: 2026-12-16
Status: contradicts
Confidence: medium
Source:
- Label: Mozilla Mentat wiki, compacting or rolling up history
- URL: https://github.com/mozilla/mentat/wiki/Thoughts:-compacting-or-rolling-up-history
- Type: maintainer write-up
Notes:
- Quote: "Preserving all history won't always be practical."; heavy-write consumers "will grow their space consumption more than linearly in the number of extant datoms."; rolling up means "Querying of states prior to S is impossible: that history has been flattened completely."; "Careful documentation (and coordination between consumers!) will be needed."
- A Datomic-inspired project's own design note concludes full history is unaffordable for high-churn data. Note: this is a design note, not an operated system; Mentat was archived (I did not verify its status). Supports the "compacted" half of the claim only by dropping "every version".

### B4-19
Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: Datomic docs search results (noHistory) and Clean Coders post
- URL: https://docs.datomic.com/schema/schema-reference.html ; https://cleancoders.com/blog/2023-10-13-squaring-the-circle
- Type: official docs
Notes:
- Quote (from search summary, not opened): "The purpose of :db/noHistory is to conserve storage, not to make semantic guarantees about removing information."; "high churn attributes" are the intended use.
- Datomic's own mitigation for churn is to switch history off per attribute, so the immutable model has an opt-out for exactly continuous edits (T1). It does not reclaim space already written. No growth numbers were found in any source; "none of these sources give concrete numbers" on history cost in practice.

### B4-20
Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: Reverse engineering of Linear's sync engine (wzhudev), SUMMARY
- URL: https://github.com/wzhudev/reverse-linear-sync-engine/blob/main/SUMMARY.md
- Type: code
Notes:
- Quote: "schedules timers (sometimes triggering them immediately) to send the queued transactions to the server in **batches**"; "When a property is assigned, the system records the property name and its prior value" (summary paraphrase); conflicts resolved with "last-writer-wins"; each sync action carries a sync id.
- Third-party reverse engineering, not Linear's own account. Per-field changes, batched, ordered by a global id: closest in shape to an entry log with seq. No retention or compaction policy is stated; Linear's own scaling talk page contained no detail. Treat Linear's per-keystroke versus per-save behaviour as unknown.

### B4-21
Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: Asana LunaDb and WorldStore posts (search results only)
- URL: https://blog.asana.com/2020/09/worldstore-distributed-caching-reactivity-part-1/
- Type: maintainer write-up
Notes:
- Quote (search summary): writes "are also routed through LunaDb"; storage is "a MySQL-backed persistence layer called OKVStore"; changes tracked by an "invalidator tails the replication log of the database".
- Asana's own architecture is a mutable MySQL store with a replication-log invalidator. I found no Asana post on how a task description is saved while typing. T1 as stated for Asana cannot be answered from sources; I did not open these pages.

### B4-22
Date: 2026-12-16
Status: contradicts
Confidence: low
Source:
- Label: Delegated content erasure in IPFS, and search synthesis on content addressing
- URL: https://www.sciencedirect.com/science/article/abs/pii/S0167739X19323003
- Type: paper
Notes:
- Quote (search summary, paper not opened): "by design, IPFS does not support any content deletion mechanism."; enforcing erasure across the network is "currently infeasible"; the paper proposes spreading an erasure request, in effect "a tombstone".
- In a content-addressed store the address is the content, so erase and rename are the same act: the address can no longer be derived or verified. Practice: keep only hashes or pointers in the immutable layer and the content off-layer. Evidence is secondary and about a public network; it is weaker for a private store with one owner.

## Contradictions

- Notion history: the Notion help page gives 90 days for Business; backups.so (via search) says 30. Official page wins.
- Figma conflict rule: one explainer says Lamport timestamps; Figma's own post says server arrival order ("last value that was sent to the server"). Use Figma's.
- Google Docs per-keystroke revisions: only third-party blogs say so; Google's page says only that revisions "may occasionally be merged".
- Automerge overhead: 30% (official), 38% (talk summary), about 1.1 bytes per op (early experiment). Different versions and counts; do not quote precise figures across them.
- Datomic Cloud excision: official Datomic docs describe excision; a third-party 2026 post says Cloud has none. Unresolved.

## Thin evidence and open questions

- T1 for Asana: no source on how Asana saves a description. Notion typing granularity and Google Docs merge rules are not published in primary sources I could open.
- T3 (schema growth when joining a project): none of my sources address it; this angle has no evidence.
- No hard numbers for what unbounded history costs in a general store (Datomic, Mentat sources say none). The best number is Automerge's, and it is a text CRDT.
- I did not read Bagwell's HAMT paper, the Merkle search tree paper, or the prolly tree papers; the HAMT/MST claims here rest on the Clojure and Dolt pages only.
- No postmortem of an erasure under immutability was found; sources are docs, pattern blogs and vendor guidance. No source tested crypto-shredding in production at scale.
- Whether a mutable "erase" step is acceptable to the owner's purity goal is a decision, not a finding. The sources show only that every production system either has such a step (Datomic excision, git rewrite, Kafka compaction) or moves content outside the log (forgettable payloads, crypto-shredding).

## Sources that could not be opened

- Apache Kafka documentation (kafka.apache.org/documentation, /41/, raw GitHub docs paths): redirect stub or 404. Used Confluent's copy instead.
- Linear's "Scaling the Linear Sync Engine" page: intro text to a video only, no technical content.
- Bagwell HAMT paper, Merkle search tree paper, Noms docs: not attempted.
- Cratis, sota.io, Medium, daily.dev, Datomic schema reference, Clean Coders, Automerge-perf README, ScienceDirect IPFS paper: seen only as search-result summaries.
