# How a type should be represented and extended in DNA (December 2026)

## Question

DNA is a database where everything is an immutable datum, and a field is a datum too. A field shall say what values it takes. What
should it point to when it names its type, so that types can be combined, limited, corrected and unknown to an older program later on?

Current shape under test: a fact on the field, `takes`, whose value is a built-in word (truth, number, date, text, any thing, any) or a list in order.

## Criteria

- C1 A value may be older than its type.
- C2 A type is a datum, with an author, a past and corrections.
- C3 A question about the past gives the same answer again.
- C4 Two people may say different types for one field.
- C5 An older DNA may meet a type that it does not know.
- C6 Types can be combined or limited later (a number or a text; 0 to 100) without changing existing fields.
- C7 A person or an agent can write it in one short command.

## Scope

In: Clojure spec and Malli, CUE, JSON Schema, Common Lisp type specifiers, CDuce, gradual typing, Racket contracts, order in Rust and Haskell.
Out: databases (studied already), new features for the first version. Settled by the owner and not reopened: `priority=@high` is a reference;
one or several values is said on the field.

## Source angles

- A1 Checking open data at run time: what maintainers and users of schema languages learned (spec, Malli, CUE, JSON Schema).
- A2 Types as sets, and typed next to untyped: language standards and papers (Common Lisp, CDuce, gradual typing, Racket contracts).
- A3 Order as a property of a type: design decisions and bug reports (Rust, Haskell).

## Findings

See `conclusion.md`, and `angles/` for each angle.

## Contradictions

- Unknown parts of a type: JSON Schema's planned v1 refuses them (E01), the IETF draft ignores them (E02).
- Two types on one thing: Lisp and CUE require both (E05, E07). The conclusion refuses a second type, and uses their rule only while a type is undecided after a merge.

## Open questions

- Which order for texts DNA fixes. Its word form (K55) rests on tables of Unicode, which grow.

## Sources consulted

Listed in `evidence.md` and in each file of `angles/`.
