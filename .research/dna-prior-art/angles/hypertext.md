# Prior art for DNA: hypertext systems and personal information management

Date: 2026-12-14. Method: WebSearch summaries plus WebFetch of a few pages. Several fetches failed (Wikipedia 404s, two PDFs unreadable, one 403). Where a URL is cited only from a search result and I did not read the page body myself, it is marked "search-confirmed". Nothing below is from memory alone unless marked "unverified".

## Headline

No system found matches DNA as a whole. The nearest ancestors are open hypermedia (links held outside content, with referential-integrity trouble), Hyper-G (bidirectional links kept consistent by servers), Placeless Documents (per-user properties on a shared document), and the Notion/Fibery/Anytype family (named relation fields on both ends, relations as objects). The DNA choices with the least precedent are D1 (read from source, keep no copy, spanning heterogeneous stores) and D4 (non-atomic, each end in its own store, either end enough). The strongest practical warning comes from NEPOMUK (data stored twice, slow, abandoned) and from Microcosm and Hyper-G (the integrity cost when links live apart from content).

## Candidates

### 1. Dexter Hypertext Reference Model (Halasz and Schwartz, 1990 NIST workshop; CACM 1994)
URL (search-confirmed): https://www.researchgate.net/publication/259180054_The_Dexter_Hypertext_Reference_Model ; summary page https://mprove.de/visionreality/text/2.2.2_dexter.html
- D3 matches: links are components in the storage layer, with unique IDs; a link names two or more endpoint specifiers (n-ary). Links are not reified as "a datum with a type in someone else's store", but they are first-class entities.
- D5 partial: composite components exist, and trails/paths/tours are expressed as links with more than two specifiers. Hierarchy is not identity, but Dexter does not say so.
- D6 partial: components have unique IDs, and a resolver turns component specifications into IDs. This is an indirection like DNA's handle versus identity.
- D1/D4 contradicts or is silent: Dexter assumes one storage layer. It has no two-ended, two-store recording.
- Difference that matters: Dexter is a reference model for one hypertext system. It does not address a network spanning heterogeneous owner stores. A published follow-up proposes changes because of weaknesses in how Dexter handles links and anchors (named in the search result; I did not read it).

### 2. Microcosm (Southampton: Hall, Davis, Hutchings; late 1980s to 1990s)
URLs (search-confirmed): https://www.researchgate.net/publication/37530031_MICROCOSM_An_Open_Hypermedia_Environment_for_Information_Integration ; Davis thesis https://www.southampton.ac.uk/~hcd/hcd_PHD.pdf (WebFetch returned 403; content known from search summary only)
- D3 matches: links are first-class and held in separate linkbases. Documents stay in native format and are not modified. The linkbase can be examined as one thing.
- D1 partial: heterogeneous documents are integrated without copying them into one store. The link database is a single store, though.
- D6 partial/contradicts: every document gets a unique ID in a document database, so a move or rename is recorded once and all links stay valid. DNA instead adds an alias per move and has no central registry.
- D4 contradicts: links are held in one place only. There are no two ends in two stores.
- Reported problems (important): the Microcosm team named the "editing problem" and the "dangling link problem". Anchors are specified as byte offsets into the document, so an outside edit breaks them. Versioning gets tangled into the same problem. Remedies were a link-aware editor, "the entirely open but possibly inconsistent solution", or making shared resources read-only. This bears on DNA's "either end can be edited from outside; not atomic".

### 3. Hyper-G / HyperWave (Maurer's group, Graz; Andrews, Kappe, Maurer 1995)
URL (fetched): https://www.jucs.org/jucs_1_4/the_hyper_g_network/Andrews_K.html
- D3 matches: links live in a separate link database, not inside documents, and can attach to read-only documents.
- D4 partial (closest to DNA's both-ends idea, but opposite on atomicity): all links are bidirectional ("Links can be followed backwards"). The server maintains link consistency automatically, including across servers. Servers exchange link changes by a flooding algorithm (Kappe's referential-integrity paper, cited by file name only). Multi-server consistency is guaranteed by the system, where DNA tolerates a missing end.
- D5 matches: a collection can belong to more than one parent collection, and collections can span servers. Links give a second, independent structuring mechanism, so hierarchy is one view among others. Search-confirmed through the same paper and https://mprove.de/visionreality/text/2.1.15_hyperg.html
- D1 partial: collections give a single view across servers. But documents are replicated and cached between servers, which DNA's "keep no copy" forbids.
- Reported cost: a Southampton thesis (reported in the search summary, unverified against the primary text) says consistency worked only if all updates went through Hyper-G. That is a closed-world assumption DNA does not make.
- Difference that matters: Hyper-G gets consistency by owning the store. DNA assumes it does not own the stores, so it moves consistency to the reader ("present if either end records it").

### 4. Chimera (Anderson, Taylor, Whitehead; ECHT 1994)
URL (search-confirmed): https://home.cs.colorado.edu/~kena/classes/6448/f98/papers/ECHT94.pdf
- D3 matches: n-ary links, anchors, views; the "hyperweb" is stored separately from content.
- D1 partial: a link server for heterogeneous tools, but the link store is the server's own.
- Reported problem: the Chimera/HyperDisco interoperability experiment "turned out to be more complex than anticipated" because the two systems had different architectures (link server versus open hyperbase). Position paper: https://www.ics.uci.edu/~ejw/hidden/pos_paper.html. This is evidence that interop across relation stores is hard, which bears on DNA's "relation spelled by each store's convention" and the open question of a shared vocabulary.

### 5. Xanadu / Xanalogical structure (Ted Nelson; ACM Computing Surveys 1999)
URL (fetched via search, mirrored): https://xanadu.com.au/ted/XUsurvey/xuDation.html ; also https://xanadu.net/NOWMORETHANEVER/XuSum99.html
- D3 matches strongly: links are separate units laid over content ("overlays"), so they can be profuse, overlapping, bidirectional, and made by many people without coordination. Nelson contrasts this with embedded HTML links.
- D4 partial: two-way links that stay in place as documents change. In Xanadu both ends are one link object, not two recorded ends.
- D6 contradicts: addressing is permanent and structural (stable istream addresses), where DNA uses store plus native ID plus aliases and accepts that native IDs move.
- D8 partial: Xanadu's "deep versioning and re-use" keeps the original and relates the new, via transclusion. It is a stronger mechanism than DNA's "split from".
- Difference that matters: Xanadu needs one global addressing and storage system. It was never completed in that form (critique: "Code and Critique: Ted Nelson's Project Xanadu and the Politics of New Media", https://www.researchgate.net/publication/372252990_Code_and_Critique_Ted_Nelson's_Project_Xanadu_and_the_Politics_of_New_Media, search-confirmed, not read).

### 6. ZigZag / zzstructure (Nelson, 1981 onward; patent expired 2019)
URL (fetched): https://en.wikipedia.org/wiki/ZigZag_(software)
- D5 matches in spirit: cells have at most one positive and one negative neighbour per dimension, so a dimension is a list read in two directions. Any hierarchy or order is a view you pivot into. This resembles "groups and ordered lists are views over relations".
- D4 partial: each connection is traversable from both ends, as "next"/"previous" pairs. It is a single structure, not two stores.
- D3: relations are a fixed kind (one link per dimension), not datums with their own information. Contradicts reification.

### 7. NLS / Augment (Engelbart, 1962, 1968, 1995)
URLs (search-confirmed): https://www.dougengelbart.org/content/view/138/ (1962); https://dougengelbart.org/content/view/376/ (1995)
- D5 matches: structure is addressed and manipulated as statements in a hierarchy, with viewspecs choosing level clipping, filtering and regrouping. Links can carry viewspecs. Hierarchy is a presentation choice.
- D3 matches: the 1995 paper says "meta-level referencing (addresses on links themselves)" lets people comment on links. This is close to reification.
- D6 contradicts as a warning: statement numbers (position in the outline) are identity, and the 1968 paper notes numbers change on edit, so links can use a name instead. This is the identity-from-hierarchy mistake DNA rejects (spec "Identity").

### 8. NEPOMUK / PIMO / gnowsis (EU project 2006-2008; Sauermann, Sintek, DFKI; OSCAF spec 2013)
URLs (search-confirmed): https://www.semanticdesktop.org/ontologies/2007/11/01/pimo/ ; http://www.dfki.uni-kl.de/~sauermann/2006/01-pimo-report/pimOntologyLanguageReport.html ; https://en.wikipedia.org/wiki/NEPOMUK_(software)
- D1 matches the intent: the personal information model describes a layer of "things" above native resources (files, mail), which keep their own URIs and stay in their own applications. A data wrapper extracts metadata from sources.
- D7 matches: PIMO concepts are the user's subjective view, in a namespace bound to the person. A native resource can be related to several PIMO things. This is close to "perceived types recorded by a consumer".
- D6 partial: native resources use "a URI that fits best" (file://, message-id, IMAP URI), unique on the desktop. This is close to store plus native ID.
- D1 contradicts in practice: the Data Wrapper copies metadata into a central triple store.
- Reported problems (most relevant practical evidence): KDE dropped Nepomuk for Baloo in 4.13 (2014). Handa's post names poor performance of the Virtuoso RDF store and data stored twice: email in Akonadi, again in Virtuoso, again in its index. https://mail.kde.org/pipermail/nepomuk/2013-December/004858.html (search-confirmed). This supports DNA's "write through, keep no copy", and shows what happens when a semantic layer duplicates the source. Baloo then dropped relations entirely and kept only file search (SEN Labs essay, https://senlabs.substack.com/p/introduction, search-confirmed, secondary).

### 9. Placeless Documents (Xerox PARC; Dourish, Edwards, LaMarca et al.; ACM TOIS 2000)
URL (search-confirmed; PDF unreadable in fetch): https://www.dourish.com/publications/2000/tois-placeless.pdf ; usage lessons https://www.dourish.com/publications/2002/jcscw-appropriation.pdf (section titles only read: "Universal and Personal Properties", "Organising Information")
- D7 matches closely: documents are organised by properties instead of location. Each user can attach personal properties to a shared document, kept apart from universal ones, so consumers classify without changing the owner's version. The paper says system is called Placeless because it does not manage documents by where they are stored.
- D5 matches: location (folders) is not the organising principle. A patent family from the same work uses "abstract documents" to rebuild hierarchy from properties (https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/6430575, search-confirmed).
- D1 partial: content is read from existing repositories through active properties. The properties themselves sit in the Placeless store, so the "one network over many stores" is one-sided.
- Reported use: the system was in daily use for about two years (Dourish 2002). I could not read what went wrong, so no problem evidence from this source.

### 10. Haystack (MIT, Karger; Adar, Karger, Stein 1999; Huynh, Karger, Quan 2002)
URL (search-confirmed): https://people.csail.mit.edu/karger/Papers/desktopchapter.pdf ; https://haystack.csail.mit.edu/papers/sww02.pdf
- D3 matches: RDF as the data model, so relations are first-class, and users define their own properties and relationships.
- D7 matches: users define their own classes and properties, so types are per-user. This is "perceived types".
- D5 partial: collections and queries are objects. Views are specified in RDF too.
- D1 contradicts: Haystack ingests into its own RDF store.
- Difference: the aim is per-user flexibility inside one store. DNA adds the ownership split (one owner type, many perceived types).

### 11. Semantic file system (Gifford, Jouvelot, Sheldon, O'Toole; SOSP 1991)
URL (search-confirmed): https://www.cs.cornell.edu/people/egs/615/sfs.pdf
- D5 matches: virtual directories are queries over extracted attributes, so a directory hierarchy is a view. Files stay in an ordinary file system. Transducers derive the attributes.
- D1/D9 partial: reads from source, with a derived index. Attributes are extracted, not recorded by a person, which is the opposite of DNA's explicit relations (principle 2: "never inferred").

### 12. Lotus Agenda (Kapor, Belove, Kaplan; CACM 1990)
URL (search-confirmed): https://dl.acm.org/doi/pdf/10.1145/79204.79212 ; text copy https://waxandwane.org/beeswax/agenda/article1.html
- D5 partial: items are assigned to categories in a hierarchy, and views are grids of items by categories. Hierarchy is a view of assignment.
- D7 partial: categories are user-made classification of free-form items. They are not recorded as relations owned by the consumer.
- D3 contradicts: an assignment is a plain membership with no information of its own.

### 13. Tana supertags
URL (search-confirmed): https://tana.inc/docs/supertags
- D7 partial: a node can carry several supertags, and fields from each merge. Supertags can extend others (inheritance). The tag is on the node and edited by whoever edits it. There is no separate owner type, so it differs from DNA, which keeps the owner's type apart from consumers' types.
- D3 partial: fields of type reference link to other nodes. A relation with its own information has to be modelled as a node, which matches the "relation as a datum" idea but is by convention.

### 14. Notion two-way relation properties
URL (fetched via search): https://www.notion.com/help/relations-and-rollups
- D4 closest product match for naming each end: toggle "Show on [related database]" and Notion creates a property on both databases, you name the matching one, and "edits work both ways". The API calls this `single_property` or `dual_property`.
- Difference that matters: one store, and Notion keeps the two ends in sync atomically. Duplicating a database converts the relation to one-way. Both ends are materialised, so the doubly-linked-list idea holds, but consistency is a platform guarantee, not a reader rule.

### 15. Fibery relations
URL (search-confirmed): https://developers.fibery.com/api-reference/mcp-tool-reference ; user guide field API https://the.fibery.io/@public/User_Guide/Guide/Field-API-263
- D4 matches the naming part exactly: one relation creates a field on each side, each named separately (`name` and `relationFieldName`), tied together by a shared UUID in `meta.fibery/relation`. Self-relations get two fields such as "blocks" and "blocked by".
- Difference: same as Notion. The pairing and sync are system-enforced inside one workspace.

### 16. Anytype
URL (search-confirmed, community and blog only; no official docs read): https://community.anytype.io/t/latest-feedback-about-some-significant-drawbacks/10416 ; https://community.fibery.io/t/anytype-interesting-app-concept-for-pkm-and-teamwork/2085
- D3 matches: "everything is an object", and relations and types are objects too (per community descriptions).
- D7 partial: types are objects, and objects can carry relations to them.
- Reported problem: critics say "everything is an object" is stretched too far ("Relation is an object itself. It's not intuitive"), and users ask to restrict which types a relation can point to. These are low-quality sources, so treat as weak evidence.

### 17. Obsidian backlinks
URL (fetched via search): https://obsidian.md/help/plugins/backlinks
- D4 contradicts: a backlink is computed from links in other files and is not recorded at the target. DNA records both ends and accepts either alone. Obsidian shows that one-sided recording plus a computed reverse index is the dominant PKM choice. Obsidian's reverse index lives in a metadata cache that can be rebuilt (secondary sources only, DeepWiki).
- "Unlinked mentions" are inferred from names and aliases, which DNA's "never inferred" excludes.

## Features with little or no hypertext precedent
- D2 (a datum holds only information about itself): nothing close found in this angle. Dexter and Hyper-G keep links out of nodes, but not as a stated principle about information ownership.
- D9 (another store holds a fact a store lacks): no direct hypertext precedent. Microcosm and Hyper-G store links in a separate database because documents are read-only or foreign, a partial analogue.
- D10 (context equals the store's access-control unit): not covered by anything found here.

## Evidence entries (IDs to be renumbered)

## Claim H1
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

## Claim H2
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

## Claim H3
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

## Claim H4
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

## Claim H5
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

## Claim H6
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

## Claim H7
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

## Claim H8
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

## Claim H9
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

## Claim H10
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

## Claim H11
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

## Claim H12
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

## Claim H13
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: Anytype community threads
- URL: https://community.anytype.io/t/latest-feedback-about-some-significant-drawbacks/10416
- Type: issue thread
Notes:
- Users describe relations and types as objects; some call "everything is an object" over-stretched and ask to restrict allowed target types. Weak, user-forum evidence on reifying relations (D3). I found no official Anytype docs in these searches.

## Not covered
- Ink & Switch local-first essays: not searched; I judged them marginal to D3/D4/D5/D7/D8.
- Roam backlinks: not searched separately (treated with Obsidian).
- Kappe's "A Scalable Architecture for Maintaining Referential Integrity in Distributed Information Systems" (Hyper-G p-flood): cited by file name in the Hyper-G paper; not located or read. It is the best primary source on D4-style cross-server consistency.
- Hypertext Wikipedia pages for Dexter, open hypermedia, Hyperwave and Xanadu returned 404 or redirected wrongly, so none are cited.
- No hypertext precedent found for D8 (split/merge as relations) beyond Xanadu's versioning and transclusion. Worth a separate search on version-control and wiki splitting if the owner wants it.
