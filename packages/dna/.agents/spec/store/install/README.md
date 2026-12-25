---
metadata:
  ail: "1.0"
  ail.imports.store: ../README.md
  ail.imports.reach: ../reach/README.md
  ail.imports.client-issue: https://github.com/cyberuni/dna/issues/38
  ail.imports.decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
---

# Install

(assumed) Whoever uses DNA has what they need of it, ready to use, without the tools for building it.
  <!-- ail sdd.decided-by: decisions#{D101, D102} -->

The terms, actors, and non-goals of the parent design spec, [DNA store](../README.md), hold here.

## Use cases

### **UC37** (induced) — Install DNA (A9.6)
<!-- ail sdd.decided-by: decisions#D101; sdd.serves: store#A9.6 -->

- **Trigger:** a person wants to use DNA on a machine that does not have it.
- **Entry node:** `I` for the command, and `W` once an install installed a version.
- **Entry points:** one command for curl, which the site of DNA serves.
- **Inputs:** none.
- **Success:** the newest version of DNA is on the machine, and the person knows how to use it.
- **Extensions:**
  - **UC37.1** (assumed) The system is not supported: refused (E819).
    <!-- ail sdd.decided-by: decisions#D108 -->
  - **UC37.2** (assumed) A `dna` that the install command did not put there is at the place for it: refused (E820).
    <!-- ail -->
  - **UC37.3** (assumed) DNA is installed already: what works is left as it is, and what does not work is put right (E821, E822).
    <!-- ail -->
  - **UC37.4** (assumed) The newest version cannot be got whole, cannot be checked, or does not run here: nothing is installed (E823).
    <!-- ail sdd.decided-by: decisions#D108 -->
  - **UC37.5** (assumed) The install is stopped before its end: it can be run again (E824).
    <!-- ail -->
  - **UC37.6** (assumed) The person cannot use `dna` by its name yet, or gets another one: told what to do (E826, E827).
    <!-- ail -->
  - **UC37.7** (assumed) Another install or an update is running: the person is told so (E844).
    <!-- ail -->
  - **UC37.8** (assumed) The install runs with the rights of another user than the owner of the home folder: refused (E849).
    <!-- ail -->

### **UC38** (induced) — Update DNA (A9.6)
<!-- ail sdd.decided-by: decisions#{D101, D105}; sdd.serves: store#A9.6 -->

- **Trigger:** a person wants the newest version of DNA.
- **Entry node:** `U` for the command, `G` once a newer version is found, and `V` for each service that it restarts.
- **Entry points:** the command line (`dna update`).
- **Inputs:** none.
- **Success:** the newest version is installed, every service of the person that ran an older one runs it, and the person is told what was done.
- **Extensions:**
  - **UC38.1** (assumed) The DNA that is asked to update is not the installed program (K42): it is not changed (E828).
    <!-- ail sdd.decided-by: decisions#D106 -->
  - **UC38.2** (assumed) An install or another update is running: the person is told so (E829).
    <!-- ail -->
  - **UC38.3** (assumed) It cannot be learned which version is the newest, such as without a network: nothing is changed (E830).
    <!-- ail -->
  - **UC38.4** (assumed) No newer version is there: no version is changed, and older services are restarted (E832).
    <!-- ail sdd.decided-by: decisions#D105 -->
  - **UC38.5** (assumed) The newer version cannot be got whole, cannot be checked, or does not run here, or the update is stopped before that version is the current one: everything is as it was (E834).
    <!-- ail sdd.decided-by: decisions#D106 -->
  - **UC38.6** (assumed) A service is making a copy: the update waits for it (E836).
    <!-- ail sdd.decided-by: decisions#D110 -->
  - **UC38.7** (assumed) A service does not answer on the new version: that version stays, unless no service answers on it and going back is safe (E837, E838).
    <!-- ail sdd.decided-by: decisions#{D109, D110} -->
  - **UC38.8** (assumed) A service does not end in time: the person is told so (E839).
    <!-- ail -->
  - **UC38.9** (assumed) The update is stopped before every service was restarted: DNA works, and the next update goes on (E840).
    <!-- ail sdd.decided-by: decisions#D106 -->
  - **UC38.10** (assumed) DNA went back, and a service does not start on the previous version either: the person is told so (E845).
    <!-- ail -->
  - **UC38.11** (assumed) The file of the store of an older service is gone: that service is left to end by itself (E847).
    <!-- ail sdd.decided-by: decisions#D115 -->
  - **UC38.12** (assumed) The update runs with the rights of another user than the owner of the home folder: refused (E850).
    <!-- ail -->

### **UC39** (assumed) — Offer a version of DNA (A14.1)
<!-- ail sdd.decided-by: decisions#{D101, D108, D111}; sdd.serves: store#A14.1 -->

- **Trigger:** a version of DNA is ready to be released.
- **Entry node:** `R`
- **Entry points:** the release of a version from the repository of DNA.
- **Inputs:** the version, and the yes of the owner.
- **Success:** the version can be installed, an update finds it, and a person who looks for DNA learns how to install it.
- **Extensions:**
  - **UC39.1** (assumed) The version fails a test on one supported system, or a program for one is missing: it is offered on none (E842).
    <!-- ail -->
  - **UC39.2** (induced) The owner did not say yes: it is not offered (E843).
    <!-- ail sdd.decided-by: decisions#{D101, D111} -->
  - **UC39.3** (assumed) The version is not newer than every version that was offered: it is not offered (E846).
    <!-- ail sdd.decided-by: decisions#D114 -->
  - **UC39.4** (assumed) The release is stopped before its end: the version is offered whole or not at all (E848).
    <!-- ail sdd.decided-by: decisions#D114 -->

### **UC46** (induced) — Add the client to an application (A1.1, A2.2, A3.2, A4.1)
<!-- ail sdd.from: client-issue; sdd.decided-by: decisions#D102; sdd.serves: store#{A1.1, A2.2, A3.2, A4.1} -->

- **Trigger:** the developer of an application wants it to use DNA.
- **Entry node:** `P`
- **Entry points:** the npm registry, as the package `@cyberuni/dna`.
- **Inputs:** none.
- **Success:** the application has the client (K58) and its types, added as any other package is, and can ask the DNA on its machine.
- **Extensions:** extensions: none, npm itself reports what goes wrong while the client is added, and what can go wrong once the application runs is in [Reach](../reach/README.md#uc21).

### **UC47** (assumed) — Offer a version of the client (A14.1)
<!-- ail sdd.from: client-issue; sdd.decided-by: decisions#{D130, D131}; sdd.serves: store#A14.1 -->

- **Trigger:** a version of the client (K58) is ready for applications.
- **Entry node:** `C`
- **Entry points:** the release of the client from the repository of DNA.
- **Inputs:** the version, and the yes of the owner.
- **Success:** an application can add the version, which was tested, and anyone can learn where it came from.
- **Extensions:**
  - **UC47.1** (assumed) The version fails a test, or no DNA is offered to test it with: it is not published (E887).
    <!-- ail sdd.decided-by: decisions#D131 -->
  - **UC47.2** (induced) The owner did not say yes: it is not published (E888).
    <!-- ail sdd.decided-by: decisions#{D111, D131} -->
  - **UC47.3** (assumed) The version is not newer than every version that was published: it is not published (E889).
    <!-- ail sdd.decided-by: decisions#D131 -->
  - **UC47.4** (assumed) The release is stopped before its end: the version is published whole or not at all (E890).
    <!-- ail sdd.decided-by: decisions#D131 -->
  - **UC47.5** (assumed) npm does not take the version: it is not published, and the owner is told the cause (E891).
    <!-- ail sdd.decided-by: decisions#D131 -->
  - **UC47.6** (assumed) The release is started from another branch than main: nothing is published (E892).
    <!-- ail sdd.decided-by: decisions#D131 -->

## Decision graph

```mermaid
flowchart TD
  I([The install command])
  I -->|E818: a supported system, with nothing at the place for DNA| i1[The newest version is installed]
  I -->|E819: a system that is not supported| i2[Refused, naming those that are, and nothing changed]
  I -->|E820: a dna that the install did not put there is at the place| i3[Refused, naming it, and it is unchanged]
  I -->|E821: DNA is installed, and works| i4[It is left as it is, and the person is told how to update]
  I -->|E822: DNA is installed, and does not work| i5[The newest version is installed]
  I -->|E823: the newest version cannot be got, checked, run, or written| i6[Nothing is installed, and the person is told why]
  I -->|E824: the install is stopped before its end| i7[No DNA is there or a whole one, and the next install goes through]
  I -->|E844: another install or an update is running| i8[Told so, and nothing changed]
  I -->|E849: it runs with the rights of another user than the owner of the home folder| i9[Refused, saying why, and nothing changed]
  W([An install installed a version])
  W -->|E825: the name dna leads to it| w1[Told that it can be used]
  W -->|E826: its folder is not on PATH, and no other dna is found| w2[Told how to put it there]
  W -->|E827: the name dna leads to another one| w3[That one is named, and the person is told how to put this one first]
  U([The update command])
  U -->|E828: it is not the installed program| u1[Not changed, and the person is told how to update it]
  U -->|E829: an install or another update is running| u2[Told so, and nothing changed]
  U -->|E850: it runs with the rights of another user than the owner of the home folder| u6[Refused, saying why, and nothing changed]
  U -->|E830: it cannot be learned which version is the newest| u3[Told so, and nothing changed]
  U -->|E831: the newest version is newer than the current one| u4[It is got beside the current one]
  U -->|E832: it is the same or older| u5[No version is changed, and older services are restarted]
  G([A newer version was found])
  G -->|E833: it is whole, and runs here| g1[It becomes the current one in one step, and older services are restarted]
  G -->|E834: it is not whole, cannot be checked, does not run here, or cannot be written, or the update is stopped before| g2[Everything is as it was]
  V([A service that an update restarts])
  V -->|E835: it is making no copy, and the new service starts| v1[Restarted, and seen to answer]
  V -->|E836: it is making a copy| v2[It goes on until the copy ended, and is restarted then]
  V -->|E837: the new service does not answer, this update installed its version, no service of that version or a newer one answers, and no store was given a newer form| v3[The previous version is the current one again]
  V -->|E845: DNA went back, and a service does not start on the previous version either| v7[The previous version stays, and the store and the cause are named]
  V -->|E838: the new service does not answer, and any other condition of E837 does not hold| v4[The new version stays, and the store and the cause are named]
  V -->|E839: the service that is to end does not end in time| v5[Told so, naming the store]
  V -->|E840: the update is stopped before| v6[DNA works, and the next update restarts it]
  V -->|E847: its store has lost its file| v8[It is left to end by itself]
  R([A version is to be released])
  R -->|E841: it passed on every supported system, and the owner said yes| r1[It can be installed, and an update finds it]
  R -->|E842: it failed or is missing on one| r2[It is offered on none]
  R -->|E843: the owner did not say yes| r3[It is not offered]
  R -->|E846: it is not newer than every version that was offered| r4[It is not offered]
  R -->|E848: the release is stopped before its end| r5[It is offered whole or not at all, and the one before can still be installed]
  P([An application adds the client])
  P -->|E885: a version is published| p1[It has the client and its types, and nothing else to keep up to date]
  C([A version of the client is to be published])
  C -->|E886: it passed against the offered DNA on every supported Node, and the owner said yes| c1[An application can add it]
  C -->|E887: a test failed, or no DNA is offered| c2[It is not published]
  C -->|E888: the owner did not say yes| c3[It is not published]
  C -->|E889: it is not newer than every version that was published| c4[It is not published, and nobody is asked]
  C -->|E890: the release is stopped before its end| c5[It is published whole or not at all]
  C -->|E891: npm does not take it| c6[It is not published, and the owner is told why]
  C -->|E892: the release is started from another branch than main| c7[Nothing is published, and nobody is asked]
```

## Criteria

A result that a criterion says a command reaches is promised when the command is not stopped before its end. What a command never
does, and what holds at any moment, is promised also when it is stopped. R847, R852, R853, R854, and R855 say what else holds then.

### UC37

- **R839** (induced) On a supported system (K45) that has curl, `sha256sum` or `shasum`, and nothing at the place for DNA, and on which no other install or update is running and the newest version can be got, checked, run, and written, one curl command that a person runs with their own rights puts the newest version of DNA on the machine for the person who runs it, and that DNA answers a request to a store. The person needs no rights of an administrator, no Rust, no Node, and no clone of the repository (E818).
  <!-- ail sdd.from: UC37; sdd.decided-by: decisions#{D101, D108} -->
- **R840** (assumed) On Linux, a DNA from the install command runs on a supported system (K45) whatever the age of its C library, and whatever kind of C library it has, such as musl (E818).
  <!-- ail sdd.from: UC37; sdd.decided-by: decisions#D108 -->
- **R841** (assumed) On a system that is not supported, the install command is refused, naming the supported ones, and nothing on the machine is changed (E819).
  <!-- ail sdd.from: UC37; sdd.decided-by: decisions#D108 -->
- **R842** (assumed) When a `dna` that the install command did not put there is at the place where it would put its own, the install is refused, naming that place, and nothing on the machine is changed (E820).
  <!-- ail sdd.from: UC37; sdd.decided-by: decisions#D106 -->
- **R843** (induced) When an installed program (K42) that runs is at the place for DNA (K46), an install that is not refused (R841, R878), and not held back by another install or update (R850), changes nothing, and tells its version and the command that updates it. That command names the place for DNA when the name `dna` does not lead there (E821).
  <!-- ail sdd.from: UC37; sdd.decided-by: decisions#{D106, D110} -->
- **R844** (assumed) When an installed program is at the place for DNA (K46) and does not run, such as when one of its files is missing, an install that is not refused (R841, R878), and not held back by another install or update (R850), installs the newest version unless R846 holds, and restarts no service (E822).
  <!-- ail sdd.from: UC37; sdd.decided-by: decisions#D106 -->
- **R845** (assumed) A program that is incomplete, that does not match the checksum published for it, or that cannot be checked, such as when the machine has no tool for it, is never installed and never run, neither by the install command nor by an update (E823, E834).
  <!-- ail sdd.from: UC37, UC38; sdd.decided-by: decisions#D108 -->
- **R846** (assumed) When the newest version cannot be got, checked, run once, or written, the install command tells the cause, and what was at the place for DNA is as it was (E823).
  <!-- ail sdd.from: UC37; sdd.decided-by: decisions#D108 -->
- **R847** (assumed) An install that is not refused (R841, R842, R878) and is stopped at any moment leaves at the place for DNA what was there or a whole program, and running it again, when no other install or update holds it back (R850), ends with a whole program installed, unless the newest version is needed and R846 holds for it (E824).
  <!-- ail sdd.from: UC37; sdd.decided-by: decisions#D106 -->
- **R848** (assumed) When the folder of the place for DNA (K46) is not on PATH, and the name `dna` leads to no other program, the person is told at the end of an install that installed a version what to do so that `dna` is found (E826).
  <!-- ail sdd.from: UC37; sdd.decided-by: decisions#D101 -->
- **R849** (assumed) When the name `dna` leads to another program than the installed one, the person is told at the end of an install that installed a version where that one is, and what to do so that the installed one comes first (E827).
  <!-- ail sdd.from: UC37; sdd.decided-by: decisions#D101 -->
- **R870** (assumed) When the name `dna` leads to the installed program, the person is told at the end of an install that installed a version that DNA can be used, and by which command (E825).
  <!-- ail sdd.from: UC37; sdd.decided-by: decisions#D101 -->
- **R871** (assumed) The install command changes no settings of the shell of the person (E825, E826, E827).
  <!-- ail sdd.from: UC37 -->
- **R873** (assumed) On macOS, a DNA from the install command runs on a supported system (K45) with nothing beyond what macOS itself brings: no Xcode, no Homebrew, and no library from either (E818).
  <!-- ail sdd.from: UC37; sdd.decided-by: decisions#D116 -->
- **R874** (assumed) On macOS, a DNA that the install command or an update put there starts without a question or a refusal by macOS, and nobody has to change a setting of macOS first, unless whoever manages that Mac limits which programs may run (E818, E833).
  <!-- ail sdd.from: UC37, UC38; sdd.decided-by: decisions#D116 -->
- **R878** (assumed) An install or an update that runs with the rights of another user than the owner of the home folder that it would change, such as through sudo, is refused, saying why, and nothing on the machine is changed (E849, E850).
  <!-- ail sdd.from: UC37, UC38 -->

### UC38

- **R850** (assumed) Of the installs and updates that run at the same moment for one person, one goes on as if it ran alone. Every other one changes nothing. It tells that one is running when it finds that one still running, and an install that finds DNA installed by another one since it began tells that DNA is installed. One that was stopped holds back no later one (E829, E844).
  <!-- ail sdd.from: UC38, UC37; sdd.decided-by: decisions#D106 -->
- **R851** (induced) When a newer version is offered, can be got, checked, and written, and runs here, the update is one of the installed program (K42), is not refused (R878), is not stopped, and is not held back by another install or update (R850), and every older service ends and answers in time (R865, R866), an update ends with that version as the current one, and each service of that person that ran an older one was restarted from it and has answered since, whatever the location of its store. A service whose store has lost its file is left to end by itself (R857). The person is told the version before and after, and each store whose service was restarted (E831, E833, E835).
  <!-- ail sdd.from: UC38; sdd.decided-by: decisions#{D101, D105, D109, D115} -->
- **R852** (assumed) An update that is stopped, or that finds that the newer version is not whole, does not match its checksum, cannot be checked, does not run on this machine, or cannot be written, before that version is the current one, leaves the current version, the previous one, and every service as they were. When it was not stopped, it tells the cause (E834).
  <!-- ail sdd.from: UC38; sdd.decided-by: decisions#D106 -->
- **R853** (assumed) What an update that was stopped before a version was the current one left of that version is never the current program. It is gone after the next update that installs a version or finds that there is no newer one (E834).
  <!-- ail sdd.from: UC38; sdd.decided-by: decisions#D106 -->
- **R854** (assumed) A `dna` that is started at any moment of an update is a whole program, the previous version or the new one (E833).
  <!-- ail sdd.from: UC38; sdd.decided-by: decisions#D106 -->
- **R855** (assumed) An update that is stopped after the new version became the current one leaves an installed program that runs on this machine. When it can be learned which version is the newest, and R852 does not hold for it, running the update again, with nothing that refuses it or holds it back (R850, R858, R878), restarts each service that is still older, except one whose store has lost its file (R857) or that does not end in time (R866) (E832, E840).
  <!-- ail sdd.from: UC38; sdd.decided-by: decisions#{D105, D106} -->
- **R856** (assumed) When the newest version that is offered is the current one or an older one, an update that is not refused (R858, R878), and not held back by another install or update (R850), says so, installs nothing, and restarts each service that is older than the installed program, except one whose store has lost its file (R857) or that does not end in time (R866) (E832).
  <!-- ail sdd.from: UC38; sdd.decided-by: decisions#{D105, D109, D115} -->
- **R857** (assumed) Except when it goes back (R864), an update restarts no service whose version is that of the installed program or a newer one. It also restarts none whose store has lost its file: that one ends by itself, and no new store is made in its place (E832, E835, E847).
  <!-- ail sdd.from: UC38; sdd.decided-by: decisions#{D105, D115} -->
- **R858** (assumed) An update that is asked of a DNA that is not the installed program (K42) changes no program and restarts no service. It says where that DNA is, and how to update it when it came through cargo, or else that it has to be updated the way it came (E828).
  <!-- ail sdd.from: UC38; sdd.decided-by: decisions#D106 -->
- **R859** (induced) When an update cannot learn which version is the newest, such as without a network, it says so, changes no program, and restarts no service (E830).
  <!-- ail sdd.from: UC38; sdd.decided-by: decisions#{D108, D110} -->
- **R860** (assumed) DNA contacts another machine to look for a version only while a person runs the install command or an update (E830, E831, E832).
  <!-- ail sdd.from: UC38, UC37; sdd.decided-by: decisions#D108 -->
- **R861** (assumed) After an update that installed a version and restarted every older service, the previous version is still on the machine, and every version before that one is gone (E833, E835).
  <!-- ail sdd.from: UC38; sdd.decided-by: decisions#D106 -->
- **R862** (induced) An update never ends a copy that a service is making. It says for which store it waits, that service goes on answering, and it is restarted once it makes no copy, also none that was begun meanwhile, unless its store has lost its file (R857) or it does not end in time (R866). A person who stops that service meanwhile without waiting, or restarts it so and is not refused (reach#R571), and a request for which the current program takes the place of that service (reach#R506), still end the copy (reach#R553) (E836).
  <!-- ail sdd.from: UC38, reach#UC17; sdd.decided-by: decisions#D110 -->
- **R864** (assumed) After an update has tried each older service, it goes back to the previous version when all of these hold: this update installed the new version; at least one service did not answer within 20 seconds after the update started it; no service of that person that runs the new version or a newer one answers; and no service gave a store a newer form since the new version became the current one. The previous version is then the current one again, each service that did not answer is ended and started from it, except one that does not end in time (R866), and the person is told that DNA went back, for which stores, and the cause. A service that has not ended in time (R866) counts neither as one that answers nor as one that does not (E837).
  <!-- ail sdd.from: UC38; sdd.decided-by: decisions#{D109, D110} -->
- **R865** (assumed) When a service does not answer within 20 seconds after an update started it, and the update does not go back (R864), the new version stays the current one, the update restarts the other older services all the same, and the person is told the store and the cause (E838).
  <!-- ail sdd.from: UC38; sdd.decided-by: decisions#{D109, D110} -->
- **R866** (assumed) When a service has not ended 20 seconds after an update asked it to or, when the update waits for a copy (R862), after that copy ended, the person is told so, with its store, and the update restarts the other older services all the same (E839).
  <!-- ail sdd.from: UC38; sdd.decided-by: decisions#D105 -->
- **R872** (assumed) When DNA went back to the previous version, and a service does not answer within 20 seconds after it was started from that version, the previous version stays the current one, and the person is told the store and the cause (E845).
  <!-- ail sdd.from: UC38; sdd.decided-by: decisions#D109 -->
- **R879** (assumed) An install or an update removes and overwrites only files that an install or an update made. It never removes, moves, or overwrites a store, whatever its name and its folder, also in the folder where DNA keeps its versions (E818, E822, E832, E833, E834).
  <!-- ail sdd.from: UC38, UC37 -->

### UC39

- **R867** (assumed) The install command and an update get only a version of which the program for each supported system (K45) passed the tests of DNA on such a system before it was offered. A run on Linux itself counts for WSL2 too. For macOS, the tests ran on the oldest version that K48 names, on a processor of the kind that the program is for (E841, E842).
  <!-- ail sdd.from: UC39; sdd.decided-by: decisions#{D108, D116} -->
- **R868** (induced) A version for which the owner of DNA did not say yes can neither be installed by the install command nor be found by an update (E841, E843).
  <!-- ail sdd.from: UC39; sdd.decided-by: decisions#{D101, D111} -->
- **R869** (assumed) Once a version can be installed, the README of the repository and the start page of the site give the install command as the way to install DNA. Before that, neither gives it (E841, E843).
  <!-- ail sdd.from: UC39; sdd.decided-by: decisions#D101 -->
- **R875** (assumed) A version that is not newer than every version that was offered before is not offered (E846).
  <!-- ail sdd.from: UC39; sdd.decided-by: decisions#D114 -->
- **R876** (assumed) When a version is newer than every version that was offered before, passed the tests on every supported system (K45), and has the yes of the owner of DNA, the install command installs it where nothing is at the place for DNA (K46), and an update finds it, until a newer one is offered (E841).
  <!-- ail sdd.from: UC39; sdd.decided-by: decisions#{D108, D111} -->
- **R877** (assumed) A release that is stopped at any moment leaves the version offered with the program for every supported system (K45) and their checksums, or not offered at all. In the second case the version that was offered before can still be installed (E848).
  <!-- ail sdd.from: UC39; sdd.decided-by: decisions#D114 -->

### UC46

- **R950** (assumed) In an empty Node project on a release of Node that Node itself still supports, on a machine with an installed `dna`, adding a published version (K59) of the client (K58) from npm gives the application a client that, when neither it nor DNA is too old for the other (K44), captures a datum and reads it back, and the types of its requests and answers (E885).
  <!-- ail sdd.from: UC46; sdd.decided-by: decisions#D102 -->
- **R951** (assumed) A published version (K59) of the client (K58) holds no program of DNA and no other code than the client and its types, beside what describes the package, its readme and its licence. Adding it runs nothing on the machine (E885).
  <!-- ail sdd.from: UC46; sdd.decided-by: decisions#D102 -->

### UC47

- **R952** (assumed) Each request that an offered DNA (K47) knows, sent through a published version (K59) of the client, is answered when neither is too old for the other (K44), whatever the two version numbers. A part that it does not know is refused as reach#R557 says (E885).
  <!-- ail sdd.from: UC47; sdd.decided-by: decisions#D130 -->
- **R953** (assumed) A version of the client (K58) is published only after the very package that is published passed the tests of the client on Linux, against the newest offered DNA (K47), on each release line of Node that Node itself still supports then (E886, E887).
  <!-- ail sdd.from: UC47; sdd.decided-by: decisions#D131 -->
- **R954** (assumed) Every published version (K59) of the client was published by the release of the client from the main branch of the repository of DNA, after the owner of DNA said yes to that run. Without that yes, nothing that the repository runs can publish it (E886, E888).
  <!-- ail sdd.from: UC47; sdd.decided-by: decisions#D131 -->
- **R955** (assumed) The release of the client uses no kept credential: no token or password that can publish the client is stored in the repository, in its settings, or in what runs the release (E886).
  <!-- ail sdd.from: UC47; sdd.decided-by: decisions#D131 -->
- **R956** (assumed) Anyone can learn from npm, for each published version (K59) of the client, from which repository, commit, and run it was built, proven by what ran the build and not only said by the package (E886).
  <!-- ail sdd.from: UC47; sdd.decided-by: decisions#D131 -->
- **R957** (assumed) A version of the client that is not newer than every version that was published before is not published, and the published versions stay as they were. The owner of DNA is not asked for a yes for one that is already known not to be newer (E889).
  <!-- ail sdd.from: UC47; sdd.decided-by: decisions#D131 -->
- **R958** (assumed) A release of the client that is stopped at any moment leaves the version published whole or not at all. In the second case it can be run again (E890).
  <!-- ail sdd.from: UC47; sdd.decided-by: decisions#D131 -->
- **R959** (assumed) What npm shows with a published version (K59) says how to add the client to an application, how to use it, and that it needs an installed DNA (E885).
  <!-- ail sdd.from: UC47; sdd.decided-by: decisions#D131 -->
- **R969** (assumed) Before the first published version (K59), the owner of DNA may put one version of the package on npm by hand, which holds no code, so that npm has the name. Nothing else of the package is put on npm by hand (E886).
  <!-- ail sdd.from: UC47; sdd.decided-by: decisions#D131 -->
- **R970** (assumed) When a version of the client is newer than every version that was published before, passed the tests, and has the yes of the owner of DNA, npm takes it, and the release is not stopped (R958), it is published, and adding the client without naming a version gives it until a newer one is published (E886).
  <!-- ail sdd.from: UC47; sdd.decided-by: decisions#D131 -->
- **R971** (assumed) When npm does not take a version after the yes, such as when it does not trust the release or cannot be reached, the version is not published, the owner of DNA is told the cause, and the release can be run again (E891).
  <!-- ail sdd.from: UC47; sdd.decided-by: decisions#D131 -->
- **R966** (assumed) A release of the client that is started from another branch than main publishes nothing, asks for no yes, and says why (E892).
  <!-- ail sdd.from: UC47; sdd.decided-by: decisions#D131 -->
- **R967** (assumed) A version of the client can be published without a new version of DNA, and a version of DNA can be offered without a new version of the client (E886).
  <!-- ail sdd.from: UC47; sdd.decided-by: decisions#D131 -->
- **R968** (assumed) Once a version of the client is published (K59), the page of the site about programs says how to add the client to an application, how to use it, and that it needs an installed DNA, and gives npm as the way to add it. Before that, the page does not give it (E885, E886).
  <!-- ail sdd.from: UC47; sdd.decided-by: decisions#D131 -->

## Open questions

None open. The questions about this capability are in the parent, so the owner finds them in one place.
