# Evidence

The full entries, with more sources, are in `angles/` (A1, A2, A3). "Checked" means that the source was opened again for the synthesis.

## E01 JSON Schema's planned v1 refuses unknown keywords, because an ignored one can later get a meaning

- date: 2026-12-27
- status: supports
- confidence: high
- source.label: JSON Schema core, main branch; The Last Breaking Change
- source.url: https://github.com/json-schema-org/json-schema-spec/blob/main/specs/jsonschema-core.md ; https://json-schema.org/blog/posts/the-last-breaking-change
- source.type: draft specification; maintainer rationale
- notes: A1-15, A1-17. The rule was checked. v1 is not released.

## E02 JSON Schema 2020-12 and the IETF draft keep or ignore unknown keywords

- date: 2026-12-27
- status: contradicts
- confidence: high
- source.label: 2020-12 core; draft-ietf-jsonschema-json-schema-04
- source.url: https://json-schema.org/draft/2020-12/json-schema-core ; https://datatracker.ietf.org/doc/draft-ietf-jsonschema-json-schema/
- source.type: specification; internet draft
- notes: A1-14, A1-18. 2020-12 was checked.

## E03 spec's macros made schemas hard to build by program

- date: 2026-12-27
- status: supports
- confidence: high
- source.label: spec-alpha2 wiki
- source.url: https://github.com/clojure/spec-alpha2/wiki/Differences-from-spec.alpha
- source.type: maintainer design notes
- notes: A1-02.

## E04 Malli made schemas data to store and send them; stored functions need an interpreter that is not safe for untrusted sources

- date: 2026-12-27
- status: supports
- confidence: high
- source.label: Malli README
- source.url: https://github.com/metosin/malli/blob/master/README.md
- source.type: maintainer rationale
- notes: A1-10, A1-11.

## E05 Common Lisp reads several types on one variable or slot as their intersection

- date: 2026-12-27
- status: contradicts
- confidence: high
- source.label: CLHS declaration TYPE; CLHS 7.5.3
- source.url: https://www.lispworks.com/documentation/HyperSpec/Body/d_type.htm ; https://www.lispworks.com/documentation/HyperSpec/Body/07_ec.htm
- source.type: standard
- notes: A2-08. Checked. Used only while a type is undecided after a merge.

## E06 A Lisp type with `satisfies` names a function, and makes comparing types undecidable

- date: 2026-12-27
- status: supports
- confidence: high
- source.label: CLHS satisfies; Baker
- source.url: https://www.lispworks.com/documentation/HyperSpec/Body/t_satisf.htm ; https://junk.8325.org/hbaker/Subtypep.html
- source.type: standard; paper
- notes: A2-02, A2-05. That the type changes with the function is inference.

## E07 CUE unifies two types in any order, and a conflict is bottom

- date: 2026-12-27
- status: mixed
- confidence: high
- source.label: CUE specification
- source.url: https://github.com/cue-lang/cue/blob/master/doc/ref/spec.md
- source.type: specification
- notes: A1-23. Checked. No author wins, but both must hold.

## E08 Hickey: widening is growth, asking for more is breakage, and forbidding makes growth breakage

- date: 2026-12-27
- status: mixed
- confidence: high
- source.label: Spec-ulation transcript
- source.url: https://github.com/matthiasn/talk-transcripts/blob/master/Hickey_Rich/Spec_ulation.md
- source.type: maintainer talk
- notes: A1-07, A1-08. Applying it to a field's type is inference.

## E09 In Rust and Haskell a derived order follows the declaration, so moving a case changes it without an error

- date: 2026-12-27
- status: supports
- confidence: high
- source.label: Rust Ord docs; Haskell 2010 Report; cargo-semver-checks
- source.url: https://doc.rust-lang.org/std/cmp/trait.Ord.html ; https://www.haskell.org/onlinereport/haskell2010/haskellch11.html
- source.type: documentation; standard
- notes: A3-10, A3-11.

## E10 A change of text order in glibc 2.28 could corrupt PostgreSQL indexes

- date: 2026-12-27
- status: supports
- confidence: high
- source.label: PostgreSQL wiki
- source.url: https://wiki.postgresql.org/wiki/Locale_data_changes
- source.type: project wiki
- notes: A3-16. Unicode promises no fixed order across versions either (A3-18).

## E11 The draft of EDTF leaves the order of 2000 against 2000-01 to the application

- date: 2026-12-27
- status: supports
- confidence: medium
- source.label: EDTF 1.0 submission draft
- source.url: https://stuff.coffeecode.net/www.loc.gov/standards/datetime/pre-submission.html
- source.type: standard draft, mirror
- notes: A3-19. Checked. Sorting by first and then last moment agrees with 'completely before' (A3-20, inference).

## E12 Unions and negations took some Elixir compiles to minutes

- date: 2026-12-27
- status: supports
- confidence: high
- source.label: Lazier BDDs for set-theoretic types
- source.url: https://elixir-lang.org/blog/2025/12/02/lazier-bdds-for-set-theoretic-types/
- source.type: implementer write-up
- notes: A2-14. The cost is in comparing types, and not in testing one value.

## E13 Elixir warns only when the given and the accepted types share nothing, to keep trust

- date: 2026-12-27
- status: supports
- confidence: high
- source.label: Elixir v1.20 released
- source.url: https://elixir-lang.org/blog/2026/06/03/elixir-v1-20-0-released/
- source.type: implementer write-up
- notes: A2-16. Checked. The conclusion does not follow it: accepting what fits either of two types makes their union.
