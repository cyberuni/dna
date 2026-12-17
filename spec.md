# DNA specification

Draft, December 2026. This supersedes the 2014 notes in [`archive/internal/`](archive/internal/).
The owner's account of what DNA is for, and the reasoning behind the rules below, is in
[`vision.md`](vision.md). Where a rule here rests on a finding there, it cites it as
"vision F12".

## What DNA is

DNA is a way to remember anything about the world as a network of facts. It began as a tool
for writing fiction. Each character was one datum, each relationship between characters was
another, and so was each event and each change a character went through. A story was built
by connecting them. DNA generalizes that to any information: programming, trading, social
life, project work.

Its unit is the **datum**. A datum has an identity, a series of values, a type, and relations
to other datums. DNA says how datums are identified, how they change, how they are related,
typed, grouped and viewed, and how a change reaches what depends on it. It does not say
where datums are stored.

A store **materializes** a datum. A GitHub issue, an Asana task, a SQLite row, a section of a
markdown file and a scene in a manuscript are all materializations of datums. Any store that
can carry a datum and some metadata about it can implement DNA, and one network of datums
can span several stores at once.

## Principles

1. **A datum holds information about itself, and nothing more.** Information that belongs
   to two or more datums belongs to a relation or an event between them.
2. **Relations are first-class.** They are recorded explicitly, never inferred from where
   something happens to be stored.
3. **Hierarchy is a viewpoint, not identity.** Parent and child, folder and file, epic and
   story are relations seen from one side. No datum's identity derives from its place in
   a hierarchy.
4. **A datum's type comes from its owner, and consumers add their own.** What a datum
   *is* is decided by the store that owns it. What it is *to someone* is that someone's
   to record.
5. **Each fact has one home.** A fact is written in exactly one place. A copy can drift
   the moment the original is changed by someone who never sees the copy.
6. **A value is never modified.** A change adds a new value to a datum. The datum keeps its
   identity, and every relation to it stays valid.
7. **Facts accumulate; corrections replace.** What happens in the world adds facts. Fixing
   what was recorded replaces values. DNA keeps the two apart.

## Terms

| Term | Meaning |
| --- | --- |
| Datum | The structural unit: something with an identity, a series of values, a type, and relations. |
| Value | What a datum holds at one point. A value is never modified. |
| Latest | A movable reference to a datum's current value. |
| Materialization | A datum as one store holds it: an issue, a task, a row, a section. |
| Store | A system that materializes datums: GitHub, Asana, Linear, a database, a file. |
| Relation | A named link between datums. |
| Event | A datum that several datums take part in, each in a named role. |
| Role | The part a datum plays in a relation or an event. |
| World time | When something holds in the world being described. In fiction, story time. |
| Author time | When something was recorded or corrected. |
| Type | What a datum is, as the owning store defines it. |
| Perceived type | What a datum is to one consumer. |
| Set | A datum related to its members. |
| Scope | The set a claim holds in, such as one story or one source. |
| View | A way of looking at datums: a tree, an ordered list, a state as of a point in time. |
| Derived datum | A datum computed from others, such as a stored view, an index entry or a summary. |
| Instance | A way of using DNA: a schema that a kind of application follows, such as fiction writing. |
| Context | The unit a store controls access by. |

## Identity

A materialized datum is identified by its **store and the native ID it had when it was
first referenced**: GitHub's `node_id`, Asana's `gid`, a Linear issue's UUID, a database's
primary key. This is the 2014 notes' `_id + collection + database`, made concrete.

A native ID survives a rename but not always a move. Transferring a GitHub issue to another
repository gives it a new `node_id`, and the old one stops resolving. Moving a GitLab issue
creates a new issue. **A move adds an alias; the datum keeps its identity.** The new native
ID becomes an alias of the same datum. The store records the move itself, so no relation is
written for it. The move is noticed when an old handle is resolved and returns a native ID
the datum doesn't have yet.

A readable name is a **handle**, not an identity. `cyberuni/dna#12` changes when the issue
is transferred to another repository, and a Linear identifier changes when its issue
moves to another team. The old handle stays as an alias.

**A part with a stable name is a datum.** Statement `R7` of a specification has an identity
(its file and `R7`) and a value (its text), and it is materialized inside the file. The file
is a datum too. A part addressed by position, such as "the third paragraph", has no
identity: inserting a paragraph above it changes what the address points at.

The 2014 notes rejected identity derived from a hierarchy (a namespace, a path, a URL)
because a hierarchy is one viewpoint. That rejection stands. They also considered content
IDs, as in git. Those are not used: a content ID changes with every edit, and a graph whose
references change with every edit cannot hold a cycle (vision F12).

## Values and change

A datum is an identity with a series of immutable values. **Latest** is a reference that
moves from one value to the next, as a git branch moves from one commit to the next. A
correction, or a store saving as someone types, adds a value. The identity stays, so
nothing that refers to the datum breaks.

**A value freezes when something first depends on it.** Something depends on a value when a
derived datum reads it, a relation quotes it, or a propagation starts from it. A person
looking at it does not. Until then a store may write the new value over the old one in
place. No one holds the old value, so the result is the same as adding a value and dropping
the old one, and principle 6 still holds. This is why keystrokes do not need a value each
(vision F14).

Each change is one of two kinds:

- **An event in world time.** Something happened: a task was reassigned, a character lost an
  arm. The event is a datum of its own, placed in world time, and it is kept.
- **A correction in author time.** What was recorded was wrong or is being revised: a typo, a
  character's age the author changed their mind about. It adds a value to the corrected
  datum.

An instance's schema declares, for each field or relation, which kind a change is.

**Retention.** Each instance decides whether superseded values are kept. A superseded value
that nothing depended on may be dropped. A superseded value that something depended on can
only be erased. Erasure is the one exception to principle 6, and it is recorded: it
removes the content, leaves a tombstone that keeps the identity and the record of the
erasure, and makes everything derived from the content stale. See
[the pure-store research](.research/dna-pure-store/conclusion.md), F5.

## Time

DNA has two kinds of time.

- **World time** is when something holds in the world being described. Events are placed in
  world time. Facts in world time accumulate and are not edited.
- **Author time** is when something was recorded or corrected.

Databases call these valid time and transaction time.

The state of a datum can be asked for **as of any point in world time**. "Who is this
character at chapter 10?" and "who owned this task last Tuesday?" are both such questions.
The answer is derived from the datum and the events related to it, up to that point. A
single stored "current state" cannot answer for an earlier point, so it is never the home of
the fact; it is a derived datum (see "Views").

## Relations

- **A relation is recorded on both ends,** each in its own datum's store: a frontmatter
  key, a label, a custom field. The two ends form a doubly linked list.
- **Either end is enough.** Writing the two ends is not atomic, and either can be edited
  from outside. A reader treats a relation as present if either end records it. The
  second end exists to make lookup cheap, not to make the relation consistent.
- **Each end names the relation from its own side.** "written by" and "author of";
  "has" and "a book of"; "closes" and "closed by". Each name is the role that end plays.
- **A relation that carries information is itself a datum.** A changeset relates a user
  to a set of files and carries a description of why. A split carries the reason it was
  made. Such a relation is a datum in some store, and each end refers to it.
- **A relation can cross stores.** A GitHub issue can be split into an Asana task. Each end
  is written in its own store.

### Events

**An event is a datum that several datums take part in, each in a named role.** A birth is
one event: the child, the mother, the father and the place each take part in it. When it
happened is not a participant: it is the event's place in world time. A relation between two
datums is the case of an event with two roles.

Each participant records its end of the event under its role, as for any relation. The event
datum holds what belongs to the event itself, and its place in world time.

A change to a datum in world time is an event too. When two characters go from friends to
enemies, the change is an event related to their relationship, and the relationship as of
any point is derived from those events.

## Types

Each datum has **one type, from its owning store** (`gh.issue`, `asana.task`), and **any
number of perceived types, each from a consumer** (an agent workflow perceives a
`gh.issue` as its mission). This settles the 2014 question of single versus multiple
inheritance. Inheritance belongs to the owner's type. Every other classification is a
perceived type.

- **The type** is whatever the owning store says the datum is. It changes only when the
  owner changes it.
- **A perceived type** is a relation between the datum and a consumer, recorded by that
  consumer. Removing it affects no one else.

Any datum can serve as a type for other datums. "`gh.issue` is a work item" is a relation
between two type datums.

A perceived type can also be held by a relation rather than by a consumer. A role that
holds only along one relation is a perceived type of that relation's end. The same set of
files can specify along one relation and implement along another, so "specifies" is not
an attribute of the files. It belongs to each relation they take part in.

## Instances

An instance is a way of using DNA: a schema that one kind of application follows. A fiction
writer's instance serves every story they write. An instance is not a store, and one
instance can span several stores.

An instance's schema declares:

- its types and its relation and role names;
- for each field or relation, whether a change is an event or a correction;
- whether superseded values are kept.

## Sets and scope

**A set is a datum related to its members.** Membership is a relation, so a set does not hold
its members in its value. A set keeps its identity as members join and leave: a story stays
the same story as datums are added to it. Its membership at one point is one of its values.

- **Sets may contain each other,** and a set may contain itself. The network has cycles, and
  membership is a relation like any other.
- **A set is defined by a list or by a rule.** A list records each membership. A rule is a
  query evaluated when it is read. A rule-defined set may not take its own membership, or
  anything derived from it, as input. Without that limit, a question such as "does this set
  contain itself?" never settles.
- **Membership does not pass through.** A member of a member is not a member.

**A claim holds in a scope.** In one story the sun implodes in the year 3000; in another, in
5000. Each story is a set, and the implosion event belongs to the story's set. A set that
contains the stories holds each story as a member. It does not hold the union of their
facts. Someone looking from outside, with access to both stories, finds both answers, each
with the story it holds in. Two sources that disagree about a real event are two scopes in
the same way.

A datum can belong to many sets. The sun can be one datum shared by every story and by the
real world, while each story's events about it stay in that story.

## Views

A hierarchy, an ordered list, an unordered group and a state as of a point in time are all
**views**. The order of a set's members is a view over its membership relations. This
replaces the 2014 `_asGroup` structure.

A **rendering view** picks how a datum is displayed. It is chosen by type or perceived
type, and named by namespace, such as `note.markdown.github`. A saved view keeps its
settings, so a customised view can become a type's default.

**A view may be stored.** A stored view is a derived datum. "Who this character is now" is
the usual case: rebuilding it from hundreds of events on every read is too slow, so the
latest view is kept ready. A stored view follows the rules in "Dependencies and change".
Each view as of a point is a value that is never modified. Latest moves to the next one.

A **narrative** is a set of datums that tell events in their own order: the paragraphs or
sections of a book, a report, a post-mortem. Each narrative datum is related to the events it
tells. The order in which it tells them is a view, separate from world time.

## Dependencies and change

**A derived datum records what it was derived from:** each datum it read, the part of each
it used, and a version stamp of what it saw. A version stamp is compared only for equality:
a store's ETag, its `updated_at` used as a token, or a hash. When a source's stamp no longer
matches, the derived datum is stale. See
[the DNA-as-a-system research](.research/dna-as-system/conclusion.md), F9.

**Record a dependency at the scale of what it relies on.** A derived datum that cites
statement `R7` goes stale when `R7` changes, not when another statement in the same file
does. A finer reference can wrongly stand when text around the part changes its meaning, such
as a definition elsewhere. So refer to a part only when it stands alone, or when its
dependence on other text is itself recorded as a relation. Otherwise refer to the whole.

**A change reaches what was derived from it, not what refers to it.** A scene that mentions a
character refers to the character. It is not derived from the character's age, so correcting
the age does not make the scene stale. A view of who the character is was derived from the
age, so it goes stale.

**Propagation through cycles.** Every change carries an ID, and every value derived from it
records that ID. Propagation stops when it reaches a datum that already holds the change.
Readers keep the previous consistent values until the new ones are complete, and then latest
moves.

**Conflicts.** When two changes produce different values for one datum, both values exist,
each with the change it came from. The conflict is recorded as a datum relating them. Where
the field has a merge rule that gives the same result in any order, such as a maximum or a
set union, the conflict settles itself. Otherwise someone with authority over the datum
decides.

## Context

A context is the unit of access control. In practice it is whatever the store controls
access by: a repository, a project, a channel. A datum may appear in views across
contexts, but it lives in exactly one. A context is not a scope: a story is a set, and a
datum can belong to many stories.

## Splitting and merging

People write coarse datums first and refine them later. A "travel" note grows into
itineraries, bookings and research, and a story plot splits into scenes.

- **Splitting** creates new datums and relates them back to the original (`split into`
  and `split from`). The original keeps its identity, and nothing moves.
- **Merging** relates the duplicate to the datum that replaces it (`superseded by`), and
  marks the duplicate's state so readers follow the relation.

Split a part out into a datum of its own when it changes independently of the rest, or when
something depends on it independently.

Splitting a repository works the same way: the original still records what was split out,
as git subtree does.

## Implementing DNA in a store

- **Write through, keep no copy.** When a tool writes metadata into a store, that store
  owns the fact from then on. A cache is not a copy if it flows one way, names its source,
  records the version stamp it read, and can be dropped and rebuilt.
- **Read from the source.** A consumer reads a datum from its owning store. A view across
  stores is composed from the sources, and stored only as a derived datum.
- **Where a store lacks a capability, another store holds that fact for it.** GitHub
  comments can be edited and deleted and carry no order, so an ordered, immutable
  conversation about an issue lives in a store that guarantees order. A store that edits in
  place and keeps no history leaves world-time events to another store in the same way.
- **Map the store's own split.** GitHub and Asana already separate an editable document (an
  issue body, a task's fields) from a log of events (timeline events, activity stories).
  The document holds latest values, and the log holds events.
- **How a relation is spelled in each store is a convention of that store.** It is a
  frontmatter key in a GitHub issue body or a custom field in Asana.

## Implementations

DNA is being built as a system: a connection layer that owns identities, relations and
version stamps, and a native store for datums with no other home. See
[the DNA-as-a-system research](.research/dna-as-system/conclusion.md).

- [cynapse](https://github.com/cyberuni/cynapse) is an application on DNA, for
  communication between agents. Its channels are conversations keyed by the datum they are
  about. See its ADR-0010 to ADR-0012.
- [cyber-truss](https://github.com/cyberuni/cyber-truss) (design only) adds dynamics over a
  DNA network. Its artifacts, artifact-sets and connections are datums, and a
  connection's degree is metadata on the connection datum. What it adds is how change
  propagates across the network: criteria, their join, and the controllers that settle each
  set.

## Open questions

- **Semantic uniqueness.** The 2014 notes required each datum to be unique to its author
  and its consumers, as well as to the system. How a duplicate is detected before it is
  merged is still open.
- **A shared vocabulary of relation names.** Is there one set of names shared across
  stores, or does each store's convention name its own?
- **Repairing a relation recorded on one end only.** Readers tolerate it, but nothing
  restores the missing end.
- **Erasure.** May erasure remove content from the record of values, or must the record
  stay untouched and erasure destroy a per-datum key instead? See dna-pure-store Q21.
- **History detail.** When an instance keeps history, is one value a save, a burst closed by
  idle time, or every burst with older ones thinned later? See dna-pure-store O30 and O31.
- **Membership and assertion.** Belonging to a set does not say whether a datum is claimed
  there, as a story's event is, or only referred to, as the sun is.
