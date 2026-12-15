# Prior art for DNA: data modeling theory and role/type theory

Date: 2026-12-14. Method: web search plus page fetches. Several ACM pages returned 403 on fetch, and a PDF fetch of Steimann returned binary. For those, the confirmation is a search-result listing of the URL and the paper's metadata, not a read of the full text. Anything marked "unverified" is from memory or from an uncited snippet.

## Top 5 closest matches

1. Williams, associative model of data (links whose source/target can be links): D3, partly D2.
2. Steimann 2000 and Guarino/Welty OntoClean (role types depend on a relationship, natural types carry identity): D7 almost exactly.
3. HyperGraphDB and OpenCog AtomSpace (links are atoms, so a relation is a first-class datum): D3.
4. Object-Role Modeling (attribute-free, every fact is a relationship, nesting): D2, D3.
5. Harrison and Ossher, subject-oriented programming (an object has no single ontology, each subject has its own view): D7, D5.

Alexander, "A City is Not a Tree", is the best statement of the argument behind D5. Chen's ER model is the origin of D3's "relationships carry attributes".

## Candidates

### 1. Chen, entity-relationship model (1976)
- Peter P. S. Chen, "The Entity-Relationship Model: Toward a Unified View of Data", ACM TODS 1(1), 9-36, March 1976. https://dl.acm.org/doi/10.1145/320434.320440 (confirmed via search listing; the fetch got 403). Free copy: https://www.csc.lsu.edu/~chen/pdf/erd-5-pages.pdf
- D3: partial match. Chen says "relationships also have attributes", and that this is important for the semantics and functional dependencies. He also notes that one person's entity (marriage) is another's relationship. DNA's rule that a relation carrying information becomes a datum is the same observation, taken one step further: Chen keeps relationship and entity as separate kinds, DNA does not.
- D2: partial match. In ER, a fact about two entities lives on the relationship, not on either entity.
- Differs: ER is a schema design tool for one database. It has no cross-store identity, no two-ended recording and no perceived types. Entity and relationship stay two different kinds of thing.

### 2. Williams, associative model of data (2000s)
- Simon Williams, book "The Associative Model of Data" (Lazy Software), US patent 6,735,593 B1. https://patents.google.com/patent/US6735593 (turned up in search; I did not fetch the full text). A secondary source, Homan and Kovacs, IACIS 2009: https://iacis.org/iis/2009/P2009_1301.pdf
- D3: strong match. The model has two structures, items and links. A link has source, verb and target, and "each of the three ... may be either a link or an item". Example: flight BA1234 arrived at Heathrow (link 1), link 1 on 12-Dec-05 (link 2), link 2 at 10:25 (link 3). A fact about a fact is just another link.
- D2: partial match. Items hold only identity and name and type. Everything else is a link.
- D4: contradicts in effect. A link is stored once, with one verb. Williams' model has a source-side and target-side verb pair, but it is one record, not two ends in two stores (this is from the patent text as summarized; unverified in detail).
- Deletion is itself a link (a "stop link" whose source is the deleted link), so history is kept, unlike DNA's "write through, keep no copy".
- Differs: one database, a single store owns the links. The patent says an associative database can be stored in just two relations. DNA has no such central store.
- Practice: the commercial product (Sentences) did not survive as a mainstream product (unverified, from memory). I found no postmortem.

### 3. Object-Role Modeling (Halpin)
- Terry Halpin, ORM / NIAM. "ORM 2" paper: https://www.orm.net/pdf/ORM2.pdf (listed in search, snippet read). Book: Object-Role Modeling Fundamentals, Technics 2015.
- D2: strong match. ORM is "attribute-free": all elementary facts are treated as relationships, and grouping facts into attribute-based structures (classes, tables) is treated as an implementation concern. This is the closest formal statement of "a datum holds only information about itself".
- D3: strong match. Objectification (nesting) turns a fact type into an object that can take part in further facts. This is DNA's "a relation that carries information is itself a datum".
- D7: partial match. Roles in ORM are the places a type takes in a fact type, so a role belongs to the relation, not to the object. This is the same direction as DNA's "a role holds only along one relation".
- Differs: ORM claims greater semantic stability for attribute-free schemas but admits diagrams are larger. DNA does not fully go attribute-free; a datum still has its own information. ORM is a conceptual design method with mapping to relational schemas, not an architecture across live stores.

### 4. HyperGraphDB (Iordanov, 2010)
- Borislav Iordanov, "HyperGraphDB: A Generalized Graph Database", WAIM 2010 workshops, LNCS 6185, 25-36. https://link.springer.com/chapter/10.1007/978-3-642-16720-1_3 ; full text https://www.ime.usp.br/~jmstern/wp-content/uploads/2020/04/Iordanov00.pdf (found in search; abstract read).
- D3: strong match. The basic unit is the atom, with a target set; atoms of arity 0 are nodes and arity above 0 are links. Hyperedges can contain hyperedges, which "automatically reifies every entity" and removes the usual difficulty with higher-order relationships.
- D2: partial match. n-ary links hold information about two or more atoms. Atoms have separate values.
- Differs: one embedded database, with local indexes (incidence index maps an atom to the links pointing at it). That is the cheap-lookup job D4's second end does in DNA, but done by an index, not by writing the relation into each end. No cross-store identity.

### 5. OpenCog AtomSpace
- OpenCog wiki, "Link": https://wiki.opencog.org/w/Link and https://wiki.opencog.org/w/AtomSpace (search snippets read).
- D3: strong match. Links and nodes are both atoms. Links can hold other links. Links are immutable and identified by type plus outgoing set. Information about a link (truth value, weights) goes in Values attached to the atom.
- D2: partial. Atoms hold structure only; the data lives in attached key-value Values. Close to "a datum's own information is separate from its relations".
- D9: partial analogue. Values give each atom its own store of facts, separate from the structure.
- Differs: one in-memory or database-backed space, uniqueness by content ("identical links become the same link"). DNA chose identity by store plus native ID and explicitly dropped content IDs (spec, "Identity"). AtomSpace shows the cost of content identity: a link cannot change its outgoing set, so edits mean new atoms.

### 6. Datomic fact model
- Official docs: https://docs.datomic.com/datomic-overview.html and https://docs.datomic.com/transactions/model.html (found via search, snippets read).
- D2/D3: partial. The datom is entity, attribute, value, transaction, added. A relationship is a ref attribute whose value is another entity id. A ref datom itself cannot carry attributes. To say something about a relationship you make an entity for it. Datomic reifies transactions, so you can attach facts to the tx, not to a single datom. I did not find a docs page that states the "cannot attach to a datom" point; it follows from the five-tuple shape (unverified as stated).
- D9: partial match. "Each fact has one home" resembles Datomic's single universal relation of facts, though Datomic keeps all history and DNA keeps none.
- D1/D4: contradicts. One logical database, one writer, and a relation lives once. Reverse lookup is by the VAET index, not a second recorded end.

### 7. Property graphs vs RDF and edge properties
- Lassila (W3C RDF-star WG), 2024 mailing list post: https://lists.w3.org/Archives/Public/public-rdf-star-wg/2024Apr/0019.html ; "Translating RDF 1.2 Graphs to Property Graphs", https://arxiv.org/pdf/2610.33499 (search snippets read; not fetched).
- D3: relevant evidence on practice. RDF has no edge properties, so classic reification costs four extra triples and does not assert the triple. RDF-star and RDF 1.2 added "reifiers" so a statement can be named and described. The report says the correspondence between reifiers and triple terms is many to many, and whether a triple term is asserted is independent of whether it is reified.
- Practical lesson for DNA: the choice between "edge with properties" (property graph) and "relation as a node" (DNA, associative, HyperGraphDB) is a long-running tension. Reified statements are awkward to query, and the practitioner guide I found says triple terms have no URI of their own. DNA's choice (a relation that carries information gets a datum with its own identity) avoids the anonymous-term problem but means every informative relation needs a home in some store.

### 8. Subject-oriented programming (Harrison and Ossher, 1993)
- William Harrison and Harold Ossher, "Subject-oriented programming: a critique of pure objects", OOPSLA '93, 411-428. https://dl.acm.org/doi/10.1145/165854.165932 (confirmed via search; the fetch got 403).
- D7: strong conceptual match. Objects "don't exist in just a single place in a single ontology." The example is a Tree shared by a Woodcutter subject and a Bird subject, each with its own view. DNA's perceived types, recorded by the consumer, are the data-level version of subjects.
- D5: partial. The paper attacks inheritance as a single is-a tree.
- Differs: SOP composes subjects into one program with composition rules (Hyper/J). DNA keeps perceived types as relations in the consumer's own store and has no composition step.
- Practice: Ossher in a CACM interview warned that "overzealous separation can lead to so many modules that their relationships become obscure" (https://cacm.acm.org/research/discussing-aspects-of-aop/, snippet only). The Hyper/J successor added a priority ordering to resolve conflicting composition rules (Wikipedia, https://en.wikipedia.org/wiki/Subject-oriented_programming; the page is flagged as relying on its own sources). Risk for DNA: many consumers each adding perceived types can make the set of types hard to follow, and DNA has no conflict rule because consumers do not compose.

### 9. Role modeling: Steimann, Guarino/Welty, Kuhn et al.
- Friedrich Steimann, "On the representation of roles in object-oriented and conceptual modelling", Data & Knowledge Engineering 35(1), 2000. https://www.fernuni-hagen.de/ps/pubs/DKE-35-1.pdf (URL exists and returned a 308 KB PDF; text could not be read, so the points below come from search summaries and are partly from his 2003 and 2001 follow-ups).
- D7: strongest match in the literature.
  - Steimann/Siberski/Kuhne 2003 definition (via search summary, not read in the original): a role type is one where belonging to the type requires engaging in a relationship, and entering or leaving it does not change the object's identity. A natural type is independent of any relationship, and leaving it loses identity. This matches DNA's split: the owner's type is the natural type, a perceived type or role along one relation is the role type.
  - Steimann 2000 criticizes treating role types as subtypes of natural types, because natural and role types then share one hierarchy. DNA reaches the same conclusion from another direction: "Inheritance belongs to the owner's type. Every other classification is a perceived type."
  - Steimann's "roles depend on relationships" and DNA's "a role that holds only along one relation" are the same claim. Steimann 2000 models roles as intermediaries between a relationship and the natural types that fill its places.
- Guarino and Welty, OntoClean. https://www.loa.istc.cnr.it/wp-content/uploads/2020/03/OverviewOntoClean-compresso.pdf (found in search, snippets read). Roles are anti-rigid and dependent; a rigid property may not be subsumed by an anti-rigid one (a Student cannot subsume Human). This is the formal reason DNA keeps the owner's type and perceived types apart. It also gives a test DNA lacks: how to tell which of a datum's classifications is the owner's.
- Kuhn, Leuthauser, Gotz, Seidl, Assmann, "A Metamodel Family for Role-Based Modeling and Programming Languages" (SLE 2014, year inferred from a later thesis's citation; I did not find the paper's page). Compartment Role Object Model (CROM): roles are played by objects inside a compartment (context), and roles are relational. Reference implementation: https://github.com/Eden-06/formalCROM . D10: partial analogue, since a compartment is a context in which roles hold. DNA's context is an access-control unit, not a role-giving unit, so the two uses of "context" differ.
- Differs: this literature assumes one object model in one system and asks how an object gains and loses roles at run time. DNA records a perceived type as a relation owned by the consumer, so adding one needs no write to the owner. I found nothing in this literature about roles recorded in a different store from the object.

### 10. Ranganathan, faceted classification
- Colon Classification (1933, PMEST: Personality, Matter, Energy, Space, Time). Overview: https://en.wikipedia.org/wiki/Colon_classification ; critique summary: https://www.scielo.br/j/tinf/a/wryGwvScyzgqcbLh76ZkxSd/ (search listing only).
- D5/D7: partial. A single hierarchy forces an early, arbitrary choice at each branch. Each facet is its own hierarchy, so an item is placed along several axes. This matches "hierarchy is a viewpoint". Differs: facets are a fixed set of categories chosen by the classifier, while DNA lets each consumer add its own perceived types. Critiques (Foskett 1973, CRG) concern whether the fixed categories are the right ones (unverified; the snippet was cut off). Polyhierarchy was not covered by what I found.

### 11. Alexander, "A City is Not a Tree" (1965)
- https://blogs.ischool.berkeley.edu/i103su12/files/2011/07/1965-City-is-not-a-Tree-Alexander.pdf (search listing; snippets read).
- D5: this is the underlying argument. A tree is a collection where any two sets are nested or disjoint. Real structure is a semilattice, where overlapping sets are allowed and their intersection is itself a unit. "Every tree is a trivially simple semilattice." Imposing a tree on a semilattice cuts the overlaps. DNA's "hierarchy is a viewpoint, a relation seen from one side" is the same claim: the tree is one view over a graph.
- Caveat from the essay itself: "It is not enough merely to make a demonstration of overlap - the overlap must be the right overlap. ... A garbage can is full of overlap." DNA says what is allowed to relate, but not which relations are worth recording.

## What differs from DNA across all of these

- F1. No candidate in this angle spans several live stores. Every model above is for one database, one schema or one program. D1, D4, D6 and D10 have no match here. Prior art for those must come from other angles (federation, linked data, sync).
- F2. The reified-relation idea (D3) is old and well supported: Chen 1976, Williams, HyperGraphDB, AtomSpace, ORM objectification, RDF 1.2 reifiers. The reported problem is on the query and identity side (anonymous statements, many-to-many reifier mapping), not on the modeling side.
- F3. The owner-type versus role-type split (D7) is well supported by Steimann and OntoClean, which both say role types should not live in the same hierarchy as natural types. None of them puts the role in the consumer's own store.
- F4. Two-ended recording (D4) has no theory-side match. Models either store a link once and index it (Datomic VAET, HyperGraphDB incidence index) or keep a single record. DNA's "either end alone is enough, not atomic" is closer to systems practice than to modeling theory.
- F5. "No copy kept" (D1) and "one home" (D9) differ from Datomic and Williams, which keep history. Williams' stop links and Datomic's retractions assume a store that keeps its own history. DNA relies on each store's own history.

## Evidence entries

## Claim M1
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

## Claim M2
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

## Claim M3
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

## Claim M4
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

## Claim M5
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: OpenCog wiki, Link
- URL: https://wiki.opencog.org/w/Link
- Type: official docs
Notes:
- Links are atoms and can hold links (supports D3). Links are unique by type plus outgoing set and immutable (contradicts DNA's choice of store plus native ID and its rejection of content IDs). Data on atoms sits in attached Values.

## Claim M6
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

## Claim M7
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

## Claim M8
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

## Claim M9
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

## Claim M10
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

## Claim M11
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Kuhn et al., Compartment Role Object Model (reference implementation formalCROM)
- URL: https://github.com/Eden-06/formalCROM
- Type: code
Notes:
- Roles are played inside a compartment (context) and relate to each other. Partial analogue for D7 and D10. The original paper was not found; the title and venue are from a search listing and a thesis citation (SLE 2014 is my inference).

## Claim M12
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Alexander, A City is Not a Tree (1965)
- URL: https://blogs.ischool.berkeley.edu/i103su12/files/2011/07/1965-City-is-not-a-Tree-Alexander.pdf
- Type: paper
Notes:
- A tree forbids overlapping sets; real structure is a semilattice. Supports D5 (a tree is one view over a graph). Quote "overlap must be the right overlap" is the caveat that overlap alone gives no structure.

## Claim M13
Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: Ranganathan and the faceted classification theory
- URL: https://www.scielo.br/j/tinf/a/wryGwvScyzgqcbLh76ZkxSd/
- Type: critique
Notes:
- Facets give one item several independent axes instead of one tree; partial support for D5 and D7. Critique (Foskett 1973, CRG) of PMEST's fixed categories was in the listing but the points were cut off, so what the critics said is unverified. Polyhierarchy was not covered.

## Not checked

- Wikidata qualifiers and references (a live example of facts about facts).
- Zettelkasten and Semantic Web "named graphs".
- A postmortem for the associative model product (Sentences). I did not find one.
