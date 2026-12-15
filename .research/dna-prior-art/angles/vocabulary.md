# Deep dive: relation vocabularies with paired names

Question: DNA spec open question "one shared vocabulary of relation names across stores, or each store's convention names its own?" Each end names the relation from its own side.
Date: 2026-12-14. Fetched pages are marked (fetched); search-summary-only items are marked (search only).

## Findings in brief

1. Nobody who spans independent systems succeeded with one mandatory shared list of paired names. The working pattern is a small shared core, open extension by namespaced identifier, and an explicit pair declaration per vocabulary (DataCite, Crossref, Scholix, SKOS, Dublin Core, Backstage).
2. Where inverse is declared, it is declared as a pair in the vocabulary (owl:inverseOf, prose in DCMI, Backstage relation pairs). Where it is not (RFC 8288 `rev`, OSLC), it caused trouble: `rev` was deprecated as confusing; OSLC has no standard way to find inverse labels.
3. Pair-naming has a known failure mode inside one system: Jira admins define their own types, get duplicates and swapped-direction types, and fixing them needs direct DB edits.
4. Interop across systems that name the same relation differently is solved by a hub vocabulary plus mapping (Scholix over DataCite/Crossref), not by every store adopting one set.
5. Several systems store one canonical direction and derive the other name at read time (Linear, OSLC, Jira). DNA's both-ends model is the unusual one; the vocabulary question is easier there because each end can carry its own label and a reader pairs by store convention.

## Systems

### IANA Link Relations / RFC 8288 (2017)
- (fetched) Registered short tokens plus extension types as URIs. Registration policy Specification Required, experts "strongly biased towards approving". 134 registered types today.
- Matches: small registered core plus open URI extension (D4 vocabulary, option "shared core + extensions").
- Differs: inverses are mostly separate registered names, not declared. Only `describes` says it is the inverse of `describedby`. `blocked-by` (RFC 7725) is registered with no `blocks`; `up` has no `down`; `item`/`collection`, `next`/`prev`, `predecessor-version`/`successor-version` are registered as independent tokens. `rev` (inverse syntax) is deprecated "because it often confuses authors and readers"; "using a separate relation type is preferable".
- Lesson: the registry process is low-friction and gets pairs wrongly partial; named-from-each-side as separate tokens (DNA's approach) is what the web converged on after trying `rev`.

### DataCite relationType (v4.6)
- (fetched) About 18 reciprocal pairs (Cites/IsCitedBy, HasPart/IsPartOf, Obsoletes/IsObsoletedBy, IsNewVersionOf/IsPreviousVersionOf ...), plus IsIdenticalTo (symmetric) and IsPublishedIn (no inverse). The page never labels inverses; they are inferred from list order and "A ... B" definitions. No rule on whether both directions must be registered.
- Fixed controlled list, changed by schema release (governance by the schema working group).

### Crossref relations
- (fetched) Controlled vocabulary, tables titled "Reciprocal relationship types". Claimant model: one deposit asserts, "a bidirectional relation is automatically created by us". Only one side needs to assert.
- Matches D4 "either end enough" but with a central coordinator that completes the other end (the thing DNA lacks).
- Interop: Crossref and DataCite "both use this kind of linking" and link to each other (page last updated 2020).

### Scholix (2017)
- (search only plus D-Lib link) Hub schema over DataCite/Crossref/OpenAIRE: five relationship names (IsSupplementTo, IsSupplementedBy, References, IsReferencedBy, IsRelatedTo) plus optional SubType with a SubTypeSchema URL. This is the clearest example of "small shared core, store-specific detail as subtype".

### OSLC (Linking Profiles 1.0, Core 3.0 link guidance, issue 593)
- (fetched issue 593 and Core Links guidance; Linking Profiles from search) Core guidance: "exactly one predicate for each link type concept", do not define pairs that differ only by swapping subject and object (validates / validatedBy); no aliases; do not rely on OWL inference. Yet domain specs define pairs (satisfies/satisfiedBy, RM 2.1 has 15 properties) and Linking Profiles says OSLC "does not define inverse links", pairing informally by active/passive names.
- Issue 593 (open since 2023, no maintainer comment): inverse pairs and inverse labels are not discoverable from shapes; IBM ELM uses a private `jrs:inverseLabel`.
- Lesson: the standard's rule and its own domain vocabularies disagree, and tools had to invent a private extension for the inverse label. Strongest evidence that the inverse name needs a declared home.

### Jira issue link types
- (fetched Atlassian blog and KB) Admin-defined types, each with inward and outward description. Atlassian developer blog: the API's inwardIssue/outwardIssue "identify the appropriate label"; "the semantics of each direction is only interpretable at the user interface level and not at the API level"; the default Blocks labels seemed swapped; admins can swap them, so tools cannot rely on a fixed direction.
- KB "How to merge issue link types": "Admins may end up with a lot of duplicate issue links"; if two types read opposite directions, deleting and swapping would invert meaning, so the fix is a direct SQL update swapping source and destination. Search result also says nothing requires inward/outward descriptions to be unique (from search summary; not checked in API docs).
- Proliferation numbers: ONES blog says a cap of 50 custom types and advises 5-10 (competitor blog, unverified). I found no measured data on instances with hundreds.
- Lesson for DNA: if each store/convention names its own, expect duplicates of the same meaning and opposite-direction twins; a recorded inverse name tied to the relation, not to a UI label, avoids the swap problem.

### GitHub and Linear
- GitHub (fetched docs page): the native issue relationships are "blocked by" and "blocking" (plus sub-issues as hierarchy and the duplicate close reason). Docs do not say if both sides are stored. REST: you write only `blocked_by`; `blocking` is read-only (search only, third-party issues).
- Linear (search only, third-party SDK issues): API types are `blocks`, `related`, `duplicate`; "blocked by" is `blocks` with endpoints swapped; read back via `inverseRelations`. A tool bug arose because it only looked at one side when removing a `duplicate`. Fixed small core, one stored direction, inverse name derived in the UI.
- Matches: fixed small core. Differs: one stored edge, so reader chooses the label.

### Backstage
- (fetched) Seven well-known pairs (ownedBy/ownerOf, dependsOn/dependencyOf, parentOf/childOf, partOf/hasPart ...), "non-exhaustive". Custom relations allowed without backend change. No namespacing scheme; advice: prefix custom names (e.g. `myCompany-maintainerOf` + `myCompany-maintainedBy`). Model layers now declare relation pairs (fromKind, toKind, type) so the catalog can emit the inverse.
- Lesson: open extension with advisory prefix, inverse emitted from a declared pair. Closest to DNA's both-ends-named-from-own-side, but the catalog generates the inverse, DNA does not.

### SKOS, owl:inverseOf, schema.org, Dublin Core
- SKOS (fetched): `skos:narrower owl:inverseOf skos:broader`; `skos:related` symmetric; one direction is enough, reverse is entailed. Pair declared once in the vocabulary; relies on inference.
- schema.org (search only): `isPartOf` lists "Inverse-property: hasPart" and vice versa; 2014 W3C list thread debated adding an inverse mechanism for microdata. Baskauf (2015): without inference either producers assert many redundant triples or consumers write complicated queries. A 2026 SEO blog warns that using both is "the same fact written twice" (weak source).
- Dublin Core (fetched): ten pair terms; inverse stated only in the prose Comment, no formal attribute; nothing says whether both must be asserted.
- Lesson: pair declared as vocabulary metadata, resolved by inference. DNA does not assume an inference engine, so the pair table would have to be data a reader can look up.

## Answers to the evidence questions

- Fixed small core vs open extension: Linear and GitHub (fixed, 3 and 2), Jira (open, admin-defined), Backstage (core plus open), IANA/RFC 8288 (registry plus URI extension), DataCite/Crossref (controlled, schema-versioned), Scholix (tiny core plus subtype). Open systems drift; fixed ones sidestep drift but cannot express domain relations.
- Registry governance: lowest friction wins adoption (IANA experts biased to approve); controlled lists change by schema release (DataCite). OSLC's reuse-existing-vocabulary goal in practice produced per-domain vocabularies.
- How inverse names are declared: (a) formal pair (owl:inverseOf, Backstage pair, DataCite order), (b) prose only (DCMI, IANA `describes`), (c) not at all (OSLC, `blocked-by`); (c) generated the open OSLC issue and private extensions.
- Drift: Jira duplicates and inverted types are documented by Atlassian itself.
- Cross-system naming: Scholix uses a hub vocabulary; Crossref and DataCite share the pair semantics so records interoperate.

## Implication for the open question (my reading, not a source)
- A small shared core of paired names (blocks/blocked by, part of/has part, split into/split from, superseded by/supersedes) plus store-local extra names declared with their inverse and a namespace prefix fits every successful precedent.
- The inverse name needs a declared home (the relation datum, since D3 reifies relations), otherwise it ends as an app-private extension like `jrs:inverseLabel`.
- Mapping across stores belongs in a hub vocabulary (Scholix pattern), not in every store.

## Evidence entries

## Claim V1
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: RFC 8288 Web Linking, sections on relation types and `rev`
- URL: https://www.rfc-editor.org/rfc/rfc8288.html
- Type: spec
Notes:
- Registered tokens plus extension URIs; Specification Required with experts biased to approve; `rev` deprecated as confusing, separate relation type preferred. Supports naming each side as its own relation. No mechanism to register inverses.

## Claim V2
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: IANA Link Relations registry
- URL: https://www.iana.org/assignments/link-relations/link-relations.xhtml
- Type: official docs
Notes:
- 134 entries. Pairs are registered independently and unevenly: blocked-by has no blocks, up has no down. Only `describes` states an inverse. Shows a shared registry leaves pairs incomplete.

## Claim V3
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: DataCite Metadata Schema, relationType appendix
- URL: https://datacite-metadata-schema.readthedocs.io/en/4.6/appendices/appendix-1/relationType/
- Type: spec
Notes:
- About 18 reciprocal pairs plus symmetric IsIdenticalTo and unpaired IsPublishedIn. Inverses inferred, not formally declared; no rule about asserting both directions.

## Claim V4
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: Crossref relationships markup guide
- URL: https://www.crossref.org/documentation/schema-library/markup-guide-metadata-segments/relationships/
- Type: official docs
Notes:
- Reciprocal vocabulary, one claimant asserts and Crossref creates the other end. Matches "either end enough" but with a central coordinator. States Crossref and DataCite interoperate on this linking. Page dated 2020.

## Claim V5
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Scholix schema 3.0 and framework (search results; D-Lib paper)
- URL: https://www.dlib.org/dlib/january17/burton/01burton.html
- Type: paper
Notes:
- Not fetched; from search summaries. Five core relationship names with SubType and SubTypeSchema; built over DataCite relation types. Hub-vocabulary precedent for cross-system naming.

## Claim V6
Date: 2026-12-14
Status: contradicts
Confidence: high
Source:
- Label: OSLC issue 593, Inverse relationships and labels should be discoverable
- URL: https://github.com/oslc-op/oslc-specs/issues/593
- Type: issue thread
Notes:
- Open since June 2023 with no maintainer reply. No OSLC way to declare inverse pairs or inverse labels; IBM ELM uses private jrs:inverseLabel. Evidence that undeclared inverse names force private extensions.

## Claim V7
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: OSLC Core Links guidance (archived wiki)
- URL: https://archive.open-services.net/wiki/core/Links/index.html
- Type: spec
Notes:
- "exactly one predicate for each link type concept"; no validates/validatedBy pairs; no reliance on OWL inference; UI supplies role names. Opposite to DNA's both-ends naming. Domain vocabularies (RM 2.1) still define pairs, per search results on Linking Profiles 1.0 (not fetched).

## Claim V8
Date: 2026-12-14
Status: contradicts
Confidence: high
Source:
- Label: Atlassian KB, How to merge issue link types
- URL: https://support.atlassian.com/jira/kb/how-to-merge-issue-link-types/
- Type: official docs
Notes:
- Admin-defined link types accumulate duplicates; types that read in opposite directions need a direct database update swapping source and destination before merging. Documented drift from store-local naming. No counts of types per instance.

## Claim V9
Date: 2026-12-14
Status: contradicts
Confidence: high
Source:
- Label: Atlassian developer blog, Jira issue linking model
- URL: https://www.atlassian.com/blog/developer/jira-issue-linking-model
- Type: builder write-up
Notes:
- Direction semantics "only interpretable at the user interface level and not at the API level"; admins can swap labels so integrations cannot rely on them; author hard-coded an invert flag per type. Shows the cost when inverse names are admin text and not part of the relation identity.

## Claim V10
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Backstage well-known relations and extending the model
- URL: https://backstage.io/docs/features/software-catalog/well-known-relations/
- Type: official docs
Notes:
- Seven well-known pairs, "non-exhaustive". Companion page (https://backstage.io/docs/features/software-catalog/extending-the-model/, fetched) says custom relations need no backend change, no namespacing scheme exists, prefix them to avoid clashes (example myCompany-maintainerOf plus myCompany-maintainedBy), and inverses are emitted from declared relation pairs.

## Claim V11
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: SKOS Reference, section 8.3
- URL: https://www.w3.org/TR/skos-reference/
- Type: spec
Notes:
- skos:narrower owl:inverseOf skos:broader; skos:related symmetric; one assertion entails the other. Needs an inference step DNA does not assume.

## Claim V12
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: DCMI Metadata Terms
- URL: https://www.dublincore.org/specifications/dublin-core/dcmi-terms/
- Type: spec
Notes:
- Ten paired terms; inverse stated only in prose comment, no formal attribute, no guidance on asserting both. First 100000 characters read.

## Claim V13
Date: 2026-12-14
Status: supports
Confidence: low
Source:
- Label: schema.org isPartOf / hasPart; Baskauf blog on inverse properties (search results only)
- URL: https://schema.org/isPartOf
- Type: official docs
Notes:
- Not fetched. Lists Inverse-property pairs. Blog (http://baskauf.blogspot.com/2015/07/shiny-new-toys-2-inverse-properties.html) states the cost: without inference, producers assert redundant triples or consumers write complex queries.

## Claim V14
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: GitHub Docs, creating issue dependencies
- URL: https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/creating-issue-dependencies
- Type: official docs
Notes:
- Fetched: only "blocked by" and "blocking", both names shown per issue. Docs do not say whether both ends are stored. REST write-only-blocked_by detail comes from third-party issue threads (search only).

## Claim V15
Date: 2026-12-14
Status: supports
Confidence: low
Source:
- Label: Linear relations as seen in third-party SDK/CLI repos (no official doc found)
- URL: https://github.com/bitcomplete/bb-plugins/pull/102
- Type: builder write-up
Notes:
- Not fetched. Three stored types (blocks, related, duplicate); "blocked by" is blocks with endpoints swapped; read via inverseRelations. A related tool bug came from checking only one side.
