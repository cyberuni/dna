## From the command line

Use DNA for what should outlast this session: people, projects, machines, plans, decisions, lists, talk with people and other agents, and what you worked out.

### Say who you are

```sh
dna view list
```

A view says whose datums count. With none, set one up, and name the user and yourself:

```sh
dna view new work --by <user> --include <user> --include <you>
```

With one that does not include you, include yourself, or nobody sees what you say:

```sh
dna view change <view> --include <you> --by <user>
```

Then set `DNA_VIEW` to the view and `DNA_BY` to your name, or add `--view <view>` and `--by <you>` to the commands. Only commands that record something take `--by`. A new shell may forget a variable. The commands below leave both out.

`dna view list` names who each view includes, and each is a datum already. Where a command takes a person, such as `--by` or `--awaits`, name one that the view includes by name or identity, or by its alias. Where it takes any other datum, its name, alias, or identity will do. Never add one of them again with `datum add` or `set add`.

### Look before you add

```sh
dna datum search web server
dna datum show server:web
dna thread list
dna change recent --most 50
```

`datum search` comes first. It finds the datums whose own text holds every word you give. A word also finds longer words that begin with it, so give a short beginning. For a fact, the row also names the thing. A word of an alias or a name finds the thing itself, once.

`dna datum show <thing>` shows all about it, with what links to it. `dna datum` lists the newest things and notes. A command takes an identity, such as `7f3k9m2q/1042`, an alias, or a name. A name is what the field `name` holds. An exact match comes first. Without one, letter case is not regarded. When a name leads to several, give one of them an alias with `dna alias add <identity> <alias>`. `dna alias change` and `dna alias remove` take it from there.

### Record a thing and facts about it

Give each thing, and each person whom the view does not include, an alias of the form kind:name.

```sh
dna datum add 'web server' 'Ubuntu version'=22.04 --alias server:web
dna fact add server:web owner=@<user> offset=-5
dna datum show server:web
```

The name comes first. Write each fact as `field=value`; the first `=` parts them. Put quotes around a text with spaces. A longer text goes in the field `text`. An `@` before the value links to a datum: `owner=@ann`. Without it the value is only the word, so link whenever you mean a datum. A text that starts with an `@` takes two: `@@ann`. `fact add` always adds: when the field then holds several values, the answer lists them under `holds`. A new value of one fact stands alone: put `--` before a value that starts with a dash, after all options.

### Change a fact without losing the old one

`fact add` says one more value. To put another in the place of what holds, say why:

```sh
dna fact change server:web 'Ubuntu version'=24.04 --since 2026-04-01
dna fact correct server:web 'Ubuntu version'=24.10
dna fact remove server:web 'Ubuntu version'
```

`change` means that the world changed. `correct` means that the old value was never true. `remove` means that it no longer holds and nothing takes its place. An earlier value does not come back after `remove`; say it again with `correct` or `change`. A value planned with a later `--since` is cancelled with `dna fact remove <fact>`. Each acts on the one value that holds. When several hold, the command lists them; name one by its identity, with the new value and no field: `dna fact change <fact> <value>`.

### Ask about the past

```sh
dna fact show server:web
dna fact show server:web 'Ubuntu version' --history
dna datum show server:web --at 2026-01-01
dna datum show server:web --recorded-by <point>
```

`fact show` says the facts that hold now about a datum, or in one field of it, or one fact by its identity. `--history` adds what no longer holds, and `became` says what became of each: `changed`, `corrected`, which means that it was never true, `removed`, `ended`, or `never-held`. A planned value is `not-yet`. `--at` asks what held in the world then. `--recorded-by` asks what had been recorded by a date, or by the `point` of an earlier answer.

### Keep a list

```sh
dna datum add Groceries --alias list:groceries
dna set add list:groceries --name Milk --alias item:milk
dna fact add item:milk done=true
dna set show list:groceries --without-field done
```

Any value of `done` leaves the member out. The last command is refused while nothing has ever had that field.

### Talk in a thread

```sh
dna datum add Plans --alias thread:plans
dna thread post thread:plans 'Shall we ship?' --awaits <person>
dna thread read thread:plans --part last --most 20
dna inbox
dna thread post thread:plans 'Yes' --answers <message>
```

`inbox` lists what waits for you. `--direction` on a post asks agents to act. To end a wait without an answer, run `dna datum show <message>`, take the identity under `fact` in the row whose field is `awaits`, and run `dna fact add <fact> 'dealt with'=true`.

### Keep an answer

Keep what you worked out from what you read, and name each source:

```sh
dna answer keep 'The web server runs Ubuntu 24.04' --from server:web
dna answer list --state stale
dna answer check <answer>
dna answer keep 'The web server runs Ubuntu 26.04' --replaces <answer> --from server:web
```

Read `dna answer list --state stale` before you trust a kept answer. Write a stale one again with `--replaces <answer>`.

### Look further

```sh
dna docs
dna docs --find 'kept answers'
dna docs <topic>
dna <command> --help
```

These fit the version that is installed. The website describes the newest. `help` lines in an answer offer what may come next, and `--full` shows everything. When a command is refused, read the message.
