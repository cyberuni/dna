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

## Open questions

None open. The questions about this capability are in the parent, so the owner finds them in one place.
