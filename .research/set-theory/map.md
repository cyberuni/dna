# The map: DNA beside the mathematics

What each relationship and operation of DNA is in mathematics, which laws that has, and whether DNA keeps them. T1 to T12 are cases of
[trial.sh](trial.sh). "Tests" names a random test that is in `packages/dna/tests` on the branch `feat/commands`. What has no source is the agent's own reasoning.

## Things and what connects them

| DNA | In mathematics | Law | Does DNA keep it? |
| --- | --- | --- | --- |
| A datum with named connections, such as a birth with child, mother and place | A row of an n-ary relation with named columns, or an edge of a hypergraph with labels ([E08](evidence.md#claim-e08)) | A relation is a set of rows, so the same row twice is one | No, on purpose. Each datum has an identity, so two people who say the same have said two things |
| A datum that points at a datum that points | An edge that connects edges. An ordinary hypergraph has none | None | DNA allows more. What a datum names is older than it or from the same capture |
| Identity | Not equality by content. A set is what is in it ([E01](evidence.md#claim-e01)) | Same members, same set | No, on purpose. A story stays the same story as it grows |
| A list on itself | Forbidden in the usual set theory ([E01](evidence.md#claim-e01)) | No circles | No, on purpose, and harmless. The membership is a third datum |
| Fact: thing, field, value | A relation between things and values, one for each field | None | Yes |
| A field read as `current` with one source and no value beside it | A function of the time | One value at each moment | Yes, within one line of values. Tests: `histories.rs` |
| A field with values beside each other, or from two sources | A multi-valued function, a relation again | None | Yes. Two sources are not forced into one answer |
| Reading rule `every` | The set of what started | Monotone over time, but for removals and corrections | Yes |
| Reading rule `sum` | A fold over a multiset | Order does not matter. The same twice counts twice | Yes. So it is no semilattice, and a merge can double it (T5) |
| "1 to 1", "each has one" | A constraint on a relation | Checked, or broken | DNA has none, and types of fields are planned ([dna#193](https://github.com/cyberuni/dna/issues/193)) |

## Kinds, parts and stories

| DNA | In mathematics | Law | Does DNA keep it? |
| --- | --- | --- | --- |
| `typed` a thing, `type` a type | Membership: Rex is a dog | Does not chain | Yes |
| `typed` a type, `type` a type | Subset: dogs are animals | Chains, and members come along ([E05](evidence.md#claim-e05)) | Recorded, and not followed (T10). The same two roles say both, so only a reader can tell them apart |
| `part_of`, a field that people make | A partial order: part of a part is a part. Whether that always holds is disputed: a handle of a door of a house ([E06](evidence.md#claim-e06)) | Reflexive, antisymmetric, transitive | Not checked and not followed. A request `steps` can follow it |
| A list on a list | Membership, and not subset | A member of a member is no member | Yes (T9). `--depth` follows it for whoever asks |
| Scope, such as a story | An index: one relation for each story | What holds in one says nothing of another | Yes for facts and memberships. No for a merge (T12) and a correction. A merge holds everywhere (F5) |
| World time, dates | A total order | Any two can be compared | Yes |
| World time, a story | A sequence of points | A total order over the points that are on it | Yes. A point that is not on it is in no order, and is reported so |

## Lists

| DNA | In mathematics | Law | Does DNA keep it? |
| --- | --- | --- | --- |
| What is on a list | A set | Adding twice is adding once | Yes, by a refusal (T7). A request can record two, and the list shows one (ask#R248) |
| Two items that were merged | One element of the set of groups | Counted once | No. Two rows today (T6), as D299 has it. To be settled with D302 |
| The order | A sequence. Numbers, and else the order of recording | A total order | Yes. The recorded order breaks every tie |
| Put on and take off | Add, remove | They do not commute: put on and then off is not off and then on | Yes. The store has one order of all that was recorded, so there is one answer |
| Take off and put on again | Not possible in the simplest shared set, possible in others ([E07](evidence.md#claim-e07)) | None | Possible, because a removal names the membership and not the item. It is the idea of an "observed-remove set" |
| Merged lists (D302) | Union | Associative, commutative, idempotent ([E02](evidence.md#claim-e02)) | Not built |

## Merge and split

| DNA | In mathematics | Law | Does DNA keep it? |
| --- | --- | --- | --- |
| Which datums are one | The smallest equivalence that has all merges, which parts the store into groups ([E03](evidence.md#claim-e03)) | Reflexive, symmetric, transitive | Yes for state, search, views and removal (T1, T3). No in `leads_to` of a search for words (ask#R1005) |
| The one that stands for all | A representative, one for each group | The same for all of the group | No, when one was merged into two (T4, F2) |
| What a group holds | The union of the facts, read afterwards | The union is a semilattice. The reading is not | Yes for what was recorded. What holds can shrink or grow otherwise (T5, F3) |
| Take a merge back | A union has no inverse. The merges are kept beside the facts, so the groups can be worked out again without one | None | Yes. This is why nothing is copied (D302). What was done meanwhile stays: a removal of the group names each of them |
| Split | Not the inverse of a merge. New things, and a relation to the old one | None | Yes |

## Names

| DNA | In mathematics | Law | Does DNA keep it? |
| --- | --- | --- | --- |
| Alias to datum | A relation, many to many | None | Yes. A text that leads to several is refused by a command, and all are named |
| An alias that leads to one | A partial function | At most one answer | Only at the moment when a command needs it |
| Name of a view | A partial function, one to one | No two views of one name | Yes, by a refusal |
| Merged things and their names | A name of any leads to the group | Names are united | No. Aliases are united, and of the names the newest wins (T5) |

## Views

| DNA | In mathematics | Law | Does DNA keep it? |
| --- | --- | --- | --- |
| Include | Union | As above | Yes. Tests: `union`, `twice`, `order`, `has_all` in `inside/laws.rs` |
| A view in a view in a view | Closure: follow until nothing is new | The smallest set that is closed. Circles are harmless | Yes. Tests: `circle`, `nothing` |
| Exclude | Difference with a fixed set of names | Monotone in the rest | Yes. Tests: `takes_only`, `never_included`, `out_is_out` |
| Exclude in one view, and another view that has it | Difference in one of the bags before the union | (A without x) and B still has x, when B has it | Yes (T8) |
| Include and exclude of the same thing in one view | A register in which the last writer wins | Order matters | Yes, on purpose. It is the only place in a view where order matters. Tests: `order`, `back_again` |
| Exclude "whatever is in that view" | Negation in a circle | Can have no answer, or several | Not allowed (D173) |
| A view as a whole | Not monotone in what is recorded, because of `--exclude` | None | One more word can take things out |

## Changes over time

| DNA | In mathematics | Law | Does DNA keep it? |
| --- | --- | --- | --- |
| The record | A set that only grows | Monotone, a union | Yes, but for erasing and dropping, which are recorded |
| What holds | A conclusion that can be taken back, as in "birds fly" until one hears of a penguin ([E09](evidence.md#claim-e09)) | Not monotone | On purpose |
| `change` | An order by world time | The past keeps its answer | Yes. `--at` before it gives the old value |
| `correct` | An order by what replaces what, a graph with no circle | The last one counts | Yes. `--recorded-by` before it gives the old value |
| `remove` | An end, and no inverse | Undone by removing the removal | Yes, also the undo of an undo. Tests: `removed.rs` |
| `erase` | Not an operation on the sets: it destroys a value | None | On purpose, and recorded. dna-pure-store F5 has the reasons |
| `--recorded-by` | An earlier, smaller set of the same chain | The answer never changes | Yes, but for erasing and dropping. Tests: `past` |
| `--at` | A cut through the time of the world | A question of its own. With `--recorded-by` there are two times that do not depend on each other | Yes |

## People, sources and questions

| DNA | In mathematics | Law | Does DNA keep it? |
| --- | --- | --- | --- |
| Two people who disagree | A family of sets, one for each person | Their union can hold both "yes" and "no" | Yes. No answer is chosen, and nothing else follows from the contradiction |
| `--only Ben` | A filter on the answer, and not Ben's set | Not the same: what Ada corrected is gone from the answer too | On purpose (D233) |
| `derived_from` | A directed graph | Reachability | Followed over any number of steps, circles included (derive#R810) |
| Stale | A mark that is carried along that graph | The smallest set of marks | Yes |
| Several conditions of a search | Intersection | Order does not matter | Yes. The conditions can be fitted by different facts of a thing |
| "Or" | Union of two answers | None | Not there. `OR` is read as a word, and nothing is found (T11) |
| "Not" | Complement, which needs a fixed whole | Not monotone | Only on a list, with `--without`, where the whole is the list |
| Not recorded | Unknown, and not false ([E05](evidence.md#claim-e05)) | None | Yes. "0 facts hold" is what DNA says |

## The verbs

| Verb | Operation | Where | The same everywhere? |
| --- | --- | --- | --- |
| `add` | One more datum, value or name | `datum`, `fact`, `field`, `list`, `view`, `alias` | Yes. A list and a view refuse a name that is taken, a datum does not |
| `change` | Something is otherwise from now on | `fact`, `field`, `list`, `view`, `alias` | Yes, but for a view or a list, where the options say what |
| `correct` | Another value in the place of a wrong one | `fact` | One place |
| `remove` | An end that can be taken back | `datum`, `fact`, `list`, `view`, `alias`, and `--remove` for an item | Yes, but it does not take back a merge (T2) |
| `erase` | A value is destroyed | `datum` | One place |
| `move` | Off one list and on another, in one step | `list` | One place |
| `include`, `exclude` | Union and difference, with what comes along | `view change` | One place. Not each other's undo |
| `merge` | Two groups become one | Decided (D303), not built | |

## Where DNA differs

| | Difference | A case | Verdict |
| --- | --- | --- | --- |
| 1 | Things with the same content are not the same thing | Two people called Ada. Two lists called groceries | On purpose, good |
| 2 | A field has several values | A tomato is red and green. Kim owns it by Ada, and Lee by Ben (run) | On purpose, good |
| 3 | What holds can shrink | Bergen is put in the place of Oslo, and Oslo holds no more (run) | On purpose, good |
| 4 | A list can be on itself | `list change selfish --add selfish` (run) | On purpose, good |
| 5 | Lists in lists are not followed, and views in views are | A pantry that includes the list food has fruit, which is on it, and not Apple, which is on fruit (T9) | On purpose, good. A list says what is on it and a view what belongs to it |
| 6 | `--exclude` is no undo of `--include` | Tom is taken out. A new fact about Tom does not bring him back, and says so (run) | On purpose, good |
| 7 | No "or" and no "not" in a search | `job=baker OR job=smith` finds nothing, and does not say that OR was read as a word (T11) | On purpose. The silence is doubtful, and small |
| 8 | "Is a" is not followed | An issue is a work item, and mission7 is an issue. Asked for work items, DNA gives the issue alone (T10) | On purpose as it seems, but written nowhere. P6 |
| 9 | The same value twice is there twice | `color=red` twice (T7) | On purpose for a sum, doubtful for a color. P7 |
| 10 | A merge changes a total | 5 and 5 become 10 (T5) | Follows from the rules, and is doubtful, because nobody is told. P4 |
| 11 | A merge joins outside of its story, and before its start | Nun, Mask (T12) | Doubtful. The start is decided (Q161 on dna#170). The story is P8 |
| 12 | Two merged items have two rows on a list | Oatmilk twice (T6) | On purpose since D299, and against D302. Settle it in the build |
| 13 | Of the names of merged things the newest wins | Tom leads nowhere (T5) | An accident. A rule for edits of a name met a case that it was not made for. D303 settles it |
| 14 | A group has two that stand for all | T4 | An accident. Two functions, each with its own rule. P2 |
| 15 | D302 says that a merge does not chain where one was merged into two, and it does | T1 to T3 | An accident, in the text and not in the program. P1 |
| 16 | `datum remove` does not take back a merge | T2 | An accident of growth: withdrawals were for programs. P3 |

## The neighbours

| Neighbour | What it gives to DNA |
| --- | --- |
| Lattices, semigroups | The names and laws of a union. They say which tests to write |
| Relational algebra | Select, join, union, difference. Union in SQL drops doubles, and `UNION ALL` keeps them ([E10](evidence.md#claim-e10)). A list is the first, and a sum the second |
| Description logic, OWL | "Same as" with all its consequences, and the trouble that it brought (F1). Kinds of kinds that are followed. DNA leaves conclusions to the reader |
| Formal concept analysis | From a table of things and their facts it finds all groups that share facts, in order ([E11](evidence.md#claim-e11)). A program on top of DNA could propose lists or types by it. DNA needs nothing for that |
| Category theory | dna-pure-store F7 looked at it. A union with an "is inside of" is its smallest example, and adds nothing here |
| CRDTs | How sets are shared between machines without one order. DNA has one store with one order, and needs this only when stores are shared (N11). `--exclude` and merges of names are what would need a new rule then, because both go by the last word |
