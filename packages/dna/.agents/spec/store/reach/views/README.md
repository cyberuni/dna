---
metadata:
  ail: "0.1"
  ail.imports.store: ../../README.md
  ail.imports.axi: https://clibuilder.github.io/clibuilder/getting-started/axi/
  ail.imports.cli-issue: https://github.com/cyberuni/dna/issues/32
  ail.imports.ask: ../../ask/README.md
  ail.imports.capture: ../../capture/README.md
  ail.imports.forget: ../../forget/README.md
  ail.imports.decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
  ail.imports.commands: ../commands/README.md
  ail.imports.datums: ../datums/README.md
---

# Views

(assumed) Whoever types commands decides what is in a view, and sees it.
  <!-- ail -->

The terms, actors, and non-goals of the parent design spec, [DNA store](../../README.md), hold here. This is a part of [Reach](../README.md). Its use cases are commands#UC19 and commands#UC40, and the edges that it names are in the decision graph of [Commands](../commands/README.md).

## Criteria

### commands#UC19

- **R895** (assumed) `view change <view> --include <datum> --exclude <datum> --by <person>` changes what the view that its argument names includes and takes out (store#R30). Each option can be given any number of times, in any order, and at least one of the first two is needed. `DNA_VIEW` does not stand in for the argument, and every text is read as commands#R880 and commands#R882 read it, first in the view that the argument names. `--include` and `--exclude` take a view too, by its name (commands#R1240). None of these options makes a new datum: R1316 says what a text after `--include` or `--exclude` that leads to nothing does. What is given twice is taken once. A text that leads to several is refused as commands#R988 says, and offers the same command with the identity of each. A text that store#R25 does not allow as a name, such as an empty one, is refused, and a word of the starting vocabulary as store#R27 says. The answer tells what is `included`, what is `excluded`, and what the view `includes` now, each with its `kind` (R1180), and with an exclusion a `note` says that it is no longer in the view, with what came only through it, and that it stays in the store. What is recorded about it later does not bring it back (R1312) (commands#{E514, E515}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D162, D221, D226, D227, D261, D269} -->
- **R896** (assumed) `view change` is refused, and nothing of the whole command is made, for each reason of store#R32 and store#R1199, also when one is named by an alias (commands#E856).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D162, D221} -->
- **R1316** (assumed) A text that `view add --include`, `view change --include`, or `view change --exclude` gives, and that leads to nothing (commands#{R880, R1002}), never makes a datum. The command is refused, and nothing of it is recorded, so `view add` makes no view either. The refusal names each such text, once and in the order typed: `"Tomm" does not exist` for one, and `"Tomm" and "Benn" do not exist` for several. It offers, each only where commands#R583 lets it: first the same command without these texts, then, for `view change`, `datum add` of each text after `--include`, by the same author and in the view that is changed, because what is recorded there is in it, and last the search of commands#R944 for each text, with `--all`, because who is meant can be in any view or in none. Of the last two it offers 5 each at most. The name of a removed view is none of these texts: commands#R1242 says what is told and offered for it. When the command is refused for another reason too, either may be told first, and commands#R1318 says when the other is told with it (commands#E855).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D264, D269} -->
- **R1317** (assumed) The requests `new-view` and `change-view` take `only_tell`. With it nothing is recorded, and the request is refused when the same request without it would be refused on the unchanged store. Else the answer has `only_told`, and that of `change-view` has the view, what it would include (`included`), and what it would take out (`excluded`).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D271 -->
- **R897** (assumed) `view add` takes for `--by` and `--include` an identity, an alias, or a name. They are read as commands#R880 and commands#R882 read them, in the view in use (R1179) when there is one, and then in the whole store. `--include` takes a view too, by its name (commands#R1240). A text after `--by` that leads to nothing is the name of a new datum (store#R25), and one after `--include` is refused (R1316). An `--include` that is the text of `--by`, exactly or without regard to letter case when it leads to nothing itself, means the one that `--by` takes or makes. A text that leads to several is refused as commands#R988 says, and offers the same command with the identity of each. The answer in TOON and as text shows the one taken for `--by`, and each that the new view includes, by identity and by name. As JSON it gives identities only (commands#{E514, E855}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D123, D146, D162, D226, D269} -->
- **R989** (assumed) When `view add` or `init` makes a datum from the name that `--by` gives, the answer tells that it is new (commands#E514).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D145, D162, D269} -->
- **R1179** (assumed) `view add <name> --by <person>` makes a view that includes only what `--include` names, given any number of times, and else nothing. It sets no rule. Nothing is taken along from the view in use. When `--view` names a view, or else `DNA_VIEW` does, the new view becomes a part of that one: that view includes it. This is a second recording, in that view, and both are kept or none (store#R1274). When neither does, the new view is a part of none, also when the store has only one view. So this command needs no view in use. The new view is recorded in itself (R1257). A view that `--view` or `DNA_VIEW` names and that the store does not hold is refused, but `DNA_VIEW` with the very name of the new view counts as not set. The answer tells the view, the maker, what it `includes`, and, as `included_in`, the view that it is a part of, and offers what sets `DNA_VIEW` in a shell for the new view, and, when it is a part of one, the `view change` that takes it out there. When the name is that of a removed view, the refusal says so, and offers `datum remove` of the removal, which brings that view back. The name of a view that was erased goes with it, and is free again (commands#{E514, E515}).
  <!-- ail sdd.from: commands#UC19, cli-issue; sdd.decided-by: decisions#{D162, D221, D175, D222, D261} -->
- **R1180** (assumed) `view show <view>` shows one view, also a removed one, by name or by identity, as the request of store#R33 tells it: the view, who set it up and when, `included_in` (R1310), a table `includes` with what it includes, the `kind` of each, since when, and who said so, and `until`, when what says so has an end, a table `excludes` with what it takes out, in the same way, and a table `reads` with a row for each field that has a rule of its own, a table `edits` with a row for each field of which an edit has a meaning of its own, and a line `may_drop` with the fields whose replaced facts may be dropped. A part with nothing in it is left out. The `kind` is the first of these that fits: `view`; `list` (store#K86); `saying`, such as a fact (store#K63); and else `thing`. So a team is a `list` once it was made as one or somebody is on it, and whoever joins it later is in the view at once (store#R1197). It needs no view in use, and is not refused for a `DNA_VIEW` that the store does not hold. With `--history`, a table `before` has a row for each time that the view included or took out something and does so no longer, with which of the two, since when and by whom, and until when and by whom. Of a removed view it says what became of it, as `datum show` does (datums#R1173), and of one that was erased as a whole it has `marks` with `erased` and a note that it was erased for good. Of the view that always stays (capture#R1141) and of the view of erasures (store#R1277) it says that it is built in. Of the second one it tells no maker and no time, and offers nothing that changes it. It offers `--history` when that would show a row. For a view that is not removed it also offers `datum` in it and `view change`, for a removed one what commands#R1314 says, and for one that was erased as a whole `view list` (commands#E514).
  <!-- ail sdd.from: commands#UC19, cli-issue; sdd.decided-by: decisions#{D162, D221, D222, D229, D228, D261, D265, D268, D266} -->
- **R1310** (assumed) `datum show`, `list show`, `view show`, and `view list` name as `included_in` each view that includes the thing by its last word (store#K72) and that is not removed, in the order in which the views were set up. A view that has the thing only in some other way, such as by a note about it or through a list, is not named. This is so whatever view is in use, also when that view does not have the others in it. For `view list`, R1311 says how it is shown. The others name 30 at most, with `included_in_count` when there are more, and leave the line out when there is none (commands#E514).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D261 -->
- **R1311** (assumed) `view list` shows each view that is not removed, by its identity and its name. In TOON the views are in the order in which they were set up, each with `included_in` (R1310). In text they are a tree: the views that no view includes, in that order, each followed by the views that it includes, in that order too, whose names are set two spaces further in. A view that several include has a row under each of them, and what it includes follows only the first of its rows. When views are left over, because some include each other, the first of these that was set up comes next, as if no view included it. So what was in a view that is removed now is at the top, until that view is brought back. `built_in` marks the view that always stays (capture#R1141), and the view of erasures (store#R1277), which comes last and is not counted. It is not shown in a store without a view. As JSON, `view list` also has what each view includes (commands#E514).
  <!-- ail sdd.from: commands#{UC19, UC40}; sdd.decided-by: decisions#{D261, D265} -->
- **R1312** (assumed) When the view in use takes a thing out by its last word (store#K72), `datum show` and `list show` of that thing say so, as `excluded_by`, who said it, and `excluded_at`, when. A command that records something about the thing says in a `note` that it is not in the view all the same (store#R1198). Each of them offers the `view change` that includes it again (commands#E514).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D262 -->
- **R1181** (assumed) `view remove <view>` removes a view, as `datum remove` does (datums#R1170). The name of the view is read exactly as it is typed, so `view remove Crew` never removes a view called `crew`. It is recorded in the view that it removes, unless `--view` names the view to record it in (store#R1200), so it needs no view in use. The same holds for `datum remove` of a view, or of a removal of one, that is named by its identity. In all of these, a name or an alias, such as that of the author, is looked for in that view first (commands#{R880, R882}). `DNA_VIEW` does only one thing for them: without `--view`, the view that it names is not removed (capture#R1137). The refusal says so, and offers the same command with `--view` and that view. A `DNA_VIEW` that names a removed view, or one that the store does not hold, changes nothing (commands#R883). A `--view` that does so is refused (R1185). The view that always stays is not removed either (capture#R1141). The refusal says so, and offers only `view list`. The answer has `removed` and `removal`, and offers `datum remove` of the removal, which brings the view back, and `view list`. The first of these names no view, because it is recorded in the view that it brings back. The name of the view stays taken, and its records stay (ask#R1147) (commands#{E514, E855}).
  <!-- ail sdd.from: commands#UC19, cli-issue, capture#R1130; sdd.decided-by: decisions#{D162, D222, D229, D230, D263} -->
- **R1243** (assumed) With a view in use, or with `--all`, `datum show` of a view shows it as any datum, and in TOON and text offers `view show` of it, by its name, or by its identity when it was removed (commands#E514).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D170 -->
- **R1244** (assumed) `datum remove` of the view that always stays (capture#R1141), and `datum erase` of it, as a whole or its content, are refused, also with `--yes`, and nothing is recorded or erased (forget#R1166). The facts in its fields can still be erased, with `datum erase --field` (forget#R1163). The view can be named by its identity or by its name. A name that also leads to another datum is read as datums#R1285 says (commands#E856).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D170, D230} -->

### commands#UC40

- **R1177** (assumed) `init --by <person>` makes the first view of a store, which is called `general`, and the person who makes it, as a new datum. The view includes nothing by it, and the person is in it because it was recorded there. The answer tells the file of the store, the view, and the person, and offers first what sets `DNA_VIEW` in a shell for that view, because no view is used unless it is named (store#R1214), then what sets `DNA_BY`, and `datum add` with an example. A store that is there already keeps the name that its first view has. When the name `general` is still taken by a view that was removed, and no other view is there, which only an earlier DNA could leave so (capture#R1141), it is refused and offers `view add` with a placeholder for the name. In a store that has a view that was not removed it makes no view. It then gives the same answer for the view that `DNA_VIEW` names, when the store holds it and it is not removed, or else for the only one that is not removed. When there are several, it picks none: it names them as commands#R1183 does, and what it offers has a placeholder for the view. The person is found by a name or an alias in the view that it gives the answer for, if any, and then in the whole store (commands#R882). A text that leads to several is refused as commands#R988 says, and offers `init` with each identity, for up to 5. When it leads to nobody, `init` is refused, and offers `datum add` of that name in that view, or with a placeholder for the view, and with one for the author. Each command that it offers does what it says as it is printed, as said by the same person: it names them by the text that was typed only when that leads to them alone, and else by their identity, and it names the view when `DNA_VIEW` does not. Without `--by` and `DNA_BY`, or when the text is empty or holds only white space, it is not understood, and it says that it needs a name, with an example. It does not take one from the computer. It writes nothing outside of the store, so it does not remember who acts (commands#{E514, E515, E516}).
  <!-- ail sdd.from: commands#UC40, cli-issue; sdd.decided-by: decisions#{D162, D221, D176, D226, D232, D265} -->
- **R1185** (assumed) A command that names a removed view by its name is refused by the cause `removed-view`, but for `view show`, which shows it (R1180). One that names it by its identity as the view in use is refused so when it records something. So is `view remove` of a view that was removed already. Nothing is recorded then. Any other command that only shows something is done (ask#R1147). The refusal says that the view was removed, or, when it was erased as a whole, that it was erased for good. For each removal that keeps it away, up to 5, it offers the `datum remove` that brings the view back (R1181). It names no view, and the author there is who acts, when `--by` or `DNA_BY` tells one, and else a placeholder. For a view that was erased it offers none, because nothing brings it back. It then offers `view show` of the removed view and `view list`. JSON has the same (commands#{E514, E515}).
  <!-- ail sdd.from: commands#UC40, axi; sdd.decided-by: decisions#{D162, D222, D229} -->
- **R1257** (assumed) R1200 of the store says where a command of the command line, a call of a tool for agents, and the GUI record. A command names the view that `--view` gives. As an exception, `view add --view` only says what the new view becomes a part of (R1179), and does not name a view for the recording of the new one. `DNA_VIEW` is the view that is fixed for its way into DNA. R1181 says it of a command that removes a view or brings one back. `request` sends what it is given, and nothing is fixed for it. In a store that has no view, any other command whose recording would come to line 8 of R1200 is refused, and offers `init` (commands#R1184). A command that would record in the view that `--view` or `DNA_VIEW` gives is refused as R1185 says when that view is removed. The name that `view add` gives to a new author is recorded in the new view, by a capture of its own. All that one `view add` records is kept, or none of it. For a tool for agents, the view that the agent was started with is the fixed one. It is left out in a store that has no view, and for a new view of that very name, so an agent can set up the view that it was started with. An agent that was started with a name keeps to one view: the one to which the name leads when the agent starts, or else at the first call that uses the name and finds a view. From then on, each call that uses the name first looks which view has it. When no view has it, the call is refused as `not-a-view`. When another view has it, the call is refused as `another-view`. Both tell the identity of the view that the agent keeps to. When that view still has it, but was removed, the call is refused as `removed-view`, and the refusal says to name another view in the call. Nothing is recorded then. A call that names a view itself goes on. The GUI names the view that it shows (commands#E514).
  <!-- ail sdd.from: commands#UC40; sdd.decided-by: decisions#{D180, D175, D229, D176} -->
- **R1258** (assumed) `datum show` of a recording tells its view in the table `connects`, in the role `recorded_in`. `datum show` of a view does not list the recordings that name it in that role (datums#R1046). What was recorded there and is about the view is listed as ever (commands#E514).
  <!-- ail sdd.from: commands#UC40; sdd.decided-by: decisions#{D180, D227} -->

## Examples

Each block is a store that `dna init --by Ada` made, after the lines above it. Identities, times, and most next steps are left out or cut short.

A first store, a view at the top, and one that is a part of it (R1177, R1179):

```
$ dna init --by Ada
view: general (x/1)
by: Ada (x/3)
help[3]:
  export DNA_VIEW=general
  export DNA_BY=Ada
  dna datum add 'Buy milk' --by Ada --view general

$ dna view add mission --by Ada
view: mission (x/7)
by: Ada (x/3)
includes: "it includes nothing yet, and has what is recorded in it"

$ dna view add crew --view mission --by Ada
view: crew (x/10)
by: Ada (x/3)
includes: "it includes nothing yet, and has what is recorded in it"
included_in: mission (x/7)
help[4]:
  export DNA_VIEW=crew
  dna view change mission --exclude x/10 --by Ada
```

The views, for an agent and for a person (R1311):

```
$ dna view list
views[4]{id,name,included_in,built_in}:
  x/1,general,"",true
  x/7,mission,"",""
  x/10,crew,mission,""
  "dna_log:erasures","dna_log:erasures","",true

$ dna view list --format text
views:
  name              id                built_in
  general           x/1               true
  mission           x/7
    crew            x/10
  dna_log:erasures  dna_log:erasures  true
```

A view that is included by its name, and a person who is taken out (R895, R1180, R1310). Tom was added to `general` before:

```
$ dna view change general --include mission --by Ada
view: general (x/1)
included[1]{datum,kind}:
  mission (x/7),view
includes[1]{datum,kind}:
  mission (x/7),view

$ dna view change mission --exclude Tom --by Ada
error: "\"Tom\" does not exist in mission"

$ dna view change mission --include Tom --by Ada
$ dna view change mission --exclude Tom --by Ada
view: mission (x/7)
excluded[1]{datum,kind}:
  Tom (x/20),thing
includes[1]{datum,kind}:
  crew (x/10),view
note: "what is excluded is no longer in the view, with what came only through it. It stays in the store"

$ dna view show mission
view: mission (x/7)
by: Ada (x/3)
recorded_at: "2026-12-28T10:00:00Z"
included_in: general (x/1)
includes[1]{datum,kind,since,by}:
  crew (x/10),view,"2026-12-28T10:01:00Z",Ada (x/3)
excludes[1]{datum,kind,since,by}:
  Tom (x/20),thing,"2026-12-28T10:03:00Z",Ada (x/3)
```

A name that nobody has (R1316). Nothing is recorded, and Ben is not included either:

```
$ dna view change mission --include Tomm --include Ben --by Ada
error: "\"Tomm\" does not exist"
cause: not-named
help[3]:
  dna view change mission --include Ben --by Ada
  dna datum add Tomm --by Ada --view mission
  dna datum search Tomm --all
```

What is recorded about Tom does not bring Tom back (R1312):

```
$ dna fact add Tom job=nurse --by Ada --view mission
fact: x/33
note: "Tom is not in mission, because Ada took Tom out. This does not bring Tom back"
help[1]:
  dna view change mission --include x/20 --by Ada

$ dna datum show Tom --view mission
datum: x/20
name: Tom
excluded_by: Ada (x/3)
excluded_at: "2026-12-28T10:03:00Z"
help[1]:
  dna view change mission --include x/20 --by <your-identity>
```

A view that is removed, and one that cannot be (R1181, commands#R1314). `crew` is at the top once `mission` is gone:

```
$ dna view remove mission --by Ada
removed: mission (x/7)
removal: x/40

$ dna view list
views[3]{id,name,included_in,built_in}:
  x/1,general,"",true
  x/10,crew,"",""
  "dna_log:erasures","dna_log:erasures","",true

$ dna view show general
includes[1]{datum,kind,since,by}:
  mission (removed) (x/7),view,"2026-12-28T10:02:00Z",Ada (x/3)
help[4]:
  dna datum --view general
  dna view change general --include <datum> --by <your-identity>
  dna datum remove x/40 --by <your-identity>
  dna datum --view x/7

$ dna view remove general --by Ada
error: general (x/1) is a built-in view and cannot be removed
```
