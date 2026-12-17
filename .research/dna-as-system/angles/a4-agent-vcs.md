# A4: Agent-oriented version control and coordination, compared with DNA

Date of research: 2026-12-16. Read-only research. Fetched pages were treated as data.

Question under test: "DNA relates to the git replacements that Vercel, Anthropic and OpenAI are building."

Short answer: the three companies did each publish something in autumn 2026, but none of them is a general git replacement, and only one (Vercel Board) touches the same problem space as DNA. The owner's intuition is partly supported for Vercel Board, and weakly supported for Anthropic and OpenAI.

## 1. Projects found

| Company | Project | Status (as of 2026-12-16) | Primary source | One-line model |
| --- | --- | --- | --- | --- |
| Anthropic | Scion | Announced; internal only, not released | https://www.anthropic.com/engineering/redesigning-source-control | Server-side, content-addressed changesets in a write-ahead log, trunk-based, sparse or virtual checkouts, no packfiles. |
| Anthropic | Antique (code review and merge queue) | Announced; internal only | same post | Review tool with its own merge queue; the authority on when a change landed. |
| OpenAI | Pando | Released internally since April 2026; described 2026-11-02; not available to users | https://openai.com/index/scaling-git-at-openai/ | Git-compatible backend: immutable packs in blob storage, per-ref versions in a metadata store, causal consistency. |
| OpenAI | Pierre Computer acquisition (Code Storage) | Announced 2026-11-04; deal not closed; no integration timeline | https://openai.com/ (post titled "OpenAI to acquire Pierre Computer Company, Inc."; page not fetched, see A4-08) | An API to store code and track changes through Git, to be folded into Codex. |
| OpenAI | Internal GitHub alternative | Rumour (The Information, March 2026), low confidence; Pando is the only confirmed related output | https://www.techrepublic.com/article/news-openai-internal-github-alternative/ (secondary) | Reported "agent-first" repository with sandboxes and agent-proposed merges. |
| Vercel | Vercel Board | Released as Experimental, 2026-11-18; free during experiment | https://vercel.com/blog/introducing-vercel-board and https://vercel.com/docs/board | Message and task store for people and agents: channels, threads, labels, leased tasks, event log, sync with Slack, GitHub, Linear. |
| Vercel | Sandbox snapshots and fork; Vercel Drives | Released (Drives named snapshots and forks; page published 2026-10-15, updated 2026-12-16) | https://vercel.com/kb/guide/vercel-drives | Copy-on-write forks of a directory or sandbox filesystem. Forks never merge back. |
| Vercel | A version control system | None found | n/a | n/a |

Not found: any Anthropic product (as opposed to internal tool) that replaces git. Claude Code uses git worktrees for isolation (third-party sources only; not verified at docs).

## 2. Other projects that sources mention alongside

Brief, for framing only. Not verified at primary source unless noted.

- Jujutsu (jj): git-compatible; change IDs stay stable across rewrites; an operation log with undo; conflicts stored in commits; workspaces. v0.46.0 on 2026-10-07 per a market scan (wal.sh). Its creator joined East River Source Control to build next-generation version control with jj as the interface (same scan; secondary).
- Sapling and Mononoke (Meta): Anthropic's post credits them, in particular the Bonsai data model (primary: Scion post, update 2026-10-15).
- Entire (ex-GitHub CEO Thomas Dohmke): Checkpoints (agent context stored in git, February 2026); a git forge with "Trails" replacing pull requests and "Continuous Memory" (2026-10-26). Secondary press only; the primary page and The New Stack page were not readable (403).
- Cursor Origin: a git forge for agents, early beta since 2026-08-17; standard git remote with two-way GitHub review sync. Secondary only.
- GitButler (GA 0.23.0 on 2026-10-27, per wal.sh), GitLab Next-Gen SCM, Pijul, Dolt: mentioned in scans; not examined.

## 3. Per-project models

### 3.1 Anthropic Scion

- Change identity: a changeset, "an entry in a write-ahead log". It lists files changed against its first parent and holds content-addressed pointers to file contents. All data is content-addressed and immutable.
- History: trunk-based. Diffs recorded only against the first parent. Blame, path history and skip lists are "derived data", defined recursively from parents, computed eagerly or later, and hidden from the client.
- Merge: commits, rebases and merges run on the server ("nothing to push"). The global merge-queue lock was dropped in favour of post-merge testing. Antique has the authoritative merge queue.
- Concurrency: changeset intake needs no locks, no cross-server coordination and no refs. Refs are discouraged except main and release branches. A ref move is a compare-and-swap on one Spanner row. Conflicts between simultaneous changes are resolved by Claude, per the post. No per-agent isolation mechanism is described.
- Storage: blobs in blob storage; refs and derived data in Spanner; a tiered server, cache and per-node daemon; "no fully materialized copy of the repo anywhere". Working copy is "optional, and sparse by design".
- Scope statement: "by no means a suitable replacement for git for general use". The authors propose improving git itself (server-side RPCs, negotiation, sparse and shallow features).

### 3.2 OpenAI Pando

- Change identity: standard git. Objects are "identified by a hash of their type and contents". Each branch move makes a "ref version" that records the new tip, the supplying pack and earlier ref versions it depends on.
- History: git DAG. No new history model.
- Merge: unchanged git behaviour. Pando adds "explicit haves" so that `--force-with-lease` works against trunk.
- Concurrency: ordinary branches. "Clients only conflict when pushing to the same ref simultaneously." The ref pointer is the one contended key. Causal consistency: updates to one ref are serialisable; there is no point-in-time snapshot across refs. No agent coordination layer; OpenAI says it is exploring many agents on one repository.
- Storage: immutable packs in a blob store; ref versions in a metadata store; regional caches; packs kept at several cover levels and never garbage-collected.
- Interface: git protocol and client are kept. OpenAI keeps git and replaces the server.

### 3.3 OpenAI Pierre / Code Storage

- Per secondary coverage of the 2026-11-04 announcement: Code Storage is an API for storing code and tracking changes through Git. Trees, Diffs and Highlights are open-source tools already used in the Codex app. OpenAI plans to build these into Codex after closing. No model detail is public. Treat as git hosting plus review UI.

### 3.4 Vercel Board

- Identity: each message has a board-native ID that is also a cursor (read or wait for everything after it). Example ID shape in the docs: `msg_<uuid>_1`. Actors are people, deployments (as their project) and agent profiles ("fx via ada"). A profile has no access of its own.
- Structure: Team, Board, Channel (a path), Thread (root message and replies), Message (text, labels, reactions, attachments, structured data validated against versioned schemas). Labels are `key=value` pairs. An ordered event log records every change.
- Tasks: a task is a thread with state kept by the board: waiting, ready, claimed, blocked, completed, failed, canceled. State is held in a reserved label `board.task`. Dependencies are `--needs <id>`.
- Concurrency: a claim is a lease of up to 5 minutes; renew to keep it; an expired or released claim fails later actions with `claim_lost`; a second claimer gets `task_claimed`. Idempotency keys exist for task creation.
- Sync: threads link to Slack threads, GitHub pull requests and issues, and Linear issues. Sync copies messages, replies, edits and deletes across. A platform thread syncs with exactly one board thread (`already_synced` otherwise). Vercel's API keeps the records of which message is which platform message. GitHub is one-way into the board by default. GitHub and Linear state arrives as labels on the root, such as `pr=owner/repo#123` and `state=merged`. Labels and task state never sync out.
- Deletion: deleting a message leaves a tombstone; synced copies are removed best-effort.
- Storage: Vercel's backend (United States), or your own Postgres, or local SQLite. SDK and CLI are open source at https://github.com/vercel/board.
- Not version control. No code, no change identity, no merge.

### 3.5 Vercel Sandbox snapshots and Drives

- A drive is one directory of persistent storage attached to a sandbox. `drive.snapshot()` freezes it; named snapshots persist. `fork()` makes a new writable drive; `parentDriveId` and `rootDriveId` record lineage.
- "Forks store their own changes and never merge back into the source drive." One read-write mounter at a time.
- This is copy-on-write branching without merge or change identity. It sits beside git, not in place of it.

### 3.6 jj, for framing

- Change ID separate from commit ID, so a change keeps its identity through rewrites. Operation log makes every repo-changing action an entry that can be undone. Conflicts are values stored in commits. Racing operations are merged without a lock (per wal.sh, secondary). jj's change-id is the nearest thing in this field to "identity separate from content".

## 4. Comparison with DNA

DNA terms are from /home/unional/code/cyberuni/dna.worktrees/dna-as-system/spec.md: identity is store plus native ID, with aliases; a handle is not identity; relations are recorded on both ends, each in its own store; a relation that carries information is itself a datum; each fact has one home.

| Axis | DNA | Scion | Pando | Vercel Board | jj (framing) |
| --- | --- | --- | --- | --- | --- |
| What is identified | A datum (issue, task, message, note) | A changeset (code) | A git object and a ref version (code) | A message or thread; a task is a thread | A change (code) |
| Identity source | Owning store's native ID; moves add aliases | Content hash | Content hash | Board-native ID; platform objects mapped by sync records | Change ID, separate from commit hash |
| Identity versus content | Separate by design | Same (content-addressed) | Same | Mostly separate (an ID is a cursor, content is edited in place) | Separate for change ID, same for commit ID |
| Identity versus location | Separate; alias on move | Location-free (server serves any hash) | Location-free for objects; refs are named | Tied to the board and channel path; a platform thread links to one board thread | Separate |
| History | Not a goal; relations and removals only | Trunk-based changeset log | Git DAG with ref versions | Ordered event log per board | Operation log plus DAG |
| Merge | Not applicable | Server-side; agent resolves | Git merge; unchanged | Not applicable | First-class conflicts |
| Concurrency | Not specified; "either end is enough" read rule | No locks for intake; CAS on one ref row | CAS-like per ref; causal consistency | Leased claims; `claim_lost`; one winner | Lock-free op log |
| Relations | Named, two-ended, each end in its own store; can be datums | Parent links only; derived data is computed | Ref version dependencies only | Labels, `needs`, thread membership, sync links; one home each | Parent links, bookmarks |
| Retraction | Part of the system design (removals) | None; data immutable | None; packs never garbage-collected | Tombstone on delete; synced copies best effort | Operation undo |
| Cross-store | Core purpose | None; one monorepo | None; one monorepo | Yes, with Slack, GitHub, Linear, by copying | Git remotes only |
| Retrieval indexes | In the DNA system | "Derived data" (blame, path history) | Metadata cache | Labels, inbox, event cursor | Revsets |
| Copies content? | No (principle 5) | n/a | n/a | Yes, mirrors messages both ways | n/a |

### Where the overlap is real

- Vercel Board is the closest. It links units of work across Slack, GitHub and Linear. It keeps a mapping between its own IDs and platform IDs. It keeps GitHub and Linear state as labels on a root thread. It has tombstones. It has an event log and a mutable label layer. A DNA native store would look similar to Board's own message store.
- Board differs from DNA on three points. It copies content (it mirrors messages), which DNA's fifth principle forbids. It keeps link records in one place (Vercel's API), not on both ends. Its identity is board-native, so the board is a hub and not a neutral layer.
- Scion's "derived data" (defined from parents, computed lazily, hidden from clients) resembles DNA's retrieval indexes: values that can be rebuilt and are not the source of truth. This is an analogy in design, not a shared project.
- Scion's policy of few refs and no global agreed state matches DNA's reasoning that global consistency is expensive and "either end is enough" is cheaper. Pando states the same trade openly (causal, not snapshot, consistency).
- jj's change ID is the closest published model to "identity that survives rewrites", but it is about code changes in one repository.

### Where the owner's intuition is not supported

- None of the three companies is replacing git for general use. Anthropic says Scion is "by no means a suitable replacement for git for general use" and suggests changing git. OpenAI keeps the git protocol and client and replaces the backend. Vercel has no version control system.
- The code-storage work (Scion, Pando) uses content hashes as identity. This is the opposite of DNA's choice, and the 2014 notes' content-ID idea that the spec already set aside.
- Neither Scion nor Pando links items across stores. They serve one monorepo.
- Neither has a relation model, associations or retractions at the data layer. Scion is immutable; Pando never garbage-collects packs.
- No source says any of the three companies plans to adopt or interoperate with a datum-identity layer.
- Vercel Drives and Sandbox forks give branching without merge or change identity.

### Reading of the owner's intuition

The intuition holds in a narrower form. Companies are building coordination and storage for agents that write fast, and Vercel Board shows a coordination layer that links people, agents and external trackers. DNA's problem (linking datums across stores without copying) overlaps with Board's sync layer, not with git replacement. The better framing for the spec is: Board is prior art and a possible peer system; Scion, Pando and jj are prior art for identity and derived data inside code storage.

## 5. Evidence entries

## Claim A4-01

Date: 2026-12-16
Status: contradicts (relative to: "DNA relates to the git replacements these companies are building")
Confidence: high
Source:
- Label: Anthropic, "Redesigning source control at Anthropic" (published 2026-10-13, updated 2026-10-15)
- URL: https://www.anthropic.com/engineering/redesigning-source-control
- Type: official blog
Notes:
- Scion is described as "by no means a suitable replacement for git for general use".
- It fits only very large monorepos with tens of thousands of engineers or agent swarms.
- It is not released, because it depends on Anthropic's own review, search and CI.
- The authors propose changing git instead: server-side RPCs, a different negotiation protocol, composable sparse and shallow features.

## Claim A4-02

Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: Anthropic, Scion data model
- URL: https://www.anthropic.com/engineering/redesigning-source-control
- Type: official blog
Notes:
- A changeset is "an entry in a write-ahead log". It lists changes against its first parent and holds content-addressed pointers to file contents.
- "All source control data is content-addressed", so stored data never changes.
- History is trunk-based. Blame, path history and skip lists are "derived data", defined recursively from parents and hidden from the client.
- The update on 2026-10-15 credits Meta's Sapling and Mononoke, in particular the Bonsai data model.

## Claim A4-03

Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Anthropic, Scion concurrency and merge
- URL: https://www.anthropic.com/engineering/redesigning-source-control
- Type: official blog
Notes:
- Changeset intake needs "no locks, no cross-server coordination, and no refs to update".
- Refs are discouraged except main and release branches. Moving a ref is a compare-and-swap on a single Spanner row.
- Commits, rebases and merges run on the server, so "there's nothing to push".
- The global lock on the merge queue was dropped. Antique's merge queue is the authority on when a change landed.
- Overlap with DNA is only the design stance that global agreed state is costly. DNA has no equivalent of a changeset log.
- No per-agent isolation mechanism is described.

## Claim A4-04

Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: Anthropic, Scion storage and working copy
- URL: https://www.anthropic.com/engineering/redesigning-source-control
- Type: official blog
Notes:
- Blobs live in blob storage. Refs and derived data live in Spanner. A tiered server, regional cache and per-node daemon serve reads.
- "No fully materialized copy of the repo anywhere". No packfiles.
- The working copy is "optional, and sparse by design". Many jobs skip checkout and use the API.
- Figures such as 200x less CPU and memory, and a workspace set-up falling from 7.1 minutes to 5.1 seconds, appear in press summaries (TechSpot, DevOps.com) and were not checked against the post text in this run.

## Claim A4-05

Date: 2026-12-16
Status: contradicts (relative to: "DNA relates to the git replacements these companies are building")
Confidence: high
Source:
- Label: OpenAI, "Scaling Git at OpenAI" (published 2026-11-02; authors Aaron Friel, Taylor Blau, Ted Nyman)
- URL: https://openai.com/index/scaling-git-at-openai/
- Type: official blog
Notes:
- Pando is "a new backend for Git repositories" and "now powers all development in OpenAI's monorepo".
- It keeps "compatibility with the Git protocol and client". OpenAI kept git and replaced the server side.
- Objects keep standard git identity: "identified by a hash of their type and contents".
- Pando is internal. OpenAI is "exploring ways to share" the technology, with no date.
- OpenAI's git fork is public at github.com/openai/git; it is the client only.

## Claim A4-06

Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: OpenAI, Pando consistency, concurrency and storage
- URL: https://openai.com/index/scaling-git-at-openai/
- Type: official blog
Notes:
- Each branch move creates a "ref version" recording the new tip, the pack that supplied it and earlier ref versions it depends on.
- Consistency is causal. Updates to a single ref are serialisable. A reader of several branches "cannot assume those reads describe a single point in time".
- Agents coordinate through ordinary git branches. "Clients only conflict when pushing to the same ref simultaneously."
- Packs are immutable blobs; ref versions and pointers are in a scalable metadata store; packs at every cover level are kept and not garbage-collected.
- Median push latency fell nearly 5x (about 80%). These are self-reported figures from one monorepo.
- OpenAI says it is exploring "many agents working together on a shared Git repository" (secondary summary, i10x.ai; not confirmed in the fetched post text).

## Claim A4-07

Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: Search summary of reports on OpenAI's internal GitHub alternative (The Information, March 2026, as reported by TechRepublic and Tom's Hardware)
- URL: https://www.techrepublic.com/article/news-openai-internal-github-alternative/
- Type: press
Notes:
- Rumour. In March 2026 The Information reportedly said OpenAI engineers were building an internal repository and collaboration system, after GitHub outages.
- Reported plan: "agent-first" design with sandboxes, agent-proposed merges and traceability. It might later be offered to customers.
- No primary OpenAI source was found for this. Pando (A4-05) is the only confirmed related release, and it keeps git.
- Not fetched in this run; based on search summaries only. Confidence low for the plan details.

## Claim A4-08

Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: OpenAI to acquire Pierre Computer Company (2026-11-04), via press (Yahoo Finance, InfoWorld, Pulse 2.0)
- URL: https://finance.yahoo.com/technology/ai/articles/openai-acquire-pierre-expand-codex-170249678.html
- Type: press
Notes:
- Pierre makes Code Storage and the open-source tools Trees, Diffs and Highlights. Code Storage is an API to store code and track changes through Git.
- The deal is not closed. OpenAI plans to build the tools and Code Storage features into Codex. No timeline was published.
- The primary openai.com page was not fetched. Its title, per search, is "OpenAI to acquire Pierre Computer Company, Inc.".
- It is git hosting, not a new change model.

## Claim A4-09

Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Vercel, "Introducing Vercel Board" (2026-11-18)
- URL: https://vercel.com/blog/introducing-vercel-board
- Type: official blog
Notes:
- Board is "a headless communication primitive and message store for your agents across tools and environments", launched "as an experimental agentic primitive".
- Tasks are claimed, updated and completed through `vercel board` or `@vercel/board`. Dependencies make a review wait for its fix.
- Two-way sync covers "replies, reactions, edits, and deletions" with Slack and GitHub.
- It is not a version control system. PR URLs are tracked through labels; no deeper git integration is described.
- The blog's demo is a scripted run on a local board; "no models ran".

## Claim A4-10

Date: 2026-12-16
Status: mixed
Confidence: high
Source:
- Label: Vercel docs, Board overview and data model
- URL: https://vercel.com/docs/board
- Type: official docs
Notes:
- Data model: Team, Board, Channel (a path), Thread, Message. Messages carry text, labels, reactions, attachments and data. A message ID "is also a cursor".
- "Each board keeps one ordered log of events".
- An actor is who wrote a message. A profile (such as `fx`) "has no access of its own".
- "Deleting a message leaves a tombstone, and its synced copies are deleted on a best-effort basis."
- SDK and CLI are open source in github.com/vercel/board. A board can run on Postgres or SQLite. Board is "Experimental" and may change.

## Claim A4-11

Date: 2026-12-16
Status: supports (partially; relates to DNA's problem space, not to git replacement)
Confidence: high
Source:
- Label: Vercel docs, Sync in Vercel Board
- URL: https://vercel.com/docs/board/concepts/sync
- Type: official docs
Notes:
- Sync connects a board thread with a Slack thread, a GitHub pull request or issue, or a Linear issue.
- "Vercel's API keeps sync's records, such as which message is which platform message." The link lives in one place, not on both ends.
- "A platform thread syncs with one board thread only"; a second attempt fails with `already_synced`.
- GitHub state is kept as labels on the root, such as `pr=owner/repo#123`, `state=merged`, `head=<sha>`. GitHub sync goes into the board only by default.
- Messages are copied across. "Labels never sync out" and "A task's state doesn't sync."
- The docs warn that "a synced channel is as readable as the platform channel it syncs with". Copies cause access leaks, which is a cost DNA's no-copy principle avoids.

## Claim A4-12

Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: Vercel docs, Tasks in Vercel Board
- URL: https://vercel.com/docs/board/concepts/tasks
- Type: official docs
Notes:
- "A task is a Board thread that someone's agents are to do." The board keeps the state. The state is also a reserved label, `board.task`.
- States: waiting, ready, claimed, blocked, completed, failed, canceled.
- "A claim is a lease." It lasts "up to 5 minutes". When it runs out the task is ready for another worker. A claim that is over "can't change the task" and fails with `claim_lost`.
- When two workers claim the same task, "one claim succeeds"; the other gets `task_claimed`.
- Third-party coverage gives other lease lengths (a DEV Community post says 15 minutes; the blog example renews for 1 hour). The docs value is used here.

## Claim A4-13

Date: 2026-12-16
Status: contradicts (relative to: "DNA relates to the git replacements these companies are building")
Confidence: medium
Source:
- Label: Search results for Vercel version control for agents (no Vercel VCS found); Vercel CTO interview, The New Stack
- URL: https://thenewstack.io/the-container-is-dying-says-vercels-cto-blame-the-flood-of-ai-found-cves/
- Type: press
Notes:
- Searches for a Vercel git replacement found none. Vercel's agent products found: Board, eve 1.0 framework, Sandbox, Drives.
- Vercel CTO quote (as reported, December 2026): "We have a lot of software now that didn't come through Git".
- eve 1.0 uses git for pull request workflows (per the search summary of the Vercel blog; not fetched).
- Absence of evidence: a Vercel announcement could exist that search did not surface.

## Claim A4-14

Date: 2026-12-16
Status: context
Confidence: high
Source:
- Label: Vercel KB, "How Vercel Drives work and how to use them" (published 2026-10-15, last updated 2026-12-16)
- URL: https://vercel.com/kb/guide/vercel-drives
- Type: official docs
Notes:
- A drive is "a single directory of persistent storage" attached to a sandbox. `fork()` creates a new writable drive. `parentDriveId` and `rootDriveId` record lineage.
- "Forks store their own changes and never merge back into the source drive."
- "One writer at a time" per read-write mount. Many sandboxes may mount a snapshot.
- Branching without merge. Not a git replacement.
- The page does not state a GA date; one secondary source says GA on 2026-10-15, which matches the publish date only.

## Claim A4-15

Date: 2026-12-16
Status: context
Confidence: medium
Source:
- Label: wal.sh, "Source Control When Most Writers Are Agents" (market scan, October 2026)
- URL: https://wal.sh/research/2026-agentic-source-control/
- Type: press
Notes:
- Lists jj (v0.46.0, 2026-10-07, pre-1.0) with a lock-free operation log, merged racing operations, conflicts stored in commits and workspaces.
- Lists GitButler GA at 0.23.0 on 2026-10-27, and compares Scion, GitLab Next-Gen SCM, Sapling, Perforce P4, Zed Delta, Dolt and gitoxide.
- Advises versioning non-code agent state (databases, sessions) with a tool built for it, not git. This is an adjacent point to DNA's claim that datums are not code.
- The page was read through a search summary only, not fetched.

## Claim A4-16

Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: Press on Entire (ex-GitHub CEO Thomas Dohmke) git forge launch, 2026-10-26
- URL: https://thenewstack.io/entire-trails-agentic-code-review/
- Type: press
Notes:
- Reported: "Trails" replace pull requests with automated evaluations on every push; "Continuous Memory" stores agent sessions in the repository; distributed git hosting.
- Earlier product Checkpoints (February 2026) stores agent context in git alongside commits.
- Page returned 403 to fetch; claims rest on search summaries. Entire's own post (entire.io/news) was not read.
- Entire is not one of the three companies the owner named.

## Claim A4-17

Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: Press on Cursor Origin (announced 2026-06-16; early beta since 2026-08-17)
- URL: https://forum.cursor.com/t/origin-code-hosting/168670
- Type: forum
Notes:
- Reported as a git forge with repos, PRs and two-way GitHub review sync; standard git remotes.
- One search result says the trade name is now "Grok Build (formerly Cursor)"; unconfirmed, single source.
- Not fetched. Not one of the three companies the owner named.

## Claim A4-18

Date: 2026-12-16
Status: context
Confidence: low
Source:
- Label: Third-party guides on Claude Code parallel agents and worktrees (no Anthropic docs page read)
- URL: https://www.signadot.com/blog/running-coding-agents-in-parallel/
- Type: press
Notes:
- Claude Code isolates parallel agents with git worktrees (`--worktree`, subagent `isolation: worktree`). Worktrees "isolate file edits"; ports and databases are still shared.
- Agent teams are reported as experimental and not worktree-isolated by default.
- This uses git; it is not a git replacement. Not verified at code.claude.com.

## 6. Contradictions and gaps

Contradictions inside the sources:

- Press headlines say "Anthropic ditched git" and "OpenAI built a replacement for Git". The primary posts say otherwise. Anthropic replaced git inside one monorepo and says it is not for general use. OpenAI kept the git protocol. Use the primary posts.
- Press says Vercel Board lease limits differ (5 minutes, 15 minutes, 1 hour). The docs say up to 5 minutes. A third-party source says Board is Apache-2.0; the fetched overview says "open source" and links the repo, and does not name the licence.
- The Board docs say Vercel's API keeps sync records, while a third-party guide describes "epoch increments"; the epoch claim is not in the docs read, so it is not used.

Searched and not found:

- Any Vercel version control system or git replacement. Only Board, Sandbox forks, Drives and eve were found.
- Any released Anthropic product (as opposed to the internal Scion) that replaces or extends git for customers. No official Anthropic docs page was read for Claude Code worktrees.
- Any OpenAI first-party statement of a GitHub alternative for customers. Only the March 2026 rumour and the Pierre acquisition.
- Any statement by any of the three companies about a datum-identity layer, cross-store relations, or interoperability with a spec like DNA.
- Any primary description of Pierre Code Storage's data model.

Not verified at primary source:

- Entire, Cursor Origin, jj version and East River details, GitButler, GitLab Next-Gen SCM. These come from search summaries.
- Scion performance figures (A4-04) and Pando "agents sharing a repository" plans (A4-06).

Risks for the caller:

- The most useful peer to study for DNA is Vercel Board, not a git replacement. It is experimental and may change.
- The owner's list of companies may refer to Entire or Cursor in part (they were launched in the same weeks). They were not named by the owner, so they are listed as framing only.
