# Plan: revise DNA where it does not hold, then build cynapse on it

Proposal, December 2026. Nothing here is adopted. The findings (F1 to F15) are in
[`conclusion.md`](conclusion.md) and the evidence (C01 to C38) in
[`evidence.md`](evidence.md).

The plan has three parts: changes to the spec (P1 to P16), the shape cynapse takes on the
revised spec, and the steps (S1 to S11). Each proposal that is costly to undo says what
would show it wrong.

## Part 1: proposed changes to the spec

Unchanged: a datum holds only information about itself, relations are first-class,
hierarchy is a view, one type from the owner, and the rules for splitting and merging.

### P1 Name a home for each relation, and stop requiring the second end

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

Replaces "keep no copy" and "never stored".

Each fact has one home. Any other place that states the fact is a **derived copy**. A
derived copy names its home, can be rebuilt from it, and is never edited as the truth.
Backlinks, a handle kept beside an ID, a child list in an epic's body, a lock file and a
cache are all derived copies.

**Why:** F6.

**Wrong if:** people edit a derived copy and expect the edit to count. Then each copy needs
a visible mark, or the copy has to go.

### P5 A relation's home goes where it may be written and read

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

A perceived type's home is in a store the consumer writes. Nothing is written on the datum.
In cynapse the home is the datum's channel: one record for each consumer.

### P8 A context is whatever the store controls access by

Drop "a datum lives in exactly one". An Asana task can sit in several projects (F9).

### P9 A store with no native ID gets one

Either the datum carries a minted ID in its own text (frontmatter in a Markdown file), or
a store that owns addressing registers one. cynapse already registers an address for a
folder.

### P10 Semantic uniqueness is a step

Before creating a datum, look for one that already means the same thing. When a duplicate
is found later, relate it with `superseded-by`. This answers the spec's first open
question as a practice, not as a property the system enforces. **Why:** F8.

### Second pass: sets and their algebra

P11 to P16 come from reading the spec with set theory, order theory, category theory and
functional programming (F11 to F15). P15 is costly to undo. The others are wording or data.

### P11 Add membership to the core vocabulary

Add `member-of` / `has-member` beside `part-of` / `has-part`.

Part-of is transitive: a sub-issue of a sub-issue is part of the epic. Membership is not:
an issue in a milestone that a roadmap lists is not a milestone on the roadmap. Each
binding maps both names. In GitHub a sub-issue is `part-of`, and a label, a milestone and
a project item are `member-of`.

Where a set needs the members of its member sets, it takes the union, and says so.
cyber-truss does this when it pins a set over its files ([C30](evidence.md#claim-c30)).

**Why:** F13.

### P12 A set has one of three kinds

| Kind | Membership's home | Identity |
| --- | --- | --- |
| By list | one relation for each member, placed by P1 and P5 | the set's own ID; it stays the same set as members come and go |
| By rule | the rule, stated in one place; the member list is a derived copy (P4) | the place that states the rule, and the set's name there |
| Frozen | the snapshot | a hash of the members; a change makes a new set |

The spec's "a group is a datum related to its members" is a set by list. The other two
are new to the spec.

- Reword principle 2: a relation is recorded explicitly, or follows from a rule that is
  recorded explicitly. Nothing is inferred from a location by convention alone.
- A set by rule lives inside one context, where its rule can be found.
- A frozen set is how a membership is kept as it was: a release, a pin, the files of one
  change. The content IDs the 2014 notes considered fit here, and nowhere else.

**Why:** F11.

**Wrong if:** sets by rule spread across contexts, so that finding the sets a datum
belongs to means reading rules in places nobody listed.

### P13 The vocabulary declares each relation's algebra

Each relation type carries, as data in the contract:

- its inverse (P6), and whether it is symmetric, transitive, or held at most once, as
  OWL 2 declares them ([C38](evidence.md#claim-c38));
- its **chains**. A chain says: if a relates to b by one relation, and b to c by a second,
  then a relates to c by a third.

Three chains cover what a relation on a set can mean for a member:

| Pattern | Chain | Reads as |
| --- | --- | --- |
| transitive | `part-of`, then `part-of`, gives `part-of` | a part of a part is a part |
| inherit | `member-of` or `part-of`, then r, gives r | what holds for the set holds for each member |
| any | `has-member` or `has-part`, then r, gives r | the set has it if some member has it |

A **roll-up** needs every member, or counts them: "done when all are done", "three of
five closed". It is a fold. Its operation must give the same answer in any order, so that
parts fetched from several stores combine. A member the reader cannot reach makes an "all"
roll-up unknown, not false.

Rules for chains:

- No relation has a chain unless the vocabulary gives it one. A relation on a set is
  about the set.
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

A datum in two sets inherits from both. The results combine by union, in any order. Two
inherited facts that contradict each other are a **conflict**, and only a recorded
decision resolves it. These are cyber-truss's terms and its rule
([C31](evidence.md#claim-c31)), applied to every membership.

For access, this extends P8: a binding states whether a datum in several contexts is
readable through any one of them, or only through all.

**Why:** F12, F15.

### P15 Adding is a join; removing is a recorded decision

Refines P1. Costly to undo once cynapse writes entries in this form.

- **Adding.** An assertion may be written at the home, as a backlink, or in cynapse, in
  any order. Assertions combine by union.
- **Removing.** A removal counts only when it is recorded. Remove the relation at its
  home (P1). Where an append-only store is at hand, also record a **retraction** there
  that names the assertion it removes. cynapse is such a store.
- **Reading.** A backlink whose home no longer states the relation is disputed (P1). If a
  retraction is on record, the dispute is settled: remove the backlink. If none is, the
  home was lost, or a person removed it by hand.

A relation whose home is in cynapse is a set of assertion and retraction entries. Its
state depends on which entries exist, and not on their order. An assertion stands unless a
retraction names it, so a relation removed and added again stands.

**Limits.** A removal a person makes by editing text leaves no retraction. A retraction
is visible on one machine until the hub exists.

**Why:** F15, and the disputed state in P1. Work that only adds needs no coordinator
([C33](evidence.md#claim-c33)), and a record that only grows merges by a join
([C34](evidence.md#claim-c34)).

**Wrong if:** agents remove relations so rarely that the record is never read. Then the
retraction is a cost on every removal for nothing.

### P16 Describe store, type and context as memberships

Store, the owner's type, context, perceived type and group are all memberships (F12).
They differ in two properties: whether a datum has exactly one, and who keeps it. A type
is a membership that also promises what its members carry.

The spec keeps its words. It gains one sentence for each, and one mechanism to implement.

**Wrong if:** a consumer needs a type to guarantee a shape that no set could, such as a
field every member must have. Then type stays a separate concept.

## Part 2: cynapse on the revised spec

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
| A GitHub issue and an Asana task | a line in the Asana task's description (the private side) | Asana search on a paid plan, which covers name and description; else the `cynapse.published` entry on the issue's channel |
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
   lists it among the subjects still to fetch.
4. **A relation held in cynapse is a set of entries** (P15): an assertion entry, and a
   retraction entry that names it. cynapse entries are already immutable and carry an ID,
   so the assertion's ID is the name a retraction uses. Two machines' entries then merge
   by union when the hub exists, with nothing to reconcile.

A set can be the subject of a channel. A set by list has a native ID and works today. A
set by rule needs a minted key (P9): the ID of the context that states the rule, and the
set's name there. A frozen set's key is its hash. None of this is built until a consumer
needs a channel about a set.

### Costly to undo, cheap to revisit

Costly to undo: the ID form (P3), the reference form (P2), a named home (P1), that
cynapse holds some relations, and the form of an assertion and a retraction entry (P15).
Channel IDs, written ends and entries carry these.

Cheap to revisit: relation names, the relation line's spelling, which side holds a given
relation, when a backlink is written, the shape of a report, and every chain and roll-up
in the vocabulary (P13), because they are data.

## Part 3: steps

Each step names what it produces. S1 and S2 come first because they are costly to undo.

| Step | What | Produces | Depends on |
| --- | --- | --- | --- |
| S1 | Decide P1 to P4 and P15 in a design session. Decide P11 to P14 and P16 before S6. | Edits to `spec.md`. A cynapse ADR that amends ADR-0010, ADR-0011 and ADR-0012 as the table above says. | |
| S2 | Pin the GitHub ID form (P3). Change cyberlegion's `repoSubject` to request it. On a channel already keyed by the old form, add the new form as an alias. Add the pattern check. | One channel for `unional/type-plus` from either form, and an error when a new channel is asked for with the old form. | |
| S3 | Measure five things (below). Four of them write to scratch issues and tasks. | Evidence entries with numbers. | |
| S4 | Make a reference `{ store, nativeId, handle }` in cynapse. Create a work channel from a datum document. Add the move check. | A transferred issue opened from its new reference returns its old channel. | S1 |
| S5 | Record perceived types on a channel, one for each consumer. Closes [cynapse#76](https://github.com/spikyuni/cynapse/issues/76). | Two consumers open one subject and each reads its own type. | S1 |
| S6 | Publish the contract as data in this repository: JSON Schema for the datum document, the relation line's grammar, the core vocabulary with each relation's algebra (P11, P13), the binding interface, and fixtures. | A schema and fixtures a binding can be checked against. | S1, S3 |
| S7 | Build `compose` in cynapse, as a library function and a CLI command. It applies chains and computes roll-ups (P13, P14). | Relation states, derived relations with their routes, roll-ups, and next fetches, from fixture documents. | S6 |
| S8 | Write the bindings for GitHub and Asana: `Resolve`, `Find`, `Assert`, `Retract`, `Backlink`, `Moved`. | Each binding's fixtures pass. An agent relates a GitHub issue and an Asana task, and finds the relation from both sides. | S6 |
| S9 | Let cynapse hold a relation on a channel as assertion and retraction entries (P15), with a query by target. First consumer: cyberfleet's blocking link ([C22](evidence.md#claim-c22)). | A blocking link no tracker can hold, read from both sides on one machine. Removed and added again, it stands. | S1 |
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
   the browser. Record what is lost. Repeat with the line in a comment.
4. **Count.** Count the cross-references in three active repositories by kind: a link the
   store keeps, one written end, two written ends, across stores. This shows how many
   relations need a written end at all, and how many could carry both. It is the test P1
   names under "wrong if".
5. **Sets in use.** In the same repositories, list the sets: labels, milestones, projects,
   epics, artifact-sets. For each, note which relations on the set its readers apply to
   the members. It is the test P13 names under "wrong if". This one only reads.

## cyber-truss

Keep cyber-truss off DNA as a dependency for now. Inside one repository it already fits
the revised spec: each connection lives once, in one list (P1, kind 3), and the lock file
is a derived copy (P4).

With P11 to P15 its model maps onto DNA part for part.

| cyber-truss | In DNA |
| --- | --- |
| An artifact: a type of file, named by a glob | a set by rule (P12) |
| An artifact-set | the union of its artifacts, declared by list (P11, P12) |
| A pin | a frozen set (P12) |
| A connection, and what must hold across it | a relation that carries information, so a datum (the spec, unchanged) |
| Lifting a diff; a set that conforms | the "any" pattern and an "all" roll-up (P13) |
| The join of criteria, a conflict, a replacement | P14 and P15 |

Here DNA takes from cyber-truss. cyber-truss settled the join, the conflict and the
replacement for criteria ([C31](evidence.md#claim-c31)). P14 and P15 apply the same three
to memberships and relations.

[cyber-truss#36](https://github.com/cyberuni/cyber-truss/issues/36) makes three proposals.
After S1 they read as follows.

1. **Record each connection on both ends, across repositories.** Do not require it. The
   issue's own "wrong if" is the common case: a consumer cannot write to a third-party
   producer. Under P1 the consumer's declaration is the home. A producer the consumer may
   write to can carry a backlink. Any other producer finds inbound connections by search,
   or through a relation held on its address channel in cynapse. Under P15 a producer
   may also assert the connection, and the two assertions combine. Removing it is done at
   the home.
2. **Keep a run's ledger on a cynapse work channel.** This does not depend on any open part
   of DNA. It needs S5, and it needs the issue's own question answered: whether a run must
   replay from the repository alone.
3. **Give sets DNA identities.** Wait. Inside the repository the set name is the only
   reference, in one file. Give a set a minted ID (P9) when something outside the
   repository first refers to it. P12 gives its form: the repository's ID and the set's
   name.

The spec lists cyber-truss under Implementations. Until one of these is built, "design
that maps onto DNA" is the accurate wording.

## Questions for the owner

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
- **Q7** Record retractions in cynapse (P15)? Recommendation: yes. It sets the form of an
  entry in S9, and that form is costly to change later.
- **Q8** Allow sets by rule in DNA (P12), or leave them to cyber-truss? Recommendation:
  allow them, inside one context.
