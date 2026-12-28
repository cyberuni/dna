# A3: order as something a type may have

Sources were opened on the web or downloaded on 2026-12-27. "Inference" marks my own reasoning.

## Table

| System | C1 old value | C2 type as datum | C3 same past answer | C4 two views of one field | C5 unknown type | C6 combine, limit | C7 short writing |
|---|---|---|---|---|---|---|---|
| Rust `Ord`, `PartialOrd` | not addressed | no: order is code | order follows current source | wrappers, or pass a comparison | compile time only | tuples, `Reverse`, `Option` | `derive(PartialOrd, Ord)` |
| Haskell `Eq`, `Ord` | not addressed | no: order is code | order follows current source | `newtype`, `Down`, `sortBy` | compile time only | derived lexicographic, `Down` | `deriving (Ord)` |
| Text collation (Unicode, glibc, PostgreSQL) | stored order can go stale | locale data with a version | broke in glibc 2.28 | a collation per column or query | warns on version mismatch | tailoring | not addressed |
| EDTF dates | not addressed | not addressed | not addressed | each application picks a sort | not addressed | intervals | `1985`, `1985-04` |

## Evidence

### A3-01 Rust demands a lawful total order for `Ord`, and breaking the laws is an unspecified "logic error"
- status: confirmed
- confidence: strong
- source.label: std `Ord` and `PartialOrd` docs
- source.url: https://doc.rust-lang.org/std/cmp/trait.Ord.html and https://doc.rust-lang.org/std/cmp/trait.PartialOrd.html
- source.type: official documentation
- notes: `PartialOrd` may answer `None`. It must be transitive and dual. `Ord` adds that exactly one of `<`, `==`, `>` holds. `partial_cmp` must agree with `cmp`. A violation gives unspecified results but must not cause undefined behavior.

### A3-02 Rust refuses to sort `f64` by default, and offers a second total order
- status: confirmed
- confidence: strong
- source.label: `core` slice and `f64` source
- source.url: https://raw.githubusercontent.com/rust-lang/rust/master/library/core/src/slice/mod.rs and https://raw.githubusercontent.com/rust-lang/rust/master/library/core/src/num/f64.rs
- source.type: source code and doc comments
- notes: `sort` requires `T: Ord`, and NaN is not equal to itself, so floats do not qualify. The caller writes `sort_by(f64::total_cmp)`, the IEEE 754 totalOrder (stable since 1.62). The docs say `total_cmp` does not always agree with `PartialOrd`: it separates `-0.0` from `0.0`. NaN lands first or last by its sign bit. So the second order contradicts the natural one, and "NaN last" is not guaranteed.

### A3-03 Rust 1.81 made some inconsistent orders panic, and that broke working programs
- status: confirmed
- confidence: strong
- source.label: Rust 1.81 announcement; rust-lang/rust#129561
- source.url: https://blog.rust-lang.org/2024/09/05/Rust-1.81.0/ and https://github.com/rust-lang/rust/issues/129561
- source.type: release note and issue thread
- notes: The new sorts "will now panic on such cases rather than returning effectively randomly arranged data". The slice docs say "may panic", so detection is not guaranteed. Critics said `sort_by` had only promised an unspecified order. They named `partial_cmp(..).unwrap_or(..)` and hosts that take user comparators. Maintainers said the laws were always required. The panic stayed.

### A3-04 Data decided whether old content crashed, not only code
- status: confirmed
- confidence: supporting
- source.label: ruffle#17785; qsv-stats#38
- source.url: https://github.com/ruffle-rs/ruffle/issues/17785 and https://github.com/dathere/qsv-stats/issues/38
- source.type: bug reports
- notes: An old Flash game crashed the Ruffle player in a sort with a game-supplied comparator. In qsv-stats, NaN made 100 values panic and 20 did not. The reporter rejected `total_cmp` for a stated "15-95% sort regressions" and proposed dropping NaN on insert. The fix that landed is unconfirmed.

### A3-05 Haskell's `Ord` claims a total order, and `Double` does not keep the claim
- status: confirmed
- confidence: strong
- source.label: `Data.Ord` docs in `base`
- source.url: https://hackage.haskell.org/package/base/docs/Data-Ord.html
- source.type: official documentation
- notes: The laws are comparability, transitivity, reflexivity and antisymmetry. With NaN, `<=` is false both ways, yet `compare` returns `GT` whichever side NaN is on. `min NaN 1` is 1 and `min 1 NaN` is NaN. The docs warn users to be "extremely cautious" and point to an outside `TotallyOrdered` newtype. The compiler does not refuse.

### A3-06 Sorting a Haskell list with NaN also misorders the ordinary numbers
- status: confirmed by one post, not rerun here
- confidence: supporting
- source.label: "Notes on sorting [Double]"
- source.url: https://dev.to/lotz84/notes-on-sorting-double-565g
- source.type: blog post with a REPL session
- notes: `sort [3,2,nan,1,5,nan,4]` gives `[1.0,4.0,NaN,5.0,NaN,2.0,3.0]`. The post's workarounds are to filter NaN out or map it to a chosen number.

### A3-07 A 2011 proposal to make float instances total has not changed the behavior
- status: confirmed for the proposal and the current behavior; the reason for rejection is unconfirmed
- confidence: supporting
- source.label: libraries list, "New Eq and Ord instances for Double and Float"
- source.url: https://mail.haskell.org/pipermail/libraries/2011-September/016805.html
- source.type: mailing list
- notes: The proposal was total instances, with IEEE comparisons moved to `RealFloat`. `base` also exports no partial order class from `Data.Ord` (module list: https://raw.githubusercontent.com/ghc/ghc/master/libraries/ghc-internal/src/GHC/Internal/Data/Ord.hs). That `base` has none anywhere is inference.

### A3-08 Unknown first is the default for optional values in Rust
- status: confirmed
- confidence: strong
- source.label: `std::option` docs
- source.url: https://doc.rust-lang.org/std/option/index.html
- source.type: official documentation
- notes: "`None` compares as less than any `Some`". Unknown last needs a wrapper or a key such as `(x.is_none(), x)` (inference).

### A3-09 A wrapper can put NaN last, at the price of merging distinct values
- status: confirmed
- confidence: strong
- source.label: `ordered_float::OrderedFloat`
- source.url: https://docs.rs/ordered-float/latest/ordered_float/struct.OrderedFloat.html
- source.type: library documentation
- notes: NaN is greater than all values and equal to itself, against IEEE. All NaNs compare equal, and so do `-0.0` and `0.0`. So Rust has at least three answers for floats: none, IEEE totalOrder, and NaN last.

### A3-10 Derived order is declaration order, so a moved case changes meaning with no type error
- status: confirmed
- confidence: strong
- source.label: Rust `Ord` docs; Haskell 2010 Report chapter 11
- source.url: https://doc.rust-lang.org/std/cmp/trait.Ord.html and https://www.haskell.org/onlinereport/haskell2010/haskellch11.html
- source.type: official documentation and language standard
- notes: Rust orders enum variants by discriminant, top smallest by default. Explicit numbers override position. Haskell: "earlier constructors in the datatype declaration counting as smaller". Inference: inserting a case keeps the relative order of old cases. Moving one does not. Inserting can still shift position numbers that someone stored.

### A3-11 A Rust semver tool calls variant reordering a major change, but only warns
- status: confirmed
- confidence: strong
- source.label: cargo-semver-checks lint `partial_ord_enum_variants_reordered`
- source.url: https://raw.githubusercontent.com/obi1kenobi/cargo-semver-checks/main/src/lints/partial_ord_enum_variants_reordered.ron
- source.type: tool source
- notes: `required_update: Major`, `lint_level: Warn`. Message: it "may break downstream code that relies on the previous order". The Cargo SemVer page (https://doc.rust-lang.org/cargo/reference/semver.html) has no rule on variant order or `PartialOrd`.

### A3-12 Position-coded cases silently change the meaning of stored rows
- status: confirmed as one project's diagnosis
- confidence: weak
- source.label: forgedb#442
- source.url: https://github.com/hoodiecollin/forgedb/issues/442
- source.type: issue in a small project
- notes: A variant is stored as its position. Swapping `Draft` and `Published` makes old rows read as the other one, with no error. This is about encoding, not `Ord`, but it is the same dependence on declaration position.

### A3-13 Haskell's common binary codec trusts that the reader's order equals the writer's
- status: confirmed in source
- confidence: strong
- source.label: `binary` package, `Binary (Set a)` and `Binary (Map k e)`
- source.url: https://raw.githubusercontent.com/haskell/binary/master/src/Data/Binary/Class.hs
- source.type: source code and doc comments
- notes: `get` uses `fromDistinctAscList` with no `Ord` check: it "assumes decoded keys are strictly ascending". Inference: if a later build moves a constructor or changes an `Ord` instance, old bytes load into a wrong tree, and lookups can miss.

### A3-14 One instance per type is meant to keep containers consistent, and orphan instances break it
- status: confirmed
- confidence: strong
- source.label: E. Z. Yang, "Type classes: confluence, coherence and global uniqueness"
- source.url: https://blog.ezyang.com/2014/07/type-classes-confluence-coherence-global-uniqueness/
- source.type: expert blog with runnable example
- notes: Two modules give one type opposite `Ord` instances. Mixing their inserts yields `fromList [X,Y,X]`, a set with a duplicate. The cost of global uniqueness is that it is not modular: two components that each define an instance cannot compose. Rust likewise advises never to implement `PartialOrd` for a foreign type, so outside crates cannot stitch orders together (A3-01 source).

### A3-15 A second order is a new type or an argument, never a second instance
- status: confirmed
- confidence: strong
- source.label: `Reverse` docs; `GHC.Internal.Data.Ord`
- source.url: https://doc.rust-lang.org/std/cmp/struct.Reverse.html and https://raw.githubusercontent.com/ghc/ghc/master/libraries/ghc-internal/src/GHC/Internal/Data/Ord.hs
- source.type: documentation and source
- notes: `Reverse` and `Down` wrap a value to flip its order, also for part of a key: `sort_by_key(|n| (n > 3, Reverse(n)))`. `sort_by` and `comparing` pass the order in at the call. Inference for C4: the order then belongs to the reader or the query, and stored data does not record which one was used.

### A3-16 Text order changed under PostgreSQL and could corrupt indexes
- status: confirmed
- confidence: strong
- source.label: PostgreSQL wiki, "Locale data changes"
- source.url: https://wiki.postgresql.org/wiki/Locale_data_changes
- source.type: project wiki
- notes: glibc 2.28 (2018) made a major collation update. Persisted B-tree indexes and range partitions then disagree with the sort. Lookups can miss rows, unique indexes can admit duplicates, rows can go to the wrong partition. The update itself was "legitimate": it followed international standards. Fix: reindex, or move data logically. `C` collation is not affected.

### A3-17 PostgreSQL records the collation version and warns, but cannot verify the repair
- status: confirmed
- confidence: strong
- source.label: `ALTER COLLATION` docs
- source.url: https://www.postgresql.org/docs/current/sql-altercollation.html
- source.type: official documentation
- notes: A mismatch warns that objects must be rebuilt. `REFRESH VERSION` records the new version and does not check that they were. With glibc the library version is only a proxy. The wiki (A3-16) says PostgreSQL cannot detect an incompatible glibc update, which is in tension (see Contradictions).

### A3-18 Unicode does not promise the same order across versions
- status: confirmed
- confidence: strong
- source.label: UTS #10 section 6.8; DUCET change management
- source.url: https://www.unicode.org/reports/tr10/ and https://www.unicode.org/collation/ducet-changes.html
- source.type: standard and policy
- notes: Table contents are fixed within one version and may differ in the next. Newly assigned code points change weight. Policy says changes to characters older than two years "should generally be disallowed", with exceptions. A value written before its character was assigned sorts differently later (inference, bears on C1).

### A3-19 EDTF writes reduced precision dates and leaves mixed sort order to the application
- status: confirmed for the pre-submission draft; the final page has no sort section (searched its text)
- confidence: supporting
- source.label: EDTF 1.0 submission draft section 6; LOC EDTF specification
- source.url: https://stuff.coffeecode.net/www.loc.gov/standards/datetime/pre-submission.html and https://www.loc.gov/standards/datetime/
- source.type: standard draft (mirror) and standard
- notes: The draft "does not address the sort order", for example 2000 against 2000-01 or 2000-12. An application may put `2000` before `2000-01-01` or after `2000-12-31`. It may treat some pairs as incomparable.

### A3-20 Intervals give a partial order; a total one needs a chosen tie rule
- status: partial order confirmed; the extension is inference
- confidence: strong for the definition, weak for the rule
- source.label: "Interval order"; "Allen's interval algebra"
- source.url: https://en.wikipedia.org/wiki/Interval_order and https://en.wikipedia.org/wiki/Allen%27s_interval_algebra
- source.type: encyclopedia
- notes: One interval is less than another only if it lies completely to the left. Allen has 13 relations, such as precedes, during and overlaps, not one "less than". Inference: sorting by `(earliest, latest)` or by `(latest, earliest)` agrees with "completely before" in every case. They disagree with each other on where `2000` sits among its days. Neither is the accepted one.

### A3-21 Full dates in Rust's `time` crate are totally ordered
- status: confirmed for `time::Date` only
- confidence: supporting
- source.label: `time::Date` docs
- source.url: https://docs.rs/time/latest/time/struct.Date.html
- source.type: library documentation
- notes: `Date` implements `Ord`. The page shows no year-only or month-only form.

## Contradictions

- Rust's float orders disagree. `total_cmp` puts negative NaN first and `-0.0` below `0.0`. `OrderedFloat` puts every NaN last and makes the zeros equal. `partial_cmp` answers `None` for NaN.
- The `Data.Ord` docs state total order laws and ship an instance that breaks them.
- The PostgreSQL docs say collation versions are recorded and mismatches warn. The wiki says PostgreSQL cannot detect an incompatible glibc update. The wiki text may predate version tracking (inference).
- cargo-semver-checks calls reordering major. The Cargo SemVer reference says nothing, and the lint only warns.
- Rust 1.81: maintainers said no contract changed. Critics said behavior that working programs relied on did.

## Not found

- A report of a moved or inserted case under a derived order corrupting stored sorted data, in Rust or Haskell. A3-12 is position encoding and A3-13 is a stated assumption.
- A clippy lint about variant order. The one read, `derive_ord_xor_partial_ord`, only catches a derived and a hand written impl mixed.
- A Rust or Haskell library type that holds year, month and day precision together with a documented order. Short searches only.
- An official design document for why `f64` is not `Ord`, beyond the laws themselves.
- A Haskell libraries committee decision on a partial order class.
- A standard that fixes one total order over mixed precision dates.
