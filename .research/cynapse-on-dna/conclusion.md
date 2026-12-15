# Building cynapse on DNA: feasibility

## Last updated

December 2026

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

## Reference material

### The spec's rules, one by one

| Rule in `spec.md` | Verdict | Finding | Proposal |
| --- | --- | --- | --- |
| A datum holds only information about itself | Keep | | |
| Relations are first-class; one that carries information is a datum | Keep | | |
| Hierarchy is a view | Keep | | |
| One type from the owner, perceived types from consumers | Keep; say where a perceived type is stored | | P7 |
| Identity is store plus native ID; a move adds an alias | Keep; a reference also holds a handle; one ID form per store | F1 | P2, P3 |
| A relation is recorded on both ends; either end is enough | Change: name a home; the second end becomes an optional backlink | F2 to F5 | P1 |
| Write through, keep no copy; views are never stored | Reword | F6 | P4 |
| Where a store lacks a capability, another store holds the fact | Keep; cynapse holds relations no store can | F5 | P1 |
| A datum lives in exactly one context | Reword | F9 | P8 |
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

## Strongest support

- [C21]: the owner already dropped two-ended keys in cyber-sdd, because one direction gets
  forgotten.
- [C02], [C03]: two valid IDs for one repository, and the call in use returns the old one.
- [C16]: the store's own backlinks beat search on the same issue, at no extra cost.
- [C19]: a written rule that already forbids the second end between public and private items.
- [C26]: every working either-end system names a home.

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

## Thin evidence

- [C07], and the Asana `external` field in [C12]: the documents fetched do not answer.
- [C17]: one repository; comments and indexing delay untested.
- [C20]: a survey by a subagent, with five claims reread at the source.
- The GitHub transfer test ([C01]) dates from October 2026 and could not be rerun.
- Not checked: whether `TransferredEvent` names the old repository by its current name,
  whether GitHub answers "not found" for an item the reader may not see, and whether a
  backlink GitHub made outlives the text that caused it.
- No count exists of how often a second write fails in the owner's own workflows.

## Recheck triggers

- Step S3 in `plan.md` returns its numbers on search spelling, transfer, lost updates and
  the count of existing cross-references.
- GitHub retires the old ID form, or documents what a transfer does to a node ID.
- The cynapse hub is designed: aliases and relations held in cynapse stop being local to
  one machine, and access to a channel has to follow access to its datum.
- cyber-truss needs a run replayed from the repository alone, or declares a connection
  across repositories.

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
