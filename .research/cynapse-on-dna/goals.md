# cynapse's goals, tried on DNA

Tried on 2026-12-22 with DNA at [7ea2278](https://github.com/cyberuni/dna/commit/7ea2278), through the TypeScript client. The first 20 goals are the rows of the use-case table in
cynapse's specification at `dab3666`. Run it again with `node .research/cynapse-on-dna/trial.mjs` after `cargo build` in `packages/dna`.

**23 work, 1 works but is awkward, and 1 misses something.** The last five rows were added the same day, after the owner said that cynapse is
a network where agents and people communicate. Of the first 20, 10 worked, 6 were awkward and 4 missed something at first. G1 to G5 were built the same day
because of what this found. How it does with a million messages is
timed by `at-scale.mjs`, and its result is on the site under "Findings".

The same goals are described as use cases, with diagrams and proposed screens, on the site under "cynapse on DNA".

## The goals

| Actor | Goal | Mark | What happened |
| --- | --- | --- | --- |
| Runtime | A durable address, kept current | works | Register, retire and rename work, and an old handle still leads there. 8 sessions registering one address at once got the same one (G2, built) |
| Runtime | A report about a work item | works | |
| Runtime | Send to a role by name | works | No match gives none, and two matches give both |
| Runtime | Notice cheaply that something arrived | works | Waits without polling. It ends at any change of the store, as in cynapse |
| Runtime | Wait for a reply | works | In any thread, which cynapse cannot do (its M1) |
| Runtime | Find a repository's channel | works | By handle |
| Runtime | An exclusive claim | works | 8 units tried at once, and 1 held it. The others were told who (G2, built). A claim runs out: a fact with `ends at` |
| Runtime | Bring in the messages of an older store | awkward | DNA sets the time of recording itself, on purpose. When a message was first sent can only be attached |
| Agent | See what is waiting for me | works | One request for each thread, which gives only what is unread (G3, built) |
| Agent | Mark an inbox message dealt with | works | Marking is one fact, and one question gives what is left (G3, built) |
| Agent | Brief myself on a channel | works | Two requests, sent together |
| Agent | Record a decision | works | `post` takes no type, so the type is a second capture |
| Agent | Branch a discussion | works | |
| Agent | Hold a question open past my own process | works | It lasts, and one question gives those that are still open (G3, built) |
| Human | Browse and clean up | works | Taking a message out of a thread works. Erasing takes the words along when asked, and says what is left (G1, built). A timeline is not listed as a thread (G4, built) |
| Human | Triage my own inbox | works | The dashboard shows what waits for a person, answered in place, and then what is not read (G4, built) |
| Observer | Watch without disturbing | works | Reading marks nothing |
| Consumer | Its own types | works | Any datum can be a type. Nothing checks a payload, and cynapse does not either (its M6) |
| Consumer | Write a decision back to GitHub, once | works | 8 tried at once, and 1 was allowed to write (G2, built) |
| Maintainer | Check the store, back it up | works | `dna copy` and `dna check` (G5, built) |
| Human | Start a conversation | works | A runtime that waited heard of it |
| Any | Join and leave a channel | works | Taking part is a fact that can be withdrawn. Who took part earlier can still be asked |
| Human | Be told that someone waits | works | The change feed can drive a notifier, and one question gives what waits for this person (G3, built). No notifier was built |
| Any | Know that a message was read | works | The mark of the reader is a fact that others can ask for |
| Any | Reach another machine | **missing** | A store belongs to one machine (G6) |

## What is missing

**G1. Erasing a message leaves its words. Built on 2026-12-22:** `erase` takes `fields`, and its answer names what is `left` (D85). What was
found: A message is a datum, and its text is a fact attached to it. `erase` with the identity that `post`
gave answers "erased", and the text stays. Erasing removes nothing attached, by the owner's decision (R404), and that can stay. But the
answer has to say what is attached and still holds content, and one request has to be able to name a message with its words.

**G2. Capture only if something is not there yet. Built on 2026-12-22:** a capture or a post takes `unless` (D86). What was
found: Every race above is the same one: look, find nothing, capture. Nothing holds between
the two. DNA has one writer, so it can do both as one step: a capture that names a question, and is refused when the question finds something,
with what it found. That one addition covers registering once, exclusive claims, writing back once, and a request that is sent again
because its answer was lost (sent twice, a message is there twice today). cynapse has a narrower form of it, `appendUnless`.

**G3. Ask for what is left. Built on 2026-12-22:** `members` and `connecting` take `without` and `after` (D87). What was
found: Unread, not dealt with, and still open are the same kind of question: the members of a set, or what connects a
datum, **without** those that something else is attached to, or only those after a place. Today a caller reads everything and filters.

**G4. The dashboard for a person with an inbox. Built on 2026-12-22:** what waits for a person, what they have not read, and a list of threads that holds only sets with messages (D89, D90).

**G5. Check a store. Built on 2026-12-22:** `dna check` (D88). A store of 10 million datums is checked in 8 to 10 seconds.

**G6. Share between machines.** Identities never clash between stores, and a datum never changes, which helps. The order of a shared channel, who has
access, proof of who sent something, and erasing everywhere have to be designed.

## What DNA does that cynapse does not

- Waiting for a reply in any thread (cynapse's M1), and a backup of a store in use (its M9).
- Claims that run out without anyone cleaning up (part of its M4).
- What was said, corrected and known at any earlier moment.

## What this does not show

- The cost at size. Reading whole threads is cheap here, and is not with a million messages.
- Whether cynapse should move to DNA. That is decided in its own repository.
- Its library is called without waiting (`openStore` is synchronous). Every request to DNA waits for a service.

How cynapse compares with email, AgentMail, MCP Agent Mail, Beads and Grok Bot is in [compared.md](compared.md).
