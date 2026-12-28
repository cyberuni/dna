# Conclusion: how a type should be represented and extended in DNA

## Last updated

December 2026

## Question

What should a field in DNA point to when it names its type, so that types can later be combined, limited, corrected, and met by an older program?

## Verdict

**Keep the shape, and make it stricter in four places.** A field `takes` one datum, which is the type: a built-in word or a list in order. No system
studied has a better shape for DNA's constraints, and none treats a type as a fact with an author and a past.

1. **A field names a type, and never holds rules itself.** A limit or a combination becomes a type of its own later, with a name, such as `percent`
   (a number from 0 to 100). The field points to `percent` as it points to `number`. So existing fields need no change (C6).
2. **A type that DNA cannot read in full is told as unknown.** It is never read in part, and never as "takes anything" (C5).
3. **`any` needs no word.** A field with no type takes anything. One word less that can never be taken back.
4. **A field has one type, and a second one is refused** (C4). It has to be a change of the first. Accepting what fits either type would be the union,
   a third and wider type that nobody chose. Two types can still meet when two fields are merged. Then the type is undecided until somebody says
   which, there is no order, and a new value is taken only when it fits both, since it is then right whichever is chosen.

And on order: the order for texts and for mixed dates has to be fixed by DNA itself and be written down, since no standard gives one that lasts.

## Reference material

| System | C1 older value | C2 type is a datum | C3 past answer | C4 two types | C5 unknown type | C6 combine later | C7 short |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Clojure spec | checked on demand | code behind a name | no, the last definition replaces | last one wins | error | and, or | yes |
| Malli | checked on demand | plain data | only if the schema is kept | merge, union | error | and, or, limits | yes |
| CUE | checked on demand | text in versioned modules | yes, by version | both must hold | error for a newer version | "and" narrows, "or" widens | yes |
| JSON Schema | checked on demand | a JSON document | no, drafts changed meaning | author combines | ignore (2020-12) or refuse (planned v1) | closed objects resist it | no |
| Common Lisp | kept, no recheck found | a list, no history | no | both must hold | undefined | and, or, not, ranges | yes |
| CDuce, Elixir | nothing checked at run time | no | not addressed | "and" or "or", up to the author | not addressed | yes, at a cost | yes |
| Racket contracts | checked at the border | a value in code | not addressed | each checked, each with its own blame | not found | and, or, not | yes |
| Rust, Haskell (order) | not addressed | code | follows today's source | a wrapper or an argument | compile time only | wrappers | yes |
| **DNA, this shape** | kept, told | **yes** | **yes, `--recorded-by`** | one; undecided after a merge | told as unknown | a new named type | yes |

How a later type would look (not for the first version):

| Datum | Says |
| --- | --- |
| `percent` | is a number, from 0, to 100 |
| `size` | is a number or a text |
| `progress` (a field) | takes `percent` |

What a change of type does:

| Change | Effect |
| --- | --- |
| wider: number to "number or text" | every old value still fits |
| narrower: nothing to number, or 0 to 100 | old values may not fit. DNA says how many before it records the change |

## Confidence

Medium to high for the shape (1) and for unknown types (2). Medium for two types (4): the systems disagree. The sources are mostly standards,
design records and maintainers' reports. Nothing was run, and DNA has no real use of fields yet to test against.

## Strongest support

- **Names over inline rules.** Malli made schemas data so that they can be stored and sent (E04). spec's macros made them hard to build by program (E03).
- **Refuse what is unknown.** JSON Schema found that ignored keywords can later get a meaning and change old results. Its planned v1 refuses them (E01).
- **No functions as types yet.** Lisp's `satisfies` holds only the name of a function, so the type changes when the function does, and comparing two types becomes undecidable (E06).
  Malli needs an interpreter for stored functions, which it calls unsafe for untrusted sources (E04).
- **Own order.** A new glibc changed how texts sort, and PostgreSQL indexes could miss rows (E10). The draft standard for partial dates leaves their order to the application (E11).
- **A list in order beats a declared order.** In Rust and Haskell, moving a case changes comparisons without an error (E09). In DNA the move is recorded, so a question about the past still has the old order.

## Strongest counterevidence

- **Two types as "both must hold".** Common Lisp and CUE read several types as their intersection (E05, E07). As a rule for adding types it would let
  anybody narrow a field for everybody. The verdict uses it only for new values while a type is undecided after a merge.
- **Ignoring the unknown.** The IETF draft of JSON Schema still does so (E02), and it lets old readers go on.
- **Hickey: do not forbid.** He argues that forbidding turns later growth into breakage (E08). DNA refuses a new value that does not fit. It keeps the network open in another way: anybody
  can use another field, or widen the type.

## Not supported

- Copying one of these systems as a whole. None covers an author, a past and a disagreement about a type.
- `not` as a way to combine types. It was the costly part in Elixir (E12).
- Trusting an order from the system or a library without fixing its version.

## Thin evidence

- C2 and C4 in every system: the cells rest partly on inference.
- How an older Malli meets a newer type, and what redefining a Lisp type does, were not tested.
- No report was found of stored data that was lost or refused after a schema change.
- C7 is a reading of the syntax. No study was found.

## Recheck triggers

- JSON Schema v1 is released, or the IETF draft changes its rule for unknown keywords.
- DNA runs functions (dna#189), since a function could then be a type.
- A real store has two people who need different types for one field.
