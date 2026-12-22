# DNA as a system: changes

## 2026-12-16

- Changed: first pass. Five angle reports (A1 to A5), 104 claims, findings F1 to F9.
- Why: the owner reframed DNA from a spec into a system (O12). The framing ADR needs the
  evidence. The owner added angle A5, dependency-driven invalidation, during the pass.
- Material conclusion change: yes, first conclusion.
- Trigger: the checkpoint `dna-research-branch`, step NEXT. The main session reread 21
  claims at the source. It corrected one sentence of the conclusion about E043: beads
  keeps ephemeral data clone-local, not caches.

## 2026-12-16, second pass

- Changed: added angle A6, storage options (E105 to E118), and finding F10. Rewrote F4
  from "no tool links without copying" to "the closest tools mirror; DNA caches", with a
  rule for when a cache becomes a forbidden copy. Recorded the owner's answers to Q11 to
  Q15 and the main session's suggestions for associations (Q16, O16 to O19, not yet
  checked at sources).
- Why: the owner asked for storage engines in Rust or better fitted than Dolt, said
  "cache" fits better than "copy", and explained what "context slice invalidation" meant.
- Material conclusion change: yes. The recommended storage moved from "Dolt or a git log,
  open" to "an append-only log in git with local SQLite, Dolt as fallback".
- Trigger: the owner's answers in the session; angle A6. The main session reread E108,
  E109 and E111 at the source. E108 gained a note: `node:sqlite` is stable only from Node
  v27.

## 2026-12-17, owner corrections

- Changed: recorded the owner's decision on Q12 in `topic.md` (each marker has one job;
  DNA's version stamp is a hash of the fields it read). Marked F10 as under revision in
  `conclusion.md`.
- Why: the owner accepted the Q12 proposal, and said DNA's data is not mostly read-only:
  cynapse messages can be edited, and editing is continuous. That breaks F10's premise
  that DNA's data is a set that only grows.
- Material conclusion change: yes. The storage recommendation is open again. A follow-up
  topic on purity and immutability in a store (planned slug `dna-pure-store`) will shape
  the rewrite.
- Trigger: the owner's answers in the session; cynapse claims PR03 to PR05 (beads moved
  from JSONL in git to Dolt), read in the cynapse repository.

## 2026-12-22, F10 rewritten

- Changed: rewrote F10 and the verdict, ownership table and confidence lines that rested on
  it. Added Q17 to Q20 and options O20 to O27 to `topic.md`, and recorded O28 as rejected.
  No new sources were read.
- Why: F10's premise, that DNA's data is a set that only grows, was wrong. dna-pure-store
  F8 supplies the replacement.
- Material conclusion change: yes. A log in git is recommended only for relation entries
  that hold no content. The native store's engine is open and must be able to delete. Dolt
  is a candidate for merging edited state, not only a fallback.
- Trigger: dna-pure-store merged, and the owner's answers of 2026-12-16 and 2026-12-19.
