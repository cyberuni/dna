# Everyday questions and building blocks: conclusion

## Last updated

December 2026

## Verdict

**The owner's doubt was right. The earlier agent, who found no need for union, intersection and difference, was wrong.** A hundred questions were written down before DNA was
read. 34 of them need "either", "but not" or "on this list" in a way that no command of DNA has.

**That agent was right that three more commands are not the way.** A command ends when it has printed. What is missing is a question whose parts can stand in one another. So union, intersection
and difference belong in DNA as the words `or`, `and` and `but not` **inside a question**, and a question can get a name. That is the language that the owner describes.

"Run" means that it was run. The rest is the author's reasoning, or has a source in [evidence.md](evidence.md).

## Which questions DNA answers

| Way | Of 100 |
| --- | --- |
| One command | 32 |
| By hand: 36 by reading down one table, 27 by comparing two answers or more | 63 |
| Only by `dna request` | 3 |
| Not at all | 2 |

DNA is strong where most tools are weak: "What was he taking in March?" is one command (run). It is weak where a spreadsheet is strong: "Who said yes, but chose no meal?"
[trial.md](trial.md) has every question.

## What is missing

Abilities, not commands. One question can need several.

| Ability | Part of | Alone enough for | Example |
| --- | --- | --- | --- |
| **But not**, and has any or none | 28 | 4 | Q4 Who said yes, but did not choose a meal? |
| **On a list**, as a condition | 22 | 3 | Q46 Which of my medicines are on the list to avoid? |
| **Over a link** | 19 | 2 | Q32 Which tasks are blocked by a task that is not done? |
| **Compare**, and put in order | 17 | 5 | Q83 Whose membership ends in the next month? |
| **Add up**: count, sum, highest, for each | 13 | 6 | Q3 How many of each meal? |
| **Either** | 7 | 0 | Q57 Who is in the choir or the orchestra? |
| **Columns** beside what a search found | 7 | 3 | Q5 Who sits at table 4, and what do they eat? |
| **A stretch of time**, and what changed in it | 6 | 3 | Q34 What was assigned to Ana in the spring? |
| **Any number of steps**, one way | 4 | 0 | Q95 Which ancestors do they share? |
| **Arithmetic** between two values | 4 | 0 | Q69 What do I water today? |
| **Where people disagree**, over all things | 1 | 1 | Q50 Do two doctors disagree? |

None opens much alone. Together, "either", "but not" and "on a list" open 16, with "over a link" 28, and with "compare" 37. Being worth more together is what makes a building block.

## What makes blocks enough

1. **Closed.** What comes out can go in. Two numbers added give a number, so one can add again. Category theory is the study of this. A programmer needs only its first lesson: decide what flows between the parts, and let each part take and give that.
2. **Complete.** A few blocks give the rest. For tables, Codd needed five. "Both" is not among them, because "but not" can make it. His five cannot count, and cannot go any number of steps. Languages add these later, so plan for them now.
3. **Any part can stand in any other.** GitHub's search was one flat row of conditions. People asked for more [for nearly a decade](https://blog.github.com/developer-skills/application-development/github-issues-search-now-supports-nested-queries-and-boolean-operators-heres-how-we-rebuilt-it/). A comma for "or" was not enough, and in 2025 the parser was rebuilt to give a tree.
4. **A name for a part.** The name can stand wherever the part can, as a view does in SQL.

## Where DNA breaks

**A set of datums** should flow between the parts. Many answers of DNA are one, but the next question does not take it ([compose.sh](compose.sh), all run):

- A search cannot ask for a list. `dna:set=@choir` finds "0 things", and does not say that it cannot be asked.
- No command takes what another found, and no request can stand in a request.
- "Either" and "both" of two lists work only by **recording a new view** first. So one has to give a combination a name only to ask once. The difference of two lists is only in a raw request.
- A search gives 1,000 things at most. So who combines answers outside of DNA can get a wrong one.

## The blocks

Each gives a set, and each can stand wherever a set can.

| Block | Example | In DNA today |
| --- | --- | --- |
| Hold a value | `answer=yes`, `has meal`, `due=..today` | Only `field=value` and words |
| Be on a list | `on choir` | No |
| Combine | `or`, `and`, `but not`, brackets | Only `and` |
| Go over a link | `needs=(...)`, `customer of (...)`, `parent+ of @Xia` | One known thing, as `needs=@design` |
| Choose the time | `during 2026-03..2026-05 (...)` | One moment, for the whole question |
| Name | `on "may open"` | No |

Two more end a question, because they give a table: which **columns** to show, and what to **add up**.

This was built as a [trial](prototype.py) of 250 lines, outside of DNA, and run on the same stores. The blocks can ask 63 of the 68 questions that one command does not answer, so 95 of 100 in all. 62 of the 63 were run. One of these, Q100, is thin: it lists
the ancestors with their parents, and the reader still finds the way between two people.

**A worked example.** Q85: who may open the club house? The board and the trainers, but nobody who is suspended. Ivo is a trainer, and suspended.

```text
today        dna list show board; dna list show trainers; dna list show suspended        then by hand
in one       dna datum search --where '(on board or on trainers) but not on suspended'   Gil, Hana
with a name  dna list add "may open" --where '(on board or on trainers) but not on suspended'
used again   dna datum search --where 'on "may open" but not has key'
```

The question was run in the trial. `--where` is only a proposal.

A trap (run): `customer of (A and B)` is who had both in **one** order. `customer of A and customer of B` is who bought both at **some** time. A flat row of conditions cannot tell them apart.

## The shapes compared

On the same ten questions, in one go ([shapes.md](shapes.md)):

| Shape | Answers | |
| --- | --- | --- |
| (a) Commands `union`, `intersection`, `difference` | 1 | The others need a list made on the way, or are about no list |
| (b) More conditions in `datum search`, flat | 5 | Where GitHub was |
| (c) A question whose parts are questions | 10 (run) | |
| (d) A question with a name | | Adds no power. It saves (c) for the second time, and for others |

**Recommended: (c), and (d) as a list by rule.** `spec.md` has it already: a set is made "by list", or "by rule: a question picks the members". So a name needs no new kind of thing, and `on` works for both kinds of list.
A person types the sentence, and short searches stay as they are. An agent sends the same sentence. A program sends a tree in JSON. The tree is also what is kept, with identities in it, so a new name of a thing breaks nothing.

## What a name adds

The owner said that naming, and the need for a combination, is what sets an application apart from a theory. **I agree, with one addition: one must also be able to combine without a name.** People ask first, and then see whether the question is worth a name.
What has no name is not recorded, so it does not matter that the combinations are infinite.

- **When to name:** it is asked again, somebody else relies on it, or it means something by itself, as "may open" does.
- **Rule or result:** a rule is a recipe and is read anew. A result is what was cooked that day, such as "whom we invited". To keep a result, put what was found on a list by hand (run).
- **The past:** the rule is a datum and has a past. "Who could open in March?" takes the rule of March and the facts of March.
- **Stale:** a rule never is. A text that was derived from its answer is, when the answer changes.
- **Who said it:** the rule has an author. That Gil may open is said by nobody, so the answer has to say why: "on board, said by Ada".

**Contradictions (D173).** "A is all but B" and "B is all but A" has no answer. Datalog puts names on floors, and "but not" may only look down. [Soufflé](https://souffle-lang.github.io/rules) forbids the rest. For DNA something simpler should do (reasoned, not proven):

1. A rule asks about facts, lists and rules, and never about what is in a view. So no circle leads through a view.
2. A rule that leads back to itself is refused, and the answer names the way. The trial does this: `a -> b -> a` (run).
3. This is checked again when it is read, because a merge can close a circle later.

## Does DNA stay one thing?

By the drift check: yes. A rule is a datum that anyone can attach to and correct (1, 2). It keeps the past (3). Three of ten questions about the novel need these blocks (4), and so does each other use (5). The sentence at the top stays, because this is only asking (6).
The danger is a language that grows. So it has no loops, no variables, and nothing that records.

D87 refused a query language because two additions "cover every case that the trial found". That trial was only of cynapse. It is the same box.

## What to do

The sizes are guesses.

| | What | Opens so far, of 68 | Size |
| --- | --- | --- | --- |
| P1 | Columns for `datum search`. And when it is asked for a list, it says that it cannot | 3 | Small |
| P2 | Questions as a tree: has, on a list, `or`, `and`, `but not`, over a link. First as a request, then `--where` | 31 | Large, and the base of the rest |
| P3 | Comparisons and order, which D242 decided, as blocks of the tree | 43 | Medium |
| P4 | Count, sum, highest, for each | 53 | Medium |
| P5 | Lists by rule, with the check for circles | 53, and each is saved the second time | Medium |
| P6 | Any number of steps one way, and a stretch of time | 63 | Medium |

Do not build options such as `--on` first. They would stay beside the tree for good.

## Questions for the owner

- **Q1.** Shall DNA have a language for questions, as in P2? Recommended: yes. It changes D87.
- **Q2.** Shall a question with a name be a list by rule, and not a new noun such as `rule`? Recommended: a list.
- **Q3.** You said that a language is where DNA and just-func meet. Shall these blocks be a small language of their own, in which a function can later be one more condition? Recommended: yes. DNA can look inside the blocks, so it can use its tables and say why. It cannot look inside a function.
- **Q4.** `or`, `and`, `but not`, or `union`, `intersection`, `difference`? Recommended: the first. They mean the same, and read as a sentence.

## Not settled

- **The sample.** 52 of the questions were made up by the author, who knew the names of some DNA commands from the task. Another hundred would give other numbers.
- **How things are recorded.** With "sings in the choir" as a fact and not as a list, three more questions are one command.
- **Speed.** Nothing was measured over a million datums.
- **How a text learns that the answer of a rule changed,** without asking each rule at each change.
- **Whether people get along with a sentence in quotes** in a terminal. Try it with a few before P2 is fixed.
