---
metadata:
  ail: "0.1"
  ail.imports.dna-spec: https://github.com/cyberuni/dna/blob/main/spec.md
  ail.imports.store-fit: https://github.com/cyberuni/dna/blob/main/.research/dna-store-fit/conclusion.md
  ail.imports.plan: ../../../docs/plan.md
  ail.imports.docs-issue: https://github.com/cyberuni/dna/issues/41
  ail.imports.client-issue: https://github.com/cyberuni/dna/issues/38
  ail.imports.capture: ./capture/README.md
  ail.imports.decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
  ail.imports.commands: ./reach/commands/README.md
  ail.imports.datums: ./reach/datums/README.md
  ail.imports.facts: ./reach/facts/README.md
  ail.imports.views: ./reach/views/README.md
---

# DNA store

(assumed) Anyone who works with datums uses DNA as their store, wherever each datum lives.
  <!-- ail -->

## What

cynapse, cyber-truss, project-tracker, cyberfleet, and a "command center" built from them each need a place to keep
what they know and a way to find it again. Without one, each application keeps its own copies, a copy drifts the moment
the original changes, and the same GitHub issue, Asana task, or Linear ticket has a different identity in each. Nobody
can tell who said what, when, or why an answer changed.

DNA is that place. The [specification](../../../../../spec.md) is the authority on its model, and this spec does not
restate it. DNA has two stores (K9, K10). The meta-store holds what DNA knows about datums that live in other stores.
The native store holds datums that have no other home, such as the messages cynapse's agents use to communicate, which
the command center shows as threads and where the Council posts messages and gives directions.

This spec holds what every capability shares: one store that many processes use, the views in it, and what every way
into DNA owes its actor. Each capability has a spec of its own, listed under Use cases.

## Key terms

- **K1** (induced) Capability: something an actor can name and get from DNA, such as capturing, asking, or following what changes. Child specs are named by capability.
  <!-- ail sdd.from: 90048fd -->
- **K2** (induced) Datum, thing, fact, event, role, field, recording, correction, timeline, scope, include, question, state, latest, reading rule, type, set, view, schema, world time, and author time have the meanings the specification gives them.
  <!-- ail sdd.from: 90048fd -->
- **K3** (induced) Native datum: a datum with no other home, which the native store (K10) holds.
  <!-- ail sdd.from: 90048fd -->
- **K4** (induced) External datum: a datum that lives in another store, such as GitHub, Asana, or Linear. DNA holds only its identity, aliases, connections, and observations.
  <!-- ail sdd.from: 90048fd -->
- **K5** (induced) Alias: a text that leads to a datum, such as a transferred issue's old native ID or its readable identifier. A datum that connects the text, as `alias`, `of` another datum makes it lead there.
  <!-- ail sdd.from: 90048fd -->
- **K6** (induced) Version stamp: the version of the original that an observation names, so DNA can report the observation fresh, stale, or unknown.
  <!-- ail sdd.from: 90048fd -->
- **K7** (induced) Change feed: every capture, erasure, and drop in the order DNA recorded them, which an application reads from a point it names. The record that DNA makes of a copy (K35), and the withdrawal of that record, are captures too.
  <!-- ail sdd.from: 90048fd -->
- **K9** (directed) Meta-store: the store that holds identity, aliases, relations, and version-stamped cached content for external datums. The specification calls relations connections, and this cached content observations.
  <!-- ail sdd.from: 90048fd; sdd.decided-by: Council 2026-12-19 -->
- **K10** (directed) Native store: the store where an application keeps its own information as native datums (K3) that follow the DNA model.
  <!-- ail sdd.from: 90048fd; sdd.decided-by: Council 2026-12-19 -->
- **K11** (assumed) Confirmed: DNA has told the actor that its capture is kept.
  <!-- ail sdd.decided-by: decisions#D33 -->
- **K12** (assumed) Expected scale: a store of 10 million datums (K21), used by 32 processes on one machine.
  <!-- ail sdd.from: store-fit; sdd.decided-by: decisions#D13 -->
- **K13** (assumed) Reference machine: the machine the store-fit research measured on, a Ryzen 9 5900XT under WSL2, with the store on its local disk and nothing else running.
  <!-- ail sdd.from: store-fit -->
- **K14** (assumed) Point: a place in the change feed (K7): that of one change, or the beginning, before the first one. Following from a point gives what was recorded after it, and reading back from it gives what was recorded before it. Neither gives the change at the point.
  <!-- ail -->
- **K15** (assumed) View in use: the view an actor names in a question, an edit, or a drop. It says what is seen in the answer (K66), except to a question of the whole store (R12), and its schema how a field is read, what an edit means, and what may be dropped.
  <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#{D23, D221, D222} -->
- **K16** (assumed) Refused: nothing in the store changes, and the actor is told the cause.
  <!-- ail -->
- **K17** (assumed) Content: a text, a number, or true or false. A datum may also have no content.
  <!-- ail sdd.from: dna-spec -->
- **K18** (assumed) Counted: a datum is counted by a question when it was recorded by the point in author time that the question chose. A fact, an event, or a membership must also be in a scope the question chose, except that a correction, and a removal (ask#R1032), counts as one whatever its scope. Which view is asked changes nothing about what is counted (R12).
  <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#{D19, D20, D221, D233} -->
- **K19** (induced) Source of a fact: what its recording says it is from, or its author when the recording does not say. A replacement has the source of the fact it replaced, unless its own recording says what it is from.
  <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#{D35, D37} -->
- **K21** (directed) Scale: a store of 10 million datums is the least DNA must serve well, and not a ceiling. An application may keep information in very small facts and build a knowledge network from them.
  <!-- ail sdd.decided-by: Council 2026-12-22 -->
- **K22** (assumed) Step: going between two datums that are joined, in either direction. A question names each way of being joined that it may use: a role, in which one datum connects the other; a field, whose fact joins its thing and its value; or a pair of roles, in which a third datum, such as an event or a membership, connects the two.
  <!-- ail sdd.from: dna-spec -->
- **K23** (directed) Value: what a fact says of its field, as its content or as the datum it connects in the role `value`. Each value is given by a datum of its own, the fact, attached to a thing, and the thing keeps its identity when a value is corrected.
  <!-- ail sdd.decided-by: decisions#D36 -->
- **K24** (assumed) Corrected: a datum that withdraws or replaces another corrects it. One that replaces another also stands in its place, and corrects all that that one corrected, also once that one is withdrawn. A datum is corrected, for a question, while a counted correction of it is not itself corrected. So a correction that is withdrawn corrects nothing by itself any more, and withdrawing one that was itself replaced changes nothing: when B replaces A, and C replaces B, only C is left, also once B is withdrawn. What is said of a correction is said of that datum, and is not moved to what it replaced when it is withdrawn.
  <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#{D35, D37} -->
- **K25** (assumed) Recorded order: the order in which DNA recorded captures and, within one capture, the order in which the actor gave its datums.
  <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D37 -->
- **K26** (directed) Suggesting program: a program that suggests connections. How it records a suggestion is up to the application. For a guess that two datums are the same, a weak connection fits, a fact such as "may be the same as", and not a merge. A merge holds in the whole store, whoever recorded it (R1203).
  <!-- ail sdd.decided-by: Council 2026-12-22, Council 2026-12-28, decisions#{D42, D231} -->
- **K27** (induced) Service: the one process on a machine that has the files of a store open and answers every request to it.
  <!-- ail sdd.from: UC1; sdd.decided-by: decisions#D32 -->
- **K28** (assumed) Key: a secret that a service makes when it starts, and that a request must carry to be answered.
  <!-- ail sdd.decided-by: decisions#D32 -->
- **K29** (assumed) Page of the GUI: what one address of the GUI shows, with everything that decides it: the datum or the list, the view in use, and the four settings of a question.
  <!-- ail sdd.from: dna-spec -->
- **K30** (assumed) Thread: a set by list whose members are read in order, as messages, and that has, among the last 100 of its members in the order of the set, at least one with a fact in the field `text` of the starting vocabulary. Every member of a thread is a message. What it says is that fact, or its own content where it has none.
  <!-- ail sdd.from: dna-spec -->
- **K31** (assumed) Direction: a message to which its author attached a type that says agents are to act on it.
  <!-- ail sdd.from: dna-spec, A5.5 -->
- **K32** (assumed) Continuation: what a part of an answer gives so that the next part goes on where it ended.
  <!-- ail sdd.decided-by: decisions#D57 -->
- **K33** (assumed) Of a scope: a datum is of each scope that it names, and a replacement that names none is of the scopes of what it replaced. A correction or a removal (ask#R1032) that is no fact is of every scope. Any other datum that names no scope is of none, such as an alias or a recording. A question about no scope asks for the datums that are of none, and for those corrections and removals.
  <!-- ail sdd.from: dna-spec -->
- **K34** (assumed) Attached alias: an alias is attached to a datum while a counted, uncorrected datum connects the text, as `alias`, `of` the datum, and holds at the chosen world time, read on the timeline of dates. The scope that the alias names does not matter.
  <!-- ail sdd.from: dna-spec -->
- **K35** (assumed) Copy: a file that DNA made from a store when an actor asked for it, with everything that was recorded in the store up to the record of that copy, and nothing later. It is a store itself. A copy is finished at the moment it is at its place, which happens in one step. Until then DNA controls the file it writes for it. From then on, or while the disk with an unfinished one cannot be reached, it is not a file that DNA controls for the store it was made from.
  <!-- ail sdd.decided-by: decisions#{D70, D71} -->
- **K36** (assumed) Wait: a fact about a message in the field `awaits` of the starting vocabulary, with a person as its value. The message waits for that person while the wait is counted, is not corrected, and holds at the chosen world time (ask#R258), no message that is counted, is not corrected, holds then too, and was captured by that person connects it in the role `answers`, and no fact in the field `dealt_with` that is counted, is not corrected, and holds then too is about that wait. An answer or such a fact that is withdrawn or removed (ask#R1032) brings the wait back. An answer that anyone else captured leaves the wait, and only for whether that person captured the answer do datums that counted, uncorrected merges join count as one person (ask#R910). A message can wait for several people, each by a wait of its own, and by the default rule (ask#R216) a later wait ends an earlier one only when it follows it.
  <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#{D89, D120, D124} -->
- **K37** (assumed) Reading mark: a fact about a thread in the field `read_to` of the starting vocabulary, whose author is the person who read and whose value is a message of the thread. A message of a thread is unread for a person when the person is not its author, and either the person has no reading mark in that thread, or the message comes after the place that ask#R298 gives to the message that the mark of that person recorded last, among those counted and not corrected, names. The messages of merged threads are listed thread by thread (ask#R1393). There one comes after the named one when it was first put on one of these threads later (K25), and the last 100 of K30 are those put there last.
  <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D89 -->
- **K38** (assumed) Kept answer: a datum that names, in the role `derived_from`, what it was worked out from, such as a summary, an index entry, or a conclusion. A replacement that names nothing in that role is one when what it replaced is.
  <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#{D93, D95} -->
- **K39** (assumed) Source of a kept answer: a datum that a kept answer names in the role `derived_from`. A source that connects a thing in the role `of`, and is neither an alias nor a merge, is a reading. It stands for what holds for that thing, or, when it names one in the role `part`, for one field of it or for what connects it in one role.
  <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D94 -->
- **K40** (assumed) Moment read: the moment as of which a source was read. A reading, or else the kept answer, names it in the role `seen_at`, as a point (K14) or a date. When neither does, it is the capture of the kept answer. The capture that holds the kept answer, and those of the answers it replaced (K38), always count as read, so an answer is no news about the field or the set that it is kept in.
  <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D95 -->
- **K41** (assumed) Gives: a source that is a fact gives itself while it stands in the state of its field, or counts in the total of a sum. A reading gives the state of its field, or the datums that connect the thing in its role. Any other source gives itself, the state of each of its fields, and its memberships when it is a set, without what derive#R812 leaves out.
  <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D94 -->
- **K42** (assumed) Installed program: a DNA that the install command put on the machine, with the versions that an update put there after it. A DNA that came any other way, such as through cargo, is not one.
  <!-- ail sdd.decided-by: decisions#D106 -->
- **K43** (assumed) Current program: the DNA from which a service is started. For a process of the installed program (K42), it is the version that is the current one of that install at that moment, whatever version the process itself runs. For any other process, it is the file that is at that moment at the place from which the process was started.
  <!-- ail sdd.decided-by: decisions#D106 -->
- **K44** (assumed) Protocol number: a number for what a program and a service say to each other. It is not the version of DNA, and rises only when what they say changes. The program here is what sends a request: the command line, the endpoint for agents, or the client for TypeScript. A program and a service each have such a number, and each know the lowest number of the other that they can work with. One whose number is below that is too old for the other. A service that tells no number is too old for every program, and a program that tells none is never too old for a service.
  <!-- ail sdd.decided-by: decisions#D107 -->
- **K45** (assumed) Supported system: Linux on an x64 or an arm64 processor, on its own or under WSL2; or a supported macOS (K48).
  <!-- ail sdd.decided-by: decisions#{D108, D116} -->
- **K46** (assumed) Place for DNA: the one place in the home folder of a person where the install command puts the name `dna`, which leads to the current version of the installed program (K42).
  <!-- ail sdd.decided-by: decisions#D106 -->
- **K47** (assumed) Offered: a version is offered once the install command and an update can get it. The release of a version is the work that leads to that.
  <!-- ail sdd.decided-by: decisions#{D108, D111} -->
- **K48** (approved) Supported macOS: macOS 15 or later, on an Apple (arm64) or an Intel (x64) processor.
  <!-- ail sdd.decided-by: decisions#D116, Council 2026-12-23 -->
- **K49** (assumed) Mention: a fact about a message in the field `mentions` of the starting vocabulary, with a participant as its value, such as a person or an agent. It says that whoever captured it takes the message to refer to that participant. A message can have none, one, or many, each a fact of its own. It is no wait (K36).
  <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D119 -->
- **K50** (assumed) Page of the website: one page of the documentation website of DNA, with its title and its description.
  <!-- ail sdd.from: docs-issue; sdd.decided-by: decisions#D126 -->
- **K51** (assumed) Topic: the name of a page of the website (K50) on the command line. It is the path of the page on the website, without the address of the site and without slashes at its ends, such as `using/command-line`.
  <!-- ail sdd.from: docs-issue; sdd.decided-by: decisions#D126 -->
- **K52** (assumed) Help: what the command line prints when it is asked how to use `dna`, a group, or a command, with `--help`.
  <!-- ail sdd.from: docs-issue; sdd.decided-by: decisions#D126 -->
- **K55** (assumed) Word: what a question reads a text by. A text is first put in one form: decomposed by Unicode compatibility (NFKD), without the marks U+0300 to U+036F, each letter as the small form of its capital form wherever it stands (σ and ς are one, ß is ss), then composed (NFC). So `CAFÉ` is `cafe`, and か and が stay two. A word is a longest run of letters and numbers (Unicode L and N) with the marks (M) that follow them. Anything else ends it, such as `_`, an apostrophe, or an emoji: `cyberuni/dna#12` has three, and an emoji alone has none. A word also ends where characters of the scripts Han, Hiragana, Katakana (with ー), Thai, Lao, Khmer, and Myanmar meet others: `東京DNA会議` has three. What is asked for is split the same way. A text holds a word asked for when one of its words begins with it (`starters` holds `start`, `sourdough` does not hold `dough`) or, in those scripts, has it anywhere: 東京で会議室 holds 会議, and 会議、室 does not hold 会議室. The words may stand in any order.
  <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D127 -->
- **K58** (assumed) Client: the package for TypeScript and JavaScript through which an application asks DNA (reach#UC21).
  <!-- ail sdd.from: client-issue; sdd.decided-by: decisions#D130 -->
- **K59** (assumed) Published: a version of the client (K58) is published once the npm registry gives it, with the client in it, to anyone who asks for it.
  <!-- ail sdd.from: client-issue; sdd.decided-by: decisions#D131 -->
- **K60** (assumed) Removed: a datum that is no fact is removed, for a question, while a counted removal (ask#R1032) names it, or one that it replaced, is not removed itself, and is in effect. A removal is in effect as far as the timeline of dates goes, also for a question about a story. Where the question asks about a point of a story, a removal is in effect once it was recorded. Of datums that are merged, each is removed by itself when a removal names it (ask#R1140), and the whole of them is removed only when each is. The word is used for a fact in the sense of ask#R1032. Something is brought back when every removal of it is removed. What ask#R1147 says of a removed view comes on top of this. What was erased as a whole is removed as forget#R1162 says.
  <!-- ail sdd.decided-by: decisions#{D151, D222} -->
- **K61** (assumed) Moment that is asked about: the point up to which the question takes in what was recorded, with its world time. What is in a view at that moment, and what is seen there, K62 to K72 say. For that, what is corrected (K24), removed (K60), or merged is so by what everybody recorded. Whether an entry is removed, what a view says (K72), and a membership of no scope are read on the timeline of dates: at the date that the question names, or else at the present. A point of a story is no such date. So a question that names only that reads them at the present too. What starts or ends at such a point holds at no date (ask#R223). For a removal this is in place of what K60 says of a point of a story. What a view says is read so whatever its scope is, and whatever scope the question asks about. A membership of a scope is regarded only in a question about that scope, and is read on the timeline of that one, when it is asked what is on a list (R1206). What it brings in as an entry does not depend on that (K64). In a question about several scopes, the memberships of all of them are regarded together. What follows a membership ends it as ask#R972 has it, and what follows something that a view says ends that as ask#R972 has it for an alias. When a datum replaced several, only what follows the one that it names first ends it. Something that a view says also ends when it is removed.
  <!-- ail sdd.decided-by: decisions#{D165, D221, D233} -->
- **K73** (assumed) Views in short, which K62 to K72 spell out: a list has on it whatever was put there. A view has in it what was recorded in it and what that is about, what is on it as a list, what it includes, and what the included lists and views have. What it takes out is gone, with all that came only through that, until it includes that very thing again, or no longer says that it is out. A view that is included gives exactly what it has. So what it takes out is gone as well for each view that has it only from this one, and not for a view that has it by a word of its own. Nothing is in a view only because views in a circle have it from each other. A view takes out things by name only, and never whatever is in another view. No word of a view depends on whether its author is in the view, but for what an older DNA recorded (R1255, R1273).
  <!-- ail sdd.decided-by: decisions#{D165, D168, D173, D221, D224} -->
- **K62** (assumed) Key: a datum that another one names in a role that says what the other one is about. These roles are `subject`, `field`, `set`, `member`, `typed`, and `view`, and also `of` in an alias and in a merge, which name something as `alias` or as `duplicate`. Only in a datum that names nothing in one of these, they are `replaces`, `withdraws`, `confirms`, and `removes`. What a datum names in any other role is no key of it, such as the value, cause, scope, times, and sources of a fact, the text of an alias, the type that a typing gives, and the author and the view of a recording and what it recorded.
  <!-- ail sdd.decided-by: decisions#{D165, D166} -->
- **K63** (assumed) Thing and saying: a datum with a key (K62) is a saying about its keys. Any other datum is a thing. A saying leads somewhere when each of its keys is a thing or leads somewhere. Where its keys are in the roles `replaces`, `withdraws`, `confirms`, or `removes`, one such key is enough. Of its keys in the role `member` one is enough too, beside each of the others. What a saying is about in the end are its keys that are things, and what its keys that lead somewhere are about in the end. A saying that leads nowhere is about nothing in the end, such as two of one capture that are only about each other.
  <!-- ail sdd.decided-by: decisions#{D165, D166} -->
- **K64** (assumed) Brought in: a recording, and each datum that it recorded, is an entry of the view that the recording names. That is one view at most, and it never changes. A datum that replaces an entry is an entry of that view too. An entry that is corrected or removed at the moment that is asked about brings in nothing. Each other one that was recorded by then brings in what it is about in the end (K63) when all that it says in the roles of K62 is taken as its keys, or itself when it is a thing, but not what it is about only by a way through the role `withdraws` or `removes`. For what an entry brings in, it does not matter whether it has started or ended, what follows it, and which scope it has. A datum names what its own links lead to. It says what it names, and, when it replaces another, also what that one says in each role in which it names nothing itself. In the role `replaces` it says only what was there before any correction, such as the first form of a note, when that is a thing. When a datum replaces several, it says this for each apart, and as an entry in place of another one only what it says for that one. What an older DNA recorded names no view, and R1255 says of which views it is an entry, and at which moments.
  <!-- ail sdd.decided-by: decisions#{D165, D166, D167, D224} -->
- **K65** (assumed) In a view: a thing is in a view when a link of the view (K67) leads to it, or to a datum that it is merged with. A view is always in itself, and each word of the starting vocabulary is in every view.
  <!-- ail sdd.decided-by: decisions#{D165, D166, D167, D168} -->
- **K66** (assumed) Seen: a thing is seen in a view while it is in the view (K65). A saying is seen there by what it names (K64): while so many of its keys are seen as it needs to lead somewhere (K63): each of them, or one where one is enough. What it only says from the one that it replaced is not needed for this. Of the members that a membership names, only those are shown that are seen. A saying that leads nowhere is never seen, unless a question names it by its identity (R12). What a saying names in a role that is no key, such as the value of a fact, is shown by its name, and is not in the view by that. An alias that is seen is told as ask#R1390 has it. A datum that is seen is shown with who recorded it, when, from what, and why, also where its recording is not seen. Whether a saying still holds, or a thing was removed, is another question, which the view does not decide. So a removed thing can be in a view, and is not shown by that alone.
  <!-- ail sdd.decided-by: decisions#{D165, D166, D168, D301} -->
- **K67** (assumed) Links of a view: a view has a link to each thing that is brought in there, or in a view that it is one with (K64, K69), to each datum that is on it as a list, and to each datum that it includes. It also has the links of each of these datums (K68), and those of each view that it includes.
  <!-- ail sdd.decided-by: decisions#{D165, D168} -->
- **K68** (assumed) Included: a view that is included gives only itself and its links (K67). Any other datum that a view includes has a link to each thing that it, and all that it is one with (K69), would bring in as entries (K64). Unlike there, what these withdraw or remove is brought in here too, so an included removal of a fact about Tom gives Tom. A list also has one to each datum on it, which is each member that a membership names together with that list (K61), and that one has the links of an included datum too, but none to what is on it or in it. So a view on a list gives only itself. It is the same for what is on a view as a list. What is only brought in has no links, so it leads no further.
  <!-- ail sdd.decided-by: decisions#{D165, D166, D167} -->
- **K69** (assumed) As it is now: what a view includes or takes out, a list, and a view are each meant as they are at the moment that is asked about. A datum and each in whose place it stands (K24) are one while it is not withdrawn, and so are the datums that a merge names. Two that are each one with a third are one too, such as two corrections of the same list. What was recorded in one of these, what is on one of them, what a view includes or takes out by naming one of them, and what one of them includes or takes out as a view is so for all of them. What is corrected (K24) or removed (K60) gives a view nothing, neither when the view includes it nor when it is on an included list or on the view itself, unless something that it is one with is still there. What was recorded in the view about it does not come through it, and still brings it in (K64). A question about a removed view itself is still told what is in it (R1211), and what history shows is said in R1202.
  <!-- ail sdd.decided-by: decisions#D169 -->
- **K70** (assumed) Taken out: a view drops each link from or to what it takes out, which is all that is one with that (K69), and then each link that it no longer leads to, over one link or several. This is worked out apart for each thing that a question asks about, and a view that takes out that thing has no links then. A saying that is taken out is still seen while what it is about is in the view (K66). So an alias whose text is taken out is still told, as ask#R1390 has it. To take out the view itself, or a word of the starting vocabulary, changes nothing.
  <!-- ail sdd.decided-by: decisions#{D168, D301} -->
- **K71** (assumed) Circles: views can include each other. What they have then (K73) are the fewest links for which K67 to K70 hold.
  <!-- ail sdd.decided-by: decisions#{D165, D168} -->
- **K72** (assumed) Last word: what a view says is what each datum says of it that says this view in the role `view` (K64), whoever recorded it, and in whichever view, while it holds. When a correction names something to include or to take out, it says only that, and nothing of what the one before it said to include and to take out. What a view said last of something decides whether it includes that or takes it out. Each thing that a datum says has a place in the recorded order (K25). It is the place of the datum itself. But what a correction says for one that it names in the role `replaces` (K64) has the place of what that one says, when that one says this view too. That one can be a correction as well, and then the same holds for it, back to the first. So a datum can say the same thing at several places, such as when it names one thing to include in place of several that were said before. Then the last of these places decides. Of two datums that say something at the same place the one recorded last decides, and one that says both there takes out.
  <!-- ail sdd.decided-by: decisions#{D167, D168} -->
- **K74** (assumed) Word of DNA: a datum of the starting vocabulary. Its name begins with the prefix of the store that it is in, `dna:` or `dna_log:` (R1279), such as `dna:from`, and has `_` where a space would be, such as `dna:read_to`. That is how it is typed and shown as a datum or a field, also in a request of a program. No word is plain, so `name` typed as a field is a field of the person. Where a part of a request or of an answer is there for DNA's own words, it has them without the prefix, and with the `_` too: the roles in `connects`, such as `by` and `from`, a reading rule such as `every`, and what an edit means, such as `happened`. A role that is no word is given there by its identity. These specs leave the prefix out too.
  <!-- ail sdd.decided-by: decisions#{D227, D228, D251} -->
- **K75** (assumed) Name of a field: what follows `field:` in an alias that begins so, in whatever letter case. DNA finds a field by it (commands#R880). It fits when it is one letter from A to Z, in upper or lower case, and after it any number of such letters, digits from 0 to 9, `_`, and `-`, such as `due_date`. An identity, by which a field can be typed too, is no name.
  <!-- ail sdd.decided-by: decisions#D250 -->
- **K85** (assumed) Field: a word of DNA (K74), a datum to which an alias that begins with `field:` is attached (K34), or a datum that some datum names as a field or reads by a rule, in any scope and by whoever recorded it. So one that nobody used yet is a field too.
  <!-- ail sdd.decided-by: decisions#{D123, D275} -->
- **K86** (assumed) List: a thing of which a datum says that it is one, or that has something on it. What says so connects the thing as `typed` and the word `dna:set` as `type`. It says so only while it is counted, is not corrected, and is not removed. Something is on it while a membership names it as the set in a scope that is asked about (ask#R243). So what is a list only in one story is one there, and is none when no scope is asked about. So a list on which nothing was put yet is a list, and so is each thing with members that an older DNA recorded. A set is the same thing: a command calls it a list.
- **K87** (assumed) Step: one thing that somebody did to a store, such as to say one fact, to put one thing on a list, or to remove one datum. One change of the change feed (K7) holds one step or several, in the order of its datums, and all have the point (K14) of that change.
- **K88** (assumed) Merged group: all datums that are one by merges. A merge joins what it names as `duplicate` and as `of`. It does so for a question while it is counted, is not corrected (K24), and was neither erased as a whole nor dropped, whatever its scope, start, and end are (N36). The group of a datum is the smallest one that has, with each datum in it, all that a merge joins to that. A datum that no merge joins is a group by itself.
  <!-- ail sdd.decided-by: decisions#{D302, D306, D311} -->
- **K89** (assumed) The one that stands for all: the datum that the merge of the group (K88) recorded last (K25) names as `of`, the first when it names several. When that datum was removed, corrected, erased as a whole, or dropped, the merge recorded before that one decides, and so on, and when none is left, it is the first recorded of those that are there. When none is there, all count again. The others follow it in the recorded order, and that is the order of the group. At one moment it is the same in every answer and in every view, whichever of the group is asked about.
  <!-- ail sdd.decided-by: decisions#{D302, D303, D306} -->

## Goals

- **G1** (induced) An application keeps a datum in DNA and finds it again by identity, alias, connection, or set membership.
  <!-- ail sdd.from: 90048fd -->
- **G2** (induced) An application connects datums that live in other stores to DNA, and sees the same datum under one identity however many stores or aliases it has.
  <!-- ail sdd.from: 90048fd -->
- **G3** (induced) An application learns what changed since a point it names, and whether an observation or a kept answer is fresh, stale, or unknown.
  <!-- ail sdd.from: 90048fd -->
- **G4** (induced) Several applications share one DNA store, each with its own view schema.
  <!-- ail sdd.from: 90048fd -->
- **G5** (tentative) An application writes changes to a datum that lives in GitHub, Asana, or Linear through DNA, and the change lands in that store, which stays the datum's home.
  <!-- ail sdd.from: 90048fd; sdd.decided-by: Council 2026-12-19 -->

## Non-goals

- **N1** (induced) Choosing the database, the implementation language, or the build.
  <!-- ail sdd.from: 90048fd -->
- **N2** (directed) Separate packages or separate specs for the store, the command line, the service, or an endpoint for programs. They are ways into one package, `packages/dna`, and belong under Entry points of use cases.
  <!-- ail sdd.from: 90048fd -->
- **N3** (induced) Claims, routing, and assignment of work. These stay in the applications.
  <!-- ail sdd.from: 90048fd -->
- **N4** (induced) Replacing the external stores. DNA does not become the home of an issue that GitHub, Asana, or Linear owns.
  <!-- ail sdd.from: 90048fd -->
- **N5** (induced) Defining any application's view schema. Each application owns its own. UC2 says what a schema can hold.
  <!-- ail sdd.from: 90048fd -->
- **N7** (approved) The spec is one for the whole DNA system, split into child specs by capability once the use cases settle (K1), never by delivery.
  <!-- ail sdd.from: 90048fd -->
- **N8** (assumed) Moving an application's existing data into DNA.
  <!-- ail sdd.from: 90048fd -->
- **N9** (induced) Settling change across cyber-truss artifact-sets: its criteria, their join, and its controllers stay in cyber-truss.
  <!-- ail sdd.from: 90048fd -->
- **N10** (induced) Settling the model's own open questions, such as finding duplicates, shared names beyond the starting vocabulary, erasing connections, proof of author, and conflicting orders of world time. The specification owns them.
  <!-- ail sdd.from: 90048fd -->
- **N11** (directed) Sharing one store between machines. A store belongs to one machine for now, and sharing is designed before anyone relies on two.
  <!-- ail sdd.from: store-fit; sdd.decided-by: Council 2026-12-22, decisions#D42 -->
- **N12** (induced) Showing that an author is who it says. DNA records the author it is given and takes it on trust.
  <!-- ail sdd.from: dna-spec -->
- **N13** (assumed) Controlling who may read. Everyone who can reach a store can read all of it.
  <!-- ail sdd.from: dna-spec -->
- **N15** (assumed) Keeping files, such as images, as content.
  <!-- ail -->
- **N16** (assumed) Removing erased content from copies (K35), and from copies DNA did not make, such as disk snapshots. An erasure names the copies that the store asked has a record of (forget#R430), and the person erases there.
  <!-- ail sdd.from: store-fit -->
- **N17** (directed) Keeping drafts. What is typed is not in DNA until it is captured, and an application chooses that moment.
  <!-- ail sdd.decided-by: decisions#D36 -->
- **N18** (directed) Refreshing what DNA saw in other stores. DNA will do that itself, as a later capability. Until then it is to report only what is stale, which the later capability for kept answers and staleness specifies.
  <!-- ail sdd.decided-by: Council 2026-12-22, decisions#D42 -->
- **N19** (directed) Storing a token for another store. DNA uses the access that the person running it already has.
  <!-- ail sdd.decided-by: Council 2026-12-22, decisions#D42 -->
- **N20** (directed) Deciding who may read a connection. When contexts come with outside stores, a connection is readable only by someone who may read everything it connects.
  <!-- ail sdd.decided-by: Council 2026-12-22, decisions#D42 -->
- **N21** (assumed) Editing, correcting, erasing, dropping, and setting up a view in the GUI. A person reads and posts there, marks what they have read or dealt with, and does the rest at another entry point.
  <!-- ail -->
- **N22** (assumed) Listing in a schema which types, fields, and roles the view uses. The specification has it, and it comes as a later capability. Until then a schema holds what UC2 names, a field in it only by its rule, its edits, or its dropping, and anything else can be captured without being listed (R17).
  <!-- ail sdd.from: dna-spec -->
- **N23** (assumed) Making a copy (K35) through the endpoint for agents or the GUI, making copies that nobody asked for, and bringing what was captured in a copy back into the store it was made from.
  <!-- ail sdd.decided-by: decisions#{D70, D72} -->
- **N24** (assumed) Keeping identities apart when someone duplicates by hand the files of a store, or of a copy to which a request was already sent. Making a copy (K35) is the way that keeps them apart.
  <!-- ail sdd.decided-by: decisions#D70 -->
- **N26** (assumed) Installing DNA through a package manager, such as Homebrew or npm. A DNA that came through one is not changed by an update (install#R858).
  <!-- ail sdd.decided-by: decisions#D101 -->
- **N27** (assumed) Installing DNA by the install command on Windows, until DNA was tried there.
  <!-- ail sdd.decided-by: decisions#{D108, D116} -->
- **N28** (assumed) A command to go back to an older version of DNA.
  <!-- ail sdd.decided-by: decisions#D109 -->
- **N29** (assumed) Finding out that someone else took over a release of DNA, such as by a signature. The check of a download finds one that is broken.
  <!-- ail sdd.decided-by: decisions#D108 -->
- **N30** (assumed) Updating DNA, or looking for a newer version, when nobody asked for it.
  <!-- ail sdd.decided-by: decisions#D108 -->
- **N31** (assumed) A command that removes DNA from a machine.
  <!-- ail -->
- **N32** (assumed) Installing or updating DNA, and controlling a service, through the endpoint for agents or the GUI.
  <!-- ail -->
- **N33** (assumed) Installing a version of DNA that the person chooses, or a preview. The install command and an update take the newest one.
  <!-- ail sdd.decided-by: decisions#D114 -->
- **N34** (assumed) Choosing the place for DNA (K46), or installing DNA once for every user of a machine.
  <!-- ail sdd.decided-by: decisions#D106 -->
- **N35** (assumed) Finding out whom a name in a text means, and telling somebody that a message mentions them (K49). The app that captures the message knows the first, and an app that asks or follows can do the second.
  <!-- ail sdd.decided-by: decisions#D119 -->
- **N36** (assumed) A merge that is known only from a point on, such as from chapter 11, so that a question about chapter 9 still has two. The owner wants it, and it comes after 0.2.0. Until then a merge that names a start joins at every point, as before.
  <!-- ail sdd.decided-by: decisions#D311 -->

<a id="actors-and-goals"></a>

## Actors

The goals of an actor are under it.

- **A1** (directed) cynapse, an application on DNA.
  - **A1.1** (directed) Keep the messages its agents use to communicate in the native store, ordered per subject datum, with edits to a body recorded (Q6).
    <!-- ail sdd.from: 90048fd; sdd.decided-by: Council 2026-12-19 -->
  - **A1.2** (induced) List work by state, as threads.
    <!-- ail sdd.from: 90048fd -->
  <!-- ail sdd.from: 90048fd -->
- **A2** (directed) cyber-truss, an application on DNA.
  - **A2.1** (induced) Group artifacts into sets by list, by rule, or frozen by hash.
    <!-- ail sdd.from: 90048fd -->
  - **A2.2** (induced) Learn which artifacts a change reaches, and which observations are stale by version stamp.
    <!-- ail sdd.from: 90048fd -->
  <!-- ail sdd.from: 90048fd -->
- **A3** (directed) project-tracker, an application on DNA.
  - **A3.1** (induced) Refer to issues, epics, and initiatives in GitHub, Asana, or Linear under one identity, with aliases kept on transfer.
    <!-- ail sdd.from: 90048fd -->
  - **A3.2** (induced) Connect datums across stores, and record status and assignment changes as world-time events.
    <!-- ail sdd.from: 90048fd -->
  <!-- ail sdd.from: 90048fd -->
- **A4** (directed) cyberfleet, an application on DNA.
  - **A4.1** (induced) Read the ready work, with its states and relations, from DNA while claims and routing stay with it.
    <!-- ail sdd.from: 90048fd -->
  <!-- ail sdd.from: 90048fd -->
- **A5** (directed) The command center, the software factory built from cynapse, cyber-truss, project-tracker, and cyberfleet.
  - **A5.1** (induced) Serve several views from one store, each with its own view schema.
    <!-- ail sdd.from: 90048fd -->
  - **A5.2** (induced) Show pending and ongoing work across projects, kept current from the change feed.
    <!-- ail sdd.from: 90048fd -->
  - **A5.3** (induced) Take a new idea in as a datum connected to a project.
    <!-- ail sdd.from: 90048fd -->
  - **A5.4** (directed) Show ongoing threads from the messages cynapse keeps in the native store.
    <!-- ail sdd.from: 90048fd; sdd.decided-by: Council 2026-12-19 -->
  - **A5.5** (directed) Let the Council post its own messages and give directions on a thread.
    <!-- ail sdd.from: 90048fd; sdd.decided-by: Council 2026-12-19 -->
  <!-- ail sdd.from: 90048fd -->
- **A6** (tentative) A person or a program that works with datums directly, without an application between.
  - **A6.1** (tentative) Inspect what an application stored, and correct a datum.
    <!-- ail sdd.from: 90048fd -->
  <!-- ail sdd.from: 90048fd; sdd.decided-by: Council 2026-12-19 -->
- **A7** (induced) The owner of an external store, who never invokes DNA and is affected by what it observes and connects.
  - **A7.1** (induced) Keep the external store the home of its datums, with DNA's observation never taken for the original.
    <!-- ail sdd.from: 90048fd -->
  <!-- ail sdd.from: 90048fd -->
- **A8** (directed) The Council, the person who owns the work, reaching DNA through the command center.
  - **A8.1** (directed) Post its own messages into the agents' threads and give directions, and see them kept beside the agents' messages.
    <!-- ail sdd.from: 90048fd; sdd.decided-by: Council 2026-12-19 -->
  <!-- ail sdd.from: 90048fd; sdd.decided-by: Council 2026-12-19 -->
- **A9** (induced) The person who runs the store.
  - **A9.1** (induced) Have every agent on the machine use the store, with nothing to start or look after.
    <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D32 -->
  - **A9.2** (induced) Remove a pasted secret for good.
    <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D25 -->
  - **A9.3** (induced) Keep replaced facts from piling up.
    <!-- ail sdd.from: dna-spec -->
  - **A9.4** (assumed) Keep other users of the machine, other machines, and web pages out of the store.
    <!-- ail sdd.decided-by: decisions#D32 -->
  - **A9.5** (assumed) Have what the store held after its files are lost or damaged, or after a mistake.
    <!-- ail sdd.decided-by: decisions#D70 -->
  - **A9.6** (induced) Have a DNA that works and is current, without the tools for building it.
    <!-- ail sdd.decided-by: decisions#D101 -->
  - **A9.7** (induced) Know whether the service of a store runs and is current, and have it stop or start anew when needed.
    <!-- ail sdd.decided-by: decisions#{D107, D110} -->
  <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D32 -->
- **A10** (induced) A fiction writer, through a writing application.
  - **A10.1** (induced) Keep characters, relationships, and events for many stories, and ask who a character is at a point in one of them.
    <!-- ail sdd.from: plan; sdd.decided-by: decisions#D11 -->
  <!-- ail sdd.from: plan; sdd.decided-by: decisions#D11 -->
- **A11** (induced) A person or an agent that uses DNA as memory.
  - **A11.1** (induced) Record a fact, who said it, and why.
    <!-- ail sdd.from: plan; sdd.decided-by: decisions#D11 -->
  - **A11.2** (induced) Ask what is believed now, what was believed at an earlier moment, and what disagrees.
    <!-- ail sdd.from: plan; sdd.decided-by: decisions#D11 -->
  - **A11.3** (assumed) Learn how to use the DNA that is installed, so that what it is told fits that version.
    <!-- ail sdd.from: docs-issue; sdd.decided-by: decisions#D126 -->
  <!-- ail sdd.from: plan; sdd.decided-by: decisions#D11 -->
- **A12** (assumed) Someone whose private information was captured, who never invokes DNA.
  - **A12.1** (assumed) Have the information gone once it was erased.
    <!-- ail sdd.from: dna-spec -->
  <!-- ail sdd.from: dna-spec -->
- **A13** (tentative) An application that builds a knowledge network from very small facts.
  - **A13.1** (induced) Learn what lies several steps away from a datum, and how it is reached.
    <!-- ail sdd.from: K21 -->
  <!-- ail sdd.decided-by: Council 2026-12-22 -->
- **A14** (induced) The owner of DNA, who decides when a version of it, or of its client (K58), is offered.
  - **A14.1** (assumed) Give people a version that was shown to work on their system, at a moment the owner chose.
    <!-- ail sdd.decided-by: decisions#{D101, D108, D111} -->
  <!-- ail sdd.decided-by: decisions#{D101, D111} -->

## Use cases

| Child | Outcome | Use cases |
| --- | --- | --- |
| [capture](capture/README.md) | Whatever an actor captures stays in DNA as it was captured. | UC3 to UC5 |
| [ask](ask/README.md) | An actor learns what holds, as of any moment it names. | UC6 to UC11, UC15, UC31, UC45, UC48, UC49 |
| [follow](follow/README.md) | An application sees every change to the store once, in order. | UC12, UC16 |
| [derive](derive/README.md) | An actor learns which of the answers it kept a change has reached. | UC34, UC35, UC50 |
| [forget](forget/README.md) | What must go leaves DNA without a silent gap. | UC13, UC14 |
| [reach](reach/README.md) | The programs and people of one user, and only they, reach a store that nobody has to look after. | UC17 to UC22, UC36, UC40 |
| [browse](browse/README.md) | People work with what a store holds without writing requests. | UC23 to UC28, UC33 |
| [copy](copy/README.md) | What a store holds outlives its files, in a copy that is itself a store. | UC29, UC30, UC32 |
| [install](install/README.md) | Whoever uses DNA has what they need of it, ready to use, without the tools for building it. | UC37 to UC39, UC46, UC47 |
| [teach](teach/README.md) | A person or an agent learns from the installed DNA how to use it, in words that fit that version. | UC41 to UC43 |

Later work, with no criteria here. Each becomes a child spec of its own before it is built.

| Later capability | What an actor will get | Goals it serves |
| --- | --- | --- |
| Sets by rule, frozen sets, and kept questions | Members picked by a question, a set fixed as it was, and a question that can be named, shared, and asked again. | A2.1 |
| Outside stores | Datums that live in GitHub, Asana, or Linear under one identity, their observations read "newest_from_its_owner", reported fresh, stale, or unknown by version (K6), and refreshed by DNA, contexts that say who may read, and changes written back. | G2, G3, G5, A2.2, A3.1, A7.1 |

### **UC1** (induced) — Use one store from several processes at once (A1.1, A5.1, A9.1)
<!-- ail sdd.serves: A1.1, A5.1, A9.1; sdd.decided-by: decisions#D32 -->

- **Trigger:** a process on a machine sends a request to a store.
- **Entry node:** `S`
- **Entry points:** the local service, for applications in any language (primary); the command line; the endpoint for
  agents.
- **Inputs:** the location of the store, and the request.
- **Success:** the request is answered from the one store that every process naming that location shares, and nobody
  started or set up anything first.
- **Extensions:**
  - **UC1.1** (assumed) Several processes send the first request at the same moment: they still share one store (E1).
    <!-- ail -->
  - **UC1.2** (assumed) DNA stops before it answers: the process is told that the result is not known (E5).
    <!-- ail -->
  - **UC1.3** (induced) The location is one that processes cannot share safely, or cannot be written: the request is
    refused (E2).
    <!-- ail sdd.from: store-fit -->
  - **UC1.4** (assumed) The store is damaged in a way that DNA must notice (R9): the process is told so, and nothing more is captured (E3).
    <!-- ail -->
  - **UC1.5** (assumed) The DNA that would open the store is older than the form a newer one wrote it in, and cannot read it: the request is refused (E4).
    <!-- ail -->
  - **UC1.6** (assumed) A DNA from before the first release wrote the store, in a form too old to read (R26): the request is refused (E11).
    <!-- ail sdd.decided-by: decisions#D117 -->
  - **UC1.7** (directed) An earlier release of DNA wrote the store, in an older form: the request is answered as from any other store (E1).
    <!-- ail sdd.decided-by: Council 2026-12-24, decisions#D138 -->

### **UC2** (induced) — Set up a view (A5.1, A10.1)
<!-- ail sdd.from: dna-spec; sdd.serves: A5.1, A10.1 -->

- **Trigger:** an application or a person starts to use DNA in a new way.
- **Entry node:** `I` to set one up, `W` to change what it includes or takes out, and `U` to use it.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** a name, the author, and any of these: what the view includes at first, each a datum that the store holds or a new one by name; the view that it becomes a part of; the reading rule of a field; whether an ordinary edit of a field
  means that something happened or that something was recorded wrongly; and the fields whose replaced facts may be dropped.
- **Success:** a question that names the view gives what is seen there, and a question, an edit, or a drop uses its schema. What it includes and takes out can be changed
  later (R30), and every part of the schema by capturing and correcting its datums (UC3, UC4).
- **Extensions:**
  - **UC2.1** (assumed) The request names no author, or an author or a datum to include that the store does not hold or that R27 refuses, or it also names another view to record in, or sets up several views: refused (E7).
    <!-- ail sdd.decided-by: decisions#{D221, D223} -->
  - **UC2.2** (assumed) The store already has a view of that name: refused (E8).
    <!-- ail -->
  - **UC2.4** (assumed) The view is to include something else too, or to take something out, and the change cannot be made: refused, and nothing changed (E13).
    <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D162, D221} -->
  - **UC2.3** (assumed) A request names no view where it needs one, or one the store does not hold: refused (E10).
    <!-- ail -->

## Decision graph

```mermaid
flowchart TD
  S([A request to a store])
  S -->|E1: the store can be used| ok[Answered from the one shared store]
  S -->|E2: the location cannot be shared safely, or cannot be written| loc[Refused, naming the location]
  S -->|E3: the store is damaged in a way DNA must notice| dmg[Reported as damaged, and nothing captured]
  S -->|E4: no service runs, and the DNA that would open it cannot read the form a newer one wrote| newer[Refused, and the store unchanged]
  S -->|E11: no service runs, and a DNA from before the first release wrote the store in a form too old to read, as R26 has it| early[Refused, and the store unchanged]
  S -->|E5: DNA stops before it answers| stop[Told that the result is not known]
  I([Set up a view])
  I -->|E6: a new name and an author| made[The view can be used]
  I -->|E7: no author, a datum that R25 or R27 refuses, or another view as R1274 has it| notmade[Refused]
  I -->|E8: a name in use| taken[Refused, and the view that has it unchanged]
  W([Change what a view includes or takes out])
  W -->|E12: neither R31, R32, nor R1199 refuses it| changed[It is so from now on]
  W -->|E13: R31, R32, or R1199 refuses it| unchanged[Refused, and the view unchanged]
  U([A request that needs or names a view])
  U -->|E9: the store holds the view| by[Its schema is used]
  U -->|E10: the store holds no such view, or none is named| unk[Refused, naming what is missing]
```

## Criteria

### UC1

- **R1** (induced) When no DNA process is running, a request to a store is answered without a person starting, setting up, or stopping anything (E1).
  <!-- ail sdd.from: UC1; sdd.decided-by: decisions#D32 -->
- **R2** (assumed) When 32 processes send the first request to a new store at the same moment, each of them can then read what every other one captured (E1).
  <!-- ail sdd.from: UC1; sdd.decided-by: decisions#D32 -->
- **R3** (induced) Every question asked after a change was confirmed, by any process that uses the store, takes that change into account, as far as its settings count it: a question about an earlier point still leaves out what was captured after it. A change is a capture or an edit that DNA said is kept, an erasure that it accepted, or a drop that it did (E1).
  <!-- ail sdd.from: UC1; sdd.decided-by: decisions#{D26, D30} -->
- **R4** (assumed) On the reference machine (K13) at the expected scale (K12), a burst of 300 captures of one datum each per second for 60 seconds, spread evenly over the 32 processes, is confirmed in full within 61 seconds of its start (E1).
  <!-- ail sdd.from: UC1, store-fit; sdd.decided-by: decisions#{D13, D32} -->
- **R5** (assumed) A process whose capture was cut short because DNA stopped is told that it is not known whether the capture was kept (E5).
  <!-- ail sdd.from: UC1; sdd.decided-by: decisions#D33 -->
- **R6** (assumed) After DNA stops unexpectedly, the next request from any process is answered without a person acting (E1).
  <!-- ail sdd.from: UC1; sdd.decided-by: decisions#D32 -->
- **R7** (induced) A request to a store on a network drive, on a drive that a machine shares with its host or with a virtual machine, or from WSL to a store on a Windows drive, is refused, naming the location, and nothing is written there (E2).
  <!-- ail sdd.from: UC1, store-fit -->
- **R8** (assumed) A request to a store at a location the process may not write to is refused, naming the location (E2).
  <!-- ail sdd.from: UC1 -->
- **R9** (assumed) After the file of a store that was closed is cut to half its length, every request after DNA starts is told that the store is damaged, and no capture to that store is confirmed (E3).
  <!-- ail sdd.from: UC1, store-fit; sdd.decided-by: decisions#D31 -->
- **R10** (assumed) When no service runs, and the DNA that a request would start is too old to read the form in which a newer DNA wrote the store, the request is refused, naming the cause, and the store is unchanged (E4).
  <!-- ail sdd.from: UC1 -->
- **R11** (directed) A store that holds 10 million datums takes further captures (E1).
  <!-- ail sdd.from: UC1, K21; sdd.decided-by: Council 2026-12-22 -->
- **R26** (assumed) When no service runs, and a DNA from before the first release wrote the store, in a form older than the last one that kept nothing to find datums by their words (ask#R941), the request is refused, naming that cause and no other, and the store is unchanged (E11). A store in that last form is answered.
  <!-- ail sdd.from: UC1; sdd.decided-by: decisions#D117 -->
- **R28** (directed) A store that a released DNA wrote, and that is not damaged (R9), can be used with every DNA released later, with nothing for a person to do first. It then holds every datum it held, each with the same identity, content, connections, and recording. Nothing is lost either when DNA stops while it gives the store a newer form, or cannot write that form (E1).
  <!-- ail sdd.from: UC1; sdd.decided-by: Council 2026-12-24, decisions#D138 -->
- **R29** (assumed) A word of the starting vocabulary keeps its identity from one release to the next, and its content is the name that the DNA that answers gives it. So a store that an older DNA wrote gives the word that was named `instance` as `dna:view`, the one that was named `voice` as `dna:includes`, `from` as `dna:from`, and `name` as `dna:name`. This is the one exception to what R28 says of content (E1).
  <!-- ail sdd.from: UC1; sdd.decided-by: decisions#{D144, D227} -->
- **R1255** (assumed) A store that an older DNA wrote names no view in its recordings, and DNA adds none (capture#R1251). What was recorded before DNA gave the store its newer form is an entry (K64) of a view at each moment at which the view included its author, by the rule of that DNA. That is so also for what was recorded before the author was included, and no longer once the author was excluded. The moment is here the point up to which the question takes in what was recorded (K61). A date that the question names changes nothing about it, as it did not in that DNA. So when `main` included Bot in April and excluded Bot in June, a question that is recorded by April has the notes of Bot, and one that is asked today does not, also when it asks what held in April. For each point after the newer form, it is as it was when the store got that form: whom a view includes or no longer includes from then on changes nothing about it. An erasure is an exception: it is an entry of the view of erasures, and of no other (R1277). R1288 says how an answer can still differ from the one that it was then (E1).
  <!-- ail sdd.from: UC1; sdd.decided-by: decisions#{D181, D224, D228, D227} -->
- **R1288** (assumed) A question that is recorded by a point before the newer form (R1255) can get another answer than it got then, for three reasons. What anybody recorded by that point counts for what holds (K18), such as a correction or a removal by somebody whom the view did not include. What an entry is about is in the view (K64), and what anybody said about that is seen (K66, R1289). And the record of an erasure is only in the view of erasures (R1277). From the newer form on, what ask#{R231, R286} say holds again (E1).
  <!-- ail sdd.from: UC1; sdd.decided-by: decisions#{D221, D224} -->
- **R1289** (approved) What was recorded before the newer form (R1255) is seen by the same rule as what is recorded after it (K66). So when the view `main` excluded Bot, and Bot had said that the job of Tom is pirate, that is seen in `main` in a question that is asked today, while Tom and the field are in the view, until somebody removes it. A note that only Bot recorded is not (E1).
  <!-- ail sdd.from: UC1; sdd.decided-by: decisions#D224 -->
- **R1273** (assumed) What was recorded before a store got the form of R1255 to change a view, or to remove one or bring one back, and had no effect there because of who recorded it, has none after that either. All else that was recorded before has its effect whoever recorded it (R1204), so an old view gives a fact as somebody corrected it whom that view never included (E1).
  <!-- ail sdd.from: UC1; sdd.decided-by: decisions#D224 -->
- **R1256** (assumed) R1200, and what R1214 says of a command, hold for each request of a program too. A capture that comes to line 7 of R1200 is refused, and nothing is recorded. A DNA in which words had no prefix (K74), or which does not know what is seen in a view, and a DNA of today are too old for each other. So the request of such a program is refused as reach#R556 says, and never puts a name in a field of a person, and what reach#R506 and reach#R555 say holds for such a service (E1).
  <!-- ail sdd.from: UC1; sdd.decided-by: decisions#{D182, D221, D176, D234} -->

### UC2

- **R12** (assumed) What is seen and what holds are two questions. What is in a view, and what is seen there, K61 to K73 say. What holds is worked out from all that is counted (K18), in whichever view it was recorded. An answer gives what holds, and also what no longer holds when the question asks for it, and only what is seen in the view that the question names. Nothing else is given or added up, and nothing is found by it. A question of the whole store (ask#R240) gives what is counted whether it is seen or not, and a view that is named beside it decides only how a field is read and where a name is looked for first. What became of a datum that is given, what holds in its place, and why an answer or a text is stale, is told by what did it, also when that is not seen. So is an alias that is seen, as ask#R1390 has it. So is what a condition leaves out (ask#R294), and which views include a thing (views#R1310). A thing that a question or another request names by its identity counts as in the view for that one, and a saying counts as seen there. So what is said about it is found, and the answer says that it is not in the view (E9).
  <!-- ail sdd.from: UC2, dna-spec; sdd.decided-by: decisions#{D19, D35, D221, D230, D233, D261, D301} -->
- **R13** (induced) Two views in one store whose schemas give a field different reading rules each get the answer their own schema gives, from the same datums (E9).
  <!-- ail sdd.from: UC2, dna-spec; sdd.decided-by: decisions#D23 -->
- **R14** (assumed) Setting up a view is refused when the request names no author, naming what is missing. An author fixed for the way into DNA (R24) counts as named. A view can include nothing (E6, E7).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D35, D221, D175} -->
- **R15** (assumed) Setting up a view under a name the store already uses is refused, and the view that has the name keeps its schema. When that view was removed, the refusal says so and gives its identity, because it can come back (ask#R1147) (E8).
  <!-- ail sdd.from: UC2 -->
- **R16** (assumed) A question, an edit, or a drop that names no view is refused, except where the command line shows a datum as it was captured (datums#R1048), and so is any request that names a view the store does not hold, naming what is missing. A view fixed for the way into DNA (R24) counts as named. A question that names no view and asks for the whole store (ask#R240) is answered all the same, and reads each field as a view that sets no rule for it does. In a store that has no view yet, the refusal says so, and names the command that makes the first one (E10).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D163, D221} -->
- **R17** (induced) A field, a role, or a type that no schema mentions can be captured and asked about (E9).
  <!-- ail sdd.from: UC2, dna-spec -->
- **R18** (assumed) A capture or a correction that changes the schema of a view, or what it includes or takes out, has its effect whoever its author is (E9).
  <!-- ail sdd.from: UC2, dna-spec; sdd.decided-by: decisions#{D19, D23, D222, D233} -->
- **R19** (induced) Every part of the schema of a view can be read as datums, each with its recording (E9).
  <!-- ail sdd.from: UC2, dna-spec; sdd.decided-by: decisions#D23 -->
- **R25** (assumed) In setting up or changing a view, the author, and a datum to include or to take out, are each given by an identity, a name, or an alias. A name or an alias stands for what R31 finds. For the author of a new view it stands for a new datum with that name when nothing has it, and in no other place. A name used more than once in the request is one datum. A text that is empty or holds only white space is never a name, and neither is one that has the form of an identity, nor a word of the starting vocabulary. A word is refused as R27 says, so the view of erasures can be included (R1278). An identity that the store does not hold is refused, naming it, and so is each other such text, and a name that nothing has where it does not stand for a new datum, such as that of the author of a change, or of a datum to include or to take out. The refusal names each datum to include or to take out that nothing has. A name of the view itself that is empty or holds only white space is refused too (E6, E7).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D162, D226, D222, D228, D269} -->
- **R30** (assumed) A request can change what a view includes and takes out: any number of datums to include and to take out, said by one author, in one capture or not at all. That something is taken out is said in the role `excludes`, a word of the starting vocabulary, as `includes` says the other. What is included can be any datum, such as a person, a list, another view, or a single saying (R25, R1209), and what is taken out any but those that R1199 names. A word is refused as R27 says. What is included is in the view with what K67 and K68 say comes with it, and what is taken out goes as K70 says, until the view includes it again. Nothing that was recorded is changed by it, and a question that is recorded by an earlier moment still has the view as it was (ask#R286) (E12).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D162, D221} -->
- **R31** (assumed) The name or the alias of a datum in such a request is looked for in the view that is changed, among what is in it, and when that has none, in the whole store. For a new view it is looked for in the whole store at once. A datum has as names what holds for its field `name`, or else, when it is a thing (ask#R1039) or a field, its own content. A reason and a text that is only an alias (ask#R1005) are none. One that is removed has none, and of a merged group (K88) it is the datum that has the name itself, as commands#R880 has it. An alias that holds (K34) stands for its datum as a name does. For what is to be included or taken out, the name of a view is read too, whichever view is changed, as a command reads it (commands#R1240, commands#R1241). The text is compared exactly, letter case included. A request can ask that a name that nothing has exactly be looked for again without regard to letter case (ask#R1003). A text that leads to several, by names, by aliases, or by both, is refused, with the identity of each, and nothing is recorded. DNA merges none of them (E7, E13).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D162, D226, D301} -->
- **R32** (assumed) A change of what a view includes or takes out is refused, and nothing of it is recorded, when it is to include a datum that it includes already by its last word (K72), the view itself or what is one with it (K69), or a view that was removed, when it is to take out one that is neither in it nor included by its last word, when it names one datum both to include and to take out, or when it names none. A request for a new view that is to include a view that was removed is refused too. In both, a view was removed when it and all that is one with it are (K60), so one that was merged with a view that is there can be included (E13).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D162, D222, D221} -->
- **R33** (assumed) A request for one view, by name or by identity, tells who set it up and when; for each datum that it includes or takes out by its last word (K72), which of the two, of which kind the datum is, since when, without a gap up to now, until when, where what says so has an end (K61), and who said so; which views include it (views#R1310); for each time that it said so before and says so no longer, since when and by whom, and until when and by whom, but for one that ran out by its own end (K61), which nobody ended, so only until when is told; the rules by which it reads fields and what an edit of each means; which replaced facts may be dropped; and, for a removed view, what removed it. A removed view is named by its identity, because its name is refused (ask#R1147). Of the view of erasures (R1277) it tells that it is built in, and neither who set it up nor when. What had no effect in the view (R1273) is not told (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D162, D221, D222, D228, D261, D268} -->
- **R1192** (assumed) A person, a message, an answer to one, a field, a list, a view, a type, an event such as a birth, a note that names its sources, and a kept answer that names what it read in the role `of` are things. So is a recording, and what it recorded is only named: a fact about the recording of an import brings in that recording, and none of the rows that were imported. A fact, a plan, a wait, and a derived text of a field are sayings about their thing and field; a membership, about its list and its member; an alias, about the datum that it leads to; a merge, about the datum that stands for both; a typing, about the datum that gets the type; and what a view says of itself, about that view. A withdrawal, a confirmation, and a removal are sayings about what they name (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D165, D166, D221} -->
- **R1193** (assumed) When a fact about Tom was recorded in one view, and somebody corrects it in another view by a replacement about the same thing and field, Tom, the field, the fact, and the replacement are seen in the first view as well. When the fact and all that replaced it are corrected or removed, and nothing else brings Tom in, Tom is not seen there (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D166, D221} -->
- **R1194** (assumed) A membership that replaces one of another list is seen where the list and the member that it names are seen, also where the other list is not (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D166, D221} -->
- **R1195** (assumed) A withdrawal, a removal, or a confirmation that names several datums is seen where one of them is seen. A membership that names a list and members is seen only where the list and one of these members are, and it is shown there with only those of these members that are seen (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D166, D221} -->
- **R1196** (assumed) A view that includes another one has in it all that is in the other one, also what is recorded there later, but for what came only through what it takes out (R1210). It is so while that inclusion is its last word on the other one (K72), and the other one is there (K69). The other one gets nothing by that. So two views that include each other have the same things in them, under the same conditions and with the same exception (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D165, D221} -->
- **R1197** (assumed) A view that includes a list has in it what is on the list at the moment that is asked about, and no longer what left it, unless something else brings that in. When the view takes the list out, what is on it goes too (R1210). When a member of that list is itself a list or a view, that one is in the view, and what is on it or in it does not come along. A view that is a list too has in it what is on it, also when nothing includes it. A list that is in a view, and that the view does not include, brings no member (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D165, D166, D221} -->
- **R1198** (assumed) A thing that a view took out stays out while that is the last word of the view on it (K24, K72), whatever is recorded about it there, and whatever else that leads to it is included. An alias that is seen there is told also when its text was taken out (ask#R1390). A view that includes this one can still have it in another way (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D165, D167, D221, D301} -->
- **R1199** (assumed) A request to take a single saying, such as a fact, out of a view is refused, and the refusal names the way to remove it. The one exception is a saying that the view includes itself. What came only through that saying is then no longer in the view, also when the saying is on an included list. The saying itself is still seen while what it is about is in the view (K66). What replaced a thing, a list, or a view is no single saying here, because it is one with that (K69). A request to take out a word of the starting vocabulary, or the view itself, or what is one with one of these, is refused too, but for R1278 (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D166, D167, D221, D228} -->
- **R1200** (assumed) The first of these lines that fits says where a capture is recorded. (1) It is the record of a copy (copy#R709): in no view, because a copy is of the whole store. The withdrawal of that record (copy#R711) is recorded where the record is. (2) It erases something (forget#R409): in the view of erasures (R1277), whatever view the request names. (3) The request itself names a view, to record or to decide something in it: in that view, also when it is removed and named by its identity (ask#R1147). One that is only fixed for the way into DNA (R24) is not meant here, and R1274 says what holds when the request also sets up a view. (4) It sets up a view: in that view. (5) It is a request to change a view (R30), to remove one, or to remove a removal of one, directly or through other removals: in that view. When it is about several views, such as merged ones, it is in the one of them that was set up first. That a new view becomes a part of another one is such a change, recorded apart from the new view. (6) A view is fixed for the way into DNA: in that view. (7) The store has a view that is not removed: the capture is refused, also when that is the only one (R1214). (8) It has none: in no view. This last line is for programs, and for `request` and the tools for agents. A command of the command line that would come to it is refused (views#R1257) (E9, E10).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D166, D223, D228, D229, D176} -->
- **R1274** (assumed) A request that sets up a view and names another view to record in is refused, and the refusal says to create the view first. So is one that sets up several views, because a recording names one view at most. Nothing of either is recorded. The view that a new one becomes a part of (views#R1179) is no view to record in: that the mission includes the new view is a second recording, in the mission, and both are kept or none (E7).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#D223 -->
- **R1275** (assumed) A datum is a view when it was typed so in the capture that recorded it, or by anybody in what was recorded before a store got the form of R1255. It stays one when that typing is corrected or removed, so only a removal of the view itself takes it away (ask#R1147). A capture that types any other datum as a view, one that the store holds already, is refused, and nothing is recorded. So no message, person, or list becomes a view by what somebody says of it later (E7).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#D225 -->
- **R1277** (assumed) DNA has one view built in for erasures. It is a word of the starting vocabulary, named `dna_log:erasures`. So every store has it, also one that an older DNA wrote once it has the form of R1255, no request makes it, and it can be neither removed nor erased. Every erasure is recorded in it (R1200), with its reason. An erasure that an older DNA recorded is an entry of it (K64), and of no other view in place of what R1255 says, and its recording stays as it is. Nothing else is recorded there: a request that names it as the view to record in is refused, and so is any capture that names it in the role `view`, or that would replace, correct, or merge it, and the refusal says that it is built in and only read. An erasure that names it is no such request. It is not among the views of a store: where a rule asks which views there are, or a refusal names them, it does not count. It is shown beside them, as built in, only where the views are shown as `view list` shows them (views#R1311). As every word, it is read before a view, an alias, or a name of an older store that is the same text. That one keeps its name, and is found by its identity (E7, E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D228, D261} -->
- **R1278** (assumed) In the view of erasures (R1277), the record of each erasure is seen, with who asked for it, when, the reason when one was given, and the identity of what was erased. What was erased has no content any more (forget#R401), and neither that datum nor what it was about is in the view, because the record names it in the role `erased`, which is no key (K62). A view can include this one, and then has the same records in it. A request to take it out again, when that view includes it, withdraws what includes it, because taking out a word changes nothing (K70). Any other request to take it out is refused as for every word (R1199) (E9, E12).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#D228 -->
- **R1201** (assumed) Two facts of one capture that are about each other are seen in no view, unless a question names them by their identities (R12), and neither they nor a fact about one of them bring their field in (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D166, D221} -->
- **R1202** (assumed) A question that asks for history takes as brought in (K64) what every entry recorded by the moment, and every datum recorded by then that replaced it, is about in the end by what it says, also when it was corrected or removed, or only withdraws or removes something. So when the only fact about Tom in a view was removed, Tom, the fact, and the removal are given in the answer to such a question, and in no other as of the same moment, unless something else brings Tom in, such as an inclusion of the removal (R1209). It is so in each view that this one includes as well. What is on a list, and which views are included, stays as at the moment, so of a removed list that this view includes, only the list is given, as of a removed view (R1212). What the view includes, and what is on its own list or on an included one, is an entry for this, and of a view only the view itself. What a view takes out by its last word (K72) does not come from it here either. A question asks for history when it also takes what was corrected or removed (ask#R261, ask#R1033, ask#R1067), asks what is removed (ask#R1150), or names a removed datum by its identity (ask#R1142) (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D166, D167, D221, D233} -->
- **R1203** (assumed) A merge that is not corrected makes its datums one in every view (K88), whoever recorded it, also when a datum only names it in the role `removes` (ask#R1032). The request to remove one also withdraws it (capture#R1398). When two views are merged, each has what was recorded in either, and of all that both said of a thing, the last decides for both. A fact that only suggests a merge, such as one in a field "may be the same as", makes nothing one (K26) (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D166, D221, D233} -->
- **R1204** (assumed) Who recorded a datum does not decide whether it is seen in a view, or whether a correction, a removal, a merge, a membership, or what a view says has effect. What an older DNA recorded is an exception (R1255, R1273). Which facts end each other, and who waits or has read something, still goes by the author, as K19, K36, and K37 say (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D165, D221, D224, D233} -->
- **R1205** (assumed) When a membership that puts Tom on a list was recorded in one view, and somebody replaces it, in whichever view, by one that puts Ben on the same list, Ben is seen in the first view and Tom is not, unless something else brings Tom in. The same is so when an alias of Tom is replaced by one of Ben. When the one of Ben only follows that of Tom, Tom stays, and Ben is seen in the view in which the one of Ben was recorded. When a fact about Ben replaces the membership, Tom stays, because the fact names no other member, and so still says Tom (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D166, D221} -->
- **R1206** (assumed) When a view includes a list, and Tom is on that list from the fifth chapter of a story on, Tom is in the view for a question about that story at the fifth chapter or a later one, and not at an earlier one or in a question about no story, unless something else brings Tom in. What is on the list in no story, and what else the view includes, is the same for each of these questions, by the dates at the present (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D167, D221} -->
- **R1207** (assumed) A fact about a view, such as its current date, is seen in that view when its field is, also when it was recorded in another view (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D167, D221} -->
- **R1208** (assumed) When a view includes Tom and later takes Tom out, and somebody then corrects the inclusion, such as its start, Tom stays out (K72). When it is the other way round, and the taking out is corrected, Tom stays in. When the view included Ben by mistake, then took Tom out, and the first is corrected to Tom, Tom stays out too. When the view included Tom, took Tom out, and included Ben, and one correction replaces both inclusions and says only a reason, Ben is in and Tom stays out. It is so as well when it was another view that included Ben, and Ben is then in that one. An inclusion of Tom that is moved from the crew to the mission is a new word of the mission, said when it was moved. So Tom is in the mission, also when the mission had taken Tom out before that. When a correction is removed, neither it nor what it corrected says anything of the view (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D167, D221} -->
- **R1209** (assumed) When a view includes a membership that puts Tom on a list, and somebody corrects it by one that puts Ben on the list, the view has Ben by that, and Tom no longer. When a view includes the removal of a fact about Tom, it has Tom, and when that removal is replaced by one of a fact about Ben, it has Ben by that, and Tom no longer. When the membership or the removal is itself removed or withdrawn, the view has nothing by it, but for a question that asks for history (R1202). The same is so of a saying that is on an included list (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D167, D221} -->
- **R1210** (assumed) When the mission includes the crew, the crew includes a list, and the mission takes out the list, what is on it goes too, while the crew goes on having both. The same is so of a view: when the crew includes the night shift, that includes the guests, and the mission takes out the night shift, all that the night shift has goes, and the guests with all that they have. It makes no difference whether the mission had included the list or the night shift itself as well. Whoever came in another way too stays, such as by something that was recorded about them in the mission, by an inclusion of their own, by another list, or by another view that has them without the night shift. A membership that was recorded in the mission is about its member, so that one stays. When the mission includes the list or the night shift again, all that it brought is back. When the crew takes the list out and the mission does not, the mission still has it if it includes the list itself, or another view that has it (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D168, D221}; sdd.why: Q150 and Q153 of 2026-12-27 (decisions#D168). -->

- **R1211** (assumed) When the mission includes the crew, and somebody records a datum that replaces the crew itself, the mission goes on having the crew and all that came through it. When the crew is removed, the mission has nothing by including it, neither the crew nor what came only through it, but for history (R1212), while a question about the crew itself is still told what is in it. The same is so of a list, a person, and a note. But when the job of Tom was recorded in the mission, and Tom is removed, Tom is still in the mission by that (K64, K66). When one datum replaced two lists or two views, and one of the two is then removed, nothing is left of either, because that datum is removed with it (K60). What was recorded in a datum that replaced the crew goes with that datum when it is withdrawn, unless another one that stands has replaced that datum (K24) (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D169, D221} -->
- **R1212** (approved) When the mission includes the crew, and the crew is removed, the history of the mission shows the crew, and not what came only through it (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D174, D221} -->
- **R1213** (approved) A new view is always recorded in itself, whichever view somebody works in (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D175, D221, D223} -->
- **R1214** (approved) No view is used by default, and neither is the one that a store begins with. A command that needs a view is refused when it names none, also when the store has only one view, and the refusal says so (E10).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D176, D221, D265} -->
- **R1270** (assumed) On the reference machine (K13), in a store of a million datums, and for a view that includes at most 100 other views, counting what these include and so on, with at most 10,000 members in all on it, on these views, and on the lists that it or they include, with no member merged or replaced, with at most 21 things taken out, and with nothing else included one by one, two questions are answered within 50 ms in 99 of every 100, asked one at a time: which of 100 things are in the view (K65), and which 30 were recorded last (K25) of the things that a list of it gives (R1272). This is so as of now, as of an earlier point (K14), for an earlier date, and for a question about a story. The second one may take longer when more than 5,000 things that were recorded after the oldest of the 30 are in the view but left out of the list, such as removed ones, or are in the view only as of another point or date, or at a point of a story (E9).
  <!-- ail sdd.from: UC2, K13; sdd.decided-by: decisions#{D191, D221}; sdd.why: Cold judge of step 3, 2026-12-27, second round: J9. -->
- **R1271** (assumed) Both questions of R1270 are also answered that fast for a view in which 100,000 things were recorded, and for one that includes 100 others that all include the same list of 10,000 members. So they are when one of the 100 things, or one that was recorded after the oldest of the 30, was brought into 1,000 views, or was brought into the view by 5,000 entries of which none, or only the one recorded first, still brings it in (K64) (E9).
  <!-- ail sdd.from: UC2, K13; sdd.decided-by: decisions#{D190, D191}; sdd.why: Cold judge of step 3, 2026-12-27, second round: J10 and J11. -->
- **R1272** (assumed) A list of what is in a view leaves out each recording that is there only as an entry (K64), of that view or of one that it includes, also through others. What else a list gives is said where its question is, such as in ask#R1039, also of what was merged or removed (E9).
  <!-- ail sdd.from: UC2; sdd.decided-by: decisions#{D191, D221} -->

### UC*: every entry point

- **R21** (directed) DNA runs on a machine that has no Node installed.
  <!-- ail sdd.from: UC*; sdd.decided-by: Council 2026-12-22, decisions#D38 -->
- **R22** (induced) DNA runs on Linux, on its own and under WSL2, and on macOS: every criterion of these specs holds on each supported system (K45).
  <!-- ail sdd.from: UC*; sdd.decided-by: decisions#D116 -->
- **R23** (assumed) Through every entry point, each outcome that a use case names can be told apart from every other one, by cause, and stays so from one release to the next.
  <!-- ail sdd.from: UC* -->
- **R24** (assumed) The same request gives the same outcome through every entry point that offers it, with one exception. Where the way of a program into DNA was set up with a fixed author or a fixed view, the author is always that one, whatever the request names, and the view is that one when the request names none.
  <!-- ail sdd.from: UC*; sdd.decided-by: decisions#{D9, D52, D234} -->
- **R27** (assumed) A request that takes a person, as its author or as whom a message waits for, is refused when it gives a word of the starting vocabulary there, by its text or by its identity. So is one that gives a word as a datum for a view to include or to take out, unless that word is the view of erasures (R1278). The refusal has a cause of its own, names the word, and says to use another name or the identity of the one that is meant. When something else is wrong with the request as well, either cause may be the one given. An author that a fixed one replaces (R24) is not checked. What the datums of a capture connect is not checked for this, so neither is a wait that is captured as datums.
  <!-- ail sdd.from: UC*; sdd.decided-by: decisions#{D118, D222, D228} -->
- **R1279** (assumed) A name belongs to DNA when it begins, in whatever letter case, with `dna:` or `dna_`, has no space before its first colon, and has something other than a space after it. `dna:` is for what comes with the program, and `dna_log:` for what DNA records about one store of a person. Both are only read. So "DNA: The Secret of Life" and `dna_notes` are free. A request or a command that would give one to a datum, a field, an alias, or a view is refused, and nothing is recorded. What a raw capture holds as datums is not checked for this, but the name of a field is (R1293). One that a store has already stays, and is found by its identity when a word has the same text. Every other text is free for anybody: `name` or `from`, typed as a field, is a field of the person who made it, and Type can be somebody's name.
  <!-- ail sdd.from: UC*; sdd.decided-by: decisions#{D227, D252} -->
- **R1280** (assumed) A store in which an older DNA took a person's `from` for its own word keeps those facts as they are, and they are shown in the field `dna:from`. It is so with `name`, `text`, `mentions`, and `type` too, so what a thing was called by `name` is in `dna:name`, and is still its name. What is recorded in `from` from then on is in a field of the person. So such a thing can show both, as two fields, and none of the two ends or contradicts the other. DNA moves nothing by itself, because it cannot tell which of these facts were meant for its word. Who wants them in one field records them again in `from` and removes the old ones (facts#R1281).
  <!-- ail sdd.from: UC*; sdd.decided-by: decisions#{D227, D254} -->
- **R1293** (assumed) No field gets a new name that does not fit (K75). A name is new for a field when the store holds no alias, in effect or not, that gave it to that field, in whatever letter case. A command, a request, or a capture, also a raw one, that would give a datum such an alias, for example `field:due date`, `field:github:state`, or `field:dna:sort`, is refused, and nothing is recorded. The refusal tells the text, and what is wrong with it: that nothing follows `field:`, that it does not begin with a letter from A to Z, or the first character that does not fit. A name that is not new works as before in every command, request, and view, also after the store got the form of R1255. Nothing else is checked for this: no other alias, also when it is one of a field, no name of a thing, a view, or a person, and no other text.
  <!-- ail sdd.from: UC*; sdd.decided-by: decisions#{D250, D252} -->
- **R1294** (assumed) Nobody records a new fact in the field `dna:type`, because a later DNA settles what one says there, or in `dna:by`, because DNA fills that one in itself (ask#R1330). A command, a request, or a capture, also a raw one, that holds a datum which connects one of the two in the role `field` is refused, and nothing is recorded. So is an edit of a fact in one of them. What a thing is can be said as before by a typing, which connects the roles `typed` and `type`. Nobody records a datum either that connects something in the role `may_erase`, or that replaces or follows one that does, because the role has no effect any more: a view allowed an erasure with it in DNA 0.1.0, and now anybody can erase (forget#R409). It is refused in the same way. What an older DNA recorded in `dna:type`, in `dna:by`, or with `may_erase` stays, is shown and found as before, and can be removed and erased.
  <!-- ail sdd.from: UC*; sdd.decided-by: decisions#{D254, D268, D277} -->

## Open questions

Each question asks the owner to confirm a choice the specs already make.

- Q1: Is a change recorded and reported per field, not per whole value (D3)? It is assumed.
- Q2: Does the store itself order everything in author time, whoever writes (D37, R110)? It is assumed.
- Q3: Are the identities DNA mints never reused, and never made from content (D7, R101, R102)? It is assumed.
- Q4: After erasure, must the content be gone from everything DNA controls, and not only be unreadable (R400)? It is assumed.
- Q5: Can every earlier value of a long text be read whole, as it was captured, unless it was erased or dropped (R100)? It is assumed.
- **Q6:** Is a message a datum whose text is a fact about it, so that an edit replaces the text and keeps the message's place and replies (D21, R249)? cynapse still decides for itself whether to follow. It is assumed.
- Q7: Is a view schema given as datums, with cynapse as the first view to write one (R19)? It is assumed.
- Q8: Is a thread's state a fact about the thread, read as any other field is (R200)? It is assumed.
- Q9: (settled in part: decisions#D151 says what removing and erasing a datum mean) Is an observation "unknown" when its store gave no version? It is assumed.
- Q10: Is what GitHub, Asana, and Linear offer (version markers, transfer events, write access) left to the later spec for outside stores (G5)? It is assumed.
- Q11: Do applications that share one store see each other's datums, kept apart only by what is in each view and by scopes until contexts come with outside stores (N13, N20)? The earlier recommendation was to keep them apart by context. It is assumed.
- Q14: Does the title "DNA store" fit a spec that covers the whole DNA system? It is assumed.
- Q17: Are these numbers right: 32 processes (K12), 300 captures per second (R4), 50 ms for a thing, for a thread of 100 messages, and for a question that goes three steps out (R230, R251, R268), 1 second to be told of a change (R310), and 1 minute to finish an erasure that was held up (R408)? It is assumed.
- Q18: Does a capture that is repeated, such as after an answer was lost, make new datums and not get recognized as the same one (R102)? It is assumed.
- Q19: When a cause is corrected, are its effects only marked in doubt (R224, D35)? The vision says every datum tied to the changed point has to change. It is assumed.
- Q21: Are replaced facts dropped only when somebody asks, and never by DNA itself (R429)? It is assumed.
- Q22: Are files as content rightly left out (N15)? It is assumed.
- Q23: Is an edit refused when neither the actor nor the schema says whether something happened or was recorded wrongly (R128)? It is assumed.
- Q25: Are cynapse, cyber-truss, project-tracker, cyberfleet, and the command center the applications the owner named for DNA (A1 to A5)? The record holds a summary of the owner's words and not the words. It is assumed.
- Q26: Are `reach` and `browse` splits by capability, as N2 and N7 ask? `reach` covers the service, the command line, the endpoint for agents, and the client for TypeScript in one spec, by what an actor wants from them, and `browse` covers the GUI. It is assumed.
- Q27: Are these numbers right: 50 waiting messages and 50 threads in the inbox and a count up to 100 (R669, R670), the last 100 members to tell a thread (K30), 60 minutes until an unused service stops (R503) and 5 when its file was deleted (reach#R1101), 64 MiB for a request (R513), 5 seconds for an endpoint to end (R538), 60 seconds for a wait (R546), 20 seconds to say that a service cannot be reached (R549) or did not end or start (reach#{R564, R568}, install#{R864, R865, R866, R872}), 5 minutes for an address that opens the GUI once (R601), 10 seconds to say that DNA stopped (R606), 100 datums, changes, or messages in a part (R620, R320, R644, R285), 1,000 datums when following connections (R283), 10,000 characters of a text (R619), 20 datums of a capture (R639), 100 datums named as left by an erasure and 10,000 looked at (forget#R432), 1 second for a page (R621), 2 seconds for a change to show (R635, R640), and 50 ms for a part of the changes (R320) and for a part of a set of 1 million members (R275)? It is assumed.
- Q29: Does the GUI only read, post and mark (N21), while an agent can ask for everything, a drop included (R532)? It is assumed.
- Q30: Is a thread any set that has a message with a text among its last 100 members (K30, R642), and is a direction a message with a type (K31, R652)? cynapse still decides for its own threads. It is assumed.
- Q40: Does Windows wait until DNA was tried there (N27)? It is assumed.
- Q41: Is it enough that DNA promises to notice a store cut to half its length (R9), and no other damage? Damage inside a file that can still be read, and the loss of the newest captures when a part of the store is deleted or not copied, may go unnoticed. It is assumed.
- Q42: Is it enough that an erasure names the copies that may still hold the content, and leaves erasing there to the person (N16, forget#R430)? It is assumed.
- Q43: Does a set give only its list, so that a summary of a thread goes stale when a message is added, and not when one is edited unless the summary names that message too (derive#R807)? It is assumed.
- Q44: Is it right that an answer names what it read and not the question it answers, until questions can be kept (K39)? It is assumed.
- Q45: Is an answer unknown, and not fresh, when it rests on a fact that had ended before the answer was captured and it does not say when it was read (derive#R820)? It is assumed.
- Q46: Are these numbers right: 50 ms for a kept answer with 10 sources (derive#R828), and 1,000 kept answers looked at for one part (derive#R834)? It is assumed.
- Q47: Is it right to promise macOS before any check of DNA ran there (R22, install#R874)? No version is offered for it until the tests passed on macOS (install#R867). It is assumed.
- Q48: N18 leaves the reporting of what is stale to a later capability. Is that now the spec `derive` for kept answers, with outside stores still to come (G3)? It is assumed.
- Q50: May a question pick datums by the words they say (`spec.md`, "Asking", D127), and are these numbers right: 100 matches, 10,000 looked at, 50 ms at 2 million datums and not at the expected scale (K12), and slower after many drops (ask#R940)? It is assumed.
- Q52: Is it right that somebody who is on an included list only in a story is in the view only for questions about that story, while what the view itself says is the same for each question of one date (K61, D167)? The design does not say it. It is assumed.
- Q70: Is it right that a view that is taken out takes along everything that came only through it, also from further views (K70, R1210, D168)? When the mission takes out the night shift, which came in through the crew, the guests that only the night shift includes go too. The owner asked why the guests stay, and has not seen this rule. It is assumed.
- Q71: Is it right that removing a correction or a withdrawal brings back nothing, while withdrawing it does (ask#R1032)? When the mission includes Tom, that is withdrawn, and the withdrawal is removed, Tom stays out. When the withdrawal is withdrawn, Tom is back. It is assumed.
- Q72: Is it right that whatever a view includes is meant as it is now (K69, R1211, D169)? When somebody records a datum that replaces the crew itself, the mission goes on having all that came through the crew. When the crew is removed, the mission has neither the crew nor what came only through it. The coordinating agent chose it, and the owner has not seen it. It is assumed.
- Q73: Is it right that what was recorded in a datum that is withdrawn goes with it (K24, R1211, D169)? A program records a datum that replaces the crew itself, and a fact about Tom is recorded in that new datum. Then the replacement is withdrawn. The crew is there as before, and Tom is no longer in it. No command of DNA replaces a view or a list, and the name of one is a fact of its own, so only a program can come to this. It is assumed.
- Q74: Is it right that a correction of a membership that names no list or no member puts nobody on a list (K68), while a correction of what a view says leaves the rest as it was (K72)? The first is what DNA does today. When a view includes a list, and somebody corrects the membership of Tom by a datum that says only a new start, Tom is no longer on the list. It is assumed.
- Q75: Is it right that a word that was moved to another view gets its old place back once the two views are one (K69, K72)? The crew includes Tom, the mission takes Tom out, and a correction moves the inclusion to the mission, so Tom is in. Then one datum replaces both views, and Tom is out. It is assumed.
- Q76: Is it right that two words of one view that one correction replaced, and that a second correction moved to another view, are said there at one place, so that taking out wins (K72)? The mission takes out Ann, and then includes Ann. One correction replaces both, and a second one moves that to the crew: Ann is not in the crew. When each of the two words is moved by a correction of its own, in that order, Ann is in the crew. K72 decides it so, and hardly anybody will meet it. Whether DNA should go on accepting one correction of two things is asked in [dna#195](https://github.com/cyberuni/dna/issues/195). It is assumed.
- Q204: Is it right that an old view gives a fact as somebody corrected it whom that view never included (R1273, D224)? The view `work` of 0.1.0 includes only Ada, who said that Tom is a nurse, and shows that. Ben, whom it does not include, had corrected it to doctor. After the update `work` shows doctor. The owner chose that corrections hold for the whole store (Q131 of [dna#161](https://github.com/cyberuni/dna/issues/161)), and that old facts are seen by the same rule as new ones (R1289). A correction follows that rule too, but the owner was not asked about one in an old store. It is assumed.
- Q53: Is it right that a withdrawal and a removal bring nothing into the view that they were recorded in, so that a view can be cleaned up, while a view that includes one of them has what it withdrew or removed (K64, K68, D167)? The design says that what is said brings in what it is about, and does not name this exception. It is assumed.
- **Q51** (assumed) Is it right that the client (K58) has a version of its own, that each version of it needs the yes of the owner in the same place as a release of DNA does, and that the first one on npm holds no code (D130, D131)? It is assumed.
  <!-- ail sdd.from: client-issue; sdd.decided-by: decisions#D131 -->

## References

- [North Star](../../../../../NORTH-STAR.md): what DNA is, on one page.
- [Specification](../../../../../spec.md): the authority on the DNA model.
- [Vision](../../../../../vision.md): the owner's intent and analysis (cite as "vision F12").
- [Decision log](../../../docs/decisions.md): each decision, who decided it, and why.
- [ADR-0001](../../../../../docs/adr/0001-what-dna-owns.md): what DNA owns.
- [Plan](../../../docs/plan.md): the uses U1 to U5, and the laws the tests must hold.
- [Model findings](../../../docs/model-findings.md): F32 to F36, what the prototype broke.
- Research: [dna-store-fit](../../../../../.research/dna-store-fit/conclusion.md) covers feasibility and speed, and its
  [brief](../../../../../.research/dna-store-fit/brief.md) the requirements and the expected scale.
- Research: [mcp-protocol](../../../../../.research/mcp-protocol/conclusion.md) covers what each revision of MCP asks of DNA.
- Research: [herdr-role-separation](../../../../../.research/herdr-role-separation/conclusion.md) covers how other tools update a program
  that has a service.
- What the install rests on: Rust on [linking for Linux](https://doc.rust-lang.org/reference/linkage.html#static-and-dynamic-c-runtimes) and
  [for macOS](https://doc.rust-lang.org/rustc/platform-support/apple-darwin.html), GitHub on its
  [runners](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), the
  [end of macOS 15 there](https://github.com/actions/runner-images/issues/15456), and
  [releases](https://docs.github.com/en/rest/releases/releases), and a [test of the signature of the
  linker](https://github.com/nevenincs/vaultspec-core/issues/336) on macOS 26 with an Apple processor (Q47).
- What the release of the client rests on: npm on [trusted publishing](https://docs.npmjs.com/trusted-publishers), on
  [`npm trust`](https://docs.npmjs.com/cli/v11/commands/npm-trust), which needs the package to exist, and on
  [provenance](https://docs.npmjs.com/generating-provenance-statements), and the
  [release schedule of Node](https://github.com/nodejs/Release/blob/main/schedule.json).
- Research on the idea and prior art: [dna-prior-art](../../../../../.research/dna-prior-art/conclusion.md),
  [dna-as-system](../../../../../.research/dna-as-system/conclusion.md),
  [dna-pure-store](../../../../../.research/dna-pure-store/conclusion.md),
  [cynapse-on-dna](../../../../../.research/cynapse-on-dna/conclusion.md),
  [hypergraphdb](../../../../../.research/hypergraphdb/conclusion.md),
  [atomspace](../../../../../.research/atomspace/conclusion.md), and
  [typedb](../../../../../.research/typedb/conclusion.md).
