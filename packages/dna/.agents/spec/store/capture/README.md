---
metadata:
  ail: "0.1"
  ail.imports.dna-spec: https://github.com/cyberuni/dna/blob/main/spec.md
  ail.imports.store: ../README.md
  ail.imports.derive: ../derive/README.md
  ail.imports.ask: ../ask/README.md
  ail.imports.copy: ../copy/README.md
  ail.imports.decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
  ail.imports.views: ../reach/views/README.md
---

# Capture

(assumed) Whatever an actor captures stays in DNA as it was captured.
  <!-- ail -->

The terms, actors, and non-goals of the parent design spec, [DNA store](../README.md), hold here.

## Use cases

### **UC3** (induced) — Capture datums together (A1.1, A5.3, A8.1, A10.1, A11.1)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#{D1, D3}; sdd.serves: store#{A1.1, A5.3, A8.1, A10.1, A11.1} -->

- **Trigger:** an actor has something to record, such as a message, an event, or a fact.
- **Entry node:** `C`
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the datums, each with its content and what it connects in which role; the author; and, when known, where it comes from and why. The author, the source, and the reason are datums too. When it matters, also questions that must find nothing, such as who holds a claim.
- **Success:** the actor has the identity of each datum, and the datums and their recording are in DNA for good.
- **Extensions:**
  - **UC3.1** (assumed) The capture has no datum or no author: refused (E101).
    <!-- ail -->
  - **UC3.2** (assumed) A connection names a datum that is not in the capture, and is not held or was dropped: refused (E102).
    <!-- ail -->
  - **UC3.3** (assumed) The capture holds a record that only DNA may write: refused (E104).
    <!-- ail -->
  - **UC3.4** (assumed) The store cannot take more, such as when the disk is full: refused (E105).
    <!-- ail -->
  - **UC3.5** (induced) DNA or the machine stops before it confirms: the capture is kept whole or not at all (E106).
    <!-- ail sdd.from: dna-spec -->
  - **UC3.6** (assumed) A question that must find nothing finds something: refused, with what was found (E112).
    <!-- ail sdd.decided-by: decisions#D86 -->
  - **UC3.7** (assumed) A question that must find nothing cannot be answered, or its answer cannot tell: refused (E113).
    <!-- ail sdd.decided-by: decisions#D86 -->
  - **UC3.8** (assumed) The capture would remove the view that always stays: refused (E925).
    <!-- ail sdd.decided-by: decisions#{D162, D221} -->
  - **UC3.9** (assumed) The capture names as its view a datum that is no view and replaced none: refused (E926).
    <!-- ail sdd.decided-by: decisions#D180 -->

### **UC4** (induced) — Correct what was recorded wrongly (A1.1, A6.1, A10.1)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#{D19, D37}; sdd.serves: store#{A1.1, A6.1, A10.1} -->

- **Trigger:** an actor finds that a fact, or an earlier correction, was recorded wrongly.
- **Entry node:** `C`
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the datum to correct, and a replacement or nothing in its place; the author.
- **Success:** the correction is in DNA beside what it corrects, and both can be read. What an answer then says is in [Ask](../ask/README.md).
- **Extensions:**
  - **UC4.1** (induced) The correction names a datum of its own capture: refused (E103).
    <!-- ail sdd.from: dna-spec -->
  - **UC4.2** (assumed) The replacement of a fact does not name the thing and field of that fact: refused (E858).
    <!-- ail sdd.from: UC4; sdd.decided-by: decisions#D125 -->

### **UC5** (induced) — Edit a fact (A1.1, A10.1)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#{D21, D23}; sdd.serves: store#{A1.1, A10.1} -->

- **Trigger:** an actor gives a fact a new value.
- **Entry node:** `X`
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the fact the actor saw; the new value; the view in use; the author; and, when known, where it comes from and why; and, when the actor says so, whether something happened or was recorded wrongly, and from which point; and, when the new value was worked out from others, these.
- **Success:** a new fact that either follows the named fact or replaces it, as the actor or the schema says.
- **Extensions:**
  - **UC5.1** (assumed) Neither the actor nor the schema says which of the two it is: refused (E109).
    <!-- ail -->
  - **UC5.2** (assumed) Something happened in a story, and no start is given: refused (E110).
    <!-- ail -->
  - **UC5.3** (assumed) The datum named is not a fact the store holds, or was dropped or removed, or a source that is named for the new value does not hold: refused (E111).
    <!-- ail -->
  - **UC5.4** (assumed) Someone else edited the same fact first: both edits are kept (E107, E108).
    <!-- ail -->

### **UC51** (assumed) — Take away what was recorded, and bring it back (A1.1, A10.1)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D151; sdd.serves: store#{A1.1, A10.1} -->

- **Trigger:** an actor no longer wants to see a thing, a note, or another datum, or wants to have it back.
- **Entry node:** `Z`
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the datum, or the removal that took it away, or a person whose datums are meant; the author; the view in use; and why, when the actor says so.
- **Success:** the datum turns up nowhere from now on (ask#R1140), nothing is deleted, and the removal can be removed too.
- **Extensions:**
  - **UC51.1** (assumed) The datum cannot be removed, such as a field that is in use: refused, saying why (E911).
    <!-- ail -->
  - **UC51.2** (assumed) It is removed already, or is back already: refused (E912).
    <!-- ail -->
  - **UC51.3** (assumed) The datum is the view that is fixed for the way into DNA, and the request names none, or it is the view that always stays: refused (E913).
    <!-- ail sdd.decided-by: decisions#{D222, D229} -->
  - **UC51.4** (assumed) It names a person, and nothing that this person recorded there can go: the answer says so, and nothing is recorded (E931).
    <!-- ail sdd.from: UC51; sdd.decided-by: decisions#D280 -->

### **UC56** (assumed) — Say that two things are one (A3.1)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D303; sdd.serves: store#A3.1 -->

- **Trigger:** an actor finds that two things, such as two records of one person or two lists for one purpose, are one.
- **Entry node:** `Y`
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the two; which of them stands for both; the author; and the view in use.
- **Success:** every answer has one thing in place of two, nothing that was said is lost, the actor knows what became one and what reads otherwise, and the merge can be taken back.
- **Extensions:**
  - **UC56.1** (assumed) One of the two cannot be merged, such as a fact: refused, saying why (E938).
    <!-- ail -->
  - **UC56.2** (assumed) They are one already: refused, and told by which merges (E939).
    <!-- ail -->
  - **UC56.3** (assumed) The merge was wrong: the actor removes it, and has two again (UC51, E910).
    <!-- ail -->

## Decision graph

```mermaid
flowchart TD
  C([A capture])
  C -->|E100: every part can be kept| kept[Confirmed, with the identity of each datum]
  C -->|E101: it has no datum, or no author| empty[Refused, naming what is missing]
  C -->|E102: a connection names a datum that is not in the capture, and is not held or was dropped| missing[Refused, naming that connection]
  C -->|E103: a correction or a removal names a datum of the same capture| same[Refused, naming that datum]
  C -->|E104: it holds a recording, or a record of an erasure, a drop, or a copy| own[Refused, naming that datum]
  C -->|E858: a replacement of a fact does not name its thing and field| other[Refused, naming what is missing]
  C -->|E105: the store cannot take it| full[Refused, and none of it held]
  C -->|E106: DNA or the machine stops before confirming| cut[Kept whole or not at all]
  C -->|E112: a question that must find nothing finds something| there[Refused, naming what was found]
  C -->|E925: it would remove the view that always stays| lasting[Refused, saying why]
  C -->|E926: what it names as its view is no view, and replaced none| noview[Refused, naming what it named]
  C -->|E113: such a question cannot be answered, or cannot tell| unsure[Refused, saying why]
  X([An edit of a fact])
  X -->|E107: something happened| follows[A new fact follows the named one]
  X -->|E108: it was recorded wrongly| replaces[A new fact replaces the named one]
  X -->|E109: neither the actor nor the schema says which| which[Refused, asking which]
  X -->|E110: something happened in a story, with no start given| start[Refused, asking when]
  X -->|E111: the datum named is no fact the store holds, or was dropped or removed, or a source named for it does not hold| nofact[Refused, naming it]
  Z([A request to remove a datum])
  Z -->|E910: it can be removed| z1[A removal of it]
  Z -->|E911: it is a word, a field in use, or something that a removal does not end| z2[Refused, saying why]
  Z -->|E912: it is removed already, or is a removal that is itself removed| z3[Refused, naming what removed it]
  Z -->|E930: it names a person, who recorded something in the view that can go| z5[One removal of all of it]
  Z -->|E931: it names a person, and nothing that this person recorded there can go| z6[Told so, and nothing recorded]
  Z -->|E913: it is the view that is fixed for the way into DNA, and the request names none, or the view that always stays| z4[Refused, saying why]
  Y([A request to merge two])
  Y -->|E940: both can be merged, and are not one| y1[A merge, and what reads otherwise by it]
  Y -->|E938: one of them cannot be merged| y2[Refused, saying why]
  Y -->|E939: they are one already| y3[Refused, naming the merges]
```

## Criteria

### UC3

- **R100** (induced) Each datum of a confirmed capture can be read by its identity, with exactly the content and exactly the connections, each in its role, that were captured, unless it was erased or dropped (E100).
  <!-- ail sdd.from: UC3, dna-spec; sdd.decided-by: decisions#D1 -->
- **R101** (induced) The confirmation of a capture gives the identity of each of its datums, and no other datum of the store has or ever had that identity (E100).
  <!-- ail sdd.from: UC3, dna-spec; sdd.decided-by: decisions#D7 -->
- **R102** (induced) Two confirmed captures with equal content and equal connections make different datums, also when the second repeats the first (E100).
  <!-- ail sdd.from: UC3, dna-spec; sdd.decided-by: decisions#D7 -->
- **R103** (induced) Capturing a datum that connects another datum, a correction included, leaves the content and the connections of that other datum unchanged (E100).
  <!-- ail sdd.from: UC3, UC4, dna-spec; sdd.decided-by: decisions#D1 -->
- **R104** (induced) A later capture can connect any datum the store holds and has not dropped, including a fact, a field, a role, a recording, a correction, a membership, and a record of an erasure (E100).
  <!-- ail sdd.from: UC3, dna-spec; sdd.decided-by: decisions#{D1, D4, D29} -->
- **R105** (assumed) The datums of one capture can connect each other, except that a correction or a removal cannot name one of them (R120) (E100).
  <!-- ail sdd.from: UC3, dna-spec -->
- **R106** (assumed) A datum can connect several datums in the same role, and all of those connections are kept (E100).
  <!-- ail sdd.from: UC3 -->
- **R107** (assumed) The author, the source, and the reason that a capture names are datums, each held by the store and not dropped, or made by that same capture. A capture that names one that is neither is refused, naming it (E100, E102).
  <!-- ail sdd.from: UC3, dna-spec; sdd.decided-by: decisions#D1 -->
- **R108** (induced) A new store holds every datum of the starting vocabulary, each with the same identity in every store (E100).
  <!-- ail sdd.from: UC3, dna-spec; sdd.decided-by: decisions#D6 -->
- **R109** (induced) Every datum of a confirmed capture has exactly one recording, shared by the whole capture, that gives the author, the time, and, when the actor gave them, where it came from and why (E100).
  <!-- ail sdd.from: UC3, dna-spec; sdd.decided-by: decisions#D37 -->
- **R110** (induced) The time DNA gives a recording is later than the time of every recording made before it, also when the clock of the machine was set back in between (E100).
  <!-- ail sdd.from: UC3, dna-spec; sdd.decided-by: decisions#D37 -->
- **R111** (assumed) A datum captured with empty text and a datum captured with no content are read back as different (E100).
  <!-- ail sdd.from: UC3, store#K17 -->
- **R112** (induced) A confirmed capture is held whole after the machine loses power at any moment after the confirmation (E100).
  <!-- ail sdd.from: UC3; sdd.decided-by: decisions#D33 -->
- **R113** (induced) When DNA is stopped, or the machine loses power, before a capture is confirmed, the store afterwards holds every datum of that capture and its recording, or none of them (E106).
  <!-- ail sdd.from: UC3, dna-spec; sdd.decided-by: decisions#D30 -->
- **R114** (assumed) A capture with no datum is refused (E101).
  <!-- ail sdd.from: UC3 -->
- **R115** (assumed) A capture that names no author is refused (E101).
  <!-- ail sdd.from: UC3, dna-spec -->
- **R116** (assumed) A capture is refused when a connection names, as its role or as what it connects, a datum that is not in the capture and that the store does not hold or has dropped, naming that connection (E102).
  <!-- ail sdd.from: UC3 -->
- **R117** (assumed) A capture that holds a recording, or a record of an erasure, a drop, or a copy (K35), is refused. Only DNA makes these (E104).
  <!-- ail sdd.from: UC3, dna-spec; sdd.decided-by: decisions#D37 -->
- **R118** (assumed) When the store cannot take a capture, such as when the disk is full, the capture is refused and none of its datums is held (E105).
  <!-- ail sdd.from: UC3, dna-spec; sdd.decided-by: decisions#D30 -->
- **R131** (assumed) A capture can name questions that must find nothing, and is refused when any question it names finds something. Each asks what an alias leads to, what connects the datums it names, or what holds for a thing, in one field or in all, and means what the same question means in Ask, with the same settings. A question for what connects may name the conditions, and the datum to begin after, that it may name in Ask (ask#{R294, R298}). A field read as a sum finds something when a fact is left to add up, also when no total can be given. An edit takes such questions too (R1022) (E112).
  <!-- ail sdd.from: UC3; sdd.decided-by: decisions#D86 -->
- **R132** (assumed) The first question of a capture, in the order given, that finds something, that would be refused, or that cannot tell, decides why the capture is refused. When it found something, the refusal says which question it was and names what was found: the datums the alias leads to, the datums that connect, or the facts that hold, and for a sum the thing asked about. It names at most 100. None of the capture is held (E112, E113).
  <!-- ail sdd.from: UC3; sdd.decided-by: decisions#D86 -->
- **R133** (assumed) When a question finds nothing, and several captures name it that nothing else would refuse, and each of them would make it find something, exactly one of them is kept, also when they arrive at the same moment, from any entry point (E100, E112).
  <!-- ail sdd.from: UC3; sdd.decided-by: decisions#D86 -->
- **R134** (assumed) A question that must find nothing sees every capture confirmed before, and nothing of the capture that names it (E100, E112).
  <!-- ail sdd.from: UC3; sdd.decided-by: decisions#D86 -->
- **R1008** (assumed) A question that must find nothing and asks what an alias leads to can ask with `any_case` (ask#R1003). It can also name one alias of one datum in `but`, which then does not count, so that a capture that takes that alias away can give one that differs from it only by case (E100, E112).
  <!-- ail sdd.from: UC3; sdd.decided-by: decisions#D146 -->
- **R135** (assumed) A capture is refused, saying why, when one of its questions would be refused in Ask, or names a point or a moment for it to be recorded by (ask#R292) (E113).
  <!-- ail sdd.from: UC3; sdd.decided-by: decisions#D86 -->
- **R136** (assumed) A capture is refused, saying that DNA cannot tell, when one of its questions finds nothing and its answer says that history was dropped, or that a fact has no place on the timeline (E113).
  <!-- ail sdd.from: UC3; sdd.decided-by: decisions#D86 -->
- **R137** (assumed) A request that posts a message to a thread, through the local service, the command line, or the endpoint for agents, takes questions that must find nothing in the same way, and is refused in the same way (E112, E113).
  <!-- ail sdd.from: UC3; sdd.decided-by: decisions#D86 -->
- **R138** (assumed) A text with the mark of a store and a number leads to the datum that the store recorded under that number, or is refused. It never leads to a datum of the starting vocabulary, also when that one has the same number (E100).
  <!-- ail sdd.from: UC3; sdd.decided-by: decisions#D117 -->
- **R139** (assumed) DNA adds no mention (K49 of the parent) that a request does not give as a fact of its own: none for a post, and none for a text that names a participant (E100).
  <!-- ail sdd.from: UC3, store#K49; sdd.decided-by: decisions#D119 -->
- **R1250** (assumed) The recording of a capture names one view at most, in the role `recorded_in`. Which one that is, or that the capture is refused for naming none, is said in R1200 of the parent. Which views are there is read from the store as it is just before the capture (E100).
  <!-- ail sdd.from: UC3; sdd.decided-by: decisions#{D165, D180, D221, D176, D227} -->
- **R1251** (assumed) A recording that is in the store already keeps the view that it names, or that it names none (E100).
  <!-- ail sdd.from: UC3; sdd.decided-by: decisions#{D180, D223} -->
- **R1252** (assumed) A capture that names a datum as its view is recorded in it when that datum is a view just before the capture, or replaced a view, directly or through others (K69 of the parent), also beside something else, such as a list, or when it is the view that the capture itself sets up (store#R1274). It is so too when that datum was removed, or withdrawn, and is named by its identity (ask#R1147). A capture that names any other datum as its view, or the view of erasures (store#R1277), is refused, naming it, and nothing is recorded, but for an erasure (R1253). A request that gives any other datum as the view that is fixed for its way into DNA (R24 of the parent) is refused too. A command or a tool for agents that names a view itself gives no fixed one (E100, E926).
  <!-- ail sdd.from: UC3; sdd.decided-by: decisions#{D180, D228} -->
- **R1253** (assumed) What R1250 to R1252 say of a capture holds for every recording that DNA makes: also for those of an edit, a removal, a view that is set up, an erasure, a drop, and the record of a copy. Where such a request names a view for what it is to decide, it names it for the recording too, unless R1200 of the parent says otherwise. No view that a request for an erasure names, or that is fixed for its way into DNA, decides where the erasure is recorded, and an erasure needs none. So it is accepted also when it names the view of erasures, or when the fixed one is no view (E100).
  <!-- ail sdd.from: UC3, copy#R711; sdd.decided-by: decisions#{D180, D228} -->
- **R1254** (assumed) Wherever the service gives a recording with its author, it gives the view too, or says that there is none. The recording connects its view in the role `recorded_in`, as it connects its author in `by` (E100).
  <!-- ail sdd.from: UC3; sdd.decided-by: decisions#{D180, D221, D227} -->

### UC4

- **R119** (assumed) A correction of a datum by someone who is not its author is kept, and counts as one by its author does (store#R1204) (E100).
  <!-- ail sdd.from: UC4, dna-spec; sdd.decided-by: decisions#{D19, D221} -->
- **R120** (induced) A capture in which a correction, or a removal (ask#R1032), names a datum of the same capture is refused, naming that datum (E103).
  <!-- ail sdd.from: UC4, dna-spec; sdd.decided-by: decisions#D35 -->
- **R121** (assumed) A correction of a recording, or of a record of an erasure, a drop, or a copy (K35), is kept, and changes nothing that the recording gives and nothing that DNA reports as erased, dropped, or copied (E100).
  <!-- ail sdd.from: UC4, dna-spec; sdd.decided-by: decisions#{D1, D37} -->
- **R911** (assumed) A capture in which a datum connects a fact (K2) that the store held before in the role `replaces`, and does not itself connect in the roles `subject` and `field` exactly the datums that the fact connects in them, is refused with a cause of its own, naming that datum, the fact, and what is missing or differs. None of the capture is held (E858).
  <!-- ail sdd.from: UC4; sdd.decided-by: decisions#D125 -->
- **R912** (assumed) A store that holds a replacement which R911 would refuse opens. R911 changes none of the answers it gave before and removes nothing from it, and that replacement can be withdrawn, and erased by its identity (E100).
  <!-- ail sdd.from: UC4; sdd.decided-by: decisions#D125 -->

### UC5

- **R122** (assumed) An edit that is not refused is a capture of one fact for each fact that it names (R1022), with a recording, and is refused when it names no author (E101, E107, E108).
  <!-- ail sdd.from: UC5 -->
- **R123** (induced) An edit adds a fact that follows the named fact when the actor says that something happened, or when the actor does not say and the schema of the view in use says only that for that field (E107).
  <!-- ail sdd.from: UC5, dna-spec; sdd.decided-by: decisions#D23 -->
- **R124** (induced) An edit adds a fact that replaces the named fact when the actor says that it was recorded wrongly, or when the actor does not say and the schema of the view in use says only that for that field (E108).
  <!-- ail sdd.from: UC5, dna-spec; sdd.decided-by: decisions#{D23, D37} -->
- **R125** (assumed) The fact an edit adds is about the same thing and field as the named fact, and in the same scope. When the edit replaces the named fact, the new fact also starts at the point the actor gives, if it gives one (E107, E108).
  <!-- ail sdd.from: UC5, dna-spec; sdd.decided-by: decisions#D37 -->
- **R977** (assumed) The new fact has the content and the value that the edit gives, which may be one of them, both, or neither. It takes neither from the named fact (E107, E108).
  <!-- ail sdd.from: UC5 -->
- **R126** (assumed) A fact that an edit adds because something happened starts at the point the actor gives. On the real timeline, with no point given, it starts at the time of its recording (E107).
  <!-- ail sdd.from: UC5 -->
- **R127** (assumed) An edit that means that something happened, by what the actor or the schema says, is refused when it gives no start and the scope of the fact has a timeline of its own (E110).
  <!-- ail sdd.from: UC5 -->
- **R128** (assumed) An edit is refused when the actor does not say whether something happened or was recorded wrongly, and the schema of the view in use says neither for that field, or says both (E109).
  <!-- ail sdd.from: UC5; sdd.decided-by: decisions#D2 -->
- **R1021** (assumed) A fact that an edit adds because something happened follows the fact that the edit names. A new fact, of whichever meaning, stands to the other values as the named one did: it connects as `added_beside` (ask#R1019) each fact of its line (ask#R1019) that holds now or is planned, which is to start later, that did not come from the named one, and that neither ended the named one nor was ended by it, where one of the two would now end the other. A fact that replaces none came from the first fact that it follows, in the order of its capture, which is the one that a change named. Every fact, however it was captured, came from each that it follows and does not connect as `added_beside`. It also came from what those came from, and a correction came from what the corrected fact came from. So it did not come from a fact that it only overtook (R1036). There are two exceptions. A planned fact that overtook a plan which came from the named one counts as one that came from the named one. While the named one holds now, a fact that has started counts as one that did not. Where no such fact and none of R1036 is there, the new fact connects nothing more, as in 0.1.0. An edit of a fact that was changed before leaves the later of the two changes, by their starts and then by when they were recorded (E107, E108).
  <!-- ail sdd.from: UC5; sdd.decided-by: decisions#{D147, D154} -->
- **R1036** (assumed) An edit of a fact that holds now, or is planned, overtakes what would end the new fact, which are the facts of its line that start later than the new one, up to now or to the start of the named one. The new fact follows each of them and connects it as `added_beside`. It also follows each fact that the named fact followed. It goes on from each of those that the named fact came from (R1021), and follows what that one followed, and so on, up to and with the first that starts no later than the new fact does. It does not go on from a fact that the named fact only overtook. As an exception to all of this, while the named fact holds now, the new fact follows no other fact that holds now, and none that such a fact replaced, directly or through others (R1037). A correction also follows a value that the corrected fact had ended and that would else hold again. When a planned fact is moved up, so that the new fact starts before it, the plan never holds, whoever said it. The new fact connects as `added_beside` the plan and each plan that it follows, or, where such a plan was corrected, what stands in its place, also when another source said them. It also follows each fact that holds now and that the plan would have ended. A correction of a fact that gave way before the new start never holds, and connects what came from that fact as `added_beside`, so that it ends none of it (E107, E108).
  <!-- ail sdd.from: UC5; sdd.decided-by: decisions#{D147, D154} -->
- **R1037** (assumed) In a field read as "current", in no scope or in one on the real timeline, these are true after every step on a value that holds now. After a change, or a correction, that starts now or earlier, the new value holds now. No step makes a value hold now that did not hold before it, but for the one it records, except a correction that moves a start into the future, which says that what it had ended goes on until then. A change, a correction, and a removal end no value that holds now but the one they name. A plain fact ends only values of the plain line of its source that start no later than it does, and leaves no field empty that was not, except where a value of that line that started later was removed, which says that nothing holds after it. After a removal, the named value does not hold, and the others are as they were. An edit of a planned value that moves it up to now ends what the plan would have ended, and no more. Where the value that an edit names would hold at a later date, the new value of an edit that starts now or earlier holds then. A change that is planned takes the place of an earlier plan for that value from its own start on (E107, E108).
  <!-- ail sdd.from: UC5; sdd.decided-by: decisions#D147 -->
- **R1022** (assumed) An edit can name further facts, each with its new value, under `also`, with one meaning, start, and author for all. It can also have `datums`, which are captured with the new facts, and name questions that must find nothing under `unless` (R131). All of that is one capture, or nothing is recorded, when an edit or a datum is refused or a question finds something. What a datum under `datums` ends, replaces, or removes counts in R1074 and R1087 like what an edit of the same capture ends: the datum that replaces it, follows it, or ends it as the later one of its line comes in its place, as the last of the edits would, and after a removal nothing does (E101, E107, E108).
  <!-- ail sdd.from: UC5; sdd.decided-by: decisions#D147 -->
- **R1074** (assumed) An edit of a kept answer (K38) that says that something happened, and that is given no `derived_from`, makes a fact that is derived from what holds now. It names in the role `derived_from`, for each source of the named fact, or, when that names none, of what it replaced, what holds in the place of that source (derive#R1086), each once. A source in whose place nothing holds is left out. When all are left out, the new fact names none and is no kept answer. The sources that the new fact names so count as read at its capture, unless a source names the moment itself (K40). A fact that the same capture ends holds no more: one that an edit of it names, or that the new fact of an edit follows (R1036), or that replaced such a one, directly or through others, or ends as the later one of its line (ask#R213), unless it holds on because that new fact starts later. In its place comes that new fact, or the last of them in the order of the edits when there are several. This goes for the new fact of this very edit too, but a fact never names itself. When only that new fact would be in the place of a source, the source is left out, with `ended` as `why`. The answer gives in `sources_moved` each source in whose place the new fact names another datum, or another beside it, as `datum`, with all that it names there as `now`; and in `sources_left_out` each one that was left out, as `datum`, with the word of derive#R1086 as `why`. Each is given once for all facts of the capture, and a list with nothing in it is left out. An edit can name others as `derived_from`, and then has only those (R1087). An edit that says that it was recorded wrongly names only sources that are given as `derived_from`, and otherwise keeps those of what it replaces, read when that was captured (K38), so what made the text stale is not hidden by another wording. The exception is a text that derive#R820 makes unknown, by a source that had ended, or a plan that had been called off, before it was captured. DNA could never tell of it again, so a correction of it names its sources as an edit does that says that something happened. When it would so name no source at all, it keeps those of what it replaces after all. `derived_from` holds for each fact that an edit names under `also` (R1022) (E107, E108).
  <!-- ail sdd.from: UC5, derive#UC34; sdd.decided-by: decisions#{D150, D154, D221} -->
- **R1087** (assumed) An edit that is given a source under `derived_from` which does not hold, so that the list of derive#R1086 for it does not have the source itself, is refused with the cause `source-ended`, naming that source and what holds in its place, if anything does, and nothing is captured. So is one that names the fact that it edits, unless that fact holds on because the new one starts later, and then nothing is named to take its place. A source that another edit of the same capture takes the place of is not refused, and the new fact of that edit is named for it. A capture that is no edit takes any source, because it can say when it was read (K40) (E111).
  <!-- ail sdd.from: UC5, derive#UC34; sdd.decided-by: decisions#{D150, D221} -->
- **R1034** (assumed) An edit of a fact that was removed (ask#R1032) is refused with a cause of its own, so of a removal and an edit that do not know of each other, the later one is not kept without a word (E111).
  <!-- ail sdd.from: UC5; sdd.decided-by: decisions#{D147, D221} -->
- **R129** (assumed) Two edits that name the same fact are both kept, each as a fact of its own (E107, E108).
  <!-- ail sdd.from: UC5; sdd.decided-by: decisions#D37 -->
- **R130** (assumed) An edit that names a datum which is no fact, which the store does not hold, or which was dropped, is refused, naming it (E111).
  <!-- ail sdd.from: UC5, dna-spec; sdd.decided-by: decisions#D21 -->

### UC51

- **R1130** (assumed) A request to remove a datum captures, as said by the author, one removal (ask#R1032) that names it and starts at its own recording. Beside its recording, with the reason when one is given, nothing else is recorded, and nothing is deleted (E910).
  <!-- ail sdd.from: UC51, dna-spec; sdd.decided-by: decisions#D151 -->
- **R1131** (assumed) When the datum is merged with others, the one removal names it, and each of the others that is not removed, so that the whole is removed, and one identity brings it back (E910).
  <!-- ail sdd.from: UC51; sdd.decided-by: decisions#{D151, D221} -->
- **R1132** (assumed) A request to remove a removal brings back what that removal took away, as far as nothing else removes it. When the removal had itself brought something back, that is removed again. Of several merged datums of which one was erased as a whole since, the others come back, and the erased one stays removed. The answer says which datums are there again and which are removed, and by what those still are (E910).
  <!-- ail sdd.from: UC51; sdd.decided-by: decisions#D151 -->
- **R1133** (assumed) Anyone can remove what somebody else recorded, in whichever view, and the removal counts in every view. It can be taken back by anyone (R1132) (E910).
  <!-- ail sdd.from: UC51, ask#R1032; sdd.decided-by: decisions#{D151, D221, D222, D233} -->
- **R1134** (assumed) A request to remove is refused for a word of the starting vocabulary, a recording, a record of an erasure, a drop, or a copy (K35 of the parent), a part of a view, and a withdrawal. What one for a merge does, R1398 says. The refusal names the cause (E911).
  <!-- ail sdd.from: UC51; sdd.decided-by: decisions#D151 -->
- **R1135** (assumed) A request to remove a datum that is in use as a field is refused. It is in use while some view reads it by a rule, or some fact in that field, whoever recorded it and in whatever scope, is now neither corrected nor removed by anybody, and is about something that is not now removed (E911).
  <!-- ail sdd.from: UC51; sdd.decided-by: decisions#D151 -->
- **R1136** (assumed) A request to remove what is removed already is refused, and names each removal with who recorded it and when. A datum whose merged whole is not removed is not refused as removed already (K60 of the parent), and neither is a merge that still joins (R1398). A request to remove a removal that is itself removed is refused in the same way. One for a datum that was corrected is refused, naming what is in its place. One for a datum that is in a scope with a timeline of its own is refused, because it cannot end now (E912).
  <!-- ail sdd.from: UC51; sdd.decided-by: decisions#{D151, D221} -->
- **R1137** (assumed) A request that names no view, and after which the view that is fixed for its way into DNA (R24 of the parent) would be removed, is refused, and nothing is recorded. In a request, the view that always stays comes before this (R1140, R1141) (E913).
  <!-- ail sdd.from: UC51; sdd.decided-by: decisions#{D151, D222, D229} -->
- **R1138** (assumed) The answer to a request to remove gives the identity of the removal, the datums that it names, the point of the change, and how many facts link to them as their value, looking at no more than 100,000. For something that was brought back it gives each of its aliases that leads to another datum too by now, with that datum (E910).
  <!-- ail sdd.from: UC51; sdd.decided-by: decisions#D151 -->
- **R1139** (assumed) The checks of a request to remove and the capture are one step, so of two such requests for one datum at once, one is refused (E912).
  <!-- ail sdd.from: UC51; sdd.decided-by: decisions#D151 -->
- **R1140** (approved) The view that began the store, `general` in a new one (views#R1177), is never removed or erased (forget#R1166). Whatever would do so is refused, whoever asks and in whatever way, and nothing is recorded (E913).
  <!-- ail sdd.from: UC51; sdd.decided-by: decisions#{D162, D265} -->
- **R1141** (assumed) What R1140 keeps is the view itself, known by its identity: the one that was set up first in the store, whatever it is called. In a store whose first view an earlier DNA let somebody remove, it is the one that was set up first of those that are not removed (ask#R1147). A request to remove is refused, and so is any capture when it names that view as removed, or when it removes, withdraws, or corrects a removal without which that view would be removed, whatever the correction says. The refusal has a cause of its own. It names the view, whatever it is called, and says that it is a built-in view and cannot be removed, or, when it was to be erased (forget#R1166), that it cannot be erased (E913, E925).
  <!-- ail sdd.from: UC51; sdd.decided-by: decisions#{D162, D222} -->

- **R1339** (assumed) A request to remove can name a person in the place of a datum, together with a view. It takes back what this person recorded in that view, but for what stays (R1340), whoever sends it. For that it captures there one removal (R1130), which names each of these in the role `withdraws` too, so that none of them says or ends anything any more (store#K24, ask#R1344). It names also what this person corrected or removed since, so nothing of that comes back. It does not name what is corrected (store#K24) or removed by a datum that it does not name, such as one of somebody else, what was erased or dropped, or the name and the aliases of a thing that goes, because they go with it (ask#R1141). What a person recorded in a view is what a recording of that view, by this person or by one merged with them, recorded, or, of what an older DNA recorded, what is an entry of the view by this person (store#R1255). What they recorded in a view that this one includes is not part of it. The removal names at most 100,000 datums, those recorded last, and the answer says when there are more. A request to remove it captures one that withdraws it too, so all is as it was before the first (R1132) (E930).
  <!-- ail sdd.from: UC51, dna-spec; sdd.decided-by: decisions#{D280, D281} -->
- **R1340** (assumed) What somebody else built on stays. Begin at each datum that somebody else recorded, in whichever view, that counts and is neither corrected nor removed, and at its recording. A thing (store#K63) that it names in any role stays, but not one that a view only includes or takes out. A saying stays only when it is a key of it (store#K62), so when somebody else said something about it. A correction by somebody else builds on all that it says (store#K64), the thing included, but not on the datum that it corrects. A removal builds on nothing: neither what it removes nor what that was about. What stays keeps others in the same two ways, and so on. So a list on which Ada put something stays, two things that Ada merged, the Ben of a fact `owner=@Ben` by Ada, and a story in which a fact by Ada holds. A value that Ada only gave as a cause or a source goes, and what Ada based on it stays, in doubt (ask#E206) or stale (derive#R801). A thing that this person recorded, and that stays, keeps the aliases that this person gave it, and the name too unless one by somebody else comes back. All else that this person said goes, also a name or an alias that they gave to a thing of somebody else. Beside these stay the view that the request names, whoever recorded something or sends the request, and what DNA records of an erasure, a drop, or a copy (E930, E931).
  <!-- ail sdd.from: UC51; sdd.decided-by: decisions#D281 -->
- **R1341** (assumed) So what this person had changed, corrected, renamed, moved, merged, or removed is as it was before, also what they took away with `fact remove`, and what somebody else said since holds as it did. When Ada said smith and Bot corrected it to king and that to queen, it is smith again. When Bot changed smith to king and Ben changed king to captain, it stays captain (ask#R1344), and when Ben corrected king to captain, it is captain from the start that king had. What was erased or dropped does not come back. A thing that goes is gone from every view that has it, also from one that includes it (R1133) (E930).
  <!-- ail sdd.from: UC51; sdd.decided-by: decisions#D281 -->
- **R1342** (assumed) A request that names a person can ask only to be told. Then nothing is recorded, and the answer is what it would be. The answer gives what goes, by kind, with what goes along; how many of the things and notes that go are in another view too, and in which, looking at the 1,000 recorded last; what stays, each with why, but for names, aliases, and what is only a part (ask#R1039) as the text of an alias or as a date; how many facts and kept answers are in doubt or stale then because their cause or source goes; and what else holds again or no longer. Each of these last has a word for its kind, and what is there before and after: `value`, `alias`, `place` on a list, and `thing`, which hold or are there again; `inclusion` and `exclusion`, which the view has no more, with how many things leave it or come back by that; `merge`, whose parts are apart again; and `rule`, by which the view reads a field. Of what goes, what stays, and what is different it names at most 100 each, those recorded last, and gives the number of all. It does not follow what comes of all that, such as a message that waits for an answer again. Every other answer that names what a removal took away or brought back also names at most 100 and gives the number of all (E930, E931).
  <!-- ail sdd.from: UC51; sdd.decided-by: decisions#{D280, D281, D301} -->

### UC56

- **R1395** (assumed) A request `merge` names two datums, `one` and `into`, and captures, as said by the author and in the view that it names, one merge: a datum that connects `one` as `duplicate` and `into` as `of`. It connects these two themselves, and not the ones that stand for their groups, so that each merge can be taken back by itself. From then on `into` stands for all (store#K89). The merge holds in every view (store#R1203). Nothing is copied, and nothing else is recorded. It is the same datum that programs could always capture, so stores stay as they are. A capture of one is not checked by R1396 and R1397. The checks and the capture are one step (E940).
  <!-- ail sdd.from: UC56; sdd.decided-by: decisions#{D303, D306, D308} -->
- **R1396** (assumed) Two things or notes (ask#R1039) can be merged, a list and a person among them, and two views. Each has to be there: neither removed, corrected, erased, nor dropped. Anything else is refused, and the refusal says which of the two it is and why: a field, because facts in two fields are not read as facts in one; a word of DNA; a datum that says something of others (store#K63) or is only a part of another, such as a fact, a place on a list, or an alias; a view with what is no view; the view that always stays (R1141), either way, because a group with it could not be removed; and a datum with itself (E938).
  <!-- ail sdd.from: UC56; sdd.decided-by: decisions#D308 -->
- **R1397** (assumed) A request to merge two that are one already is refused with the cause `already-there`, whoever recorded that and in whichever view, and also when the two are named the other way round. The refusal names the merges that make them one, those on a shortest way from one to the other, 5 at most, each with who recorded it and when, and says which datum stands for all. It gives nothing else of what another view has (E939).
  <!-- ail sdd.from: UC56; sdd.decided-by: decisions#D308 -->
- **R1398** (assumed) A request to remove a merge takes it back. It captures one removal (R1130) that names the merge in the role `withdraws` too, as R1339 has it, so the two were never one (store#K24), at no date, and only a question as recorded before it still has one. Each datum then has what was said of it itself, before and during the merge (ask#R257). A merge that was taken back or erased already is refused (R1136). A merge that a removal only names as removed (store#R1203) joins still. It is not refused as removed already, and is taken back as any other. What was done to the whole meanwhile stays: an item that was taken off both lists is on neither, and what was removed as one stays removed. A request to remove that removal captures one that withdraws it too, and the two are one again. When the two are still one by other merges, the answer names those as R1397 does (E910).
  <!-- ail sdd.from: UC56, UC51; sdd.decided-by: decisions#D309 -->
- **R1399** (assumed) The answer to a request to merge gives the merge, the one that stands for all, and, when more than the two became one, all datums of the group, 100 at most, with the number of all, counted to 1,000. It says what reads otherwise from now on, in the view in use and in no scope, as `differs`. That has a row for each field in which each of the two groups had something that held, and in which not both had what holds for the whole now: what held for `one`, what held for `into`, and what holds now. All three values are worked out from the facts that the view sees once the merge is recorded (store#{K65, K66}). Values are compared by what they say, and of a field that is read as a sum it is the total. The name is first, then the other fields by name. So two names, two jobs, and a total that grew are told, and a job that only one of them had is not. It gives 100 fields at most, and looks at 1,000 facts of each group at most, and says when there are more. When the whole is a list, the answer says as `items` how many things are on it now, counted to 1,000. What is different in a story, or in another view, is not told (E940).
  <!-- ail sdd.from: UC56; sdd.decided-by: decisions#{D303, D308} -->

## Open questions

None open. The questions about this capability are in the parent, so the owner finds them in one place.
