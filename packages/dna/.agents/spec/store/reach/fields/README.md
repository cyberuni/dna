---
metadata:
  ail: "0.1"
  ail.imports.store: ../../README.md
  ail.imports.ask: ../../ask/README.md
  ail.imports.teach: ../../teach/README.md
  ail.imports.decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
  ail.imports.reach: ../README.md
  ail.imports.commands: ../commands/README.md
  ail.imports.datums: ../datums/README.md
  ail.imports.facts: ../facts/README.md
---

# Fields

(assumed) Whoever types commands sees which fields there are, and says what one is for.
  <!-- ail -->

The terms, actors, and non-goals of the parent design spec, [DNA store](../../README.md), hold here. This is a part of [Reach](../README.md). Its use cases are commands#UC19 and commands#UC40, and the edges that it names are in the decision graph of [Commands](../commands/README.md).

## Criteria

### commands#UC19

- **R1334** (assumed) `field list` shows the fields that are in the view in use, as ask#R1331 gives them. In TOON and text it has a table `fields` with `name`, `description`, `used`, and `field`, which is the identity, and a table `built_in` with the same columns for DNA's own. `built_in` is always whole, whatever `--limit` says. TOON and text show 30 of `fields`, and JSON has all of them, or as many as `--limit` says (commands#R581), with 1,000 at most in either. When there are more than are given, it has `fields_count` and `more`, and offers `--limit all` where that would give more. When DNA did not look at all facts of a field, `used` says `more than 100` when it found more, and else `at least` and the number. When nobody made a field there, it says so in words, and offers `field add`. When other fields are not in the view, `not_in_view` says how many, and `field list --all` is offered, because a command finds these too (commands#R880). It needs a view in use, unless `--all` is given (commands#R1182), and records nothing (commands#{E514, E554, E555}).
  <!-- ail sdd.from: commands#{UC19, UC40}, ask#UC53; sdd.decided-by: decisions#{D275, D294} -->
- **R1335** (assumed) `field show <field>` shows one field, as ask#R1333 gives it: the lines `field`, `name`, `description`, `aliases`, `by`, `recorded_at`, `reads`, which is the rule, with `rule_set` when the view sets it, and `used` as `field list` says it (R1334), and a table `newest` with `thing`, `value` or `links_to` (facts#R1044), `by`, and `fact`. When answers call it by another name (ask#R1333), a line `called` after `name` has that one. For a word of DNA it has `built_in`, and neither who recorded it nor when. It offers a search for the first value of `newest`, `field change` unless the field is built in, and, when it is not in the view, the same command with `--all`. It takes `--view` and `--all` as `field list` does (commands#{E514, E855}).
  <!-- ail sdd.from: commands#UC19, ask#UC53; sdd.decided-by: decisions#D275 -->
- **R1336** (assumed) `field add <name> --description <text>` makes a field before anything is said in it, as said by the author, in one capture: the field, its alias `field:<name>`, and the description, when one is given, as a fact about it in `dna:description`. The name is refused as `fact add` refuses that of a new field (facts#R1031, store#R1279), and `field add due_date` is offered for `due date`, and what facts#R1281 says of a name such as `text` is said here too. When the text leads to a field already (commands#R1282), or to several, the command is refused, and nothing is recorded. The refusal names each, 5 at most, with its identity, its description, and a view that has it. It offers `field show` of each and `field change` of each with the description that was typed, by the identity when there are several, and, when none of them is in the view in use, the same command with `--another`. That one makes a second field of the same name on purpose. It is refused too when a field of that name is in the view in use, also when that came about after the command was typed. The text then leads to the new field in a view that has only that one, and to several where both are (commands#R988). When others recorded meanwhile what stands in its way, the command looks again, 3 times in all. Then it records nothing, says that others were faster, and offers itself. It needs a view in use (commands#{E514, E515, E856}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#{D275, D278} -->
- **R1337** (assumed) `field change <field>` with `--name`, `--description`, or both changes what the field is called and what it is for, as said by the author, all or nothing. It stays the same field, so each fact in it stays in it. Each of the two is given as `fact change` gives a value (facts#R890), in `dna:name` and in `dna:description`, or as `fact add` does when nothing holds there yet, and is refused as these are. With `--name`, the field also gets the alias `field:<name>`, unless the name leads to it already, as one that it had before does, or the same in another letter case. A name that leads to another field, or that does not fit, is refused as `field add` refuses it, without the offer of `--another`. The older name goes on leading to the field, so whoever types it, or a program that sends it, makes no second one. When the older name differs from the new one by more than its letter case, the answer says so, and offers the `alias remove` that frees it, whatever letter case the alias has. That is never the alias by which the new name leads to the field. When others recorded meanwhile what stands in its way, the command looks again, 3 times in all. Then it records nothing, says that others were faster, and offers itself. For a word of DNA the command is refused, because DNA names and describes it. It needs a view in use (commands#{E514, E515, E855, E856}).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D278 -->
- **R1338** (assumed) Whoever is about to make a field is led to those that are there. When `fact add` or `datum add` makes one, and the view in use has another that is not built in, the answer offers `field list`, and says nothing of a description. The help of `fact add`, `datum add`, and `field add`, and what an agent is told on connecting (reach#R530), say to look at the fields before making a new one, with the command or the tool for it, and to say what a new one is for (commands#E514).
  <!-- ail sdd.from: commands#UC19; sdd.decided-by: decisions#D279 -->

## Examples

Ada said `job=nurse` of Tom and `job=cook` of Ben in `mission`. `due` is only used in `general` (R1334, R1335). Most next steps are left out.

```
$ dna field change job --description "What someone does for a living" --by Ada --view mission
field: job (x/20)
description: What someone does for a living

$ dna field add works_on --description "The work that someone does now" --by Ada --view mission
field: works_on (x/50)
description: The work that someone does now

$ dna field list --view mission
fields[2]{name,description,used,field}:
  job,What someone does for a living,2,x/20
  works_on,The work that someone does now,0,x/50
built_in[3]{name,description,used,field}:
  "dna:by","Who recorded it. DNA fills it in",null,"dna:by"
  "dna:description",What something is or is for,2,"dna:description"
  "dna:name",What a thing is called,2,"dna:name"
not_in_view: 1 field
help[2]:
  dna field show job --view mission
  dna field list --all

$ dna field show job --view mission
field: x/20
name: job
description: What someone does for a living
aliases: "field:job"
by: Ada (x/3)
recorded_at: "2026-12-28T10:00:00Z"
reads: current
used: 2
newest[2]{thing,value,by,fact}:
  Ben (x/14),cook,Ada (x/3),x/27
  Tom (x/11),nurse,Ada (x/3),x/22
help[2]:
  dna datum search job=cook --view mission
  dna field change job --description <text> --by <your-identity> --view mission
```

An agent that did not look first is led there, and finds `job` (R1338):

```
$ dna fact add Eve occupation=nurse --by Bot --view mission
fact: x/61
help[2]:
  dna fact show Eve occupation --history --view mission
  dna field list --view mission
```

A name that is there, a second field of that name on purpose, and a new name (R1336, R1337):

```
$ dna field add job --description "A task of the build" --by Ada --view mission
error: "\"job\" is a field already: job (x/20) in mission, What someone does for a living"
cause: already-there
help[2]:
  dna field show job --view mission
  dna field change job --description 'A task of the build' --by Ada --view mission

$ dna field add due --description "When a loan ends" --by Ada --view mission
error: "\"due\" is a field already: due (x/9) in general"
cause: already-there
help[3]:
  dna field show due --view mission
  dna field change due --description 'When a loan ends' --by Ada --view mission
  dna field add due --description 'When a loan ends' --another --by Ada --view mission

$ dna field change job --name profession --by Ada --view mission
field: profession (x/20)
note: "\"job\" still leads to it"
help[2]:
  dna field show profession --view mission
  dna alias remove field:job --by Ada --view mission
```

Who recorded a thing, and a field of one's own for who wrote it (ask#R1330, facts#R1281):

```
$ dna fact add Milk dna:by=Ben --by Ada --view mission
error: "the field `dna:by` takes no new fact, because DNA fills it in. Say it in a field of your own, such as `by`"
cause: takes-no-fact
help[1]:
  dna fact add Milk by=Ben --by Ada --view mission

$ dna fact show Milk dna:by --view mission
facts[1]{links_to,by,fact}:
  Ada (x/3),Ada (x/3),x/33

$ dna datum search dna:by=@Ada --view mission
found[1]{datum,name,field,links_to}:
  x/30,Milk,"dna:by",Ada (x/3)
```
