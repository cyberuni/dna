---
metadata:
  ail: "0.1"
  ail.imports.dna-spec: https://github.com/cyberuni/dna/blob/main/spec.md
  ail.imports.store: ../README.md
  ail.imports.ask: ../ask/README.md
  ail.imports.decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
---

# Copy

(assumed) What a store holds outlives its files, in a copy that is itself a store.
  <!-- ail -->

The terms, actors, and non-goals of the parent design spec, [DNA store](../README.md), hold here.

## Use cases

### **UC29** (assumed) — Make a copy of a store (A9.5)
<!-- ail sdd.decided-by: decisions#D70; sdd.serves: store#A9.5 -->

- **Trigger:** the person who runs a store wants to keep what it holds safe, such as on another disk, or before a risky change.
- **Entry node:** `C` for the request, and `M` once the copy is begun.
- **Entry points:** the command line (primary); the local service.
- **Inputs:** the store; the place for the copy; who asks; and, when known, why.
- **Success:** a copy (K35) is at that place, and the store went on being used meanwhile.
- **Extensions:**
  - **UC29.1** (assumed) Something is at the place already: refused (E701).
    <!-- ail -->
  - **UC29.2** (assumed) A store cannot be kept at the place: refused (E702).
    <!-- ail sdd.from: store#UC1.3 -->
  - **UC29.3** (assumed) The request names no author, or an author or a reason that the store does not hold or has dropped: refused (E703).
    <!-- ail -->
  - **UC29.4** (assumed) The copy cannot be finished, such as when the disk is full: the actor is told why, and no copy is at the place (E705).
    <!-- ail -->
  - **UC29.5** (assumed) DNA stops before the copy is finished: no copy is at the place, and nobody has to clear up (E706).
    <!-- ail -->
  - **UC29.6** (assumed) Another program is in the middle of reading the store, and does not end that: refused (E719).
    <!-- ail sdd.decided-by: decisions#D158 -->

### **UC30** (assumed) — Go on from a copy (A9.5)
<!-- ail sdd.decided-by: decisions#D70; sdd.serves: store#A9.5 -->

- **Trigger:** the store is lost, damaged, or holds a mistake, or the person wants to try something without touching the store. Or the files of a store were moved or copied by hand.
- **Entry node:** `G`
- **Entry points:** every way into DNA that takes the location of a store: the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the location of the copy, or of the store that was moved, and any request to a store.
- **Success:** a copy that DNA made answers with everything the store held when the copy was made, and takes captures, with nothing to convert or to bring back first. A store that was moved or copied by hand does so too, or the person is told what is missing and how to go on, except in the cases of R1127.
- **Extensions:**
  - **UC30.1** (assumed) The copy and the store are both captured to: each keeps its own, and no identity stands for two datums (E708).
    <!-- ail -->
  - **UC30.2** (assumed) A request to one names a datum or a point that only the other recorded: refused (E709).
    <!-- ail -->
  - **UC30.3** (assumed) What both hold is erased in one: the other keeps it until it is erased there too (E710).
    <!-- ail -->
  - **UC30.4** (assumed) The copy, or another store, is put where a lost or damaged store was, and files of that store are left beside it: they are never mixed, except in the cases of R1127 (E707, E712).
    <!-- ail -->
  - **UC30.5** (assumed) What is at the location is not a copy that DNA made, but the file of a store without a log that it needs, or a log without its store: refused (E716).
    <!-- ail sdd.decided-by: decisions#D157 -->
  - **UC30.6** (assumed) What is at the location is a copy that a person made by hand of a store in use, and its parts do not agree: refused (E717).
    <!-- ail sdd.decided-by: decisions#D157 -->
  - **UC30.7** (assumed) Another program is in the middle of reading the store when it is changed, and does not end that: refused (E718).
    <!-- ail sdd.decided-by: decisions#D158 -->

### **UC32** (assumed) — Learn whether a store is whole (A9.5)
<!-- ail sdd.decided-by: decisions#D88; sdd.serves: store#A9.5 -->

- **Trigger:** the person who runs a store doubts it, such as after a crash or a full disk, or wants to know that a copy can be relied on.
- **Entry node:** `K`
- **Entry points:** the command line (primary); the local service.
- **Inputs:** the store, which may be a copy.
- **Success:** the person knows that the store is whole, or what is wrong with it.
- **Extensions:**
  - **UC32.1** (assumed) Something is wrong with the store: the person is told what (E714).
    <!-- ail -->
  - **UC32.2** (assumed) The store is so damaged that it cannot be opened: refused, saying so (E715).
    <!-- ail -->

## Decision graph

```mermaid
flowchart TD
  C([A request to copy a store])
  C -->|E700: none of the other four| c1[The copy is recorded, and begun]
  C -->|E701: something is at the place, or a copy is being made there| c2[Refused, naming it, and what is there unchanged]
  C -->|E702: a store cannot be kept at the place| c3[Refused, naming it]
  C -->|E703: no author, or an author or a reason the store does not hold or has dropped| c4[Refused, naming what is missing]
  C -->|E719: another program that reads the store prevents a safe answer| c5[Refused, naming that program, and nothing recorded]
  M([A copy that is begun])
  M -->|E704: it is finished| m1[The copy is at the place, and the actor, when still there, is told so]
  M -->|E705: it cannot be finished| m2[No copy is at the place, and the actor is told why]
  M -->|E706: DNA stops before it is finished| m3[No copy is at the place, and DNA cleans up when it next runs]
  G([A request to a copy, or to a store that was copied or moved])
  G -->|E707: it asks about, or follows, what was recorded before the copy was made| g1[Both answer alike]
  G -->|E711: it asks about, or follows, anything later| g5[Answered from what that one holds]
  G -->|E708: it captures, and names only what is held there| g2[Kept there, under an identity that no other copy gives]
  G -->|E709: it names a datum or a point that only the other one recorded| g3[Refused]
  G -->|E710: it erases what both hold| g4[Erased there, and the other one keeps it]
  G -->|E712: what is left of an earlier store there, its files or its service, keeps the copy from being read safely| g6[Refused, naming it]
  G -->|E716: a log is there without its store, or a store without the log that it needs, or with an older one| g7[Refused, naming the log or the store that has it, until both are together or the person goes on without it]
  G -->|E717: it was copied by hand, and its parts do not agree| g8[Refused, and unchanged]
  G -->|E718: it changes the store, and another program that reads the store prevents a safe answer| g9[Refused, naming that program, and nothing of it kept]
  K([A request to check a store])
  K -->|E713: nothing is wrong| k1[Told that it is whole]
  K -->|E714: something is wrong| k2[Told what, and nothing is changed]
  K -->|E715: the store cannot be opened| k3[Refused, saying why]
```

## Criteria

### UC29

- **R700** (assumed) A copy holds every change (R3 of the parent) recorded in the store up to and with the record of the copy, each with the identities, content, connections, and recording it has in the store, and nothing recorded later. What R713 keeps out is not in it. So it holds every change that was confirmed before the copy was asked for (E704).
  <!-- ail sdd.from: UC29; sdd.decided-by: decisions#D70 -->
- **R701** (assumed) When DNA says that a copy is made, the copy is safe on the disk: it is whole after the machine loses power at that moment (E704).
  <!-- ail sdd.from: UC29; sdd.decided-by: decisions#D70 -->
- **R702** (assumed) A copy is one file. Moved or renamed by itself before the first request to it, it still holds all that R700 names (E704).
  <!-- ail sdd.from: UC29; sdd.decided-by: decisions#D70 -->
- **R703** (assumed) On the reference machine (K13) at the expected scale (K12), in a store of facts whose content is at most 100 characters, and with one capture of one datum and one question for the state of a thing with 100 facts sent every 100 milliseconds, a copy to a place on the same disk as the store is finished within 60 seconds, and each of those requests is answered within 1 second (E704).
  <!-- ail sdd.from: UC29; sdd.decided-by: decisions#D70 -->
- **R704** (assumed) No other user of the machine, apart from its administrator, can read or write a copy or what DNA has written of it, also while it is being written (E704).
  <!-- ail sdd.from: UC29, store#A9.4; sdd.decided-by: decisions#D70 -->
- **R705** (assumed) A request to copy to a place where a file or a folder is, or for which a copy is being made, or beside which files are left that DNA would read as part of a store at that place, is refused, naming the place and what is there, which stays as it was. Of several requests for the same free place at the same moment, exactly one is not refused for this (E701).
  <!-- ail sdd.from: UC29; sdd.decided-by: decisions#D70 -->
- **R706** (assumed) A request to copy is refused, naming the place, and no file is left there, when the parent refuses a store at the place (R7, R8 of the parent), when its folder does not exist, when its path is not valid UTF-8, when its disk cannot put a finished file in place in one step, when a file there cannot be kept from other users of the machine, as on many removable disks, or when the local service is given a place that is no full path (E702).
  <!-- ail sdd.from: UC29, store#{R7, R8}; sdd.decided-by: decisions#D72 -->
- **R707** (assumed) A request to copy that names no author, or an author or a reason that the store does not hold or has dropped, is refused, naming what is missing, and nothing is written. When several causes to refuse hold, this one is given first, then that of E702, then that of E701. Only that a disk cannot put a finished file in place in one step is given after that of E701 (E703).
  <!-- ail sdd.from: UC29; sdd.decided-by: decisions#D71 -->
- **R708** (assumed) A place given to the command line without its full path is taken from the folder in which the command was given (E700).
  <!-- ail sdd.from: UC29; sdd.decided-by: decisions#D70 -->
- **R709** (assumed) Each copy that is begun is recorded in the store as a datum, before any content is written to the copy: who asked, when, the place, and why when the actor said so. The record is a capture by the one who asked, and is in the change feed as any other (E700).
  <!-- ail sdd.from: UC29, dna-spec; sdd.decided-by: decisions#D71 -->
- **R710** (assumed) A copy that is begun goes on when the actor who asked for it is gone, and its record stays (E704).
  <!-- ail sdd.from: UC29; sdd.decided-by: decisions#D71 -->
- **R711** (assumed) When a copy cannot be finished, the actor is told the cause, no copy is at the place, and DNA removes what it wrote of the copy and withdraws the record of it, as a capture by the one who asked for the copy. Where the disk of the place cannot be reached, or it or the store cannot be written then, or another program is in the middle of reading the store (R1116), DNA does both by the time it answers the first request to the store that is sent after that has ended, and until then the record stays (E705).
  <!-- ail sdd.from: UC29; sdd.decided-by: decisions#{D70, D71} -->
- **R712** (assumed) When DNA stops before a copy is finished, no copy is at the place, and DNA cleans up as R711 says when it next answers a request to the store. When it stops after the copy is finished, the copy and its record stay, also when the actor was not told and so knows only that the result is not known. Cleaning up removes nothing that DNA did not write for that copy (E704, E706).
  <!-- ail sdd.from: UC29; sdd.decided-by: decisions#{D70, D71} -->
- **R713** (assumed) The file of a copy holds neither the content of a datum whose erasure was accepted, or whose drop was done, before the record of the copy, nor a fingerprint of it, nor anything else made from it, also when that erasure is still pending. The same text captured in another datum is there (E704).
  <!-- ail sdd.from: UC29, store#A12.1; sdd.decided-by: decisions#D71 -->
- **R723** (assumed) A copy never replaces a file or a folder that appeared at its place after it was begun. It cannot be finished then, and what appeared is unchanged (E705).
  <!-- ail sdd.from: UC29; sdd.decided-by: decisions#D70 -->

### UC30

- **R714** (assumed) A question asked as recorded by a point that a copy and the store it was made from both hold, with every setting given, gets the same answer from both, apart from what an erasure or a drop done in only one of them changes in the answer (E707).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#D70 -->
- **R715** (assumed) A copy has the views of the store it was made from, with their schemas and what is in them (E707).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#{D70, D222, D224} -->
- **R716** (assumed) No two datums ever recorded in a store, in copies of it, and in copies of those have the same identity, also when one copy was duplicated by hand before the first request to it and each duplicate was then captured to (E708).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#D70 -->
- **R717** (assumed) A change to a copy changes nothing in the store it was made from, and a change to that store changes nothing in the copy (E708).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#D70 -->
- **R718** (assumed) A request to a copy, or to the store it was made from, that names a datum or a point which only another one recorded is refused, naming it, however much the one asked has recorded since (E709).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#D70 -->
- **R719** (assumed) Following a copy from a point it holds gives every later change in the copy, those it had from the start and those captured to it (E707, E711).
  <!-- ail sdd.from: UC30, store#K14; sdd.decided-by: decisions#D70 -->
- **R720** (assumed) A datum that a copy and the store both hold can be erased in each by the same identity, and erasing it in one leaves it readable in the other (E710).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#D71 -->
- **R721** (assumed) A copy never cleans up, and never withdraws a record, for a copy that was begun in the store it was made from, its own included. A store that a person copied by hand in that time can clean up, and then the copy that is being made ends as one that cannot be finished (R711) (E707).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#{D70, D71} -->
- **R722** (assumed) When a copy or another store is put where files are left that belonged beside an earlier store, and no service of that one runs any more (R724), a request to it is answered with what the copy or that other store holds and nothing of the earlier store, unless it is refused for another cause that these specs name. When the log of an earlier store is among those files, it is refused instead, naming that log, with what was put there and those files unchanged (E707, E712).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#D70 -->
- **R724** (assumed) When a copy is put at the location of a store whose earlier file was removed, moved away, replaced, or written over, while the service of the earlier store still runs, each request sent after that is answered from the copy, or refused, naming why. None is answered from the earlier store, and no capture is confirmed that the copy will not hold, except in the cases of R1127. The same holds when the file that is put there is another store, or one that a person copied by hand (E707, E708, E712).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#{D70, D157} -->
- **R1126** (assumed) DNA never carries on silently with a store that is not whole. Not whole means here that the file of a store and its log do not belong together, that one of them needs what is not in the other, or that something confirmed is cut off from one of them. When that is so, or DNA cannot be sure that it is not, each request to it is refused, other than one that asks for the state of its service or stops it. The refusal says what is missing or does not fit, as far as DNA can know it, and what to do next. It leaves the file of the store and its log as they were, and never says to delete one. R1109 says how a person goes on all the same. None of this holds in the cases of R1127 (E712, E716, E717).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#D158 -->
- **R1127** (assumed) In these cases the files do not tell that something is missing, and requests are answered from what they hold. The file came without its log, and DNA 0.1.0 took the last capture. Or another program put only a part of the log into the file, after the service was killed, or was stopped while another program read the store. Or a person copied the file and the log of a store in use at two moments, and nothing in the two contradicts. Or the log lost its end after the first change in it, as when a copy of it stopped early. Or the log of a store in use was replaced by an older one of the same store, and the service was killed after that, which is a fault, because DNA could notice it and does not yet ([dna#166](https://github.com/cyberuni/dna/issues/166)). Or a store was moved to another drive in use, and a capture was confirmed while its files were being copied. Or another file was copied over that of a running service while DNA was putting the log into it, or had the same size and was written in the same step of the clock of the file system. Then the two can be mixed, and captures that were confirmed can be missing (E711, E712).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#D158 -->
- **R1108** (assumed) The log of a store is the file beside it that can hold its newest captures while a service runs, or after one was killed. An empty log counts as none. A file needs its log when a service took a change (parent R3) since one last stopped with everything in the file. When it is at a place without that log, and no service has it open (reach#R1103), R1126 holds, except in the cases of R1117 and R1127. When the same store is still at the place where the log was last, the refusal names that store and says how to make a copy (K35) of it. Otherwise it names the place where the log was last and the place where it belongs. When another store is at the first one, the refusal says so, and does not name that store as one to copy from (E716).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#D157 -->
- **R1109** (assumed) When a store and its log are together again, requests are answered with every change that the two hold, whichever other files beside the store are missing. Each refusal of R1108 also gives a command with which a person goes on without the log. Once it was run, requests are answered with what the file holds. It counts only for the next service that starts for the store (E711, E716).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#D157 -->
- **R1112** (assumed) When a log that holds something is at a place, no file of a store is there, or an empty one, and no service of that place runs, R1126 holds, the refusal names the log, and no store is made there. It is given before that of reach#R1106. While a service of that place runs and no file is there, reach#R572 or reach#R1106 holds. When the file is emptied while that service runs, it ends, and this statement holds. An empty file that takes the place of one that was deleted or moved away counts as another store, and R724 holds. Once the log is moved away, the place counts as one where no store was, unless reach#R1106 holds (E716).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#D157 -->
- **R1113** (assumed) When the log beside a store belongs to another store, or goes on from another state of the same one, such as when an older copy was written over a store, R1126 holds, and the refusal names the log and says to move it away and to keep it. This holds also when nothing tells of the earlier store but its log. Once the log is moved away, R1108 and R1109 say what a request gets (E712, E717).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#D157 -->
- **R1116** (assumed) A service confirms a change (parent R3) only when the file would be refused if it came to another place without its log (R1108). When another program that is in the middle of reading the store prevents that for 5 seconds, the change is refused, naming that program by its number where the system tells it, and nothing of the change is kept (E718). A copy (R700) is refused in the same way (E719), after the causes of E703 and E702, and before that of E701 (R707). Before the first change after it began, a service puts its log into the file. When its own questions are in the way of that, it breaks them off and holds back new ones, for 5 seconds at most, and then answers them from their beginning. It does that once. A change that was refused only because another program read the store did not do it, so the next change still can. After it was done, no change does it again. While the log is still not in the file then, each change waits for a moment when the service answers no question, for 65 seconds at most. Questions go on being answered meanwhile, except in those 5 seconds. When no such moment comes, the change is refused, and the refusal tells of another program that reads the store, also when there is none. After a refusal, questions are answered without waiting for another program.
  <!-- ail sdd.from: UC29, UC30; sdd.decided-by: decisions#D158 -->
- **R1117** (assumed) When another program copied a store in use as a whole, as a backup of a database does, or put the whole log of a killed service into the file, requests to that file are answered with every change (parent R3) that was confirmed before that, and none is refused for lack of the log. There is one exception. When the copy was made, or the service was killed, while the service was taking its first change since it started, the file is refused as R1108 says, though it is whole (E711, E716).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#D158 -->
- **R1121** (assumed) When the log beside a store goes on from its file, and the log that was left at the last place of the store does so too and holds changes that the first one lacks, R1126 holds. The refusal names both logs, says what to do when the store was moved without its log, and gives a command that opens a store that was copied together with the first one. When a store is still at the last place, nothing is refused (E716).
  <!-- ail sdd.from: UC30; sdd.decided-by: decisions#D158 -->

### UC32

- **R725** (assumed) A check says that a store is whole when every part of its file can be read and what the store keeps to find datums agrees with the datums (what connects each one, the order and the newest members of sets, the aliases, the words as R946 says, what was dropped, what it keeps of what was recorded in each view and of what older entries are part of (store#R1255), and the names of the views), every datum that a datum or a recording connects is in the store, as what is connected or as a role, also as one that was erased or dropped, and every datum of a confirmed capture has its recording. Otherwise it says that the store is not whole (E713, E714).
  <!-- ail sdd.from: UC32; sdd.decided-by: decisions#{D88, D224} -->
- **R726** (assumed) A check of a store that is not whole names what is wrong, at most 100 things, and says when there may be more. It repairs nothing, and changes nothing in the store beyond the cleaning up that any request leads to (R711, R712) (E714).
  <!-- ail sdd.from: UC32; sdd.decided-by: decisions#D88 -->
- **R727** (assumed) A check is of the store at one moment, and other requests are answered while it runs: on the reference machine (K13) at the expected scale (K12), in the store that R728 names, with one capture of one datum sent every 100 milliseconds, each is answered within 1 second (E713, E714).
  <!-- ail sdd.from: UC32; sdd.decided-by: decisions#D88 -->
- **R728** (assumed) On the reference machine (K13) at the expected scale (K12), in a store of facts, 1 million of them with a text of at most 100 characters and the others with a number, a check is finished within 60 seconds (E713).
  <!-- ail sdd.from: UC32; sdd.decided-by: decisions#{D88, D127} -->
- **R729** (assumed) The answer of a check says that content that was changed into other content which can be read may go unnoticed (E713, E714).
  <!-- ail sdd.from: UC32; sdd.decided-by: decisions#{D88, D127} -->
- **R730** (assumed) A request to check a store that cannot be opened, such as one of which every request is told that it is damaged (R9 of the parent), is refused with the cause that any request to it has (E715).
  <!-- ail sdd.from: UC32; sdd.decided-by: decisions#D88 -->
- **R946** (assumed) A check also says that a store is not whole when what DNA keeps to find datums by their words (ask#R935) does not fit the datums: a word of a text does not lead to its datum, or a word leads to an erased or a dropped datum, or to one whose text does not hold it. Datums that DNA has not prepared yet (ask#R941) are no fault (E714).
  <!-- ail sdd.from: UC32, ask#R935; sdd.decided-by: decisions#D127 -->

## Open questions

Q64 and Q65 are kept open by a standing answer of the owner, who did not look at this spec. Q132 to Q137 come from the round of 2026-12-27. The owner said yes to this spec before that round, and was not asked about each of them. The other questions about this capability are in the parent, so the owner finds them in one place.

- Q64: (kept open by the Council's choice, 2026-12-26) Does R1127 name now every case in which a log lost its end, also inside a change? R1127 was mended after the last round. The reviewer of the code read that mend, and no judge did. The cases of a stop while another program reads, and of a file that is copied over one in use, came after that review, which had asked for them.
- Q65: (kept open by the Council's choice, 2026-12-26) Is it clear now that R722 holds only when no service of the earlier store runs, and R724 while one does? R722 was mended after the last round. The reviewer of the code read that mend, and no judge did. That R724 excepts the cases of R1127 came after that review, which had asked for it.
- Q132: (kept open by the Council's choice, 2026-12-27) Does UC30.4 agree now with R1127, which names the cases in which files can be mixed? UC30.4 was mended after the round of 2026-12-27, and no judge has read the mend.
- Q133: (kept open by the Council's choice, 2026-12-27) Do reach#R571 and reach#R572 agree now with R1126, when the file of a store was deleted and its log is left? DNA refuses then, as R1126 says. The two statements said that a new store can be made. They were mended after the round of 2026-12-27, and no judge has read the mend.
- Q134: (kept open by the Council's choice, 2026-12-27) Is it clear now when a store and its log are not whole (R1126)? R1126 said it so widely that each log with captures would count. It was mended after the round of 2026-12-27, and no judge has read the mend.
- Q135: (kept open by the Council's choice, 2026-12-27) Is it clear now which files a refusal leaves as they were (R1126)? R1126 was mended after the round of 2026-12-27, and no judge has read the mend.
- Q136: (kept open by the Council's choice, 2026-12-27) Is the log that is replaced by an older one told as a fault in one place only (R1127)? R1126 told it too. It was mended after the round of 2026-12-27, and no judge has read the mend.
- Q137: (kept open by the Council's choice, 2026-12-27) Is every case of R1127 tested? Three are not: the older log and then a kill, which is a fault ([dna#166](https://github.com/cyberuni/dna/issues/166)), a file that is copied over a store while DNA puts the log into it, and one of the same size in the same step of the clock.
