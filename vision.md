# DNA: the original vision

The owner's account of how they first thought about DNA, recorded as they told it in
December 2026. This page records intent. It is not the specification: [`spec.md`](spec.md)
is. Analysis of this vision is kept separate, at the end.

## Where it started

DNA started from writing fiction. The owner wanted a way to hold a story's material
while they wrote it.

Each datum is about one fact:

- A character is a datum. Another character is another datum.
- The relationship between two characters is a datum of its own.
- An event that happens to one or more characters is a datum.
- A change in a character is yet another datum.

Everything is a datum, and a story is built by connecting them.

## Why datums are immutable

Because each datum is a simple fact, the owner expected it not to change. A character
changing is not an edit to the character's datum. It is a new datum that records the
change. Immutability follows from datums being facts.

Immutability covers change *inside* the story, the kind that progresses naturally. A
change the author makes from outside the story is different. If the author revises a
character's age, nothing happened in the story. The author disrupted it, and that is an
edit: the fact itself changes.

## What a character datum holds

Not thought through in detail. Probably the name and some background about the
character's persona.

## Events join many datums

An event is a datum that several datums take part in, each in a role. A birth is one
event: the child, the father, the mother, the place and the time each join it in their
own role. This is what the 2014 sketch's "Born / Give Birth" relation with named roles
was reaching for.

## How a relationship changes

When two characters go from friends to enemies, the owner sees two possible shapes and
has not chosen between them:

1. The change is an edit to the relationship datum, or a new datum connected to it. A
   reader of the datums (a person or tool reading them, not a reader of the story)
   collects them and works out the latest state.
2. The relationship datum holds the latest state, and connected datums hold the history
   of what it used to be.

Either shape must answer one requirement: the relationship as it stood at any point in
story time, not only at the end of the story.

## Asking "who is this character?" builds a view

Asking who a character is constructs a view for one point in time. The same question
asked at different points in story time can give different answers.

In the real world the most useful view is the latest one. So it makes sense to construct
or cache the latest view, so that it is ready when someone asks, rather than rebuilding
the character from hundreds of datums each time. That view, the data that answers who
the character is, is not immutable: it changes as new facts arrive.

## Immutability is relative

A view as of a point in story time is immutable only while the datums under it remain
correct. Sometimes the author has to go back in the story and adjust it, because the
plot changed or something no longer makes sense. Then every datum tied to that point has
to change, and the cached view built on them is invalidated.

So the immutability of a datum is relative. It resembles the open–closed principle: a
datum is closed to the changes that were expected, and open to the ones that were not.

## Author edits and their history

An author's edit can keep an editing history if that is wanted. That history belongs to
the author only. From the story's point of view it is not seen anywhere.

Whether author history is kept is decided per instance. DNA itself is the system, and an
application built on it, such as a fiction-writing application, is an instance of DNA.

An instance is not a store. It is closer to a schema: a specific way of using DNA, the
database. A fiction writer uses DNA in a certain way, and that one way of using it serves
to write many stories.

An instance's schema could itself be made of datums, like code as data in Lisp. That is
feasible, but it is not what DNA should focus on. The owner has explored that area in a
separate project, [just-func](https://github.com/justland/just-func), to be discussed
another time.

## Each story is a set, and the real world is their superset

Within the fiction instance, a story is a set of datums. In one story the sun implodes in
the year 3000; in another, in 5000. These are different information in different stories.
Someone asking when the sun implodes, from outside, with access to both stories, can find
both answers. Each story is its own set, and the real world is a superset of them. That is
where the connection to the real world comes in.

Confirmed by the owner (vision Q23): "superset" means the real world contains each story
as a member, so each claim stays inside its story. It does not mean the union of the
stories' facts (see F16).

## Editable documents: GitHub issues and Asana tasks

GitHub issues and Asana tasks are editable documents, and keeping history for every
keystroke is not wanted. So editing an existing datum seems inevitable. One alternative
is to reduce a task's identity to itself alone and make everything else connections or
related datums. That still does not solve editing: no one will create a new version or a
new datum on every keystroke.

Decided by the owner, from F14 below:

- A value becomes immutable when something first depends on it: a derivation reads it, a
  relation quotes it, or a propagation starts from it. Until then it can be overwritten
  (Q20).
- An instance's schema declares, for each field or relation, whether a change is a
  world-time event, kept as history, or an author-time correction, with history optional
  (Q21).

## How much of a document does a reference cover?

When the thing referred to is a markdown document and part of it changes, has the whole
document changed? Or should the reference reach inside the document, to the section,
paragraph or list item that changed? This is the problem the owner is working on in
cyber-sdd and cyber-agentkit.

## Can a datum be a set?

This leads to set theory: can a datum be a set that contains other datums?

## A datum keeps its identity through corrections

Decided by the owner: a datum is an identity with a series of immutable values. A
correction adds a value; the identity, and every relation to it, stays (Q16, see F10 to
F12 below).

## Corrections propagate

The owner favours the rule in F10: a datum is never modified, and a replaced datum is
kept or discarded. Replacing a datum does break the relations that point at the old one,
but that breakage is how the system finds where a change has to propagate.

That is one way to propagate. Another is to edit the datum in place, find the datums
that point to it, and propagate from there.

## Immutability may help resolve conflicts in cycles

A first thought, not a settled view. The graph of datums is not acyclic: relations can
form cycles. If a change is made in place and propagates through a cycle, two changes
might conflict, and it might be impossible to tell which one is right, perhaps an
NP-hard problem. If datums are immutable, a change replaces and reconstructs them. When
the new datums are bound together, it is visible which one came in and where it came
from, which may make a conflict easier to resolve.

## The latest view is a movable reference

Decided by the owner: each view as of a point in time is an immutable datum, and
"latest" is a reference that moves from one such view to the next, as a git branch moves
between commits (option O3 in F8 below).

## Time and narrative

Events are placed in story time. The narrative, the order in which the story is told,
is a separate set of datums that walks through the story from the narrative's point of
view. A narrative datum is the writing itself: a paragraph or a section of the book.

## From fiction to anything

DNA reached beyond fiction by generalizing. The owner asked what a datum is and
abstracted it until a datum could store any information that can be retrieved, so that
DNA could remember anything about the world. Project work in GitHub or Asana is one
application of that generalization, not where the idea came from.

"The world" means the real world: programming, trading, social life, everything around
us. It does not mean holding several story worlds. DNA is meant as a general way to
store information, like a database, or as a concept that applies to anything, not only
to writing stories.

## How the owner reads the spec now

[`spec.md`](spec.md) may be too abstract. The idea is many years old, and at times the
owner cannot connect what the spec says to what they meant. Some of its conclusions may
not have been right when they were drawn. Others may no longer hold, because technology,
deeper research and AI have moved on since.

## Analysis

This section is Claude's reading of the vision above, December 2026. It is not the
owner's view. The prior art named here comes from general knowledge and has not yet been
checked against sources, except where it links to [the prior-art
research](.research/dna-prior-art/conclusion.md).

Labels on this page are its own. Cite them as "vision F12" or "vision Q16". The
project-wide O and Q numbering used in `.research/` (O28 to O33, Q20 to Q23 in
dna-pure-store) is a separate sequence, and some numbers coincide.

**Verdict: the vision makes sense.** Its core is coherent and well precedented. Where
it is unsettled, the open points can be named and decided. Most of the distance from
`spec.md` comes from the spec keeping the federation layer and dropping events and time.

### F1. The core is sound and has precedent

The model has three parts: things, events that several things take part in through
roles, and relations that are datums themselves. Linguistics treats events this way
(neo-Davidsonian event semantics: an event is an entity, and each participant fills a
thematic role). Data modeling does too: Object-Role Modeling, and Topic Maps
associations with member roles (see the prior-art research, D3 and D7). The birth
example fits all three. Nothing in the core contradicts itself.

### F2. Immutability holds once the two kinds of time are separated

The vision has two clocks:

- **World time** (story time in fiction). Things happen. Facts accumulate and are never
  edited.
- **Author time.** Someone revises what is recorded as true. Facts are edited.

Databases call these valid time and transaction time, and a store that tracks both is
bitemporal. With the clocks separated, the conflict between purity and continuous
editing is smaller than it looked. In world time, the model is pure. In author time, an
edit can still be immutable underneath, if it is written as a new assertion that
replaces the old one rather than an overwrite. Datomic and XTDB work this way. Whether
the author-time history is kept is a separate, optional choice, as the owner said. So
immutability does not have to be given up. It has to be stated per clock.

### F3. "As of any point in time" settles the relationship question

The owner needs a relationship as it stood at any point in story time. That rules out
option 2 as the source of truth: a single "latest state" on the relationship datum can
answer only for the end. The state at a point in time has to be derived from the
relationship and its change datums, each placed in world time, which is option 1. A
stored "latest state" can still exist, as a cached view, not as the fact. This fits
the spec's rule that views are composed when read (event sourcing has the same shape).

### F4. "One fact per datum" needs a granularity rule, and the vision already has one

A character datum holding a name and background is several facts, not one. Strictly
one fact per datum breaks every trait into its own datum. That is pure, but costly to
write. The 2014 notes already answer this: people write coarse datums first and split
them later. So "one fact per datum" is better read as the direction refinement moves
in, not a rule at write time. The open question is when a coarse datum must be split:
probably when part of it changes in world time independently of the rest.

### F5. Generalizing to the real world changes who decides what is true

In fiction, the author is the only authority, and an author-time edit is unambiguous.
In the real world, facts come from many sources. They can disagree, arrive late, or be
corrected by someone other than whoever wrote them. Three things follow that fiction
never needed:

- **Provenance.** Who asserted a fact.
- **Corrections versus new events.** "The price was wrong" is an author-time correction.
  "The price changed" is a world-time event. The same edit button produces both.
- **Duplicates.** The spec's open question on semantic uniqueness becomes pressing,
  because real-world things are recorded independently by many people.

### F6. The spec kept the federation and dropped events and time

`spec.md` covers identity, two-ended relations, stores and materialization in depth.
It barely covers what the vision centres on: events with roles, world time, author time
and immutability. This explains much of why the spec feels abstract and hard to connect
to the original idea. There is also a real conflict. The stores the spec builds on
(GitHub, Asana) edit in place and keep no world time. A fact materialized there loses
its history unless another store holds it, which the spec's capability-gap rule allows
but never spells out for time.

### F7. Narrative datums generalize to documents about the world

A paragraph or section that tells events, placed in its own order, is the story
told (syuzhet) as against the story itself (fabula), a distinction from Russian
formalist narratology. Outside fiction the same shape is a report, a changelog or a
post-mortem: a document that refers to events and has its own order. Nothing new is
needed for it. It is a datum related to the events it tells, and its order is a view.

### F8. The latest view is mutable, and that fits, if it is stated carefully

The owner's point holds: the answer to "who is this character now?" changes, so whatever
holds it is mutable. This is the usual split in event sourcing: immutable events
underneath, and a projection (a read model) kept up to date on top of them. Kafka calls
it the stream–table duality.

It has a more exact form. What mutates is which answer counts as "latest", not any one
answer. "The character as of chapter 10" never changes once chapter 10's facts are
settled. Only the pointer called "latest" moves forward. Git works the same way: commits
are immutable and a branch is a movable name for one of them. The 2014 source-control note
already says this: "branch is a tag pointing to a particular time".

That leaves a choice the vision has not made, because "everything is a datum" and
"datums are immutable" cannot both hold for a mutable view:

- **O1.** The latest view is a datum that is mutable. One kind of datum is then exempt from
  immutability.
- **O2.** The latest view is a cache, not a datum. It can be thrown away and rebuilt, and
  "everything is a datum" then excludes caches.
- **O3.** Each view as of a point in time is an immutable datum, and "latest" is a movable
  reference to one of them, like a branch. Both principles hold, and only the reference
  changes.

The owner chose O3.

Whichever holds, `spec.md` needs a change. It says a view "is composed when it is read
and never stored", which rules out the cache the owner wants. A stored view would need
three things to stay honest under the one-home rule: it is marked as derived, it records
how far through the facts it has read, and it can be rebuilt from them. The real-world
stores are themselves cases of this: a GitHub issue body or an Asana task is a latest
view with no facts kept underneath it.

### F9. Immutability is relative to world time alone, and absolute with both clocks

The owner is right that a view "as of chapter 10" stops being correct when the author
revises chapter 3. Whether that makes immutability relative depends on how a view is
named:

- **Named by world time only** ("chapter 10"), the view has to be invalidated and
  rebuilt. Immutability is relative, as the owner says.
- **Named by both clocks** ("chapter 10, as the author had it at revision 41"), the old
  view never becomes wrong. It stays a true record of what the author believed at
  revision 41. The correction makes a new view at revision 42, and "latest" moves along
  both axes. Immutability is then absolute. This is what bitemporal stores offer.

Which one applies follows from the owner's answer on author history (it is optional).
Where author history is kept, immutability can be absolute. Where it is not, edits are
destructive, and immutability is relative to the edits not yet made.

Either way, invalidation needs **dependency tracking**: each view, and each datum
derived from others, has to record what it was derived from, so that a correction can
find everything it affects. Build systems and incremental computation solve the same
problem. It is also what cyber-truss is for in `spec.md`: "how change propagates across
the network".

The open–closed analogy fits well. Change in world time is additive: new datums are
added and nothing is modified, so the network is closed to modification and open to
extension. An author's correction is the modification that the principle tries to avoid.
One difference: in software, a modification is a sign the design missed something. In
authoring, corrections are a normal part of the work, so the model has to support them
fully rather than treat them as an exception.

### F10. With history off, immutable has to mean "never modified", not "kept forever"

The owner chose O3, where every view as of a point in time is an immutable datum, and
made author history a per-instance setting. These fit together only if immutable means
never modified, not kept forever:

- **An instance that keeps author history.** A correction adds new views. Old views stay,
  as records of earlier revisions.
- **An instance that does not.** A correction cannot edit the old views, because they are
  immutable. It discards them, and new views are built. No datum is ever changed in
  place, but some are removed.

So the system-level rule is: a datum is never modified; an instance decides whether a
superseded datum is kept or discarded. That rule holds in both kinds of instance, and the
choice that differs between them is about retention, not mutation.

This raises a problem for identity. If correcting a character's age replaces the
character datum with a new one, everything related to the old one points at something
discarded. The way out is to apply O3 to every datum, not only to views: a datum is an
**identity** with a series of immutable **values**, and "latest" is a reference that
moves along that series. A correction, or Asana saving as you type, adds a value; the
identity, and every relation to it, stays. Clojure's model of identity, state and value
(Rich Hickey, "Are We There Yet?", 2009) and Datomic's entities and datoms are built on
this split. It would also settle the tension between purity and continuous editing:
values are pure, and the identity is what changes.

### F11. The two ways to propagate differ in what they reach, not in how they detect

The owner names two ways to propagate a correction: replace the datum and follow the
broken relations, or edit it in place and follow the relations that point to it. With
DNA's two-ended relations, detection is the same in both: the corrected datum's own ends
list everything that points at it. The difference is what has to change afterwards.

- **Replace.** Every datum that *refers* to the old one must be rewritten, because its
  reference is now wrong. Those datums are immutable too, so each is replaced in turn,
  and the change ripples up to everything that refers to them. This is how
  content-addressed systems behave: in git, changing one file changes every tree above
  it, up to the commit. Correcting a character's age would touch every scene, event and
  relation that mentions the character, even where nothing about them is wrong.
- **Keep the identity.** References stay valid. Only datums *derived* from the corrected
  value, such as a "who is this character" view, need to change.

So replace propagates along references, and keeping the identity propagates along
derivations. Referring to something is not the same as depending on it, and the
difference is most of the cost.

Replace has a real benefit: nothing that touches the corrected datum can stay stale
without being looked at. That suits an author who wants to review every scene a
correction touches. But it can also be had by keeping the identity and *flagging*
referrers for review, without rewriting them.

Two constraints from outside point the same way:

- Real stores keep identity through edits. A GitHub issue cannot be discarded and
  recreated on every correction without losing its number and comments, and `spec.md`
  identifies a datum by the store's native ID, which survives edits.
- Replacing as identity is close to the content IDs the 2014 notes considered, which the
  spec later dropped.

This analysis leans towards keeping the identity (Q16) as the system's model, with
replace available to an instance that wants forced review. The owner chose to keep the
identity.

### F12. Immutability makes conflicts visible and traceable, but does not decide them

The owner's intuition is partly right. Separating its claims:

**Hardness does not come from editing in place.** When a change propagates through a
cycle, what can be hard is finding values that satisfy every relation at once. That is
constraint satisfaction, which is NP-hard in general, and it is equally hard whether the
values are edited or replaced. Choosing *which* of two conflicting changes is right is
not a computation at all. It depends on intent: did the author mean the new age, or the
old "Bob is older than her"? No algorithm in either model can know that. Immutability
cannot decide a conflict. What it can do is supply what the decision needs.

**What immutability does buy, in a cycle:**

1. **No lost updates.** In place, the second change overwrites the first, and the conflict
   is never seen. With immutable values, both versions exist, each recording the change
   it came from. The conflict becomes a fact that can be seen and, in DNA's terms, a
   datum relating the two candidates.
2. **Provenance.** Each value records the change that produced it and the values it was
   derived from. That is the "trace it back to where it came from" the owner describes.
   It needs provenance to be recorded. Immutability makes recording it natural, but does
   not supply it alone.
3. **A stop condition.** In place, a change can circle a cycle forever: A updates B,
   which updates A. If every derived value carries the ID of the change that caused it,
   propagation stops when it reaches a datum that already holds that change. Spreadsheets
   face the same problem with circular references. Tagging values with change IDs works in
   either model, but it is the natural form of the immutable one.
4. **Consistent reads during propagation.** In place, a reader can see a half-propagated
   network, with some datums updated and others not ("glitches", in reactive
   programming). With immutable values, readers keep the old consistent snapshot until the
   new one is complete, and then "latest" moves to it in one step. This is O3 at the scale
   of the network, and it may be the largest practical benefit.

**A caution: replacing along references cannot represent a cycle.** If a datum's value
refers to another datum's *value*, a cycle cannot be built: A's new value needs B's new
value first, and B's needs A's. Content-addressed structures such as git's are acyclic for
exactly this reason. A cycle is possible only if values refer to *identities*. So the
benefits above depend on immutable values combined with stable identities, which is
another reason for Q16.

**Where conflicts can be resolved automatically.** If the way two values combine is
commutative, associative and idempotent (a join on a semilattice), concurrent changes
merge to the same result whatever order they arrive in, cycles included. CRDTs are
built on this (Shapiro et al., 2011). Not every relation has such a join, and an author's
intent usually does not. Where one exists, conflicts settle themselves. Where none exists,
the conflict datum waits for someone with authority to decide. This matches what
`spec.md` says cyber-truss adds: "criteria, their join, and the controllers that settle
each set".

### F13. A story is a scope for claims, and the same shape serves real-world sources

The superset has to keep each story's scope. If it simply joined the stories' facts, it
would assert that the sun implodes in both 3000 and 5000. What it holds instead is "story
A says 3000" and "story B says 5000". The outside view finds both answers, each with the
set it holds in. Topic Maps calls this a statement's *scope*, and RDF puts statements in
*named graphs* that can be queried separately or together (see the prior-art research,
D3 and D10).

This is the same structure as F5's real-world problem. Real-world sources disagree too:
two reports give two dates for one event. A story is then a source whose claims hold
inside it but are not asserted about the real world. So fiction and conflicting
real-world sources need one mechanism, not two: claims scoped to a set, with the set
recorded.

Two consequences:

- **A story is a set, not a context.** `spec.md` says a datum lives in exactly one
  context, its unit of access control. The sun can belong to many stories, so stories
  have to be sets, which the spec already provides: "a group is a datum related to its
  members".
- **Shared things and scoped events.** The sun can be one datum shared by every story
  and by the real world. What differs is the implosion event, which belongs to a story
  set. Each story set also carries its own story time, which does not map onto real time.
  What `spec.md` does not yet say is what a set means for truth: membership alone does not
  say whether a datum is asserted, as an event in a story is, or only referred to, as the
  sun is.

### F14. A value becomes immutable when something depends on it, not when it is typed

The keystroke problem dissolves once one question is asked: who could tell the difference?
While a value is held only by the person editing it, replacing it with a new value and
editing it in place cannot be told apart, because no one else holds the old one. A value
needs to be immutable only from the moment something depends on it: a derivation reads
it, a relation quotes it, or a propagation starts from it.

Functional languages rely on the same fact. Clean's uniqueness types, and the "functional
but in-place" reuse in Koka's Perceus (Reinking et al., 2021), keep pure semantics but
update a value in place when it has exactly one reference. Git has the social form: amend
freely before pushing, never after.

So the model for an editable document is:

- **Semantically, every edit is a new value.** The purity of F2 and F10 holds.
- **Physically, an unshared value is overwritten.** Keystrokes collapse into one value,
  because each intermediate value is discarded before anyone could depend on it. That is
  F10's rule (never modified, may be discarded), applied at the smallest scale.
- **A value freezes when it is first depended on.** The next edit then starts a new value.
  A human glancing at the page does not freeze it; a derivation or a reference does.

Reducing a task to a bare identity with related datums is still useful, but it answers a
different question. It decides *what* gets a new value: changing the assignee does not
make a new value of the description (F4: split a datum where its parts change
independently). Freezing on dependence decides *when*. A model needs both.

**The stores already have this shape.** GitHub keeps an issue body as an editable latest
value, with an edit history recorded per save, not per keystroke (`userContentEdits` in its
GraphQL API). Labels, assignments and closing are recorded separately, as timeline events
that are never edited. Asana keeps task fields editable and records many changes to them as
system stories in the task's activity. Both separate an editable document from an
immutable log of events. In DNA's terms, the events are world-time facts (a reassignment
happened), and edits to the text are author-time corrections (a typo was fixed). An
instance's schema could declare which relations are which.

**What DNA has to record, given that it does not control these stores.** DNA cannot freeze a
GitHub issue body. When it derives something from one, it can record which value it read,
as a version token such as `updatedAt`, an edit ID or a content hash. If the store later
changes, the derivation is visibly stale, and the propagation of F11 and F12 starts from
there. DNA need not copy the content to do this, so one home per fact still holds. Keeping
the content as well is the retention choice of F10.

### F15. A dependency is recorded at the scale of what it relies on

A markdown file is the store's unit, the thing that gets saved and versioned. It need not
be the unit of dependence. The rule that follows from F14: **record a dependency at the
scale of what the dependent actually relies on.** A change propagates to a dependent only
if it changes the part that dependent cites.

cyber-sdd already does this. Its verdict rows record their inputs as `<path>@<hash>`, and
an input written `spec.md#R7` hashes only the text of statement R7 and the lines indented
under it, so "a change to another statement of the same spec leaves it standing"
(`cyber-sdd/packages/cyber-sdd/src/verdicts/hash.spec.md`, E8 and E9). That is F14's
version token, taken below the level of the file.

In DNA's terms, a part with a stable name is a datum. R7 has an identity (the file and
`R7`) and a value (its text), and it is materialized inside the markdown file. The file is
a datum too, and its value is composed from its parts, in order. A dependent on the whole
file goes stale when any part changes. A dependent on R7 goes stale only when R7 does.

**How a part is addressed decides whether the reference survives edits:**

| Address | Survives edits elsewhere | Survives an edit to the part | Example |
| --- | --- | --- | --- |
| A stable name in the text | Yes | Yes: the name stays and the value changes | `R7`, a heading anchor |
| Position | No: inserting a paragraph shifts every position after it | No | "the third paragraph", a line range |
| Content | Yes | Partly: an exact hash breaks; a quote with its surrounding text can be found again approximately | A content hash; W3C Web Annotation's text-quote selector |

Stable names are Q16's identity applied inside a document. Positions are the hierarchy
that principle 3 of the spec rejects as identity. Content addresses suit detecting a
change, not following a part through it.

**The risk of fine-grained references is a false "nothing changed".** A part's meaning can
depend on text around it: a definition in a glossary, the heading above it, a sentence
elsewhere that says "except as below". Hashing R7 alone misses a change to any of these,
and R7's dependents wrongly stand. The two errors are not equal. A coarse reference makes
dependents stale when nothing they rely on changed, which costs a recheck. A fine reference
can leave a dependent standing when its meaning changed, which goes unnoticed. So:

- **Go fine only where the part stands alone**, or where its dependence on other text is
  itself recorded as a relation. That is the spec's principle 2: relations are recorded,
  never inferred from where something happens to sit. A statement that uses a glossary term
  relates to that term explicitly.
- **Stay coarse otherwise.** The whole file is the safe default.

The author decides where the boundaries are, by naming the parts. This is F4's split
rule again: a part deserves its own identity when it changes independently, and also when
something depends on it independently.

### F16. A datum can be a set, but a DNA set is not a set-theory set

Yes: `spec.md` already says "a group is a datum related to its members". Earlier research
covers the kinds of set in use (by list, by rule, frozen by a hash), that membership is not
transitive, and how a relation on a set can reach its members (inherit, any, all); see
[the cynapse-on-DNA research](.research/cynapse-on-dna/conclusion.md), F11 to F14. What
follows is what set theory itself says about the vision.

**Identity versus extensionality.** In set theory a set *is* its members: two sets with the
same members are the same set (the axiom of extensionality), and adding a member makes a
different set. A DNA set has an identity of its own. Story A stays story A as datums are
added to it. Q16 reconciles the two: the set datum is an identity, and each of its values,
its membership at one point, is an extensional set. Membership itself is a relation, per
principle 1, not content held in the set datum.

**Sets may contain each other.** The graph has cycles (F12), so set A can contain B while B
contains A, and a set can contain itself. Standard set theory forbids this (the axiom of
foundation). Non-well-founded set theory allows it: Aczel's anti-foundation axiom (1988)
models sets as graphs, which is what DNA's membership relations already form. DNA's sets
are closer to these "hypersets" than to textbook sets.

**Paradox needs sets defined by rule.** Russell's paradox comes from defining a set by any
predicate: "the set of all sets that do not contain themselves". A set defined by a list of
recorded memberships cannot do this. A set defined by a rule, a query evaluated when read,
can: asking whether that set contains itself never settles. The usual guard is
stratification, from Datalog: a rule-defined set may not take its own membership, or
anything derived from it, as input. That is F12's stop condition, applied to membership.

**"Superset" has two readings, and F13 needs the second.** If the real world were the
*union* of the stories (story ⊆ world), it would hold "the sun implodes in 3000" and "in
5000" as flat facts, which contradict. If the real world *contains* each story as a member
(story ∈ world), each claim stays inside its own story, and the outside view sees both with
their scope. So the real world is a set of sets, not a superset in the union sense.

**Not every collection is a set.** A markdown file's parts (F15) have an order. That is a
sequence, not a set. `spec.md` treats order as a view over a group's
relations. The 2014 `_asGroup` had three kinds, ordered, tree and unordered, so the
distinction was there from the start.

### F17. How this record lines up with the research of 16 December

Two research topics landed alongside this session:
[dna-pure-store](.research/dna-pure-store/conclusion.md) and
[dna-as-system](.research/dna-as-system/conclusion.md). Where they meet this page:

**They agree, with sources:**

- Identity with a series of immutable values (F10, Q16) is dna-pure-store F1: a field
  edit is a new fact about one attribute, not a new copy of the datum, as in Datomic.
- The merge algebra, not immutability, decides what converges (F12) is dna-pure-store
  F3, which adds the CALM theorem: removal, negation, "all" and counts need coordination.
- The version token (F14) and the reference to a part (F15) are dna-as-system F9. Each
  derived thing records "the datums it was built from, the part of each it used, and the
  version stamp it saw".
- dna-pure-store F6 sharpens F14. Incremental views need changes stated as values and
  derivations that are pure. They do not need immutable storage, and Salsa runs on mutable
  inputs.

**This page adds one thing.** Freezing a value when something first depends on it (Q20 here)
is not among dna-pure-store's options. Its O30 (coalesce before writing) and O31 (write
every burst, thin later) decide how much author-time history is kept. Freezing on dependence
decides when a value must stop being overwritten for correctness. The two combine: a value
freezes at its first dependent whatever the history setting, and between dependents an
instance that keeps history follows O30 or O31.

**The research corrects F10.** F10 says a superseded value "may be discarded". That is free
only for a value nothing depended on. Discarding a value something did depend on is erasure,
and dna-pure-store F5 finds that erasure is never pure in any store studied: it leaves a
tombstone, and everything derived from the value goes stale and must be recomputed or erased
too. So the rule is: a value is never modified; a superseded value nobody depends on can be
dropped freely; one that something depended on can only be erased, as a recorded operation
outside the pure model.

**Not covered here.** This page never addressed erasure of content that must go, such as a
pasted secret. dna-pure-store F5 and its questions cover it.
