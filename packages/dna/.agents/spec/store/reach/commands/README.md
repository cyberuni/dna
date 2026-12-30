---
metadata:
  ail: "0.1"
  ail.imports.store: ../../README.md
  ail.imports.axi: https://clibuilder.github.io/clibuilder/getting-started/axi/
  ail.imports.cli-issue: https://github.com/cyberuni/dna/issues/32
  ail.imports.ask: ../../ask/README.md
  ail.imports.decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
  ail.imports.reach: ../README.md
  ail.imports.datums: ../datums/README.md
  ail.imports.facts: ../facts/README.md
  ail.imports.views: ../views/README.md
  ail.imports.lists: ../lists/README.md
  ail.imports.follow: ../../follow/README.md
  ail.imports.browse: ../../browse/README.md
  ail.imports.teach: ../../teach/README.md
  ail.imports.fields: ../fields/README.md
---

# Commands

(assumed) A person or a script uses a store by typing a command, and sees which one to type next.
  <!-- ail -->

The terms, actors, and non-goals of the parent design spec, [DNA store](../../README.md), hold here. This is a part of [Reach](../README.md).

## Use cases

### **UC19** (induced) — Use a store by hand or from a script (A6.1, A9.1)
<!-- ail sdd.from: store#A6; sdd.serves: store#{A6.1, A9.1} -->

- **Trigger:** a person or a script has one thing to capture or to ask.
- **Entry node:** `C`
- **Entry points:** the command line.
- **Inputs:** what to do, with what, a datum or a person being named by identity or by a text that the actor knows it by; the form to answer in, when it is not the default one; and, when it is not the own store of the person, the location.
- **Success:** the answer, short by default, readable by a person and an agent, and whole as JSON when a script asks for it.
- **Extensions:**
  - **UC19.1** (assumed) DNA refuses the request: the actor is told the cause, and can tell the refusal from an answer (E515).
    <!-- ail -->
  - **UC19.2** (assumed) The command is not understood: nothing of it is sent (E516).
    <!-- ail -->
  - **UC19.4** (assumed) What is asked for lists nothing: the actor is told so in words (E554).
    <!-- ail sdd.decided-by: decisions#D122 -->
  - **UC19.5** (assumed) The answer holds more, or a longer text, than is shown: the actor is told, and how to get the rest (E555).
    <!-- ail sdd.decided-by: decisions#D122 -->
  - **UC19.6** (assumed) A datum or a person that is named leads to none, or to several, and the command does not make one of it: refused (E855).
    <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
  - **UC19.7** (assumed) What the store holds does not allow what is asked, such as to add what is there already: refused (E856).
    <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->

### **UC40** (induced) — Find one's way from the command line (A6.1, A11.2)
<!-- ail sdd.from: cli-issue; sdd.serves: store#{A6.1, A11.2} -->

- **Trigger:** a person or an agent does not know which command to type.
- **Entry node:** `C`
- **Entry points:** the command line.
- **Inputs:** nothing, or a group of commands, or a request for help; and, when it is not the own store of the person, the location.
- **Success:** the actor sees what the store holds and which commands take it further.
- **Extensions:**
  - **UC40.1** (assumed) Help is asked for: the help of that command or group only (E553).
    <!-- ail sdd.decided-by: decisions#D122 -->
  - **UC40.2** (assumed) Showing what the store holds needs a view, and none is named: the actor is told the views, and how to name one (E556).
    <!-- ail sdd.decided-by: decisions#D122 -->

## Decision graph

```mermaid
flowchart TD
  C([A command])
  C -->|E514: understood, and not refused| c1[The answer]
  C -->|E515: DNA refuses it| c2[The cause, where the form asked for puts it]
  C -->|E516: not understood| c3[Nothing of it is sent, and it says why]
  C -->|E552: it names nothing to do, or only a group| c4[What the store holds, and the commands that go further]
  C -->|E553: it asks for help| c5[The help of that command or group]
  C -->|E554: what it asks for lists nothing| c6[Said in words]
  C -->|E555: there is more, or a longer text, than is shown| c7[Told what is left out, and how to get it]
  C -->|E556: a view is needed, and none is named| c8[The views, and how to name one]
  C -->|E855: a datum or a person it names leads to none, or to several, and it makes none of it| c9[Refused, naming it, and nothing changed]
  C -->|E856: what the store holds does not allow it, such as to add what is there already| c10[Refused, told what is there, and nothing changed]
```

## Criteria

### UC19

- **R521** (induced) Every request that a use case lists the command line for can be sent from the command line (E514).
  <!-- ail sdd.from: UC19, store#A6 -->
- **R523** (assumed) A program that runs a command can tell from its exit status alone, without reading any text, which of three things happened: the command was done; the command line did not understand it, and sent nothing of it; or it failed in any other way, such as when DNA refused it, could not be reached, or cannot tell whether it was done. Each of the three has its own status (E514, E515, E516).
  <!-- ail sdd.from: UC19, store#A6, cli-issue -->
- **R524** (assumed) A command that DNA does not understand sends no request, but for the question of R1184, and says which part it did not understand, unless R1184 has it tell another cause (E516).
  <!-- ail sdd.from: UC19 -->
- **R525** (assumed) Each content (K17) can be captured exactly from the command line. The text "12" and the number 12 can both be captured, and are told apart. The value of a `field=value`, and of `fact add`, `fact change`, and `fact correct`, is taken as a number, `true`, or `false` only when DNA would write it back exactly as typed. A text in double quotes that is a JSON string is taken as the text that JSON reads in it, so `"12"` is the text 12. One that begins with `@` is read as facts#R1041 says. Any other is taken as typed. The name that `datum add` takes is always a text, exactly as typed (E514).
  <!-- ail sdd.from: UC19, store#K17; sdd.decided-by: decisions#{D147, D148} -->
- **R573** (assumed) The commands that programs run keep their forms. `door` and `speaks` write their answer as one line of JSON on standard output, `mcp` the messages of its protocol, `serve` nothing, and `install-this` plain text. Their refusals are JSON on standard error, apart from that of `install-this`, which is a plain message there. None of them offers next steps, takes `--format`, or looks at `DNA_FORMAT` (E514, E515, E516).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D122, D141, D290} -->
- **R574** (assumed) Commands are typed as a group and then what to do: `store show`, `check`, and `copy`; `view add`, `change`, `remove`, `list`, and `show`; `datum add`, `show` (all about a datum), `search` (datums#R1075), `remove` (datums#R1170), and `erase` (datums#R1174); `alias add`, `change`, `remove`, `show`, and `list`; `list` alone, `add`, `change`, `move`, `remove`, and `show`; `fact add`, `change`, `correct`, `remove`, and `show`; `field list`, `show`, `add`, and `change`; `service` alone (its state), `start`, and `stop`. `log`, `init`, `gui`, `update`, `request`, `docs`, and `mcp` have no group, and `door`, `speaks`, `serve`, and `install-this` have none and are in no help. No other name is understood for any of them, such as `recent` or `add` alone, `datum state`, `datum members`, `view new`, `derived`, or `fact drop` (E514, E516).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D122, D123, D126, D127, D146, D147, D148, D150, D162, D266, D267, D275, D290} -->
- **R983** (assumed) At every entry point, a request, a field of a request, or a tool for agents that has a name it had in release 0.1.0 or before, such as `handle` for `alias`, and has another now, is not understood, and the refusal tells the name it has now. What a command or an option was called is in R1369. A text that named a word of the starting vocabulary in 0.1.0 by a name it no longer has, such as `name` for `dna:name` or `read to` for `dna:read_to`, does not stand for that word. Where it stands for nothing else, the refusal tells the name the word has now. When a command gives it as a field, facts#R1281 says instead what is told and offered. `DNA_INSTANCE` is refused so by `view add`, and by a command that takes `--view`, when neither `--view` nor `DNA_VIEW` is given. Nothing is recorded (reach#E507, E514, E516).
  <!-- ail sdd.from: reach#UC17, UC19; sdd.decided-by: decisions#{D144, D162, D227, D253, D291} -->
- **R575** (assumed) Every command that R573 does not name takes `--format` with `toon`, `json`, or `text`. Without it, the value of `DNA_FORMAT` holds, and without both, or when that is an empty text, every command answers as TOON. `log --follow` is told in R1371. A form that is not understood, in either of the two, makes the command one that is not understood, and TOON is used for the refusal, which offers for `DNA_FORMAT` what unsets it. What is printed is the same whether or not a terminal is attached, and no command asks a person a question. `request` sends the request as it was written, and shows the answer as the command that sends the same action does, or, for an action that no command sends, with every field. As JSON it keeps the word `at` (R1178). It does not add the limit of 30 items (E514, E516).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D122, D290} -->
- **R576** (assumed) As JSON, the answer to a command that was done is one JSON value with every field of what DNA answered, nothing cut, and nothing added but what this statement names, so it offers no next steps. The time of a recording has the word of R1178. For a command that takes a datum or a person by an alias or a name, it is what DNA answered to what the command does, not to the looking up. `datum show` answers as datums#R1047 says, and `datum search` as datums#R1078 does. `fact show` adds `facts` (facts#R1027). In `state` it has no field in which nothing holds (ask#R201), unless the command names that field, and with `--history` it lists in `facts` what such a field held. `datum add` adds `datum`, `name`, and `facts` (datums#R885), the commands of `fact` that record a value add `links`, and those and `datum add` add `could_link`, each only when it has a row (facts#{R1043, R1044}). `fact add` and `fact remove` add `holds`, `fact remove` also `planned`, each with every item, and both a `note` that says more in words (facts#{R889, R1016}). `fact add`, `change`, `correct`, and `remove` add the field that was used, as `field` or `used_fields` (R1002). A command that makes a view, an alias, or a datum with a name, or includes a datum, and one that shows a datum, a list, or a view, adds what this spec says that its answer tells beside what was recorded, such as which datums are new (views#R989, datums#{R993, R998, R999, R1004}). `alias list` and `alias show` answer with one value of what they show. The `note` of R883 is added. `fact show <fact>` answers as facts#R1027 says. For `fact show --history` and `list show --depth` it is one value that holds every item of the list, without the limit of 30, each with at least what TOON shows of it. This does not hold for help, for `docs` (teach#{R913, R914}), or for the commands of R573 (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D122, D123, D126, D148, D150, D261, D263} -->
- **R577** (assumed) A page is printed as teach#R914 says. Otherwise, in TOON, a list is a table that states how many rows and which columns it has, and a single thing is `name: value` lines. Text shows the same items, fields, and values for a person, with the columns of a list aligned under a line that names them. Only the views are a tree there (views#R1311), and a time that DNA tells is shown there in the time zone of the machine and to the minute, such as `2026-12-28 12:39`. A command that takes a time, with `--since`, `--at`, or `--recorded-by`, reads this form in the same way, by the clock of the machine. `--since` begins with that minute. `--at` and `--recorded-by` take in all of it, so nothing is left out that text shows with that time. While that minute is not over, they mean the time now, and what the answer offers has that time in full, so that a next page asks the same. The short form beside a cursor is another question then, so whoever goes on from the JSON of an answer types the time in full from the first page on. In the hour that a clock has twice when summer time ends, this form is read as the first of the two, and a time in UTC, such as `2026-11-01T06:30Z`, is always exact. A date alone, and any other time without a zone, such as `2026-12-28T12:39`, is read in UTC, as everywhere. The value of a field stays as somebody wrote it, also when the field is called like such a time. TOON and JSON have each time in full (E514).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D122, D126, D261} -->
- **R578** (assumed) In TOON and text, an item of a list shows these. A view: what views#R1311 says. A field: what fields#R1334 says. An item of `list show`: `item`, its identity, `name`, `text`, which is what its field `dna:text` holds, each field that `--field` names, and `by`, who recorded it. A thing without a name has what it says as its `name`, and not a second time as its `text`. A field that is called like something else the item shows, such as its identity, its name, or its author, is shown apart from it, as `field:` and its name. A datum that connects another: identity, roles, what it says. A datum found by an alias: identity, name. A datum that the request `words` gives through `request`: identity, the thing that it is a fact about, with the thing's name, the field, its text, who captured it, and when; a datum that is no fact shows no thing and no field. What `datum show` shows is in datums#R1046, what `datum search` shows in datums#R1076, and a step in R1370. A kept answer that the requests `fresh` and `derived` give through `request`: identity, whether it stands, what it says, why. A change that the requests `changes` and `recent` give through `request`: its kind, point, author, how many datums, what they say. Of several datums that the request `get` gives through `request`: identity, what it says, connections; one datum alone is shown with all of these as lines. A check of the store: whether it is whole, how many datums, and the problems. What a datum says is its content, or, when it has none, what its field `dna:text` holds. A field is read in a view. When there is no view in use (R883) and the question is not of the whole store (R1182), a datum says its content only, wherever what it says is shown, so a message says nothing, and everything else of it is still shown. Each mark that DNA gives to say that something is not to be taken as whole or as it looks is shown whenever it is there: that facts disagree, except as facts#R1018 says, that a fact is in doubt or unplaced, that a reading rule could not be used, that history was dropped, that a datum was corrected, erased, or dropped, and that an erasure is pending. Every other field is only in JSON (E514).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D122, D123, D127, D148, D162, D221, D227, D261, D267, D275, D294} -->
- **R579** (assumed) In TOON and text, the answer to a command that changes the store shows the identities of what it made, changed, or removed and the point of the change where DNA gives one, each list of identities with its count. `datum add` names the datum and each fact, and `fact add` names each fact and each field that it made. The identities of the other parts, such as of an alias, are only in JSON, as `ids`. What the answer of an erasure shows is in datums#R1175 (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D122 -->
- **R580** (assumed) In TOON and text, a list of which not all is shown says so, and `<table>_count` says how many there are in all, wherever this can be told without reading each of them, but not for `log`. A list with no items says so in words that name what is listed and where, such as that the view has 0 lists, and is not only an empty table (E554, E555).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D122, D150, D294} -->
- **R581** (assumed) Every command whose answer is one list takes `--limit <N>`, which shows N items, `--limit all`, which shows all, `--cursor <next>`, which goes on where an answer ended, and `--reverse`, which begins at the other end. These are `list`, `list show`, `alias list`, `datum` alone, and `log`. A command that shows one thing with a table or several, which are `datum show`, `fact show`, `view show`, and `datum remove`, takes only `--limit`, for each table, and so do `list show` with `--depth` or `--history`, `view list`, `field list` (fields#R1334), and `datum search`, of which ask#R1065 says why. Without `--limit`, TOON and text show 30 items of each list, and `dna`, `fact`, and `view` alone what R584 and R588 say. When there are more, the answer offers the same command, with every option that was typed, such as `--without`, and `--cursor`, by which the items that follow are shown, none left out and none repeated, or, where the command takes none, with `--limit all` where that would show more. All pages of one list are of what was recorded, and of the time in the world, when the first of them was read, because the cursor carries both. In a scope with a timeline of its own no date can be asked about (ask#R236). A list there is read at the end of that timeline (ask#R229), by what was recorded when the first page was read, and the cursor carries no time in the world, so what a date decides, in another scope or in the view, is read anew for each page. So whatever others record between two pages changes no later page, but for what was erased or dropped, which is given no more. What a command names, such as the list by its alias, is found anew for each page, and a cursor that is not of this store, this list, and the options it is given with is refused by the cause `another-question`, with the same command offered without it. The options that choose what is listed, such as `--view` and `--without`, and its order have to be the same as for the page before. The others, `--limit`, `--field`, `--no-truncate`, and `--format`, can differ. A cursor goes on in the direction that it was given in, and `--reverse` beside a cursor of the other direction is refused in the same way. A text in no form of a cursor is refused so too, but `datum` reads it as a datum (datums#R1049). An N that is no whole number above 0 is not understood. A limit that DNA itself puts on an answer still holds, and is said (datums#{R1047, R1077}) (E555, E516).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D122, D123, D127, D148, D150, D261, D267, D275, D294} -->
- **R582** (assumed) In TOON and text, a content or value longer than 500 characters is shown as its first 500, followed by how many characters it has, and the command is offered with `--no-truncate`, by which no text is cut. JSON cuts no text, and has every item, unless `--limit` is given or another statement gives a number (E555).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D122, D294} -->
- **R583** (assumed) Each next step that a command offers can be run as it stands: it is a command that is understood and, but for the typed command that R1183 offers and for `init` in the four cases that R1184 names, not refused when run next, with the same settings but for a wrong `DNA_VIEW` as said below, on the unchanged store, once each placeholder in it, such as one for the author or a text, is replaced by a value of the kind it names. It carries what it needs from the command that offers it. It names the store and the view that the command named. When the command named no view with `--view`, and is one of `view` that is about a view, a step that needs a view in use names that view, by its identity when it was removed, unless it is the one in use. When `DNA_VIEW` names no view that the store holds, or a removed one, the first step is what unsets it in a shell, and each other step is offered as it is without that setting, to be run after the first. A next step of `docs` names neither a store nor a view. A step is not offered for a thing that cannot take it, and a refusal does not offer the typed command again in a mended form that settles only one part of what is wrong and would be refused for another (R1318). A step that does something by itself, such as `datum add` of a name that is missing, is offered whenever it would not be refused itself. When the service does not answer while DNA finds out what would be refused, or that takes more than a second in all, the steps that are left are offered without that. When nothing is left to offer, a refusal offers nothing, but for one of a command that is not understood, which offers the help as below. It uses the names of R574, and names a datum or a person that the command named by an alias or a name in that same way while that still leads to it in the offered command (R1282, datums#R1285) after what the command did, and else by its identity. A step that asks about the same thing asks about it in the scope of the fact that the command was about, and a step from a command that asks keeps the options that say in which scopes and whose datums are read, such as `--scope`, `--only`, and `--all`. A text that begins with a hyphen is written in it so that it is not read as a flag. A step that is made from a command that records keeps every option that was typed and that changes what is recorded, such as `--since` and `--because`. A step that is another command, which does not take one of them, or for which it is of no use, is offered without it, and the message or the note says so. A step that does something by itself before the typed command is run again carries none of them, and one after a command that was done leaves out what is recorded already, such as `--alias` after `datum add`. Where the steps are parts of one job, each of which needs the one before, one is offered only with all that it needs. Those of `--another` (fields#R1336), of `--name` (fields#R1337), and of `--yes` are told of where they are decided. Apart from the commands of R573, a command that is not understood names the part that was not, and offers the help of the nearest command or group that was, unless R1184 has it tell another cause, and a refusal for a view that is not named offers what R1183 says, one for a view that the store does not hold offers `view list`, and both offer, in a store without a view, `init` (R1184) (E515, E516, E555).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D122, D123, D126, D148, D162, D176, D230, D270, D271} -->
- **R1318** (assumed) When a refusal offers the typed command in no mended form, because each would be refused for something else, its message also says, after its own words, the reason of each mended form that DNA tried, each different reason once. A form tells only its first reason, so not every fault need be named. So `view change m --include dup --include Nob` says that `dup` stands for two datums, and that `Nob` does not exist. A command that is not understood because its name is gone (R1369) says so of the command in its place when it has nothing else to offer, and offers the help of that one. What would be wrong only in another view is not told (E855, E515).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#D271 -->
- **R1314** (assumed) When an answer shows a view or a list that was removed, such as in a history, or is about it, it offers two commands for it, and does so for 5 of them at most: the one that brings it back, unless that would be refused (views#R1181, datums#R1173), and the one that shows what was in it, which is `datum --view` with the identity of the view, or `list show` with that of the list (ask#{R1142, R1147}). For one that was erased as a whole it offers neither. It does not show that itself (store#R1212). The answer of a command that changes something offers them only for what it says that the command changed, and not for what it shows beside that, such as the rest that a view includes (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D174, D266} -->
- **R587** (assumed) A command that R573 does not name, and that fails, gives the message, the cause where there is one, and whatever else the refusal holds. Asked for as JSON, they are one JSON object on one line, the last on standard error, and nothing of them is on standard output. In TOON and text they are on standard output (E515, E516).
  <!-- ail sdd.from: UC19, cli-issue; sdd.decided-by: decisions#D122 -->
- **R880** (assumed) Where a command of the command line, other than `request` and those of R573, takes a datum, it takes its identity, a word of the starting vocabulary, an alias (K5) attached to it (K34), or its name. A text is read as the first of these that it is: one in the form of an identity as an identity, else a word as that word, else an alias, else a name. A text that none of these is exactly is read again without regard to case (R1002). A name is that of each datum that a question by name returns (ask#R991), and of each thing (ask#R1039) that is in the view, has no fact that holds now in the field `dna:name`, and has exactly that text as its content. One datum that is found in both ways is one, and datums that are merged are one: the one that they were merged into (ask#R991). A text that is the name of several is refused (R988). An alias and a name are read for the present, whatever else the command asks about: in the view in use first, and when nothing there has the text, also without regard to case, in the same way in the whole store, but for what R1282 names. So Tom is found also when only another view has Tom. What is then recorded about Tom in the view in use puts Tom in it, unless the view takes Tom out (views#R1312), and the answer says that Tom was not in it and is now. Where a command takes a field, the text is read as the first of these that it is: an identity, a word, the alias `field:<text>`, or else an alias of a field. It is never read as a name. An alias that leads only to datums that are no field (store#K85) names no field, and the refusal of a command that reads says so. An argument that asks for a view, a value, a text, a point, or a date is not one where the command takes a datum. Where it takes a datum, the name of a view is read too (R1240) (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D123, D146, D148, D162, D170, D226, D227, D230, D262, D275} -->
- **R1282** (assumed) A command that changes, moves, removes, or erases something reads an alias or a name of it only in the view in use. This is so for the thing or the fact of `fact change`, `fact correct`, and `fact remove`, for `datum remove` and `datum erase`, for each item and list that `list change --remove`, `list move`, and `list remove` name, but for the list of `--to`, and for the alias of `alias change` and `alias remove`. The name of a view is read as R1240 says, and `datum remove` and `datum erase` take a text only as datums#R1285 says. When the text leads somewhere only outside of that view, the command is refused, and nothing is recorded or erased. The refusal says so in the words of R881, and names what it leads to, 5 at most, each with its identity and the views that have it, 3 at most, and never a removed one. For each it offers the same command in the view that has it, with a placeholder for the view when several have it, or, when none has, with its identity. It offers none that would be refused there (R583), such as where two have the name in that view. `datum erase` is offered without `--yes`. So `datum erase Tom --yes --view mission`, typed twice, never erases a Tom who is only in `general`. An identity is taken in every view (store#R12). Each other text of a command, such as a field, also for each command of `field`, a value, or an author, is read as R880 says (E855).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D226, D230, D232, D264, D292} -->
- **R881** (assumed) Except where R882, facts#R888, or views#R897 gives the text another meaning, a command in which a text leads to nothing, or to several, is refused, and nothing that changes the store is sent. For several, R988 says what is told. For nothing, the words are `"nope" does not exist`, whatever the text was to stand for: a datum, a person, a view, a field, an alias, or a point. views#R1316 says how several are named in one refusal. An identity that the store does not hold is told so too. When the text leads somewhere, and only not in the view that has to have it (R1282, views#R896), they are `"Tom" does not exist in mission`. When it leads only to something else than the command takes there, they say what it is not, such as `"Tom" is no view`. The causes stay apart (store#R23). A removed view is told as R1242 says, and a search takes a field that nobody made (datums#R1075). A command, other than `view add`, that has an alias or a name to read and no view in use is refused as for any view that is not named (R583), but for one with `--all` (R1182) (E855, E515).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D123, D162, D264, D269} -->
- **R882** (assumed) `--by` and `--only` take an identity, or an alias or a name that is read as that of a datum is (R880, R1002). The person need not be in the view in use. A word of the starting vocabulary is refused as store#R27 says. When a text leads to no one datum, the command is refused, naming the text, apart from what views#R897 lets `view add --by` take; nothing that changes the store is sent, and no person is made. `--all` asks for the whole store (ask#R240). Both together ask for all that these people said in the whole store (ask#R239). This does not hold for `request` or `mcp` (which reads its author by reach#R907) (E514, E855).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D123, D146, D148, D162, D226, D222, D233} -->
- **R883** (assumed) Every command that reads an alias or a name takes `--view`. Without it the command uses the value of `DNA_VIEW` as the view in use, and no other view, also when the store has only one (store#R1214). A `DNA_VIEW` that is set to an empty text counts as not set, for every command. When a name is given and no view is in use, the command is refused as for any view that is not named (R583), but for one with `--all` (R1182). This does not hold for the commands of `view`, for which views#{R895, R897, R1179, R1180}, and views#R1181 say it, nor for `datum remove` of a view or of a removal of one by its identity, for which views#R1181 says it, nor for `init`, of which views#R1177 says it, nor for `request` and `gui` alone, which take no view from it. A command that would use the view that `DNA_VIEW` names is refused when the store does not hold that view, or when it is the name of a removed one, also when a group is typed alone, such as `datum` or `fact`, and also in a store without a view. Only the name of a new view is let through (views#R1179). A command with `--all` would use it, because the rules of the view in use hold there too (R1182). A command that would not use it is done, and a `note` says that `DNA_VIEW` names no view of this store, or a removed one. These are `dna`, `view`, and `store` alone, `view list`, `view show`, `view change`, `init`, `store show`, `store check`, `store copy`, and the removals that views#R1181 is about. `request`, `gui` alone, `update`, `docs`, the commands of `service`, and those of R573 do not look at it, and say nothing of it (E514, E515).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D123, D163, D176, D229, D263, D290} -->
- **R884** (assumed) Every command of the command line that takes `--by` uses the value of `DNA_BY` when the command names no `--by`, and `--by` when it names one. `request` still sends what was written. `mcp` needs none (reach#R548). A command that needs an author, and has none is not understood, and sends nothing but the question of R1184 (E514, E516).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
- **R944** (assumed) When a command is refused because a text that stands for a datum leads to none (R881), and the text holds a word (ask#K55), the refusal offers `datum search` with that text as words. The command stays refused: the words that a datum says do not stand for it. A text that differs only by case from a name or an alias leads to it, and is not refused (R1002) (E855).
  <!-- ail sdd.from: UC19, UC19.6; sdd.decided-by: decisions#{D127, D146} -->
- **R1172** (assumed) Wherever a command shows the name of a datum that is removed, ` (removed)` follows the name in TOON and text, as in `Ben (removed)`. As JSON, `names` has the name alone, and `removed` says what removed it (ask#R1145) (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D151 -->
- **R1178** (assumed) Wherever a person or an agent reads when something was recorded, it is called `recorded_at`: in TOON, text, and JSON of every command, and in the answers of the tools for agents. The answers of the service to a program keep `at`, and so do `request` as JSON and the commands of R573 other than `mcp`, so that a program does not have to change how it reads times when it takes a newer DNA. `request` as TOON and text is read by a person, and has `recorded_at`. When something was removed is `removed_at` (datums#R1173), and when it holds in the world is `since` and `until`. What a user named `at`, such as a field, a role, or a key, keeps its name (E514, reach#E521).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D160 -->
- **R1370** (assumed) `log` shows what was done in the view in use, the newest first (follow#R1375), in a table `steps` with a row for each step: `recorded_at`, `by`, `did`, `about`, `field`, `value`, `was`, and `point` (follow#R1376). A datum is shown there by its name and identity, any other value as it is, and nothing is put into a sentence. A column with nothing in it is left out. What one command recorded has one `point` in each of its rows. `log <datum>` shows what was done to that datum (follow#R1377), and `log <point>` all that was done with that one command. `--only` shows the steps of these people, and `--since`, with a date or a point as `--recorded-by` takes them, those from that date on or after that point, or with `beginning` all. `not_in_view` says how many steps were passed over because they are not seen in the view, and `--all` is offered, which shows them. With no step it says so in words that name what was asked. `--cursor` also takes a point in place of a cursor (follow#R1375). JSON has what the request answers, with a datum in `value` or `was` as its `id`, and anything else as its `content`. When DNA stopped looking (follow#R1375), `more` says so in words. It records nothing, and needs a view in use, unless `--all` is given (R1182) (E514, E554, E555).
  <!-- ail sdd.from: UC19, axi, follow#UC55; sdd.decided-by: decisions#D293 -->
- **R1371** (assumed) `log --follow` writes each step that fits as it is recorded, the earliest first and each once, until it is ended, and goes on after DNA stopped and runs again (reach#R547). It takes a datum, `--only`, `--view`, and `--all` as `log` does, and with `--since` begins with what was recorded from then on. Each step is one line of JSON with the fields of R1370, and before the first comes a line that holds only the `point` from which it follows. With `--format text` it is a line for a person in place of JSON. TOON says first how many rows come, so `--format toon` is not understood with it, and `DNA_FORMAT` changes nothing. `--limit`, `--cursor`, and `--reverse` are not understood. Its refusals are JSON on standard error, with the next steps as `help`, also when `--since` is later than now. The lines of the steps carry no next steps. A view that is none is refused before the first line. A step whose `ends_change` is true is the last of its change, so `--since` with its `point` goes on without a loss (follow#R1376). A program that needs each datum whole asks with the request `changes` (follow#R300) (E514, E515, E516).
  <!-- ail sdd.from: UC19, follow#{UC12, UC55}; sdd.decided-by: decisions#{D141, D293} -->
- **R1372** (assumed) `gui` opens the GUI in the browser (browse#{R600, R601}), and with `--no-browser` prints only the address. `gui <datum>` opens it at the page of that datum in the view in use, and needs one. `--view` without a datum is not understood. A text that begins with `http://`, `https://`, or `#` is the address of a page (browse#R975), and any other is read as a datum (R880) (E514, E516, E855).
  <!-- ail sdd.from: UC19, browse#UC23; sdd.decided-by: decisions#D290 -->
- **R1373** (assumed) `service` alone tells the state of the service of the store (reach#R559): `store`, `running`, `version`, `newer_version` when the current program is newer than the service, and `trouble`, what is wrong, such as that one is too old for the other. A line with nothing to say is left out in TOON and text. It offers `service start` when none runs and nothing is wrong, and `service stop` when a newer one is there, because the next command then starts that one. When the file of the store was moved away while its service ran, `trouble` says so (reach#R1106). When it was deleted while its service runs, `trouble` says that it is gone, and that only this service still has the data. While that service runs, neither this nor the refusal of `service restart` offers `service stop`, and every other command that is refused for it offers `service`. When no service runs, `trouble` says what is left there that keeps a new store from being made, such as the log of the store. When nothing is, a store that was deleted or moved away is told as one that was never made. `service start` and `service stop` do what reach#{R560, R561} say, and `stop` takes `--now` (reach#R566) (E514, E552).
  <!-- ail sdd.from: UC19, reach#UC36; sdd.decided-by: decisions#D290 -->
- **R1085** (assumed) `--all` and `--only` change nothing about how a text that names a datum or a field is read. It is read as R880, R882, and facts#R1041 say, with `--all` in the whole store when no view is in use (R1182) (E514).
  <!-- ail sdd.from: UC19, ask#UC49; sdd.decided-by: decisions#{D150, D163, D226} -->
- **R988** (assumed) When a text that stands for a datum, an alias or a name, leads to several, the refusal lists their identities, and offers `datum show` of each of them, 5 at most, and `alias add` with one of those identities and placeholders for the alias and the author, so that the command can be completed. With no view in use, which `--all` allows, `alias add` is not offered, because it would be refused, and no command that is offered names a view (E855).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D145, D148} -->
- **R1369** (assumed) A group, a command, or an option that DNA had, and has no more, is not understood, is in no help, and records nothing. The refusal says what takes its place, as the table in [What is gone](#what-is-gone) has it, and offers that, made from what was typed: every option that still has a place is kept, by the name it has today, and only what the command never took is left out. Who acts and the view are never taken from the environment when something was typed for them: a placeholder stands for what cannot be told. A text is written so that it is read letter by letter as it was meant, and what leads to nothing, to several, or names a removed view is a placeholder, also as the value of an option that is kept, and the message says why, but a text that leads to nothing stays where the new command makes something of it, as `list change --add` does. A gone command, or a command with a gone option, on a thing, a list, a fact, a field, a source, an author, or a point that leads to nothing or to several, such as `datum get`, `fact withdraw`, `answer keep --from`, and `datum show --full`, can offer the help of the new command in place of a placeholder. The rest of what was typed is then not in the offer. A view, or for a gone command who acts, that was typed more than once, by its old or its new name, is offered once: as it was typed when each says the same, and else by a placeholder. Of these too the message says why one leads to nothing, and so it does of a person after `inbox --voice` and of what follows the item of `set move`, which those commands never took. A placeholder that was typed stays one, and is not looked up. Where several commands do the job, they are offered in the order in which to run them, and one command for each datum where the old one took several. A gone group with a verb that it never had offers the command that does this today, when there is one, such as `list change todo --remove Milk` for `set remove todo Milk`. A command that removes or erases is offered only when what it takes away was typed, so `set remove todo` offers `list change todo --remove <item>`, and never `list remove todo`. With anything else, or alone, it offers what stands for the group. What was recorded with it stays, and so do the requests and the tools for agents (E516, E553).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D145, D146, D148, D150, D267, D291} -->
- **R1002** (assumed) A command of the command line that reads a text as a datum, a field, or who acts (R880, R882, views#{R895, R897}) first looks for the text exactly as it is typed: as a word, an alias, and, where a name is read, a name. Only when that finds nothing does it look again in the same order, without regard to letter case (ask#R1003). So an exact name comes before an alias that differs from the text by case. When a step finds several, the command is refused and lists them (R988). All of this is done in the view in use, and only when nothing is found there, again in the whole store (R880), but for what R1282 names. When `alias change` or `alias remove` finds no alias that is exactly the text, it takes the one that differs from it by case. When several differ so, it is refused and lists them. When `fact add`, `fact change`, `fact correct`, or `fact remove` finds a field only without regard to case, the answer names each such field: one as `field`, and several, or one beside a field that was made, as `used_fields`. A view named by `--view` is read as it is typed (E514, E855).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D146, D162, D226, D230, D269} -->
- **R1182** (assumed) With `--all`, a command that asks needs no view. When no view is in use, it reads each field as a view that sets no rule does, and an alias, a name, and a field in the whole store. With a view in use, the rules of that view hold, and texts are read as R1085 says (E514).
  <!-- ail sdd.from: UC19, cli-issue, store#R16; sdd.decided-by: decisions#{D163, D226} -->
- **R1240** (assumed) Where a command takes a datum by its name (R880), it takes the name of a view too: a view is a datum. The name of a view is the text that `view show` takes, and the view does not have to be in the view in use. An identity, a word of the starting vocabulary, and an alias are read before it, and it is read exactly first and then without regard to letter case (R1002), but for R1241 and datums#R1285. This does not hold where a command takes a field, a person (R882), or a view. It does hold for `--include` and `--exclude` (views#{R895, R897}) (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D170, D221, D226, D230} -->
- **R1241** (assumed) A text can be the name of a view, exactly or without regard to letter case, and also lead to another datum (R880, R1002). Both count, also when one of the two is found only without regard to case. Such a text is refused as one that leads to several (R988), and nothing is changed. The other datum is taken instead when the text is exactly a word of the starting vocabulary or exactly an alias of that datum, or when the name of the view differs from the text by case and the text is exactly the name of the other datum, or is a word or an alias of it when case is not regarded. When the text already leads to several datums, a view whose name is exactly the text is listed with them. So a text that leads to a datum never leads to a view in its place. Once the text leads to no other datum, such as after that datum was removed, it leads to the view. For `datum remove` and `datum erase`, datums#R1285 holds in place of this (E855).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D171, D226, D230} -->
- **R1242** (assumed) The name of a removed view leads to nothing, as the name of any removed datum does (datums#R1173). A datum that the text leads to otherwise is taken, but for datums#R1285, but never a view whose name differs from the text only by case: what was meant for the removed view goes to no other view (ask#R1147). A command that would have a view include a removed one is refused so too when it names that one by its identity (store#R32). A removed view is named only by its exact name: a text that differs from it only by case does not lead to it. When the text leads to nothing else, the command is refused as views#R1185 says, but `datum remove` takes it as it takes the view by its identity (datums#R1170), so that what brings the view back is offered (E855).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D171, D230} -->
- **R1246** (assumed) What only adds a hint to an answer never makes a command fail: that a word could link (facts#R1043), the searches with `@` that a search offers, which datums have the name of a new datum or differ from it only by case (datums#{R1004, R1045}), what that name leads to as an alias (datums#R999), which have the name of an alias that was given (datums#R998), and where a text still leads once an alias was taken from it (datums#{R993, R994}). When a hint cannot be worked out, the answer goes without it, and a change that was recorded is told as recorded (E515).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D172 -->

### UC40

- **R584** (assumed) A group typed alone shows data of the store and then, as next steps, commands of that group only, except that `fact` also offers `log`, and that in a store without a view some offer `init` (R1184). `store` shows what `store show` does; `view` what `view list` does, with an offer of `view add`; `field` what `field list` does; `datum` the newest things and notes (datums#R1049); `fact` the 5 newest steps, as R588 has them; `list` all lists (lists#R1361); `alias` the aliases in the view in use, 30 at most, or, when none is, the views; `service` its state (R1373) (E552).
  <!-- ail sdd.from: UC40, axi; sdd.decided-by: decisions#{D122, D123, D148, D150, D162, D267, D275, D293} -->
- **R586** (assumed) Asked for help, a command or a group shows its own use and options and the commands directly under it, as text whatever form is asked for, and no help shows the commands of every group at once (E553).
  <!-- ail sdd.from: UC40, axi; sdd.decided-by: decisions#{D122, D126} -->
- **R588** (assumed) `dna` with no command shows the path of the program that runs, one sentence on what DNA is, the file of the store and its last recording, the view in use when there is one, the views as `view list` shows them, the 5 newest steps (R1370) in the view in use, or in the whole store when none is, and next steps, the first of which is `init` in a store without a view (R1184). It records nothing. As JSON it is one value with what DNA answered for the store, the views, and the steps (E552).
  <!-- ail sdd.from: UC40, cli-issue; sdd.decided-by: decisions#{D122, D162, D261, D293} -->
- **R898** (assumed) Asked for the help of a command that help lists, the actor also sees one to three examples of that command, each of which is understood once its placeholders are replaced (E553).
  <!-- ail sdd.from: UC40; sdd.decided-by: decisions#D123 -->
- **R1184** (assumed) In a store without a view, a command that needs one is refused, by the causes `no-view` and `not-a-view` as before, says that the store has no view yet, and offers `init` with a placeholder for the person. `dna`, `view`, `datum`, and `alias` alone, and `view list`, are done and offer it. When R883 refuses `datum` or `alias` alone for its `DNA_VIEW`, the refusal offers it. A command that is not understood because it does not say who acts says that `--by` or `DNA_BY` does, and offers `init` too when the store has no view. When the file of the store is there, it asks the store which views it has. That question is a request like any other, so it can start a service, or end the service of another name of the file and wait for that (reach#{R507, R1107}). When it is refused or not answered, nothing is said of a view. When the file is not there, nothing is asked of the store, and nothing is started or made. In these cases the command then tells the cause for which a request is refused there, and what that refusal says to do, in place of `--by` and `init`: when the store was moved (reach#R1106), when its file was deleted and its service still answers (reach#R572), when a service holds the store and does not answer, when its log is left and holds something (copy#R1112), and when the folder is not there or is on a drive where no store can be kept. When no store is named, the folder of the usual place is made with the store, so `init` is offered when that one is not there. It offers `service stop` when the file was deleted and its service still answers, and else nothing. In every other case in which the file is not there, `init` is offered. That is right where DNA would make a new store, such as when a stopped service left its lock and an empty log. There are four cases in which `init` is offered and is then refused: in the moment in which the service of a moved store ends (Q144), when a service still holds the lock of a deleted store and the file that tells how to reach it is gone (Q145), in a folder that cannot be written (Q146), and when no store is named and the folder of the usual place is missing on a drive where no store can be kept (Q148). The command is still one that is not understood, and has the exit status of one (R523) (E515, E516, E552, E556).
  <!-- ail sdd.from: UC40, cli-issue; sdd.decided-by: decisions#{D162, D263, D267} -->
- **R1183** (assumed) When the store has a view, none is in use, and a command needs one, the refusal, by the cause `no-view` as before, says to name the view to use, with `DNA_VIEW` or `--view`, and names 3 views of the store at most. Up to 3 views are all named as `views`, in the order in which they were set up. Of more, it gives the number as `views_count`, and names the newest first, as `newest`. It offers what sets `DNA_VIEW` in a shell, the command that was typed with `--view`, which can still be refused there for another reason, and `view list`. When the store has only one view, the first two name it. With several they have a placeholder for the view, so DNA never picks one. A command that takes `--yes` is offered without it. JSON has the same parts. This does not hold for `request` and `mcp`, whose requests name a view themselves (E515, E516, E556).
  <!-- ail sdd.from: UC40, axi; sdd.decided-by: decisions#{D163, D176, D221, D230, D232, D267, D280} -->

### What is gone

What R1369 offers for what is typed. `<...>` is what was typed there.

| Typed | In its place |
| --- | --- |
| `set`; `set show <list>` | `list`; `list show <list>` |
| `set add <list> <item>`, `set add <list> --name <item>` | `list change <list> --add <item>`. With `--alias`, `datum add <item> --alias <alias>` and then `list change <list> --add <alias>` |
| `set create <list>` | `list add <list>` |
| `set move` | `list move` |
| `change`, `change recent`; with `--before <point>` | `log`; `log --cursor <point>`. Where no `--view` was typed, `log --all`, also when `DNA_VIEW` names one, because `change` showed the whole store |
| `change list`; with `--after <point>`; with `--follow` | `log --reverse`; `log --reverse --since <point>`; `log --follow --since beginning`, because it went on from there when nothing else was said. For `--after now`, `log --limit 1`, whose step has the last point, and with `--follow` `log --follow`. `--all` as for `change` |
| `do <json>` | `request <json>` |
| `open`, `open <page>` | `gui`, `gui <page>` |
| `service status` | `service` |
| `service restart` | `service stop`, with `--now` when it was typed: the next command starts the service of the current program |
| `inbox` | `datum search dna:awaits=@<person>`, which also finds what was answered already, and `gui`, whose inbox does not show that |
| `skill` | `--help`, and `docs` |
| `thread read <thread>` | `list show <thread>` |
| `thread post <thread> <text>` | `datum add <name> dna:text=<text>`, with `dna:awaits=@<person>` for `--awaits`, and then `list change <thread> --add <datum>`. With `--answers`, `--direction`, `--claimed-in`, or `--unless`, the request `capture` |
| `thread`, `thread list` | the request `threads` |
| `answer keep <text> --from <datum>` | `datum add <text> --derived-from <datum>`. With `--replaces <answer>` also `fact change <answer> <text> --derived-from <datum>`, for an answer that is a fact |
| `answer`, `answer list`; `answer list <datum>`; `answer check <answer>` | `datum search --stale`; `datum search --derived-from <datum>`; `datum show <answer>` |
| `datum get <datum>`, `datum connections <datum>` | `datum show <datum>`. For `connections` with a role or a condition also the request `connecting`, when the datum was typed as an identity, because a request takes no name |
| `datum find <text>` | `datum search <text>` |
| `datum capture <json>` | the request `capture` |
| `datum add --name <name> <text>`, `datum add <text>` | `datum add <name> dna:text=<text>`, `datum add <text>` |
| `datum add --connect <role>=<datum>` | `<role>=@<datum>`, which is a fact, or `about=@<datum>` for the role `subject` |
| `datum add --alias <alias>`, with no name | the command with a placeholder for the name |
| `fact history <thing> <field>` | `fact show <thing> <field> --history` |
| `datum show <thing> --field <field>` | `fact show <thing> <field>` |
| `fact edit` with `--meaning happened`; with `--meaning recorded-wrongly`; with neither | `fact change`; `fact correct`; both |
| `fact withdraw`; `fact add <thing> <field> <value>` | `fact remove`; `fact add <thing> <field>=<value>` |
| `--fact <fact>`; `--starts <date>` | the fact as the first word; `--since <date>` |
| `--most <N>`; `--part <next>`; `--part last`; `--part first`; `datum --before <datum>` | `--limit <N>`; `--cursor <next>`; `--reverse`; the command without it; `datum --cursor <datum>`. `datum search`, which has no parts, takes `--limit all` for each `--part` |
| `--full` | `--limit all --no-truncate`. The message also names `--format json`, which has every field. With `log --follow`, `--full`, `--most`, and `--part` have nothing in their place, and the refusal says why |
| `instance`, `instance list`; `instance set-up <name> --voice <person>`; `instance add-voice <person>` | `view list`; `view add <name> --include <person>`; `view change <view> --include <person>`. No view includes everybody by one word, so for `--voice every` it is `--include <datum>`, a placeholder |
| `--instance <view>`, `-i <view>`; `--voice <person>`; `--voice every` | `--view <view>`; `--only <person>`, and for `view add` and `view change` `--include <person>`; `--all` |
| `--without-field <field>`; `--corrected-too`; `--handle` | `--without <field>`; `--history`; `--alias` |

## Examples

What does not exist, and a `DNA_VIEW` that the store does not hold (R881, R883, R1282). Tom is only in `general`:

```
$ dna datum show nope --view mission
error: "\"nope\" does not exist"
cause: not-named
help[1]:
  dna datum search nope --view mission

$ dna view show nope
error: "\"nope\" does not exist"
cause: not-a-view
help[1]:
  dna view list

$ dna fact change Tom job=cook --by Ada --view mission
error: "\"Tom\" does not exist in mission"
cause: not-in-view
help[1]:
  dna fact change Tom job=cook --by Ada --view general

$ DNA_VIEW=nope dna fact
error: "\"nope\" does not exist, and DNA_VIEW names it as the view to use"
cause: not-a-view
help[2]:
  unset DNA_VIEW
  dna view list

$ DNA_VIEW=nope dna view
views[3]{id,name,included_in,built_in}:
  x/1,general,"",true
  x/7,mission,"",""
  "dna_log:erasures","dna_log:erasures","",true
note: "DNA_VIEW names \"nope\", which is no view of this store"
help[2]:
  unset DNA_VIEW
  dna view add <name> --by <your-identity>

$ DNA_VIEW=nope dna store copy backup.dna --by Ada
copy: backup.dna
note: "DNA_VIEW names \"nope\", which is no view of this store"
help[1]:
  unset DNA_VIEW
```

What `dna` alone shows of the views (R588):

```
$ DNA_VIEW=general dna
view: general (x/1)
views[3]{id,name,included_in,built_in}:
  x/1,general,"",true
  x/7,mission,"",""
  "dna_log:erasures","dna_log:erasures","",true
```

What was done (R1370, R1371):

```
$ dna log --limit 3 --view general
steps[3]{recorded_at,by,did,about,field,value,was,point}:
  "2026-12-28T19:51:02Z",Ada (x/3),added,groceries (x/36),null,Milk (x/38),null,x/40
  "2026-12-28T19:51:02Z",Ada (x/3),added,Milk (x/38),null,null,null,x/40
  "2026-12-28T19:49:49Z",Ben (x/5),corrected,Ann (x/8),city (x/9),Oslo,Rome,x/35
more: true
not_in_view: 4
help[2]:
  dna log --limit 3 --view general --cursor 'x/40_1798487462000000_e...31.32.f0e1'
  dna log --limit 3 --view general --all

$ dna log Ann --since 2026-12-29 --view general
steps: "0 steps about Ann since 2026-12-29 in general"

$ dna log --follow --only Ben --view general
{"point":"x/40"}
{"recorded_at":"2026-12-28T19:55:10Z","by":"x/5","did":"removed","about":"x/8","field":"x/9","value":null,"was":{"content":"Oslo"},"datum":"x/41","point":"x/42","names":{"x/5":"Ben","x/8":"Ann","x/9":"city"}}
```

What is gone, and what is not understood (R1369, R575, R581):

```
$ dna set add groceries --name Milk --view general
error: "`set` is now `list`"
cause: not-understood
help[1]:
  dna list change groceries --add Milk --view general

$ dna inbox --by Ada --view general
error: "`inbox` is gone: `datum search` finds each message that was to wait for somebody, also those that were answered already, and the inbox in the GUI has only those that still wait"
cause: not-understood
help[2]:
  dna datum search dna:awaits=@Ada --view general
  dna gui

$ dna datum show Ann --full --view general
error: "`--full` is gone: `--limit all` shows every row, `--no-truncate` cuts no text, and `--format json` has every field"
cause: not-understood
help[1]:
  dna datum show Ann --limit all --no-truncate --view general

$ DNA_FORMAT=xml dna list
error: "DNA_FORMAT names \"xml\", and the forms are toon, json, and text"
cause: not-understood
help[1]:
  unset DNA_FORMAT
```

The service, the GUI, and a request (R1373, R1372, R575):

```
$ dna service
store: /home/ada/.local/share/dna/store.dna
running: true
version: 0.1.0
newer_version: 0.2.0
help[1]:
  dna service stop

$ dna gui Ann --no-browser --view general
address: http://127.0.0.1:33179/open/3547...
note: "It opens the GUI once, within 5 minutes"

$ dna request '{"do":"lists","asked":{"view":"general"},"part":{"most":1}}'
lists[1]{list,name,items,by}:
  x/36,groceries,1,Ada (x/3)
```

## Open questions

- Q144: (kept open by the Council's choice, 2026-12-27) What does a command that does not say who acts tell in the moment in which the service of a moved store ends (R1184)? That took up to about 0.4 seconds when it was tried. In that time it says that the store has no view yet and offers `init`, or, when the log is left there, tells of the log. After that it says that the store was moved. No store is made by it. [dna#172](https://github.com/cyberuni/dna/issues/172) is about it.
- Q145: (kept open by the Council's choice, 2026-12-27) What does a command that does not say who acts tell when the file of a store and the file that tells how to reach its service were deleted, and the service still holds the lock (R1184)? It says that the store has no view yet and offers `init`, or, when the log is left there, tells of the log. `init` is refused as not reached. This is the state that reach#R572 calls a fault ([dna#166](https://github.com/cyberuni/dna/issues/166)). [dna#172](https://github.com/cyberuni/dna/issues/172) is about it.
- Q146: (kept open by the Council's choice, 2026-12-27) What does a command that does not say who acts tell in a folder that cannot be written (R1184)? It says that the store has no view yet and offers `init`, which is refused because no store can be kept there. [dna#172](https://github.com/cyberuni/dna/issues/172) is about it.
- Q147: (kept open by the Council's choice, 2026-12-27) Is it clear now when DNA makes the folder of the usual place, and in which cases `init` is offered and is then refused (R583, R1184)? R1184 was mended after the last round of 2026-12-27 (J51), and Q148 was named in both. No judge has read these words.
- Q148: (kept open by the Council's choice, 2026-12-27) What does a command that does not say who acts tell when no store is named, and the folder of the usual place is missing on a shared or network drive (R1184)? It says that the store has no view yet and offers `init`, which is refused because no store can be kept there. This was read in the code and not run. [dna#172](https://github.com/cyberuni/dna/issues/172) is about it.
- Q149: A datum and a view are both named `work`. The datum is then removed or renamed, or its alias is taken off, or the command is typed with a view that does not see the alias. `dna fact add work x=1` then writes on the view `work`. Is that right? R1241 says so: a name is looked up at the moment it is used, and two datums of one name behave this way today, so a rule for views alone would be a special rule. No text changes what it leads to when a store is brought to this version. The judge of the specs called this wrong behavior on 2026-12-27. The agent leading the work, not the owner, counted it as following the rule for names that is there. The owner has not seen it. It is assumed.
