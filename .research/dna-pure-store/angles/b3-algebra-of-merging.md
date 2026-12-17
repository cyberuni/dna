# B3: The algebra of merging

Tested claim: "If a store of immutable datums is built from operations that form an algebra (a join-semilattice, or commuting patches), concurrent edits merge without coordination, and the algebra tells exactly which operations need coordination."

## Summary

- The claim is true in a narrow, formal sense and misleading as a design guide. A join-semilattice (state-based CRDT) or commuting op set does give coordination-free convergence (B3-01, B3-02). The theory behind "tells exactly which operations need coordination" is CALM, and CALM says that deletion, negation, aggregation and "all" are the non-monotonic part (B3-05, B3-06). That matches DNA's own finding that "all" and counts change when a member is added.
- "Everything is an immutable datum" is NOT sufficient. Immutability gives you a grow-only set of facts, and that is monotonic. Convergence of a read (the field's value, the member list, the document text) comes from the merge function over those facts, which is the algebra. Two stores with identical immutable entries can differ completely in whether concurrent edits converge (B3-07, B3-08, B3-14).
- T1 (typing): a text CRDT is coordination-free, but the cost is real. Naive Automerge 1 needed 880 MB and about 5 minutes for a 260k-keystroke trace; Automerge 2, Yjs, diamond-types and eg-walker bring this to tens of ms to seconds and about 30% size overhead, but only with run-length merging of keystrokes into spans (B3-09 to B3-12). A store that makes one immutable entry per keystroke without such compaction pays the Automerge-1 price. Run-length coalescing is exactly a non-pure optimisation of the entry model.
- T2 (edit one field): coordination-free if the unit of merge is (datum, field). Per-field LWW registers converge; the price is that one of two concurrent writes silently loses, unless you keep the losers (Automerge keeps them in a conflicts object) (B3-13, B3-14).
- T3 (schema grows at run time): adding a field is a monotonic insert and merges freely. What does not merge freely is the meaning of a changed schema across writers with different versions. Cambria (Ink & Switch) calls concurrent edits across schemas an open research question, and says write-time translation failed on "a write happening concurrently with a new schema being registered" (B3-15).
- T4 (erase a secret): this is the clearest failure. Erasure is non-monotonic, and CRDT tombstone GC "requires consensus" about the set of replicas. Automerge keeps full history by design; Yjs gc drops deleted content but keeps a length marker; Loro shallow snapshots cut history but break merge with older peers (B3-16 to B3-19). Content removal is a coordinated operation that sits outside the semilattice. Offline or foreign replicas may never apply it.
- Patch theory shows the same trade from another side: Darcs-style commuting patches had exponential merge cost, and Pijul's pushout model needs a free completion (conflicted files) to make merge total. Conflicts become data (B3-20 to B3-23). This is a good match for "everything is a datum" but costs a richer value type than a plain string.
- Evidence is strongest on CRDT cost and on CALM theory. It is thin on Pijul/Darcs production experience, and I could not open the Shapiro 2011 paper text.

## Claims

### B3-01
Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Shapiro et al., "Conflict-free Replicated Data Types" (SSS 2011), as summarised by a search result; PDF text unreadable
- URL: https://asc.di.fct.unl.pt/~nmp/pubs/sss-2011.pdf
- Type: paper
Notes:
- Quote (search-result summary, not the PDF): "State-based (CvRDT): the successive states of an object should form a monotonic semilattice, with merge computing a least upper bound. Theorem 1 says that assuming eventual delivery and termination, any state-based object that satisfies the monotonic semilattice property is SEC."
- Quote (same summary): "Op-based (CmRDT): concurrent operations should commute."
- I could not read the PDF (compressed streams). The text above is from a web search summary, so confidence is medium. The theorem needs eventual delivery, so "no coordination" means no ordering or locking, not no delivery guarantee.

### B3-02
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Almeida, Shoker, Baquero, "Efficient State-based CRDTs by Delta-Mutation"
- URL: https://arxiv.org/html/1410.2803
- Type: paper
Notes:
- Quote: "The main weakness of state-based CRDTs is the cost of dissemination of updates, as the full state is sent."
- Quote: "a delta is just a state, that can be joined possibly several times without requiring exactly-once delivery"
- Delta CRDTs keep the lattice property, so a delta is itself a small state. This fits "everything is a datum": a delta is a datum you can join. The idempotence is what removes the delivery-ordering requirement that op-based CRDTs have.

### B3-03
Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Kleppmann & Beresford, "A Conflict-Free Replicated JSON Datatype"
- URL: https://arxiv.org/abs/1608.03960
- Type: paper
Notes:
- Quote: "It supports arbitrarily nested list and map types, which can be modified by insertion, deletion and assignment."
- Quote: "automatically resolves concurrent modifications such that no updates are lost"
- Only the abstract was read. A CRDT exists for nested maps/lists with delete, so the per-field and structural cases are solvable; the abstract says nothing of the cost or of what "no updates are lost" means for a deleted-vs-updated field.

### B3-04
Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: Hellerstein & Alvaro, "Keeping CALM" (arXiv v1)
- URL: https://arxiv.org/html/1901.01930v1
- Type: paper
Notes:
- Quote: "A program has a consistent, coordination-free distributed implementation if and only if it is expressible in monotonic logic."
- Quote: "A program P is monotonic if for any input sets S,T where S⊆T, P(S)⊆P(T)."
- CALM is about programs (queries/outputs), not about stored facts. A grow-only set of immutable entries is monotonic; a question asked of it may not be.

### B3-05
Date: 2026-12-16
Status: supports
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

### B3-06
Date: 2026-12-16
Status: supports
Confidence: medium
Source:
- Label: Hellerstein & Alvaro, "Keeping CALM" (CACM 2020, via search summary)
- URL: https://cacm.acm.org/research/keeping-calm/
- Type: paper
Notes:
- Quote (search summary): "A problem has a consistent, coordination-free distributed implementation if and only if it is monotonic."
- The same summary notes CALM "is not a constructive result": it says when coordination can be avoided, not how to write the program. The CACM page itself returned 403; the quote is from a search-result summary.
- Implication for DNA: "all members of X" and "count of members" are non-monotonic reads, so a view that shows them as final needs a coordination point (or must be labelled "as of seq N"). Deletion likewise.

### B3-07
Date: 2026-12-16
Status: contradicts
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

### B3-08
Date: 2026-12-16
Status: contradicts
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

### B3-09
Date: 2026-12-16
Status: mixed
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

### B3-10
Date: 2026-12-16
Status: mixed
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

### B3-11
Date: 2026-12-16
Status: mixed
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

### B3-12
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Gentle & Kleppmann, "Collaborative Text Editing with Eg-walker" (EuroSys 2025), abstract page
- URL: https://arxiv.org/abs/2409.14252
- Type: paper
Notes:
- Quote (fetch-tool paraphrase of abstract, not a verbatim copy): CRDTs are "slow to load and consume a lot of memory"; eg-walker "consumes an order of magnitude less memory in the steady state" and "loading a document from disk is orders of magnitude faster."
- The best current design stores an append-only log of immutable events (the operation history) and builds the CRDT-style structure only temporarily while merging. That is evidence FOR keeping immutable entries as the source of truth, and AGAINST keeping a live CRDT structure with tombstones as the resident state. Only the abstract page was read; the page did not state anything about deleted content retention or on-disk size.

### B3-13
Date: 2026-12-16
Status: supports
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

### B3-14
Date: 2026-12-16
Status: contradicts
Confidence: medium
Source:
- Label: Figma blog; Automerge conflicts docs (same two sources as B3-07, B3-13)
- URL: https://www.figma.com/blog/how-figmas-multiplayer-technology-works/
- Type: maintainer write-up
Notes:
- Quote: "the document will just end up with the last value that was sent to the server." and "the end result will be either AB or BC but never ABC."
- The Figma "never ABC" remark shows why the merge unit matters: LWW on a whole text property keeps one writer's edit and drops the other's, while a sequence CRDT keeps both. The same stored facts give different convergent results depending on the merge function. So immutability of entries does not decide the outcome; the chosen algebra (per-field LWW vs sequence merge) does. This is the main evidence against "immutable datum is sufficient".

### B3-15
Date: 2026-12-16
Status: mixed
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

### B3-16
Date: 2026-12-16
Status: contradicts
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

### B3-17
Date: 2026-12-16
Status: contradicts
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

### B3-18
Date: 2026-12-16
Status: contradicts
Confidence: medium
Source:
- Label: Loro shallow snapshot behaviour (search summary of Loro docs and PR #1090)
- URL: https://github.com/loro-dev/loro/pull/1090
- Type: issue thread
Notes:
- Quote (search summary of Loro docs): shallow snapshots "preserve the current state but completely eliminate all history before a specified point, similar to Git's shallow clone functionality" and "your application must distribute the sanitized document to all peers."
- Quote (PR #1090, via search summary, Sep 2026, post-mid-2026, verify): shallow snapshots "cannot preserve arbitrary offline forks that diverged before the root."
- History trimming is a global, out-of-band operation. A peer older than the cut point cannot merge. This is the explicit price of erasing history in a lattice store. I could not open loro.dev directly (403) or the PR, so these come from a search summary.

### B3-19
Date: 2026-12-16
Status: contradicts
Confidence: low
Source:
- Label: Hacker News threads (via search summary): "Automerge 2.0" and item 35887830
- URL: https://news.ycombinator.com/item?id=35887830
- Type: issue thread
Notes:
- Quote (search summary of HN, May 2023): "I want users to be able to permanently delete inserted text. If I accidentally paste an AWS key into a document, I don't want that key in the document history forever."
- Suggested answers in that thread were to "regenerate the whole history with that string redacted" or to replace deleted characters with a null insert. A Swift Forums reply says "reset" the history by copying current state into a new Automerge document, which "wipes out the ability for any earlier copy to seamlessly merge".
- This is T4 verbatim, and the thread shows no standard answer. Low confidence because these are forum comments seen only via search summaries; the Automerge GitHub issues were not searched, so I cannot say whether Automerge has added a redaction feature.

### B3-20
Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: Mimram & Di Giusto, "A Categorical Theory of Patches"
- URL: https://arxiv.org/abs/1311.3903
- Type: paper
Notes:
- Quote (abstract page, via fetch tool): merging "two coinitial patches is defined by pushout." Because two patches can be incompatible, "such a pushout does not necessarily exist in the category."
- Quote (same): the answer comes from "the free completion of the category of files under finite colimits", whose objects are "finite sets labeled by lines equipped with a transitive relation" and whose morphisms are "partial functions respecting labeling and relations".
- Merge as pushout is total only after you enlarge the value type so a conflicted file is a legal value. That is the categorical form of "conflicts as first-class data", and it is the same move CRDT multi-value registers make (B3-13). The cost is that every reader must handle a value that is a partial order, not a single string.

### B3-21
Date: 2026-12-16
Status: mixed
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

### B3-22
Date: 2026-12-16
Status: mixed
Confidence: low
Source:
- Label: HN comment by Pijul's author (via search summary), and Wikipedia on Darcs
- URL: https://news.ycombinator.com/item?id=22021743
- Type: issue thread
Notes:
- Quote (search summary): the Darcs patch application algorithm "runs in O(2^n) time in the worst case, where n is the number of patches since the repository began" and, asked about current Darcs, "Conflict fights are still exponential, and happen sometimes."
- Quote (search summary of Wikipedia): Darcs 2.0 "aimed at minimizing exponential merge conflicts" and the problem "still wasn't fully solved".
- Darcs's commuting-patch algebra was too expensive on conflicts in practice. The claim comes from a competitor's author and the thread was read only through a search summary, so confidence is low. A related claim in the search results, "Conflicting changes always commute in Pijul and never commute in Darcs," is from the same secondary context.

### B3-23
Date: 2026-12-16
Status: mixed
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

## Contradictions

- Yjs maintainers say tombstones need not be garbage collected ("tombstone garbage collection is not even necessary for CRDTs to work in practice") while Offline Protocol and the Gentle post say tombstones accumulate and cost memory. These agree on facts: order structure grows, content can be dropped. They disagree on whether the growth matters. Yjs's own numbers (160 kB for B4; 16 MB for 100x) support "linear growth in edit count, usually fine".
- Automerge states the goal of retaining "full history of any document"; Yjs and Loro offer ways to discard history. The tools differ on whether history is a feature or a cost; for T4 this is a fork in the design.
- A search result (martinuke0.github.io) says Yjs gc removes deleted items "once no live item references them as an origin". The README says tombstones are not collected in general. I treated the README as authoritative; the blog was not opened.
- Pijul says conflicting changes "always commute"; Darcs authors say they do not. Both are about different patch models, and my information for this is from a search summary of Pijul's author, not from the Darcs docs.

## Thin evidence and open questions

- I could not read the Shapiro 2011 and Almeida 2018 PDFs (compressed text); the semilattice, SEC and "tombstones need stability" statements come from search-result summaries. Reading `https://hal.inria.fr/inria-00555588` was blocked by a bot check.
- No source measured document size growth for 'one immutable entry per keystroke' in an entry-per-edit store without run-length merging, other than Automerge 0.14's 1,300 bytes per character. That is the case DNA/cynapse would hit by default; I found no benchmark for it other than that.
- No independent evidence on Pijul in production, or on how often Pijul conflicts or "pseudo-edges" occur. I did not find sources on pseudo-edges at all.
- No evidence that a semilattice-based store supports true erasure without coordination. The sources agree it does not. Crypto-shredding (encrypt content, destroy key) is a standard way around this but none of my sources documented it; it is the angle another researcher should check.
- CALM covers the logic of a program, not the shape of a store. Whether "all members" and counts can be made monotonic by versioning ("as of seq N") is my reading of the theory, not something the sources state.
- T3 concurrent schema growth: Cambria's concurrent-edit-across-schemas section and the Automerge "Merge Rules" page (delete vs update on a map key) were not read.
- Post-mid-2026 items that need verification: Loro PR #1090 and release notes (Sep 2026), DEV.to Yjs gc benchmark (Dec 2026).

## Sources that could not be opened

- Shapiro et al. 2011 PDF (asc.di.fct.unl.pt and lip6.fr): binary content, not readable by the fetch tool.
- INRIA HAL tech report (inria.hal.science/inria-00555588): bot-protection page.
- Almeida et al., "Approaches to CRDTs" (arxiv.org/pdf/1806.10254): binary, not readable.
- CACM "Keeping CALM" page (cacm.acm.org): HTTP 403. I used the arXiv HTML version for quotes instead.
- Loro docs tips page (loro.dev/docs/tutorial/tips): HTTP 403; used a search summary.
- Yjs FAQ page did not cover gc; the gc quotes come from a search summary of the README and from Jahns's blog.
- Not searched: Automerge GitHub issues on redaction, Darcs's own documentation, Pijul source, Bloom/Bloom^L papers.
