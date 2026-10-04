# DNA specification

Draft, October 2026. This supersedes the 2014 notes in [`archive/internal/`](archive/internal/).
The sections below say where a 2014 question is now answered.

## What DNA is

DNA is an architecture for information that is highly connected. Its unit is the
**datum**: a structure with an identity, a type, and relations to other datums. DNA says
how datums are identified, related, typed and viewed. It does not say where they are
stored.

A datum is a concept, and a store **materializes** it. A GitHub issue with frontmatter and
labels, an Asana task with custom fields, a Linear issue and a SQLite row are all
materializations of datums. So are a type of file in a repository, a group of such types,
and the relation between two of them, wherever they are declared. Any store that can
carry a datum and some metadata about it can implement DNA, and a single network of datums
can span several stores at once.

## Principles

1. **A datum holds information about itself, and nothing more.** Information that
   belongs to two or more datums belongs to a relation between them.
2. **Relations are first-class.** They are recorded explicitly, never inferred from
   where something happens to be stored.
3. **Hierarchy is a viewpoint, not identity.** Parent and child, folder and file, epic and
   story are relations seen from one side. No datum's identity derives from its place in
   a hierarchy.
4. **A datum's type comes from its owner, and consumers add their own.** What a datum
   *is* is decided by the store that owns it. What it is *to someone* is that someone's
   to record.
5. **Each fact has one home.** A fact is written in exactly one place. A copy can drift
   the moment the original is changed by someone who never sees the copy.

## Terms

| Term | Meaning |
| --- | --- |
| Datum | The structural unit: something with an identity, a type, and relations. |
| Materialization | A datum as one store holds it: an issue, a task, a row. |
| Store | A system that materializes datums: GitHub, Asana, Linear, a database. |
| Relation | A named link between datums. |
| Type | What a datum is, as the owning store defines it. |
| Perceived type | What a datum is to one consumer. |
| View | A way of looking at a set of datums: a tree, an ordered list, a rendering. |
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

The 2014 notes rejected identity derived from a hierarchy (a namespace, a path, a URL)
because a hierarchy is one viewpoint. That rejection stands. They also considered content
IDs, as in git, to repair links broken by splitting and merging. Those are no longer
needed, because a split keeps the original datum (see "Splitting and merging").

## Relations

- **A relation is recorded on both ends,** each in its own datum's store: a frontmatter
  key, a label, a custom field. The two ends form a doubly linked list.
- **Either end is enough.** Writing the two ends is not atomic, and either can be edited
  from outside. A reader treats a relation as present if either end records it. The
  second end exists to make lookup cheap, not to make the relation consistent.
- **Each end names the relation from its own side.** "written by" and "author of";
  "has" and "a book of"; "closes" and "closed by".
- **A relation that carries information is itself a datum.** A changeset relates a user
  to a set of files and carries a description of why. A split carries the reason it was
  made. Such a relation is a datum in some store, and each end refers to it.
- **A relation can cross stores.** A GitHub issue can be split into an Asana task. Each end
  is written in its own store.

## Types

Each datum has **one type, from its owning store** (`gh.issue`, `asana.task`), and **any
number of perceived types, each from a consumer** (an agent workflow perceives a
`gh.issue` as its mission). This settles the 2014 question of single versus multiple
inheritance. Inheritance belongs to the owner's type. Every other classification is a
perceived type.

The 2014 notes left open a concrete definition separating the two. Here it is:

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

## Views

A hierarchy, an ordered list and an unordered group are all **views**. A group is a datum
related to its members, and the order of its members is a view over those relations. This
replaces the 2014 `_asGroup` structure.

A **rendering view** picks how a datum is displayed. It is chosen by type or perceived
type, and named by namespace, such as `note.markdown.github`. A saved view keeps its
settings, so a customised view can become a type's default.

## Context

A context is the unit of access control. In practice it is whatever the store controls
access by: a repository, a project, a channel. A datum may appear in views across
contexts, but it lives in exactly one.

## Splitting and merging

People write coarse datums first and refine them later. A "travel" note grows into
itineraries, bookings and research, and a story plot splits into scenes.

- **Splitting** creates new datums and relates them back to the original (`split into`
  and `split from`). The original keeps its identity, and nothing moves.
- **Merging** relates the duplicate to the datum that replaces it (`superseded by`), and
  marks the duplicate's state so readers follow the relation.

Splitting a repository works the same way: the original still records what was split out,
as git subtree does.

## Implementing DNA in a store

- **Write through, keep no copy.** When a tool writes metadata into a store, that store
  owns the fact from then on.
- **Read from the source.** A consumer reads a datum from its owning store. A view across
  stores is composed when it is read and never stored.
- **Where a store lacks a capability, another store holds that fact for it.** GitHub
  comments can be edited and deleted and carry no order, so an ordered, immutable
  conversation about an issue lives in a store that guarantees order.
- **How a relation is spelled in each store is a convention of that store.** It is a
  frontmatter key in a GitHub issue body or a custom field in Asana.

## Implementations

- [cynapse](https://github.com/cyberuni/cynapse) implements DNA for communication between
  agents. Its channels are conversations keyed by the datum they are about. See its
  ADR-0010 to ADR-0012.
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
