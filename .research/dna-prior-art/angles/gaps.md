# DNA prior art: deep gaps pass

Date: 2026-12-14. Sources marked "fetched" were read through WebFetch; "search" means only a search summary was seen. Nothing is from memory except where marked unverified. Linear's docs page and the Ink & Switch Cambria paper text were not fetched (404 / not attempted); their claims rest on search summaries.

## Summary by topic

### 1. Identity and moves (D6)

Every system looked at keeps one stable internal identity across a move or ownership change, then adds an alias. None adopts the owning store's native ID as the identity in the DNA sense. The nearest cases are:

- Handle System and DOI: the old name becomes an alias of, or keeps resolving to, the surviving object. These are the closest "a move adds an alias" designs, and both are standards.
- Jira and Linear: the object keeps its internal ID (Jira issue id, Linear UUID) and the old human key is recorded as a previous key that still resolves. This is DNA's alias mechanism, but the stable ID is the system's own, minted at creation.
- GitHub and GitLab: a transfer or move creates a new object with new IDs. The old one redirects (GitHub REST 301) or is closed with a pointer (GitLab `moved_to_id`). Integrations had to re-key. This is the failure DNA's D6 wants to avoid, and it is the best practical evidence that "store + native ID" alone is fragile across moves.

An open design question for D6 follows from G1 and G2. When a datum moves between stores of the same kind and the native ID changes, "native ID at first reference" keeps working only if the alias is recorded by the consumer, because the store itself does not tell you (GitHub's `transferred` webhook gives it, but only for installed repos).

### 2. Ink & Switch and Roam

- Cambria is bidirectional schema translation for one document, not cross-store reference. It is relevant to D7 (several perceived views of one datum by different consumers), loosely.
- Embark: hierarchy is the base format (outline), with structured entities in a separate outline reached by mentions. This is the opposite of D5 (hierarchy as the identity container) inside one document. Ink & Switch themselves said the outline resolved pattern-detection trouble in Potluck. No cross-store references.
- The local-first essay says URLs are the sharing and identity mechanism and lists cross-app interoperability as open. No cross-store reference design.
- Roam: a block has a public UID, references are `((uid))` and page links give automatic backlinks, and hierarchy is stored as parent/child plus ordering inside one datastore. Export to Obsidian loses the reference model. Single store, so no D1 or D4 evidence beyond "backlinks are derived". No perceived-type notion found.

### 3. Solid

Type indexes are the nearest thing to D7 perceived types (a registry that says "this container holds instances of class X"), but they sit in the pod, so the owning store does the classifying, not the consumer. Practical problems are about identity of location: pod moves break links, and type indexes can end up on the wrong server.

### 4. Named graphs

RDF 1.1 left the semantics open. Candidate semantics 3 (provenance) and 4 (context) match D10 and "which store asserted it". Carroll et al. add the point DNA also needs: a graph name can claim anything unless signed.

### 5. Data mesh

Domain ownership is the same "one home" instinct as D9 at organisation level. Practitioner critiques say cross-domain identity ends up central, which is the same problem D6 solves by borrowing the store ID.

## Evidence entries

## Claim G1
Date: 2026-12-14
Status: contradicts
Confidence: medium
Source:
- Label: GitHub transfer changes issue node ID, database ID and number (field test by an integration author)
- URL: https://github.com/withmarfa/marfa-connectors/issues/240
- Type: issue thread (fetched)
Notes:
- Tested 18 Oct 2026: the node ID, database ID and number of a transferred issue all change; the old node ID no longer resolves; comments get new IDs; old comment addresses 404. created_at, author, title and body are unchanged.
- The old REST issue address answers 301 to the new issue. The new issue's timeline has a TransferredEvent naming the source repository, not the old number.
- Webhook `issues.transferred` carries `changes.new_issue` with the new node_id, but only when the source repository is inside the app's installation; otherwise only `issues.opened` arrives in the target.
- The issue states GitHub's docs do not say whether the node ID survives a transfer. This is a user report, not an official statement. I found no official GitHub statement or API changelog entry (the changelog search returned only the 2021 global ID format migration, which is unrelated). Closes the recheck trigger partly: GitHub still does not document it.
- DNA relevance: store+native ID fails on a transfer unless a consumer records the new ID as an alias. The 301 and the webhook are the only signals, and neither is complete. This supports D6's "a move adds an alias" but shows the consumer must be the one recording it.

## Claim G2
Date: 2026-12-14
Status: contradicts
Confidence: medium
Source:
- Label: Transferred issue gets new node id; old id returns NOT_FOUND; timeline TransferredEvent has no old id
- URL: https://github.com/julian-wendt/inbox-for-github/issues/35
- Type: issue thread (search summary only)
Notes:
- Independent report matching G1. Polling clients saw updatedAt move to the transfer time. The mapping from old to new has to be found by createdAt and title.
- Related: after an organization transfer, GitHub Project IDs were regenerated (https://github.com/merickvaughn/lifting-logbook/issues/872, search summary only).

## Claim G3
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: GitLab docs, Manage issues: moving an issue
- URL: https://docs.gitlab.com/user/project/issues/managing_issues/
- Type: official docs (fetched)
Notes:
- "When you move an issue, it's closed and copied to the target project." The original is not deleted; a system note on both issues says where it came from and went to. Attachments get a new URL secret and direct links to old attachment URLs return 404. Comments are copied.
- From search summaries (not fetched): the original keeps a `moved_to_id` pointer, visible in the API and JSON (https://gitlab.com/gitlab-org/gitlab-foss/-/issues/62070), and child items stayed attached to the original in the older behaviour (https://gitlab.com/gitlab-org/gitlab/-/issues/371252).
- Matches D8's pattern (keep the original, relate the new one) rather than D6's (same identity after a move). GitLab treats a move as split plus supersede. The 371252 issue shows a cost: relations held on the old issue (task parent) did not follow.

## Claim G4
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Linear docs, Edit issues (moving to another team)
- URL: https://linear.app/docs/editing-issues
- Type: official docs (search summary only; direct fetch returned 404)
Notes:
- Per the summary, a team move gives a new identifier and URL; old URLs redirect, and "previous identifiers remain searchable and continue to resolve to the issue". Other properties change too (labels removed, cycle cleared, project dropped unless the new team joins it, status remapped).
- This is DNA's "a move adds an alias" in a product, with the human identifier as the alias. The stable key is the UUID, which is Linear's own, not borrowed.

## Claim G5
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Integrations keying Linear issues on UUID and following identifier changes as renames
- URL: https://github.com/sky-ai-eng/triage-factory/pull/1174
- Type: issue thread / code (search summary only; fetch returned 404)
Notes:
- Consumers independently arrived at "key on the UUID, treat identifier changes as renames", which is DNA's identity versus handle split on the consumer side.
- Reported pitfalls from the same search: text references are not updated (a Sentry link kept the old identifier, so string matching on the identifier gave false mismatches); and a filter checking the team prefix can be bypassed, because an old identifier from team A can resolve to an issue now owned by team B. The second is a security-relevant effect of "alias keeps resolving": an alias carries no information about the current owner or context (relevant to D10).

## Claim G6
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Atlassian KB, moved issues keep redirecting from the previous key
- URL: https://support.atlassian.com/jira/kb/moved-issues-no-longer-redirect-from-previous-issue-key-or-url-in-jira/
- Type: official docs (search summary only)
Notes:
- Jira keeps the internal issue id across a move and records old keys in a `moved_issue_key` table; all earlier keys stack and redirect. Moving back does not restore the old key (TEST-21 then PROJ-364 then TEST-22; all three resolve).
- Breakage: reusing an old project key breaks the redirect for every issue that once had it; third-party move tools may skip the redirect. This is the practical failure of a handle namespace that can be reused, and a warning for DNA: an alias must never be reissued.

## Claim G7
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: RFC 3651 section 3.2.5, Handle System Alias handle (HS_ALIAS)
- URL: https://www.rfc-editor.org/rfc/rfc3651.txt
- Type: spec (fetched)
Notes:
- A digital object may have several names; an HS_ALIAS value in handle A points to handle B. An alias handle "should not have any additional handle values other than HS_ALIAS or HS_ADMIN". Clients follow the alias until a final result. Chains are discouraged but not an error; loops and aliases to non-existent handles should be caught and reported.
- For ownership transfer the RFC says the handle used before the transfer may be changed into an alias handle pointing to the new handle, "to prevent inconsistency and broken references".
- This is the closest standard for D6's "a move adds an alias". Differences: the alias lives in the handle service (one authority, resolution is central), and the target is a handle, not a native store ID. DNA records the alias on the consumer side, so there is no alias-loop guard unless DNA adds one.

## Claim G8
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Crossref, transferring responsibility for titles and DOIs; DOI Handbook operating procedures
- URL: https://www.crossref.org/documentation/register-maintain-records/creating-and-managing-dois/transferring-responsibility-for-dois/ and https://www.doi.org/doi-handbook/DOIHandbook_2025.pdf
- Type: official docs (search summaries only)
Notes:
- When a journal changes publisher, the title record and all DOIs transfer. The receiving publisher keeps displaying the existing DOIs on the old prefix, must not register new DOIs for content that already has one, and can update the metadata under the old prefix. The prefix is meaningless after assignment, and ownership of individual DOI names can transfer without regard for the naming authority.
- So the DOI never changes on a move and the identifier carries no owner information. That is the opposite of DNA (identity = store + native ID, which does encode the original store). It does support "readable/owner-bearing parts are not identity".
- DataCite: DOIs cannot be deleted. Options are to set state Registered (still resolves, hidden from search) or point to a tombstone page (https://support.datacite.org/docs/doi-persistence, search summary). Relevant to deletion: DNA's spec could say what a relation to a deleted datum becomes.

## Claim G9
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: PURL types and the 2016 move of purl.org to the Internet Archive
- URL: https://purl.archive.org/help
- Type: official docs (search summary only)
Notes:
- PURL is an indirection layer: a stable URL that redirects (301, 302, 303, 307) or reports 404 or 410. Partial redirects map a path prefix. The service was offline for long periods and its admin interface was off for months before the 2016 migration.
- The persistent name depends on one operator staying alive. DNA avoids a naming operator by borrowing store IDs, but then depends on each store. Same single-point-of-failure shape, spread out.

## Claim G10
Date: 2026-12-14
Status: contradicts
Confidence: medium
Source:
- Label: Solid Community Forum, "move it at any time, without interruption of service?"
- URL: https://forum.solidproject.org/t/move-it-at-any-time-without-interruption-of-service/565
- Type: issue thread (fetched, about 8 years old)
Notes:
- Pod identity is URL-based. A move changes URLs, so every statement mentioning them must be rewritten or redirected. Answers: keep your own domain, keep the WebID as a stable anchor, use relative paths, 303 redirects, or a public-key identity. Stale absolute URLs already stored by apps remain broken. No clean solution; the thread concludes domain-independent identity is open.
- DNA relevance: a close analogue of the "identity = where it lives" risk in D6. DNA's alias-on-move is one of the proposed fixes (forwarding address), and the thread shows that unless the aliases are findable by every consumer, absolute references break.

## Claim G11
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Solid Type Indexes and Solid Application Interoperability
- URL: https://solidproject.org/TR/sai and https://github.com/solid/specification/issues/650
- Type: spec / issue thread (search summaries only)
Notes:
- Type Index (solid:TypeRegistration with forClass pointing to instance or instanceContainer) is an editor's draft at v1.0.0, not deprecated, but issue 650 (May 2024) says SAI offers data discovery that replaces type indexes; SAI registers data by shape tree. A forum post worried that type indexes "aren't really a standard" and SAI is more complex. I did not fetch the type-index spec text, so the field names are unverified.
- Closest to D7: a registry that tells apps "this container holds X". Differences: the pod owner writes it, not each consumer, and it classifies containers, not individual cross-store datums.

## Claim G12
Date: 2026-12-14
Status: contradicts
Confidence: medium
Source:
- Label: solid-memo PRs about a type index created on a server other than the user's own storage
- URL: https://github.com/solid-memo/website/pull/306 and https://github.com/solid-memo/website/pull/482
- Type: issue thread (search summary only)
Notes:
- A client that found no type index created one and linked it from the profile, which placed it on a third-party server; later every Solid app read and wrote registrations there. Fix: create only in storage the WebID leads to; read an index outside the profile's own places as no one's, because it may belong to someone else. Community Solid Server pods lack a public type index, so this recurs.
- DNA relevance: where a consumer records a perceived type decides who can see or tamper with it (D7 and D10). The report is small-scale (one app) and the cause is a client bug, but it shows the question "whose store holds the perceived-type relation" needs an explicit rule.

## Claim G13
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: W3C Note, RDF 1.1: On Semantics of RDF Datasets
- URL: https://www.w3.org/TR/rdf11-datasets/
- Type: spec (fetched)
Notes:
- "No agreed formal semantics exists for RDF datasets"; the Working Group could not reach consensus and a way to declare the semantics was dropped. Listed readings: (1) named graphs carry no meaning, "commentary in a program source code"; (2) union; (3) graph name denotes the graph or pair, for provenance; (4) contexts, "a context in which the triples of the named graphs are true", with inference per graph so different viewpoints coexist; (5) dereferencing; (6) quads with extra dimensions; (7) quoted graphs.
- Reading 4 matches DNA's D10 word "context", with a different meaning: truth scope, not access-control unit. Reading 3 matches "which store asserted this". DNA uses "context" for access control; the RDF literature uses it for truth scope. Naming collision worth noting in the spec.
- The failure signal: the community could not agree, so the same structure (quads) is used with incompatible meanings. DNA's D10 should state its meaning and not assume it composes with RDF's.

## Claim G14
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Carroll, Bizer, Hayes, Stickler, "Named Graphs, Provenance and Trust", WWW 2005
- URL: https://dl.acm.org/doi/10.1145/1060745.1060835
- Type: paper (search summary only)
Notes:
- Separates a graph being asserted by a source from being merely quoted (swp:assertedBy, swp:quotedBy, warrant graphs). Notes that any named graph can claim anyone asserted any graph, so signatures are needed.
- Matches DNA's "each end recorded in its own store": the store that holds the statement is the assertion. The warrant problem is DNA's trust question for a relation recorded at one end only. DNA has no signature story.

## Claim G15
Date: 2026-12-14
Status: contradicts
Confidence: low
Source:
- Label: "On Explicit Provenance Management in RDF/S Graphs" (USENIX TaPP)
- URL: https://www.usenix.org/legacyurl/explicit-provenance-management-rdfs-graphs
- Type: paper (search summary only)
Notes:
- Argues that named graphs alone cannot capture provenance once RDFS inference and updates are involved, because an inferred triple has shared origin across sources. DNA keeps no copies and infers nothing, so it avoids this by design, but a composed read-time view that joins two stores' facts has the same shared-origin question.

## Claim G16
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Dehghani, "Data Mesh Principles and Logical Architecture" (2020)
- URL: https://martinfowler.com/articles/data-mesh-principles.html
- Type: builder write-up (fetched)
Notes:
- Domain ownership: "distribution of responsibility to people who are closest to the data"; quality accountability moves "as close to the source of the data as possible"; domain data models stay local. This is D9's "one home" at team level, and an owner notion that supports D7's owner type (the owning domain defines the type).
- Cross-domain: no ID-mapping mechanism. Identity is called a global concern ("how to identify a 'podcast listener' is a global concern") applied by the platform. Shared elements are "polysemes", modelled by a federated team, replacing global canonical modelling. DNA instead lets each consumer record its own perceived type, with no federation team. Data mesh is about analytical data, with copies in each data product (data products re-publish data), so it is not "read from source, keep no copy" (D1).

## Claim G17
Date: 2026-12-14
Status: contradicts
Confidence: low
Source:
- Label: Practitioner critiques of data mesh: cross-domain identity and joins
- URL: https://www.nilus.be/blog/data_mesh_failure_modes_in_data_platform_architecture/ , https://promethium.ai/guides/data-mesh-implementation-stalling-reasons-fixes/ , https://datawithdisha.substack.com/p/unfiltered-by-disha-issue-8-data
- Type: critique (search summaries only; vendor and consultant blogs, not peer-reviewed)
Notes:
- Recurring report: nobody owns cross-domain identity or the cross-domain join. A bank pilot stalled on who owns the customer identity product; Nilus says domains get "accountability without authority"; Promethium says no one owns the join and that domains model locally. Fixes proposed: keep ownership but centralise identity resolution and reconciliation.
- This is evidence that D9's "each fact has one home" does not answer "who holds a fact about two datums". DNA answers it with D2 (the relation holds it), but the relation's home is still unspecified when the two ends are in different stores. Several sources are vendors selling lineage or integration platforms, so treat as biased.

## Claim G18
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Ink & Switch, Embark and the Malleable software essay
- URL: https://www.inkandswitch.com/embark/ and https://www.inkandswitch.com/essay/malleable-software/
- Type: builder write-up (search summaries only)
Notes:
- Embark uses a nested outline as the base data model, with system-created place nodes in a separate outline reached by mentions, and views that read the surrounding outline. The essay says the outline "resolved some of the issues with detecting complex patterns in Potluck", i.e. imposed hierarchy helped. This contradicts D5 on practicality (a hierarchy base is easier for tools), but it is a single-document model, not a cross-store network.
- Not found: any Ink & Switch work on references across stores or apps, or on perceived types. The local-first essay (fetched, https://www.inkandswitch.com/essay/local-first/) says URLs are the sharing mechanism, lists app interoperability as open, and has no cross-document identity design.

## Claim G19
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: Cambria: schema evolution with edit lenses (PaPoC 2021)
- URL: https://dl.acm.org/doi/10.1145/3447865.3457963 and https://www.inkandswitch.com/cambria/
- Type: paper (search summary only)
Notes:
- A graph of schemas connected by bidirectional lenses; each client works in its native schema and Cambria translates edits along the shortest lens path; each operation is tagged with its writer schema. Built with Automerge for a decentralised issue tracker.
- Related to D7 only loosely: several consumers see the same datum through different schemas. But the lens translates fields and keeps one shared document; DNA's perceived types are separate relations stored by each consumer. No evidence on problems; I did not find a status update.

## Claim G20
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: Roam block UIDs, references and export
- URL: https://www.zsolt.blog/2021/01/Roam-Data-Structure-Query.html
- Type: builder write-up (search summary only)
Notes:
- Each block has a public UID; `((uid))` references and page links give automatic backlinks; hierarchy is stored as `:block/children`, `:block/parents`, `:block/order` next to `:block/refs` (reference edges). So hierarchy and references are both edges in one store, close to D5's "hierarchy is a relation", but the hierarchy is also the page's structure.
- Export to Obsidian: the importer rewrites `((UID))` into links by adding `^UID` anchors to source lines; block references and embeds do not survive cleanly across stores (search summary of the Obsidian importer docs). A deleted block shows its raw UID. Evidence of how an identity scheme tied to one store fails to cross stores. Roam's own documentation was not fetched.

## Not found

- Any system that adopts the owning store's native ID as identity and records later IDs as aliases across stores. Closest is Jira/Linear (system-minted ID plus old keys) and Handle System (alias to a new handle). Treat D6 as having no direct precedent after this pass.
- Official GitHub documentation or API changelog statement on node_id behaviour at transfer. Only user reports (G1, G2).
- Potluck specifics (it came up only as context in the essay); Solid type index spec text; Dehghani's book (O'Reilly) text.
