---
metadata:
  ail: "0.1"
  ail.imports.store: ../../README.md
  ail.imports.ask: ../../ask/README.md
  ail.imports.decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
  ail.imports.commands: ../commands/README.md
  ail.imports.datums: ../datums/README.md
  ail.imports.facts: ../facts/README.md
  ail.imports.views: ../views/README.md
---

# Lists

(assumed) Whoever types commands puts things on a list, reads it in order, and sees what waits for them.
  <!-- ail -->

The terms, actors, and non-goals of the parent design spec, [DNA store](../../README.md), hold here. This is a part of [Reach](../README.md). Its use cases are commands#UC19 and commands#UC40, and the edges that it names are in the decision graph of [Commands](../commands/README.md).

## Criteria

### commands#UC19

- **R892** (assumed) `inbox` lists the messages that wait (K36), in no scope, for the person that `--by` or `DNA_BY` names. The one whose wait was recorded first comes first, and a message is shown once. Each shows its identity, the threads it is in, who wrote it, its text, and when. When none waits, it says in words that 0 messages wait, and names the person. It records nothing. It needs a view in use (commands#{E514, E554}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D221} -->
- **R894** (assumed) The group `thread` of 0.1.0 is not understood, is in no help, and records nothing. Each of its commands tells the command of today, made from what was typed. `thread read <thread>` is `list show <thread>` with the same options. `thread post <thread> <text>` is `datum add <name> dna:text=<text>`, with `dna:awaits=@<person>` for `--awaits`, and then `set add <thread> <datum>`, with a placeholder for the datum. In each, the text is written so that it is recorded letter by letter, as a text, and what was typed and leads to nothing, or to several, or names a removed view, is a placeholder. With `--answers`, `--direction`, `--claimed-in`, or `--unless` it is the request `capture` through `request`, and `thread list`, or `thread` alone, the request `threads`, as is whatever else follows `thread`. What was recorded stays, and so do the requests, the tools for agents, and the GUI (commands#E516).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D267} -->
- **R899** (assumed) `list show <set>` lists the members of the set, in order, and takes `--field`, `--without` (R900), `--after`, `--part`, and `--most`, which choose the fields shown, the members left out, and the part of the list, as a question for members does. It has `included_in` (views#R1310), and what views#R1312 says when the view takes the set out, as lines of the set. When the list has members that are not in the view in use (ask#R1286), the answer says so, also when it shows others, and does not show them. It offers the same command in the view that has the list and such a member. When there are several, it names 3 at most, and the offer has a placeholder for the view, and when there is none, it has `--all`. `list show --depth` says it of each set that it goes into, and `datum show` beside the number of members (datums#R1046). It records nothing, and needs a view in use, unless `--all` is given (commands#R1182) (commands#{E514, E554}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D221, D232, D261, D262, D266, D267} -->
- **R900** (assumed) `list show --without <field>` leaves out each member that has a fact in that field, whatever its value, so a field `done` with the value false hides it too, and the help says so. `--without <field>=<value>` leaves out only those that have that value there, which is parted and read as `fact add` does it (facts#{R1010, R1011, R1041}, commands#R525). It can be given several times, and one that fits is enough (ask#R294). `--without-field` is not understood, and offers this. A role, and a condition as JSON, are taken only in a request, such as through `request` (commands#{E514, E516, E553}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D266} -->
- **R1313** (assumed) `list show <set> --history` also has a table `before`, with a row for each time that a datum was on the set, in the scopes asked about, and is so no longer: `datum`, since when and by whom, and until when and by whom, as `view show --history` has it (views#R1180), the one that ended last first. It ends when its place there is taken back, changed, or over, or when the datum itself is removed or erased, whichever is first. What was undone, such as a removal that was itself removed, ends nothing, and neither does a new place on the same set. Things that are merged are removed only when each of them is (store#K60). A place ends no earlier than it began, so what was removed before it was put on the set, and is so still, has no row. A datum that was erased has no name in its row. A row for what is not seen in the view in use is not shown, but counted: `before_outside` says how many there are, and the same command is offered with `--all`. Only when there is neither a row nor such a number does the answer say that nothing else was on the set. TOON and text show 30 at most, with `before_count` when there are more, and offer `--full`. With `--only` a row stays when one of these people put the datum there. `--history` is not understood with `--at` or `--recorded-by` (facts#R1030), nor with `--after`, `--part`, `--most`, or `--depth` (commands#{E514, E516, E555}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D266 -->
- **R901** (assumed) `list show <set> --depth <N>` also lists the members of each member, down to depth N, the members of the set itself being at depth 1, in the order of an outline: each member is followed at once by its own members, in their order. Each row has its depth and the set it is in. Each set is gone into once, at the least depth at which it is met, and at the first of its rows at that depth. Any other row of it, and any row of the set asked for, is shown and not gone into. So each datum that is not left out, and that some way of at most N steps reaches through no member that is left out, has a row. A member that is left out is not gone into. An N of 0, and `--depth` with `--after`, `--part`, or `--most`, are not understood (commands#{E514, E516}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D123 -->
- **R902** (assumed) `set add <set> <datum>` captures, as said by the author, a membership that lists the datum after the members that the set has, in no scope. With no datum, and `--name` or `--alias`, the same capture makes the datum, as `datum add` does (datums#{R885, R886}). With a datum and either of the two, or with none of the three, it is not understood, and sends nothing. It needs a view in use (commands#{E514, E516}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D123 -->
- **R903** (assumed) `set add` with a datum that is a member of the set already, in no scope, is refused, and nothing is kept. This is so also when the membership is not seen in the view in use (store#R12). The refusal then says which of the two is not in the view, and offers `view change` with `--include` and the datum, or the set when that is not in it, by which the membership is seen. This also holds for a membership captured after the command was typed, so of two such commands at once with one view in use, at most one is kept (commands#E856).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D222, D230} -->
- **R904** (assumed) `set move <datum> --from <set> --to <set>` captures, as said by the author, a membership that lists the datum after the members of the second set, and that replaces each membership that makes it a member of the first in no scope, in one capture, so that all are kept or none. What else such a membership listed, or listed it in, is listed there again by the same capture, with the position, start, and end that the membership states, so as said by the author, and after any other member with the same position or, like it, with none (ask#R247). The datum is then, in no scope, a member of the second and no member of the first. It needs a view in use (commands#E514).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D221, D222} -->
- **R905** (assumed) `set move` is refused, and nothing is kept, when the datum is no member of the first set in no scope, or is a member of the second there already, for which R903 says what is told when that is not seen. This also holds when another command changed that after it was typed, so of two moves of one datum out of one set at once, with one view in use, at most one is kept (commands#E856).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D222, D230} -->

## Examples

`todo` has Milk, which is done, and Bread. Ada put Eggs on it, and Ben moved Eggs to `later` (R899, R900, R1313).

```
$ dna list show todo --view general
members[2]{id,by,"dna:name"}:
  x/41,Ada (x/3),Milk
  x/44,Ada (x/3),Bread

$ dna list show todo --without state=done --view general
members[1]{id,by,"dna:name"}:
  x/44,Ada (x/3),Bread

$ dna list show todo --history --view general
members[2]{id,by,"dna:name"}:
  x/41,Ada (x/3),Milk
  x/44,Ada (x/3),Bread
before[1]{datum,since,by,until,ended_by}:
  Eggs (x/47),"2026-12-28T10:00:00Z",Ada (x/3),"2026-12-28T11:00:00Z",Ben (x/5)

$ dna thread read todo --view general
error: "`thread` is no command any more"
cause: not-understood
help[1]:
  dna list show todo --view general
```
