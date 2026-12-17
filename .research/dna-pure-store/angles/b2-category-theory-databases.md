# B2: Category theory applied to databases

Tested claim: "Category theory gives a store where everything is a datum a sound, usable foundation: schemas as categories, instances as functors, and migrations and integrations as functors between them (Spivak), and this has delivered working tools, not only theory."

Method note: all quotes below came through WebFetch/WebSearch, which runs a small model over the page. Several arXiv/PDF files could not be read as text (see the last section), so quotes from those are only as good as that extraction. Quotes were kept short as the tool enforced a 125-character limit.

## Summary

- Sound: yes, as mathematics. A schema is a finitely presented category, an instance is a set-valued functor, and a schema morphism F gives three adjoint migration functors (Delta pulls back, Sigma = left Kan extension, Pi = right Kan extension). Spivak & Wisnesky prove the algebra built from them (FQL) equals select-project-product-union plus key generation (B2-01, B2-02).
- Usable as a store: no. The one reference implementation, CQL, states "CQL is not a database management system: it neither stores nor updates data." It is a single-node, in-memory ETL/integration language (B2-04). The categorical model describes a database state and transformations between states; it has no theory of continuous edits in the sense of T1/T2.
- Working tools exist but are narrow and thinly evidenced: CQL (Conexus AI), Catlab/acsets (AlgebraicJulia), CatColab (pre-alpha as of Oct 2024). Public "industrial" claims are a simplified finance example with no scale or customer, plus 2026 proof-of-concept papers. I found no named customer or deployment and no independent benchmark (B2-05, B2-06, B2-07, B2-12).
- T3 (task joins a project and gains its fields): a good fit conceptually. Adding a table or columns is a schema morphism C -> D, and Sigma_F moves existing instances into the grown schema, filling new columns with labeled nulls. But this migrates a whole instance at once, offline, as a batch; it does not model a per-task, run-time schema that differs between tasks. Per-datum schema growth is not what the functor story describes (B2-03, B2-09).
- Ologs: arrows are functions (aspects), types are boxes. Arrows are NOT themselves objects. A non-functional relation (many-to-many, n-ary) is turned into a new box (a subset of a product), i.e. reified as a datum with arrows out to the participants (a span). That matches DNA's "a relation that carries information is itself a datum", but only for relations; the olog rules do not let an arrow carry data (B2-08, B2-09).
- Views and editing through a view: lens theory (Foster/Pierce, Diskin delta lenses, Johnson/Rosebrugh/Wood) is the real answer to the view-update problem and is categorical (lens = algebra of a monad; delta lens relates to split opfibrations). Practical uptake is one clear case: Augeas, config files, strings and trees, not databases (B2-10, B2-11).
- Purity: categorical models treat an instance as an immutable value and a migration as a pure function. That supports "database as a value", but gives no help with the cost of making each edit a new value. I did not find a source on monads-for-effects applied to databases in this angle; treat as not covered (B2-13).
- T1, T2, T4: this angle does not speak to them directly. Instances are static, so every edit is "a new instance", and the literature is silent on how to do that cheaply or how to remove content from history. Say so; do not infer more.
- Overall verdict: mixed. Sound foundation for schema-level reasoning (migration, integration, provenance, composition of mappings). Not shown as a foundation for an updating store. Tool delivery is real but small and unverifiable at scale.

## Claims

### B2-01
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Spivak, Functorial Data Migration (arXiv 1009.1166)
- URL: https://arxiv.org/abs/1009.1166
- Type: paper
Notes:
- Quote: "A database schema is a small category and an instance is a set-valued functor on it."
- Quote (paraphrase by fetch tool, abstract): mappings between schemas give rise to three "data migration functors", which can replace conjunctive and disjunctive queries; the paper also links databases to functional programming.
- Delta/Sigma/Pi names are not on the abstract page; they come from the paper body and Spivak & Wisnesky (see B2-02). Confirms the tested claim's first half. It is a theory paper.

### B2-02
Date: 2026-12-16
Status: supports
Confidence: high
Source:
- Label: Spivak & Wisnesky, Relational Foundations for Functorial Data Migration (arXiv 1212.5303)
- URL: https://arxiv.org/abs/1212.5303
- Type: paper
Notes:
- Quote: "A schema $S$ is a finitely-presented category, and the collection of all $S$-instances forms a category."
- A functor F: S -> T gives three adjoint functors: Sigma_F and Pi_F move instances S to T, Delta_F moves T back to S. The derived algebra FQL is closed under composition and equivalent to SPCU plus key generation. This is the strongest "sound" evidence: the categorical language is exactly as expressive as a known relational fragment, so it is not a vacuous re-description. It stays within conjunctive/union queries.

### B2-03
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: search extract of Spivak & Wisnesky Figure 2 and Spivak 1009.1166 (Example 2.2.5)
- URL: https://arxiv.org/pdf/1212.5303v6 ; https://arxiv.org/pdf/1009.1166
- Type: paper
Notes:
- Quote (from the extract): after Sigma_F, N holds rows like "a | Alice | $100 | null1" and "d null4 | null5 | 20" (labeled nulls for missing columns). Also: "each data migration functor is a kind of tool for schema evolution."
- For T3: a task joining a project is a schema morphism from the old task schema into one with the project's extra fields. Sigma_F pushes forward the existing instance, new fields get labeled nulls. So yes, T3 is a Sigma-shaped operation at schema level.
- Caveat 1: this is a whole-instance migration. T3 in DNA is per-task, at run time, in a store where tasks of different projects coexist with different field sets. The functor model fits "one schema per instance". A per-entry schema would need a family of schemas over the entries (a fibration/indexed structure); I found no source in this angle that works that out for databases.
- Caveat 2: Pi vs Sigma choice (join-like vs union-like) matters and is not obvious to an implementer.
- The extract was produced by a search tool, not read from the PDF; the figure text is secondary.

### B2-04
Date: 2026-12-16
Status: contradicts
Confidence: high
Source:
- Label: CQL home page
- URL: https://categoricaldata.net/
- Type: official docs (project's own claim; weak as evidence of adoption, strong as evidence of scope)
Notes:
- Quote: "CQL is not a database management system: it neither stores nor updates data."
- Quote: "Open-source CQL is production-ready for single-node in-memory data processing workloads"
- Quote: "a canonical functional programming language and IDE whose scalability is similar to that of SQL and chase engines."
- The flagship tool of the approach is explicitly not a store. It does batch transformation of immutable inputs to outputs. This undercuts "usable foundation for a store" (as opposed to a migration/integration layer). It also fits a pure model: CQL is pure because it never updates.

### B2-05
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Conexus, Financial Reporting Data Warehousing with CQL (2019)
- URL: https://conexus.com/financial-reporting-data-warehousing-with-cql
- Type: blog / white paper
Notes:
- Quote: CQL allows "the early identification of and solution to many common data warehousing problems"
- Page uses "a simplified financial reporting example"; no data volumes, no customer, no metrics, no stated limitations (fetch tool's reading). This is the main "industrial case study" listed for finance. Context only; weak evidence.

### B2-06
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Conexus AI home page (fetched 2026-12-16; page dated July 2026)
- URL: https://conexus.com
- Type: official docs / marketing
Notes:
- Fetch tool summary: Conexus now calls itself "a formal-verification company for enterprise data and documents"; products include Project Integrity, Migration Assurance, Query Intelligence, Litigation Intelligence; "No customers are named" except an unnamed "Fortune 50 financial institution"; CQL is not mentioned anywhere on the page; funding not mentioned.
- Post-mid-2026 page, verify. So the company is active but has pivoted its public positioning towards verification/AI; CQL is not front and centre. The company claim "one mapping per source" ("Eleven sources, eleven mappings. Not 110.") is the integration-by-pushout idea marketed. No independent confirmation.

### B2-07
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: CategoricalData/CQL GitHub repository
- URL: https://github.com/CategoricalData/CQL
- Type: code
Notes:
- Fetch tool summary: 382 commits, 59 open issues, 366 stars, 34 forks, Java/Gradle; copyright Conexus AI, Inc.; license BSD-3 but "for non-commercial use and exploratory/evaluative commercial use; contact us for other licenses." Last commit date could not be read. README lists related projects: archived FQL, CatColab, AlgebraicJulia, a Haskell CQL port; has an AI-contribution policy.
- So CQL is maintained in some form, small community, and its licence is not open source for production commercial use. The earlier FQL tool is archived. Licence wording is the fetch tool's paraphrase plus one quote; verify against the LICENSE file.

### B2-08
Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Spivak & Kent, Ologs (PLoS ONE 2012)
- URL: https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0024274
- Type: paper
Notes:
- Quote: "The objects represent types of things"; arrows "represent functional relationships"; "Note that in type theory, what we here call aspects are called functions."
- Quote: "There are many relationships that are not functional, and these cannot be considered aspects."
- Quote: "arrows in a semantic network need not indicate functions; they can be relations."
- Quote: each element "must have precisely one arrow emanating from it."
- In an olog, arrows are not objects. A non-functional relation is drawn as its own box: a subset of a product, with arrows to the participants (person/paper/journal example: the relation box "represents a proper subset of" the full product). That is reification of relations as objects and is a close match to DNA's relation-as-datum for relations with their own identity. It does not give the other direction: an arrow cannot be a datum while staying an arrow. Only the first 100,000 characters of the page were read.
- Ologs insist on single-valued arrows, so "a task has many labels" must become a box, not a field. This is a design discipline DNA would have to adopt or not.

### B2-09
Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: Spivak & Kent (above) and Schultz, Spivak, Vasilakopoulou, Wisnesky, Algebraic Databases
- URL: https://arxiv.org/pdf/1602.03501 ; https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0024274
- Type: paper
Notes:
- Categorically, an n-ary relation is a span (or n-fold wide span) A <- R -> B with R an object, i.e. a reified datum with identity; cospans/pushouts appear for gluing and integration. In the categorical database model a many-to-many relation is exactly a table with foreign keys, which is a node with outgoing edges. This is established standard category theory; the olog quote in B2-08 shows Spivak uses the same move. I did not find a source arguing for "relations of relations" (higher arrows, 2-categories) in databases; the olog text keeps arrows and objects separate. Wide-span claim is my own categorical gloss, not a read quote.

### B2-10
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Johnson, Rosebrugh, Wood, Lenses, fibrations and universal translations (Math. Struct. Comp. Sci. 2012) and related; search extracts
- URL: https://mta.ca/~rrosebru/articles/lfut.pdf ; https://researchers.mq.edu.au/en/publications/algebras-and-update-strategies/
- Type: paper
Notes:
- Quote: they "show that these two theories of database view updatability are linked by the notion of 'lens' which is an algebra for a monad."
- Quote: "constant complement view updating strategy also corresponds to a lens for a categorical database model."
- Quote: "universal view updating is more general than constant complement updating."
- Relevance to DNA: views composed on read, and edit-through-view, is the view-update problem. Category theory gives a clean statement and conditions (lens laws, put-put, fibrations) under which edit-through-view is well defined. It also shows the problem has no general solution without extra structure (constant complement or universality). I could only read search extracts, not the papers; no implementation was found.

### B2-11
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Diskin, Xiong, Czarnecki delta lenses; Boomerang / Augeas
- URL: https://link.springer.com/chapter/10.1007/978-3-642-24485-8_22 ; https://www.seas.upenn.edu/~harmony/ ; https://www.cs.cornell.edu/~jnfoster/papers/jnfoster-dissertation.pdf
- Type: paper / maintainer write-up
Notes:
- Quote (Diskin et al., abstract): "A bidirectional transformation (BX) keeps a pair of interrelated models synchronized."
- Quote (via search extract of Foster's dissertation): "Our design for Boomerang has recently been adopted in industry" (Augeas, Red Hat); Augeas lenses exist for "nearly all of the standard configuration file formats usually found in a Linux system." Boomerang last stable release 0.2, September 2009.
- Delta lenses propagate edits (deltas) rather than states, which is the closest match to DNA's edit stream and "edits happen everywhere continuously". The search found no practical use of delta lenses for database view updates; applications were model-driven engineering and a machine-learning paper. Augeas is a genuine tool, but on text/trees, not stores. The dissertation PDF could not be read as text, so the Foster quote is from a search summary.

### B2-12
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Categorical Approach to Semantic Interoperability across Building Lifecycle (arXiv 2601.16663)
- URL: https://arxiv.org/html/2601.16663
- Type: paper (post-mid-2026? posted January 2026; verify)
Notes:
- Quote: "proof-of-concept examples address only IFC-BRICK-REC integration"; "empirical validation on realistic building models is needed."
- Quote: "theory extension specification currently requires knowledge beyond typical building science education"; "performance benchmarking against current SPARQL implementations remains future work."
- In CQL code: sigma pushes sources into a combined schema, delta pulls chased result back to each source. Most recent independent-ish use of CQL I found: five rooms, simplified schemas, hand-written instances, no benchmarks, first-order-logic knowledge required. Evidence of usability limits and of the "still proof of concept in 2026" state. Only 100,000 characters of the page were read.

### B2-13
Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: Spivak, Functorial Data Migration abstract; CQL home page
- URL: https://arxiv.org/abs/1009.1166 ; https://categoricaldata.net/
- Type: paper / official docs
Notes:
- Quote: the paper "links databases to functional programming through a functor from the schema to the language's category of types" (fetch tool paraphrase).
- Quote: CQL "perfect provenance: every row in the output of an CQL program contains a lineage" (via search extract).
- Purity in this literature is definitional: an instance is a value (a functor), migration is a pure function between instance categories, provenance falls out because outputs are computed from inputs. Nothing in what I read treats updates, effects or monads for state in the database sense (the monad appears only in the lens papers, B2-10). Monads-for-effects is standard functional-programming theory (Moggi) but I did not read a source applying it to a database in this angle; mark as not covered.

### B2-14
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Hacker News thread "Applied Category Theory (2019) [video]"
- URL: https://news.ycombinator.com/item?id=23048149
- Type: blog (comments)
Notes:
- Skeptic: "never seen anyone actually use any of this stuff to make a deliverable piece of software that is notably better than what developers can readily produce using traditional procedural languages."
- Reply from a person who says they are on the CQL team: "We're using applied category theory quite heavily in the design and implementation of the categorical query language CQL"; category theory gave "algorithms that are missing from SQL (such as for left Kan extensions)" and compile-time checking of queries against integrity constraints.
- Another comment (item 16676614): the Haskell Postgres library Opaleye was inspired by Spivak's work.
- Practitioner voice is thin: one skeptic, one team member, one inspired-library author. The honest reading: category theory contributed algorithms and checking inside CQL and ideas to other libraries; no widely used store rests on it. Comments via search extract, unverified in context.

### B2-15
Date: 2026-12-16
Status: mixed
Confidence: medium
Source:
- Label: Catlab/acsets paper and CatColab announcement
- URL: https://arxiv.org/pdf/2106.04703 ; https://topos.institute/blog/2024-10-02-introducing-catcolab/
- Type: paper / maintainer write-up
Notes:
- From search extracts: acsets are "an efficient in-memory implementation of categorical databases" and "a joint generalization of graphs and data frames"; 2022 slides claim Catlab.Graphs has performance comparable with LightGraphs.jl; CatColab announced as "the first pre-alpha release of our new software CatColab 0.1: Hummingbird" (October 2024), with instances still the planned next step; Catlab docs say more work is needed before dynamic acsets replace static acsets.
- This is the other working line: in-memory categorical data structures for scientific computing (Petri nets, stock-flow), not a persistent multi-user store. Status after 2024 not verified.

## Contradictions

- Tested claim says "working tools"; the tools exist (CQL, Catlab, CatColab) but the vendor itself says CQL is not a database, and CatColab was pre-alpha. "Delivered working tools" holds for batch integration and in-memory modelling, not for a store.
- Conexus pages show a 2026 company with named-customer-free marketing and no CQL mention (B2-06) while the GitHub README still positions CQL as a reference implementation (B2-07). Whether CQL is still a strategic product is unresolved.
- Ologs insist every arrow is a function (B2-08) while DNA wants any relation, including many-valued and n-ary, as a datum. The olog resolves it by reifying, which agrees with DNA, but the discipline is stricter than DNA's.
- Lens literature says edit-through-view is solvable (B2-10) while also showing it is not solvable in general; both are true, with conditions.

## Thin evidence and open questions

- No named customer, no scale, no benchmark for CQL in any source I could open. The claim "reported industrial uses" rests on the vendor's own list (manufacturing 2017, finance 2019, power grids, quantum chemistry, FIBO to RDF), which I saw only through a search summary of categoricaldata.net.
- No source on per-entry schemas that grow at run time (T3 at the datum level). The functor model gives whole-instance migration only.
- No source on continuous editing (T1, T2) or true deletion (T4) in a categorical database. Instances are static values; how to apply a delta cheaply is not addressed. Delta lenses are the nearest thing and have no database deployment found.
- Monads and effects for databases: not researched here.
- CQL decidability and termination limits (the chase, word problem) were not confirmed from a readable source; the search extract only hints that instances can be "infinite or inconsistent".
- Reasons for limited adoption are my inference from sources (not a store, FOL knowledge needed, licence, small team); no source states them directly.

## Sources that could not be opened

- arXiv 1102.1889 (olog) as PDF, arXiv 1503.03571 (Algebraic Data Integration), and Foster's dissertation PDF: returned as binary; no pdftotext/pypdf available. The olog quotes come from the PLoS ONE HTML instead; the other two are cited only through search summaries.
- CQL repository last-commit date and release list: not shown in the fetch.
- Full text of Spivak 1009.1166 body (Delta/Sigma/Pi definitions, Example 2.2.5): only the abstract page and a search extract were read.
- Johnson/Rosebrugh/Wood PDFs, Diskin et al. papers: search extracts only.
- Ryan Wisnesky/Conexus customer or funding information: not found.
