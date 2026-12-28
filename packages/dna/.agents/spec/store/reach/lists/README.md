---
metadata:
  ail: "1.0"
  ail.imports.store: ../../README.md
  ail.imports.ask: ../../ask/README.md
  ail.imports.decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
  ail.imports.commands: ../commands/README.md
  ail.imports.datums: ../datums/README.md
---

# Lists

(assumed) Whoever types commands puts things on a list, reads it in order, and sees what waits for them.
  <!-- ail -->

The terms, actors, and non-goals of the parent design spec, [DNA store](../../README.md), hold here. This is a part of [Reach](../README.md). Its use cases are commands#UC19 and commands#UC40, and the edges that it names are in the decision graph of [Commands](../commands/README.md).

## Criteria

### commands#UC19

- **R892** (assumed) `inbox` lists the messages that wait (K36), in no scope, for the person that `--by` or `DNA_BY` names. The one whose wait was recorded first comes first, and a message is shown once. Each shows its identity, the threads it is in, who wrote it, its text, and when. When none waits, it says in words that 0 messages wait, and names the person. It records nothing. It needs a view in use (commands#{E514, E554}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D221} -->
- **R894** (assumed) `thread read <thread>` lists the members of the thread in order, each as `set show` shows a member, and takes `--after`, `--part`, and `--most` with the meanings they have there (commands#{E514, E554}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D123 -->
- **R899** (assumed) `set show <set>` lists the members of the set, in order, and takes `--field`, `--without`, `--after`, `--part`, and `--most`, which choose the fields shown, the members left out (ask#R294), and the part of the list, as a question for members does. When the list has members that are not in the view in use (ask#R1286), the answer says so, also when it shows others, and does not show them. It offers the same command in the view that has the list and such a member. When there are several, it names 3 at most, and the offer has a placeholder for the view, and when there is none, it has `--all`. `set show --depth` says it of each set that it goes into, `thread read` of the thread, and `datum show` beside the number of members (datums#R1046). It records nothing, and needs a view in use, unless `--all` is given (commands#R1182) (commands#{E514, E554}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D221, D232} -->
- **R900** (assumed) `set show --without-field <field>` leaves out each member that a condition on a fact in that field leaves out (ask#R294), whatever the value of the fact, so a field `done` with the value false hides it too. The help of `set show` says so (commands#{E514, E553}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D123 -->
- **R901** (assumed) `set show <set> --depth <N>` also lists the members of each member, down to depth N, the members of the set itself being at depth 1, in the order of an outline: each member is followed at once by its own members, in their order. Each row has its depth and the set it is in. Each set is gone into once, at the least depth at which it is met, and at the first of its rows at that depth. Any other row of it, and any row of the set asked for, is shown and not gone into. So each datum that is not left out, and that some way of at most N steps reaches through no member that is left out, has a row. A member that is left out is not gone into. An N of 0, and `--depth` with `--after`, `--part`, or `--most`, are not understood (commands#{E514, E516}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D123 -->
- **R902** (assumed) `set add <set> <datum>` captures, as said by the author, a membership that lists the datum after the members that the set has, in no scope. With no datum, and `--name` or `--alias`, the same capture makes the datum, as `datum add` does (datums#{R885, R886}). With a datum and either of the two, or with none of the three, it is not understood, and sends nothing. It needs a view in use (commands#{E514, E516}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D123 -->
- **R903** (assumed) `set add` with a datum that is a member of the set already, in no scope, is refused, and nothing is kept. This is so also when the membership is not seen in the view in use (store#R12). The refusal then says which of the two is not in the view, and offers `view change` with `--include` and the datum, or the set when that is not in it, by which the membership is seen. This also holds for a membership captured after the command was typed, so of two such commands at once with one view in use, at most one is kept (commands#E856).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D222, D230} -->
- **R904** (assumed) `set move <datum> --from <set> --to <set>` captures, as said by the author, a membership that lists the datum after the members of the second set, and that replaces each membership that makes it a member of the first in no scope, in one capture, so that all are kept or none. What else such a membership listed, or listed it in, is listed there again by the same capture, with the position, start, and end that the membership states, so as said by the author, and after any other member with the same position or, like it, with none (ask#R247). The datum is then, in no scope, a member of the second and no member of the first. It needs a view in use (commands#E514).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D221, D222} -->
- **R905** (assumed) `set move` is refused, and nothing is kept, when the datum is no member of the first set in no scope, or is a member of the second there already, for which R903 says what is told when that is not seen. This also holds when another command changed that after it was typed, so of two moves of one datum out of one set at once, with one view in use, at most one is kept (commands#E856).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D222, D230} -->

## Open questions

- Q202: (kept open by the Council's choice, 2026-12-27) What does `thread post` take (commands#{R574, R881})? Somebody types `dna thread post standup "Build is red" --by Ada`, and nothing has the name `standup`. No statement gives the form of the command, or says whether it can start a thread. Today it takes the thread and then the text, and is refused. It is settled in step 6 of the new views, where these commands are replaced or rewritten ([dna#179](https://github.com/cyberuni/dna/pull/179#issuecomment-8140973613)).
- Q203: (kept open by the Council's choice, 2026-12-27) How are a condition after `--without` and the point of `change list` typed (R899, commands#R574)? Somebody types `dna set show todo --without done`, or `dna change list --after <point>`, and no statement says whether that is the form. Today `--without` takes a role, or a condition as JSON, and the point goes after `--after`. It is settled in step 6 of the new views, where these commands are replaced or rewritten ([dna#179](https://github.com/cyberuni/dna/pull/179#issuecomment-8140973613)).
