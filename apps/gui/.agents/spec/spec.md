---
metadata:
  ail: "1.0"
  ail.imports.dna: https://github.com/cyberuni/dna/issues
---

# DNA GUI

(derived) A person manages all that their DNA store holds, in a browser.
<!-- ail sdd.from: https://github.com/cyberuni/dna/issues/107 -->

## What

The GUI is a web page on the person's own machine. It does what the commands of DNA do, for a person.

The GUI gets and changes everything by asking DNA. UC13 says what it gives and takes. Today a sample in the browser answers in DNA's place.

A criterion that ends with "Waits for DNA" holds only when DNA can give what it names. The sample stands in for it until then.

| ID | What DNA must give first |
| --- | --- |
| DN1 | The id of a removal, when a removed thing is shown |
| DN2 | A backup with no file named, and a restore of one by the name `store show` lists |
| DN3 | The exact number in all, also above 100,000, for each page of the newest, a search, a list and the log |
| DN4 | Where the page before starts, so that a person can go back |
| DN8 | Telling whether a thing is a list, also one with no items |
| DN9 | Removing a list or a view, and a command that brings it back |
| DN10 | `dna gui --code`, and the service checking the code |
| DN11 | The views, with who made each and whom it includes, for one person |

DN1, DN2, DN10 and DN11 are the needs N1, N2, N10 and N11 of the design of the draft. DN3, DN4, DN8 and DN9 differ from N3, N4, N8 and N9. The other needs belong to what is Later. N alone labels a non-goal.

What each command does is settled at the commands (see References). This spec says what each request takes and gives, and what the GUI needs beyond them.

### Later

Left out of the first GUI. None of these has a criterion.

- Search by field=value and field=@name, search of history, and finding what needs another look or was worked out from a thing.
- One row among the newest for the many things that one command added.
- Saying that another thing already has the name, offering choices for an unclear `@` or item name, and refusing a link in name and text.
- Recording and showing what a thing or a fact was worked out from, and whether it needs another look.
- History on the page of a thing: what became of each fact, planned facts, and dates from which a fact holds.
- Aliases: showing, adding, changing and removing them.
- Paging through what links to a thing, and saying who made each link.
- Erasing one fact.
- Putting a thing on a list from its page.
- Ordering a list by a field, reversed, seeing what was taken off, moving before another item, and moving to another list.
- Bringing back a removed list or view in the GUI, and seeing removed views and who used to be included.
- Reading what anyone or one person recorded, and remembering who was acting.
- A maker including themself in a view that does not include them.
- Making a view from the GUI when no view includes the one acting.
- Narrowing the log by who and since when, and hearing of changes made elsewhere.
- The state of the service.
- Numbers, and true or false, as values.
- A phone layout, choosing light or dark, and a key that jumps to search.

## Key terms

- **K1** (derived) **thing**: one datum that the person knows by its name. A note is a thing with a longer text, which is the fact in the field `text`, read and changed as any fact.
  <!-- ail sdd.from: ae3e2f2 -->
- **K2** (derived) **fact**: one field and one value that somebody said about a thing, such as city and Rome. The name is one too.
  <!-- ail sdd.from: ae3e2f2 -->
- **K3** (derived) **link**: a value that is another thing. The person writes it with `@` first.
  <!-- ail sdd.from: ae3e2f2 -->
- **K4** (derived) **view**: chosen people and agents whose records are read. It is made by one of them or by somebody else.
  <!-- ail sdd.from: ae3e2f2 -->
- **K5** (derived) **acting as**: the one whose name goes on what is recorded. It is not a login.
  <!-- ail sdd.from: ae3e2f2 -->
- **K6** (derived) **code of the terminal**: 6 letters and digits that only the person's own terminal shows, for one action.
  <!-- ail sdd.from: ae3e2f2 -->

## Goals

- **G1** (derived) The person finds, reads and changes what DNA holds without typing a command.
  <!-- ail sdd.from: dna#107 -->
- **G2** (derived) Nothing is lost by accident: what cannot be undone says so first and asks again.
  <!-- ail sdd.from: ae3e2f2 -->
- **G3** (derived) The GUI can be connected to DNA without changing a page.
  <!-- ail sdd.from: dna#107 -->

## Non-goals

- **N1** (decided) Login and rights. Anybody who opens the page may act as anybody in it.
  <!-- ail sdd.from: dna#107 -->
- **N2** (derived) Use from another machine. DNA's service answers only on this machine.
  <!-- ail sdd.from: ae3e2f2 -->
- **N3** (accepted) Choosing where a backup file goes, or restoring from a file of the person's choice. The command does that.
  <!-- ail sdd.from: dna#107 -->
- **N4** (assumed) Updating DNA, starting and stopping the service, serving agents, and raw requests. They stay on the command line. (Q4, assumed)
  <!-- ail -->
- **N5** (derived) Keeping data in the GUI. It asks DNA each time. The browser may remember which views were used, and nothing that DNA holds.
  <!-- ail sdd.from: ae3e2f2 -->

## Actors

- **A1** (derived) The person who keeps the store. They want to see and change what it holds.
  <!-- ail sdd.from: dna#107 -->
- **A2** (derived) The builder who connects the GUI to DNA. They want to do it without changing a page.
  <!-- ail sdd.from: dna#107 -->

## Use cases

### **UC1** (derived) — Find what DNA holds (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) The person looks for a thing or a note.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) The start page, and the search box of every page
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) Words
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) The person opens the one they meant.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC1.1** (derived) Nothing fits.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC1.2** (derived) There is more than one page.
    <!-- ail sdd.from: ae3e2f2 -->

### **UC2** (derived) — Add a thing or a note (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) The person has something new to keep.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) The start page
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) A name and facts
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) It is recorded and shown.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC2.1** (derived) No name is given.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC2.3** (derived) A link leads to nothing, or to several.
    <!-- ail sdd.from: ae3e2f2 -->

### **UC3** (derived) — Read one thing (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) The person opens a thing.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) A link to it from any page
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) Which thing
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) The person sees all that the view reads about it.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC3.1** (derived) It was removed.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC3.2** (derived) It was erased.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC3.4** (derived) There is no such thing, or the view in use reads nothing about it.
    <!-- ail sdd.from: ae3e2f2 -->

### **UC4** (derived) — Change what a thing says (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) Something is new or wrong.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) The page of the thing
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) A value or a name
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) The page shows the new state at once.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC4.1** (derived) DNA refuses.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC4.2** (derived) The person only looks: the view does not include them.
    <!-- ail sdd.from: ae3e2f2 -->

### **UC5** (derived) — Take a thing or a fact away (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) Something should no longer turn up, or must be deleted.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) The page of the thing
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) What to remove or erase, and a confirmation
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) It is gone as far as the person chose.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC5.1** (derived) The person wants a removed thing back.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC5.2** (derived) The confirmation is wrong.
    <!-- ail sdd.from: ae3e2f2 -->

### **UC6** (derived) — Keep lists (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) The person collects things in order.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) The Lists page, one list, and the page of a thing
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) A list, items, and places
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) The list holds what the person put there, in their order.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC6.1** (derived) An item is already on the list.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC6.2** (derived) A list is very long.
    <!-- ail sdd.from: ae3e2f2 -->

### **UC7** (derived) — Choose who I am and which view (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) The person wants another viewpoint.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) The top of every page
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) A person or agent, and a view
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) Each page shows what that viewpoint reads, and records carry that name.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC7.1** (derived) The chosen one does not see the view in use.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC7.2** (derived) The view does not include the chosen one.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC7.4** (derived) The one acting sees no view.
    <!-- ail sdd.from: ae3e2f2 -->

### **UC8** (derived) — Change views (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) Whom a view includes should change.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) The Views page
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) A view and who to include or exclude
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) The view includes whom the person chose.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC8.1** (derived) DNA refuses the change.
    <!-- ail sdd.from: ae3e2f2 -->

### **UC9** (derived) — See what happened (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) The person asks who did what.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) The Log page
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) About which thing
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) The person sees the steps, newest first.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC9.2** (derived) The log cannot be read, as in UC13.2.
    <!-- ail sdd.from: ae3e2f2 -->

### **UC10** (derived) — Keep the store safe (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) The person wants a copy, a check, or an older state.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) The Store page
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) A backup to restore, and a confirmation
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) The store is checked, copied or restored.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC10.1** (derived) A restore would lose what was recorded since.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC10.2** (derived) The confirmation is wrong.
    <!-- ail sdd.from: ae3e2f2 -->

### **UC11** (derived) — Start a new store (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) The person opens the GUI on an empty store.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) Any page
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) Their name
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) They have a view and can record.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC11.1** (derived) No name is given.
    <!-- ail sdd.from: ae3e2f2 -->

### **UC12** (derived) — Use it without a mouse or without seeing it (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) The person uses a keyboard or a screen reader.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) Every page
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) Keys
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) Every task can be done.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions (derived) extensions: none, it is the same pages and tasks
  <!-- ail sdd.from: ae3e2f2 -->

### **UC13** (derived) — Connect the GUI to DNA (A2)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) The sample is to be replaced by DNA.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) Each request the GUI makes
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) What each request takes and gives
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) Every page works against DNA unchanged.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC13.1** (derived) DNA refuses a request.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC13.2** (derived) DNA cannot be reached, or a read fails.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC13.3** (derived) A change gets no answer.
    <!-- ail sdd.from: ae3e2f2 -->

## Criteria

### UC1

- **R1** (derived) The start page shows the newest things and notes that the view reads, newest first, a page at a time, each with its name, up to 3 of its facts to tell it apart, and when it was added.
  <!-- ail sdd.from: UC1, ae3e2f2 -->
- **R2** (derived) A search from any page shows what has all the words. Those with the words in the name or an alias come before those with them only in a fact.
  <!-- ail sdd.from: UC1, ae3e2f2 -->
- **R5** (derived) On the newest, a search, a list and the log, the page says which rows it shows and of exactly how many, and the person can go on and back. Waits for DNA: DN3, DN4.
  <!-- ail sdd.from: UC1, ae3e2f2, UC6, UC9 -->
- **R6** (derived) When nothing fits, the page says so and offers to add it.
  <!-- ail sdd.from: UC1, ae3e2f2 -->
- **R96** (derived) The answer to a read that arrives after a newer one was asked never replaces what the newer one gave.
  <!-- ail sdd.from: UC1, UC7, dna#114 -->

### UC2

- **R8** (derived) The person adds a thing with a name and any number of facts. All of it is recorded, or none. The page then shows the new thing.
  <!-- ail sdd.from: UC2, ae3e2f2 -->
- **R9** (derived) A name that is empty or only spaces is refused, a fact needs a field and a value, and the page says why.
  <!-- ail sdd.from: UC2, ae3e2f2, UC4 -->
- **R11** (derived) A value that starts with `@` links to the thing with that id, alias or name. When none or several fit, nothing is recorded, and the page says why.
  <!-- ail sdd.from: UC2, ae3e2f2, UC4 -->

### UC3

- **R14** (derived) The page of a thing shows its name, facts with who said each and when, who added it and when, and its id. Several values of one field all show, with who said each.
  <!-- ail sdd.from: UC3, ae3e2f2 -->
- **R16** (derived) The page shows what links to the thing, by which field, and which lists hold it.
  <!-- ail sdd.from: UC3, ae3e2f2 -->
- **R18** (derived) A removed thing says who removed it and when. An erased thing says who erased it and when, keeps its id, and shows nothing that it said.
  <!-- ail sdd.from: UC3, ae3e2f2 -->
- **R19** (derived) A thing that is a list leads to its items, and is removed only from there. Waits for DNA: DN8.
  <!-- ail sdd.from: UC3, ae3e2f2 -->
- **R94** (derived) The page of an id that names nothing says so. The page of a thing about which the view in use reads no fact says that.
  <!-- ail sdd.from: UC3, ae3e2f2 -->

### UC4

- **R20** (derived) The person adds one more value to a field. The other values stay.
  <!-- ail sdd.from: UC4, ae3e2f2 -->
- **R21** (derived) The person changes a value that holds, or corrects one that was never right. The log tells the two apart.
  <!-- ail sdd.from: UC4, ae3e2f2 -->
- **R22** (derived) The person removes a fact. It no longer holds, and it stays recorded. To have it back, the person adds it again.
  <!-- ail sdd.from: UC4, ae3e2f2, UC5 -->
- **R23** (derived) The person renames a thing.
  <!-- ail sdd.from: UC4, ae3e2f2 -->
- **R24** (derived) After a change, every part of the GUI that shows the thing shows the new state, with no reload.
  <!-- ail sdd.from: UC4, ae3e2f2, UC5, UC6, UC8 -->
- **R25** (derived) When DNA refuses a change, the page says why in words, and nothing is recorded.
  <!-- ail sdd.from: UC4, ae3e2f2, UC8 -->

### UC5

- **R26** (derived) Removing a thing that is not a list takes it out of the newest and of search, and one press brings it back. All stays recorded. An erased thing is not among the newest and not found by search either. Waits for DNA: DN1.
  <!-- ail sdd.from: UC5, ae3e2f2 -->
- **R27** (derived) Before erasing, the page says that it cannot be undone, what will be deleted, and what stays: the id, the copies that bring it back, and, when others recorded facts about it, how many, and that DNA may refuse to erase them.
  <!-- ail sdd.from: UC5, ae3e2f2 -->
- **R28** (accepted) Erasing a whole thing happens only with the code of the terminal (Q57). Waits for DNA: DN10.
  <!-- ail sdd.from: UC5, dna#107 -->
- **R30** (accepted) No answer from DNA to the page holds the code of the terminal. Waits for DNA: DN10.
  <!-- ail sdd.from: UC5, dna#107, UC10 -->
- **R79** (derived) A code of the terminal works once, for one action and for 5 minutes, and three wrong codes end it. Waits for DNA: DN10.
  <!-- ail sdd.from: UC5, ae3e2f2, UC10 -->

### UC6

- **R31** (derived) The person sees every list with its number of items, adds a list, and removes one. Removing a list leaves its items. Waits for DNA: DN3, DN8, DN9.
  <!-- ail sdd.from: UC6, ae3e2f2 -->
- **R32** (derived) The person adds an item by name, at the start or the end. A name that nobody has makes a new thing, and the page says so. An item already on the list is refused, and so is a name that several things have, and the list stays as it was.
  <!-- ail sdd.from: UC6, ae3e2f2 -->
- **R33** (derived) The person takes an item off a list.
  <!-- ail sdd.from: UC6, ae3e2f2 -->
- **R34** (derived) Items show in the order they were added, unless somebody placed them.
  <!-- ail sdd.from: UC6, ae3e2f2 -->
- **R35** (derived) The person moves an item one step, to the start or to the end.
  <!-- ail sdd.from: UC6, ae3e2f2 -->
- **R37** (derived) A list of 100,000 items shows one page at a time. To show it, and to search the store, the GUI asks DNA for no more than one page.
  <!-- ail sdd.from: UC6, ae3e2f2, UC1 -->
- **R38** (accepted) Every row of facts, of list items and of backups shows all its buttons at all times (Q59).
  <!-- ail sdd.from: UC6, dna#107, UC4, UC10 -->
- **R95** (assumed) Before a list or a view is removed, the page says that the GUI cannot bring it back yet, names the command that can, and asks the person to confirm. Without the confirmation nothing is removed. Waits for DNA: DN9.
  <!-- ail sdd.from: UC6, UC8, ae3e2f2 -->

### UC7

- **R39** (decided) Every page lets the person pick who they act as, and what is recorded after that carries that name.
  <!-- ail sdd.from: UC7, dna#107; sdd.decided-by: Council 2026-12-25 -->
- **R40** (decided) The person can switch between the views that the one acting made or that include them, and no other view is offered. Waits for DNA: DN11.
  <!-- ail sdd.from: UC7, dna#107; sdd.decided-by: Council 2026-12-25 -->
- **R41** (assumed) When the one acting does not see the view in use, the view changes to the one of theirs used last in this browser, else the first of theirs by name, and the page says so. The page always shows which view is in use. When they see no view, the page says so and asks who to act as. Waits for DNA: DN11.
  <!-- ail sdd.from: UC7, ae3e2f2 -->
- **R43** (derived) A view that does not include the one acting can be read and records nothing. The page says in one line that only somebody the view includes can change it, and offers no change to it. Waits for DNA: DN11.
  <!-- ail sdd.from: UC7, ae3e2f2 -->
- **R80** (derived) Those offered to act as are everyone who made a view or is included in one. Waits for DNA: DN11.
  <!-- ail sdd.from: UC7, ae3e2f2 -->

### UC8

- **R46** (derived) The person sees each view they made or that includes them, marked which, with whom it includes. Waits for DNA: DN11.
  <!-- ail sdd.from: UC8, ae3e2f2 -->
- **R47** (derived) The person includes somebody in a view, also a new one, or excludes somebody. What is read changes with it, and nothing recorded is deleted.
  <!-- ail sdd.from: UC8, ae3e2f2 -->
- **R48** (derived) The person adds a view, which starts from the view in use, and removes a view, which deletes nothing. The only view of a store cannot be removed, and the only one that a view includes cannot be excluded. Waits for DNA: DN9.
  <!-- ail sdd.from: UC8, ae3e2f2 -->

### UC9

- **R49** (derived) The log shows steps newest first, with when, who, what they did, about what, the field, the new value and the old one. The view does not limit it. The person can narrow it to one thing.
  <!-- ail sdd.from: UC9, ae3e2f2 -->

### UC10

- **R51** (derived) The Store page says how many datums the store holds, its size and its file. On demand it checks the store and says the result.
  <!-- ail sdd.from: UC10, ae3e2f2 -->
- **R52** (accepted) The person makes a backup with one press. The GUI names no file and writes and reads none outside DNA's own folder (Q56). Waits for DNA: DN2.
  <!-- ail sdd.from: UC10, dna#107 -->
- **R53** (derived) Before a restore, the page says how many steps would be lost, shows the latest ones, names what was erased since and would come back, and says that the store of now is kept. Waits for DNA: DN2.
  <!-- ail sdd.from: UC10, ae3e2f2 -->
- **R54** (accepted) A restore happens only with the code of the terminal (Q57). Waits for DNA: DN2, DN10.
  <!-- ail sdd.from: UC10, dna#107 -->
- **R85** (derived) When a backup or a restore fails or is refused, the page says why, and the store is as it was. Waits for DNA: DN2.
  <!-- ail sdd.from: UC10, ae3e2f2 -->

### UC11

- **R55** (derived) On a store with no view, the GUI asks the person's name before anything else, and refuses an empty one. Then they have a view that includes them, and the start page.
  <!-- ail sdd.from: UC11, ae3e2f2 -->

### UC12

- **R56** (derived) Every task can be done with the keyboard alone. The box that adds an item to a list and the box that includes somebody in a view offer the things that fit what is typed, and a new one when none has that name, chosen with the arrow keys and Enter.
  <!-- ail sdd.from: UC12, ae3e2f2, UC6, UC8 -->
- **R91** (derived) When a page is drawn, a screen reader is told its heading without the person moving, and the document title names the page. The keyboard moves to the new page only then, not while the old one still stands.
  <!-- ail sdd.from: UC12, dna#114 -->
- **R92** (derived) Text typed into the search field stays there and is searched for, also when a page is drawn while the person types.
  <!-- ail sdd.from: UC12, dna#114, UC1 -->

### UC13

- **R59** (derived) All that the GUI shows and changes goes through its requests to DNA. No page makes up what DNA holds, or keeps its own copy of it.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R60** (derived) Reading the newest, a search, one thing, the lists and one list takes the view. Reading the log, the views and the store takes no view.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R61** (derived) Each request that changes takes who is acting and the view, and DNA records it under that name or refuses it with words the page can show. The exceptions are making the first person, which takes only the new name, and backing up and restoring the store, which take neither.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R62** (derived) Asking for the newest, or searching, takes the words and where to go on. It gives rows of id, name, up to 3 facts, when added and whether a list, the number in all, and where the next and the previous page start. Waits for DNA: DN3, DN4, DN8.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R63** (derived) Showing one thing takes a thing by id, alias or name. It gives its id, name, facts, whether it is a list, who added it and when, the removal or erasure, and what links to it, with the field. Each fact comes with its id, field, value, the thing it links to, and who said it and when. A list that holds the thing is among what links to it. Waits for DNA: DN1, DN8.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R65** (derived) Adding a thing takes a name and facts, and gives the new thing's id and name. Removing a thing takes the thing, or its removal to undo it. Waits for DNA: DN1.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R66** (derived) Erasing a thing takes the thing, a confirmation and the code. Without the confirmation it deletes nothing and gives what it would delete and what would stay. Waits for DNA: DN10.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R67** (derived) Adding a fact takes a thing, a field and a value. Changing one takes the fact and a value, or a thing and its new name. Correcting one takes the fact and a value. Removing one takes the fact.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R69** (derived) Asking for the lists gives each list's id, name and number of items. Adding a list takes a name and gives the new list, and removing a list takes the list. Waits for DNA: DN3, DN8, DN9.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R70** (derived) Showing a list takes the list and where to go on. It gives the list's name, the items with their id, name, up to 3 facts and place, the number in all, and where the next and the previous page start. Waits for DNA: DN3, DN4.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R71** (derived) Changing what is on a list takes the list, items to add by id, alias or name, items to take off and a place, and gives the things it made. Moving an item takes the item, the list and a place in it.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R72** (derived) Asking for the views takes a person or agent, and gives the views that they made or that include them, or all views with none given. Each gives the view's name, who made it and whom it includes. Waits for DNA: DN11.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R73** (derived) Adding a view takes a name. Changing a view takes the view and whom to include and exclude. Removing a view takes the view. Waits for DNA: DN9.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R74** (derived) Asking for the log takes a thing and where to go on. It gives steps with their order, when, who, what was done, about what, field, value and old value, the number in all, and where the next and the previous page start. Waits for DNA: DN3, DN4.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R75** (derived) Making the first person takes a name and gives the new person, with the first view made.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R76** (derived) Asking about the store gives its file, its size, the number of datums, the backup folder and each backup's name, time, datums, size and whether a restore replaced it. Checking it gives whether it is whole, in words. Backing it up takes nothing and gives the backup made. Waits for DNA: DN2.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R77** (derived) Restoring takes a backup's name, a confirmation and the code. Without the confirmation it changes nothing and gives the steps that would be lost, the latest of them, and what would come back. Waits for DNA: DN2, DN10.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R89** (derived) Wherever a request gives a thing, a person or an agent, it gives its id with its name, so that two with one name can be told apart.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R93** (derived) When a read fails, or DNA cannot be reached for one, the page says why in words and shows no older answer in its place.
  <!-- ail sdd.from: UC13, ae3e2f2, UC1, UC3, UC6, UC7, UC8, UC9, UC10 -->
- **R97** (assumed) When a change gets no answer, the page says that it does not know whether it was recorded, keeps what was typed, and offers to look. Looking reads the page again.
  <!-- ail sdd.from: UC13, UC2, UC4, UC5, UC6, UC8, UC10, UC11 -->

## Open questions

- Q4: What stays on the command line? (a) Updating DNA, starting and stopping the service, serving agents and raw requests. (b) The GUI also does some of these. Recommended: (a). It is assumed.
- Q11: (kept open by the Council's choice) The last judge round found that What said the GUI never holds data of its own, against the views the browser remembers (N5, R41). It is mended in What and R59, and no judge has read the mend.

## References

Research: skipped, the GUI shows and changes what the commands already do, and the Council judged a working draft of it.

- This spec called the GUI the portal, and `dna gui` `dna open`, until [the rename](https://github.com/cyberuni/dna/pull/123) on 2026-12-26. The command itself is renamed apart from it. Quoted words and the design of the draft use the old names.
- The Council accepted the draft as the GUI wanted, on [the issue](https://github.com/cyberuni/dna/issues/107). Q62 "Is this the portal you want, so that the pod can write the proper spec from it?": "q62. ok".
- [The design of the draft](https://github.com/cyberuni/dna/issues/107#issuecomment-8079597087), with the pages and what the GUI needs from DNA.
- [The commands](https://github.com/cyberuni/dna/issues/100#issuecomment-8079273221) the GUI asks for.
