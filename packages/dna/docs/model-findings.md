# What the model prototype showed

On 2026-12-22 a throwaway in-memory prototype wrote the five uses in [the plan](plan.md) as
datums of one kind: an identity, content, and connections in named roles. It has no special case for
time, type, scope or correction. It tests expressiveness only. It says nothing about speed.

## What held

- Fiction: Ann's state by world time, by author time, and by both together.
- "S contains S" is an ordinary datum. No special set theory is needed.
- Two sources that disagree are both returned.
- Role names are datums and needed no special treatment.

## What broke, and the proposed fix

**F32. Anyone can attach a correction, so anyone can change an answer.** A stranger replaced "Canberra"
with "Sydney", and a reader who trusts everyone saw Sydney. Openness is DNA's key point, so the fix is
in reading: every query says whose datums count. The default is an instance's own members, not everyone.

**F33. A qualifier that arrives late is dangerous.** "The sun implodes in 3000", captured before it was
placed in its story, read as a plain fact. It still did after the story was attached, because the reader did
not ask about scope. Two fixes. Things that limit a fact (its scope, when it held) are captured in the
same act as the fact, all or nothing. And a plain query leaves out facts that belong to a scope it did not name.

**F34. Editing a message by replacing it loses its place.** The edited message sorted after its own reply,
and the reply pointed at the old one. The fix follows from decision D3: the message is a datum, and its text
is a fact attached to it. An edit replaces the text. The message keeps its identity, order and replies.
This also settles the conflict with cynapse ADR-0003 on DNA's side; cynapse still decides on its own.

**F35. Recording what an answer read is not enough to know it is stale.** A count of threads read the
threads that existed. A new thread changes the answer, yet nothing it read has changed. This follows from how
the check works; the prototype did not isolate it. The fix: a stored answer records the question
it asked as well as what it read, and a new datum that matches the question makes it stale.

**F36. Two observations of one outside field look like a disagreement.** GitHub's issue read as both open
and closed. The fix: a field says how it is read, such as "the newest from its owner wins" or "keep all".
That rule is a datum attached to the field, so an instance's schema is made of datums too.

## Not tested

Merging two identities, rules over rules, erasure, several writers at once, and speed.
