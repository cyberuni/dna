# A1: schema languages that check existing data

Fetched 2026-12-27. "inference" marks my own reading. It is not a source's claim.

| System | C1 value older than type | C2 type as datum | C3 past answer stays | C4 two types for one field | C5 unknown type | C6 combine, limit, grow | C7 short to write |
|---|---|---|---|---|---|---|---|
| spec 1 | checks on demand | name to macro-built object, form on request | no: registry is mutable | last def wins | error for unknown name, unregistered key unchecked | and, or, sets, open maps | one line of code |
| spec 2 (alpha) | same | forms are data | registry still mutable | union of schemas | same design | optionality moved to select | one line of code |
| Malli | checks on demand | plain data, can be stored | only if data and registry are kept (inference) | merge and union utilities | throws invalid-schema | and, or, enum, min, max, open maps | very short vector |
| CUE | unify data with schema | source text in versioned modules | module versions are immutable, language version gates meaning | unify: both must hold, conflict is bottom | newer language version is an error | unify only narrows, disjunction at definition widens | very short |
| JSON Schema published | checks on demand | JSON document with URI and dialect | no: drafts changed meaning | allOf, anyOf, oneOf | ignore keyword, refuse required vocabulary | allOf narrows, closed objects resist extension | verbose JSON |
| JSON Schema v1 (unreleased) | same | same | promises compatibility within v1 | same | refuse keyword and format | same | verbose JSON |

### A1-01 spec chose code over a data DSL, on purpose
- status: confirmed
- confidence: strong
- source.label: clojure.spec rationale
- source.url: https://clojure.org/about/spec
- source.type: maintainer rationale
- notes: The predicate set is open and already exists as functions. Turning them into data was judged to add little and to cost precision. The form is captured for docs and errors. The same page says general predicate equality is out of scope, so compatibility checks only cover sets and regex forms. (C2, C6)
### A1-02 spec 2 reports that macros made specs hard to build by program
- status: confirmed
- confidence: strong
- source.label: spec-alpha2 wiki, differences
- source.url: https://github.com/clojure/spec-alpha2/wiki/Differences-from-spec.alpha
- source.type: maintainer design notes
- notes: Spec 1 macros mixed evaluated objects and nested forms. Building a form needed eval or more macros. Spec 2 separates symbolic specs (lists, qualified keywords, qualified symbols, sets) from spec objects, with resolve-spec and form as inverses. Predicates are still referred to by symbol, so a reader needs the same code (inference). (C2, C5)
### A1-03 spec names live in a mutable global registry, and redefining replaces
- status: confirmed
- confidence: strong
- source.label: spec.alpha source
- source.url: https://github.com/clojure/spec.alpha/blob/master/src/main/clojure/clojure/spec/alpha.clj
- source.type: source code
- notes: def swaps the registry atom. No history or author is kept. An unknown name throws 'Unable to resolve spec'. (C2, C3, C5)
### A1-04 spec types the attribute, not the map, and checks every registered key
- status: confirmed
- confidence: strong
- source.label: spec guide
- source.url: https://clojure.org/guides/spec
- source.type: official guide
- notes: s/keys lists only required and optional names. Every registered namespaced key present is checked, listed or not. Inference: registering a spec for a key later can make old maps invalid with no change to them or to the map spec. (C1, C3)
### A1-05 Hickey: optionality belongs to the use, not to the type or the aggregate
- status: confirmed
- confidence: strong
- source.label: Maybe Not transcript
- source.url: https://github.com/matthiasn/talk-transcripts/blob/master/Hickey_Rich/MaybeNot.md
- source.type: maintainer talk
- notes: A name is a string. Not knowing it is a different fact, shown by leaving the key out. He calls optionality in aggregate definitions a mistake and says 'I made this mistake too in spec'. Spec 2 moves it to select. (C1, C6)
### A1-06 Spec 2 splits schema (what may travel together) from select (what this context requires)
- status: confirmed
- confidence: strong
- source.label: spec-alpha2 wiki, schema and select
- source.url: https://github.com/clojure/spec-alpha2/wiki/Schema-and-select
- source.type: maintainer design notes
- notes: Schemas declare no required keys. Select names them per use, including nested keys. The page says everything may change. (C6) No release: the README (https://github.com/clojure/spec-alpha2) calls it work in progress. The last commit seen is a build change dated 2025-12-30. I found no statement that it is abandoned.
### A1-07 Hickey: growth is accretion, relaxation, fixation; breakage is requiring more or providing less
- status: confirmed
- confidence: strong
- source.label: Spec-ulation transcript
- source.url: https://github.com/matthiasn/talk-transcripts/blob/master/Hickey_Rich/Spec_ulation.md
- source.type: maintainer talk
- notes: 'Adding stuff is growth. Period.' Removing is always breakage. To break, use a new name. Inference: narrowing a field's type requires more of writers, so by this rule it is breakage, while widening is growth for writers but weakens the promise to readers. (C1, C6)
### A1-08 Hickey: forbidding in a spec turns growth into breakage
- status: confirmed
- confidence: strong
- source.label: Spec-ulation transcript
- source.url: https://github.com/matthiasn/talk-transcripts/blob/master/Hickey_Rich/Spec_ulation.md
- source.type: maintainer talk
- notes: Specs say what you can do, not what you cannot. Open maps. Readers must ignore, or have a policy for, what they do not know. Strict checks go in a separate layer. New names to grow would cascade upward, which spec is built to avoid. (C5, C6)
### A1-09 spec 2 keeps open maps and adds closed checking as a call option
- status: confirmed
- confidence: strong
- source.label: spec-alpha2 wiki, differences
- source.url: https://github.com/clojure/spec-alpha2/wiki/Differences-from-spec.alpha
- source.type: maintainer design notes
- notes: Closedness is passed to valid? at check time, not stored in the spec. It is meant for typos and fragile callees. (C6)
### A1-10 Malli made schemas data so they can be edited at run time, stored and sent
- status: confirmed
- confidence: strong
- source.label: Malli README, motivation; Metosin blog (https://www.metosin.fi/blog/malli)
- source.url: https://github.com/metosin/malli/blob/master/README.md
- source.type: maintainer rationale
- notes: The goal is multi-tenant systems with models in a database and over the wire. They say Schema was hard to serialize, and spec is 'opinionated with macros, global registry' with no value transformation. (C2)
### A1-11 Data gains stop at functions: stored predicates need an interpreter
- status: confirmed
- confidence: strong
- source.label: Malli README, persisting and serializable functions
- source.url: https://github.com/metosin/malli/blob/master/README.md
- source.type: official docs
- notes: Schemas round-trip as EDN with no eval. A quoted fn needs SCI or cherry. Without it the reader throws sci-not-available. The README warns that SCI is not termination safe for untrusted sources. (C2, C5)
### A1-12 Malli refuses a type it does not have in its registry
- status: confirmed
- confidence: strong
- source.label: Malli README, registry
- source.url: https://github.com/metosin/malli/blob/master/README.md
- source.type: official docs
- notes: The README shows m/validate on :int failing with invalid-schema when :int is not registered. Inference: an older Malli reading a newer stored type fails the same way. It does not skip it. The :multi schema has an explicit default branch for unknown dispatch values, which is about data, not types. (C5) The default registry is immutable and mutability is opt-in, unlike spec. Maps are open by default and can be closed. (C3, C6)
### A1-13 Being data did not remove versioning problems in Malli
- status: confirmed
- confidence: supporting
- source.label: Malli changelog and README
- source.url: https://github.com/metosin/malli/blob/master/CHANGELOG.md
- source.type: changelog
- notes: Releases list BREAKING changes in behavior, for example how extra keys are stripped from open maps and how values decode. Map syntax was removed in 0.11.0. The README still says not to persist its AST form. I saw no version marker in a stored schema (see Not found). (C3, C5)
### A1-14 JSON Schema 2020-12: unknown keywords are annotations; an unknown required vocabulary is refused
- status: confirmed
- confidence: strong
- source.label: 2020-12 core
- source.url: https://json-schema.org/draft/2020-12/json-schema-core
- source.type: specification
- notes: The author of the dialect marks each vocabulary true or false in $vocabulary. True: a reader that lacks it MUST refuse. False: it SHOULD go on. Unknown keywords SHOULD be collected as annotations. So the writer, not the reader, says which unknowns matter. (C5) $vocabulary was later pulled from the stable release as unfinished (https://github.com/json-schema-org/json-schema-spec/blob/main/adr/2024-05-08-extract-unstable-keywords.md).
### A1-15 Ignoring unknown keywords blocked the compatibility promise
- status: confirmed
- confidence: strong
- source.label: The Last Breaking Change (2023)
- source.url: https://json-schema.org/blog/posts/the-last-breaking-change
- source.type: maintainer rationale
- notes: A user's custom keyword is silently kept. A later release defines the same word with a different value type, and the schema breaks. So v-next forbids unknown keywords. Cost named by the authors: many users' schemas break once. (C5, C6)
### A1-16 Users needed custom keywords, so x- was reserved for pure annotations
- status: confirmed
- confidence: strong
- source.label: Custom Annotations Will Continue
- source.url: https://json-schema.org/blog/posts/custom-annotations-will-continue
- source.type: maintainer rationale
- notes: Feedback showed wide use of custom keywords. x- words are collected and never affect validation, and will never be defined by the standard. Inference: this is a namespace split between 'safe to ignore' and 'must understand'. (C5)
### A1-17 Planned v1 refuses unknown keywords, unknown formats and unknown dialect
- status: confirmed
- confidence: strong
- source.label: json-schema-spec main, core and validation
- source.url: https://github.com/json-schema-org/json-schema-spec/blob/main/specs/jsonschema-core.md
- source.type: draft specification
- notes: Core: MUST refuse keywords it cannot process; MUST refuse when no dialect can be found. Validation (https://github.com/json-schema-org/json-schema-spec/blob/main/specs/jsonschema-validation.md): MUST refuse a format value it does not support. v1 schemas stay compatible with later v1 releases. Not yet released: the official page (https://json-schema.org/specification) names 2020-12 as current. (C5)
### A1-18 The IETF draft keeps the ignore rule
- status: confirmed
- confidence: strong
- source.label: draft-ietf-jsonschema-json-schema-04, 14 October 2026, section 12.5
- source.url: https://datatracker.ietf.org/doc/draft-ietf-jsonschema-json-schema/
- source.type: internet draft
- notes: Unknown keywords SHOULD be treated as annotations and otherwise MUST be ignored. A second live track with the opposite answer to C5.
### A1-19 format as annotation or assertion changed twice, and both moves had a cost
- status: confirmed
- confidence: strong
- source.label: ADR 2024-11-02
- source.url: https://github.com/json-schema-org/json-schema-spec/blob/main/adr/2024-11-2-assertion-format.md
- source.type: decision record
- notes: Never required early on, so support was spotty. 2019-09 made it annotation by default. 2020-12 split two vocabularies. Users still expected it to validate, so v1 asserts. Listed costs: breaking change, older schemas without $schema may change outcome, more work for implementers. (C3, C5)
### A1-20 Later drafts changed what existing schema text means
- status: confirmed
- confidence: strong
- source.label: 2019-09 release notes
- source.url: https://json-schema.org/draft/2019-09/release-notes
- source.type: release notes
- notes: Stated reason: inconsistent implementations. In draft-07 it was on, though maybe unimplemented. The same release let other keywords act next to $ref, where before they had no effect. Same schema text, different verdict. (C3) 2020-12 then replaced items and additionalItems with prefixItems and items (https://json-schema.org/draft/2020-12/release-notes), and draft-06 changed exclusiveMinimum from boolean to number (https://json-schema.org/draft-06/json-schema-release-notes). $schema says which rules apply, if present.
### A1-21 The project moved to one mutable spec text with stability levels
- status: confirmed
- confidence: strong
- source.label: ADR 2022-11-02
- source.url: https://github.com/json-schema-org/json-schema-spec/blob/main/adr/2022-11-stable-spec.md
- source.type: decision record
- notes: Picked over immutable replacing releases. Stable features must stay forward and backward compatible. Downside named: harder to track when changes happen. A feature needs about two years to become stable. (C3, C6)
### A1-22 A closed object cannot be extended by composition
- status: confirmed
- confidence: strong
- source.label: Understanding JSON Schema, object
- source.url: https://json-schema.org/understanding-json-schema/reference/object
- source.type: official docs
- notes: additionalProperties sees only its own subschema, so allOf plus a new property fails when the base is closed. 2019-09 added unevaluatedProperties to see across subschemas. allOf can only add limits (inference). (C6)
### A1-23 CUE: types and values are one lattice; unification is order independent
- status: confirmed
- confidence: strong
- source.label: CUE spec, unification; The Logic of CUE (https://cuelang.org/docs/concept/the-logic-of-cue/)
- source.url: https://github.com/cue-lang/cue/blob/master/doc/ref/spec.md
- source.type: specification
- notes: a & b is commutative, associative, idempotent. A conflict is bottom. A bound like >=2 is a disjunction of values, so number limits and enums are the same kind of thing. Inference: two authors' types combine with no order or priority, and disagreement shows as a conflict rather than a winner. (C4, C6)
### A1-24 CUE defines backward compatibility as subsumption
- status: confirmed
- confidence: strong
- source.label: The Logic of CUE
- source.url: https://cuelang.org/docs/concept/the-logic-of-cue/
- source.type: maintainer design page
- notes: The new version must subsume the old: it may not forbid what was allowed. An optional field may become required in an instance, and conflicting optional constraints only forbid the field. (C1, C6)
### A1-25 CUE defaults: order independent, and two conflicting defaults give no default
- status: confirmed
- confidence: strong
- source.label: CUE spec, default values
- source.url: https://github.com/cue-lang/cue/blob/master/doc/ref/spec.md
- source.type: specification
- notes: Defaults are marked disjuncts. (*"tcp"|"udp") & (*"udp"|"tcp") leaves both and no default. There is no override: a later layer cannot replace a value, only add limits. The spec has a TODO saying the formulation needs more work. (C4)
### A1-26 Closing structs was for typos and exclusivity, not for forbidding API growth
- status: confirmed
- confidence: strong
- source.label: CUE issue 822 (mpvl and myitcv, copied 2021)
- source.url: https://github.com/cue-lang/cue/issues/822
- source.type: design proposal
- notes: Structs are open; definitions close them. The proposal says APIs should be open by definition and CUE has no way to promise never to add a field. Closed read as closed for extension is a misreading. (C6)
### A1-27 Embedding that silently opened closed structs confused users and was replaced
- status: confirmed
- confidence: strong
- source.label: CUE proposal 4032
- source.url: https://github.com/cue-lang/proposal/blob/main/designs/language/4032-ignoreclosed.md
- source.type: design proposal
- notes: Position in the source decided whether fields were enforced. The replacement is an explicit postfix ... operator. (C6)
### A1-28 CUE changes meaning behind a per-module language version
- status: confirmed
- confidence: strong
- source.label: CUE v0.18.0 release notes
- source.url: https://github.com/cue-lang/cue/releases/tag/v0.18.0
- source.type: release notes
- notes: Embedding became strict from language version v0.18.0. Older modules keep old meaning. cue mod upgrade rewrites files. A file at the new version cannot go back. Each dependency is read at its own declared version. A proposed openlists change ships a rewrite that keeps meaning. (C3, C6)
### A1-29 An older CUE refuses a module that declares a newer language version
- status: confirmed
- confidence: strong
- source.label: CUE modules reference
- source.url: https://cuelang.org/docs/reference/modules/
- source.type: official docs
- notes: 'If an earlier version of CUE is used, an error will be given.' Module versions are immutable snapshots. Attributes, the @ form, never affect evaluation, so they are the ignorable channel (https://github.com/cue-lang/cue/blob/master/doc/ref/spec.md). (C3, C5)
### A1-30 None of these stores a validity verdict with the data
- status: unconfirmed (inference)
- confidence: weak
- source.label: inference from the sources above
- source.url: https://clojure.org/guides/spec
- source.type: inference
- notes: All four check when asked. After a schema change, old data is untouched and simply fails or passes at the next check. Only CUE (subsumption) and spec's rationale (promised compatibility tools) speak of comparing two versions of a type. (C1)

## Contradictions

- C5 has two live answers inside JSON Schema. The v1 text says refuse (A1-17). The IETF draft says annotate and ignore (A1-18).
- The format ADR header says "proposed" while its body says the TSC decided. The main validation text does say assert and refuse.
- Hickey says specs should not prohibit (A1-08). CUE definitions are closed by default, and v1 JSON Schema forbids unknown keywords. These close different things: CUE closes data fields, v1 closes the type language, Hickey spoke of data.
- spec's rationale says forms are already data, so datafying adds little (A1-01). Spec 2 found the macro form was not enough to build specs by program (A1-02).
- Ignoring unknowns lets old readers go on, but a later keyword can change the verdict (A1-15). Refusing keeps verdicts stable, but old readers stop.

## Not found

- Whether spec ever shipped the promised compatibility checking tool.
- A Malli rule for versioning stored schemas, or for an older Malli meeting a newer type. I tested nothing.
- A JSON Schema rule that the schema behind a URI or $id must never change.
- A shipped CUE command that checks two schema versions for compatibility. Only the design claim was seen.
- A first-hand report of stored data lost or rejected in production after a schema change, in any of the four.
- Whether any of the four records who wrote a type, or its corrections, inside the type itself. I saw none (C2, inference: left to version control).
- Metosin issue threads on unknown types. None surfaced in search.
