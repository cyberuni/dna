---
metadata:
  ail: "0.1"
  ail.imports.dna-spec: https://github.com/cyberuni/dna/blob/main/spec.md
  ail.imports.store: ../README.md
  ail.imports.reach: ../reach/README.md
  ail.imports.store-fit: https://github.com/cyberuni/dna/blob/main/.research/dna-store-fit/conclusion.md
  ail.imports.issue: https://github.com/cyberuni/dna/issues/18
  ail.imports.decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
  ail.imports.commands: ../reach/commands/README.md
  ail.imports.ask: ../ask/README.md
  ail.imports.facts: ../reach/facts/README.md
  ail.imports.lists: ../reach/lists/README.md
---

# Follow

(assumed) An application sees every change to the store once, in order.
  <!-- ail -->

The terms, actors, and non-goals of the parent design spec, [DNA store](../README.md), hold here.

## Use cases

### **UC12** (induced) — Follow what changes (A1.1, A5.2, A5.4, A8.1)
<!-- ail sdd.from: dna-spec; sdd.serves: store#{A1.1, A5.2, A5.4, A8.1} -->

- **Trigger:** an application wants to keep what it shows or holds current.
- **Entry node:** `P`
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** where to follow from: the beginning, which is meant when nothing is named, now, or a point (K14) it was given before; and, when wanted, how many changes to give at once, and, for the local service, how many datums of each.
- **Success:** every capture, erasure, and drop since then, once and in order, and each later one as it comes.
- **Extensions:**
  - **UC12.1** (assumed) Nothing has changed since the point: the application is told of the next change when it comes (E301).
    <!-- ail -->
  - **UC12.2** (assumed) This store never gave the point: refused (E302).
    <!-- ail -->
  - **UC12.3** (induced) What changed was erased or dropped since: the change is still given, and says so (E303).
    <!-- ail sdd.from: dna-spec -->
  - **UC12.4** (assumed) The application, DNA, or the machine restarts: it goes on from its last point (E300).
    <!-- ail -->

### **UC16** (induced) — Read the newest changes first (A5.2, A6.1, A8.1)
<!-- ail sdd.from: issue; sdd.serves: store#{A5.2, A6.1, A8.1} -->

- **Trigger:** an application shows a person what happened lately in a store.
- **Entry node:** `O`
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** how many changes to give, when wanted, and, for the local service, how many datums of each; and, to go farther back, a point (K14), such as that of the earliest change of the part before.
- **Success:** the newest changes, or those before the point, the latest first, each with its point.
- **Extensions:**
  - **UC16.1** (assumed) The first change of the store is reached: the application is told that there is none before it (E306).
    <!-- ail -->
  - **UC16.2** (assumed) The store holds no change: the application is told so (E307).
    <!-- ail -->
  - **UC16.3** (assumed) This store never gave the point: refused (E308).
    <!-- ail -->

### **UC55** (assumed) — See what was done, step by step (A5.2, A6.1, A8.1)
<!-- ail sdd.serves: store#{A5.2, A6.1, A8.1}; sdd.decided-by: decisions#D293 -->

- **Trigger:** an actor wants to read what was done, to the whole store or to one thing, and by whom.
- **Entry node:** `W`
- **Entry points:** the local service (primary); the command line.
- **Inputs:** a datum, or a point (K14), when only what was done to it or in it is wanted; whose steps, or everyone's; from when on; the view in use; and, for a part, how many, and from which end or continuation (K32).
- **Success:** the steps (store#K87), the newest first, each with who did what to what.
- **Extensions:**
  - **UC55.1** (assumed) No step fits: the actor is told so (E936).
    <!-- ail -->
  - **UC55.2** (assumed) This store never gave the point or the continuation, or gave the continuation for another question: refused (E937).
    <!-- ail -->

## Decision graph

```mermaid
flowchart TD
  P([An application follows from a place])
  P -->|E300: changes since then| p1[Every one of them, once, in order]
  P -->|E301: none yet| p2[Told of the next one when it comes]
  P -->|E302: this store never gave the point| p3[Refused]
  P -->|E303: a change whose content was erased or whose datum was dropped since| p4[Given in its place, and says so]
  O([An application asks for the newest changes])
  O -->|E304: it names no point| o1[The latest ones, the latest first]
  O -->|E305: it names a point| o2[The ones recorded before that point, the latest first]
  O -->|E306: the first change of the store is among them, or nothing is before the point| o3[Told that there is none before it]
  O -->|E307: the store holds no change| o4[Told so]
  O -->|E308: this store never gave the point| o5[Refused]
  W([An actor asks what was done])
  W -->|E935: steps fit| w1[Each, the newest first, in parts]
  W -->|E936: none does| w2[Told so]
  W -->|E937: this store never gave the point or the continuation, or gave the continuation for another question| w3[Refused]
```

## Criteria

### UC12

- **R300** (induced) Following from the beginning gives every capture the store holds, every accepted erasure, and every drop, each exactly once, in the order DNA recorded them (E300).
  <!-- ail sdd.from: UC12, store-fit; sdd.decided-by: decisions#D37 -->
- **R301** (induced) Following from a point gives every change recorded after that point, each exactly once, and none recorded before it (E300).
  <!-- ail sdd.from: UC12, store-fit; sdd.decided-by: decisions#D37 -->
- **R980** (assumed) A request for the changes after a point gives at most as many as it asks for, or 1,000 when it names no number, the earliest first, and the point from which to go on. The command line can show fewer (commands#R581). One that names no point starts from the beginning (E300).
  <!-- ail sdd.from: UC12 -->
- **R302** (induced) While 32 processes capture at once, an application that follows is given every capture recorded after the point it follows from, each exactly once (E300).
  <!-- ail sdd.from: UC12, store-fit, store#K12 -->
- **R303** (assumed) Following from now gives the application a point at once, and then every change recorded after that point and none before it (E300, E301).
  <!-- ail sdd.from: UC12 -->
- **R304** (assumed) Each change is given with its own point (K14) (E300, E304, E305).
  <!-- ail sdd.from: UC12, UC16, store#K14 -->
- **R305** (assumed) A point still works after the application, DNA, or the machine restarted: the first change given is the one right after it (E300).
  <!-- ail sdd.from: UC12 -->
- **R306** (induced) A capture is given as one change, with all its datums and their recording, unless the request asks for fewer datums (R981) (E300).
  <!-- ail sdd.from: UC12, dna-spec; sdd.decided-by: decisions#D30 -->
- **R981** (assumed) A request to the local service for changes, also one sent with `dna request`, can say how many datums of each change to give. Each change then has at most that many, the first ones, and how many it has in all (E300, E304, E305).
  <!-- ail sdd.from: UC12, UC16 -->
- **R307** (assumed) An erasure is given as one change that names every datum it erased, and a drop as one change that names every fact it removed (E300).
  <!-- ail sdd.from: UC12 -->
- **R308** (assumed) Setting up a view is given as a capture. The starting vocabulary of a new store is not given (E300).
  <!-- ail sdd.from: UC12 -->
- **R309** (assumed) A change is given whoever its author is, with that author named (E300).
  <!-- ail sdd.from: UC12, dna-spec; sdd.decided-by: decisions#D19 -->
- **R310** (assumed) On the reference machine (K13) at the expected scale (K12), an application that is waiting is given each change, without asking again, within 1 second after DNA told its actor that the capture is kept, the erasure accepted, or the drop done (E301).
  <!-- ail sdd.from: UC12, store#{K12, K13} -->
- **R311** (assumed) An application that follows and stops reading keeps no capture from being confirmed, and no other application from being given its changes (E300, E301).
  <!-- ail sdd.from: UC12 -->
- **R312** (assumed) Following from a point that this store never gave is refused (E302).
  <!-- ail sdd.from: UC12 -->
- **R313** (induced) A capture whose datum was erased or dropped since is still given in its place in the order, with the identity of that datum, which of the two happened to it, and none of its content. A request for fewer datums (R981) can leave it out, as any other datum (E303).
  <!-- ail sdd.from: UC12, dna-spec; sdd.decided-by: decisions#D25 -->

### UC16

- **R314** (induced) Asking for the newest changes gives the changes recorded last, the latest first, as many as were asked for or as many as there are (E304).
  <!-- ail sdd.from: UC16, issue -->
- **R982** (assumed) Asking for the newest changes with a point gives the changes recorded last before that point, the latest first, as many as were asked for or as many as there are. With or without a point, a request that names no number asks for 100, and the command line can show fewer (commands#R581) (E304, E305).
  <!-- ail sdd.from: UC16 -->
- **R315** (assumed) Reading back part by part, each time from the point of the earliest change of the part before, gives every change the store held when the first part was read, each exactly once and none recorded later, also while others capture (E305, E306).
  <!-- ail sdd.from: UC16 -->
- **R316** (assumed) The part that holds the first change of the store says that there is none before it. Reading back from the point of the first change, or from the beginning, is answered as having none before it, and a store with no change is answered as having none (E306, E307).
  <!-- ail sdd.from: UC16 -->
- **R317** (assumed) Each change read this way is the same change, with the same content, that following from the beginning (UC12) gives at that moment when both ask for the same number of datums (R981) (E304, E305).
  <!-- ail sdd.from: UC16 -->
- **R318** (induced) An application that reads the newest changes and then follows from the point of the latest one is given every change recorded after it, each exactly once (E304).
  <!-- ail sdd.from: UC16, UC12 -->
- **R319** (assumed) Reading back from a point that this store never gave is refused (E308).
  <!-- ail sdd.from: UC16 -->
- **R320** (assumed) On the reference machine (K13) at the expected scale (K12), 99 of every 100 questions for 100 changes of at most 10 datums each are answered within 50 ms, however far back they are (E304, E305).
  <!-- ail sdd.from: UC16, store#{K12, K13} -->

### UC55

- **R1375** (assumed) The request `log` gives the steps (store#K87), the one recorded last first (K25), also within one change. It gives them in parts, 100 steps when no number is asked for, each with a continuation when there is more. Read part by part from one end, each step that was there when the first part was read is given once, also when a part ends within a change. In place of a continuation it takes a point, and gives what comes after that change in the order that is asked for, without the change itself. A question can also begin at the other end, and name whose steps, from which date or point on, and a datum, or a point for the steps of that one change. With a date or a point from which on, the answer names the point after which it looks. What was recorded at just that date is given too, and a date that is later than now is refused, as ask#R235 has it. Once it has looked at 10,000 changes, a part ends with what it has, and says that there may be more. A continuation of another question, and a point that this store never gave, are refused (E935, E936, E937).
  <!-- ail sdd.from: UC55; sdd.decided-by: decisions#D293 -->
- **R1376** (assumed) Each step has one word for what was done, `did`, and says `about` what, and, where there is one, the `field`, the `value`, and the value that `was` there. The word tells the effect, and is the first that fits in the table in [What a step is called](#what-a-step-is-called). A thing that gets its name with it is one step. So is each datum that a removal, an erasure, or a drop names. What was captured only as a part of another (ask#R1039), such as a date, a new field, or that a new thing is a list or a view, is none, also where a thing becomes a list because something is put on it, and neither is a number that a list gave an item because something else was placed (lists#R1365). Something that moves from one list to another is two steps, `removed` and `added`. Something that is placed where it is already, with the number that it has, is `placed` all the same, because somebody did it. A change of which nothing would be a step is one all the same, `recorded`, so every change has a step. An alias has `dna:alias` as its field. A step also names the `datum` that says it, its `point`, who recorded it, and when, and says as `ends_change` whether no other step of its change that fits comes after it in the order that is asked for. So whoever reads steps knows from which `point` to go on without a loss: that of a step that ends its change. Of what was erased or dropped since, the step is still given, without what it said (E935).
  <!-- ail sdd.from: UC55; sdd.decided-by: decisions#D293 -->
- **R1377** (assumed) A step is about a datum when what was recorded is that datum, or names it in a role of a key, directly or through others, with all that it names in these roles counted, as for an entry of a view (store#{K62, K64}). It is also one when it removed, erased, or dropped such a one. Where one datum is several steps, each is judged by what it is about itself: a removal of Ann and of Tom is one step of Ann. Datums that are merged are one. So the steps of Ann are her facts, what became of them, her aliases, the lists that she was put on, her removal, and what was said of one of her facts, and not a fact of somebody else that links to her. Those of a list are also what was put on it and taken off (E935).
  <!-- ail sdd.from: UC55; sdd.decided-by: decisions#D293 -->
- **R1378** (assumed) With a view, only the steps are given of which what was recorded is seen there (store#K66), also when it was corrected or removed since. One datum can name several, such as a removal, or a membership with several members, and is seen when one of these is. So each step is judged by itself too, by what it is about, and for a list also by the item: it is given only when that is seen there. The value of a fact, and what a view includes or takes out, is no key and hides no step (K66). So an erasure is shown only in the view of erasures, or one that includes it (store#R1278), and a drop, and what was done before to what was erased or dropped since, a whole datum or a single fact, only when the whole store is asked for. The answer says how many others, also such ones, it passed over on the way to this part, so nobody reads that nothing else was done. What the question itself names is shown for it (store#R12), and when the view does not have that, the answer names it apart from this number, as `named_not_in_view`. Without a view, or when the whole store is asked for, all are given. Names whose steps to give leave out all others (ask#R239) (E935, E936).
  <!-- ail sdd.from: UC55; sdd.decided-by: decisions#D293 -->
- **R1379** (assumed) On the reference machine (K13) at the expected scale (K12), 99 of every 100 questions for the 100 newest steps, or for the 100 newest of one thing with 100 facts, are answered within 50 ms (E935). A step in a field where one thing has thousands of facts takes longer, because what the fact took the place of is worked out from all of them: 60 ms with 10,000.
  <!-- ail sdd.from: UC55, store#{K12, K13}; sdd.decided-by: decisions#D293 -->

### What a step is called

The words of R1376, in the order in which they are tried.

| `did` | What was done | `about`, `value`, `was` |
| --- | --- | --- |
| `erased`, `dropped`, `copied` | an erasure, a drop, a copy of the store | each datum that went; the record of the copy, which says its place |
| `brought-back` | a removal was removed, and something is there again by that | what is there again |
| `corrected`, `changed` | a fact took the place of another: `corrected` when it says that the other was recorded wrongly, and `changed` otherwise, also when it only starts later, or was simply added in a field that holds one value (facts#R1026) | the thing, the new value, the old one |
| `placed` | something got another place on a list that it is on | the list, the item |
| `included`, `excluded` | a view was told to include something, or to take it out, also by removing or withdrawing what it said before | the view, the thing |
| `removed` | a fact, an alias, an item of a list, or a datum was removed or withdrawn, or is gone again because what had brought it back was removed; also that something is a list or of another type, and a removal, when another one still holds | the thing, nothing, the value of the fact; the thing, the alias; the list, the item; the datum; the thing, nothing, the type; the removal |
| `parted` | a merge was withdrawn, so that the two are two again | the one that stayed, the other |
| `merged` | two datums became one | the one that stays, the other |
| `added` | a thing, a note, a fact, an alias, or an item of a list is new | the thing or note; the thing, the value; the thing, the alias; the list, the item |
| `recorded` | anything else, such as what only a program captures | what it is about, what it says |

## Open questions

None open. The questions about this capability are in the parent, so the owner finds them in one place.
