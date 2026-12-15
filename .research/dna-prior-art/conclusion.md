# Prior art similar to DNA: conclusion

## Last updated

December 2026

## Question

Which existing designs, architectures, standards, systems or papers are similar to DNA
(Datum Network Architecture, `spec.md`), and where do they differ?

## Verdict

No single prior design matches DNA as a whole. Most of its parts have well-established
precedents spread over four fields: hypertext, the semantic web, cross-tool integration,
and data modeling theory. DNA's novelty is in how it combines them and in three specific
choices.

The nearest relatives overall are:

- **OSLC (Open Services for Lifecycle Collaboration).** Artifacts stay in their own tools
  and are linked across tools by URI. This is DNA's architecture, applied to engineering
  lifecycle tools. OSLC deliberately chose the opposite of DNA on two-ended relations
  ([E28], [E29]).
- **Linked Data (Berners-Lee 2006).** Things are identified where they live, related across
  servers, and read from the source. To make a graph browsable both ways, its design note
  says statements linking two documents "must be repeated in each". That is DNA's D4,
  together with the admission that it breaks "don't store the same data in two places"
  ([E14]).
- **Dataspaces (Franklin, Halevy, Maier 2005) and mediator/wrapper systems (TSIMMIS).**
  Sources stay where they are and views are composed at query time. These are the
  database-research ancestors of "read from the source, keep no copy" ([E35], [E37]).
- **Hyper-G / HyperWave (1995).** Links live outside documents, are bidirectional and
  first-class, and a collection can have several parents. It kept links consistent across
  servers only because every update went through its own servers ([E01]).
- **Topic Maps (ISO/IEC 13250).** Associations are first-class and reifiable. Each member
  plays a named role within the association, and a scope says in which context a statement
  holds. This is the closest standard to DNA's relations and per-relation roles ([E23]).

The three choices with no precedent found are:

1. **Both ends, each in its own store, either end enough, not atomic (D4).** Prior art
   takes one of three other positions. Linked Data repeats the statement in both places and
   asks for consistency. OSLC stores the link once and adds a central index for reverse
   lookup. AT Protocol stores the link once and leaves reverse lookup to external indexers
   such as Constellation. Notion, Fibery and Hyper-G keep both ends, but inside one system
   that keeps them in sync. Nothing found tolerates a missing end by design.
2. **Identity borrowed from the owning store, with moves recorded as aliases (D6).** Most
   prior art mints its own stable identifier and treats the readable name as mutable: a DID
   in AT Protocol, a DOI or ARK, a Wikidata Q-id. DNA instead adopts the store's native ID
   at first reference. The handle-versus-identity split itself is standard, and AT Protocol
   states it almost word for word ([E16]).
3. **Merging keeps the duplicate and relates it (D8).** Wikidata collapses a merged item
   into a redirect, and Topic Maps merges topics that share an identifier automatically.
   The owl:sameAs literature argues that full identity merges are too strong and proposes
   weaker identity links. That supports DNA's "superseded by" relation ([E19], [E24],
   [E25]).

## Reference material

### Closest prior art for each DNA feature

| DNA feature | Closest prior art | Agrees | Differs |
| --- | --- | --- | --- |
| D1 Concept materialized by many stores; read from the source | OSLC; Linked Data; dataspaces; TSIMMIS; NEPOMUK/PIMO | Resources stay in their tools; views composed at query time | NEPOMUK and Microsoft Graph connectors copy data into a central index ([E03], [E36]) |
| D2 A datum holds only its own facts | Object-Role Modeling (attribute-free); associative model | Every fact between things is a relationship | ORM attaches roles to fact types, not to stores |
| D3 Relations first-class; an informative relation is a datum | Chen ER (relationships have attributes); Williams' associative model (links about links); HyperGraphDB; RDF 1.2 reifiers; Topic Maps; Dexter/Microcosm link objects | Strong consensus | RDF 1.2 needed a new reifier construct and stays hard to query ([E22], [E45]) |
| D4 Both ends, named from each side, either end enough | Linked Data (repeat in each); Notion/Fibery two-way relations; Jira inward/outward names; Backstage ownedBy/ownerOf | Each side's name is common practice | OSLC rejects both-end storage ([E29]); Backstage generates the inverse ([E30]); atproto indexes it externally ([E17]) |
| D5 Hierarchy is a view | Alexander, "A City is Not a Tree"; faceted classification; ZigZag; Hyper-G multi-parent collections; Placeless Documents; Engelbart's viewspecs | Strong consensus | NLS identified nodes by outline position, the mistake DNA rejects ([E08]) |
| D6 Store plus native ID; handle is not identity; move adds alias | AT Protocol DID vs handle; Cool URIs; Wikidata redirects; GitHub 301 on transfer | Handle ≠ identity | Others mint their own stable ID. GitHub transfer breaks node_id and duplicates records in tools keyed on it ([E32]) |
| D7 Owner type plus perceived types; roles per relation | Steimann's roles; OntoClean rigidity; subject-oriented programming; compartment role object model; Placeless per-user properties; PIMO | Role types depend on a relationship and stay out of the natural-type hierarchy | None stores the perceived type in the consumer's own store |
| D8 Split keeps the original; merge relates the duplicate | Wikidata split/merge; Jira "split from/split to"; owl:sameAs critique | Split keeps the original ID (Wikidata) | Wikidata merges into a redirect and is hard to unmerge ([E19]) |
| D9 One home per fact; another store fills a capability gap | Linked Data's "don't store the same data twice"; TSIMMIS capability limits | Duplication causes drift (Unito, NEPOMUK) | TSIMMIS computes in the mediator rather than in another store ([E35]) |
| D10 Context is the store's access unit | — | — | No explicit precedent found |

### Reading list, closest first

1. OSLC Link Guidance and Link Discovery Management (the strongest counter-design to D4)
2. Berners-Lee, Linked Data design note, 2006 (section on browsable graphs)
3. AT Protocol identity and AT-URI specs (DID vs handle)
4. Topic Maps Data Model, ISO/IEC 13250-2
5. Franklin, Halevy, Maier, "From Databases to Dataspaces", 2005
6. Andrews, Kappe, Maurer, "The Hyper-G Network Information System", 1995
7. Halpin et al., "When owl:sameAs isn't the Same", 2010
8. Steimann, "On the representation of roles…", 2000; Guarino and Welty, OntoClean
9. Harrison and Ossher, "Subject-Oriented Programming: A Critique of Pure Objects", 1993
10. Alexander, "A City is Not a Tree", 1965

## Confidence

Medium-high that no single design matches DNA as a whole: four independent angles each
reported it, and their candidates do not overlap. Medium on the individual matches. About
half the sources were fetched and read; the rest rest on abstracts or search summaries,
and `evidence.md` marks which.

## Strongest support

- [E28], [E29] OSLC: fetched and checked. Cross-tool linking by reference is a standardised
  architecture with production users (IBM ELM, MID Smartfacts).
- [E14] Linked Data note: fetched and checked. The two-ended browsable graph and its cost
  are stated by the web's architect.
- [E16] AT Protocol: the handle-vs-identity split is in a live, widely deployed spec.
- [E46], [E47], [E48] Steimann, OntoClean, subject-oriented programming: the
  owner-type/perceived-type split matches a mature line of role theory.

## Strongest counterevidence

- **Two-ended relations were tried and rejected.** OSLC's Link Guidance says inverse
  properties "create significant information redundancy" and need both assertions updated
  "to maintain information integrity". Its Link Discovery spec says querying every server
  for incoming links "does not scale or perform well" beyond a few providers, so
  implementers built a central link index ([E28], [E29]). DNA tolerates a stale or missing
  end; OSLC judged that cost too high for engineering traceability.
- **The second end is a copy of the fact.** Berners-Lee names the conflict between
  repeating links on both ends and "don't store the same data in two different places"
  ([E14]). This touches DNA principle 5. The spec answers that the second end is a lookup
  aid, not a second home, but it does not say which end is the home.
- **Separate link stores break.** Microcosm reported dangling links and the editing
  problem ([E02]). Hyper-G stayed consistent only by routing all updates through its own
  servers ([E01]).
- **Automatic repair is not obviously right.** A Wikidata quality study found that a
  violated inverse constraint can mean the original statement is wrong, not that the
  inverse is missing ([E21]). This bears on DNA's open question about repairing a relation
  recorded on one end only.

## Not supported

- That DNA is unprecedented. Each principle taken alone has precedent.
- That any system implements D10 (context as the access-control unit, with cross-context
  views) as an explicit principle. None was found, but the search was not aimed at access
  control.
- The error rates in the owl:sameAs papers. Only abstracts were read.

## Thin evidence

- Placeless Documents, the Microcosm thesis, the Topic Maps spec, the dataspaces paper,
  the Backstage rename issues and the GitHub transfer reports rest on search summaries or
  abstracts.
- Not searched: Ink & Switch, Roam, the Handle System, DOI, PURL, RDF named graphs, Solid
  beyond LDP, data mesh, and Kappe's Hyper-G referential-integrity paper.
- No production report was found of a system that records both ends in separate stores
  without a coordinator. That is the case DNA most needs evidence for.

## Recheck triggers

- A system found that writes both ends natively in separate stores and reports on drift.
- cynapse or cyber-truss reports on how often one-ended relations occur in practice.
- GitHub documents node_id behaviour on transfer, or changes it.
- OSLC Link Discovery Management moves beyond its current draft.
