# Verdicts: copy

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Readiness

| Spec | Sections | Judge | Date | Commit | Inputs |
| --- | --- | --- | --- | --- | --- |
| README.md | all | claude-opus-5-6 | 2026-12-25 | 68e88ec | README.md@246d9934d395 |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 15, 8, 4 | R1127 leaves out a log that lost its end at the edge of a change; R1126: cut short, against R6 of the parent; R1112: an empty file is none of what R724 names; V12: R721 and R711, a real copy | claude-sonnet-5-6 | One more clause for each finding makes the findings fewer. | 6 of the 8 findings of the second round were about words that the first round had added. So this round cuts, and gives what stays a test. | the owner on 2026-12-26, asked by the coordinating agent as Q97 whether the judge may do up to four more rounds on the two specs of dna#129: "q97 yes" | d81e1daf4bfe | 2026-12-26 | 12b44395 |
| README.md | 11, 11, 12, 10 | R1110: a broken sentence; R1110 against UC30.6 and E717, when it is found; reach#R560 against R1108, R1112, R1113; R1113 leaves out state and stop; R722, R724: when it is answered and when refused; R1108: can hold captures; R1112: an empty file; V12: R1108; V12: R722; V12: R1110 | claude-sonnet-5-6 | Every store that lacks something can tell it by its own file, so a statement about the file alone covers each case. | Two files next to each other showed the opposite: the log of a killed service was read into another store, and a store of DNA 0.1.0 without its log opened without a word. R1113 and the last sentence of R1108 say so now. |  | 9697ec1822ba | 2026-12-26 | 7fb2ded |
