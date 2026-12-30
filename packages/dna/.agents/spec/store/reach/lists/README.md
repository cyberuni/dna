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
  ail.imports.capture: ../../capture/README.md
---

# Lists

(assumed) Whoever types commands makes a list, puts things on it, reads it in order, and changes that order.
  <!-- ail -->

The terms, actors, and non-goals of the parent design spec, [DNA store](../../README.md), hold here. This is a part of [Reach](../README.md). Its use cases are commands#UC19 and commands#UC40, and the edges that it names are in the decision graph of [Commands](../commands/README.md).

## Criteria

### commands#UC19

- **R1361** (assumed) `list` alone shows the lists that are seen in the view in use (ask#R1360), in a table `lists` with `list`, its identity, `name`, `items`, which is how many things are on it, or `more than 1000`, and `by`, who recorded it. Lists that were merged are one row. It records nothing. It offers `list show` of the first, and `list add`. With no list it says so in words. It needs a view in use, unless `--all` is given (commands#R1182) (commands#{E514, E552, E554}).
  <!-- ail sdd.from: commands#{UC19, UC40}; sdd.decided-by: decisions#D292 -->
- **R1362** (assumed) `list add <name>` makes a list on which nothing is, as said by the author, in one capture: a thing with that name and each `--alias`, as `datum add` makes one (datums#{R885, R886, R999, R1004, R1045}), but that the note about an `=` names `fact add`, and what says that it is a list (store#K86). When the name leads to a list in the view in use already, it is refused, and nothing is kept. The refusal names that list, and offers `list show` of it and `list change` with `--add`. The name can lead to something else first, such as when it is an alias of another thing (commands#R1002). What is offered then names the list by its identity, so that it always means the list that the refusal tells of. A second text after the name is not understood: whoever types `list add groceries Milk` is offered `list change groceries --add Milk`, which names the list in the same way, or, when the text leads to no list and no list has that name, `list add groceries` and `list add 'groceries Milk'` (commands#{E514, E516, E856}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D292 -->
- **R899** (assumed) `list show <list>` shows what is on the list, in order, in a table `items` (commands#R578). It takes `--field <field>`, which adds a column for the field and can be given several times, `--without` (R900), and `--after <item>`, which begins after the place of that item (ask#R298), and is paged as commands#R581 says. Lists that were merged are one list, and things that were merged are one item with one row, at the first of its places (ask#R1393). When more rows are there than are shown, `items_count` says how many there are in all, of what the view shows. With `--without` there is no `items_count`. It has `included_in` (views#R1310), and what views#R1312 says when the view takes the list out, as lines of the list. When the list has items that are not in the view in use (ask#R1286), the answer says so, also when it shows others, and does not show them. It offers the same command in the view that has the list and such an item. When there are several, it names 3 at most, and the offer has a placeholder for the view, and when there is none, it has `--all`. `list show --depth` says it of each list that it goes into, and `datum show` beside the number of members (datums#R1046). A thing that is no list (store#K86) is refused with `"Milk" is no list`, and `datum show` of it is offered. It records nothing, and needs a view in use, unless `--all` is given (commands#R1182) (commands#{E514, E554, E855}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D221, D232, D261, D262, D266, D292} -->
- **R900** (assumed) `list show --without <field>` leaves out each member that has a fact in that field, whatever its value, so a field `done` with the value false hides it too, and the help says so. `--without <field>=<value>` leaves out only those that have that value there, which is parted and read as `fact add` does it (facts#{R1010, R1011, R1041}, commands#R525). It can be given several times, and one that fits is enough (ask#R294). A role, and a condition as JSON, are taken only in a request, such as through `request` (commands#{E514, E516, E553}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D266} -->
- **R1313** (assumed) `list show <list> --history` also has a table `before`, with a row for each time that a datum was on the list, in the scopes asked about, and is so no longer: `datum`, since when and by whom, and until when and by whom, as `view show --history` has it (views#R1180), the one that ended last first. It ends when its place there is taken back, changed, or over, or when the datum itself is removed or erased, whichever is first. What was undone, such as a removal that was itself removed, ends nothing, and neither does a new place on the same list, or a place that is left on a list that it is merged with. Things that are merged are removed only when each of them is (store#K60). A place ends no earlier than it began, so what was removed before it was put on the list, and is so still, has no row. A datum that was erased has no name in its row. A row for what is not seen in the view in use is not shown, but counted: `before_outside` says how many there are, and the same command is offered with `--all`. Only when there is neither a row nor such a number does the answer say that nothing else was on the list. TOON and text show 30 at most, with `before_count` when there are more, and offer `--limit all`. With `--only` a row stays when one of these people put the datum there. `--history` is not understood with `--at` or `--recorded-by` (facts#R1030), nor with `--after`, `--cursor`, `--reverse`, or `--depth` (commands#{E514, E516, E555}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D266 -->
- **R901** (assumed) `list show <list> --depth <N>` also lists what is on each item, down to depth N, the items of the list itself being at depth 1, in the order of an outline: each item is followed at once by its own items, in their order. Each row has its depth and the list it is on. Each list is gone into once, at the least depth at which it is met, and at the first of its rows at that depth. Any other row of it, and any row of the list asked for, is shown and not gone into. So each datum that is not left out, and that some way of at most N steps reaches through no item that is left out, has a row. An item that is left out is not gone into. An N of 0, and `--depth` with `--after`, `--cursor`, or `--reverse`, are not understood (commands#{E514, E516}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D123 -->
- **R902** (assumed) `list change <list>` puts on the list what each `--add <item>` names, and takes off what each `--remove <item>` names, as said by the author, in no scope and in one capture, so that all is kept or none. Each can be given several times, and one of them is needed. What is put on comes after what is there, in the order typed, and no position is recorded, unless the command says where (R1365). Things that were merged are one item, whichever of them is named, so all of them are taken off together, and one is not put on beside another. Lists that were merged are one list too: `--remove` takes an item off all of them, and `--add` puts it on the one that stands for all (store#K89), so it comes after what is on that one and before what is on the others. An item that is named twice to be added is added once, and one that is named for both is not understood. A thing that is no list yet becomes one by this, and the capture says so (store#K86), so an item can have items of its own. A list that the capture takes the last item off, or away from, stays a list, and where nothing says that it is one, the capture says so too. When the list does not exist, `list add` of it is offered. The answer has the line `list`, a table `added` with `item` and `name`, and `new` where the item was made (R1363), a table `removed` with `item` and `name`, and what R1364 says, and offers `list show`. It needs a view in use (commands#{E514, E516}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D292} -->
- **R1363** (assumed) An `--add` whose text leads to nothing makes a thing of that name, as `datum add` does, in the same capture, and the answer marks it as `new`. When the name holds an `=`, a `note` says that it was taken as a name, and that `fact add` says something of a thing. This takes the place of commands#R881 for `--add`. A text in the form of an identity that the store does not hold is still refused, and so are a name that nobody can give (store#R1279) and the name of a removed view (commands#R1242), and one that leads to several (R1367). One that leads to a thing which is only in another view puts that thing on the list, and the answer says so as commands#R880 has it (commands#{E514, E855}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D292 -->
- **R903** (assumed) `list change --add` of something that is on the list already, in no scope, is refused, and nothing of the command is kept. The refusal names each such item with the facts that hold about it, 5 at most, but for its name, so whoever adds Milk again sees that it is done. It offers the command without these items when something is left to do, and `list show`. When only one item was typed, with a place (R1365), it offers `list move <item> --in <list>` with that place. This is so also when the membership is not seen in the view in use (store#R12). The refusal then says which of the two is not in the view, and offers `view change` with `--include` and the item, or the list when that is not in it, by which the membership is seen. This also holds for a membership captured after the command was typed, so of two such commands at once with one view in use, at most one is kept (commands#E856).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D222, D230, D292} -->
- **R1364** (assumed) `list change --remove` ends each membership that makes the item a member in no scope. One that lists nothing else is removed (capture#R1130), and one that lists others too is replaced, as R904 has it. So with `--at` an earlier date, `list show` still shows an item whose membership was removed, and not one whose membership was replaced, since what replaces it says what was right all the time (store#K24). The item stays, with all that is said of it. When every one was removed, the answer has the identity of the removal as `removal`, and offers `datum remove` of it, which puts what was taken off back at its old place (capture#R1132). When the same command gave other items a number (R1365), what was taken off can come back at another place among those, and then the answer says so in a `note` (commands#E514).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D292 -->
- **R1365** (assumed) One of `--first`, `--last`, `--before <item>`, and `--after <item>`, on `list change --add` and on `list move`, says where on the list the items go, in the order typed. `list move <item> --in <list>` with one of them changes only the place on that list. On merged lists an item is placed among the items of one list: with `--add` of the one that stands for all, and with `list move --in` of the one where it has its place (ask#R1393). So a place beside an item that has its own on another of these lists is refused, and so is `--first` when one of them has items before the place, and `--last` when one has items after it, as the view shows them. The refusal says in one sentence that the place is on another of the merged lists, and offers `list show`. Wherever `--first` or `--last` is offered below, it is left out where it would be refused so, and the help is offered. Two of them together, one with nothing to place, one beside an item that the same command places or takes off, and `--in` with none are not understood. Only here a position (ask#R246) is recorded: a number by which the item comes where it was asked to be. Where items that the view shows, up to the one that is named, have no position, the same capture gives each of them one, in the order in which they are, so that nothing else changes its place. There is one exception: when one membership lists several items, which only a program can record, one of them that gets a number leaves the others in that membership, and these stay without one, behind it. When no number is left between two, those after them get new ones in the same way. An item that the view does not show gets none, because that would bring it into the view, and so it can come later on the list where it is seen. But `--first` also goes before what the same command brings into the view, because it is listed again (R904), at each place that this has on the list. A place beside such an item is refused as one beside an item that is not on the list (R905), and `--first` and `--last` are offered. This holds on a removed list too, although `list show` of one shows all that the view had once (ask#R1142). The refusal tells nothing of the item but the text that was typed. `--last` needs no number, because what has none comes after all others (ask#R247). DNA reads the order and records in one step, so of two who place something at once, the second one places it in the order that the first one left. A command that would have to give more than 1,000 items a number is refused, says so, and offers itself with `--first` and with `--last`, which give none to the others (commands#{E514, E515, E516}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D292 -->
- **R904** (assumed) `list move <item> --from <list> --to <list>` captures, as said by the author, a membership that puts the item on the second list, after what is there or where R1365 says, and that replaces each membership that makes it a member of the first in no scope, in one capture, so that all are kept or none. Of merged lists, it leaves all that are one with the first, and comes on the one that stands for all of the second. What else such a membership listed, or listed it in, is listed there again by the same capture, with the position, start, end, and everything else that the membership states, so as said by the author, and after any other member with the same position or, like it, with none (ask#R247). The item is then, in no scope, on the second and not on the first. What is listed again is recorded in the view in use, so an item or a list that only another view had is in this one from then on (store#K64). The answer names those as `now_in_view`. This holds for every command that lists something again (R1364, R1365). Without `--from`, or without `--to`, the command is not understood, and is offered with each list that the item is on, 5 at most, for a `--from` that is missing. It needs a view in use (commands#{E514, E516}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D221, D222, D292} -->
- **R905** (assumed) `list move`, and `list change --remove`, are refused, and nothing is kept, when the item is not on the list that it is to leave, in no scope, and so is a place beside an item that is not on the list. `list move` is refused too when the item is on the second list already, for which R903 says what is told. This also holds when another command changed that after it was typed, so of two moves of one item from one list at once, with one view in use, at most one is kept (commands#E856).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D222, D230, D292} -->
- **R1366** (assumed) `list remove <list>` removes the list as `datum remove` does, with the same answer (datums#{R1170, R1171}). What was on it stays, with all that is said of it. A thing that is no list is refused as R899 has it, and offers `datum remove`. A second text is not understood, and offers `list change <list> --remove <text>` (commands#{E514, E516, E855}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D292 -->
- **R1367** (assumed) When a text that stands for a list leads to several datums, and one alone of them is a list, it is that one. When a text stands for an item that has to be on a list, as after `--remove`, `--before`, and `--after`, and in `list move`, and leads to several of which one alone is on that list, it is that one. So it is after `--add`, which is then refused (R903), and that refusal also names the identities of the others, 5 at most, for whoever meant one of these. In every other case commands#R988 holds. So the `Eggs` of `groceries` are taken off also when another Eggs is in the view (commands#{E514, E855}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D292 -->
- **R1368** (assumed) A program does what `list add`, `list change`, and `list move` do with one request, `change-list`, with the same refusals and the same promise that all is kept or none. It names lists and items by identity, and gives the names of what is new apart. The request can ask only to be told (commands#E514).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D292 -->

## Examples

A new list, by Ada in `general` (R1361, R1362, R902, R1363, R903):

```
$ dna list add groceries
list: x/7
name: groceries
point: x/10
recorded_at: "2026-12-28T10:00:00Z"
help[1]:
  dna list change groceries --add <item> --by <your-identity> --view general

$ dna list change groceries --add Milk --add Bread
list: groceries (x/7)
added[2]{item,name,new}:
  x/11,Milk,true
  x/14,Bread,true
point: x/17
recorded_at: "2026-12-28T10:01:00Z"
help[1]:
  dna list show groceries --view general

$ dna list
lists[1]{list,name,items,by}:
  x/7,groceries,2,Ada (x/3)
help[2]:
  dna list show groceries --view general
  dna list add <name> --by <your-identity> --view general

$ dna list change groceries --add Milk
error: Milk is on groceries already
cause: already-there
facts[1]{item,field,value}:
  Milk (x/11),state,done
help[1]:
  dna list show groceries --view general

$ dna list add groceries Eggs
error: "`list add` makes one list, and takes one name"
cause: not-understood
help[1]:
  dna list change groceries --add Eggs --view general
```

Placing by hand. Bread and Milk get no number, because `--first` needs none for the others (R1365):

```
$ dna list change groceries --add Eggs --first
$ dna list move Milk --in groceries --last
$ dna list show groceries --field state
items[3]{item,name,state,by}:
  x/18,Eggs,null,Ada (x/3)
  x/14,Bread,null,Ada (x/3)
  x/11,Milk,done,Ada (x/3)
```

Two lists that are one (ask#R1393, datums#R1400, R902). `groceries` has Milk and Bread, and `shopping` has Eggs and Milk:

```
$ dna datum merge shopping --into groceries
merge: x/40
stands_for_all: groceries (x/7)
merged: shopping (x/30)
items: 3
reads_otherwise[1]{field,merged,into,now}:
  "dna:name",shopping,groceries,groceries
point: x/41
recorded_at: "2026-12-29T10:00:00Z"
help[2]:
  dna datum remove x/40 --by Ada --view general
  dna list show groceries --view general

$ dna list change shopping --remove Milk --add Tea
$ dna list show groceries
items[3]{item,name,by}:
  x/14,Bread,Ada (x/3)
  x/42,Tea,Ada (x/3)
  x/33,Eggs,Ben (x/5)
```

Taking off, and what was on it (R1364, R900, R1313):

```
$ dna list change groceries --remove Eggs
list: groceries (x/7)
removed[1]{item,name}:
  x/18,Eggs
removal: x/26
point: x/27
recorded_at: "2026-12-28T11:00:00Z"
help[2]:
  dna datum remove x/26 --by Ada --view general
  dna list show groceries --view general

$ dna list show groceries --without state=done
items[1]{item,name,by}:
  x/14,Bread,Ada (x/3)

$ dna list show groceries --history
items[2]{item,name,by}:
  x/14,Bread,Ada (x/3)
  x/11,Milk,Ada (x/3)
before[1]{datum,since,by,until,ended_by}:
  Eggs (x/18),"2026-12-28T10:05:00Z",Ada (x/3),"2026-12-28T11:00:00Z",Ada (x/3)
```
