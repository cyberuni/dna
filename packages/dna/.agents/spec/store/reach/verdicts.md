# Verdicts: reach

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Readiness

| Spec | Sections | Judge | Date | Commit | Inputs |
| --- | --- | --- | --- | --- | --- |
| README.md | all | claude-sonnet-5-6; findings left: Q147, Q148; accepted by the Council: answers of the owner, one or more for each part of the text. The half of dna#129, on moved stores: the owner on 2026-12-27, asked by the coordinating agent as its own question 130: "yes". The other half: a standing answer of the owner of 2026-12-26, to Q93 of the coordinating agent: "yes, accept specs by that rule". The rule: the rounds of the judge stopped, an independent reviewer would merge the code, what is open is only wording or missing detail, and each point is written down. Q144, Q145 and Q146: the owner on 2026-12-27, asked by the coordinating agent as its own question 142: "yes". Q147 and Q148: the owner on 2026-12-27, asked by the coordinating agent as its own question 143: "yes." The owner did not look at the joined text. Open from earlier rounds, and kept open in the spec: Q67, Q68, Q69, Q125, and Q138 to Q146. The last round of the judge did not pass. It left J50, a fault of the program that is Q148 now, and J51, whose mend is Q147. The judge named J46 behavior. It was tried by hand, and the coordinating agent, not the owner, counted it as a missing detail under the answer to Q93, and Q67 and Q68 too. No judge has read the words mended after the last round: the mend of J51, and Q148 and its place in R1184 and R583. The independent reviewer has not read the last changes, the code for R1184 on a store whose file is gone among them. The judge read the changed statement and what it touches, and not all of the spec | 2026-12-27 | 531b26cf | README.md@6e6504251b81 |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 4, 2, 1 | J17, R1258: read by its words, what is in a view and about it would be hidden as well (wording) | claude-sonnet-5-6 | The view in use is one and the same for each command that records, but for the exceptions that are listed | A test ran each command that records in a store with two views: alias add named none, which was a fault of the code and is mended, and the others followed the text |  | c185fdcbe9e0 | 2026-12-27 | 322dda12 |
