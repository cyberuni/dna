# Building cynapse on DNA: feasibility

## Last updated

December 2026

## Where this stands (2026-12-22)

This verdict was reached against the draft specification of October 2026. [`spec.md`](../../spec.md) was rewritten on 2026-12-22, and [the plan](plan.md) says for each proposal what still holds. In particular, a connection may be recorded at either end, so do not follow "name a home".

## Question

Can cynapse be built on DNA (`spec.md`, draft of October 2026), given what GitHub, Asana
and Linear allow and what cynapse has already decided? Where it cannot, what has to change
in DNA?

## Verdict

Yes. cynapse can be built on DNA, with one rule changed and two tightened. The spec is
treated here as open to change, as its author asked.

- **Already built, or cheap.** Channels keyed by a datum's store and native ID, aliases
  after a move, handles, and cynapse as the store for what no other store can hold. Perceived
  types are small and not built.
- **Change: two equal ends, with either end enough.** Name a home for each relation, and
  stop requiring the second end. Often the second end cannot be written at all (F3). The
  stores now answer much of the lookup the second end was for (F4). The owner's own tools
  mostly write one end (F5). With two equal ends, removal is unreliable and a disagreement
  between the ends has no defined answer (F2). [`plan.md`](plan.md) keeps the second end
  as a backlink wherever it can be written (P1).
- **Tighten before more code depends on it: identity.** GitHub has two valid IDs for an
  older object (F1). A reference that holds only an ID cannot be resolved after an issue
  transfer. Channel IDs are written into every entry, so this is the costly one to leave.
- **Tighten: "keep no copy".** The owner's tools already keep derived copies and stay
  correct, because each copy can be rebuilt from its home (F6).
- **cynapse's own limits hold.** It can stay without credentials, without calls to a
  store, and without a cache (F7). Everything it needs from other stores can arrive as
  data a consumer fetched.
- **Out of reach under any version of the spec.** A complete list of what points at a
  datum, and notice of a move before anyone opens the moved datum (F9).

For cyber-truss, the answer is no for now. Its model sits in one repository, where DNA's
rules about stores, IDs and moves have nothing to act on (F10).

A second pass read the spec with set theory, order theory, category theory and functional
programming. It adds two points.

- **Add: sets.** The spec defines one kind of set, and no rule for what a relation on a set
  means for its members (F11 to F14). cyber-truss already works with sets by rule and with
  a pin over a set's content, and it joins the criteria that reach one set by several
  routes. P11 to P14 and P16 bring these into the spec.
- **Refine: removal.** Adding a relation needs no coordinator. Removing one does (F15).
  P15 records a retraction in cynapse, in entries nobody can erase. That settles part of
  what F2 left open.

So the dependency also runs the other way. DNA can take its sets from cyber-truss, and its
join by analogy.

An independent review attacked the second pass. P15 could not be decided as first written,
and P12 to P15 were rewritten (see [Confidence](#confidence)).

## Findings

### F1 The native ID is the right key, but it is not one value and it does not survive every move

- A repository transfer keeps the ID and the old path keeps resolving ([C04]). An issue
  transfer gives a new ID, and the old one stops resolving ([C01]).
- GitHub returns two different IDs for one older repository, depending on a request header
  ([C02]). cyberlegion resolves repository IDs with the call that returns the old form
  ([C03]). A second consumer that sends the header opens a second channel for the same
  repository.
- After an issue transfer, only the old handle still resolves ([C01]). A reference that
  kept the ID alone has no way back to the datum. A reference that kept the handle alone
  goes out of date at the next rename. `spec.md` itself links cynapse by a handle that has
  since moved ([C04]).
- The moved issue's `TransferredEvent` names the old repository and not the old number
  ([C01]). A consumer that starts from the new reference can see that a move happened and
  cannot name the old handle.

### F2 Two equal ends make removal unreliable and leave disagreement undefined

"Either end is enough" is a consistent policy. When the ends disagree, the relation is
present. It has four costs.

- Removal needs two deletes. If the second fails or is skipped, a reader who starts from
  the remaining end sees the relation, and a reader who starts from the other does not.
- A person who deletes the one end they can see removes nothing.
- A repair that restores a missing end can undo a removal in progress. The remover
  deletes A. The repairer sees B alone and restores A. The remover deletes B. The relation
  is back, though both deletes succeeded. The spec's open question on repair has no safe
  answer while the ends are equal.
- The rule says nothing for a pair where the second end cannot be written (F3).

Naming a home does not remove the underlying problem. It turns it around: a relation whose
home was lost looks like one that was removed. Neither rule can tell loss from intent
without a record of the removal. A named home adds two things: a definite answer when the
ends disagree, and a rule that still works when only one end can be written.

Every working system the prior-art research found names a home, or has one party that
writes the inverse ([C26]).

### F3 The second end often cannot be written

- **No write access.** A consumer cannot write on an issue in someone else's repository.
  GitHub drops a label change from a writer without push access and still returns success
  ([C08]).
- **Privacy.** The owner's conventions forbid writing anything about a private Asana task
  on a public item ([C19]). A relation between a public datum and a private one has one
  permitted end.
- **No field that can hold it.** Asana custom fields need a paid plan and a project that
  carries the field, and the reference type points only inside Asana ([C11]). Linear
  relations, GitHub sub-issues and GitHub dependencies point only inside their own store
  ([C10], [C13]).
- **Lost updates.** A GitHub issue body, an Asana field and a Linear attachment's metadata
  are each replaced whole on write, with no version check ([C08], [C11], [C13]). A tool
  that edits a body while a person has it open in the browser can lose one of the edits.

### F4 The stores now answer most of what the second end was for

The spec gives the second end one job: cheap lookup from the other side.

- **Links the store keeps.** GitHub, Linear, Asana, GitLab and Jira each keep links between
  their own items and show them on both ([C10], [C12], [C13], [C14]). One write, both sides.
- **Backlinks the store makes.** GitHub listed 14 items that refer to one issue, one of
  them in another repository, in the same one-point call that returned the issue ([C16]).
- **Search.** GitHub search finds text in bodies, including text inside an HTML comment
  ([C17]). Linear finds issues by attachment URL ([C13], [C18]). Asana search needs a paid
  plan and lags by up to a minute ([C18]).

Search has a limit that matters. It finds only the spelling that was written: 10 hits for
one spelling, none for another, against 14 backlinks from the store ([C16]).

Our reading of the history: in 2014 every datum sat in one MongoDB database, where a
reference cost a second query and nothing answered "what points at me"
(`archive/internal/competitors.md`). Writing both ends made both directions cheap inside
one database. Across stores owned by different parties, the same rule is the hardest part
of the design.

### F5 The owner's own tools already write one end and derive the other

- Nearly every cross-reference the surveyed tools write has one end ([C20]).
- cyber-sdd dropped two-ended dependency keys on purpose: "declare what you depend on; the
  'what depends on me' view is derived" ([C21]).
- cyberfleet sends a blocking link to the tracker when the tracker can hold it, and to "a
  cynapse state record" when it cannot ([C22]). cynapse's ADR-0010 and ADR-0011 allow
  cynapse to hold a relation for a store that cannot, and give it no form.
- cyber-truss keeps each connection once, in one list ([C25]).

### F6 "Keep no copy" is stricter than the practice that works

project-tracker writes a list of child issues into an epic's body, then rebuilds that list
from the sub-issue tree ([C20]). cyber-truss's lock file is "a copy of descriptors, not a
new source" ([C25]). cynapse keeps a handle beside each channel's key, which is a copy of
a name the store owns ([C24]). None of these drift into a second truth, because each names
its home and can be rebuilt from it. A backlink is the same kind of thing.

Reading from the source on every view is affordable at the scale agents work at: one point
for a GitHub issue with its relations ([C15]). By our estimate, not a measurement, a viewer
that refreshes a few hundred GitHub items a minute stays inside 5,000 points an hour, and a
few thousand does not ([C18]).

### F7 cynapse's limits hold

cynapse holds no credentials and never calls a store (its ADR-0011). Each thing it needs
from another store can be passed in by the consumer that fetched it: the native ID, the
handle, the relations, the sign of a move. What that costs:

- Nothing gets checked or repaired until a consumer opens the datum.
- cynapse cannot verify what it is handed. That matches its present trust model, where a
  participant's identity is a claim (its ADR-0013).
- The knowledge of each store has to live somewhere other than cynapse. A place exists:
  one reference document per store, owned by that store's plugin and checked against an
  interface ([C23]).

### F8 Agents change which costs matter

- An agent reads loose text. "Moved to <url>" in a comment is enough for it, so a relation
  can be spelled the way the store's users already write.
- An agent drops steps. A protocol that needs two writes in two stores fails more often
  than one write. project-tracker already reads links back after writing them, because
  the direction "is easy to get backwards" ([C20]).
- An agent should not retype an opaque ID. A tool must turn a handle into an ID.
- An agent can judge whether two datums mean the same thing. The owner's skills already
  search for duplicates before they create an item ([C23]). The spec's open question on
  semantic uniqueness is a step agents can run, not a property a system must enforce.

### F9 What no version of the spec can promise

- **A complete list of incoming relations.** A reader sees only what its credentials can
  read and what search can find ([C14], [C16], [C18]).
- **Notice of a move before anyone opens the datum.** No store pushes it to a tool that
  holds no credentials.
- **One access unit per datum.** An Asana task can sit in several projects ([C12]).

### F10 cyber-truss does not need DNA to proceed

cyber-truss keeps sets and connections in one declaration file in one repository
([C25]). The rules that are hard in DNA (stores, native IDs, moves, ends in two stores)
have nothing to act on there. Two places do touch DNA, and both are at the edge of the
repository: a run's ledger on a cynapse channel, and a connection to a set in another
repository. `plan.md` covers both.

### F11 The spec has one kind of set, and three are in use

The spec's group is a set by list: "a datum related to its members" ([C27]). Two more
kinds are in use. The spec's own text mentions both, "a type of file in a repository" and
a changeset over "a set of files", and defines neither.

- **By rule.** A cyber-truss artifact is a type of file, named by a glob, and an
  artifact-set lists such globs ([C28]). No relation is recorded for any file. A saved
  search is the same kind.
- **Frozen.** A cyber-truss pin records a hash over a set's files ([C30]). The set keeps
  its name, and the pin checks that it still holds what it held. A release, and the files
  of one change, are the same kind.

A set by rule strains principle 2, which says a relation is never inferred from where
something is stored. A glob infers membership from a path. The rule itself is recorded
explicitly, and the spec does not say whether that is enough.

### F12 Store, type, context and group are all memberships

Each one groups datums. They differ in two properties.

| Membership | Exactly one for each datum | Kept by |
| --- | --- | --- |
| Store | yes | the store |
| The owner's type | yes | the store |
| Context | the spec says yes; Asana allows several ([C12]) | the store |
| Perceived type | no | the consumer |
| Group, artifact-set | no | whoever declares it |

A membership with exactly one set for each datum divides datums cleanly, and a fact
inherited through it cannot conflict. The others overlap ([C29]), so a datum can inherit
two answers. P8 lets a datum sit in several contexts, which moves context into the second
group. The spec then has to say how access through two contexts combines.

A type also promises what its members carry. A set by list promises nothing.

Two rows fit loosely. The owner's type is one direct type: where types inherit, a datum
also belongs to each ancestor type, and those sets nest. A perceived type that holds only
along one relation is a role on that relation's end, and not a membership of the datum.

### F13 Membership is not transitive, and the vocabulary has only part-of

A part of a part is a part ([C36]). A member of a member is not a member: an issue in a
milestone that a roadmap lists is not a milestone on the roadmap. P6's core names give
`part-of` and nothing for membership. A binding would have to map a label and a sub-issue
to the same name.

### F14 A relation on a set says nothing about its members unless a rule says so

"The team met" is about the team. "The milestone is blocked" may or may not block each
issue in it. The spec gives no rule ([C27]).

Three rules are canonical where each member is in exactly one set ([C35]), and cyber-truss
already uses each ([C32]).

| Rule | Reads as | In cyber-truss |
| --- | --- | --- |
| inherit | what holds for the set holds for each member | the criteria that govern a set apply to what is in it |
| any | the set has it if some member has it | lifting a diff: a changed file is a changed set |
| all | the set has it if every member has it | a set conforms when everything in it does |

Counts and sums are a fourth kind.

The four differ in what they need. Inherit and any only add facts: a new member or a new
relation never takes a derived fact away. All does not, and neither does a count. One more
member can turn "all done" false ([C33]). Both can still be computed in any order, and
from parts fetched separately, but only over the complete list of members. A reader often
cannot have that list (F9).

Memberships overlap (F12), so inherit has two readings. A member has the property when
some set it is in has it, or only when every such set has it. The first only adds facts.
The second does not: joining one more set can take the property away. Access through
several contexts is the case that needs the choice (P14).

Principle 1 decides where the result lives: not on the member. A member that carried its
set's relations would hold information about something else. The result is computed when
a view is composed. It is read-only by choice: an edit to it would not say whether to
change the membership or the relation on the set ([C37]).

A standard vocabulary already declares such rules as data ([C38]).

### F15 Adding is a join, and removing is a decision

cyber-truss separates the two for criteria ([C31]). Criteria combine by union, in any
order. Replacing one "is not a join". By default it needs approval, because a fix and a
change of direction "look the same from inside the set". That reason is about intent. The
reason below is about coordination. The two are separate arguments for the same split.

Relations behave the same way.

- "Either end is enough" is a union of what the two ends state. A union needs no order
  and no coordinator. That is why the rule suits a design with no coordinator, and why it
  cannot remove.
- Work that only adds stays consistent without coordination. Work that removes does
  not ([C33]).
- Two designs make removal definite. One gives each relation a single authority, which is
  P1's home. The other turns a removal into an addition: each removal is a new entry, and
  the record only grows. Replicated data types merge this way, by a join ([C34]).

P1 took the first. The second needs a record that cannot lose entries. cynapse keeps one
only for its own `cynapse.*` entries: anyone may erase any other entry, and an erased
entry loses the references it carried ([C39]). So a retraction has to be an entry that
cannot be erased (P15).

The second design has three limits.

- **The record converges, and a reading of it does not.** "Present unless retracted" is a
  set difference, so a retraction that arrives later changes the answer ([C33]). A reader
  that acts on "not present", by starting unblocked work or by deleting a backlink, acts
  on what it has seen so far.
- **A retraction names only what its writer saw.** An assertion made elsewhere at the
  same time stands ([C34]).
- **A retraction settles a leftover backlink only when the two can be matched.** A
  backlink a tool wrote can carry its assertion's ID ([C39]). One a person wrote carries
  nothing to match on.

With a matching retraction on record, a backlink without a home is no longer ambiguous. So
a removal that a tool made can be told from a loss. A removal that a person made by hand
still cannot.

## Reference material

### The spec's rules, one by one

| Rule in `spec.md` | Verdict | Finding | Proposal |
| --- | --- | --- | --- |
| A datum holds only information about itself | Keep | | |
| Relations are first-class; recorded explicitly, never inferred from where something is stored | Keep; a relation may also follow from a recorded rule | F11 | P12 |
| Hierarchy is a view | Keep | | |
| One type from the owner, perceived types from consumers | Keep; say where a perceived type is stored; describe both as memberships | F12 | P7, P16 |
| Identity is store plus native ID; a move adds an alias | Keep; a reference also holds a handle; one ID form per store | F1 | P2, P3 |
| A relation is recorded on both ends; either end is enough | Change: name a home; the second end becomes an optional backlink; record removals | F2 to F5, F15 | P1, P15 |
| Write through, keep no copy; views are never stored | Reword | F6 | P4 |
| Where a store lacks a capability, another store holds the fact | Keep; cynapse holds relations no store can | F5 | P1 |
| A datum lives in exactly one context | Reword; say how access through several contexts combines | F9, F12 | P8, P14 |
| A group is a datum related to its members | Extend: three kinds of set, and `member-of` beside `part-of` | F11, F13 | P11, P12 |
| (Not in the spec) What a relation on a group means for its members | Add: chains and roll-ups, declared in the vocabulary | F14 | P13, P14 |
| Split keeps the original; merge relates the duplicate | Keep | | |

### What each store allows

| | GitHub | Asana | Linear | GitLab |
| --- | --- | --- | --- | --- |
| ID survives a rename | yes ([C04]) | not verified ([C07]) | yes ([C05]) | not checked |
| ID survives a move | no for an issue transfer ([C01]) | no across workspaces ([C07]) | yes ([C05]) | no, a move copies ([C06]) |
| Old handle resolves after a move | yes ([C01], [C04]) | the URL holds the ID | search summary only ([C05]) | the old issue stays, closed ([C06]) |
| Links the store keeps on both items | sub-issue, dependency, closing pull request, duplicate ([C10]) | parent, dependency ([C12]) | blocks, duplicate, related, parent ([C13]) | relates, blocks ([C14]) |
| A link to something outside the store | free text only ([C10]) | text field (paid) or free text ([C11]) | attachment URL ([C13]) | free text only |
| Write to free text | whole value replaced, no version check ([C08]) | whole value replaced ([C11]) | whole value replaced ([C13]) | not checked |
| Find what points here | backlinks and search ([C16], [C17]) | search, paid, up to a minute late ([C18]) | attachments by URL ([C18]) | not checked |

## Confidence

High that the spec needs a named home: F3 shows pairs where the second end cannot be
written, and the spec says nothing for them. Medium that the second end should be optional
where it could be written: that rests on F4 and F5, and the count in step S3 can change it.
High on F1: both ID forms and the repository transfer were observed directly. Medium on F4:
the search results come from one repository and one day. Medium on F7: it is a design
argument, and no code tests it yet.

An independent review attacked a first draft of this page and the plan. It showed that the
original rule is consistent, which F2 had denied, and that a named home has the mirror
problem. F2, P1, P2, P3 and the move check changed as a result.

For the second pass: high on F11 to F13, which follow from definitions and from
cyber-truss's documents read directly. Medium on F14: the rules are canonical for a member
in one set, and only cyber-truss and access through a context show a need for them. High
on the argument in F15 and medium on its value. A retraction covers only the removals a
tool made, is visible on one machine until the hub, and does not make a reading of the
record final.

An independent review then attacked the second pass. It raised seventeen objections, and
sixteen were accepted in whole or in part ([`changes.md`](changes.md)). P15 could not be
decided as first written. Its adding rule contradicted P1. A retraction could not be
matched to a written end. And cynapse is not append-only ([C39]). P12 to P15 were
rewritten, and F11, F12, F14 and F15 corrected. C30 and C31 had overstated what cyber-truss
settles. The rewritten P15 has had no review of its own.

## Strongest support

- [C21]: the owner already dropped two-ended keys in cyber-sdd, because one direction gets
  forgotten.
- [C02], [C03]: two valid IDs for one repository, and the call in use returns the old one.
- [C16]: the store's own backlinks beat search on the same issue, at no extra cost.
- [C19]: a written rule that already forbids the second end between public and private items.
- [C26]: every working either-end system names a home.
- [C31]: cyber-truss already separates adding a criterion from replacing one, and keeps an
  append-only record of each replacement. Its reason is intent, and F15's is coordination.
- [C28], [C30]: cyber-truss already uses a set by rule, and a pin that records what a set
  held at one moment.
- [C39]: cynapse already gives each entry an ID, refuses to erase its own `cynapse.*`
  entries, and has a stamp that carries an entry's ID in written text.

## Strongest counterevidence

These weigh against changing the two-ended rule.

- **A backlink in the body survives a move, and a search for the new handle does not find
  old spellings** ([C01], [C16]). After a transfer, a relation whose home is in another
  store is found only by someone who knows the old handle.
- **One call returns everything about a datum only when its relations sit on it.** With
  one home, an incoming relation from another store costs one search per store.
- **Asana search needs a paid plan** ([C18]). Without it, a relation whose home is an Asana
  task cannot be found from outside Asana.
- **One home is one point of loss.** An overwritten body ([C08]) removes the relation with
  no trace. A second end would have kept one.

P1 answers the first and third by keeping the backlink wherever it can be written, and by
letting cynapse hold a relation that no store can. It answers the fourth in part: a lost
home that has a backlink reads as disputed and waits for a decision, and a lost home with
no backlink is gone. It does not answer the second. That cost is real, and the spec should
state it.

These weigh against the second pass.

- **cynapse erases entries** ([C39]). Anyone may erase any entry outside `cynapse.*`, and
  an erased entry loses the references it carried. A retraction kept as an ordinary entry
  can be erased, and its relation then stands again.
- **A record that converges still gives a reader an answer that can change** ([C33]). The
  paper F15 cites says so of its own example: adding and deleting need no coordination,
  and checkout does.
- **cyber-truss lets criteria be removed freely between runs** ([C31]). Approval for a
  replacement is a default a team may loosen. cyber-truss shows that adding and replacing
  differ. It does not show that every removal needs a decision.

P15 answers the first by typing relation entries under `cynapse.*`. It states the second
as a limit. The third narrows what F15 may claim from cyber-truss, and F15 now says so.

## Not supported

- That the two-ended rule gives a wrong result for a pair where both ends can be written.
  No such case was shown. The case for P1 rests on the pairs where they cannot, on removal,
  and on the owner's practice.
- That search can replace backlinks everywhere. It depends on spelling, on a paid plan in
  Asana, and on the reader's access. Asana search covers a task's name and description, not
  its comments ([C18]).
- That a GitHub organization rename keeps node IDs. Only a repository transfer was observed.
- That GitHub issue fields can hold a relation end. They exist in the schema; their
  availability was not verified ([C10]).
- That an Asana `gid` survives every move inside a workspace ([C07]).
- That any consumer of cynapse needs a relation on a set applied to its members today.
  None has asked. Step S3 checks.
- That the three rules in F14 are the only ones. Counts and sums are another kind. Inherit
  has two readings where sets overlap. What a connection between two sets requires of
  pairs of members is not covered.
- That an "all" roll-up or a count is exact for a set whose member list the reader cannot
  complete (F9).
- That cynapse is an append-only store. It is one for `cynapse.*` entries only ([C39]).
- That cyber-truss settled that removing a criterion needs a decision ([C31]).
- That a retraction makes acting on a removal safe. It makes the record converge.
- That category theory adds a capability. Here it gives names and checks: the three rules
  of F14, and that a composed view is a pure function of what was fetched.
- That cyber-truss's sets work in practice. It is a design, and nothing is built ([C28]).

## Thin evidence

- [C07], and the Asana `external` field in [C12]: the documents fetched do not answer.
- [C17]: one repository; comments and indexing delay untested.
- [C20]: a survey by a subagent, with five claims reread at the source.
- The GitHub transfer test ([C01]) dates from October 2026 and could not be rerun.
- Not checked: whether `TransferredEvent` names the old repository by its current name,
  whether GitHub answers "not found" for an item the reader may not see, and whether a
  backlink GitHub made outlives the text that caused it.
- No count exists of how often a second write fails in the owner's own workflows.
- [C35], [C37]: secondary references. The papers they cite were not read. [C34]: a survey
  by the original authors; their 2011 report could not be fetched.
- How Asana combines access for a task in several projects was not checked.
- [C33], [C38]: the second review read the paper's body and three sections of the standard
  as excerpts a fetch tool returned, not as full text.
- The rewritten P15 has had no review. Whether cynapse's code lets a consumer write an
  entry typed under `cynapse.*` was not checked.
- Whether a stamp in a written end survives a person's edit and a transfer is not known.
  Step S3 tests it.

## Recheck triggers

- Step S3 in `plan.md` returns its numbers on search spelling, transfer, lost updates and
  the count of existing cross-references.
- GitHub retires the old ID form, or documents what a transfer does to a node ID.
- The cynapse hub is designed: aliases and relations held in cynapse stop being local to
  one machine, and access to a channel has to follow access to its datum.
- cyber-truss needs a run replayed from the repository alone, or declares a connection
  across repositories.
- Step S3 returns which relations on a set its readers apply to the members.
- cyber-truss builds its sets, pins or join, and they behave differently from the design.
- cynapse changes who may erase an entry, or adds sync, so that a delete travels between
  machines ([C39]).

[C01]: evidence.md#claim-c01
[C02]: evidence.md#claim-c02
[C03]: evidence.md#claim-c03
[C04]: evidence.md#claim-c04
[C05]: evidence.md#claim-c05
[C06]: evidence.md#claim-c06
[C07]: evidence.md#claim-c07
[C08]: evidence.md#claim-c08
[C10]: evidence.md#claim-c10
[C11]: evidence.md#claim-c11
[C12]: evidence.md#claim-c12
[C13]: evidence.md#claim-c13
[C14]: evidence.md#claim-c14
[C15]: evidence.md#claim-c15
[C16]: evidence.md#claim-c16
[C17]: evidence.md#claim-c17
[C18]: evidence.md#claim-c18
[C19]: evidence.md#claim-c19
[C20]: evidence.md#claim-c20
[C21]: evidence.md#claim-c21
[C22]: evidence.md#claim-c22
[C23]: evidence.md#claim-c23
[C24]: evidence.md#claim-c24
[C25]: evidence.md#claim-c25
[C26]: evidence.md#claim-c26
[C27]: evidence.md#claim-c27
[C28]: evidence.md#claim-c28
[C29]: evidence.md#claim-c29
[C30]: evidence.md#claim-c30
[C31]: evidence.md#claim-c31
[C32]: evidence.md#claim-c32
[C33]: evidence.md#claim-c33
[C34]: evidence.md#claim-c34
[C35]: evidence.md#claim-c35
[C36]: evidence.md#claim-c36
[C37]: evidence.md#claim-c37
[C38]: evidence.md#claim-c38
[C39]: evidence.md#claim-c39
