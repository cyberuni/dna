# Plan: revise DNA where it does not hold, then build cynapse on it

Proposal, December 2026. Nothing here is adopted. The findings (F1 to F15) are in
[`conclusion.md`](conclusion.md) and the evidence (C01 to C39) in
[`evidence.md`](evidence.md).

The plan has three parts: changes to the spec (P1 to P16), the shape cynapse takes on the
revised spec, and the steps (S1 to S11). Each proposal that is costly to undo says what
would show it wrong.

## Where the plan stands (2026-12-22)

The plan was written against an older model, in which DNA was only a specification, a relation was recorded on two ends,
and cynapse held whatever no store could. Since then DNA became a system with its own two stores, and
[`spec.md`](../../spec.md) was rewritten around one kind of datum. The [framing
ADR](../../docs/adr/0001-what-dna-owns.md) (proposed) says what DNA owns. Decisions are cited from the
[decision log](../../packages/dna/docs/decisions.md) as "D21".

Each proposal below now opens with a **Now** note. The text under it is the original, kept for its evidence. Where the two
differ, the note is current. "Settled" means the specification answers it, "changed" means the
specification answers it differently, and "open" means nobody has decided.

| Proposal | Now | In short |
| --- | --- | --- |
| P1 | changed | A connection is a datum. In another store, either end is enough. |
| P2 | changed | DNA's identity is the reference. Handles are attached as aliases. |
| P3 | open | One ID form for each store is still needed, now in DNA. |
| P4 | settled | Rule 6: each fact has one home. |
| P5 | open | A datum in DNA needs no end to write on. Who may read it is not decided. |
| P6 | changed | Two roles on one datum replace a pair of inverse names. |
| P7 | settled | Any reader attaches a type. |
| P8 | open | The specification says one context, which an Asana task breaks. |
| P9 | changed | DNA mints the identity. Finding it again from a file is open. |
| P10 | open | Merging is settled. Noticing a duplicate is not. |
| P11 | settled | A member of a member is not a member. |
| P12 | changed | By list and by rule are settled. A hash is never an identity. |
| P13 | open | No algebra for connections is specified. |
| P14 | changed | Disagreements are shown. A correction settles one. |
| P15 | changed | A withdrawal is a datum in DNA, and needs no protection from erasure. |
| P16 | changed | Type, scope and context are three separate things. |

What moves from cynapse to DNA: holding relations and their removals (P1, P15), aliases (P2), perceived types (P7), and
composing an answer from several stores (Part 2). cynapse keeps threads, message types, and who should read what.

## Part 1: proposed changes to the spec

Unchanged: a datum holds only information about itself, relations are first-class,
hierarchy is a view, one type from the owner, and the rules for splitting and merging.

### P1 Name a home for each relation, and stop requiring the second end

**Now:** changed. A connection DNA holds is a datum with its own identity, in the native store or the meta-store, so it
has one home and no second end. That replaces kind 3 below: the neutral store is DNA, not a cynapse channel. For a
connection kept in another store, the specification keeps "either end is enough", so the home does not decide and a
missing end is not a fault. "Confirmed", "claimed" and "disputed" are not in the specification.
One gap is left. When a removal reaches only one end, the other end still makes the connection present, and each new
observation of that end says so again. A withdrawal names earlier datums only, so it does not cover the next
observation. Recommendation: treat a new observation of an unchanged end as the same claim, so that one withdrawal
holds until the end itself changes.

Changes "a relation is recorded on both ends" and "either end is enough". Costly to undo.

A relation has a **home**: the one place where it is asserted. The home is one of:

1. **A link the store keeps.** GitHub sub-issues and dependencies, Linear relations, Asana
   dependencies. One write, and the store shows the link on both datums.
2. **An end on one datum,** written in that datum's store.
3. **A relation datum** in a store that can hold it. For cynapse this is a relation
   recorded on a channel.

The other end is a **backlink**. It is a derived copy (P4), and it is welcome wherever it
can be written. A backlink the store makes itself, such as GitHub's cross-reference, is a
backlink too.

Write a backlink when the relation changes the other datum as its readers see it: the datum
was split, superseded, moved or blocked. cynapse ADR-0011 already uses this test for
write-back. Do not write one across a privacy boundary (P5).

A reader with no backlink finds the relation by a search in the home's store, or from the
entry a consumer left in cynapse when it wrote the relation (`cynapse.published`).

A reader gives each relation one of three states:

| State | Meaning |
| --- | --- |
| confirmed | The reader has read it at its home. |
| claimed | The reader has seen a backlink and has not read the home. |
| disputed | The reader has seen a backlink, has read the home datum, and it does not state the relation. |

A disputed relation is never settled automatically. The home may have been removed on
purpose, or lost when someone saved over it (F3). The store's edit history often shows
which. An agent or a person decides whether to restore the home or remove the backlink.

To remove a relation, remove it at its home, then remove the backlink.

Each relation type keeps its two names, one for each side, so a composed view reads
correctly from either datum.

**What stays from the original rule.** Both ends are still written where they can be, and
the second end still makes lookup cheap.

**What changes.** The two ends are no longer equal. The home decides. A missing backlink
is not a fault. A disagreement between the ends has a name and waits for a decision.

**What the original rule does better.** A datum carries all of its own relations, so one
fetch returns them. A lost end leaves the relation present. P1 gives up the first wherever
no backlink can be written, and turns the second into "disputed".

**Limits the spec must state.**

- A home written as text and then lost cannot always be told from one that was removed.
- Without a backlink, an incoming relation from another store costs a search there, and
  the search finds only the spelling it expects (F4).
- A relation held in cynapse is visible on one machine until the hub exists.

**Why:** F2, F3, F4, F5.

**Wrong if:** step S3's count shows that for most relations both ends can be written and
stay in step without help. Then a named home buys little, and the original rule plus a
report of one-ended relations is simpler. Also wrong if consumers regularly need incoming
relations from a store they cannot search, on datums that may carry no backlink. Then
those relations belong in a neutral store (kind 3).

### P2 A reference holds an ID and a handle

**Now:** changed. A reference inside DNA is the datum's identity: the store and the native ID it had when first
referenced. A handle is an alias, attached as a datum, and so is a new native ID after a move. The table of stores and the
four outcomes still describe what a connection to each store must detect. A reused handle is an alias that
stopped holding, so an alias needs a time like any other fact.

Costly to undo, because cynapse channels and written ends will carry the form.

A reference to a datum is `{ store, nativeId, handle }`. The ID answers "is this the same
datum". The handle is the way back when the ID stops resolving.

Stores show a move differently, so each binding says how (its `Moved` section):

- GitHub: the ID stops resolving, and the old handle resolves to a datum with a new ID.
- GitLab: the old ID still resolves, to a closed issue that points at the new one.
- Linear: the ID stays, and the readable identifier changes.

Resolving a reference has four outcomes:

| Outcome | What the reader does |
| --- | --- |
| same | Nothing. |
| moved | Record the new ID as an alias. Rewrite the reference where its own home can be written. |
| unreachable | Leave the reference alone. The reader cannot see the datum, or cannot tell a move from a deletion. |
| reused | Treat the reference as broken. The handle resolves to an unrelated ID with no sign of a move. |

A reference may leave the handle out where its readers must not learn the datum's name.
That reference cannot recover from a move.

**Why:** F1.

**Wrong if:** a store stops resolving old handles after a move. Then only an ID written
into the datum's own text survives a move, and DNA has to mint its own.

### P3 Each store has one ID form, and cynapse refuses any other when it creates a channel

**Now:** open. The specification takes the native ID as given and doesn't mention that GitHub has two forms. If two
applications first refer to one repository by different forms, DNA mints two datums. Recommendation: keep this proposal, and
move the check from cynapse to DNA's connection to GitHub.

Costly to undo. For GitHub the form is the new global ID, requested with
`X-Github-Next-Global-ID: 1`.

- A binding's `Resolve` command is the only source of an ID, and it requests that form.
- Each store declares the pattern its IDs match. cynapse checks the pattern before it
  creates a channel, and fails with a message that names the binding.
- A lookup still accepts any ID already recorded as a key or an alias.

cynapse ADR-0013 has cynapse build the key so that two runtimes cannot spell it
differently. An ID form chosen by each runtime would bring that divergence back. The check
turns it into an error.

The two GitHub forms can be converted offline. The encoding is undocumented, so no key
should be derived from it.

**Why:** F1.

**Wrong if:** GitHub stops honoring the header. Then the form is whatever the API returns
by default, and the aliases run the other way.

### P4 A copy is never a home

**Now:** settled by rule 6 of the specification: each fact has one home, and a copy names its source and can be rebuilt.
One wording to watch: an observation of a value GitHub has since overwritten cannot be rebuilt. It is not a copy. It is a
fact about what DNA saw, and DNA is its home.

Replaces "keep no copy" and "never stored".

Each fact has one home. Any other place that states the fact is a **derived copy**. A
derived copy names its home, can be rebuilt from it, and is never edited as the truth.
Backlinks, a handle kept beside an ID, a child list in an epic's body, a lock file and a
cache are all derived copies.

**Why:** F6.

**Wrong if:** people edit a derived copy and expect the edit to count. Then each copy needs
a visible mark, or the copy has to go.

### P5 A relation's home goes where it may be written and read

**Now:** open. A connection held in DNA needs no permission to write on either datum, so points 1, 3 and 4 matter only for
an end written in another store. Point 2 still matters, and it moves: who may read a DNA datum that
connects a private datum to a public one? The specification does not say. Recommendation: only a reader who may
read everything it connects (framing ADR, Q3).

1. The asserter must be able to write there.
2. When one datum is private and the other public, the home is on the private side.
   Nothing about the private datum is written on the public one.
3. Otherwise, prefer the datum that came later or depends on the other: the pull request,
   the child, the blocked item, the duplicate, the datum that was split off.
4. When no datum may hold it, cynapse holds it (kind 3), with the limit P1 states.

Write a text end when the datum is created, or as an element the store adds one at a time:
a comment, an attachment. Editing an existing body replaces the whole text and can lose
another writer's edit, and reading it back afterwards does not catch a later overwrite (F3).

**Why:** F3.

### P6 A small core vocabulary with declared inverses

**Now:** changed. A connection names a role for each datum, such as `child` and `mother`, so it reads from every side and needs
no inverse name. Roles are datums, so a store's own name for a role is connected to DNA's. The
starting vocabulary covers DNA's own needs and has none of the work relations below. How far applications share names
beyond it is an open question in the specification. Recommendation: agree on roles for blocking, closing, splitting and
part-of when the first connection to GitHub is built, and not before.

- A core of paired names: `part-of` / `has-part`, `blocked-by` / `blocks`, `closes` /
  `closed-by`, `split-from` / `split-into`, `superseded-by` / `supersedes`, `mentions` /
  `mentioned-by`, and `relates-to`.
- Each store binding maps the core names onto the store's own link types.
- A consumer adds names under its own prefix, as cynapse types already do (`sdd.works-on`).
- A writer reads a link back after writing it, to catch a reversed direction.

This answers the spec's open question on a shared vocabulary. The names are cheap to
revisit. **Why:** F8, and the vocabulary patterns in
[dna-prior-art](../dna-prior-art/conclusion.md).

### P7 A perceived type is stored by the consumer

**Now:** settled. A type is attached by any reader, and removing one reader's type affects no one else. It is kept in DNA, not
on a cynapse channel.

A perceived type's home is in a store the consumer writes. Nothing is written on the datum.
In cynapse the home is the datum's channel: one record for each consumer.

### P8 A context is whatever the store controls access by

**Now:** open, and it contradicts the specification, which says "a datum lives in one context". An Asana task can be in
several projects. The specification stands until its owner changes it. Recommendation: change the sentence to
"at least one", and decide P14's access rule with it.

Drop "a datum lives in exactly one". An Asana task can sit in several projects (F9).

### P9 A store with no native ID gets one

**Now:** changed. DNA mints an identity for any datum it writes, so a store with no native ID is no obstacle. "A path is not
an identity" still leaves the question of how DNA recognizes a file after it is renamed. Recommendation: keep
the minted ID in the file where its format has a place for one, and otherwise treat the path as an alias.

Either the datum carries a minted ID in its own text (frontmatter in a Markdown file), or
a store that owns addressing registers one. cynapse already registers an address for a
folder.

### P10 Semantic uniqueness is a step

**Now:** open. The relation is settled: a merge connects a duplicate to the datum that stands for both, and it can be
withdrawn. How a duplicate is noticed is an open question in the specification. D28 allows a fingerprint of the
content as one aid. Recommendation: keep the step below, search before creating, as a practice.

Before creating a datum, look for one that already means the same thing. When a duplicate
is found later, relate it with `superseded-by`. This answers the spec's first open
question as a practice, not as a property the system enforces. **Why:** F8.

### Second pass: sets and their algebra

P11 to P16 come from reading the spec with set theory, order theory, category theory and
functional programming (F11 to F15). P15 is costly to undo, and so is the key P12 gives a
set once a channel uses it. The others are wording or data.

An independent review attacked this pass. P12 to P15 below carry what held up
([`changes.md`](changes.md)).

### P11 Add membership to the core vocabulary

**Now:** settled for membership: it is a datum that connects a member and a set, and "a member of a member is not a member".
Part-of is not in the starting vocabulary, so it falls under P6.

Add `member-of` / `has-member` beside `part-of` / `has-part`.

Part-of is transitive: a sub-issue of a sub-issue is part of the epic. Membership is not:
an issue in a milestone that a roadmap lists is not a milestone on the roadmap. Each
binding maps both names. In GitHub a sub-issue is `part-of`, and a label, a milestone and
a project item are `member-of`.

Where a set needs the members of its member sets, it takes the union, and says so.
cyber-truss does this when it pins a set over its files ([C30](evidence.md#claim-c30)).

**Why:** F13.

### P12 A set has one of three kinds

**Now:** changed. A set by list and a set by rule are both in the specification, and both keep an identity of their own. A
rule that reaches itself through "not" or a count is refused (D40). A frozen set does not get a hash as its
identity, because identity is never derived from content (D7). A membership as it was is the same question asked as of
a past point, and a pin is a datum that connects the set and that point. A fingerprint may still be kept to compare two.
The limit to one context is not in the specification.

| Kind | Membership's home | Identity |
| --- | --- | --- |
| By list | one relation for each member, placed by P1 and P5 | the set's own ID; it stays the same set as members come and go |
| By rule | the rule, stated in one place; the member list is a derived copy (P4) | a minted ID carried where the rule is stated (P9); the context and the set's name there are its handle |
| Frozen | the snapshot | a hash, computed once; a different membership is a different set |

The spec's "a group is a datum related to its members" is a set by list. The spec mentions
the other two and defines neither ([C27](evidence.md#claim-c27)).

- Reword principle 2: a relation is recorded explicitly, or follows from a rule that is
  recorded explicitly. Nothing is inferred from a location by convention alone.
- A rule may read a location, as a glob reads a path. Membership then follows the
  location. A file that moves out of the glob leaves the set, and nothing records that it
  left. P15 covers a relation that has a home. It does not cover a membership a rule
  derives.
- A set by rule lives inside one context, where its rule can be found.
- A set by rule has only a handle until it carries a minted ID. Its context and its name
  change when the set is renamed or its repository is split, and the spec says a readable
  name is not an identity. Where the format that states the rule has no place for an ID, a
  renamed set looks like a new one. cyber-truss's declaration is such a format today
  ([C28](evidence.md#claim-c28)).
- A frozen set is how a membership is kept as it was: a release, a pin, the files of one
  change. The content IDs the 2014 notes considered fit here, and nowhere else.
- A binding says what a frozen set's hash covers: the members' IDs as they were, or their
  IDs and content. A hash over IDs freezes the list and not the content. A hash over
  content needs the content, so the consumer computes it; cynapse never fetches. The hash
  is stored and never recomputed, because a member's ID can change when it moves (P2).
- Two snapshots with the same members are the same frozen set. A release or a pin is a
  datum that refers to one. cyber-truss keeps a pinned set under its name and uses the pin
  as a check ([C30](evidence.md#claim-c30)).

**Why:** F11.

**Wrong if:** sets by rule spread across contexts, so that finding the sets a datum
belongs to means reading rules in places nobody listed.

### P13 The vocabulary declares each relation's algebra

**Now:** open. The specification has no algebra for connections. A question may follow connections, and a rule can be
kept as a datum, so each chain below can be written as a rule, under the same limit on "not" and counts. Roll-ups are
questions too, but the specification does not say what "all" means when a member cannot be read. Recommendation:
report such an answer as incomplete, and add no chain until a use needs one.

Each relation type carries, as data in the contract:

- its inverse (P6), and whether it is symmetric, transitive, or held at most once, as
  OWL 2 declares them ([C38](evidence.md#claim-c38));
- its **chains**. A chain says: if a relates to b by one relation, and b to c by a second,
  then a relates to c by a third.

DNA copies how OWL 2 declares these properties, and not what "at most once" means there.
Given two values, OWL 2 concludes that they are the same thing. DNA reads them as a
conflict (P14).

Three chains cover the ways a relation on a set reaches a member by adding relations only:

| Pattern | Chain | Reads as |
| --- | --- | --- |
| transitive | `part-of`, then `part-of`, gives `part-of` | a part of a part is a part |
| inherit | `member-of` or `part-of`, then r, gives r | what holds for the set holds for each member |
| any | `has-member` or `has-part`, then r, gives r | the set has it if some member has it |

The inherit chain gives a member what any one of its sets has. The other reading, "only
what every one of its sets has", is not a chain. It needs all of the member's sets, and
joining one more set can take the relation away. It is a roll-up over the member's sets.

A **roll-up** needs every member, or counts them: "done when all are done", "three of
five closed". It is a fold. Its operation must give the same answer in any order, so that
parts fetched from several stores combine. A member the reader cannot reach makes an "all"
roll-up unknown, not false.

A roll-up is exact only over a complete list of members. The list is complete when the
set holds it: a link the store keeps, or memberships whose home is on the set's side.
Where each membership's home is on the member, or the set is by rule and read with the
reader's access, a member the reader cannot find is missing without a sign (F9). The
roll-up is then reported as "of the members found", and never as "all".

Rules for chains:

- No relation has a chain unless the vocabulary gives it one. A relation on a set is
  about the set.
- In an inherit or an any chain, the relation r must be stated, not derived. Only the
  grouping step may be derived. Without this rule, a relation that has both chains
  spreads: one blocked issue blocks its milestone, and the milestone then blocks every
  other issue in it.
- A chain only adds relations. None removes one. So the order of evaluation does not
  matter, and a cycle of memberships is harmless.
- A derived relation is never written on a datum (principle 1). It is computed at read,
  it carries the route it came by, and it is read-only. To change it, change the
  membership or the relation on the set.

"Hierarchy is a view" then has a plain meaning: a hierarchy is one transitive relation,
followed to its end.

What a connection between two sets requires of pairs of members stays with the
connection's criterion. DNA names the relation and does not standardize the pairing.

**Why:** F14.

**Wrong if:** the survey in step S3 finds no relation on a set that readers apply to its
members, apart from access. Then the vocabulary keeps inverse and transitive, and drops
chains.

### P14 Facts inherited from several sets combine by join

**Now:** changed. DNA returns every fact that still holds, with its recordings, and calls that an answer, not an error. The
"recorded decision" below is a correction, and it counts only for readers who count its author. There is no "held at most
once" in the specification. The access question, readable through any context or only through all, is open with P8.

A datum in two sets inherits from both. The results combine by union, in any order.

Two inherited facts are a **conflict** when a relation the vocabulary declares "held at
most once" (P13) arrives with two different values by different routes. Only a recorded
decision resolves a conflict. The decision is a datum. It names the routes and the value
that stands, and its home follows P5.

cyber-truss has the same three terms for criteria: a join, a conflict and a recorded
decision ([C31](evidence.md#claim-c31)). It joins the criteria that reach one set through
several connections, within one run. P14 applies the idea to what one member inherits from
several sets. That is an analogy, and not cyber-truss's rule.

For access, this extends P8: a binding states whether a datum in several contexts is
readable through any one of them, or only through all. "Only through all" is not a join.
It is the second reading of inherit (P13): adding the datum to one more context can take
access away.

**Why:** F12, F15.

### P15 Adding is a join; removing is a recorded decision

**Now:** changed. An assertion is a datum and a retraction is a withdrawal, both in DNA. An assertion the
withdrawal does not name still stands, so add wins, as below. Three things differ. A withdrawal can itself be withdrawn. It
counts only for a reader who counts its author. And erasing removes content but not connections, so an erased
withdrawal still withdraws, and nothing has to be typed `cynapse.*` to protect it. That last point removes the
reason for the owner's answer to Q9, so Q9 goes back to the owner.
The limit "visible on one machine until the hub exists" remains, because one local service owns the store (D32).

Refines P1. Costly to undo once cynapse writes entries in this form.

The home still decides (P1). P15 says what an assertion is, how a removal is recorded, and
how a reader uses the record.

- **Assertions.** Each statement of a relation that a tool writes is an **assertion**
  with an ID. For a relation whose home is in cynapse, the ID is the entry's own. For an
  end or a backlink written in a store, it is the ID of the `cynapse.published` entry the
  tool recorded, and the written text carries it as a stamp
  ([C39](evidence.md#claim-c39)). A statement a person writes by hand has no ID.
- **Adding.** The home, the backlink and the cynapse entry may be written in any order,
  and writing one twice changes nothing. Only an assertion at the home makes the relation
  present. Any other statement is a derived copy (P4): claimed until the home is read, and
  disputed when the home does not state it.
- **Several assertions.** A home in cynapse can hold more than one assertion of the same
  relation, from several writers or machines. They combine by union. The relation stands
  while any one of them is not retracted.
- **Removing.** Remove the relation at its home (P1), and record a **retraction** in
  cynapse. The retraction names, by ID, every assertion of that relation its writer has
  seen, the backlink's included.
- **Reading.** A backlink whose home no longer states the relation is disputed (P1). A
  retraction that names the ID the backlink carries settles the dispute: remove the
  backlink. A backlink with no ID, or with an ID no retraction names, stays disputed. The
  home was lost, or a person removed it by hand.

A relation whose home is in cynapse is a set of assertion and retraction entries. Its
state depends on which entries exist, and not on their order. An assertion stands unless a
retraction names it. So a relation removed and added again stands, and so does an
assertion made elsewhere that the remover had not seen. Add wins
([C34](evidence.md#claim-c34)).

**Where the entries go.** An assertion or a retraction goes on the channel of the datum
that P5 picks for the home. Between a public datum and a private one, that is the private
datum's channel. Nothing that names the private datum goes on the public datum's channel,
because access to a channel will follow access to its subject once the hub exists.

**The entries cannot be erased.** cynapse lets anyone erase any entry outside `cynapse.*`,
and an erased entry loses the IDs it referred to ([C39](evidence.md#claim-c39)). An erased
retraction would bring its relation back. So assertion and retraction entries are typed
under `cynapse.*`, as `cynapse.published` already is, and cynapse refuses to erase them. A
deleted channel keeps its `cynapse.*` entries, so a relation whose home channel is deleted
reads as removed (Q9).

**Limits.**

- A removal a person makes by editing text leaves no retraction.
- A statement a person writes by hand has no ID, so no retraction ever settles it.
- A retraction is visible on one machine until the hub exists.
- The record converges, and a reading of it is not final. A reader that acts on "not
  present" acts on the entries it has. An entry that arrives later can change the answer
  ([C33](evidence.md#claim-c33)).

**Why:** F15, and the disputed state in P1. Work that only adds needs no coordinator
([C33](evidence.md#claim-c33)), and a record that only grows merges by a join
([C34](evidence.md#claim-c34)).

**Wrong if:** agents remove relations so rarely that the record is never read. Then the
retraction is a cost on every removal for nothing. Also wrong if a stamp does not survive
in a written end: a person's edit strips it, or a transfer does (step S3). Then P15 holds
only for a relation whose home is in cynapse.

### P16 Describe store, type and context as memberships

**Now:** changed. The specification keeps the three apart. A type is attached through its own roles and is not a membership. A
scope is a set that claims hold in. A context is who may read, and "is not a scope". The proposal is not adopted, and nothing
found here argues for reopening it.

Store, the owner's type, context, perceived type and group are all memberships (F12).
They differ in two properties: whether a datum has exactly one, and who keeps it. A type
is a membership that also promises what its members carry.

The spec keeps its words. It gains one sentence for each, and one mechanism to implement.

Two cases stay outside. A perceived type that holds only along one relation is a role on
that relation's end, and not a membership of the datum. And no chain (P13) runs through a
store or an owner's type unless the vocabulary gives one: a relation on a store is about
the store.

**Wrong if:** a consumer needs a type to guarantee a shape that no set could, such as a
field every member must have. Then type stays a separate concept.

## Part 2: cynapse on the revised spec

**Now (2026-12-22):** much of this part moves into DNA. What follows is the original.

- **Moves to DNA:** the datum document, opening a subject and its move check, `compose`, relation entries, perceived types and
  roll-ups. "cynapse holds the relations no store can" no longer holds.
- **Stays in cynapse:** threads, message types, addressing people and agents, and what to report to whom. It keeps no
  credentials. Whether DNA does is open (framing ADR, Q2).
- **The accepted ADRs differ more than the table below says.** These are cynapse's to decide.
  - ADR-0003 makes an edit a new entry. In DNA an edit replaces the message's text, and the message keeps its identity (D21).
  - ADR-0010's two-ended relation still holds for other stores. For relations DNA holds, it gives way to one datum.
  - ADR-0011 keeps relations in the subjects' own stores and records nothing from outside. DNA holds
    connections and keeps observations.
  - ADR-0012's aliases and keys become DNA identity. The rule of one channel for each subject stays cynapse's.
  - ADR-0014 lets anyone erase an entry. In DNA the author and the person who runs the store may, and an instance may allow others.

cynapse calls a datum a **subject**. This part uses cynapse's word.

### The pieces

1. **The contract,** as data in this repository: the datum document, the relation line,
   the core vocabulary, and the interface a store binding implements.
2. **Store bindings.** One reference document per store, owned by that store's plugin, in
   the form project-tracker's blueprints already use ([C23](evidence.md#claim-c23)).
3. **cynapse.** It opens a subject, records perceived types, holds the relations no store
   can, composes, and reports.

cynapse still holds no credentials, calls no store and keeps no cache (F7).

### What changes in cynapse's accepted decisions

The plan does not fit three ADRs as they stand. Step S1 has to amend them in the open.

| ADR | What changes |
| --- | --- |
| ADR-0010 | Its second decision (a relation is metadata on both ends, present if either end records it) gives way to P1. |
| ADR-0011 | Write-back trigger 4 says a relation is written "not as a comment". P5 allows a comment, because a comment is added without replacing anything. The ADR rejects a cache on the ground that "relations sit on the subjects". Under P1 a relation without a backlink does not sit on the other subject, and finding it costs a search. Its "one call per store" then holds for a subject's own ends and backlinks only. |
| ADR-0012 | The ID has one form (P3). A reference holds a handle (P2). A work channel is created from a datum document, not from a bare ID. |

ADR-0010 and ADR-0011 already allow cynapse to hold a relation for a store that cannot.
They give it no form. Step S9 does.

ADR-0014 needs no change, and P15 depends on it. It lets anyone erase an entry outside
`cynapse.*` ([C39](evidence.md#claim-c39)). So the new ADR types relation entries under
`cynapse.*`, and says what a deleted channel means for a relation whose home is there (Q9).

### The datum document

The datum document is the JSON a consumer hands to cynapse after fetching a subject. The
binding's `Resolve` command prints it, so cynapse parses one shape for every store.

```json
{
  "dna": 1,
  "id": { "store": "gh", "nativeId": "I_kwDOUt7mVs8AAAABVBvfCA" },
  "handle": "gh:spikyuni/cynapse#30",
  "url": "https://github.com/spikyuni/cynapse/issues/30",
  "type": "gh.issue",
  "contexts": [{ "store": "gh", "nativeId": "R_kgDOUt7mVg", "handle": "gh:spikyuni/cynapse" }],
  "relations": [
    { "name": "member-of", "home": "store", "to": { "store": "gh", "nativeId": "…", "handle": "…" } },
    { "name": "blocked-by", "home": "store", "to": { "store": "gh", "nativeId": "…", "handle": "…" } },
    { "name": "split-from", "home": "here", "to": { "store": "gh", "nativeId": "…", "handle": "…" } },
    { "name": "mentioned-by", "home": "there", "to": { "store": "gh", "nativeId": "…", "handle": "…" } }
  ]
}
```

`home` is `store` for a link the store keeps, `here` for an end written on this datum, and
`there` for a backlink.

When the store reports a move, the document also carries `movedFrom`: the ID and the handle
of the repository the datum left. For GitHub that comes from the `TransferredEvent`.

### The relation line

An end written in free text is one line:

```text
Split-from: https://github.com/cyberuni/dna/issues/12 <!-- gh:I_kwDO… -->
```

A backlink line says in visible words that it is one, so a person who deletes it knows the
relation stays:

```text
Split-into: https://github.com/cyberuni/dna/issues/15 (recorded there)
```

A line that a tool writes also carries its assertion's ID as a stamp (P15), so that a
retraction can name it. On GitHub the stamp is a hidden comment, and on Asana a trailer
line ([C39](evidence.md#claim-c39)). A line with no stamp is read as one a person wrote.

The line is visible, so a person can read and remove it. GitHub makes a backlink on the
other issue from a reference in visible text ([C16](evidence.md#claim-c16)). Search finds
text in a hidden comment ([C17](evidence.md#claim-c17)). A transferred issue keeps its
body, so a line in the body should travel with it (dna-prior-art, claim G1).

The line goes in the body when the datum is created, and in a comment afterwards (P5).
This format is a candidate. Step S3 tests which spelling search finds, what a transfer
keeps, and what a concurrent edit loses. The format is cheap to change until a consumer
writes real ones.

### Where each relation lives

| Relation | Home | Found from the other side by |
| --- | --- | --- |
| Parent and child, blocking, duplicate, inside one store | the store's link | the store |
| A pull request closes an issue | the closing keyword in the pull request | the store |
| A work channel and its subject | nothing stored: the channel ID derives from the subject's key | computing the key |
| A consumer's perceived type of a subject | cynapse, on the subject's channel | a local query |
| A mission blocked on something the tracker cannot link | cynapse, on the mission's channel | a local query by target |
| A GitHub issue and an Asana task | a line in the Asana task's description (the private side) | Asana search on a paid plan, which covers name and description; else a local query by target in cynapse, which finds the `cynapse.published` entry on the task's channel (P15) |
| An item moved to another tracker | the new item's body | a backlink comment on the source, when the source may carry it |
| A write-back and the entry that caused it | the `cynapse.published` entry | the stamp in the posted text |

### Opening a subject

1. The consumer runs the binding's `Resolve` command and passes the datum document.
2. cynapse looks up a channel by the ID, then by any alias. If one exists, it returns it.
3. If the document has `movedFrom`, cynapse finds the old repository's address channel by
   the repository's ID, and takes its handle and its old handles. It lists the work
   channels whose handle starts with one of them. The consumer resolves those handles. One
   that returns this ID is the same subject: cynapse adds the alias and returns that channel.
4. Otherwise cynapse creates the channel.

Creating a work channel takes the document, not a bare ID, so no consumer can skip step 3.

Today a move goes unnoticed until someone resolves an old handle (cynapse ADR-0012). Step 3
finds it from the new side. It costs one call for each candidate channel, unless one
query can resolve several (step S3 checks). A split that still happens is joined the way
ADR-0012 says: a `superseded` relation between the two channels.

### Composing and reporting

`compose` is a pure function. It takes datum documents and channel entries. It returns
each relation with its state (P1), the subjects still to fetch before a claimed relation
can be confirmed, and the merged change feed that ADR-0011 describes.

A report lists what a consumer should look at: a subject that moved, a disputed relation,
a channel keyed by an old ID form, two channels for one subject. cynapse lists. An agent,
through a skill, fetches, asks, and fixes.

### Sets and derived relations

The second pass (P11 to P16) changes four things in cynapse.

1. **The datum document carries memberships.** A binding reports `member-of` and
   `part-of` like any other relation. For a set by rule, the consumer evaluates the rule
   and passes the members, because cynapse calls no store and reads no files.
2. **`compose` applies the vocabulary's chains.** The caller names which grouping
   relations to follow, and how far. Composing an issue with `part-of` followed one step
   then includes what its epic's channel holds: its entries, and the relations on the
   epic that have an inherit chain. Each derived item carries its route. Nothing is copied
   onto the issue's channel.
3. **`compose` computes roll-ups.** A set's state is a fold over its members' states. A
   member whose document was not passed makes an "all" roll-up unknown, and `compose`
   lists it among the subjects still to fetch. The caller says whether the member list it
   passed is complete. When it is not, `compose` reports the roll-up as "of the members
   found" (P13).
4. **A relation held in cynapse is a set of entries** (P15): assertion entries, and
   retraction entries that name them. A cynapse entry carries an ID its writer minted, so
   an assertion's ID is the name a retraction uses. The entries are typed under
   `cynapse.*`, so nobody can erase one ([C39](evidence.md#claim-c39)). Two machines'
   entries merge by union when the hub exists. What a reader concluded before the merge
   can change after it.

A set can be the subject of a channel. A set by list has a native ID and works today. A
set by rule needs a minted ID (P9), carried where the rule is stated. Until it has one,
the only reference is a handle, the context's ID and the set's name, and a rename orphans
the channel (P12). A frozen set's key is its hash. None of this is built until a consumer
needs a channel about a set.

### Costly to undo, cheap to revisit

Costly to undo: the ID form (P3), the reference form (P2), a named home (P1), that
cynapse holds some relations, the form of an assertion and a retraction entry (P15), the
stamp a written end carries for its assertion (P15), and the key of a set once a channel
uses it (P12). Channel IDs, written ends and entries carry these.

Cheap to revisit: relation names, the rest of the relation line's spelling, which side
holds a given
relation, when a backlink is written, the shape of a report, and every chain and roll-up
in the vocabulary (P13), because they are data.

## Part 3: steps

**Now (2026-12-22):** the steps are not rescheduled here. The [build plan](../../packages/dna/docs/plan.md) says what is built and
when. Its rewrite of the specification overtook the first half of S1. The mechanisms of S4, S5, S7, S9 and the contract in S6
now belong to DNA. S2 and S3 still ask real questions about GitHub and Asana, for whoever builds those connections.

Each step names what it produces. S1 and S2 come first because they are costly to undo.

| Step | What | Produces | Depends on |
| --- | --- | --- | --- |
| S1 | Decide P1 to P4 and P15 in a design session. Decide P11 to P14 and P16 before S6. | Edits to `spec.md`. A cynapse ADR that amends ADR-0010, ADR-0011 and ADR-0012 as the table above says, and gives a relation entry its form and its type under `cynapse.*` (Q9). | |
| S2 | Pin the GitHub ID form (P3). Change cyberlegion's `repoSubject` to request it. On a channel already keyed by the old form, add the new form as an alias. Add the pattern check. | One channel for `unional/type-plus` from either form, and an error when a new channel is asked for with the old form. | |
| S3 | Measure five things (below). Three of them write to scratch issues and tasks. | Evidence entries with numbers. | |
| S4 | Make a reference `{ store, nativeId, handle }` in cynapse. Create a work channel from a datum document. Add the move check. | A transferred issue opened from its new reference returns its old channel. | S1 |
| S5 | Record perceived types on a channel, one for each consumer. Closes [cynapse#76](https://github.com/spikyuni/cynapse/issues/76). | Two consumers open one subject and each reads its own type. | S1 |
| S6 | Publish the contract as data in this repository: JSON Schema for the datum document, the relation line's grammar, the core vocabulary with each relation's algebra (P11, P13), the binding interface, and fixtures. | A schema and fixtures a binding can be checked against. | S1, S3 |
| S7 | Build `compose` in cynapse, as a library function and a CLI command. It applies chains and computes roll-ups (P13, P14). | Relation states, derived relations with their routes, roll-ups, and next fetches, from fixture documents. | S6 |
| S8 | Write the bindings for GitHub and Asana: `Resolve`, `Find`, `Assert`, `Retract`, `Backlink`, `Moved`. | Each binding's fixtures pass. An agent relates a GitHub issue and an Asana task, and finds the relation from both sides. | S6 |
| S9 | Let cynapse hold a relation on a channel as assertion and retraction entries that cannot be erased (P15), with a query by target. First consumer: cyberfleet's blocking link ([C22](evidence.md#claim-c22)). | A blocking link no tracker can hold, read from both sides on one machine. Removed and added again, it stands. An attempt to erase its retraction is refused. | S1 |
| S10 | Build write-back: the stamp and the `cynapse.published` entry (cynapse ADR-0008 and ADR-0011). | A posted comment and its entry point at each other. | S4 |
| S11 | Write the report skill. | A list of moved subjects, disputed relations and split channels for one repository, each with a question for the user. | S7, S8 |

S9 has a limit that its consumer must accept first: an agent on a second machine does not
see a block recorded on the first, until the hub exists.

Deferred until needed: the hub (shared aliases and relations, and access to a channel that
follows access to its subject), a cache for a fleet-wide viewer, and the two places where
cyber-truss touches DNA.

### S3: what to measure

S3 writes to scratch repositories and tasks, so it needs the owner's go-ahead when it runs.

1. **Search spelling.** Write one reference in several spellings (URL, `owner/repo#n`, ID
   in a hidden comment) in GitHub, Asana and Linear, in a body and in a comment. Record
   which spelling each store's search finds, and after how long.
2. **Transfer.** Transfer an issue that carries a relation line and has backlinks. Record
   what survives, what the `TransferredEvent` carries (the repository's ID, and its old or
   current name), whether one query can resolve several old numbers, and whether a
   backlink the store made outlives the text that caused it.
3. **Lost update.** Add a relation line to a body while the same body is open and edited in
   the browser. Record what is lost. Repeat with the line in a comment. Record also
   whether a person's edit in the browser keeps the line's stamp (P15).
4. **Count.** Count the cross-references in three active repositories by kind: a link the
   store keeps, one written end, two written ends, across stores. This shows how many
   relations need a written end at all, and how many could carry both. It is the test P1
   names under "wrong if".
5. **Sets in use.** In the same repositories, list the sets: labels, milestones, projects,
   epics. Then read the consumers that act on them: cyberfleet, project-tracker's skills,
   and the owner's workflows. For each, note which relations on a set it applies to the
   members. A list of labels does not show that. The readers' code and skills do.
   cyber-truss's artifact-sets are not built, so none can be listed. It is the test P13
   names under "wrong if". This one only reads.

## cyber-truss

Keep cyber-truss off DNA as a dependency for now. Inside one repository it already fits
the revised spec: each connection lives once, in one list (P1, kind 3), and the lock file
is a derived copy (P4).

With P11 to P15 its model maps onto DNA part for part.

| cyber-truss | In DNA |
| --- | --- |
| An artifact: a type of file, named by a glob | a set by rule (P12) |
| An artifact-set | the union of its artifacts, declared by list (P11, P12) |
| A pin | a check that a named set still matches a frozen set (P12) |
| A connection, and what must hold across it | a relation that carries information, so a datum (the spec, unchanged) |
| Lifting a diff; a set that conforms | the "any" pattern and an "all" roll-up (P13) |
| The join of criteria, a conflict, a replacement | P14 and P15, by analogy |

Here DNA takes from cyber-truss. cyber-truss settled the join and the conflict for the
criteria that reach one set, and that a replacement is not a join
([C31](evidence.md#claim-c31)). P14 and P15 apply the same three ideas to memberships and
relations. That is an analogy. cyber-truss does not join what one member inherits from
several sets, and it lets a team loosen the approval a replacement needs.

[cyber-truss#36](https://github.com/cyberuni/cyber-truss/issues/36) makes three proposals.
After S1 they read as follows.

1. **Record each connection on both ends, across repositories.** Do not require it. The
   issue's own "wrong if" is the common case: a consumer cannot write to a third-party
   producer. Under P1 the consumer's declaration is the home. A producer the consumer may
   write to can carry a backlink. Any other producer finds inbound connections by search,
   or through a relation held on its address channel in cynapse. A producer may also
   state the connection on its own side. Under P15 that statement is a backlink: the
   consumer's declaration still decides. Removing the connection there leaves the
   producer's statement disputed until a retraction or a person settles it.
2. **Keep a run's ledger on a cynapse work channel.** This does not depend on any open part
   of DNA. It needs S5, and it needs the issue's own question answered: whether a run must
   replay from the repository alone.
3. **Give sets DNA identities.** Wait. Inside the repository the set name is the only
   reference, in one file. Give a set a minted ID (P9) when something outside the
   repository first refers to it. The declaration's schema gives a set no place for an ID
   today ([C28](evidence.md#claim-c28)), so that needs a schema change. Until then the
   repository's ID and the set's name are a handle, and a rename breaks the reference
   (P12).

The spec lists cyber-truss under Implementations. Until one of these is built, "design
that maps onto DNA" is the accurate wording.

## Questions for the owner

**Now (2026-12-22):**

- **Q1, Q7 and Q8** are answered by the specification: see P1, P15 and P12.
- **Q5** no longer applies. DNA holds such relations, not cynapse.
- **Q2 and Q4** stay open and belong to DNA's connection to GitHub.
- **Q3** is answered in part: the contract is in this repository, and DNA is now code as well as data (D9).
- **Q6** is answered for membership (P11) and open for the algebra (P13).
- **Q9** should be asked again. The owner answered it on 2026-12-14 to stop an erased retraction from bringing a relation back. In
  the new model that cannot happen. The owner's answer also reads a relation as removed when its home channel is
  deleted, and the specification says erasing removes nothing attached. Recommendation: follow the specification.

The original questions:

- **Q1** Do you accept P1: a named home for each relation, with the second end optional as
  a backlink? It changes the Relations section of the spec and the second decision of
  cynapse ADR-0010. Recommendation: yes.
- **Q2** Pin GitHub IDs to the new form now (S2)? Recommendation: yes, before cyberfleet
  writes real channels.
- **Q3** Where does the contract live? Recommendation: this repository, as data (schema,
  vocabulary, interface, fixtures), with no code until a second implementation exists.
- **Q4** Who owns the GitHub binding? Recommendation: project-tracker, beside its GitHub
  blueprints. cynapse has no GitHub plugin, and its ADR-0008 gives each convention to the
  plugin that knows the service.
- **Q5** May cynapse hold a relation as its normal home, and not only as a last resort?
  Recommendation: yes for relations among things cynapse owns, and for links no tracker
  can hold. cyberfleet's ADRs already assume it ([C22](evidence.md#claim-c22)). The tracker comes first for
  anything a team must see, because cynapse's store is local to one machine until the hub.
- **Q6** Adopt `member-of` and the declared algebra (P11, P13)? Recommendation: yes,
  before S6 fixes the contract. Give no relation a chain until the survey in S3 shows a
  need.
- **Q7** Record retractions in cynapse, in the form P15 gives? Each assertion a tool
  writes has an ID, a retraction names the assertions its writer saw, and an assertion it
  did not see stands. Recommendation: yes. It sets the form of an entry in S9 and of the
  stamp in S10, and both are costly to change later.
- **Q8** Allow sets by rule in DNA (P12), or leave them to cyber-truss? Recommendation:
  allow them, inside one context.
- **Q9** How are relation entries kept from being erased (P15)? cynapse lets anyone erase
  an entry outside `cynapse.*` ([C39](evidence.md#claim-c39)). Recommendation: type them
  under `cynapse.*`, and read a relation whose home channel is deleted as removed. The
  other option leaves them erasable. It reads an erased assertion as retracted, because
  the delete is logged, and an erased retraction as void. It needs no new entry type, and
  it lets one delete bring a relation back. The owner chose the recommendation on
  2026-12-14.
