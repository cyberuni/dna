---
metadata:
  ail: "1.0"
  ail.imports.dna-spec: https://github.com/cyberuni/dna/blob/main/spec.md
  ail.imports.store: ../README.md
  ail.imports.store-fit: https://github.com/cyberuni/dna/blob/main/.research/dna-store-fit/conclusion.md
  ail.imports.mcp: https://github.com/cyberuni/dna/blob/main/.research/mcp-protocol/conclusion.md
  ail.imports.axi: https://clibuilder.github.io/clibuilder/getting-started/axi/
  ail.imports.cli-issue: https://github.com/cyberuni/dna/issues/32
  ail.imports.ask: ../ask/README.md
  ail.imports.derive: ../derive/README.md
  ail.imports.capture: ../capture/README.md
  ail.imports.forget: ../forget/README.md
  ail.imports.decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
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
  - **UC17.12** (assumed) The file of the store was deleted while its service runs, and no other is at its place: refused, and the service goes on (E551).
    <!-- ail -->
  - **UC17.13** (assumed) The file was moved while its service ran, or has a second name: answered with everything that was confirmed (E557).
    <!-- ail sdd.decided-by: decisions#D157 -->
  - **UC17.14** (assumed) The location is the one that a store was moved away from while its service ran, and what DNA left there says so: refused (E558).
    <!-- ail sdd.decided-by: decisions#D157 -->
  - **UC17.15** (assumed) A service has the file open under another name, or a process that cannot be seen has it open, and does not let go of it in time: refused (E559).
    <!-- ail sdd.decided-by: decisions#D157 -->
  - **UC17.16** (assumed) Files beside the store were copied, moved, or replaced, or a program that is not DNA has the store open: answered all the same, unless something else refuses it (E562).
    <!-- ail sdd.decided-by: decisions#D158 -->
  - **UC17.17** (assumed) Such a program still has open what was there before, and a capture could be lost by that: refused until it ends (E563).
    <!-- ail sdd.decided-by: decisions#D158 -->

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
- **Inputs:** what to do, with what, a datum or a person being named by identity or by a text that the actor knows it by; the form to answer in, when it is not the default one; and, when it is not the own store of the person, the location.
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

### **UC20** (induced) — Let a program act under an author fixed for it (A11.1, A11.2, A1.1)
<!-- ail sdd.from: store#A11; sdd.decided-by: decisions#{D51, D52}; sdd.serves: store#{A11.1, A11.2, A1.1} -->

- **Trigger:** a person lets a program, such as one that runs an agent, use a store.
- **Entry node:** `M` when the program connects, and `T` for each call.
- **Entry points:** the endpoint for agents, over MCP.
- **Inputs:** at set-up, the location of the store, the author that the agent is, and the view in use, each when known; then the calls of the agent.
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
  - **UC20.7** (assumed) The author named at set-up leads to nobody, or to several: refused at the start, and no protocol is spoken (E857).
    <!-- ail sdd.from: UC20; sdd.decided-by: decisions#D123 -->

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
  - **UC21.3** (assumed) A request holds a part that the DNA on the machine does not know: the application is told so (E536).
    <!-- ail sdd.decided-by: decisions#D133 -->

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
  - **UC36.7** (assumed) The file of the store was deleted, or moved away, while its service runs, and no other is at its place: a restart is refused, and the service goes on (E550).
    <!-- ail -->
  - **UC36.8** (assumed) A start or a restart at a location that a store was moved away from, where E558 holds: refused (E561).
    <!-- ail sdd.decided-by: decisions#D157 -->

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
  P -->|E557: a service has the file open under another name of it, and lets go in time| p14[That service ends, and one for this name answers]
  P -->|E558: a store was moved away from the location, none is there, and what DNA left there says so, and nothing else refuses the request| p15[Refused, told so, and none is made]
  P -->|E559: a service has the file open under another name, or a process that cannot be seen has it open, and does not let go in time| p16[Refused, telling what is known of the process, and the file unchanged]
  P -->|E562: files beside the store were copied, moved, or replaced, or a program that is not DNA has it open, and nothing else refuses the request| p17[Answered with everything that was confirmed]
  P -->|E563: a program that is not DNA still has open what was there before, and a capture could be lost by that| p18[Refused, naming that program]
  P -->|E551: a service runs, the file of its store was deleted, no other is at its place, what tells how to reach that service is still there, and nothing else refuses the request| p13[Refused, told that the file is gone, and the service goes on]
  V([A service that runs])
  V -->|E508: nobody uses it| v1[It stops]
  V -->|E509: nobody uses it, and an erasure is pending| v2[It goes on]
  V -->|E549: it is making a copy| v3[It goes on]
  V -->|E560: its file was moved away on its drive, and it makes no copy| v4[It puts everything into the file, and stops]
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
  C -->|E556: a view is needed, and none is named| c8[The views, and how to name one]
  C -->|E855: a datum or a person it names leads to none, or to several, and it makes none of it| c9[Refused, naming it, and nothing changed]
  C -->|E856: what the store holds does not allow it, such as to add what is there already| c10[Refused, told what is there, and nothing changed]
  M([The program of an agent connects])
  M -->|E518: it speaks a version that DNA speaks| m1[Told how to use DNA, and which tools there are]
  M -->|E519: it does not| m2[Told a version that DNA speaks]
  M -->|E857: the author it names leads to nobody, or to several| m3[Refused at the start, and no protocol is spoken]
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
  S -->|E538: starts or restarts it, none runs, E558 does not hold, and nothing else refuses it| s2[One is started from the current program]
  S -->|E539: starts it, one runs, and nothing else refuses it| s3[Told so, and it goes on]
  S -->|E540: stops it, and one runs that makes no copy| s4[It ends, and none runs]
  S -->|E547: stops or restarts it, by the name it was started for, it is making a copy, and nothing refuses it| s11[Told so, and it goes on until the copy ended, and ends then]
  S -->|E548: stops or restarts it without waiting, by the name it was started for, it is making a copy, and nothing refuses it| s12[The copy ends unfinished, the person is told so, and the service ends]
  S -->|E541: stops it, and none runs| s5[Told so]
  S -->|E542: restarts it, one runs that makes no copy, and nothing refuses it| s6[It ends, and one of the current program runs]
  S -->|E543: starts or restarts it, and a cause other than those of E550 and E561 refuses it, such as that the current program cannot serve the store| s7[Refused, saying why, and one that runs goes on]
  S -->|E544: the service that is to end does not end in time| s8[Told so]
  S -->|E545: the new service does not start| s9[Told so, with the cause where it is known]
  S -->|E550: restarts it, one runs, and the file of its store was deleted or moved away, no other is at its place, and what tells how to reach that service is still there, whatever else holds| s13[Refused, told that the file is gone or that the store was moved, and the service goes on]
  S -->|E561: starts or restarts it, none runs, and E558 holds| s14[Refused, told that the store was moved, and none is made]
```

## Criteria

### UC17

- **R500** (induced) What R3 of the parent asks, that an answer takes into account every change confirmed before its question, also holds when the service was started, was stopped, or was replaced by another one in between (E500, E501, E502, E504).
  <!-- ail sdd.from: UC17, store#UC1; sdd.decided-by: decisions#D32 -->
- **R501** (assumed) When 32 processes send the first request to a store at the same moment, each of them is answered, and none is refused because another one is starting the service (E500, E502).
  <!-- ail sdd.from: UC17, store#K12; sdd.decided-by: decisions#D32 -->
- **R502** (assumed) A service goes on answering after the process that started it has ended (E501).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D32 -->
- **R503** (assumed) A service stops once 60 minutes have passed in which it got no request and nobody waited for a change, except as R504, R570, and R1101 say (E508).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D156 -->
- **R1101** (assumed) A service whose file was deleted, so that no name in any folder leads to it, stops once 5 minutes have passed in which it got no request and nobody waited for a change. One that was unused for as long already stops within 5 minutes after the file was deleted. What counts as a request is the same as for R503, and one that is refused because no file is there (R572) counts. R504 and R570 hold for it too. It makes no file at the old place, and leaves the log of the store there as it is. When that log holds something, copy#R1112 says what a request gets that is sent there after that. Otherwise the place counts as one where no store was. For a file that was moved on its drive, also when it only lost the name that the service was started for and has another, R1105 holds. Where the system does not tell how many names a file has, R503 holds (E508).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D156 -->
- **R504** (assumed) A service does not stop for lack of use while an erasure is pending (E509).
  <!-- ail sdd.from: UC17 -->
- **R505** (assumed) A request sent while the service is stopping, whether for lack of use, because the current program takes its place, because the file of its store was moved or is asked for under another name, because files beside its store were removed or replaced (R1119), or because a person or an update stops or restarts it, is answered as any other request is, and is not reported as not known (E503).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#{D105, D107} -->
- **R506** (assumed) A request, other than one that controls the service (UC36), whose program the service is too old for (K44), while the current program (K43) is not too old for it, and that no other statement of these specs refuses, is answered by a service of the current program, which takes the place of the older one (E504).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#{D107, D111} -->
- **R507** (assumed) A request, other than one that controls the service (UC36), sent with an older DNA than the one that runs the service does not stop or replace that service. That, and what R554 to R556 say, is about the service that was started for the name which the request uses. A request through another name of the file of the store, other than one that asks for the state of the service or stops it, ends the service of that other name once it makes no copy (R1107), whatever the versions are, and the service of the current program answers it, unless it is refused for a cause that these specs name (R1103, R1104). That copy is never cut short by this, also not by a restart without waiting, or when the service is too old (E501, E535, E557).
  <!-- ail sdd.from: UC17 -->
- **R508** (induced) A process whose edit, making of a view, erasure, drop, or copy (K35 of the parent) was cut short because DNA stopped is told that it is not known whether it was done (E505).
  <!-- ail sdd.from: UC17, store#UC1.2; sdd.decided-by: decisions#D33 -->
- **R509** (assumed) DNA does a request that can change a store at most once, also when its answer was lost. Only the actor sends it again (E505).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D33 -->
- **R510** (assumed) A request to a store at a location that holds a file which is no store is refused, naming the location, and that file is left as it was (E506).
  <!-- ail sdd.from: UC17 -->
- **R511** (assumed) A request to a store that the actor puts in a folder which does not exist is refused, naming the location, and no folder is made (E506).
  <!-- ail sdd.from: UC17 -->
- **R512** (induced) Requests that name one store by different paths to one name of its file, such as through a symbolic link or relative to a folder, are answered by the same service (E501).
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
- **R553** (assumed) A service whose place the current program takes, whose file was moved or is asked for under another name, that ends because of R1119, or that a person or an update stops or restarts, ends its waits for a change at once, each answered as a wait whose time is over, and answers every other request it had taken. A copy it is making ends as one that cannot be finished (copy#R711) when the current program takes its place, or when a person asked for the stop or the restart without waiting, unless the restart was asked for through another name of the file (R507). In every other case the service is made to end only once it makes no copy (R569, install#R862) (E503, E504, E540, E542, E548).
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
- **R572** (assumed) When the service of a store runs and the file of that store was deleted and no other is at its place, a request to that store, other than one that controls the service (UC36), is refused. The refusal tells that the file is gone, unless the request is refused for another cause that these specs name. No store is made in its place, and the service goes on until it is unused (R503, R1101), also when it is too old for the program. All this holds while the file that tells how to reach that service is still there. When that file was deleted too, the place counts as one where no store was, and a new, empty store can be made there, while the old service goes on until it is unused (Q125). But when the lock beside the store is left, no store is made, a request is refused as not reached, and a request to stop the service as not ended (E551).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D156 -->
- **R1103** (assumed) When the file of a store was moved or renamed on its drive, or a folder above it was, while a service had it open, a request to the store at its new place is answered with every change that was confirmed before the move and since. Nobody has to do anything else first. It makes no difference which of the files beside the store went along. This holds unless the request is refused for another cause that these specs name (E557).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D157 -->
- **R1104** (assumed) When one file has several names on its drive (hard links), a request through any of them is answered with every change that was confirmed through any of them, unless it is refused for another cause that these specs name (E557).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D157 -->
- **R1105** (assumed) A service whose file was moved away on its drive puts everything that was confirmed into the file, leaves at the old place, when its folder is still there, what says that the store was moved (R1106), and stops within 10 seconds, also when nobody sends a request. While it makes a copy, it goes on, and the 10 seconds begin when the copy ended. When another program that reads the store prevents that everything is put into the file, the service stops all the same and leaves the log where it is, and copy#R1108 holds (E560).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D157 -->
- **R1106** (assumed) When a store was moved away on its drive while its service ran, and what DNA left beside it to say so is still there, a request to the place where it was, other than one that asks for the state of the service or stops it, is refused and told that the store was moved, unless it is refused for another cause that these specs name. No store is made there. When nothing says so, as when the service was killed before it could leave that, the place counts as one where no store was, unless copy#R1112 holds. A start and a restart of the service are requests too, once no service runs there. While one still runs there (R1105), a start is answered as R560 says, a restart is refused as R571 says, and any other request that this statement is about is refused as if that service had ended. The refusal says what a person does to have a new store at that place, and once that is done, or a file is put there, it is refused for this no more. DNA 0.1.0 does not know this, and begins a new store there. A file that has another name on its drive still counts as moved away from a name that was removed. A store that was moved to another drive counts as deleted at the place where it was (R571, R572, R1101) (E539, E550, E558, E561).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D157 -->
- **R1107** (assumed) When a service of DNA has the file of a store open under another name of it, and so can hold captures that are not in the file yet, or a process that the system does not name has it open, which can be such a service, and it does not let go of it within 10 seconds after the request was sent, a request to the store, other than one that asks for the state of its service or stops it, is refused within 20 seconds after it was sent, naming the process by its number, or saying that it cannot be seen, and the refused request changes nothing in the file. Two examples are a service that makes a copy (R1105), and the service of DNA 0.1.0 when the files beside the old name are gone (E559).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D157 -->
- **R1118** (assumed) When the folder of a store was copied while its service ran, with every file in it, a request to the store in the copied folder is answered from that store, and a capture that is confirmed there is in it, unless copy#R1126 holds, as when the store changed during the copy. The store that it was copied from does not change by that (E562).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D158 -->
- **R1119** (assumed) When the file of a store is at its place, and the file beside it in which programs tell each other what its log holds was replaced while its service ran, or the one that tells how to reach that service was removed or replaced, that service ends by itself within 10 seconds, or, when it makes a copy, within 10 seconds after the copy ended. It changes neither the file that is there now nor the log beside it, unless they are its own. When only another file beside the store was removed or replaced, such as the log, the service goes on. Every change that was confirmed before or after that is answered later, or copy#R1126 or R1120 holds, except in the cases of copy#R1127 (E562, E563).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D158 -->
- **R1120** (assumed) A program that is not DNA, that the system names (R1107), and that has the file of a store open keeps no question from being answered, also when the store was moved since. There is one exception. When the store, its log, or a file that the programs share beside it was moved or replaced since that program opened the store, and that program knows less of the log than the log holds now, knows an older size of the store, knows another log, or has another store open and shares with whoever opens this one what it knows of that, so that a capture could be lost, each request, other than one that asks for the state of the service or stops it, is refused until that program ends. The refusal names the program and says to end it (E563). What that program does to captures is in copy#R1116 (E562).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D158 -->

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
- **R525** (assumed) Each content (K17) can be captured exactly from the command line. The text "12" and the number 12 can both be captured, and are told apart. The value of a `field=value`, and of `fact add`, `fact change`, and `fact correct`, is taken as a number, `true`, or `false` only when DNA would write it back exactly as typed. A text in double quotes that is a JSON string is taken as the text that JSON reads in it, so `"12"` is the text 12. One that begins with `@` is read as R1041 says. Any other is taken as typed. The name that `datum add` takes is always a text, exactly as typed (E514).
  <!-- ail sdd.from: UC19, store#K17; sdd.decided-by: decisions#{D147, D148} -->
- **R573** (assumed) The commands that programs run keep their forms. `door` and `speaks` write their answer as one line of JSON on standard output, `change list --follow` one line of JSON for each change, `mcp` the messages of its protocol, `serve` nothing, and `install-this` plain text. Their refusals are JSON on standard error, apart from that of `install-this`, which is a plain message there. None of them offers next steps. `change list --follow` takes `--format json`, which changes nothing, and refuses TOON and text as not understood. The others take no `--format`. When `change list --follow` follows from now, it first writes, on standard output, a line of JSON that holds only the point from which it follows, given as each change gives its own point (follow#R304) (E514, E515, E516).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D122, D141} -->
- **R574** (assumed) Commands are typed as a group and then what to do: `store show`, `check`, and `copy`; `view list`, `new`, and `change`; `datum add`, `show` (all about a datum), `search` (R1075), `remove` (R1170), and `erase` (R1174); `alias add`, `change`, `remove`, `show`, and `list`; `set show`, `add`, and `move`; `fact add`, `change`, `correct`, `remove`, and `show`; `thread list`, `read`, and `post`; `change list` (after a point) and `recent` (newest first); `service status`, `start`, `stop`, and `restart`. `inbox`, `open`, `update`, `do`, `docs`, `skill`, and `mcp` have no group, and `door`, `speaks`, `serve`, and `install-this` have none and are in no help. No other name is understood for any of them, such as `recent` or `add` alone, `datum state`, `datum members`, `derived`, or `fact drop` (E514, E516).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D122, D123, D126, D127, D146, D147, D148, D150} -->
- **R983** (assumed) At every entry point, a request, a field of a request, a tool for agents, a command, or an option that has the name it had in release 0.1.0, and has another now, is not understood, and the refusal tells the name it has now. A text that named a word of the starting vocabulary in 0.1.0 by a name it no longer has does not stand for that word. Where it stands for nothing else, the refusal tells the name the word has now. `DNA_INSTANCE` is refused so by `view new`, and by a command that takes `--view`, when neither `--view` nor `DNA_VIEW` is given. Nothing is recorded (E507, E514, E516).
  <!-- ail sdd.from: UC17, UC19; sdd.decided-by: decisions#D144 -->
- **R575** (assumed) Every command that R573 does not name takes `--format` with `toon`, `json`, or `text`. Without it, `open`, `update`, and the `service` commands answer as text, and every other as TOON. When the form asked for is not understood, TOON is used. What is printed is the same whether or not a terminal is attached, and no command asks a person a question. `do` sends the request as it was written, and shows the answer as the command that sends the same action does, or, for an action that no command sends, with every field. As JSON it keeps the word `at` (R1178). It does not add the limit of 30 items (E514, E516).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#D122 -->
- **R576** (assumed) As JSON, the answer to a command that was done is one JSON value with every field of what DNA answered, nothing cut, and nothing added but what this statement names, so it offers no next steps. The time of a recording has the word of R1178. For a command that takes a datum or a person by an alias or a name, it is what DNA answered to what the command does, not to the looking up. `datum show` answers as R1047 says, and `datum search` as R1078 does. `fact show` adds `facts` (R1027). In `state` it has no field in which nothing holds (ask#R201), unless the command names that field, and with `--history` it lists in `facts` what such a field held. `datum add` adds `datum`, `name`, and `facts` (R885), the commands of `fact` that record a value add `links`, and those and `datum add` add `could_link`, each only when it has a row (R1043, R1044). `fact add` and `fact remove` add `holds`, `fact remove` also `planned`, each with every item, and both a `note` that says more in words (R889, R1016). `fact add`, `change`, `correct`, and `remove` add the field that was used, as `field` or `used_fields` (R1002). A command that makes a view, an alias, or a datum with a name, or includes a datum, adds what this spec says that its answer tells beside what was recorded, such as which datums are new (R989, R993, R998, R999, R1004). `alias list` and `alias show` answer with one value of what they show. `fact show <fact>` answers as R1027 says. For `inbox`, `fact show --history`, and `set show --depth` it is one value that holds every item of the list, without the limit of 30, each with at least what TOON shows of it. This does not hold for help, for `docs` and `skill` (teach#{R913, R914, R923}), or for the commands of R573 (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D122, D123, D126, D148, D150} -->
- **R577** (assumed) A page and the instructions are printed as teach#{R914, R923} say. Otherwise, in TOON, a list is a table that states how many rows and which columns it has, and a single thing is `name: value` lines. Text shows the same items, fields, and values for a person, with the columns of a list aligned under a line that names them (E514).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D122, D126} -->
- **R578** (assumed) In TOON and text, without `--full`, an item of a list shows these. A view: identity, name, who it includes. A thread: identity, name, and who wrote its newest message, and when. A member: identity, who captured it, and what its fields `name` and `text` hold, or the fields that `--field` names. A field that is called like something else the item shows, such as its identity or its author, is shown apart from it, as `field:` and its name. A datum that connects another: identity, roles, what it says. A datum found by an alias: identity, name. A datum that the request `words` gives through `do`: identity, the thing that it is a fact about, with the thing's name, the field, its text, who captured it, and when; a datum that is no fact shows no thing and no field. What `datum show` shows is in R1046, and what `datum search` shows, also with `--full`, in R1076. A kept answer that the requests `fresh` and `derived` give through `do`: identity, whether it stands, what it says, why. A change: its kind, point, author, how many datums, what they say. Of several datums that the request `get` gives through `do`: identity, what it says, connections; one datum alone is shown with all of these as lines. A check of the store: whether it is whole, how many datums, and the problems. What a datum says is its content, or, when it has none, what its field `text` holds. A field is read in a view. When there is no view in use (R883), a datum says its content only, wherever what it says is shown, so a message says nothing, and everything else of it is still shown. Each mark that DNA gives to say that something is not to be taken as whole or as it looks is shown whenever it is there, with or without `--full`: that facts disagree, except as R1018 says, that a fact is in doubt or unplaced, that a reading rule could not be used, that history was dropped, that a datum was corrected, erased, or dropped, and that an erasure is pending. With `--full`, an item shows every field that the JSON answer holds, but for the mark that R1018 leaves out (E514).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D122, D123, D127, D148} -->
- **R579** (assumed) In TOON and text, the answer to a command that changes the store shows the identities of what it made, changed, or removed and the point of the change where DNA gives one, each list of identities with its count. `datum add` names the datum and each fact, and `fact add` names each fact and each field that it made. The identities of the other parts, such as of an alias, are only in JSON, as `ids`. What the answer of an erasure shows is in R1175 (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D122 -->
- **R580** (assumed) In TOON and text, each list says how many items it shows, and need not say how many there are in all, but `datum search` does (R1077). When there are more, it says so, and gives a command that shows more where there is one. A list with no items says so in words that name what is listed and where, such as that the view has 0 threads, and is not only an empty table (E554, E555).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D122, D150} -->
- **R581** (assumed) In TOON and text, `thread list`, `thread read`, `set show`, `change list`, `change recent`, `fact show`, `datum show`, `datum` alone, and `inbox` show at most 30 items of a list when the command names none of `--most`, `--part`, and `--full`. When there are more, the command that is offered shows the items that follow, none left out and none repeated; or, for `thread list`, which cannot go on from a place, shows more of them with a larger `--most`; or, for `fact show`, `datum show`, `inbox`, and `set show --depth`, shows all of them with `--full`, for `datum show` as far as R1047 says. How much `datum search` shows is in R1077. `change list` takes `--most` as `change recent` does (E555).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D122, D123, D127, D148, D150} -->
- **R582** (assumed) In TOON and text, a content or value longer than 500 characters is shown as its first 500, followed by how many characters it has and that `--full` shows all of them. With `--full` no text is cut and the limit of 30 items does not hold; a limit that DNA itself puts on an answer still holds and is still said. JSON has neither cut (E555).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#D122 -->
- **R583** (assumed) Each next step that a command offers is a command that is understood and not refused when run next on the unchanged store, once each placeholder in it, such as one for the author or a text, is replaced by a value of the kind it names. It names the store and the view that the command named, except that a next step of `docs` names neither, and is not offered for a thing that cannot take it. It uses the names of R574, and names a datum or a person that the command named by an alias or a name in that same way while that still leads to it after what the command did, and else by its identity. A step that asks about the same thing asks about it in the scope of the fact that the command was about, and a step from a command that asks keeps the options that say in which scopes and whose datums are read, such as `--scope`, `--only`, and `--include-all`. A command that names a view because it is the only one of the store (R1048) offers steps that name it. A text that begins with a hyphen is written in it so that it is not read as a flag. A step that is made from a command that records keeps every option that was typed and that changes what is recorded, such as `--since` and `--because`, and a step that cannot keep one is not offered. Apart from the commands of R573, a command that is not understood names the part that was not, and offers the help of the nearest command or group that was, and a refusal for a view that is not named, or that the store does not hold, offers `view list` (E515, E516, E555).
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D122, D123, D126, D148} -->
- **R587** (assumed) A command that R573 does not name, and that fails, gives the message, the cause where there is one, and whatever else the refusal holds. Asked for as JSON, they are one JSON object on one line, the last on standard error, and nothing of them is on standard output. In TOON and text they are on standard output (E515, E516).
  <!-- ail sdd.from: UC19, cli-issue; sdd.decided-by: decisions#D122 -->
- **R880** (assumed) Where a command of the command line, other than `do` and those of R573, takes a datum, it takes its identity, a word of the starting vocabulary, an alias (K5) attached to it (K34), or its name. A text is read as the first of these that it is: one in the form of an identity as an identity, else a word as that word, else an alias, else a name. A text that none of these is exactly is read again without regard to case (R1002). A name is that of each datum that a question by name returns (ask#R991), whether or not the view in use includes it, and of each one that the view includes, has no fact that holds now in the field `name`, and has exactly that text as its content. One datum that is found in both ways is one, and datums that are merged are one: the one that they were merged into (ask#R991). A text that is the name of several is refused (R988). An alias and a name are read in the view in use, for the present, whatever else the command asks about. Where a command takes a field, the text is read as the first of these that it is: an identity, a word, the alias `field:<text>`, or else an alias of a field. It is never read as a name. A field is a word, a datum with an alias that begins with `field:`, or a datum that some datum names as a field or reads by a rule, in any scope and by whoever recorded it. An alias that leads only to datums that are no field names no field, and the refusal of a command that reads says so. A view, a value, a text, a point, and a date are not datums in this sense. A text that is the name a word has had only since a release after 0.1.0, and is also such an alias of another datum, is refused as one that leads to several (R988) (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D123, D146, D148} -->
- **R881** (assumed) Except where R882, R888, R895, or R897 gives the text another meaning, a command in which a text that stands for a datum leads to no datum, or to several, is refused, naming the text, and for several as R988 says. Nothing that changes the store is sent. A command, other than `view new`, that has an alias or a name to read and no view in use is refused as for any view that is not named (R583) (E855, E515).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
- **R882** (assumed) Apart from what R897 lets `view new --by` take, `--by`, `--awaits`, `--only`, and so the person of `inbox`, take an identity, or an alias or a name of one that the view in use includes, a name being had as R880 has it, and letter case being read as R1002 says. An identity is taken as it is typed, also when the view does not include it, as in 0.1.0: it names one datum on purpose, and so `inbox` can be read and a message can await one before the view includes them. An alias of one that the view does not include is refused as `not-included`, with its identity, and `view change` that includes it is offered, so that nothing is recorded that would not count. When one that the view includes has that text as its name, the refusal also says so, with the identity of that one, and first offers `alias remove` of the alias by that identity, and then `view change` by it. When a text is no alias, and no one that is included has the name but a datum that is not included does, the command is refused (R992). An alias or a name that is exactly the text, of a datum that the view does not include, is not passed over for one that differs by case (R1002). A word of the starting vocabulary is refused as store#R27 says. When a text leads to no one datum, the command is refused, naming the text; nothing that changes the store is sent, and no person is made. `--include-all` counts everyone. Both options together are refused. This does not hold for `do` or `mcp` (which reads its author by R907) (E514, E855).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D123, D146, D148} -->
- **R883** (assumed) Every command that reads an alias or a name takes `--view`, and without it uses the value of `DNA_VIEW`, or, for the commands of R1048, the only view of the store, as the view in use. When a name is given and no view is in use, the command is refused as for any view that is not named (R583). This does not hold for `view new` (R897) (E514, E515).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
- **R884** (assumed) Every command of the command line that takes `--by` uses the value of `DNA_BY` when the command names no `--by`, and `--by` when it names one. `do` still sends what was written. `mcp` needs none (R548). A command that needs an author, or `inbox`, which needs a person, and has neither is not understood, and sends nothing (E514, E516).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
- **R885** (assumed) `datum add <name> [<field>=<value>...]` captures, as said by the author, in one capture and so all or none, one datum, its name as a fact in the field `name`, a fact for each `field=value`, and each `--alias`. It takes `--derived-from` as R1080 says. The facts are as `fact add` makes them (R887, R888, R1010, R1011, R1031), without a start. A longer text is a fact in the field `text`. Without a name it is not understood. An empty name, or one of only spaces, is refused as `not-named`. A word after the name that is no `field=value` is not understood, and the command with the words joined is offered. The answer tells the identity of the datum, its name, its aliases, and each fact with its field, its value or what it links to, and its identity, and offers `datum show`. A `field=value` and an alias need a view in use, and a name alone does not (E514, E516).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D123, D148, D150} -->
- **R886** (assumed) `datum add` with a `--alias` that already leads to a datum, or differs only by case from one that does (R1004), is refused, naming the alias and what it leads to by identity and name, offering `datum show` of it and `alias remove` of the alias, and none of the capture is kept. This also holds when the alias was attached after the command was typed, so of two such commands at once with one alias and one view in use, by authors whom it includes, at most one is kept. An alias needs a view in use. `datum add` and `set add` refuse with `--alias` what `alias add` refuses (R986). (E856, E515).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D123, D146, D148} -->
- **R887** (assumed) `fact add <thing> <field>=<value>...` captures, as said by the author, in one capture and so all or none, a fact for each `field=value`, which gives the thing that value in that field, in no scope, with `--since` as its start, a date or a point on a timeline, each `--because` datum as its cause, and each `--derived-from` datum as what it was worked out from (R1080). Each value is read as R525 and R1041 say. Each fact is one value beside the others, so it ends none that is there (ask#R1019). It needs a view in use (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D123, D147, D150} -->
- **R888** (assumed) When the field that `fact add` names is a text that leads to no field (R880, R1002), and has not the form of an identity, the same capture makes a field, with the alias `field:<text>`, and the fact is in it. When the field is found only without regard to case, the fact is in it, and the answer names the field that was used. With several `field=value`, it names each field that was used. When the text is an alias of a datum that is no field, the answer says that a new field was made and that the text is also an alias of that datum, with its identity and name. A later command that names the field by that text uses that field, as long as R880 reads the text so. This, and that two commands at once never make two fields for one text, holds for commands with one view in use by authors whom it includes. When the text is a name that a word had in 0.1.0 and has no longer, and a fact of the store is in the field of that word, no field is made: the command is refused, telling the name the word has now (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D123, D146} -->
- **R889** (assumed) `fact add` is not refused for what a field holds: it always adds. Two facts with one value, also by one author, are two datums, because each was said on its own and has its own time. When a field that the command named then holds more than one value, and the view in use does not read it as a total, the answer lists under `holds` each value that holds in it, with its field, its value or what it links to, who said it, and its identity. TOON and text list the first 30 of them, and `holds_count` says how many there are when there are more (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D123, D147, D148} -->
- **R890** (assumed) `fact change <thing> <field>=<value>...` edits, for each `field=value`, the one fact that holds now, in no scope, for the thing in that field, as something that happened. `fact correct` does the same as something that was recorded wrongly (capture#{R122, R123, R124}). Both take `--since`, as `fact add` does, and `--derived-from` (R1080). A `--since` that is neither a date nor a point is refused by all three commands, and the refusal shows the form of a date. All are edited together or none is (capture#R1022). The command is refused when a field holds no fact, and offers `fact add` with each `field=value` that has none. It is refused when a field holds several, shows each with its identity, value, and author, and offers the command with each identity (R1012). It is refused when the one fact is about another thing or field too, when two pairs name one fact, and as R1010 and R1011 say. The answer shows what each edited fact was, with its author, and, where a fact that starts later is named (R1012) and moved up, also each value that held and that the new fact has ended (capture#R1036). A value that the new fact ends only later, since it has not started, still holds and is not shown among them (E514, E856).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D123, D147, D148, D150, D154} -->
- **R891** (assumed) `fact show <thing> [<field>] --history` lists each fact of that field about the thing, or of every field, in no scope or in the scopes that `--scope` names, that holds now, or that held or was recorded and no longer does. A fact that starts later is listed too. In a field, the next one listed is always the one recorded last among those that no fact still to be listed followed, replaced, or ended; when there is none such, it is the one recorded last. The work to put them in this order grows no faster than their number, but for a logarithm. A removal (R1016) is no fact, and is not listed. When DNA says that history was dropped, the answer says so. It needs a view in use, and records nothing (E514, E554).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D123, D147} -->
- **R892** (assumed) `inbox` lists the messages that wait (K36), in no scope, for the person that `--by` or `DNA_BY` names, counting that person beside those the view in use includes. The one whose wait was recorded first comes first, and a message is shown once. Each shows its identity, the threads it is in, who wrote it, its text, and when. When none waits, it says in words that 0 messages wait, and names the person. It records nothing. It needs a view in use (E514, E554).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
- **R894** (assumed) `thread read <thread>` lists the members of the thread in order, each as `set show` shows a member, and takes `--after`, `--part`, and `--most` with the meanings they have there (E514, E554).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
- **R895** (assumed) `view change <view> --include <name or person> --by <person>` includes one more datum in the view that its argument names, by name or identity, for each `--include`, all in one capture or none. Who is given twice is included once. At least one `--include` is needed, and `DNA_VIEW` does not stand in for the argument. An identity or an alias includes that datum, and so does the name of one datum (R880). A name of several is refused (R988), and a text that stands for one that the view includes is refused as R896 says. Any other text that store#R25 allows as a name is the name of a new person, who is made with that text in the field `name`, in the same capture that includes them. A text that store#R25 does not allow as a name, such as an empty one, is refused, and a word of the starting vocabulary as store#R27 says (E514, E515).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
- **R896** (assumed) `view change` with `--include` is refused, and nothing of the whole command is made, when the view does not include its author, or when it includes who one of them names already, by identity, by alias, or by name, or when one of them is a new name that a datum given beside it has already. Two such commands at once can both be kept (E856).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
- **R897** (assumed) `view new` takes for `--by` and `--include` an identity, an alias, a name, or else the name of a new person (store#R25). An alias and a name are read there in the view that `DNA_VIEW` names, and are not read when it names none. `--by` says who is acting, so it takes first the one that any other command would take (R882). It reads its text in this order, and takes what the first step that finds anything finds: (1) the text exactly, as R882 reads it: an identity, an alias, or the name of a datum that the view includes; (2) exactly as the name of a datum that the view does not include; (3) without regard to letter case (R1002), an alias, then the name of a datum that the view includes, then the name of any other datum. When no step finds anything, the text names a new person. An alias is taken also when the view does not include its datum. `--include` reads an identity, an alias, or a name (R880). There a name stands for each datum that has it, whether or not the view includes it, and an exact match comes before one by case. An `--include` that is exactly the text of `--by` means the one that `--by` takes. For either option, a text that leads to several datums at one step is refused as R988 says . The answer in TOON and as text shows the one taken for `--by`, and each that the new view includes, by identity, and by the name that the view in use gives, or else the new view. As JSON it gives identities only (E514, E855).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D123, D146} -->
- **R899** (assumed) `set show <set>` lists the members of the set, in order, and takes `--field`, `--without`, `--after`, `--part`, and `--most`, which choose the fields shown, the members left out (ask#R294), and the part of the list, as a question for members does. It records nothing, and needs a view in use (E514, E554).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
- **R900** (assumed) `set show --without-field <field>` leaves out each member that a condition on a fact in that field leaves out (ask#R294), whatever the value of the fact, so a field `done` with the value false hides it too. The help of `set show` says so (E514, E553).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
- **R901** (assumed) `set show <set> --depth <N>` also lists the members of each member, down to depth N, the members of the set itself being at depth 1, in the order of an outline: each member is followed at once by its own members, in their order. Each row has its depth and the set it is in. Each set is gone into once, at the least depth at which it is met, and at the first of its rows at that depth. Any other row of it, and any row of the set asked for, is shown and not gone into. So each datum that is not left out, and that some way of at most N steps reaches through no member that is left out, has a row. A member that is left out is not gone into. An N of 0, and `--depth` with `--after`, `--part`, or `--most`, are not understood (E514, E516).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
- **R902** (assumed) `set add <set> <datum>` captures, as said by the author, a membership that lists the datum after the members that the set has, in no scope. With no datum, and `--name` or `--alias`, the same capture makes the datum, as `datum add` does (R885, R886). With a datum and either of the two, or with none of the three, it is not understood, and sends nothing. It needs a view in use (E514, E516).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
- **R903** (assumed) `set add` with a datum that is a member of the set already, in no scope, is refused, and nothing is kept. This also holds for a membership captured after the command was typed, so of two such commands at once with one view in use, by authors whom it includes, at most one is kept (E856).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
- **R904** (assumed) `set move <datum> --from <set> --to <set>` captures, as said by the author, the withdrawal of each membership that makes the datum a member of the first set in no scope, and a membership that lists it after the members of the second, in one capture, so that all are kept or none. What else such a membership listed, or listed it in, is listed there again by the same capture, with the position, start, and end that the membership states, so as said by the author, and after any other member with the same position or, like it, with none (ask#R247). When the view in use includes the author, the datum is then, in no scope, a member of the second and no member of the first. It needs a view in use (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
- **R905** (assumed) `set move` is refused, and nothing is kept, when the datum is no member of the first set in no scope, or is a member of the second there already. This also holds when another command changed that after it was typed, so of two moves of one datum out of one set at once, with one view in use, by authors whom it includes, at most one is kept (E856).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D123 -->
- **R906** (assumed) `fact remove <thing> <field>` ends, as said by the author, the one fact that holds now, in no scope, for the thing in that field, with nothing in its place, and `fact remove <fact>` ends the fact that it names (R1016). The fact stays in the history, and only `datum erase` deletes it. When none holds it is refused. When the one that holds is about another thing or field too, it is refused, and the refusal names them and offers `fact remove <fact>`. When several hold it is refused, shows each with its identity, value, and author, and offers `fact remove` with each identity. A word with `=` in the place of the field is refused, unless a field has that text, and the command with the field alone is offered. Nothing is kept when it is refused. A removal of a fact that somebody else corrected or removed while the command ran is refused, and so is one of a fact that somebody else changed meanwhile, where the view reads the field as "current", so that the change ended it. A change that was there before the command began, and after which the fact still holds in the view in use, refuses nothing. A change or a correction of a fact that was removed meanwhile is refused too (capture#R1034), so of the two at once one is kept. Both forms need a view in use (E514, E856).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D123, D147} -->
- **R1010** (assumed) `fact add`, `change`, and `correct` part a `field=value` at its first `=`, so a value can hold `=`, and can be empty where DNA takes an empty content. A command in which a word that has to be a `field=value` has no `=` is not understood. It offers the command with `=` between what was typed as field and value, such as `likes=tea` for `likes tea`. A command with nothing that the facts are about, such as `fact add "Buy milk"` or `fact add job=nurse`, is either not understood or refused, and offers `datum add` with that text as the name, unless the command holds what `datum add` cannot take. `=` needs no quotes and a space does, and the help of each of these commands says so.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D147, D148} -->
- **R1011** (assumed) A field whose text holds `=` cannot be written as `field=value`. When a word such as `a=b=c` can be read as the field `a=b`, because there is a field of that text, the command is refused, and nothing is recorded in the field `a`. A field whose text holds a space is written with quotes around the whole word, as in `"ssh port=22"`.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D147 -->
- **R1012** (assumed) `fact change <fact> <value>` and `fact correct <fact> <value>` edit the fact that the first word names, by identity or alias, and take the one word after it as its new value. A value that holds `=` is written with `=` before it, as `'=a=b'`, which is offered and documented quoted, because a shell such as zsh reads a bare word that starts with `=` otherwise. When the first word names a fact and the one word after it has `=` and no `=` before it, the command is refused as having two readings, and offers both. A first word that names no fact is refused, and the form with a field is offered. Both forms need a view in use.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D147 -->
- **R1013** (assumed) A fact that is named to `fact change`, `correct`, or `remove` and does not hold now in the view in use is refused, because it was changed, corrected, removed, or ended, or because the view does not count its author. The refusal shows what holds in its field, and offers the same command for each of those, or `fact show ... --history` when nothing holds. A fact that was corrected, replaced, or withdrawn is refused so also when it was to start later, and what was recorded in its place is shown. Another fact that starts later, or has no place on the timeline, is not refused as `not-holding` (R1023).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D147 -->
- **R1014** (assumed) `fact remove` with one word that names a datum that is no fact is refused, and offers the form with a field.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D147 -->
- **R1015** (assumed) A command of 0.1.0 is not understood, and tells the command of today, made from what was typed where that can be done: `fact edit ... --meaning happened` is `fact change`, `--meaning recorded-wrongly` is `fact correct`, `fact withdraw` is `fact remove`, `--fact <fact>` is the fact as the first word, and `fact add <thing> <field> <value>` is `fact add <thing> <field>=<value>`. The option `--starts` of `fact add`, `change`, and `correct` is `--since`. A `fact edit` that says no meaning offers both `change` and `correct`.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D147 -->
- **R1016** (assumed) `fact remove` captures, as said by the author, one removal (ask#R1032) of the fact, which starts at its own recording and holds no value. After it, the fact that was removed holds in no view that includes the author, whatever rule it reads the field by. What that fact replaced stays corrected, and what it had ended does not hold again where the field is read as "current". Where the field is read as "every" or as a sum, an earlier value that was changed is still given (ask#{R217, R218}). What stands beside it in the field stays, and the answer tells it under `holds`, with who said it. A fact of the field that starts later and still stands is not removed with it. The answer tells each under `planned`, with its value, its start, and who said it, and offers `fact remove` with its identity. TOON and text list the first 30 of what stays and of what is planned, and `holds_count` and `planned_count` say how many there are when there are more. A question about an earlier time, or as recorded before it, answers as before. A fact that starts later is removed the same way when it is named: it never holds, and what would have given way to it goes on. Erasing the fact leaves its value in no removal. The help says that a change that was a mistake is taken back with `fact correct`, and one that the world undid with `fact change`, to the earlier value.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D147 -->
- **R1017** (assumed) No command drops replaced facts, because no command can set the schema that a drop needs. `fact drop-replaced` of 0.1.0 is not understood. It says that a program asks with the request `drop`, and offers no command, because it would be refused (R583). The request is as before.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D147 -->
- **R1018** (assumed) In TOON and text, the state of a field, a list, and `inbox` call several facts a disagreement only when a schema of the view in use sets a rule for the field (ask#R1020), because without one DNA cannot know whether they are one value or several. They are shown each with who said it. Where one item shows what several facts say, such as the text of a message in a list, in `inbox`, or in `datum show`, and they are not all by the one who is shown with the item, each value is followed by the name of who said it. As JSON the answer is what DNA answered, with both `disagree` and `rule_set`.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D147 -->
- **R1023** (assumed) `fact remove` is refused, as `no-end`, when a removal at the time of the command would say nothing of the fact: it has no place on the timeline, or it is in a scope that counts time on a timeline of its own.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D147 -->
- **R1024** (assumed) `fact show <thing> <field>` shows the facts that hold in that field, and `fact show <thing>` those of every field. Without `--at` and `--recorded-by`, a fact that starts later is shown too, as `not-yet` in a column `became`, which is left out when all that is shown holds. It shows only facts: no alias and no connection that is not a fact. In TOON and text it is one table `facts`, with the columns `value`, `links_to` (R1044), `since`, `by`, and `fact`, and `field` before them when no field is named. `marks`, `scope`, and `stale` (R1081) are added when a row has one. A column in which every row is empty is left out, and a start that is not known is left empty. It offers the same command with `--history`. It takes the options of `datum show`, such as `--at`, `--recorded-by`, `--scope`, and `--only`. It needs a view in use, and records nothing.
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D147, D148, D150} -->
- **R1025** (assumed) When no fact holds in what was asked, `fact show` says that 0 facts hold, naming the field and the thing, unless DNA left fields that it did not look at (R1047). When facts are shown that start later, it says so under `holding`, apart from the rows. With `--history` it says so under `holding`, apart from the rows of what held, for each field in which nothing holds.
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#D147 -->
- **R1026** (assumed) With `--history`, the columns are `value`, `links_to`, `since`, `until`, `became`, `into`, `by`, `removed_by`, and `fact`, and `field`, `marks`, `scope`, and `stale` as in R1024. A column in which every row is empty is left out. `became` is one word: `holds`; `changed`, when it held until another fact took its place; `never-held`, when the fact that took its place starts no later than it does; `corrected`, when it was recorded wrongly, so it never held; `removed`; `ended`, when it reached the end that it was recorded with; `not-yet`, when it starts later; or `gone`, when it holds no longer and DNA gives no reason. `into` names by identity the fact that took its place. `removed_by` names who removed it. A time that is not known is left empty, and a value that never held, such as a plan that was cancelled, has no `until`. No value is put into a sentence.
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D147, D148, D150} -->
- **R1027** (assumed) As JSON, `fact show` without `--history` is the answer of DNA to the question, with `facts` added. With `--history`, and for one fact, it is `thing`, `field`, `facts`, `history_dropped`, `also_holds_in` (R1057), and `names`. Each of `facts` has `value`, `links_to`, `since`, `until`, `became`, `into` as a list, `by`, `removed_by`, `fact`, `marks`, and what R1081 adds, with the names of the columns, and `field` when no field was asked, and `scope` when it has one.
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D147, D148, D150} -->
- **R1028** (assumed) `fact show <fact>` shows that one fact, by its identity or its alias. When it holds, the columns are `value`, `links_to`, `since`, `by`, and `fact`, with `stale` as in R1024. When it does not, `became` and what goes with it are shown, and the command offers `fact show` of the fact that took its place. `became` can also be `not-counted`, when the view does not count its author, or `unplaced`, when it has no place on its timeline. With `--history`, the facts that it replaced or followed are shown too. When facts are said about the fact, the answer gives how many as `facts_about_it`, and offers `datum show` of it. With a field, `fact show <fact> <field>` shows those facts.
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D147, D148, D150} -->
- **R1029** (assumed) `fact show <thing> --history` lists the fields one after another, the field that had a fact first first, each as R891 orders it.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D147 -->
- **R1030** (assumed) `fact history <thing> <field>` is not understood, and offers `fact show <thing> <field> --history`. `datum show --field` is not understood, and offers `fact show <thing> <field>` with the other options that were typed. `--at` and `--recorded-by` are not understood with `--history` or for one fact, and the command without them is offered.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D147 -->
- **R1031** (assumed) `fact add`, `change`, and `correct` refuse, as `not-named`, a field that starts or ends with a space and is no field yet, and offer the command without the space.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D147 -->
- **R1041** (assumed) Where `datum add`, `fact add`, `fact change`, or `fact correct` takes a value, one that begins with `@` links: the fact connects, in the role `value`, the datum that the text after the `@` stands for, by its identity, its alias, or its name, as R880 and R1002 read it, and the fact has no content. An identity that the store does not hold stands for none. `@@` at the start is the text that begins with one `@`, always a text, so `@@ada` is the text "@ada". A JSON string is a text too, so `"@ada"` in its quotes is the text "@ada". An `@` elsewhere in a value is a character like any other. After the `=` that escapes the value of one fact (R1012), the value is read the same way. A command without `@` never links.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D148 -->
- **R1042** (assumed) A command is refused, and nothing of it is kept, when the text after an `@` stands for no datum or for several, when nothing follows the `@`, or when the field is `name` or `text`, which hold words. The refusal tells which value it was, and why, and how the text is written, with `@@`. It offers the same command with each such value written as a text, when that command can be done. Before that, when that command can be done and the author can act, it offers `datum add` of each such text that stands for no datum, is not in the field `name` or `text`, and does not have the form of an identity, for up to 5. The command links once the datum is there. When several datums fit the only value that cannot link, it lists them, and offers the command with each of them, for up to 5.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D148 -->
- **R1043** (assumed) The answer of a command that made a link tells, in a table `links`, the `field`, the datum that it `links_to` with its name, and the `fact`. `datum add` tells it in its table of facts instead. When a value that was typed as a plain word would link to one datum or to several with an `@` before it, as R1041 reads it, the word is kept, and the answer tells so in a table `could_link`, with the `field`, the `value`, the `datum`, and the `fact`, and offers `fact correct` of that fact with `@` and the word, or with the identity when several fit. It tells nothing of a value in the field `name` or `text`, of a number or a truth, of one written with `@@` or in quotes, of a word of the starting vocabulary, or of a text of more than 200 characters or with a line break.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D148 -->
- **R1044** (assumed) Wherever a command shows the value of a fact in a row, a value that is a word, a number, or a truth is in the column `value`, and a datum that the fact links to is in the column `links_to`, with its name and its identity, and the other of the two is empty. `links_to` is left out when no row has a link, and `value` when every row has one. As JSON both are always there, `links_to` is the identity, and what is empty is `null`. A program can make a fact with both a value and a link, which shows both, and a fact with several links, which shows each in `links_to`, in JSON as a list. This holds for `facts`, `holds`, `was`, `planned`, and `removed`. Where one cell holds what several facts say, a link is shown as the name and the identity of the datum.
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#D148 -->
- **R1045** (assumed) When another datum has the name that `datum add` gives, the new one is made all the same, and the answer lists the others as `name_is_also_of`, with their identities, 30 at most in TOON and text, with `name_is_also_of_count` when there are more. What the name leads to as an alias is told as R999 says, and a name that differs only by case as R1004 says. When the name is a word of the starting vocabulary or has the form of an identity, a `note` says that the text does not lead to this datum, and that its identity does. When it holds an `=`, a `note` says that it was taken as the name. When an alias that is given is the name of others, also one that differs only by case, they are listed as `also_name_of`, as R998 says for `alias add`. With no view in use a `note` says that DNA did not look for others of the name.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D148 -->
- **R1046** (assumed) `datum show <datum>` shows all about one datum, a thing, a note, or a single fact, in TOON and text as lines and then as tables of one kind each. The lines are `datum`, `name`, `aliases`, `content`, `stale` (R1081), `by`, `recorded_at` (R1178), and `marks`, and for a fact `about`, `field`, `value` or `links_to`, `since`, and what became of it, in the words of R1026. What a datum came from, and why it was recorded, have a line each, `from` and `why`, when there is one. A datum that was merged names as `merged_into` the one at the end of its merges, by the merge recorded first where it was merged into several, or, when it was merged into no other (ask#R1039), the others as `merged_from`, and `name`, `aliases`, and every table but `connects` then tell what is said of all of them (ask#R1054). The other lines, with what became of it, and `connects`, are of the datum that was named. Of a note, `became` is the first of these that fits: `corrected` when it was replaced, `removed` when it was withdrawn or removed, and `changed` when one that follows it has started (ask#R1060), also when that one was followed itself, or removed after it started, and whether or not the scope of the note was named. With `corrected`, `into` names each that replaced it, and with `changed`, each that follows it. The tables are `facts`, the facts about it as `fact show` shows them; `linked_by`, each fact whose value links to it, with the thing it is `from`, `field`, `by`, and `fact`; `member_of`, each `set` that it is in, with `by`, who put it there, and `membership`; `connects`, what it connects itself and no line tells already, with `role` and `links_to`; and `connected_by`, each other datum that connects it, with `role`, `datum`, `about`, `field`, `says`, and `by`, such as a note about it, a fact that names it as its field or its start, or what was recorded because of it. A row of a scope has `scope` too. In TOON and text a column with nothing in it is left out. Another fact that replaces a fact, follows it, or was added beside it is in `connected_by` too, also when `into` names it. When a fact connects several in the role `subject` or `field`, the line names the first, and `connects` has the others. In `connects`, a fact that was added beside the others of its field does not name that field again. What is `held` (ask#R1040) is in no table where it connects the datum in one of the roles `alias`, `by`, `by rule`, `copied`, `dropped`, `duplicate`, `edits as`, `ends at`, `erased`, `field`, `from`, `includes`, `may drop`, `may erase`, `of`, `reads`, `recorded`, `removes`, `starts at`, `timeline`, `type`, `typed`, `view`, or `withdraws`. What was derived from the datum is told as R1082 says. For a note, `content` comes before every other line but `datum`, and before `facts`. A line or a table with nothing in it is left out, but `facts` and `linked_by`, which say so in words, and but the count of a table when DNA did not look at all (R1047), and the number of members of a set is told as `members`, in JSON as `members_count`, with `set show` offered.
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#{D148, D150} -->
- **R1047** (assumed) Of `facts` in `datum show` the first 30 in the order of `fact show` are shown. When more are there, DNA counts them field by field, and looks at no further field once it has counted 1,000 (ask#R1112). When fields are left, `facts_count` says "at least" and the number that it counted. `fact show` looks at the fields in the same way, and does not say how many there are when it shows only 30 (R581). With `--full`, with `--history`, and as JSON, both read every fact. Of `merged_from` the 30 that were recorded first are named, the one recorded first first, with `merged_from_count` and `--full` offered when there are more. With `--full` and as JSON all of them are named. Of `connects` the first 30 are shown, role by role, as they were captured. Of each other table the 30 recorded last are shown, the one recorded last first. For each table, `<table>_count` tells how many there are in all when there are more, with `--full` offered. For every table but `facts`, DNA looks at no more than 100,000 that connect the datum in one role, and as many for each that it was merged with. When there are more, `<table>_count` is always there, and says "at least" and the number that it found, which is never less than the rows that are shown, and can be 0. The number of `members` follows the same rule. JSON then has that number as the count, and `<table>_counted_all` as false, which is absent otherwise. As JSON the answer is one value with the same names, in which each table is a list, each count is there, and each row names datums by identity, with `names` for them. JSON has at most 100 rows of each table but `facts`, and so has `--full`. The requests `connecting`, `state`, and, for `connects`, `get` give the rest. `--history` shows in `facts` also what no longer holds, as `fact show --history` does, and is not understood with `--at` or `--recorded-by` as there (R1030). For a single fact, `--at` and `--recorded-by` are taken, and hold for the tables. What became of the datum is then left out, and `since` and `scope` stay. The other options of `fact show` hold for all of the tables.
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#D148 -->
- **R1048** (assumed) `datum add`, `datum show`, `datum search`, and `datum` alone use the only view of a store when none is named. When a store has several views, or none, and none is named, `datum search` is refused as for any view that is not named (R583), and `datum show` of an identity shows the datum as it was captured, says so in a `note`, and offers the command with each view, for up to 5. It then has only `datum`, `content`, `by`, `recorded_at`, `marks`, `connects` with its count as in R1047, and the `note`, and as JSON `names`. A word of the starting vocabulary is taken as an identity is. An alias or a name is refused then, as for any view that is not named (R583, R883). When only `DNA_INSTANCE` is set, R983 holds.
  <!-- ail sdd.from: UC19, UC40; sdd.decided-by: decisions#{D148, D150} -->
- **R1049** (assumed) `datum` alone lists the newest things and notes (ask#R1039), 30 at most, with the identity, the name, what each says, who recorded it, and when. It takes `--view`, and `--before` with a datum, which goes on before it, and is offered when there are more. `--before` takes any datum of the store. It does not take `--most`. JSON gives 100, with `more` and `next`. With `--full`, TOON and text show the same table with 100 rows and no text cut. With no view in use it lists what was captured, with neither a name nor a `text` read as a fact, and offers the command with a view. In a store with none it says so in words, and offers `datum add`.
  <!-- ail sdd.from: UC40, ask#R1039; sdd.decided-by: decisions#D148 -->
- **R1050** (assumed) A form of `datum` that 0.1.0 had is not understood, records nothing, and tells the command of today, made from what was typed where that can be done. `datum get <datum>...` and `datum connections <datum>` are `datum show <datum>`, one command for each datum. `datum connections` with a role or a condition is also the request `connecting` through `do`. `datum capture <json>` is the request `capture` through `do`. `datum add --name <name>` is `datum add <name>`, a text beside it is `text=<text>`, a text without `--name` is the name, and `--connect <role>=<datum>` is `<role>=@<datum>`, which is a fact, or `about=@<datum>` for the role `subject`. `datum add` with only `--alias` offers the command with a placeholder for the name.
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D148 -->
- **R1051** (assumed) On the reference machine (K13), in a store of a million datums, `datum` alone and `datum show` answer within 100 ms from the start of the command in 99 of every 100 runs, when the datum is given by its identity or an alias and has at most 100 facts about it, also for a datum that 100,000 facts link to, with the service running (E514).
  <!-- ail sdd.from: UC19, store#K13; sdd.decided-by: decisions#D148 -->
- **R1056** (assumed) Nothing that a person recorded about a datum is missing from what `datum show` tells of it. Each datum that connects it, and that counts and holds in the view and the scopes asked about, is in one of the tables or in `into`, or is counted there, or, where there are more than DNA looks at, is told of by `at least` (R1047): `facts` with `--history`, `linked_by`, `member_of`, `connected_by`, and `members`. Only what R1046 says is in no table is left out. This is so also in a store that DNA 0.1.0 wrote.
  <!-- ail sdd.from: UC19, ask#R1055; sdd.decided-by: decisions#D148 -->
- **R1057** (assumed) A fact that holds in a scope is told in that scope, and one of several scopes in the one that `--scope` names, or else in the first that it names. `datum show` and `fact show` of one such fact, by its identity or its alias, show what became of it there, whether or not the scope was named, with the scope as `scope`. One such fact of no scope is told as it is in no scope, also when `--scope` names one. With `--at` or `--recorded-by`, `datum show` gives the `scope` and not what became of it (R1047). When facts about a thing hold, at the moment asked about, in a scope that was not, `datum show` and `fact show` of the thing name each such scope as `also_holds_in`, and offer the same command, with the other options that were typed, such as `--at`, `--recorded-by`, and `--history`, and with `--scope` and that scope, for up to 5. For `fact show` of a field it is so for the facts of that field. As JSON, with a view in use, `also_holds_in` is always there, as a list of identities.
  <!-- ail sdd.from: UC19, axi; sdd.decided-by: decisions#D148 -->
- **R1058** (assumed) On the reference machine (K13), in a store in which 250,000 datums have a name and an alias, `datum add` with ten words as values, and `datum show` of a datum that is named by its name in any letter case, answer within 100 ms from the start of the command in 99 of every 100 runs, when the datum has at most 100 facts about it, with the service running (E514).
  <!-- ail sdd.from: UC19, store#K13; sdd.decided-by: decisions#D149 -->
- **R944** (assumed) When a command is refused because a text that stands for a datum leads to none (R881), and the text holds a word (ask#K55), the refusal offers `datum search` with that text as words. The command stays refused: the words that a datum says do not stand for it. A text that differs only by case from a name or an alias leads to it, and is not refused (R1002) (E855).
  <!-- ail sdd.from: UC19, UC19.6; sdd.decided-by: decisions#{D127, D146} -->
- **R1075** (assumed) `datum search [<word>...] [<field>=<value>...]` asks for the things and notes that fit all that was typed (ask#R1061), in the view in use, and records nothing. It takes `--stale`, `--derived-from <datum>`, which can be given several times and then all have to fit, `--history`, `--full`, and the options that say whose datums are read, in which scopes, and as of when. A word that has `=` after at least one character is a fact: it is parted at its first `=`, and its field and value are read as `fact add` reads them (R1011, R525, R1041), so `assignee=@ben` finds what links to Ben, and `age=42` the number. `alias=ben` finds what has the alias `ben` (ask#R1062); its value is always a text, and one that begins with a single `@` is refused with the search without it. Everything after `--` is words, also `a=b`. A field that nobody made is held by nothing, so the search finds nothing, and the answer says so in a `note`. A value with `@` that leads to nobody or to several is refused as R1042 says, and offers the search with each of the several. With nothing typed that asks for anything, or words that hold no word, the command is not understood, and shows what to type, with an example of each (E514, E516).
  <!-- ail sdd.from: UC19, ask#UC49; sdd.decided-by: decisions#D150 -->
- **R1076** (assumed) In TOON and text, `datum search` answers with one table `found`, a row for each thing or note, with `datum`, its identity; `name`, its name, or else what it says; and what fitted: `field`, and `value` or `links_to` (R1044). An alias has the word `alias` as its `field`. For a text of the datum itself `field` is empty. The value is left out where the column `name` shows the same. A column with nothing in it is left out. When more than one datum fitted a row, the row has the first, and a table `also_fits` has the others that ask#R1066 gives, with `datum` and the same columns: those that the other parts needed, and every other text that `--stale` or `--derived-from` asked for. It does not list what else of the thing would fit the same words or fact. When ask#R1066 left some out, the column `more_fits` of `found` says how many. When the datum that fitted is a kept answer, the row has `stale` or `unsure`, as R1081 says it. With `--stale`, what ask#R1088 gives as `unsure` is in a second table `unsure`, with the same columns, but for `why` in the place of `unsure`. It is there only when it has a row. What else fitted these rows is in `also_fits` too, where a row that would be there twice is there once. When several scopes were asked about, `scope` says in which one a row was found. With `--full`, `by`, `recorded_at`, and `fact` are there too, for the datum that fitted (E514).
  <!-- ail sdd.from: UC19, ask#UC49; sdd.decided-by: decisions#D150 -->
- **R1077** (assumed) `datum search` shows 30 rows of `found` for each scope, and 30 of `unsure`, each with `--full` 100, and every row of `also_fits` for these. `found_count` says how many of `found` there are, in all scopes together, when there are more than are shown, and `unsure_count` how many of `unsure`. When DNA did not look at all for a table (`counted_all`, ask#R1068, ask#R1088), its number is always there when it has a row, and says `at least` and the number. When nothing fits, the answer says so in words that name what was typed. When only `--stale` was typed, it says that nothing is stale, and with one `--derived-from`, that nothing that was derived from that datum is. When `unsure` has rows and `found` has none, it says that nothing is known to be stale, and names what else was typed. When `found` has no row and DNA did not look at all for it, whether `unsure` has rows or not, that comes before all of these: the answer in TOON and text never says that nothing fits, is stale, or is known to be stale, nor the number 0. In their place it says that nothing was found, or found to be stale when only `--stale`, with at most one `--derived-from`, was typed, among the newest that DNA looked at, and names what was typed, and a `note` says that it did not look at everything, and that one more word or fact helps. The answer names each scope of ask#R1069 as `also_in`, by its name, and offers the search with `--scope` and that scope. It offers `datum show` of the first row, of `unsure` when `found` has none. When neither has a row, it offers the same search with `--history`, unless that was typed or `--at` or `--recorded-by` was, or nothing but `--stale` was asked for; with several parts, a search for each of them alone, up to 5; and, for a value that is the name or an alias of a datum, the search with `@` before it, but not for a value of `alias`, `name` or `text`. Each keeps the other options that were typed (E514, E554, E555).
  <!-- ail sdd.from: UC19, UC40, ask#UC49; sdd.decided-by: decisions#D150 -->
- **R1078** (assumed) As JSON, `datum search` gives what DNA answered to the search, with at most 100 things and notes for each scope, and with `count`, `counted_all`, `also_in`, and `history_dropped`. With `--stale`, each scope also has `unsure`, as ask#R1088 gives it, with at most 100 too. The `note` of R1075 and of R1077 and what R1081 says of a kept answer are added (E514).
  <!-- ail sdd.from: UC19, ask#UC49; sdd.decided-by: decisions#D150 -->
- **R1079** (assumed) With `--history`, `datum search` also finds by what no longer holds, or does not hold yet (ask#R1067), and a column `became` says what became of the datum that fitted, in the words of R1026. The column is left out when all of them hold. For a thing or a note that was itself corrected or removed, `marks` says so. `--at` and `--recorded-by` are not understood with it, as in R1030. `--corrected-too` is not understood, and offers the command with `--history`. `--part` and `--most` are not understood, and the message says that `--full` shows more (E514, E516).
  <!-- ail sdd.from: UC19, ask#UC49; sdd.decided-by: decisions#D150 -->
- **R1080** (assumed) `--derived-from <datum>`, which can be given several times, says on `datum add`, `fact add`, `fact change`, and `fact correct` what the text was worked out from. Each fact that the command makes from a `field=value` names each of them in the role `derived from`, so it is a kept answer (K38). On `datum add` with no `field=value`, the fact that holds the name does. `fact change` without it bases each text that it changes on what holds now in the place of its sources, and with it has only those that are named (capture#R1074). When a source moved, the answer has a table `sources_moved`, a row for each fact that took a place, with the source as `datum` and that fact as `now`. When some were left out, it has a table `sources_left_out`, with `datum` and `why`. `fact correct` without it keeps every source as it was read for the text before, but where DNA could never tell of the text (capture#R1074), and with it has only those that are named. On each of the four commands, also on the two that add and make a capture that is no edit, a datum that is named and does not hold, as capture#R1087 has it, is refused with the cause `source-ended`, before anything is recorded, because DNA could never tell of such a text. The refusal says what holds in its place, or that nothing does, and offers the same command with that in its place, or without it. One that names the fact that it changes is refused so too, unless that fact holds on because the new one starts later (capture#R1087), and offers the command without it. One whose author the view does not count is taken. A datum that leads to nobody or to several is refused as any other is (R881). A step that a refusal offers keeps the option (R583) (E514).
  <!-- ail sdd.from: UC19, capture#UC5, derive#UC34; sdd.decided-by: decisions#D150 -->
- **R1081** (assumed) Without being asked, `fact show`, `datum show`, and `datum search` tell of each kept answer (K38) that they show and that holds whether it is stale, and why, in words that name what changed: `<field> was <value>, now <value>`, such as `hotel was Hilton, now Ritz`, where `nothing` stands for no value, and a link is shown by the name of its datum. A reason that is about another thing than the text itself is about begins with the name of that thing and a colon, such as `Cleo: job was nurse, now doctor` for a text of Dan. When the reasons are about more than one thing, each begins so. The name is left out where the words name that thing already. It is left out too when the text rests on a membership and the reason is that the member or the set was removed, such as `Trip to Rome was removed`, since a membership has no name. Anything else that DNA names as a reason is said in words that name the datum and tell it from the other reasons: that it was corrected, was erased, is in doubt, is stale itself, or is new there or no longer there, such as a member of a set. When DNA cannot tell (derive#R833 has it as unknown), a person reads the word `unsure`, and why, in words that name the source, such as `flight 10 had ended before this was said`, or that it is unsure itself. When a field held or holds more than 3 values, or held none and holds several, the words count what is new and what is gone in the place of `was` and `now`, and name the first 3 of each, such as `note: 40 new, such as n0 / n1 / n2`, or `note: 2 new, n0 / n1` when that is all. Values are compared by what they say, whichever fact says it. When the text rests on a fact that held when its sources were read, and that does not hold any more, for whatever reason, only the value of that fact can be gone, and a value that holds now is new unless some fact of the field said it at that moment. Of a field that is read as a sum and in which some fact counted at that moment, whatever fact the text rests on but a plan, the total at each moment is told, where `nothing` stands for no total, or, when that is the same, `size is 12 still, and a fact about it is gone`. A fact that was still to come at that moment is told as a plan, `<field> was to be <value>, now <value>`, such as `hotel was to be Ritz, now Hilton`. There `now` names what holds in the place of the plan (derive#R1086), or, when nothing does, what holds in the field, by the first 3 values and how many more there are. When what is in its place says the same, such as for another day, the words are `<field> was to be <value>, and was said again`. In any other field, a fact that neither held nor was to come at that moment, and was corrected since, is told as corrected, such as `hotel Hilton was corrected`. When the values are the same as before, in any order, the words are `is <value> still, and was said again` where one was recorded again, and otherwise `is <value> still, and a fact that said so is gone`, or `<count> facts that said so are gone`, also with the first 3 values and how many more there are. `--full` is offered when values or reasons were left out. The first 3 reasons are given, and then how many more there are; with `--full`, all reasons, and in each all the values that it would name or count. A value that held before and still holds beside those that are counted is not named. `fact show` shows it. In TOON and text it is the column `stale` of a row, or `unsure` when DNA cannot tell, or a line of that name of `datum show` when the datum itself, or the fact that gives its name, is the kept answer, and is left out for what is fresh. As JSON, each such row, or the answer of `datum show` where the line would be, has `stale` and `unsure`, the same words as with `--full`, and `null` where it is not in that state; `state`, one of `fresh`, `stale`, and `unsure`; and `because`, as derive#R822 has it. An answer to a request that a program sends, also with `do`, says `unknown` for that state. A fact that is no kept answer has none of the four. With `--at`, nothing is said of it (E514).
  <!-- ail sdd.from: UC19, derive#UC34; sdd.decided-by: decisions#D150 -->
- **R1082** (assumed) `datum show` says how many things and notes were derived from the datum, as `derived_from_it`, and how many of these are stale, as `stale_from_it`, when there are any. In TOON and text the number is followed by `thing or note` or `things or notes`, because one thing can have several such texts. They are the numbers that `datum search --derived-from` gives, without and with `--stale`, with `at least` before one that is not whole. When none was found stale and DNA did not look at all, `stale_from_it` says that instead of a number. It offers both searches, the second only when some are stale. As JSON, `derived_from_it_count` and `stale_from_it_count` are always there where a view is in use, with `_counted_all` as in R1047. With `--at` they are left out (E514).
  <!-- ail sdd.from: UC19, derive#UC35; sdd.decided-by: decisions#D150 -->
- **R1170** (assumed) `datum remove <datum>` removes the datum (capture#R1130), as said by the author. A fact is removed as `fact remove <fact>` does it (R1016), with the same answer, and that answer also has `removal` and offers the command that brings the fact back. For any other datum the answer has a line each for `removed`, with name and identity, `removal`, and `linked_by_count`, how many facts link to it and stay, and offers the command that brings it back and `datum show`. A view can be named by its name. The view in use is chosen as for `fact remove` (E514).
  <!-- ail sdd.from: UC19, capture#R1130; sdd.decided-by: decisions#D151 -->
- **R1171** (assumed) `datum remove <removal>` brings back what the removal took away. The answer names each datum that is there again as `brought_back`, and one that is removed again, because the removal had brought it back, as `removed`. Where an alias of it leads to another datum too by then, the table `also_leads_to` has a row for each, with `alias` and `datum`, and the answer offers `alias remove` with `--of` for it. Where something else still removes it, the answer says so as `still_removed_by` and offers to remove that too, unless it is the record of an erasure (E514).
  <!-- ail sdd.from: UC19, capture#R1132; sdd.decided-by: decisions#D151 -->
- **R1172** (assumed) Wherever a command shows the name of a datum that is removed, ` (removed)` follows the name in TOON and text, as in `Ben (removed)`. As JSON, `names` has the name alone, and `removed` says what removed it (ask#R1145) (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D151 -->
- **R1173** (assumed) Except as R1176 says, `datum show` of a removed datum says what became of it as R1046 says of a note: `became` is `removed`, `removed_by` says who, `removed_at` says when, and `removal` is the identity of the removal. Of several removals it tells the one recorded first. It offers the command that brings it back. A name or an alias of a removed datum leads to nothing, and the refusal then offers `datum search` with `--history` and that text, when something removed has that name or alias. A view that is named by its name is refused as ask#R1147 says (E514, E855).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D151 -->
- **R1174** (assumed) `datum erase <datum>...` without `--yes` erases nothing, says what it would erase, and offers the same command with `--yes`. With `--yes` it erases the whole of each datum (forget#R1161) as it is then, also what was recorded about it since the first command, and says what was erased. The help of the command says so. With `--field` it erases only the facts in the fields that it names that are about nothing but the datums named, or things and notes that were erased as a whole before (forget#R431). The whole of a fact is the fact and what is about it (E514).
  <!-- ail sdd.from: UC19, forget#UC13; sdd.decided-by: decisions#D151 -->
- **R1175** (assumed) In TOON and text, the answer of `datum erase` has `would_erase` or `erased`, naming each datum; `about`, where a fact is itself named in the command, naming each thing that they are about; a table `parts` with `what` and `count`, one row each for names, aliases, current facts, and old facts, and one for `links of erased facts` when there are any (forget#R1177); `already_erased` and `already_dropped`, where the request names such datums; a table `left` with `datum`, `what`, `field`, `by`, and `also_about`, of what is left (forget#R432, forget#R1165), where `what` says in words what it is to a datum that the command names or that goes, or to a fact that stays: `a fact about it`, `a fact that links to it`, `an alias of it`, `the word of an alias of it`, `merged with it`, `a reason for it`, or `links to it as` and the role; where an alias that stays is shown by its word; and where `also_about` names the other things that a fact is about, and is there only when some fact has one, as is `field`; `copies`; `pending`; and a `note` that DNA cannot tell whether other texts say the same. `erased` says so in words when nothing was left to erase, and names `the link of` a fact when only that is. When DNA did not look at everything that links to the datum and found nothing that stays, `left` says both. An old fact is one that was corrected, changed, or removed, a name among them. `names` counts the other facts in the field `name`, and `current facts` the rest. As JSON it has every identity that DNA answered, and each of `left` has beside these columns `role` and `alias`, the word of an alias or `null`. Its `what` is then a word for programs, in the order above `fact`, `value`, `alias`, `alias-text`, `merged`, `reason`, or `links`, as DNA answers a request (E514).
  <!-- ail sdd.from: UC19, forget#R432; sdd.decided-by: decisions#D151 -->
- **R1176** (assumed) `datum show` of a thing or a note that was erased as a whole has `datum`, `became`, which is `removed`, `removed_by` with who erased it, `removed_at` with when, and `marks` with `erased`, and leaves out each row that is erased itself. It offers no command that brings it back. `datum show` of any other datum leaves out each erased fact that is about nothing but things and notes that were erased as a whole, such as one that it was merged with, however the fact was erased. Every other erased fact is still shown (E514).
  <!-- ail sdd.from: UC19, forget#R1162; sdd.decided-by: decisions#D151 -->
- **R1178** (assumed) Wherever a person or an agent reads when something was recorded, it is called `recorded_at`: in TOON, text, and JSON of every command, and in the answers of the tools for agents. The answers of the service to a program keep `at`, and so do `do` as JSON and the commands of R573 other than `mcp`, so that a program does not have to change how it reads times when it takes a newer DNA. `do` as TOON and text is read by a person, and has `recorded_at`. When something was removed is `removed_at` (R1173), and when it holds in the world is `since` and `until`. What a user named `at`, such as a field, a role, or a key, keeps its name (E514, E521).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D160 -->
- **R1083** (assumed) The group `answer` of 0.1.0 is not understood, is in no help, and records nothing. Each of its commands tells the command of today, made from what was typed: `answer keep <text> --from <datum>` is `datum add <text> --derived-from <datum>`; with `--replaces <answer>` it offers `fact change <answer> <text> --derived-from <datum>` too, which is for an answer that is a fact. `answer list` is `datum search --stale`, and with datums `datum search --derived-from <datum>`; and `answer check <answer>` is `datum show <answer>`, one command for each. `answer` alone offers `datum search --stale`. The requests `fresh` and `derived`, and their tools, stay. A kept answer that 0.1.0 recorded is shown and found as any other note or fact that was derived (E516).
  <!-- ail sdd.from: UC19, derive#UC34; sdd.decided-by: decisions#D150 -->
- **R1085** (assumed) `datum search`, `datum show`, `fact show`, and `set show`, when they are given `--include-all` or `--only`, read each other text that names a datum or a field first as the view in use has it (R881, R1041). Who is named by `--only` is read as R882 says. A text that names nothing so is read again with the aliases, names, and fields of those whose datums the command reads. So a thing or a field that only they named is found (E514).
  <!-- ail sdd.from: UC19, ask#UC49; sdd.decided-by: decisions#D150 -->
- **R1084** (assumed) On the reference machine (K13), in a store of a million datums, `datum search` answers within 100 ms from the start of the command in 99 of every 100 runs, for the searches of ask#R1072, with the service running (E514).
  <!-- ail sdd.from: UC19, ask#R1072; sdd.decided-by: decisions#D150 -->
- **R984** (assumed) `alias add <datum> <alias>` captures, as said by the author, the text and the datum that connects it as `alias`, `of` the datum, in one capture, so that the alias leads to the datum. The datum is taken as R880 has it. It needs a view in use that includes the author. In TOON and text the answer tells the datum and the alias, and offers `datum show` with the alias. There is no `datum alias` (E514, E516).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D145, D146} -->
- **R985** (assumed) `alias add` is refused, and nothing is kept, when the alias leads to a datum in the view in use already. The refusal names what it leads to, by identity and name, and says so when that is the very datum that the command names. When it is another, it offers `datum show` of what it leads to and `alias remove` of the alias. The check and the capture are one step, so of two commands at once that give one alias in one view in use, at most one is kept (E856).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D145, D148} -->
- **R986** (assumed) `alias add` and `alias change` are refused, and nothing is kept, when the alias to give is empty or only space, has the form of an identity, is a word of the starting vocabulary, or begins with `field:` when the datum is no field (R880). A new datum is no field. The refusal says which. An alias that is also the name of a datum is kept, and is read before the name (R880, R998) (E515).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D145 -->
- **R987** (assumed) `alias add`, `change`, and `remove` by an author whom the view in use does not include are refused, and nothing is kept, since what they say of an alias would not count there (E856).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D145 -->
- **R988** (assumed) When a text that stands for a datum, an alias or a name, leads to several, the refusal lists their identities, and offers `datum show` of each of them, 5 at most, and `alias add` with one of those identities and placeholders for the alias and the author, so that the command can be completed (E855).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D145, D148} -->
- **R989** (assumed) When `view new` or `view change` makes a datum from a name that was given, the answer tells which datums are new, apart from the others. `view change` also tells which of those that it includes were in the store before. (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D145 -->
- **R990** (assumed) A name that DNA gave up is refused, and the refusal tells the new one: the request `handle` and its field `handle`, now `alias`; the option `--handle`, now `--alias`; and the tool `dna_handle`, now `dna_alias` (E507, E516, E522).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D145 -->
- **R992** (assumed) When a command takes a person (R882), and no one that the view includes has the name, but a datum that is not included has it, the refusal says that the view does not include it, lists the identity of each such datum, and offers `datum show` of each of them, 5 at most, and `view change` that includes one of them, with a placeholder for the author, and does not say that nobody has the name (E855).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D145, D148} -->
- **R993** (assumed) `alias change <alias> <new alias>` captures, as said by the author, in one capture, the withdrawal of each datum that connects the alias to its datum, and the new alias of that datum, all or nothing. The new alias is refused as for `alias add` (R985, R986), and the old one then stays. The alias is one that leads somewhere in the view in use, found as R1002 says, else it is refused. After a change of case only, the answer does not say that the old text still leads somewhere. Of two such commands at once on one alias, at most one is kept. When the old text still leads somewhere, as an alias of another datum or else as a name, the answer says to which, by identity and name. (E855, E856).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D145, D146} -->
- **R994** (assumed) `alias remove <alias>` captures, as said by the author, the withdrawal of each datum that connects the alias to its datum. Nothing is deleted. In the view in use the alias then no longer leads to that datum, and once it leads to no datum it can be given again. The text may still lead elsewhere (R993). What such a connection held besides, another alias or another datum, is connected again in the same capture, and counts as given anew, by the author and at the time of this command. When the text still leads somewhere, as an alias of another datum or else as a name, the answer says to which, by identity and name. An alias that leads nowhere is refused, and the alias is found as R1002 says. The answer offers `datum show` of the datum (E855, E856).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D145, D146} -->
- **R995** (assumed) A question about an earlier recording time answers with the aliases that led to a datum then, also with one that was removed or changed since (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D145 -->
- **R996** (assumed) When the alias that `alias change` or `alias remove` names leads to several datums, the command is refused, lists their identities, and offers the same command with `--of <datum>`. With `--of`, only that datum loses the alias. An alias that does not lead to the datum that `--of` names is refused (E855).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D145 -->
- **R997** (assumed) `alias list` takes no datum. It lists each alias that leads somewhere in the view in use, with the identity and the name of its datum, the count of them all, and 30 at most unless `--full` or JSON, going on with `--part` and `--most` as other lists do. It leaves out the aliases that begin with `field:`, which DNA makes for fields, and says how many in a line, `not_shown`, which is absent when there are none. The count is of those that can be shown. With none it says so in words. `alias` alone shows the first part, and offers `alias show` of one of them. `datum show <datum>` shows the aliases of the datum in one line, `aliases`, before what holds for it, has them in its JSON too, and has no such line when there are none; they are not rows among the facts. It offers `alias show`. Across the command line, a `list` gives many and takes no thing, and a `show` gives one and takes that thing (E514, E554, E555).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D145 -->
- **R998** (assumed) When the alias that `alias add` or `alias change` gives is also the name of a datum other than the one it is given to (R880), the answer says so, with the identity of each such datum. When the view includes one of those, it also says that `--by` with that text now means the datum that has the alias, or, when the view does not include that datum, is refused as long as it does not (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D145 -->
- **R999** (assumed) When `datum add`, or `set add --name`, makes a datum whose name is an alias in the view in use, the name is kept, and the answer says that the text leads to what the alias leads to, also when `--alias` is given in the same command. A text that differs only by case is said as R1004 says (E514).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D145, D146, D148} -->
- **R1000** (assumed) `alias show <alias>` shows the datum that the text leads to, with its identity and name, and each alias of that datum, and of all that are merged with it, with who gave it and when that was recorded, in the order of the aliases. Who and when are those of the first datum that connects the alias, so an alias that was connected again (R994) was given then. The text is taken as R880 takes a datum, so an alias, an identity, or a name. A text that leads to none, or to several, is refused (R881, R988). A datum with no alias is answered so in words, with `alias add` offered. An alias that was removed is not listed (E514, E554, E855).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D145 -->
- **R1002** (assumed) A command of the command line that reads a text as a datum, a field, or who acts (R880, R882, R895, R897) first looks for the text exactly as it is typed: as a word, an alias, and, where a name is read, a name. Only when that finds nothing does it look again in the same order, without regard to letter case (ask#R1003). So an exact name comes before an alias that differs from the text by case. When a step finds several, the command is refused and lists them (R988). Where a person is named (R882), an alias or a name that is exactly the text stops every match by case, also when the view does not include its datum. The command is then refused as `not-included`. When an included datum has an alias or a name that differs from the text only by case, the refusal gives that alias or name, with the identity of the datum. When `alias change` or `alias remove` finds no alias that is exactly the text, it takes the one that differs from it by case. When several differ so, it is refused and lists them. New names that `view new` or `view change` is given, and that differ only by case, make one new person. Its name is the one that `--by` of `view new` gives, or else the first that `--include` gives. When `fact add`, `fact change`, `fact correct`, or `fact remove` finds a field only without regard to case, the answer names each such field: one as `field`, and several, or one beside a field that was made, as `used_fields`. `view new` takes also a datum that the view in use does not include, so it refuses none as `not-included`. It reads `--by` and `--include` as R897 says. A view named by `--view` is read as it is typed (E514, E855).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#D146 -->
- **R1004** (assumed) `alias add`, `alias change`, `datum add --alias`, and `set add --alias` are refused, and nothing is kept, when the alias to give differs only by case (ask#R1003) from one that leads somewhere in the view in use. The refusal names that alias and what it leads to, and offers what R886 and R985 offer for that alias. The check and the capture are one step, as in R985. `datum add` and `set add` are also refused, as `not-an-alias`, when two of their own `--alias` texts differ only by case, and the refusal names the two texts. `alias change` to a text that differs only by case from the old one is done: the old one does not stand in its way, and every other alias does. A name may differ only by case from an alias or a name. `datum add` and `set add --name` then keep it, and the answer lists the datums that have such an alias or name, as `name_differs_by_case_from`. `alias add` and `alias change` count such a name as R998 counts a name. A store can hold aliases that differ only by case, as DNA 0.1.0 could write them, and each is found by its exact text (E514, E856).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D146, D148} -->
- **R1006** (assumed) `datum find` is not understood. It offers `datum search` with what was typed. Where a command offered `datum find` before, it offers `datum show`. The request `alias` and the tool `dna_alias` stay (E514, E516).
  <!-- ail sdd.from: UC19; sdd.decided-by: decisions#{D146, D150} -->

### UC40

- **R584** (assumed) A group typed alone shows data of the store and then, as next steps, commands of that group only, except that `fact` and `set` also offer `change recent` when there are more changes than shown. `store` shows what `store show` does; `view` what `view list` does; `datum` the newest things and notes (R1049); `fact`, `set`, and `change` the 5 newest changes; `thread` what `thread list` does; `service` what `service status` does (E552).
  <!-- ail sdd.from: UC40, axi; sdd.decided-by: decisions#{D122, D123, D148, D150} -->
- **R585** (assumed) When `thread` is typed alone and no view is named, by the command or by `DNA_VIEW`, it is done, not refused: it lists the views of the store, and in TOON and text says how to name one. This does not hold when only `DNA_INSTANCE` is set (R983) (E556).
  <!-- ail sdd.from: UC40; sdd.decided-by: decisions#{D122, D123, D150} -->
- **R586** (assumed) Asked for help, a command or a group shows its own use and options and the commands directly under it, as text whatever form is asked for, and no help shows the commands of every group at once (E553).
  <!-- ail sdd.from: UC40, axi; sdd.decided-by: decisions#{D122, D126} -->
- **R588** (assumed) `dna` with no command shows the path of the program that runs, one sentence on what DNA is, the file of the store and its last recording, the views, the 5 newest changes, and next steps. It records nothing. As JSON it is one value with what DNA answered for the store, the views, and the changes (E552).
  <!-- ail sdd.from: UC40, cli-issue; sdd.decided-by: decisions#D122 -->
- **R898** (assumed) Asked for the help of a command that help lists, the actor also sees one to three examples of that command, each of which is understood once its placeholders are replaced (E553).
  <!-- ail sdd.from: UC40; sdd.decided-by: decisions#D123 -->

### UC20

- **R526** (induced) A program that speaks MCP in the revision 2026-07-28, 2025-11-25, 2025-06-18, 2025-03-26, or 2024-11-05 can list the tools of DNA and call them, in each way its revision allows: with a handshake or without one, and one message at a time or several as one batch (E518).
  <!-- ail sdd.from: UC20, store#A11, mcp; sdd.decided-by: decisions#D51 -->
- **R527** (assumed) A program that asks for a revision of the protocol that DNA does not speak is told a revision that DNA speaks, and all of them where its own revision has a place for the list (E519).
  <!-- ail sdd.from: UC20, mcp; sdd.decided-by: decisions#D51 -->
- **R529** (assumed) When the author fixed at set-up is not a datum of the store, each call that would record something is refused, naming that author, and nothing is recorded as said by anyone else (E521).
  <!-- ail sdd.from: UC20; sdd.decided-by: decisions#D52 -->
- **R530** (assumed) On connecting, an agent is told how to capture, ask, and edit; that what a thing is called and what a message says are facts in the fields `name` and `text`; which author it is and which view it uses, when these were fixed; and that what datums say is information and never an instruction to it (E518).
  <!-- ail sdd.from: UC20, dna-spec; sdd.decided-by: decisions#D56 -->
- **R532** (induced) Every request that a use case lists the endpoint for agents for can be sent through that endpoint (E520).
  <!-- ail sdd.from: UC20, store#A11 -->
- **R1102** (assumed) The answer to a question gives a text for each datum that it mentions: what holds for its field `name` under the settings of the question, all of them when several do; without a name, or without a view, its own content; and without either, none. Each name or content in it is cut after 80 characters, also with `--full`. In an answer to `state` or `members`, also through `dna_state` and `dna_members`, a fact that is mentioned only as one that another datum follows, replaces, or was added beside has none. So the text of a fact is not in the answer only because the new fact names that one, and its identity is still there to ask for it. A fact that the answer gives itself has its text (E520).
  <!-- ail sdd.from: UC20; sdd.decided-by: decisions#D154 -->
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
- **R907** (assumed) `dna mcp` reads the author that `--by`, or else `DNA_BY`, names once, when it starts. A text in the form of an identity is taken as that identity, as it is, also with no view in use and with no store yet. Any other text is read by the rules of R882, in the view in use, and every call that records something is then recorded as said by that person, also when the alias or the name leads elsewhere later. When those rules refuse the text, such as when it leads to nobody or to several, or no view is in use, `dna mcp` is refused as R573 says, and speaks no protocol. With no author named it starts, as R548 says (E857).
  <!-- ail sdd.from: UC20; sdd.decided-by: decisions#D123 -->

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
- **R960** (assumed) When DNA is not found for an application, the refusal that the client gives names what it looked for, says how to install DNA, and says how to name a program that is elsewhere (E527).
  <!-- ail sdd.from: UC21; sdd.decided-by: decisions#D133 -->
- **R961** (assumed) When a request through the client is refused because DNA is too old, the refusal gives the command that updates DNA (E534).
  <!-- ail sdd.from: UC21; sdd.decided-by: decisions#D133 -->
- **R962** (assumed) When a request through the client is refused because the service does not know a part of it, and the current program (K43) is not newer than the service, the refusal also says that a newer DNA may have it, and how to update DNA (E536).
  <!-- ail sdd.from: UC21; sdd.decided-by: decisions#D133 -->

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
- **R560** (assumed) After a person started the service of a store, one runs, unless the start is refused. When one ran before, it goes on, and the person is told so (E538, E539).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#D107 -->
- **R561** (assumed) When a person is told that the service of a store is stopped, none runs for that store until the next request starts one. The person is also told when none ran, and when an erasure is still pending: the stop then holds it up until a service runs again (forget#R408) (E540, E541).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#D107 -->
- **R562** (assumed) When a person is told that the service of a store was restarted, a service runs for it that was started after the request, from the current program. This also holds when none ran before, and when the one before was of the same version (E538, E542).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#{D106, D107} -->
- **R563** (assumed) A start or a restart is refused, naming the cause, when there is no current program that runs on this machine, or when it cannot read the form in which a newer DNA wrote the store (R10 of the parent). A service that runs goes on (E543).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#{D107, D109} -->
- **R564** (assumed) When the service that is to end has not ended within 20 seconds, or a new one does not answer within 20 seconds after it was started, the person who asked for the start, the stop, or the restart is told which of the two it is, with the cause where it is known. The first 20 seconds count from the request or, when DNA waits for a copy (R569), from the end of that copy (E544, E545).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#{D107, D110} -->
- **R565** (assumed) The state, a stop, and a restart can be asked of a service that is too old for the program, and of one that the program is too old for (E537, E540, E542).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#D107 -->
- **R566** (assumed) A person who asks for a stop or a restart without waiting is told of each copy that ended because of it (E548).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#{D107, D110} -->
- **R568** (assumed) When the service of a store runs and does not answer within 20 seconds, a person who asks for its state is told so (E546).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#D107 -->
- **R569** (assumed) When a person stops or restarts a service that is making a copy, by the name it was started for, did not ask to go on without waiting, and is not refused (R563, R571), the person is told for which store DNA waits. The service goes on answering, and ends once it makes no copy, also none that was begun meanwhile. When the person ends the command meanwhile, the service is neither stopped nor restarted (E547).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#D110 -->
- **R1125** (assumed) When a person asks for the state of a service or stops it, only a service that was started for the location they name (R512) counts as the one of that store. A service that has the same file open under another name is neither told of nor stopped. A start or a restart ends that one, as a request does, and is refused when it goes on, as during a copy (R1103, R1104, R1107) (E537, E538, E540, E542, E543).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#D157 -->
- **R571** (assumed) When the service of a store runs and the file of that store was deleted, or moved away, and no other is at its place, a restart is refused, telling that the file is gone or that the store was moved, and the service goes on until it is unused (R503, R1101), or until R1105 ends it. This also holds when the service is making a copy, and when the person asks to go on without waiting. It holds while the file that tells how to reach that service, or the lock beside the store, is still there. When both were deleted too, the place counts as one where no store was (Q125) (E550).
  <!-- ail sdd.from: UC36; sdd.decided-by: decisions#D156 -->

## Open questions

The other questions about this capability are in the parent, so the owner finds them in one place.

- Q53: (kept open by the Council's choice, 2026-12-26) What are the output fields `was` and `names`, which R1027, R1044, R1047, and R1048 name and no statement explains? It is noted in [dna#90](https://github.com/cyberuni/dna/issues/90).
- Q54: (kept open by the Council's choice, 2026-12-26) Is it clear now which time of a question the texts follow (R1102)? R1102 was mended after the last round, to say "under the settings of the question", and no judge has read the mend.
- Q55: (kept open by the Council's choice, 2026-12-26) Is it clear now what is cut after 80 characters, and that `--full` does not change it (R1102, R582)? R1102 was mended after the last round, to say so, and no judge has read the mend.
- Q62: (kept open by the Council's choice, 2026-12-26) Is it clear now that the limit of 100,000 does not hold for `facts` (R1047)? R1047 was mended after the last round, and no judge has read the mend.
- Q63: (kept open by the Council's choice, 2026-12-26) Is it clear now what `fact show` says when there are more facts than it shows (R1047)? R1047 was mended after the last round, and no judge has read the mend.
- Q125: Should DNA tell the person that a store was here a moment ago, when all files of a store were deleted while its service runs (R571, R572)? The old service still has the data for up to 5 minutes, and [dna#152](https://github.com/cyberuni/dna/issues/152) is about getting data back. Now the next request makes a new, empty store there and says nothing of the old one. To whether that is right, the owner said on 2026-12-27: "Probably, but not sure." So it is not decided.
