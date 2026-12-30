# DNA specification

Draft, December 2026. This supersedes the 2014 notes in [`archive/internal/`](archive/internal/)
and the October 2026 draft, which described a datum as an identity with a series of values. The
owner's account of what DNA is for is in [`vision.md`](vision.md), cited here as "vision F12". The reasons for
each rule are in the [decision log](packages/dna/docs/decisions.md), cited as "D5".

## The idea

**Everything is a datum, and anything can be attached to a datum by attaching another datum.**

DNA is a database with one building block, the datum. It began as a tool for writing
fiction. Each character was a datum, each relationship between characters was another, and so was
each event. A story was built by connecting them. DNA generalizes that to any information:
programming, trading, social life, project work.

A person, a message, a connection between two people, the time it was recorded and who recorded it are
all datums. That makes DNA:

- **Open.** Anyone can add to any datum at any time, without changing it and without asking its owner.
- **Closed.** What is added is a datum too, so it can be added to in the same way, without limit.

## A datum

A **datum** is an identity, some content, and the datums it connects, each in a named role. It is
fixed when it is written. Content and connections may each be empty.

| Datum | Content | Connects (role: datum) |
| --- | --- | --- |
| `ann` | none | none |
| `f1` | 31 | subject: `ann`, field: `age` |
| `m1` | none | about: `issue-7` |
| `f2` | "tests fail" | subject: `m1`, field: `text` |
| `b1` | none | child: `ann`, mother: `eve`, place: `rome` |
| `f3` | none | subject: `ann`, field: `home`, value: `rome` |
| `f4` | 1 | subject: `ann`, field: `arms`, claimed_in: `story`, starts_at: `chapter-5`, because: `battle` |

`ann` is a thing: a datum that others describe. `f1` is a **fact**: a datum that gives one field of a
thing. Its value is its content, or another datum in the role `value`. `b1` is an **event**: a datum that several others take part in. These are ways of using a
datum, not kinds of datum.

A role is a datum, and so is a field. Both can be described, translated, or connected to
another store's name for the same thing.

## Rules

1. **There is one kind of thing.** Metadata, connections, events, types, sets, questions and answers
   are datums.
2. **A datum never changes.** Everything learned later is attached by a new datum. Erasing and dropping
   remove content. They are the only exceptions, and both are recorded.
3. **Attaching changes only the network, never what is attached to.**
4. **State is a question, not a record.** What was captured and how it is read are separate. The
   same question over the same record always gets the same answer.
5. **A question can recover only what was captured.** If a difference matters, capture it.
6. **Each fact has one home.** A fact repeated elsewhere names its source and can be rebuilt from it.

## Identity

A datum's identity is minted when the datum is written, or is the native ID the owning store gave it.
It is never derived from content: two people who say the same thing have made two datums. A
fingerprint of the content may be kept to find duplicates (D28). It is erased with the content.

A datum that lives in another store is identified by that **store and the native ID it had when it was
first referenced**, such as GitHub's `node_id` or Asana's `gid`.

- **A move adds an alias.** Transferring a GitHub issue gives it a new native ID. DNA attaches the new ID
  as an alias, and the datum keeps its identity.
- **A readable identifier is an alias.** `cyberuni/dna#12` changes when the issue moves. The old alias stays
  attached.
- **A path is not an identity.** A hierarchy is one way of looking.
- **A part with a stable name is a datum.** Statement `R7` of a specification has an identity: its file and
  `R7`. "The third paragraph" does not, because inserting a paragraph changes what it means.

## Capturing

**Capturing** writes one or more datums together, all or none. A **recording** is a datum attached to
everything captured together. It says when and by whom, in which view it was made when that is known, and may say from where and why. A recording has
no recording of its own. Only DNA writes recordings and the records of erasing, dropping and copying, so nobody can change who said
something. It counts by the time and author it states, so "who posted this?" has an answer.

**What limits a fact is part of the fact.** "The sun implodes in 3000" is true in one story. A fact names its
scope and when it holds in its own connections, as `f4` does above, so nobody can read it without them. Changing
a limit replaces the fact (D20).

**Two edits that look alike can differ.** Ann's age going from 30 to 31 may be a birthday or a typo fixed.

- **Something happened.** A new fact starts at a later point in the world and **follows** the earlier one, which
  stays true for its own time.
- **Something was recorded wrongly.** A new fact **replaces** the earlier one, and says so in its role `replaces`. A fact
  can also be **withdrawn** by a datum that names it, with nothing in its place. Both are **corrections**.
- **Something ended.** A fact, or any other datum, is **removed** by a datum that names it in the role `removes` and starts
  when it no longer holds. It was right until then, so this is no correction. The removal copies nothing. A thing, a note, a set or a view that
  is removed is from then on in no answer about what holds, and neither is what only tells of it. A question that names
  it, or asks about the time before, still has it.

A view says, for each field, which of the two an ordinary edit means.

**A correction is a datum, so it can be corrected.** Withdrawing a withdrawal or a removal brings the fact back. Withdrawing a
replacement brings back what it replaced. A correction or a removal may name only datums from an earlier capture, so a chain of
corrections always ends. Removals can still lead back to themselves, because what replaced a removed datum is removed with it.
The specification of asking says which of them counts then.

**A replacement stands in the place of what it replaced.** It takes the earlier fact's scope, times, cause, source
and `follows`, except those it states itself. It also corrects everything the earlier fact corrected, so a second edit does not
bring the first text back. So a claim put in the wrong story is moved by replacing it. Whatever followed the earlier
fact follows the replacement.

**An edit replaces a fact about a thing, never the thing.** Editing a message replaces its text. The message
keeps its identity, its place in the thread, and its replies (D21).

**Typing is not capturing.** An editor may save a draft many times and capture once. Which moments become
datums is the application's choice (vision F14).

## Time

DNA has no built-in clock. Two kinds of time are connected, like anything else.

- **World time** is when something holds in the world being described. It is a point on a **timeline**: a date on the
  real one, or "chapter 5" in a story. Dates are in order by themselves. A story names a set of points in order as its
  timeline, through the role `timeline`. A narrative is another ordered set, and is not its timeline.
- **Author time** is when something was recorded. The recording carries it. The store that records it assigns it, always
  increasing, so the past never gains a datum. When someone says "I knew this last week", that is separate information.

A fact with no start holds from the beginning of its scope's timeline. A fact holds until the `ends_at` it was captured
with, until the fact that follows it starts, or until it is removed. For a field read as "current", a later fact from
the same source also ends the earlier one of its **line of values**, with or without `follows`. The plain facts of one
source in a field are one line. A fact said as one value beside the others, through the role `added_beside`, begins a
line of its own. A change or a correction belongs to the line of the fact it names. Facts of different lines never end
each other this way, and nor do two facts of which one connects the other as `added_beside`. Later means that it starts
later, or, when both start together, that it was recorded later. Facts
of one capture that start together do not end each other. The source is what the recording says it is `from`, or its
author when it says nothing. A later fact from another source that follows nothing does not end it: the two disagree. So
do two replacements of one same fact, whatever their starts, because both claim its place.

What a removed fact had ended stays ended. But what was removed before it started, such as a plan, never held, so it ends
nothing.

An event is placed at a point. Its effects are facts that start there and name the event through `because`. "Ann
lost an arm in the battle" is a battle, and the fact that she has one arm from then on. When a cause
is withdrawn or replaced, its effects still stand, and are reported as **in doubt** until someone corrects or confirms them.

**The order in which a story is told is captured,** because a narrator chose it. A narrative is a set of
passages in order, separate from world time. A flashback is a passage whose place in the telling is later than
the events it tells.

## Asking

A **question** picks datums by what they are connected to or by the words they say, and may follow connections. Every question
has four settings, and each has a default.

| Setting | What it chooses | Default |
| --- | --- | --- |
| Recorded by | only datums recorded up to a point in author time | now |
| World time | what holds at a point on a timeline | the present on the real timeline, the last point in a story |
| Scope | which story or project the answer is about | facts that belong to no scope |
| Only | by whom what is given was recorded | everybody |

- **Scope is closed.** A plain question leaves out facts that belong to a scope, so a story's facts are never
  read as real. A question that names a scope gets only that scope's facts, unless it also asks for facts
  with none.
- **A view says what is seen, and the whole store what holds.** Anyone may attach a correction, and it counts in every view. A
  reader who wants to know what one person said names that person. The answer is then filtered by who recorded it, and
  changes in nothing else (D233). A thing that is found by what they said stays, whoever made it. A question that follows
  connections takes no such names yet. Who recorded something gives no permission to do anything (D222).

**State** is the answer to "what holds for this thing?" To find a field's state:

1. Gather the facts about that thing and field, and about every datum merged with it by a merge that passes recorded by
   and is not corrected.
2. Keep those that pass recorded by and scope.
3. Leave out each one with a correction that passes recorded by, and is not itself corrected.
4. Keep the facts that hold at the chosen world time. Only a fact that reached this step can end another.
5. Read what is left by the field's **reading rule**: **current** (all that still hold), **every** (all that started, ended
   or not, except those that were removed), **newest_from_its_owner**, a sum, and so on.
6. When the question names people, keep only what they recorded. A sum adds up only that.

A reading rule is attached to the field. Without one, the rule is "current", and for the fields `mentions` and `awaits` it is "every". When more than one fact is still left,
all are returned with their recordings. **A disagreement is an answer, not an error.** For "every", a fact counts once it has
started, also after it has ended, until it is removed. For a sum, it counts from its start until its own `ends_at` or its removal, and no
other fact ends it.

**Latest** is the state asked for with every setting at its default. It moves as datums arrive, and each answer it has
given stays true for the moment it was asked.

A question whose settings reach into history that was dropped says so. It never guesses. An erased value is
returned as erased, never as empty.

A question can itself be kept as a datum, so it can be named, shared, described and asked again.

## Types

A datum's **type** is attached. The owning store gives one, such as `gh.issue`. Any reader may attach others:
an agent's workflow sees the same issue as its mission. Removing a reader's type affects no one
else. A type is a datum, so "`gh.issue` is a work item" connects two types.

A part that something plays in only one connection is its role there, not its type.

## Sets and scope

**A set is a datum that others are members of.** Membership is a datum connecting a member and a set. A set keeps
its identity as members come and go: a story is the same story as it grows. A set may contain itself, because
the membership is a third datum.

- **By list:** each membership is captured.
- **By rule:** a question picks the members. A rule may not use its own answer, or anything derived from
  it, through a "not" or a count. Otherwise "does this set contain itself?" never settles.
- **A member of a member is not a member.**
- **One with no member yet** is known as a set when a datum types it as `set`.
- **Order is captured on the membership.** Its content is the member's position. A thread, a narrative and a timeline are
  sets in order.

**A scope is a set that a claim holds in.** In one story the sun implodes in 3000, and in another in 5000. Asked
from outside with both stories named, DNA gives both answers, each with its story.

Belonging and being claimed differ. The sun can be a member of every story. "Implodes in 3000" is claimed
in one. A fact names its scope in its own role, `claimed_in`. Membership is a datum of its own.

## Kept answers and staleness

An answer may be kept so it need not be worked out again. A **kept answer** is a datum derived from others. A
summary, an index entry and an agent's conclusion are kept answers too. It names:

- the question it answers, with its settings;
- what it read, down to the part that matters;
- the version of anything it read from another store.

It is **stale** when:

- something it read was corrected or erased, or a correction it relied on was;
- the version of the part it read changed;
- a new datum could add, remove or reorder what its question returns (D22);
- something it read is itself a stale kept answer;
- its world time was "the present", and a fact it could return has since started or ended.

It is **unknown** when DNA cannot tell, such as when a source gives no version. Otherwise it is **fresh**.

**Name the part that was read, when the part stands alone.** A test of statement `R7` should not go stale when `R8` changes in
the same file. But if a definition elsewhere changes what `R7` means, naming only `R7` looks fresh when it is not. Then
name the definition too, or the whole file.

**A change reaches what was derived from it, not what mentions it.** A scene that mentions Ann is not stale when
her age is corrected. A summary of who Ann is, is.

An answer read "as of" a fixed point in author time never goes stale, unless something it read is erased or
dropped, or its world time was "the present".

## Forgetting

- **Dropping.** A view may drop facts that were replaced, if they are seen in it, they are corrected in the whole store and also by their author, nothing is attached to them but their recording and their
  correction, and nothing was derived from them. Earlier questions that would have used them then say that history was dropped.
- **Erasing.** Erasing removes a datum's content for good, such as a pasted secret. The identity and a
  record of the erasure stay. So does what it connects, but for the value that a fact links to and a text that was
  recorded only as an alias, which are what those say. Nothing attached is erased with it, unless the request asks for the whole: then
  its facts and aliases go too, and it is removed for good. Everything derived from it goes stale. Erasure is
  finished only when no copy that DNA controls still holds the content, fingerprints and kept answers included. A copy of the store that a person asked for is a store of its own, and the erasure names it. The records
  of erasures are in a view that DNA has for them.

## Views

A **view** holds things: what was recorded in it and what that is about, and what it includes, but for what it takes out. What is
said about these things is seen in it, whoever said it and wherever. Any datum can be included: a person, a note, a list, another
view. What is on an included list, or in an included view, comes with it. A fact about a thing outside the view is not seen, and
still counts. A view also says how to read. There is one view for each way of using DNA, such as fiction writing or agent
communication, or for one piece of work. It is not a store. Its schema says which types, fields and roles it
uses, what an ordinary edit means for each field, how each field is read, and what is dropped.

A schema describes and guides. It does not close the network: a datum the schema never mentioned can
still be attached.

## Datums in other stores

DNA has two stores, by what a datum is. One file can hold both. The **native store** holds datums with no other home, such as agents' messages. The
**meta-store** holds what DNA knows about datums that live elsewhere: identity, aliases, connections and
observations.

- **The owning store is the home.** DNA keeps an **observation**: what a field was, at which version, and when it
  was seen. GitHub overwrites, so DNA can report only what it saw.
- **Fields from an owner are read "newest_from_its_owner".** Two observations are a change, not a disagreement. Newest
  goes by the owner's version where versions have an order, then by when it was seen, never by when DNA recorded it.
- **A change is written to the owning store,** and then observed. DNA does not record it as done before the store
  confirms it.
- **A connection kept in another store may be recorded at either end.** "Closes" on one issue and "closed by" on
  another are one connection seen from two sides. Either end is enough, because the two cannot be written together.
  Seeing an end again, unchanged, is the same claim as before. So one withdrawal holds until that end itself changes.
- **What a store cannot hold, DNA holds for it,** such as the order of a conversation about an issue.

**Context** is the unit a store controls access by, such as a repository or a channel. A datum lives in at least one context:
an Asana task can be in several projects. A context is not a scope: scope is about what is true where, and context is about who may read.

## Splitting and merging

People write coarse datums first and refine them later.

- **Splitting** makes new datums and connects them to the original, which keeps its identity.
- **Merging** connects a duplicate to the datum that stands for both. State gathers the facts of both. A new fact keeps
  the identity its writer named, so when a wrong merge is withdrawn, every fact is still on the right datum.
  What is merged is one group: when Ann is merged into Beth and into Cleo, all three are one. One datum stands for the
  group in every answer, and gives it its name. The other names still lead to it, as names do. Lists that are merged are one list,
  with each item once, and this is put together when it is read (D302, D306).

Give a part its own datum when it changes on its own, or when something depends on it alone.

## The starting vocabulary

DNA begins with a small set of datums, so that every view can read every other. They are ordinary datums with fixed
identities. An alias datum connects a text, as `alias`, `of` a datum, and a merge connects a `duplicate` `of` the
datum that stands for both.

| For | Roles |
| --- | --- |
| Facts | subject, field, value, because, added_beside |
| Recording | recorded, by, recorded_in, from, why |
| World time | starts_at, ends_at, follows, timeline |
| Correction and removal | replaces, withdraws, confirms, removes |
| Sets and scope | member, set, claimed_in |
| Identity | alias, duplicate, of |
| Reading | reads, by_rule, includes, excludes |
| Schema | view, edits_as, may_drop |
| Other stores | observed, version, seen_at |
| Forgetting | erased, dropped |
| Copies | copied |
| Derivation | derived_from, part, answers |
| Type | typed, type, and the type direction |
| Common fields | name, text, description |
| Attention | awaits, read_to, dealt_with |
| Reference | mentions |

An older store can hold one more word of a schema, may_erase. It has no effect any more, and nothing new is recorded with it.

As a datum or a field, each word has a name that begins with the prefix of the store that it is in, `dna:` or
`dna_log:`, such as `dna:from` and `dna_log:erasures`. So it never meets a name that a person gave.
The table and this text leave the prefix out (D227, D228). A name has `_` where a space would be (D251).

`name` and `text` are fields, not roles. What a thing is called, and what a message says, are facts, so both can be edited while
the thing stays the same. A datum with neither is shown by its own content.

`description` is a field too. It says what something is or is for. Every datum can have one, and a field needs it most, because its name alone
seldom tells it from another.

`awaits`, `read_to` and `dealt_with` are fields too. They say that a message waits for a person, how far its author read a thread, and
that a wait is over for the one it named. A message can wait for several people, each by a fact of its own. A later one leaves
the earlier ones as they are, unless it follows one of them.

`mentions` is a field of a message. Its value is a participant, and it says that whoever captured it takes the message to refer to that one. An
app finds out whom a name in a text means. DNA reads no text for it, says nothing about how it was decided, and tells nobody. A message can
mention none, one or many, each in a fact of its own.

It also holds the reading rules (current, every, sum, newest_from_its_owner) and the two meanings of an edit (happened,
recorded_wrongly).

## Applications

- [cynapse](https://github.com/cyberuni/cynapse): a communication network for agents and people.
- [cyber-truss](https://github.com/cyberuni/cyber-truss) (design only): how change settles across a network of artifacts.

## Open questions

- **Finding duplicates.** How are two datums about one thing noticed before they are merged?
- **Shared names.** How far should views agree on fields and roles beyond the starting vocabulary?
- **Erasing connections.** Erasure takes the value that a fact links to, and keeps what any other datum connects. Sometimes
  that connection is the secret.
- **Proof of author.** What shows that a recording's author is who it says?
- **Conflicting orders of world time.** What if two sources order the same events differently?
