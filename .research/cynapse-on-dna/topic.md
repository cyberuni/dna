# Building cynapse on DNA (December 2026)

## Question

Can cynapse be built on DNA (`spec.md`, draft of October 2026), given what GitHub, Asana
and Linear allow and what cynapse has already decided? Where it cannot, what has to change
in DNA? The owner asked that the spec be treated as open to change.

## Scope

In scope: each rule of the spec, tested against the stores' APIs, cynapse's ADRs and
code, and the conventions of the owner's other tools. A plan to build. A view on whether
cyber-truss should be built on DNA.

Out of scope: prior art (see [dna-prior-art](../dna-prior-art/conclusion.md)), the cynapse
hub and sync, and the dynamics cyber-truss adds over a network.

## Source angles

- A1 The spec and the 2014 notes (`spec.md`, `archive/internal/`).
- A2 cynapse: ADR-0002 to ADR-0014, `AGENTS.md`, the store types, open issues.
- A3 Store capabilities: GitHub, Asana, Linear, with GitLab and Jira in brief. Official
  documents, the public Linear schema, and read-only API calls.
- A4 The owner's tools as they work today: cyber-asana, project-tracker, cyber-jira,
  cyberfleet, cyberlegion, cyber-sdd, repobuddy.
- A5 cyber-truss: its model documents, its schema, and cyber-truss#36.
- A6 Prior art, taken from the dna-prior-art topic.

The owner's second brain was checked for reusable projects. It lists agent mail and
agent issue trackers (mcp_agent_mail, beads). It lists nothing for linking work items
across tools, or for querying several services as one.

## Findings

Claims are in [`evidence.md`](evidence.md) (C01 to C26). The verdict and findings F1 to
F10 are in [`conclusion.md`](conclusion.md). The proposals P1 to P10, the steps S1 to S11
and the questions Q1 to Q5 are in [`plan.md`](plan.md).

- cynapse can be built on DNA.
- Each relation needs a named home, and the second end should be optional.
- Identity needs two additions: a reference holds a handle beside the ID, and each store
  has one ID form.
- "Keep no copy" should become "a copy is never a home".
- cyber-truss does not need DNA to proceed.

## Contradictions

- The spec says each fact has one home, and that a relation is recorded on both ends. The
  second end is a second statement of one fact.
- cynapse ADR-0010 puts a relation on the subjects in their own stores, and lets cynapse
  hold one only for a store that cannot. It gives that no form. cyberfleet's ADR-0029 and
  ADR-0024 already rely on it.
- cynapse ADR-0011 rejects a cache of external metadata. cynapse keeps a handle beside each
  channel key, which is a copy of a name the store owns.

## Open questions

- How often does a second write fail, or get skipped, in the owner's workflows? Not measured.
- Which spelling of a reference does each store's search find reliably? Step S3.
- Does a relation line in an issue body survive a transfer and a person's edit? Step S3.
- With a hub, how does access to a channel follow access to its subject, when cynapse
  holds no credentials?

## Sources consulted

See the Source fields in `evidence.md`.
