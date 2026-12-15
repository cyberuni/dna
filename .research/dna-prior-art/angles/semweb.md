# DNA prior art: semantic web, knowledge representation, identity standards

Date: 2026-12-14. Sources fetched via WebFetch/WebSearch this session unless marked "unverified".
Not covered in depth: Handle System/DOI, PURL, Solid beyond LDP, named graphs (only via the Halpin paper). Those are unverified.

## Closest matches (ranked)

1. Linked Data design note (Berners-Lee 2006), D4: https://www.w3.org/DesignIssues/LinkedData.html
   - D4 matches closely: it says statements linking two documents "must be repeated in each", and it names the cost (duplication breaks "store data in one place", needs coordination across authors). DNA's "either end alone is enough, not atomic" is a more tolerant answer to the same problem.
   - Also a practical limit: backlinks are not always wanted (people don't reciprocate "knows"; a GPS track points to a person but not the reverse because there are thousands of points). DNA's both-ends rule has no such escape hatch.
   - D1 partial: rule 3/4, "look up a URI, get statements about it plus links onward"; browsable graph, read from source.
   - D9 tension: the note itself says duplication conflicts with one home.
2. AT Protocol, D6/D4/D1: https://atproto.com/specs/account , https://atproto.com/specs/at-uri-scheme , https://atproto.com/guides/account-migration
   - D6 close: the DID is the stable identity, the handle is a mutable display name (domain resolved to DID, verified in both directions), and the PDS can change. A move keeps the identity. The spec says AT-URIs with handles "are not durable"; use the DID.
   - D6 differs: identity is minted by a DID method (did:plc registry, did:web), not "store + native ID at first reference". DNA has no identity layer above the store, so a store move yields a new native ID plus an alias; atproto avoids new IDs by indirection (DID document points at the current host). did:web "does not provide a mechanism for migration".
   - D4/D1 partial: a "like" or "follow" record lives in the actor's repo and points at the target; the target stores nothing. Reverse lookup is done by external backlink indexers (Constellation, https://constellation.microcosm.blue/ : ~20 billion links indexed, per its own page). So atproto is one-end-only plus a derived index, versus DNA's both-ends. Evidence that the reverse direction needs a separate index when it is not recorded.
   - Practical: "Falsehoods programmers believe about ATProto" (https://reiver.link/atproto/falsehoods-programmers-believe/) lists handle-as-key, handle change, and stale handle bugs. Key by DID, re-resolve handles.
   - Strong refs pair URI + CID because "AT URIs aren't content-addressed; records can change or be deleted".
3. Wikidata, D6/D8/D3: https://www.wikidata.org/wiki/Help:Merge , https://www.wikidata.org/wiki/Help:Split_an_item , https://www.wikidata.org/wiki/Help:Statements
   - D8 merge differs: the obsolete item becomes a redirect to the recipient and its statements, labels, sitelinks are moved. DNA keeps the duplicate and relates it ("superseded by"). Redirect = identity collapse; DNA = identity kept, relation added. Wikidata IDs "never reused".
   - D8 split matches in spirit: the original keeps its ID and gives up statements. But Wikidata records no relation between the two results, and the manual procedure is a temporary merge then restore from history. DNA's "split into/from" is better specified.
   - Practical merge problems: sitelink conflicts block merges (one link per site per item); unmerge is hard (revert order matters, bots such as KrBot rewrite referrers about 24h later so you must also undo bots; unmerge tracked as Phabricator T237262); tools do not check the subjects are the same.
   - D3 partial: a statement has qualifiers, references and ranks, so information about a relation hangs on the statement. The Help:Statements page does not show whether statements have their own IDs (not confirmed), and statements cannot themselves be related like items. DNA reifies as a full datum.
   - D4: inverse is a property constraint (Q21510855) enforced by reports, not by writing. A quality study (https://arxiv.org/pdf/2107.00156) found about 1.9% inverse violations, but missing inverse properties caused about 5,000 violations; it warns a violation may mean the original statement is wrong, not that the inverse is missing. Directly relevant to DNA's open question "repairing a relation recorded on one end only".
   - D6 partial: Q-id is a registry ID, sitelinks tie items to many wikis (cross-store reference).
4. Topic Maps ISO/IEC 13250 (TMDM), D3/D7/D8: https://www.isotopicmaps.org/sam/sam-model/2006-06-18/ (found via search; the quoted details come from search snippets, not read in full)
   - D3 match: an association is a first-class item with type, scope and role-typed members; it can be reified as a topic (reifiable). Association roles are per association, close to D7's "role that holds only along one relation".
   - D8/D6 differs, and warns: identity is by subject identifiers/locators; topics with equal identifiers are automatically merged (merge = combine into one). Two associations with equal scope and role values merge. DNA chose relate-don't-merge. Topic Maps' merge is the closest standardized treatment of the "duplicate datum" problem and it collapses identity.
   - D10 partial: scope = context in which a statement is valid (a validity scope, not an access-control unit). Different meaning from DNA's context.
   - XTM 1.0 vs 2.0 incompatibility and removal of mergeMap added scope (from snippets).
5. RDF 1.2 triple terms / reification, D3: https://www.w3.org/TR/rdf12-concepts/
   - D3 match: `reifier rdf:reifies <<triple>>`; further statements are about the reifier, which is a node (IRI or blank node), not the triple. Triple terms are not asserted unless also asserted separately. Closest standard to "a relation that carries information is itself a datum".
   - Differs: RDF reifier may stand for a claim, belief, event; one triple can have many reifiers. DNA's relation datum is a concrete thing in a store with each end referring to it. RDF has no per-end naming; inverse is by separate property.
   - RDF-star/RDF 1.2 history (earlier singleton properties, n-ary patterns) not fetched. Unverified.

## Skim list

- "Cool URIs don't change" (1998) https://www.w3.org/Provider/Style/URI : D6 support. "URIs change when there is some information in them which changes" (author, topic, status). Matches DNA's rejection of hierarchy-derived identity. Differs: he assumes one owner controls the whole URI space ("people change them"); DNA assumes the store changes IDs on move (GitHub transfer) outside the owner's control, so alias rather than permanence. Recommends a database mapping stable ids to current locations = an alias table.
- owl:sameAs problem. Halpin, Hayes, McCusker, McGuinness, Thompson 2010, https://link.springer.com/chapter/10.1007/978-3-642-17746-0_20 ; LDOW version https://www.ibiblio.org/hhalpin/homepage/publications/ldow2010.pdf ; survey Raad et al. 2019 https://arxiv.org/abs/1907.10528 ; 2015 "Redux" https://link.springer.com/chapter/10.1007/978-3-319-25591-0_4. D6/D8 caution: sameAs is symmetric and transitive and entails all statements are shared, so it is too strong for most real uses; the 2010 paper proposes eight weaker identity properties and reports an empirical check of randomly sampled sameAs statements. The survey says identity on the web is "broken" and wrong identity links "spread widely". Lesson: DNA's alias (same datum, new native ID) and "superseded by" (different datum, replaced) are weaker than sameAs, which is the direction the critique recommends. I did not read the full text of these papers; error rates unverified (the 2010 paper reports an empirical sample but I did not retrieve the figure).
- owl:inverseOf: one axiom declares property pairs inverse; one assertion implies the other by inference (OWL 2 section 9.2.4; I did not read the section, general knowledge, unverified). Contrast D4: OWL stores one end and infers the other; DNA writes both and does not infer. Wikidata P1696 "implements owl:inverseOf" but is partial and is checked, not inferred.
- LDP https://www.w3.org/TR/ldp/ : containment is server-maintained, lifecycle-bound; membership is separate and can be hasMemberRelation or isMemberOfRelation (both directions of a relation configurable). D5 partial: LDP separates containment (lifecycle) from membership, and a resource may be in several containers. URIs server-assigned and not reused.
- ForgeFed https://forgefed.org/spec/ : D1/D4 match. Cross-server objects keyed by URI; tracker pairing is checked bidirectionally ("SHOULD NOT send a ticket if the bidirectional reference isn't found"): ticketsTrackedBy plus tracksTicketsFor. A move is copy + Move activity, original is set isArchived and movedTo the new one (a forwarding pointer, closer to Wikidata redirect than DNA alias; DNA keeps one identity, ForgeFed gets a new object with a forward link). Forks keep `origin` pointers back. Only first 100k of 523k characters read, so issue dependency and ticket move details unread.
- ARK https://arks.org/about/ : opaque identifiers, replaceable resolver, "persistence means persistent management". Only the index page was read, and it says nothing on splits or merges. Supports D6's separation of ID from location.
- Handle System, DOI, PURL, Solid pods: not fetched. Unverified, no claims made.

## Where DNA is distinctive in this field

- No inferred inverses and no authority for identity: both ends written, reader unions them (D4). Closest are ForgeFed (bidirectional but verified) and Berners-Lee's repeated-statements note. Nobody found that explicitly says "either end alone is enough".
- Merge as relate-not-collapse (D8): everyone found collapses (Wikidata redirect, Topic Maps merge, sameAs) or forwards (ForgeFed movedTo). DNA's approach is nearest to Wikidata's P460 "said to be the same as" stopgap on sitelink conflicts (from Help:Merge), used only when a hard merge is blocked.
- Identity from the store plus an alias table, no minted layer (D6): the registries (DID, Q-id, ARK NAAN) each mint an identity that outlives the store. DNA gives up that stability and takes on the burden of noticing a move when an old handle resolves to a native ID the datum lacks. atproto and ARK suggest a resolver layer is what makes this robust.

## Evidence entries

## Claim SW-1
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: Berners-Lee, Linked Data design issues (2006), section on inverse links
- URL: https://www.w3.org/DesignIssues/LinkedData.html
- Type: official docs
Notes:
- Statements linking things in two documents "must be repeated in each"; admits this breaks one-place storage and needs coordination. Also says reverse links are sometimes omitted (volume, social reasons). Supports D4 as practice; contradicts D9 in the same breath.

## Claim SW-2
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Berners-Lee, Cool URIs don't change
- URL: https://www.w3.org/Provider/Style/URI
- Type: official docs
Notes:
- URIs change when they embed changing information (author, topic, status, file extension). Supports D6 and D5 (identity must not derive from hierarchy). Assumes one owner controls the namespace, unlike DNA's external stores.

## Claim SW-3
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: AT Protocol account spec and AT URI scheme
- URL: https://atproto.com/specs/account and https://atproto.com/specs/at-uri-scheme
- Type: spec
Notes:
- DID is stable identity; handle is mutable and "not durable" in URIs; PDS can change and DID stays. Supports D6 aim (handle is not identity, move keeps identity). Differs: identity is minted by a DID registry, not store + native ID.

## Claim SW-4
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Constellation, atproto-wide backlink index
- URL: https://constellation.microcosm.blue/
- Type: code
Notes:
- Relations are stored at one end (the actor's repo); reverse lookup needs an external index of about 20 billion links per its own page. Shows the cost DNA's second end is meant to avoid, and an alternative to it. Index counts are self-reported.

## Claim SW-5
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Falsehoods programmers believe about ATProto
- URL: https://reiver.link/atproto/falsehoods-programmers-believe/
- Type: critique
Notes:
- Documents real bugs from using handles as keys (renames, reassignment, handle.invalid). Evidence for D6's "handle is not identity". Third-party blog, not official.

## Claim SW-6
Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: Wikidata Help:Merge
- URL: https://www.wikidata.org/wiki/Help:Merge
- Type: official docs
Notes:
- Merge turns the obsolete item into a redirect and moves its content; IDs never reused. Contradicts D8 (DNA keeps the duplicate). Reported problems: sitelink conflicts block merges, unmerge needs ordered reverts plus undoing bots that rewrote referrers, tools do not check the subjects match.

## Claim SW-7
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Wikidata Help:Split an item
- URL: https://www.wikidata.org/wiki/Help:Split_an_item
- Type: official docs
Notes:
- Original item keeps its ID after a split (restored from history). Matches D8 split. No relation recorded between the resulting items; the procedure is manual and uses a temporary merge.

## Claim SW-8
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: A Study of the Quality of Wikidata
- URL: https://arxiv.org/pdf/2107.00156
- Type: paper
Notes:
- Inverse and symmetric constraints are checked after the fact (reports), not written atomically. About 1.9% inverse violations; ~5,000 violations from missing inverse properties. Warns a violation may mean the original statement is wrong, so auto-repair of a one-ended relation is not obviously right. Figures from a search summary; page not opened.

## Claim SW-9
Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: RDF 1.2 Concepts, triple terms and reifiers
- URL: https://www.w3.org/TR/rdf12-concepts/
- Type: spec
Notes:
- `reifier rdf:reifies <<triple>>`; the reifier is a node you can describe, and the triple term is unasserted unless asserted separately. Matches D3. Differences: a reifier can be a claim, belief or event; no per-end naming.

## Claim SW-10
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Topic Maps Data Model (TMDM), ISO/IEC 13250-2
- URL: https://www.isotopicmaps.org/sam/sam-model/2006-06-18/
- Type: spec
Notes:
- Association = type + scope + role items; reifiable. Matches D3 and D7 roles-per-relation. Equal subject identifiers cause automatic merge, contradicting D8's relate-not-merge. Details come from search snippets; spec not read in full.

## Claim SW-11
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Halpin et al., When owl:sameAs isn't the Same (ISWC 2010)
- URL: https://link.springer.com/chapter/10.1007/978-3-642-17746-0_20
- Type: paper
Notes:
- sameAs entails sharing all statements, which is too strong for many real uses; proposes eight weaker identity properties; empirical sample of misuse. Supports DNA using weaker "alias" and "superseded by" over identity merge. Read via abstract/search summary only.

## Claim SW-12
Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: Raad et al., The sameAs Problem: a survey on identity management in the Web of Data
- URL: https://arxiv.org/abs/1907.10528
- Type: paper
Notes:
- Survey says identity on the Web is "broken" and misused identity links have wide-ranging effects. Abstract only read. Caution for D6/D8 at network scale.

## Claim SW-13
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: ForgeFed specification
- URL: https://forgefed.org/spec/
- Type: spec
Notes:
- Ticket tracker link is checked on both ends (ticketsTrackedBy / tracksTicketsFor); implementations should not send if the back-reference is absent. Supports D4 but stricter than DNA (requires both). Move = copy + Move activity, original archived with movedTo; forwarding pointer, not alias on one identity. Only first fifth of the spec read.

## Claim SW-14
Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: W3C Linked Data Platform 1.0
- URL: https://www.w3.org/TR/ldp/
- Type: spec
Notes:
- Containment (lifecycle, server-maintained) separate from membership (any URI; hasMemberRelation or isMemberOfRelation chooses direction). Partial D5: grouping is a relation, and membership is not exclusive. Does not address identity directly.
