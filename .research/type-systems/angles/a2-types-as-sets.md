# A2: types as sets, and typed next to untyped

(i) marks my inference. "none" means the sources I read say nothing. Criteria are C1 to C7 from topic.md.

| System | C1 older value | C2 type as datum | C3 same answer later | C4 two authors | C5 unknown type | C6 combine, limit | C7 short form |
|---|---|---|---|---|---|---|---|
| Common Lisp | Old slot values kept, no recheck found | List data; no history (i) | No for `satisfies` or redefinition (i) | Several types intersect | `typep`: undefined | `and or not member (integer 0 100)` | Yes, one s-expression |
| CDuce | none | none | Decidable relation (i) | Intersection is defined (i) | none | Union, intersection, negation | Yes (i) |
| Elixir | No runtime check added | none | Depends on compiler version (i) | Intersection; disjoint gives `none()` (i) | none | `or and not` | Yes |
| Gradual typing | Cast when value crosses | none | Fixed types give same casts (i) | none | `?` means "no static type", not an unknown name | Varies by system | n/a |
| Racket contracts | Checked at boundary, not on store | Contracts are values (i) | Predicates may have effects (i) | Both checked, each blames own party | Name must be bound (i) | `and/c or/c not/c` | Yes |

## Common Lisp
### A2-01 A type is a set of objects, written as data, and compound specifiers limit and combine
- status: confirmed
- confidence: strong
- source.label: CLHS 4.2.3 Type Specifiers; CLHS glossary "type"
- source.url: https://www.lispworks.com/documentation/HyperSpec/Body/04_bc.htm ; https://www.lispworks.com/documentation/HyperSpec/Body/26_glo_t.htm
- source.type: standard
- notes: A type is "a set of objects". A specifier is a symbol, a class, or a list. `and or not eql member satisfies` exist only in list form. `deftype` gives an abbreviation that expands to another specifier. Bears on C6 and C7.

### A2-02 `typep` tests any value at run time, and `satisfies` calls a named function
- status: confirmed
- confidence: strong
- source.label: CLHS typep; CLHS satisfies
- source.url: https://www.lispworks.com/documentation/HyperSpec/Body/f_typep.htm ; https://www.lispworks.com/documentation/HyperSpec/Body/t_satisf.htm
- source.type: standard
- notes: The predicate must be a symbol naming a global one-argument function. A lambda is not allowed. The type therefore holds a name, not the rule. (i) A later redefinition of the function changes what the same stored specifier accepts (C2, C3).

### A2-03 A specifier that `typep` does not know has undefined consequences
- status: confirmed
- confidence: strong
- source.label: CLHS typep
- source.url: https://www.lispworks.com/documentation/HyperSpec/Body/f_typep.htm
- source.type: standard
- notes: "The consequences are undefined if the type-specifier is not a type specifier." No signaled error is promised. A declaration may name a type the compiler does not yet know, and may warn (https://www.lispworks.com/documentation/HyperSpec/Body/03_bbc.htm). The standard gives no "keep and carry on" rule for C5 (i).

### A2-04 `subtypep` may answer "cannot tell", and only for some constructors
- status: confirmed
- confidence: strong
- source.label: CLHS subtypep
- source.url: https://www.lispworks.com/documentation/HyperSpec/Body/f_subtpp.htm
- source.type: standard
- notes: (false, false) is permitted only when an argument involves `and eql function member not or satisfies values`. For plain names and classes the answer must be certain. So combining is what costs certainty.

### A2-05 `satisfies` makes the general subtype question undecidable
- status: confirmed
- confidence: strong
- source.label: Baker, A Decision Procedure for Common Lisp's SUBTYPEP Predicate
- source.url: https://junk.8325.org/hbaker/Subtypep.html
- source.type: paper
- notes: The general problem with `satisfies` is "recursively undecidable". Without it, cost is linear in typical use, quadratic with heavy `member`, exponential in bad cases. Treating predicates as opaque names would be NP-complete and he does not recommend it.

### A2-06 Changing a type definition has weak or no defined effect on old code and values
- status: partly confirmed
- confidence: supporting
- source.label: CLHS 3.2.2.3; n16f.net, interactive Common Lisp development
- source.url: https://www.lispworks.com/documentation/HyperSpec/Body/03_bbc.htm ; https://www.n16f.net/blog/interactive-common-lisp-development/
- source.type: standard; implementer-adjacent blog
- notes: A `deftype` seen at compile time "must retain the same definition at run time". The `deftype` page says nothing about redefinition. The blog reports that on SBCL and CCL a slot typed `FOO` keeps checking the old expansion after `FOO` is redefined, and advises a restart. The blog point is one author's report, not tested here.

### A2-07 A redefined class updates old instances lazily and keeps their values
- status: confirmed
- confidence: strong for keeping values, supporting for no type recheck
- source.label: CLHS 4.3.6 and 4.3.6.1
- source.url: https://www.lispworks.com/documentation/HyperSpec/Body/04_cf.htm ; https://www.lispworks.com/documentation/HyperSpec/Body/04_cfa.htm
- source.type: standard
- notes: Instances keep identity. Update happens no later than the next slot access. `update-instance-for-redefined-class` can be specialized. Local slots in both versions keep their values. The pages I read do not mention rechecking a new `:type`. So a value can be older than its slot type and not fit it (i, C1).

### A2-08 Several types on one thing are read as their intersection
- status: confirmed
- confidence: strong
- source.label: CLHS declaration TYPE; CLHS 7.5.3; SBCL manual 4.3.2
- source.url: https://www.lispworks.com/documentation/HyperSpec/Body/d_type.htm ; https://www.lispworks.com/documentation/HyperSpec/Body/07_ec.htm ; https://www.sbcl.org/manual/index.html
- source.type: standard; implementer manual
- notes: Nested declarations: the value "must be a member of the intersection". Slot `:type` inherited from several classes: `(and T1 ... Tn)`. SBCL: all declarations must be correct, "as though all the types were intersected". A later declaration can narrow, never widen (i). Bears directly on C4 and C6.

### A2-09 A value that does not fit a declaration is undefined by the standard, checked by SBCL
- status: confirmed
- confidence: strong
- source.label: CLHS declaration TYPE, defclass, check-type; SBCL manual 4.3.1
- source.url: https://www.lispworks.com/documentation/HyperSpec/Body/d_type.htm ; https://www.lispworks.com/documentation/HyperSpec/Body/m_defcla.htm ; https://www.lispworks.com/documentation/HyperSpec/Body/m_check_.htm ; https://www.sbcl.org/manual/index.html
- source.type: standard; implementer manual
- notes: The standard: undefined. `check-type` instead signals a correctable error and can store a new value. SBCL treats declarations as assertions under default safety, and believes them unchecked at safety 0.

### A2-10 Report: trusting a type that was later redefined crashed with a memory fault
- status: confirmed
- confidence: strong
- source.label: SBCL manual 6.2.3 Global Function Type Inference
- source.url: https://www.sbcl.org/manual/index.html
- source.type: implementer manual
- notes: Code compiled against an old `ftype` removed its check. After redefinition it read an integer as a pointer. This is a function type, not a data type. (i) The lesson is about caching conclusions drawn from a type that can change.

### A2-11 SBCL checks `and`, `not`, `satisfies` exactly at run time but reasons poorly about them
- status: confirmed
- confidence: strong
- source.label: SBCL manual 6.1.9 and 4.3
- source.url: https://www.sbcl.org/manual/index.html
- source.type: implementer manual
- notes: "Type Inference has problems with them." Support is "incomplete only for types involving the satisfies type specifier". The manual advises `member`, `or` and tight integer bounds.

## CDuce and Elixir
### A2-12 Set-theoretic types give union, intersection, negation with a decidable subtype relation
- status: confirmed
- confidence: strong
- source.label: Frisch, Castagna, Benzaken, Semantic Subtyping
- source.url: https://www.irif.fr/~gc/papers/semantic_subtyping.pdf
- source.type: paper
- notes: Theorem 5.8: subtyping is decidable. s is a subtype of t exactly when s minus t is empty. The method needs a model of types as sets, built with care to avoid a circular definition. Predicates given by arbitrary code are not among the types (i).

### A2-13 The price is representation size and exponential worst cases
- status: confirmed
- confidence: strong
- source.label: Laurent and Nguyen, Implementing Set-Theoretic Types, OOPSLA 2026
- source.url: https://arxiv.org/pdf/2611.09927
- source.type: paper
- notes: The authors say implementation complexity "hindered their widespread adoption". With non-disjoint unions there is an exponential blow up in operations or in deciding subtyping. One can build an exponential case; they saw none in their tests.

### A2-14 Report: Elixir compiles went from instant to minutes because of unions and negations
- status: confirmed
- confidence: strong
- source.label: Valim and Duboc, Lazier BDDs for set-theoretic types
- source.url: https://elixir-lang.org/blog/2025/12/02/lazier-bdds-for-set-theoretic-types/
- source.type: implementer write-up
- notes: v1.17 and v1.18 used disjunctive normal form. v1.19 inference made negations common and some projects took minutes. Plain BDDs then slowed unions. Lazy and "lazier" BDDs fixed it. Negation is where the cost came in.

### A2-15 `dynamic()` is a range that can be bounded, not a switch that turns checking off
- status: confirmed
- confidence: strong
- source.label: Elixir docs, Gradual set-theoretic types (v1.20.5)
- source.url: https://elixir.hexdocs.pm/gradual-set-theoretic-types.html
- source.type: official docs
- notes: `Integer.to_string(var)` warns for `atom() or integer()` and not for `dynamic(atom() or integer())`. `term()` is the top type. `dynamic()` is kept at the root: `{:ok, dynamic()}` becomes `dynamic({:ok, term()})`. Existing code has no declarations, so parameters start as `dynamic()`.

### A2-16 Elixir reports only when the given and accepted types are disjoint, and why
- status: confirmed
- confidence: strong
- source.label: Valim, Elixir v1.20 released
- source.url: https://elixir-lang.org/blog/2026/06/03/elixir-v1-20-0-released/
- source.type: implementer write-up
- notes: For a `dynamic` value a violation is emitted only if the types are disjoint. Reason given: false positives "would quickly erode the trust in the type system". They contrast this with `any()`, where "anything goes". User-written signatures are still not shipped: they wait on performance, recursive types and parametric types.

### A2-17 Elixir chose erasure: adding types must not change how code runs
- status: confirmed
- confidence: strong
- source.label: Castagna, Duboc, Valim, The Design Principles of the Elixir Type System
- source.url: https://arxiv.org/pdf/2306.06391v2
- source.type: paper
- notes: No syntax change, no forced annotations, no runtime checks inserted. Soundness relies on checks the virtual machine and programmer already do ("strong arrows"). (i) A type here never rejects or alters a stored value.

### A2-18 Combining types can yield the empty set, and that is computable
- status: confirmed
- confidence: strong
- source.label: Elixir docs, Gradual set-theoretic types
- source.url: https://elixir.hexdocs.pm/gradual-set-theoretic-types.html
- source.type: official docs
- notes: `atom() and integer()` is `none()`. `atom() and not nil` removes one value. Intersection of two function types means the function is both, so it is not a contradiction. (i) For plain values, two authors with disjoint types can be detected as "no value fits both". Union is the other reading (either author accepts). Set theory offers both and does not say which a reader should take.

## Gradual typing
### A2-19 Consistency with the unknown type is not subtyping under a top type
- status: confirmed
- confidence: strong
- source.label: Siek, Vitousek, Cimini, Boyland, Refined Criteria for Gradual Typing
- source.url: https://drops.dagstuhl.de/storage/00lipics/lipics-vol032-snapl2015/LIPIcs.SNAPL.2015.274/LIPIcs.SNAPL.2015.274.pdf
- source.type: paper
- notes: Consistency relates any type to `?`. It "is symmetric but not transitive". `int` is not consistent with `bool`. Where a value of unknown type meets a type, a cast is inserted and may fail at run time. Upcasts never take blame; downcasts can.

### A2-20 A top type forbids use until narrowed; `any` permits everything
- status: confirmed
- confidence: strong
- source.label: TypeScript 3.0 release notes; TypeScript Handbook, Everyday Types
- source.url: https://www.typescriptlang.org/docs/handbook/release-notes/typescript-3-0.html ; https://www.typescriptlang.org/docs/handbook/2/everyday-types.html
- source.type: official docs
- notes: Anything is assignable to `unknown`, and no operation is allowed on it without a check. In a union `unknown` absorbs every type except that `any` still wins; in an intersection it disappears. (i) "any thing" and "any" in the shape under test could be these two ideas.

### A2-21 The gradual guarantee: adding or removing annotations should not change behaviour, except to reveal a wrong one
- status: confirmed
- confidence: strong
- source.label: Refined Criteria for Gradual Typing
- source.url: https://drops.dagstuhl.de/storage/00lipics/lipics-vol032-snapl2015/LIPIcs.SNAPL.2015.274/LIPIcs.SNAPL.2015.274.pdf
- source.type: paper
- notes: A wrong annotation may cause a static error or a cast error. Removing annotations from a well typed program keeps it well typed. This is the formal version of "a later type does not disturb what was there" (C1, C6).

### A2-22 Report: sound checks between typed and untyped parts cost up to about two orders of magnitude
- status: confirmed
- confidence: strong
- source.label: Takikawa et al., Is Sound Gradual Typing Dead?, POPL 2016
- source.url: https://www2.ccs.neu.edu/racket/pubs/popl16-tfgnvf.pdf
- source.type: paper
- notes: Typed Racket. One benchmark showed up to 105x on partly typed setups; the fully typed one ran 30% faster than untyped. Cost comes from contracts where values cross the boundary. The authors call the cost "not tolerable". (i) The cost belongs to repeated boundary crossing and wrappers. It says little about one check of one plain value when written.

## Racket contracts
### A2-23 A contract sits on a boundary between two parties and names the one at fault
- status: confirmed
- confidence: strong
- source.label: Racket Guide 7.1; Racket Reference, attaching contracts to values
- source.url: https://docs.racket-lang.org/guide/contract-boundaries.html ; https://docs.racket-lang.org/reference/attaching-contracts-to-values.html
- source.type: official docs
- notes: With `contract-out` the providing module answers for the value it gives, and each importer for what it passes back. A bad exported value blames the provider when required. Inside the providing module nothing is checked.

### A2-24 Higher-order contracts delay checks and swap blame; flat ones are a predicate applied at once
- status: confirmed
- confidence: strong
- source.label: Findler and Felleisen, Contracts for Higher-Order Functions; Dimoulas et al., Correct Blame for Contracts
- source.url: https://www2.ccs.neu.edu/racket/pubs/icfp2002-ff.pdf ; https://www2.ccs.neu.edu/racket/pubs/popl11-dfff.pdf
- source.type: paper
- notes: "For a flat contract, the predicate is applied to the value." A function contract waits for calls, and blame assignment is where errors crept in: one published semantics blames the wrong module. (i) With only plain values, the flat case is the one that applies, and delayed checks and blame swapping do not arise.

### A2-25 `and/c` and `or/c` combine contracts, and order matters for guarding and for blame text
- status: confirmed
- confidence: strong
- source.label: Racket Reference 8.1 Data-structure Contracts
- source.url: https://docs.racket-lang.org/reference/data-structure-contracts.html
- source.type: official docs
- notes: `and/c` needs all, applied left to right. `(and/c even? real?)` on a string raises inside `even?` itself. `or/c` moves non-flat contracts to the end; if two higher-order branches both match, that is a violation. `(integer-in 10 99)` is the flat range form.

### A2-26 Two contracts by two parties stack, each at its own boundary with its own blame
- status: inference
- confidence: supporting
- source.label: Racket Reference, attaching contracts to values
- source.url: https://docs.racket-lang.org/reference/attaching-contracts-to-values.html
- source.type: official docs
- notes: Each `contract` form carries its own positive and negative party. `recontract-out` moves positive blame to the re-exporting module. I found no stated rule for two contracts on one value. (i) Both must pass, and the message names who asked for the one that failed. This keeps authorship, which a merged type would lose.

## Across the systems, against C1, C4, C6
### A2-27 None of these systems treats a type as a fact with an author and a past
- status: inference
- confidence: supporting
- source.label: sources above
- source.url: https://www.lispworks.com/documentation/HyperSpec/Body/03_bbc.htm
- source.type: standard and docs
- notes: (i) C2 and C3 are not addressed. A type definition is current program text. Where two exist, the rule is intersection (Lisp declarations and slots), separate boundaries (Racket), or a compile error or warning (static and gradual checkers). None records that two people disagreed.

## Contradictions
- Racket and gradual soundness insert runtime checks. Elixir inserts none and still claims soundness (A2-17, A2-22). They differ on what a type does to a value.
- CLHS leaves a wrong value undefined. SBCL checks it by default (A2-09).
- Takikawa et al. conclude sound gradual typing is dead under then current technology. A follow-up titled "Only Mostly Dead" disputes that the cost is inherent. I saw only a search summary of it (https://dl.acm.org/doi/10.1145/3133878), so that side is unconfirmed.
- The Elixir design paper says `dynamic()` puts the checker in dynamic typing mode. The released docs and v1.20 post stress that it keeps and narrows type information (A2-15, A2-16). This reads as emphasis more than conflict (i).

## Not found
- A standard rule for what redefining a `deftype` does to code or values.
- Any runtime test of my own: no SBCL, Racket or Elixir on this machine. Unknown specifier and redefinition behaviour are from documents only.
- Whether retained slot values are ever rechecked against a new `:type`. The pages read are silent. The metaobject protocol text was not read.
- A Racket statement on two parties contracting the same value, and on what happens with an unknown contract name.
- Any source in this angle on an older program meeting a type made by a newer one (C5), beyond "undefined" in Lisp.
- Any study of writing types in one command (C7), or of merging two authors' types to settle disagreement. C7 cells are my reading.
- CDuce's own report of cost in use. The cost evidence is from the 2026 implementation paper and Elixir.
