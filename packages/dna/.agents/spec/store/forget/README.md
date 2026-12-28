---
metadata:
  ail: "1.0"
  ail.imports.dna-spec: https://github.com/cyberuni/dna/blob/main/spec.md
  ail.imports.store: ../README.md
  ail.imports.store-fit: https://github.com/cyberuni/dna/blob/main/.research/dna-store-fit/conclusion.md
  ail.imports.ask: ../ask/README.md
  ail.imports.decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
---

# Forget

(assumed) What must go leaves DNA without a silent gap.
  <!-- ail -->

The terms, actors, and non-goals of the parent design spec, [DNA store](../README.md), hold here.

## Use cases

### **UC13** (induced) — Erase content for good (A9.2, A12.1, A6.1)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D25; sdd.serves: store#{A9.2, A12.1, A6.1} -->

- **Trigger:** an actor finds that something was captured that must not be kept, such as a password.
- **Entry node:** `Z` for the request, `Y` once it is accepted, and `V` for what is asked later.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the datums to erase; the fields, if any, whose facts about them go too, such as the text of a message; who asks; and, when known, why.
- **Success:** the content is gone from every file DNA controls, and the actor knows which copies (K35) may still hold it and which datums attached to them are left with something to read (R432). The datums, what they connect, what is attached to them, and a record of the erasure stay, except for what goes with the whole of a datum (R1160, R1161).
- **Extensions:**
  - **UC13.1** (induced) The datum cannot be erased, such as a recording or the view that always stays: refused (E401).
    <!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D222 -->
  - **UC13.2** (assumed) The store never held the datum: refused (E402).
    <!-- ail -->
  - **UC13.3** (assumed) The datum is already erased: the actor is told so (E403).
    <!-- ail -->
  - **UC13.4** (assumed) The datum was dropped: the actor is told so (E403).
    <!-- ail -->
  - **UC13.5** (induced) A file that DNA controls still holds the content and cannot be cleared yet: the erasure is pending until it is (E405).
    <!-- ail sdd.from: store-fit -->
  - **UC13.6** (assumed) Something attached to the datum can still be read: it stays, and the actor is told what it is (E400, E403).
    <!-- ail sdd.decided-by: decisions#D85 -->
  - **UC13.7** (assumed) The request names no datum or no author, or an author or a reason that the store does not hold or has dropped: refused (E895).
    <!-- ail -->

### **UC14** (induced) — Drop replaced facts (A9.3)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D36; sdd.serves: store#A9.3 -->

- **Trigger:** somebody wants less history kept.
- **Entry node:** `J` for the request, `T` for each replaced fact, and `V` for what is asked later.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the view in use, whose schema says which fields may be dropped; who asks.
- **Success:** replaced facts that nothing depends on are gone, the actor knows which, and no answer hides it.
- **Extensions:**
  - **UC14.1** (assumed) The schema allows no drop: refused (E409).
    <!-- ail sdd.decided-by: decisions#D222 -->
  - **UC14.2** (induced) Something else depends on a replaced fact: that fact stays (E407).
    <!-- ail sdd.from: dna-spec -->

## Decision graph

```mermaid
flowchart TD
  Z([A request to erase])
  Z -->|E400: the datum can be erased| z1[Accepted, and nobody is given the content again]
  Z -->|E401: it is one that R414 or R1166 names| z2[Refused]
  Z -->|E402: the store never held the datum, or a field the request names| z3[Refused, naming it]
  Z -->|E403: a datum it names is already erased or dropped| z4[Told so, and that datum changes only as R1160 and R1162 say]
  Z -->|E895: it names no datum or no author, or an author or a reason the store does not hold or has dropped| z5[Refused, saying what is missing]
  Y([An accepted erasure])
  Y -->|E404: no file that DNA controls holds it| y1[Reported as finished]
  Y -->|E405: a file that DNA controls still holds it| y2[Reported as pending, and finished later]
  J([A request to drop])
  J -->|E408: the schema allows it| j1[Each replaced fact is looked at]
  J -->|E409: the schema allows none| j2[Refused]
  T([A replaced fact of a field that may be dropped])
  T -->|E406: only its recording and its correction are attached| t1[Dropped, and the drop recorded]
  T -->|E407: something else is attached, or it is not corrected as R418 asks| t2[Kept]
  V([A question that reaches what is gone])
  V -->|E410: it was erased| v1[Returned as erased]
  V -->|E411: it was dropped| v2[Told that history was dropped]
```

## Criteria

### UC13

- **R400** (induced) Once an erasure is reported as finished, no file that DNA controls holds the content of an erased datum, a fingerprint of it, or anything else made from it. The same text captured in another datum stays there (E404).
  <!-- ail sdd.from: UC13, dna-spec, store-fit; sdd.decided-by: decisions#{D25, D28} -->
- **R401** (induced) From the moment an erasure is accepted, no question and no change given to a follower holds the erased content, also while the erasure is pending (E400, E405).
  <!-- ail sdd.from: UC13, dna-spec; sdd.decided-by: decisions#D25 -->
- **R402** (induced) A question that reaches an erased datum returns it as erased, which can be told apart from no content and from a datum the store does not hold (E410).
  <!-- ail sdd.from: UC13, dna-spec; sdd.decided-by: decisions#D25 -->
- **R403** (induced) Erasing the content of a datum changes neither its identity nor what it connects, except for the value of a fact (R1160) (E400).
  <!-- ail sdd.from: UC13, dna-spec; sdd.decided-by: decisions#D25 -->
- **R404** (directed) Erasing a datum removes and changes nothing that is attached to it, except as R431, R1160, R1161, and R1162 say (E400).
  <!-- ail sdd.from: UC13, dna-spec; sdd.decided-by: Council 2026-12-22, decisions#D25 -->
- **R405** (induced) Erasing the content of a replacement does not bring back the fact it replaced: the state returns the replacement, as erased (E410).
  <!-- ail sdd.from: UC13, dna-spec; sdd.decided-by: decisions#D25 -->
- **R406** (assumed) An erasure leaves a record, attached to the erased datum, of who asked and when, and why when the actor said so. The record is in the view that DNA has for erasures (store#R1277), and tells nothing of the content (E400).
  <!-- ail sdd.from: UC13, dna-spec; sdd.decided-by: decisions#{D25, D228} -->
- **R407** (induced) An erasure is reported as pending for as long as a file that DNA controls still holds the content (E405).
  <!-- ail sdd.from: UC13, store-fit; sdd.decided-by: decisions#D25 -->
- **R408** (assumed) A pending erasure is finished within 1 minute after what held it up ends while DNA runs, or else within 1 minute after DNA next starts, without anyone asking again (E405).
  <!-- ail sdd.from: UC13, store-fit -->
- **R409** (assumed) An erasure of any datum but those that R414 and R1166 name is accepted, whoever asks for it (E400).
  <!-- ail sdd.from: UC13, dna-spec; sdd.decided-by: decisions#D222 -->
- **R411** (assumed) A request to erase several datums is refused whole, naming the cause, when one of them cannot be erased (R414, R1166) or the store never held one of them. Otherwise those already erased or dropped are named, and the rest are erased (E401, E402, E403).
  <!-- ail sdd.from: UC13; sdd.decided-by: decisions#D222 -->
- **R412** (assumed) A request to erase a datum the store never held is refused, naming it (E402).
  <!-- ail sdd.from: UC13 -->
- **R979** (assumed) A request to erase that names no datum, or no author, is refused, saying which is missing. One that names an author or a reason that the store does not hold or has dropped is refused, naming it (E895).
  <!-- ail sdd.from: UC13 -->
- **R413** (assumed) A request for a datum whose erasure was accepted before is told whether that erasure is pending or finished, and adds no second record for it. Facts that the request names through a field (R431) and that are not erased yet are erased all the same (E400, E403).
  <!-- ail sdd.from: UC13; sdd.decided-by: decisions#D222 -->
- **R414** (assumed) A request to erase a datum of the starting vocabulary, a recording, or a record of an erasure, a drop, or a copy (K35), or DNA's withdrawal of the record of a copy, is refused. The reason a recording names is a datum of its own and can be erased (E401).
  <!-- ail sdd.from: UC13, dna-spec; sdd.decided-by: decisions#D37 -->
- **R415** (assumed) The state of a field read as a sum gives no total when one of its facts is erased, and names that fact (E410).
  <!-- ail sdd.from: UC13, dna-spec; sdd.decided-by: decisions#D25 -->
- **R430** (assumed) The answer to a request to erase that is not refused names each copy (K35) that may still hold the content of a datum it names, with when the copy was begun and its place: each one recorded after that datum and before its erasure or its drop, except one that DNA itself withdrew, and except the store that is asked. When that store is itself a copy and held the datum from the start, the answer also says that the store it was made from, and other copies of that store, may still hold the content (E400, E403).
  <!-- ail sdd.from: UC13, store#A12.1; sdd.decided-by: decisions#D71 -->
- **R431** (assumed) A request to erase that names fields also names each fact in one of those fields that is about nothing but datums that the request lists itself, or things or notes that were erased as a whole before (R1161), also when that fact was corrected, withdrawn, or replaced. A fact in those fields that is about something else too stays, does not have the request refused, and is named as R432 says. A fact about such a fact, or about a duplicate of the datum, is not named this way. A field that the store never held has the request refused, naming it (E400, E402).
  <!-- ail sdd.from: UC13; sdd.decided-by: decisions#{D85, D222} -->
- **R432** (assumed) The answer to a request to erase that is not refused names what is left: each datum that connects a datum the request names, that is neither erased nor dropped once the request is done, and that has something to read: content, a datum in the role value, or, when it is no fact, membership, or alias, a fact about it with either. A message has its text in such a fact, and so has a removal that somebody gave a remark. Each is named with the role it connects the datum in and, for a fact, its field, and with what it is to the datum: a fact about it, a fact whose value it is, an alias of it, the text of an alias of it, merged with it, a reason, or something else that connects it. What a fact is about beside the datums named is named with it, but for a thing or a note that was erased as a whole. An alias that stays is named only as R1165 says, and with its text. The answer also names, with the role `why`, each datum with something to read that a fact which the request erases, or which was erased before and is named, was said because of. The answer leaves out recordings, records of an erasure, a drop, or a copy (K35), and memberships whose content is a place or nothing. When more than 10,000 datums connect the datums named and do not go themselves, it looks at 10,000 of them, and says that there may be more. What goes is not counted. Of those it looks at, it names all that are left when they are at most 100, and otherwise 100 of them and that there may be more (E400, E403).
  <!-- ail sdd.from: UC13; sdd.decided-by: decisions#D85 -->
- **R1160** (assumed) What a fact or an alias says by what it connects goes with it. An erasure of a fact takes away its connection to the datum in the role value. An erasure of the datum that connects an alias erases the text of the alias too, whether the request names that datum itself or R1161 does. The text stays only when it connects something itself, or when something still needs it: an alias that is not erased; any other datum that connects it in another role than alias, erased or not, except to correct, withdraw, or remove it, and except a fact that goes too and whose value it is; or a recording that names it as its reason. A text that stays is named as left (R432) with the role alias, and stays the text of an alias, so it is no thing and no note. An alias that is erased leads nowhere, also when its text stays. Where an earlier DNA erased the datum, what it said goes when a request names it again (E400).
  <!-- ail sdd.from: UC13; sdd.decided-by: decisions#{D151, D222} -->
- **R1161** (assumed) A request to erase can ask for the whole of one or more datums. It then erases the datums; every fact about them in any version; every datum that connects an alias to them, in any version; and every fact about one of these facts or aliases, or about a place of the datums in a set, through any number of steps. Of these facts and aliases it erases only those that tell, in the end, of no datum that the request does not name. The value of a fact does not count for this, and neither does a thing or a note that was erased as a whole before: it holds nothing back. A fact about two things, or an alias that leads to two, goes when the request names both, when the other one was erased as a whole before, or when the request names the fact or the alias itself. Otherwise it stays, and is named as left (R432), for a fact with the other datums that it is about. A fact about one that stays so stays with it, and is named too (E400).
  <!-- ail sdd.from: UC13; sdd.decided-by: decisions#{D151, D222} -->
- **R1162** (assumed) When a thing or a note was erased as a whole, it is removed from then on (K60) in every view and at every world time, and a request to remove it, or to remove the record of the erasure, is refused. This is so too when its content was erased before, and that first request for the whole is recorded as well, as an exception to R413. Its identity still leads to it, as erased, with who erased it and when. A fact that is erased as a whole stays in the state of its field, as erased (R405) (E400, E410).
  <!-- ail sdd.from: UC13; sdd.decided-by: decisions#D151 -->
- **R1163** (assumed) A request to erase can ask for only the facts in the fields that it names, and then the datum itself stays as it is (E400).
  <!-- ail sdd.from: UC13; sdd.decided-by: decisions#D151 -->
- **R1164** (assumed) A request to erase can ask what would be erased. The answer is the one that the erasure would get, and nothing changes. It is answered as a question is, so no capture waits for it (E400).
  <!-- ail sdd.from: UC13; sdd.decided-by: decisions#D151 -->
- **R1165** (assumed) For the whole of a datum, what is left (R432) also names each datum that says why something was recorded that was erased, or why the datum was removed, merged, or put in a set, each datum that is merged with it, directly or through others, and each alias of it that stays and whose text can still be read. When a request names fields and does not ask for the whole, the answer also names each datum merged with it that still has a fact with something to read in one of the fields, with that field (E400).
  <!-- ail sdd.from: UC13; sdd.decided-by: decisions#D151 -->
- **R1166** (assumed) A request to erase the whole of the view in use is refused. The view that always stays (capture#R1141) is not erased, neither as a whole nor only its content, whatever view is in use and whether one is named or not. Such a request is refused whole, also when it only asks what would be erased (R1164). The facts in its fields can still be erased (R1163) (E401).
  <!-- ail sdd.from: UC13; sdd.decided-by: decisions#D151 -->
- **R1177** (assumed) The answer to a request to erase names each datum that a fact which the request lists is about, and each fact that an earlier DNA erased whose connection to its value goes only now (R1160) (E400).
  <!-- ail sdd.from: UC13; sdd.decided-by: decisions#D151 -->

### UC14

- **R416** (assumed) A drop removes each fact of the fields the schema names that is about something that is seen in the view in use now, at the drop, and that a question for history sees there (store#{R12, R1202}), that a replacement corrects, and to which nothing but its recording and replacements of it is attached. What is about something that only another view or only history sees stays (E406, E408).
  <!-- ail sdd.from: UC14, dna-spec; sdd.decided-by: decisions#D36 -->
- **R1276** (assumed) A drop is refused when the schema of the view in use allows none (E409).
  <!-- ail sdd.from: UC14; sdd.decided-by: decisions#D222 -->
- **R417** (induced) A replaced fact to which anything else is attached stays after a drop, and can be read (E407).
  <!-- ail sdd.from: UC14, dna-spec -->
- **R418** (assumed) A drop takes a fact only when it is corrected in the whole store (K24), and its author recorded a correction of it too, and did not take that back. So what Hanna said, and only somebody else replaced, stays, and can still be found among what Hanna said. And when Hanna replaced one value by another, and Ada withdrew the second, the first holds again and stays (E407).
  <!-- ail sdd.from: UC14; sdd.decided-by: decisions#{D19, D221, D233} -->
- **R419** (induced) A fact that was withdrawn with nothing in its place stays after a drop (E407).
  <!-- ail sdd.from: UC14, dna-spec -->
- **R420** (induced) A question says that history was dropped when, before the drop, its answer would have held the dropped fact, or would have been different without it apart from what a replacement took over from it (E411).
  <!-- ail sdd.from: UC14, dna-spec -->
- **R421** (induced) Every other question gives the same answer after the drop as before it, also when it only left the dropped fact out as corrected, except that one for words also says that history was dropped where ask#R940 has it (E406).
  <!-- ail sdd.from: UC14, dna-spec; sdd.decided-by: decisions#{D2, D127} -->
- **R422** (induced) After a drop, each replacement of a dropped fact still has the scope, start, end, cause, source, and followed fact that it took from that fact, and still corrects everything that fact corrected (E406).
  <!-- ail sdd.from: UC14, dna-spec; sdd.decided-by: decisions#D37 -->
- **R423** (assumed) Once a drop is reported as done, no file that DNA controls holds the content of a dropped fact, a fingerprint of it, or anything else made from it. The same content captured in another datum stays there (E406).
  <!-- ail sdd.from: UC14; sdd.decided-by: decisions#{D28, D127} -->
- **R424** (assumed) A question that names a dropped fact by its identity, or a request to erase it, is told that it was dropped (E403, E411).
  <!-- ail sdd.from: UC13, UC14; sdd.decided-by: decisions#D222 -->
- **R425** (assumed) After the replacement of a dropped fact is withdrawn, the state of the field says that history was dropped (E411).
  <!-- ail sdd.from: UC14, dna-spec -->
- **R426** (assumed) A drop is recorded with who asked, when, and the identity of each fact it removed. A drop that finds nothing to remove is answered so, and leaves no record (E406, E408).
  <!-- ail sdd.from: UC14 -->
- **R978** (assumed) The answer to a drop names each fact it removed, and the record of the drop when there is one (E406, E408).
  <!-- ail sdd.from: UC14 -->
- **R1284** (assumed) A request to drop can ask what would be dropped. The answer is the one that the drop would get, without a record, and nothing changes (E406, E408).
  <!-- ail sdd.from: UC14; sdd.decided-by: decisions#D222 -->
- **R428** (assumed) When a capture that connects a replaced fact and a drop of that fact arrive at the same moment, either the capture is refused, or the fact stays (E406, E407).
  <!-- ail sdd.from: UC14; sdd.decided-by: decisions#D30 -->
- **R429** (assumed) DNA drops no fact that nobody asked it to drop (E408).
  <!-- ail sdd.from: UC14 -->

## Open questions

None open. The questions about this capability are in the parent, so the owner finds them in one place.
