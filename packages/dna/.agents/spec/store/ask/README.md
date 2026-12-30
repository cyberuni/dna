---
metadata:
  ail: "0.1"
  ail.imports.dna-spec: https://github.com/cyberuni/dna/blob/main/spec.md
  ail.imports.store: ../README.md
  ail.imports.store-fit: https://github.com/cyberuni/dna/blob/main/.research/dna-store-fit/conclusion.md
  ail.imports.derive: ../derive/README.md
  ail.imports.capture: ../capture/README.md
  ail.imports.decisions: https://github.com/cyberuni/dna/blob/main/packages/dna/docs/decisions.md
  ail.imports.datums: ../reach/datums/README.md
  ail.imports.views: ../reach/views/README.md
  ail.imports.reach: ../reach/README.md
---

# Ask

(assumed) An actor learns what holds, as of any moment it names.
  <!-- ail -->

The terms, actors, and non-goals of the parent design spec, [DNA store](../README.md), hold here.

## Use cases

### **UC6** (induced) — Learn what holds for a thing (A1.2, A5.2, A6.1, A8.1, A10.1, A11.2)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#{D2, D23}; sdd.serves: store#{A1.2, A5.2, A6.1, A8.1, A10.1, A11.2} -->

- **Trigger:** an actor wants to know what holds for a thing, or for one field of it.
- **Entry node:** `F` for each fact, `B` for a fact with a cause, `L` for a field, and `Q` for the question.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the thing; a field, or all fields; the view in use; and any of the four settings the actor chooses.
- **Success:** for each field, the facts its reading rule leaves, each with its recording, or their total for a sum, or that nothing holds.
- **Extensions:**
  - **UC6.1** (assumed) The question names a datum the store does not hold: refused (E214).
    <!-- ail -->
  - **UC6.2** (induced) No fact is left: the answer says that nothing holds (E209).
    <!-- ail sdd.from: dna-spec -->
  - **UC6.3** (assumed) A field is read as a sum and a fact is no number: no total is given (E212).
    <!-- ail -->
  - **UC6.4** (assumed) The schema gives the field more than one reading rule, or one that asking does not offer: it is read by its default rule (R216), and the answer says so (E213).
    <!-- ail -->
  - **UC6.5** (assumed) The start or the end of a fact is not on the timeline of its scope: the fact is reported as unplaced (E205).
    <!-- ail -->
  - **UC6.6** (induced) The cause of a fact was corrected, and neither the fact nor a confirmation of it was captured with the correction or since: the fact is reported as in doubt (E206).
    <!-- ail sdd.from: dna-spec -->
  - **UC6.7** (induced) The answer reaches an erased or a dropped fact: see [Forget](../forget/README.md).
    <!-- ail sdd.from: dna-spec -->

### **UC7** (induced) — Learn what held at another moment (A10.1, A11.2)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D2; sdd.serves: store#{A10.1, A11.2} -->

- **Trigger:** an actor wants to know what held at a point in the world, what was believed at an earlier moment, or both.
- **Entry node:** `Q` for the question, and `F` for each fact.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the inputs of UC6, with a point in world time, a point or a moment in author time (R292), or both.
- **Success:** the answer for those points.
- **Extensions:**
  - **UC7.1** (assumed) The moment in author time is later than now: refused (E215).
    <!-- ail -->
  - **UC7.2** (assumed) The point in world time is not on the timeline of one of the scopes named, or of the facts in no scope when they are asked for: refused (E216).
    <!-- ail -->
  - **UC7.3** (assumed) The question is recorded by a point this store never gave: refused (E214).
    <!-- ail -->
  - **UC7.4** (assumed) The view in use was set up after that point or moment: refused (E236).
    <!-- ail -->

### **UC8** (induced) — See who disagrees (A11.2, A8.1)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#{D19, D37}; sdd.serves: store#{A11.2, A8.1} -->

- **Trigger:** an actor wants to know which sources say different things, or what is left out by counting only some.
- **Entry node:** `L` for a field, and `Q` for the question.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the inputs of UC6, with whose datums to count, or everyone's.
- **Success:** every fact that is left, with its author and its source, and none chosen over another. A sum gives its total instead.
- **Extensions:** none, the refusals of UC6 cover this question too.

### **UC9** (induced) — Read the members of a set (A1.2, A2.1, A5.4, A8.1)
<!-- ail sdd.from: dna-spec; sdd.serves: store#{A1.2, A2.1, A5.4, A8.1} -->

- **Trigger:** an actor wants the members of a set by list, such as the messages of a thread.
- **Entry node:** `M` for each membership, and `Q` for the question.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the set; the fields whose state is wanted for each member, if any; the view in use; any of the four settings the actor chooses; and, for a part, how many members, and from which end or continuation (K32).
- **Success:** the members, in order, each with the state of the fields asked for.
- **Extensions:**
  - **UC9.1** (assumed) The set has no member: the answer says so (E220).
    <!-- ail -->
  - **UC9.2** (assumed) Members share a position, or have none: they are still in one fixed order (E218).
    <!-- ail -->
  - **UC9.3** (assumed) The actor asks for a part of the members: that part is given, with whether there is more (E232).
    <!-- ail -->
  - **UC9.4** (assumed) The continuation belongs to another question, or this store never gave it: refused (E234).
    <!-- ail -->

### **UC54** (assumed) — See which lists there are (A6.1, A8.1)
<!-- ail sdd.serves: store#{A6.1, A8.1}; sdd.decided-by: decisions#D292 -->

- **Trigger:** an actor wants the lists that somebody made, without knowing what they are called.
- **Entry node:** `J` for the lists, and `Q` for the question.
- **Entry points:** the local service (primary); the command line.
- **Inputs:** the view in use; whose lists, or everyone's; and, for a part, how many, and from which end or continuation (K32).
- **Success:** the lists, the one recorded last first, each with how many things are on it.
- **Extensions:**
  - **UC54.1** (assumed) There is none: the answer says so (E933).
    <!-- ail -->

### **UC10** (induced) — Reach a datum by another name (A3.1)
<!-- ail sdd.from: dna-spec; sdd.serves: store#A3.1 -->

- **Trigger:** an actor has an alias, the name, or a duplicate of a datum it wants.
- **Entry node:** `H` for an alias, `K` for a name, `G` for a merge, and `Q` for the question.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the alias, the name, or the datum; the view in use; any of the four settings the actor chooses.
- **Success:** the datum the alias leads to, the datums that have the name, or one answer for everything that is merged with the datum.
- **Extensions:**
  - **UC10.1** (assumed) The alias is attached (K34) to no datum: the answer says so (E222).
    <!-- ail -->
  - **UC10.2** (assumed) The alias is attached (K34) to more than one datum: all of them are returned (E223).
    <!-- ail -->
  - **UC10.3** (induced) The merge was withdrawn: the two datums are apart again, unless another merge joins them (E225).
    <!-- ail sdd.from: dna-spec -->
  - **UC10.4** (assumed) A question by alias has a world time that is no date, such as a chapter: refused (E235).
    <!-- ail -->
  - **UC10.5** (assumed) No datum has the name: the answer says so (E241).
    <!-- ail sdd.from: UC10; sdd.decided-by: decisions#D145 -->

### **UC11** (induced) — Find datums by what they connect (A3.2, A4.1, A6.1)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D26; sdd.serves: store#{A3.2, A4.1, A6.1} -->

- **Trigger:** an actor wants the datums attached to a datum, such as all facts that name a battle as their cause.
- **Entry node:** `N` for a match, and `Q` for the question.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** one or more datums, each with a role or with any role; whether corrected datums are wanted too; the view in use; any of the four settings the actor chooses; and, for a part, how many matches, and from which end or continuation (K32).
- **Success:** every datum that connects them so.
- **Extensions:**
  - **UC11.1** (assumed) Nothing matches: the answer says so (E227).
    <!-- ail -->
  - **UC11.2** (assumed) The actor asks for a part of the matches: that part is given, with whether there is more (E233).
    <!-- ail -->
  - **UC11.3** (assumed) The continuation belongs to another question, or this store never gave it: refused (E234).
    <!-- ail -->

### **UC15** (induced) — Follow connections several steps out (A13.1, A3.2)
<!-- ail sdd.from: dna-spec, store#K21; sdd.serves: store#{A13.1, A3.2} -->

- **Trigger:** an actor wants to know what lies several steps away from a datum in a network of small facts.
- **Entry node:** `W` for the connections, and `Q` for the question.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the datum to start from; the ways of being joined that a step (K22) may use; how many steps, or as far as they go; the most datums to return; the view in use; and any of the four settings the actor chooses but whose datums count.
- **Success:** every datum within that many steps, each with one shortest way to it.
- **Extensions:**
  - **UC15.1** (assumed) The network loops: the question still ends (E229).
    <!-- ail -->
  - **UC15.2** (assumed) More datums can be reached than the actor asked for: the answer says that it is not whole (E230).
    <!-- ail -->
  - **UC15.3** (assumed) No datum can be reached: the answer says so (E231).
    <!-- ail -->
  - **UC15.4** (assumed) The question names whose datums count: refused (E927).
    <!-- ail -->

### **UC31** (assumed) — Ask for what is left (A1.2, A2.1)
<!-- ail sdd.decided-by: decisions#D87; sdd.serves: store#{A1.2, A2.1} -->

- **Trigger:** an actor wants only what still needs it, such as messages not read, not dealt with, or not answered.
- **Entry node:** `M` for a member, `N` for a match, and `Q` for the question.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the inputs of UC9 or UC11; conditions that leave a member or a match out; and, when wanted, a datum to begin after, such as the last message the actor read.
- **Success:** the members or the matches that no condition leaves out, in their order, from after that datum on.
- **Extensions:**
  - **UC31.1** (assumed) Nothing is left: the answer says so (E220, E227).
    <!-- ail -->
  - **UC31.2** (assumed) The datum to begin after has no place in the set in any scope asked about (R299), or the question also asks to go back from the last: refused (E238).
    <!-- ail -->

### **UC45** (assumed) — Find datums by the words they say (A6.1, A11.2)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D127; sdd.serves: store#{A6.1, A11.2} -->

- **Trigger:** an actor remembers words that were said, and does not have an alias or an identity of what it looks for.
- **Entry node:** `S` for the question.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** one or more words; whether corrected datums are wanted too; the view in use; any of the four settings the actor chooses; and, for a part, how many matches, and from which end or continuation (K32).
- **Success:** the datums that say all the words, each with what it connects and its recording.
- **Extensions:**
  - **UC45.1** (assumed) The question holds no word: refused (E877).
    <!-- ail sdd.from: UC45 -->
  - **UC45.2** (assumed) Nothing matches: the answer says so (E876).
    <!-- ail sdd.from: UC45 -->
  - **UC45.3** (assumed) The actor asks for a part of the matches, or more datums match than one part holds: a part is given, with whether there is, or may be, more (E875).
    <!-- ail sdd.from: UC45 -->
  - **UC45.4** (assumed) The continuation belongs to another question, or this store never gave it: refused (E234).
    <!-- ail sdd.from: UC45 -->
  - **UC45.5** (assumed) A dropped fact could have been a match: the answer says that history was dropped (E879).
    <!-- ail sdd.from: UC45 -->

### **UC48** (assumed) — See the things and notes that were recorded last (A6.1, A11.2)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D148; sdd.serves: store#{A6.1, A11.2} -->

- **Trigger:** an actor comes to a store, or back to one, and wants to see what was put there last.
- **Entry node:** `T` for the question.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** how many, and, when wanted, a datum to go on before; the fields to give with each; and, when wanted, the view in use and any of the settings that UC45 takes but for a scope and a world time.
- **Success:** the things and notes, the one recorded last first, each with its recording and the state of the fields.
- **Extensions:**
  - **UC48.1** (assumed) There is none: the answer says so (E897).
    <!-- ail sdd.from: UC48 -->

### **UC49** (assumed) — Find a thing by all that is known of it (A6.1, A11.2)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D150; sdd.serves: store#{A6.1, A11.2} -->

- **Trigger:** an actor looks for a thing or a note, and knows some words, a fact, or what it was worked out from, and not what it is called.
- **Entry node:** `Z` for the question.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** words, facts as a field with a value, datums that it was derived from, and whether it is stale, at least one of these; whether what no longer holds is wanted too; how many to give; the view in use; and any of the four settings the actor chooses.
- **Success:** each thing or note that fits all of it, once, with what of it fitted.
- **Extensions:**
  - **UC49.1** (assumed) Nothing is asked for, or the words hold no word: refused (E899).
    <!-- ail sdd.from: UC49 -->
  - **UC49.5** (assumed) A datum, a field, or a scope that it names by its identity is one that the store does not hold and has not dropped, or it asks for what was derived or is stale and names a world time: refused (E903).
    <!-- ail sdd.from: UC49 -->
  - **UC49.2** (assumed) Nothing fits: the answer says so (E900).
    <!-- ail sdd.from: UC49 -->
  - **UC49.3** (assumed) More fit than are asked for, or more has to be looked at than DNA looks at: the first are given, with how many there are, or that there are at least so many (E901).
    <!-- ail sdd.from: UC49 -->
  - **UC49.4** (assumed) More fits in a scope that was not asked about: the answer names the scope (E902).
    <!-- ail sdd.from: UC49 -->

### **UC52** (assumed) — Ask when something was removed (A2.1, A10.1)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D151; sdd.serves: store#{A2.1, A10.1} -->

- **Trigger:** an actor asks anything of a store in which something was removed, or asks what was removed.
- **Entry node:** `Y`
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the question, with its settings.
- **Success:** what was removed is in no answer about what holds, and can still be found and brought back.
- **Extensions:**
  - **UC52.1** (assumed) The question names the removed datum by its identity: it is answered (E921).
    <!-- ail -->
  - **UC52.2** (assumed) The question names a removed view by its name: refused (E922).
    <!-- ail -->

### **UC53** (assumed) — See which fields there are (A6.1, A11.2)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D275; sdd.serves: store#{A6.1, A11.2} -->

- **Trigger:** an actor is about to say something of a thing, or to ask by what was said, and wants to know in which field.
- **Entry node:** `I`
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the view in use, or the whole store; and, when wanted, one field, or how many and a field to go on after.
- **Success:** each field, with what it is called, what it is for, and how often it is used.
- **Extensions:**
  - **UC53.1** (assumed) Nobody made a field there: the answer says so, and gives those of DNA (E929).
    <!-- ail sdd.from: UC53 -->

## Decision graph

```mermaid
flowchart TD
  F([A fact about the thing and the field])
  F -->|E200: it is not counted, or not seen in the view| f1[Left out]
  F -->|E201: it is corrected| f2[Left out]
  F -->|E202: counted, not corrected, and holds at the chosen world time| f3[In the answer with its recording, or in the total of a sum]
  F -->|E203: it has not started| f4[Left out]
  F -->|E204: it has ended| f5[Left out, except where the rule is every, or is a sum and only a following or later fact ended it]
  F -->|E890: a removal of it is in effect| f7[Left out under any reading rule, and given only where corrected datums, or facts that do not hold, are asked for too]
  F -->|E205: its start or its end is not on the timeline of its scope| f6[Reported as unplaced]
  B([A fact that names a cause])
  B -->|E206: the cause is corrected, and neither the fact nor a confirmation of it was captured with the correction or since| b1[Reported as in doubt, on the fact or on its total]
  B -->|E207: the cause is not corrected, or the fact or a confirmation of it was captured with the correction or since| b2[Not in doubt]
  L([What is left for a field])
  L -->|E208: read as current, by the schema or by default, one fact or more| l1[All of them, each with its recording]
  L -->|E209: no fact| l2[Nothing holds]
  L -->|E210: read as every, by the schema or by default| l3[All that started]
  L -->|E211: read as a sum of numbers| l4[The total, naming each fact in doubt]
  L -->|E212: read as a sum, and a fact is no number| l5[No total, and that fact named]
  L -->|E213: more than one reading rule, or one other than current, every and a sum| l6[Read by its default rule, and the answer says so]
  Q([A question])
  Q -->|E214: it names a datum the store does not hold, or a point it never gave| q1[Refused, naming it]
  Q -->|E215: recorded by a moment later than now| q2[Refused]
  Q -->|E216: a world time that is not on the timeline of one of the scopes asked about, those in no scope counting when asked for| q3[Refused whole, naming the scope]
  Q -->|E234: it goes on from a continuation of another question, or one this store never gave| q5[Refused]
  Q -->|E235: it asks by alias, and its world time is no date| q6[Refused, naming the world time]
  Q -->|E236: recorded by a point or a moment before the view in use was set up| q7[Refused, naming the view]
  Q -->|E238: it begins after a datum that has no place in the set in any scope asked about, or also goes back from the last| q8[Refused, naming that datum]
  Q -->|E217: its settings can be met| q4[Answered by them, or by the defaults]
  M([A membership of the set])
  M -->|E218: counted, not corrected, and holds, and its member is seen in the view| m1[Its member is returned, in order]
  M -->|E237: a condition of the question leaves its member out| m5[It gives no member]
  M -->|E219: any other| m2[It gives no member]
  M -->|E220: there is none| m3[The set has no member]
  M -->|E232: a part of the members is asked for| m4[That part, and whether there is more]
  J([A question for the lists])
  J -->|E932: lists are there, and are seen in the view| j1[Each, with how much is on it, in parts]
  J -->|E933: none is| j2[Told that there is none]
  H([An alias])
  H -->|E221: attached to one datum| h1[That datum]
  H -->|E222: attached to no datum| h2[Told that nothing has it]
  H -->|E223: attached to several datums| h3[All of them]
  K([A name])
  K -->|E240: the field name of one datum or more holds it| k1[All of them]
  K -->|E241: that of no datum does| k2[Told that nothing is called so]
  G([A thing with a merge])
  G -->|E224: the merge is counted, and not corrected| g1[One answer for all that are one]
  G -->|E225: the merge is not counted, or is corrected| g2[Its own facts, and those of what other merges join to it]
  N([A question for what connects a datum])
  N -->|E226: datums match, and are seen in the view| n1[Every match]
  N -->|E239: a condition of the question leaves the match out| n4[It is not given]
  N -->|E227: none does| n2[Told that there is none]
  N -->|E233: a part of the matches is asked for| n3[That part, and whether there is more]
  W([A question that follows connections])
  W -->|E228: datums within the steps| w1[Each of them, with a way to it]
  W -->|E229: a way leads back to a datum already reached| w2[Not followed again]
  W -->|E230: more datums than asked for| w3[Told that the answer is not whole]
  W -->|E231: none| w4[Told that there is none]
  W -->|E927: it names whose datums count| w5[Refused, saying that it takes no names]
  S([A question for words])
  S -->|E875: datums say every word| s1[Each is given, the one recorded last first, in parts]
  S -->|E876: none does| s2[Told that there is none]
  S -->|E877: it holds no word| s3[Refused]
  S -->|E878: a datum that says the words was erased or dropped| s4[It is not given]
  S -->|E879: a dropped fact could have been a match| s5[Told that history was dropped]
  S -->|E880: the store holds datums captured before DNA kept anything to find them by| s6[The same answer, while DNA prepares them and after]
  T([A question for what was recorded last])
  T -->|E896: there are things or notes| t1[Each is given, the one recorded last first, in parts]
  T -->|E897: there is none| t2[Told that there is none]
  Z([A search])
  Z -->|E898: things or notes fit every part| z1[Each is given once, with what fitted]
  Z -->|E899: it asks for nothing, or its words hold no word| z2[Refused]
  Z -->|E903: it names a datum, a field or a scope that the store does not hold and has not dropped, or a world time beside what was derived or is stale| z6[Refused, saying why]
  Z -->|E900: none fits| z3[Told that there is none]
  Z -->|E901: more fit than are asked for, or more is to be looked at than DNA looks at| z4[The first are given, with how many there are, or at least are]
  Z -->|E902: some fit in a scope that was not asked about| z5[That scope is named]
  Y([A question in a store with a removed datum])
  Y -->|E920: it asks what holds| y1[An answer without the datum and what only tells of it]
  Y -->|E921: it names the datum by its identity, or asks for what no longer holds too| y2[The datum, with what removed it]
  Y -->|E922: it names a removed view by its name| y3[Refused, giving its identity]
  Y -->|E923: the datum was brought back| y4[The answer from before the removal]
  Y -->|E924: it asks what is removed| y5[Each removal in effect]
  I([A question for the fields])
  I -->|E928: somebody made one that is there| i1[Each is given, with how often it is used]
  I -->|E929: nobody did| i2[Told so, with the fields of DNA]
```

## Criteria

### UC6

- **R200** (induced) When one fact about a thing and a field read as "current" is counted, is not corrected (K24), and holds at the chosen world time, and no other does, the state of that field is that fact, with its value and its recording (E202, E208).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D2 -->
- **R201** (induced) The state of a thing, asked for with no field named, gives the state of every field that has a fact left, a fact reported as unplaced (R223), or history that was dropped (R420) (E208).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D2 -->
- **R202** (induced) While a counted replacement of a fact is not corrected, the state returns the replacement when it holds, and never the fact it replaced (E201, E202).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R203** (assumed) While counted, uncorrected replacements form a chain, each replacing the one before, the state returns none of them but the last, and that one when it holds (E201, E202).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R204** (assumed) When a second fact replaced a first and a third replaced the second, all of them counted and the third not corrected, a counted withdrawal of the second changes nothing: the state still returns none of them but the third, and that one when it holds (E201, E202).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R205** (induced) While a counted withdrawal of a fact is not corrected, the state does not return that fact (E201).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R206** (induced) While a counted withdrawal of a replacement is not corrected, the state returns the fact it had replaced when that fact holds and no other counted correction of it stands (E202).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R207** (induced) While a counted withdrawal of a withdrawal is not corrected, the state returns the fact again when it holds and no other counted correction of it stands (E202).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D35 -->
- **R208** (assumed) A correction, a merge, or a fact that follows another changes each answer that it bears on, in whichever view it was recorded (store#R12) (E200).
  <!-- ail sdd.from: UC6, UC8, dna-spec; sdd.decided-by: decisions#{D19, D37, D221, D233} -->
- **R209** (induced) Each of the scope, the start, the end, the cause, the source (K19), and the followed fact that a replacement does not state itself is that of the fact it replaced (E202).
  <!-- ail sdd.from: UC6, dna-spec, store#K19; sdd.decided-by: decisions#D37 -->
- **R1110** (assumed) A question for a state, and one for datums by their identities that names a view (R1060), can name some of the roles `starts_at`, `ends_at`, `claimed_in`, `derived_from`, and `follows`. Then the answer gives each datum that replaced another with `takes_over`. For each role that the question names, it has what the datum that it replaced names there, or else the nearest one before that which names something there. Of several that a datum replaced, only the one that it names first is followed. A role that none of them names is left out. A role that the datum names itself is given all the same, though its own counts (R209). An answer to a question that names no role has no `takes_over`. A question that names another role, or that names a role and no view when it is for datums by their identities, is refused as not understood (E202).
  <!-- ail sdd.from: UC6; sdd.decided-by: decisions#D153 -->
- **R210** (induced) A replacement that states a scope of its own holds in that scope and no longer in the scope of the fact it replaced (E202).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R211** (induced) A fact read as "current" stops holding where a counted, uncorrected fact in the same scope that follows it starts, whoever captured the later one (E204).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D35 -->
- **R212** (induced) When a fact is replaced in its own scope, the facts that followed it follow the replacement, and end it where they start, except in a field read as a sum (R218) (E204).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R213** (assumed) A fact read as "current" stops holding where a counted, uncorrected fact of the same thing, field, scope, and source (K19) starts later, where merged things are one thing. When both start at the same point, the one captured later ends the other, a replacement taking the place in time of the fact it replaced. Two facts that start at the same point do not end each other by this rule when they were captured together, or when the facts that they stand in the place of were, a fact that replaced nothing standing in its own. Nor do two facts that each replace one same fact, directly or through a chain of replacements, whatever their starts. In each of these cases, one that follows the other still ends it (R211). By this rule a fact ends only facts of its own line (R1019) (E204).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#{D35, D147} -->
- **R1019** (assumed) The facts of one thing and field in one scope are parted into lines of values, and by R213 a fact ends only facts of its own line. A plain fact neither connects its field as `added_beside` nor replaces or follows a fact of the same field, and the plain facts of one source are one line. A fact that connects its field as `added_beside` begins a line of its own. Any other fact that replaces or follows a fact of the same field belongs to the line of that fact, through any number of steps. Two sources in one line do not end each other by R213. Nor do two facts of which one connects the other as `added_beside`, what one of them replaced counting as itself. A fact is overtaken when one that connects it as `added_beside` also follows it and starts no later than it does. An overtaken fact never held, and ends by R213 no fact that was first recorded after the one that overtook it. What it had ended before stays ended (E204).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D147 -->
- **R1032** (assumed) A removal is a datum that connects others in the role `removes`. While a removal is counted, not corrected, started, and not at its own end, by the timeline of the scope asked about, no datum that it names holds there, and none that replaced one of them, directly or through others, also where one datum replaced several, under any reading rule and in any question for what connects or says something. A removal with no start is in effect from the beginning, and one whose start or end is not on that timeline is not in effect there, except for a datum that is no fact (store#K60). A question about a time before the removal, or as recorded before it, answers as before. What a removed fact ended stays ended, unless the removal also withdraws that fact (R1344), and except that a fact that was removed no later than it starts, such as a plan that was cancelled, never held and ends none. A removal can itself be corrected and removed, and a replacement of it that names nothing in the role `removes` removes the same. A removal that is removed removes nothing. Removals can remove each other, or one itself, in a circle, because what replaced a removed datum is removed with it. As an exception, no removal in such a circle is removed by itself, or by one of the circle whose place is before its own, also when something else removes one of the circle. The place of a removal is where the datum was recorded (K25) that names what it removes: the removal itself, or, for one that names nothing in the role `removes`, the last recorded one that does among the datums that it replaced, directly or through others. Of two with the same place, the one recorded first is before the other. A removal does not correct what it names (K24), so it changes nothing about corrections, merges, and how a view has fields read, edited, and dropped, which count at every world time. What a view includes or takes out does end with it (store#K61) (E890).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#{D147, D152, D154, D221, D281} -->
- **R1033** (assumed) A question for a state that asks for the others too gets, for each field and scope, beside what it gets without asking so, each counted fact of it that the answer does not give, the one recorded first first, with its recording, its source, whether it is in doubt, and what became of it: what corrected it, what removed it, or else which facts ended it by R211 or R213, and whether it starts later than the chosen world time. A fact that was corrected is given no other reason, and one that was removed is not given what ended it. When all of these are empty, it reached the end that it names, or it is unplaced (R223). The answer says when a dropped fact would have been among them. A field of which only such facts are left is given too (E200, E890).
  <!-- ail sdd.from: UC6; sdd.decided-by: decisions#D147 -->
- **R1111** (assumed) A question for a state that asks for the others too (R1033) can name some facts. Of the facts that hold and of the others, it then gives only the named ones. A field that R201 gives is given all the same, with all its unplaced facts (R223) and its whole total (R218), and one that only R1033 gives when a named or a dropped fact is among its others. A question can instead ask, beside what holds, for only the planned ones of the others. A planned fact starts later, was not corrected, and was neither removed nor ended by the time that it starts (E200, E890).
  <!-- ail sdd.from: UC6; sdd.decided-by: decisions#D153 -->
- **R1112** (assumed) A question for a state can name the most facts that it wants, and with it a number at which DNA stops looking, both for all scopes together. The answer then has the first facts of the whole answer, and no field after the last of them. It goes scope by scope, and in each through the fields in an order that is always the same. In each field those that its reading rule returns come before the planned ones (R1111), where these are asked for, and of each the one recorded first is first. The answer says how many the reading rules return and how many are planned, which is 0 where these are not asked for, also those that it does not give, in which scopes these are, and whether history was dropped in a field that DNA looked at. A total (R218) stands for one fact, and a sum without a total (R219) for none. Once the two numbers together reach the number at which DNA stops, it looks at no further field, whether or not the most is reached, and the answer says so. A question that names this number without the most, or the most together with the others of R1033, all or only named ones, is refused as not understood (E200, E208).
  <!-- ail sdd.from: UC6; sdd.decided-by: decisions#D153 -->
- **R214** (induced) A fact that a later one ended does not hold again when that later one ends (E204).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R215** (induced) The state does not return a fact that starts after the chosen world time (E203).
  <!-- ail sdd.from: UC6, dna-spec -->
- **R216** (assumed) A field to which the schema gives no reading rule is read by its default rule, which is "every" for `mentions` (K49 of the parent) and `awaits` (K36 of the parent), and "current" for every other field, and the answer does not say that a rule could not be used (E208, E210).
  <!-- ail sdd.from: UC6, dna-spec, store#{K49, K36}; sdd.decided-by: decisions#{D23, D119, D120} -->
- **R217** (induced) A field read as "every" returns each counted, uncorrected fact that has started and was not removed (R1032), also when it has ended (E204, E210, E890).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D23 -->
- **R218** (induced) A field read as a sum returns only the total, without the facts themselves except as R219, R223, and R287 name them, of the counted, uncorrected facts that have started, without those whose own end is reached or that were removed (R1032). A fact that follows or comes later ends none of them (E204, E211, E890).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D23 -->
- **R219** (assumed) A field read as a sum gives no total when a fact that it would add up (R218) is no number, and names each such fact (E212).
  <!-- ail sdd.from: UC6 -->
- **R220** (assumed) A field to which the schema of the view in use gives more than one reading rule, or one other than "current", "every", and a sum, is read by its default rule (R216), and the answer says that the rule could not be used (E213).
  <!-- ail sdd.from: UC6; sdd.decided-by: decisions#D23 -->
- **R221** (induced) A field with no fact left is answered as one in which nothing holds, which can be told apart from a thing the store does not hold (E209).
  <!-- ail sdd.from: UC6, dna-spec -->
- **R222** (assumed) A question that names a datum which the store did not hold at the point or moment it is recorded by (R292), and has not dropped since, is refused, naming it (E214).
  <!-- ail sdd.from: UC6, UC7, UC8, UC9, UC11, UC15 -->
- **R223** (assumed) A counted, uncorrected fact whose start or end is not on the timeline of its scope holds at no world time. The state reports it as unplaced and leaves it out under every reading rule, and a question for what connects a datum, or one that follows connections, passes over it. Any other datum with such a start or end, such as a membership, does not hold at any world time, and the answer does not report it (E205, E219, E226, E228).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R224** (induced) A fact that the state returns is reported as in doubt when its cause is corrected by a counted, uncorrected correction captured later than the fact and later than every counted, uncorrected datum that confirms it (E206).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D35 -->
- **R225** (induced) A fact is not reported as in doubt when its cause is not corrected, or when the fact, or a counted, uncorrected confirmation of it, was captured together with or later than every counted, uncorrected correction of its cause (E207).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D35 -->
- **R226** (induced) A question that names no scope returns no fact that is claimed in a scope (E200, E217).
  <!-- ail sdd.from: UC6, UC7, dna-spec; sdd.decided-by: decisions#D20 -->
- **R227** (induced) A question that names a scope returns the facts claimed in that scope, and returns facts with no scope only when it asks for them too (E200, E217).
  <!-- ail sdd.from: UC6, UC7, dna-spec; sdd.decided-by: decisions#D20 -->
- **R228** (assumed) A question that names several scopes, or a scope and also the facts with none, gives the answer of each apart, with its scope or with none, except a question by alias, whose one answer is the same whatever scopes it names (R281). A fact in one scope never ends a fact in another (E217).
  <!-- ail sdd.from: UC6, UC7, dna-spec; sdd.decided-by: decisions#D20 -->
- **R229** (assumed) A question that names no world time, other than one by alias (R281), is answered for the present, or, in a scope with a timeline of its own, for the last point of that timeline (E217).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R230** (assumed) On the reference machine (K13) at the expected scale (K12), 99 of every 100 single questions, asked one at a time, for the latest state of a thing with 100 facts are answered within 50 ms (E217).
  <!-- ail sdd.from: UC6, store-fit, store#{K12, K13, K21}; sdd.decided-by: decisions#D13 -->
- **R1113** (assumed) On the reference machine (K13), in a store that holds little else than what is named here, a question for the state of one thing, and an edit of one fact that holds, are each answered within 1 second, also when the fact was corrected or changed 20,000 times, when 20,000 datums remove one fact of the thing, when the thing has 20,000 facts that hold, or when 20,000 things were merged into it (E200).
  <!-- ail sdd.from: UC6, store#K13; sdd.decided-by: decisions#D153 -->
- **R287** (assumed) A total is reported as in doubt, naming each fact in it that rests on a corrected cause as R224 has it. The total is given all the same (E206, E211).
  <!-- ail sdd.from: UC6 -->
- **R300** (assumed) The state of a field says that its facts disagree when the field is read as "current" and more than one fact is left, and never when it is read by another rule. So several mentions (K49 of the parent) of one message do not disagree, and neither do several of its waits (K36 of the parent), by the default rule (E208, E210).
  <!-- ail sdd.from: UC6, store#{K49, K36}; sdd.decided-by: decisions#{D119, D120} -->
- **R1020** (assumed) The state of a field that is read for its facts says under `rule_set` whether a schema of the view sets a rule for the field, so that who reads it can tell a disagreement that an application expects from several values that may all be true (E208).
  <!-- ail sdd.from: UC6; sdd.decided-by: decisions#D147 -->

- **R1344** (assumed) A datum that a counted removal also names in the role `withdraws` (capture#R1339), while that removal is itself neither corrected nor removed, is passed over: what follows it follows, in its place, what it followed or replaced, and so on, and keeps the line that it had (R1019), also when there is nothing to follow. So when Ada said that Eve is a pilot, Bot changed it to cook, Ben changed that to captain, and what Bot recorded is taken back, Eve is a pilot until the change by Ben, and a captain from then on, and never both. A withdrawal that is no removal has nothing passed over, as in DNA 0.1.0 (E204, E890).
  <!-- ail sdd.from: UC6; sdd.decided-by: decisions#D281 -->
- **R1330** (assumed) `dna:by` is a field that DNA fills in. Wherever a question names a field, `dna:by` holds one fact for the datum asked about: a link to who recorded it. So the state of Milk in that field gives Ada, and a search for the fact `dna:by` with Ada as its value gives each thing and note that Ada recorded, and none about which Ada only recorded a fact. That fact is the recording itself, by its identity. It has no start, and counts in every scope. Of datums that are merged, each has its own. A question for the state that names no field leaves it out, because each datum is given with its recording anyway. Nothing that changes, removes, or erases a fact acts on it. A text as the value fits none of these links. Facts that an older store holds in `dna:by` are given beside it (E208, E898).
  <!-- ail sdd.from: UC6, UC9, UC49, dna-spec; sdd.decided-by: decisions#D277 -->

### UC7

- **R231** (induced) A question recorded by a past point or moment, with its world time, scopes, and whose datums count named, gives the answer the same question gave then, unless something it used was erased or dropped since (E217).
  <!-- ail sdd.from: UC7, dna-spec; sdd.decided-by: decisions#D2 -->
- **R232** (induced) A datum with a start or an end, such as a fact or a membership, holds at its start, and no longer holds at its end (E202, E204).
  <!-- ail sdd.from: UC7, dna-spec -->
- **R233** (induced) A fact, or any other datum, with no start holds from the beginning of the timeline of its scope (E202).
  <!-- ail sdd.from: UC7, dna-spec; sdd.decided-by: decisions#D35 -->
- **R234** (induced) Points of a scope with a timeline of its own are in the order of that timeline, and dates of the real timeline are in calendar order (E202, E217).
  <!-- ail sdd.from: UC7, dna-spec; sdd.decided-by: decisions#D37 -->
- **R235** (assumed) A question recorded by a moment later than now is refused (E215).
  <!-- ail sdd.from: UC7 -->
- **R236** (assumed) A question is refused whole, naming the scope, when its world time is not on the timeline of one of the scopes it asks about, whatever the others are. The facts in no scope count as one of them when the question asks for them, and their timeline is the real one, of dates (E216).
  <!-- ail sdd.from: UC7; sdd.decided-by: decisions#D59 -->
- **R288** (assumed) A scope that has no timeline of its own, such as a project, is on the timeline of dates. Its facts are placed there, and a question about it takes a date (E216, E217).
  <!-- ail sdd.from: UC7 -->
- **R289** (assumed) A question that is recorded by a point this store never gave is refused, naming the point (E214).
  <!-- ail sdd.from: UC7 -->
- **R292** (assumed) What a question is recorded by is the point of a change, which the store gave (K14), or a moment, as a date and time. A point takes in the change at that point and everything before it, and a moment everything recorded up to it, what was recorded at that very moment included. The identity of any other datum that the store recorded stands for the point of the change that recorded it (E217).
  <!-- ail sdd.from: UC7 -->
- **R293** (assumed) A question recorded by a point or a moment before the view in use was set up is refused, naming the view, and told apart from one that names no view the store holds (E236).
  <!-- ail sdd.from: UC7 -->

### UC8

- **R237** (induced) When several facts are left for a field read as "current", the state returns every one of them, each with its recording, and chooses none (E208).
  <!-- ail sdd.from: UC8, UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R238** (induced) For a field read as "current", two counted, uncorrected facts from different sources (K19) that hold at the chosen world time, neither of which follows the other, are both returned, whichever was recorded later (E202, E208).
  <!-- ail sdd.from: UC8, dna-spec; sdd.decided-by: decisions#D35 -->
- **R239** (assumed) A question that names whose datums count is answered as without these names, and then gives only what these people recorded. What is given for itself, such as a fact, a membership, a merge, or one of the newest things and notes, stays when one of them recorded it. A thing to which something led the question, such as a membership, a name, or a fact that fits a search, stays when one of them recorded something that did. What the question itself names stays. A total adds up only their facts among those that it would add up. An alias counts as recorded by whoever recorded what connects it, and not by whoever recorded its text (R1390). Of what is shown with a thing, its name and its text are as without these names: what holds in `dna:name` and in `dna:text`, or its content where it has no such fact. Every other fact is filtered, and so are these two where the question asks for them as facts. What became of what is given is told whoever did it (store#R12). Parts, limits, and counts are of what stays. So when Hanna says that Tom is a nurse, and Ada corrects that to doctor, a question for the job of Tom that names Hanna gives nothing. One that also asks for what no longer holds (R1033) gives nurse, with what became of it (E200, E217).
  <!-- ail sdd.from: UC8, dna-spec; sdd.decided-by: decisions#{D19, D221, D233, D301} -->
- **R240** (assumed) A question that asks for everyone is of the whole store (store#R12). It gives each fact with its author (E202, E217).
  <!-- ail sdd.from: UC8, dna-spec; sdd.decided-by: decisions#{D19, D221, D233} -->
- **R282** (assumed) Each fact that the state returns is given, under every reading rule, with its recording, which names its author, and with its source (K19), also when a replacement has the source of the fact it replaced (E202, E208).
  <!-- ail sdd.from: UC8 -->
- **R286** (assumed) A question that is recorded by an earlier point or moment gives what was seen in the view then, so what was recorded, included, or taken out later changes nothing in it. For a point before an older store got its newer form, store#R1288 says what can differ (E217).
  <!-- ail sdd.from: UC8; sdd.decided-by: decisions#{D221, D224} -->

### UC9

- **R243** (induced) The members of a set are the members of its memberships that are counted, not corrected, and hold at the chosen world time (E218, E219).
  <!-- ail sdd.from: UC9, dna-spec -->
- **R244** (induced) A member of a member is not returned as a member (E219).
  <!-- ail sdd.from: UC9, dna-spec -->
- **R245** (induced) A set that is a member of itself is returned among its own members, once (E218).
  <!-- ail sdd.from: UC9, dna-spec -->
- **R246** (induced) Members are returned in the order of the positions on their memberships, which are numbers, the lowest first (E218).
  <!-- ail sdd.from: UC9, dna-spec -->
- **R247** (assumed) Members with the same position are in the recorded order (K25) of their memberships. Members with no position, or one that is no number, come after all others in that order (E218).
  <!-- ail sdd.from: UC9 -->
- **R248** (assumed) A datum that several memberships make a member is returned once, at the first of its places. Datums of one merged group (store#K88) are one here, and the one that stands for all is returned (E218).
  <!-- ail sdd.from: UC9 -->
- **R249** (induced) Replacing a fact about a member, such as the text of a message, changes neither the place of that member in the set nor the other datums attached to it, such as its replies (E218).
  <!-- ail sdd.from: UC9, dna-spec; sdd.decided-by: decisions#D21 -->
- **R250** (assumed) A set with no member is answered as having none (E220).
  <!-- ail sdd.from: UC9 -->
- **R251** (assumed) On the reference machine (K13) at the expected scale (K12), 99 of every 100 single questions, asked one at a time, for the 100 members of a thread, in order and each with the state of its field `text`, are answered within 50 ms (E218).
  <!-- ail sdd.from: UC9, store-fit, store#{K12, K13, K21}; sdd.decided-by: decisions#D13 -->
- **R269** (assumed) A question for a part of the members of a set gives, for each scope it asks about, the number it asks for, or all that remain in that direction when they are fewer. From the first member, or a continuation (K32) of such a part, it goes forward in the order of the set. From the last member, or a continuation of such a part, it goes back in the reverse order (E232).
  <!-- ail sdd.from: UC9, store#K32; sdd.decided-by: decisions#D57 -->
- **R271** (assumed) Each part of the members of a set, or of what connects a datum, says for each scope whether there is more in its direction, and gives a continuation when there is. A continuation goes on in its own scope only (E232, E233).
  <!-- ail sdd.from: UC9, UC11; sdd.decided-by: decisions#D57 -->
- **R272** (assumed) Read part by part from one end until there is no more, with settings that name a fixed recorded by and a fixed world time, the members of a set, or the datums that connect a datum, are each given exactly once and none is left out, also while others capture, unless one is erased or dropped meanwhile (E232, E233).
  <!-- ail sdd.from: UC9, UC11, UC7; sdd.decided-by: decisions#D57 -->
- **R273** (assumed) Read part by part with recorded by or world time left at now, each member or match that nothing changed meanwhile is given exactly once. One that is new is given when its place in the order is still ahead, and no part already given is affected (E232, E233).
  <!-- ail sdd.from: UC9, UC11; sdd.decided-by: decisions#D57 -->
- **R274** (assumed) A question that goes on from a continuation is refused, naming the cause, when this store never gave that continuation, or gave it for another question: another set, other connected datums or roles, corrected datums wanted or not, another kind to give or to leave out (R1040), what was merged taken in or not (R1054), other conditions or another datum to begin after (UC31), another view in use, or other settings. Asking for other fields of the members, or for another number of them, does not make it another question (E234).
  <!-- ail sdd.from: UC9, UC11; sdd.decided-by: decisions#D57 -->
- **R275** (assumed) On the reference machine (K13) at the expected scale (K12), 99 of every 100 single questions, asked one at a time, for a part of 100 members, with no field asked for and no condition (R294), or of 100 datums that connect a datum, with no condition, are answered within 50 ms, wherever the part begins, also for a set of 1 million members and a datum that 1 million others connect (E232, E233).
  <!-- ail sdd.from: UC9, UC11, store#{K12, K13, K21}; sdd.decided-by: decisions#D57 -->
- **R278** (assumed) A question for members that names fields gives, with each member it returns, whole or in part, the state of each of those fields, the same as a question for the state of that member and field gives under the same settings and in the scope of the membership. A field in which nothing holds is given as such (E218, E232).
  <!-- ail sdd.from: UC9 -->
- **R280** (assumed) A question for the members of a set, or for what connects a datum, that does not ask for a part gives all of them (E218, E226).
  <!-- ail sdd.from: UC9, UC11; sdd.decided-by: decisions#D68 -->
- **R1286** (assumed) The answer to a question for the members of a set that names a view says, for each scope, whether the set has members that it leaves out only because they, or their memberships, are not seen in the view. So a list whose tasks are all in another view can be told from an empty one. It does not say which they are (E218, E220).
  <!-- ail sdd.from: UC9; sdd.decided-by: decisions#D221 -->
- **R1393** (assumed) Lists that are one merged group (store#K88) are one list. Whichever of them a question names, it gives what is on any of them, each item once (R248): first what is on the one that stands for all (store#K89), in its order (R246, R247), then what is on each other one, list by list in the order of the group, and each in its own order. An item has the first of its places. What this answer says beside the members, such as `count`, `is_list`, and what is outside of the view (R1286), and where it begins (R298), is of that one list. Nothing is copied: each membership goes on naming the list that it was recorded for. A list of the group that is itself removed gives nothing (R1141). Every other answer that depends on what is on a list takes it so too, such as the lists (R1360), the threads, what is in a view (store#K69), and what makes a kept answer stale (store#K41). A continuation of a part is refused, as one for another question is (R274), when the lists that are one, or their order, are others since (E218, E232, E234).
  <!-- ail sdd.from: UC9; sdd.decided-by: decisions#{D302, D310} -->
- **R1394** (assumed) R275 holds for a part of 100 members of merged lists too, wherever it begins, while at most 10 lists are one and have at most 1 million members together, and at most 1,000 members are passed over for that part because the same thing has an earlier place. When more are passed over, the answer may take longer (E232).
  <!-- ail sdd.from: UC9, store#{K12, K13}; sdd.decided-by: decisions#D310 -->
- **R285** (assumed) A question for a part that does not say how many it asks for is answered as one that asks for 100, and one that names neither an end nor a continuation starts from the first (R269, R270) (E232, E233).
  <!-- ail sdd.from: UC9, UC11; sdd.decided-by: decisions#D68 -->

### UC54

- **R1360** (assumed) The request `lists` gives each list (store#K86) that is seen in the view, is not removed, and is not corrected, the one recorded last first (K25), and of those that are merged one, the one that stands for all (store#K89), also when only another of them is a list. Without a view it looks at the whole store. Each comes with its name, who recorded it and when, and `items`, how many things a question for its members in no scope would give (R243, R248), counted to 1,000. When there are more, the answer says that it did not count them all. A question for the members of a set (R243) can ask for `count`, and the answer then says for each scope how many members there are that it gives, in all, whatever the part. That answer says as `is_list` whether the thing that is asked about is a list. The lists are given in parts, 100 when no number is asked for. R270 to R274 hold for these parts, in this order and with lists in place of matches (E932, E933, E234).
  <!-- ail sdd.from: UC54; sdd.decided-by: decisions#D292 -->

### UC10

- **R252** (induced) An alias that is attached (K34) to one datum leads to that datum, and an older alias still does after a newer one is attached (E221).
  <!-- ail sdd.from: UC10, dna-spec -->
- **R253** (assumed) An alias that is attached (K34) to no datum is answered as leading to none (E222).
  <!-- ail sdd.from: UC10 -->
- **R254** (assumed) An alias that is attached (K34) to several datums leads to all of them (E223).
  <!-- ail sdd.from: UC10 -->
- **R255** (induced) While a merge is counted and not corrected, the state of the duplicate and the state of the datum it is merged into are the same, and draw on the facts of both (E224).
  <!-- ail sdd.from: UC10, dna-spec; sdd.decided-by: decisions#D37 -->
- **R256** (assumed) Merges join in a chain: while a first datum is merged into a second and the second into a third, and both merges are counted and not corrected, the state of each draws on the facts of all three (E224).
  <!-- ail sdd.from: UC10, dna-spec -->
- **R257** (induced) While a counted withdrawal of a merge is not corrected, that merge no longer joins its two datums. The state of each draws on the facts that name it, those captured during the merge included, and on those of the datums that other counted, uncorrected merges still join to it (E225).
  <!-- ail sdd.from: UC10, dna-spec -->
- **R1391** (assumed) An answer that says what holds tells of a merged group (store#K88) as of one thing, whichever of the group is asked about. In which order the merges were recorded, which one is the `duplicate`, and whether a merge is said twice, or says what follows from others, changes neither the groups, nor what was recorded of them, nor which things are on a list. It decides only which one stands for all (store#K89), and by that the name (R1392) and the order of a list (R1393). When a merge is taken back (capture#R1398) and nothing else was recorded since, every answer is as if it had never been recorded, but for history and the steps. The exceptions are who recorded a datum (`dna:by`, R1330), which views include it or take it out by name (views#{R1310, R1312}), and what tells of one as it was captured (R276, R1060) (E224, E225).
  <!-- ail sdd.from: UC10; sdd.decided-by: decisions#{D302, D306, D308} -->
- **R1392** (assumed) In the field `dna:name` each datum of a merged group is read by itself, so the name of one never ends that of another. The group is called what holds there for the one that stands for all (store#K89), or, when nothing does, the content of that one when it is a thing. When it has neither, the next in the order of the group that has one gives the name. Every answer calls each of the group so, and the state gives only that name. Only where datums of one group are told apart is each called by its own name (datums#{R1046, R1400, R1401}), and by its identity alone when it has none that is seen in the view. The other names go on leading to the group as names, so one that a stranger has too leads to several, and a condition on `dna:name` (R1062) is fitted by each of them. A command that changes or removes a name does so to that of the datum that it names, and not to that of the group. When the group goes on being called by another name, the answer says so. All this holds whoever recorded the merge, a program included (E224, E240).
  <!-- ail sdd.from: UC10; sdd.decided-by: decisions#{D303, D307} -->
- **R276** (assumed) Unless it takes in what was merged (R1054), a question for what connects a datum answers for the datum it names, and not for a datum merged with it. A question for what lies steps away from a datum always does. Both tell of the network as it was recorded, for programs (E226, E228).
  <!-- ail sdd.from: UC9, UC10, UC11, UC15; sdd.decided-by: decisions#D58 -->
- **R277** (assumed) While a merge is counted, is not corrected, and holds, a question that asks for the facts with no scope (R226, R227) finds it among the datums that connect the duplicate, and among those that connect the datum it is merged into (E226).
  <!-- ail sdd.from: UC10, UC11; sdd.decided-by: decisions#D58 -->
- **R281** (assumed) A question by alias that names no world time is answered for the present, whatever scopes it names, also a story with a timeline of its own, for which R229 has another rule. One whose world time is no date, such as a chapter of a story, is refused, naming the world time. One whose world time is a date is refused as any other question is, when that date is not on the timeline of a scope it names (R236) (E235).
  <!-- ail sdd.from: UC10 -->
- **R991** (assumed) A question by name returns every datum whose field `name` holds exactly that text, letter case included unless it asks with `any_case` (R1003), as what holds for the datum in that field and in no scope says it in the view in use, for the moment the question asks about, and no other. So a name that was changed or withdrawn finds nothing, and neither does that of a datum that is not in the view, but a question of the whole store finds it (store#R12). A datum with that text as its content and no such fact is not returned. Of a merged group (store#K88) the one that stands for all is returned, once, whichever of them has the name, and with it, as `named`, those that have it, when it is not that one (R1392). Every other datum that has the name is returned, however many there are and whatever the text is made of (E240, E241).
  <!-- ail sdd.from: UC10; sdd.decided-by: decisions#{D145, D146, D221} -->
- **R1001** (assumed) A question of aliases returns each alias that leads to a datum in the view in use, for the moment the question asks about, with the alias as text, the datum, and the datum that connects the two. It can name one text, one datum, or both, and then returns only those. The text is exact unless it asks with `any_case` (R1003). A datum that is named with no text stands also for all that are merged with it. It can be asked to leave out the aliases that begin with `field:`, and then says how many it left out. It gives the count of all the aliases of a datum that the question finds, apart from those it left out, so the count is the same on every part. With a part, it gives each alias of a datum once, ordered by the text and then the datum, at most as many as are asked, and a `next` to go on from. A connection that was withdrawn, or that is not seen in the view, returns nothing. When a datum is named, the answer also says whether some datum names it as a field, or reads it by a rule, in any scope and whoever recorded it (E221, E222, E223).
  <!-- ail sdd.from: UC10; sdd.decided-by: decisions#{D145, D146, D221} -->
- **R1003** (assumed) A question of an alias, by name, or of aliases that name a text can ask with `any_case`. It then takes every text that is equal to the asked one without regard to letter case. Without it, the text is compared exactly, letter case included. Two texts are equal without regard to case when they are the same after each is decomposed (Unicode NFD), each character is mapped to the small form of the capital form of its small form by the full case mappings of Unicode, and the result is composed (NFC). The dotless `ı` stays itself. So accents count, compatibility forms such as full-width letters stay apart, `STRASSE` is equal to `straße`, and `ΟΔΟΣ` to `οδοσ` (E240, E241).
  <!-- ail sdd.from: UC10; sdd.decided-by: decisions#D146 -->

### UC11

- **R258** (induced) A question that does not ask for corrected datums too, for what connects a datum in a role, returns, for each scope it asks about, every counted, uncorrected datum of that scope (K33) that does and that holds at the chosen world time, and no other. A fact does not hold once a counted, uncorrected fact of the same scope that follows it has started, except in a field read as a sum (R218). In a field read as "current", it does not hold either once a later one has ended it (R213). A datum that was removed does not hold (R1032). A datum with neither a start nor an end that nothing ended or removed always holds (E226, E890).
  <!-- ail sdd.from: UC11, dna-spec; sdd.decided-by: decisions#D26 -->
- **R972** (assumed) A datum that is not a fact, such as a membership, does not hold once a counted, uncorrected datum of the same scope that follows it has started. When it was replaced in its own scope, what followed it follows the replacement. For a question by alias, an alias, whatever its scope, is ended only by a follower that is in no scope (E219, E222, E226).
  <!-- ail sdd.from: UC11, UC9, UC10 -->
- **R259** (assumed) A question for what connects a datum, with no role named, returns every datum that the same question would return for any one role, each with every role in which it connects that datum (E226).
  <!-- ail sdd.from: UC11, dna-spec; sdd.decided-by: decisions#D26 -->
- **R260** (directed) A question that names several datums, each with a role or with any role, returns every datum that connects all of them so, which is each datum that the same question would return for every one of them alone, and no other. Each comes with every role in which it connects each of the named datums, among the roles the question asks for, and the order in which the datums are named changes neither which datums are returned nor their roles (E226).
  <!-- ail sdd.from: UC11; sdd.decided-by: Council 2026-12-24, decisions#D136 -->
- **R261** (assumed) A question for corrected datums too also returns, for each scope, every counted, corrected datum of that scope (K33) that connects so, at whatever world time it held, each reported as corrected (E226). It returns removed ones too (R1035).
  <!-- ail sdd.from: UC11, dna-spec; sdd.decided-by: decisions#D19 -->
- **R1035** (assumed) A question for corrected datums too, for what connects a datum or for words, also returns each counted, uncorrected datum that does not hold because it was removed (R1032). It is reported as not corrected, with each removal of it that is in effect (E226, E875, E890).
  <!-- ail sdd.from: UC11, UC45; sdd.decided-by: decisions#D147 -->
- **R262** (assumed) A question for what connects a datum that nothing matches is answered as having no match (E227).
  <!-- ail sdd.from: UC11 -->
- **R1038** (assumed) A question for what connects one datum in one named role can ask how many matches there are in all, and up to how many datums DNA looks at for it, in each scope apart. The answer then gives, beside the matches or the part asked for, for each scope, the number of matches, and whether DNA looked at all that there are. When DNA looked at all, it is the number that the whole question would give. Else it is the number of matches among those that it looked at. A question that names several datums, or no role, or that wants corrected datums too, is refused as `cannot-count` when it asks so (E226, E227, E233).
  <!-- ail sdd.from: UC11; sdd.decided-by: decisions#D148 -->
- **R1054** (assumed) A question for a part of what connects one datum can take in what connects each datum that it was merged with (E224). It then gives what connects any of them, each once, with every role in which it connects any of them, and counts each once. The number of datums that DNA looks at to count (R1038) is for each of those that were merged apart. For any other question for what connects a datum this is refused as `not-understood` (E226, E233).
  <!-- ail sdd.from: UC11; sdd.decided-by: decisions#D148 -->
- **R1059** (assumed) A question for the state of a thing can ask in which other scopes a fact holds. The answer then gives each scope that the question did not ask about, and in which at least one fact about the thing, or about the field that is named, holds under the other settings of the question, each once. A scope whose timeline does not have the chosen world time is not given.
  <!-- ail sdd.from: UC11; sdd.decided-by: decisions#D148 -->
- **R1060** (assumed) A question for datums by their identities that names a view gives with each datum, where there are any, those that it was merged with (E224), the corrections that make it corrected (K24), the removals of it that are in effect (R1032), and the datums that follow it and have started (R972), without one that was removed no later than it starts, which never held (R1032), as they count now, also when they are not seen in that view (store#R12), in the scopes that the datum is of (K33). With those that it was merged with, it gives the one that stands for all (store#K89), which can be itself, the merges of the group (store#K88), each with its recording, 100 at most, those recorded first, and the number of all, counted to 1,000, and, when the question asks for history, those that name the datum and were taken back (capture#R1398), 5 at most, those recorded last, and the number of all, and the roles in which some datum of the store, counted or not, connects one of those that it was merged with.
  <!-- ail sdd.from: UC11; sdd.decided-by: decisions#{D148, D153, D221, D222} -->
- **R1040** (assumed) A question for what connects a datum can ask for only one kind of datum, or for all but one kind. It then gives, and counts, only those. A `fact` names a thing and a field. A `membership` names a member and a set. What DNA holds together with a datum is `held`: an alias or a merge, which names what it is `of`; what says that a datum has a type that is a word of DNA; without a content, a part of a view, a withdrawal, a removal, or anything that is `of` a datum; and any recording, erasure, drop, or copy. Anything else is `other`, such as a note, in whatever one role it connects the datum. A datum is of one kind, the first of these that fits: a recording, an erasure, a drop, or a copy is `held`; then `fact`; then `membership`; then the rest of `held`; then `other`. A question that names a kind to give and one to leave out is refused as `not-understood` (E226, E239).
  <!-- ail sdd.from: UC11; sdd.decided-by: decisions#D148 -->
- **R270** (assumed) A question for a part of what connects a datum gives, for each scope it asks about, the number it asks for, or all that remain in that direction when they are fewer, forward from the first recorded or back from the last recorded, in recorded order (K25), or on from a continuation (K32) of such a part in the same direction (E233).
  <!-- ail sdd.from: UC11, store#{K25, K32}; sdd.decided-by: decisions#D57 -->
- **R290** (assumed) A question for what connects a datum that names no datum is answered as having no match (E227).
  <!-- ail sdd.from: UC11 -->

### UC15

- **R263** (assumed) A question that follows connections returns every datum other than the first within the number of steps (K22) it names, each once and with one shortest way that names every datum on it, and no datum farther away, up to the most it asks for (E228).
  <!-- ail sdd.from: UC15, dna-spec, store#K22 -->
- **R264** (assumed) Every datum that such a question returns or goes through, such as a fact, an event, or a membership, is counted, is not corrected, holds at the chosen world time as R258 has it, and is of the scope (K33). A datum that connects no other, such as a person, makes no claim, so no scope keeps it out (E228).
  <!-- ail sdd.from: UC15, dna-spec -->
- **R265** (assumed) A question that follows connections as far as they go ends in a network that loops, and returns each datum once (E229).
  <!-- ail sdd.from: UC15 -->
- **R266** (assumed) When more datums can be reached than the question asks for, it returns that many for each scope it asks about, the nearest first and those equally near in recorded order (K25), and says that more can be reached (E230).
  <!-- ail sdd.from: UC15 -->
- **R267** (assumed) A question that follows connections and reaches no datum is answered as reaching none (E231).
  <!-- ail sdd.from: UC15 -->
- **R268** (assumed) On the reference machine (K13) at the expected scale (K12), 99 of every 100 single questions, asked one at a time, that go three steps out and reach 1,000 datums are answered within 50 ms (E228).
  <!-- ail sdd.from: UC15, store-fit, store#{K12, K13, K21}; sdd.decided-by: decisions#D13 -->
- **R283** (assumed) A question that follows connections and does not say how many datums to return at most is answered as one that asks for 1,000 (R266) (E230).
  <!-- ail sdd.from: UC15; sdd.decided-by: decisions#D68 -->
- **R284** (assumed) A question that follows connections and names no number of steps goes as far as the connections go (E228, E229).
  <!-- ail sdd.from: UC15; sdd.decided-by: decisions#D68 -->
- **R291** (assumed) A question that follows connections and names no way of being joined reaches no datum (E231).
  <!-- ail sdd.from: UC15 -->
- **R1292** (assumed) A question that follows connections and names whose datums count is refused as not understood, whatever number of steps it asks for, and the refusal says that such a question takes no names (E927).
  <!-- ail sdd.from: UC15; sdd.decided-by: decisions#D233 -->

### UC31

- **R294** (assumed) A question for the members of a set, or for what connects a datum, can name conditions. A condition names a role and, when wanted, other datums, each with a role or with any role. It leaves a member or a match out when the question for what connects that member or match in that role, and those other datums so (R260), finds something, at the same moment and in the same scope, whoever recorded it, and also when it is not seen in the view (store#R12). A condition that names a datum in the role `field` can name a content too. Then only what a fact of that field with that value is fitted by in a search counts as found (R1062), so 2 and 2.0 are equal. A question with a condition that names a content without a field is refused, and the refusal says so. One condition that does so is enough (E237, E239).
  <!-- ail sdd.from: UC31; sdd.decided-by: decisions#{D87, D221, D233, D266} -->
- **R295** (assumed) A condition can name a step, which is a role. It then looks at the datums that the member or the match itself connects in that role, in place of the member or the match, and leaves it out when it finds something for one of them. A member or a match that connects none in that role is not left out by it (E237, E239).
  <!-- ail sdd.from: UC31; sdd.decided-by: decisions#D87 -->
- **R296** (assumed) A condition can name the recording: with the role recorded, and an author in the role by, it leaves out what that author captured, whether or not that author counts, and in every scope the question asks about (E237, E239).
  <!-- ail sdd.from: UC31; sdd.decided-by: decisions#D87 -->
- **R297** (assumed) A member or a match that is left out is not given, and counts neither in the number a part gives (R269, R270) nor in whether there is more (R271). When none is left, the answer is that of a set with no member (R250), or of no match (R262) (E220, E227, E232, E233, E237, E239).
  <!-- ail sdd.from: UC31; sdd.decided-by: decisions#D87 -->
- **R298** (assumed) A question for the members of a set that begins after a datum gives only the members listed after the place at which that datum is listed itself (R248). When it is no member, its place is the one that its membership recorded last (K25) gave it, among those that have started. Each membership that is counted in the question gives a place, when it is in the scope of the answer, also a corrected or ended one, and one that is not seen in the view. So a message that somebody read, and that the view took out since, still has a place, and what comes after it is unread (store#K37). A question for what connects a datum that begins after a datum gives only the matches recorded after it (K25) (E218, E226).
  <!-- ail sdd.from: UC31; sdd.decided-by: decisions#{D87, D221} -->
- **R299** (assumed) A question for the members of a set that begins after a datum which has no such place (R298) in any scope it asks about is refused, naming that datum. In a scope where it has none, while it has one in another, no member is left out for it. A question that begins after a datum and also asks for a part from the last is refused, and told apart from it (E238).
  <!-- ail sdd.from: UC31; sdd.decided-by: decisions#D87 -->
- **R910** (assumed) A condition can name, as its author, a role. It then finds only the datums whose author is a datum that the member or the match itself connects in that role, also when the condition has a step, or a datum that counted, uncorrected merges join to such a datum (R256). A member or a match that connects none in that role is not left out by it (E237, E239). The author of a recording is the one that it names in the role `by`.
  <!-- ail sdd.from: UC31; sdd.decided-by: decisions#D124 -->

### UC45

- **R935** (assumed) A question for words returns, for each scope it asks about, every counted datum of that scope (K33) that is not corrected, that holds at the chosen world time as R258 has it, and whose content is a text that holds every word the question asks for (K55), and no other but the aliases of R1390. Each datum with a text is looked at, such as a fact, an alias, the reason of a recording, or a kept answer. Asked for corrected datums too, it also returns those, as R261 has them. A datum that was erased or dropped is no match, from the moment the erasure is accepted or the drop is done, at whatever point or moment the question is recorded by. A recording, whose content is its time, and a word of the starting vocabulary are no match, since neither has a recording (E875, E878).
  <!-- ail sdd.from: UC45, dna-spec; sdd.decided-by: decisions#{D127, D301} -->
- **R936** (assumed) A match is the datum that says the words, given with what it connects and its recording, and never replaced by the thing it is about. Matches are given the one recorded last first (K25), in no order of how well they fit, and always in parts: a question that does not say how many it asks for gets at most 100 for each scope it asks about. A part from the other end starts with the one recorded first. R270 to R274 hold for these parts, in this order and with matches in place of members, except where a part ends early (R937), and other words make it another question (E875, E234).
  <!-- ail sdd.from: UC45; sdd.decided-by: decisions#D127 -->
- **R1390** (assumed) A question for words, and a search in its `fits`, tell a text in one of two ways. A text is told as itself where it stands. It stands where it is seen in the view (store#K66), is neither corrected nor removed and goes with nothing that is (R1141), and was recorded by one whom the question names, when it names whose datums count (R239). A question that also asks for what no longer holds (R261, R1067) takes what it asks for as standing too. Then everything is told of the text, and also what it is an alias of. A text of another scope than the one asked about, and one that ended or starts later, stands all the same. That only decides whether it is a match for what it says itself (R935, R1064), and not how it is told where it is found as an alias. Everywhere else a text is told only as an alias, and only where a question of aliases (R1001) gives it in that view, or would have given it when the question asks for what no longer holds, by a datum that one of those named recorded. In a question for words, an alias that no longer holds, or does not hold yet, does not count, also with corrected datums. Only a search with the history (R1067) counts it. An alias belongs to every scope. What is told then is its identity, its text, `leads_to` or the thing that is found by it, and the datums that connect it as an alias there. A search also tells who recorded such a datum, when, where, from what, and why. That is told also when the text was recorded together with it, so that the two have the same recording. The mark `only_as_alias` says so. It is the same for every reason and does not tell which one it is, because the reason can be of another view. Nothing else is told of the text: not what it connects, who recorded it, when, where or why, whether it still stands, what became of it, its state, or another name that it has. Only a word and the field `dna:alias` are fitted by it. So each alias that is listed is found, and nothing more is told of it (E875, E898).
  <!-- ail sdd.from: UC45; sdd.decided-by: decisions#D301 -->
- **R1005** (assumed) A match of a question for words also says, in `leads_to`, which datums it is of, when that is not only the match itself. A match that was corrected or removed is of none but those that it is an alias of, and says it only when there is one. What a text is was decided when it was recorded, as R1039 has it, and nothing that is said of it later changes that. It is only an alias when it is a thing or a note by its own words, and is a part (R1039) because a datum of the same capture connects it as `alias`, and not because that capture names it as its reason. It stays that also when this alias was withdrawn or removed. A text that somebody recorded as something of its own stays that, whoever makes it an alias, and in whichever view. Each match is of every datum that it is an alias of then, in the view in use, but of none that is removed (R1143). A match that is only an alias is of no other, and so of no datum when there is none, unless a fact that counts for it is about it (R1063). Then it is of itself too. For that a search with `history_too` also takes a fact that no longer holds, and a question for words does not. Any other match that is one for what it says itself (R935) is also of the datum that it names, when it is a fact in the field `name`, and else of itself. A match that is told only as an alias (R1390) is of what it is an alias of, and of no other. When the question asks for corrected datums too, a text that is an alias only of what was removed is a match as well. Datums that are merged are one, and each is taken as the one that stands for all (store#K89). For each datum, `leads_to` gives the datum and `listed`. `listed` is true on one match of the datum in that scope, over all parts. That match is the datum itself when it is a match that is of itself. Otherwise it is the one recorded last among these, when they hold the words: the texts of its aliases, its names, and the datums that are merged with it. Where `listed` is true, `leads_to` also gives the aliases that hold every word, of the datum and of all that are merged with it. So a program that lists the datums with `listed` true lists each once. A match has no `leads_to` when it is of itself alone, is not only an alias, is listed, and has no alias to give. Everything else in the answer stays as it was (E875, E234).
  <!-- ail sdd.from: UC45; sdd.decided-by: decisions#{D146, D221, D301} -->
- **R1009** (assumed) A question for words can ask with `listed_only`. It then gives each corrected match, and each other match that has no `leads_to` or has one in which `listed` is true. It passes over the rest as it passes over datums that are no match (R937). So a part has as many matches as it asks for while such matches are left, unless it ends early (R937). Without `listed_only`, every match is given (E875, E234).
  <!-- ail sdd.from: UC45; sdd.decided-by: decisions#D146 -->
- **R937** (assumed) In each scope, a part may end with fewer matches than it asks for once it has looked at 10,000 datums that hold every word and are no match, such as corrected ones or those that are not seen in the view, while datums are left to look at. It then says that there may be more, also when it gives no match, and gives a continuation. Going on from it gives each match that is left once (E875).
  <!-- ail sdd.from: UC45; sdd.decided-by: decisions#{D127, D221} -->
- **R938** (assumed) A question for words that nothing matches is answered as having no match once no datum is left to look at (E876).
  <!-- ail sdd.from: UC45; sdd.decided-by: decisions#D127 -->
- **R939** (assumed) A question for words in which there is no word (K55), such as `!?` or an empty text, is refused as not understood (E877).
  <!-- ail sdd.from: UC45; sdd.decided-by: decisions#D127 -->
- **R940** (assumed) A question for words says that history was dropped, in a scope, when a dropped fact would be a match there had its content held the words. It says so whatever the content was, since DNA no longer has it, and in every part of the answer (E879).
  <!-- ail sdd.from: UC45, dna-spec; sdd.decided-by: decisions#D127 -->
- **R941** (assumed) On a store whose datums were captured before DNA kept anything to find them by, a question for words gives, from the first request on, the same answer as it gives once DNA has prepared them all. DNA prepares them while the store is used, and captures, erasures, drops, and questions are answered before it is done (E880).
  <!-- ail sdd.from: UC45; sdd.decided-by: decisions#D127 -->
- **R942** (assumed) On the reference machine (K13), in a store of about 2 million datums from which nothing was dropped, 1 million of them texts of 4 to 20 words, all captured by a DNA that can find by words, 99 of every 100 single questions, asked one at a time, for the first 100 matches of one or two words, or for a part that goes on, are answered within 50 ms, also for a word of one letter and for a word whose texts are not seen in the view, but not for a word that more than 750 aliases hold of which neither the aliases nor their things are seen there (decisions#D301) (E875).
  <!-- ail sdd.from: UC45, store#K13; sdd.decided-by: decisions#{D127, D221, D301} -->

### UC48

- **R1039** (assumed) A question for the newest things and notes gives the datums that somebody recorded for themselves, the one recorded last first (K25). A thing is a datum that connects nothing. A note is a datum of the kind `other` (R1040) that has a text or that answers another. What a datum is, is read from the datum and from what was recorded together with it, and nothing that anybody says of it later changes that. So a datum is neither when it is a fact, a membership, or `held`, whatever text it has, and when it is a part: when a datum of the same capture connects it as an alias, a field, a start, an end, a view, or how a view reads a field, when the same capture gives it an alias that begins with `field:`, or when the capture names it as its reason. A part, other than a reason, is a thing or a note all the same when that capture gives it a name or puts it in a set. A reason never is. An erased or dropped datum is not given. Where the view of erasures is asked, or one that includes it, also through others, the records of erasures in it are given too (store#R1278). With a view, only what is not corrected and not removed is given, and only what is in it (store#R1272) unless the question is of the whole store (store#R12), in whatever scope, with the state of each field that is asked for. Of a merged group it then gives one: the one that stands for all, or, when that one is no thing and no note, the next in the order of the group (store#K89) that is. Without a view the whole store is looked at, nothing is merged, and no state is given. As of a point, only what was recorded by it is given, with a view and without one (E896, E897).
  <!-- ail sdd.from: UC48; sdd.decided-by: decisions#{D148, D221, D228, D275} -->
- **R1052** (assumed) The answer for the newest things and notes says whether there are more, and gives the one to go on before. It gives 100 when the question names no number. A question can go on before any datum of the store, also one that is no thing or note. Read so to the end in a store that does not change, each is given once and none is left out (E896).
  <!-- ail sdd.from: UC48; sdd.decided-by: decisions#D148 -->
- **R1053** (assumed) On a store of a DNA from before this question, it gives from the first request on the same answer as on a store that was made since (E896).
  <!-- ail sdd.from: UC48; sdd.decided-by: decisions#D148 -->
- **R1055** (assumed) Nothing that a person recorded is missing from every answer: what is recorded in a view is in it, but for what the view takes out (store#R1198). Each datum that is a thing or a note (R1039) is in the answer for the newest things and notes when that is read to the end in a view. Only these are left out: what is not in the view, what was corrected, removed, erased, or dropped, and what was merged with one that is given in its place (R1039). This is so also in a store that DNA 0.1.0 wrote (E896).
  <!-- ail sdd.from: UC48; sdd.decided-by: decisions#{D148, D221} -->

### UC49

- **R1061** (assumed) A search asks by parts. Each word (K55) of `words` is a part. Each of `facts`, a field with a value, is a part. `derived_from`, with one datum or several, and `stale` are one part together. A search gives, for each scope it asks about, each thing or note for which every part is fitted by some datum that tells of it (R1063) and that counts for it (R1064), and no other. Each is given once, however many datums fit. Two parts can be fitted by two datums, so `ada nurse` finds the thing whose name is Ada and whose job is nurse. A search with no part, and one whose `words` hold no word, is refused as not understood. One that names a datum, a field or a scope by an identity that the store does not hold and has not dropped is refused too, and so is one that names a world time beside `derived_from` or `stale` (derive#R826). A dropped datum in `derived_from` is not refused, and derive#R1073 says what is found by it (E898, E899, E903).
  <!-- ail sdd.from: UC49, dna-spec, derive#R826; sdd.decided-by: decisions#D150 -->
- **R1062** (assumed) What fits a part: a word is fitted by a datum whose content is a text that holds it, as R935 has it for one word. When a piece of `words` between spaces is written as DNA writes a number, each word of that piece is fitted by a number of the same amount too, so `42` is fitted by 42 and not by 420, and `3.14` by 3.14. Only the number of a fact, or of a datum that connects nothing, counts so: the place of a member in a set does not. A fact in the field `dna:alias` with a value that is a text is fitted by an alias that is equal to it without regard to letter case, though an alias is no fact, and with any other value by nothing. What follows is of all other fields, also of one that a person named `alias`. A fact with a value that is a text, a number, or a truth is fitted by a fact of that field whose content is equal to it: a text without regard to letter case (R1003), a number by its amount, so that 2 and 2.0 are equal, and a truth exactly. A fact with a value that is a datum is fitted by a fact of that field that connects, in the role `value`, that datum or one merged with it. `derived_from` is fitted by a kept answer (K38) that was worked out from that datum (derive#R1073), and with several datums by one that was worked out from each. `stale` is fitted by a kept answer that is stale (derive#R833). When both are asked, one kept answer has to fit both (E898).
  <!-- ail sdd.from: UC49, derive#UC35; sdd.decided-by: decisions#{D150, D227} -->
- **R1063** (assumed) What a datum tells of: a fact tells of each datum that it is about. A membership tells of its members. A datum with a text, also a fact, tells of each datum that it is an alias of, but for a part that asks for a field other than `dna:alias`. A text that is only an alias (R1005) is a part, so it tells of itself only as any other part does. A datum that is `held` (R1040) tells of what it connects in the roles `of` and `typed`. A text that a capture names as its reason tells of what the first 100 datums of that capture tell of. A thing or a note tells of itself. When what is told of is itself a fact, a membership, or `held`, what that one tells of is taken in its place, and so on, so a remark on a fact leads to the thing that the fact is about. A part (R1039), such as a field, a date, or a text that is only an alias, is no thing or note by its own text, and is given only when a fact that counts for it is about it (E898).
  <!-- ail sdd.from: UC49, UC48; sdd.decided-by: decisions#{D150, D301} -->
- **R1064** (assumed) Which datums count for a thing: those that are counted, are not corrected, belong to the scope asked about, and hold at the chosen world time (R258). A name, and the content of a datum that connects nothing, count in the scope asked about also when they belong to none. An alias counts in every scope, when the datum that connects it is seen in the view and holds. So a search finds an alias wherever a question of aliases (R1001) gives it for a thing that is given, also where the text itself does not stand (R1390). A word of DNA that a datum connects as an alias is the one exception, because no search finds those words by their text. For a question that names whose datums count (R239), whoever recorded the datum that connects it said the alias. A thing is given when it is seen in the view, or when the question is of the whole store (store#R12), whoever recorded it. A thing or note that was erased is given for the facts about it that hold, unless it was erased as a whole (forget#R1162). One that was dropped is not given, and neither is one that was corrected or removed, unless the search asks with `history_too`. Things that are merged (R255) are one: what is told of any of them counts for all, and the one of them is given that a question for the newest things and notes would give (R1039), or, when it would give none, the first recorded of them that can be given. With `history_too` a search gives the one that it would give without it, and only when that is none, the first recorded of them that can be given, so an old one never takes the place of one that is there (E898).
  <!-- ail sdd.from: UC49, UC48; sdd.decided-by: decisions#{D150, D221, D301} -->
- **R1065** (assumed) The things and notes that are given come in two groups. First come those that are found by name: each word asked for is fitted, as R1062 says, by one of their names that counts for them, their aliases, or, for a datum that connects nothing, its content. All others follow, and without words none is found by name. In each group the one recorded last comes first (K25). A search gives, for each scope, as many as it asks for, or 30 when it does not say, and never more than 1,000, and tells as `count` how many there are in that scope. There is no way to go on, but to ask for more (E898, E901).
  <!-- ail sdd.from: UC49; sdd.decided-by: decisions#D150 -->
- **R1066** (assumed) Each is given as it was captured, with its recording, whether it was found by name, and `fits`: datums that fit the parts, at most 10 in all, and `more_fits`, a number. They are taken in this order, each only when it fits a part that none before it fits, until every part has one: one that holds before one that does not, one that fits more parts before one that fits fewer, a name or an alias before another, and the one recorded last before an earlier one. After these come all others that fit the part of `derived_from` and `stale`, in the same order, so that no text that was asked for is hidden behind another of the same thing. `more_fits` says how many of those were left out because 10 are given. For a fact, `fits` tells the field, its value, and its recording; for an alias, the alias as R1390 tells it, with what connects it as `alias` and the recording of that as `alias_recording`; and for another text, the text. A kept answer (K38) among them that holds has its state, and what makes it stale or unknown, as derive#R822 has it, when the search names no world time (E898).
  <!-- ail sdd.from: UC49, derive#UC34; sdd.decided-by: decisions#{D150, D301} -->
- **R1067** (assumed) With `history_too`, a datum also counts for a thing when it is corrected, removed, ended, or not started. So does a thing or a note that was corrected or removed. Each of `fits` that does not hold tells what became of it as R1033 does: what corrected it, what removed it, what ended it, and whether it starts later. A thing that was corrected or removed tells by what (E898).
  <!-- ail sdd.from: UC49, UC11; sdd.decided-by: decisions#D150 -->
- **R1068** (assumed) What a search finds is whole, and `counted_all` is true, when none of these limits is passed in a scope: 10,000 datums that may fit a part; 2,000 of them that have to be looked at one by one, because a correction, a removal, another fact of the same field, or the like bears on them; and 500 kept answers of which it has to be judged whether they are stale or unknown. More than 10,000 datums for a part do not pass the first limit when at most 10,000 may fit another part, and at most 500 things or notes fit that other one, each with at most 2,000 datums that tell of it. When a limit is passed, the newest up to the limit are looked at and the others are left out. When more than 10,000 may fit every part, a thing is still found when one of the newest 10,000 of each part tells of it and no other limit leaves that one out. Then `counted_all` is false, at least `count` fit, and what is given does fit all the same. When there are words, the things and notes that are called exactly as all the words together, in any letter case, and that fit the other parts are found also then, up to 500 of them (E901).
  <!-- ail sdd.from: UC49; sdd.decided-by: decisions#D150 -->
- **R1069** (assumed) When a datum fits a part and would count but for its scope, and with it a thing or a note that is not given fits every part in that scope, the answer names the scope as one of `also_in`, 5 at most. The search says `history_dropped` when a dropped fact could have been a match, as R940 has it (E902, E898).
  <!-- ail sdd.from: UC49, UC45; sdd.decided-by: decisions#D150 -->
- **R1070** (assumed) A search that nothing fits is answered with no thing, a `count` of 0, and `counted_all`, which is false when not all was looked at (E900).
  <!-- ail sdd.from: UC49; sdd.decided-by: decisions#D150 -->
- **R1088** (assumed) The answer to a search by `stale` also has `unsure` for each scope: the things and notes that the same search would find there if `stale` were fitted by a kept answer that is unknown (derive#R833) instead, given in the same way, as `datums`, with a `count` and a `counted_all` of their own. `most` holds for each of the two lists by itself. A thing with a text of each kind is in both. `also_in` names the scopes, 5 at most, and `history_dropped` tells, for both searches together. So who looks for what needs another look also learns of what DNA cannot tell (E898, E900, E901, E902).
  <!-- ail sdd.from: UC49, derive#UC35; sdd.decided-by: decisions#D150 -->
- **R1071** (assumed) On a store whose datums were captured before DNA kept anything to find them by, also one that DNA 0.1.0 wrote, a search gives from the first request on what it gives once DNA has prepared them all. An older DNA that captures into the store leaves out nothing that a search needs (E898).
  <!-- ail sdd.from: UC49; sdd.decided-by: decisions#D150 -->
- **R1072** (assumed) On the reference machine (K13), in a store of a million datums, a search is answered within 100 ms in 99 of every 100 single questions, asked one at a time: for a word that 100,000 texts hold, for one that a single text holds, for a fact that 100,000 things have, for two of these together, for `stale`, and for `derived_from`. So is a question for 30 fields in such a store with 1,000 fields, within 500 ms. A search in `dna:by` for one who recorded all of such a store is answered within 250 ms, because DNA asks of each datum on its own whether it is in the view. A word that more than 750 aliases hold of which neither the aliases nor their things are seen in the view can take longer, as in R942 (decisions#D301) (E898, E928).
  <!-- ail sdd.from: UC49, store#K13; sdd.decided-by: decisions#{D150, D277, D301} -->

### UC52

- **R1140** (assumed) A removed datum (K60) that is no fact is in no answer that lists what holds: not among the newest things and notes, the results of a search and the matches of words, but for an alias that is told as R1390 has it, what connects a datum, the members of a set, the threads, the messages that wait, the datums that some steps lead to, or the kept answers that were derived from something. Where only some of the datums that are merged are removed, and the one that the newest things, a search, an alias, or a name would give is one of these, the next one stands for all (store#K89) (E920).
  <!-- ail sdd.from: UC52, dna-spec; sdd.decided-by: decisions#{D151, D301} -->
- **R1141** (assumed) What only says something of a removed datum goes with it, and is in none of the answers of R1140 either. This is so for a fact when each datum that it is about is removed, for a membership when its member or its set is, and for an alias when each datum that it leads to is. The text of the alias goes with it when it is only an alias (R1005), whatever it connects itself, unless a fact that counts for it is about it (R1063). Else it stays, and R1390 says how it is told. A fact about a fact follows the datum that the other one is about. A note stays, because it says something by itself (E920).
  <!-- ail sdd.from: UC52; sdd.decided-by: decisions#{D151, D301} -->
- **R1142** (assumed) A question that names a removed datum by its identity is answered as if it were not removed, as a question for history (store#R1202): what it holds, its state, its aliases, its members, and what connects it. `get` says what removed it, as `removed_by` (E921).
  <!-- ail sdd.from: UC52; sdd.decided-by: decisions#{D151, D221} -->
- **R1143** (assumed) An alias or a name leads to no removed datum, so it can be given to another one, except the name of a view (R1147). When the datum is brought back, its aliases and names lead to it again, beside whatever else they lead to by then (E920).
  <!-- ail sdd.from: UC52; sdd.decided-by: decisions#D151 -->
- **R1144** (assumed) A fact about something else whose value is a removed datum stays, and holds as before (E920).
  <!-- ail sdd.from: UC52; sdd.decided-by: decisions#D151 -->
- **R1145** (assumed) The answer to a question that names a view, and gives `names`, also gives `removed`: for each datum in the answer that is removed, the identities of what removed it. In the answer that lists the views, each view has `names` and `removed` for itself, of what it includes and takes out. `removed` is left out when there is none (E920).
  <!-- ail sdd.from: UC52; sdd.decided-by: decisions#{D151, D162, D221} -->
- **R1146** (assumed) A new fact, membership, or alias of a removed datum is kept, and does not bring the datum back. It is there with the rest once the datum is brought back (E920).
  <!-- ail sdd.from: UC52; sdd.decided-by: decisions#D151 -->
- **R1147** (assumed) A view is removed, and brought back, as every other datum is, whoever does it (store#R18). A removed view is not listed among the views, and its name leads to it no more: a request that names it by its name is refused, and the refusal gives its identity. The name stays taken, so that no other view gets what was meant for it. By its identity it is a view as before, so what an application records with it goes on. The record of an erasure of the view as a whole counts as a removal of it (forget#R1162) (E922).
  <!-- ail sdd.from: UC52; sdd.decided-by: decisions#{D151, D222} -->
- **R1148** (assumed) A removed list is a removed thing. Its items stay what they are, and are members of it still when it is asked for by its identity (E920, E921).
  <!-- ail sdd.from: UC52; sdd.decided-by: decisions#D151 -->
- **R1149** (assumed) Once a datum is brought back, each answer about the present is as it was before the removal, as far as nothing else was recorded, except that a question that names one of the two removals, or that asks for the changes of the store, still finds them. A question for what is removed (R1150) then gives neither (E923).
  <!-- ail sdd.from: UC52; sdd.decided-by: decisions#D151 -->
- **R1150** (assumed) A question for what is removed gives each removal that is in effect and seen in the view in use, as a question for history sees it (store#R1202), the one recorded last first, each with what it removes, who recorded it, and when. So when the mission includes the crew, and the crew is removed, the mission gives that removal, in whichever view it was recorded. It can be asked for in parts. The record of an erasure is not among them, and neither is a removal of a removal (E924).
  <!-- ail sdd.from: UC52; sdd.decided-by: decisions#{D151, D221, D222, D229} -->
- **R1151** (assumed) A search and a question for words that also take what no longer holds find what is removed, and what goes with it, as before the removal. The answer says what removed each datum that is removed (R1145), and for what goes with one, what removed that one (E921).
  <!-- ail sdd.from: UC52, R1067; sdd.decided-by: decisions#D151 -->

### UC53

- **R1331** (assumed) A question for the fields gives each field (store#K85) that is in the view in use (store#K65), or, when it asks for the whole store, each that the store holds, but none that is removed, erased, or dropped. Those that are merged are one. They come in the order of their names, without regard to letter case, and those of one name in the order in which they were recorded. It gives 100 when the question names no number, and 1,000 at most, with the number of all as `count`, and can go on after one of them. When the field to go on after is not among them any more, the question is refused, and says to begin again. Asked with `count_to`, it gives only `count`, and stops at that number. DNA's own words are in every view, so they are not among these and are not counted. They come apart, as `built_in`: each in which a fact holds that is seen there, and always `dna:by`. When the store has fields that are not in the view, `not_in_view` says how many (E928, E929).
  <!-- ail sdd.from: UC53; sdd.decided-by: decisions#D275 -->
- **R1332** (assumed) Each field comes with its identity, the name by which a command finds it, what holds for it in `dna:description`, and `used`: how many facts in it hold now, in whatever scope, and are seen in the view, or are in the store when that is asked. That name is what follows `field:` in an alias that leads to it: the one that holds for it in `dna:name` too, in any letter case, when there is one, and else the one recorded last. A field with no such alias has its name as an answer calls it (reach#R1102). DNA looks at the facts in a field from the one recorded last, and stops when 101 of them hold, or when it looked at 1,000. When it stopped with others left, `used` is how many hold among those that it looked at, and the answer says that it did not look at all of them. A word of DNA has the description that DNA gives it, and `dna:by` has no `used` (E928, E929).
  <!-- ail sdd.from: UC53; sdd.decided-by: decisions#{D275, D276, D277} -->
- **R1333** (assumed) A question for one field gives that one, also when it is not in the view, and says so then. Beside what R1332 says it has its aliases, its recording, the rule by which the view reads it, with whether the view sets that rule (R1020), and as `newest` the 5 facts recorded last of those that `used` counts. When answers call it by another name than that of R1332, `called` has the other one (E928).
  <!-- ail sdd.from: UC53; sdd.decided-by: decisions#D275 -->

## Open questions

The other questions about this capability are in the parent, so the owner finds them in one place.

- Q56: (kept open by the Council's choice, 2026-12-26) Is the order clear now in which a part of a state is given (R1112)? R1112 was mended after the last round, and no judge has read the mend.
- Q57: (kept open by the Council's choice, 2026-12-26) Is it clear now that the most facts, both counts, and the number at which DNA stops are for all scopes together (R1112)? R1112 was mended after the last round, and no judge has read the mend.
- Q58: (kept open by the Council's choice, 2026-12-26) Is it clear now that no planned fact is counted when planned ones are not asked for (R1112)? R1112 was mended after the last round, and no judge has read the mend.
- Q59: (kept open by the Council's choice, 2026-12-26) Is it clear now which fields are given when a question names some facts (R1111)? R1111 was mended after the last round, and no judge has read the mend.
- Q60: (kept open by the Council's choice, 2026-12-26) Is it clear now that a sum gives its whole total when a question names only some of its facts (R1111)? R1111 was mended after the last round, and no judge has read the mend.
- Q61: (kept open by the Council's choice, 2026-12-26) Which store does the limit of 1 second hold for (R1113)? R1113 was mended after the last round, to say one that holds little else, and no judge has read the mend. It was not measured in a store of a million datums.
- Q207: Is it right that a question that names both a view and whose datums count gives only what is seen in that view (R239, D221)? `--only Hanna --view mission` leaves out what Hanna said that is not seen in the mission. The owner chose that naming Hanna only filters (D233), and has not answered this part (Q146 of [dna#161](https://github.com/cyberuni/dna/issues/161)). It is assumed.
