# Evidence
Merged from the four angle reports (angles/*.md). Original IDs kept in brackets.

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
