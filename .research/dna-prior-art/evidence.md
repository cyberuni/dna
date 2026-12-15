# Evidence
Merged from the angle reports in angles/. Original IDs kept in brackets.

## Claim E01

Angle: A1 hypertext [H1]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Andrews, Kappe, Maurer, "The Hyper-G Network Information System", J.UCS 1(4), 1995
- URL: https://www.jucs.org/jucs_1_4/the_hyper_g_network/Andrews_K.html
- Type: paper
Notes:
- Links live in a separate database outside documents, are bidirectional ("can be followed backwards"), and the server keeps them consistent, including across servers, by flooding changes. Supports D3 and the value of both-direction lookup.
- Caveat: consistency is a server guarantee that needs all updates to go through the system. DNA deliberately gives that up (D4 "not atomic").

## Claim E02

Angle: A1 hypertext [H2]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Davis, "Data Integrity Problems in an Open Hypermedia Link Service" (Southampton PhD thesis); Davis et al., "MICROCOSM: An Open Hypermedia Environment for Information Integration"
- URL: https://www.southampton.ac.uk/~hcd/hcd_PHD.pdf (fetch returned 403) ; https://www.researchgate.net/publication/37530031_MICROCOSM_An_Open_Hypermedia_Environment_for_Information_Integration
- Type: paper
Notes:
- Links held apart from documents hit two named problems: the editing problem (anchors are byte offsets; outside edits break them) and the dangling link problem. Microcosm's options included "entirely open but possibly inconsistent" and read-only resources.
- Content known only from search summaries, not from the thesis text. Relevant to D4's tolerance of one-ended relations and the open question "repairing a relation recorded on one end only".

## Claim E03

Angle: A1 hypertext [H3]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Handa, "Nepomuk in 4.13 and beyond" (KDE mailing list, Dec 2013), and secondary coverage
- URL: https://mail.kde.org/pipermail/nepomuk/2013-December/004858.html
- Type: builder write-up
Notes:
- KDE replaced Nepomuk with Baloo. Reasons given in the summaries: slow Virtuoso RDF store, and data duplicated (email in Akonadi, in Virtuoso, in Virtuoso's index). Supports D1 "read from source, keep no copy" and D9 "one home per fact".
- I read this only through search summaries. Baloo then dropped relations entirely (SEN Labs, secondary), which is a warning that a minimal index without relations loses the point.

## Claim E04

Angle: A1 hypertext [H4]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Dourish et al., "Extending Document Management Systems with User-Specific Active Properties", ACM TOIS 2000
- URL: https://www.dourish.com/publications/2000/tois-placeless.pdf
- Type: paper
Notes:
- Documents are organised by properties rather than location, and each user can attach personal properties to a shared document apart from universal ones. Matches D7 (perceived types) and D5 (location is not identity).
- Fetch could not decode the PDF, so details come from search-result text. In use for about two years (Dourish 2002) but I have no problem evidence.

## Claim E05

Angle: A1 hypertext [H5]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Notion Help Center, "Database relations & rollups"
- URL: https://www.notion.com/help/relations-and-rollups
- Type: official docs
Notes:
- Two-way relation creates a property on each database, each named, edits sync both ways. API has `single_property` and `dual_property`. Matches D4 naming ("each end names the relation from its own side").
- Differs: one store and a platform-enforced sync. Duplicating a database converts the relation to one-way, a small case of the drift DNA expects.

## Claim E06

Angle: A1 hypertext [H6]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Fibery MCP tool reference and Field API
- URL: https://developers.fibery.com/api-reference/mcp-tool-reference
- Type: official docs
Notes:
- One relation definition creates a field in both databases, with separate names (`name`, `relationFieldName`), paired by a shared UUID (`meta.fibery/relation`). Self-relations give "blocks"/"blocked by" pairs. Direct precedent for D4's two named ends.
- Same difference as Notion: one platform, enforced pairing.

## Claim E07

Angle: A1 hypertext [H7]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Nelson, "Xanalogical Structure, Needed Now More than Ever" (ACM Computing Surveys, 1999)
- URL: https://xanadu.com.au/ted/XUsurvey/xuDation.html
- Type: paper
Notes:
- Links are separate units overlaid on content; Nelson says embedded links "cannot be profuse, overlapping, bidirectional, or diversely created". Supports D3 and the value of bidirectional links made by different parties.
- Contradicts D6: Xanadu relies on stable global addresses, where DNA accepts moves and adds aliases.

## Claim E08

Angle: A1 hypertext [H8]
Date: 2026-12-14
Status: contradicts
Confidence: medium
Source:
- Label: Engelbart, "Toward Augmenting the Human Intellect and Boosting our Collective IQ" (CACM 1995); 1968 FJCC paper
- URL: https://dougengelbart.org/content/view/376/
- Type: paper
Notes:
- NLS addressed statements by outline number or name, and numbers change on edit. Identity from position in a hierarchy is the mistake DNA's "Hierarchy is a viewpoint, not identity" rejects. Viewspecs also show hierarchy as a presentation choice (supports D5).
- The 1968 PDF text was garbled in search; the number-change point comes from the search summary.

## Claim E09

Angle: A1 hypertext [H9]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Wiil and Whitehead, position paper on interoperability of open hypermedia systems (Chimera and HyperDisco)
- URL: https://www.ics.uci.edu/~ejw/hidden/pos_paper.html
- Type: paper
Notes:
- An experiment to make two open hypermedia systems interoperate "turned out to be more complex than anticipated" because the architectures differed (link server vs open hyperbase). Evidence that cross-store relation conventions are hard (DNA's open question on a shared vocabulary of relation names).
- Read through a search summary only.

## Claim E10

Angle: A1 hypertext [H10]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Sauermann, Sintek et al., PIMO: Personal Information Model ontology (OSCAF, 2007/2013)
- URL: https://www.semanticdesktop.org/ontologies/2007/11/01/pimo/
- Type: spec
Notes:
- Native resources keep their own URIs (file://, message-id, IMAP), and PIMO "things" are the user's subjective concepts in a per-person namespace, related to native resources. Close to D1, D6 and D7. A metaOwner relation links the person to the model.
- Contradicts "keep no copy": metadata is pulled into a central store via a Data Wrapper (Groza et al. 2007, https://www.leobard.net/publications/groza+2007a.pdf).

## Claim E11

Angle: A1 hypertext [H11]
Date: 2026-12-14
Status: supports
Confidence: low
Source:
- Label: Gifford et al., "Semantic File Systems" (SOSP 1991)
- URL: https://www.cs.cornell.edu/people/egs/615/sfs.pdf
- Type: paper
Notes:
- Virtual directories are queries, so a hierarchy is a view over attributes while files stay in the underlying store. Supports D5 and the "views are composed on read" half of D1.
- Attributes are extracted automatically, which DNA's principle that relations are "never inferred" excludes.

## Claim E12

Angle: A1 hypertext [H12]
Date: 2026-12-14
Status: contradicts
Confidence: medium
Source:
- Label: Obsidian Help, "Backlinks"
- URL: https://obsidian.md/help/plugins/backlinks
- Type: official docs
Notes:
- Backlinks are shown for notes that link to the open note. "Unlinked mentions" match note names and aliases in plain text. The reverse direction is derived at read time, not recorded at the target. This is the common alternative to D4 (one recorded end, computed reverse).
- Official page does not say how it is computed. The metadata-cache claim is from secondary DeepWiki summaries.

## Claim E13

Angle: A1 hypertext [H13]
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: Anytype community threads
- URL: https://community.anytype.io/t/latest-feedback-about-some-significant-drawbacks/10416
- Type: issue thread
Notes:
- Users describe relations and types as objects; some call "everything is an object" over-stretched and ask to restrict allowed target types. Weak, user-forum evidence on reifying relations (D3). I found no official Anytype docs in these searches.

## Claim E14

Angle: A2 semantic web [SW-1]
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: Berners-Lee, Linked Data design issues (2006), section on inverse links
- URL: https://www.w3.org/DesignIssues/LinkedData.html
- Type: official docs
Notes:
- Statements linking things in two documents "must be repeated in each"; admits this breaks one-place storage and needs coordination. Also says reverse links are sometimes omitted (volume, social reasons). Supports D4 as practice; contradicts D9 in the same breath.

## Claim E15

Angle: A2 semantic web [SW-2]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Berners-Lee, Cool URIs don't change
- URL: https://www.w3.org/Provider/Style/URI
- Type: official docs
Notes:
- URIs change when they embed changing information (author, topic, status, file extension). Supports D6 and D5 (identity must not derive from hierarchy). Assumes one owner controls the namespace, unlike DNA's external stores.

## Claim E16

Angle: A2 semantic web [SW-3]
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: AT Protocol account spec and AT URI scheme
- URL: https://atproto.com/specs/account and https://atproto.com/specs/at-uri-scheme
- Type: spec
Notes:
- DID is stable identity; handle is mutable and "not durable" in URIs; PDS can change and DID stays. Supports D6 aim (handle is not identity, move keeps identity). Differs: identity is minted by a DID registry, not store + native ID.

## Claim E17

Angle: A2 semantic web [SW-4]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Constellation, atproto-wide backlink index
- URL: https://constellation.microcosm.blue/
- Type: code
Notes:
- Relations are stored at one end (the actor's repo); reverse lookup needs an external index of about 20 billion links per its own page. Shows the cost DNA's second end is meant to avoid, and an alternative to it. Index counts are self-reported.

## Claim E18

Angle: A2 semantic web [SW-5]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Falsehoods programmers believe about ATProto
- URL: https://reiver.link/atproto/falsehoods-programmers-believe/
- Type: critique
Notes:
- Documents real bugs from using handles as keys (renames, reassignment, handle.invalid). Evidence for D6's "handle is not identity". Third-party blog, not official.

## Claim E19

Angle: A2 semantic web [SW-6]
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: Wikidata Help:Merge
- URL: https://www.wikidata.org/wiki/Help:Merge
- Type: official docs
Notes:
- Merge turns the obsolete item into a redirect and moves its content; IDs never reused. Contradicts D8 (DNA keeps the duplicate). Reported problems: sitelink conflicts block merges, unmerge needs ordered reverts plus undoing bots that rewrote referrers, tools do not check the subjects match.

## Claim E20

Angle: A2 semantic web [SW-7]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Wikidata Help:Split an item
- URL: https://www.wikidata.org/wiki/Help:Split_an_item
- Type: official docs
Notes:
- Original item keeps its ID after a split (restored from history). Matches D8 split. No relation recorded between the resulting items; the procedure is manual and uses a temporary merge.

## Claim E21

Angle: A2 semantic web [SW-8]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: A Study of the Quality of Wikidata
- URL: https://arxiv.org/pdf/2107.00156
- Type: paper
Notes:
- Inverse and symmetric constraints are checked after the fact (reports), not written atomically. About 1.9% inverse violations; ~5,000 violations from missing inverse properties. Warns a violation may mean the original statement is wrong, so auto-repair of a one-ended relation is not obviously right. Figures from a search summary; page not opened.

## Claim E22

Angle: A2 semantic web [SW-9]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: RDF 1.2 Concepts, triple terms and reifiers
- URL: https://www.w3.org/TR/rdf12-concepts/
- Type: spec
Notes:
- `reifier rdf:reifies <<triple>>`; the reifier is a node you can describe, and the triple term is unasserted unless asserted separately. Matches D3. Differences: a reifier can be a claim, belief or event; no per-end naming.

## Claim E23

Angle: A2 semantic web [SW-10]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Topic Maps Data Model (TMDM), ISO/IEC 13250-2
- URL: https://www.isotopicmaps.org/sam/sam-model/2006-06-18/
- Type: spec
Notes:
- Association = type + scope + role items; reifiable. Matches D3 and D7 roles-per-relation. Equal subject identifiers cause automatic merge, contradicting D8's relate-not-merge. Details come from search snippets; spec not read in full.

## Claim E24

Angle: A2 semantic web [SW-11]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Halpin et al., When owl:sameAs isn't the Same (ISWC 2010)
- URL: https://link.springer.com/chapter/10.1007/978-3-642-17746-0_20
- Type: paper
Notes:
- sameAs entails sharing all statements, which is too strong for many real uses; proposes eight weaker identity properties; empirical sample of misuse. Supports DNA using weaker "alias" and "superseded by" over identity merge. Read via abstract/search summary only.

## Claim E25

Angle: A2 semantic web [SW-12]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Raad et al., The sameAs Problem: a survey on identity management in the Web of Data
- URL: https://arxiv.org/abs/1907.10528
- Type: paper
Notes:
- Survey says identity on the Web is "broken" and misused identity links have wide-ranging effects. Abstract only read. Caution for D6/D8 at network scale.

## Claim E26

Angle: A2 semantic web [SW-13]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: ForgeFed specification
- URL: https://forgefed.org/spec/
- Type: spec
Notes:
- Ticket tracker link is checked on both ends (ticketsTrackedBy / tracksTicketsFor); implementations should not send if the back-reference is absent. Supports D4 but stricter than DNA (requires both). Move = copy + Move activity, original archived with movedTo; forwarding pointer, not alias on one identity. Only first fifth of the spec read.

## Claim E27

Angle: A2 semantic web [SW-14]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: W3C Linked Data Platform 1.0
- URL: https://www.w3.org/TR/ldp/
- Type: spec
Notes:
- Containment (lifecycle, server-maintained) separate from membership (any URI; hasMemberRelation or isMemberOfRelation chooses direction). Partial D5: grouping is a relation, and membership is not exclusive. Does not address identity directly.

## Claim E28

Angle: A3 integration [A1]
Date: 2026-12-14
Status: contradicts
Confidence: high
Source:
- Label: OSLC Link Discovery Management 1.0, Part 1
- URL: https://docs.oasis-open-projects.org/oslc-op/ldm/v1.0/psd01/link-discovery-management-spec.html
- Type: spec
Notes:
- "OSLC Link Guidance recommends storing the link on only one side"; redundant backlinks "becomes problematic for maintaining data consistency" with Configuration Management. Directly opposes D4 (both ends recorded). Also says querying each server for incoming links "does not scale or perform well" beyond a few providers, hence a central link index. Shows the cost of the alternative DNA rejects.

## Claim E29

Angle: A3 integration [A2]
Date: 2026-12-14
Status: contradicts
Confidence: high
Source:
- Label: OSLC Link Guidance (draft note)
- URL: https://oslc-op.github.io/oslc-specs/notes/link-guidance.html
- Type: spec
Notes:
- "link information should be captured in one place to avoid information redundancy"; inverse properties "create significant information redundancy"; "If they are on different servers then B's assertion might get out of date." Prefer storing in the downstream (later-developed) artifact. This is the stale-second-end risk DNA accepts via "either end is enough". Supports D9 (one home) while contradicting D4.

## Claim E30

Angle: A3 integration [A3]
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: Backstage well-known relations
- URL: https://backstage.io/docs/features/software-catalog/well-known-relations/
- Type: official docs
Notes:
- Pairs ownedBy/ownerOf, dependsOn/dependencyOf, parentOf/childOf, partOf/hasPart; "the entity at the other end will have the opposite relation in the opposite direction." Matches per-end naming (D4) and parent/child as relations (D5), but only one end is authored (e.g. spec.owner) and the inverse is generated into the catalog's own store, not written in the other end's store.

## Claim E31

Angle: A3 integration [A4]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Backstage issues on renamed/moved entities (search results; threads not opened)
- URL: https://github.com/backstage/backstage/issues/16579
- Type: issue thread
Notes:
- Identity is kind:namespace/name (fetched: https://backstage.io/docs/features/software-catalog/references/). Renames/moves leave orphans, lost new entities and stale relations (#16579, #19069, #20030; #23838 closed "not planned"). Supports D6 (name is a handle, not identity). Details come from search summaries only.

## Claim E32

Angle: A3 integration [A5]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: GitHub issue-transfer breakage reports
- URL: https://github.com/withmarfa/marfa-connectors/issues/240
- Type: issue thread
Notes:
- Transfer gives a new number and node_id; old node_id stops resolving; old URL 301-redirects. Tools keyed on node id/URL show duplicates; one tool following the redirect overwrote an unrelated local thread (https://github.com/openclaw/gitcrawl/pull/420). Supports D6 (move adds an alias). Note GitHub's own docs are silent on node_id behaviour; evidence is empirical and from third-party threads (only search snippets read).

## Claim E33

Angle: A3 integration [A6]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Unito guide: what happens when synced items are moved
- URL: https://guide.unito.io/how-does-moving-work-items-work-with-unito
- Type: official docs
Notes:
- Moving a Jira item to an uncovered project "will effectively break the sync"; a new flow treats it as a new task, giving duplicates to merge by hand. Copy-based sync keyed on location fails on moves, supporting D6 and D1's "keep no copy" (a copy needs an identity map that moves break).

## Claim E34

Angle: A3 integration [A7]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Jira issue linking model
- URL: https://developer.atlassian.com/cloud/jira/platform/issue-linking-model/
- Type: official docs
Notes:
- Link type has name + outward + inward descriptions; one link is shown on both issues with side-specific wording ("blocks"/"is blocked by"). Matches per-end naming in D4, but a single record in a single store. Related KB shows all relations flipped when descriptions were edited (https://support.atlassian.com/jira/kb/jira-linked-issues-relationships-are-inverted/, search-only): labels held in a shared type definition are a single point of failure.

## Claim E35

Angle: A3 integration [A8]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: TSIMMIS project publications (mediator/wrapper)
- URL: http://infolab.stanford.edu/tsimmis/publications.html
- Type: paper
Notes:
- Wrappers convert sources to a common model; mediators combine at query time and forward queries to sources. Matches D1 read-time composition. Reported limit: translations are not always feasible given limited source capabilities (D9 gap handled by mediator compute rather than another store). Only search summaries read.

## Claim E36

Angle: A3 integration [A9]
Date: 2026-12-14
Status: contradicts
Confidence: medium
Source:
- Label: Microsoft Graph connectors API limits
- URL: https://learn.microsoft.com/en-us/graph/connecting-external-content-api-limits
- Type: official docs
Notes:
- Classic connectors extract items, transform to a schema, and submit them as external items into the Graph index: a copy, with item/schema caps (30 MB, 128 properties) and per-licence quota. Counter-model to D1 and the cost of copying. Federated (live query via MCP) mode is claimed only by a secondary source (unverified).

## Claim E37

Angle: A3 integration [A10]
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: Franklin, Halevy, Maier, From databases to dataspaces (SIGMOD Record 34(4), 2005)
- URL: https://dl.acm.org/doi/10.1145/1107499.1107502
- Type: paper
Notes:
- Confirms existence and abstract only (fetch 403). Concept: manage many diverse interrelated sources without a unified schema, integrate pay-as-you-go. Close in spirit to D1; no claims about D4/D6/D10 verified.

## Claim E38

Angle: A3 integration [A11]
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: OSLC adoption critiques (Tasktop blog; Smartfacts genOSLC doc; ACM lessons learned)
- URL: https://blog.tasktop.com/why-integration-requires-combination-linking-and-syncing/
- Type: critique
Notes:
- Search-summary only. Claims: OSLC slow to take off, "not an integration strategy", inconsistent partial implementations from optional clauses, OAuth 1.0a pain, absolute URLs hurt migration, no practical federated query over linked data. Tasktop is a sync vendor (biased). Relevant to D1's "one network spans stores": link-only integration struggles with cross-server query and identity-by-URL.

## Claim E39

Angle: A4 modeling [M1]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Chen, The Entity-Relationship Model: Toward a Unified View of Data (1976)
- URL: https://dl.acm.org/doi/10.1145/320434.320440
- Type: paper
Notes:
- Says "relationships also have attributes" and that one person's entity is another's relationship. Supports D3 (information about two entities belongs to the relationship). The ACM page returned 403 on fetch; the quote and section come from a search summary of the LSU copy at https://www.csc.lsu.edu/~chen/pdf/erd-5-pages.pdf.
- ER keeps entity and relationship as separate kinds, so it does not reify.

## Claim E40

Angle: A4 modeling [M2]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Williams, Systems and methods for storing data (associative model patent)
- URL: https://patents.google.com/patent/US6735593
- Type: spec
Notes:
- Source, verb and target of a link can each be an item or another link; a fact about a fact is another link. Supports D3 and the "links about links" form of reification.
- Quotes come from search summaries of the patent and of Homan and Kovacs (https://iacis.org/iis/2009/P2009_1301.pdf), not a full read.
- Contradicts D1 and D9 in scope: one store, and history kept through stop links.

## Claim E41

Angle: A4 modeling [M3]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Halpin, ORM 2
- URL: https://www.orm.net/pdf/ORM2.pdf
- Type: paper
Notes:
- Attribute-free modeling: every elementary fact is a relationship; objectification nests a fact type as an object. Supports D2 and D3. Read via search snippet only.
- The trade-off Halpin names: schema diagrams take more space.

## Claim E42

Angle: A4 modeling [M4]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Iordanov, HyperGraphDB: A Generalized Graph Database
- URL: https://link.springer.com/chapter/10.1007/978-3-642-16720-1_3
- Type: paper
Notes:
- Hyperedges can contain hyperedges, "automatically reifying every entity". Supports D3.
- Single embedded database. Reverse lookup is by an incidence index, not by a second recorded end.

## Claim E43

Angle: A4 modeling [M5]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: OpenCog wiki, Link
- URL: https://wiki.opencog.org/w/Link
- Type: official docs
Notes:
- Links are atoms and can hold links (supports D3). Links are unique by type plus outgoing set and immutable (contradicts DNA's choice of store plus native ID and its rejection of content IDs). Data on atoms sits in attached Values.

## Claim E44

Angle: A4 modeling [M6]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Datomic documentation, overview and transaction model
- URL: https://docs.datomic.com/transactions/model.html
- Type: official docs
Notes:
- Datom = entity, attribute, value, transaction, added; a relationship is a ref attribute; transactions are reified and can carry facts. Supports D3 only in part, since a single datom cannot carry attributes (my inference, not a docs statement).
- Contradicts D1 (one logical database) and the "keep no copy" rule (full history).

## Claim E45

Angle: A4 modeling [M7]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Lassila, post to the W3C RDF-star WG on statements about statements
- URL: https://lists.w3.org/Archives/Public/public-rdf-star-wg/2024Apr/0019.html
- Type: issue thread
Notes:
- Practical evidence on reifying relations: RDF lacked edge properties, classic reification was awkward, and RDF 1.2 added reifiers. Companion paper (https://arxiv.org/pdf/2610.33499) reports a many-to-many mapping between reifiers and triple terms and a separate asserted/not asserted state. Read from search snippets only.
- Caveat for DNA: a reified relation needs its own stable identity. DNA gives it one by making it a datum.

## Claim E46

Angle: A4 modeling [M8]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Steimann, On the representation of roles in object-oriented and conceptual modelling (DKE 35(1), 2000)
- URL: https://www.fernuni-hagen.de/ps/pubs/DKE-35-1.pdf
- Type: paper
Notes:
- Roles depend on relationships; natural types and role types should not share one type hierarchy; roles act as intermediaries between a relationship and the types that fill its places. Supports D7 and the "role holds only along one relation" clause.
- I could not read the PDF text. The points come from search summaries, and the exact role-type definition is from the 2003 follow-up (Steimann, Siberski, Kuhne), as reported in that summary.

## Claim E47

Angle: A4 modeling [M9]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Guarino and Welty, An Overview of OntoClean
- URL: https://www.loa.istc.cnr.it/wp-content/uploads/2020/03/OverviewOntoClean-compresso.pdf
- Type: paper
Notes:
- Roles are anti-rigid and dependent; an anti-rigid property cannot subsume a rigid one. Gives a formal basis for D7's owner type versus perceived type. Search snippets only.
- Also gives a test for finding the owner's (rigid, identity-carrying) type, which DNA's spec does not state.

## Claim E48

Angle: A4 modeling [M10]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Harrison and Ossher, Subject-oriented programming: a critique of pure objects (OOPSLA 1993)
- URL: https://dl.acm.org/doi/10.1145/165854.165932
- Type: paper
Notes:
- Objects do not live in a single ontology; each subject has its own view (Tree seen by a Woodcutter and by a Bird). Supports D7 and D5. Confirmed through search results; fetch got 403.
- Practice: Ossher warns of "so many modules that their relationships become obscure" (https://cacm.acm.org/research/discussing-aspects-of-aop/). The successor to Hyper/J added a priority order to settle conflicting composition rules. A risk for many consumer-held perceived types.

## Claim E49

Angle: A4 modeling [M11]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Kuhn et al., Compartment Role Object Model (reference implementation formalCROM)
- URL: https://github.com/Eden-06/formalCROM
- Type: code
Notes:
- Roles are played inside a compartment (context) and relate to each other. Partial analogue for D7 and D10. The original paper was not found; the title and venue are from a search listing and a thesis citation (SLE 2014 is my inference).

## Claim E50

Angle: A4 modeling [M12]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Alexander, A City is Not a Tree (1965)
- URL: https://blogs.ischool.berkeley.edu/i103su12/files/2011/07/1965-City-is-not-a-Tree-Alexander.pdf
- Type: paper
Notes:
- A tree forbids overlapping sets; real structure is a semilattice. Supports D5 (a tree is one view over a graph). Quote "overlap must be the right overlap" is the caveat that overlap alone gives no structure.

## Claim E51

Angle: A4 modeling [M13]
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: Ranganathan and the faceted classification theory
- URL: https://www.scielo.br/j/tinf/a/wryGwvScyzgqcbLh76ZkxSd/
- Type: critique
Notes:
- Facets give one item several independent axes instead of one tree; partial support for D5 and D7. Critique (Foskett 1973, CRG) of PMEST's fixed categories was in the listing but the points were cut off, so what the critics said is unverified. Polyhierarchy was not covered.

## Claim E52

Angle: A5 two-ended links [T1]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Meta-Wiki, "A newer look at the interlanguage link"
- URL: https://meta.wikimedia.org/wiki/A_newer_look_at_the_interlanguage_link
- Type: critique (design essay, fetched)
Notes:
- Pre-Wikidata, each language wiki stored its own links to every other wiki: both ends, separate stores (each wiki
  owned by its own community), no coordinator, a link on either end was accepted. The essay's costs: with 20
  languages "20*19=380 links to edit and maintain"; 100 languages "nearly 10,000"; 250 wikis up to 62,250 per
  topic. One rename causes "19 edits on other languages in case of 20 languages".
- Splits and disambiguations "take a human decision to correct" and "these kind of errors can be persistent".
- Proposed fix was a central hub; "finally implemented on Wikidata (2013)".
- Caveat: DNA's relation is pairwise (two ends), not an all-to-all mesh, so the quadratic cost does not apply. The
  persistence of errors after renames and splits does.

## Claim E53

Angle: A5 two-ended links [T2]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Addshore, "Review of the big Interwiki link migration" (Addbot operator)
- URL: https://addshore.com/2015/06/review-of-the-big-interwiki-link-migration/
- Type: builder write-up (fetched)
Notes:
- Separately maintained lists "had a habit of conflicting with one another due to the way that they were maintained".
- Addbot made "over 15 million edits" removing links through Phase 1; "hundreds of interwiki bots" became unnecessary.
  Example: Uzbek article page showed only 2 of 34 recent edits made by people; the rest were link bots.
  Bot edits fell to "below half" after the migration.
- Operator says the migration itself brought "not really any conflict... simply surprise"; outdated bots were blocked on
  some wikis.
- Shows a both-ends design only worked through a standing bot fleet. The "no coordinator" claim is weaker in
  practice: the bots acted as a de facto coordinator.

## Claim E54

Angle: A5 two-ended links [T3]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Wikimedia Diff, "The great Wikipedia bot-pocalypse: Challenging an established narrative"
- URL: https://diff.wikimedia.org/2017/08/30/wikipedia-bot-pocalypse/
- Type: critique (fetched)
Notes:
- Reports Addbot reverting "146,614 contributions other bots had made to English Wikipedia" when stripping links
  Wikidata now supplied, across all 293 languages.
- Argues the famous "bot fights" (Tsvetkova et al. 2017, https://arxiv.org/abs/1609.04285; abstract fetched, full text
  not readable) were mostly routine link maintenance, not true conflict. Operator admits early on "some edit
  conflicts and small wars did actually happen" with outdated bots re-adding links.
- Secondary: a search summary of Geiger and Halfaker (CSCW 2017, https://dl.acm.org/doi/pdf/10.1145/3134684) says
  interwiki management and double-redirect fixes were 95.8% of bot-bot reverts. The PDF was unreadable, so this figure is
  unverified.
- Reading: there was heavy repair traffic, but disputed whether it was drift or housekeeping.

## Claim E55

Angle: A5 two-ended links [T4]
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: wikidata-l thread, "thoughts about a plan for enabling interlanguage linking"
- URL: https://lists.wikimedia.org/hyperkitty/list/wikidata@lists.wikimedia.org/thread/TJOPSTO4KF23MDC7G6MFJTH2LP3W6THL/
- Type: issue thread (fetched, partial)
Notes:
- During the move, pages with interwiki conflicts were to "work as they always did": Wikidata did not auto-resolve
  old local conflicts. Participants asked for this in the FAQ. Supports "tolerate an inconsistent end". No data on the
  number of one-way links; none found anywhere.

## Claim E56

Angle: A5 two-ended links [T5]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: IndieWeb wiki, Trackback
- URL: https://indieweb.org/Trackback
- Type: critique (fetched)
Notes:
- Trackback: a one-way request from the linker; "the linkee is not expected to do any verification that the linker
  actually has a link to the linkee"; "immediately overrun with spam", "largely abandoned due to being pretty much all
  spam". Accepting an end without checking the other end is the failure mode.
- Also cites fragile discovery (RDF inside HTML comments). No spam volume figures on the page.
- Caveat: Trackback's receiver stored a copy of the sender's claim; DNA's reader reads the claim from its store, so
  the sender is the owner's own end, not a stranger's. Spam risk depends on who can write an end in a store (D10 access).

## Claim E57

Angle: A5 two-ended links [T6]
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: IndieWeb wiki, webmention spam
- URL: https://indieweb.org/webmention_spam
- Type: critique (fetched)
Notes:
- Akismet: "almost 100% of Trackbacks and Pingbacks are spam". But in one month one site had "at least ~400x more
  comment-form spam than pingback spam".
- First native Webmention spam candidate was seen in 2018; still the only one as of July 2019. 2024: webmention.io
  rejected a spam profile that did not link the target, "the spammer is hoping webmention validation doesn't happen".
- Verification (fetch the source, check it links the target) kept spam low; a spammer can still publish a real
  link on a real spam page, so verification proves the link exists, not that it is wanted.
- Supports D4 with a rule: a receiver of an unowned end must verify against the other end before trusting. DNA's
  "either end alone is enough" has no such check in the spec.

## Claim E58

Angle: A5 two-ended links [T7]
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: W3C Webmention Recommendation
- URL: https://www.w3.org/TR/webmention/
- Type: spec (fetched)
Notes:
- Target stores a record of a mention whose evidence is the source page. Receiver "MUST perform an HTTP GET request on
  source" and require "an exact match of the target URL" before use. May re-verify later; on 410 or missing link
  "SHOULD delete the existing Webmention, or mark it as deleted". "Webmention does not maintain any state."
- So the two-ended record is explicitly a cache of the source: the source end is the home, the target end is derived and
  repairable. This answers the open question in conclusion.md (which end is the home): in Webmention, the end made by the
  party that links.
- Differs from D4: the target's record is not named from its own side ("mentioned by") and carries no independent claim.

## Claim E59

Angle: A5 two-ended links [T8]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: IndieWeb wiki, Webmention FAQ
- URL: https://indieweb.org/Webmention-faq
- Type: official docs / community wiki (fetched)
Notes:
- Webmention "by itself does not provide any new anti-spam measures"; spam is "its own issue" (Vouch extension proposed).
  Notes explicit support for updates and deletes versus Pingback. One implementation sends a mention on removal, and
  the receiver deletes its record when the source no longer links. Repair of stale ends exists but is per-implementation.
- Search summary (not fetched): one early adopter turned off his Webmention server in 2023 because of spam. Unverified.

## Claim E60

Angle: A5 two-ended links [T9]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Atwood 2006 on Trackback (cited by IndieWeb; claim relayed via search summary)
- URL: https://indieweb.org/Trackback (links to codinghorror.com post; not fetched)
Notes:
- Search summary says Atwood said in 2006 spam killed Trackback. The primary post was not fetched: unverified.

## Claim E61

Angle: A5 two-ended links [T10]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Mastodon discussion #22608, "Missing replies"
- URL: https://github.com/mastodon/mastodon/discussions/22608
- Type: issue thread (fetched)
Notes:
- Maintainer: "This is expected behavior, as Mastodon doesn't ensure it gets all replies to remote posts." Servers fetch
  the parent and self-replies. Doing more "would involve somehow subscribing to every post you may have seen" and
  "would massively increase the amount of traffic across the fediverse."
- The reply end (`inReplyTo`) lives with the author of the reply; the reverse end is lazy and incomplete. This is a
  "missing end by design" with a known cost: users see threads with holes. Matches D4's "not atomic", at the price of
  user-visible gaps. Only works because the child end is always reachable from the child.

## Claim E62

Angle: A5 two-ended links [T11]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Mastodon PR #10106, "Improved remote thread fetching"
- URL: https://github.com/mastodon/mastodon/pull/10106
- Type: issue thread (fetched)
Notes:
- Maintainer: "The `replies` collection is never going to be truly exhaustive anyway, we might exclude muted users,
  private posts, etc." Collection capped at 5 same-server replies; reviewer objected "only listing 5 of them seems
  inaccurate, without a way to indicate that there's more"; no way existed to mark a collection incomplete.
- Shows the reverse end cannot be complete when each server filters by its own access rules (cf. D10), and that no
  "this list is partial" marker existed.

## Claim E63

Angle: A5 two-ended links [T12]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Mastodon docs, "Using the network features" (fetch replies)
- URL: https://docs.joinmastodon.org/user/network/
- Type: official docs (fetched)
Notes:
- Since 4.4 an opt-in feature fetches missing replies when a post is expanded: "your server will attempt to fetch any
  replies that it does not already know about from other servers", with a cooldown, and misses followers-only posts,
  private mentions, and servers requiring authorization. Repair was done at read time from the owner end, not by
  writing the missing end. Closest production precedent for DNA's "read from source, keep no copy".
- Search summary names PR #32615 (and #34147, #34151) and `FETCH_REPLIES_ENABLED`; not fetched. Third-party tool
  FediFetcher also exists (summary only).

## Claim E64

Angle: A5 two-ended links [T13]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: W3C ActivityPub Recommendation
- URL: https://www.w3.org/TR/activitypub/
- Type: spec (fetched)
Notes:
- The fetched text defines no `replies` collection requirement; `likes` and `shares` are optional (MAY). `inReplyTo` is
  used for addressing and forwarding. Section 7.1.2 forwarding ("ghost replies") lets the original author's server
  forward a reply to its followers, under conditions, with a recursion limit.
- The spec therefore leaves the inverse end optional: either end alone is accepted, by design. Supports D4's shape
  and also why holes are expected. (Bridgy Fed issue #1739, https://github.com/snarfed/bridgy-fed/issues/1739, says
  via search summary that no major implementation fully implements reply collections; not fetched.)

## Claim E65

Angle: A5 two-ended links [T14]
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: Crossref docs, Relationships
- URL: https://www.crossref.org/documentation/schema-library/markup-guide-metadata-segments/relationships/
- Type: official docs (fetched)
Notes:
- Relation types come in reciprocal pairs (`isSupplementTo`/`isSupplementedBy`). "A bidirectional relation is automatically
  created by us when a relation is created in the deposit of one item in a pair." The depositing DOI is the
  "claimant". "The other item does not need to have its metadata directly contain the relationship."
- Either end alone is enough, and each end names the relation from its own side: very close to D4's wording. But the
  inverse is generated by a central registry (Crossref), the coordinator DNA lacks. Only DOI existence is checked
  at deposit; the page says nothing on conflicting claims.

## Claim E66

Angle: A5 two-ended links [T15]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Scholarly Kitchen, "What's Up with Data Citations?" (2018)
- URL: https://scholarlykitchen.sspnet.org/2018/05/28/whats-up-with-data-citations/
- Type: critique (fetched)
Notes:
- Dryad, which only hosts article-linked data, received 4538 packages in 2017, which "should have led to 4538 data
  citations being passed to Crossref". Crossref held "a lifetime total of 4752 data citations"; "another 4473 linkages
  ... didn't make it." Cause given: publisher incentive and process (the article was published before the dataset existed;
  authors confused). One end exists, the other never gets written.
- Comments claim ScholeXplorer offers "18 million bidirectional data-article links" (commenter claim, not verified).
- Drift cause is timing and ownership: the party who writes the second end often does not know of, or is not
  motivated to write, the first.

## Claim E67

Angle: A5 two-ended links [T16]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Van Wettere, Data Science Journal 2021, dataset affiliation in DataCite vs Scholexplorer
- URL: http://datascience.codata.org/articles/10.5334/dsj-2021-013/ (DOI 10.5334/dsj-2021-013)
- Type: paper (fetched)
Notes:
- 257 dataset DOIs from five Flemish universities. Scholexplorer found related literature for only 14; for 7 of
  those 14 the DataCite metadata lacked the publication link; Harvard Dataverse links Scholexplorer found were "not in
  DataCite" even though the Dataverse has a related-publication field. Depositors often do not record links.
- Overall missing links cannot be measured, because "their absence is nowhere registered". This is the direct
  warning for DNA: one-ended relations are invisible unless something looks from the other side.
- Caveat: small sample, one region.

## Claim E68

Angle: A5 two-ended links [T17]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Mannocci et al., curated OpenAIRE graph (ACM 2023)
- URL: https://dl.acm.org/doi/full/10.1145/3597310
- Type: paper (from search summary only, not fetched)
Notes:
- Per summary: the direction of supplement relations was often wrong. The authors replaced all `IsSupplementTo` edges on
  Zenodo datasets with `IsSupplementedBy` after manual checks. Shows the named-from-each-side vocabulary gets
  misapplied in practice (direction errors). Unverified beyond the summary.

## Claim E69

Angle: A5 two-ended links [T18]
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: NFDI4Chem, Analysis of identifier relations in Crossref and DataCite
- URL: https://nfdi4chem.pages.rwth-aachen.de/pubstandards-doi-metadata/
- Type: critique (search summary only)
Notes:
- Per summary: little use of `is-supplemented-by` in Crossref outside crystallography; CCDC alone accounts for about 962k
  DataCite `IsSupplementTo` links; some records chose a relation type but entered placeholder text instead of an
  identifier. Unverified; suggests one registry's relation use is dominated by a few bulk depositors.

## Claim E70

Angle: A5 two-ended links [T19]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Red Hat Bugzilla 584944 (See Also: one-way vs two-way)
- URL: https://bugzilla.redhat.com/show_bug.cgi?id=584944
- Type: issue thread (fetched)
Notes:
- See Also "was originally meant to reference other bugs outside of the current Bugzilla installation, so there is not a two
  way relationship similar to blocks and depends on"; the referenced bug "does not know anything about the relationship".
  Decision: two-way for local bug IDs, one-way for external; "We will use See Also for local relationships and use
  External Bugs for external relationships." Reason for no remote write: the other side may not be a Bugzilla (or not
  migrated yet).
- Search summaries of Mozilla bugs 853479, 231429 (bz-seealso proposed two-way across installations) and Red Hat
  652666 (auto-creating remote bugs rejected, product and component mappings "not maintainable") were not fetched.
- A production system that tried two-way across parties, gave it up for lack of write access and mapping, and kept
  one end.

## Claim E71

Angle: A5 two-ended links [T20]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Atlassian REST docs, Jira remote issue links
- URL: https://developer.atlassian.com/cloud/jira/platform/rest/v2/api-group-issue-remote-links/
- Type: official docs (search result; not fetched). Supporting: curie-eng/curie#4358 (design doc, search summary)
Notes:
- A remote link is stored on the Jira issue only, keyed by a `globalId`; nothing is written to the remote system. To
  get a back-reference on GitHub, integrations rely on the Jira key in the PR text; an Atlassian maintainer called
  GitHub for Jira "one way ingestion" (summary, issue 1233, not fetched). Practice: each tool holds the end it can
  write, and the integration derives the other from text. Weak evidence; no incident data.

## Claim E72

Angle: A5 two-ended links [T21]
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: GitHub cross-reference reports (github-metadata-mirror #20/#21; codecheckers testing-dev-register #261)
- URL: https://github.com/0xB10C/github-metadata-mirror/issues/20
- Type: issue thread (search summary only; no official GitHub doc found)
Notes:
- "Mentioned in" is written on the target's timeline automatically from the source's text: GitHub is the
  coordinator here (one party). Visibility depends on viewer permission: events from private repositories are hidden
  or nulled for tokens that cannot read them; a mirror leaked non-public events using a personal token. Editing or
  deleting the mention did not remove the event in one user's report (unverified).
- Relevant to D10: the reverse end's visibility is per-viewer; it belongs to the access model, not to the data.

## Claim E73

Angle: A5 two-ended links [T22]
Date: 2026-12-14
Status: contradicts
Confidence: medium
Source:
- Label: Zuul gating docs, Depends-On
- URL: https://zuul-ci.org/docs/zuul/latest/gating.html
- Type: official docs (fetched)
Notes:
- `Depends-On:` is declared on one change only ("Change A may depend on B, but B may not depend on A"), across repos
  and across Gerrit/GitHub. A one-ended relation by design, with the scheduler as the sole reader. Not a two-ended
  system; useful as the pure "one end, read by a central tool" contrast. Not searched for incidents.

## Claim E74

Angle: A6 relation vocabularies [V1]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: RFC 8288 Web Linking, sections on relation types and `rev`
- URL: https://www.rfc-editor.org/rfc/rfc8288.html
- Type: spec
Notes:
- Registered tokens plus extension URIs; Specification Required with experts biased to approve; `rev` deprecated as confusing, separate relation type preferred. Supports naming each side as its own relation. No mechanism to register inverses.

## Claim E75

Angle: A6 relation vocabularies [V2]
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: IANA Link Relations registry
- URL: https://www.iana.org/assignments/link-relations/link-relations.xhtml
- Type: official docs
Notes:
- 134 entries. Pairs are registered independently and unevenly: blocked-by has no blocks, up has no down. Only `describes` states an inverse. Shows a shared registry leaves pairs incomplete.

## Claim E76

Angle: A6 relation vocabularies [V3]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: DataCite Metadata Schema, relationType appendix
- URL: https://datacite-metadata-schema.readthedocs.io/en/4.6/appendices/appendix-1/relationType/
- Type: spec
Notes:
- About 18 reciprocal pairs plus symmetric IsIdenticalTo and unpaired IsPublishedIn. Inverses inferred, not formally declared; no rule about asserting both directions.

## Claim E77

Angle: A6 relation vocabularies [V4]
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: Crossref relationships markup guide
- URL: https://www.crossref.org/documentation/schema-library/markup-guide-metadata-segments/relationships/
- Type: official docs
Notes:
- Reciprocal vocabulary, one claimant asserts and Crossref creates the other end. Matches "either end enough" but with a central coordinator. States Crossref and DataCite interoperate on this linking. Page dated 2020.

## Claim E78

Angle: A6 relation vocabularies [V5]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Scholix schema 3.0 and framework (search results; D-Lib paper)
- URL: https://www.dlib.org/dlib/january17/burton/01burton.html
- Type: paper
Notes:
- Not fetched; from search summaries. Five core relationship names with SubType and SubTypeSchema; built over DataCite relation types. Hub-vocabulary precedent for cross-system naming.

## Claim E79

Angle: A6 relation vocabularies [V6]
Date: 2026-12-14
Status: contradicts
Confidence: high
Source:
- Label: OSLC issue 593, Inverse relationships and labels should be discoverable
- URL: https://github.com/oslc-op/oslc-specs/issues/593
- Type: issue thread
Notes:
- Open since June 2023 with no maintainer reply. No OSLC way to declare inverse pairs or inverse labels; IBM ELM uses private jrs:inverseLabel. Evidence that undeclared inverse names force private extensions.
- Correction (third pass, fetched): OSLC Core 3.0 Vocabulary (OASIS Standard) does define `oslc:inverseLabel`, "a human-readable label for the inverse of the subject property" (§5.1, §7.1.2; example `oslc_rm:validatedBy oslc:inverseLabel "validates"`), and advises a single property with an inverse label over an inverse property. The issue's sentence "there is no OSLC vocabulary for defining such inverse labels" is contradicted by the standard. What remains open is discovering inverse pairs and labels through resource shapes. See E112.

## Claim E80

Angle: A6 relation vocabularies [V7]
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: OSLC Core Links guidance (archived wiki)
- URL: https://archive.open-services.net/wiki/core/Links/index.html
- Type: spec
Notes:
- "exactly one predicate for each link type concept"; no validates/validatedBy pairs; no reliance on OWL inference; UI supplies role names. Opposite to DNA's both-ends naming. Domain vocabularies (RM 2.1) still define pairs, per search results on Linking Profiles 1.0 (not fetched).

## Claim E81

Angle: A6 relation vocabularies [V8]
Date: 2026-12-14
Status: contradicts
Confidence: high
Source:
- Label: Atlassian KB, How to merge issue link types
- URL: https://support.atlassian.com/jira/kb/how-to-merge-issue-link-types/
- Type: official docs
Notes:
- Admin-defined link types accumulate duplicates; types that read in opposite directions need a direct database update swapping source and destination before merging. Documented drift from store-local naming. No counts of types per instance.

## Claim E82

Angle: A6 relation vocabularies [V9]
Date: 2026-12-14
Status: contradicts
Confidence: high
Source:
- Label: Atlassian developer blog, Jira issue linking model
- URL: https://www.atlassian.com/blog/developer/jira-issue-linking-model
- Type: builder write-up
Notes:
- Direction semantics "only interpretable at the user interface level and not at the API level"; admins can swap labels so integrations cannot rely on them; author hard-coded an invert flag per type. Shows the cost when inverse names are admin text and not part of the relation identity.

## Claim E83

Angle: A6 relation vocabularies [V10]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Backstage well-known relations and extending the model
- URL: https://backstage.io/docs/features/software-catalog/well-known-relations/
- Type: official docs
Notes:
- Seven well-known pairs, "non-exhaustive". Companion page (https://backstage.io/docs/features/software-catalog/extending-the-model/, fetched) says custom relations need no backend change, no namespacing scheme exists, prefix them to avoid clashes (example myCompany-maintainerOf plus myCompany-maintainedBy), and inverses are emitted from declared relation pairs.

## Claim E84

Angle: A6 relation vocabularies [V11]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: SKOS Reference, section 8.3
- URL: https://www.w3.org/TR/skos-reference/
- Type: spec
Notes:
- skos:narrower owl:inverseOf skos:broader; skos:related symmetric; one assertion entails the other. Needs an inference step DNA does not assume.

## Claim E85

Angle: A6 relation vocabularies [V12]
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: DCMI Metadata Terms
- URL: https://www.dublincore.org/specifications/dublin-core/dcmi-terms/
- Type: spec
Notes:
- Ten paired terms; inverse stated only in prose comment, no formal attribute, no guidance on asserting both. First 100000 characters read.

## Claim E86

Angle: A6 relation vocabularies [V13]
Date: 2026-12-14
Status: supports
Confidence: low
Source:
- Label: schema.org isPartOf / hasPart; Baskauf blog on inverse properties (search results only)
- URL: https://schema.org/isPartOf
- Type: official docs
Notes:
- Not fetched. Lists Inverse-property pairs. Blog (http://baskauf.blogspot.com/2015/07/shiny-new-toys-2-inverse-properties.html) states the cost: without inference, producers assert redundant triples or consumers write complex queries.

## Claim E87

Angle: A6 relation vocabularies [V14]
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: GitHub Docs, creating issue dependencies
- URL: https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/creating-issue-dependencies
- Type: official docs
Notes:
- Fetched: only "blocked by" and "blocking", both names shown per issue. Docs do not say whether both ends are stored. REST write-only-blocked_by detail comes from third-party issue threads (search only).

## Claim E88

Angle: A6 relation vocabularies [V15]
Date: 2026-12-14
Status: supports
Confidence: low
Source:
- Label: Linear relations as seen in third-party SDK/CLI repos (no official doc found)
- URL: https://github.com/bitcomplete/bb-plugins/pull/102
- Type: builder write-up
Notes:
- Not fetched. Three stored types (blocks, related, duplicate); "blocked by" is blocks with endpoints swapped; read via inverseRelations. A related tool bug came from checking only one side.

## Claim E89

Angle: A7 gaps [G1]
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

## Claim E90

Angle: A7 gaps [G2]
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

## Claim E91

Angle: A7 gaps [G3]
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

## Claim E92

Angle: A7 gaps [G4]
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

## Claim E93

Angle: A7 gaps [G5]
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

## Claim E94

Angle: A7 gaps [G6]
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

## Claim E95

Angle: A7 gaps [G7]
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

## Claim E96

Angle: A7 gaps [G8]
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

## Claim E97

Angle: A7 gaps [G9]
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

## Claim E98

Angle: A7 gaps [G10]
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

## Claim E99

Angle: A7 gaps [G11]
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

## Claim E100

Angle: A7 gaps [G12]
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

## Claim E101

Angle: A7 gaps [G13]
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

## Claim E102

Angle: A7 gaps [G14]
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

## Claim E103

Angle: A7 gaps [G15]
Date: 2026-12-14
Status: contradicts
Confidence: low
Source:
- Label: "On Explicit Provenance Management in RDF/S Graphs" (USENIX TaPP)
- URL: https://www.usenix.org/legacyurl/explicit-provenance-management-rdfs-graphs
- Type: paper (search summary only)
Notes:
- Argues that named graphs alone cannot capture provenance once RDFS inference and updates are involved, because an inferred triple has shared origin across sources. DNA keeps no copies and infers nothing, so it avoids this by design, but a composed read-time view that joins two stores' facts has the same shared-origin question.

## Claim E104

Angle: A7 gaps [G16]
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

## Claim E105

Angle: A7 gaps [G17]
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

## Claim E106

Angle: A7 gaps [G18]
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

## Claim E107

Angle: A7 gaps [G19]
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

## Claim E108

Angle: A7 gaps [G20]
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

## Claim E109

Angle: A8 adversarially verified pass [W-F8]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Raad et al., The sameAs Problem: a survey on identity management in the Web of Data (2019), citing Halpin et al. 2010 and Beek et al., sameAs.cc (ESWC 2018)
- URL: https://arxiv.org/pdf/1907.10528
- Type: paper (fetched)
Notes:
- "In absence of a central naming authority in the Web of Data, it is unavoidable for the same real-world entity to be denoted by different names." owl:sameAs makes the names fully interchangeable, so every statement about one holds for the other.
- Measured error: estimates of 2.8% to 20% of owl:sameAs links being wrong (studies from 2010 to 2012, still cited). In sameAs.cc's transitive closure the largest equivalence class had 177,794 members and included Albert Einstein and countries of the world.
- Bears on D6 and D8: DNA's aliases and "superseded by" links should not be closed transitively as full identity. DNA's aliases come from the owning store's own move records, so they are less exposed than third-party sameAs assertions; applying the error rates to DNA is our inference.
- Votes: identity-semantics part 1-1, error-cascade part 3-0.

## Claim E110

Angle: A8 adversarially verified pass [W-F9]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Raad et al., The sameAs Problem (2019), section on detecting erroneous identity links
- URL: https://arxiv.org/pdf/1907.10528
- Type: paper (fetched)
Notes:
- Detection methods fall into three kinds: inconsistency-based, content-based and network-based. "All existing approaches made some trade-off, either less precision, less recall, or less scalable." Raad et al. 2018 (network-based) reached 93% recall at 40% to 73% precision; OAEI link-discovery tools scored 67% to 86% precision.
- Bears on the spec's open question on semantic uniqueness (detecting a duplicate before merging). The survey targets wrong identity links; finding semantic duplicates among DNA datums is closer to entity resolution. It predates LLM-based entity resolution.
- Vote 2-1.

## Claim E111

Angle: A8 adversarially verified pass [W-F6]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Comunica, Link Traversal-based Query Processing research page (Taelman et al., SolidBench)
- URL: https://comunica.dev/research/link_traversal/
- Type: official docs (fetched)
Notes:
- LTQP "enables querying over an interlinked set of Linked Data documents by following links between them", discovering sources during execution with no preloaded central copy (Hartig et al., ISWC 2009, HT 2012). Precedent for D1's views composed at read time.
- On SolidBench, generic traversal failed: cNone and cMatch 0%, cAll 3.13% with timeouts. cMatch with Solid-specific discovery (LDP containers, type index) reached 99.14%, but only on simple queries; cAll-solid reached 17.4%.
- Lesson for DNA (our analogy): composing views across stores needs discovery written for each store. LTQP keeps a temporary query-local cache and follows one-directional links.
- Votes 3-0 and 2-1.

## Claim E112

Angle: A8 adversarially verified pass [W-F3]
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: OSLC Linking Profiles 1.0 and OSLC Core 3.0 Vocabulary
- URL: https://docs.oasis-open-projects.org/oslc-op/linking-profiles/v1.0/linking-profiles-v1.0.pdf and https://docs.oasis-open-projects.org/oslc-op/core/v3.0/os/core-vocab.html
- Type: spec (fetched)
Notes:
- Linking Profiles publishes paired predicates, a primary one for the owning domain and a secondary one for the target: `oslc_cm:implementsRequirement` / `oslc_rm:implementedBy`, `oslc_qm:validatesRequirement` / `oslc_rm:validatedBy`. This confirms E80's unfetched note that domain vocabularies define pairs.
- Core 3.0 defines `oslc:inverseLabel`, which names the reverse direction without storing an inverse property, and says "it is good practice to avoid the creation of inverse properties since it creates redundant information". Corrects E79. Parallels DNA's paired names ("split into" / "split from"), but OSLC stores one end only.
- Votes 2-0 and 3-0.

## Claim E113

Angle: A8 adversarially verified pass [W-F2]
Date: 2026-12-14
Status: contradicts
Confidence: medium
Source:
- Label: SodiusWillert, Demystifying link discovery with global configuration
- URL: https://docs.sodiuswillert.com/oslc-connect/latest/demystifying-link-discovery-with-global-configurat
- Type: official docs (fetched)
Notes:
- IBM ELM's Link Index Provider (LDX) is fed by OSLC Tracked Resource Sets and "constantly polls the data sources (roughly once a minute) and updates its index accordingly." Adds detail to E28 and E29: OSLC finds the other end of a link through a central index that lags by about a minute.
- In OSLC a link stored on one end is the intended state, not a fault. LDM detects such links but writes no missing end, so it is prior art for detecting, not repairing, the spec's one-ended relations, and it is the central derived copy D1 and D9 forbid.
- Votes 2-1, 2-1, 3-0.

## Claim E114

Angle: A8 adversarially verified pass [W-F7]
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: W3C Linked Data Notifications (Recommendation, May 2017)
- URL: https://www.w3.org/TR/2017/CR-ldn-20170223/
- Type: spec (fetched)
Notes:
- "Any resource can advertise a receiving endpoint (Inbox)"; senders "MUST deliver through a POST request to the Inbox URL". Senders, receivers and consumers can run on different stacks. A hub-free way for one end of a relation to tell the other end about it.
- Limits for repairing D4's one-ended relations: the receiver is not required to record the relation, there is no retry or reconciliation, and GitHub or Asana offer no Inbox. The receiver stores the notification itself, so the parallel with D1 is about topology only. Verifiers judged Webmention (E56–E60), which verifies the source link, the closer analogue.
- Votes 3-0 and 3-0.

## Claim E115

Angle: A8 adversarially verified pass [W-F5]
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: Solid Data Space (SDS), WWW '23 Companion
- URL: https://dl.acm.org/doi/fullHtml/10.1145/3543873.3587616
- Type: paper (abstract and snippets only; ACM returned 403)
Notes:
- Dataspaces built on Solid pods form one connected network without a new central platform; Solid "contributes a uniform interface for data access". Shares D1's lack of a central store, but every store must speak Solid/LDP/RDF, whereas DNA adapts to each store's native API and native ID.
- A stronger claim that SDS matches D9 ("each fact has one home") was refuted 0-3.
