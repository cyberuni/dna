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
- **Inputs:** the thing; a field, or all fields; the instance in use; and any of the four settings the actor chooses.
- **Success:** for each field, the facts its reading rule leaves, each with its recording, or that nothing holds.
- **Extensions:**
  - **UC6.1** (assumed) The question names a datum the store does not hold: refused (E214).
    <!-- ail -->
  - **UC6.2** (induced) No fact is left: the answer says that nothing holds (E209).
    <!-- ail sdd.from: dna-spec -->
  - **UC6.3** (assumed) A field is read as a sum and a fact is no number: no total is given (E212).
    <!-- ail -->
  - **UC6.4** (assumed) The schema gives the field more than one reading rule, or one that DNA does not know: it is read as "current", and the answer says so (E213).
    <!-- ail -->
  - **UC6.5** (assumed) The start or the end of a fact is not on the timeline of its scope: the fact is reported as unplaced (E205).
    <!-- ail -->
  - **UC6.6** (induced) The cause of a fact was corrected: the fact is reported as in doubt (E206).
    <!-- ail sdd.from: dna-spec -->
  - **UC6.7** (induced) The answer reaches an erased or a dropped fact: see [Forget](../forget/README.md).
    <!-- ail sdd.from: dna-spec -->

### **UC7** (induced) — Learn what held at another moment (A10.1, A11.2)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D2; sdd.serves: store#{A10.1, A11.2} -->

- **Trigger:** an actor wants to know what held at a point in the world, what was believed at an earlier moment, or both.
- **Entry node:** `Q` for the question, and `F` for each fact.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the inputs of UC6, with a point in world time, a point in author time, or both.
- **Success:** the answer for those points.
- **Extensions:**
  - **UC7.1** (assumed) The point in author time is later than now: refused (E215).
    <!-- ail -->
  - **UC7.2** (assumed) The point in world time is not on the timeline of one of the scopes named, or of the facts in no scope when they are asked for: refused (E216).
    <!-- ail -->

### **UC8** (induced) — See who disagrees (A11.2, A8.1)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#{D19, D37}; sdd.serves: store#{A11.2, A8.1} -->

- **Trigger:** an actor wants to know which sources say different things, or what the voices it counts leave out.
- **Entry node:** `L` for a field, and `Q` for the question.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the inputs of UC6, with the voices to count, or every voice.
- **Success:** every fact that is left, with its author and its source, and none chosen over another.
- **Extensions:** none, the refusals of UC6 cover this question too.

### **UC9** (induced) — Read the members of a set (A1.2, A2.1, A5.4, A8.1)
<!-- ail sdd.from: dna-spec; sdd.serves: store#{A1.2, A2.1, A5.4, A8.1} -->

- **Trigger:** an actor wants the members of a set by list, such as the messages of a thread.
- **Entry node:** `M` for each membership, and `Q` for the question.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the set; the instance in use; any of the four settings the actor chooses; and, for a part, how many members, and from which end or continuation (K32).
- **Success:** the members, in order.
- **Extensions:**
  - **UC9.1** (assumed) The set has no member: the answer says so (E220).
    <!-- ail -->
  - **UC9.2** (assumed) Members share a position, or have none: they are still in one fixed order (E218).
    <!-- ail -->
  - **UC9.3** (assumed) The actor asks for a part of the members: that part is given, with whether there is more (E232).
    <!-- ail -->
  - **UC9.4** (assumed) The continuation belongs to another question, or this store never gave it: refused (E234).
    <!-- ail -->

### **UC10** (induced) — Reach a datum by another name (A3.1)
<!-- ail sdd.from: dna-spec; sdd.serves: store#A3.1 -->

- **Trigger:** an actor has a handle, or a duplicate, of a datum it wants.
- **Entry node:** `H` for a handle, and `G` for a merge.
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the handle, or the datum; the instance in use.
- **Success:** the datum the handle leads to, or the state of everything merged with the datum.
- **Extensions:**
  - **UC10.1** (assumed) No alias has the handle: the answer says so (E222).
    <!-- ail -->
  - **UC10.2** (assumed) The handle is an alias of more than one datum: all of them are returned (E223).
    <!-- ail -->
  - **UC10.3** (induced) The merge was withdrawn: each datum has its own facts again (E225).
    <!-- ail sdd.from: dna-spec -->

### **UC11** (induced) — Find datums by what they connect (A3.2, A4.1, A6.1)
<!-- ail sdd.from: dna-spec; sdd.decided-by: decisions#D26; sdd.serves: store#{A3.2, A4.1, A6.1} -->

- **Trigger:** an actor wants the datums attached to a datum, such as all facts that name a battle as their cause.
- **Entry node:** `N`
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** one or more datums, each with a role or with any role; whether corrected datums are wanted too; the instance in use; any of the four settings the actor chooses; and, for a part, how many matches, and from which end or continuation (K32).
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
- **Entry node:** `W`
- **Entry points:** the local service (primary); the command line; the endpoint for agents.
- **Inputs:** the datum to start from; the ways of being joined that a step (K22) may use; how many steps, or as far as they go; the most datums to return; the instance in use; and any of the four settings the actor chooses.
- **Success:** every datum within that many steps, each with one shortest way to it.
- **Extensions:**
  - **UC15.1** (assumed) The network loops: the question still ends (E229).
    <!-- ail -->
  - **UC15.2** (assumed) More datums can be reached than the actor asked for: the answer says that it is not whole (E230).
    <!-- ail -->
  - **UC15.3** (assumed) No datum can be reached: the answer says so (E231).
    <!-- ail -->

## Decision graph

```mermaid
flowchart TD
  F([A fact about the thing and the field])
  F -->|E200: it is not counted| f1[Left out]
  F -->|E201: it is corrected| f2[Left out]
  F -->|E202: counted, not corrected, and holds at the chosen world time| f3[In the answer, with its recording]
  F -->|E203: it has not started| f4[Left out]
  F -->|E204: it has ended| f5[Left out, except where the rule is every, or is a sum and only a following or later fact ended it]
  F -->|E205: its start or its end is not on the timeline of its scope| f6[Reported as unplaced]
  B([A fact that names a cause])
  B -->|E206: the cause is corrected, and nothing confirmed the fact since| b1[Returned, and in doubt]
  B -->|E207: the cause is not corrected, or the fact was confirmed since| b2[Returned, and not in doubt]
  L([What is left for a field])
  L -->|E208: read as current, or no reading rule, one fact or more| l1[All of them, each with its recording]
  L -->|E209: no fact| l2[Nothing holds]
  L -->|E210: read as every| l3[All that started]
  L -->|E211: read as a sum of numbers| l4[The total]
  L -->|E212: read as a sum, and a fact is no number| l5[No total, and that fact named]
  L -->|E213: more than one reading rule, or one that DNA does not know| l6[Read as current, and the answer says so]
  Q([A question])
  Q -->|E214: it names a datum the store does not hold| q1[Refused, naming it]
  Q -->|E215: recorded by a point later than now| q2[Refused]
  Q -->|E216: a world time that is not on the timeline of one of the scopes asked about, those in no scope counting when asked for| q3[Refused whole, naming the scope]
  Q -->|E234: it goes on from a continuation of another question, or one this store never gave| q5[Refused]
  Q -->|E217: its settings can be met| q4[Answered by them, or by the defaults]
  M([A membership of the set])
  M -->|E218: counted, not corrected, and holds| m1[Its member is returned, in order]
  M -->|E219: any other| m2[It gives no member]
  M -->|E220: there is none| m3[The set has no member]
  M -->|E232: a part of the members is asked for| m4[That part, and whether there is more]
  H([A handle])
  H -->|E221: an alias of one datum| h1[That datum]
  H -->|E222: an alias of no datum| h2[Told that nothing has it]
  H -->|E223: an alias of several datums| h3[All of them]
  G([A thing with a merge])
  G -->|E224: the merge is counted, and not corrected| g1[The facts of both]
  G -->|E225: the merge is not counted, or is corrected| g2[Its own facts]
  N([A question for what connects a datum])
  N -->|E226: datums match| n1[Every match]
  N -->|E227: none does| n2[Told that there is none]
  N -->|E233: a part of the matches is asked for| n3[That part, and whether there is more]
  W([A question that follows connections])
  W -->|E228: datums within the steps| w1[Each of them, with a way to it]
  W -->|E229: a way leads back to a datum already reached| w2[Not followed again]
  W -->|E230: more datums than asked for| w3[Told that the answer is not whole]
  W -->|E231: none| w4[Told that there is none]
```

## Criteria

### UC6

- **R200** (induced) When one fact about a thing and a field read as "current" is counted, is not corrected (K24), and holds at the chosen world time, and no other does, the state of that field is that fact, with its value and its recording (E202, E208).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D2 -->
- **R201** (induced) The state of a thing, asked for with no field named, gives the state of every field that has a fact left (E208).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D2 -->
- **R202** (induced) While a counted replacement of a fact is not corrected, the state returns the replacement when it holds, and never the fact it replaced (E201, E202).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R203** (assumed) After a replacement is itself replaced, the state returns only the last replacement (E201, E202).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R204** (assumed) When a second fact replaced a first and a third replaced the second, withdrawing the second changes nothing: the state still returns only the third (E201, E202).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R205** (induced) After a fact is withdrawn, the state does not return it (E201).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R206** (induced) After a replacement is withdrawn, the state returns the fact it had replaced, when no other counted correction of that fact stands (E202).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R207** (induced) After a withdrawal is itself withdrawn, the state returns the fact again, when no other counted correction of that fact stands (E202).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D35 -->
- **R208** (induced) A correction, a merge, or a fact that follows another changes no answer of a question that does not count its author (E200).
  <!-- ail sdd.from: UC6, UC8, dna-spec; sdd.decided-by: decisions#{D19, D37} -->
- **R209** (induced) Each of the scope, the start, the end, the cause, the source (K19), and the followed fact that a replacement does not state itself is that of the fact it replaced (E202).
  <!-- ail sdd.from: UC6, dna-spec, store#K19; sdd.decided-by: decisions#D37 -->
- **R210** (induced) A replacement that states a scope of its own holds in that scope and no longer in the scope of the fact it replaced (E202).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R211** (induced) A fact read as "current" stops holding where a counted, uncorrected fact in the same scope that follows it starts, whoever captured the later one (E204).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D35 -->
- **R212** (induced) When a fact read as "current" is replaced in its own scope, the facts that followed it follow the replacement, and end it where they start (E204).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R213** (assumed) A fact read as "current" stops holding where a counted, uncorrected fact of the same thing, field, scope, and source (K19) starts later, where merged things are one thing. When both start at the same point, only the one recorded later holds, a replacement taking the place in time of the fact it replaced. Two facts of one capture never end each other, and neither do two facts that each replace one same fact, directly or through a chain of replacements (E204).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D35 -->
- **R214** (induced) A fact that a later one ended does not hold again when that later one ends (E204).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R215** (induced) A fact that starts after the chosen world time is not returned (E203).
  <!-- ail sdd.from: UC6, dna-spec -->
- **R216** (induced) A field with no reading rule is read as "current", and the answer does not say that a rule could not be used (E208).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D23 -->
- **R217** (induced) A field read as "every" returns each counted, uncorrected fact that has started, also when it has ended (E204, E210).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D23 -->
- **R218** (induced) A field read as a sum returns the total of the counted, uncorrected facts that have started, without those whose own end is reached. A fact that follows or comes later ends none of them (E204, E211).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D23 -->
- **R219** (assumed) A field read as a sum gives no total when one of its facts is no number, and names that fact (E212).
  <!-- ail sdd.from: UC6 -->
- **R220** (assumed) A field to which the schema of the instance in use gives more than one reading rule, or one DNA does not know, is read as "current", and the answer says that the rule could not be used (E213).
  <!-- ail sdd.from: UC6; sdd.decided-by: decisions#D23 -->
- **R221** (induced) A field with no fact left is answered with "nothing holds", which can be told apart from a thing the store does not hold (E209).
  <!-- ail sdd.from: UC6, dna-spec -->
- **R222** (assumed) A question that names a datum which the store did not hold at the chosen point in author time, and has not dropped since, is refused, naming it (E214).
  <!-- ail sdd.from: UC6, UC7, UC8, UC9, UC11, UC15 -->
- **R223** (assumed) A fact whose start or end is not on the timeline of its scope is reported as unplaced, and is left out under every reading rule (E205).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R224** (induced) A fact is returned and reported as in doubt when its cause is corrected by a counted, uncorrected correction recorded after the fact and after every counted, uncorrected datum that confirms it (E206).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D35 -->
- **R225** (induced) A fact is not reported as in doubt when its cause is not corrected, or when the fact, or a counted, uncorrected confirmation of it, was recorded after every counted, uncorrected correction of its cause (E207).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D35 -->
- **R226** (induced) A question that names no scope returns no fact that is claimed in a scope (E200, E217).
  <!-- ail sdd.from: UC6, UC7, dna-spec; sdd.decided-by: decisions#D20 -->
- **R227** (induced) A question that names a scope returns the facts claimed in that scope, and returns facts with no scope only when it asks for them too (E200, E217).
  <!-- ail sdd.from: UC6, UC7, dna-spec; sdd.decided-by: decisions#D20 -->
- **R228** (assumed) A question that names several scopes, or a scope and also the facts with none, gives the answer of each apart, with its scope or with none. A fact in one scope never ends a fact in another (E217).
  <!-- ail sdd.from: UC6, UC7, dna-spec; sdd.decided-by: decisions#D20 -->
- **R229** (assumed) A question that names no world time is answered for the present, or, in a scope with a timeline of its own, for the last point of that timeline (E217).
  <!-- ail sdd.from: UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R230** (assumed) On the reference machine (K13) at the expected scale (K12), 99 of every 100 questions for the latest state of a thing with 100 facts are answered within 50 ms (E217).
  <!-- ail sdd.from: UC6, store-fit, store#{K12, K13, K21}; sdd.decided-by: decisions#D13 -->

### UC7

- **R231** (induced) A question recorded by a past point, with its world time, scopes, and voices named, gives the answer the same question gave at that point, unless something it used was erased or dropped since (E217).
  <!-- ail sdd.from: UC7, dna-spec; sdd.decided-by: decisions#D2 -->
- **R232** (induced) A datum with a start or an end, such as a fact or a membership, holds at its start, and no longer holds at its end (E202, E204).
  <!-- ail sdd.from: UC7, dna-spec -->
- **R233** (induced) A fact, or any other datum, with no start holds from the beginning of the timeline of its scope (E202).
  <!-- ail sdd.from: UC7, dna-spec; sdd.decided-by: decisions#D35 -->
- **R234** (induced) Points of a scope with a timeline of its own are in the order of that timeline, and dates of the real timeline are in calendar order (E202, E217).
  <!-- ail sdd.from: UC7, dna-spec; sdd.decided-by: decisions#D37 -->
- **R235** (assumed) A question recorded by a point later than now is refused (E215).
  <!-- ail sdd.from: UC7 -->
- **R236** (assumed) A question is refused whole, naming the scope, when its world time is not on the timeline of one of the scopes it asks about, whatever the others are. The facts in no scope count as one of them when the question asks for them, and their timeline is the real one, of dates (E216).
  <!-- ail sdd.from: UC7; sdd.decided-by: decisions#D59 -->

### UC8

- **R237** (induced) When several facts are left for a field read as "current", the state returns every one of them, each with its recording, and chooses none (E208).
  <!-- ail sdd.from: UC8, UC6, dna-spec; sdd.decided-by: decisions#D37 -->
- **R238** (induced) For a field read as "current", two facts from different sources (K19) that hold at the same time, neither of which follows the other, are both returned, whichever was recorded later (E202, E208).
  <!-- ail sdd.from: UC8, dna-spec; sdd.decided-by: decisions#D35 -->
- **R239** (induced) A question that names its voices counts those and no others, whatever the schema says (E200, E217).
  <!-- ail sdd.from: UC8, dna-spec; sdd.decided-by: decisions#D19 -->
- **R240** (induced) A question that asks for every voice returns facts by authors the schema does not count, each with its author (E202, E217).
  <!-- ail sdd.from: UC8, dna-spec; sdd.decided-by: decisions#D19 -->
- **R241** (assumed) After a voice that counts adds an author as a voice, a question by default counts the datums of that author, the earlier ones included. After a voice that counts removes it, the question counts none of them (E200, E217).
  <!-- ail sdd.from: UC8, dna-spec; sdd.decided-by: decisions#D35 -->
- **R242** (induced) An author who does not count when it adds or removes a voice, itself included, changes no answer by it (E200).
  <!-- ail sdd.from: UC8, dna-spec; sdd.decided-by: decisions#D35 -->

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
- **R248** (assumed) A datum that several memberships make a member is returned once, at the first of its places (E218).
  <!-- ail sdd.from: UC9 -->
- **R249** (induced) Replacing a fact about a member, such as the text of a message, changes neither the place of that member in the set nor what is attached to it (E218).
  <!-- ail sdd.from: UC9, dna-spec; sdd.decided-by: decisions#D21 -->
- **R250** (assumed) A set with no member is answered as having none (E220).
  <!-- ail sdd.from: UC9 -->
- **R251** (assumed) On the reference machine (K13) at the expected scale (K12), 99 of every 100 questions for a thread of 100 messages, in order and each with the state of its text, are answered within 50 ms (E218).
  <!-- ail sdd.from: UC9, store-fit, store#{K12, K13, K21}; sdd.decided-by: decisions#D13 -->
- **R269** (assumed) A question for a part of the members of a set gives at most the number it asks for. From the first member, or a continuation (K32) of such a part, it goes forward in the order of the set. From the last member, or a continuation of such a part, it goes back in the reverse order (E232).
  <!-- ail sdd.from: UC9, store#K32; sdd.decided-by: decisions#D57 -->
- **R271** (assumed) Each part of the members of a set, or of what connects a datum, says whether there is more in its direction, and gives a continuation when there is (E232, E233).
  <!-- ail sdd.from: UC9, UC11; sdd.decided-by: decisions#D57 -->
- **R272** (assumed) Read part by part from one end until there is no more, with settings that name a fixed recorded by and a fixed world time, the members of a set, or the datums that connect a datum, are each given exactly once and none is left out, also while others capture, unless one is erased or dropped meanwhile (E232, E233).
  <!-- ail sdd.from: UC9, UC11, UC7; sdd.decided-by: decisions#D57 -->
- **R273** (assumed) Read part by part with recorded by left at now, each member or match that nothing changed meanwhile is given exactly once. One that is new is given when its place in the order is still ahead, and no part already given is affected (E232, E233).
  <!-- ail sdd.from: UC9, UC11; sdd.decided-by: decisions#D57 -->
- **R274** (assumed) A question that goes on from a continuation is refused, naming the cause, when this store never gave that continuation, or gave it for another set, other connected datums, another instance in use, or other settings (E234).
  <!-- ail sdd.from: UC9, UC11; sdd.decided-by: decisions#D57 -->
- **R275** (assumed) On the reference machine (K13) at the expected scale (K12), 99 of every 100 questions for a part of 100 members, or of 100 datums that connect a datum, are answered within 50 ms, wherever the part begins, also for a set of 1 million members and a datum that 1 million others connect (E232, E233).
  <!-- ail sdd.from: UC9, UC11, store#{K12, K13, K21}; sdd.decided-by: decisions#D57 -->

### UC10

- **R252** (induced) A handle that a counted, uncorrected alias attaches to one datum leads to that datum, and an older handle still does after a newer one is attached (E221).
  <!-- ail sdd.from: UC10, dna-spec -->
- **R253** (assumed) A handle that no counted, uncorrected alias attaches to a datum is answered as leading to none (E222).
  <!-- ail sdd.from: UC10 -->
- **R254** (assumed) A handle that counted, uncorrected aliases attach to several datums leads to all of them (E223).
  <!-- ail sdd.from: UC10 -->
- **R255** (induced) While a merge is counted and not corrected, the state of the duplicate and the state of the datum it is merged into are the same, and draw on the facts of both (E224).
  <!-- ail sdd.from: UC10, dna-spec; sdd.decided-by: decisions#D37 -->
- **R256** (assumed) Merges join in a chain: when a first datum is merged into a second and the second into a third, the state of each draws on the facts of all three (E224).
  <!-- ail sdd.from: UC10, dna-spec -->
- **R257** (induced) After a merge is withdrawn, the state of each datum draws only on the facts that name it, those captured during the merge included (E225).
  <!-- ail sdd.from: UC10, dna-spec -->
- **R276** (assumed) A question for the members of a set, for what connects a datum, or for what lies steps away from a datum answers for the datum it names, and not for a datum merged with it (E218, E226, E228).
  <!-- ail sdd.from: UC9, UC10, UC11, UC15; sdd.decided-by: decisions#D58 -->
- **R277** (assumed) While a merge is counted, is not corrected, and holds, it is among the datums that connect the duplicate, and among those that connect the datum it is merged into (E226).
  <!-- ail sdd.from: UC10, UC11; sdd.decided-by: decisions#D58 -->

### UC11

- **R258** (induced) A question that does not ask for corrected datums too, for what connects a datum in a role, returns every counted, uncorrected datum that does and that holds at the chosen world time, and no other. A fact that a later fact ended does not hold, and a datum with neither a start nor an end that nothing ended always holds (E226).
  <!-- ail sdd.from: UC11, dna-spec; sdd.decided-by: decisions#D26 -->
- **R259** (assumed) A question for what connects a datum, with no role named, returns every datum that the same question would return for any one role, each with its role (E226).
  <!-- ail sdd.from: UC11, dna-spec; sdd.decided-by: decisions#D26 -->
- **R260** (assumed) A question that names several datums, each with its role, returns only datums that connect all of them so (E226).
  <!-- ail sdd.from: UC11 -->
- **R261** (assumed) A question for corrected datums too returns them, each reported as corrected (E226).
  <!-- ail sdd.from: UC11, dna-spec; sdd.decided-by: decisions#D19 -->
- **R262** (assumed) A question that nothing matches is answered as having no match (E227).
  <!-- ail sdd.from: UC11 -->
- **R270** (assumed) A question for a part of what connects a datum gives at most the number it asks for, forward from the first recorded or back from the last recorded, in recorded order (K25), or on from a continuation (K32) of such a part in the same direction (E233).
  <!-- ail sdd.from: UC11, store#{K25, K32}; sdd.decided-by: decisions#D57 -->

### UC15

- **R263** (assumed) A question that follows connections returns every datum other than the first within the number of steps (K22) it names, each once and with one shortest way that names every datum on it, and no datum farther away, up to the most it asks for (E228).
  <!-- ail sdd.from: UC15, dna-spec, store#K22 -->
- **R264** (assumed) Every datum that such a question returns or goes through, such as a fact, an event, or a membership, is counted, is not corrected, and holds at the chosen world time (E228).
  <!-- ail sdd.from: UC15, dna-spec -->
- **R265** (assumed) A question that follows connections as far as they go ends in a network that loops, and returns each datum once (E229).
  <!-- ail sdd.from: UC15 -->
- **R266** (assumed) When more datums can be reached than the question asks for, it returns that many, the nearest first and those equally near in recorded order (K25), and says that more can be reached (E230).
  <!-- ail sdd.from: UC15 -->
- **R267** (assumed) A question that follows connections and reaches no datum is answered as reaching none (E231).
  <!-- ail sdd.from: UC15 -->
- **R268** (assumed) On the reference machine (K13) at the expected scale (K12), 99 of every 100 questions that go three steps out and reach 1,000 datums are answered within 50 ms (E228).
  <!-- ail sdd.from: UC15, store-fit, store#{K12, K13, K21}; sdd.decided-by: decisions#D13 -->

## Open questions

None open. The questions about this capability are in the parent, so the owner finds them in one place.
