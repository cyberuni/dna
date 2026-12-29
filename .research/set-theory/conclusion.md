# Set theory and DNA: conclusion

## Last updated

December 2026

## Question

How do set theory and its neighbours map to DNA, and are the model, the architecture and the commands aligned with it?

## Verdict

Yes, DNA is aligned, with one real fault, and it is in how a merge is described. The model needs no new idea and no command needs another
name. Where DNA differs from the mathematics, it is mostly on purpose and good. What is doubtful or an accident is nearly all around merging, the
newest and least used part. [The list of differences](map.md#where-dna-differs) says which is which.

D302 is right that a merged list is a union. One sentence in it is wrong about what DNA does. D303 holds, with two things to add before
it is built.

The next three parts say it in words from daily life. [map.md](map.md) has each relationship of DNA in a table, and
[evidence.md](evidence.md) the sources and the cases that were run. "Run" means that the command was run for this study.

## What DNA is, in these words

**A set** is a bag that only knows what is in it. Two shopping bags with the same things are the same set. DNA's lists are not
like that, on purpose. Your list "groceries" and Ben's list "groceries" stay two lists when both say Milk, because each is a
datum with an identity. A list is still a set in one way: an item is on it once. `dna list change groceries --add Bread` is refused when
Bread is there (run).

**A relation** is a table with columns, such as who, what and where. A datum is one row, and the names of its connections are the
columns. A birth has a child, a mother and a place. DNA goes one step further: the row can be pointed at too.

**A function** gives one answer for each question, such as a person and a birthday. A field in DNA is not a function. A tomato can have two
colors, and two people can give one person two jobs. DNA shows both.

**An equivalence** is "these are one and the same", such as Tommy and Tom. It sorts everything into groups. Three laws belong to it. Each
thing is the same as itself. If Tommy is Tom, then Tom is Tommy. If Tommy is Tom, and Tom is Mr. Miller, then Tommy is Mr. Miller. **The representative** is
the one name on the door of such a group. A merge in DNA is this.

**A union** is all that is in one bag or the other, with each thing once. It has three laws. Grouping does not matter, order does not matter, and
the same bag again adds nothing. An operation with the first law is a **semigroup**. With all three it is a **semilattice**. So the owner's guess was
right: it is a semigroup, and the other two laws have the longer name. The laws are why a merged list is the same in
whatever order people merge.

**An intersection** is what is in both bags. A search does this. `dna datum search job=baker city=Rome` finds who has both.

**A difference** is one bag without what is in the other. `list show --without done` and `view change --exclude` do this.

**Monotone** means that learning more never takes an answer away. Gluing photos into an album is monotone. A phone book is not, because a new number
replaces the old one. DNA has both, one above the other. What was recorded only grows, but for what is erased or dropped. What holds now can shrink, by a change, a correction or a removal.
This is the best thing about the design, seen from here. `--recorded-by` is the same album, open at an earlier page.

**A partial order** is "comes before" or "is inside of", where some things cannot be compared. A tire is part of a wheel, and the wheel of a
car. DNA has no such relation built in. `part_of` is an ordinary field, and nothing follows from it by itself. What DNA does follow, over any
number of steps, is a view in a view, a merge, a correction of a correction, and what a text was derived from.

**Membership against subset.** Rex is a dog, and dogs are animals. The first is a member of a set, and the second a set inside a set. DNA has
both for types, and records both in the same way: `typed` and `type`. It does not conclude that Rex is an animal (run, with an issue and a work item). That is fine, but `spec.md` does not say it.

## What is wrong, or could surprise

**F1. One thing that is merged into two makes one thing of all three. D302 says that it does not.** Ann is merged into Beth by mistake, and then into Cleo.
Now `fact show` of Beth gives the job of Cleo too, and `dna datum remove` of Cleo removes Ann, Beth and Cleo (run). The mathematics says
that it has to be so: if Ann is Beth, and Ann is Cleo, then Beth is Cleo. D302 says "What is merged into two others counts as one of them only". That is true of one
answer alone, in which a search says to whom a text leads (ask#R1005). Whoever builds D302 from that sentence gets lists that are grouped
in another way than facts.
The web has the same trouble with "same as" links. A survey tells of [over 177,000 names](https://ar5iv.arxiv.org/html/1907.10528) of countries, cities and people
that became one thing by wrong links. The help against it is not an exception to the law. It is to show, before a merge, who becomes one with whom.

**F2. The group can have two names on its door.** After the same two merges, `dna datum` shows the thing that was recorded first, and
`dna datum show three` shows the one that was merged first (run). With D302 this decides on which list `--add` puts an item.

**F3. What holds is not a union, even when what was recorded is.** DNA unites the facts and then reads them. Tom and Tommy each have the same
receipt over 5. After the merge the total is 10, and the name "Tom" leads nowhere (run). Both follow from the rules. Ten is right for two coffees and
wrong for one receipt that was entered twice. DNA cannot know which it is, but it can say what changed.

**F4. No command takes one merge back.** `dna datum remove` of a merge is refused with "That is withdrawn, and not removed", and no command withdraws (run). For a fact, a thing,
a list and a view, `datum remove` of the removal takes it back, so people will try the same here.

**F5. A merge ignores its start and its story.** Mask turns out to be Eve in 2030, and DNA takes them for one today. A merge that is
said in one story holds outside of it (run). The first is known, and the owner decided it already ([dna#170](https://github.com/cyberuni/dna/issues/170), Q161). The second follows from
the rule that a merge holds in the whole store, whatever its scope. A correction has the same rule, but it points at one fact, and a merge at all that is known of two things.

## The commands

Each verb means one thing, and almost always the same thing. `add` says one more. `change` says that the world changed. `correct` says that
the record was wrong. `remove` ends something and can be taken back. `erase` forgets. `move` takes off one list and puts on
another in one step. F4 is the only hole that a person would meet.

`include` is not another word for `add`. What is on an included list, or in an included view, comes along. `exclude` is not the undo of
`include` either. It is a standing "not this one", so what somebody records about Tom later does not bring him back, and the answer says so (run).

**Nobody has asked for a command for union, intersection or difference.** That is no proof that none is needed. The study looked only inside this repository, and the owner said on 2026-12-29 that this can be a bias. Whoever settles it has to start from what people do, outside of DNA. No issue, playbook or decision has a person who needed one. "Is Milk on this
list" is answered by `datum show Milk`, which names the lists that an item is on (run). "All of both lists, which stay two" is a view that includes both. "On both lists"
and "in this story or that one" have no short form, and nobody has asked. If somebody does, a condition of
`datum search` fits better than a verb.

One such operation must stay out. "All that is in this view, but for whatever is in that one" can contradict itself when two views say it of each other. D173 tried
it, and 904 of 4,096 small worlds had no answer. A view takes out by name only, and that is the reason.

## What to change

In order of worth. The costs are guesses by the agent, from reading the code.

| | Change | Case | Cost | Recommendation |
| --- | --- | --- | --- | --- |
| P1 | Correct D302: things that are merged are one group in every answer, also when one was merged into two. Say in the answer of `datum merge` who becomes one, when that is more than the two that were typed | F1 | A sentence, and a line in one answer | Do it before D302 and D303 are built |
| P2 | One rule for which datum stands for all: the first recorded of those that were merged into no other. It is the rule of `dna datum` (ask#R1039) today. Use it for names, for `--add`, and for the order of a merged list | F2 | Small. A few statements change, and one function | Do it with D302 |
| P3 | `dna datum remove <merge>` takes a merge back, by recording the withdrawal | F4 | Small | Do it with D303, which promises such a command |
| P4 | The answer of `datum merge` says what reads otherwise from now on: a name that went, a field with two values, a total that grew | F3 | Medium. It compares the state before and after | Do it with D303. Names first, totals can wait |
| P5 | Random tests of the laws of a merge, for facts, names and lists. See the list below | F1, F2 | Medium. The random stores are there, and a merge has to be worked out a second time, plainly | Do it with D302. They would have found F1 and F2 |
| P6 | Two sentences in `spec.md`: DNA does not conclude types from types, and no part from parts | Rex | Two sentences | Do it when `spec.md` is next changed |
| P7 | When somebody says a value that holds already, add a note. Do not refuse it, because two coffees cost the same | `color=red` twice shows red twice, and a list refuses it (run) | Small | Worth it, not urgent |
| P8 | A merge that is said in a story holds in that story only | F5 | Large. Each answer that joins merged things has to know the story | Wait until a real story needs it. Build the start of a merge (Q161) first |

**Change nothing** in the rest: identity by a minted number, several values in a field, disagreements that are shown, sums that count each fact, the last word of a view, a list
that brings in one level and a view that brings in all, taking out by name only, and the verbs.

### Random tests

Views have 31 laws that are tried on random stores already, and removals, edits and what a person recorded have such tests too. A merge is among the random
steps of some, but only one law is about it, and only for what a view shows. The random test of searches asks DNA itself who is merged, so it cannot find a wrong
group. These are missing:

1. Ask any of a group, and the answer is the same: facts, lists, aliases, and which one stands for all.
2. The groups are the smallest ones that the merges ask for, compared with a plain union-find.
3. The order of the merges, and which one is the `duplicate`, change neither the groups nor the items of a merged list.
4. A merge that is said twice, or that a chain makes needless, changes nothing.
5. A merged list has each item of its lists once, also when two items were merged.
6. A merge that is taken back leaves everything as if it was never said, when nothing else was recorded in between.
7. `list change --remove`, and then `list show`: the item is gone, whichever list it was on.

## Do D302 and D303 hold?

**D302 holds, but for one paragraph.** The union, its three laws, and "a union cannot be taken apart again" are right. "What they hold is the union" is right for
what was recorded and for lists. For what holds now it is not (F3). The paragraph that begins "In one place DNA is no equivalence" is wrong
about the program (F1). Three things are open for the builder: the order among the other lists when three are merged, which list stands for all when there are two (P2), and
that an item is there once also when two items were merged. `list show` gives such an item two rows today (run), as D299 has it.

**D303 holds.** It needs P3, because the command that takes a merge back does not exist. "Its name stays" is not so today: the newest name wins (run), and D303 says that this
is left to the build.

## Confidence

- **High:** F1 to F5, which were run on the program, and F1 to F3 also read in its code.
- **High:** the laws of an equivalence and of a union. They are textbook.
- **Low:** that nobody needs a command for union or intersection. The search was in the issues, the playbooks and the decisions of this repository. DNA is young, so silence proves little.
- **Low:** the costs.

## Strongest support

- The case T1 to T3 of [trial.sh](trial.sh), and `merged` in `src/ask/reader.rs`, which walks merges in both directions.
- The survey of the "same as" problem ([E04](evidence.md#claim-e04)), whose fault is the one of F1, at the size of the web.
- D173, which tried what a difference of views would do.

## Strongest counterevidence

- D302 calls the rule of F1 wanted: "That stays". The reason that it gives, that one wrong merge should not join two strangers, is a good one. The program does not do it,
  and P1 meets the reason in another way.
- SKOS, a standard for vocabularies, keeps a weak link beside the strong one. Its
  [`closeMatch` is not transitive](https://www.w3.org/TR/skos-reference/), to keep errors from adding up. So "almost the same" without the third law is a sound idea.
  DNA has that already: a plain fact such as "may be the same as" joins nothing (D231).

## Not supported

- That DNA is unsound, because a set can contain itself. A list in DNA is a datum and not a set of mathematics, so there is no paradox. It was run, and is shown once.
- That DNA needs category theory, formal concept analysis or description logic to work better. They name things that DNA does, or conclude things that DNA leaves to the reader.

## Questions for the owner

- **Q1.** May D302 be corrected as P1 says? Recommended: yes. The other way is to build the exception for facts, names, searches, removals and lists. Then whether Beth
  has the job of Cleo depends on whom one asks.
- **Q2.** Shall a merge in a story hold only there (P8)? Recommended: not now.

## Recheck triggers

- D302 or D303 is built, or changes.
- A view is given a filter ([dna#187](https://github.com/cyberuni/dna/issues/187)). It must not say "not in that view".
- Somebody asks for what is on both of two lists.
- Two stores are brought together. Then the union of what was recorded matters between machines, and so does an order that is not that of one store.
