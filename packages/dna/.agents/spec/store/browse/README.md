---
metadata:
  ail: "0.1"
  ail.imports.dna-spec: https://github.com/cyberuni/dna/blob/main/spec.md
  ail.imports.store: ../README.md
  ail.imports.store-fit: https://github.com/cyberuni/dna/blob/main/.research/dna-store-fit/conclusion.md
  ail.imports.ask: ../ask/README.md
  ail.imports.capture: ../capture/README.md
  ail.imports.follow: ../follow/README.md
  ail.imports.forget: ../forget/README.md
  ail.imports.issue: https://github.com/cyberuni/dna/issues/18
  ail.imports.decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
  ail.imports.views: ../reach/views/README.md
---

# Browse

(assumed) People work with what a store holds without writing requests.
  <!-- ail -->

The terms, actors, and non-goals of the parent design spec, [DNA store](../README.md), hold here.

## Use cases

### **UC23** (induced) — Open the GUI (A6.1, A8.1)
<!-- ail sdd.from: issue; sdd.decided-by: decisions#D32; sdd.serves: store#{A6.1, A8.1} -->

- **Trigger:** a person wants to look into a store.
- **Entry node:** `D`
- **Entry points:** the command line, which opens the GUI in a browser on the same machine.
- **Inputs:** the location of the store, when it is not the own store of the person; the address of a page (K29), when the person has one; and, when wanted, that no browser is started.
- **Success:** the GUI of that store is in front of the person, with nothing to sign in to.
- **Extensions:**
  - **UC23.1** (assumed) No browser can be started, such as in a remote session: the person is told so, and given an address that opens the GUI once (E601).
    <!-- ail -->
  - **UC23.2** (assumed) The GUI is opened without the key (K28), such as from a shared address: it shows nothing of the store, and says how to open it (E602).
    <!-- ail -->
  - **UC23.3** (assumed) DNA stops while the GUI is open: the person is told (E603).
    <!-- ail -->
  - **UC23.4** (assumed) The person asks for no browser: the command gives the address, and starts none (E893).
    <!-- ail -->
  - **UC23.5** (assumed) What is given as a page has no `#`: not understood (E894).
    <!-- ail -->

### **UC24** (induced) — Browse a datum and everything attached to it (A6.1, A8.1, A11.2)
<!-- ail sdd.from: issue; sdd.serves: store#{A6.1, A8.1, A11.2} -->

- **Trigger:** a person wants to know what a datum is, or what is known about it.
- **Entry node:** `B` for the datum, `A` for each datum attached to it, and `F` for each field.
- **Entry points:** the GUI.
- **Inputs:** an identity, an alias, or any datum shown on the page.
- **Success:** the datum as it was captured, its state, and every datum attached to it that the settings let through, each of which can be browsed in turn.
- **Extensions:**
  - **UC24.1** (assumed) The store holds no such datum, or nothing has the alias: the person is told so (E605).
    <!-- ail -->
  - **UC24.2** (induced) More is attached than fits in one part: the first part is shown, and the page says that there is more (E606).
    <!-- ail sdd.from: store#K21 -->
  - **UC24.3** (induced) The datum was erased or dropped: it is shown as such (E607).
    <!-- ail sdd.from: dna-spec -->

### **UC25** (induced) — Move through time and see the state change (A10.1, A11.2, A8.1)
<!-- ail sdd.from: issue; sdd.serves: store#{A10.1, A11.2, A8.1} -->

- **Trigger:** a person wants to know what held, or what was believed, at another moment, or counting others or in another scope.
- **Entry node:** `S`
- **Entry points:** the GUI.
- **Inputs:** the view in use, and any of the four settings: recorded by, world time, scope, and who counts.
- **Success:** the same datum or list with the new settings, and each field shown whose state differs is marked.
- **Extensions:**
  - **UC25.1** (induced) DNA refuses the settings, such as a moment later than now: the person is told why, beside the setting (E615).
    <!-- ail sdd.from: ask#{UC7.1, UC7.2} -->
  - **UC25.2** (assumed) No view is named: the person chooses one, or is told that there is none (E616, E631).
    <!-- ail sdd.from: store#UC2.3; sdd.decided-by: decisions#{D221, D176} -->

### **UC26** (induced) — Watch new datums arrive (A5.2, A8.1)
<!-- ail sdd.from: issue; sdd.serves: store#{A5.2, A8.1} -->

- **Trigger:** a person wants to see what is happening in the store.
- **Entry node:** `N`
- **Entry points:** the GUI.
- **Inputs:** none, or a place farther back.
- **Success:** the newest changes first, each new one as it comes, and the earlier ones on request.
- **Extensions:**
  - **UC26.1** (assumed) The person is reading farther down when a change comes: the page does not move, and says how many are new (E618).
    <!-- ail -->
  - **UC26.2** (induced) The store holds no change: the person is told so (E620).
    <!-- ail sdd.from: follow#UC16.2 -->

### **UC27** (induced) — Read a thread and post in it (A5.4, A5.5, A8.1)
<!-- ail sdd.from: issue; sdd.serves: store#{A5.4, A5.5, A8.1} -->

- **Trigger:** a person wants to follow what agents say to each other, and to answer or direct them.
- **Entry node:** `T` for a thread (K30), and `M` for a message to post.
- **Entry points:** the GUI.
- **Inputs:** the thread; for a post, the text, who the person is, and whether it is a direction (K31).
- **Success:** the thread in order and kept current, with the message of the person in it, recorded as said by that person.
- **Extensions:**
  - **UC27.1** (assumed) The person has not said who they are: they are asked before anything is posted (E623).
    <!-- ail -->
  - **UC27.2** (assumed) The post is refused: the text stays, with the cause (E624).
    <!-- ail -->
  - **UC27.3** (induced) The answer to the post is lost: the text stays, and the person is told that it is not known whether it was posted (E625).
    <!-- ail sdd.from: store#UC1.2 -->
  - **UC27.4** (induced) The page would not show the post, because it is of the past or does not count its author: the person is told before posting (E626).
    <!-- ail sdd.from: dna-spec -->
  - **UC27.5** (assumed) The store has no thread: the person is told so (E632).
    <!-- ail -->
  - **UC27.6** (assumed) The store has no view, or none is chosen: the person is told that one is needed (E633).
    <!-- ail sdd.decided-by: decisions#{D221, D176} -->

### **UC28** (assumed) — Use the GUI without a mouse, in a narrow window, or in the dark (A6.1, A8.1)
<!-- ail sdd.serves: store#{A6.1, A8.1} -->

- **Trigger:** a person cannot or does not want to use a mouse, colour, a wide window, or a bright page.
- **Entry node:** `U`
- **Entry points:** the GUI.
- **Inputs:** the keys of the person, the width of the window, and light or dark.
- **Success:** everything UC23 to UC27 and UC33 offer can be read and done.
- **Extensions:** none, UC23 to UC27 and UC33 hold every path that misses the goal.

### **UC33** (assumed) — See what waits for me, and clear it (A5.4, A5.5, A8.1)
<!-- ail sdd.serves: store#{A5.4, A5.5, A8.1} -->

- **Trigger:** a person comes back to the store and wants to know what needs them.
- **Entry node:** `W`
- **Entry points:** the GUI.
- **Inputs:** who the person is; for an answer, its text.
- **Success:** the messages that wait for the person (K36) come first, then the threads with messages they have not read, and what they answer, deal with, or mark as read leaves the list.
- **Extensions:**
  - **UC33.1** (assumed) The person has not said who they are: they are asked first (E634).
    <!-- ail -->
  - **UC33.2** (assumed) Nothing waits and everything is read: the person is told so (E636).
    <!-- ail -->
  - **UC33.3** (assumed) DNA refuses the answer or the mark, or its answer is lost: the text stays, and the person is told what happened (E639).
    <!-- ail sdd.from: store#UC1.2 -->
  - **UC33.4** (assumed) The store has no view, or none is chosen: the person is told that one is needed (E640).
    <!-- ail sdd.decided-by: decisions#{D221, D176} -->

## Decision graph

```mermaid
flowchart TD
  D([A person opens the GUI])
  D -->|E600: a browser can be started, and the person did not ask for none| d1[The GUI, with nothing to sign in to]
  D -->|E601: no browser can be started| d2[Told so, with an address that opens it once]
  D -->|E602: opened without the key| d3[Nothing of the store, and what to do instead]
  D -->|E603: DNA stops while it is open| d4[Told so, and what is shown is marked as not current]
  D -->|E893: the person asks for no browser| d5[An address that opens it once]
  D -->|E894: what is given as a page has no number sign| d6[Not understood]
  B([A datum that a person names or picks])
  B -->|E604: the store holds it| b1[Shown as it was captured, with its recording]
  B -->|E605: the store holds none| b2[Told so]
  B -->|E606: more is attached than one part holds| b3[The first part, and that there is more]
  B -->|E607: it was erased or dropped| b4[Shown as erased or dropped]
  A([A datum attached to it])
  A -->|E608: counted, and not corrected| a1[Shown]
  A -->|E609: corrected or removed| a2[Shown as corrected or as removed, with what corrected or removed it]
  F([A field of a thing])
  F -->|E610: one fact is left| f1[Its value, who said it, and when]
  F -->|E611: several facts are left| f2[All of them, as a disagreement where a rule expects one]
  F -->|E612: in doubt, unplaced, no total, or a rule that cannot be used| f3[Said beside the field]
  F -->|E613: history was dropped| f4[Said beside the field]
  S([A person changes a setting])
  S -->|E614: the settings can be met| s1[The page and its address follow]
  S -->|E615: DNA refuses them| s2[The cause, beside the setting]
  S -->|E616: no view is named, and the store has one or more| s3[The person chooses one]
  S -->|E631: the store has no view| s5[Told so, and datums and changes are shown as they were captured]
  N([A person watches the store])
  N -->|E617: a change comes, and the person is at the newest| n1[Shown first]
  N -->|E618: a change comes, and the person is farther down| n2[Counted, and the page does not move]
  N -->|E619: the person asks for earlier ones| n3[The next part, back to the beginning]
  N -->|E620: there is no change| n4[Told so]
  T([A thread])
  T -->|E621: it is opened| t1[Its messages in order, at the newest]
  T -->|E632: the store has none| t2[Told so, and what makes a thread]
  T -->|E633: the store has no view, or none is chosen| t3[Told that one is needed, and nothing can be posted]
  M([A message to post])
  M -->|E622: the author is chosen, and DNA keeps it| m1[In the thread, as said by that person]
  M -->|E623: no author is chosen| m2[Asked who they are, and nothing posted]
  M -->|E624: DNA refuses it| m3[The text stays, with the cause]
  M -->|E625: the answer is lost| m4[The text stays, and the result is not known]
  M -->|E626: the page would not show it| m5[Told before posting]
  W([A person opens the inbox])
  W -->|E634: no person is chosen| w1[Asked who they are]
  W -->|E635: a message waits for the person, or a thread has unread messages| w2[What waits, then what is unread]
  W -->|E636: nothing waits, and nothing is unread| w3[Told so]
  W -->|E637: the person answers or deals with a message that waits| w4[Kept, and gone from the inbox]
  W -->|E638: the person marks a thread as read| w5[Kept, and gone from the inbox until a new message comes]
  W -->|E639: DNA refuses it, or its answer is lost| w6[The text stays, with what happened]
  W -->|E640: the store has no view, or none is chosen| w7[Told that one is needed]
  U([A person uses the GUI])
  U -->|E627: by keyboard, or with a screen reader| u1[Everything can be reached, and is named]
  U -->|E628: in a narrow window| u2[Everything can be read and done]
  U -->|E629: in light or in dark| u3[Everything can be read]
```

## Criteria

### UC23

- **R600** (induced) One command opens the GUI of a store in the browser of the person, also when no service was running, and the person enters no key or password (E600).
  <!-- ail sdd.from: UC23, issue; sdd.decided-by: decisions#D32 -->
- **R601** (assumed) When no browser can be started, the command says so and gives an address that opens the GUI once, within 5 minutes. A second use of that address shows nothing of the store (E601).
  <!-- ail sdd.from: UC23 -->
- **R974** (assumed) Asked for no browser, the command starts none, and gives the address that R601 describes, which leads to the page when one was given (E893).
  <!-- ail sdd.from: UC23 -->
- **R975** (assumed) The command can be given the address of a page, and then opens the GUI at that page. Only what follows its `#` counts, and an address with no `#` is refused as not understood (E600, E894).
  <!-- ail sdd.from: UC23 -->
- **R602** (assumed) The key (K28) is in no address that the browser asks for, shows, or keeps in its history, in no log, and in no arguments of a process that another user of the machine can list (E600, E602).
  <!-- ail sdd.from: UC23 -->
- **R603** (assumed) The GUI opened without the key shows nothing that the store holds, and says how to open it (E602).
  <!-- ail sdd.from: UC23 -->
- **R604** (induced) The GUI sends no request to any machine other than its own, and works with no network (E600).
  <!-- ail sdd.from: UC23, store#N11 -->
- **R605** (assumed) A web page that DNA did not serve cannot show the GUI inside itself (E602).
  <!-- ail sdd.from: UC23 -->
- **R606** (assumed) When DNA stops, the GUI says within 10 seconds that it is not connected and that what it shows may be out of date, keeps showing it, and says how to open the GUI again (E603).
  <!-- ail sdd.from: UC23 -->

### UC24

- **R608** (induced) A person reaches a datum by typing its identity or an alias, and by picking it wherever the GUI shows it. An alias that leads to several datums shows all of them (E604). What a person looked for or opened last decides what is shown, also when nothing or several were found, and when the answer to something earlier comes later. The keyboard is not taken from a person who types in the search while a page is still being read.
  <!-- ail sdd.from: UC24, ask#UC10, issue -->
- **R609** (induced) A datum is shown with its identity, its content, each datum it connects with the role, and its recording: the author, the time, and, when given, the source and the reason (E604).
  <!-- ail sdd.from: UC24, issue, dna-spec -->
- **R1315** (assumed) The page of a datum, of a list, and of a view names the views that include it, as views#R1310 has it, each as a way to its page. When the view in use takes the datum out, the page says who did so and when (views#R1312) (E604).
  <!-- ail sdd.from: UC24; sdd.decided-by: decisions#{D261, D262} -->
- **R610** (induced) Each role, field, author, source, recording, correction, and membership that the GUI shows can be browsed as a datum itself (E604).
  <!-- ail sdd.from: UC24, dna-spec; sdd.decided-by: decisions#D1 -->
- **R611** (induced) A datum is shown with every datum that connects it and that the settings of the page let through, grouped by role (E608).
  <!-- ail sdd.from: UC24, issue, ask#R259 -->
- **R612** (induced) An attached datum that is corrected (K24) is shown as corrected, and leads to the datum that corrects it. One that was removed (ask#R1032), or withdrawn with nothing in its place, is shown as removed instead, with who removed it, and leads to the datum that removed it (E609).
  <!-- ail sdd.from: UC24, ask#R261; sdd.decided-by: decisions#D19 -->
- **R613** (induced) A thing is shown with its state: for each field, the value, who said it, and when (E610).
  <!-- ail sdd.from: UC24, ask#R201 -->
- **R614** (induced) When a field read as "current" has more than one fact left, all of them are shown, each with its author, and none is shown as the right one. They are shown as a disagreement only when a schema of the view sets a rule for the field (ask#R1020) (E611).
  <!-- ail sdd.from: UC24, ask#R237; sdd.decided-by: decisions#{D37, D147} -->
- **R615** (induced) A fact in doubt, a fact that is unplaced, a sum with no total, and a reading rule that could not be used are each shown as such, told apart from each other, and with the datum that is the cause where the answer names one (E612).
  <!-- ail sdd.from: UC24, ask#{R219, R220, R223, R224} -->
- **R616** (induced) An erased content is shown as erased, or as pending while the erasure is, and a dropped fact as dropped. A field whose history was dropped says so (E607, E613).
  <!-- ail sdd.from: UC24, forget#{R402, R407, R420}; sdd.decided-by: decisions#D25 -->
- **R617** (induced) No content, empty text, and erased content are shown so that each can be told from the others (E604, E607).
  <!-- ail sdd.from: UC24, capture#R111, forget#R402 -->
- **R618** (assumed) Every text that a store holds is shown as the characters that were captured. None of it runs, changes the page around it, or makes the browser send a request, whatever it holds (E604, E617, E621).
  <!-- ail sdd.from: UC24, UC26, UC27 -->
- **R619** (assumed) A text longer than 10,000 characters is shown in part, says that it is not whole, and is shown whole when the person asks (E604, E621).
  <!-- ail sdd.from: UC24, UC27 -->
- **R620** (assumed) When more than 100 datums are attached in one role, the first 100 are shown, the page says that there are more, and the person can go on to each next 100 (E606).
  <!-- ail sdd.from: UC24, store#K21, ask#{R270, R271, R275}; sdd.decided-by: decisions#D57 -->
- **R621** (assumed) On the reference machine (K13) at the expected scale (K12), 99 of every 100 pages show their first part within 1 second, also of a datum to which 1 million others are attached, of a thread of 1 million messages, and of the inbox when it looks at 50 threads, one of them of 1 million messages (E604, E606, E614, E617, E621, E635).
  <!-- ail sdd.from: UC24, UC25, UC26, UC27, UC33, store#{K12, K13, K21}, ask#R275, follow#R320; sdd.decided-by: decisions#D57 -->
- **R622** (assumed) A person who names a datum that the store does not hold, or an alias that nothing has, is told so, and the two are told apart (E605).
  <!-- ail sdd.from: UC24 -->
- **R664** (induced) Wherever the GUI names a datum, it shows what holds for its field `name`, all of them when several do; without a name, its own content; and without either, its identity. With no view, it shows its own content, else its identity (E604, E631).
  <!-- ail sdd.from: UC24, dna-spec; sdd.decided-by: decisions#D56 -->

### UC25

- **R623** (induced) Each page whose answer depends on them always shows the view in use and all four settings (recorded by, world time, scope, and who counts), those left at their default included, with what each default stands for (E614).
  <!-- ail sdd.from: UC24, UC25, UC26, UC27, UC33, dna-spec; sdd.decided-by: decisions#D2 -->
- **R624** (induced) A person can set the view in use and each of the four settings, and the page then gives the answer that a question with those settings gets (E614).
  <!-- ail sdd.from: UC25, issue, dna-spec; sdd.decided-by: decisions#D2 -->
- **R625** (induced) Recorded by can be set to a time, and, from any recording on the page, to that recording and to the moment before it (E614).
  <!-- ail sdd.from: UC25, ask#UC7 -->
- **R626** (induced) World time can be set to a date and, in a scope with a timeline of its own, to any point of that timeline, which are offered in its order (E614).
  <!-- ail sdd.from: UC25, ask#R234 -->
- **R627** (induced) After a setting is changed, each field on the page whose state differs from the page before it is marked, and so is each field that appeared or is gone (E614).
  <!-- ail sdd.from: UC25, issue -->
- **R628** (assumed) A page with recorded by set to a past moment is marked as a page of the past, and one action leads back to now (E614).
  <!-- ail sdd.from: UC25 -->
- **R629** (assumed) The address names all that decides the page (K29). Reloading the page, or opening its address with the same open GUI, shows the same page with the same settings, and going back in the browser shows the page before it (E614).
  <!-- ail sdd.from: UC25 -->
- **R630** (assumed) The command that opens the GUI takes the address of a page and shows that page, also when the service that gave the address has stopped (E600, E614).
  <!-- ail sdd.from: UC25, UC23 -->
- **R631** (induced) When DNA refuses a setting, the page shows the cause beside that setting, and shows no answer as if it were for the refused settings (E615).
  <!-- ail sdd.from: UC25, ask#{R235, R236} -->
- **R632** (assumed) An address that names a setting the GUI does not know, or a value that cannot be read, is shown as such, and is not answered as if the setting were left out. An address of a page that the GUI does not have says that there is no such page (E615).
  <!-- ail sdd.from: UC25 -->
- **R633** (assumed) When an address names no view, the person chooses one, also when the store has only one (E616).
  <!-- ail sdd.from: UC25, store#R16; sdd.decided-by: decisions#{D221, D176} -->
- **R665** (assumed) In a store with no view, a datum is shown as it was captured, with its recording, and so are the changes. What is attached to the datum and its state are not shown, and the page says that these need a view and how to set one up. A person who types an alias is told the same (E631).
  <!-- ail sdd.from: UC25, UC24, UC26, store#R16 -->

### UC26

- **R634** (induced) The page of changes shows the newest first, each with its kind (a capture, an erasure, or a drop), its author, its time, and its datums (E617).
  <!-- ail sdd.from: UC26, issue, follow#UC16 -->
- **R635** (induced) While the person is at the newest change, each change is shown within 2 seconds after DNA told its actor that it is kept, with nothing asked of the person (E617).
  <!-- ail sdd.from: UC26, issue, follow#R310 -->
- **R636** (assumed) While the person is reading farther down, a new change moves nothing on the page. The page says how many are new, and one action leads to them (E618).
  <!-- ail sdd.from: UC26 -->
- **R637** (induced) The person can go back from the newest change to the first one the store holds, part by part, with none left out and none shown twice, also while new ones arrive (E619).
  <!-- ail sdd.from: UC26, follow#R315 -->
- **R638** (induced) After the machine slept or the line to DNA was cut, the page has no silent gap: it shows every change between the oldest and the newest it shows, or says where some are left out (E617).
  <!-- ail sdd.from: UC26, follow#R301 -->
- **R639** (assumed) A capture of more than 20 datums is shown with the first 20 and the number of them all, and leads to the datum of its recording, whose page shows them as what it connects (R609): the first 20, and all of them when the person asks (E617).
  <!-- ail sdd.from: UC26 -->
- **R973** (assumed) The page of changes gives every change of the store, whatever the settings are. A person can choose the view in use there and no other setting, so R623 to R628 do not apply to the others. The page follows the store as R635 to R637 say, and R640 does not apply to it. Content that is erased or dropped leaves the page within 2 seconds, also while the person is reading farther down, where R636 moves nothing else (E617).
  <!-- ail sdd.from: UC26 -->
- **R640** (induced) A page with recorded by left at now shows the effect of a change within 2 seconds after it is kept. A page with world time left at the present shows it within 2 seconds when a fact reaches its start or its end. Any other page changes only when something it shows is erased or dropped (E614, E617, E621).
  <!-- ail sdd.from: UC24, UC25, UC26, UC27, dna-spec, follow#R310; sdd.decided-by: decisions#D2 -->
- **R641** (induced) A store with no change says that nothing has been captured, which can be told from a page that is still loading or has failed (E620).
  <!-- ail sdd.from: UC26, follow#UC16.2 -->

### UC27

- **R642** (induced) A person can list the threads (K30), the one that gained a member most recently first, and open each. A set that is not a thread, such as a timeline whose points have no text, is not listed. The first 50 are listed, and the person can go on to 50 more each time. The list counts only memberships and facts that the settings of the page count (E621).
  <!-- ail sdd.from: UC27, issue, ask#R243 -->
- **R643** (induced) A thread is shown with its messages in the order of the set, each with its text, its author, and its time, and opens at the newest message (E621).
  <!-- ail sdd.from: UC27, issue, ask#R246 -->
- **R644** (assumed) A thread of more than 100 messages opens with the newest 100, and the person can go back to the first, part by part (E621).
  <!-- ail sdd.from: UC27, store#K21, ask#{R269, R271, R275}; sdd.decided-by: decisions#D57 -->
- **R1287** (assumed) Wherever the GUI lists the members of a set, such as the messages of a thread, and some are left out because they are not seen in the view (ask#R1286), the page says so, also when it shows none (E621).
  <!-- ail sdd.from: UC27, ask#R1286; sdd.decided-by: decisions#D221 -->
- **R645** (assumed) The text of a message is shown from its field `text`, or, when it has no such fact, from its own content. When several facts hold for that field, all of them are shown, each with its author, and as a disagreement only as R614 says (E621).
  <!-- ail sdd.from: UC27, store#Q6, dna-spec; sdd.decided-by: decisions#{D21, D56, D147} -->
- **R646** (induced) A message whose text was replaced shows the text that holds, is marked as edited, and leads to the earlier texts (E621).
  <!-- ail sdd.from: UC27, ask#R249; sdd.decided-by: decisions#D21 -->
- **R647** (induced) A message that a person posts is recorded as said by the person they chose to be, and by nobody else (E622).
  <!-- ail sdd.from: UC27, store#A8.1 -->
- **R648** (assumed) Before the first post a person chooses who they are: an author the store holds, or a name. A name or an alias stands for the one that a post by it would have as its author (capture#R1403), so it makes somebody new only when nobody has it. That holds for all that the person then does in the GUI: to post, to answer, and to mark a thread as read. Until then nothing is posted. The choice is kept in that browser, is always shown beside the place to type, and can be changed. A text that is empty or that holds a `/` is never taken as a new name, and neither is a word of the starting vocabulary (store#R27). A person who chooses such a word, or a name that DNA refuses for a post, such as one that several have, is told so at once, and nothing is posted, marked or captured under it (E623).
  <!-- ail sdd.from: UC27 -->
- **R649** (induced) A posted message comes after every message the thread held when it was posted (E622).
  <!-- ail sdd.from: UC27, ask#{R246, R247} -->
- **R650** (induced) The text of a posted message is a fact about the message in the field `text` of the starting vocabulary (E622).
  <!-- ail sdd.from: UC27, store#Q6, dna-spec; sdd.decided-by: decisions#{D21, D56} -->
- **R652** (induced) A person can post a message as a direction (K31). Every reader of the store can then tell it from a message that is none, and the thread shows it as one (E622).
  <!-- ail sdd.from: UC27, store#{A5.5, A8.1} -->
- **R653** (assumed) Posting once makes one message, however often the person presses the control before the answer comes (E622).
  <!-- ail sdd.from: UC27, capture#R102 -->
- **R654** (induced) When a post is refused, or its result is not known, the text stays where it was typed with what happened, and the GUI does not send it again by itself (E624, E625).
  <!-- ail sdd.from: UC27, store#R5 -->
- **R655** (assumed) In a page of the past, or one that asks about more than one scope, the person is told why nothing can be posted there, and one action leads to a page where it can. The facts in no scope count as one scope when a page asks for them beside another (E626).
  <!-- ail sdd.from: UC27 -->
- **R656** (induced) A message posted in a page that names one scope is claimed in that scope, and one posted in a page with no scope is claimed in none (E622).
  <!-- ail sdd.from: UC27, dna-spec; sdd.decided-by: decisions#D20 -->
- **R657** (induced) When the settings do not count the chosen author, the person is told before posting that this page will not show the message (E626).
  <!-- ail sdd.from: UC27, dna-spec; sdd.decided-by: decisions#D19 -->
- **R658** (induced) Text typed and not posted stays as it is while new messages arrive, and is not in the store (E621, E622).
  <!-- ail sdd.from: UC27, store#N17; sdd.decided-by: decisions#D36 -->
- **R666** (assumed) When no set is a thread to list (R642), the list of threads says that there is none, and says that a set becomes a thread when a message with a text is made a member of it (E632).
  <!-- ail sdd.from: UC27 -->
- **R667** (assumed) With no view to ask with, no threads are listed and nothing can be posted. The page says that a view is needed and how to choose one or set one up, and does not say that there are no threads (E633).
  <!-- ail sdd.from: UC27, store#R16 -->

### UC28

- **R659** (assumed) Every action of the GUI can be done with the keyboard alone, in the order the page is read, and the place of the keyboard can always be seen (E627).
  <!-- ail sdd.from: UC28, UC24, UC25, UC26, UC27, UC33 -->
- **R660** (assumed) Every control, and every mark such as erased, corrected, or in doubt, has a name in text, so none is told by colour or shape alone, and a new change or message is announced to a screen reader (E627).
  <!-- ail sdd.from: UC28, UC24, UC25, UC26, UC27, UC33 -->
- **R661** (assumed) In a window 320 pixels wide everything can be read and done, with no scrolling sideways other than inside a long text or a table (E628).
  <!-- ail sdd.from: UC28, UC24, UC25, UC26, UC27, UC33 -->
- **R662** (assumed) The GUI follows the light or dark setting of the machine, and the person can choose the other one (E629).
  <!-- ail sdd.from: UC28, UC24, UC25, UC26, UC27, UC33 -->
- **R663** (assumed) In light and in dark, text stands out from what is behind it by a contrast of at least 4.5 to 1 (E629).
  <!-- ail sdd.from: UC28, UC24, UC25, UC26, UC27, UC33 -->

### UC33

- **R668** (assumed) When a message is posted, through any entry point, its author can name the people it waits for (K36), each an author that the store holds. The message and its waits are kept together or not at all, and the thread shows for whom a message still waits. In a page of the GUI that names a scope nobody can be named, because the inbox does not show the waits of a scope (R675), and the page says so (E622, E635).
  <!-- ail sdd.from: UC33, store#A5.5; sdd.decided-by: decisions#D89 -->
- **R669** (assumed) A person sees every message that waits for them in no scope (K36), the one whose wait was recorded first coming first, each with its text, its author, its time, and the threads it is in. A message is shown once, however many of its waits name the person. Of more than 50, the first 50 are shown, and that there are more (E635).
  <!-- ail sdd.from: UC33; sdd.decided-by: decisions#D89 -->
- **R670** (assumed) After what waits, a person sees which of the first 50 threads that R642 lists hold messages unread for them (K37), in that order, and how many. A count that reaches 100 is given as 100 or more, and the inbox says when there are more than 50 threads (E635).
  <!-- ail sdd.from: UC33; sdd.decided-by: decisions#D89 -->
- **R671** (assumed) A person can answer a message that waits for them, in the inbox and in a thread that holds it. The answer says which message it answers, is posted in the thread of that message as any message is (R647, R649, R650, R653), and the message no longer waits for that person. It still waits for every other person it waited for. In the inbox, with the message in several threads the person chooses the one that the answer goes to, and with it in none the answer is in no set. A message posted in a thread without choosing one to answer answers none (E637).
  <!-- ail sdd.from: UC33, store#A5.5; sdd.decided-by: decisions#{D89, D124} -->
- **R672** (assumed) A person can deal, in the inbox, with a message that waits for them without an answer. It then no longer waits for that person, however many of its waits name them, and still waits for every other person it waited for (E637).
  <!-- ail sdd.from: UC33; sdd.decided-by: decisions#D89 -->
- **R673** (assumed) A person can mark a thread as read, in the inbox and in the thread, up to the last message that the thread had when what the page shows was answered, also when the count shown is 100 or more. A message that came later stays unread. In a thread with no person chosen, the person is asked first, as R648 asks, and in a page where nothing can be posted (R655), or one that names a scope, nothing can be marked, and the page says why (E638).
  <!-- ail sdd.from: UC33; sdd.decided-by: decisions#D89 -->
- **R674** (assumed) Looking at the inbox, a thread, or a datum captures nothing. Only what a person does with a control of R671 to R673 or posts is captured, as said by that person (E635, E638).
  <!-- ail sdd.from: UC33; sdd.decided-by: decisions#D89 -->
- **R675** (assumed) The inbox follows the store as R640 asks, and asks about now and about the facts in no scope, in the view in use. The person can choose the view in use there and no other setting, so R623 to R628 do not apply to it, and the page says what it asks with (E635).
  <!-- ail sdd.from: UC33; sdd.decided-by: decisions#{D89, D221} -->
- **R676** (assumed) Until a person says who they are, as R648 asks, the inbox asks for that and says nothing about what waits. Who the inbox is for is always shown, and can be changed there (E634).
  <!-- ail sdd.from: UC33; sdd.decided-by: decisions#D89 -->
- **R677** (assumed) When nothing waits and nothing is unread in the threads that the inbox looked at, it says so, which can be told from a page that is still loading or has failed (E636).
  <!-- ail sdd.from: UC33; sdd.decided-by: decisions#D89 -->
- **R678** (assumed) When DNA refuses an answer or a mark, or its result is not known, the inbox keeps the text and the message, says what happened, and does not send it again by itself (E639).
  <!-- ail sdd.from: UC33; sdd.decided-by: decisions#D89 -->
- **R679** (assumed) With no view to ask with, the inbox says that one is needed and how to choose one or set one up, and does not say that nothing waits (E640).
  <!-- ail sdd.from: UC33, store#R16; sdd.decided-by: decisions#D89 -->

## Open questions

None open. The questions about this capability are in the parent, so the owner finds them in one place.
