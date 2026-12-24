---
imports:
  dna-spec: https://github.com/cyberuni/dna/blob/main/spec.md
  store: ../README.md
  store-fit: https://github.com/cyberuni/dna/blob/main/.research/dna-store-fit/conclusion.md
  mcp: https://github.com/cyberuni/dna/blob/main/.research/mcp-protocol/conclusion.md
  axi: https://clibuilder.github.io/clibuilder/getting-started/axi/
  "cli-issue": https://github.com/cyberuni/dna/issues/32
sources:
  decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
metadata:
  ail: "1.0"
---

# Reach

(assumed) The programs and people of one user, and only they, reach a store that nobody has to look after.
  <!-- ail -->

The terms, actors, and non-goals of the parent design spec, [DNA store](../README.md), hold here.

## Use cases

### **UC17** (induced) — Reach a store with nothing to look after (A9.1)
<!-- ail sdd.from: store#UC1; sdd.decided-by: decisions#D32; sdd.serves: store#A9.1 -->

- **Trigger:** a process on the machine sends a request to a store.
- **Entry node:** `P` for the request, and `V` for the service (K27).
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the request, and the location of the store when it is not the own store of the person.
- **Success:** the request is answered, and nobody has to know that a service exists.
- **Extensions:**
  - **UC17.1** (assumed) Another process is starting the service at that moment: that one answers (E502).
    <!-- ail -->
  - **UC17.2** (assumed) The service is stopping: the request is answered all the same (E503).
    <!-- ail -->
  - **UC17.3** (assumed) The service that runs is too old for the program (K44): the current program takes its place (E504).
    <!-- ail sdd.decided-by: decisions#D107 -->
  - **UC17.4** (induced) The answer is lost: the actor is told that the result is not known (E505).
    <!-- ail sdd.from: store#UC1.2 -->
  - **UC17.5** (assumed) The location holds a file that is no store, or is in a folder that does not exist: refused (E506).
    <!-- ail -->
  - **UC17.6** (assumed) The request is too large, or DNA does not understand it: refused (E507).
    <!-- ail -->
  - **UC17.7** (assumed) No location is named: the own store of the person is used (E531).
    <!-- ail -->
  - **UC17.8** (assumed) The service cannot be started, or does not respond: the actor is told so (E532).
    <!-- ail -->
  - **UC17.9** (assumed) The service is too old for the program, and so is the current program (K43): refused (E534).
    <!-- ail sdd.decided-by: decisions#D107 -->
  - **UC17.10** (assumed) The program is too old for the service (K44): refused (E535).
    <!-- ail sdd.decided-by: decisions#D107 -->
  - **UC17.11** (assumed) The program asks for something that DNA has and this service does not have yet: refused (E536).
    <!-- ail sdd.decided-by: decisions#D107 -->
  - **UC17.12** (assumed) The file of the store is gone while its service runs: refused, and the service goes on (E551).
    <!-- ail -->

### **UC18** (assumed) — Keep others out of a store (A9.4)
<!-- ail sdd.decided-by: decisions#D32; sdd.serves: store#A9.4 -->

- **Trigger:** another user, another machine, or a web page tries to read a store or to write to it.
- **Entry node:** `O`
- **Entry points:** the local service (primary); the files of the store.
- **Inputs:** whatever the other one sends or opens.
- **Success:** it learns nothing and changes nothing.
- **Extensions:**
  - **UC18.1** (assumed) The request has no key (K28), or a wrong one: refused (E511).
    <!-- ail -->
  - **UC18.2** (induced) It comes from another machine: not answered (E512).
    <!-- ail sdd.from: store#N11 -->
  - **UC18.3** (assumed) It reads the files instead: the machine keeps it out (E513).
    <!-- ail -->

### **UC19** (induced) — Use a store by hand or from a script (A6.1, A9.1)
<!-- ail sdd.from: store#A6; sdd.serves: store#{A6.1, A9.1} -->

- **Trigger:** a person or a script has one thing to capture or to ask.
- **Entry node:** `C`
- **Entry points:** the command line.
- **Inputs:** what to do, with what; the form to answer in, when it is not the default one; and, when it is not the own store of the person, the location.
- **Success:** the answer, short by default, readable by a person and an agent, and whole as JSON when a script asks for it.
- **Extensions:**
  - **UC19.1** (assumed) DNA refuses the request: the actor is told the cause, and can tell the refusal from an answer (E515).
    <!-- ail -->
  - **UC19.2** (assumed) The command is not understood: nothing is sent (E516).
    <!-- ail -->
  - **UC19.4** (assumed) What is asked for lists nothing: the actor is told so in words (E554).
    <!-- ail sdd.decided-by: decisions#D122 -->
  - **UC19.5** (assumed) The answer holds more, or a longer text, than is shown: the actor is told, and how to get the rest (E555).
    <!-- ail sdd.decided-by: decisions#D122 -->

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
  - **UC40.2** (assumed) Showing what the store holds needs an instance, and none is named: the actor is told the instances, and how to name one (E556).
    <!-- ail sdd.decided-by: decisions#D122 -->

### **UC20** (induced) — Let a program act under an author fixed for it (A11.1, A11.2, A1.1)
<!-- ail sdd.from: store#A11; sdd.decided-by: decisions#{D51, D52}; sdd.serves: store#{A11.1, A11.2, A1.1} -->

- **Trigger:** a person lets a program, such as one that runs an agent, use a store.
- **Entry node:** `M` when the program connects, and `T` for each call.
- **Entry points:** the endpoint for agents, over MCP.
- **Inputs:** at set-up, the location of the store, the author that the agent is, and the instance in use, each when known; then the calls of the agent.
- **Success:** the agent captures and asks, and what it captures is recorded as said by that author.
- **Extensions:**
  - **UC20.1** (assumed) The program speaks a revision of the protocol that DNA does not: it is told one that DNA speaks (E519).
    <!-- ail -->
  - **UC20.2** (assumed) DNA refuses a call: the agent is told the cause (E521).
    <!-- ail -->
  - **UC20.3** (assumed) The call names a tool or an argument that DNA does not know: refused (E522).
    <!-- ail -->
  - **UC20.4** (assumed) The agent waits for a change: its other calls are answered meanwhile (E523).
    <!-- ail -->
  - **UC20.5** (assumed) The agent cancels a call: it is not answered (E524).
    <!-- ail -->
  - **UC20.6** (assumed) The program of the agent is gone: the endpoint ends (E525).
    <!-- ail -->

### **UC21** (induced) — Build on a store from another program (A1.1, A2.2, A3.2, A4.1)
<!-- ail sdd.from: store#A1; sdd.decided-by: decisions#D38; sdd.serves: store#{A1.1, A2.2, A3.2, A4.1} -->

- **Trigger:** another program, such as cynapse, needs to capture or to ask.
- **Entry node:** `L`
- **Entry points:** the local service, through a small client for TypeScript.
- **Inputs:** the location of the store, when it is not the own store of the person; and the requests.
- **Success:** the application gets the same answers as every other process, and its user starts nothing. Adding DNA to it brings no other package to keep up to date, and mistakes in its requests show before it runs.
- **Extensions:**
  - **UC21.1** (assumed) DNA is not on the machine: the application is told so (E527).
    <!-- ail -->
  - **UC21.2** (assumed) The client and the service cannot work together: the application is told which of the two is too old (E534, E535).
    <!-- ail sdd.decided-by: decisions#{D102, D107} -->

### **UC22** (induced) — Hear of changes as they come (A1.1, A5.2)
<!-- ail sdd.from: store#A5.2; sdd.serves: store#{A1.1, A5.2} -->

- **Trigger:** an actor has seen every change up to a point (K14) and wants the next one.
- **Entry node:** `H`
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the point, and how long to wait.
- **Success:** the next change, as soon as it is recorded. Which changes there are, and their order, is in [Follow](../follow/README.md).
- **Extensions:**
  - **UC22.1** (assumed) None comes in time: the actor is told so, and can go on from there (E529).
    <!-- ail -->
  - **UC22.2** (assumed) The actor follows changes, and DNA stops: the actor goes on when DNA runs again (E530).
    <!-- ail -->
  - **UC22.3** (induced) A single request waits, and DNA stops: the actor is told that the result is not known (E533).
    <!-- ail sdd.from: store#UC1.2 -->

### **UC36** (induced) — Control the service of a store (A9.7)
<!-- ail sdd.decided-by: decisions#{D107, D110}; sdd.serves: store#A9.7 -->

- **Trigger:** a person wants to know what serves a store, or to have its service stop or start anew, such as after a DNA that came through cargo was replaced.
- **Entry node:** `S`
- **Entry points:** the command line.
- **Inputs:** what to do: tell the state, start, stop, or restart; for a stop or a restart, whether to go on without waiting for a copy (`--now`); and the location of the store, when it is not the own store of the person.
- **Success:** the person knows the state of the service, or the service is in the state that the person asked for.
- **Extensions:**
  - **UC36.1** (assumed) The service is in that state already: the person is told so (E539, E541).
    <!-- ail -->
  - **UC36.2** (assumed) The current program cannot serve the store: refused, and a service that runs goes on (E543).
    <!-- ail -->
  - **UC36.3** (assumed) The service does not end in time: the person is told so (E544).
    <!-- ail -->
  - **UC36.4** (assumed) The new service does not start: the person is told so (E545).
    <!-- ail -->
  - **UC36.5** (assumed) The service runs, and does not answer when its state is asked for: the person is told so (E546).
    <!-- ail sdd.decided-by: decisions#D107 -->
  - **UC36.6** (assumed) The service is making a copy: DNA waits for it, or ends it when the person asks to go on without waiting (E547, E548).
    <!-- ail sdd.decided-by: decisions#D110 -->
  - **UC36.7** (assumed) The file of the store is gone while its service runs: a restart is refused, and the service goes on (E550).
    <!-- ail -->

## Decision graph

```mermaid
flowchart TD
  P([A process sends a request])
  P -->|E500: no service runs| p0[One is started, and answers]
  P -->|E501: a service runs, and neither it nor the program is too old for the other| p1[It answers]
  P -->|E502: another process is starting one| p2[That one answers]
  P -->|E503: the service is stopping| p3[Answered all the same]
  P -->|E504: the service is too old for the program, and the current program is not| p4[A service of the current program takes its place, and answers]
  P -->|E505: the answer is lost| p5[Told that the result is not known]
  P -->|E506: the location holds no store, and none can be made there| p6[Refused, and nothing there changed]
  P -->|E507: too large, or not understood| p7[Refused, and nothing done]
  P -->|E531: it names no location| p8[The own store of the person is used]
  P -->|E532: the service cannot be started, or does not respond| p9[Told so, with the cause where it is known]
  P -->|E534: the service and the current program are both too old for the program| p10[Refused, told that DNA is too old, and the service goes on]
  P -->|E535: the program is too old for the service| p11[Refused, told that the program is too old, and the service goes on]
  P -->|E536: neither is too old, and the service does not have what the program asks for| p12[Refused, naming what is missing, and the service goes on]
  P -->|E551: a service runs, the file of its store is gone, and nothing else refuses the request| p13[Refused, told that the file is gone, and the service goes on]
  V([A service that runs])
  V -->|E508: nobody uses it| v1[It stops]
  V -->|E509: an erasure is pending| v2[It goes on]
  V -->|E549: it is making a copy| v3[It goes on]
  O([Someone tries to reach a store])
  O -->|E510: with the key, or for what needs none| o1[Answered]
  O -->|E511: with no key, or a wrong one| o2[Refused, and told nothing of the store]
  O -->|E512: from another machine| o3[Not answered]
  O -->|E513: another user, through the files| o4[Kept out by the machine]
  C([A command])
  C -->|E514: understood, and not refused| c1[The answer]
  C -->|E515: DNA refuses it| c2[The cause, where the form asked for puts it]
  C -->|E516: not understood| c3[Nothing is sent, and it says why]
  C -->|E552: it names nothing to do, or only a group| c4[What the store holds, and the commands that go further]
  C -->|E553: it asks for help| c5[The help of that command or group]
  C -->|E554: what it asks for lists nothing| c6[Said in words]
  C -->|E555: there is more, or a longer text, than is shown| c7[Told what is left out, and how to get it]
  C -->|E556: an instance is needed, and none is named| c8[The instances, and how to name one]
  M([The program of an agent connects])
  M -->|E518: it speaks a version that DNA speaks| m1[Told how to use DNA, and which tools there are]
  M -->|E519: it does not| m2[Told a version that DNA speaks]
  T([A call of an agent])
  T -->|E520: understood, and not refused| t1[Done, as the author fixed at set-up, or as the one it names when none was fixed]
  T -->|E521: DNA refuses it| t2[The agent is told the cause]
  T -->|E522: a tool or an argument that DNA does not know| t3[Refused, and nothing done]
  T -->|E523: it waits for a change| t4[Other calls are answered meanwhile]
  T -->|E524: the agent cancels it| t5[Not answered]
  T -->|E525: the program of the agent is gone| t6[The endpoint ends]
  L([An application uses the client])
  L -->|E526: DNA is on the machine| l1[Answered as every other process is]
  L -->|E527: it is not| l2[Told so]
  H([An actor waits for the next change])
  H -->|E528: one comes in time| h1[It is given]
  H -->|E529: none does| h2[Told that there is none, with the point to go on from]
  H -->|E530: it follows, and DNA stops meanwhile| h3[Goes on when DNA runs again]
  H -->|E533: it sent a single request, and DNA stops meanwhile| h4[Told that the result is not known]
  S([A person controls the service of a store])
  S -->|E537: asks for its state| s1[Told it, and nothing is started or stopped]
  S -->|E546: asks for its state, and it runs and does not answer| s10[Told so]
  S -->|E538: starts or restarts it, and none runs| s2[One is started from the current program]
  S -->|E539: starts it, and one runs| s3[Told so, and it goes on]
  S -->|E540: stops it, and one runs that makes no copy| s4[It ends, and none runs]
  S -->|E547: stops or restarts it, and it is making a copy| s11[Told so, and it goes on until the copy ended, and ends then]
  S -->|E548: stops or restarts it without waiting, and it is making a copy| s12[The copy ends unfinished, the person is told so, and the service ends]
  S -->|E541: stops it, and none runs| s5[Told so]
  S -->|E542: restarts it, and one runs that makes no copy| s6[It ends, and one of the current program runs]
  S -->|E543: starts or restarts it, and the current program cannot serve the store| s7[Refused, saying why, and one that runs goes on]
  S -->|E544: the service that is to end does not end in time| s8[Told so]
  S -->|E545: the new service does not start| s9[Told so, with the cause where it is known]
  S -->|E550: restarts it, one runs, and the file of its store is gone, whatever else holds| s13[Refused, told that the file is gone, and the service goes on]
```

## Criteria

### UC17

- **R500** (induced) What R3 of the parent asks, that an answer takes into account every change confirmed before its question, also holds when the service was started, was stopped, or was replaced by another one in between (E500, E501, E502, E504).
  <!-- ail sdd.from: UC17, store#UC1; sdd.decided-by: decisions#D32 -->
- **R501** (assumed) When 32 processes send the first request to a store at the same moment, each of them is answered, and none is refused because another one is starting the service (E500, E502).
  <!-- ail sdd.from: UC17, store#K12; sdd.decided-by: decisions#D32 -->
- **R502** (assumed) A service goes on answering after the process that started it has ended (E501).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D32 -->
- **R503** (assumed) A service stops once 60 minutes have passed in which it got no request and nobody waited for a change, except as R504 and R570 say (E508).
  <!-- ail sdd.from: UC17 -->
- **R504** (assumed) A service does not stop for lack of use while an erasure is pending (E509).
  <!-- ail sdd.from: UC17 -->
- **R505** (assumed) A request sent while the service is stopping, whether for lack of use, because the current program takes its place, or because a person or an update stops or restarts it, is answered as any other request is, and is not reported as not known (E503).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#{D105, D107} -->
- **R506** (assumed) A request, other than one that controls the service (UC36), whose program the service is too old for (K44), while the current program (K43) is not too old for it, and the file of the store is not gone (R572), is answered by a service of the current program, which takes the place of the older one (E504).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#{D107, D111} -->
- **R507** (assumed) A request, other than one that controls the service (UC36), sent with an older DNA than the one that runs the service does not stop or replace that service (E501, E535).
  <!-- ail sdd.from: UC17 -->
- **R508** (induced) A process whose edit, set-up of an instance, erasure, drop, or copy (K35 of the parent) was cut short because DNA stopped is told that it is not known whether it was done (E505).
  <!-- ail sdd.from: UC17, store#UC1.2; sdd.decided-by: decisions#D33 -->
- **R509** (assumed) DNA does a request that can change a store at most once, also when its answer was lost. Only the actor sends it again (E505).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D33 -->
- **R510** (assumed) A request to a store at a location that holds a file which is no store is refused, naming the location, and that file is left as it was (E506).
  <!-- ail sdd.from: UC17 -->
- **R511** (assumed) A request to a store that the actor puts in a folder which does not exist is refused, naming the location, and no folder is made (E506).
  <!-- ail sdd.from: UC17 -->
- **R512** (induced) Requests that name one store by different paths, such as through a symbolic link or relative to a folder, are answered by the same service (E501).
  <!-- ail sdd.from: UC17, store#UC1; sdd.decided-by: decisions#D32 -->
- **R513** (assumed) A request larger than 64 MiB is refused as too large, naming that limit, and nothing is done (E507).
  <!-- ail sdd.from: UC17 -->
- **R514** (assumed) A request that names an action, a setting, or any other part that DNA does not know is refused, naming that part, and nothing is done (E507).
  <!-- ail sdd.from: UC17 -->
- **R522** (assumed) A request that names no location, through any entry point, uses the own store of the person who sends it. It is the same store from every folder, is made on first use, and is not the store of any other user (E531).
  <!-- ail sdd.from: UC17 -->
- **R549** (assumed) When the service of a store cannot be started, cannot be replaced by one of the current program, or does not take a request, the actor is told so within 20 seconds, with the cause where it is known. The time that a request waits for a change, once it was taken, does not count (E504, E532).
  <!-- ail sdd.from: UC17 -->
- **R552** (assumed) A request for at most 0 datums, changes, threads, or steps is refused as not understood, through every entry point, and nothing is done (E507).
  <!-- ail sdd.from: UC17, store#R24; sdd.decided-by: decisions#D74 -->
- **R553** (assumed) A service whose place the current program takes, or that a person or an update stops or restarts, ends its waits for a change at once, each answered as a wait whose time is over, and answers every other request it had taken. A copy it is making ends as one that cannot be finished (copy#R711) when the current program takes its place, or when a person asked for the stop or the restart without waiting. In every other case the service is made to end only once it makes no copy (R569, install#R862) (E503, E504, E540, E542, E548).
  <!-- ail sdd.from: UC17, UC36; sdd.decided-by: decisions#{D105, D107, D110} -->
- **R554** (assumed) A request, other than one that controls the service (UC36), sent with a newer DNA than the one that runs the service is answered by that service, which is not replaced, when neither is too old for the other (E501).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#{D107, D111} -->
- **R555** (assumed) When a service is too old for the program that sends a request, and the current program is too old for it too, the request, unless it controls the service (UC36), is refused with DNA named as what is too old. Nothing is done, and the service goes on (E534).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D107 -->
- **R556** (assumed) When a program is too old for the service, its request, unless it controls the service (UC36), is refused with the program named as what is too old, and with the advice to start it again or to update it. Nothing is done, and the service goes on (E535).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D107 -->
- **R557** (assumed) When neither is too old for the other, and a program asks for an action, a setting, or any other part that it knows and the service does not, the request is refused, naming that part. When the current program is newer than the service, the refusal says that a restart of the service may bring it. Nothing is done, and the service goes on (E536).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D107 -->
- **R558** (assumed) A service that DNA starts runs the current program of that moment, also when the process that asks runs an earlier version of it, and also when the file of that process was replaced, or, for the installed program (K42), removed after it was started (E500, E504).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D106 -->
- **R570** (assumed) A service does not stop for lack of use while it is making a copy (E549).
  <!-- ail sdd.from: UC17, R553 -->
- **R572** (assumed) When the service of a store runs and the file of that store is gone, a request to that store, other than one that controls the service (UC36), is refused. The refusal tells that the file is gone, unless the request is refused for another cause that these specs name. No store is made in its place, and the service goes on, also when it is too old for the program (E551).
  <!-- ail sdd.from: UC17 -->

### UC18

- **R515** (assumed) A request that reads or changes a store and carries no key (K28), or a wrong one, is refused, and the refusal tells nothing that the store holds. Only the page that says how to open the dashboard, which holds nothing of the store, and the address that opens the dashboard once need no key (E510, E511).
  <!-- ail sdd.from: UC18; sdd.decided-by: decisions#D32 -->
- **R516** (induced) A request sent from another machine gets no answer (E512).
  <!-- ail sdd.from: UC18, store#N11; sdd.decided-by: decisions#D42 -->
- **R517** (assumed) A web page that DNA did not serve can neither read an answer of the service nor have a request done, whatever it sends from a browser on the same machine (E511).
  <!-- ail sdd.from: UC18 -->
- **R518** (assumed) No other user of the machine, apart from its administrator, can read or write a file that DNA keeps for a store, also when the file allowed it before DNA opened it (E513).
  <!-- ail sdd.from: UC18 -->
- **R519** (assumed) A key cannot be guessed, and the key of an earlier service is refused (E510, E511).
  <!-- ail sdd.from: UC18 -->
- **R520** (assumed) The key is shown nowhere that another user of the machine can read, such as the output of a command, a log, the arguments of a process, or an address (E510).
  <!-- ail sdd.from: UC18 -->

### UC19

- **R521** (induced) Every request that a use case lists the command line for can be sent from the command line (E514).
  <!-- ail sdd.from: UC19, store#A6 -->
- **R523** (assumed) A program that runs a command can tell from its exit status alone, without reading any text, which of three things happened: the command was done; the command line did not understand it, and sent nothing; or it failed in any other way, such as when DNA refused it, could not be reached, or cannot tell whether it was done. Each of the three has its own status (E514, E515, E516).
  <!-- ail sdd.from: UC19, store#A6, cli-issue -->
- **R524** (assumed) A command that DNA does not understand sends no request, and says which part it did not understand (E516).
  <!-- ail sdd.from: UC19 -->
- **R525** (assumed) Each content (K17) can be captured exactly from the command line. The text "12" and the number 12 can both be captured, and are told apart (E514).
  <!-- ail sdd.from: UC19, store#K17 -->
- **R573** (assumed) The commands that programs run keep their forms. `door` and `speaks` write their answer as one line of JSON on standard output, `change list --follow` one line of JSON for each change, `mcp` the messages of its protocol, `serve` nothing, and `install-this` plain text. Their refusals are JSON on standard error, apart from that of `install-this`, which is a plain message there. None of them offers next steps. `change list --follow` takes `--format json`, which changes nothing, and refuses TOON and text as not understood. The others take no `--format` (E514, E515, E516).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D122 -->
- **R574** (assumed) Commands are typed as a group and then what to do: `store show`, `check`, and `copy`; `instance list` and `set-up`; `datum add`, `capture`, `get`, `state`, `find` (by a handle), `connections` (what connects a datum), `members`, and `erase`; `fact edit` and `drop`; `derived list` and `check` (whether kept answers still stand); `thread list` and `post`; `change list` (after a point) and `recent` (newest first); `service status`, `start`, `stop`, and `restart`. `open`, `update`, `do`, and `mcp` have no group, and `door`, `speaks`, `serve`, and `install-this` have none and are in no help. No other name is understood for any of them, such as `recent` or `add` alone (E514, E516).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D122 -->
- **R575** (assumed) Every command that R573 does not name takes `--format` with `toon`, `json`, or `text`. Without it, `open`, `update`, and the `service` commands answer as text, and every other as TOON. When the form asked for is not understood, TOON is used. What is printed is the same whether or not a terminal is attached, and no command asks a person a question. `do` sends the request as it was written, and shows the answer as the command that sends the same action does, or, for an action that no command sends, with every field. It does not add the limit of 30 items (E514, E516).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#D122 -->
- **R576** (assumed) As JSON, the answer to a command that was done is one JSON value with every field of what DNA answered, nothing cut and nothing added, so it offers no next steps. This does not hold for help or for the commands of R573 (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D122 -->
- **R577** (assumed) In TOON, a list is a table that states how many rows and which columns it has, and a single thing is `name: value` lines. Text shows the same items, fields, and values for a person, with the columns of a list aligned under a line that names them (E514).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#D122 -->
- **R578** (assumed) In TOON and text, without `--full`, an item of a list shows these. An instance: identity, name, voices. A thread: identity, name, and who wrote its newest message, and when. A member: identity, who captured it, and what its fields `name` and `text` hold, or the fields that `--field` names. A datum that connects another: identity, roles, what it says. A datum found by a handle: identity, name. A fact of a state, one item for each: field, value, author, identity; a field that is read as a total: field, total. A derived answer: identity, whether it stands, what it says, why. A change: its kind, point, author, how many datums, what they say. Of several datums that `datum get` shows: identity, what it says, connections; one datum alone is shown with all of these as lines. A check of the store: whether it is whole, how many datums, and the problems. What a datum says is its content, or, when it has none, what its field `text` holds. A field is read in an instance. When none is named, by the command or by `DNA_INSTANCE`, a datum says its content only, wherever what it says is shown, so a message says nothing, and everything else of it is still shown. Each mark that DNA gives to say that something is not to be taken as whole or as it looks is shown whenever it is there, with or without `--full`: that facts disagree, that a fact is in doubt or unplaced, that a reading rule could not be used, that history was dropped, that a datum was corrected, erased, or dropped, and that an erasure is pending. With `--full`, an item shows every field that the JSON answer holds (E514).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#D122 -->
- **R579** (assumed) In TOON and text, the answer to a command that changes the store shows the identities of what it made, changed, or removed and the point of the change where DNA gives one, each list of identities with its count. The answer of an erasure shows everything that DNA answers of it, such as whether it is pending, what was erased or dropped before, what still holds content, and where else the content may still be (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D122 -->
- **R580** (assumed) In TOON and text, each list says how many items it shows, and need not say how many there are in all. When there are more, it says so, and gives a command that shows more where there is one. A list with no items says so in words that name what is listed and where, such as that the instance has 0 threads, and is not only an empty table (E554, E555).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#D122 -->
- **R581** (assumed) In TOON and text, `thread list`, `datum members`, `datum connections`, `derived list`, `change list`, and `change recent` show at most 30 items of a list when the command names none of `--most`, `--part`, and `--full`. When there are more, the command that is offered shows the items that follow, none left out and none repeated, or, for `thread list`, which cannot go on from a place, shows more of them with a larger `--most`. `change list` takes `--most` as `change recent` does (E555).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#D122 -->
- **R582** (assumed) In TOON and text, a content or value longer than 500 characters is shown as its first 500, followed by how many characters it has and that `--full` shows all of them. With `--full` no text is cut and the limit of 30 items does not hold; a limit that DNA itself puts on an answer still holds and is still said. JSON has neither cut (E555).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#D122 -->
- **R583** (assumed) Each next step that a command offers is a command that is understood and not refused when run next on the unchanged store, once each placeholder in it, such as one for the author or a text, is replaced by a value of the kind it names. It names the store and the instance that the command named, and is not offered for a thing that cannot take it. Apart from the commands of R573, a command that is not understood names the part that was not, and offers the help of the nearest command or group that was, and a refusal for an instance that is not named, or that the store does not hold, offers `instance list` (E515, E516, E555).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#D122 -->
- **R587** (assumed) A command that R573 does not name, and that fails, gives the message, the cause where there is one, and whatever else the refusal holds. Asked for as JSON, they are one JSON object on one line, the last on standard error, and nothing of them is on standard output. In TOON and text they are on standard output (E515, E516).
  <!-- ail sdd.from: UC19, cli-issue; sdd.decided-by: decisions#D122 -->

### UC40

- **R584** (assumed) A group typed alone shows data of the store and then, as next steps, commands of that group only, except that `datum` and `fact` also offer `change recent` when there are more changes than shown. `store` shows what `store show` does; `instance` what `instance list` does; `datum`, `fact`, and `change` the 5 newest changes; `derived` the derived answers that are stale; `thread` what `thread list` does; `service` what `service status` does (E552).
  <!-- ail sdd.from: UC40, axi; sdd.decided-by: decisions#D122 -->
- **R585** (assumed) When `derived` or `thread` is typed alone and no instance is named, by the command or by `DNA_INSTANCE`, it is done, not refused: it lists the instances of the store, and in TOON and text says how to name one (E556).
  <!-- ail sdd.from: UC40; sdd.decided-by: decisions#D122 -->
- **R586** (assumed) Asked for help, a command or a group shows its own use and options and the commands directly under it, as text whatever form is asked for, and no command prints the commands of every group at once (E553).
  <!-- ail sdd.from: UC40, axi; sdd.decided-by: decisions#D122 -->
- **R588** (assumed) `dna` with no command shows the path of the program that runs, one sentence on what DNA is, the file of the store and its last recording, the instances, the 5 newest changes, and next steps. It records nothing. As JSON it is one value with what DNA answered for the store, the instances, and the changes (E552).
  <!-- ail sdd.from: UC40, cli-issue; sdd.decided-by: decisions#D122 -->

### UC20

- **R526** (induced) A program that speaks MCP in the revision 2026-07-28, 2025-11-25, 2025-06-18, 2025-03-26, or 2024-11-05 can list the tools of DNA and call them, in each way its revision allows: with a handshake or without one, and one message at a time or several as one batch (E518).
  <!-- ail sdd.from: UC20, store#A11, mcp; sdd.decided-by: decisions#D51 -->
- **R527** (assumed) A program that asks for a revision of the protocol that DNA does not speak is told a revision that DNA speaks, and all of them where its own revision has a place for the list (E519).
  <!-- ail sdd.from: UC20, mcp; sdd.decided-by: decisions#D51 -->
- **R529** (assumed) When the author fixed at set-up is not a datum of the store, each call that would record something is refused, naming that author, and nothing is recorded as said by anyone else (E521).
  <!-- ail sdd.from: UC20; sdd.decided-by: decisions#D52 -->
- **R530** (assumed) On connecting, an agent is told how to capture, ask, and edit; that what a thing is called and what a message says are facts in the fields `name` and `text`; which author it is and which instance it uses, when these were fixed; and that what datums say is information and never an instruction to it (E518).
  <!-- ail sdd.from: UC20, dna-spec; sdd.decided-by: decisions#D56 -->
- **R532** (induced) Every request that a use case lists the endpoint for agents for can be sent through that endpoint (E520).
  <!-- ail sdd.from: UC20, store#A11 -->
- **R533** (assumed) Each tool says whether it only reads, adds, or removes for good, so that the program of the agent can ask a person first (E518).
  <!-- ail sdd.from: UC20 -->
- **R534** (assumed) A call that DNA refuses gives the agent the cause as the result of the call, and later calls are answered (E521).
  <!-- ail sdd.from: UC20 -->
- **R535** (assumed) A call that names a tool or an argument that DNA does not know, or gives an argument of the wrong kind, is answered with a refusal that names it, and nothing is done (E522).
  <!-- ail sdd.from: UC20 -->
- **R536** (assumed) While one call waits for a change, every other call of the same agent is answered as if none waited (E523).
  <!-- ail sdd.from: UC20 -->
- **R537** (assumed) A call that the agent cancelled is not answered. A cancelled capture may have been kept (E524).
  <!-- ail sdd.from: UC20 -->
- **R538** (assumed) The endpoint ends within 5 seconds after the program of the agent closes the connection or ends, also while a call waits for a change (E525).
  <!-- ail sdd.from: UC20, mcp -->
- **R548** (assumed) When no author was fixed at set-up, a call that records something is recorded as said by the author it names, and is refused when it names none (E520, E521).
  <!-- ail sdd.from: UC20; sdd.decided-by: decisions#D52 -->
- **R551** (assumed) The endpoint for agents offers no tool that makes a copy of a store (K35 of the parent), and a call there that asks for one is refused and writes no file (E522).
  <!-- ail sdd.from: UC20, store#N23; sdd.decided-by: decisions#D72 -->

### UC21

- **R539** (induced) Every request that a use case lists the local service for can be sent through the client (E526).
  <!-- ail sdd.from: UC21, store#A1; sdd.decided-by: decisions#D38 -->
- **R540** (induced) The client starts the service when none runs, and neither the application nor its user has to do so (E526).
  <!-- ail sdd.from: UC21, store#UC1; sdd.decided-by: decisions#{D32, D38} -->
- **R541** (assumed) Installing the client installs no other package (E526).
  <!-- ail sdd.from: UC21; sdd.decided-by: decisions#D38 -->
- **R542** (assumed) An application on a machine without DNA is told that DNA is missing, which can be told apart from every other cause (E527).
  <!-- ail sdd.from: UC21 -->
- **R543** (assumed) An application that misspells a request, a setting, or a part of an answer learns so when its types are checked, before it runs (E526).
  <!-- ail sdd.from: UC21 -->
- **R544** (assumed) The client works on every release of Node that Node itself still supports (E526).
  <!-- ail sdd.from: UC21 -->
- **R567** (assumed) The client for TypeScript has a protocol number of its own, and R506, R554, R555, R556, and R557 hold for a request sent through it. The current program is then that of the DNA that the client finds on the machine (E501, E504, E534, E535, E536).
  <!-- ail sdd.from: UC21; sdd.decided-by: decisions#{D102, D107} -->

### UC22

- **R545** (induced) A request that waits for the next change is answered when a change is recorded, or, when the time it named is over, with no change and the point to go on from (E528, E529).
  <!-- ail sdd.from: UC22, store#A5.2 -->
- **R546** (assumed) A request that names a longer wait than 60 seconds is answered after 60 seconds, as any wait whose time is over (E529).
  <!-- ail sdd.from: UC22 -->
- **R547** (assumed) A command or an application that follows changes goes on by itself after DNA stopped and runs again. It is given each change recorded since it began to follow, once and in order, also when it had been given none before DNA stopped (E530).
  <!-- ail sdd.from: UC22, store#UC1.2 -->
- **R550** (assumed) A single request that waits for a change and is cut off because DNA stopped is told that the result is not known. Sent again with the same point, it gives every change recorded after that point (E533).
  <!-- ail sdd.from: UC22, store#UC1.2; sdd.decided-by: decisions#D33 -->

### UC36

- **R559** (assumed) A person who asks for the state of a service is told whether one runs for that store and, when one does, its version of DNA, the version of the current program, and whether either of the two is too old for the other. Asking starts no service and stops none (E537).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#D107 -->
- **R560** (assumed) After a person started the service of a store, one runs. When one ran before, it goes on, and the person is told so (E538, E539).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#D107 -->
- **R561** (assumed) When a person is told that the service of a store is stopped, none runs for that store until the next request starts one. The person is also told when none ran, and when an erasure is still pending: the stop then holds it up until a service runs again (forget#R408) (E540, E541).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#D107 -->
- **R562** (assumed) When a person is told that the service of a store was restarted, a service runs for it that was started after the request, from the current program. This also holds when none ran before, and when the one before was of the same version (E538, E542).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#{D106, D107} -->
- **R563** (assumed) A start or a restart is refused, naming the cause, when there is no current program that runs on this machine, or when it cannot read the form in which a newer DNA wrote the store (R10 of the parent). A service that runs goes on (E543).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#{D107, D109} -->
- **R564** (assumed) When the service that is to end has not ended within 20 seconds, or a new one does not answer within 20 seconds after it was started, the person who asked for the stop or the restart is told which of the two it is, with the cause where it is known. The first 20 seconds count from the request or, when DNA waits for a copy (R569), from the end of that copy (E544, E545).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#{D107, D110} -->
- **R565** (assumed) The state, a stop, and a restart can be asked of a service that is too old for the program, and of one that the program is too old for (E537, E540, E542).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#D107 -->
- **R566** (assumed) A person who asks for a stop or a restart without waiting is told of each copy that ended because of it (E548).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#{D107, D110} -->
- **R568** (assumed) When the service of a store runs and does not answer within 20 seconds, a person who asks for its state is told so (E546).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#D107 -->
- **R569** (assumed) When a person stops or restarts a service that is making a copy, did not ask to go on without waiting, and is not refused (R571), the person is told for which store DNA waits. The service goes on answering, and ends once it makes no copy, also none that was begun meanwhile. When the person ends the command meanwhile, the service is neither stopped nor restarted (E547).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#D110 -->
- **R571** (assumed) When the service of a store runs and the file of that store is gone, a restart is refused, telling that the file is gone, and the service goes on. This also holds when the service is making a copy, and when the person asks to go on without waiting (E550).
  <!-- ail sdd.from: UC36 -->

## Open questions

None open. The questions about this capability are in the parent, so the owner finds them in one place.
