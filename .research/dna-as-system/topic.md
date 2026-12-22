# DNA as a system (December 2026)

## Question

The owner has decided that DNA becomes a system, not only a spec (shape O12): a
connection layer that owns identities, stated relations, removals, associations and
retrieval indexes, plus a native store for datums with no other home, such as agent
messages and notes. Content otherwise stays in its own store. DNA also keeps metadata
and a cache, and a repair worker keeps it current. cynapse becomes an application on
DNA.

What should that system own, store and do, judged against tools that already do part of
it? The answer feeds the framing ADR, "DNA is a system: what it owns and what it
doesn't".

## Scope

In scope:

- The data models of agent coordination tools: what they identify, relate and remove,
  and how they sync.
- Dolt as a storage engine for the native store and the relation log.
- Patterns for a cache and a repair worker, and whether cyber-truss's set controllers
  follow one of them.
- What Vercel, Anthropic and OpenAI are building to replace or extend git for agents, and
  how their model compares with DNA's.
- Dependency-driven invalidation: how Docker invalidates build steps, how build systems
  and incremental computation record what an output depends on, and how agent context is
  invalidated when its sources change. The owner added this angle on 2026-12-16. The
  benefit shows up in cynapse, but the mechanism should belong to DNA.

Out of scope: deciding anything. The relation decisions (plan Q1, plan Q7, P15) wait for
the framing ADR, and the ADR is written from this research in its own step. Building is
out of scope too.

## Source angles

- A1 Data models of agent coordination tools: beads, beads_rust, mcp_agent_mail and Gas
  Town, read in their code, schemas and issue threads.
- A2 Dolt: its documentation, code and issues, builder write-ups from DoltHub, and how
  beads uses it.
- A3 Cache and repair patterns: the Dynamo paper and Cassandra (read-repair,
  anti-entropy), Kubernetes controllers (reconciliation loops), HTTP caching RFCs, the
  webhook guarantees of GitHub, Asana and Linear, and cyber-truss's own documents.
- A4 Version control for agents: what Vercel, Anthropic and OpenAI have released or
  announced, checked at the primary source, with Jujutsu and similar tools for context.
- A5 Dependency-driven invalidation: Docker and BuildKit's build cache, "Build Systems à la
  Carte", Bazel, Nix, Salsa, prompt caching, and how agents invalidate cached context.
- A6 Storage options besides Dolt, added after the owner asked for Rust or better-fitted
  engines: SQLite and its sync layers, Turso, Rust key-value and graph stores, CRDT
  libraries, peer-to-peer sync, and an append-only log in git.

The per-angle reports are in [`angles/`](angles/). Claims a conclusion leans on are
reread at the source and recorded in [`evidence.md`](evidence.md).

## Findings

Claims are in [`evidence.md`](evidence.md) (E001 to E118), merged from the angle reports.
The verdict and findings F1 to F10 are in [`conclusion.md`](conclusion.md).

- The layering of O12 matches beads' charter: core graph, applications on top, storage
  below (F1).
- An ID that doubles as an address breaks references. A retired ID must stay retired (F2).
- Relations live at one end everywhere. A removal recorded as an overwrite gets undone
  (F3).
- The closest tools mirror content both ways. DNA caches it one way instead (F4, the
  owner's position).
- Dolt fits P15's model and is costly to run. Its git remote removes the need for a hub
  to share a log (F5).
- The repair worker must be level-triggered with a scheduled full pass; webhooks are lossy
  in GitHub, Asana and Linear (F6).
- cyber-truss's controllers are related to the repair worker, not the same pattern (F7).
- Scion and Pando are storage for code with identity by hash. Vercel Board is the real
  overlap (F8).
- Dependency-driven invalidation is P4 with version stamps, and shares the repair worker's
  triggers (F9).
- Each change is a new fact, but the state the facts describe is edited and its content
  must stay erasable. A log in git fits relation entries without content. The native store
  needs an engine that can delete, not yet chosen (F10).

## Contradictions

- The tools closest to DNA copy content (F4). DNA's fifth principle forbids it.
- Vercel Board's lease length: up to 5 minutes in its docs, renewed for 1 hour in its blog
  example ([E079](evidence.md#claim-e079)).
- beads says concurrent edits to different fields of one issue conflict. Dolt's docs say
  different columns of one row merge cleanly ([E040](evidence.md#claim-e040),
  [E036](evidence.md#claim-e036)). The cause was not found.
- F10 first said DNA's data only grows. The owner says it is edited continuously. Resolved
  by dna-pure-store F8: each change adds a fact, and the state changes.
- Build systems mostly verify on demand. Concord mostly pushes changes. Both modes are
  needed ([E100](evidence.md#claim-e100)).

## Open questions

These continue the checkpoint's question labels, which stop at Q10.

The owner answered on 2026-12-16. Each answer is exploratory, not a decision.

- Q11: Which work did the owner mean by "agentic context slice invalidation"? Answer: how
  an agent harness invalidates context, where an invalidated turn invalidates every turn
  after it, as Docker's steps do. The owner sees the spread of invalidation as similar to
  cyber-truss. How it maps to DNA is still open; F9 records a first reading.
- Q12: Version stamps or timestamps? Settled by the owner (2026-12-16, "Q12 make sense").
  Each marker has one job. The ID names the datum and is never a hash. DNA's version
  stamp is a hash it computes over the fields it read, in a fixed order, the same way for
  every store; derived things carry one too, so early cutoff works. The store's token
  (ETag, `updated_at`) is only a hint for whether to fetch again. A sequence number on
  each machine is the change feed's cursor. A timestamp records fetch time for freshness
  limits and never tests whether something changed (F9).
- Q13: Which storage engine? Owner: open, Dolt a good candidate, and asked for Rust or
  better-fitted options and fast reads and writes. Angle A6 answered: F10.
- Q14: Does every message get versioned history? Owner: open to ideas. The research
  suggested not, because immutable entries have no versions. That reason fell with F10's
  first version, since messages can be edited. The owner has since decided that history is
  kept or not per instance (`vision.md`, "Author edits and their history").
- Q15: Where does the cache end and a forbidden copy begin? Owner: open to ideas, and
  prefers "cache" to "copy" (F4). F4 gives a line.
- Q16: Should DNA compute associations, and with what? The main session suggested, from
  general knowledge and not yet checked at sources:
  - O16: signals DNA already has. These are co-occurrence, the same author, closeness in
    time, and co-use taken from the derivation records of context slices (F9).
  - O17: MinHash or SimHash to find near-duplicates for plan P10.
  - O18: small embedding models on a CPU with a vector index. No GPU is needed at this
    scale. Embeddings carry their source's access context, and the model version is an
    input to their derivation records.
  - O19: language models only to propose stated relations, not for bulk association.

  The order suggested is O16, then O17, then O18 once associations show value. A next
  pass (angle A7) would check the claims behind it: CPU embedding speed, the "gzip beats
  BERT" evaluation flaw, and text recovered from embeddings (vec2text).
- Q17: Which language builds DNA? The owner said it may not be TypeScript. Rust fits
  beads_rust, redb, fjall, Turso, iroh and Loro. Go fits an embedded Dolt. Open, for the
  store design.
- Q18: Will people or agents on different machines edit the same datum, and how soon? The
  answer decides between two paths. Open.
  - O26: SQLite now, with sync added later, as cynapse ADR-0007 plans.
  - O27: Dolt from the start.
- Q19: Is DNA a self-contained store, or only glue between stores?
  - O24: self-contained. It works with nothing else installed, and external stores are
    optional links through adapters.
  - O25: only glue between stores.

  The owner answered in substance on 2026-12-19: DNA has two stores. A meta-store holds
  identity, aliases, relations and cached content for datums in other stores. A native
  store holds what an application keeps in DNA itself.
- Q20: Must two writers be able to type in the same text at once? If yes, that text needs
  a sequence CRDT (O22). If no, a field merges as one value. Open.

  How concurrent edits could merge:
  - O20: Markdown files in git, with git's own merge.
  - O21: Dolt's cell-level merge.
  - O22: a CRDT library such as Loro.
  - O23: keep both values and report a dispute.
- O28, rejected by the owner on 2026-12-16: split storage into immutable entries and
  mutable objects made of fields. It breaks "everything is a datum". Do not propose a
  split by kind again.
- Not yet read: beads' Graph Preview 2 specs and its pluggable-storage proposal
  ([E031](evidence.md#claim-e031)).

## Sources consulted

- See the per-angle reports in [`angles/`](angles/) and the evidence log.
