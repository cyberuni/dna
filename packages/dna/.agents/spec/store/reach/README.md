---
imports:
  dna-spec: https://github.com/cyberuni/dna/blob/main/spec.md
  store: ../README.md
  store-fit: https://github.com/cyberuni/dna/blob/main/.research/dna-store-fit/conclusion.md
  mcp: https://github.com/cyberuni/dna/blob/main/.research/mcp-protocol/conclusion.md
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
  - **UC17.2** (assumed) The service is about to stop because nobody uses it: the request is answered all the same (E503).
    <!-- ail -->
  - **UC17.3** (assumed) The service that runs is of an older DNA: the newer one takes its place (E504).
    <!-- ail -->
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
- **Inputs:** what to do, with what; and, when it is not the own store of the person, the location.
- **Success:** the answer, in a form that a program can read too.
- **Extensions:**
  - **UC19.1** (assumed) DNA refuses the request: the cause is given apart from any answer (E515).
    <!-- ail -->
  - **UC19.2** (assumed) The command is not understood: nothing is sent (E516).
    <!-- ail -->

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

## Decision graph

```mermaid
flowchart TD
  P([A process sends a request])
  P -->|E500: no service runs| p0[One is started, and answers]
  P -->|E501: a service runs| p1[It answers]
  P -->|E502: another process is starting one| p2[That one answers]
  P -->|E503: the service is stopping because it is not used| p3[Answered all the same]
  P -->|E504: the service is of an older DNA| p4[A newer one takes its place, and answers]
  P -->|E505: the answer is lost| p5[Told that the result is not known]
  P -->|E506: the location holds no store, and none can be made there| p6[Refused, and nothing there changed]
  P -->|E507: too large, or not understood| p7[Refused, and nothing done]
  P -->|E531: it names no location| p8[The own store of the person is used]
  P -->|E532: the service cannot be started, or does not respond| p9[Told so, with the cause where it is known]
  V([A service that runs])
  V -->|E508: nobody uses it| v1[It stops]
  V -->|E509: an erasure is pending| v2[It goes on]
  O([Someone tries to reach a store])
  O -->|E510: with the key, or for what needs none| o1[Answered]
  O -->|E511: with no key, or a wrong one| o2[Refused, and told nothing of the store]
  O -->|E512: from another machine| o3[Not answered]
  O -->|E513: another user, through the files| o4[Kept out by the machine]
  C([A command])
  C -->|E514: understood, and not refused| c1[The answer]
  C -->|E515: DNA refuses it| c2[The cause, apart from any answer]
  C -->|E516: not understood| c3[Nothing is sent, and it says why]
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
```

## Criteria

### UC17

- **R500** (induced) What R3 of the parent asks, that an answer takes into account every change confirmed before its question, also holds when the service was started, was stopped, or was replaced by another one in between (E500, E501, E502, E504).
  <!-- ail sdd.from: UC17, store#UC1; sdd.decided-by: decisions#D32 -->
- **R501** (assumed) When 32 processes send the first request to a store at the same moment, each of them is answered, and none is refused because another one is starting the service (E500, E502).
  <!-- ail sdd.from: UC17, store#K12; sdd.decided-by: decisions#D32 -->
- **R502** (assumed) A service goes on answering after the process that started it has ended (E501).
  <!-- ail sdd.from: UC17; sdd.decided-by: decisions#D32 -->
- **R503** (assumed) A service stops once 60 minutes have passed in which it got no request and nobody waited for a change (E508).
  <!-- ail sdd.from: UC17 -->
- **R504** (assumed) A service does not stop for lack of use while an erasure is pending (E509).
  <!-- ail sdd.from: UC17 -->
- **R505** (assumed) A request sent while the service is stopping for lack of use is answered as any other request is, and is not reported as not known (E503).
  <!-- ail sdd.from: UC17 -->
- **R506** (assumed) A request sent with a newer DNA than the one that runs the service is answered by the newer one. Before that, the older service ends its waits for a change at once, each answered as a wait whose time is over, ends a copy it is making as one that cannot be finished (copy#R711), and answers every other request it had taken (E504).
  <!-- ail sdd.from: UC17 -->
- **R507** (assumed) A request sent with an older DNA than the one that runs the service does not stop or replace that service (E501).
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
- **R549** (assumed) When the service of a store cannot be started, cannot be replaced by that of a newer DNA, or does not take a request, the actor is told so within 20 seconds, with the cause where it is known. The time that a request waits for a change, once it was taken, does not count (E504, E532).
  <!-- ail sdd.from: UC17 -->
- **R552** (assumed) A request for at most 0 datums, changes, threads, or steps is refused as not understood, through every entry point, and nothing is done (E507).
  <!-- ail sdd.from: UC17, store#R24; sdd.decided-by: decisions#D74 -->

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
- **R523** (induced) A program that runs a command can tell a refusal from an answer without reading any text, and gets the cause of a refusal apart from where it reads answers (E514, E515).
  <!-- ail sdd.from: UC19, store#A6 -->
- **R524** (assumed) A command that DNA does not understand sends no request, and says which part it did not understand (E516).
  <!-- ail sdd.from: UC19 -->
- **R525** (assumed) Each content (K17) can be captured exactly from the command line. The text "12" and the number 12 can both be captured, and are told apart (E514).
  <!-- ail sdd.from: UC19, store#K17 -->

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

### UC22

- **R545** (induced) A request that waits for the next change is answered when a change is recorded, or, when the time it named is over, with no change and the point to go on from (E528, E529).
  <!-- ail sdd.from: UC22, store#A5.2 -->
- **R546** (assumed) A request that names a longer wait than 60 seconds is answered after 60 seconds, as any wait whose time is over (E529).
  <!-- ail sdd.from: UC22 -->
- **R547** (assumed) A command or an application that follows changes goes on by itself after DNA stopped and runs again. It is given each change recorded since it began to follow, once and in order, also when it had been given none before DNA stopped (E530).
  <!-- ail sdd.from: UC22, store#UC1.2 -->
- **R550** (assumed) A single request that waits for a change and is cut off because DNA stopped is told that the result is not known. Sent again with the same point, it gives every change recorded after that point (E533).
  <!-- ail sdd.from: UC22, store#UC1.2; sdd.decided-by: decisions#D33 -->

## Open questions

None open. The questions about this capability are in the parent, so the owner finds them in one place.
