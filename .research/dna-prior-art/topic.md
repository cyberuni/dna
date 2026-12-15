# Prior art similar to DNA (December 2026)

## Question

Which existing designs, architectures, standards, systems or papers are similar to DNA
(Datum Network Architecture, `spec.md` in cyberuni/dna), and where do they differ?

## Scope

In scope: designs that share one or more of DNA's defining features (D1–D10 below):
concept-vs-materialization across existing stores, first-class and reified relations,
two-ended relations named from each side, hierarchy as a view, store+native-ID identity
with aliases, owner type vs perceived types, split/merge semantics, one home per fact.

Out of scope: general graph databases that are just storage engines, unless their model
adds something DNA addresses; implementation advice for DNA.

### DNA features compared (D1–D10)

- D1 Datum is a concept; heterogeneous existing stores materialize it; one network spans stores; views across stores are composed at read time and never stored ("read from source, keep no copy").
- D2 A datum holds only information about itself; information about two or more datums lives in a relation.
- D3 Relations are first-class and explicit; a relation that carries information is itself a datum (reified).
- D4 Relations recorded on both ends, each end in its own store, each end naming the relation from its own side ("blocks"/"blocked by"); either end alone is enough; not atomic.
- D5 Hierarchy is a viewpoint (a relation seen from one side), never identity; groups and ordered lists are views over relations.
- D6 Identity = store + native ID at first reference; a readable name is only a handle; a move adds an alias and the datum keeps its identity.
- D7 One owner type from the owning store; any number of "perceived types" each recorded by a consumer as a relation; roles that hold only along one relation.
- D8 Splitting keeps the original and relates the new datums (split into / split from); merging relates the duplicate (superseded by).
- D9 Each fact has one home; where a store lacks a capability (e.g. ordering), another store holds that fact.
- D10 Context = the store's access-control unit; a datum lives in exactly one context but can appear in views across contexts.

## Source angles

- A1 Hypertext and personal information management (Xanadu, ZigZag, Dexter, open hypermedia, Haystack, PKM tools)
- A2 Semantic web, knowledge representation and identifier standards (RDF, Topic Maps, Wikidata, Solid, PIDs, AT Protocol)
- A3 Cross-tool linking and data integration without copying (OSLC, Backstage, Jira links, dataspaces, mediators, sync tools)
- A4 Data modeling and type/role theory (ER, associative model, ORM, subject-oriented programming, roles, faceted classification)
- A5 Second pass: two-ended links across separate stores in production (Wikipedia interlanguage links, Webmention/Pingback/Trackback, ActivityPub, Crossref/DataCite, Bugzilla)
- A6 Second pass: relation vocabularies with paired names (RFC 8288/IANA, DataCite, Scholix, OSLC, Jira, Backstage, SKOS, schema.org)
- A7 Second pass: gaps from the first pass (Handle/DOI/PURL, GitHub/GitLab/Linear/Jira moves, Solid, RDF named graphs, data mesh, Ink & Switch, Roam)
- A8 Third pass: a separate run in which three verifiers voted on each claim (OSLC, Solid, link traversal, Linked Data Notifications, owl:sameAs). Merged as E109–E115; it has no angle report.

## Findings

Per-angle detail is in `angles/` (hypertext, semweb, integration, modeling, two-ended,
vocabulary, gaps); claims are merged in `evidence.md` (E01–E108); the synthesis is in
`conclusion.md`.

- No candidate matches DNA as a whole. Each angle reported this independently.
- D2, D3, D5 and D7 have strong precedent in modeling theory and hypertext.
- D1 and D9 have precedent in Linked Data, OSLC, dataspaces and mediators.
- D6's handle-versus-identity split is standard (AT Protocol, Cool URIs). Adopting the
  store's native ID and recording moves as aliases is not.
- D4 (both ends, separate stores, either end enough) and D8 (merge keeps the duplicate)
  have no precedent found. OSLC explicitly rejects D4.
- D10 has no precedent found. RDF named graphs use "context" for something else (E101).

Second pass (A5–A7):

- D4 still has no direct precedent. Wikipedia's interlanguage links (E52–E55) are the only
  at-scale case of two ends in separate stores; they were centralised in 2013. Every
  working either-end system names a home end or a coordinator (E56–E67).
- D6's closest precedent is the Handle System's `HS_ALIAS` (E95), resolved centrally.
  GitHub transfer changes node_id (E89, E90); Linear and Jira keep a self-minted ID (E92–E94).
- Relation vocabularies converge on a small paired core, prefixed extensions, and a
  declared inverse (E74–E88). OSLC defines `oslc:inverseLabel`, but pairs are not
  discoverable from shapes, an open issue (E79, E112).

## Contradictions

- Linked Data (E14) says repeat the link in both documents. OSLC (E29) says store it once
  and index the reverse. DNA sides with Linked Data on storage, but treats the result as
  tolerant rather than consistent.
- Two-ended storage against principle 5: E14 and E29 both call the second end a duplicate.

## Open questions

- Is there a production system that writes both ends natively in separate stores, without
  a coordinator, and what drift did it see? Second pass: none found (A5).
- Which end of a DNA relation is the home of the fact? Every precedent names one.
- How often does one end go missing in cynapse in practice? No external measurement exists.
- Could OntoClean's rigidity test (E47) give DNA a test for owner type versus perceived type?
- Do OSLC's well-known link types, Backstage's well-known relations or Jira's link types
  suggest an answer to the spec's open question on a shared relation vocabulary? Second
  pass: yes, see the vocabulary patterns table in `conclusion.md` (A6).

## Sources consulted

See the Source fields in `evidence.md`.
