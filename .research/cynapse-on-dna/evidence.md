# Evidence

Status says how the claim bears on building the spec as it is written in December 2026:
`supports` (it can be built as written), `contradicts` (a rule as written fails), or `mixed`.

"Run directly" means a read-only command run on 2026-12-14 with `gh` or `curl`. "Subagent"
means a research agent fetched the page and the main session did not reread it.

## Identity

## Claim C01

Date: 2026-12-14
Status: contradicts
Confidence: high
Source:
- Label: cynapse evidence LC12, issue transfer test on two scratch repositories (2026-10-03); matched by an independent field report
- URL: https://github.com/spikyuni/cynapse/blob/main/.research/agent-messaging-architecture/evidence.md ; https://github.com/withmarfa/marfa-connectors/issues/240
- Type: observation (the owner's own test) plus issue thread
Notes:
- A transferred GitHub issue gets a new `node_id` and a new `databaseId`. `node(id:)` on the old ID returns NOT_FOUND.
- The old REST path `repos/OLD/issues/N` still resolves to the moved issue.
- The new issue's timeline has a `TransferredEvent` with `fromRepository`. It does not carry the old number.
- The scratch repositories no longer exist, so the test was not rerun on 2026-12-14.

## Claim C02

Date: 2026-12-14
Status: contradicts
Confidence: high
Source:
- Label: GitHub docs, "Migrating GraphQL global node IDs"; read-only queries against `cli/cli`, `unional/type-plus` and `spikyuni/cynapse`
- URL: https://docs.github.com/en/graphql/guides/migrating-graphql-global-node-ids
- Type: official docs (subagent) plus run directly
Notes:
- One GitHub object can have two valid node IDs. `cli/cli` returns `MDEwOlJlcG9zaXRvcnkyMTI2MTMwNDk=` from `gh repo view --json id`, from plain GraphQL and from REST `node_id`. It returns `R_kgDODKw3uQ` when the request sends `X-Github-Next-Global-ID: 1`.
- `unional/type-plus` (created 2018) behaves the same: `MDEwOlJlcG9zaXRvcnkxNjI5NzQ1MDI=` by default, `R_kgDOCbbLJg` with the header.
- `spikyuni/cynapse` (created 2026) returns `R_kgDOUt7mVg` either way. Only objects created before the format change have two forms.
- The API accepts both forms as input. The docs give no date for retiring the old form.
- Both forms of `cli/cli` decode to the same database ID, 212613049. The old form is base64 of `010:Repository212613049`. The new form's suffix is base64url of the bytes `92 00 ce 0c ac 37 b9`, a two-element array holding 0 and that number. Decoded locally. GitHub does not document either encoding.

## Claim C03

Date: 2026-12-14
Status: contradicts
Confidence: high
Source:
- Label: cyberlegion, `repoSubject` in `packages/cyberlegion/src/participants.ts`
- URL: https://github.com/cyberuni/cyberlegion/blob/main/packages/cyberlegion/src/participants.ts
- Type: source code (read directly)
Notes:
- The runtime resolves a repository's ID with `gh repo view <remote> --json id --jq .id` and passes it to cynapse as `{ store: 'gh', nativeId }`.
- By C02 this is the old form for a repository created before the change. A second consumer that sends the header derives a different channel for the same repository.

## Claim C04

Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Repository transfer keeps the node ID: `cyberuni/cynapse` and `spikyuni/cynapse`
- URL: n/a (`gh api repos/cyberuni/cynapse` and `gh api repos/spikyuni/cynapse`)
- Type: observation (run directly)
Notes:
- Both paths return `full_name: spikyuni/cynapse` and `node_id: R_kgDOUt7mVg`. The repository changed owner, kept its ID, and the old path still resolves.
- `spec.md`, cynapse's ADRs and cyber-truss#36 still link `github.com/cyberuni/cynapse`. The handle went out of date and the ID did not.
- One case. It does not show what an organization rename does.

## Claim C05

Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Linear GraphQL schema (`packages/sdk/src/schema.graphql`)
- URL: https://raw.githubusercontent.com/linear/linear/master/packages/sdk/src/schema.graphql
- Type: schema (run directly: downloaded and searched)
Notes:
- `Issue` has `id: ID!`, `identifier: String!`, `previousIdentifiers: [String!]!`, `url`, `relations`, `inverseRelations`, `attachments`, `parent`, `children`, `history`.
- `Query.issue` "Finds an issue by UUID or a human-readable identifier such as ENG-123."
- Whether an old identifier keeps resolving after a team move rests on a search summary only (dna-prior-art claim G4).

## Claim C06

Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: GitLab docs, "Manage issues" (moving an issue)
- URL: https://docs.gitlab.com/user/project/issues/managing_issues/
- Type: official docs (subagent)
Notes:
- "When you move an issue, it's closed and copied to the target project. The original issue is not deleted."
- A move in GitLab is a new datum plus a pointer from the old one. The old ID still resolves, to a closed issue.

## Claim C07

Date: 2026-12-14
Status: mixed
Confidence: low
Source:
- Label: Asana developer docs, tasks and getTask
- URL: https://developers.asana.com/reference/gettask
- Type: official docs (subagent)
Notes:
- The docs call `gid` a "Globally unique identifier of the resource" and say nothing about whether it survives a move between projects, a change of subtype, or a merge.
- A task cannot move between workspaces. The reported workaround is to recreate it, which gives a new `gid` (forum reply, third party).
- Not verified in this pass. cyber-asana treats the `gid` as stable everywhere.

## Where a relation end can be written

## Claim C08

Date: 2026-12-14
Status: contradicts
Confidence: high
Source:
- Label: GitHub REST docs, issues; best practices for the REST API
- URL: https://docs.github.com/en/rest/issues/issues ; https://docs.github.com/en/rest/using-the-rest-api/best-practices-for-using-the-rest-api
- Type: official docs (subagent)
Notes:
- Updating an issue body replaces the whole body. Conditional requests for POST, PUT, PATCH and DELETE "are not supported unless otherwise noted". Two writers can lose an update.
- "Only users with push access can set labels for issues." Without it, "label changes are silently dropped." The call still returns success.

## Claim C09

Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: GitHub REST docs, labels
- URL: https://docs.github.com/en/rest/issues/labels
- Type: official docs (subagent)
Notes:
- Adding one label and removing one label are separate calls that touch one element. Setting labels with PUT replaces the whole set.

## Claim C10

Date: 2026-12-14
Status: supports
Confidence: high for existence, low for limits
Source:
- Label: GitHub docs on sub-issues, dependencies and linked pull requests; GraphQL schema introspection
- URL: https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/adding-sub-issues ; https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/creating-issue-dependencies ; https://docs.github.com/en/issues/tracking-your-work-with-issues/using-issues/linking-a-pull-request-to-an-issue
- Type: official docs plus introspection (subagent)
Notes:
- GitHub keeps these links itself and shows them on both items: `parent` and `subIssues` (up to 100 per parent, eight levels, other repositories allowed), `blockedBy` and `blocking`, `closedByPullRequestsReferences` and `closingIssuesReferences`, `duplicateOf`.
- All of them point only at GitHub items.
- Closing keywords are "interpreted only when the pull request targets the repository's default branch." A pull request takes at most ten manual links.
- The schema also has `issueFieldValues` (text, number, date, single and multi select) and `issueType`. Whether issue fields are generally available was not verified.
- Not verified: whether sub-issues and dependencies cross organizations.

## Claim C11

Date: 2026-12-14
Status: contradicts
Confidence: high
Source:
- Label: Asana developer docs, custom fields guide
- URL: https://developers.asana.com/docs/custom-fields-guide
- Type: official docs (subagent)
Notes:
- "Custom fields are an Asana Premium feature." "Text fields are currently limited to 1024 characters."
- The `reference` type holds "a reference to one or more other Asana objects (tasks, projects, portfolios, or goals)". It cannot point outside Asana.
- "Each write operation replaces any existing referenced objects with the array provided."
- When a task loses the project that carries the field, "the custom field cannot change its value; it can only be cleared."

## Claim C12

Date: 2026-12-14
Status: mixed
Confidence: medium
Source:
- Label: Asana developer docs, getTask (`external`, `dependencies`, `dependents`, `memberships`)
- URL: https://developers.asana.com/reference/gettask
- Type: official docs (subagent)
Notes:
- `external` is "*OAuth Required*" and holds app-specific data. Who may read it was not verified.
- `dependencies` and `dependents` are opt-in fields that return task IDs. They point only at Asana tasks.
- `memberships` is an "Array of projects this task is associated with". A task can sit in several projects.

## Claim C13

Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Linear schema (`AttachmentCreateInput`, `IssueRelationType`); Linear developer docs, attachments
- URL: https://raw.githubusercontent.com/linear/linear/master/packages/sdk/src/schema.graphql ; https://linear.app/developers/attachments
- Type: schema (run directly) plus official docs (subagent)
Notes:
- An attachment takes any URL. "The same URL can be attached to several issues, but only once per issue." "If the same URL is already attached to issueId, that attachment is updated."
- "When updating an existing URL, this replaces its metadata." Metadata "is only exposed through the API".
- `IssueRelationType` is `blocks`, `duplicate`, `related`, `similar`. Relations join Linear issues only.
- The schema contains no custom fields (zero matches for `customField`).

## Claim C14

Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: GitLab docs, linked items; Atlassian docs, Jira entity properties
- URL: https://docs.gitlab.com/user/work_items/linked_items/ ; https://developer.atlassian.com/cloud/jira/platform/jira-entity-properties/
- Type: official docs (subagent)
Notes:
- GitLab: "Linked items create bi-directional relationships between work items". Blocking types need a paid tier. "The relationship only appears if you can view both items."
- Jira: "The maximum length of an entity property value is 32768 bytes." Properties "exist in a global namespace", the last save wins, and JQL finds them only when an app declares an index.

## Finding a relation from the other side

## Claim C15

Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: One GraphQL call per GitHub issue; cynapse evidence LC13
- URL: n/a (`gh api graphql` against `cli/cli#5000` and `spikyuni/cynapse#30`)
- Type: observation (subagent and run directly)
Notes:
- One call returns the node ID, body, labels, issue type, parent, sub-issues, `blockedBy`, `blocking`, closing pull requests, `duplicateOf`, cross-reference events and any `TransferredEvent`. `rateLimit.cost` was 1.
- Asana needs a second call for comments. Linear returns relations, parent and attachments in one query by C05.

## Claim C16

Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: GitHub backlinks and search compared on `spikyuni/cynapse#30`
- URL: n/a (`gh api graphql` timeline query; `gh api search/issues`)
- Type: observation (run directly)
Notes:
- The issue's timeline lists 14 items that refer to it, one of them in another repository (`cyberuni/cyberlegion#153`). GitHub made these backlinks itself. They came in the same one-point call.
- Search for `"cynapse#30"` returns 10 items. Search for `"spikyuni/cynapse/issues/30"` returns none.
- Search finds only the spelling that was written. The store's own backlinks do not depend on spelling.
- GitHub's docs on autolinked references say "By default, references generate a backlink." (https://docs.github.com/en/get-started/writing-on-github/working-with-advanced-formatting/autolinked-references-and-urls, subagent). Whether a reference inside an HTML comment makes one was not tested.

## Claim C17

Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: GitHub search matches text inside an HTML comment
- URL: n/a (`gh api search/issues` against `spikyuni/cynapse`)
- Type: observation (run directly)
Notes:
- 26 pull requests in the repository carry `<!--renovate-debug:…-->` and `<!-- rebase-check -->` in their bodies. Search for `renovate-debug` returns 26. Search for `"rebase-check"` returns 26.
- One repository, pull request bodies only. Comments and indexing delay were not tested.

## Claim C18

Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: Search and rate limits for GitHub, Asana and Linear
- URL: https://docs.github.com/en/rest/search/search ; https://docs.github.com/en/rest/using-the-rest-api/rate-limits-for-the-rest-api ; https://developers.asana.com/reference/searchtasksforworkspace ; https://developers.asana.com/docs/rate-limits ; https://linear.app/developers/rate-limiting
- Type: official docs (subagent)
Notes:
- GitHub: search is 30 requests a minute and returns "up to 1,000 results for each search". REST is 5,000 requests an hour and GraphQL 5,000 points an hour for a personal token. Content creation is capped at 80 requests a minute.
- Asana: search needs a paid plan ("`402 Payment Required`"), is "limited to 60 requests per minute", and its index "can take between 10 and 60 seconds". It can filter a text custom field with `contains` and searches name and description. Standard limits are 150 requests a minute free and 1,500 paid.
- Linear: `attachmentsForURL` "Finds the attachments for a resource URL across issues you can access." An API key gets 2,500 requests an hour.

## Access

## Claim C19

Date: 2026-12-14
Status: contradicts
Confidence: high
Source:
- Label: project-tracker, `skills/epic/references/moves.md` and the blueprints interface; cyber-asana, `project-tracker.capabilities.asana.md`
- URL: https://github.com/cyber-uni/project-tracker/blob/main/packages/project-tracker/skills/epic/references/moves.md ; https://github.com/cyberuni/cyber-asana/blob/main/packages/cyber-asana/references/project-tracker.capabilities.asana.md
- Type: the owner's own conventions (read directly)
Notes:
- "A private tracker's details never go into a public one." When a public item moves to a private tracker, "the comment says only that the work is tracked internally, with no title or URL."
- Asana: "Nothing from an Asana task (title, description, comments, URL) goes into an item on a public tracker".
- A relation between a public datum and a private one can therefore be written on the private side only.

## What the owner's tools do today

## Claim C20

Date: 2026-12-14
Status: contradicts
Confidence: medium
Source:
- Label: Survey of cyber-asana, project-tracker, cyber-jira, cyberfleet, cyberlegion, cyber-sdd and repobuddy
- URL: n/a (local checkouts)
- Type: survey (subagent; five of its claims were reread at the source)
Notes:
- Most cross-references are written on one end. Examples: cyber-asana writes `PR: <url>` as a comment on the task and leaves the pull request alone. project-tracker writes a closing line in the pull request body. repobuddy's checkpoint points at a branch and nothing points back.
- Links inside one tracker use the tracker's own link: GitHub sub-issues and dependencies, Asana parent and dependency, Jira issue links.
- External items are named by readable reference almost everywhere (`#123`, `owner/repo#n`, a URL, `github-34` in file names). Native IDs appear for Asana tasks and for cyberlegion's repository subject only.
- Only project-tracker checks or repairs links: it rebuilds an epic's child list from the sub-issue tree, reads dependency links back after writing, and relinks after a transfer.
- The one place that writes both ends is project-tracker's move between trackers: a link in the new item's body and a comment on the source.

## Claim C21

Date: 2026-12-14
Status: contradicts
Confidence: high
Source:
- Label: cyber-sdd ADR-0012, spec frontmatter schema (superseded by ADR-0017, which removed the keys)
- URL: https://github.com/cyberuni/cyber-sdd/blob/main/docs/adr/0012-spec-frontmatter-schema.md
- Type: the owner's own decision record (read directly)
Notes:
- "Maintaining both `blocks` and `blocked-by` creates a consistency footgun — adding an edge in one direction and forgetting the other produces a corrupt graph."
- "declare what you depend on; the 'what depends on me' view is derived."

## Claim C22

Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: cyberfleet ADR-0029 and ADR-0024
- URL: https://github.com/cyberuni/cyberfleet/blob/main/docs/adr/0029-the-tracker-holds-dependencies-and-the-frontier.md ; https://github.com/cyberuni/cyberfleet/blob/main/docs/adr/0024-ship-crew.md
- Type: the owner's own decision records (read directly)
Notes:
- A blocking link "is written to the tracker where the tracker supports it" and "Otherwise it is a cynapse state record."
- An epic that spans organizations "links its children with a cynapse relation (cynapse ADR-0010)".
- cyberfleet expects cynapse to hold some relations. cynapse's ADR-0010 and ADR-0011 allow that for a store that cannot carry the relation, and give it no form.

## Claim C23

Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: project-tracker, blueprints interface
- URL: https://github.com/cyber-uni/project-tracker/blob/main/packages/project-tracker/references/project-tracker.blueprints.interface.md
- Type: the owner's own convention (read directly)
Notes:
- Each tracker has a reference document with fixed sections, among them `Link`, `Close`, `Url`, `Transfer`, `Depend` and `Sync body`. A section a tracker cannot honor starts with `**Unsupported.**`.
- `reference check` verifies a tracker's document against the interface. A team overrides one section in its own repository.
- The `Search` section holds "The commands to find existing items, including closed ones". When a tracker has none, "the user confirms there is no duplicate". The skills look for a duplicate before they create an item.
- project-tracker ships the documents for GitHub, GitLab and Jira. cyber-asana ships the one for Asana.

## cynapse and cyber-truss

## Claim C24

Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: cynapse ADR-0010 to ADR-0014, `AGENTS.md`, `src/channel-key.ts`, `src/store/types.ts`, open issues
- URL: https://github.com/spikyuni/cynapse/tree/main/docs/adr
- Type: source and decision records (read directly)
Notes:
- Built: channels keyed by `subject:<store>:<nativeId>`, alias keys (`addSubject`), handles with aliases, participants, messaging, deletion.
- Accepted and not built: ADR-0010 (relations on both ends, perceived types) and ADR-0011 (guide and compose, write-back).
- A state record has `key`, `kind`, `status`, `subject`, `entryId` and `value`. Its `subject` names a participant, not a datum.
- [cynapse#76](https://github.com/spikyuni/cynapse/issues/76): opening a subject's channel with another type silently keeps the first.
- cyberlegion already depends on cynapse as an optional peer. cyberfleet's ADRs plan to (survey, C20).

## Claim C25

Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: cyber-truss model docs, `schemas/declaration.v1.json`, and cyber-truss#36
- URL: https://github.com/cyberuni/cyber-truss/issues/36
- Type: source (subagent; schema and issue read directly)
Notes:
- The model lives in one repository. `artifactSets` is keyed by set name, with glob members. `connections` is one list of `{ between, holds }`, "Undirected."
- The lock file is "a copy of descriptors, not a new source".
- The repository's own documents do not mention DNA or datums. The mapping is a proposal in cyber-truss#36, and each of its three points states what would show it wrong.
- Its point 1 (record each connection on both ends) is "Wrong if: the producer must not, or cannot, be written to by a consumer (for example, a third-party package)."

## Prior art

## Claim C26

Date: 2026-12-14
Status: contradicts
Confidence: medium-high
Source:
- Label: dna-prior-art, conclusion and the two-ended angle (E14, E28, E29, E52 to E67)
- URL: ../dna-prior-art/conclusion.md
- Type: research topic in this repository
Notes:
- Every working system that accepts either end names one end as the home, or has a party that writes the inverse.
- OSLC stores a link once and finds the reverse by query or index. Wikipedia gave up two-ended interlanguage links for a hub in 2013.
- A missing end is invisible unless something reads from the other side.

## Sets and their algebra

## Claim C27

Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: `spec.md`, sections Principles, Types, Views and Context
- URL: ../../spec.md
- Type: this repository, read directly
Notes:
- The spec already has a set by list: "A group is a datum related to its members, and the order of its members is a view over those relations."
- It defines no set whose members follow from a rule, and no set that is frozen.
- It mentions both without defining them. Its datums include "a type of file in a repository, a group of such types", and a changeset "relates a user to a set of files". It gives no rule for how the members of either are found. Added after the second review.
- Principle 2 says relations "are recorded explicitly, never inferred from where something happens to be stored".
- "Each datum has one type, from its owning store", and "any number of perceived types, each from a consumer". "Any datum can serve as a type for other datums."
- "A datum may appear in views across contexts, but it lives in exactly one."
- The spec says nothing about what a relation on a group means for the group's members.

## Claim C28

Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: cyber-truss model, "Artifact-sets"; `packages/cyber-truss/schemas/declaration.v1.json`
- URL: https://cyberuni.github.io/cyber-truss/model/artifact-sets/
- Type: the owner's design documents and schema, read from the repository at commit 1f16846
Notes:
- An artifact is a type, not an instance: "An artifact is one type of thing in a repository. Not one file, and not one line: a type." Four manifest files are "four files, one artifact".
- In the declaration a set's `members` are globs, and "Matching nothing is valid". Membership follows from a rule over paths. No relation is recorded for any member.
- Sets are keyed by name in one file, `.agents/truss/declaration.json`.
- The schema's `artifactSet` allows `axis`, `members`, `controller`, `pin` and `description`, and no other property. A set cannot carry an ID of its own. Added after the second review.
- cyber-truss is a design. None of this is built.

## Claim C29

Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: cyber-truss model, "Artifact-sets", section "Two axes"
- URL: https://cyberuni.github.io/cyber-truss/model/artifact-sets/
- Type: the owner's design documents, read from the repository
Notes:
- Artifacts group into sets along two axes that are "orthogonal": a unit of change (driven by a delta) and a governance target (driven by state).
- The sets overlap: "Neither set contains the other and neither is a refinement of the other. They cross."
- One artifact is in two sets for unrelated reasons, so sets do not partition artifacts.

## Claim C30

Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: cyber-truss model, "Declaration", section "Pins"
- URL: https://cyberuni.github.io/cyber-truss/model/declaration/
- Type: the owner's design documents, read from the repository
Notes:
- A set may carry a pin. It is a hash "over the sorted relative paths and bytes of the set's members", or a version string "when the data carries its own version". A pinned set whose members no longer match is a strain.
- The set stays keyed by its name, and the pin does not identify it. "`truss` rewrites a pin only on an explicit command", and "Moving a pin is a team decision".
- So a pin records what a named set held at one moment, and checks that it still does. That record is a frozen membership.
- The hash is taken over the files, so here a set's members are the union of what its globs match.
- Corrected after the second review. The first reading said a pin identifies a set by its content.

## Claim C31

Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: cyber-truss model, "Join" and "The lattice"
- URL: https://cyberuni.github.io/cyber-truss/model/join/
- Type: the owner's design documents, read from the repository
Notes:
- Criteria that reach a set by different routes combine by union: "the same whichever set arrived first, the same however several sets are grouped, and a criterion that arrives twice, by two routes, counts once."
- The join is over criteria and not over states.
- Replacing a criterion "is not a join". By default it needs approval: "A fix to a stated rule and a deliberate change of direction look the same from inside the set, and nothing in the run can tell them apart without judging the intent."
- "A conflict is a join no state can meet." A recorded decision resolves it.
- The join combines criteria that reach one set through several connections: "An artifact-set with several must meet the join of everything they bring." The page does not join what one member inherits from several sets.
- Settled: the join, and that a replacement is distinct from a join. Not settled: that a replacement needs approval. That is a default, marked "Thesis", and "A team that finds the stop is ceremony for a set loosens that set's leash."
- The join holds within one run. The standing specification "changes between runs, and freely. Criteria are rewritten and removed".
- The reason given for approval is intent. It is not coordination.
- "Holding criteria to append-only across runs would be too restrictive. What is append-only is the record of how each version, on either line, replaced the last."
- Corrected after the second review. The first reading said the owner had settled that removing needs a decision.

## Claim C32

Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: cyber-truss model, "Connections" and "Artifact-sets"
- URL: https://cyberuni.github.io/cyber-truss/model/connections/
- Type: the owner's design documents, read from the repository
Notes:
- A connection is a relation between two sets that "must hold". It is undirected and "never a handler that fires".
- "Lifting" raises a line diff into the vocabulary of sets. A change to a file becomes a change to the set that holds it.
- Nonconformance is "state-driven": a set's criteria are checked against what is in it.
- Incompleteness is a unit of change that landed in part: "Add a skill, also wire four manifests and the `files` list."
- Reading incompleteness as "some member changed, and not every member did" is this topic's reading. cyber-truss does not word it that way.

## Claim C33

Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: Hellerstein and Alvaro, "Keeping CALM: When Distributed Consistency is Easy", arXiv:1901.01930 (2019)
- URL: https://arxiv.org/abs/1901.01930 ; https://ar5iv.labs.arxiv.org/html/1901.01930
- Type: paper abstract (subagent); sections 2.1.1 and 2.2 read in the second review, as excerpts a fetch tool returned
Notes:
- The abstract states that "consistent, coordination-free distributed implementations are exactly the programs that can be expressed in monotonic logic."
- Adding a relation is monotone. Removing one is not.
- Section 2.1.1 keeps a cart's deletions as a second set that only grows: "The sets of inserted and deleted items are both insert-only". It then says "while additions and deletions commute, neither operation commutes with checkout", and "monotonicity allows shopping to be coordination free, even though checkout still requires coordination".
- Section 2.2 calls set-difference "the sole non-monotonic operator" of relational algebra, and says a monotone program may not use universal quantifiers.
- So a record of assertions and retractions converges without coordination. Reading "present unless retracted" from it is a set difference, and acting on that reading is the checkout. An "all" roll-up is a universal quantifier.
- The journal version was not checked.

## Claim C34

Date: 2026-12-14
Status: supports
Confidence: medium-high
Source:
- Label: Preguiça, Baquero and Shapiro, "Conflict-free Replicated Data Types", arXiv:1805.06358 (2018)
- URL: https://ar5iv.labs.arxiv.org/html/1805.06358
- Type: survey by the authors of the original work, read directly
Notes:
- For replicas that exchange state, the states form "a join semilattice", and "the merge function produces the join (least upper bound) of two states".
- A two-phase set "does not allow re-adding an element that was removed".
- In an add-wins set, "also known as observed-remove set, OR-set", after "a concurrent add and remove of the same element, the add wins".
- The 2011 report by Shapiro and others (INRIA RR-7506) could not be fetched. The page read does not define a grow-only set, and does not describe how an add-wins set is built.
- "An assertion stands unless a retraction names it" (P15) gives this add-wins behaviour. A retraction can name only the assertions its writer has seen. This is the topic's reading, not the survey's wording.

## Claim C35

Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: nLab, "quantifier", section on quantification as adjunction; it credits Lawvere, "Adjointness in Foundations", Dialectica 23 (1969) 281-296
- URL: https://ncatlab.org/nlab/show/quantifier
- Type: secondary reference, read directly
Notes:
- For a map f, the operation that carries a property back along f has two adjoints: "If this operation has a right adjoint, then this right adjoint is the universal quantifier along f", and "if it has a left adjoint, then this is the existential quantifier along f".
- For sets, the operation is "the preimage map between power sets".
- Lawvere's paper was not read. Its reprint was found (Reprints in Theory and Applications of Categories 16, 2006), and its text could not be fetched.
- These three operators are the canonical ones along a function. They are not the only way to carry a property across a membership: a count or a sum is a fourth kind.
- The page states both adjoints for a function f from S to T. A membership where sets overlap is a relation and not a function. Along a relation, carrying a property from the sets back to a member has two readings: some set the member is in has it, or every such set has it. The page does not cover that case. Added after the second review.

## Claim C36

Date: 2026-12-14
Status: supports
Confidence: medium-high
Source:
- Label: Stanford Encyclopedia of Philosophy, "Mereology", section 2.1
- URL: https://plato.stanford.edu/entries/mereology/
- Type: reference work (subagent, and read directly)
Notes:
- Parthood is taken as transitive: "Any part of any part of a thing is itself part of that thing."
- The entry gives the standard objection: "my fingers are part of me and I am part of the team, yet my fingers are not part of the team". Some authors read it as showing that membership of a group is not parthood. The entry's own reply is that the example uses a narrower sense of "part".
- That membership of a set is not transitive needs no source. The empty set is a member of {∅}, and {∅} is a member of {{∅}}, and the empty set is not a member of {{∅}}.

## Claim C37

Date: 2026-12-14
Status: supports
Confidence: medium
Source:
- Label: nLab, "lens (in computer science)"; it cites Foster, Greenwald, Moore, Pierce and Schmitt, "Combinators for bidirectional tree transformations: A linguistic approach to the view-update problem", ACM TOPLAS 29(3), 2007
- URL: https://ncatlab.org/nlab/show/lens+%28in+computer+science%29
- Type: secondary reference, read directly
Notes:
- A lens is a pair of functions, `get` from a source to a view and `put` from a changed view and the old source to a new source.
- It is well-behaved when "what has just been written is read out as such" and "writing what has just been read out means no change".
- A relation derived from two facts has no single `put`. A change to it can be met by changing either fact, or by adding a direct relation, and nothing picks one. Making a derived relation read-only is this topic's choice. The source does not force it. Corrected after the second review. The first reading said "no such `put`".
- The 2007 paper was not read.

## Claim C38

Date: 2026-12-14
Status: supports
Confidence: high
Source:
- Label: W3C, "OWL 2 Web Ontology Language Structural Specification and Functional-Style Syntax (Second Edition)", Recommendation, 11 December 2012, sections 9.2.1 to 9.2.13
- URL: https://www.w3.org/TR/owl2-syntax/
- Type: standard (subagent); sections 9.2.7, 11.1 and 11.2 read in the second review, as excerpts a fetch tool returned
Notes:
- A relation can be declared transitive, symmetric, functional, and the inverse of another: "TransitiveObjectProperty( OPE ) states that the object property expression OPE is transitive".
- A chain of relations can imply another: if x "is connected by a sequence of object property expressions OPE1, ..., OPEn with an individual y", then "x is also connected with y by the object property expression OPE".
- A standard vocabulary already declares each relation's algebra as data, and derives relations from chains.
- Section 9.2.7: a functional property allows "at most one distinct individual y". Given two values, OWL 2 concludes that they "must be equal", because it "does not make the unique name assumption". It reports no conflict.
- Section 11.2: a `FunctionalObjectProperty` axiom "contains only simple object properties". Section 11.1 makes a property composite when a chain or a transitivity axiom defines it. So OWL 2 DL does not allow "at most one" on a relation that a chain derives.
- DNA can copy how OWL 2 declares these properties. It cannot copy what "at most one" means there.

## Found by the second review

## Claim C39

Date: 2026-12-14
Status: mixed
Confidence: high
Source:
- Label: cynapse ADR-0003, ADR-0008, ADR-0011 and ADR-0014
- URL: https://github.com/spikyuni/cynapse/tree/main/docs/adr
- Type: the owner's own decision records, read from the repository at commit dab3666
Notes:
- ADR-0003: an entry's `id` is "a UUIDv7 minted by the writer", and "Entries are immutable." ADR-0014 restates it: "an edit or a retraction is a new entry that refers to the old one".
- ADR-0014 (accepted, built): `deleteEntry` erases one entry. Its row stays as a tombstone, and "Its body, data, refs and tags are erased".
- "Who may delete: anyone". "There is no permission check."
- The delete is logged as a `cynapse.entry.deleted` entry, "naming the target and its `seq` but none of its content".
- "Entries in the `cynapse.*` namespace are not deletable." `deleteChannel` "tombstones every entry outside `cynapse.*`".
- "Once sync exists, a delete has to travel as its log entry so every replica erases the content."
- So cynapse is append-only for `cynapse.*` entries and for no others. F15 and P15, as first written, called cynapse an append-only store.
- ADR-0011: a consumer that writes back "records a `cynapse.published` entry in the channel that refers to what it wrote", and "what it wrote carries a stamp pointing back to that entry". ADR-0008: the stamp is "an HTML comment on GitHub or a trailer line on Asana".
- So a tool-written end already has a record that cannot be erased, and a way to carry that record's ID in the written text.
