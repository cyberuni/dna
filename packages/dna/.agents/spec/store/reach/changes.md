# Changes

The record of the statements of `README.md`.

## Section: Reach

Agent wording of the outcome. The spec is named for what the actor gets, because N2 and N7 of the parent rule out a spec for each entry point.

Finding of the second cold judge, 2026-12-22. One outcome, and it now covers keeping others out. Updated through the command: text.

## UC17

UC1 of the parent says that many processes share one store. This use case says what the service (K27) of D32 owes them for that.

## UC17.1

From the decision graph: a path that does not reach the goal, which the sources leave open.

## UC17.2

From the decision graph: a path that does not reach the goal, which the sources leave open.

Revised on 2026-12-23 for D105 and D107: a service now also stops when a person or an update asks for it. Updated through the command: text.

## UC17.3

Found by asking what happens when the person updates DNA while the service runs.

Revised on 2026-12-23 for D107: being older is no longer enough to be replaced. Updated through the command: text; added sdd.decided-by decisions#D107.

## UC17.4

Induced from the source it names.

## UC17.5

From the decision graph: a path that does not reach the goal, which the sources leave open.

## UC17.6

From the decision graph: a path that does not reach the goal, which the sources leave open.

## UC18

D32 puts a service on the machine, which others could try to reach. The parent leaves out who may read among those who can reach a store (N13), so this use case says who can reach it.

## UC18.1

From the decision graph: a path that does not reach the goal, which the sources leave open.

## UC18.2

Induced from the source it names.

## UC18.3

From the decision graph: a path that does not reach the goal, which the sources leave open.

## UC20

A11 of the parent, and use U5 of the plan. MCP is the protocol that agents already speak (D51).

## UC20.1

From the decision graph: a path that does not reach the goal, which the sources leave open.

Finding of the cold judge, second round, 2026-12-22. The words of R527. Updated through the command: text.

## UC20.2

From the decision graph: a path that does not reach the goal, which the sources leave open.

## UC20.3

From the decision graph: a path that does not reach the goal, which the sources leave open.

## UC20.4

Agents send calls side by side, and one that waits would block the rest.

## UC20.5

From the decision graph: a path that does not reach the goal, which the sources leave open.

## UC20.6

From the decision graph: a path that does not reach the goal, which the sources leave open.

## UC21

D38: the other tools of the owner are in TypeScript and reach DNA through its service. A small client covers them.

## UC21.1

From the decision graph: a path that does not reach the goal, which the sources leave open.

## UC22

Follow says which changes are given. This use case says how waiting for one works at every entry point.

## UC22.1

From the decision graph: a path that does not reach the goal, which the sources leave open.

## UC22.2

From the decision graph: a path that does not reach the goal, which the sources leave open.

Finding of the second cold judge, 2026-12-22. Told apart from a single request. Updated through the command: text.

## R500

D32: many writers on one file are slow, unfair, and a risk to the file.

Finding of the second cold judge, 2026-12-22. The outcome, not the mechanism. R3 of the parent asks it for a capture. This one covers every change, and the handover from one service to the next. The mechanism, one process that has the files open, is for design.md. Updated through the command: text.

Finding of the cold judge, second round, 2026-12-22. Only what it adds to R3 of the parent, which now covers every change. Updated through the command: text.

## R501

R2 of the parent asks that they share one store. This one asks that none fails on the way.

## R502

Otherwise closing a terminal would cut off every agent.

A script that reads from a pipe waited until the service ended, 2026-12-29 ([dna#254](https://github.com/cyberuni/dna/pull/254), decisions#D312). Found while a hang of the tests on macOS was looked into. Updated: text.

## R503

The person has nothing to look after, so nothing may stay behind for good. 60 minutes is an agent choice. Asked in the parent, Q27.

Cold judge for R571, 2026-12-23. The exceptions were not named. Updated through the command: text. Updated through the command: text.

dna#50, 2026-12-26 (decisions#D156). R1101 gives a shorter time for a service whose file is gone. Updated: text. Updated through the command: text; added sdd.decided-by decisions#D156.

## R504

Forget asks that a pending erasure is finished within 1 minute after what held it up ends, without anyone asking (R408).

## R505

The actor cannot see that the service was about to stop.

Revised on 2026-12-23 for D105 and D107: the same holds for every reason to stop. Updated through the command: text; added sdd.decided-by decisions#D105; added sdd.decided-by decisions#D107.

Cold judge, 2026-12-26, on dna#127 (decisions#D157): a service also ends for a store that was moved. Updated: text.

The judge, 2026-12-26: what the statements left out, or said in two ways. Updated: text.

The commands of 0.2.0, 2026-12-28 (decisions#D290): A person restarts a service no more. Updated: text.

## R506

Without it, an update of DNA would have no effect until the service happens to stop. Asked in the parent, Q28.

Finding of the cold judge, second round, 2026-12-22. Without it, one waiting agent could hold up the newer DNA for a minute. Updated through the command: text.

Second judge round, 2026-12-22. Updated through the command: text.

Revised on 2026-12-23 for D107. Before, any newer version of DNA replaced the service. How the older service ends moved to R553, because it holds for a stop and a restart too. Updated through the command: text; added sdd.decided-by decisions#D107.

First cold judge, 2026-12-23. Control works whatever the numbers are (R565). Updated through the command: text.

D111, 2026-12-23: the owner answered "I guess so", so Q28 of the parent is answered and gone. The answer is hedged, so the state stays. Updated through the command: added sdd.decided-by decisions#D111.

Cold judge for R571, 2026-12-23. R572 is the exception. Updated through the command: text. Updated through the command: text.

Cold judge, 2026-12-26, on dna#127 (decisions#D157): a file that was moved is not gone, so it says deleted. Updated: text.

A cold judge of dna#129, 2026-12-26, without a recorded round (decisions#D158). It left out a store that was deleted while another is at its place, and one that was moved away. Updated: text.

The judge, 2026-12-26: what the statements left out, or said in two ways. Updated: text.

## R507

Otherwise two versions in use on one machine would keep replacing each other.

Edge added on 2026-12-23: a program that is too old is refused (R556), and the service goes on. Updated through the command: text.

Second cold judge round, 2026-12-23. Control works whatever the versions are. Updated through the command: text.

Cold judge, 2026-12-26, on dna#127 (decisions#D157): a file can have several names, each with its own service in turn. Updated: text.

A cold judge of dna#129, 2026-12-26, without a recorded round (decisions#D158). It did not say of which service it speaks when a file has two names, nor what becomes of a copy then. Updated: text.

The judge, 2026-12-26: what the statements left out, or said in two ways. Updated: text.

The judge, 2026-12-26, second round: shorter, because most of the findings were about words that the first round had added. Updated: text.

The commands of 0.2.0, 2026-12-28 (decisions#D290): A person restarts a service no more. Updated: text.

## R508

R5 of the parent asks this for a capture. The same holds for every request that can change a store.

Second judge round, 2026-12-22. Updated through the command: text.

The owner approved `view` for `instance` and `viewpoint` for `voice`, 2026-12-25 (decisions#D144). Only the words changed. Updated: text.

## R509

A capture repeated makes new datums (R102), so sending it again without asking would say a thing twice.

## R510

A mistyped location must not cost someone a file.

## R511

A mistyped folder would otherwise give an empty store, which looks like lost information.

## R512

Otherwise two services could open one file.

Cold judge, 2026-12-26, on dna#127 (decisions#D157): a file can have several names, each with its own service in turn. Updated: text.

## R513

The limit keeps one request from taking all memory. 64 MiB is an agent choice. Asked in the parent, Q27.

## R514

A misspelled setting that is ignored gives a wrong answer that looks right.

## R515

The machine lets every user and every web page try the address of the service.

Finding of the second cold judge, 2026-12-22. It names the two exceptions, which are in Browse. Updated through the command: text.

The commands of 0.2.0, 2026-12-28 (decisions#D290): only the names changed. Updated: text.

## R516

A store belongs to one machine for now.

## R517

A browser sends requests to the own machine for any page that asks.

## R518

A store holds private messages. A file can have been copied or made with wider access.

## R519

A key that leaked is worth nothing once the service has stopped.

Finding of the second cold judge, 2026-12-22. The outcome. The number of random bits is for design.md. Updated through the command: text.

## R520

Those places are read by others, kept, and pasted into messages.

Finding of the second cold judge, 2026-12-22. The outcome first, with the places as examples. Updated through the command: text.

## R522

A person should not have to choose a place before the first capture.

Finding of the second cold judge, 2026-12-22. It holds at every entry point. Updated through the command: text; added sdd.from UC17; removed sdd.from UC19.

## R526

Both eras are in use, and many agents still open with a handshake. The versions are named because a program of another version cannot connect. D51 is the evidence.

Finding of the second cold judge, 2026-12-22. The research on the protocol says what each revision asks, and that 2025-03-26 asks a server to accept a batch. Updated through the command: text; added sdd.from mcp; imports entry mcp.

## R527

See UC20.1.

Finding of the second cold judge, 2026-12-22. The evidence is the research on the protocol. Updated through the command: added sdd.from mcp.

Finding of the cold judge, second round, 2026-12-22. The older revisions have a place for one only, as the research on the protocol says. Updated through the command: text.

## R529

A mistake at set-up must not show up later as a wrong author.

## R530

An agent knows only what it is told. Datums hold text by others, which could try to direct it.

D56 adds the fields `name` and `text`. An agent that puts them in the content of a datum could never edit them. Updated through the command: text; added sdd.from dna-spec; added sdd.decided-by decisions#D56.

The owner approved `view` for `instance` and `viewpoint` for `voice`, 2026-12-25 (decisions#D144). Only the words changed. Updated: text.

The switch, 2026-12-28 (decisions#D227): The owner wants no word of DNA without its prefix. Agents write most facts, so they are told. Updated: text.

## R532

The entry points of the use cases name it, UC14 included. Who may drop is checked by DNA (R427). Asked in the parent, Q29.

Finding of the second cold judge, 2026-12-22. The form of R521. Updated through the command: text.

## R533

Erasing cannot be undone.

## R1283

Review of the switch, 2026-12-27 (decisions#D222): anybody may erase now, and an agent did so in one call. Added.

After the review of the switch, 2026-12-27 (decisions#D222): F13: a drop deletes for good too. Updated: text.

Removing what one person recorded in a view, 2026-12-28 (decisions#D280): it takes much at once, as an erasure does. Updated: text.

## R534

A fault of the protocol is often hidden from the agent, which then cannot correct itself.

## R535

A call with no answer leaves the agent waiting.

## R536

See UC20.4.

## R537

The protocol asks for the first. The second says what cancelling cannot do.

## R538

Otherwise each agent that ends leaves a process behind. 5 seconds is an agent choice. Asked in the parent, Q27.

Finding of the second cold judge, 2026-12-22. The evidence is the research on the protocol. Updated through the command: added sdd.from mcp.

## R539

R23 and R24 of the parent, for the client.

Finding of the second cold judge, 2026-12-22. The form of R521. R23 and R24 of the parent already ask for the same answers and causes. Updated through the command: text.

## R540

The client must not have a second way to start DNA that breaks the first.

Finding of the second cold judge, 2026-12-22. Only what is specific to the client. The rest is in UC17. Updated through the command: text.

## R541

Each package more is one that every application on DNA must trust and keep current.

## R542

The client is not DNA itself, so one can be there without the other.

## R543

It is what an application in TypeScript expects of a client.

## R544

cynapse runs on Node. DNA itself needs none (R21).

## R545

An actor that asks again and again wastes work, and one that waits without end cannot tell a quiet store from a lost line.

## R546

A line that stays silent for longer is often cut on the way. 60 seconds is an agent choice. Asked in the parent, Q27.

## R547

R305 asks that a point still works. Following from now must not lose the changes made while DNA was away.

Finding of the second cold judge, 2026-12-22. Only a follower goes on by itself. A single request is R550. Updated through the command: text.

## UC17.7

Finding of the second cold judge, 2026-12-22. It holds at every entry point, so it moved here from UC19.

## UC17.8

Finding of the second cold judge, 2026-12-22. A path that does not reach the goal and was missing.

## R548

Finding of the second cold judge, 2026-12-22. The case that R24 of the parent leaves open: no author was fixed.

## R549

Finding of the second cold judge, 2026-12-22. 20 seconds is an agent choice. Asked in the parent, Q27.

Finding of the cold judge, second round, 2026-12-22. It covers a takeover too, and is told apart from a wait of up to 60 seconds (R546). Updated through the command: text.

Revised on 2026-12-23 for D106 and D107: what takes the place is a service of the current program. Updated through the command: text.

## UC22.3

Finding of the second cold judge, 2026-12-22. Told apart from an actor that follows.

## R550

Finding of the second cold judge, 2026-12-22. Asking again is safe, because it changes nothing.

## R551

Written for the capability of copying a store, D70 to D72.

## R552

Consistency review, 2026-12-22 (D74).

## UC17.9

Added on 2026-12-23 for D107, which tells three refusals apart.

## UC17.10

Added on 2026-12-23 for D107, which tells three refusals apart.

## UC17.11

Added on 2026-12-23 for D107, which tells three refusals apart.

## UC21.2

Added on 2026-12-23 for D107, which settles what D102 left open: how a client learns that the program is too old for it.

## UC36

Added on 2026-12-23 for D107: a person can see, start, stop and restart a service. The goal is A9.7 of the parent.

Revised on 2026-12-23 for D110: the owner said that the commands should be there, so that a person can take control when needed. Updated through the command: state assumed to induced; added sdd.decided-by decisions#D110.

The commands of 0.2.0, 2026-12-28 (decisions#D290): A person restarts a service no more. Updated: text.

## UC36.1

From the decision graph: a path that does not reach the goal, which D107 leaves open.

## UC36.2

From the decision graph: a path that does not reach the goal, which D107 leaves open.

## UC36.3

From the decision graph: a path that does not reach the goal, which D107 leaves open.

## UC36.4

From the decision graph: a path that does not reach the goal, which D107 leaves open.

## R553

Moved out of R506 on 2026-12-23, where it was said only of a service that is replaced. That a stop and a restart by a person end a copy too is an agent choice, asked in the parent, Q48.

Revised on 2026-12-23 for D110: a person also waits for a copy, unless they ask not to. Q48 of the parent is answered and gone. Updated through the command: text; added sdd.decided-by decisions#D110.

Cold judge, 2026-12-26, on dna#127 (decisions#D157): a service also ends for a store that was moved. Updated: text.

A cold judge of dna#129, 2026-12-26, without a recorded round (decisions#D158). It did not say what becomes of a copy that is made through another name. Updated: text.

The judge, 2026-12-26: what the statements left out, or said in two ways. Updated: text.

The commands of 0.2.0, 2026-12-28 (decisions#D290): A person restarts a service no more. Updated: text.

One program that stood still in the middle of a request kept a service from ending, and every other request to the store was refused meanwhile, 2026-12-29 ([dna#254](https://github.com/cyberuni/dna/pull/254), decisions#D313). Updated: text.

The judge, 2026-12-30: the next service can do a request that the ending one did not get whole. Updated: text.

## R554

The other half of R506: most versions change nothing that the two say to each other.

Second cold judge round, 2026-12-23. Control works whatever the versions are. Updated through the command: text.

D111, 2026-12-23: the owner answered "I guess so", so Q28 of the parent is answered and gone. The answer is hedged, so the state stays. Updated through the command: added sdd.decided-by decisions#D111.

## R555

From D107. Replacing the service would not help, and would end its waits for nothing.

First cold judge, 2026-12-23. Control works whatever the numbers are (R565). Updated through the command: text.

## R556

From D107. An endpoint for agents runs for days, and starting it again is enough when DNA was updated meanwhile.

First cold judge, 2026-12-23. Control works whatever the numbers are (R565). Updated through the command: text.

## R557

From D107, which tells this case apart and does not replace the service for it. R514 is about a part that DNA does not know.

The commands of 0.2.0, 2026-12-28 (decisions#D290): A person restarts a service no more. Updated: text.

## R558

From D106. Tried on 2026-12-23 (dna#27): a running `dna mcp` started the old version again, or could start none.

First cold judge, 2026-12-23. For any other DNA, a removed file leaves no current program (K43). Updated through the command: text.

## R559

From D107.

## R560

From D107. Starting is not a way to replace a service.

Third cold judge round on dna#127, 2026-12-26: a store that was moved away gets no new one. Updated: text.

## R561

From D107. The next request starts a service, as UC1 of the parent asks. A stop does not wait for an erasure, unlike a stop for lack of use (R504), because the person asked for it.

First cold judge, 2026-12-23. Said in the terms of forget#R408, which finishes an erasure once what held it up ends. Updated through the command: text.

## R562

From D107.

Revised on 2026-12-23 for D110: a restart may first wait for a copy. Updated through the command: text.

The commands of 0.2.0, 2026-12-28 (decisions#D290): `service restart` goes. Removed.

## R563

What can be known before a service is ended is looked at first. D109: an older DNA cannot open a store that has a newer form.

The commands of 0.2.0, 2026-12-28 (decisions#D290): A person restarts a service no more. Updated: text.

## R564

The limit of R549. Asked in the parent, Q27.

Revised on 2026-12-23 for D110: the time of a copy does not count. Updated through the command: text; added sdd.decided-by decisions#D110.

Second cold judge round on dna#127, 2026-12-26: a start has the same limit, as E545 says. Updated: text.

The commands of 0.2.0, 2026-12-28 (decisions#D290): A person restarts a service no more. Updated: text.

## R565

They are the way out when the two cannot work together.

The commands of 0.2.0, 2026-12-28 (decisions#D290): A person restarts a service no more. Updated: text.

## R566

The person has to ask for that copy again.

Revised on 2026-12-23 for D110: only then does a copy end because of it. Updated through the command: text; added sdd.decided-by decisions#D110.

The commands of 0.2.0, 2026-12-28 (decisions#D290): A person restarts a service no more. Updated: text.

## R567

From D107: the client compares the same number.

## R568

First cold judge, 2026-12-23. A path that was missing. The limit is that of R549.

## UC36.5

First cold judge, 2026-12-23. A path that was missing.

The decision it rests on was added, 2026-12-23. Updated through the command: added sdd.decided-by decisions#D107.

## R569

From D110: a copy that is being made is waited for. What becomes of a command that is ended while it waits is an agent choice: nothing was done yet, so nothing is.

Cold judge on D109 and D110, 2026-12-23. It says what holds for a copy that is begun during the wait. Updated through the command: text.

Cold judge for R571, 2026-12-23. R571 refuses a restart when the file is gone. Updated through the command: text. Updated through the command: text.

The judge, 2026-12-26: what the statements left out, or said in two ways. Updated: text.

The judge of the third round, 2026-12-26: an older gap. Updated: text.

The commands of 0.2.0, 2026-12-28 (decisions#D290): A person restarts a service no more. Updated: text.

## UC36.6

Added on 2026-12-23 for D110.

The decision it rests on was added. Updated through the command: added sdd.decided-by decisions#D110.

## R570

Found by the cold judge, 2026-12-23. The program does so already, and no criterion said it. The form of R504.

## UC36.7

Cold review of the code, 2026-12-23. A new service would make an empty store in its place.

Cold judge, 2026-12-26, on dna#127 (decisions#D157): a file that was moved is not gone, so it says deleted. Updated: text.

The commands of 0.2.0, 2026-12-28 (decisions#D290): It was about `service restart`, which goes. Removed.

## R571

Cold review of the code, 2026-12-23. That service can be the last one that holds the data, and a new one would make an empty store in its place. An update leaves such a service alone too (install#R857). R562 speaks only of a restart that the person is told was done, so both hold.

dna#50, 2026-12-26 (decisions#D156). It goes on, but an unused one no longer for an hour. The reason stays: it can be the last that holds the data. Updated: text. Updated through the command: text; added sdd.decided-by decisions#D156.

The rest of the last finding of the cold judge, as the brief of the work asked, 2026-12-26. Gone means that no file is there. Updated: text. Updated through the command: text.

Cold judge, 2026-12-26, on dna#127 (decisions#D157): a file that was moved is not gone, so it says deleted. Updated: text.

dna#127, 2026-12-26 (decisions#D157), when the texts of dna#125 and dna#129 came together. A file that was moved is not deleted, and copy#R724 says what holds when another store is at the place, for a restart too. That was the open question Q52, which is removed. Updated: text.

A cold judge of dna#129, 2026-12-26, without a recorded round (decisions#D158). A store that was moved away while a copy is made was left out. Updated: text.

The third review of dna#129, 2026-12-26 (decisions#D158). A restart told that the file is gone when the store was moved. Updated: text.

Deleting all files of a store, 2026-12-27 (decisions#D156): the statement did not say that it needs the file that tells how to reach the service. What DNA does then is assumed, and Q125 stays open. Updated: text.

The reviewer of the code tried it again, 2026-12-27 (decisions#D158): what is a fault is told as one ([dna#166](https://github.com/cyberuni/dna/issues/166)), and the conditions are those of the program. Updated: text.

The judge of the spec of copies, 2026-12-27: with the log left, DNA refuses, and the two specs did not agree. Updated: text.

The commands of 0.2.0, 2026-12-28 (decisions#D290): It was about `service restart`, which goes. An update leaves such a service alone (install#R857). Removed.

## UC17.12

Cold judge for R571, 2026-12-23. The service refuses such a request already. Whether it may be replaced was open, and a new one would make an empty store in its place.

Cold judge, 2026-12-26, on dna#127 (decisions#D157): a file that was moved is not gone, so it says deleted. Updated: text.

## R572

Cold judge for R571, 2026-12-23. The service refuses such a request already. Whether it may be replaced was open, and a new one would make an empty store in its place.

Second cold judge for R571, 2026-12-23. Other criteria name other causes for a request, such as R513 to R515, R555, and R556. Updated through the command: text. Updated through the command: text.

dna#50, 2026-12-26 (decisions#D156). It goes on, but an unused one no longer for an hour. The reason stays: it can be the last that holds the data. Updated: text. Updated through the command: text; added sdd.decided-by decisions#D156.

The rest of the last finding of the cold judge, as the brief of the work asked, 2026-12-26. Gone means that no file is there. Updated: text. Updated through the command: text.

Cold judge, 2026-12-26, on dna#127 (decisions#D157): a file that was moved is not gone, so it says deleted. Updated: text.

dna#127, 2026-12-26 (decisions#D157), when the texts of dna#125 and dna#129 came together. A file that was moved is not deleted, and copy#R724 says what holds when another store is at the place, for a restart too. That was the open question Q52, which is removed. Updated: text.

A cold judge of dna#129, 2026-12-26, without a recorded round (decisions#D158). It named only one of two statements on when a service is unused. Updated: text.

The reviewer of the code tried it, 2026-12-27 (decisions#D158): the text said more than DNA does. Updated: text.

Deleting all files of a store, 2026-12-27 (decisions#D156): the statement did not say that it needs the file that tells how to reach the service. What DNA does then is assumed, and Q125 stays open. Updated: text.

The reviewer of the code tried it again, 2026-12-27 (decisions#D158): what is a fault is told as one ([dna#166](https://github.com/cyberuni/dna/issues/166)), and the conditions are those of the program. Updated: text.

The judge of the spec of copies, 2026-12-27: with the log left, DNA refuses, and the two specs did not agree. Updated: text.

## R907

Agent's choice, 2026-12-24 (decisions#D123). Small agents ran `dna mcp --by <name>`: it started, and every write then failed.

The owner approved `view` for `instance` and `viewpoint` for `voice`, 2026-12-25 (decisions#D144). Only the words changed. Updated: text.

The owner approved `alias` for the connection and what a person types, in place of `handle`, 2026-12-25 (decisions#D145). Only the word changed. Updated: text.

The settled page of commands and the brief of the work, 2026-12-26 ([dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8079273221), decisions#D162). The form is the agent's choice. Updated: text. Updated through the command: text; added sdd.decided-by decisions#D163.

Cold judge, 2026-12-26, first round on dna#100 (decisions#D162, decisions#D163). Two statements disagreed, or two people could build it in two ways. Updated: text. Updated through the command: text.

The switch, 2026-12-27 (decisions#D176): No view is used by default, also when there is only one. Updated: text.

## UC20.7

Agent's choice, 2026-12-24 (decisions#D123). From the decision graph.

## R960

Done when 3 of dna#38: says so and says what to do. R542 only says that it is told. 2026-12-24.

Renumbered through the command from R910 to R960.

## R961

Done when 3 of dna#38, 2026-12-24. R555 only names what is too old.

## R962

The client and DNA have versions of their own, so the types of a client can hold a request that an older installed DNA does not have. 2026-12-24.

Cold spec judge, 2026-12-24. The client cannot know what a restart would bring. Updated through the command: text.

## UC21.3

Cold spec judge, 2026-12-24: the path of R962 had no extension.

## R1101

dna#50, 2026-12-26 (decisions#D156). Until then the service went on for 60 minutes, and a program that made and removed many stores left a process behind for each. The 5 minutes are the agent's choice. Added.

Cold judge, 2026-12-26. It was not clear which requests count, and what another file does. Updated: text. Updated through the command: text.

Second cold judge, 2026-12-26. copy#R724 says what holds there. Updated: text. Updated through the command: text.

Third cold judge, 2026-12-26. R571 and R572 are only about a place with no file. Updated: text. Updated through the command: text.

An independent review of dna#125, 2026-12-26 (decisions#D156). Somebody can go on with a file that was moved, and the end of the old service then writes into it. So the shorter time is only for a file that nobody can open any more. Updated: text. Updated through the command: text.

Cold judge, 2026-12-26, in the first of the two rounds that were allowed after the stop. A move to another file system deletes the file here. Updated: text. Updated through the command: text.

dna#127, 2026-12-26 (decisions#D157). A file that was moved gets everything, and its service ends at once, so it needs no hour. A log that is left is kept. Updated: text.

The judge, 2026-12-26: what the statements left out, or said in two ways. Updated: text.

## R1102

dna#99, 2026-12-26 (decisions#D154). An agent that read a list of decisions got the replaced text beside the current one, with nothing that told them apart. No statement named `names` before. Added.

Cold judge, 2026-12-26. It contradicted ask#R1033 and ask#R217. Updated: text. Updated through the command: text.

Second cold judge, 2026-12-26. The other statements say which facts are given. Updated: text. Updated through the command: text.

An independent review of dna#125, 2026-12-26 (decisions#D154). An edit from an earlier time names the old fact as `added beside` too. Updated: text. Updated through the command: text.

Cold judge, 2026-12-26, in the first of the two rounds that were allowed after the stop. It was not clear which text is given, how short it is, and which past a question means, and the name of the output field was pinned. Updated: text. Updated through the command: text.

Cold judge, 2026-12-26, in the second of the two rounds that were allowed after the stop. A question has two times, and it was not clear what is cut. No judge has read this text yet. Updated: text. Updated through the command: text.

The settled page of commands and the brief of the work, 2026-12-26 ([dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8079273221), decisions#D162). The form is the agent's choice. Updated: text. Updated through the command: text; added sdd.decided-by decisions#D163.

Cold judge, 2026-12-26, first round on dna#100 (decisions#D162, decisions#D163). Two statements disagreed, or two people could build it in two ways. Updated: text. Updated through the command: text.

Cold judge, 2026-12-26, second round on dna#100 (decisions#D162, decisions#D163). Two statements disagreed, or two people could build it in two ways. Updated: text. Updated through the command: text.

The switch, 2026-12-27 (decisions#D221): A name holds for the whole store, so what a view includes needs no names of its own. Updated: text.

The switch, 2026-12-28 (decisions#D227): The owner wants no word of DNA without its prefix. Updated: text.

The commands of 0.2.0, 2026-12-28 (decisions#D294): Paging has other words, and `--full` goes. Updated: text.

## UC17.13

dna#127, 2026-12-26 (decisions#D157). Added.

## UC17.14

dna#127, 2026-12-26 (decisions#D157). Added.

## UC17.15

dna#127, 2026-12-26 (decisions#D157). Added.

Independent review of dna#129, 2026-12-26 (decisions#D158): a program that only reads keeps nobody away. Updated: text.

## R1103

dna#127, 2026-12-26 (decisions#D157). Added.

## R1104

dna#127, 2026-12-26 (decisions#D157). Added.

## R1105

dna#127, 2026-12-26 (decisions#D157). Added.

A cold judge of dna#129, 2026-12-26, without a recorded round (decisions#D158). It did not say what the service does when another program keeps the log from being put into the file. Updated: text.

The owner on [dna#152](https://github.com/cyberuni/dna/issues/152), 2026-12-26, as the coordinating agent passed it on: the causes need no list, and what counts is what a person can do (decisions#D158). It follows from copy#R1126 now. Updated: text.

The judge, 2026-12-26: what the statements left out, or said in two ways. Updated: text.

The judge, 2026-12-26, second round: shorter, because most of the findings were about words that the first round had added. Updated: text.

## R1106

dna#127, 2026-12-26 (decisions#D157). Added.

dna#127, 2026-12-26 (decisions#D157). It names R1101 too. Updated: text.

A cold judge of dna#129, 2026-12-26, without a recorded round (decisions#D158). It did not say what a start and a restart get while the old service still runs. Updated: text.

The judge, 2026-12-26: what the statements left out, or said in two ways. Updated: text.

The judge of the joined text, 2026-12-27: what the statements left out, or said in two ways. Updated: text.

The commands of 0.2.0, 2026-12-28 (decisions#D290): A person restarts a service no more. Updated: text.

## R1107

dna#127, 2026-12-26 (decisions#D157). Added.

Independent review of dna#129, 2026-12-26 (decisions#D158): a program that only reads keeps nobody away. Updated: text.

A cold judge of dna#129, 2026-12-26, without a recorded round (decisions#D158). A cause could be read as a condition. Updated: text.

## UC36.8

Third cold judge round on dna#127, 2026-12-26 (decisions#D157). Added.

The commands of 0.2.0, 2026-12-28 (decisions#D290): A person restarts a service no more. Updated: text.

## R1125

Third cold judge round on dna#127, 2026-12-26 (decisions#D157). Added.

2026-12-26. It was R1115 on this branch until now. Another item had that label before, and lost it in c543e26.

The judge, 2026-12-26: what the statements left out, or said in two ways. Updated: text.

The judge, 2026-12-26: a refusal had no edge of its own. Updated: text.

The judge of the joined text, 2026-12-27: what the statements left out, or said in two ways. Updated: text.

The commands of 0.2.0, 2026-12-28 (decisions#D290): A person restarts a service no more. Updated: text.

## R1118

Independent review of dna#129, 2026-12-26 (decisions#D158). A copied folder led to the store that it was copied from. Added.

A cold judge of dna#129, 2026-12-26, without a recorded round (decisions#D158). A folder that changed while it was copied was left out. Updated: text.

The owner on [dna#152](https://github.com/cyberuni/dna/issues/152), 2026-12-26, as the coordinating agent passed it on: the causes need no list, and what counts is what a person can do (decisions#D158). It follows from copy#R1126 now. Updated: text.

## R1119

Independent review of dna#129, 2026-12-26 (decisions#D158). A move that was undone kept everybody away for an hour. Added.

A cold judge of dna#129, 2026-12-26, without a recorded round (decisions#D158). It left out a copy, and a request after the service ended. Updated: text.

The owner on [dna#152](https://github.com/cyberuni/dna/issues/152), 2026-12-26, as the coordinating agent passed it on: the causes need no list, and what counts is what a person can do (decisions#D158). It follows from copy#R1126 now. Updated: text.

The judge of the joined text, 2026-12-27: what the statements left out, or said in two ways. Updated: text.

The reviewer of the code tried it, 2026-12-27 (decisions#D158): the text said more than DNA does. Updated: text.

The reviewer of the code tried it again, 2026-12-27 (decisions#D158): what is a fault is told as one ([dna#166](https://github.com/cyberuni/dna/issues/166)), and the conditions are those of the program. Updated: text.

## R1120

Independent review of dna#129, 2026-12-26 (decisions#D158). Another program kept DNA from a store that main opens. Added.

A cold judge of dna#129, 2026-12-26, without a recorded round (decisions#D158). It named only a program that opened the store during a move, and not one from before it. Updated: text.

The judge, 2026-12-26: what the statements left out, or said in two ways. Updated: text.

The judge, 2026-12-26, second round: shorter, because most of the findings were about words that the first round had added. Updated: text.

The judge of the joined text, 2026-12-27: what the statements left out, or said in two ways. Updated: text.

The reviewer of the code tried it, 2026-12-27 (decisions#D158): the text said more than DNA does. Updated: text.

## UC17.16

A cold judge of dna#129, 2026-12-26, without a recorded round (decisions#D158). No extension covered these. Added.

## UC17.17

A cold judge of dna#129, 2026-12-26, without a recorded round (decisions#D158). No extension covered this refusal. Added.

## Q55

The commands of 0.2.0, 2026-12-28 (decisions#D294): Paging has other words, and `--full` goes. Updated: text.

## Q125

The commands of 0.2.0, 2026-12-28 (decisions#D290): R571 of reach was about `service restart`, which goes. Updated: text.
