# DNA store

Anyone who works with datums uses DNA as their store, wherever each datum lives.

## What

cynapse, cyber-truss, project-tracker, cyberfleet, and a "command center" software factory built from them each need
a place to keep what they know and a way to find it again. Today a datum has no home of its own: DNA describes
datums, and says nothing about where they are kept. Without a store, each application keeps its own copies, a copy
drifts the moment the original changes, and the same GitHub issue, Asana task, or Linear ticket gets a different
identity in each application.

DNA has two stores (K9, K10). The meta-store holds identity, aliases, relations, and version-stamped cached content
for datums that live in other stores, such as GitHub, Asana, or Linear. The native store is where an application keeps
its own information as datums that follow the DNA model, such as the messages cynapse's agents use to communicate,
which the command center then shows as ongoing threads and where the Council posts messages and gives directions.

## Goals

- G1 (induced, checkpoint dna-store-requirements "Consumers") An application keeps a datum in DNA and finds it again by identity, alias, role, relation, or set membership.
- G2 (induced, checkpoint dna-store-requirements "Consumers") An application connects datums that live in other stores to DNA, and sees the same datum under one identity however many stores or aliases it has.
- G3 (induced, checkpoint dna-store-requirements "Consumers") An application learns what changed since a point it names, and whether cached content is fresh, stale, or unknown.
- G4 (induced, checkpoint dna-store-requirements "Consumers") Several applications share one DNA store, each with its own instance schema (Q11).
- G5 (tentative, owner 2026-12-19 session "I think that is feasible, as we get info from external stores, we should have access to them too") An application writes changes to a datum that lives in GitHub, Asana, or Linear through DNA, and the change lands in that store, which stays the datum's home.

## Non-goals

- N1 (directed, checkpoint dna-store-requirements "Settled decisions") Choosing the database, the implementation language, or the build.
- N2 (directed, owner 2026-12-19 "one package") Separate packages or separate specs for the store, the command line, the service, or an endpoint for programs. They are ways into one package, `packages/dna`, and belong under Entry points of use cases.
- N3 (induced, checkpoint dna-store-requirements "Consumers", dna-as-system ownership table) Claims, routing, and assignment of work. These stay in the applications.
- N4 (induced, spec.md "Implementing DNA in a store", principle 5) Replacing the external stores. DNA does not become the home of an issue that GitHub, Asana, or Linear owns.
- N5 (induced, checkpoint dna-store-requirements "Open questions", F23) Defining any application's instance schema. Each application owns its own; Q7 asks only what format DNA accepts.
- N6 (retired, the Council rejected it, owner 2026-12-19 session: "I think that is feasible, as we get info from external stores, we should have access to them too"; replaced by G5) Writing changes back to GitHub, Asana, or Linear.
- N7 (approved, owner 2026-12-19 "q32: yes", answering whether one spec covers the whole DNA system) The spec is one for the whole DNA system, split into child specs by capability once the use cases settle (K1), never by delivery.
- N8 (assumed, cold judge) Moving an application's existing data into DNA.
- N9 (induced, spec.md "Implementations") Settling change across cyber-truss artifact-sets: its criteria, their join, and its controllers stay in cyber-truss.
- N10 (induced, spec.md "Open questions") Settling the model's own open questions, such as two-ended relation rules, semantic uniqueness, and the relation vocabulary. spec.md owns them, except erasure and history detail, which Q4 and Q5 take up for the store.

## Key terms

- K1 (induced, sdd spec-controller split rule) Capability: something an actor can name and get from DNA, such as keeping and finding datums, connecting other stores, or the change feed. Child specs are named by capability.
- K2 (induced, spec.md "Terms") Datum, value, latest, relation, event, role, world time, author time, and instance have the meanings spec.md gives them.
- K3 (induced, spec.md "Implementations") Native datum: a datum with no other home, whose values DNA itself holds.
- K4 (induced, checkpoint dna-store-requirements "Goal") External datum: a datum whose values live in another store, such as GitHub, Asana, or Linear. DNA holds only its identity, aliases, relations, and cached content.
- K5 (induced, spec.md "Identity") Alias: another handle that resolves to the same identity, such as a transferred issue's old native ID.
- K6 (induced, spec.md "Implementing DNA in a store", checkpoint dna-store-requirements store requirements draft 6) Version stamp: the marker on cached content that tells which version of the original it was taken from, so DNA can report the content fresh, stale, or unknown.
- K7 (induced, .research/dna-as-system F9) Change feed: the ordered record of changes that an application reads from a point it names.
- K8 (induced, checkpoint dna-store-requirements "Goal") Connection layer: identity, aliases, relations, and version-stamped cached content for external datums.
- K9 (directed, owner 2026-12-19 session "There are two stores in DNA. one is the meta-store") Meta-store: the store that holds identity, aliases, relations, and version-stamped cached content for external datums. It is the connection layer (K8).
- K10 (directed, owner 2026-12-19 session "Another one is an actual store that the consuming application can use to store information following the dna model") Native store: the store where an application keeps its own information as native datums (K3) that follow the DNA model.

## Actors and goals

- A1 (directed, checkpoint dna-store-requirements "Consumers") cynapse, an application on DNA.
  - A1.1 (directed, owner 2026-12-19 session "cynapse needs an actual store to store the messages for the agents used to communicate") Keep the messages its agents use to communicate in the native store, ordered per subject datum, with edits to a body recorded (Q6).
  - A1.2 (induced, checkpoint dna-store-requirements "Consumers") List work by state, as threads.
- A2 (directed, checkpoint dna-store-requirements "Consumers") cyber-truss, an application on DNA.
  - A2.1 (induced, checkpoint dna-store-requirements "Consumers") Group artifacts into sets by list, by rule, or frozen by hash.
  - A2.2 (induced, checkpoint dna-store-requirements "Consumers") Learn which artifacts a change reaches, and which cached content is stale by version stamp.
- A3 (directed, checkpoint dna-store-requirements "Consumers") project-tracker, an application on DNA.
  - A3.1 (induced, checkpoint dna-store-requirements "Consumers") Refer to issues, epics, and initiatives in GitHub, Asana, or Linear under one identity, with aliases kept on transfer.
  - A3.2 (induced, checkpoint dna-store-requirements "Consumers") Relate datums across stores, and record status and assignment changes as world-time events.
- A4 (directed, checkpoint dna-store-requirements "Consumers") cyberfleet, an application on DNA.
  - A4.1 (induced, checkpoint dna-store-requirements "Consumers") Read the ready work, with its states and relations, from DNA while claims and routing stay with it.
- A5 (directed, checkpoint dna-store-requirements "Consumers", owner Q30) The command center, the software factory built from cynapse, cyber-truss, project-tracker, and cyberfleet.
  - A5.1 (induced, checkpoint dna-store-requirements "Consumers") Serve several instances from one store, each with its own instance schema.
  - A5.2 (induced, checkpoint dna-store-requirements "Consumers") Show pending and ongoing work across projects, kept current from the change feed.
  - A5.3 (induced, checkpoint dna-store-requirements "Consumers") Take a new idea in as a datum related to a project.
  - A5.4 (directed, owner 2026-12-19 session "Those messages are consumed in the Command Center to show on-going threads") Show ongoing threads from the messages cynapse keeps in the native store.
  - A5.5 (directed, owner 2026-12-19 session "allow Council to post their own messages and give directions") Let the Council post its own messages and give directions on a thread.
- A6 (tentative, owner 2026-12-19 session "I'm imagining it should be a cli supports starting the service, crud in cli, and endpoint such as mcp or alternatives") A person or a program that works with datums directly, without an application between.
  - A6.1 (tentative, owner 2026-12-19 "imagining") Inspect what an application stored, and correct a datum.
- A7 (induced, spec.md "Implementing DNA in a store", principle 5) The owner of an external store, who never invokes DNA and is affected by what it caches and relates.
  - A7.1 (induced, spec.md "Implementing DNA in a store") Keep the external store the home of its datums, with DNA's cache never taken for the original.
- A8 (directed, owner 2026-12-19 session "allow Council to post their own messages and give directions") The Council, the person who owns the work, reaching DNA through the command center.
  - A8.1 (directed, owner 2026-12-19 session "post their own messages and give directions") Post its own messages into the agents' threads and give directions, and see them kept beside the agents' messages.

## Open questions

- Q1: Is a change recorded and reported per field, or per whole value? Recommendation: per field (spec.md "Values and change", dna-pure-store O29). (Raised by checkpoint dna-store-requirements F18.)
- Q2: Who orders a datum's values in author time: one writer for the whole store, one per datum, or one per channel (cynapse ADR-0003)? The answer decides whether two writers may change one datum at the same time. (Raised by checkpoint dna-store-requirements F20.)
- Q3: What rules govern IDs DNA mints? Recommendation: never reused (dna-as-system F2), and never a hash of content (dna-as-system, on Scion and Pando). (Raised by checkpoint dna-store-requirements F21.)
- Q4: After erasure, must the content be gone from everything DNA holds, or only unreadable (dna-pure-store O32, O33)? Either way a tombstone keeps the identity and the fact of erasure. (Raised by dna-pure-store Q21.)
- Q5: Must every past value of a long text be readable whole, as it was written? Recommendation: yes; how it is kept is design. (Raised by dna-pure-store Q22.)
- Q6: spec.md says an edit adds a value under the same identity, and cynapse ADR-0003 says an edit is a new entry. Which holds? Suggested: a message is an event datum with roles, and a body edit is an author-time correction. cynapse decides. (Raised by checkpoint dna-store-requirements F22.)
- Q7: What is the concrete format of an instance schema? cynapse will be the first instance. (Raised by checkpoint dna-store-requirements F23.)
- Q8: Where does a thread's state live: on the thread datum, on the work datum it is about, or derived from the thread's events? Recommendation: derived from events, with a stored latest view (spec.md "Time"). (Raised by checkpoint dna-store-requirements Q31.)
- Q9: What does removing a datum mean in a pure model, and when is cached content "unknown" rather than stale? Recommendation: removal is a tombstone event (see Q4); unknown means the external store gave no version marker. (Raised by cold judge.)
- Q10: Do GitHub, Asana, and Linear expose a version marker and transfer events DNA can read, and let DNA write changes back with the access an application already has (G5)? Evidence is due from the store-fit research. (Raised by cold judge.)
- Q11: How do applications that share one store stay apart: by context (spec.md "Context" makes it the unit of access control), by instance, or not at all unless a relation or set joins them? Recommendation: by context. (Raised by cold judge.)
- Q12: Does DNA refresh cached content from the external stores itself, or only report it stale and leave refreshing to the application? Recommendation: DNA reports, and refreshing is its own capability decided with Q10. (Raised by cold judge.)
- Q13: Must what the meta-store holds be the same on every machine and session that uses it, or may each machine keep its own? Recommendation: the same everywhere, since identities and relations are shared facts (dna-as-system F2, F3). (Raised by owner 2026-12-19 session, "for the meta-store, how and where are we saving them?")

## References

- [spec.md](../../../../../spec.md): the authority on the DNA model.
- [vision.md](../../../../../vision.md): the owner's intent and analysis (cite as "vision F12").
- [dna-as-system](../../../../../.research/dna-as-system/conclusion.md): layering, storage options, F9 the derivation index.
- [dna-pure-store](../../../../../.research/dna-pure-store/conclusion.md): Datomic fit, erasure, O29 to O33, Q21 to Q23.
- [cynapse-on-dna](../../../../../.research/cynapse-on-dna/conclusion.md): sets and algebra findings.
- [dna-prior-art](../../../../../.research/dna-prior-art/conclusion.md): prior art for DNA.
- Research: the idea and its prior art are covered by the dna-as-system, dna-pure-store, cynapse-on-dna, and dna-prior-art research linked above. The store-fit research, which scores databases against this spec's criteria, is deferred to the design step by the owner's settled order (checkpoint dna-store-requirements).
