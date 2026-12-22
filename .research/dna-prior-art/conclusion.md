# Prior art similar to DNA: conclusion

## Last updated

December 2026

## Where this stands (2026-12-22)

"The specification" and labels such as D4 mean the draft of October 2026. [`spec.md`](../../spec.md) was rewritten on 2026-12-22, and the [decision log](../../packages/dna/docs/decisions.md) numbers its decisions anew.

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

The three choices with no direct precedent found, after a second, targeted pass, are:

1. **Both ends, each in its own store, either end enough, no coordinator (D4).** Four
   systems come close, and each ended up with a home end, a central party, or a fetch at
   read time:
   - Wikipedia's interlanguage links before 2013 are the only case at scale. Each wiki kept
     its own copy, bots kept them in step, and Wikidata replaced them with a central hub
     ([E52]–[E55]).
   - Webmention and Pingback treat the linking page as the home. The receiver verifies the
     link before storing it, and Trackback, which skipped that check, died of spam
     ([E56]–[E60]).
   - In Mastodon, missing replies are "expected behavior", and the repair fetches them at
     read time ([E61], [E63]).
   - Crossref accepts either side's claim, but Crossref itself writes the inverse
     ([E65]–[E67]).
2. **Identity borrowed from the owning store, with moves recorded as aliases (D6).** The
   Handle System's `HS_ALIAS` is the closest standard. When ownership is transferred, the
   old handle becomes an alias of the new one. But the alias lives in a central resolver,
   not with the consumer ([E95]). Everyone else mints a stable ID of their own: a DID, a
   DOI, a Wikidata Q-id, a Linear UUID, a Jira issue id ([E16], [E92], [E96]). The
   handle-versus-identity split itself is standard.
3. **Merging keeps the duplicate and relates it (D8).** Wikidata collapses a merged item
   into a redirect, and Topic Maps merges topics that share an identifier automatically.
   The owl:sameAs literature argues that full identity merges are too strong and proposes
   weaker identity links, which supports DNA's "superseded by" ([E19], [E24], [E25]).
   Measured errors back this: an estimated 2.8% to 20% of owl:sameAs links are wrong, and
   one transitive closure put 177,794 names, Albert Einstein and whole countries among
   them, into a single class ([E109]). DNA's aliases and "superseded by" links should not
   be closed transitively as full identity.
   GitLab's issue move, which closes the original and opens a copy, is in effect a
   supersede ([E91]).

On the spec's open question about a shared relation vocabulary, the precedents agree. Every
system that spans independent parties ended up with three things: a small core of paired
names, prefixed or URI-named extensions, and an inverse name declared explicitly
([E74]–[E83]). OSLC shows the pattern: its domain vocabularies publish pairs such as
`implementsRequirement` / `implementedBy`, and Core 3.0 defines `oslc:inverseLabel`, which
names the reverse direction without storing an inverse property ([E112]). What OSLC lacks is
a way for tools to discover which predicates pair, through resource shapes.
[oslc-specs#593](https://github.com/oslc-op/oslc-specs/issues/593) has reported that gap,
open with no reply, since 2023, and IBM ELM fills it with a private `jrs:inverseLabel`
([E79]).

On the spec's open question about semantic uniqueness, the identity-link literature sorts
duplicate detection into inconsistency-based, content-based and network-based methods. Each
trades precision, recall or scalability against the others; one network-based method
reached 93% recall at 40% to 73% precision ([E110]). None of it predates the duplicate
being written, which is what the spec asks for.

## Reference material

### Closest prior art for each DNA feature

| DNA feature | Closest prior art | Agrees | Differs |
| --- | --- | --- | --- |
| D1 Concept materialized by many stores; read from the source | OSLC; Linked Data; dataspaces; TSIMMIS; NEPOMUK/PIMO; Mastodon's fetch-on-read | Resources stay in their tools; views composed at query time | NEPOMUK and Microsoft Graph connectors copy data into a central index ([E03], [E36]) |
| D2 A datum holds only its own facts | Object-Role Modeling (attribute-free); associative model | Every fact between things is a relationship | Data mesh leaves the home of a cross-domain fact unspecified, and it drifts to a central team ([E104], [E105]) |
| D3 Relations first-class; an informative relation is a datum | Chen ER; Williams' associative model; HyperGraphDB; RDF 1.2 reifiers; Topic Maps; Dexter/Microcosm link objects | Strong consensus | RDF 1.2 needed a new reifier construct and stays hard to query ([E22], [E45]) |
| D4 Both ends, named from each side, either end enough | Wikipedia interlanguage links before 2013; Webmention; Linked Data; Notion/Fibery; Backstage | Naming each side is common; RFC 8288 deprecated `rev` in favour of a separate relation type per side ([E74]) | Every precedent names a home end or a coordinator ([E52]–[E67]); OSLC rejects both-end storage ([E29]) |
| D5 Hierarchy is a view | Alexander, "A City is Not a Tree"; faceted classification; ZigZag; Hyper-G; Placeless Documents; Engelbart's viewspecs | Strong consensus | Ink & Switch found an outline as the base model helped in Embark, within one document ([E106]) |
| D6 Store plus native ID; handle is not identity; move adds alias | Handle System `HS_ALIAS`; AT Protocol DID vs handle; Cool URIs; Wikidata redirects | Handle ≠ identity; old names become aliases | Others mint their own stable ID or resolve centrally. GitHub transfer changes node_id, ID and number ([E89], [E90]) |
| D7 Owner type plus perceived types; roles per relation | Steimann's roles; OntoClean rigidity; subject-oriented programming; compartment role object model; Placeless per-user properties; PIMO | Role types depend on a relationship and stay out of the natural-type hierarchy | None stores the perceived type in the consumer's own store. Solid's type indexes show the question of where it is stored is real ([E100]) |
| D8 Split keeps the original; merge relates the duplicate | Wikidata split/merge; Jira "split from/split to"; GitLab move; owl:sameAs critique | Split keeps the original ID (Wikidata) | Wikidata merges into a redirect and is hard to unmerge ([E19]); Wikipedia split errors "can be persistent" ([E52]) |
| D9 One home per fact; another store fills a capability gap | Linked Data's "don't store the same data twice"; TSIMMIS capability limits; data mesh domain ownership | Duplication causes drift (Unito, NEPOMUK, Wikipedia interlanguage links) | TSIMMIS computes in the mediator rather than in another store ([E35]) |
| D10 Context is the store's access unit | — | Mastodon's reverse end is filtered by each server's access rules ([E61]–[E64]) | RDF named graphs use "context" for truth scope or provenance, a naming collision ([E101]) |

### Lessons for D4 from systems that came close

| Lesson | Source |
| --- | --- |
| Every system that accepts either end names which end is the home | Webmention (source is home), Crossref (registrar writes the inverse) |
| A missing end is invisible unless something reads from the other side | Mastodon, DataCite/Scholexplorer ([E67]) |
| An end writable by strangers needs a verification rule | Trackback (died of spam) versus Webmention |
| The reverse end is filtered by its holder's access rules, so it cannot promise completeness | Mastodon `replies`, GitHub cross-references |
| Encoding an n-way equivalence as pairwise two-ended links grows quadratically | Wikipedia: 20 wikis need 380 links, and a rename costs 19 edits ([E52]) |

The last row bears on DNA only for n-way relations. DNA already has the remedy: a group is
a datum related to its members, the same hub shape Wikidata adopted. This is our reading,
not a source's.

### Relation vocabulary patterns

| Pattern | Example | Result |
| --- | --- | --- |
| Open registry, inverse optional | IANA link relations | 134 types, unevenly paired (`blocked-by` has no `blocks`) ([E75]) |
| Fixed reciprocal pairs, central coordinator | DataCite, Crossref | Works; inverses are inferred, not declared ([E76], [E77]) |
| Hub vocabulary over several systems | Scholix | Five core names plus a subtype ([E78]) |
| Small core plus prefixed custom pairs | Backstage | Nearest working model to DNA ([E83]) |
| Admin-defined types per instance | Jira | Duplicates pile up; direction exists only in the UI ([E81], [E82]) |
| One predicate per link, inverse label but no declared pair | OSLC | `oslc:inverseLabel` names the reverse; pairs are not discoverable from shapes, so ELM adds private terms ([E79], [E80], [E112]) |

### Reading list, closest first

1. OSLC Link Guidance and Link Discovery Management (the strongest counter-design to D4)
2. "A newer look at the interlanguage link" (Meta-Wiki) and the Addbot migration review
3. W3C Webmention, with the IndieWeb pages on Trackback and spam
4. Berners-Lee, Linked Data design note, 2006 (section on browsable graphs)
5. RFC 3651 §3.2.5 (`HS_ALIAS`) and the AT Protocol identity specs
6. Topic Maps Data Model, ISO/IEC 13250-2
7. Franklin, Halevy, Maier, "From Databases to Dataspaces", 2005
8. Andrews, Kappe, Maurer, "The Hyper-G Network Information System", 1995
9. Halpin et al., "When owl:sameAs isn't the Same", 2010
10. Steimann, "On the representation of roles…", 2000; Guarino and Welty, OntoClean
11. Harrison and Ossher, "Subject-Oriented Programming: A Critique of Pure Objects", 1993
12. Alexander, "A City is Not a Tree", 1965

## Confidence

High that no single design matches DNA as a whole: seven angles found none, the second
pass was aimed at the gaps, and the candidates do not overlap. Medium-high that D4, D6 and
D8 have no direct precedent: the second pass searched for each one directly. Medium on the
individual matches. About half the sources were fetched and read; the rest rest on
abstracts or search summaries, and `evidence.md` marks which.

## Strongest support

- [E28], [E29] OSLC: fetched and checked. Cross-tool linking by reference is a standardised
  architecture with production users (IBM ELM, MID Smartfacts).
- [E14] Linked Data note: fetched and checked. The two-ended browsable graph and its cost
  are stated by the web's architect.
- [E52] Wikipedia interlanguage links: fetched and checked. This is the only at-scale record
  of two ends kept in separate stores, and of why that was given up.
- [E95] RFC 3651: a standard in which a transfer turns the old name into an alias.
- [E46], [E47], [E48] Steimann, OntoClean, subject-oriented programming: the
  owner-type/perceived-type split matches a mature line of role theory.

## Strongest counterevidence

- **Two-ended relations without a coordinator were given up wherever they were tried at
  scale.** Wikipedia moved its interlanguage links to Wikidata in 2013 ([E52]–[E55]).
  OSLC's Link Guidance says inverse properties "create significant information
  redundancy". Its Link Discovery spec says querying every server for incoming links "does
  not scale or perform well", so implementers built a central link index ([E28], [E29]).
  DNA's case differs in that most of its relations join two datums, not an n-way set, so
  the quadratic cost does not apply to them.
- **The second end is a copy of the fact.** Berners-Lee names the conflict between
  repeating links on both ends and "don't store the same data in two different places"
  ([E14]). This touches DNA principle 5. Every working either-end system names a home end
  ([E56]–[E60], [E65]). The DNA spec does not.
- **Composing a view by following links needs store-specific discovery.** On Solid,
  generic link traversal found 0% to 3% of answers or timed out; discovery written for Solid
  reached 99% on simple queries ([E111]). OSLC's central link index lags its sources by
  about a minute ([E113]).
- **A missing end goes unnoticed.** DataCite and Scholexplorer studies found links that are
  "nowhere registered" on one side ([E66], [E67]). Mastodon declines to promise
  completeness ([E61]).
- **Separate link stores break.** Microcosm reported dangling links and the editing
  problem ([E02]).
- **Automatic repair is not obviously right.** A Wikidata quality study found that a
  violated inverse constraint can mean the original statement is wrong ([E21]).

## Not supported

- That DNA is unprecedented. Each principle taken alone has precedent.
- That two-ended relations across stores cannot work. The failures found were n-way
  (Wikipedia), unverified (Trackback) or reverse lookups needing a central index (OSLC).
  None is a two-datum relation with both ends written by the same tool.
- That any system implements D10 as an explicit principle.
- How many link types a real Jira instance reaches. It was not measured in what was read.

## Thin evidence

- Placeless Documents, the Microcosm thesis, the Topic Maps spec, the dataspaces paper,
  the Backstage rename issues, the Geiger and Halfaker bot-revert figure, and the
  OpenAIRE/NFDI4Chem direction-error studies rest on search summaries or abstracts.
- GitHub's node_id change on transfer rests on third-party field reports. GitHub documents
  nothing about it ([E89], [E90]).
- No measurement exists of how often one end goes missing in any of the systems studied.

## Recheck triggers

- A system found that writes both ends natively in separate stores and reports on drift.
- cynapse or cyber-truss reports on how often one-ended relations occur in practice.
- The spec names which end of a relation is the home, or adopts a declared-inverse rule for
  relation names.
- GitHub documents node_id behaviour on transfer, or changes it.
- [oslc-specs#593](https://github.com/oslc-op/oslc-specs/issues/593) is resolved, or OSLC
  Link Discovery Management moves beyond its current draft.
