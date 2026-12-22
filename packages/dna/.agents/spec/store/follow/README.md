---
imports:
  dna-spec: https://github.com/cyberuni/dna/blob/main/spec.md
  store: ../README.md
  store-fit: https://github.com/cyberuni/dna/blob/main/.research/dna-store-fit/conclusion.md
sources:
  decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
metadata:
  ail: "1.0"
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
- **Inputs:** where to follow from: the beginning, now, or a point (K14) it was given before.
- **Success:** every capture, erasure, and drop since then, once and in order, and each later one as it comes.
- **Extensions:**
  - **UC12.1** (assumed) Nothing has changed since the point: the application is told of the next change when it comes (E301).
    <!-- ail -->
  - **UC12.2** (assumed) The point does not belong to this store: refused (E302).
    <!-- ail -->
  - **UC12.3** (induced) What changed was erased or dropped since: the change is still given, and says so (E303).
    <!-- ail sdd.from: dna-spec -->
  - **UC12.4** (assumed) The application, DNA, or the machine restarts: it goes on from its last point (E300).
    <!-- ail -->

## Decision graph

```mermaid
flowchart TD
  P([An application follows from a place])
  P -->|E300: changes since then| p1[Every one of them, once, in order]
  P -->|E301: none yet| p2[Told of the next one when it comes]
  P -->|E302: the point does not belong to this store| p3[Refused]
  P -->|E303: a change whose content was erased or whose datum was dropped since| p4[Given in its place, and says so]
```

## Criteria

### UC12

- **R300** (induced) Following from the beginning gives every capture the store holds, every accepted erasure, and every drop, each exactly once, in the order DNA recorded them (E300).
  <!-- ail sdd.from: UC12, store-fit; sdd.decided-by: decisions#D37 -->
- **R301** (induced) Following from a point gives every change recorded after that point, each exactly once, and none recorded before it (E300).
  <!-- ail sdd.from: UC12, store-fit; sdd.decided-by: decisions#D37 -->
- **R302** (induced) While 32 processes capture at once, an application that follows is given every capture the store holds exactly once (E300).
  <!-- ail sdd.from: UC12, store-fit, store#K12 -->
- **R303** (assumed) Following from now gives the application a point at once, and then every change recorded after that point and none before it (E300, E301).
  <!-- ail sdd.from: UC12 -->
- **R304** (assumed) Each change is given with the point that follows it (E300).
  <!-- ail sdd.from: UC12 -->
- **R305** (assumed) A point still works after the application, DNA, or the machine restarted: the first change given is the one right after it (E300).
  <!-- ail sdd.from: UC12 -->
- **R306** (induced) A capture is given as one change, with all its datums and their recording (E300).
  <!-- ail sdd.from: UC12, dna-spec; sdd.decided-by: decisions#D30 -->
- **R307** (assumed) An erasure is given as one change that names every datum it erased, and a drop as one change that names every fact it removed (E300).
  <!-- ail sdd.from: UC12 -->
- **R308** (assumed) Setting up an instance is given as a capture. The starting vocabulary of a new store is not given (E300).
  <!-- ail sdd.from: UC12 -->
- **R309** (assumed) A change is given whoever its author is, with that author named (E300).
  <!-- ail sdd.from: UC12, dna-spec; sdd.decided-by: decisions#D19 -->
- **R310** (assumed) On the reference machine (K13) at the expected scale (K12), an application that is waiting is given each change, without asking again, within 1 second after DNA told its actor that the capture is kept, the erasure accepted, or the drop done (E301).
  <!-- ail sdd.from: UC12, store#{K12, K13} -->
- **R311** (assumed) An application that follows and stops reading keeps no capture from being confirmed, and no other application from being given its changes (E300, E301).
  <!-- ail sdd.from: UC12 -->
- **R312** (assumed) Following from a point that this store never gave is refused (E302).
  <!-- ail sdd.from: UC12 -->
- **R313** (induced) A capture whose datum was erased or dropped since is still given in its place in the order, with the identity of that datum, which of the two happened to it, and none of its content (E303).
  <!-- ail sdd.from: UC12, dna-spec; sdd.decided-by: decisions#D25 -->

## Open questions

None open. The questions about this capability are in the parent, so the owner finds them in one place.
