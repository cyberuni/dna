# Changes

## 2026-12-14

- What changed: first version. Six angles: the spec, cynapse, store capabilities, the
  owner's tools, cyber-truss, and prior art taken from the dna-prior-art topic.
- Why: the owner asked whether cynapse can be built on DNA, asked for a plan, and said the
  2014 design may be changed where a better one exists.
- Conclusion changed materially: n/a (first version).
- Triggered by: C01 to C26.

## 2026-12-14 (review pass)

- What changed: an independent review attacked the first draft. F2 was rewritten: the
  original two-ended rule is consistent, and a named home has the mirror problem. P1 now
  keeps the second end as a backlink and adds the state "disputed". P2 gained outcomes for
  each store. P3 gained a check in cynapse. The move check now runs before a channel can be
  created. The plan lists the three cynapse ADRs it amends.
- Why: twelve objections, ten of them accepted in whole or in part.
- Conclusion changed materially: yes. "Replace the two-ended rule" became "name a home and
  make the second end optional". Confidence in making the second end optional went from
  high to medium.
- Triggered by: the review; C18 (Asana search does not cover comments).

## 2026-12-14 (sets and algebra pass)

- What changed: a second pass read the spec with set theory, order theory, category theory
  and functional programming, and read cyber-truss's model of sets, connections and the
  join. Added claims C27 to C38, findings F11 to F15, proposals P11 to P16, a fifth
  measurement in step S3, and questions Q6 to Q8. The cyber-truss section now maps its
  model onto DNA part for part.
- Why: the owner asked whether datums can group into a set, what a relation on a set means
  for its members, and how the answers change DNA and cynapse.
- Conclusion changed materially: in part. The verdict stands. It gains two points: the spec
  needs sets and a rule for crossing membership, and a removal should be recorded. P15
  refines P1.
- Triggered by: C27 to C38.

## 2026-12-14 (second review pass)

- What changed: an independent review attacked the sets and algebra pass. P15 was
  rewritten. Only an assertion at the home makes a relation present. Each assertion a tool
  writes has an ID, carried in the written end as a stamp. A retraction names every
  assertion its writer saw, and one it did not see stands. Relation entries go on the
  private side's channel and are typed under `cynapse.*`, so nobody can erase them. P12
  gives a set by rule a minted ID and says what a frozen set's hash covers. P13 limits an
  exact roll-up to a complete member list, names the second reading of inherit, and stops
  a relation with two chains from spreading. P14 defines a conflict and cites cyber-truss
  as an analogy. F11, F12, F14 and F15 were corrected, with C27, C28, C30, C31, C33, C34,
  C35, C37 and C38. Added C39 and question Q9. Step S3 now says three measurements write,
  and its fifth reads the consumers' code. Step S1's ADR also depends on cynapse ADR-0014.
- Why: seventeen objections. Sixteen were accepted in whole or in part. One was rejected:
  cyber-truss's model does place the artifact between a file and a set, so the mapping of
  an artifact-set stands. Part of another was rejected: cyber-truss keeps two crossing
  sets apart, and that does not show a member in both escapes either set's criteria.
- Conclusion changed materially: in part. The verdict stands. P15 could not be decided as
  first written. "cynapse is an append-only store" was wrong, and "the owner settled that
  removing needs a decision" overstated cyber-truss. The rewritten P15 has had no review.
- Triggered by: the review; C39 (cynapse ADR-0014, ADR-0011, ADR-0008); the body of the
  paper in C33; C30 and C31 reread at the source.

## 2026-12-22 (the plan against the rewritten specification)

- What changed: `plan.md` gained a status table and a **Now** note on each of P1 to P16, on Part 2, on the steps and on the
  owner's questions. The original text is kept under the notes. Three proposals are settled (P4, P7, P11), eight are
  changed (P1, P2, P6, P9, P12, P14, P15, P16), and five are open (P3, P5, P8, P10, P13).
- Why: DNA became a system with two stores, and `spec.md` was rewritten around one kind of datum.
- Conclusion changed materially: yes, for the plan. Relations, aliases, perceived types and composing move from cynapse to
  DNA. No new sources were read, and `conclusion.md` was not revised.
- Triggered by: `spec.md`, decisions D1 to D40, and the proposed framing ADR.

## 2026-12-22 (the owner's answers)

- What changed: P5 went from open to changed and P8 from open to settled, so P3, P10 and P13 are the ones left open. The gap
  under P1 is closed, and Q9 has a new answer.
- Why: the owner accepted the recommendations on the framing ADR's Q1 to Q5 and on plan Q9. D43 closed the two gaps in
  the specification.
- Conclusion changed materially: no.
- Triggered by: the owner's answer, D42 and D43.

## 2026-12-22 (goals tried)

- What changed: added [`goals.md`](goals.md) and `trial.mjs`, which does each of cynapse's 20 goals on DNA.
- Why: DNA exists now, so the question can be tried and not only argued. The owner put serving cynapse first.
- Conclusion changed materially: no. cynapse can be built on DNA, and five gaps are named (G1 to G5).
- Triggered by: the run itself.

## 2026-12-22 (G1 to G5 built)

- What changed: 23 of the 25 use cases work, 1 is awkward (bringing in old messages) and 1 misses something (another machine).
- Why: DNA gained G1 to G5. The last was the inbox of the dashboard, and a list of threads that holds only conversations.
- Conclusion changed materially: no. What is left for cynapse in DNA is G6, sharing between machines.
- Triggered by: the trial, run again.

## 2026-12-22 (a million messages)

- What changed: added `at-scale.mjs`, which times what cynapse asks on a store with a million messages.
- Why: the trial used a small store, so nothing was known about speed.
- Conclusion changed materially: no. All but one request took a few milliseconds, or 160 for 50 channels together. What waits for a
  person takes longer with every question that this person answered: 330 milliseconds after 10,000 (D91).
- Triggered by: two runs, which agreed.
