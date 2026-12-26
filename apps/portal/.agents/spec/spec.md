---
metadata:
  ail: "1.0"
  ail.imports.dna: https://github.com/cyberuni/dna/issues
---

# DNA portal

(derived) A person manages all that their DNA store holds, in a browser.
<!-- ail sdd.from: https://github.com/cyberuni/dna/issues/107 -->

## What

The portal is a web page on the person's own machine. It does what the commands of DNA do, for a person. It never holds data of its own.

The portal gets and changes everything by asking DNA. UC13 says what it gives and takes. Today a sample in the browser answers in DNA's place.

A criterion that ends with "Waits for DNA" holds only when DNA can give what it names. The sample stands in for it until then.

| ID | What DNA must give first |
| --- | --- |
| DN1 | The id of a removal, when a removed thing is shown |
| DN2 | A backup with no file named, and a restore of one by the name `store show` lists |
| DN3 | The exact number in all, also above 100,000, for each page of the newest, a search, a list and the log, and for what links to a thing |
| DN4 | A page of the size asked, from either end, the page before, and a jump far down |
| DN5 | One step up or down without knowing the neighbor |
| DN6 | The fields of a list's items, to order by |
| DN7 | The log through the service, so that a page hears of changes made elsewhere |
| DN8 | Telling whether a thing is a list, also one with no items |
| DN9 | Removing a list or a view, and bringing it back |
| DN10 | `dna open --code`, and the service checking the code |
| DN11 | The views, with who made each and whom it includes, for one person |
| DN12 | The maker of a view may include themself when it does not include them |
| DN13 | Which steps were one command, so that they can show as one row |
| DN14 | All that links to a thing, past the first or last rows of one answer |
| DN15 | Recording and showing what a thing or a fact was worked out from, and whether it needs another look |
| DN16 | Values that are numbers, or true or false, kept and given as such |
| DN17 | All that a refused name fits, each with its id and name, to choose from |

DN1 to DN12 come from the needs N1 to N12 of the design of the draft, which mail and the issue cite. DN3, DN4, DN8 and DN12 differ from N3, N4, N8 and N12. DN13 to DN17 are added here. N alone labels a non-goal.

What each command does is settled at the commands (see References). This spec says what each request takes and gives, and what the portal needs beyond them.

## Key terms

- **K1** (derived) **thing**: one datum that the person knows by its name. A note is a thing with a longer text.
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
- **G3** (derived) The portal can be connected to DNA without changing a page.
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
- **N5** (derived) Keeping data in the portal. It asks DNA each time.
  <!-- ail sdd.from: ae3e2f2 -->

## Actors

- **A1** (derived) The person who keeps the store. They want to see and change what it holds.
  <!-- ail sdd.from: dna#107 -->
- **A2** (derived) The builder who connects the portal to DNA. They want to do it without changing a page.
  <!-- ail sdd.from: dna#107 -->

## Use cases

### **UC1** (derived) — Find what DNA holds (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) The person looks for a thing or a note.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) The start page, and the search box of every page
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) Words, field=value terms, and ways to narrow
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
- Inputs (derived) A name, facts, and an alias
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) It is recorded and shown.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC2.1** (derived) No name is given.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC2.2** (derived) Another thing has the name.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC2.3** (derived) A link leads to nothing, or to several.
    <!-- ail sdd.from: ae3e2f2 -->

### **UC3** (derived) — Read one thing (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) The person opens a thing.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) A link to it from any page
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) Which thing, and whether to show history
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) The person sees all that the view reads about it.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC3.1** (derived) It was removed.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC3.2** (derived) It was erased.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC3.3** (derived) More links to it than one page holds.
    <!-- ail sdd.from: ae3e2f2 -->

### **UC4** (derived) — Change what a thing says (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) Something is new or wrong.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) The page of the thing
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) A value, a date, a name or an alias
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
  - **UC5.1** (derived) The person wants it back.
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
- Inputs (derived) A person or agent, a view, and whose records to read
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) Each page shows what that viewpoint reads, and records carry that name.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC7.1** (derived) The chosen one does not see the view in use.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC7.2** (derived) The view does not include the chosen one.
    <!-- ail sdd.from: ae3e2f2 -->
  - **UC7.3** (derived) The chosen one has no view.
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
- Inputs (derived) Who, since when, and about which thing
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) The person sees the steps, newest first.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC9.1** (derived) Another program records while a page is open.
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

- Trigger (derived) The person opens the portal on an empty store.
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

### **UC12** (derived) — Use it on any screen and without a mouse (A1)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) The person uses a phone, a keyboard, or the dark.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) Every page
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) Keys, screen width, and colors
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) Every task can be done.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions (derived) extensions: none, it is the same pages and tasks
  <!-- ail sdd.from: ae3e2f2 -->

### **UC13** (derived) — Connect the portal to DNA (A2)

<!-- ail sdd.from: ae3e2f2 -->

- Trigger (derived) The sample is to be replaced by DNA.
  <!-- ail sdd.from: ae3e2f2 -->
- Entry points (derived) Each request the portal makes
  <!-- ail sdd.from: ae3e2f2 -->
- Inputs (derived) What each request takes and gives
  <!-- ail sdd.from: ae3e2f2 -->
- Success (derived) Every page works against DNA unchanged.
  <!-- ail sdd.from: ae3e2f2 -->
- Extensions:
  - **UC13.1** (derived) DNA refuses a request.
    <!-- ail sdd.from: ae3e2f2 -->

## Criteria

### UC1

- **R1** (derived) The start page shows the newest things and notes that the view reads, newest first, a page at a time, each with its name, up to 3 of its facts to tell it apart, and when it was added.
  <!-- ail sdd.from: UC1, ae3e2f2 -->
- **R2** (derived) A search from any page shows what has all the words. Those with the words in the name or an alias come before those with them only in a fact.
  <!-- ail sdd.from: UC1, ae3e2f2 -->
- **R3** (derived) A term field=value finds by that fact, and field=@name finds what links to that thing.
  <!-- ail sdd.from: UC1, ae3e2f2 -->
- **R4** (derived) The person can search history too, find what needs another look, and find what was worked out from a thing. Waits for DNA: DN15.
  <!-- ail sdd.from: UC1, ae3e2f2 -->
- **R5** (derived) A page says which rows it shows and of exactly how many, and the person can go on and back. Waits for DNA: DN3, DN4.
  <!-- ail sdd.from: UC1, ae3e2f2 -->
- **R6** (derived) When nothing fits, the page says so and offers to add it.
  <!-- ail sdd.from: UC1, ae3e2f2 -->
- **R7** (assumed) When one command added more than 100 things, they show as one row among the newest, such as 100,000 seeds added by one agent (Q5, assumed). Waits for DNA: DN13.
  <!-- ail sdd.from: UC1 -->
- **R84** (derived) A term field=@name whose name fits no thing or several says so, and lists those that fit. Waits for DNA: DN17.
  <!-- ail sdd.from: UC1, ae3e2f2 -->

### UC2

- **R8** (derived) The person adds a thing with a name and any number of facts, and may give it an alias. All of it is recorded, or none. The page then shows the new thing.
  <!-- ail sdd.from: UC2, ae3e2f2 -->
- **R9** (derived) A name that is empty or only spaces is refused, a fact needs a field and a value, and the page says why.
  <!-- ail sdd.from: UC2, ae3e2f2 -->
- **R10** (derived) When another thing already has the name, the new one is still made, and the person is told which others have it.
  <!-- ail sdd.from: UC2, ae3e2f2 -->
- **R11** (derived) A value that starts with `@` links to the thing with that id, alias or name. When none or several fit, nothing is recorded, and the person is shown all that fit, to choose from, and how to write `@` as text. Waits for DNA: DN17.
  <!-- ail sdd.from: UC2, ae3e2f2 -->
- **R12** (derived) The fields name and text never take a link.
  <!-- ail sdd.from: UC2, ae3e2f2 -->
- **R13** (derived) When a plain value could have been a link, the person is told.
  <!-- ail sdd.from: UC2, ae3e2f2 -->
- **R86** (derived) The person can say what a new thing, or a new fact, was worked out from. Waits for DNA: DN15.
  <!-- ail sdd.from: UC2, ae3e2f2 -->

### UC3

- **R14** (derived) The page of a thing shows its name, aliases, facts with who said each and when, who added it and when, and its id. Several values of one field all show, with who said each.
  <!-- ail sdd.from: UC3, ae3e2f2 -->
- **R15** (derived) With history shown, each fact that no longer holds says what became of it, who did that and when. A fact that starts later is shown as planned, and not as holding now.
  <!-- ail sdd.from: UC3, ae3e2f2 -->
- **R16** (derived) The page shows what links to the thing: by which field and who said it, and which lists hold it and who put it there. Showing history does not add links that no longer hold.
  <!-- ail sdd.from: UC3, ae3e2f2 -->
- **R17** (derived) When more links to a thing than one page holds, the page says how many there are and lets the person see more. Waits for DNA: DN3, DN4, DN14.
  <!-- ail sdd.from: UC3, ae3e2f2 -->
- **R18** (derived) A removed thing says who removed it and when. An erased thing says who erased it and when, keeps its id, and shows nothing that it said.
  <!-- ail sdd.from: UC3, ae3e2f2 -->
- **R19** (derived) A thing that is a list leads to its items, and a thing or a fact worked out from another says from which, and whether it needs another look. Waits for DNA: DN8, DN15.
  <!-- ail sdd.from: UC3, ae3e2f2 -->

### UC4

- **R20** (derived) The person adds one more value to a field, with an optional date from which it holds. The other values stay.
  <!-- ail sdd.from: UC4, ae3e2f2 -->
- **R21** (derived) The person changes a value that holds, for now or from a date, or corrects one that was never right. The two are told apart in history.
  <!-- ail sdd.from: UC4, ae3e2f2 -->
- **R22** (derived) The person removes a fact. It stays in history, and the person is told what the field still holds and what is planned.
  <!-- ail sdd.from: UC4, ae3e2f2 -->
- **R23** (derived) The person renames a thing, and adds, changes and removes its aliases. An alias that already leads to another thing is refused and says which.
  <!-- ail sdd.from: UC4, ae3e2f2 -->
- **R24** (derived) After a change, every part of the portal that shows the thing shows the new state, with no reload.
  <!-- ail sdd.from: UC4, ae3e2f2 -->
- **R25** (derived) When DNA refuses a change, the page says why in words, and nothing is recorded.
  <!-- ail sdd.from: UC4, ae3e2f2 -->
- **R90** (derived) A value written as a number, or as true or false, is kept and given back as such and shown as written, and a list ordered by that field is in number order. Waits for DNA: DN16.
  <!-- ail sdd.from: UC4, ae3e2f2 -->

### UC5

- **R26** (derived) Removing a thing takes it out of the newest and of search, unless history is shown. All stays recorded, and one press brings it back. Waits for DNA: DN1.
  <!-- ail sdd.from: UC5, ae3e2f2 -->
- **R27** (derived) Before erasing, the page says that it cannot be undone, what will be deleted, and what stays: the id, other people's facts that DNA may refuse to erase, and the copies that bring it back.
  <!-- ail sdd.from: UC5, ae3e2f2 -->
- **R28** (accepted) Erasing a whole thing happens only with the code of the terminal (Q57). Waits for DNA: DN10.
  <!-- ail sdd.from: UC5, dna#107 -->
- **R29** (derived) One press cannot erase a fact: the person first types the word erase, and the rest of the thing stays.
  <!-- ail sdd.from: UC5, ae3e2f2 -->
- **R30** (accepted) The page never receives the code of the terminal. Waits for DNA: DN10.
  <!-- ail sdd.from: UC5, dna#107, UC10 -->
- **R79** (derived) A code of the terminal works once, for one action and for 5 minutes, and three wrong codes end it. Waits for DNA: DN10.
  <!-- ail sdd.from: UC5, ae3e2f2, UC10 -->

### UC6

- **R31** (derived) The person sees every list with its number of items, adds a list, and removes one. Removing a list leaves its items. A removed list can be opened from a search of history or from the log, and brought back from its page. Waits for DNA: DN1, DN3, DN8, DN9.
  <!-- ail sdd.from: UC6, ae3e2f2 -->
- **R32** (derived) The person adds an item by name, at the start or the end. A name that nobody has makes a new thing, and the page says so. An item already on the list is refused.
  <!-- ail sdd.from: UC6, ae3e2f2 -->
- **R33** (derived) The person takes an item off, sees what was taken off, and puts it back.
  <!-- ail sdd.from: UC6, ae3e2f2 -->
- **R34** (derived) Items show in the order they were added, unless somebody placed them. The person can show them by a field or the name, and reversed, without changing the order kept. Waits for DNA: DN6.
  <!-- ail sdd.from: UC6, ae3e2f2 -->
- **R35** (derived) The person moves an item one step, to the start, to the end, or before another item. Waits for DNA: DN5.
  <!-- ail sdd.from: UC6, ae3e2f2 -->
- **R36** (derived) The person moves an item to another list, and both lists change, or neither does.
  <!-- ail sdd.from: UC6, ae3e2f2 -->
- **R37** (derived) A list of 100,000 items shows one page at a time. To show a place far down it or another order, and to search the store, the portal asks DNA for no more than one page. Waits for DNA: DN4, DN6.
  <!-- ail sdd.from: UC6, ae3e2f2 -->
- **R38** (accepted) Every row of facts, of list items and of backups shows all its buttons at all times (Q59).
  <!-- ail sdd.from: UC6, dna#107, UC4, UC10 -->
- **R83** (derived) An item name that fits several things is refused, the page lists them, and the list stays as it was. Waits for DNA: DN17.
  <!-- ail sdd.from: UC6, ae3e2f2 -->
- **R87** (derived) From the page of a thing, the person puts it on a list.
  <!-- ail sdd.from: UC6, ae3e2f2 -->

### UC7

- **R39** (decided) Every page lets the person pick who they act as, and what is recorded after that carries that name.
  <!-- ail sdd.from: UC7, dna#107; sdd.decided-by: Council 2026-12-25 -->
- **R40** (decided) The person can switch between the views that the one acting made or that include them, and no other view is offered. Waits for DNA: DN11.
  <!-- ail sdd.from: UC7, dna#107; sdd.decided-by: Council 2026-12-25 -->
- **R41** (derived) When another one acting does not see the view in use, the view changes to one they see, and the page says so. Waits for DNA: DN11.
  <!-- ail sdd.from: UC7, ae3e2f2 -->
- **R42** (derived) The portal remembers who was acting, and the last view of each.
  <!-- ail sdd.from: UC7, ae3e2f2 -->
- **R43** (derived) A view that does not include the one acting can be read and records nothing, and the page says so. Waits for DNA: DN11.
  <!-- ail sdd.from: UC7, ae3e2f2 -->
- **R44** (derived) One who has no view is offered to make one. Waits for DNA: DN11.
  <!-- ail sdd.from: UC7, ae3e2f2 -->
- **R45** (derived) The person can read what the view includes, what anyone recorded, or what one recorded. The page says while it is not the view's own reading, and offers the way back.
  <!-- ail sdd.from: UC7, ae3e2f2 -->
- **R78** (assumed) Only somebody a view includes can change it, remove it or bring it back. When the one acting made a view that does not include them, the page can offer one change, to include themself (Q8, assumed). Waits for DNA: DN11, DN12.
  <!-- ail sdd.from: UC7, ae3e2f2 -->
- **R80** (derived) Those offered to act as are everyone who made a view or is included in one. Waits for DNA: DN11.
  <!-- ail sdd.from: UC7, ae3e2f2 -->

### UC8

- **R46** (derived) The person sees each view they made or that includes them, marked which, with whom it includes, and on demand whom it used to include. Waits for DNA: DN11.
  <!-- ail sdd.from: UC8, ae3e2f2 -->
- **R47** (derived) The person includes somebody in a view, also a new one, or excludes somebody. What is read changes with it, and nothing recorded is deleted.
  <!-- ail sdd.from: UC8, ae3e2f2 -->
- **R48** (derived) The person adds a view, which starts from the view in use, and removes a view, which deletes nothing. The last view cannot be removed or emptied. Waits for DNA: DN9.
  <!-- ail sdd.from: UC8, ae3e2f2 -->
- **R81** (derived) Removing a view deletes nothing. The page says that the view can be brought back. With history shown, the removed views that the one acting made or that include them say who removed each and when, and offer to bring it back. It is refused when another view has taken the name. Waits for DNA: DN9.
  <!-- ail sdd.from: UC8, ae3e2f2, https://github.com/cyberuni/dna/issues/100#issuecomment-8065565045 -->
- **R82** (derived) A view name that is empty or already taken is refused. A refused change of a view changes nothing, and the page says why.
  <!-- ail sdd.from: UC8, ae3e2f2 -->

### UC9

- **R49** (derived) The log shows steps newest first, with when, who, what they did, about what, the field, the new value and the old one. The view does not limit it. The person can narrow it to one doer, from a date, or to one thing.
  <!-- ail sdd.from: UC9, ae3e2f2 -->
- **R50** (derived) When something is recorded elsewhere while a page is open, the page shows it without a reload. Waits for DNA: DN7.
  <!-- ail sdd.from: UC9, ae3e2f2 -->

### UC10

- **R51** (derived) The Store page says how many datums the store holds, its size and its file, and on demand checks the store and says whether the service runs, its version and what is wrong.
  <!-- ail sdd.from: UC10, ae3e2f2 -->
- **R52** (accepted) The person makes a backup with one press. The portal names no file and writes and reads none outside DNA's own folder (Q56). Waits for DNA: DN2.
  <!-- ail sdd.from: UC10, dna#107 -->
- **R53** (derived) Before a restore, the page says how many steps would be lost, shows the latest ones, names what was erased since and would come back, and says that the store of now is kept. Waits for DNA: DN2.
  <!-- ail sdd.from: UC10, ae3e2f2 -->
- **R54** (accepted) A restore happens only with the code of the terminal (Q57). Waits for DNA: DN2, DN10.
  <!-- ail sdd.from: UC10, dna#107 -->
- **R85** (derived) When a backup or a restore fails or is refused, the page says why, and the store is as it was. Waits for DNA: DN2.
  <!-- ail sdd.from: UC10, ae3e2f2 -->

### UC11

- **R55** (derived) On a store with no view, the portal asks the person's name before anything else, and refuses an empty one. Then they have a view that includes them, and the start page.
  <!-- ail sdd.from: UC11, ae3e2f2 -->

### UC12

- **R56** (derived) Every task can be done with the keyboard. So that search is one key away from any page, a slash goes to the search box, and suggestions are picked with the arrow keys.
  <!-- ail sdd.from: UC12, ae3e2f2 -->
- **R57** (derived) On a screen 390 pixels wide, no page scrolls sideways, and each row of a table reads as a card.
  <!-- ail sdd.from: UC12, ae3e2f2 -->
- **R58** (derived) The portal follows the light or dark setting of the machine, and the person can choose either.
  <!-- ail sdd.from: UC12, ae3e2f2 -->

### UC13

- **R59** (derived) All that the portal shows and changes goes through its requests to DNA. No page holds or makes up data of its own.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R60** (derived) `datum`, `datum search`, `datum show`, `fact show`, `list` and `list show` take the view, and whether to read what the view includes, what anyone recorded or what one recorded, and history where the command has it. `log`, `view list`, `view show`, `store show`, `store check` and `service` take no view.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R61** (derived) Each request that changes takes who is acting and the view, and DNA records it under that name or refuses it with words the page can show. The exceptions are `init`, which takes only the new name, `store backup` and `store restore`, which take neither, and `view add` by one who has no view, which takes no view.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R62** (derived) `datum` and `datum search` take the words, the terms, what to narrow by, a page size, where to go on, and whether to reverse. They give rows of id, name, up to 3 facts, when added, whether removed, erased or a list, one row with a count and a doer for the many things one command added, the number in all, and where the next and the previous page start. Waits for DNA: DN3, DN4, DN8, DN13, DN15.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R63** (derived) `datum show` takes a thing by id, alias or name, and where to go on in what links to it. It gives its id, name, aliases, facts, each as `fact show` gives it, whether it is a list, who added it and when, the removal or erasure, what it was worked out from and how much was worked out from it, whether it needs another look, and what links to it, with the field and who said each link, who put it on each list, the number of links in all, and where the next and the previous page of them start. Waits for DNA: DN1, DN3, DN4, DN8, DN14, DN15.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R64** (derived) `fact show` takes a thing and a field, and gives for each fact its id, field, value, whether the value is a number, true or false, or text, the thing it links to, who said it and when, since when, whether it is planned or erased, how it ended, by whom, when and what took its place, what it was worked out from, and whether it needs another look. Waits for DNA: DN15, DN16.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R65** (derived) `datum add` takes a name, facts, an alias and what it was worked out from, and gives the new thing's id and name, and who else has the name. `datum remove` takes a thing, a list included, or a removal to undo it. Waits for DNA: DN1, DN9, DN15, DN16.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R66** (derived) `datum erase` takes a thing, and a field or a fact to erase only that, a confirmation, and the code for a whole thing. Without the confirmation it deletes nothing and gives what it would delete and what would stay. Waits for DNA: DN10.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R67** (derived) `fact add` takes a thing, a field, a value, a date and a source. `fact change` takes a fact, a value and a date, or a thing and its new name. `fact correct` takes a fact, a value and a date. `fact remove` takes a fact, and gives what the field still holds and what is planned. Waits for DNA: DN15, DN16.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R68** (derived) `alias add` takes a thing and an alias, `alias change` the old and the new one, and `alias remove` the alias.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R69** (derived) `list` gives each list's id, name and number of items. `list add` takes a name and gives the new list, and `list remove` takes a list. Waits for DNA: DN3, DN8, DN9.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R70** (derived) `list show` takes a list, a page size, where to go on, the field to order by and whether to reverse. It gives the list's name, the items with their id, name, up to 3 facts and their place or their value of that field, who took off each that left and when, the number in all, where the next and the previous page start, and the fields to order by. Waits for DNA: DN3, DN4, DN6.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R71** (derived) `list change` takes a list, items to add by id, alias or name, items to take off and a place, and gives the things it made. `list move` takes an item with the list to leave and the list to join, or with a list and a place in it. Waits for DNA: DN5.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R72** (derived) `view list` takes a person or agent, and whether to show history, and gives the views that they made or that include them, or all views with none given. `view show` takes one view. Each gives the view's name, who made it, whom it includes and whom it used to, with who excluded each and when. With history it also gives the removed views, each with the id of its removal, who removed it and when. Waits for DNA: DN9, DN11.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R73** (derived) `view add` takes a name and whom to include, `view change` a view with whom to include and exclude, and `view remove` a view, or a removal to bring the view back. Waits for DNA: DN9, DN12.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R74** (derived) `log` takes a thing, a doer, a date, a page size, where to go on and whether to reverse. It gives steps with their order, when, who, what was done, about what, field, value and old value, the number in all, and where the next and the previous page start. The page also hears when something new was recorded. Waits for DNA: DN3, DN4, DN7.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R75** (derived) `init` takes a name and gives the new person, with the first view made. `service` gives whether it runs, its version and what is wrong.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R76** (derived) `store show` gives the file, its size, the number of datums, the backup folder and each backup's name, time, datums, size and whether a restore replaced it. `store check` gives whether the store is whole, in words. `store backup` takes nothing and gives the backup made. Waits for DNA: DN2.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R77** (derived) `store restore` takes a backup's name, a confirmation and the code. Without the confirmation it changes nothing and gives the steps that would be lost, the latest of them, and what would come back. Waits for DNA: DN2, DN10.
  <!-- ail sdd.from: UC13, ae3e2f2 -->
- **R88** (derived) Each request the portal makes of DNA is named after the command that it stands for, such as `datum show` and `list change`, and these names are part of the contract.
  <!-- ail sdd.from: UC13, https://github.com/cyberuni/dna/issues/107#issuecomment-8079597087, https://github.com/cyberuni/dna/issues/107#issuecomment-8079274182; sdd.why: V7 is set aside on purpose: the builder connects the portal by these names. -->
- **R89** (derived) Wherever a request gives a thing, a person or an agent, it gives its id with its name, also in a list of those that a refused name fits, so that two with one name can be told apart and chosen. Waits for DNA: DN17.
  <!-- ail sdd.from: UC13, ae3e2f2 -->

## Open questions

- Q4: What stays on the command line? (a) Updating DNA, starting and stopping the service, serving agents and raw requests, while the portal only shows the service's state. (b) The portal also does some of these. Recommended: (a). It is assumed.
- Q5: What shows among the newest after one command adds many things? (a) One row for the command, which DNA must tell (DN13). (b) One row for each thing. Recommended: (a). It is assumed.
- Q8: May the maker of a view that does not include them include themself from the portal? (a) Yes, once DNA allows it (DN12). (b) No, only somebody the view includes changes it, as today. Recommended: (a), so that a maker is not locked out. It is assumed.

## References

Research: skipped, the portal shows and changes what the commands already do, and the Council judged a working draft of it.

- The Council accepted the draft as the portal wanted, on [the issue](https://github.com/cyberuni/dna/issues/107). Q62 "Is this the portal you want, so that the pod can write the proper spec from it?": "q62. ok".
- [The design of the draft](https://github.com/cyberuni/dna/issues/107#issuecomment-8079597087), with the pages and what the portal needs from DNA.
- [The commands](https://github.com/cyberuni/dna/issues/100#issuecomment-8079273221) the portal asks for.
