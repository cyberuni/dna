# How the core is built

Draft, 2026-12-22. The [specification](../../../spec.md) says what DNA means, and the specs under `.agents/spec/` say what it must
do. This page says how. It is the agent's design and can change while the core is built.

## Shape

One Rust crate at `packages/dna`, giving a library and one program, `dna`. Folders are named for what DNA does:

| Folder | What it holds |
| --- | --- |
| `datum/` | The model: identity, content, connections, the starting vocabulary. Depends on nothing. |
| `capture/` | Capture, correct, edit |
| `ask/` | State, sets, handles, what connects a datum, several steps out |
| `follow/` | The change feed |
| `forget/` | Erase and drop |
| `sqlite/`, `memory/` | The two adapters |
| `service/`, `cli/`, `mcp/` | Ways in. They translate and hold no rules. |

Capability folders depend on `datum/` and on ports they define themselves as traits. Adapters depend on capabilities, never the reverse.
One file wires them together. A test reads the imports and fails on one that points the wrong way.

## Asking is a pure function

`ask/` reads through a small port: get a datum, list what is attached to a datum in a role, and nothing more. It holds every
rule of the five steps. An adapter only finds datums, and never decides whether one counts. So both adapters give the same answers by
construction, and each question can be tested two ways (D40): through the indexes, and by a plain scan of everything.

## Identity

An identity is the **store's own random ID and a number that only goes up**. The number is never reused, also after a drop.

- Inside a file, a datum is one 64-bit number, which keeps the indexes small.
- Outside, both parts are written, so datums from two stores never collide.
- The starting vocabulary has a reserved store ID, so it is the same everywhere.
- Weakness: a copied file that is then written to in both places would mint the same identities twice. A copy needs a new store ID for what
  it mints next.
- Alternative: a random 128-bit ID for each datum. Rejected because every index entry holds several of them.

## Storage

- **`datum`**: number, content, and its connections packed inside the row. A datum never changes, so its connections can live in it. At 1 million
  datums this took about a third less space, and following connections was about 3 times faster, than a separate table.
- **`attached`**: for each connection, what it points at, the role, the field, and the datum that points. This index answers "what is
  attached to this?"
- **`change`**: one row for each capture, erasure and drop, in order. A follower's point is a place in it.
- A recording covers a run of numbers, because a capture is written in one go. It is read back as connected to each of them.

One process, the service, owns the file (D32). It gathers waiting captures into one flush, and confirms each only after it (D31).

## Tests

- Every criterion runs against both adapters.
- Random networks and random questions are answered by the indexed path, the plain scan and the in-memory adapter. All must agree.
- The five uses each have a test that reads as the use does.
- Crash tests stop the process during a capture, and then check that each is held whole or not at all.
