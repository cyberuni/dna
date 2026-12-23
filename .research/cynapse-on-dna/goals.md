# cynapse's goals, tried on DNA

Tried on 2026-12-22 with DNA at [7ea2278](https://github.com/cyberuni/dna/commit/7ea2278), through the TypeScript client. The first 20 goals are the rows of the use-case table in
cynapse's specification at `dab3666`. Run it again with `node .research/cynapse-on-dna/trial.mjs` after `cargo build` in `packages/dna`.

**13 work, 8 work but are awkward, and 4 miss something.** The last five rows were added the same day, after the owner said that cynapse is
a network where agents and people communicate. Of the first 20, 10 worked, 6 were awkward and 4 missed something at first. G1 was built the same day,
and made one of the 4 awkward. The store was small, so this says nothing about speed.

The same goals are described as use cases, with diagrams and proposed screens, on the site under "cynapse on DNA".

## The goals

| Actor | Goal | Mark | What happened |
| --- | --- | --- | --- |
| Runtime | A durable address, kept current | awkward | Register, retire and rename work, and an old handle still leads there. 8 sessions registering one address at once made 8 of them (G2) |
| Runtime | A report about a work item | works | |
| Runtime | Send to a role by name | works | No match gives none, and two matches give both |
| Runtime | Notice cheaply that something arrived | works | Waits without polling. It ends at any change of the store, as in cynapse |
| Runtime | Wait for a reply | works | In any thread, which cynapse cannot do (its M1) |
| Runtime | Find a repository's channel | works | By handle |
| Runtime | An exclusive claim | **missing** | 8 units tried at once, and all 8 believed they held it (G2). A claim that runs out works already: a fact with `ends at` |
| Runtime | Bring in the messages of an older store | awkward | DNA sets the time of recording itself, on purpose. When a message was first sent can only be attached |
| Agent | See what is waiting for me | awkward | One request for each thread, reading each whole (G3) |
| Agent | Mark an inbox message dealt with | awkward | Marking is one fact. Listing what is left reads the whole inbox (G3) |
| Agent | Brief myself on a channel | works | Two requests, sent together |
| Agent | Record a decision | works | `post` takes no type, so the type is a second capture |
| Agent | Branch a discussion | works | |
| Agent | Hold a question open past my own process | awkward | It lasts. Finding which are still open takes one more request for each (G3) |
| Human | Browse and clean up | awkward | Taking a message out of a thread works. Erasing takes the words along when asked, and says what is left (G1, built). A timeline is listed as a thread (G4) |
| Human | Triage my own inbox | **missing** | The dashboard does not show what is unread or not dealt with (G4) |
| Observer | Watch without disturbing | works | Reading marks nothing |
| Consumer | Its own types | works | Any datum can be a type. Nothing checks a payload, and cynapse does not either (its M6) |
| Consumer | Write a decision back to GitHub, once | **missing** | 8 at once would have written 8 comments (G2) |
| Maintainer | Check the store, back it up | awkward | `dna copy` works. No request checks a store (G5) |
| Human | Start a conversation | works | A runtime that waited heard of it |
| Any | Join and leave a channel | works | Taking part is a fact that can be withdrawn. Who took part earlier can still be asked |
| Human | Be told that someone waits | awkward | The change feed can drive a notifier. None was built. Finding what is for this person takes a reading each time (G3) |
| Any | Know that a message was read | works | The mark of the reader is a fact that others can ask for |
| Any | Reach another machine | **missing** | A store belongs to one machine (G6) |

## What is missing

**G1. Erasing a message leaves its words. Built on 2026-12-22:** `erase` takes `fields`, and its answer names what is `left` (D85). What was
found: A message is a datum, and its text is a fact attached to it. `erase` with the identity that `post`
gave answers "erased", and the text stays. Erasing removes nothing attached, by the owner's decision (R404), and that can stay. But the
answer has to say what is attached and still holds content, and one request has to be able to name a message with its words.

**G2. Capture only if something is not there yet.** Every race above is the same one: look, find nothing, capture. Nothing holds between
the two. DNA has one writer, so it can do both as one step: a capture that names a question, and is refused when the question finds something,
with what it found. That one addition covers registering once, exclusive claims, writing back once, and a request that is sent again
because its answer was lost (sent twice, a message is there twice today). cynapse has a narrower form of it, `appendUnless`.

**G3. Ask for what is left.** Unread, not dealt with, and still open are the same kind of question: the members of a set, or what connects a
datum, **without** those that something else is attached to, or only those after a place. Today a caller reads everything and filters.

**G4. The dashboard for a person with an inbox.** Show what is unread, and list as threads only the sets that hold messages. It rests on G3.

**G5. Check a store.** One request that says whether the file is whole.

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
