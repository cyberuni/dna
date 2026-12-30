# DNA decision log

Why DNA is the way it is. Each entry says who decided, why, what else was considered, and what
would change it. Labels are local to this file and never reused. **Owner** means the owner said
it. **Agent** means Claude chose it under the owner's 2026-12-22 request to research and create
DNA; the owner may overturn any of these.

This page holds reasons, not the current rules. What DNA means is in [`spec.md`](../../../spec.md), what it must do is in the specs
under `.agents/spec/`, and how it is built is in [design.md](design.md). When a later decision changes an earlier one, the outdated
words are cut from the earlier entry, and a link to the later one takes their place. Git keeps the old words:
`git log -p -- packages/dna/docs/decisions.md`.

## What DNA is

**D1. Everything is a datum, and anything can be attached to a datum by attaching another.**
Owner, 2026-12-22; wording by the agent.
Why: the owner named it the essence of DNA. Metadata, connections, time, type and corrections
all follow from it.
Alternatives: two clocks as the core (they turn out to be two kinds of attached information);
record plus query as the core (true, but it follows from this).

**D2. Reading is separate from capturing. State is a query.** Owner, 2026-12-22.
Why: the same record can answer "now", "at chapter 10" and "as we believed last week".
Limit: a query cannot recover a difference that was not captured. A birthday and a typo fix both
take an age from 30 to 31, so an event and a correction must differ at capture.

**D3. The smallest thing captured is a datum such as "Ann's age is 31", not a whole object.** Agent.
Why: two edits to different fields never collide, and each fact can carry its own source and time.
Alternative: a whole value per change, as `spec.md` said then. Simpler to store, but a change to
one field then rewrites all of them.
Would change it: fact-per-field reads proving too slow at the expected scale.

**D4. A plain field is an attached datum in the model, and a store may keep it inline.** Agent.
Why: the model keeps one kind of thing, and storage stays cheap.
Alternative: fields as content inside the datum. Rejected because it brings back two kinds of
information, which is close to O28, which the owner rejected.
Risk: inline and attached forms must give the same answers. Tests must hold this.

**D5. A datum's connections are fixed when it is created.** Agent.
Why: "never changes" then has no exception. A father learned later is a new datum attached to the birth.
Alternative: let events gain participants. Easier to read, but it makes connections mutable.
Would change it: gathering later additions making everyday queries slow or hard to write.

**D6. A role name is itself a datum.** Agent.
Why: it can then be described, translated, and matched to another store's name for the same role.
Alternative: plain text names. Simpler, but two spellings of a role can never be related.

**D7. Identity is minted, or is the native ID of the owning store. It is never a hash of content.**
Agent, from `spec.md` "Identity".
Why: two equal statements by two people must stay two datums.
Alternative: identity by content, as OpenCog does. It removes duplicates for free but merges
things that only look the same.

**D8. Two stores: a meta-store for datums that live elsewhere, and a native store for datums with
no other home.** Owner, 2026-12-19.
Example from the owner: cynapse keeps its agents' messages in the native store, and the command
center shows them as threads.

## The product

**D9. One package, `packages/dna`.** Owner, 2026-12-19. The CLI, service and agent endpoint are
ways into it. The owner's list of ways in was hedged ("I'm imagining"), so it can still change.
Alternatives: a separate `store` package, or a package per way in.

**D10. Writing back to GitHub, Asana and Linear is in scope.** Owner, tentative ("I think that is
feasible"), 2026-12-19. This replaced an earlier non-goal. It comes after reading works, because
a wrong write lands in someone's real tracker.

**D11. Five uses are the acceptance tests:** agents talking, writing fiction, work across tools,
what went stale, and memory. Agent.
Why: they come from the owner's own consumers and the original purpose of DNA. Fiction is included
because it tests time and scope hardest.

## How the work is done

**D12. Research, then model, then requirements, then build.** Owner agreed to the order on
2026-12-17. The agent put the model before the requirements on 2026-12-22, because the model
changes what the store must hold. The sdd requirements draft was paused then with its questions open.

**D13. Every candidate database is scored on the same 16 requirements.** Agent.
Why: separate reports would otherwise not compare.
Scale: the brief's 10 million datums was the agent's estimate. The owner confirmed it on 2026-12-22 as a minimum: "yes, and
could be more", because an application may store knowledge at an atomic scale and build a network from it. The
50 ms read goal is still the agent's.

**D14. HyperGraphDB, AtomSpace and about 20 databases are studied in parallel.** The owner named the
first two; the agent added the rest so that "build our own" is compared with real options.
The agent read "OpenClock" as OpenCog.

**D15. TypeDB is researched after all, with the owner's approval.** Owner, 2026-12-22, including running its official
Linux program in a temporary folder. Before that, the harness's automated check had refused the run, labelled "Undermining
Oversight", and the agent did not work around it. The result is D40.

**D16. (Ended.) Work was kept on the branch `feat/dna-store`.** Owner, 2026-12-22. The branch is on `main` since 2026-12-23
([dna#22](https://github.com/cyberuni/dna/pull/22)). What still waits for the owner's yes is in D41 and D111.

**D17. The parent issue has no `epic` label.** Agent. The repository has no such label, and the
filing skill allows creating one only on an explicit yes.

**D18. Screaming architecture outside, clean architecture inside, built with SDD v2.** Owner,
2026-12-22; the shape is the agent's, taken from cyber-asana's `AGENTS.md`.
Folders are named for what DNA does, never for a layer:

- **Capability folders**, such as `datums/`, `queries/`, `sets/`, `staleness/`, `changes/`, `erasure/` and
  `sources/` (GitHub, Asana, Linear). These names were provisional. The folders that exist, and where the CLI and MCP bindings live, are in `design.md`. Each holds its use
  cases, the port it needs from storage, and its own CLI and MCP bindings.
- **The model at the center** knows nothing about storage, files, the network or MCP.
- **The database is an adapter behind a port.** An in-memory adapter and the real one pass the same
  acceptance tests, so the engine can be replaced. This also lowers the risk in D14 and D15.
- **One composition root** wires them, and a test fails on a forbidden import.
- **The dashboard and the examples use only the public interface.**

Each capability gets its own design spec under `packages/dna/.agents/spec/`, and no code is built
before its spec is ready.
Alternative: folders by layer (`domain/`, `infrastructure/`). Rejected because it hides what DNA does.
Risk: a port that is too generic hides what the engine is good at. Ports are named for questions DNA
asks, such as "what is attached to this datum in this role", not for tables.

**D19. A query says whose datums count.** Agent, from F32 in [model findings](model-findings.md).
A question counts everybody, and can filter by who recorded what it gives (D233).
Why: a reader can still ask what one person said, and with its history also what was corrected since.
Alternative: let only a datum's owner attach corrections. Rejected because it ends openness, and because a
rejected correction is still worth recording.

**D20. What limits a fact is captured with it, all or nothing, and a plain query leaves out facts scoped
elsewhere.** Agent, from F33.
Alternative: return everything and let the reader filter. Rejected because a story's facts would read as real.

**D21. An edit replaces a fact about a thing, never the thing.** Agent, from F34.
Alternative: a new entry that refers to the old one, as cynapse ADR-0003 does. Rejected for DNA because order
and replies attach to the wrong entry.

**D22. A stored answer records its question as well as what it read.** Agent, from F35.
Alternative: record only what was read. Cheaper, but it misses new datums that should change the answer.
DNA cannot keep questions yet, so a kept answer names the part it read (D94). New datums are not matched against stored questions:
what went stale is worked out when somebody asks (D93).

**D23. How a field is read is a datum attached to the field.** Agent, from F36.
Alternative: fixed rules in code. Simpler, but each application needs different ones.

**D24. DNA is not built on HyperGraphDB.** Agent, from
[the research](../../../.research/hypergraphdb/conclusion.md).
Why: it runs only inside Java, one process may write at a time, and it keeps no history. One person maintains
it, and its last tagged version is 1.3. Its shape is close to DNA's, so this is about fit, not the idea.
Checked by the agent in the source: removal cascades through links, and replace keeps the identity while
overwriting the value. The performance numbers were not re-checked, and nothing was run.
Alternative: a Java service around it. Rejected because DNA would still write the history, the time
queries, the change feed, the protocol and the client.

**D25. Erasing content never removes or changes what is attached to it.** Agent, from D24's research, F2.
Why: in HyperGraphDB one removal can delete everything linked to an atom, recursively. In DNA what is
attached is the history.

**D26. The index of what is attached is written in the same transaction as the datum, and is keyed by
target, role and type.** Agent, from the same research, F1 and F4.
Alternative: build the index later in the background. Rejected because a reader could miss a fact just written.

**D27. DNA is not built on AtomSpace: not the classic version, Hyperon, MORK or the Distributed
AtomSpace.** Agent, from [the research](../../../.research/atomspace/conclusion.md).
Why: all four treat two equal links as one, the opposite of D7. Each also has a practical blocker. Classic lets
one process open a database and needs a source build. Hyperon keeps nothing on disk. MORK has no licence
file on its main branch. The distributed one needs several servers.
Checked by the agent: Hyperon 0.2.10 answered a reverse lookup over 400 datums and aborted at 700. The
classic, MORK and distributed verdicts rest on the researcher's reading of the source.
Alternative: put a minted ID inside each atom. It works, and was tested, but every datum and query gains a
level, and the practical blockers remain.

**D28. A content hash may be an index for finding duplicates, never an identity.** Agent, from the same
research, F1. This refines D7: it keeps the useful part of OpenCog's design.

**D29. An inline field is still a datum, and is searchable like one.** Agent, from the same research, F3.
Why: AtomSpace split fast-changing values out of its atoms, and they lost both search and history. This is the
risk named in D4, seen in a real system.

**D30. A datum and all its index entries are saved in one transaction, or not at all.** Agent, from the same
research, F6. It strengthens D26.
Why: classic AtomSpace writes them separately, so a crash could hide a link from lookup for good. That is
the researcher's reading of its code; it was not reproduced. The proof stage tests DNA for it.

**D31. DNA is its own layer on SQLite.** Agent, from
[the research](../../../.research/dna-store-fit/conclusion.md). TypeDB was looked at later, and changed nothing (D40).
Why: it was the only candidate to pass every hard requirement. It embeds, needs no administrator, has full-text
search, and answered lookups in under 1 ms at 10 million datums.
Alternatives: PostgreSQL bundled inside DNA (truly concurrent, but a hidden server to manage); redb (Rust only, with
many-process writing seven weeks old); LMDB (no queries or text search).
Strongest case against: in 2026 at least four tools with many agents on one file reported corruption, some with no
proven cause. D32 is the main defence. DNA also pins its SQLite version, checks integrity, and never
copies or replaces a live file.
Would change it: corruption in DNA's own crash tests.

**D32. One local service owns the file. The CLI, agents and dashboard go through it.** Agent.
Why: measured on this machine's disk, each flushed commit takes about 3 ms, so separate writers share only about 200
commits a second, and one of eight took nearly all of them. A single writer can group everyone's writes; 100 datums
per commit reached about 16,000 a second. It also keeps Windows and WSL off one shared file, and
reduces the corruption risk in D31.
Alternative: every process opens the file. Simpler with nothing to start, but slower, unfair and riskier.
Cost: the service must start itself when first needed, so nobody has to manage it. The library can still open
a store directly when it is the only user, as in tests.

**D33. A write is confirmed only once it is flushed to disk.** Agent.
Why: DNA holds the only copy of its native datums. Grouping keeps this affordable.
Alternative: SQLite's faster setting. It was over 30 times faster for single writes, but a power cut can lose the
last confirmed writes.

**D34. (Replaced by D38.)** It chose the language that DNA is written in.

**D35. The specification was tested by a reader who built it from the text alone, and 19 findings were fixed.**
Agent. The changes that matter:

- A fact's scope and time are connections of the fact itself, not datums attached to it. This is simpler and closes
  the gap D20 worried about. It narrows "nothing attached is special" to "nothing connected is special".
- A correction can be corrected, and may name only earlier datums, so the chain always ends.
- A later fact by someone else ends an earlier one only when it says it follows it. Otherwise the two disagree.
  Alternative: the later one always wins. Rejected because it hides disagreements.
- When a cause is withdrawn, its effects are marked in doubt. Alternative: withdraw them too. Rejected because DNA cannot know
  that the effect was false. The owner's vision says every datum tied to a changed point "has to change"; this only flags them.
- A schema says what a view includes at first, and only an author it includes can include another.

**D36. Two of the owner's earlier decisions are restated.** Owner, 2026-12-22: asked to confirm both, the owner answered
"ok. record as needed. Sure".

- Before: a datum is an identity with a series of values. Now: each value is a datum of its own, attached to the
  thing. The thing still keeps its identity through corrections, which was the point of the decision.
- Before: a value may be overwritten until something depends on it. Now: drafts are not captured, and a captured
  fact that was replaced may be dropped when nothing depends on it. The effect for a person typing is the same.
- "Latest" as a movable reference is kept: it is the answer with every setting at its default.

**D37. Six rules were settled in a second review, before building.** Agent.

- A new fact names what it replaces, so withdrawing it restores the earlier value. Alternative: a separate correction datum.
  Rejected because undoing an edit could leave the field empty.
- "Current" returns everything that still holds, never just the newest, so disagreements show.
- A scope names its own timeline.
- A merge or a later fact counts only when its author does.
- The store assigns author time, always increasing. Otherwise a back-dated recording would change past answers.
- A replacement takes over the place of what it replaced, including what followed it.

Not reviewed a third time. The core's tests check these rules directly.

**D38. DNA is written in Rust and ships as one file that needs no Node.** Owner, 2026-12-22, for the
requirement: asked whether DNA must run on machines without Node, the owner said yes. The agent had said Rust follows from that.
It replaces D34 before any product code was written.
What it also brings: commands start in about 1 ms, and loading was 1.7 times faster in the research's test.
What it costs: the owner's other tools are TypeScript, so they reach DNA through its service, not as a library
in the same process. A small TypeScript client covers them. SQLite is compiled in, which pins its version as D31 asks.
Alternative: TypeScript bundled with Node into one file. Rejected because Node still calls that feature under active development.
What stays: the engine (D31), the single service (D32), and the architecture (D18). In Rust, capability folders are
modules, ports are traits, and a test still fails on an import that points the wrong way.

**D39. A one-page North Star is kept at the top of the repository, and every session reads it first.** Owner, 2026-12-22: "always
keep a good representation of what DNA is so that you are not lose track of the North Star." The page and its drift
check are the agent's wording.

**D40. TypeDB is not reused. DNA keeps its own layer on SQLite.** Agent, from `.research/typedb/`. This confirms D31.
Its links are the closest match found, but it runs only as a server, erased content stayed in its log, undeclared roles are
refused, and version 3.15.0 gave wrong answers without an error in the researcher's tests. An embedded release would remove only the first.
Adopted from it: refuse a rule that reaches itself through "not" or a count, and name the cycle; keep roles as data; keep
datums that connect nothing; test each question two ways. Weakness: tested on memory-backed storage, up to 3 million facts.

**D41. While the owner is away, the agent decides and records.** Owner, 2026-12-22: "again, I'm afk. make decision to reach our
goal". The agent reads this as covering choices about the design and the build. It still asks before merging to `main`,
publishing, writing to real items in other stores, changing repository settings or billing, and deleting work.

**D42. The framing record [ADR-0001](../../../docs/adr/0001-what-dna-owns.md) is adopted.** Written by another session and reviewed by
the agent, who adopted it. The owner answered its five open questions there on 2026-12-22, from one-line summaries: "yes to all your
recommendations". The owner did not say they had read the record itself. The answers:

- DNA refreshes what it saw in other stores itself, as a later capability. Until then it reports staleness.
- It uses the access the person running it already has, and stores no token.
- A connection is readable only by someone who may read everything it connects.
- What a program that suggests connections records is now D231.
- A store belongs to one machine for now. Sharing between machines is designed before anyone relies on two.

**D43. Two gaps in the specification are closed.** Agent, from the same review. A datum may live in several contexts, because an
Asana task can be in several projects. Seeing an unchanged end of a connection again is the same claim, so a
withdrawal is not undone by the next look at the other end.

**D44. A minted identity is the store's random ID and a number that only goes up.** Agent. The words of DNA are apart from these (D117). It keeps indexes small and never collides
between stores. The weakness and the alternative are in [design.md](design.md).

**D45. Asking is a pure function over a small port.** Agent. Adapters find datums and never decide whether one counts. Alternative: write
the rules as SQL. Rejected because the rules would then exist once for each adapter and could not be checked against a plain scan.

**D46. (Ended by D100.)** It was about where the documentation site is shown.

**D47. Eight flaws found while writing the requirements are fixed in the specification.** Agent. The main ones: a replacement also
corrects what the replaced fact corrected; it takes over the source; "later" means a later start, then a later recording; only DNA writes
recordings; a fact is dropped only when every view counts it as corrected. The starting vocabulary gained roles for a schema.

**D48. The five requirement specs are ready, and the core is built from them.** Agent. They passed the readiness check after three
rounds by an independent judge. They ask the owner to confirm 21 assumptions, and the build follows each assumption until the owner answers.

**D49. A change is a recording, and a point in the change feed is one too.** Agent. An erasure and a drop are recorded as datums, so the
feed is the list of recordings in order and needs no table of its own. design.md first planned one.

**D50. A dropped fact leaves its connections behind, without its content.** Agent. Its replacement still takes over its scope, times and
source, so later answers stay right, and an answer that needed the dropped fact can say so. The cost is that dropping frees
only the content. Alternative: remove it whole, and copy what the replacement took over. Rejected because a datum never changes.

**D51. The endpoint for agents is written by hand.** Agent. DNA needs five methods of MCP, over standard input and output.
The official Rust library asks for fourteen more packages. The endpoint speaks the protocol of 2026-07-28 and the older ones,
because many agents still open with `initialize`. If DNA needs MCP over the network, or tasks, take the library.

**D52. An agent cannot say who it is.** Agent. `dna mcp --by` fixes the author when the agent is set up, and a call
that claims another one is recorded under the agent's own identity. Without it, agents could speak as the Council. This guards
against mistakes, not attacks: a process of the same user can read the key and ask the service itself.

**D53. In JSON, names of keys use underscores, and causes and requests use hyphens.** Agent. Keys are then easy to use from
TypeScript. Roles keep their own names, such as `starts_at`, because they are datums.

**D54. A file that is shorter than its header says is checked by SQLite before it is called damaged.** Agent. A test found that a
process which stops while SQLite folds its log into the file leaves such a file, with nothing lost.

**D55. The ways in were built before they were specified, and their spec comes now.** Agent. This broke the rule in `AGENTS.md`.
Only the shared rules, R23 and R24, stood in a ready spec. The spec is written from what the behavior should be, the code is then
checked against it.

**D56. The fields `name` and `text` are in the starting vocabulary.** Agent. D89 and D119 added more fields. An edit replaces a fact, never a thing, so a name or a message
that is the content of its own datum can never be changed. Without shared fields, every application makes its own, and
one cannot show the names and messages of another. Alternative: let each view name its fields in its schema. Rejected for these two,
because almost every use needs them. What would change it: a use where one thing needs several kinds of name, which can still add its own fields.

**D57. Lists of members and of connections come in pages.** Agent. A thread can hold a million messages, and the dashboard must open it.

**D58. A merge gathers facts, and what D302 adds.** Agent. A state gathers the facts of merged datums. The requests for connections and
steps answer for the datum that was named, because they tell a program of the network as it was recorded. The merge is among the
connections, so a program can go on to the other one. The items of merged lists are gathered since D302, and D310 says how. Datums that
are merged are in a view together (D165). What would change it: a use where people keep missing what else is attached to a duplicate.

**D59. A moment that is not on one of the timelines asked about refuses the whole question.** Agent. "Chapter 5" means nothing for facts
outside the story. An answer for only some of the scopes could be taken for the whole.

**D60. A browser gets its own session, and never the key of the store.** Agent. `dna open` asks the service for an address that works once,
for 5 minutes. The first use gives the browser a cookie that scripts cannot read, and the address is spent. A request from the
page counts only with that cookie, with the origin of the page, and with the number of this machine as its host. So another web page, or a
name that leads to this machine, cannot use the session. A session cannot let others in or stop the service. Known limit: another user of
the machine who lists processes in the moment the browser starts could use the address first. The person then sees that it was used.
Alternative: put the key in the address. Rejected, because browsers keep addresses in their history.

**D61. `direction` is a type of the starting vocabulary.** Agent. Every reader must be able to tell a direction from an ordinary message
(R652), also one that knows nothing of the application that posted it. Alternative: let each application name its own type. Rejected for the
same reason as in D56.

**D62. Posting is a request of its own.** Agent. A message must come after every message the thread holds (R649). A page that reads the
last place and then captures can be overtaken by another one, so the thread that writes finds the place. Agents get the same request, and
need not count. A message after one that has no place gets none either, because those come last, in recorded order.

**D63. The dashboard is plain HTML, CSS and JavaScript inside the program.** Agent. It has no framework, no build step and no package, so
`cargo build` makes the whole product, nothing has to be updated for safety, and the page works with no network. Its tests drive a real browser,
also without a package. Alternative: Astro or React, as the documentation site uses. Rejected, because the page is small and DNA must be one
file. What would change it: a dashboard that others extend with pages of their own.

**D64. What the browser remembers of a person is in a cookie.** Agent. Each start of DNA has another port, and a browser keeps the
storage of a page for each port apart, while cookies are shared. So the author and the choice of light or dark stay. The cookie holds
a name and an identity, and nothing secret.

**D65. The TypeScript client lets the program find and start the service.** Agent. It runs `dna door`, which starts the service when none runs and
says how to reach it. So the rules for starting, for versions and for unsafe places stay in one program. The client sends its requests
over HTTP itself, and it has no dependency. The secret passes through a pipe that only the two processes have. Alternative: write those rules again
in TypeScript. Rejected, because two copies drift apart. The types are written by hand, and a test compares them with real answers.

**D66. Facts of one capture end each other when one starts later.** Agent. R213 said that they never do, which `spec.md` does not say. A trial with a real
agent showed the harm: told that Maria was 41 and turned 42 in March, it captured both at once, and DNA called her age a dispute. The
exception stays for facts that start together, because one capture gives those no order in time.

**D67. Two replacements of one same fact always disagree.** Agent. A replacement keeps the source of what it replaced, so the rule for later facts
would let the one that starts later win. Two people who fix the same fact differently would then never see that they disagree.
Alternative: let the later start win. Rejected, because it hides a conflict.

**D68. A question with no number has a stated one.** Agent. A part gives 100, and following connections gives 1,000, and both say when there is more. The
program already did this, and no criterion said so. A question for all members, not for a part, still gives all. Alternative: refuse a question without a number.
Rejected, because a first try should work.

**D69. A total names the facts in it that are in doubt.** Agent. A field read as a sum gives the number and not its facts, so nobody
saw that one of them rested on a cause that was corrected later. `spec.md` says such effects are reported as in doubt. The total is
still given, because the fact itself is not corrected. Alternatives: leave the fact out, or give no total. Both rejected, because
the store would then decide what only a person can.

**D70. A copy is a store, and never gives an identity that another copy gives.** Agent. The person asks for a copy with one command and names its
place. The copy is one file, and opens like any store, so going back to it needs no second command. Everything it holds keeps its identity.
When it is first opened, it draws a mark of its own for whatever it records from then on, so a copy put in several places is safe too.
Measured on 2026-12-22: SQLite wrote a whole copy of a 754 MB file in 3 seconds while 174 captures went on, and the slowest waited 0.35 s.
Alternatives: copy the files by hand, which loses the newest captures when the log beside the file is missed; or a separate form for backups with a
command to restore it. The second was rejected, because it is one more thing to learn at the worst moment. What would change it: sharing a
store between machines (D42), which needs copies that can be brought together again.

**D71. An erasure names the copies that may still hold the content.** Agent. DNA records each copy it makes as a datum, before it starts to
write it, and the copy holds nothing recorded after that. An erasure then says which copies were begun while the store held the content, and the person erases there too, by the same identity.
DNA does not reach into copies by itself, because a copy may be on a disk that is not there, or was moved. Alternatives: say nothing, which
leaves a person sure that a pasted secret is gone when it is not; or refuse to copy. Both rejected. Nobody but
DNA can write or erase such a record, and a withdrawal by anyone else has no effect, or a copy could be hidden from an erasure.

**D72. Agents and the dashboard cannot make a copy.** Agent. A copy writes a file at a place that the request names. An agent can be misled by
what it reads, and could be made to write everything a store holds to a folder that others see. The person has the command line.
A place where a store cannot be kept, such as a network drive, or a disk that cannot keep a file from other users, is refused too. The finished copy is one file, so the person can move it there.

**D73. A drop names its view.** Agent. A drop cannot be undone. An agent whose way into DNA was set up with a fixed view is
different from a person who types: a person chose that view for it, so it counts for a drop (R16, R24). The command line has no
command for a drop (D147). D144 gave the variable for the view its name.

**D74. Asking for none is a mistake, not a small number.** Agent. A request with `most` of 0 was refused for agents, taken as 1 by most requests, and
answered with nothing by another. It is now refused everywhere, so a request means the same through every way in (R24). Likewise, what looks
like an identity is never taken for the name of a new person, in setting up a view as in posting.

**D75. Attention and consolidation are a later capability.** Owner, 2026-12-22, who compared dropping with a brain that discards what it no longer
needs, and agreed to the agent's proposal to add this to the plan. The shape is the agent's: what matters is attached and chosen in a
question, and summaries name what they came from. Alternative: forget what is rarely used, as a brain does. Rejected by the agent, because
what is rarely asked for can still be true and needed.

**D76. Serving cynapse comes first.** Owner, 2026-12-22: "focus on serving the needs of cynapse first". The agent had proposed finding by words next,
then a test of DNA as memory for agents. Both now come after what cynapse needs. The agent keeps copying a store at the front, because
it is specified already and a store of messages needs a backup. The steps are in `plan.md`. The owner's idea of looking up phrases in the
network is recorded there as an idea to test, not as a decision.

**D77. How a copy is made.** Agent. The steps are in `design.md`. SQLite's backup interface writes the pages, not `VACUUM INTO` as in the first
trial, because only the backup can start from a moment that DNA holds on to, so nothing recorded later slips in (R700). A hard link puts
the file in place, because a rename would replace what is there. So a drive without hard links is refused, which are mostly the drives that
cannot keep a file private either. A service whose file was replaced folds its log into the old file and leaves. One whose file is gone refuses
requests, where it went on before, because what it confirmed then would be lost.

**D78. The command line stops trying after 15 seconds, not 18.** Agent. The promise is 20 seconds (R549), and on a busy machine the time to
start and end the process took more than the 2 seconds that were left.

**D79. The icon is two strands of datums that meet in a datum.** Agent, because the owner asked for an icon on 2026-12-22. It reads as a
twist of DNA, and it shows the key point of the model: a connection is a datum too. It was the clearest of three at 16 pixels.
The others were a small network of three datums, and a longer helix. The owner can choose another.

**D80. What cynapse needs is built in the order G1 to G5.** Agent, on 2026-12-22, after trying its 20 goals
([results](../../../.research/cynapse-on-dna/goals.md)). All five are built (D85 to D89). G1 came first, because a person who erased a message was told it was erased
while its words stayed readable. G2 came next, because one addition settles four goals, and no caller can work around a race. G3 and G4 only saved requests. Alternative: a request of its own for claims, one
for registering, and one for writing back once. Rejected: they are the same rule, and each would add a word to the model.

**D81. Code is formatted and checked with Biome and the shared `@repobuddy/biome` config.** Owner, on 2026-12-22: "use the @repobuddo/biome config
like most of my other repos". `pnpm lint` runs it, and `pnpm check` starts with it. Agent: `archive/` is left as it was written, and so are the
files that the specification tools make.

**D82. cynapse is described on the site, with its use cases tried on DNA.** The owner asked for it on 2026-12-22. Agent: the extensions, the
criteria and the screens are proposals, and say so. Nothing was changed in cynapse's repository. Its own specification stays the
authority on what cynapse is.

**D83. cynapse is a communication network, and DNA is its memory.** The first half is the owner's, on 2026-12-22: "cynapse is a communication
fabric or network where agents and people communicates." It corrects the site, which had made the record the purpose. Agent: the second
half, and the uses that the 20 goals leave out, such as a person who starts a conversation. The order G1 to G5 stays, because
none of the five depends on those uses.

**D84. Five use cases of a network are added: start a conversation, join and leave, be told, know that it was read, and reach another machine.** Owner,
on 2026-12-22: "Yes add more use cases." Agent: they are UC21 to UC25 on the site, and cynapse's own specification is not changed. The first
four fit G1 to G5. The fifth is a new gap, G6, and is not next, because order, access, proof of the sender and erasing across
machines have to be settled together.

**D85. An erasure says what is left, and can take the facts of named fields along (G1).** Agent, on 2026-12-22. Erasing a message answered "erased" while its
words, a fact attached to it, stayed readable. The owner's rule stays: erasing removes nothing that is attached (R404), unless the request
names it. A request names the fields, as reading the members of a set does, so the word is not new. Every version of such a fact goes, because an
earlier version holds the same secret. A fact that the actor may not erase stays and is named. Refusing the whole request instead would let anyone keep
a person from erasing their own words, by attaching a fact to them. The answer names up to 100 attached datums that can still be read, and looks at
no more than 10,000, because a thing can have millions and the only writer waits meanwhile.
Alternatives: always erase the facts too, rejected because a fact can be by someone else and still be needed; a request only for messages,
rejected because a character or an issue has the same need; and a warning in the help alone, which is what there was.

**D86. A capture can name questions that must find nothing (G2).** Agent, on 2026-12-22. In the trial for cynapse, 8 agents looked, found no
holder, and all 8 claimed one thing. A capture or a post now takes `unless`: questions in the words DNA already has, `alias` (D145), `connecting`
and `state`. DNA asks them in the same step as it writes, so nothing comes between. When one finds something, nothing is captured, and the
refusal says what was found. This also makes it safe to send a request again when its answer was lost: attach an alias to what is captured,
and name that alias. A question about the past is refused, because "not there yet" is about now. When history was dropped, or a fact
has no place on the timeline, DNA cannot tell, so it refuses too. Alternatives: a lock that a caller takes and gives back, rejected because a
caller that stops never gives it back; a unique constraint in the schema, rejected because it refuses facts that disagree, which DNA must
keep; and a number that the caller gives each request, rejected because it covers only sending again.

**D87. A question can leave out what something else is attached to, and begin after a datum (G3).** Agent, on 2026-12-22. Not read, not dealt with
and not answered are one kind of question, and a caller had to read everything to answer it. `members` and `connecting` now take `without`:
conditions that each say what must not be attached, in the words of `connecting`. A condition may look one step away, because "who still waits
for me" is a fact about a message, and the answer is attached to the message. As a recording is a datum too, "not said by me" is a
condition like any other. Beginning after a datum is what a reading position needs. Alternatives: a state "unread" kept by DNA, rejected because
what counts as read or dealt with is the application's. How questions are put together is decided in D304.

**D88. DNA can check a store (G5).** Agent, on 2026-12-22. A check reads the whole file and says whether its parts agree and whether everything
that is connected is held. It changes nothing: repairing would mean guessing. The file holds no checksums, so content that turned into other
readable content may go unnoticed, and the answer must not claim more (D127 adds what a check compares). Alternatives: checksums for each page, left for later
because it changes the file and slows every write; and a check at each start, rejected because it takes long in a large store.
Measured on 2026-12-22 on the reference machine, with 10 million datums: a check took 8 to 10 seconds, and the slowest of 1,135 captures made
meanwhile took 72 ms.

**D89. The dashboard has an inbox, and lists only conversations as threads (G4).** Agent, on 2026-12-22. A person could see
everything and not what waits for them. Three fields join the starting vocabulary: `awaits`, on a message, with a person as its value;
`read_to`, on a thread, with the last message that its author read; and `dealt_with`, on a fact that says a message awaits someone.
They are facts like any other, so agents and applications can ask for them, take them back, and see who said them. Nothing is marked
by looking: a person who only watches leaves no trace. "Dealt with" is attached to the wait and not to the message, because one
message can wait for two people, and one of them cannot speak for the other. A set is listed as a thread when a message with a text
is among the last 100 of its members. Before, a timeline was listed too. Alternatives: let each view name the fields, rejected because
the dashboard would then show nothing until somebody configured it; keep what was read in the browser, rejected because agents have an
inbox too, and a person has more than one machine; and a type for threads, rejected because every set made so far would vanish from
the list. What would change it: cynapse needs other words.

**D90. The index of newest members holds only sets in which something was said.** Agent, on 2026-12-22. It held every set, so once a
list of threads left out other sets (D89), it had to walk past each of them: 4 seconds in a store of 10 million datums with 42,000
sets. A set now enters the index when one of its members gets a text, whichever of the two is captured first, and the question still
decides whether it is a thread. The same list takes 3 to 8 ms. Alternatives: stop looking after some number of sets, rejected because the list would then miss threads
and say nothing; and an index of threads exactly as K30 defines them, rejected because every new member would have to look at 100
others. What would change it: a store in which most sets have a text and are still no threads.

**D91. What waits for a person is found by looking at all that ever waited.** Agent, on 2026-12-22. With a million messages, it takes
330 milliseconds for somebody who answered 10,000 questions, and it grows with each. It is left so for now, because an index of open
waits cannot tell by itself what is open: whether an answer counts depends on whose datums count, the time and the scope of the question. It
could only say which waits have no answer from anyone. Alternatives, for when it matters: such an index, which makes the common case
fast; or that whoever asks remembers the oldest wait still open and begins there, which misses a wait whose answer is withdrawn.
What would change it: an agent that is asked thousands of things, or an inbox that opens in more than a second (browse#R621).

**D92. The North Star says that content can be forgotten.** Owner, on 2026-12-22, who agreed to the addition (Q43) and asked for better
words than the agent first proposed. The words are the agent's: "You can make DNA forget what a datum said, but not that it was
there." Before, the page said only that a datum never changes, while erasing and dropping do remove content. What stays is the datum's
identity, its connections, and a record of who removed the content and when. Alternative: leave it to `spec.md`, rejected because a reader of
the North Star alone would take erasing for a break with the model.

**D93. What went stale is asked, not marked (U4).** Agent, on 2026-12-22. DNA reads each source of a kept answer twice, as it was when it was read and as it is
now, and compares. Nothing is written when a source changes. So the answer follows from the record, needs no upkeep, and can be asked about the past like any
other. Alternatives: marking answers stale when something is captured, rejected because each capture would have to find everything it reaches,
because time makes answers stale with no capture, and because whose datums count differs by question; and keeping a fingerprint of what was read, rejected because it cannot
say what changed, and an erasure would have to find it. What would change it: answers that rest on so much that reading it twice is too slow.

**D94. A kept answer names the part it read, and not its question.** Agent, on 2026-12-22. The specification says that a kept answer names the question it
answers. Questions cannot be kept yet, and most answers, such as a summary by an agent, answer none that DNA could ask again. So a source can be a
*reading*: a datum that connects a thing in the role `of` and a field or a role in the role `part`. A new datum that belongs to that part makes the answer
stale, which is what F35 asks for. Both words were in the vocabulary, and no new kind of thing is needed. Naming a thing without a part means all that holds for it, except who waits for it, who read it, and what
was itself derived from it. Alternative: the request as a text, rejected because a text hides from the network what it connects. What would change it: kept questions, which a
kept answer can then name in the role `answers`.

**D95. A kept answer can say when it read, and otherwise its capture counts.** Agent, on 2026-12-22. An agent reads, thinks for minutes, and then captures. What
changed meanwhile would never be noticed. The role `seen_at` names the point that was read. Without it, DNA is careful where it can see a trace: a source that is corrected or erased
makes the answer stale whenever that happened, and a fact that had already ended makes it unknown. A fact that was added to a thing meanwhile is missed, and only `seen_at`
prevents that. A replacement that names no source keeps the sources and the moment of what it replaced, because an edit cannot name any. Alternative: refuse a kept answer without `seen_at`, rejected because
DNA refuses nothing for being incomplete.

**D96. DNA says "unknown" where "fresh" would be a guess.** Agent, on 2026-12-22. That is so for a source by an author whom the question leaves out (D221), a datum of which nothing is recorded, a
part that nothing uses, a version of another store, and a moment that cannot be read. A false "fresh" is the one mistake that makes the feature useless, because
nobody looks again. Alternative: "stale" for all of these, rejected because it sends people to look for a change that nobody saw.

**D97. A reading says which scope and which point in the world it was for.** Agent, on 2026-12-22. It uses `claimed_in` and `starts_at`, as a fact does. So "who is Ann at
chapter 10" stays fresh when chapter 12 is written. The question itself takes no world time, because one cannot fit the answers of several stories. Alternative: the world time of the question,
rejected for that reason.

**D98. Everything derived can be listed, from what changed or from nothing.** Agent, on 2026-12-22. Whoever follows the feed hands over the datums of a change, and DNA finds what they
touch. Without any, it goes through every kept answer, through a small index that holds only connections in the role `derived_from`. A part looks at 1,000 answers at
most, and says where to go on. DNA may also give answers that a change did not touch, each reported as it is: a
change spreads in many ways, and a missed answer does harm while an extra one does not. Alternative: only the first way, rejected because time makes answers stale without a change. What would change it: stores with so
many kept answers that going through them all is too slow. On 2026-12-22, 300 answers with 10 sources each took 1.2 s among 10 million datums.

**D99. The checks run through the shared workflow of `repobuddy/.github`, and Renovate follows the shared preset.** Agent, on 2026-12-22, when the
owner asked to bring the repository up to the standard of the others. The result to require is `code / all-checks`. What it runs is in D112, and on which systems in D116. Alternative: keep a workflow of its own. Rejected because each repository would then
drift. A check that the shared workflow cannot run would change this.

**D100. The documentation site is published.** Owner, on 2026-12-22, who answered yes when asked whether it should go live now that the
repository is public. This ends D46. Agent: it goes to GitHub Pages by itself. What is published where is in D161. Alternative: publish only
by hand. Rejected because the site would then fall behind. What would change it: the repository becomes private again.

**D101. The program is installed with curl, and updates itself with `dna update`.** Owner, on 2026-12-23: "I thought we are installing through
curl and support `dna update`". Until then the only way was to build it from a clone, which needs Rust. The `dna` program does not go to npm.
The platforms and the place of the files are in D106, D108 and D116. Every release needs the owner's yes (D111).

**D102. Only the TypeScript client goes to npm.** Owner, on 2026-12-23, who first said that it depends on what the client does, and agreed to the agent's proposal
after seeing it. What it does: it runs the `dna` program to start the service and learn how to reach it, sends requests over HTTP on the same machine, sends a
request again only when it is certain that nothing was done, follows changes across a restart, and has a type for every request and answer. It holds no store, no rule of the model, and no
copy of the program, and installs no other package. Node applications, cynapse among them, get their packages from npm. Alternatives: copy it into each application, which drifts from the program; or let the
program write it out, which has to be repeated after each update. How a client learns that the program is too old for it is in D107. It is not published yet, and is of no use before the program can be installed (D101).

**D103. Sharing between machines (G6) is planned after the obvious gaps are closed.** Owner, on 2026-12-23. Installing and updating (D101) comes first.

**D104. cynapse is to be rebuilt directly on DNA.** Owner, on 2026-12-23. The agent had first proposed DNA as a second store behind cynapse's interface, and changed that when the
owner pointed out that cynapse is not fully built: it has one known consumer and little data, so there is little to protect. The work, and the decisions on cynapse itself, are in its own repository.

**D105. `dna update` restarts running services as its last step.** Owner, on 2026-12-23, on [dna#27](https://github.com/cyberuni/dna/issues/27). The owner had first
corrected the agent, on the same day: the service has its own start and stop, and whether it has to restart depends on the case. The reason for restarting is in the
[research on herdr](../../../.research/herdr-role-separation/conclusion.md): all that must survive is in the store file, so restarting is cheap. Alternative: leave services running and say which need a
restart. What would change it: a service that holds something which a restart loses.

**D106. Each version has its own folder, and one link says which is current.** Agent, on 2026-12-23. The folders are in `~/.local/share/dna/versions`, and `~/.local/bin/dna` leads to the
current one. Switching the link is one step, so a stopped update leaves a working program. The previous version is kept. A service is always started from the current program, never from the
version of the process that asks: a `dna mcp` runs for days, and would start an old service again. Alternative: replace the file in place, rejected because on Linux a running `dna mcp` could then not start
a service at all. `dna update` changes only a program that was installed this way. For any other, such as by cargo, it says so.

**D107. What a program and a service say to each other has a number of its own.** Agent, on 2026-12-23. The service tells its number, and a program says the oldest number it can work
with. Outside `dna update`, a newer program replaces a service only when that service is too old for it. Before, any newer version did (R506). The other cases are told apart too: a program that is too
old for the service, and an action that the service does not have. A person can see, start and stop a service with `dna service`. Alternative: compare versions, rejected because most
versions change nothing that the two say to each other. This follows the owner's correction in D105, and settles what D102 left open: the client compares the same number.

**D108. GitHub Releases hold the program.** Agent, on 2026-12-23. A workflow builds and tests each file. On Linux it is linked statically, so that the age of the system does not
matter. Linux on x64 and arm64 came first, and D116 added macOS. The site serves the install script. Each file is checked against a published SHA-256 before it is used. That finds a broken download, and not a release that someone
took over. Windows waits until DNA was tried there. DNA looks for a new version only when asked. What would change it: users on Windows, or a need for signed releases.

**D109. An update stays on the new version unless that version starts no service at all.** Agent, on 2026-12-23, after the owner answered D110. When the service of one store does not start on the new version and
another does, the new version stays, and DNA names the store and the cause. When none starts, the version itself is likely broken, and DNA goes back to the previous one. It does so only if no store was given a
newer form, because an older DNA cannot open such a store. There is no command to go back to an older version, because it could lock a person out of a store. To find the services, each one is listed in a
folder of its user. Alternatives: go back for every store when one fails, which the owner thought likely wrong (D110); look through all processes, rejected because that differs on each system.

**D110. Answers on installing and updating.** Owner, on 2026-12-23, to questions of the agent. The install command leaves a DNA that works as it is, and names `dna update`: "ok". A copy that is being
made is waited for: "agree should wait". Going back for every store because the service of one does not start: "likely not". Without a network, `dna update` stops and restarts nothing: "yes". The commands that
control the service "should be there so user can take control when needed". Agent: so a stop and a restart by a person wait for a copy too, as an update does, and `--now` ends the copy
instead, so that the person keeps control.

**D111. The owner approves every release, and a newer DNA leaves an older service running.** Owner, on 2026-12-23. On releases, the owner chose that each one needs a yes, and not only the first. Agent: `dna update` puts
a release on the machines of others, so a person decides. Alternative: later releases go out once their tests pass. On the service, the agent asked whether a newer DNA, outside `dna update`, leaves an older service running
unless it is too old (D107). The owner: "for development? I guess so". It mostly concerns someone who builds DNA or installs it with cargo. What would change it: people who are often surprised that an
old service still answers.

**D112. `check` is quick, `test` runs the tests, and `verify` runs everything.** Owner, on 2026-12-23, who asked whether they should be separate, and agreed to the agent's proposal. Before, `pnpm check` ran everything,
so there was nothing quick to run after an edit. GitHub runs `pnpm verify`. Agent: the test files run at the same time, one for every four processors, because some tests measure time and a small machine would disturb
them. The rule that a wait ends after 60 seconds (R546) is tested with a clock that can be moved, and not by waiting. Alternative: cargo-nextest, rejected for now because everyone who works on DNA would have to
install it. What would change it: tests that fail only when they run together.

**D113. A program judges a service before it sends anything, and a service that makes a copy is asked again to end.** Agent, on 2026-12-23, while building D105 to D110.
The service writes its numbers (D107) beside its port, so a refused request was never sent. Asking again and again means that nothing happens when the one who asks goes away. How both work
is in [design.md](design.md). Alternative for the numbers: the service checks each request, which leaves the refusal to a service that an old program may not understand.
What would change it: a program that reaches a service without its door.

**D114. A release offers the very files that were tested, and never an older version.** Agent, on 2026-12-23, while building D108, D111 and D116. All files are offered, or none. The tags stand for the
versions that were offered, so a version that was withdrawn still counts. A version is three numbers, so there is no preview such as `1.0.0-rc.1`. An older version is refused, also as a repair of an
old line, because the install command and `dna update` take the latest one. The steps are in [design.md](design.md).
Alternatives: build again when publishing, which offers a file that nobody tested; compare with the releases instead of the tags, which forgets a version that was withdrawn; or trust that the
environment `release` is set up, rejected because GitHub makes a missing one by itself, and that one asks nobody. What would change it: people who need previews, or repairs of an older version.

**D115. The program puts itself in place, and a small script only gets the first one.** Agent, on 2026-12-23, while building D101 and D105 to D110. So the rules on the place, the link and the lock are
in Rust once, and `dna update` uses the same. In doubt, an install or an update refuses or leaves things as they are, because a log or a store can hold captures that are nowhere else. Only what DNA put
there itself is ever removed. The details are in [design.md](design.md).
Alternatives: a part of DNA for HTTPS and checksums, which adds much to the program for one command, so it runs `curl` and `sha256sum`; or all of it in the script, which `dna update` would then have to
repeat. What would change it: systems without `curl` or `sha256sum`, or signed releases.

**D116. macOS is supported beside Linux.** Owner, on 2026-12-23: "will need to support macOS too. Need to update dna release CI to also build for macOS". Windows still waits.
The agent asked the owner about three proposals of its own on the same day (these labels are of that session, not of the spec). "Q4: keep macOS 15 as the oldest version, on both Intel and Apple chips?
I suggest yes." The owner: "q4: ok". "Q5: get an Apple developer account for signing? I suggest not now". The owner: "q5: later". "Q6: run the pull request tests on macOS too? I suggest yes, on
macos-15 only". The owner: "q6: yes". So another oldest version, or an end of Intel, needs the owner's word again. D137 now says when macOS is tested.
Why macOS 15: it is the oldest that [GitHub has a runner for](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), and a version that nobody tested is not promised (install#R867).
GitHub [ends its runners on 2027-11-29](https://github.com/actions/runner-images/issues/15456), so the oldest version then becomes 26. Intel can end sooner, because Rust
[no longer promises that its tests ran there](https://blog.rust-lang.org/2025/08/19/demoting-x86-64-apple-darwin-to-tier-2-with-host-tools). When no runner is left for Intel, it is taken off the supported
systems before the next release, because a system without a test would hold back the release for all.
Alternatives: Apple processors only, which leaves out Macs that still get macOS 15 or 26; promise macOS 11, which nobody could test; or a signature by Apple, which needs a paid account of the owner. What
would change it: people with an older macOS, or a Mac that refuses the program.

**D134. The merge queue tests on Linux only.** The agent proposed it on 2026-12-24 and asked: "Want me to open and merge a pull request that drops the Mac check from the dna merge queue, and keeps it on pull requests and releases?" The owner: "yes".
GitHub is often short of Macs, and cancels a check that found none after 15 minutes. D135 and D137 say when `main` and a pull request are tested on macOS, and a release is tested on both kinds of Mac before it is offered (D114).
The cost: a fault on macOS that only two changes together make shows up after the merge, and not before it.
Alternatives: keep both, and start the check again until a Mac is free, which held four finished pull requests for hours; or test on macOS only at a release, which finds each fault late. What would change it: such a fault that reached `main`, or Macs that are free again.

**D139. A stale answer about a sum names the facts that changed the total.** Agent, on 2026-12-24, on [dna#80](https://github.com/cyberuni/dna/issues/80). The owner said: "actually fix any actual bugs first".
A total does not name its facts (ask#R218), so a report about one said that it changed, and not why. The report now holds the total then and now, as derive#R822 already promised, and the facts that count only then or only
now. Other facts with the same total still change nothing. A fact of the total that is erased makes the answer stale (derive#R803).
Alternatives: only the two totals, after which a reader has to search for the fact that made the difference; or to name every fact of a total whenever it is asked for, which a sum of thousands of facts makes long.
What would change it: a sum so large that the facts that differ are too many to name.

**D141. Following from now first gives a line with only the point.** Agent, on 2026-12-24, on [dna#81](https://github.com/cyberuni/dna/issues/81). The owner said: "actually fix any actual bugs first".
follow#R303 promised a point at once, and the command line kept it to itself. Each change has a `point` too, so a program that keeps the point of the last line it read needs no special case.
Alternatives: to print it on standard error, where a program does not look; or a line with a `kind` of its own, which looks like a change and is none. What would change it: another line that is no change.

**D137. A pull request does not wait for a Mac.** Owner, on 2026-12-24, later than D135: "The mac runner is still not available most of the time. maybe we have to disable is for now and only do is during release?"
The agent proposed to keep the nightly run beside the release, and the owner said: "yes, build it and merge once linux passes".
Of the last 16 tries that had ended by then, 10 never got a machine, and one finished pull request was tried seven times in a row without one. The night holds up nothing, and warns before a release does.
The cost: a fault on macOS can reach `main`, and stay until a night gets a Mac. It cannot reach a release (D114). A release can still wait for a Mac. The owner also asked whether a Mac is needed to build the
program. Building on Linux may work and was not tried, but the tests need a Mac all the same.
Alternatives: keep the list of files that D135 had, which still holds up the changes to installing, updating and the service; no nightly run, which finds every fault on the day of a release; or a Mac of our own, or a
paid one. What would change it: Macs that are free again, or faults that often reach `main`.

**D140. What holds for a field comes with the rule it was read by.** Agent, on 2026-12-24, on [dna#54](https://github.com/cyberuni/dna/issues/54). The owner said: "actually fix any actual bugs first".
The commands for facts worked out the rule by themselves, and not always as the store does, so one could end a fact that it should have kept. Only DNA knows which parts of a schema have effect (store#R18). The answer now says `rule`:
`current`, `every` or `sum`.
A service that does not say so is too old for this program, which replaces it (D107).
Alternatives: to repeat the store's reasoning in the command line, which was the fault; or a request of its own for a schema, which is more to learn for the same word. What would change it: a program that needs the whole schema.

**D142. A match is given once, with every role for each datum named.** Agent, on 2026-12-24, on [dna#84](https://github.com/cyberuni/dna/issues/84), after the owner decided that the order of the names changes no
role (ask#R260). `all_roles` holds one list for each name. `roles` keeps its form, one role for each name, so that a program written for DNA 0.1.0 can still read the answer. It sees one
role where it could count the rows before, and has to read `all_roles` for the others. Until now, a match came once for each role of the
first name, so a part could hold more than was asked for, and the roles of the other names were cut short. A part goes on also when the names come in another order, because that is no other question.
Alternatives: a list in `roles` itself, which older programs cannot read; or a row for each combination, which grows fast. What would change it: a version of DNA that may break what programs read.

**D143. DNA is a database with one building block, the datum.** Owner, on 2026-12-25. A reviewer who saw only the program and the site took DNA for a shared memory of a person and their agents. The owner said that this
"is not what DNA is. That is closer to what cynapse is", and asked to "Create a crystal clear identity of DNA". The agent wrote the first two paragraphs that the North Star now opens with. Asked whether to make them the identity of DNA, the
owner said: "yes". The agent then changed "you can always ask" to "you can still ask", because what was erased or dropped is gone, and added the paragraph on what is built on DNA. The owner did not want it to say what DNA is not. The owner also had "small" taken out of "a small piece of information", because a datum can be as large as a post with its formatting. The idea in the owner's own words stands below them, unchanged.
How they were chosen: Claude Sonnet and Haiku each read an opening three times, with nothing else about DNA. With "database" all said what kind of thing it is. With "a way to remember" or "a way to describe" they guessed. With a
message among the examples they expected something for logging talk, so the examples are a person and an event.
Alternatives: a data model and a store for it, which the owner found hard to read; or a way to describe anything, which leaves open what one gets. What would change it: readers who take DNA for something else again.

**D144. `view` for `instance`, and `include` for `voice`.** Owner, on 2026-12-25, after saying "I also find having both store and instance confusing": "q9 approve". Three reviewers also found `store` beside `instance` confusing.
A store is the file that holds all the datums. What a view includes is said in D165.
The owner proposed `--viewpoint` for `--voice`, and then rejected it: "It suggests we are adding a viewpoint to a view so that we can look at the view through that viewpoint. But what happened is we want the view to include that datum into the frame."
The owner also rejected `author`: "author is not the right word". The agent proposed `view`, and `--include` after the owner's word "include". The owner approved the words: "q11 yes".
`--include` names what a new view includes, and `view change <view> --include` includes more in a view that is there. It can be given several times, and all are kept in one capture or none. `--exclude` came with D162.
The owner proposed one command with `--include` and `--exclude` for all changes of a view. The agent proposed `edit` as its verb, and the owner asked "Should we use the word edit? DNA is immutable.", and so rejected it. On 2026-12-25 the owner approved `change`: "yes, use `view change`". It says that the view is different from now on, and that the past is kept. `fact change` and `fact correct` took the place of `fact edit` for the same reason (D147). The other verbs weighed were `set`, which sounds as if the list is replaced, `update`, which updates the program, and `config`.
`--only` on a question counts just the ones given, and `--all` asks for the whole store (D221). `--by` stays, and means only who is acting. What the dashboard called a view is a page.
The agent chose that the options have no short form, that the requests, the causes of refusals and the tools for agents are renamed too. What a command says to an old name is D305.
A store that 0.1.0 wrote keeps the old text of the two words in its file. A word is read by the name this DNA gives it, so the file is not changed. The numbers of the service protocol rise (D107).
Alternatives: `instance`, which reads as a copy or a profile; `viewpoint`, for the reason above; `author`, which reads as the author of the view; `trust`, which says a judgment about who is included; `--from`, which reads as what something came from; `--add`, which does not say what is added to what; `app`, `space`, `world` or `context` for the view.
What would change it: readers who take a view for a page or for a database view.
What happens to a field that a person named like a word is D227.
A program of 0.1.0 that meets a service of this DNA is told to update, because it can neither name a view nor follow the refusal.

**D135. `main` is tested on macOS each night.** Owner and agent, on 2026-12-24. The owner:
"Since map check resources are limited, let's see if there is a different solution. Maybe do a schedule run for map check only. Or if we have a way to detect the changes could affect Mac and wait for it."
The agent proposed to do both, and the owner said: "Yeah, go ahead and do it."
A list of files said which pull requests wait for a Mac. D137 ended that part. The nightly run is skipped when macOS already passed on the same commit, and opens an issue when a test fails. A night without a free
Mac is not a failure, and the next night tries again.
The cost: a fault on macOS is on `main` until a night finds it. It cannot reach a release, which is tested on both kinds of Mac (D114).
Alternatives: test on macOS after each merge, which needs more Macs; or a Mac of our own, or a paid one. What would change it: Macs that are free again.

**D136. A match says every role of each datum that was named, in any order.** Owner, on 2026-12-24. An independent judge found that the program gives every role only for the first datum named in a question,
and that the specification did not say which roles to give. The agent asked: "Want DNA to report every role for each datum you name, in any order, and pull request 82 merged with all eight specs once its checks pass?" The owner said: "yes".
Why: with one role left out, the answer to the same question depends on the order of its words, and nothing tells the reader that a role is missing.
The rule is store/ask#R260, and D142 has the form of the answer.
Alternatives: every role for the first and one for each other, which is what the program did; or one role for each, which says less than DNA holds. What would change it: questions that name many datums with many
roles each, where all of them are too much to read.

**D138. Every later DNA opens any store that a released one wrote, with nothing lost.** Owner, on 2026-12-24. An independent judge found that the specification said nothing about it. The agent recommended the promise and asked:
"Want DNA to promise that every later version opens any store a released version wrote, with nothing lost?" The owner said: "yes". The rule is store#R28.
Why: an update starts DNA anew by itself, and a store that then cannot be read would lock a person out of what they kept. The cost: each version keeps the code that reads every form a release wrote.
Alternatives: a new version may drop an old form when it says so and leaves the store unchanged, which needs less code, and an older DNA to get the content out. What would change it: a form that is so costly to keep that a
separate program to convert it is better.

**D117. There are two kinds of identity: a word, and a number that a store mints.** Agent, on 2026-12-23. Until then one border, 1,000, told them apart. The owner:
"That 1000 is a magic number. Is there a way to prevent thay by structure or convention?" The agent proposed structure, in the code and in the file, and the owner said: "no consumer yet. If we want to fix it, this is the right
time". The rest is the agent's. Only the vocabulary makes words, and either kind can grow without end. DNA refuses the files of forms 1 to 3, because only a DNA from before the first release wrote them, and
converting them would be code that nobody needs. It still reads form 4 (D127). How an identity is kept, and why it is not an enum, is in [design.md](design.md).
Alternatives: a named constant and a rule to keep below it, which is still a border that can be reached; a border so high that nobody reaches it, which makes every minted number long; a separate column
for the kind, which makes each index larger; or words without numbers in the file, which takes more space in every connection. What would change it: a third kind of identity, such as one from another store.

**D118. A word of DNA is never a person.** Agent, on 2026-12-23, who found that `--by awaits` recorded the word `awaits` as the author, while `--by mentions` made a person with that name. A request that
names a person now refuses a word. The rule is store#R27. What somebody captures as plain datums is not checked for this. D125 checks a replacement of a fact.
Alternatives: make a person with the name of the word, which leaves two datums that a request cannot tell apart by that name; or ask for a sign before a name, which makes every ordinary use longer.
What would change it: names of people that are often words of DNA. Since D227 no name that a person gives can be one.

**D119. `mentions` is a word of DNA, and is read as "every".** The agent asked the owner whether to build `mentions` in, with the rule `every` as part of it, as one of three things to do now. The owner, on 2026-12-23: "merge and continue here".
Earlier in the same session the owner had said: "`mention` is essentially a one-way link. The relation datum is two-way. we can consider it.", and: "dna wouldn't know which `Ben` it is referring to. It can be zero, one, or many. And generally, the application code that in the
logic to change the message to a markdown or html before sending that in." The rest is the agent's.
What a mention is, is in store#K49. The app finds out whom a name means, and DNA reads no text and tells nobody. The rule is part of the word, because with the ordinary rule `current` two mentions
captured together were said to disagree, and one added later hid the first. So a field can have a rule by default (ask#R216), which holds until the schema of a view names a usable one. A new mention
is news for a kept answer that was worked out from the message, unlike a wait or a reading mark, because it says what the message is about.
Alternatives: let each app make a field of its own, so no two apps find each other's mentions; a role on the message itself, which nobody else could add or take back; one fact with several values, which can only be changed as a whole; or a rule written into the
schema at set-up, which a person can forget, and which a view from before lacks. What would change it: an owner who wants DNA to tell the ones who are mentioned.

**D120. `awaits` is read as "every".** The agent asked the owner, on 2026-12-23: "Should I add the `awaits` fix, then push the branch ... and open a pull request ...?" It had described the fix as: "P1. Give `awaits` the `every` rule? Today, if a message waits
for Ben and Ana later adds Cy, it disappears from Ben's inbox unanswered. I suggest yes, before the first release." The owner answered: "yes to both". The rest is the agent's.
A message can wait for several people, and each wait is a fact of its own, so none of them says anything about another. What a wait is, and what ends it, is in store#K36. Whose answer ends it is D124. `read_to` and `dealt_with` stay
read as `current`.
Alternatives: leave the rule out and tell every app to put all the people into one capture, which does not help a person who is added later; or one fact with all the people as its values, which can only be answered or taken back as a whole. What would change it: a use
in which naming somebody new is meant to release the one named before, without an edit.

**D121. Outdated words are cut from this log, and it holds only reasons.** Owner, on 2026-12-24, who said "I don't like adr" and agreed to the agent's proposal. An agent that searches the
repository gets one line, with no sign that a later entry changed it. This tries the first option of [repobuddy#1090](https://github.com/repobuddy/repobuddy/issues/1090).
Alternatives: mark an entry as replaced, rejected because most are replaced only in part and a search does not show the mark; one file for each decision, which has the same fault and breaks the
links from the specs; or keep the decisions in DNA itself, which is too early while it has no release and no sharing between machines. What would change it: outdated words that stay in although the
rule is in `AGENTS.md`, or what repobuddy#1090 settles.

**D122. The `dna` command line follows AXI.** [dna#32](https://github.com/cyberuni/dna/issues/32) asked for it before the first release. On 2026-12-23 the owner agreed to its question Q1: a refusal goes to standard output
for TOON and text, and to standard error for `--format json`. All that follows is the agent's, on 2026-12-24. The rules are in the [reach spec](../.agents/spec/store/reach/README.md) (R523, R573 to R588).
Why: most callers are agents, and a change of names or output after the first release would break their scripts.
Commands are a group and then what to do (the issue's Q2), so that each part of the help shows one group. There are no aliases, because nothing is released.
On 2026-12-24 the owner said of `dna set-up cynapse`: "The syntax is a bit weird. `dna set-up cynapse` is `cynapse` here the store name?" It is a view, so the command says the group before the name. The names are those of D144.
Lists and long texts are cut (the issue's Q3) because an agent pays for every word it reads. A cut is always said, and JSON is never cut. A count is of what is shown, because DNA does not know totals.
A refusal names its `cause`, not AXI's `code`, because one term stands for one concept. Commands that programs run keep their forms, because older installed versions run them too.
Alternatives: keep JSON as the default with a flag for TOON, which every agent would have to know and pay for until it did; keep the flat list of commands, which shows all of them at once; keep the old names as aliases, which makes them part of the first release;
or cut JSON too, which breaks a script that reads the whole answer. What would change it: agents that read TOON worse than JSON, a command that fits no group, or totals that DNA can give at no cost.

**D123. The `dna` commands say what a person does, and take what a person knows.** Agent, on 2026-12-24. The owner asked for the revision and was then away: "you should continue to create a few more playbook to fully check the cli ergonomics. and
adjust it to something meaningful. Focus on Screaming Architecture and AXI. make sure the CLI commands reads well and if needed compare to other cli and rate it. I'll be afk". Every choice here is the agent's. The rules are in the
[reach spec](../.agents/spec/store/reach/README.md) (R574 to R585 and R880 to R909).
Why: commands named what is inside DNA, such as `state` and `derived`, which are not a verb and a noun, and common jobs needed JSON written by hand. A command now takes what a person knows, such as the name of a person (D145), because a number is nothing a person knows.
A name of nobody who is included makes no new person, because a second Ada was made without a word. Only setting up a view makes one, its author (D269).
`datum` stays, because everything is a datum. A group names what a person works with, and a command says what happens to it in a plain verb.
The owner also named uses to try on 2026-12-24: a todo app, a second brain and a mind-map. The commands for a list, `set show`, `add` and `move`, and `fact remove` (D147) are the agent's choice from trying those. `set` is the model's own word, and `datum members` went away, so that one command reads a list.
After letting small agents use the built commands, the agent let `dna mcp` take a name (D145), because it started with a name and then every write failed.
The commands for what was worked out, and how a stale text is written again, are now those of D150.
The JSON requests, the MCP tools and the commands that programs run stay as they are, because programs depend on them. There are no aliases, because nothing is released.
Alternatives: verbs with no group, such as `remember` and `ask`, which fill one help page; a `thing` or `thread start` command, which would suggest a second kind of thing; or new requests in DNA for each job, which changes what programs speak for a need of people at a terminal.
What would change it: playbooks in which a person or an agent still picks the wrong command, or names of the included that are often shared.

**D124. An answer ends only the wait of the one who gave it.** Agent, on 2026-12-24, on [dna#49](https://github.com/cyberuni/dna/issues/49): an answer by anyone ended the wait of every person, so a question left an inbox before that person answered.
It went against D120, which made each wait a fact of its own. The person is the one who captured the answer. A program that passes on an answer for somebody else records that the wait is `dealt_with`. For who captured it, people who are merged are one person, and a merge that is withdrawn brings the wait back.
A condition of a question can now name whose capture it looks for, because who captured an answer is on its recording, and no condition could reach it from the message. A known limit: an answer captured before the wait was added ends it, as before.
Alternatives: name a fixed person in the condition, which needs one question for each person a message waits for; let each program filter, which breaks the parts of a long answer; count the `from` of the recording, which the writer chooses; or keep that any answer ends it, which is the fault.
What would change it: agents that mostly answer for somebody else, or people who often ask again after they were answered.

**D125. A replacement of a fact names the thing and the field of that fact.** Agent, on 2026-12-24, on [dna#48](https://github.com/cyberuni/dna/issues/48). A replacement that named neither hid the fact, showed its own content nowhere, and was not reached by an erasure of the field. An edit already names both.
Only facts are checked, because a membership, a kept answer that is no fact and a connection have no fixed shape. The same means the same datum. A merged datum does not count, because a capture does not say whose datums count, so DNA cannot tell which merge holds, and a new fact keeps the identity its writer named.
To move a fact to another thing, withdraw it and capture it anew. A store that holds such a replacement is left as it is, because nothing is released.
Alternatives: take the thing and field over in silence, which adds a rule that every reader of the network must know; or accept a merged datum.
What would change it: facts that are often moved between merged datums, or another kind of datum whose replacement hides it.
**D130. The client has a version of its own.** Agent, on 2026-12-24, on [dna#38](https://github.com/cyberuni/dna/issues/38), with the owner away. The client's version
is the one in `packages/dna/package.json`, and the program's is the one in `Cargo.toml`. Each is raised by hand, in a pull request, when that one
is to be released. Whether the two work together is decided by the protocol numbers (D107), never by the versions. The client starts at 0.1.0. A
version that needs a newer DNA than the version before it raises the minor number, so an application that asks for `^0.1.0` does not get it by surprise.
No changesets: one package, raised by hand, gains nothing from a tool, a configuration and a pull request that a bot keeps.
Alternatives: one version for both, every program release would publish an unchanged client, and every fix of the client would release the program.
What would change it: more packages to publish from this repository, or people who cannot tell which client goes with which DNA.
**D131. The client is published by a workflow of its own, after the owner's yes.** Agent, on 2026-12-24, with the owner away. It follows D111: a
publish puts code on other people's machines, and an npm version cannot be taken back. The workflow `publish-client` is started by hand on main.
It tests the packed client on Linux against the newest DNA that is offered (pull requests test macOS), and then publishes that same file through npm's trusted publishing, with no
stored token. So a client that needs a DNA that is not released yet cannot go out. The publishing job uses the environment `release`, and the
trusted publisher on npm names that environment, so npm itself refuses a job that nobody said yes to.
npm has to have the package before a trusted publisher can be set, and a new trusted publisher expires unless it publishes within two days. So the
owner first publishes `0.0.0` by hand, with a second factor, holding no code, and then sets the publisher. Every version that holds the client is
then tested and carries provenance.
Alternatives: an environment of its own, a second setting for the same person; `npm stage publish`, where the owner approves on npmjs.com with a
second factor, stronger, but a second place to say yes; publishing 0.1.0 by hand, without provenance; or a job in `release.yml`, which ties the two
versions together. What would change it: a fear that the workflow itself can be changed to publish other code, which `npm stage publish` answers.
**D132. The client supports the Node lines that Node supports.** Agent, on 2026-12-24. The spec asked for this already (reach#R544). The package asks
for Node 22 or newer, with no upper end. A publish tests the client on each line that Node's own schedule lists as supported on that day: today 22,
24 and 26. The list is read when the workflow runs, so it cannot go stale. When a line ends, the next version raises the lowest one.
Alternatives: a fixed list in the workflow, which goes stale; or testing only Node 24, which leaves R544 unchecked.
**D133. A refusal about DNA says what to do.** Agent, on 2026-12-24. When the program is not found, the client names what it looked for, how to
install DNA, and how to name a program elsewhere (`DNA_PROGRAM`, or `program`). When DNA is too old, it says to run `dna update`, which also tells a
person whose DNA came another way how to update it (install#R858). Two versions that are free to differ (D130) add one case: the client types a
request that an older installed DNA does not know. The protocol numbers do not change for that (D107), so the refusal of an unknown part also says
that a newer DNA may have it, and how to update. Alternative: raise the protocol number for each new request, which would refuse every older DNA for
requests that most applications never send. What would change it: the service telling which parts it knows, so the client can say for certain.

**D126. The program holds its own documentation.** Agent, on 2026-12-24, on [dna#41](https://github.com/cyberuni/dna/issues/41), while the owner was away. Every choice here is the agent's. The rules are in the
[teach spec](../.agents/spec/store/teach/README.md).
Why: the website describes the newest DNA, so an agent with an older one gives a wrong answer with confidence. Text that is built into the program fits it, needs no network, and is new after an update with nothing else to do.
The capability has a spec of its own, because reading it reaches no store.
A topic is the path of a page on the website, so a link and a topic are the same words, and no second list of names is kept. A page is printed as its own Markdown, because an escaped text in TOON is hard to read, and they are never cut, because half a page misleads.
A drawing gives way to the words the page already gives it. Drawing it in text would be a second renderer for each kind of drawing.
The home page, the ten slides and the cynapse pages are left out. The first two show again what other pages say, and cynapse is the design of another application, written from data that the website computes.
The build fails on a page that it cannot turn into text, so that nothing drops out unseen, and every command written in a page must be one that the program understands, so that a page cannot go stale inside it.
The pages are no datums. They are part of the program, as help is, and are not kept in any store.
Alternatives: keep several versions of the website, which costs upkeep, needs a network, and helps only an agent that knows its version; have the program write skills into the folders of agent tools, which must then know them all and changes files of other tools; or check versions when an agent asks, which finds a difference and does not remove it.
What would change it: people who stay on older versions and read in a browser, agents that miss what a drawing showed.
The instructions for an agent, which `dna skill` printed, went with D295.

**D127. A question can pick datums by the words they say.** Agent, on 2026-12-24, on [dna#46](https://github.com/cyberuni/dna/issues/46), while the owner was away and had said to decide without waiting. The owner can turn it down in the review of the pull request. It changes one sentence of
`spec.md`, under "Asking": "by what they are connected to" becomes "by what they are connected to or by the words they say". The rules are in the [ask spec](../.agents/spec/store/ask/README.md) (UC45, R935 to R942) and the [reach spec](../.agents/spec/store/reach/README.md) (R943 and R944).
Why: without it an agent cannot find what it does not already have a name for. In a trial on 2026-12-24, small agents got 8 questions of known answer, twice each, over 50 things. With files and grep they were right 16 times of 16, in 121 turns, for $0.107.
With DNA they were right 13 times, partly right 2 and wrong 1, in 250 turns, for $0.235. They typed `dna datum search`, which did not exist, 8 times, and 13 of 16 runs read the list of recent changes to find anything.
The trial is small, on one model, and the files held more than the store. The difference in cost is large. The difference in right answers is weak evidence.
A match is the datum that says the words, not the thing it is about, because only that datum says who said it. Every text is looked at, because a list of fields to search would make the other datums second-class (D29).
The one recorded last comes first. A score of how well a datum fits was rejected: it counts words that the reader does not count and moves with every capture, so an earlier point would no longer give the same answer.
A word matches by its beginning, which needs no rule of any one language. DNA says itself what a word is, so that every way of holding the datums agrees, and so that languages written without spaces work.
An answer says that history was dropped when a dropped fact could have been a match. DNA no longer has its words and does not guess them. This keeps the sentence of `spec.md` that such a question says so.
The form of the store goes up. An older DNA would erase a text and leave its words behind, so it must not write to such a store, and R10 refuses it. There is no release yet, so no user has such a DNA from one.
An existing store is prepared in steps while it is used, because doing it all at once can take longer than a program waits.
In the trial, `dna datum show` refused a text that was exactly the name of one thing. The refusal now offers the search. A name stands for a datum only as D145 says. Naming in the refusal what is called so is left out, as the search shows it and the simpler rule comes first.
Alternatives: keep leaving words out and let each application keep its own index, which drifts from the store; match any part of a word, which finds nothing for two characters, takes much more space, or is slow; or one command for aliases and words, though an alias leads to one thing and words to many texts. Left out until a use needs it: whole words only, all words anywhere about one thing, words as a condition in `unless`, and a field to search in the dashboard.
Not measured: 10 million datums of text, a real disk, and a check of a store that keeps words. The numbers of R4, R703, R727, R728, and R942 are measured on a disk before the code merges. What would change it: a use that needs parts of words, or an index that makes captures wait longer than cynapse can bear.

**D128. The instructions no longer ask for one set of all things.** Agent, on 2026-12-24, on
[dna#41](https://github.com/cyberuni/dna/issues/41), while the owner was away. They first asked an agent to keep each
thing in one set, because DNA found a datum by its handle only. The search of D127 does that now, so the advice is
gone.

**D129. An erasure can write the index of the words anew.** Agent, on 2026-12-24, while building D127. SQLite takes an
erased word out of the pages of its index, but its list of the pages can keep the beginning of the word, or all of it.
That breaks R400 and R423. It is also slow for many: it takes about 2 to 3 ms for each text, and an independent review
found that a drop of 50,000 facts held up every capture for 82 seconds. So there are two ways. For up to 400 texts, each
is taken out on its own, and the index is written anew only when a beginning is left that no word that stays has. For
more, the index is only told that they went, and is then written anew once. All of it is one transaction. Measured on a
real disk, in milliseconds, one by one and anew: with 1.25 million texts, 100 erasures 380 and 1270, 500 erasures 1430
and 1510, 5,000 erasures 11,700 and 2,600; with 1 million texts among 10 million datums, 500 erasures 870 and 1080,
5,000 erasures 6,300 and 1,450. Writing anew costs by the size of the index, so 400 is a little low for the smallest
and about right for these. In 200 erasures of one text, none wrote it anew. Alternatives: write it anew at every
erasure, rejected because every erasure would hold up captures; and leave the beginnings, rejected because erasing
would be untrue. What would change it: erasures of rare words hold up captures too often, or SQLite cleans its list
itself.

**D145. An alias stands for a datum, and `alias` is what it is called.** Owner, on 2026-12-25. Two people can both be called Ada, and `--by Ada` is then refused. The owner asked: "How about adding `alias`? so user can alias `Ada` with a different name and can use that in `--by`?" The agent proposed the rules below, and the owner said: "yes, merge 102 and add `datum alias`". Later that day the owner asked "Why put in `dna datum alias` and not `dna alias`?", the agent proposed `alias add`, `change`, `remove`, and `list`, and the owner said: "yes, use `dna alias`".
An alias gives a datum that is there a text that leads to it. It leads to one datum in the view in use. One that leads to another is not given, and the refusal names that datum. The commands are a group of their own: `dna alias add`, `change`, `remove`, `show`, and `list`. `datum alias` was never released, so nothing says where it went. `alias` replaces `handle` wherever a person or a program meets it, because the connection was already called `alias`. Every place of the command line that takes a datum takes its identity, its alias, or its name, and an option says the part that the datum plays, not the form it is typed in. An identity is read first, then a word of DNA, an alias, and a name. A refusal for a name that leads to several offers `dna alias add`. `view add` and `view change` tell which datums they made new.
A name is what the field `name` of a datum holds now, in the view in use, or else in the whole store (D226). So `dna datum add Ann` (D148) and then `dna fact add Ann job=nurse` (D147) works. A person is found in the same way, and `view change --include` with a name that one datum has includes that datum.
The agent chose the rest. How the commands read letter case is D146. The command line asks DNA with a new request, `named`, which agents have as `dna_named`. A search for words would not do, because it gives a limited number and a name such as `++` has no word. How it finds a name is D149. A field is named by its alias `field:<text>` and never by a name, so that a person called `age` does not become the field `age`. How a new view finds a person of a name is D226. An empty text, the form of an identity, and a word of DNA are refused as `not-an-alias`. `datum add --alias` and `set add --alias` refuse what `alias add` refuses. A store keeps its table and its texts as they are. `alias` was a word of DNA in 0.1.0, so no word is renamed. The numbers of the service protocol rise (D107), because a program from before looks every text up by the old name, and a service from before does not know the new one.
The owner then asked about "`dna alias list ann` vs `dna view show work` inconsistency". So across the command line a `list` gives many and takes no thing, and a `show` gives one and takes that thing: `alias list` takes no datum. The owner also asked "We can do `dna alias show ann` right?", and the answer is yes: `alias show` takes an alias, or the identity or name of a datum, and tells each alias of the datum with who gave it and since when. `datum show` has one line of aliases, above the facts, because an alias is not a fact.
The agent chose how these work. `remove` withdraws what connects the alias, so nothing is deleted, a question about an earlier moment still finds it, and the text can be given again. `change` withdraws and gives in one capture, and `add` asks whether the alias leads anywhere in that same step. An alias that several datums have, which a capture or two views can make, is settled with `--of <datum>`, so that the alias stays the word that is typed first. A text that is both an alias and a name is allowed, which is how one of two called Ada becomes `Ada`, and `alias add`, `change`, `datum add`, and `set add` say so. A request, `aliases`, which agents have as `dna_aliases`, lists what connects them.
An independent review of the first form led to these, chosen by the agent but for one. A plain alias names a field only when it leads to one, and `field:` is kept for the aliases of fields, because an alias `job` of a person took the facts of the field `job`. Datums that are merged are one by name. An alias that is connected again, after another one of the same connection was removed, counts as given anew, because a recording cannot be copied. `alias list` counts and does not list the aliases that DNA made for fields, with no option to list them; the owner agreed. It goes in parts, as other lists do. A second review added: a field is one whatever scope its facts are in, and merges that end in a circle lead to the one of the circle that was recorded first.
Alternatives: keep `handle`, which is a second term for what the connection already calls `alias`; keep the one command `datum alias`, which leaves no place to remove or change; let `alias list` take a datum, which breaks the rule of `list` and `show`; and `--by-id` beside `--by`, which makes the option say the form of what is typed, and would be needed beside every option that takes a datum.
What would change it: aliases that people give so often that names should be told apart another way.

**D146. The commands read a text without regard to case when nothing is exactly it, a search leads to the datum, and `datum find` goes.** Owner, on 2026-12-25. `ann` found Ann and `Ann` did not, `ANN` could be given to somebody else, and `datum search annie` returned the datum that holds the text "annie" instead of Ann. The owner asked "3 questions: case-sensitive, multiple alias, searchability/query", the agent proposed what follows, and the owner said: "q20 yes".
Where a command takes a datum, a field, or who acts, an exact match comes first, in the order of D145: identity, word of DNA, alias, name. When nothing matches exactly, the same order is tried without regard to case, and a step that fits several is refused and lists them. A new alias that differs only by case from one in use in the view is refused. A name may differ so, and `datum add` says it. Requests of programs stay exact unless they ask, because ids of other systems can differ only by case. A fact for the field `Job` goes into the field `job`, and the answer says so. What `datum search` returns is D150. `datum find` is refused and names `datum search` and `datum show`. The request `alias` and the tool `dna_alias` stay.
The agent chose the rest. Two texts are equal without case by the full case mappings of Unicode on the decomposed form, with `ı` left as itself, so accents count. It needs no new dependency. It was not checked against the case folding table of Unicode, and can differ from it for rare characters. No form of the store changes, and a store of 0.1.0 opens as before, with aliases that differ only by case still found by their exact text. How a comparison without case finds a text is D149. A program asks with `any_case` on `alias`, `named`, and `aliases`, and on the question `alias` of `unless`, which can also leave one alias out with `but`, so that the case of an alias can be changed. A match of `words` gains `leads_to`, and nothing in it changes. What a text is, D301 says. Datums that are merged are listed once. A program asks with `listed_only` for only the matches that list a datum, so that a part is filled with them; without it, it gets every match, and `most` means what it did. For who acts, an alias or a name that is exactly the text stops a match by case, also when the view does not include its datum, and the refusal names the included one. The first form let an included `bob` record for `--by Bob` without a word, which an independent review found. `--by` of `view add` says who is acting, so it means the same one as in every other command: the view in use comes first, and only with `--include` a datum that it does not include (the owner, 2026-12-25: "yes, fix `view new --by`"; the order is in store#R897). `--include` there is read over all datums, except that the same text as `--by` means the same one. Views are still named exactly. The number of the service protocol rises (D107), because the commands send `any_case`, which a service from before does not understand. A program from before still works with a new service.
Alternatives: a column of folded texts in the store, which needs a later form and would be stale after an older DNA wrote to it; the index of words, which also folds accents and was not needed at these times; refusing names that differ only by case, which the owner did not want; and comparing without case in requests too, which would join ids that other systems keep apart.
What would change it: people who name things apart by case on purpose.

**D147. A fact is written as `field=value`, `add` always adds, and `change` and `correct` take the place of `edit`.** Owner, on 2026-12-25, on [dna#100](https://github.com/cyberuni/dna/issues/100). `dna fact add ann likes tea` recorded a field `likes` without a word, and a second value in a field was refused. The owner asked "why `ann notes`? is it a search?" and approved `field=value`. On several values: "calling `add` twice will create 2 datum. That's expected." On the words, "yes, use the same words in every group": `add`, `change`, `remove`, and `correct` for facts only. A fact is named by the first word, with no `--fact`.
`fact add` says one value beside the others. `change`, `correct`, and `remove` act on the one value that holds. Several values are shown with who said each, and not called a disagreement unless an application set a rule for the field, because DNA cannot know whether they are one. The rules are in the [reach spec](../.agents/spec/store/reach/README.md) (R887 to R891, R906, R1010 to R1018, R1023, and R1024 to R1031).
The agent chose the rest. In the model, a later fact from one source ends the earlier one, so a second value would have replaced the first without a word.
The agent chose lines of values for this. A new word, `added_beside`, marks a fact that was said as one value beside the others. Such a fact begins a line of its own, and a change or a correction belongs to the line of the fact that it names. Plain facts of one source are one line. In one line a later start ends an earlier one, as before, and facts of two lines never end each other (ask#R1019). The first form said only which facts a fact that was said beside ends. An independent review found that it left holes: a value added beside a plain fact with a start never held, a plain fact ended values that somebody had added, and a value that was planned held beside a change made after the plan. A store with no such fact has only plain lines, so it answers as before. An edit that says `happened` stays in the line by `follows`.
Three reviews found histories in which an edit left two values, none, or an old one again. So the agent wrote down what must be true after every edit (capture#R1037) and tested it over all histories of up to five steps by two authors, about 60 million. That led to a simpler rule. A new fact stands to each other value as the one it names did. Where the starts alone would say something else, the new fact names the other one: as `added_beside`, so that neither ends the other, and in `follows` too when it takes that one's place (capture#{R1021, R1036}). So `added_beside` with the field begins a line, and with a fact it keeps the two apart. What was overtaken ends nothing recorded after that, but what it had ended stays ended (ask#R1019). The form before this had a third kind of line, for all that came from one first fact, and an exception in each of the other two.
A change or a correction from before an earlier value holds: nurse from 2020, boss from today, and then cook from 2018 gives cook, and the others are `never-held`. The agent chose this and not a refusal, because the person has said what holds since 2018, and names the value that it takes the place of. A program can keep the identity of the first fact and name it in every edit. The later of two changes of one fact wins, as in 0.1.0, also when two commands run at once. Refusing the second would protect it from being overtaken unseen, but it would break such a program.
Reading a store that 0.1.0 wrote gives the answers of 0.1.0. What a new edit leaves differs from 0.1.0 in these cases only. (1) 0.1.0 ended every other plain value of the author with a change, also one that nobody named, and now it stays. (2) 0.1.0 left nothing, or an older value, when the edit started before another plain value of the author, and now the edited value holds. (3) A plain fact captured after such an edit is ended by what the edit overtook in 0.1.0, and holds now. (4) When somebody moves up a planned value of another author, 0.1.0 kept the value that the plan would have ended, and now it ends. The test accepts a difference from 0.1.0 only from a step on at which 0.1.0 broke one of the rules of capture#R1037, or at which a plan was moved up beside other plans.
The agent chose a second new word, `removes`, for an end with nothing in its place (ask#R1032). `remove` captures one datum that names the fact and starts at its own recording. It copies nothing, so erasing the fact leaves its value nowhere, whoever removed it. It holds for every view that counts its author, whatever rule the view reads by. What the fact had ended stays ended, and an earlier time answers as before. A plan that is removed before it starts never held, so what it would have ended goes on. A removal names any datum, and how one is undone is in D151. It is no correction, so it changes nothing about a merge or a part of a schema. Those count at every time, and a removal is about time. They are taken back with `withdraws`, as before. An edit of a fact that was removed is refused, so of a change and a removal at once only one is kept.
An older program cannot read a store that holds a word it does not know. So the form of the store goes up to 6, once for both words, and an older program refuses such a store instead of failing in it. The number that programs and the service speak goes up too, because a service from before refuses what these commands send.
The request `edit` takes further facts under `also`, so that a command with several fields is all or none. A state says `rule_set` beside `disagree`. With `others_too` it gives the facts that do not hold and what became of each, so that the history does not work it out again by rules of its own. A question for `corrected_too` also gives what was removed, as not corrected and with `removed_by`, so that a program that looks for old words still finds them. Without these, requests answer as before.
The same value given twice makes two facts, because each was said on its own, has its own time, and can be removed on its own. A fact named by its identity is checked against what holds in a view, so those forms now need a view, where `edit --fact` of 0.1.0 needed none. A value of one fact that holds `=` is written `'=a=b'` with the quotes, because zsh reads a bare `="a=b"` as the path of a command. `remove` does not withdraw, because a withdrawal takes back a change or a correction, so the earlier value would hold again. Where time is not counted in dates there is no "now" to record, and the command is refused. The request `withdraw` means what it did.
On the same day the owner approved, on the same issue, that "`dna fact show` takes the place of `dna fact history`, and of `datum show --field`", that `--history` adds what no longer holds, and what became of it, and that "the reason is on the value that ended, not on the one that took its place". Of the answer, the owner asked that the data be separated by structure, following AXI. The owner also approved that `drop-replaced` leaves the command line, because no command can set the schema that it needs, so it always answered `nothing-may-drop`. The request `drop` stays.
The owner approved, also on that day, that the option `--starts` becomes `--since` on `add`, `change`, and `correct`, the word that the history uses for that date. `--starts` is refused and tells the new form. In requests the name is `starts`, as before.
The brief of the work added that the field of `fact show` can be left out, which lists the facts of every field. The agent chose the form. What became of a value is one word: `holds`, `not-yet`, `changed`, `never-held`, `corrected`, `removed`, `ended`, or `gone`, and for one fact also `not-counted` or `unplaced`. The brief of the work asked that a value planned for later is shown, so that it can be cancelled. The fact that took its place is named in `into`, and no value is put into a sentence. `never-held` is for a value that a change from an earlier time overtook, which `changed` would show as having held. A time that is not known is left empty. JSON keeps the answer of the request and adds the same rows under `facts`. `--at` and `--recorded-by` ask about one moment, so they are refused with `--history` and for one fact, rather than read with some meaning that nobody chose. A value that was recorded wrongly is told also when it was to start later.
Alternatives: end nothing by the rule of one source in any field, or let what was changed from its start end nothing in a plain line too, whatever changed it, which change what a store of 0.1.0 answers; decide from the schema whether a field holds one value, which the owner rejected with `--read`; refuse to add the same value twice, which makes a program look before it adds; withdraw the removed fact and all that gave way to it, which would record that each was removed now, as if the first had held until then; replace the fact with one of the same value that ends now, which was built first, copies a value that its author may then not erase, and does nothing under the rule `every`; a fact that follows it and says nothing, which would hold as an empty value; let a removal count as a correction with a time, which would make the past say that it was wrong; and keep `withdraw` and tell that the earlier value is back, which is not what the owner approved.
What would change it: people who meant `change` and typed `add` often enough that fields fill with old values; or a need to end a merge or a part of a schema at a time, which `removes` would then have to mean for them too.

**D148. A thing or a note is added by its name and its facts, `@` links to a datum, and `datum show` tells all about one datum.** Owner, on 2026-12-25, on [dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8074573323). The owner approved that `datum add` takes the name first and then facts, all or none; that a longer text is the fact `text`; that a name which others have is added and told; that `--name`, `--connect`, `datum get`, `datum connections`, and `datum capture` go; that `@` at the start of a value links, by id, alias, or name, and `@@` writes a text; that a link which leads to nobody or to several is refused and nothing is made; that a plain word is never guessed to be a link, and the answer says when it could be one; and that `datum show` tells the name, the aliases, the facts, who added the datum and when, and what links to it, for a thing, a note, and a single fact ([comment](https://github.com/cyberuni/dna/issues/100#issuecomment-8074676508)). `datum` alone shows the newest things and notes. The rules are in the [reach spec](../.agents/spec/store/reach/README.md) (R1041 to R1058) and the [ask spec](../.agents/spec/store/ask/README.md) (UC48, R1038 to R1040, R1052 to R1055, R1059, R1060).
The agent chose the rest. The fields `name` and `text` hold words, so an `@` in them is refused, because a thing with a link for a name could not be found by its name. `@` alone is refused too. A text in the double quotes of JSON is always a text. An answer says that a word could link only for a word that somebody may have meant so: not for a number, a word of DNA, a name or a `text`, a text of more than 200 characters, or one of several lines. A link has a column of its own, `links_to`, beside `value`, so that a column holds one kind of data.
The agent also chose what `datum show` puts in which table. What links to a datum by a fact is `linked_by`. The sets that it is in are `member_of`. Any other datum that connects it, such as a note that `datum capture` attached, or a fact that starts at it, is `connected_by`. An alias, a merge, a part of a view, or a removal is in no table, because it is not what somebody said about the datum. `--history` widens the facts and not what links to the datum. A table stops at 30 rows with its total. JSON has at most 100 rows of what links, so that it stays quick for a datum that very many link to. DNA looks at no more than 100,000 in one role and then says "more than", so that the answer comes within 100 ms however many there are.
A thing or a note is a datum that does not only say something of another one. This is read from the shape of a datum, by the words that it connects, and from no mark, so it works in a store that 0.1.0 wrote. A single word tells nothing, because 0.1.0 let a note connect in any role: a fact has both a thing and a field, and a membership both a member and a set. A date or a field is a part of what was captured with it. The first form also looked at what was said later, so a chapter vanished from the list as soon as somebody else used it as a field. An independent review found this, and notes that no answer showed. So the brief of the mend set the rule that nothing that a person recorded is missing from every answer (ask#R1055, reach#R1056), and it is tested over random stores. A reason counts as neither when it was recorded with what it explains. A message counts as one, because a person wrote it to be read. The request `newest` gives them, and agents have it as `dna_newest`. The question `connecting` takes `count_to`, which tells how many there are beside the part that is given, `kind` and `not_kind`, which tell facts, memberships and notes apart, and `merged_too`, because a merge joins what links to two datums as it joins their facts. `state` takes `scopes_too`, which names the scopes in which more holds, so that a person who asks about a character of a story is told where to look. A service from before knows none of these, so the numbers of the protocol rise (D107).
`datum add`, `datum show`, and `datum` alone use the only view of a store without its name, as the owner settled for every command. The other commands followed with D163. The settled page also says that `datum show` tells whether a datum is stale. That came with D150. With several views and none named, `datum show` of an identity shows the datum as it was captured, which is what `datum get` was used for.
Alternatives: guess that a word is a link when it is a name, which what the owner approved rules out; put a link into the column `value` with a mark, which mixes two kinds of data; let `@` in a name make an alias, which nobody asked for; mark each thing and note when it is captured, which an older store lacks; keep a count of what links to each datum in the store, which has to follow each view and each moment; and list every datum in `datum` alone, as before, where facts and names crowd out the things.
What would change it: people who type an `@` for a text often enough that the refusal is in their way, a need to see old links in `datum show --history`, or a store in which more than 100,000 link to one datum and the exact number matters.

**D149. Names and aliases are found by an index.** Agent, on 2026-12-25, on the finding of an independent review of D148 that each look-up by a name read every name of the store. Every command looks names up, and `datum add` with ten words did it many times.
The store has an index of the texts of the field `name`, and one of the texts of aliases, in small ASCII letters. SQLite can make no other letters small by itself, and an index may use only what every DNA has, because an older DNA that writes to the store has to keep it up. So the texts with other letters are in a small index of their own, and are compared one by one, as before. Each index is made when a store is opened, and needs no later form.
Measured on one machine with a release build, from the command line, in a store of 250,000 names and as many aliases, as the median: `datum add` with ten words took 1,060 ms and takes 54 ms, with one word 290 and 21, `datum show` of a name 107 and 13, and of a name in another letter case 271 and 17. A capture of one fact took 5 ms and still does, and one of 5,000 datums, 1,000 of them with a name and an alias, 49 and 58. The file grew from 69 to 82 MB. The first opening of a store of that size takes a second, once.
Alternatives: ask for all words of a command at once and keep the answers for its length, which leaves each command with at least one reading of every name; the index of words, which folds accents too; and a function of DNA in the index, which an older DNA lacks, so it could not write to the store.
What would change it: a store with very many names in other scripts, where the texts that are compared one by one are slow again.

**D150. A search finds a thing by words, by facts, and by what it was worked out from, and a text that needs another look says so.** Owner, on 2026-12-25, on [dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8079273221). The settled page says that `datum search` takes words and `field=value`, that all of them have to fit, that names come first and then the newest, that `--history` takes the place of `--corrected-too`, that `--stale` and `--derived-from` find what was derived, that `--derived-from` says so when something is recorded, that `fact change` keeps the sources unless others are named, that `datum show` and `fact show` say without being asked that a text is stale and why, and that the commands of `answer` go. The rules are in the [ask spec](../.agents/spec/store/ask/README.md) (UC49), the [reach spec](../.agents/spec/store/reach/README.md) (R1075 to R1085), the [capture spec](../.agents/spec/store/capture/README.md) (R1074, R1087), and the [derive spec](../.agents/spec/store/derive/README.md) (R1073, R1086, R1089).
The agent chose the rest. A search is a request of its own, `search`, beside `words`. `words` gives each datum that says the words, which the dashboard and programs use, and it stays as it was. `search` gives things and notes, and the thing that a datum tells of is worked out from the shape of what is recorded: a fact tells of its thing, an alias of its datum, a remark on a fact of the thing of that fact. So a store of 0.1.0 is searched like any other. Each word is a part of its own, so `ada nurse` finds Ada, who is a nurse, though no single text says both.
A search is not read in parts. It gives the first and tells how many there are, because names come before the newest, and a place to go on from in such an order would have to follow each change. A person who gets too many adds a word.
DNA looks at a limited number of datums for each part, so that an answer comes within 100 ms in a store of a million. When it did not look at all, it says "at least". The smallest part decides where it looks, so a rare word with a common fact misses nothing. To know what is stale, DNA has to read each source twice, so it judges a limited number of kept answers at a time, the newest first.
When it found nothing and did not look at all, it says so and never that nothing fits. Of two parts that are both beyond the limit it starts from the rarer one, and it also compares the newest of both. A thing whose datums are older than that is still missed. To find it would take reading every datum of one part, up to a hundred thousand.
A reason for a stale text begins with the name of its thing when that is not the thing of the text, since `job was nurse` beside the job of somebody else misleads. A thing with several stale texts shows each, up to 10, and then a number. An independent review of 2026-12-26 found both. It also asked that a number is found as a word: only by its whole written form, so that `42` does not find 420, and not by the place of a member in a set, which would find a thing in every list. That takes an index of the numbers. A field or a name that only others use is read by whose datums a command reads, after the view had its turn.
What is stale is still nowhere marked (D93). `edit` takes `derived_from`, and by itself derives a text that something happened to from what holds now, also for programs.
A source that ended gives way to what took its place, and one in whose place nothing holds is left out. The answer tells of both. A source that only this view does not count is kept, and the text is unsure in this view, because to drop it would leave every other view without news of it. The first form kept the sources as they were, so after `fact change` the text rested on a fact that had ended, and nobody was told of the next change. The coordinating agent found it on 2026-12-26. "In its place" follows what replaced or followed the fact, and the fact of its own line that ended it, and not every fact of the field, since what somebody else says there is not what the text was based on. For the same reason a plan that is cancelled makes stale what rests on it.
A correction of the text keeps its sources as they were read, since only the wording was wrong and a stale text must not look fresh for that. Only where a source had ended before the text was said is it based anew, because nothing else could ever make DNA tell of it. A fact that ended is refused as a named source, with the command that names what holds, because the text would be unknown at once. A capture by a program still takes it, since it can say when it read it. `--stale` finds what is stale, and shows what DNA cannot tell of in a second table, `unsure`, with why. An option of its own, `--cannot-tell`, was there first. The owner found its name unclear on 2026-12-26, and approved the second table in its place. A person reads `unsure` everywhere. The requests of programs keep `unknown` for the state, because released programs read it. The owner asked why DNA says one thing in several ways, so what a person or an agent reads has one word for each: `derived_from`, `source`, `stale`, `unsure`, and `text` for what was derived. `Kept answer` stays the word of the model and of programs.
Two parts can ask for facts of one field with one value in a large store, so facts have an index by field and value. It needs no later form, and it uses only what an older DNA has, as those of D149 do.
Measured on 2026-12-26 on one machine that also did other work, with a release build, from the command line, in a store of a million datums, each 100 times, as the median and the slowest of a hundred: a common word took 37 and 49 ms, a rare one 5 and 6, a number 3 and 4, a fact that 100,000 things have 21 and 28, two common words 62 and 71, a common word with a common fact 54 and 61, `--stale` 66 and 73, `--derived-from` a datum that 1,000 answers rest on 34 and 56, and both together 71 and 99. So each came within the limit of 100 ms. An earlier run, while other programs kept the machine busy, missed it: 66 and 106 for two common words, 62 and 126 for a common word with a common fact, and 99 and 220 for two common ones that share nothing, which now took 52 and 60. The table `unsure` came after that. Beside the build without it, on a copy of one store where DNA cannot tell of a quarter of the texts, `--stale` took 76 ms at the median against 73, and both together 83 against 80, on a busy machine where the slowest took over 100 ms with either build. The index of numbers made no difference to a capture that could be told from the noise: about 3 ms at the median with it and without it. `cargo bench --bench scale -- search` measures it.
Alternatives: give `words` the new conditions, which would change what each match of it is; one text has to hold all the words, as in `words`, which finds nothing for a name and a job; an order by how well a result fits, which nobody can predict, and which D127 rejected; mark what is stale when a source changes, which D93 rejected; and count everything in every search, which takes seconds for a word that a hundred thousand texts hold.
What would change it: people who need the exact number of a very common word, or who search a store with thousands of kept answers for what is stale, since that needs a note of what each kept answer rests on; or a need to read a long list of results to its end.

**D151. A thing is removed by the same datum as a fact, and what only tells of it goes along; erasing takes the whole.** Owner, on [dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8079273221). The settled page says that `datum remove` makes a datum turn up no longer while everything stays recorded, that removing the removal brings it back, and that `datum erase` with `--yes` deletes for good and says what is left. The brief of the work, on 2026-12-26, added that the alias of a removed thing is free, that a link to it is marked `(removed)`, that what was derived from it is stale, and that a link goes with the erased fact that made it. The rules are in the [capture spec](../.agents/spec/store/capture/README.md) (UC51), the [ask spec](../.agents/spec/store/ask/README.md) (UC52), the [derive spec](../.agents/spec/store/derive/README.md) (R1152, R1153), the [forget spec](../.agents/spec/store/forget/README.md) (R1160 to R1166, R1177), and the [reach spec](../.agents/spec/store/reach/README.md) (R1170 to R1176).
The agent chose the rest. A removal is the datum that names something in the role `removes`, as D147 made it for facts. There is one form for all datums, so a store needs no new form, and an older DNA of form 6 reads it.
Anybody can remove what somebody else recorded, and it is gone in every view (D221, D222). To let only the author remove would leave a person with things of agents that no longer run.
Anybody can remove a view but the built-in one (D222), and D229 says where that is recorded. A view that is removed still works by its identity, so a program that uses it goes on.
A removed thing is asked for by its identity as before. Lists leave it out, and with it what says something only of it: its facts, its places in lists, and its aliases. The first idea was to hide only the thing. Then a search would find a fact about something that no list shows. A new fact about a removed thing is kept and does not bring it back, because a program that records on its own would undo what a person did.
Undo is a removal too, so it has an author and a time and can be undone. Withdrawing the removal, as D147 had it, would say that the thing was never away, and an answer about yesterday would change.
Several datums that were merged are removed by one removal that names them all, so one identity brings them back. When only some of them are removed, the others stand for them.
A text that was worked out from the place of somebody in a list is stale when that person is taken off the list, and also when the whole list is removed. Owner, 2026-12-26: "q102 yes, stale in both cases". Before, a removed list left such a text as it was, though the place was in no answer any more ([dna#148](https://github.com/cyberuni/dna/issues/148)). A text that was worked out from what is noted of that place, such as that Ben drives on the trip, is stale too when the list is removed. Owner, 2026-12-26: "q106 yes" ([dna#157](https://github.com/cyberuni/dna/issues/157)).
What was derived from a reading of the place, or from a remark on such a note, follows the same rules, and each of them is stale also when the person is taken off the list. Chosen by the agent.
An alias that another datum took meanwhile leads to both after the undo, and the answer says so. To take it from either would change what somebody recorded without being asked.
An erased fact loses the connection to its value, since that is what the fact said. It keeps its thing and its field, so that a corrected value does not come back. An erasure of a whole thing also removes it. The record of the erasure does both, in every view, and at every time. It takes only the datum that was named, and not those merged with it, because a wrong merge would delete what nobody named. The answer names them.
A fact added between `datum erase` and the same command with `--yes` goes too, because everything about the datum is to go, and the answer says what was erased. Owner, 2026-12-26: "agree with the erase ben case".
A fact about two things stays while the other one is there, as an alias that leads to two does, and the answer names it with the other thing. A thing that was erased as a whole holds nothing back, so the fact goes with the last of the two. Otherwise it would stay for good, about things that nobody can look up any more ([dna#137](https://github.com/cyberuni/dna/issues/137)). To take it would lose what somebody said of the other one, without a word. Whoever wants it gone erases the fact by its identity, and the answer names first every thing that it is about. Decided by the coordinating agent, 2026-12-26, after a review.
The text of an alias goes with whatever connects it, also when that is erased by its own identity. Before, only the connection was cut. The text could then still be found, and was listed as a thing of its own. A text that somebody recorded as something of its own does not go (D301). Chosen by the agent.
The answer said by role what stays, such as `of`. A person cannot know from that that it is an alias. So the command says it in words, and an alias that stays is shown by its word. Programs get the role too. The first command, which only asks, is answered as a question is, because in a large store it takes seconds, and every capture waited for it. Chosen by the agent, after [dna#137](https://github.com/cyberuni/dna/issues/137).
Alternatives: a mark on the thing that hides it, which is a second way to say one thing; removing each fact of a thing by itself, which is slow for a large thing and cannot be undone in one step; and refusing to record about a removed thing, which breaks programs that do not know of it.
What would change it: people who share a store and remove each other's things without wanting to, or a need to see removed things in the lists.

**D152. Of removals that remove each other in a circle, a later one counts before an earlier one.** Agent, on 2026-12-25, on [dna#116](https://github.com/cyberuni/dna/issues/116). The test over random stores overflowed its stack.
A removal names only what was recorded before it, so it was thought that no removal can lead back to itself. But what replaced a removed datum is removed with it (ask#R1032). So a datum that replaces another and removes that same one removes itself. So do two: one removes a fact, and a later one replaces the fact and removes that removal, to take it back. A question about either never ended, and it ended the service for everybody each time it was asked.
In such a circle, a removal is not removed by itself, or by one of the circle whose place is before its own. The place says who counts (ask#R1032, D154). So whoever takes a removal back gets what they meant. This stays so when something else removes one of the circle. The answer does not depend on which datum is asked about first. Every store without a circle answers as before.
Alternatives: refuse such a capture, which leaves the stores that hold one already, and refuses the second case, which says something sensible; never let a removal remove what was recorded after it, which is a simpler rule but changes the answers of stores without a circle; and let none of a circle count, by which nobody could take a removal back in this way.
What would change it: a circle that somebody made on purpose, where the earlier removal should count.

**D153. A fact that was corrected or changed thousands of times holds up no question.** Agent, on 2026-12-26, on [dna#118](https://github.com/cyberuni/dna/issues/118), [dna#113](https://github.com/cyberuni/dna/issues/113) and [dna#115](https://github.com/cyberuni/dna/issues/115). A fact that was corrected some thousand times, or some hundred things that were merged into one, held up a question for minutes, and with it everybody who used the same service.
The cause was one pattern in many places. A loop went over a chain, a group or a field, and read the whole of it again at each step. Now a question goes over a chain, a merged group, a field or the scopes of a field once, or a fixed number of times. What a datum takes over from those before it in its chain is worked out once, from the first on, and kept for the length of the question. Where one replaced several, it is kept which datum of the chain did, and what was removed beside the chain is looked up from there. So is which datum says what a removal removes (D154). Which fact ends which is looked up in order of time, and not by comparing each with each. All that were merged share one group. A schema with many corrections of its parts is worked out in one pass. Nothing is kept in the store for this, so the file has no new table and no new index, and an older DNA can write to it.
The commands had the same pattern: one request for each step of a chain. So a state, and `get` with a view, tell what a datum takes over, for the roles that the question names (ask#R1110). They do not tell it unasked. A fact can have thousands of sources or scopes, and when each of its corrections repeated them all, an answer took 64 MB, and the service close to 1 GB. A command asks for the sources only where it needs them. `get` tells also where a merge leads. A question for a state can name the facts that it wants, ask for only what is planned, or name the most facts that it wants, and until where to count (ask#R1111, ask#R1112).
`datum show` of a thing with many facts shows 30 and counts up to 1,000. Beyond that it says "at least", as the other tables do from D148 on. To know the number, DNA would have to work out each field.
A question for the newest things, and for what connects a datum, has to know of the few datums that connect more than a plain fact or membership does. It read all of them in the store. It now also starts from the datum that is asked about. Which way is shorter is not known before, so it takes turns between them, twice as far each time, and the first that ends gives the answer. For somebody who recorded nearly all of a very large store both ways are long, and there the turns cost some of the time on top. The way over the few datums gets the longer turns, because the other one is the shorter mostly where it ends soon. In a store with 300,000 of each, the author took 27 ms by the shorter way alone, 30 ms with these turns, and 36 ms with even ones. Where the other way is the shorter one, these turns took 14 ms, and even ones 5 ms.
The service follows a merge to its end by the rule of ask#R1032, by which a merge that something else followed or removed still counts. The command had left such a merge out, so `datum show` could name another end than `datum` alone did.
The specs state one limit for all of this (ask#R1113). The times of each shape are in the bench `shapes`, since nobody relies on them.
Some shapes still take time that grows with the square of their size, or close to it. They are the history that `datum show` gives of a fact that was corrected thousands of times, each time together with a second datum that is removed, which took 34 s for 20,000, what holds in the place of a fact in thousands of scopes that was corrected thousands of times, which took 3.5 s for 4,000 of each, merges in circles that are joined to each other, for the question what is derived from something, and versions of a fact that were corrected by two each.
That the faster code gives the same answers is checked by the bench `compare`, which asks another build of DNA the same over random stores.
An edit reads the store at one moment, as a question does, so that it does not lock the file anew for each datum that it reads.
Programs and services of before this do not fit together, as after D150, so the number of what they say to each other rises to 9.
Alternatives: a limit on how often a fact can be corrected, which refuses what somebody has reason to do; a table that keeps the end of each chain, which each older DNA would leave wrong, and which differs from view to view; a time limit for a question, which leaves the asker without an answer; and an exact count for `datum show`, which takes a second for 20,000 fields.
What would change it: people who need the exact number of facts of a very large thing; or many kept answers that each read a thing with a long history at a moment of its own, since each is still judged by reading that history at its moment.

**D154. Rare wrong answers are mended by saying what a word meant.** Agent, on 2026-12-26, on [dna#109](https://github.com/cyberuni/dna/issues/109), [dna#122](https://github.com/cyberuni/dna/issues/122), [dna#118](https://github.com/cyberuni/dna/issues/118) and [dna#99](https://github.com/cyberuni/dna/issues/99). Reviews had found them, and each came from a word of the specs that two people could read in two ways.
A fact came from the one that its own edit names. A fact that it only overtakes is not where it came from, though it follows both (capture#R1021, capture#R1036). Without this, an edit ended a value that nobody named, in 352 of 95.6 million histories of five steps.
Two exceptions came with longer histories. What overtook a plan for the named value is there in the place of that plan, so it stands as if it came from the named value. And while the named value holds, nothing that has started took its place, whatever it came from, so an edit of one of two values leaves the other. No edit broke a rule of capture#R1037 any more in random histories of six to nine steps.
Known, and not mended: in about 8 of a million such histories, a plain fact ends a value that is not of its line, or leaves the field empty, mostly after a removal.
A source that the view does not count gives way to the new fact when another edit of the same capture names it, or a datum that came in its place, or else when the capture ends what holds there for somebody who counts its author too (capture#R1074). The new fact follows it in every view, so nobody is told of something they cannot see.
The place of a removal in a circle is where it was recorded that says what it removes (ask#R1032). A correction of only its text says nothing about what it removes, so it keeps the place. Before, it brought back a removal that somebody had taken back (D152).
A datum that replaces several is removed with each of them, also through others. A scope that gets a timeline makes stale what was derived from the facts in it (derive#R830).
The answers `state` and `members` give no text for a fact that they only mention as the one that another follows, replaces, or stands beside (reach#R1102). An agent read the old text as if it held.
Alternatives: for the circle, let whoever corrects a removal say again what it removes, which nobody would know to do. For `names`, mark the old text as old, which changes the form of `names` for every program, and an agent can still miss it.
What would change it: a program that needs the old text in the same answer.

**D156. A service whose file was deleted stops after five minutes without use.** Agent, on 2026-12-26, on [dna#50](https://github.com/cyberuni/dna/issues/50). Such a service refuses every request, and went on for an hour all the same. A program that made and removed many stores left a process for each.
It goes on for a while, because it is the last that holds the data, and because a new service would make an empty store in its place (reach#R571, reach#R572). A person who removed the file by mistake sees the refusal, and each request gives them five minutes more. A restart is still refused.
This needs the file that tells how to reach the service, and for a restart the lock beside the store. When all files of the store were deleted, DNA does not find that service, and the next request makes a new, empty store. The old service harms nothing and ends after the five minutes. Nobody has decided that this is right: the owner said "Probably, but not sure" on 2026-12-27, and the question stays open (reach, Q125).
The five minutes are only for a file that no name leads to any more, so that nobody else can open it. The system tells that of the file which the service holds open. A file that was moved, or that has another hard link, is one that somebody may go on with, and its service puts everything into it and ends at once (D157). Where the system does not tell, the hour holds.
When the five minutes are over, the service leaves the log at its place as it is, because it can be all that is left of the newest captures. While it holds something, no new store is begun there (copy#R1112).
Alternatives: stop at once, which takes the data from somebody who could still get it back; and a method of the client that stops the service, which helps only a program that knows to call it, and can still be added.
What would change it: somebody who needed the data after the five minutes.

**D157. A store follows its file, and the file says when it needs its log.** Agent, on 2026-12-26, on [dna#127](https://github.com/cyberuni/dna/issues/127). A person who moved a store while its service ran could lose captures that were confirmed, or the whole store. Two services had one file open, each with a log of its own, and the old one put its log into the file when it ended. The door and the lock that keep a second service away go by the path, so neither service knew of the other.
SQLite holds a lock on the file itself for as long as a process has a store open, and that lock goes with the file. So DNA asks the system who holds it, before it opens a store and again once it holds one itself, which keeps two that start at the same moment apart. Every DNA holds it, 0.1.0 too. When it is the service of another name, DNA asks that one to put everything into the file and to end. Nobody has to know that there was a service. When it does not let go, DNA refuses. Programs that are not DNA are in D158.
A service looks once a second whether its file was moved, and then ends by itself. It does not when the file was deleted, because it is then the last that has it open. D156 says how long it goes on. So the captures are in the file soon, also when the old folder is removed and nobody could reach the service. Its door stays as a note, because a program that still names the old place would begin an empty store there, and what it captures would be found in neither. The next service, which finds the file at its new place, tells the first one so when it asks it to leave. The file can be back before the first one looks, and it left no note then. For the same reason DNA makes a file only where none was when it began to look, and a copy never does.
Two things need a note in the file. A file that comes alone, after its service was killed or from another drive, looked like a whole store that is older. So the first capture of a service writes into the file itself where its log is. It is one table, and needs no later form. A copy leaves it out. How it is written and taken back is in D158.
`cp` writes into the file that the service has open. DNA knows when it wrote to the file last, so it notices, confirms nothing more, and leaves the log as it is. A person who only touched the file sees nothing of it.
The log of a killed service was also read into another store that was put in its place, when the door was gone. D158 has the two files tell whose log it is. A log that DNA 0.1.0 wrote tells nothing, so it is compared. DNA takes no recording and no mark out of a store, so a store that is read with its own log still has every one that its file has alone. With the log of another store some are missing, or the parts contradict each other. Then it refuses, and folds nothing.
What this cannot do: a program of 0.1.0 that names an old place still makes an empty store there. A service of 0.1.0 whose folder was deleted cannot be reached, and is waited for. A capture that is confirmed while `mv` copies the store to another drive can be lost, so the page about copies says to stop the service first. On Windows a file that is open cannot be moved. The locks are the same on macOS, where the tests run after a merge, and DNA keeps no store on a network drive (R7), where they may not hold.
Measured on 2026-12-26 beside the build of `main`, 60 times each in turn on a busy machine, with a release build from the command line, as the median: a question that starts the service took 24.4 ms and takes 24.3, a capture 7.5 and 7.7, a question 4.5 and 4.5, and a stop 326 and 326. What the note costs is in D158. When another program has the store open, a start takes about 40 ms more, because Linux takes that long to list who else holds a lock.
Alternatives: a lock of our own on the file, which an older DNA does not have, and which on macOS keeps SQLite itself out; a note in the attributes of the file, which `cp` drops and some drives do not keep; refuse every store that was moved until the person stops the old service, which asks them to know of it; and move the log to the new place by itself, which can take it from a store that is still there.
What would change it: a person who has a store with two names in constant use, since each change of the name starts a service anew; or a drive that keeps no locks.

**D158. The file and the log tell whether they belong together, and nothing else has to.** Agent, on 2026-12-26, after an independent review of [dna#129](https://github.com/cyberuni/dna/pull/129) tried to break D157. It lost confirmed captures without a word where an empty log, a door or a time was taken for a sign, and it found whole stores that were refused. Each sign was one that DNA or another program can leave too.
The rule behind all of it: DNA never carries on silently with a store that is not whole. It refuses, and says what to do. The owner said on 2026-12-26 that the causes need no list, because "the store can be corrupted for whatever reason", and that what matters is what can be done then. A doctor and a repair follow in [dna#152](https://github.com/cyberuni/dna/issues/152). The owner did not go through the cases below one by one.
So the note of D157 is written into the file, and the next change takes it back in the log only. Whoever puts the whole log into the file takes the note out with it: DNA, SQLite when the last program closes a store, `.backup` and `vacuum into`. Such a file is whole, and opens. The file alone still has the note. That holds only when nobody puts a part of the log into the file. So DNA does it itself, not SQLite: with the note as the last change, when nobody reads an earlier state, and all at once. In between, one connection of the service reads the file in the way that keeps every program from writing to it. That holds only while the service runs. After it was killed, or was stopped while another program read the store, another program can put a part of the log into the file, as SQLite does when somebody still reads an earlier state. When that part has the change that takes the note back, and the file is then moved without its log, it opens without the captures after that part, and says nothing. Nobody of DNA runs then, so nothing can be noted. A log that lost its end is not told apart either, once a first change is in it, because it looks as if a service had been killed there. When another file takes the place of the log while a service runs, that service goes on, and writes into the log that it has open. When the new file is an older log of the same store, and the service is then killed, what it confirmed since is gone, and nothing says so. It was so before this decision too. It is a fault, because the service could notice that the log at its place is not its own ([dna#166](https://github.com/cyberuni/dna/issues/166)).
The note names the place of the store, because the refusal has to say where the log is. The change that takes it back empties that too. So a file that a service left whole does not tell in which folder it was, and whoever hands it on does not hand on the name of a user. A store that was copied with `store copy` still holds the place of the copy, because that is a part of its history (D70).
Each time has a random name. The file has the last one. The log has its own, and those before it that it goes on from. SQLite numbers a log anew when it begins it anew, which tells which of them count. A service can be killed when a log has only begun. Then the parts behind its head are of the log before, and the last note in them counts. The new number is mostly one higher, and sometimes a random one.
This is the table. `engine::opens` holds it and follows it, and `tests/moved/table.rs` goes through each of the first eight lines with each kind of door. `tests/moved/beside.rs` has the ninth. The ninth is no part of the others: without it, an older copy of the log hides confirmed captures without a word.

| The file | The log | What DNA does |
| --- | --- | --- |
| 1. missing or empty | holds something | refuses, so that SQLite does not remove the log |
| 2. missing, and a door says that it was moved | missing or empty | refuses, so that no new store hides that |
| 3. missing | missing or empty | makes a new store |
| 4. has no note that it needs its log | missing or empty | opens it |
| 5. has the note | missing or empty | refuses, and opens it once a person made the sign |
| 6. any | goes on from this file | opens both |
| 7. any | goes on from another file, or from this one at another time | refuses, and reads nothing from it |
| 8. any | tells nothing | refuses when a door tells that it is of another store; otherwise reads all of both first |
| 9. has the note | goes on from this file, as a longer one does that was left at its last place, with no store | refuses, names both, and opens it once a person made the sign |

A copy reads through a connection that was opened together with the store, and not one of its own (agent, on 2026-12-28). SQLite finds the log by its name, but a process shares what it knows of the log by the file. So a connection that is opened after the log was moved looks for the captures of this store in whatever lies at its place. With no log there, a copy failed with "disk I/O error". With the log of another store that began as a duplicate of this one, the copy held what was said in that one, and a check called it whole. DNA 0.1.0 has that fault too, and there a log that does not fit also gave a copy that was damaged, without a word. Two such connections are kept. They read nothing between copies, so the log can be put into the file. When both are in use, a third copy opens one of its own if the log is in its place both before and after that, and is refused if it is not. That one is closed after its copy and never lent again. A log that is moved away and back within that moment, with another one in its place meanwhile, is not noticed. Alternative: let that copy wait for the others, which needs a list of those that wait, for a case that nobody is known to have met.
What would change it: a person whose third copy at once is refused, or who meets the case that is not noticed. Then that copy waits for the others, and none is opened later. A way to ask SQLite which log a connection has open would do too.

The door says where a service is, and that a store was moved. In the lines 4 to 7 and 9 it says nothing, whosever it is. A door that is itself a copy, as after `cp -r`, leads to another store, so nobody goes in by it.
Some rows cannot be told from another. When a service is killed in the milliseconds between the note and the change that takes it back, and SQLite then puts the log into the file, or a program copies the store as a whole in that moment, the file is whole and has the note: it is refused, because the other mistake is a loss without a word. The same happens when such a file is then copied or moved without its log, also by a second name of it. The random test meets it when it cuts a stop short at that moment, and the file always held all that was confirmed. A program that copies the file page by page, and not through SQLite, gets the note too. A file that DNA 0.1.0 captured to last has no note, so it counts as whole, also when its log is missing: this errs on the other side, because every store of 0.1.0 looks so. A file that was cut short while it was written, and came without its log, is refused as damaged, and the refusal says where to look for the log.
The sign of a person is a file `<store>.without-log`, which nothing else makes. The refusal gives the command. It counts once. No refusal says to remove a store, because it can be the only one left.
Another program that reads the store at the first capture of a service keeps the file from being written. Then the capture is refused after 5 seconds, and questions are answered. That needs no program that reads all the time. Programs that overlap by chance keep DNA out too: with three that each read half of the time, 11 of 13 captures were refused. The service waits for others without keeping its own readers out, other than for 20 ms at a time. A copy or a slow question of the service itself is waited for in the same way, so it holds no other question up. That is so too when the file has the note of a service of before. Captures went on in that case at first, and a random test lost some without a word: an older copy of the log fits the same note. So each service that captures begins with a note of its own. DNA on `main` confirms in these cases, and the captures can be lost. A program that opened the store in the middle of a move, or before a store was moved away and back, can share a wrong picture of the log or of the size of the store with DNA. SQLite would write over what was confirmed then, so DNA refuses until that program ends.
That picture is in the file `-shm`, which SQLite finds by its name. When it is removed or replaced while a service runs, the next program has another one, and knows nothing of what the service writes. So a service looks before it writes, again before it confirms, and once a second, whether another file has that name beside its log. Then it confirms nothing more, leaves the log as it is, and ends. One such look takes 10 µs, so it adds 20 µs to a flush of several milliseconds, however many captures are in it. To look only once a second would save that, and would lose what was confirmed in that second. A look that finds no file there is fine, because the next program makes one from all that the log holds. That file can also be about the log of another store. So DNA judges a file and its log without it: SQLite reads the two by itself when it takes no locks. Nobody is then told to move away the right log. A service that was killed can leave a change in the log that no program knows and that nobody was told of. The door tells which `-shm` that service used. When it is still the one there, the change was not confirmed, and the store opens.
 Any other program that has the store open keeps nobody away. A process that the system does not name, such as one in a container, can be DNA, so it does.
When the log is long, with over 4,000 parts, and another program reads, a service waits for that program once for 5 seconds, and not again for a minute. The log grows meanwhile, and nothing is lost by that. What is left of a copy that was cut short is cleared up only when nobody has to be waited for. A capture asks 19 questions first, so when each of them waited for that, one capture took up to 190 seconds.
A service looks each second whether its door is still its own, and ends when it is not. A move that is undone at once puts older files in their place, and nobody would find that service.
The file and the log can be moved apart while a service has both open, and then the log can be beside another file. Two services would write to it, or one would empty it for the other. So each service of DNA holds a lock on its log, which SQLite does not. The next one asks the first to leave, and looks at the file and the log only when it has that lock. A service that ends touches the log only when it is still at the place of that service, or beside its own file. A service of DNA 0.1.0 holds no such lock.
A service looks at the size and the time of the file right before it puts the log there, and keeps the log when another program wrote into the file, as `cp` does. Before, a service looked only after an answer. A slow machine then took such a file for what the service had written itself, and answered from it. A `cp` in the milliseconds in which the log is put into the file is still not noticed. `cp` can write into the log too. The file that SQLite shares has a sum over all of the log, so each look also compares that with the last part of the log, and nothing of another log gets into the file. A question looks first too, so it shows nothing of another store. A `cp` into the file is not noticed either when it leaves the same size and falls into the same step of the clock of the file system, which is up to 4 ms on an older Linux.
What the table says counts for the file as it is at that moment. Two names can lead to one file, each with a log of its own, and the service of one name can put its log there while the other one waits. So a service that waited looks again, and once it has the store for itself it opens it only when the file was not written since.
What is left: a log that was copied while a service ran is also right for the file until that service puts its log into the file again. When that copy is beside the file, and the last place has another store or none of its log, nothing tells that it is older. The two files are then the same, to the byte, as a whole copy from that time.
Measured on 2026-12-26 beside the build of `main`, 40 times each in turn, with release builds from the command line, as the median: the first capture of a service took 10 ms and takes 21, one that also starts it 21 and 37, and a stop after a capture 326 in both, because a stop waits 300 ms anyway. The first capture has four flushes more than before, and a stop after a capture seven instead of two, so a slow drive makes both slower. A start has none more. When another program has the store open, a start takes 57 ms and took 16: DNA reads the list of all locks of the machine, and Linux needs a moment for it, in which no program of the machine gets a lock. So while DNA waits for a process, it looks only at the files of that one, and reads the list again 5 times a second, and not 200 times. One start still reads it several times, because the answer changes: a service is asked to leave in between, and another program can open the store until DNA has it. To look through the open files of each process instead took 215 ms. Every other capture took 6.2 ms and takes 6.4, a question 3.4 in both, and one that starts the service 19 to 20 in both. While other programs kept the drive busy, a first capture took 49 ms and 23 on `main`, one that also starts the service 68 and 41, and a stop 348 to 367 and 327. Later captures and questions took the same as on `main`.
Alternatives: an empty log as the sign of a person, which DNA leaves itself; a note that stays in the log too, which refuses each whole copy; the number that SQLite counts with each change of the tables, which tells some whole copies apart and not a closed store; put each capture into the file at once, which costs two flushes more for each; and write a mark into the file past SQLite.
What would change it: a person whose program reads a store all the time and never lets a service begin, or a way of SQLite to say that the file lacks its log.

**D161. The site shows the released version, and `main` is beside it at `/dna/next/`.** Owner, on 2026-12-26, on [dna#140](https://github.com/cyberuni/dna/issues/140), who answered its question Q89: "yes, set up the release site and /next/".
The site described `main`, and the install command gives the latest release. So a visitor read about commands that the program did not have.
Agent: the released site is built from the branch `released-site`. The release makes it begin at the commit of the version, and small fixes of texts go there too. Every page of `/dna/next/` says that it is about the next version, and search engines are told not to list them.
The released site follows `main` until 0.2.0, because the pages of 0.1.0 are older and worse than those that are there now. The install command, `dna docs` and the addresses in the program lead to the released site. The steps are in [design.md](design.md).
Alternatives: one site from `main` with notes on what is new, which is easy to forget; a copy of the site for each version, too much for 0.x; and to build the released site from the tag, where a wrong word stays until the next release.
What would change it: people who stay on an older version and need its pages on the web.

**D162. A person is looked for before a new one is made.** Owner, on [dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8079273221). The settled page has `init`, `view add`, `change`, `remove`, `list`, and `show`. What a new view starts with is now D175, and where a name is looked for D226. The owner's answers there also settled that [a name is first looked for among those of every view, that several are refused with their identities, and that DNA never guesses who acts](https://github.com/cyberuni/dna/issues/100#issuecomment-8062422351), that [an exclusion is a datum of its own](https://github.com/cyberuni/dna/issues/100#issuecomment-8063247624), what [`init`](https://github.com/cyberuni/dna/issues/100#issuecomment-8075280602) and [`view show`](https://github.com/cyberuni/dna/issues/100#issuecomment-8063912084) tell, and that [`view remove` does what `datum remove` does](https://github.com/cyberuni/dna/issues/100#issuecomment-8065565045). The brief of the work, on 2026-12-26, added that an exclusion counts from now on. The rules are in the [store spec](../.agents/spec/store/README.md) (R25, R30 to R33) and the [reach spec](../.agents/spec/store/reach/README.md) (R895 to R897, R1177 to R1181).
Before, `view new b --by Ada` made a second Ada whenever no view was in use. The two could not see each other's records, and nothing said so. A person who began with DNA also needed six commands to record the first thing, because no refusal said that a view was missing.
The agent chose the rest. The service looks for the name, and not the command line, so a program that sends `new-view` gets the same. An alias counts as much as a name, because somebody who types one means the same person, and it made a second person before. A request compares the text exactly unless it asks otherwise. The command line asks to look again without regard to letter case, as it does for every name (D146).
Two persons whom an older DNA made of one name stay two. Only a person can say whether they are one. The refusal offers the same command with each identity.
Several changes of one view are one capture, checked and kept by the service in one step. A question about yesterday still has the view as it was.
`view show` leaves out what was included before unless `--history` is given, because the settled page gives `--history` that meaning on every `show`. An earlier example on the same issue showed them always. When there is one, the answer offers it.
Who may remove a view was a rule here, and is none any more (D222). The name of a removed view stays taken, as D151 has it, so making a view of that name is refused and offers the command that brings the old one back.
The first view of a store can never be removed or erased, by nobody and in no way. It is called `general` in a new store (D265). Before, the last view could not be removed. The review of [dna#147](https://github.com/cyberuni/dna/pull/147) found ways around that check: a view that was removed could still be named by its identity as the one in use, two removals at once could take away both views, and a raw capture or an erasure was not checked at all. On 2026-12-26 the owner asked "what about deny deleting `main`?". Asked whether `main` should be impossible to remove or erase, in place of the check for the last view, the owner answered "q103 agree." So a store that was begun always has a view, and there is nothing to count. What is kept is the view itself, by its identity. If it went by the name, somebody could give the name away and then remove the view. In a store of 0.1.0 whose first view is removed, it is the first set up of those that are left. The coordinator of the work added both. The check is made where a capture is accepted, so that no request goes around it. The refusal first said "main is the first view of this store, and always stays". On 2026-12-27 the owner asked "How about \"main is a built-in view and cannot be removed.\"?", and it says that now. For an erasure it says "cannot be erased". The coordinator of the work added that, and that the sentence is the same with the name of another view in such an older store. The facts of the view can still be erased, such as a description with a password in it. What holds for the view in use is now D229.
`init` in a store that has views makes nothing.
The number of the service protocol rises to 11, because the commands send the requests `view` and `change-view`. A request that 0.1.0 understands goes on working.
Alternatives: make the second person and warn, which leaves the split; merge those with one name, which guesses; and a request for each inclusion, which can stop halfway.
What would change it: people of one name who share a store and do not want to be told of each other.

**D163. `--all` needs no view.** Owner, on [dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8079273221) and in [an answer there](https://github.com/cyberuni/dna/issues/100#issuecomment-8063912084): `--all`, before `--include-all`, counts what anyone recorded and works without a view. The owner had also asked there that the only view of a store be used without naming it, and decided otherwise later (D176).
The agent chose the rest. A refusal for a view that is not named names views, and offers the same command with `--view`. The coordinator asked for this after trying it by hand. The owner then asked what happens with 50 views. So the refusal names 3 at most, and of more it takes the newest. Which view the offered commands name is now D232. Both messages counted the views at first, such as "the store has two views now". On 2026-12-27 the owner said of that: "maybe don't need to count and or maybe showing the hierarchy of views?" So they only say what to do, and the names and numbers stay in the rows below. The new words are the coordinator's. DNA does not go on in the first view by itself, because what was recorded would then be read by a view that nobody chose.
Without a view, each field is read as a view that sets no rule reads it, and an alias, a name, and a field as anybody recorded them. `--only` with `--all` needs none either (D233). The request `get` takes `only: "every"` too, so that the command line can read names and what became of a datum in the same way.
What would change it: a store in which reading everything by default helps nobody.

**D164. Each group of commands gets a page, and its options come from the help.** Owner, on 2026-12-26, who asked whether one page for the whole command line should be split, and agreed to a page for each group
([dna#142](https://github.com/cyberuni/dna/issues/142)). Agent: a test of the program makes the tables of options from the help, and fails when a page holds others. So the site is still built without Rust, and `dna docs` shows the tables too.
The page on the command line keeps its address and says what all commands share. A link to a part of it that moved is led to its new page by a small script, because only the browser knows that part of an address.
Alternatives: a page for each command, where `change` and `correct` would not stand side by side; tables made while the site is built, which would need the program there; and tables written by hand, which go out of date.
What would change it: a group whose page gets too long to find something in it.

**D165. The new views: a view holds things, and what is said about them is seen.** Owner and agent, on 2026-12-27, on [dna#161](https://github.com/cyberuni/dna/issues/161). It is in force since D221.
The rules, as the design has them:

1. A view holds what was recorded in it and what that is about, plus what is included, minus what is taken out.
2. What is said about the things in it is seen, as long as the field is in it too.
3. Whether something still holds is decided for the whole store, at the moment that is asked about.

The owner answered the questions that led there, and did not see the exact words. On a view through a view: "yes. That's what I envision with set theory." On using a field in a view, which includes it: "I would choose o16." On a value, which is shown and need not be inside: "yes". On corrections and removals, which hold for the whole store: "yes to all". On the build: "yes to both, build the new views for 0.2.0". The words "and what that is about" and "still holds" are of the agent, and came later.
On who may do something the owner said: "don't couple `--by` with authorization." So nothing in the definition asks who recorded an entry. The older rules that did are gone (D222).
The agent wrote the definition out (K61 to K73 and R1192 to R1214 of the [store spec](../.agents/spec/store/README.md)). A datum is a thing or a saying, by the roles in which it names others. One role of a pair is enough: a datum with only a `subject`, such as the one that gives a story its timeline, is about that. The lists of newest things and notes ask for both (`Made`).
The definition is in the code as pure functions, and in the tests as a small model that shares nothing with them. The functions are public in the library, so no lint had to be switched off.
Alternatives: a list of authors, as before, where a person who leaves takes along what they recorded; and to give each view its own truth, where a removal could take away itself.
What would change it: a view in which people miss something that they recorded there, or one that fills with things that nobody wanted.

**D166. What the design of the new views left open.** Agent, on 2026-12-27, all assumed. The owner has answered none of them but G10 (D231). They are G1 to G10 of the plan on [dna#161](https://github.com/cyberuni/dna/issues/161).

- G1. Ada corrects in `main` what Ben recorded in a mission. The mission goes on having Tom, as long as the correction holds (K64, R1193). Else a correction elsewhere would hide what was corrected. When the correction is about somebody else, such as "Ben is on the crew" in place of "Tom is on the crew", it brings in Ben, and Tom no longer (R1205). Else the mission would keep Tom by an entry that nobody holds to be right.
- G2. A task is moved from one list to another. The new membership is about the new list and the task, and not about the old membership (K62, R1194). Else it would show only where the old list is inside too.
- G3. A removal names ten things, and one is outside. One that is inside is enough to see it (K66, R1195).
- G4. A summary names what it read with `of`, as an alias names its datum. Only an alias and a merge are about it (K62, R1192).
- G5. A question for history also takes what was corrected or removed (R1202). Else the history that tells why Tom is gone would be gone with Tom. The plan names removed entries only. A withdrawn one is the same case.
- G6. A list on an included list is inside, and its members are not (K68, R1197). `spec.md` has it so for sets: a member of a member is not a member. A view on a list gives nothing of its own either.
- G7. A single saying cannot be taken out (R1199). It would need a second way to hide something, beside removing it.
- G8. A capture that names no view is refused when the store has one (D176), and that of a program is in no view when it has none (R1200). One that sets up a view is another matter (D175).
- G9. Sayings that lead only to each other are not seen, and bring nothing in (K63, R1201).
- G10. Only a merge makes two datums one, and it does so in the whole store (R1203). A plain fact, such as "may be the same as", makes nothing one, and fits a program that is not sure (D231). This is the price of deciding for the whole store what holds.

What would change it: somebody who is surprised by one of them in a real view.

**D167. A withdrawal or a removal brings nothing into a view.** Agent, on 2026-12-27, assumed. Writing the definition out showed it.
A removal is a saying about what it names, and a saying brings in what it is about. So Ada, who removes in a mission all that a program recorded there, would bring in with the removal the very things that should go. The owner agreed to that way of cleaning up ("good idea", Q120), and it would do nothing. So an entry brings in nothing that it reaches only by withdrawing or removing (K64). A replacement and a confirmation still bring in what they name: whoever rewrites a note of another view finds it where they did so. What is lost: a fact that is withdrawn in a view where nothing else is about its thing is not seen there, but by a question for history.
Ten more cases that the design does not name:

- A recording is a thing, in the view that it was made in, and what it recorded is only named (K64, R1192). The design has it as a saying about what it recorded. Then one fact about the recording of an import would bring in every row of it, and a withdrawn fact would stay through its recording. Whoever wants all of an import in a view imports it into a view of its own, and includes that one.
- A saying that is included, or is on an included list, brings in what it would bring in as an entry of the view (R1209). Else including it would show nothing. What happens to it later is in D169. An included removal does bring in what it removed. The rule above is for cleaning up a view, and whoever includes a removal wants to see it.
- A correction says what the one before it said, role by role (K64). So one rule serves a new value of a fact, another member, another removal, and a note that is rewritten along with something else. A correction of another kind, such as a fact in place of a membership, says both. Only a raw capture can record one, and no rule of its own is worth that.
- Only including the thing itself undoes taking it out. A list, a view or a fact that is included later does not.
- A correction of what the view said keeps the place of what it corrects (R1208). Somebody who only mends the start of an old inclusion does not decide again about the thing, so a later taking out goes on. It is so for a thing that is new in the correction as well (D168).
- A word of DNA cannot be taken out. Without `name`, nothing in the view would have one.
- Scope does not matter for what a view says (K61). It is the rule of an alias. With closed scopes, a question about a story would find nothing that the view includes. A point of a story is no date, so for such a question dates are read at the present, as when it names no time. Somebody who is on the crew until 2079 is on it for a question about the second chapter too. The owner decided this on 2026-12-27 ([Q172](https://github.com/cyberuni/dna/issues/161)): "yes, read dates as of the moment you ask3 That's fine."
- Who is on an included list is another matter, because stories have lists too. Tom joins the crew at the fifth chapter. So a question about that story finds Tom from there on, and a question about no story does not (R1206). Who is on the list in no story is found in both.
- A view is in itself, and cannot take itself out (R1207). The owner said: "View is a datum, and "current" or "current_date" is just a field." So a fact about a mission has to be seen in the mission, wherever it was recorded.
- A membership can name several members. One that is seen is enough, and the others are not told (K66). Else taking out Ben would take the place of Mara on the list along.

Alternative for the first: let a removal bring in only what no removed entry was about, which needs a second look at every entry.
What would change it: people who look in a view for a withdrawal that they made there, and do not find it.

**D168. Where a view ends, and what goes when a list is taken out.** Agent, on 2026-12-27, assumed.
The owner had asked what the boundary of a view is: Ada is in the view, Ada's job is nurse, so is nurse in it? The answer put to the owner was that a thing is in a view only when it was included, directly or through a list or another view, or when somebody recorded something about it there, and that a value is only shown by its name. The owner said (Q153): "I think so. Test it out." So it was played as a story, which is in the tests, and it came out so (K65, K66). It is not settled beyond that.
From it follows what goes when something is taken out (K70, R1210): the thing itself, and everything that came only through it. One rule serves a list, a view, and a fact, however they came in. The mission has the crew, the crew has the night shift, and the night shift has the guests. When the mission takes out the night shift, the guests go too. This rule is of the agent, from a review that tried on random stores which laws hold. The owner had asked back what removing a list means, clearing it or deleting it (Q150), and had asked of an earlier rule: "Why do guests stay?"
The rule is told by the links in a view, and not by each way to a thing. The two differ only where two views take out views that are deep in others, in 6 of 200,000 random shapes. The links then show more, and never less. To follow each way by itself, what was taken out on it has to be carried along. That took twice as long with each step, and in general it can solve any logic puzzle, so no fast way to do it is expected. The links of 602 views take about half a second in the tests.
A correction keeps the place of what it corrects in the same view (R1208), also when it names something else there. So it is as if the right thing had been said at first. The place goes with each thing that the correction says, and not with the correction, because a correction says it for each apart (K64). Else somebody who corrects two inclusions at once brings back the one that was taken out in between. An inclusion that is moved to another view is a new word there, since that view said nothing of it before. The alternative was one place for each view. It mended this only where the two inclusions were of two views.
A view that is a list too has in it what is on it, and gives others exactly what it has (K67, K68, K73). Four rules were tried before, each with the case against it:

- What is on the list comes only to those that include the view. The mission has Tom on it, and has him itself through a circle of the crew and the night shift. It takes out the night shift, and Tom stayed, though he came only through that.
- A view adds nothing to itself. Then two views that include each other do not have the same (R1196). The owner said yes to that they do ([Q121](https://github.com/cyberuni/dna/issues/161)): "yes. That's what I envision with set theory."
- A view has what is on it as a list only while something that it includes leads back to it. The crew has Ben on it, and takes Ben out. Whoever included the crew had Ben, and the crew had not.
- A view includes itself. A removed crew lost what is on it (R1211). And a datum that renames the mission and removes a fact about Tom brought Tom into the mission.

What it costs: when a datum replaces a view and also says something else, such as that a fact about Tom is removed, or that Ben is on a list, whoever includes the view does not get Tom or Ben by that. The coordinating agent chose this rule, assumed, on the opinion of an independent adviser, who came to it from the bare case and found no break in 52,000 small worlds. The owner had asked for the advice, and has not decided it.
Alternatives for a view: only its own name goes; or only what it has of its own goes, and what it has from further views stays. Under both, it matters whether the mission included the night shift itself or through the crew, and nobody could tell why.
What would change it: somebody who takes out a view and is surprised by what goes.

**D173. A view takes out things by name only.** The coordinating agent, on 2026-12-27, assumed, on the opinion of the adviser of D168. The owner has not seen it.
A view cannot say "take out whatever is in the crew", and no word of a view depends on whether its author is in the view (K73). To take out the crew by name takes out the crew, and what came only through it. With words that depend on what is in a view, two views can contradict each other. The adviser tried the first in 4,096 small worlds. In 904 there is no answer, and in 16 the order in which it is worked out decides, such as with "a: all but b" and "b: all but a". By name, there is one answer, and the order does not matter.
Alternative: allow it, and refuse a word that closes a circle. Then a word in one view can be refused because of what somebody said in another.
What would change it: a real view that needs "all but what is in X", and that no list of names can serve.

**D174. History shows a removed view, and not what came through it.** The owner, on 2026-12-27, agreed to a proposal of the coordinating agent ([Q179](https://github.com/cyberuni/dna/issues/161#issuecomment-8135390357)).
The mission includes the crew, and the crew is removed. The history of the mission shows the crew, and one can look into the crew from there (R1212), with a command that the answer offers (D266). That it is the same for a list is assumed (R1202).
Alternative: the history shows what came through the crew as well. The owner: "I think o23 can be valuable, and it can be added as another `--deep` or `--resursive` option. but the usage is likely limited. When user look at the history, we can provide ways, or the user will just use the GUI to drill down to the individual facts. So we don't really need those options, and those options could also lead to performance issues."
What would change it: people who often look into removed views one by one to understand a history.

**D175. A new view is recorded in itself.** The owner, on 2026-12-27, agreed to a proposal of the coordinating agent ([Q181](https://github.com/cyberuni/dna/issues/161#issuecomment-8136504773)): "yes, always record a new view in itself".
So views stand beside each other until one includes another, and `main` has nothing of a view that was set up while somebody worked in `main` (R1213). The rest is of the coordinating agent, assumed: R1200 is one ordered list, and the first line that fits decides.

- A capture that names a view is recorded there, since a program that says so means it. A request that makes a view names no other one (D223).
- A new view that becomes a part of the mission takes two recordings: the view in itself, and in the mission that the mission includes it. DNA writes both or none. In one recording, what is said of the mission would bring the mission into the new view (K64), and the owner expects that one to be empty.
- A view that is fixed for the way into DNA does not take in a new view. It takes in the other captures of that way. Else an agent that is fixed to the crew could record no note.
- The record of a copy is in no view, because a copy is of the whole store. The other option was the only view, and none with several. It was dropped, since the same command would give another result by how many views there are.
- Where an erasure is recorded is D228.

Alternative: a new view is recorded in the view in use. Then the same command gave another result with a view in use than with none.
What would change it: people who miss in `main` the views that they set up from there.

**D176. No view is used by default.** The owner, on 2026-12-27 ([dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8137103804)): "For `main`, Don't use it as a default view. Meaning if user make the command without the view option or `ENV_VIEW`, the command should fail and let user knows."
So a command does the same with one view as with several, and nothing breaks when somebody makes a second one (R1214, R1200). A view that is fixed for the way into DNA is one that was named. What a capture of a program does in a store that has no view is of the coordinating agent, assumed: it is recorded in none. A command of the command line is refused there, and offers `init`, because a person can then go on at once, and what is in no view is hard to find again. So `datum add Tom` needs a view too. Before, a name alone was recorded without a view.
Alternative: go on using the only view, as D163 has it. Then a command that worked is refused once there is a second view.
What would change it: people who begin with DNA and give up at the refusal.

**D169. What a view includes is meant as it is now.** The coordinating agent, on 2026-12-27, assumed. The owner has not seen it.
The mission includes the crew. Then somebody records a datum that replaces the crew itself, or removes the crew. The definition had an answer of its own for a list, a view, a fact and a removal, and the judge of the specs found gaps between them two times in a row. So there is one principle for all of them, and for what is taken out (K69, R1209, R1211): what was replaced is one with what replaced it, and what was removed or withdrawn gives nothing.
Before, a list or a view that was corrected gave nothing any more. So one such correction would have emptied every view that included it. No command makes one, because the name of a thing is a fact of its own. A program can.
What was removed is not in the including view itself either, as it is for what was recorded in the view (K64). A question for history finds it.
Something that was recorded about a removed one is another matter. Ada records the job of Tom in the mission, and later Tom is removed. Tom stays in the mission (K64, K66, R1211), because the view decides what is in it, and not whether that still holds. An answer leaves out a removed Tom, as it does today, and a question for history finds Tom. The alternative was that a removed thing is in no view. Then a view would decide the same question a second time.
When one correction replaces two lists, they become one until it is withdrawn, and whoever takes out one of them takes out both. It is not the same as a merge: when somebody removes one of the two, the correction is removed with it (K60), as it is for a fact today, and so nothing is left of either. Of merged lists, the other one would stay.
Two special cases stay. An included removal has what it removed, while one that was only recorded in the view does not (D167). A list or a view that is only on a list gives nothing of its own (G6 in D166).
Alternatives: only the new one counts, so that whoever joins under the old name is lost; or a view keeps what it had when it included something, which would be a copy that nobody updates.
How corrections and withdrawals work together is said once, in K24, for every datum, as DNA does it today. It was said in several places, each a little differently, and the judge failed that two more times. What is said of a correction is not moved to what it replaced. So whoever takes out the crew under a datum that replaced it, has the crew back when that datum is withdrawn, and what was recorded in that datum goes with it (Q73).
A datum names what its own links lead to, and says that and what it takes over from the one that it replaces (K64). One verb had stood for both. What it brings in, and what a view says, go by what it says. By what it is seen, whom it puts on a list, and what it merges go by what it names. So a correction that names only a new member brings in the list too, and is seen without it.
A correction of what a view said leaves the rest as it was, role by role (K72). To include and to take out are one answer in this. Else a correction from "Tom is out" to "Tom is in" would say both, and Tom would stay out. That last part is of the agent that wrote the definition.
What would change it: somebody who corrects two lists into one, and is surprised who is in a view then.

**D180. A recording says in which view it was made.** Agent, on 2026-12-27, all assumed but where a new view is recorded, which the owner decided. It is step 2 of the build that the owner chose on [dna#161](https://github.com/cyberuni/dna/issues/161), and what the new views (D165) need first. No answer about what holds changes by it.
The word is `recorded_in`, and `dna:recorded_in` as a datum (D227). It is a role of its own, and not `view`, because `view` gathers the parts of a view, and reading those would then read every recording made there. The view is on the recording and not on each entry, since all that was captured together was made in one place.

- A new view is recorded in itself, whichever view is in use. The owner, on 2026-12-27 (Q181): "yes, always record a new view in itself". What was recorded before this keeps what it names.
- A capture that names no view is refused in a store that has one (D176, R1200).
- What is no view, and replaced none, is refused. What replaced a view takes a capture, because it stands in the place of that view (K69). A removed view that a program names by its identity still takes what is recorded, because ask#R1147 lets such a program go on. The command line refuses a removed view already (reach#R1185).
- [R1200](../.agents/spec/store/README.md) is the one home of where something is recorded: one list, and the first line that fits decides. The record of a copy is in no view, because a copy is of the whole store. Where an erasure is recorded is D228. The request says apart which view is only fixed, as `fixed_view`. The coordinating agent decided the order, and the agent the word.
- `by` stays beside it. It says who recorded something, and the view says where. Neither says who may do so. The owner on 2026-12-27: "don't couple `--by` with authorization."
- `datum show` of a view does not list what was recorded there, as it does not list for a person all that person recorded.

Alternatives: to refuse a capture without a view at once; to take the first view when there are several, which nobody chose; and a view for each entry.
What would change it: captures of one request that belong in several views.

**D181. The store keeps what each entry can bring into a view.** Agent, on 2026-12-27, all assumed. This is form 7 of the store.
Beside the datums, SQLite keeps for each entry the things that it brings in as long as it stands (K64), under the view of its recording (`brought`), and the way back from a thing to its views (`brought_other`). They are written with the capture, and are never changed after it. They only say where to look. Whether an entry still stands is asked at the moment of the question, so a correction, a removal, and one that is taken back change no row.
Four parts are not in the plan:

- Rows of a replacement in other views than its own. When "Ben is on the crew" replaces "Tom is on the crew" of the mission, Ben is in the mission, also when the replacement was recorded in `main`. So the replacement gets rows for the views of all that it replaces, also over others. The rows follow what it says, and not only what it names (K64). At each capture of a replacement DNA goes back along the chain to work that out, because a role can come from any part of it. With several that each replace several there are soon millions of ways back. So ways that name something in the same key roles, and of which the same roles lead somewhere, are kept as one. Role by role they bring in the same as apart, so this is exact, and what is kept grows only with what was replaced. The alternative is to do so in each question, which is slow for a text that was edited a thousand times.
- A mark on a row of `brought` that holds only for a question about history, because the entry only withdrew or removed something (D167).
- No row for a word of DNA, since each word is in every view, and none that says that a recording is in its own view, since the recording names that view. Such a row would be needed for each capture. A fact about a recording has one for the recording, and none for what it recorded.
- `view_name`, the text of each view. Each command that records names its view, mostly by name, and reading all views for that took 81 ms with 10,000 of them. `dna mcp` keeps both the name that it was started with and the identity that this had. By the identity alone it would go on recording in a view that was removed. By the name alone it would record in another view, once the text of the first is erased and a new view has the name. So it asks where the name leads before each call that uses it, which is one more request, and tells the agent when the two do not agree.

A store from before gets the tables and a column. Its recordings name no view, so only the names of its views are written, and it opens about as fast as before. What its entries bring in by their authors is D224, in the tables `brought_before` and `included_before` of the plan. That will read every datum once, whether or not this step had made a start, so nothing is lost by waiting. No DNA with form 7 alone is to be released.
Memory keeps no such tables. It has the datums at hand, and works it out when asked (D190).
Alternatives: to work it out in each question, which reads all that was recorded in a view; and to keep the finished answer for each view, which a correction or a new member would have to mend in every view that includes this one.
What would change it: a definition in which what an entry says can change after it was recorded.

**D182. The protocol numbers rise to 12.** Agent, on 2026-12-27, assumed. The commands and the client send `view` with each request that records, and a service of 11 refuses a part that it does not know. So a newer program replaces an older service, as with every number before (D107). An older program is too old for it (D234).
Alternative: to leave out the view when the service is older. Then the same command would record it or not, and nobody would be told.
What would change it: programs of several versions that have to share one service for long.

**D190. A store finds what can be in a view, and one place decides.** Agent, on 2026-12-27, all assumed. It is step 3 of the build that the owner chose on [dna#161](https://github.com/cyberuni/dna/issues/161).
A store tells by which entries a thing can be in a view, into which views a thing was brought, what was brought into a view from the newest on, and who was ever put on a list. It only finds. What holds is decided in `ask/within.rs`, for both stores. The definition in `ask/inside.rs` stays beside it, and the tests compare the two with a third account of their own.

- Memory works this out from its datums, in another way than the file does, and keeps it until the next capture. So the two can be compared.
- A list that a view includes, and what is on a view as a list, is read whole, once for each question. A member can be a saying, or be one with others, and then it brings in more than itself (K68). Which members are so is asked of the store for all of them at once. Reading 10,000 members takes about 15 ms, and a million takes 2 to 3 seconds.

Alternatives: a table of the members of each list, by the member, which was built first and taken out again, because it made each store larger and could not tell which members were replaced later; and to look at the members only when a thing is asked about, which misses what they bring in.
What would change it: included lists with far more than 10,000 members, or with many that were merged or replaced (R1270). Then the store would have to keep which members bring in more than themselves.

**D191. A view is asked from both sides, and each thing comes once.** Agent, on 2026-12-27, all assumed.
What a view leads to, through all that it includes, is gathered once for a question. What is taken out is worked out for each thing apart (K70), but only for a view with something taken out, and once for all things that the same views take out. A view with nothing taken out needs only a plain walk. A thing is looked up by the entries that can bring it in. The walk from the newest thing on takes one stream for each view and each list, and merges them.

- Of several things that were merged, the walk gives one: the newest of those that the view leads to itself. K65 says that all of them are in it, and does not say where they come in an order. So a merged thing does not come twice, also when the walk goes on later.
- A recording is in the view in which it was made (K65), and a list of what is in the view does not tell it (R1272). The agent that leads the work decided this, assumed. It would double the list, with one more for each capture, and nobody asks for it. A question about the recording itself still says that it is in the view. When something else leads the view to it, such as when somebody included it on purpose, the walk gives it. A question that gives only some kinds, such as ask#R1039, still leaves it out. The alternative is to tell each one.
- The walk is no answer yet. What ask#R1039 says of the things of a list is applied in step 5: it leaves out what is removed, and of merged things it gives the first recorded, not the newest.
- The walk can be told how many things to look at, and then says where to go on. Thousands of things that were removed at once lie side by side, and each has to be looked at. The questions of step 5 need such a limit, as search has one today (D127).

Alternatives: to gather all that is in the view first, which reads 100,000 things to show 30; and to start only from the thing, which is slow for what is rare in the view.
What would change it: a question that needs all the merged things in their own places, or somebody who wants the recordings of a view in the order of its things.

**D192. Nothing is kept between two questions.** Agent, on 2026-12-27, assumed. Gathering what a view leads to takes about 1.5 ms for a view through 100 others, and 16 ms for one through 1,000. The first is a small part of the goal of 50 ms, and nobody has the second. What was gathered would be wrong as soon as an entry touches a part of a view, a list that is included, a merge, a type, or a correction or removal of one of these, and also when a date passes at which something starts or ends. A question about an earlier moment could not use it.
Alternative: to keep it in the service, for the question as of now, until one of these happens.
What would change it: a view through about 1,000 others, or one with a list of far more than 10,000 members, that people really ask.

**D221. The view decides what is seen, and the whole store what holds.** Agent, on 2026-12-27, assumed but for what is named here. It is step 5 of the build that the owner chose on [dna#161](https://github.com/cyberuni/dna/issues/161), and puts D165 in force.
Before, a view was a list of authors, and that list answered two questions at once: does this hold, and is it shown. Now every datum counts (K18), and one rule says what a view does to an answer (R12 of the [store spec](../.agents/spec/store/README.md)): only what is seen there is given, and what is not seen still corrects, removes, merges, ends, and answers. So no statement of asking needs an exception of its own.

- A message that is answered in another view is answered. The wait is over in each view, and a list of what is left says the same as the inbox.
- `--only Hanna` filters what the question gives by who recorded it (D233). So it gives only what is seen in the view asked, which is the proposal of Q146, assumed (Q207 of the ask spec).
- `--all` asks for the whole store. A view that is named beside it says how a field is read, and where a name is looked for first.
- What an answer or a text rests on is judged by the whole store. A text goes stale by a correction in another view, and an edit that names a source that ended there is refused. The rule in two steps for sources that a view did not count is gone.
- A datum that is named by its identity counts as in the view for that one question, so what is said about it is found, and the answer says that it is not in the view (D230).
- `set move` records a replacement. A withdrawal brings nothing into a view (D167), so a task that was in the mission only by its place on a list would leave it when somebody moved it.
- A list can be in the view without its tasks, or be of another view. An answer of 0 members would say that nothing is left to do. So the answer says that there are members outside of the view, and where to ask (ask#R1286, reach#R899). The dashboard says it too (browse#R1287).
- A drop deletes for good, so it takes only what is corrected both in the whole store and by its author (forget#R418). Hanna says one value and then another, and Ada withdraws the second. Then the first holds again, and a drop leaves it.

The price is known: a program that anybody runs can correct or remove what a person sees in every view. The owner chose that for corrections and removals (Q131). It can be undone, and belongs in the notes of the release.
Alternative: to say in each statement of asking whether it means what holds or what is seen. That was the first plan, with some forty statements to change.
What would change it: people who are hurt by a correction from a view that they never look at.

**D222. Who says something gives no permission.** Owner, on 2026-12-27 (Q144 of [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8117984562)), asked whether only who created a view, or runs the store, may allow others to erase: "don't couple `--by` with authorization. In fact, with the updated model, do we still need the by field?" And on `--by` (Q148): "Most likely it still need to stay, because for most of application you do need to say who creates what."
What follows is the agent's, assumed. Nobody checks what `--by` says, so a rule on it protects nobody. Who may erase, drop, include, take out, and remove a view goes, and the runner of a store with it, who had no other part. The word `may_erase` stays in stores that have it, without effect, and nothing new is recorded with it (D268). `may_drop` stays, because it says which fields a view drops, and not who may.
What guards against a mistake stays: `--yes` before an erasure, the built-in view, which is not removed, and the view that is fixed for the way into DNA, which is not removed without naming a view (D229), a removal that can be undone, and the refusals to include what is included and to take out what is not there.
An agent erased in one call. Now that anybody may erase, its tool asks to be told so, as the command does with `--yes` (reach#R1283). A request of a program stays as it is, because a program is written by somebody who knows what it sends. The tool that drops asks for the same, because a drop deletes for good too.
What would change it: permissions that rest on something that is checked ([dna#156](https://github.com/cyberuni/dna/issues/156)).

**D223. A request that makes a view names no other view.** Owner, on 2026-12-27 (Q189 of [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8138974520)), asked whether DNA should refuse a request that creates a view and names another view to record in: "q189 yes". So a new view is always recorded in itself (D175), and R1200 needs no line for the other case.
That a request that makes several views is refused too is the agent's, assumed: a recording names one view at most, so only one of them could be recorded in itself. `view add --view mission` is no such request. It is two recordings that are kept together or not at all.
Alternative: record the new view where the request says, and explain why it is not in itself.
What would change it: a program that has to make many views in one step.

**D224. An old view has what those recorded whom it included at the moment that is asked about.** Owner, on 2026-12-28 (Q205 of [dna#161](https://github.com/cyberuni/dna/issues/161)). `main` had included Bot, and excluded it before the update. Asked "Should the update go by who is included on that day, so that the 500 notes stay hidden (O50)?", the owner: "I'm not sure if this is related to "Should the update go by who is included on that day". I think it is rather be when we ask that question or take a look at what's in main. Currently, today, Bot not in `main` (excluded), so the 500 note doesn't show up."
What an older DNA recorded names no view. So for an old entry the old rule goes on: a view has it at each moment at which it included its author (R1255). Ada and Ben use `work`, which includes Ada from the start and Ben since March. What Ben recorded in January is shown there today, and is not in the answer to a question that is recorded by February. Which author each view included, from when to when, is worked out once, with form 8 of the store. Nothing that was recorded is changed.
The rest is the agent's, assumed. After the update, an old entry stays as it was at the update. To exclude Bot takes out only Bot from then on, as the owner agreed (Q120), so it does not hide the old notes of Bot, and to include Bot does not bring them back.
The moment is the point in the recorded order, and not a date, because the older DNA read it so. Whoever asks today what held in April does not see the notes of Bot. Whoever asks what was recorded by April does.
What had no effect in a view because of who said it gets none now (R1273). Else an old removal of a view by a stranger would take the view away on the day of the update.
Only whose entries a view has goes by the old rule. What holds goes by the whole store, and what is seen by what is in the view, also for an old moment (R1288). When Ben, whom `work` never included, had corrected a fact of Ada, `work` showed the old one and now shows the new one, as the owner chose for corrections (Q131). That the owner was not asked about a correction in an old store is Q204 of the store spec.
A fact that Bot said about Tom is seen in `main` too, while Tom and the field are in the view (R1289). The owner, on 2026-12-28 (Q206), asked "Should old facts follow the same rule as new ones, so that "Tom's job is pirate" shows until somebody removes it (O53)?": "o53." Turned down: an exception for old facts (O54), which means two rules for as long as old stores exist.
Alternatives: each view that ever included the author has the entry for good, which was the draft, and by which the 500 notes come back; only the views that included the author at the time, by which what Ben recorded in January goes; or to write a view into the old recordings, which changes what was recorded.
What would change it: an old store in which much more shows up than people want.

**D225. A view is made one by the capture that records it.** Agent, on 2026-12-27, assumed.
A view is a datum with the type `view`, and anybody can give a type to a datum later. Then somebody could turn Tom, or a list, into a view, and what is included with it would change for everybody. To ask who said so would be a permission (D222). So the type counts only when it comes with the datum itself (R1275), and a capture that gives it to a datum that is there is refused. In an old store each such type counts as before.
Alternative: to let the first one who says so decide. Then the same note would be a view or not by who came first.
What would change it: an app that has to turn a list into a view.

**D226. A name is looked for in the view, and then in the whole store.** Agent, on 2026-12-27, assumed.
A name was looked for among those whom the view includes, and for a new view among those of every view. No view is a list of people now. So each text is read in the view in use first, also without regard to letter case, and only when nothing there has it in the whole store. It is one rule for things, people, fields, and views, and the refusal `not-included` goes. What is changed or removed is read in the view alone (D230). A person who types `--by ada` in the mission is the Ada of the mission, also when another view has an `ada` of its own.
A name after `--include` that leads to nothing is refused (D269).
Alternatives: only the view, by which a fact about somebody of another view needs an identity; or the whole store at once, by which a second Tom elsewhere has every command refused.
What would change it: people who write about somebody of another view without knowing it.

**D227. The name of each word of DNA begins with the prefix of its store.** Owner, on 2026-12-27 (Q198 of [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8142059096)). Of the long word `recorded in view` the owner said: "That's basically a preserved keyword issue. We need to either create some conventions or prohibits user from using certain fields." Asked whether DNA's own words should get the prefix `dna:` (O44), the owner: "o44". That option left a short fixed list plain, which was `name`, `text`, and `mentions`. On 2026-12-28 the owner took that back: "Let's not do no exceptions. Keep the data consistent."
The prefix is the name of the store that a name comes from, and `dna` is the store that comes with the program. The owner, on 2026-12-28: "We can create a store that's for the DNA core library. Then we can even make it read-only for other people. And the name of the store is DNA, which match the prefix that we have defined. i.e. the prefix is the name of the store." Asked whether a prefix is always the name of a store (Q209 of [dna#205](https://github.com/cyberuni/dna/issues/205)): "Yes, I think it should. That's how we map to remote stores."
What is built now is the prefixes `dna:` and `dna_log:` (D228), and that names which begin so are kept for DNA (R1279). Stores as things, and other prefixes, such as `github:`, are a direction only. They come with dna#205, after 0.2.0.
`dna datum add Tom from=Oslo` put the fact in DNA's own word `from`, and said nothing. In the new views each word is in every view (D165), so that fact would be seen everywhere. The rest is the agent's, assumed (K74, R1279, R1280 of the store spec). That a word has `_` in place of a space is D251.

DNA had 55 words, and has 58 with `description` (D276), `excludes` and the view of erasures. That one has the prefix `dna_log:`, because it is of one store (D228). All others have `dna:`:

- What a thing is called, what it is for, what a message says, and whom it is about: name, description, text, mentions.
- Facts and recordings: subject, field, value, because, added beside, recorded, by, recorded in, from, why.
- Time and change: starts at, ends at, follows, timeline, replaces, withdraws, confirms, removes, happened, recorded wrongly.
- Sets and identity: member, set, claimed in, alias, duplicate, of.
- Views: view, reads, by rule, includes, excludes, edits as, may drop, may erase, current, every, sum, newest from its owner.
- Other stores, forgetting, and derivation: observed, version, seen at, erased, dropped, copied, derived from, part, answers.
- Types and attention: typed, type, direction, awaits, read to, dealt with.

`current date` comes with the step that builds it, and has the prefix too.
Roles, reading rules and meanings of an edit have places of their own in a request, where nothing else can stand, so they stay plain there. Else every raw capture would be written anew, and nothing would be clearer.
A store of an older DNA can have facts of a person in `dna:from`. They stay, and new ones go to `from`. A person then sees two fields, and the command says so. DNA cannot tell which of the old ones were meant for its own word, so it moves none.
Since no word can meet a name that a person gave, a new word needs no refusal of its own any more: `is_new_word` in the code goes, with the words that it lists. The one that it calls `recorded in view` is `dna:recorded_in`. That a field was refused when the store had facts under the old name of a word (D144) goes too.
What a person meets most is `name`. `fact add Tom name=Thomas` makes a field of the person, and Tom is still called Tom. So the answer says so each time and offers `fact change` with `dna:name`, and `fact change Tom name=Thomas` is refused with the same offer (reach#R1281). After `fact remove Tom name` no removal is offered, because following it would take away what Tom is called. `datum add Tom` and the other commands that make a name type no field, and stay as they are.
Against it speaks that people type `name=` out of habit, and that the prefix is longer. The owner, on 2026-12-28: "That should be fine. It will be written mostly by agents, and we can add a parser, interpreter, syntax highlighter, auto completion, all different kinds of tools to make it easy for people to do." So there is no short form.
A title such as "DNA: The Secret of Life" is no word. So only a prefix with something other than a space after it is kept for DNA (R1279), and `dna_v2:x` is kept too. A datum can be called `text`, and is found by that name.
Programs that name `awaits` as a field, such as cynapse, have to write `dna:awaits`. A request that names `awaits`, where no field has that name, is refused and tells them (reach#R983). A command makes a field of the person, and the answer names `dna:awaits` (reach#R1281). Nothing waits for Ben until it is written so.

Alternatives: to refuse every word as a field (O45), which forbids common names, and by which each new word can still meet a field that a store has; or to leave some words plain, by which each is a name that nobody may use, and a name without a prefix is sometimes DNA's.
What would change it: agents and people who keep writing `name=`, though each answer tells them.

**D228. The records of erasures are in a view of their own.** Owner, on 2026-12-27 (Q197 of [dna#161](https://github.com/cyberuni/dna/issues/161)), asked whether the record of an erasure should belong to no view, even when the request names one: "Let's create a built-in view to save all these datums. maybe `dna:erase_records`?" The agent proposed the word `erasures` (O46), because an erasure is what DNA calls it already, and `erase records` reads as a command. The owner: "ok" (Q199).
The name is `dna_log:erasures`. The owner, on 2026-12-28 ([dna#205](https://github.com/cyberuni/dna/issues/205)): "We may need to give it a different prefix so that the DNA store remain read-only and come with the library when we update, while the erasure remains the record for the users to keep track of for that specific installed instance." The agent proposed `system:` and `local:`. The owner: "how about `dna_ledgers:erasures` or `dna_logs:erasures`?" The agent made it singular, because a prefix names one store (D227), and asked whether to use `dna_log:erasures` (O59), with every store name that begins with `dna_` kept for DNA. The owner: "ok" (Q210).
Rejected name: `erased`, which sounds as if the erased things were still there.
The rest is the agent's, assumed (R1277, R1278 of the store spec):

- The view is a word of the starting vocabulary, though its records belong to one store. So it is in every store at once, nobody made it, and the rules on who makes a view and where that is recorded need no exception. An ordinary view would need a recording with an author, and an old store could have its name already.
- It holds the record, who asked, when, and why. That needs no change of the definition: a record names what was erased in a role that is no key, so what was erased is not brought in. Its identity is told, and it has no content any more.
- Records of an older DNA are in it too, by the same tables as D224, and in no other view.
- No rule counts it among the views. `view list` shows it beside them (D261). Else a store without a view would have one, and `no-view` would offer it. The answer of an erasure names it.
- A view can include it. A word cannot be taken out (D167), so taking it out again withdraws what includes it.

Alternative: no view, as before. Then only somebody who knows the identity finds that something was erased.
What would change it: a second kind of record that people want to see in one place, such as copies.

**D229. A view is removed in itself.** Agent, on 2026-12-27, assumed. Proposed by the coordinating agent, after it read the first draft of the switch.
A removal had to be recorded from another view, and `view remove` took the one that was set up first when none was named. That is a view by default, which the owner ruled out (D176). A removal holds for the whole store now (D221), so there is no reason left to do it from another view. To remove a view, and to bring it back, is a change of that view, as what it includes is. So both are recorded in it (R1200), and neither needs a view in use. Ada types `view remove crew`, and the command that the answer offers brings the crew back as it is printed.
Recording in a removed view is still refused on the command line when somebody names that view (reach#R1185). What brings a view back names none.
The view in `DNA_VIEW` is not removed, as a guard against a mistake. Whoever means it names a view with `--view`, which stands in place of `DNA_VIEW` as everywhere.
The mission includes the crew. When the crew is removed, the history of the mission shows the crew (R1212), and with it the removal, because that is about the crew. So the list of what was removed (ask#R1150) has it in the mission, wherever it was recorded.
Alternatives: refuse `view remove` when no view is named, which asks for a view that changes nothing about what is removed.
What would change it: a removal that counts only in some views.

**D230. What a command changes or removes is named in the view in use.** Agent, on 2026-12-27, assumed. Decided by the coordinating agent, after an independent review of the switch.
`datum erase Tom --yes --view mission`, typed twice, erased the Tom of the mission, and then the Tom of `main`, because a name fell back to the whole store (D226). Nobody had named that second Tom. So a command that changes, moves, removes, or erases something reads a name of it in the view in use only (reach#R1282). When only another view has it, the refusal says where, and offers the command there. An erasure is offered without `--yes`, so that nobody erases by following an offer.
The same harm came within one view. Two people are called Ada, and one of them has the alias `Ada`. The first command erased that one, with the alias, and the second erased the other Ada. It was so too with `Tom` and `tom`, and with a thing and a view of one name. So these two commands take a text only when it leads to one datum in every way that a text is read (reach#R1285). They read the name of a view exactly as it is typed, as `view remove` does.
For them, two of one name are thus always told apart by identity, also when one has an alias. D145 offers an alias to tell them apart, and that holds for every other command. Here an alias `Ada` goes with the datum, and the text then leads to the one who is left. An alias that is nobody's name, such as `ada-l`, still works.
Merged datums count apart for an erasure, because it takes only the one that is named (D151), and the name then leads to the next. A removal names them all at once, and can be undone, so there they are one.
Reading, and adding, still fall back to the whole store, because a mistake there takes nothing away. The answer says what came into the view by it. Who says something is read so too, and so is a field.
`fact change Tom job=king --view mission` found Tom of `main`, saw no job there, and offered `fact add`, which would have made a second job. A name does not lead there any more. For an identity, the view must not hide what is said about the datum. So what is named by its identity counts as in the view for that one request (R12).
T is on `todo` by a membership that was recorded in `main`, and the mission has `todo` and not T. `set add todo T --view mission` is refused, because the whole store says what holds (D221), and a second membership would put T on the list twice. It offers to include T in the mission (reach#R903).
Alternatives: only the view for every text, by which a fact about somebody of another view needs an identity; or to ask before each command that falls back, which a program cannot answer.
What would change it: people who change things of another view all the time, and are tired of naming it.

**D231. How a program records a suggestion is up to the application.** Owner, on 2026-12-28 (Q200 of [dna#161](https://github.com/cyberuni/dna/issues/161)). A program thinks that two datums are the same person. Asked whether it should record a fact such as "may be the same as" (O55), or merge them, with the merge counting only in views that include the program (O56), the owner: "It is up to the application. But on your specific example, I agree that the connection should be weak and not a strong equality."
So DNA sets no rule on it, and refuses no merge for who recorded it (K26, R1203). O56 falls away, because a merge holds in the whole store (D221). Before, K26 said that the connections of such a program count only in a question that counts it.
What would change it: programs that merge on a guess, and people who have to take that back often.

**D232. An offer never picks a view.** Agent, on 2026-12-28, assumed. Decided by the coordinating agent, after round 2 of the judge on the switch.
A command that needs a view and names none is refused, and offers the same command with `--view`. With 2 or 3 views the offer named the one that was set up first. So who followed it after `fact remove Tom job` removed the job in a view that nobody chose, and who followed the offer for `DNA_VIEW` did the same with each later command. Only `datum remove` and `datum erase` were kept from it (D230).
Now one rule holds for each command (reach#R1183). In a store with one view the offer names it, because there is nothing to choose. With several the refusal lists views, and the offers have a placeholder. An erasure is offered without `--yes`. It is so too for `init` in a store with several views (reach#R1177), and where something is found only in other views (reach#R1282, reach#R899).
Alternatives: the command with each of the views, which makes long lists of offers; or a rule only for the commands that take something away, which leaves `DNA_VIEW`.
What would change it: agents that fail to fill in the placeholder, though the views stand beside it.

**D233. `--only` filters by who recorded it.** Owner, on 2026-12-28 (Q213 of [dna#161](https://github.com/cyberuni/dna/issues/161)). Asked whether to put in the spec that `--only` just filters and `--history` shows what no longer holds, the owner: "Yes, let's go with that. And if needed, file an issue to track any feedback." Before that, of an earlier form: "Note that q212 should still follow the general rule. So if this behavior requires special handling, let's pause and rethink about it."
So the question is answered as without `--only`, and then only what these people recorded is left (ask#R239). No other statement of what holds needs a word on it. What a filter means for a total and for a thing that others recorded is the agent's, assumed:

- Ada made Tom, and Hanna called Tom a nurse. A search for `nurse --only Hanna` gives Tom, because Hanna recorded what found Tom. A filter by who made Tom would lose what Hanna said.
- A total adds up only what Hanna recorded, because nobody recorded the total itself.
- Hanna says nurse, and Ada corrects it to doctor. `fact show Tom job --only Hanna` gives nothing, says so, and offers `--history`, which shows nurse and what became of it (reach#R1291).
- `--all --only Hanna` filters the whole store. It was refused, because the names were read in a view, and that is so no more.

That Hanna put a task on a list, and Ada took it off, is found with `set show --history` (D266).
A question that follows several connections, the request `steps`, refuses names (ask#R1292, O62). That is a limit, and not an exception to what `--only` means, to be lifted when a real program needs it ([dna#207](https://github.com/cyberuni/dna/issues/207)). The owner, on 2026-12-28 (Q215 of [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8145349260)), asked whether to refuse it: "Yes, and we haven't really designed query anyway." Not taken: two more sentences in the rule (O63), on which of several shortest ways counts and whether a way is shown whole.
Alternatives to the filter, both written first. In one, a question for only Hanna was a store of its own, in which only Hanna counts (Q140). In the other, it picked what Hanna said and did not take back, and marked what became of it in the whole store (O60). Each made a rule of its own on what holds, so merges, totals, removals, and searches each needed a case for it, and three rounds of the judge found gaps between them.
What would change it: people who take the silence of `--only Hanna` to mean that Hanna never said it.

**D234. A program from before the prefix is too old for DNA.** Agent, on 2026-12-28, assumed.
A program of DNA 0.1.0 writes `name` for what a thing is called. In the DNA of today that is a field of a person (D227), so the name would be lost, and nobody would be told. So such a program is refused as a whole, with the advice to update it (store#R1256, reach#R556). Only 0.1.0 was released, and it is refused already, because it knows an alias by an old name (D145). The numbers of the protocol rise.
A program that takes the new client and still writes `name` in a request is refused too, while no person has a field of that name (reach#R983). Once somebody has one, the fact goes there, and the answer has a note (reach#R1281). DNA cannot tell that it was meant for the word.
Alternatives: to read `name` of an older program as `dna:name`, by which one request means two things; or to refuse `name` from every program, by which none could reach the field of a person.
What would change it: programs of 0.1.0 that cannot be updated.

**D235. How the build of the switch settles what its specs leave open.** Agent, on 2026-12-28, all assumed. It is step 5 of the build that the owner chose on [dna#161](https://github.com/cyberuni/dna/issues/161). Each of these can change without a change of a rule.

- A store of form 7 keeps its old entries by author in the table of the raise, with what each view included before and what had no effect. The raise works them out once, in one transaction (D224). So no question has to know that a store was old.
- The record of an erasure names what was erased in a role that is no key. So it is seen in the view of erasures alone, also when an older DNA made it (store#R1278).
- A question that names a removed datum is one for its history. It then shows what the view would show had nobody removed it.
- Every reader within one question shares what is seen at the point of that question. A condition of a question at an earlier moment regards only what was recorded by then.
- "Took back" in capture#R418 means a withdrawal that still stands, by the same author.
- An edit that names as its source a datum whose place is the fact that it changes is refused as `source-ended`. A new value cannot rest on what it takes the place of.
- With `--history` on one fact, `--only` filters what gave way to that fact, and never the fact itself, because the person named it.
- A new view that includes nothing is among its own newest things, because it is recorded in itself. One that is made with somebody in it is not, because what is recorded with it connects it as a view, and that makes it a part (ask#R1039).
- A removed view goes on standing in the list of what another view includes. That list is what was recorded, and the removal can be taken back.
- In a request for a new view, a name to include that nobody has, and that differs only by case from the new author's, is the author, when the request does not regard case. No other name to include may be new (D269).

Alternatives: for the old entries, to work them out in each question, which made each question of an old store slower.
What would change it: a spec that says otherwise for one of them.

**D236. What the answers call the edge of a view.** Agent, on 2026-12-28, assumed.
`members_outside` says that a set has members that the view does not have (ask#R1286). `not_in_view` names what a question named and the view does not have (store#R12). `now_in_view` names what a command brought into the view (reach#R880). A request that would change the view of erasures is refused as `built-in-view`, a change of what the view does not have as `not-in-view`, and a capture that would make a view of a datum that is there as `typed-as-view`.
A request `new-view` takes `part_of`, the view that the new one becomes a part of, and `name_new`, by which a new author gets a name. The command `view add` did both in requests of its own before, so a failure between them left half of it. The request `views` has no `including` any more, and `named` has `or_content` in place of `among`, because no view decides who somebody is.
What would change it: a program that finds one of these names wrong before the next release.

**D237. Where a word of DNA has its prefix in a request.** Agent, on 2026-12-28, assumed. It follows D227.
A datum or a field is named by its whole name, such as `dna:name`. A role, a rule for reading, and the meaning of an edit are parts of the language of a request, and are plain (store#K74). So `connects` has `subject`, and never `dna:subject`. A role with the prefix is refused, and the refusal says the plain word.
The raise gives the words in the file their new names, also where a word is found by its text. So a store that was raised and a new one have the same words.
TOON puts quotes around a name with a colon. So a column is `"dna:name"` in the output of the command line. A column without the prefix would read as a field of a person.
What would change it: agents that keep writing the prefix on roles, or leave it out of fields.

**D238. A name that only DNA may have is refused as `not-a-name`.** Agent, on 2026-12-28, assumed.
It is one cause for a thing, a field, a person, and a view (store#R1279), and `not-an-alias` stays the one for an alias. An edit that would put such a text in `dna:name` is refused too, because that is what gives a thing its name. A raw capture is not checked, but for the name of a field (D252). The dashboard records a new person by a raw capture, so it looks at the name itself.
A request takes no text for a field, only an identity or a word of DNA. So only a command can meet a plain `name` that is a field of a person, and only a command says what reach#R1281 asks.
What would change it: requests that take a text for a field.

**D239. The tools that erase and drop take `yes`, and only tell without it.** Agent, on 2026-12-28, assumed.
reach#R1283 has an agent read what would go before it erases or drops. The request has `only_tell` for that, which an agent can leave out. So `dna_erase` and `dna_drop` have the part `yes` in its place. Until it is true they only tell, and a `note` in the answer says how to go on. Programs that send the request keep `only_tell`.
Alternatives: `only_tell` stays and a second part beside it, which gives two ways to say one thing; a refusal without `yes`, which tells nothing of what would go.
What would change it: agents that always send `yes` at once.

**D245. With `--only`, an answer says that a fact no longer holds, and not what it said.** Agent, on 2026-12-28, assumed.
reach#R1291 asks that the answer says so. It says `1 fact of what Hanna recorded no longer holds, so it is not shown`, and offers the same command with `--history`. The old value itself is not in the answer, because an agent could take it for what holds.
Alternatives: the old value beside the note.
What would change it: people who always ask for the history next.

**D246. A search asks the store once for the texts that hold its words.** Agent, on 2026-12-28.
SQLite gathers all texts that hold the beginning of a word each time it is asked, about 11 ms for 100,000. A search that asked for a few and then for more paid that twice. It now asks at once for all that it may look at (R937). This shows most for a word whose texts are all in another view, where each has to be looked at.
Alternatives: an index of words for each view, which every change of a view would have to write again.
What would change it: a store in which searches that find nothing in the view are common and slow.

**D247. A word that no longer word begins with is asked for as a whole.** Agent, on 2026-12-28.
SQLite gives the texts of a whole word one by one, and gathers all texts of a beginning before it gives the first. Many words are the beginning of no other. So the index is first asked whether it has a longer word, and only then for all that begins so. A beginning of up to three characters is kept apart in the index, and gains nothing.
Alternatives: the datums are read many at once, which was built and measured, and saved about a twentieth, because most of the time goes to other work; an index that keeps longer beginnings apart, which makes the file larger and has to be made anew in each store.
What would change it: a version of SQLite that gives the texts of a beginning one by one.

**D248. A drop takes only what is seen in the view in use.** Agent, on 2026-12-28, assumed.
The independent review of the switch found that a view with neither the thing nor the field could drop a replaced fact of another view, for good (F21). The other view allowed no drop, and nothing told of it there. The owner said of questions, on 2026-12-28: "Query within a view can only reach what the view can reach". The agent carries that over to a drop. The owner did not say it of a drop.
"Seen" is what store#K66 says, at the drop. A fact that both views see goes, whichever of them asks. What holds is still decided by the whole store (D221).
Alternatives: only facts that were recorded in the view, which keeps what an included view has; or every view that sees the fact has to allow it, so a new view could block the drop of another.
What would change it: a use that has to drop in the whole store, which would then ask for that by name.

**D249. What the review of the switch changed in the build.** Agent, on 2026-12-28, assumed.

- `datum erase --field text` is refused when the thing has nothing in the person's field `text`, and says that nothing was erased (reach#R1281). "Erased: nothing", with success, left a secret in `dna:text` that the person took for gone. A fact there that is also about something else stays and is named, and nothing is refused for it (forget#R431). When no field has the alias, the refusal says only that, because a program can have made one without. Of several things, one that has nothing there is enough to refuse all. When something is there, it goes, and the answer says that what is in `dna:text` stays.
- Whom `--only` names is checked to be held, and is otherwise a plain filter (ask#R239). Naming a removed person asks for no history.
- A form 7 was never released. Only a build from `main` between two releases wrote one. There an erasure that named a view stays in that view after the raise, and is not in the view of erasures. That is left so.

**D250. The name of a new field has only the letters A to Z, digits, `_` and `-`.** Owner, on 2026-12-28 (Q219 of [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8159774476)).
Of spaces the owner said: "About space, I'm thinking of blocking it. Maybe let's block it for these initial versions and see how it goes. It's better, it's easier to relax later on than keep it open from the beginning." And of other scripts, which the owner had found to make sense: "But again, if we want, because this is 0.2, 0.3 work, we can even block the Unicode, just keep it alphanumeric with underscore and dash. That should be a good start."
There is no maximum length. A field that is there keeps its name (store#R1293). A name is new when the store holds no alias that gave it to that field, so whatever brings an old name back, or gives it again, is let through (agent). A list of the ways by which one comes back was tried first, and was never whole.
The agent's, assumed: a name begins with a letter, so it is never read as a number, and a sign at its beginning stays free. The rule is about what follows `field:` in an alias, because that is where the name of a field is. So one rule also covers `alias add due "field:due date"`, by which a field would get a name that no new field can have, and `field:dna:sort`, by which `dna:sort` would become a field of a person ([the check for the core library](https://github.com/cyberuni/dna/issues/205#issuecomment-8159568719)). An alias without `field:` stays free, also for a field, so `alias add due "due date"` is one way to go on typing a space.
A refusal offers a name only when nothing but spaces is wrong. For `due<` or `github:state` DNA would have to guess.
Alternatives: letters of every language by the standard UAX #31, with two ways to write one letter as one name (NFC), which is what to go by when other scripts are allowed; or to refuse only `<` and `>`, which the types of fields need, and to leave spaces.
What would change it: people who name their fields in another script. Allowing more later changes no command that works.

**D251. A word of DNA has `_` where it had a space.** Owner, on 2026-12-28 (Q219 of [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8159744627)): "So for the internal field names, we need to do a rename. So use underscore for the value type."
So it is `dna:read_to`, and the word that D240 plans is `dna:value_type`. The agent carries it over to roles, reading rules and the meanings of an edit, such as `starts_at`, `newest_from_its_owner` and `recorded_wrongly`, so that a word has one spelling with and without its prefix (store#K74).
A store gets the new names in the same raise that gives the prefix (D237), because no released DNA wrote that form. A store that a build between releases raised has the names with spaces, and is not looked after.
Earlier entries here have the new names.
Alternatives: only the words that serve as fields, by which `starts at` and `read_to` would stand beside each other in one request; or to take both spellings, by which one word has two names for good.
What would change it: nothing after the release, since programs then write these names.

**D252. The name of a field is checked in a raw capture too.** Agent, on 2026-12-28, assumed.
A raw capture is not checked for other names that only DNA may have (D238). A field is different for two reasons. An agent that uses the tools has no other way to make a field, and the guidance tells it to give each one an alias such as `field:age`. So without the check most fields of agents would be free of the rule, and it is easier to allow more later than less. And DNA itself reads the text after `field:` as a name, while any other alias is a text of the person.
What is checked is the alias, and nothing else. A field without such an alias has no name to check, and what it says as its content is only shown.
Alternatives: to leave it unchecked, as D238 did, since a store of 0.1.0 can have such names anyway and a later DNA has to live with them; or to tell of it in a note, which a program passes over.
What would change it: a program that has to bring fields with other names from an old store by captures. A copy of a store is not affected.

**D253. A program that still writes `read to` is refused.** Agent, on 2026-12-28, assumed. It follows D234.
The only DNA that was released is 0.1.0, and the service refuses its programs as a whole as too old, with the advice to update them. Such a program does not come as far as its words. When somebody takes the new client and leaves `read to` or `starts at` in a request, that is refused too, and the refusal tells the name of today (reach#R983).
On the command line the same text stands for a field from before that is called `read to`. Where there is none it is refused, and `dna:read_to` is offered, and not `read_to`: who typed `"dealt with"=true` meant the word, and with a field of their own the message would go on waiting.
`voice`, `instance` and `recorded in view` are other names than the words have today, and the first two are likely fields, such as the voice of a person in a story. So a command speaks of the word only when the thing, or what a search looks for, has a fact there, as for `type`. Else it treats the text as any other: `voice` is no field yet, and `recorded in view` is offered as `recorded_in_view` (reach#R1281). A request still tells the name of today (reach#R983). Decided by the coordinating agent, assumed.
Where the thing already holds a value in the field `name`, `voice`, or `type` of the person, that field is one like any other. A command then says nothing of DNA's word and offers nothing with it. Who has such a field on a thing knows it, and to follow an offer with the word would give the thing another name. The first value still gets the note (reach#R1281). An erase still tells that what is in the field of DNA's word stays, so that nobody thinks that a secret is gone (reach#R1175). Offers of its own for such a field were tried first, and each left a case open. Decided by the coordinating agent, assumed.
Since the numbers of the protocol have risen for D234 and nothing was released since, they do not rise again. A client that was built from the branch between the two gets the refusal of a word that DNA does not know.
Alternative: to read the old name as the new one, which nobody needs, because no released program gets that far, and which would keep two names for one word.
What would change it: a release of DNA before this is in.

**D254. What the types of fields need is refused before they come.** Agent, on 2026-12-28, assumed. The owner asked for it to be done before 0.2.0 ([dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8145884102)).
What 0.2.0 takes, a later DNA has to keep. So it takes no new fact in `dna:type`, which nothing checks today (store#R1294), and no `<` or `>` in a search where D242 has a comparison (reach#R1075). The third, a field whose name holds `<` or `>`, is a part of D250.
`dna:type` is refused in a raw capture and for an edit as well, or stores would still fill with such facts. Who types `type=` gets a field of their own, and is not told of a word that takes nothing. Who types `dna:type=` is offered the same with `type`. A fact there from 0.1.0, which took `type` for its own word, is still shown, and can be removed.
A search for `prio<=3` is refused also in a store of 0.1.0 that has a field `prio<`, although such a field works everywhere else. Else the same command would mean something else there after an update. The identity of the field still finds it.
A value with exactly two dots in a row, such as `due=..2026`, is refused in a search too, because D242 makes it a range. Today it is a text, so the same command would find something else later. The coordinating agent decided it, assumed, and carries over what the owner said of the names of fields: "it's easier to relax later on than keep it open from the beginning". Three dots stay a text, as in "Wait...". A JSON string is always a text, now and later, so `path='"../src"'` finds what `path=../src` is refused for. The value of `dna:alias` is always a text too, and is not refused. To record such a value is as free as before.
Nothing else is taken that a type will need: no option `--type` or `--sort`, no other meaning of a group `field`, no order of the values in a field without a type, and no kind of content for dates.
Alternative: to allow them and to tell in the notes of the release that they will change, which nobody reads at the time.
What would change it: the types of fields, which take their place.

**D255. What DNA offers after a refusal passes one place.** Agent, on 2026-12-28, assumed.
reach#R890, R1031 and R1281 say what an offered command does with a field, wherever DNA offers one. Refusals are made in many places, and each would have to know all three. So a refusal says what was typed, and one function reads the offer, asks what each field holds, and splits the command where its fields need different ones.
It asks the store also for a command of 0.1.0 that nothing was sent for, as `fact edit`, but only when the store is there. Where it cannot ask, it looks only at the names.
A refused `fact change` is so offered whole: with `fact add` for the fields that hold nothing, and with `fact change` for the others. Before, the others were left to whoever typed it.
Alternative: each refusal makes its own offers, which is how `fact change m1 name=Tom` was once offered a field of a person in one place and the word of DNA in another.
What would change it: an offer that has to name a field as it was typed, although the rule says another.

**D260. The spec of reach is divided by what a command is about.** Agent, on 2026-12-28, assumed. It was announced on [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8140936822): "The spec of `reach` is divided by groups of commands, so that a judge reads less at once."
The parts are `commands`, for what holds for every command, and `datums`, `facts`, `lists`, and `views`. The service, the endpoint for agents, and the client stay in reach. Every ID is kept, because the code and this log name statements by them, so an older `reach#R880` here is R880 of the part that has it.
It is no division by entry point, which N2 of the store spec rules out. All of it is one way in, and what is divided is what a person does there.
Alternatives: new IDs in each part, as the tool for specs gives them, by which each comment in the code would have to change; or a part for each command, by which a rule such as how a name is read has no home.
What would change it: `set` and `change` becoming `list` and `log`, after which the parts may be cut anew.

**D261. Each answer names the views that include a thing, and `view list` is a tree.** Owner, on 2026-12-27 (Q187 of [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8137622022)): "yes, show "included_by" on everything, same word for views." Asked whether the word should be `included_in` (Q188), the owner: "ok". Asked about `mission` being brought into `scratch`, the owner had said "as the parent view, right? I think that is reasonable" ([dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8137426019)). From this the agent took that a view tells of which views it is a part.
The rest is the agent's, assumed (views#R1310, views#R1311). Only the views that include it themselves are named, by what they say now. So it does not matter whether the view was made as a part or included later, and what was in a view that is removed is at the top. The owner expects that of `scratch` when `mission` is removed ([dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8138974520)).
It is told also when the view in use does not have the other view. Else nobody who works in `scratch` could see that it is a part of `mission`.
Text is for a person and has the tree. TOON is for an agent and has a row for each view with `included_in`, because spaces at the beginning of a name are easy to lose. A view that two views include stands under both, and is gone into once, as `set show --depth` does it.
What each view includes is no longer in the list, because one view can include thousands. `view show` tells it, with the kind of each, because a list and a view bring in more than themselves. The kinds are the words of the store spec: view, list, saying, thing. A list on which nobody is yet looks like any other thing, and nothing tells them apart today.
The view of erasures is shown last, as built in, and no rule counts it. `dna` alone shows the same list and the view in use, so who looks only into `general` sees that there are others.
Alternatives: the whole way up to the top for each thing, which a program can follow itself; the type that somebody gave as the kind, such as `person`, which does not say what comes along.
What would change it: stores with so many views that the tree says nothing.

**D262. An answer says that the view takes a thing out.** Agent, on 2026-12-27, written down on [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8137622022), assumed.
Ben is taken out of the mission, and then somebody records a job of Ben there. Ben stays out (store#R1198), and nobody was told. Now the answer says so and offers what includes Ben again, and `datum show` names who took Ben out and when (views#R1312). It is one rule for each command that records something, and not a note for `fact add`.
It is said only when the view in use says it itself. When Ben is out because an included view took Ben out, the answer says that Ben is not in the view, as before.
Alternative: a new fact brings the thing back, by which nobody could keep out what others write about.
What would change it: people who take the note for a refusal.

**D263. One rule for a `DNA_VIEW` that the store does not hold.** Agent, on 2026-12-28, proposed on [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8139831391), assumed.
`datum` alone refused it, and `fact` alone passed over it. Now a command that would use the view refuses, and each other one works and says it in a note (commands#R883). Otherwise a person finds the mistake only at the next command. `store copy` is one of those that work, because a copy is of the whole store.
What never asks the store for a view, such as `update`, says nothing, because it would have to start a service for the note. `do` says nothing, because it sends what was written. A command with `--all` is refused too, because it takes the rules for reading fields from the view in use.
It answers Q201: `dna datum` in a new store with `DNA_VIEW=work` is refused, and offers `init`. The view that was named is not there, whatever else is.
Alternative: every command refuses, by which `view list` could not help to find the right name.
What would change it: scripts that read the note as a failure.

**D264. What is not there is told in one way.** Owner and agent, on 2026-12-27 ([dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8140936822)): "`dna <anythin> <command> not-exist` should fail with doesn't exist error."
The words are the agent's, assumed: `"nope" does not exist`, and `"Tom" does not exist in mission` when the thing is only elsewhere (commands#R881). There were at least four ways to say it. The causes for programs stay as they are, because a missing view and a missing alias are still two outcomes.
A text that leads to something of another kind is told as that, because `"Tom" does not exist` would be wrong while Tom is there.
A search still takes a field that nobody made and finds nothing, because looking for something is no mistake. `set show --without` takes none.
What would change it: a program that has to tell them apart by the words.

**D265. The view of a new store is called `general`.** Owner, on 2026-12-27 (Q185 of [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8137285713)): "let's go with `general`".
A store that is there keeps the name of its first view, and that view is built in as before, by its identity and not by its name (capture#R1141). So a store can have a view `general` that is not the built-in one, and that one can be removed.
What would change it: nothing that is known.

**D266. `set show` leaves out by a value, and shows what was taken off.** Agent, on 2026-12-28, assumed. The first was proposed on [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8140936822), and the second is [dna#207](https://github.com/cyberuni/dna/issues/207).
`--without state=done` was refused, though it is what somebody would type. So `--without` takes a field, or a field and a value, as `fact add` writes them, and `--without-field` goes. The condition as JSON is for programs. One can now name a content too (ask#R294), or a command would have to filter by itself, and a part of a long list would have holes. It fits as in a search, so there is one rule for when two values are equal. It is taken only together with a field, because nobody needs it without one yet.
With `--history` the list has a second table with who put a thing there and who took it off, in the form that `view show --history` has. What was removed or erased has a row as well, because the list had it. What the view does not show is only counted, as its members are, so that nobody reads that nothing was there. No question is new for that, because `connecting` gives these memberships already. A history of a past moment, and one of an outline, are left out.
A history that shows a removed view or list offers the command that shows what was in it (commands#R1314), as was agreed with D174, and beside it the one that brings it back. A command that changes something offers them only for what it changed, or each change of a view would repeat them for all that the view includes and that is gone.
Q203 is answered by this and by commands#R574: the point of `change list` goes after `--after`.
Not done: `datum show --history` does not add former lists to `member_of`.
Alternatives: former members between the others with a mark, by which a program that counts rows counts wrong.
What would change it: people who ask for the list as it was on a day, together with its history.

**D267. `thread` goes.** The owner approved on 2026-12-25 that it leaves the commands ([dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8061800896)). That it goes before the other new names is the agent's, assumed. `inbox` went later, with D291.
`thread read` did what `list show` does. `thread post` is `datum add` and `list change --add`, and `thread list` is a request. What was recorded, the requests, the tools for agents, and the GUI stay. So Q202, on what `thread post` takes, falls away.
Against it speaks that no command says any more that a message answers another. That takes a request, until something replaces it.
What would change it: the playbooks, if they get worse without it.

**D268. Nothing new is recorded with `may_erase`, and an inclusion can have an end.** Agent, on 2026-12-28, assumed.
Anybody may erase since D222, so a view that says `may_erase` promises a guard that is not there. It is refused in a new capture, and goes from the table of `spec.md`. DNA still knows the word, because an older store can hold it (store#R1294).
An inclusion with `ends_at` was reported to have no effect. Since the switch it has one, by the rule for all that a view says (store#K61, store#K72). It was tried on 2026-12-28: one with an end in 2020 includes nothing, and one with an end in 2999 does. So it is not refused, and `view show` tells the end as `until`. Once it is over, its history tells only until when, because nobody ended it. No command sets one.
Alternative: to refuse the end, which would be an exception to how everything else ends.
What would change it: nothing that is known.

**D269. `--include` with a name that nobody has is refused.** Owner, on 2026-12-28 (Q230 of [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8163894322)). Asked "Should DNA refuse `dna view change mission --include Tomm` when there's no Tomm (O70, my recommendation), or keep making a new one (O71)?", the owner: "q230 agree".
It takes the place of the answer of 2026-12-25 ([dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8063767321)), by which it made a new datum. A typing mistake would leave a second person that is easy to miss, while the one who was meant is still not in the view.
Somebody new is put in with `datum add Tomm --view mission`, which the refusal offers.
The rest is the agent's, assumed. It is one rule for each place where a view is told what to include or to take out: `view add --include`, `view change`, and the requests behind them, so also the tools for agents (views#R1316, store#R25). When one of several names is missing, nothing is recorded, and each missing one is named, so nobody has to find them one by one. `view add` offers itself without the missing names. It does not offer `datum add`, because the view is not there yet, and a step has to work as it stands (D270). The name of a removed view gets only what brings that view back, because a new datum of that name is hardly what was meant. The search is in the whole store, because who is meant can be in any view or in none. `--by` of `view add` still makes its person, because somebody has to be the first.
A view that was removed is not included either, by its identity as by its name, and a view does not include itself, because neither says anything (store#R32). What the view includes already can always be taken out, also when it was removed. Another thing that was removed can still be included by its identity, as before.
Alternative: to go on making a new datum and to say that it is new, which was O71.
What would change it: people who mostly include somebody new.

**D270. What is offered can be run as it stands.** Agent, on 2026-12-28, assumed.
The judge found two offers that would be refused. `view show` offered `set show` of a removed list without a view, and `fact` alone offered commands that a wrong `DNA_VIEW` refuses. Both are one rule, and commands#R583 says it for all offers: a step carries what it needs from the command that offers it, and works with the settings that are there, once a wrong `DNA_VIEW` is unset.
With a wrong `DNA_VIEW`, what unsets it comes first, because that mends the cause. The other steps are those that are offered without that setting, and are run after it. So none names a view only because of the wrong setting: `view add` with `--view` would make the new view a part of that one.
Alternative: a rule for each command that offers something, by which each new offer can be wrong again.
What would change it: an offer that nobody can make so that it works.

**D271. A refusal tries each command before it offers it.** Agent, on 2026-12-28, assumed.
The review of step 6 found offers that were refused when they were run: `view change m --include dup --include Nob` offered each `dup`, and `Nob` was still not there. Each such offer had a check of its own, or none, and each new offer could be wrong again. D270 has the rule. This is how it is kept.
The command line now runs each offered command of a refusal in itself, up to the first request that would change the store. That request is not sent, and nothing is printed. A command that would be refused is left out. When no mended form of the typed command is left, the reason that the trial gave is told too (commands#R1318), so nobody mends one fault only to be refused for the next. All trials of one refusal take a second at most, and end when the service does not answer. Then the rest is offered as it is, because an offer that may be refused is better than a refusal that comes late. It took about 20 milliseconds for a refusal with several offers.
The requests `new-view` and `change-view` find some refusals only when they record, so both take `only_tell`, as `erase`, `remove`, and `drop` do (views#R1317). `capture` and `edit` do not, so a refusal that only they find is not seen. Neither is a command tried that has a placeholder for something that has to be there, one for a store that is not there, or one of a group that does more than ask and record. What a command that was done offers is not tried, because that would make every command slower.
Alternative: a check for each offer where it is made, which was the way until now.
What would change it: a store in which the look takes long enough to be felt.

**D275. The fields of a view can be listed, and a field can be made before it is used.** The owner asked for it on 2026-12-27 ([dna#168](https://github.com/cyberuni/dna/issues/168)): "the user can ask within the view what kind of fields there are, and it should get the list of datums that are used as fields inside that view." To the group `dna field` with `list`, `show`, `add`, and `change` (Q129) the owner said "yes".
The rest is the agent's, on 2026-12-28, assumed. A field is told by its alias or by its use, as before (store#K85), and has no type of its own. So one that nobody used yet is a field by its alias, and a store of 0.1.0 needs no change.
The list is in the order of the names, because who looks for a field looks for a name, and because an order by use would count every field first. A count stops once more than 100 facts of the field hold. It is there to choose a field by, and 100 or 1,000 makes no difference to that, while most of the time went into the counting.
A field is listed by the name that a command finds, and not by one that is only shown. Whoever looked first and typed the name from the list made a second field otherwise.
DNA's own fields are shown apart, and only those that are used there. Who asks which fields there are should learn that `dna:name` is there before making `title`. Between the others they would take places of the 30 that are shown, and all 58 words would hide the few that a person made.
A field is found from every view, so the list says how many are not in this one.
Room for the types of [dna#193](https://github.com/cyberuni/dna/issues/193) (D240): no option, column, or word called `type` or `value_type` is used here.
Alternatives: a datum that says that something is a field, which would be a second way to tell the same; a column `built_in` in one table.
What would change it: views with hundreds of fields, where words to look for would help more than a list.

**D276. What a field is for is a fact in a word of its own, `dna:description`.** The owner on a field: "you have some description to describe what it is" ([dna#161](https://github.com/cyberuni/dna/issues/161), Q114). That it is a word of DNA is the agent's, on 2026-12-28, assumed.
The plan had a plain field `description`, because a store of 0.1.0 may have one of that name. Since every word of DNA has its prefix (D227), the two do not meet. A plain field could also be renamed, or exist twice, and DNA would no longer know which one to show.
Every datum can have a description, because a rule only for fields would be an exception. `datum search` finds a field by the words of its description, as it finds any thing by a fact.
The store gets a newer form, because an older DNA does not know the word. If it comes in one release with another new word, one new form holds both.
Alternative: `dna:text`, which needs no new word. But it holds what a message or a note says, so a note that is described would have two texts, and nobody could tell which is which.
What would change it: a description that has to say more than words, such as an example that DNA checks.

**D277. `dna:by` is a field that DNA fills in.** The owner on 2026-12-27: "What we could do is make the by field one of the built-in fields." To a built-in field that DNA fills in and nobody can change afterwards (Q149 of dna#161), the owner said "yes".
The rest is the agent's, on 2026-12-28, assumed. The proposal of that day had it as plain `by`, and refused `fact add Milk by=Ben`. A day later the owner said of the prefix: "Let's not do no exceptions. Keep the data consistent." (D227). So the field of DNA is `dna:by`, that one is refused, and plain `by` is a field of the person, as `name` is. Whoever types it is told that DNA has a word of its own, and what it says.
It is answered from the recording, and not recorded once more as a fact, because two places for one thing could differ. The fact that is shown is the recording, by its identity, because that is what says it.
What a store of 0.1.0 holds in it stays and is shown beside it, by the rule for every such word (store#R1280).
The refusal offers `by=Ben`, and not `author=Ben`, because it is the rule that `dna:type` has already.
`recorded_at` is left out. It is no word of DNA, and a question for a day would need the comparisons of dna#193.
Alternative: to keep plain `by` from everybody, which would be the one exception to the prefix.
A search in `dna:by` may take 250 ms and not 100, as the coordinating agent decided. It is a new word, and nobody waits long for that. The alternative was to hold back the release for a faster way.
What would change it: people who record `by=Ben` and then read it as DNA's.

**D278. A field that gets a new name is still found by the older one, and a second of one name is made only on purpose.** Agent, on 2026-12-28, assumed, but for the last part. To a field that normally exists once in the whole store, with a way to keep two apart on purpose (Q114 of dna#161), the owner said "yes".
A program or an agent that knows the older name goes on typing it. If it led nowhere, the next `fact add` would make a second field, without a word, and part the facts. So it stays an alias, and `alias remove` frees it. What answers call it is a fact in `dna:name`, as for every thing, so it has a history and is undone as any change.
`--another` says that a second one is meant. It is refused where the first is in the view, because the text would then lead to several in that view, and no command could use it.
Alternatives: the older name goes, as `alias change` does it, which is right for the alias of a thing, because a command that names it makes nothing; no `--another`, so that who wants two needs a raw capture.
What would change it: many people who free the older name each time.

**D279. DNA leads to the fields that are there, and does not ask for a description.** Agent, on 2026-12-28, assumed.
An agent that records `occupation=nurse` where `job` is in use makes the mistake that costs most, because what is asked by `job` no longer finds it. So the answer that tells of a new field offers the list, where the descriptions are. The instructions say to look first.
To suggest a description each time would be a line that most people pass over, for fields that are used once.
Alternatives: to guess which field is meant by how its name is spelled, which does not find `job` for `occupation`; to refuse a new field until it is made with `field add`, which the owner's way to say a fact in one step speaks against (D123).
What would change it: stores in which few fields have a description.

**D280. What one person recorded in a view is removed by one command.** The owner on 2026-12-27 to the command `dna datum remove --recorded-by Bot --view mission-42 --by Ada` (Q120 of [dna#161](https://github.com/cyberuni/dna/issues/161)): "good idea". The proposal had it tell first how much that is, need `--yes`, be one removal that one command undoes, and leave alone what Bot recorded in other views.
Before D221, a view that excluded Bot also hid what Bot had recorded. Now it takes out only Bot, so this command is for the rest.
The rest is the agent's, on 2026-12-28, assumed. Without `--yes` it tells also what stays and why, and from which other views something goes, because that is what a person would be surprised by afterwards. The tool for agents has `yes`, as for an erasure (D239).
A removal names 100,000 datums at most, because a store cannot be held up for as long as somebody wants. Whoever has more types the command again.
`--all` is not taken with it. What a person recorded in the whole store is seldom one mistake, and one view at a time can be looked at first.
On `datum show`, `fact show`, and `datum search`, `--recorded-by` takes a moment, and here it takes a person. This is the option as it was agreed, and a moment given here is refused, because nobody has that name. It is still one word for two things.
Alternative: `--only Bot`, which means the same person everywhere else, but `datum remove --only Bot` reads as if Bot was removed.
What would change it: the owner preferring another word, or people who give a date here.

**D281. What one person changed is as it was before, and what others said stays.** The owner on 2026-12-28 (Q231 of [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8166439766)). Asked "When everything Bot recorded in a view is removed, should the earlier values that Bot had changed come back (O73, now my recommendation)?", the owner: "q231 yep".
Without it, a list of Ada that Bot had renamed would have no name afterwards, and a value of Ada that Bot had changed would be gone with that of Bot.
The rest is assumed, by the agent and the coordinating agent. DNA has `withdraws` for it already: what is withdrawn ends nothing. So the one removal names each datum in that role too, and no new word is needed. It was tried on 2026-12-28 with captures of that form: a change, a correction, a removal, a rename, a move between lists, and a merge by Bot were each as before, and a second capture that took back the first undid each.
One thing DNA could not do. When Ben had changed what Bot said, the value from before Bot held beside that of Ben, because the fact of Ben follows only that of Bot. So what is taken back is passed over when a field is read (ask#R1344). Nothing is put in between, and the removal is recorded last. It holds only for a removal that also withdraws, so that a store of 0.1.0 is read as before. An older DNA would read such a removal otherwise, so it needs the newer form of the store that D276 brings.
It takes back also what Bot took away, merged, included, or took out of the view, because each is something that Bot recorded, and an exception for one of them would leave half of what Bot did.
`fact remove` and `datum remove` of one datum withdraw nothing. They say that something is no longer so, and not that it was never said (D147).
What somebody else built on stays, and things and sayings differ in that. A thing of Bot stays when anything of somebody else names it, because a thing is not wrong, and what points to it would point to nothing. So a thing that Ada linked to, a list on which Ada put something, a field that Ada uses, and a story in which Ada's facts hold stay. What Bot said can be wrong, so it stays only when somebody else said something about it. One rule for both failed: a summary by Ada that was worked out from a wrong value of Bot kept that value in place. Now the value goes, and the summary is told as stale. That was tried on 2026-12-28.
That a view includes a thing does not keep it, because the owner decided that a change is seen in every view that holds the thing (Q117).
The rule begins at what others recorded. A first one, that a datum stays while something that stays is about it, went in a circle: two facts about each other kept each other.
What Bot said of a thing in another view does not keep it. It goes out of sight there with the thing, and nobody else loses anything by that.
Whoever recorded something stays, because the command that undoes the removal could not name its author otherwise.
When Bot removed smith and Ada then added jones, both hold afterwards. DNA cannot know that jones was meant in the place of smith, and `also_changes` tells it before.
The removal names also what Bot corrected or removed since, else king would come back when Bot had corrected it to queen. It does not name what Ben corrected, also not a king under a queen that Ben corrected to captain, because a removal of king takes what stands in its place too, and captain would be gone. Both were tried. The same holds for what Bot corrected by a datum that stays.
A question about an earlier day answers afterwards as if Bot had not said it, and one as recorded by that day answers as before, as after any withdrawal.
Alternatives: to leave the fields empty and to count them, which was the first form; to record the earlier values again, which would be said by whoever removes and not by Ada, and would not be undone in one step; to keep what Ben's change follows, which needs no new rule for reading and leaves the cook in the past.
What would change it: people who want to keep some of what the person changed.

**D285. What was said beside something that was taken back stands beside what that had replaced or followed.** Agent, on 2026-12-28, assumed.
ask#R1344 says it of what follows such a datum. A change can also be recorded as beside a value that holds then (D147), and when that value was a correction by Bot, the value of Ada comes back without a word that the two stand beside each other. The later one would end it. capture#R1341 says that it is as it was before, so both hold.
Alternative: only what follows is passed on, as the words of ask#R1344 have it, and a value of Ada that Bot had corrected ends by something that never took its place.
What would change it: the spec saying otherwise.

**D286. Where it is in doubt whether something stays, it stays.** Agent, on 2026-12-28, assumed.
capture#{R1339, R1340} leave some cases open, and nothing of somebody else may go.
- A merge that the person recorded in the view makes nobody one with them. Else a merge of Ada and Bot by Bot would take back all that Ada recorded. A merge of two views by the person likewise takes nothing from the other view.
- What somebody else said keeps a thing when it counts now, and also when it counts once the rest is taken back. A bread of Ada that Bot took off a list of Bot is on it again, so the list stays.
- When Ben corrected what Bot said, a thing of Bot that the correction takes over without naming it stays, such as its cause (store#K64).
- What is corrected or removed by something that the removal does not name is not named, and keeps nothing. So when Ben removed a fact of Bot about Milk, Milk goes.
- The reason and the source of a recording of somebody else stay while something that it recorded counts.
- Whoever takes back what they recorded themselves does not have that removal named the next time, or each request would name all of it again.
- The text of an alias and a date go with what names them, and are not told as things, unless they were recorded as something of their own (D301).
How the after is known: `AsIf` is the network with one more removal, and the ordinary reader reads it. So the preview cannot say something else than what is read afterwards.
Alternative: to write the removal and roll it back, which would need the thread that writes for a preview.
What would change it: the spec saying otherwise.

**D287. The preview reads the store twice, as it is and as it would be, and tells what differs.** Agent, on 2026-12-28, assumed.
It looks only where the removal takes something back: at the field, the list, the alias, the merge, the thing or the view that each datum is about. So it is as quick for a large store as for a small one. What comes of that further on, such as a list that is there no more because it was one with something, is not followed, as capture#R1342 says.

- A list shows a member once, at the first of its places. So a place tells of the one that is shown, and a position that comes back is told too.
- What was removed before, and is there only as one with something that goes, is told as a `thing` that is there no more.
- What a rule changes in the values of a field is told once, as the rule, and not for each value.
- What is done answers with the counts, and not with what else changed. That was told before, and whoever records waits for less.
- When there is more than 100,000, the command says so in a line `more`, and offers itself again.

A random test compares what is told with what is read afterwards.
Alternative: read the whole view before and after and compare, which takes as long as the store is large.
What would change it: people who want to know what comes of a change further on.

**D290. `list`, `log`, `request`, `gui`, and `service` take the place of `set`, `change`, `do`, `open`, and `service status`.** Owner, on 2026-12-25 and 2026-12-26 ([dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8079273221)). On the GUI, the owner: "about the portal/dashboard, I think we should name it `dna gui`". The thing itself is called the GUI everywhere. The rest is the agent's, on 2026-12-28, assumed.

- `gui --code` is not in 0.2.0. It shows a code that the GUI asks for before it restores or erases, and the GUI of 0.2.0 does neither. An option that shows a code that nothing asks for would puzzle people.
- `service restart` goes. After `service stop` the next command starts a service of the current program, so one step does it. What `restart` was refused for, a store whose file was deleted, goes with it. An update goes on restarting services by itself.
- Without `--format` or `DNA_FORMAT`, every command answers in TOON, also `gui`, `update`, and `service`. These three answered as text, so who set nothing had to know two rules.
- `serve`, `door`, `speaks`, and `install-this` keep their names, because an older program runs them of a newer one.
- `list show --sort` is not there yet. An order of values needs the types of fields ([dna#193](https://github.com/cyberuni/dna/issues/193)), and the later word on [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8145884102) keeps the option out of 0.2.0.

Alternative: old names that still work beside the new ones, by which each help page and each playbook could show either.
What would change it: a GUI that restores or erases, for `--code`, and a service that hangs and that `stop` does not end, for `restart`.

**D291. How somebody finds what waits for them, without `inbox`.** Agent, on 2026-12-28, assumed. That the command goes is the owner's ([dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8079273221)). This entry also had one rule and one table by which each old command offered the one of today. D305 takes them out.
`datum search dna:awaits=@<person>` finds it. It also finds what was answered already, because an answer does not remove the fact that somebody is awaited. `fact remove <message> dna:awaits` ends a wait, and the search then finds it no more, as was tried on 2026-12-28. The inbox of the GUI, and the request `connecting`, still leave out what was answered.
Alternative: a search that takes `dna:awaits` for more than a fact, and leaves out what was answered. It would be a special rule for one field. Messages between agents are the job of cynapse and not of DNA.
What would change it: agents that work with `dna` alone, and answer messages twice because of this.

**D292. A list is a thing that is said to be one, and its order is written down only where somebody placed something.** The commands and the order are the owner's, on 2026-12-25 ([dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8065208945)): "Is it an ordered list, or ordering should be a "view" (not `dna view`)". The rest is the agent's, on 2026-12-28, assumed.

- An empty list was open. It is marked by a typing with the word `dna:set`, which DNA has already, so the form of the store stays and an older DNA can read it. A word of its own, `dna:list`, would raise the form, and [dna#193](https://github.com/cyberuni/dna/issues/193) keeps that word for the type of a value.
- Whatever has something on it is a list too, so the lists of 0.1.0 are there without a change.
- `list change --add` makes an item of a name that nobody has, as was settled. `view change --include` refuses such a name (D269). The two differ because most of what goes on a list is new, and most of what a view includes is there already. The answer marks what is new.
- "The refusal tells when it is done": DNA has no word for done, so the refusal shows the facts of the item.
- The order that was seen is written down only as far as it is needed: the items before the place that is named, and those next to it, get a number. `--first` and `--last` need none for the others. What the view does not show gets none, because a number would bring it into the view. So it can move in a view that shows it.
- An item is looked for on the list first, so `--remove Eggs` works although another Eggs is somewhere else.
- `list add groceries` is refused when a list of that name is there, although `datum add` takes a name twice. Two lists of one name would make each later command ambiguous.
- Taking off is a removal, so `datum remove` of it puts the item back where it was.
- A new request for each: `lists` and `change-list`. A program would otherwise read the order and write it in two steps.

Alternatives: numbers for all items at the first placing, which writes the whole of a long list; an item that says after which other one it comes, for which a page of a long list would have to follow a chain; or the order as a fact of the list, which two people would overwrite for each other.
What would change it: lists in which people place by hand all the time and in the middle, or views that share a list and see its order differ.

**D293. `log` shows steps, each in columns.** Owner, on 2026-12-25 ([dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8075226797)): "need to make sure the data are separated by structure. follow axi". The columns, `--only`, `--since`, `--follow`, and what is left out in a view are settled there. The rest is the agent's, on 2026-12-28, assumed.

- `change recent` showed a change as `Eggs / 2`, which tells nobody that Eggs was put on a list. A step says it in a word from a short list, with what, where, and what was there before.
- What one command did is one row for each step, with one `point`, and `log <point>` shows just that. A row for the whole command would need a sentence, or many values in one column.
- The words are found by DNA, in a request `log`, because the GUI and programs need the same ones.
- `log` needs a view or `--all`, as every other command that asks. `change recent` needed none.
- `log --follow` writes a line of JSON for each step. TOON says first how many rows come, which nobody knows then. `change list --follow` gave whole changes. The request `changes` still does.
- A log has no total, because counting would read all of it.

Alternative: to keep the changes as they are recorded, and to let whoever reads work out what they mean.
What would change it: a word that people read in another way, or a program that has to have whole changes from the command line.

**D294. `--limit`, `--cursor`, `--reverse`, and `--no-truncate` take the place of `--most`, `--part`, and `--full`.** Owner, on 2026-12-25 ([dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8065351401)): "yes, drop `--full` and add `--no-truncate`". How it is laid out is the agent's, on 2026-12-28, assumed.

- A command that gives one list takes all three. One that shows one thing with several tables takes only `--limit`, because a cursor would have to say of which table.
- `datum search` takes only `--limit` too, to 1,000, in 0.2.0. Owner, on 2026-12-28 (Q233, [dna#161](https://github.com/cyberuni/dna/issues/161#issuecomment-8172284642)): "q233 ok. write down the reason". This changes what was settled before, which was `--cursor` for every command that lists. The reasons:
  - One search can give several tables: `found`, `unsure`, and one for each scope. A cursor would have to say of which table.
  - DNA stops looking when very much fits, and a cursor promises that nothing is left out.
  - One more word helps sooner than another page. This is the agent's judgment.
  - SQLite is not the reason, which the owner had asked. A cursor would be the place of the last row that was given.
- `view list` and `field list` take only `--limit`. The request `views` gives all views at once, and `field list` has two tables. A store has few of both, so somebody who wants more than 30 wants all. The agent, on 2026-12-29, assumed.
- An item of `list show` always has its name. `--field due` left the name out, so the rows were numbers with dates.

Alternative: a cursor for each table and for the search.
What would change it: agents that page through what a search finds. A cursor for the search is [dna#217](https://github.com/cyberuni/dna/issues/217).

**D295. The help says how to use DNA well, and `skill` goes.** Owner, on 2026-12-25 ([dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8076468524)): an agent "would not likely" run it, and "It will just use the help or query the surface area". How the help is laid out is the agent's, on 2026-12-28, assumed.
Each thing that only `skill` said is now in the help of the command that it is about, so whoever reads the help of `fact change` learns when it is `fact correct`. What an agent needs before any command is in `dna --help`. The help of one command is at most 4,000 characters, about 1,000 tokens, because an agent reads several. The guide that the tools for agents give stays.
A test holds the help to this and to commands that are understood, not the build as for the pages: the help is code, which the build cannot read before it is compiled. The help does not print the values of `DNA_BY`, `DNA_VIEW`, and `DNA_STORE`, because its length and its text would then depend on them. The agent, on 2026-12-29, assumed.
Alternative: a page in `docs` with the old text, which an agent would have to know of, as with `skill`.
What would change it: a plugin for agents, of which `dna --help` then says how to install it.

**D296. A library tells the time by the clock of the machine.** Agent, on 2026-12-28, assumed. Text shows a time as the clock there has it (commands#R577), and the standard library of Rust knows no time zones. `jiff` does. The form that text shows is read by the same clock where a time is typed, so that a person can copy it. A time with a `T` and no zone stays in UTC, because programs write it so. `jiff` reads the zone of the machine, and brings the table of zones along for a machine that has none, such as Windows.
Alternatives: ask the program `date`, which Windows does not have; or show UTC with a note, which leaves the counting to the person.
What would change it: the standard library learns time zones, or the program becomes too large by it.

**D297. A cursor carries the moment of the first page.** Agent, on 2026-12-28, assumed.
R581 promises that the pages of a list leave nothing out and repeat nothing. DNA keeps that only for a question of a fixed moment (ask#{R272, R273}). A cursor that says just where to go on breaks it: an item that is moved behind the place is missing, and one that is moved ahead of it comes twice. In `dna datum` a corrected note was missing, because the new one stands at the start.
So the cursor says the moment, and the service keeps nothing between two pages. In `dna datum` the place is only a datum, so there the cursor also has to say the view and the direction.
The cost: a later page does not show what is new, and the first page is read twice when it is cut. That of `list show` is read once, as of a moment from the beginning, because DNA looks at every item of a list to tell what the view leaves out: with 20,000 items the second reading took 150 ms. A request, and the GUI, choose for themselves whether to fix the moment.
A story with a timeline of its own knows no date. There the cursor says only what was last recorded, and what a date decides, in another scope or in the view, can change between two pages. To fix that too, a question would have to say its present apart from the date that it asks about, which no request can. (Agent, on 2026-12-29, assumed.)
Alternatives: say that a list can change between two pages, which makes a program compare them; or a cursor that the service keeps, which has to end some time.
What would change it: people who page through a list for so long that they miss what is new.

**D298. While very many recordings are taken back or brought back, others who capture wait.** The coordinating agent recommended it, and the owner agreed on 2026-12-28 ("q1 agree"). It is a known limit, accepted for now.
The review of step 9 measured it with a release build, on a store of 166,899 datums, of which 100,000 were taken back. The removal took 8.5 to 9.0 s, and the captures of others waited up to 8.7 s. During the undo they waited up to 11.3 s. To take back 10,000 took 0.34 s.
To take back so many at once should be rare. Nothing is refused or lost by it.
Alternative: to remove in batches, but then others could see it half done.
What would change it: large removals that become routine, or a user to whom such a wait matters.

**D299. What a list does with merged things, with its last item, and with a place that goes.** Agent, on 2026-12-28, assumed. A review of the commands of D292, once they were built, found these cases, which nobody had decided.

- Things that were merged are one item. Else `--remove` of the one that was not named left the item on the list, and `--add` put it there twice. `list show` has one row for them too, since D310.
- A list stays a list when its last item leaves. A list of 0.1.0 is one only by what is on it, so the command that empties it also says that it is a list.
- A place beside an item that the same command takes off, or places, is not understood. DNA could take the place that was there before, but whoever types this has most likely named the wrong item, and nothing is lost by asking.
- A text after `--add` that leads to something, also in another letter case, means that thing. So nothing is made whose name is somebody's alias, and the notes that `datum add` gives of such a name are given by `list add` alone.
- `--add owner=ann` makes a thing of that name, as `datum add` does, and says how to state a fact. To refuse it would keep titles with an `=` off a list.
- An item that went to another list and came back was away in between, so `list show --history` tells of it. A new place on the same list is no end.

Alternative for the first: each of the merged things an item of its own, as the memberships have it. Then a search and a list would tell a different number of things.
What would change it: people who use a list to review what was merged.

**D300. How a change is taken apart into steps.** Agent, on 2026-12-29, assumed. D293 says that `log` shows steps. To build it, these were settled.

- Every change has at least one step. One that fits no word is `recorded`, so nobody reads that nothing happened.
- Each datum that a removal, an erasure, or a drop names is a step of its own, judged by itself. So the steps of Ann have her part of a removal of several, and not the others.
- What stops being in a view because its inclusion was taken back is `excluded`, since that is what somebody sees. The same goes for `included`.
- A merge that is taken back is `parted`. `removed` would say that a thing went.
- A step says whether it ends its change, so that whoever follows knows from which point to go on. A line of its own after each change would do the same, and each reader would have to pass over it.
- An alias that moves to another datum is two steps, `removed` and `added`, as an item that moves to another list is.
- When something is placed on a list, others can get a number only to keep their place. These are no steps. Where it cannot be told from the numbers which one was meant, it is the reading with the fewest moves.
- What was done to something that was erased since is in no view. A view cannot say any more whether it had it.
- MCP has no tool for it, because nobody asked for one. `log` is a request of the service and a command.

Alternative: to record a word with each change. Then old changes would have none, and the word could disagree with what was recorded.
What would change it: a use in which the changes of numbers on a list matter.

**D301. What a text is gets decided when it is recorded, and later use never changes it.** Owner, on 2026-12-29. A text that a person recorded in one view was no longer found there as itself once somebody made it an alias of something else. The coordinating agent first proposed to refuse a shared text as an alias. The owner answered with an example, a sentence from a talk that somebody else quotes as Homer's quote, and said: "Maybe the problem is still lies elsewhere". The agent then proposed this rule and played it out in commands, and the owner said "yes".

- A text that somebody recorded as something of its own stays that. Others can name it, quote it, or use it as an alias, in the same view or in another, and it is still found as itself. That holds too after such an alias was removed.
- A text that was recorded together with the alias that it is for is a label from the start, and stays one, also after the alias is removed.
- Nothing is refused, and a text can still be shared.
- A search finds an alias wherever `alias list` shows it.

It is the rule that the newest things and notes had already (ask#R1039), with the same test, in one place. So a text that a program records first, and makes an alias later, turns up as a note of its own too. That is accepted, and the newest things did so before.
The rest is the agent's, assumed:

- An alias is what the datum says that connects it. So that datum decides whether a search finds the alias, also when the text itself is not seen in the view, was corrected or removed, or is the value of a fact. It decides too who said the alias, for a question that names whose datums count.
- A removal follows the rule. When Homer is removed, a label of Homer goes along, and the sentence of the talk stays.
- An erasure follows it too, and still asks more. It leaves a text of its own, because it cannot be undone, and else one person could delete for good what another one said. For the same reason it leaves a label that something else still needs, as before (forget#R1160). It names each text that it leaves.
- When what one person recorded is taken back, a text of its own is told as a thing, also when it is used as an alias since.
- A person can be named by the text of a thing without a name (store#R31) also when that text is used as an alias of something else since. When the two differ, the text leads to several, and a request is refused as for any such text.
- Something said about a label still gives the label in a search, as it does for a field or a date (ask#R1063). It is no thing among the newest by that.

No form of the store changes, but an existing store answers some questions otherwise: texts that an alias had hidden are found again.
A known limit, accepted by the coordinating agent on 2026-12-29: a word that very many aliases hold takes longer to look for where neither these aliases nor their things are seen in the view. DNA passed over such texts before, and that was the fault. Now it looks at what each is an alias of, at most 10,000 in a scope. In a store with 20,000 quoted texts, a question for words went from 114 to 366 ms, and a search from 178 to 453 ms. Both the old and the new time are over the 50 ms of ask#R942. It holds up to 750 such aliases.
The coordinating agent settled on 2026-12-29 that a text is told as itself where it stands in the view, and everywhere else only as an alias, with one mark that gives no reason (ask#R1390). A view that quotes a text needs its words, and nothing that another view says of it. At first there was a case only for a text that the view does not see. Two rounds of the judge then found others: a text that was corrected, or removed, or recorded by somebody whom the question does not name. Each was mended or missed by itself, so the cases were made one rule. That a text belongs to another story, or holds at another time, is no such reason. The first form of the rule had these two as reasons, and a search in a story then told one label in two ways.
Alternatives: to refuse a recorded text as an alias, which would also stop somebody from pointing at the very words that were said; or to hide the text where another view made it an alias, which lets others change what your search finds.
What would change it: programs that record the texts of their aliases first, so often that these notes are in the way of what people look for.

**D302. A merged list has the items of all the lists that are merged.** Owner, on 2026-12-29. The agent played out two lists in commands. "groceries" had Milk and Bread, and "shopping" had Eggs and Milk. After the merge the one list had the facts of both and the items of one, and `--remove Eggs` was refused. The agent proposed to show the items of both, and the owner asked: "Do you mean we should support a native merge concept? Essentially a union of two sets". The owner then asked what set theory calls this. The agent answered with the rules below, and asked whether to record this and D303 on that basis. The owner said: "yes, record both and build after step 6".

- That two things are one is an equivalence, and one of them stands for all. What they hold is the union. The union is associative, commutative, and idempotent, which makes it a semilattice. So which items are on the merged list does not depend on the order of the merges, nor on their direction, and an item that is on several of the lists is there once. Random tests can check these rules.
- The direction decides only the order. The items of the list that stands for all come first, then those of the others, each in its own order.
- `--remove` takes an item off all of the merged lists. Else the union would bring it back. `--add` puts an item on the list that stands for all.
- Nothing is copied. The lists are put together when they are read, because a union cannot be taken apart again. When the merge is withdrawn, each list has its own items, but for what was changed in between.

Things that are merged are one group in every answer. When Ann is merged into Beth and into Cleo, all three are one, as an equivalence has it and as the program does. The agent had first told the owner that Ann counts as one of the two only, and this decision said so. A study of set theory ([dna#243](https://github.com/cyberuni/dna/pull/243)) showed that it is not so. The owner agreed on 2026-12-29 to correct it, and to these for the build:

- One rule says which datum stands for all of a group, in every answer. The study proposed one, and D306 has another, with the reason.
- Random tests check the laws of a merge against groups that are worked out apart from DNA.
This is about datums that are said to be one. To see two lists together that stay two is another thing, which nobody has asked for yet.
How a page of a long list stays fast is in D310.
Alternative: to show the items of one list and say how many the others have. It tells that something is missing, and the list is still wrong.
What would change it: merged lists whose own orders matter more to people than one list.

**D303. `dna datum merge` says that two things are one.** Owner, on 2026-12-29, with D302. The last two points and `dna datum remove <merge>` come from the study in D302, and the owner agreed to them the same day. There was no command for a merge, only a request with identities ([dna#198](https://github.com/cyberuni/dna/issues/198)). The owner noted this: "But you also say we don't have a merge command right now too, right? How would the command plays out?" The agent proposed this form:

- `dna datum merge shopping --into groceries`. It is under `datum`, because it is for any two things, such as two records of one person.
- What stands after `--into` stands for both, and its name stays. The other name still leads to it, as an alias does.
- The answer gives the identity of the merge and the command that takes it back: `dna datum remove <merge>`.
- The answer says who becomes one, when that is more than the two that were named. That is the guard against a wrong merge, since one of them can join two strangers (D302).
- The answer says what reads otherwise from now on: first the names, then fields that have two values and totals that grew. Two records of one receipt over 5 make 10.

How the name is kept is in D307, what can be merged in D308, and how a merge is taken back in D309.
Not decided here: whether an old name leads to a thing that was renamed ([dna#226](https://github.com/cyberuni/dna/issues/226)).
Alternative: the request only, which few would find.
What would change it: people who merge in the wrong direction often.

**D304. Questions are put together from parts in the request, and `/dna` turns plain words into them.** Owner, on 2026-12-29, after a study of 100 everyday questions ([dna#244](https://github.com/cyberuni/dna/pull/244)). It found that no answer of DNA can be a part of the next question. The agent proposed a small language for questions in `dna datum search`. The owner answered: "I think that query language is a good idea, but it should go to the skill (`/dna`) where the agent will be able to help. The CLI should remain creating commands for building blocks." The agent then sketched commands that pass a question on through a pipe. The owner said: "The pipe idea is interesting, not sure if it is possible yet. Another thing is we can do that through the raw request. Or in better words, improve the raw request to support compositions."

- The request comes first, because commands, MCP, programs, and the skill can all stand on it.
- The CLI gets no language for questions. It has commands for the parts.
- Open: which parts there are, how a question gets a name, which commands there are, and pipes. The owner sees a design before it is built ([dna#245](https://github.com/cyberuni/dna/issues/245)).

It takes the place of what D87 said against composing, whose trial was of cynapse only.
Alternatives: commands that only print, named after union, intersection, and difference, which answered 1 of 10 questions in the study in one go; or more flat conditions in a search, which answered 5.
What would change it: a design that stays slow on a large store, or that people and agents get wrong more often than several plain requests.

**D305. DNA knows nothing of the commands that it had before.** Owner, on 2026-12-29. Each old command was refused with the command of today, made from what was typed. The owner had understood that `dna set` was dropped, and asked: "I thought we are dropping `dna set`? or this is something different?" The agent proposed that an old command only names the new one and its help. The owner went further: "just drop `dna set` completely."
The coordinating agent takes this for every command, group and option of 0.1.0 that is gone, because the same reason holds for each. An old one is refused as any word that DNA never had, and records nothing. The release notes have the table from old to new.
The reason: the translation was more code than some commands of today, and it was hard to get right. Five rounds of a judge in a row found one more case in which an offer was wrong, and two of those offers recorded something that nobody meant.
This is about what a person or an agent types. The requests of 0.1.0 and what is in a store are not changed by it.
Alternatives: to name the new command and its help, which the owner did not take; or to keep the translation.
What would change it: many people who come from 0.1.0 and cannot find the new command.

**D306. The newest merge says which datum stands for all.** Agent, on 2026-12-29, assumed, and mended after a judge. D302 asks for one rule in every answer, and D303 says that what stands after `--into` stands for both.

So what somebody types after `--into` always wins: it is the `of` of the newest merge (store#K89). `merge Bob --into Tommy` makes Tommy stand for all, also when Tommy was merged into T. Miller before, and the answer names T. Miller in `also_one`.
The study proposed the first recorded of those that were merged into no other. With Beth older than Cleo and Ann merged into Beth, `merge Ann --into Cleo` would answer that Beth stands for all three. The first form of this decision began at the newest merge and followed the merges to their end. That broke the promise too, in the case of Bob, and needed a rule for circles.
The rule reads only the merges that count. So when one is taken back, the one before it decides again, and nothing has to be kept for it. When the datum is gone, the merge before decides too. A group is in a view as a whole or not at all (store#K65, D165), so no view needs a rule of its own.
A group is worked out for each question and never stored, and that leaves room for D311.
In a store in which one thing was merged into two, or a merge of one that was merged already came last, another datum than before can stand for all after an update.
Alternatives: the rule of the study; or that the command connects the ones that stand for the groups. Then a wrong merge of Ann into Beth that is taken back later would leave Beth and Cleo as one, and Ann alone.
What would change it: people who are surprised that a third merge gives the whole another name.

**D307. The one that stands for all gives the name, and every other name leads to it.** Agent, on 2026-12-29, assumed. D303 left open how the name is kept.

The newest name won before, because the names of two datums were read as one line of values, in which a later one ends the earlier. "Tom" then led nowhere after a merge. Now the name of each is read for itself (ask#R1392). Nothing is copied, no alias is made, and each has its own name again once the merge is taken back.
It holds for merges that programs record as well, and for those in stores of today. Else two merges that look the same would read in two ways, and somebody would have to know who made them. So some merged things have another name after an update, and names that led nowhere lead somewhere again. The release notes have to say so.
It answers row 2 of [dna#170](https://github.com/cyberuni/dna/issues/170): one name is shown, and the others are in `datum show`.
In every command that records, a name means the datum that has it, and not the one that stands for the group. `spec.md` says that a new fact keeps the identity its writer named, and this makes it so for names as well. Whoever merged Ann into Beth by mistake and then types `merge Ann --into Cleo` means Ann. When the first merge is taken back, Ann is still Cleo, and what was said of Ann is still hers. Only `list change --add` and `list move --to` put things on the one that stands for all (D302).
An old name is a name and no alias. So it does not go before the name of a stranger who is called the same, and the command asks which one is meant. Whoever changes the name of one that does not stand for all is told that the whole goes on being called by the other. To refuse it would keep a wrong name in the record until the merge is taken back.
The name of the whole is shown everywhere, but for the few places that tell the datums of a group apart. There it would say `Tom / Tom / Tom`.
Only the name is read so. Two texts or two jobs are both what somebody said of the one thing, and the merge tells of them.
Alternatives: the command records an alias and removes the name, which changes what was said and stays behind when the merge is taken back; or the rule only for the command.
What would change it: programs that give the newer of two records the better name, and merge it into the older one.

**D308. What can be merged, and what a merge tells.** Agent, on 2026-12-29, assumed.

- Two things or notes, and two views. A fact, a place on a list, or an alias says something of others, and to make two of these one means nothing that a person could check. They are removed or corrected instead. A word of DNA would change what every store means by it.
- Two fields are refused. It was tried: a merge of `occupation` into `job` makes one row of both in the list of fields, and `fact show Tim job` still finds nothing. A command must not promise what is not so. It can be allowed once facts are read through merged fields.
- A capture by a program is not checked. D231 sets no rule for programs, and stores hold such merges.
- The first view of a store is merged neither way. It can never be removed (D162), so whatever is one with it could not be removed either.
- What is one already is refused, as an item that is on a list already is. A second merge would do nothing now, and would later keep the two together when somebody takes back the first. So the request does not turn a merge round either. One takes it back, and merges the other way.
- When the view lacks one of the two, the refusal says only that. Other commands that change something name the view that has it (D230). A merge holds in every view, and shows in each what was said in the others, so a name should not reach there by accident. The words are the same whether or not another view has it, so they tell nothing. The identity works everywhere. The merges and the datums of a group are told from every view, because a merge holds in the whole store (D221), and nobody could take back a wrong one that is hidden. Of those only the names are told, and the identity alone where the name is not seen. The values in the answer of a merge are those that the view sees from then on.
- The answer tells only the fields in which both had something. What only one of them had is the reason for merging, and would fill the answer. It does not ask first, because a merge can be taken back in one step.

Alternatives: `--yes` when more than two become one, which stops a program and helps nobody who reads the answer; or a note for each story too, which costs a question for each.
What would change it: wrong merges that nobody notices from the answer.

**D309. To remove a merge is to say that it never was.** Agent, on 2026-12-29, assumed. That `dna datum remove <merge>` does it was agreed by the owner (D303).

A removal ends something from now on. Two records are not one person until Tuesday, so a merge that is removed never held, at any date. A question as recorded before still sees it. The removal names the merge as withdrawn too, which is the form of D280 for what one person recorded. So one identity brings the merge back, the steps say `parted`, and an older DNA reads it.
A merge that is only named as removed, which a program can capture, goes on as before (store#R1203). Else stores of today would change without anybody doing something.
An erased merge joins nothing. Before, it went on joining, and could then neither be seen nor taken back.
Alternatives: a withdrawal alone, which no `datum remove` could undo; or a removal alone, by which a question about last year still has one.
What would change it: D311, when a merge has a time.

**D310. How merged lists are read, and where an item goes.** Agent, on 2026-12-29, assumed. The rules on what is on such a list, on `--remove`, and on `--add` are the owner's (D302).

- Two items that are merged have one row. D302 says that an item is there once, and D299 had a row for each membership. The author and the place are those of the first place, and `datum show` has the rest.
- After the list that stands for all, the others come in the order in which they were recorded. The order of the merges would do as well, but it changes when one of them is taken back.
- An item keeps its list, and is placed among the items of that one. `--add` puts it on the one that stands for all, so it comes before the items of the others. A place that needs another list is refused. The first form put the item on the list that has the place. Then `--add --last` and `--add` ended on two lists, against D302, and an item that was only moved up went to another list, where it stayed once the merge was taken back. To give every item a new membership would copy, and break taking the merge back.
- What is unread goes by when a message was put on a thread, across merged threads (store#K37). The order of the merged list is thread by thread, so a mark in the second thread would make every new message of the first one read. An older message of the other thread counts as read, also when nobody read it: one mark holds for the whole thread, and else a merge would bring back all that was read long ago in the thread without the mark.
- The limit is 50 ms for a page while no more than 1,000 members are passed over, on 10 lists with a million members. The lists are read one after the other, so a page looks only at its own list, and asks for each member whether an earlier list has it. Two lists that hold the same half a million things are the slow case, at the start of the second one.
- A continuation from before another merge is refused. Its place is on a list that may now come before the ones that were read.

The numbers are not measured yet. Whoever builds it has to measure them, and record it here when they do not hold.
Alternatives: one order by the time when each item was put on, which mixes two lists that somebody had put in order; or an index of merged lists that is kept, which has to be made anew with each merge.
What would change it: people who merge long lists that are nearly the same, or who want to put merged lists in one order by hand.

**D311. From when a merge is known comes after 0.2.0.** The owner decided on 2026-12-27 that a merge can say from when it is known (Q161 of [dna#170](https://github.com/cyberuni/dna/issues/170)): a question about an earlier point has two, a later one has one, and one with no point has one. That it is built later is the agent's choice, on 2026-12-29, assumed.

Every answer that joins datums would have to know the point that is asked about, also what is in a view, what a name leads to, and what is on a list. That makes this build much larger. And only a story needs it, for which 0.2.0 gets no new option (Q193 of [dna#161](https://github.com/cyberuni/dna/issues/161)). `datum merge` therefore takes no `--since`, so nobody gives a start that does nothing. A start in a merge of today goes on doing nothing (store#N36).
Nothing here stands in its way. The group and the one that stands for all are worked out for a question from the merges that count for it (store#{K88, K89}), so the later build adds to K88 that a merge counts from its start on. The proposal for what was left open:

- What is in a view, and what a name or an alias leads to, is read for the present today (K61, commands#R880). It stays so: the view has both, and each name leads to something.
- At a point at which there are two, a text means the one of them that has it itself. Since D307 each keeps its own name, so `fact show Mask --at` chapter 9 can tell of Mask, and not of Ann.

Alternative: to build it now, for requests only.
What would change it: a story that is written in DNA and cannot wait.

## Known tensions

- T1. (Settled.) The dna-as-system research recommended a log in git. Its rewrite,
  [dna#9](https://github.com/cyberuni/dna/pull/9), withdraws that for content, because git cannot
  erase. The engine choice followed: SQLite (D31, D40).
- T2. (Settled.) The pages on the documentation site described the older model. They were rewritten on 2026-12-22, in 692cc60.

**T3. (Settled.) An owner's earlier answer differed from the specification.** On 2026-12-14 the owner said that a relation whose home
channel is deleted reads as removed (plan Q9). On 2026-12-22 the owner agreed that the specification wins: erasing removes
nothing attached.

**D160. When something was recorded is called `recorded_at` where a person or an agent reads it.** Owner, on 2026-12-26, on [dna#100](https://github.com/cyberuni/dna/issues/100#issuecomment-8111888021): "Yes, let's go ahead". The owner had asked whether there should be `created_at` and `updated_at`.
A datum never changes, so it has one time. The commands called it `at`, which does not say of what. `created_at` would sound like the time when Ann came to be. `recorded_at` says what it is, and goes with `removed_at`.
The list of the aliases of a datum called the same time `since`. Of a fact, `since` says when it began to hold in the world, so an alias has `recorded_at` too. Chosen by the agent.
What programs get over the service keeps `at`, and so does `do` as JSON. So a program does not have to change how it reads times when it takes a newer DNA. The client of 0.1.0 itself is refused, whatever the word is. Chosen by the coordinating agent.
Alternatives: `created_at`; both words beside each other for programs, which says one thing twice in each answer.
What would change it: a new form of the requests, which could use the same word for programs.

**D170. The name of a view names a datum.** Agent, on 2026-12-27, after the owner's answer to Q139 of the coordinating agent: "View is a datum, and \"current\" or \"current_date\" is just a field. Just like in Asana, the project has fields for tasks, but itself can also has fields to record information about itself." The owner did not say how a command reads the name of a view. That is assumed here.
`dna view show main` worked, and `dna fact add main current_date=0893-06-01` said that `main` was no name of a datum. So a person had to find the identity of the view first. Now every command that takes a datum takes the name of a view too. The name is read without letter case when nothing is exact, as the name of any datum is. A view need not include itself to be named.
The requests that programs send keep their form: they take identities, and `view` takes a name. The client and the tools for agents resolve no names, so they did not change.
Alternatives: a `name` fact in each view, which needs a change to each store that exists; the name read by the question `named`, which would also change what programs get and who `--by` can mean.
What would change it: views that are named by their field `name`, like other things.

**D171. A text that could mean a thing or a view is refused.** Agent, on 2026-12-27. Assumed.
Two datums of one name are refused with the list of both. The same holds when one of them is a view. A script that named a thing keeps working while no view has a like name. When one has, it is refused, and never comes to mean the view. An alias or a word that is exactly the text is read first, as before, but not by `datum remove` and `datum erase` (D230). A removed view is not in the way, as the name of no removed datum is.
`datum add` with the name of a view says so, as it does for the name of any datum.
A name is looked up at the moment it is used. Once it no longer leads to the thing, such as after the thing was removed, it leads to the view, as it would lead to another thing of that name today. A rule for views alone would be a special rule. The judge of the specs called this wrong behavior. The coordinating agent counted it as following the rule for names, and the owner has not seen it (reach Q149).
Alternatives: the thing is read without a word, so a person who types the name of the view changes the wrong datum; the view is read, so a script that named a thing changes meaning.
What would change it: a way to say in a command that a view is meant, or a rule that no thing may be named like a view.

**D172. A hint never makes a command fail.** Agent, on 2026-12-27. Assumed.
A review found that `fact add` recorded a fact and then said that it was refused, so a retry recorded it twice. A word that could link is looked up after the fact is recorded, and that lookup was refused for the name of a removed view. What only adds a hint is now left out when it cannot be worked out, whatever the cause.
Alternatives: each lookup is done before the write, which refuses a write for the sake of a hint; only the refusal for a removed view is caught, which leaves the next one.
What would change it: a hint that a person cannot do without, which then belongs in the answer that the write gives.

**D220. The version of Rust is pinned.** Owner, on 2026-12-27: "Yes, let's pin the Rust version too."
GitHub's machines bring a Rust of their own, and an update there can make a check fail on code that nobody changed. `rust-toolchain.toml` names the version for the checks, the nights and the releases. It is 1.100.1, which those machines had on that day. The oldest version that DNA builds with is another thing, and stays in `Cargo.toml`.
The cost: once GitHub's machines bring a newer one, each run first loads the pinned one, and somebody has to raise it.
Alternatives: the version of the machine, as before; or `stable`, which changes by itself every six weeks.
What would change it: loading it takes so long that it holds up the checks.

**D240. A field has a type, which is a fact about the field.** Owner and agent, on 2026-12-28, on [dna#193](https://github.com/cyberuni/dna/issues/193). To build after 0.2.0. The design in full is [there](https://github.com/cyberuni/dna/issues/193#issuecomment-8146321663).
The owner on 2026-12-27: "One thing a type brings is a comparer. That would be useful in deciding orders." The fact is in a field of its own, `dna:value_type` (the owner, asked between this and `dna:type`: "Yes, I think it makes sense."). `dna:type` says what a thing is. A field is a thing too, so one fact there would have two meanings, and a search for persons would find the field `owner`.

- A field has one type, and a second one has to replace it (Q199, the owner: "yes"). To take what fits either of two makes their union, and to take what fits both makes their intersection. Each is a type that nobody chose.
- One value, several, or several in order is part of the type, as in `dna:set[topic]` and `dna:list[place]`. The owner: "Whether the values in a field have order or not depends on the field.", and on writing it: "I will draw inspiration from just-func".
- `date` and `moment` are two types (Q200, the owner: "o48"). A day has no zone, and as a moment in UTC it begins the evening before in New York.
- `priority=@high` is a reference to a member of a list, and a plain word is none (the owner: "may be it should be `priority=@high`"). So D148 stays as it is.
- The type belongs to the field and not to a view, and holds for the whole store, in every scope and at every world time. Agent. As an ordinary fact it would be missing in each question about a story.
- A type is always one datum. A limit such as 0 to 100 later becomes a type with a name, so no field has to change. Agent, from the [research on type systems](../../../.research/type-systems/conclusion.md).

Alternatives: the type as a part of the schema of a view, where reading rules are, so that two views could differ; options such as `--many` beside the type; and `text` as the type of a field that has none, which sorts 10 before 9 and refuses each reference.
What would change it: two people in a real store who need different types for one field.

**D241. The command line refuses a value that does not fit, and nothing recorded is changed.** Owner and agent, on 2026-12-28. The first designs only told of such a value. The owner: "Shouldn't cli rejects the call?" The rest is the agent's.
An option records it all the same, and a request records it and says that it does not fit, unless it asks to be refused. A type holds for everybody, whoever gave it. If each way in refused, one wrong type could stop everybody, and what was refused is lost, while a correction can be undone. So the types of DNA's own fields are fixed as well.
Values from before the type stay as they are, and are told as not fitting. Notion and Airtable convert them, and Airtable makes 0.15 of "approx. 15".
A second value in a field that takes one is refused by `fact add`, which offers `fact change` and `fact correct`. The owner: "Technically, add can do a change under the hook. But I don't think we would like to do that in the early phase. We will keep things explicit." For a field without a type, D147 stays.
What would change it: stores that fill with values that do not fit, because programs pass over what they are told.

**D242. A field with an order can be compared, as `due=..2026` and as `"1 < a < 3"`.** Owner, on 2026-12-28 (Q203: "ok", Q205: "o60"). The first includes both ends and needs no quotes. The second can leave an end out. Without a type there is no order, and DNA says how to give one (agent).
A year is the whole year, and what cannot be compared, such as `2026` with a day in it, is told apart and not guessed (agent). A type that was released never reads a value differently later, or the same question would get another answer (agent).
Alternative: words such as `before`, as in Asana, which take names from the fields of people.
Who is there at chapter 6 is left out. The owner: "We can derive a field called presence and use and calculate based on arrive in and leaves in", which needs functions ([dna#189](https://github.com/cyberuni/dna/issues/189)). `starts_at`, `ends_at` and the timeline of a story stay as they are.
