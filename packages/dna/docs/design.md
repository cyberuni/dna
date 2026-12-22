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
- **`recording`**: who, when, from where and why, for a run of datums. The change feed is this table in order (D49).
- A recording covers a run of numbers, because a capture is written in one go. It is read back as connected to each of them.

One process, the service, owns the file (D32). It gathers waiting captures into one flush, and confirms each only after it (D31).

## Loading many datums

Small batches slow down as the store grows, because each one rewrites pages all over the `attached` index. Measured on 2026-12-22 on
the real disk (SQLite through rusqlite 0.44, random data, one run each, other work running, loads not flushed at each commit):

| Datums in each batch | Loaded in 60 s | Speed at the end |
| --- | --- | --- |
| 20,000 | 5 to 6 million, under three cache settings | 38,000 to 58,000 a second |
| 1,000,000 | 16 million | about 190,000 a second |

At 16 million datums (1 GB), everything about a thing took 0.03 ms (p99 0.08), and three steps out took 0.26 ms (p99 0.8), reaching
23 things on average. So an import uses large batches. Everyday captures are small and far below these rates. Not measured yet: 100
million datums, a file larger than memory, and things with thousands of connections.

## Tests

- Every criterion runs against both adapters.
- Random networks and random questions are answered by the indexed path, the plain scan and the in-memory adapter. All must agree.
- The five uses each have a test that reads as the use does.
- Crash tests stop the process during a capture, and then check that each is held whole or not at all.

## Ways in

There is one set of requests, `api/`, and every way in carries it: the service, the command line and the endpoint for agents. So the same
request gives the same outcome everywhere (R24), and each refusal has a fixed name that programs can test for (R23).

- **The service** is `dna serve`, and any command starts it when it is not running. It holds a lock beside the store file, so there is only ever
  one. It listens on this machine only, on a port the system picks. It writes the port and a random key into a file that only
  the same user can read. A request without the key is refused, so a web page cannot reach the store through the browser.
  Only this process has the files of the store open. Each start makes a new key of 256 random bits. The key travels in a header, never in
  a request line, where logs and other programs could see it.
- **One thread writes.** It takes every capture that is waiting, writes them together, and confirms them after one flush. Other
  threads answer questions from their own connection, each from one unchanging view of the store.
- **The command line** starts the service if needed, sends one request, and prints the answer.
- **The endpoint for agents** is `dna mcp`. It speaks MCP over standard input and output, and passes requests to the service.
- **The dashboard** is served by the service. It uses the same requests as everyone else.

In a request, a datum is named by its identity, such as `7f3k9m2q/1042`. The starting vocabulary is named by its words, such as `subject`.
A datum made in the same capture is named by a key the caller chooses, such as `#message`.
