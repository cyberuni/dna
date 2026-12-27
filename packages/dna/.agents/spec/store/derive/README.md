---
metadata:
  ail: "1.0"
  ail.imports.dna-spec: https://github.com/cyberuni/dna/blob/main/spec.md
  ail.imports.store: ../README.md
  ail.imports.ask: ../ask/README.md
  ail.imports.follow: ../follow/README.md
  ail.imports.findings: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/model-findings.md
  ail.imports.issue: https://github.com/cyberuni/dna/issues/16
  ail.imports.decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
---

# Derive

(assumed) An actor learns which of the answers it kept a change has reached.
  <!-- ail -->

The terms, actors, and non-goals of the parent design spec, [DNA store](../README.md), hold here.

An answer is kept by capturing it (UC3) with its sources (K39). This spec says what DNA then tells of it.

## Use cases

### **UC34** (induced) — Learn whether a kept answer still stands (A2.2, A11.2)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D93; sdd.serves: store#{A2.2, A11.2} -->

- **Trigger:** an actor is about to rely on an answer that was worked out earlier, such as a summary.
- **Entry node:** `Q` for the question, `S` for each source, and `A` for the kept answer.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** one or more kept answers (K38); the view in use; and, of the settings of a question, what it is recorded by and whose datums count.
- **Success:** each is reported fresh, stale, or unknown, with each source that makes it so, and what that source gave then and gives now.
- **Extensions:**
  - **UC34.1** (induced) A source gives something else now: the answer is stale, and the source is named (E801 to E804).
    <!-- ail sdd.from: dna-spec -->
  - **UC34.2** (induced) DNA cannot tell for a source: the answer is unknown, unless another source makes it stale (E806, E808).
    <!-- ail sdd.from: dna-spec -->
  - **UC34.3** (assumed) The question names a datum that the store does not hold, or that is no kept answer: refused (E810, E811).
    <!-- ail -->
  - **UC34.4** (assumed) The question names a world time: refused (E812).
    <!-- ail -->

### **UC35** (induced) — Find what a change reaches (A2.2, A5.2, A11.2)
<!-- ail sdd.from: dna-spec, issue; sdd.decided-by: decisions#D98; sdd.serves: store#{A2.2, A5.2, A11.2} -->

- **Trigger:** a source changed, or an actor wants to know what went stale.
- **Entry node:** `D` for the question, and `S` and `A` as in UC34.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the datums that changed, such as those of one change of the feed (K7), or none for every kept answer; which of fresh, stale, and unknown are wanted; the view in use; what the question is recorded by, the scopes, and whose datums count; how many to give, and the kept answer to begin after.
- **Success:** every kept answer that was derived from them, directly or through others, each as UC34 reports it.
- **Extensions:**
  - **UC35.1** (assumed) Nothing was derived from them, or nothing in a wanted state: the answer says so (E815).
    <!-- ail -->
  - **UC35.2** (assumed) There are more than asked for: a part is given, with where to go on (E816).
    <!-- ail -->
  - **UC35.3** (assumed) The question names a datum that the store does not hold and has not dropped, or a world time: refused (E817).
    <!-- ail -->

### **UC50** (assumed) — Learn what holds in the place of a source (A2.2)
<!-- ail sdd.from: UC34; sdd.decided-by: decisions#D150; sdd.serves: store#{A2.2} -->

- **Trigger:** an actor is about to say again what was worked out from a datum, or to name a source, and the datum may have ended.
- **Entry node:** `H` for the question.
- **Entry points:** the local service (primary). The command line asks it for `--derived-from` (reach#R1080) and has no command for it.
- **Inputs:** one or more datums; the view in use; and, of the settings of a question, what it is recorded by and whose datums count.
- **Success:** for each datum, what holds now in its place, which can be the datum itself.
- **Extensions:**
  - **UC50.1** (assumed) Nothing holds in its place: the answer says so, and why (E905).
    <!-- ail -->
  - **UC50.2** (assumed) The question names a datum that the store does not hold or has dropped, or a world time: refused (E906).
    <!-- ail -->

## Decision graph

```mermaid
flowchart TD
  S([A source, as it was read and as it is now])
  S -->|E800: it gives the same, and no other edge applies| s1[It leaves the answer as it is]
  S -->|E801: it is corrected| s2[It makes the answer stale]
  S -->|E802: it gives something else| s2
  S -->|E803: content that it gave was erased| s2
  S -->|E804: a fact that it gives came to be in doubt| s2
  S -->|E805: it is a kept answer, or gives one, that is itself stale or unknown| s3[It makes the answer the same]
  S -->|E806: DNA cannot tell what it gave or gives| s4[It makes the answer unknown]
  A([A kept answer])
  A -->|E807: a source makes it stale| a1[Stale, naming each such source]
  A -->|E808: no source makes it stale, and one makes it unknown| a2[Unknown, naming each such source]
  A -->|E809: every source leaves it as it is| a3[Fresh]
  Q([A question whether kept answers stand])
  Q -->|E810: it names a datum the store does not hold| q1[Refused, naming it]
  Q -->|E811: it names a datum that is no kept answer| q2[Refused, naming it]
  Q -->|E812: it names a world time| q3[Refused]
  Q -->|E813: any other| q4[Each kept answer is reported]
  D([A question for what was derived])
  D -->|E817: it names a datum the store does not hold and has not dropped, or a world time| q1
  D -->|E814: kept answers in a wanted state| d1[Each of them, as reported]
  D -->|E815: none| d2[Told that there is none]
  D -->|E816: more than asked for, or more than are looked at at once| d3[A part, and where to go on]
  H([A question for what holds in the place of a datum])
  H -->|E904: the datum holds, or what took its place does| h1[What holds]
  H -->|E905: nothing does| h2[Told that there is nothing, and why]
  H -->|E906: it names a datum the store does not hold or has dropped, or a world time| h3[Refused, saying why]
```

## Criteria

### UC34

- **R800** (induced) A kept answer is fresh when each of its sources (K39) gives (K41) now what it gave at the moment it was read (K40), and none of them is, or gives, a kept answer that is stale or unknown, and nothing else in these criteria makes it stale or unknown (E800, E809).
  <!-- ail sdd.from: UC34, dna-spec; sdd.decided-by: decisions#D93 -->
- **R837** (induced) A kept answer is stale when what a source gives (K41) now is not what it gave at the moment read, whatever made it differ: a capture, a correction, a correction that was taken back, a merge, another reading rule, or time (E802, E807).
  <!-- ail sdd.from: UC34, dna-spec; sdd.decided-by: decisions#D93 -->
- **R801** (induced) A kept answer is stale when a source that is no reading (K39) is corrected (K24), also when the correction was captured before the answer was or together with it, unless the answer names a moment read, and what was recorded by that moment itself had corrected the source already (E801, E807).
  <!-- ail sdd.from: UC34, dna-spec; sdd.decided-by: decisions#{D93, D95} -->
- **R802** (induced) A kept answer is stale when a source that is a fact stood in the state of its field, or counted in the total of a sum, at the moment read and does not now, such as because its end was reached, another fact ended it, or it was removed (ask#R211, ask#R213, ask#R218, ask#R1032). A fact of a field read as "every" stays in the state after its end (ask#R217), so its end changes nothing, and only its removal does. The facts that now stand in its field are named (E800, E802, E807).
  <!-- ail sdd.from: UC34, dna-spec, ask#{R211, R213}; sdd.decided-by: decisions#D93 -->
- **R803** (induced) A kept answer is stale when the content of a source, or of a fact that a source gives, or of the value of either, was erased after the moment read. Without a moment read that the answer names, a source that is erased always makes it stale (E803, E807).
  <!-- ail sdd.from: UC34, dna-spec; sdd.decided-by: decisions#D95 -->
- **R804** (induced) A kept answer whose source is a thing, such as a person or a message, is stale when a fact about the thing was added, corrected, removed, or ended after the moment read, so that the state of the thing (ask#R201) is another one, apart from what R812 leaves out (E802, E807).
  <!-- ail sdd.from: UC34, dna-spec, ask#R201; sdd.decided-by: decisions#D94 -->
- **R805** (induced) A kept answer whose source is a reading of one field of a thing is stale when the state of that field is another one, and stays fresh when only other fields of the thing change (E800, E802).
  <!-- ail sdd.from: UC34, dna-spec; sdd.decided-by: decisions#D94 -->
- **R806** (induced) A kept answer whose source is a reading of a thing in one role is stale when a datum that asking would return for that role (ask#R258) was added, or is returned no more, such as an effect that names a battle as its cause (E802, E807).
  <!-- ail sdd.from: UC34, dna-spec, findings, ask#R258; sdd.decided-by: decisions#D94 -->
- **R807** (assumed) A kept answer whose source is a set, or a reading of a set in the role `set`, is stale when a member was added, taken away, or given another place. A new fact about a member, such as an edited text, does not make it stale, unless that member is a source too (E800, E802).
  <!-- ail sdd.from: UC34, dna-spec; sdd.decided-by: decisions#D94 -->
- **R808** (induced) A kept answer goes stale without any capture when a fact or a membership that a source gives starts or ends as time passes (E802, E807).
  <!-- ail sdd.from: UC34, dna-spec; sdd.decided-by: decisions#D93 -->
- **R809** (assumed) A kept answer is stale when a fact that is or that a source gives came to be in doubt (ask#R224) after the moment read, and is not stale for that reason once the fact is confirmed (E804).
  <!-- ail sdd.from: UC34, ask#R224; sdd.decided-by: decisions#D93 -->
- **R838** (assumed) A kept answer is stale when a fact that a source gave at the moment read was replaced and then dropped. It is unknown, when nothing makes it stale, for each source of which dropped history hides what it gave or what it gives while nothing shows a difference (E802, E806).
  <!-- ail sdd.from: UC34, dna-spec; sdd.decided-by: decisions#D96 -->
- **R810** (induced) A kept answer is stale when a source is, or gives, a stale kept answer, and unknown when nothing makes it stale and a source is, or gives, an unknown one, through any number of steps. Kept answers that are derived from each other in a loop are fresh when nothing else makes one of them stale or unknown (E805).
  <!-- ail sdd.from: UC34, dna-spec; sdd.decided-by: decisions#D93 -->
- **R811** (induced) A change to a datum that only connects a source in a role that says nothing about it, such as a scene that mentions Ann, does not make an answer derived from that source stale, unless the source is a reading in that role. R804, R807, and R837 say when a fact about the source, a membership of it when it is a set, or a merge of it makes the answer stale (E800).
  <!-- ail sdd.from: UC34, dna-spec; sdd.decided-by: decisions#D94 -->
- **R812** (assumed) For a source that is a thing or a set and no reading, two kinds of facts about it change nothing: those in the fields `awaits`, `read to`, and `dealt with`, and those that are themselves derived from it, from a reading of it, or from a fact about it (E800).
  <!-- ail sdd.from: UC34; sdd.decided-by: decisions#D94 -->
- **R813** (induced) A correction or a fact whose author counts at neither moment, and that is no source itself (R816), changes no report. Those that the question names count for what a source gave and for what it gives. Without any, those count that the schema of the view in use included at each of the two moments (ask#R286), or that it includes now when it was set up after the moment read. So one that was included since makes an answer stale when what it recorded, however early, changes what a source gives (E800, E802).
  <!-- ail sdd.from: UC34, dna-spec; sdd.decided-by: decisions#D93 -->
- **R814** (assumed) A source is read in the scopes that it names, and one that names none in the scopes of the kept answer, or in none when that has none either. A thing or a set that names a scope is read in the scopes of the kept answer too, or in none. A reading that names a start is read as of that point in world time, then and now, so an answer about Ann at chapter 10 stays fresh when something happens to her at chapter 12 (E800, E802).
  <!-- ail sdd.from: UC34, dna-spec; sdd.decided-by: decisions#D97 -->
- **R815** (assumed) A replacement of a kept answer that names no source of its own has the sources and the moment read of the one it replaced, so an edited wording does not hide that the answer is stale. This stays so after the replaced answer was dropped (E800, E807).
  <!-- ail sdd.from: UC34; sdd.decided-by: decisions#D95 -->
- **R816** (assumed) A kept answer is unknown, when nothing makes it stale, for each source that is a datum whose author the question does not count, except a datum that connects nothing (E806, E808).
  <!-- ail sdd.from: UC34; sdd.decided-by: decisions#D96 -->
- **R817** (induced) A kept answer is unknown, when nothing makes it stale, for each source that has no content and connects nothing, and of which nothing is recorded then or now, such as a file that DNA only has an alias for (E806, E808).
  <!-- ail sdd.from: UC34, dna-spec; sdd.decided-by: decisions#D96 -->
- **R818** (assumed) A kept answer is unknown, when nothing makes it stale, for each reading of a part that gives nothing then or now, unless the part is a word of the starting vocabulary or a field in which the store holds a fact (E806, E808).
  <!-- ail sdd.from: UC34; sdd.decided-by: decisions#D96 -->
- **R819** (assumed) A kept answer is unknown, when nothing makes it stale, for each source that names a version or what it observed in another store (E806, E808).
  <!-- ail sdd.from: UC34, store#K6; sdd.decided-by: decisions#D96 -->
- **R820** (assumed) A kept answer that names no moment read is unknown, when nothing makes it stale, for each source that is a fact that had started and no longer held when the answer was captured, or that was still to come by its start and would not hold then any more, because it had been removed, corrected, changed, or overtaken before (ask#R1019). When the answer or a reading names a moment read, and the fact had ended by then already, that source leaves the answer as it is. A fact of several scopes that still held in one of them then does not make the answer unknown (E800, E806).
  <!-- ail sdd.from: UC34; sdd.decided-by: decisions#D95 -->
- **R1089** (assumed) A kept answer is stale when a source is a fact that was still to come at the moment read, and that would have held from its start on, and now would not any more, because it was removed, changed, or overtaken (ask#R1019) before it started. The report gives that fact as what the source gave then, and what holds in its place (R1086) as what it gives now. When it starts as it was recorded, it leaves the answer as it is, though by K41 it gives itself only from then on, since the answer was worked out from the plan. From then on it is judged as a fact that stood at the moment read (R802) (E800, E802, E807).
  <!-- ail sdd.from: UC34; sdd.decided-by: decisions#D150 -->
- **R1152** (assumed) A kept answer is stale when a source, or a thing that a source tells of, is removed (K60) and was not at the moment read. A fact, an alias, a merge, a statement of what kind a thing is, and a reading tell of what they are about, and a membership of its member. When that tells of another in the same way, it is followed to the end. When a membership is on that way, such as for a reading of it, or for a fact about it, the answer is stale too when that membership is removed, and when its set is (R1190, R1191). A thing that was merged is removed when all that it was merged with are too. The report gives that thing as what the source gave then, and nothing as what it gives now. A source that was erased is told only as erased (E803). It is fresh again for that source once the thing is brought back. A thing that was removed at the moment read already makes nothing stale (E802, E807). What this statement says of a thing that a source tells of, on the report, on what is brought back, and on what was removed already, is so for the sets and the memberships of R1190 and R1191 too.
  <!-- ail sdd.from: UC34; sdd.decided-by: decisions#D151 -->
- **R1190** (approved) A kept answer that was worked out from a membership is stale when its set is removed, as it is when the membership itself is removed.
  <!-- ail sdd.from: UC34; sdd.decided-by: decisions#D151 -->
- **R1191** (approved) A kept answer that was worked out from a fact about a membership is stale when the set of that membership is removed.
  <!-- ail sdd.from: UC34; sdd.decided-by: decisions#D151 -->
- **R1153** (assumed) A question for what was derived from something (UC35) gives no kept answer that is removed, or that goes with something removed (ask#R1141), such as a kept fact about it. A question that names such a kept answer is answered (E814).
  <!-- ail sdd.from: UC35; sdd.decided-by: decisions#D151 -->
- **R821** (assumed) A kept answer is unknown, when nothing makes it stale, when the moment read that it or a reading names is neither a point of this store nor a date, or is later than its capture, and for each reading whose start is not on the timeline of its scope, or was not known yet at the moment read. Of a reading whose start was not known yet at the moment read, it is not told that its thing was removed. Of one whose start was known and is not on the timeline, it is (R1152) (E806, E808).
  <!-- ail sdd.from: UC34; sdd.decided-by: decisions#D96 -->
- **R822** (assumed) The report of a kept answer that is stale or unknown names every source that makes it so, apart by the causes E801 to E806, and, where the facts or other datums that it gives differ, those given only then and those given only now. For a source that gives a total (ask#R218), it gives the total then and the total now (E807, E808).
  <!-- ail sdd.from: UC34; sdd.decided-by: decisions#D93 -->
- **R823** (induced) A question that is recorded by an earlier point or moment reports a kept answer as the same question did then, with the time of that point or moment as the present, unless something was erased or dropped since (E813).
  <!-- ail sdd.from: UC34, ask#R231 -->
- **R824** (assumed) A question that names a datum which the store does not hold, or did not hold at the point or moment it is recorded by, is refused, naming it. One that was dropped is refused too, and the refusal says that it was dropped (forget#R424), except where the question names it as what changed or to begin after (E810, E817).
  <!-- ail sdd.from: UC34, UC35, ask#R222 -->
- **R825** (assumed) A question whether a datum stands that is no kept answer (K38) is refused, naming it, and told apart from one that the store does not hold (E811).
  <!-- ail sdd.from: UC34 -->
- **R826** (assumed) A question that names a world time is refused, since each reading says for itself which point it was for (R814) (E812, E817).
  <!-- ail sdd.from: UC34, UC35; sdd.decided-by: decisions#D97 -->
- **R827** (induced) Asking changes nothing in the store: neither the kept answer nor its sources, and no change is given to those who follow (follow#R300) (E813, E814).
  <!-- ail sdd.from: UC34, UC35, dna-spec, follow#R300; sdd.decided-by: decisions#D93 -->
- **R828** (assumed) On the reference machine (K13) at the expected scale (K12), 99 of every 100 single questions, asked one at a time, whether a kept answer stands whose 10 sources are facts of things with 100 facts are answered within 50 ms (E813).
  <!-- ail sdd.from: UC34, store#{K12, K13} -->

### UC35

- **R829** (induced) A question for what was derived from a datum gives every kept answer of which a source is that datum, is a reading of it, or gave or gives (K41) it or a fact about it, and every one that is derived from one of these through any number of steps, each once. When that datum was dropped, only those are promised of which it, or a reading of it, is a source, and those derived from them. Which other kept answers are given as well is not specified, and each is reported as it is (E814).
  <!-- ail sdd.from: UC35, issue; sdd.decided-by: decisions#D98 -->
- **R830** (assumed) A question that names all the datums of one change of the feed (K7), and asks about all scopes concerned, gives every kept answer that this change made stale and that is counted and not corrected. A change to the schema of a view, or to the order of the points of a timeline, is the exception, and a question that names no datum finds what it reached. That a scope gets a timeline of its own, or has it no more, is no exception, also when the same change orders its points (E814).
  <!-- ail sdd.from: UC35, follow#R306; sdd.decided-by: decisions#{D98, D154} -->
- **R831** (assumed) A question that names no datum gives every kept answer of the store, so an actor can ask what is stale without knowing what changed (E814).
  <!-- ail sdd.from: UC35; sdd.decided-by: decisions#D98 -->
- **R832** (assumed) Only kept answers are given that are counted, not corrected, and of a scope (K33) that the question asks about. Each has a place, and they are given in the order of their places: the place of an answer is where it was recorded, and that of a replacement that names no source (R815) is where the answer was recorded that names them. A part says that history was dropped when it would have held, had every state been wanted, an answer that was dropped after the point the question is recorded by (E814).
  <!-- ail sdd.from: UC35, ask#R258 -->
- **R833** (assumed) Each is reported fresh, stale, or unknown exactly as UC34 reports it under the same settings, and a question that names which of these it wants is given no other (E814).
  <!-- ail sdd.from: UC35, UC34 -->
- **R834** (assumed) A question gives at most the kept answers of as many places (R832) as it asks for, or of 100 when it names none, and looks at no more than 1,000 places. A place is never split between parts. When some are left to look at, it says so and names the answer that was recorded at the last place it looked at, also when it gives fewer than were asked for, or none. A question can begin after any datum that it can name (R824), and is then given only kept answers whose place comes after where that datum was recorded (E816).
  <!-- ail sdd.from: UC35; sdd.decided-by: decisions#D98 -->
- **R835** (assumed) Going on after the one that each part names, until none is left, gives every kept answer in a wanted state that nothing changed meanwhile, each once (E816).
  <!-- ail sdd.from: UC35 -->
- **R1073** (assumed) What a search finds by `derived_from` are the kept answers that were worked out from the datum that it names. These are the ones of which a source is that datum or one merged with it by a merge that counts for the question (ask#R255), a reading of it, or a fact about it. When the datum itself says something of another, they are also the ones of which a source can give it: what it is about, a set that it puts something in, or a reading of what it connects that names no part, or the part that it is. And they are the ones that were worked out in the same way from one of these, through any number of steps. When the datum was dropped, only those are promised of which it, or a reading of it, is a source, and those worked out from them. A search gives no other than all these, though a question of UC35 may (R829). By `stale` it finds those that R833 reports as stale, and beside them, as `unsure`, those that it reports as unknown (ask#R1088). Which of them count for the search, with history and without, ask#R1064 and ask#R1067 say, as for any other fact or text, so one that ended or was corrected is found only with history. Such a search that names a world time is refused, as a question of UC35 is (R826) (E814, E817).
  <!-- ail sdd.from: UC35, ask#UC49; sdd.decided-by: decisions#D150 -->
- **R836** (assumed) When a question for what was derived has no kept answer to give, because nothing was derived from the datums, or nothing that is in a state the question wants, it is answered as having none (E815).
  <!-- ail sdd.from: UC35 -->

### UC50

- **R1086** (assumed) What holds in the place of a datum, for a view and the present, is found so. The datum itself does when it was not erased and one of these is true: it is a reading (K39); it connects nothing and was neither corrected nor removed; or it counts, was not corrected, and holds now, or is still to come and will hold when it starts, as recorded so far. A fact in a field that is read as `every` or as a sum holds while it counts there. Otherwise, each datum that took its place directly is looked at in the same way, through any number of steps: one that replaced it, one that follows it, and the fact of its line (ask#R1019) that ended it by ask#R213, also when it was removed before. A datum of several scopes is looked at in each of them, so it can hold itself beside what took its place in another scope. A question `holding` gives this for each datum that it names, as `datum`, with the list `now`. When nothing holds in its place, `now` is empty, and `why` says what became of those that were looked at and that nothing took the place of: `erased` when one of them was; else `removed` when one was removed or withdrawn; else `ended` when one reached its end; and else `not-counted`, since the view does not count who recorded them. Of one that took a place and that the view does not count, `not-counted` is not said. What became of the datum that was asked about is told instead: `erased`, `not-counted`, `removed` also when it was corrected, or else `ended` (E904, E905).
  <!-- ail sdd.from: UC50, UC34; sdd.decided-by: decisions#D150 -->
- **R1090** (assumed) A question `holding` that names a datum which the store does not hold or has dropped, or a world time, is refused, saying why. It takes the view in use, what it is recorded by, and whose datums count, and it changes nothing in the store. When it is recorded by an earlier point or moment, the time of that is the present, as in R823 (E904, E905, E906).
  <!-- ail sdd.from: UC50; sdd.decided-by: decisions#D150 -->

## Open questions

None open. The questions about this capability are in the parent, so the owner finds them in one place.
