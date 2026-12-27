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
| README.md | 15 | R1126: whole, against R725, R700, R1109, R1117; R1108 against R1117 and R1127; UC30 Success against R1127; R722 names one cause of refusal only; R1112: an empty file while a service runs; R711, R712 against R1116: clearing up while another program reads; R721: a copy by hand while DNA makes a copy; R1117, R1121: captures, not changes; R1124: a copy that was begun; R1124: no goal and no edge of its own; UC29.5: nothing is at the place; V12: R1127; V12: R1116, the order of the causes; R1117: in the milliseconds; R1109: opening is not defined | claude-sonnet-5-6 |  |  | the owner on 2026-12-26, asked by the coordinating agent as Q97 whether the judge may do up to four more rounds on the two specs of dna#129: "q97 yes" | f9e1905740c9 | 2026-12-26 | 98eac7a |
| README.md | 11, 11, 12, 10 | R1110: a broken sentence; R1110 against UC30.6 and E717, when it is found; reach#R560 against R1108, R1112, R1113; R1113 leaves out state and stop; R722, R724: when it is answered and when refused; R1108: can hold captures; R1112: an empty file; V12: R1108; V12: R722; V12: R1110 | claude-sonnet-5-6 | Every store that lacks something can tell it by its own file, so a statement about the file alone covers each case. | Two files next to each other showed the opposite: the log of a killed service was read into another store, and a store of DNA 0.1.0 without its log opened without a word. R1113 and the last sentence of R1108 say so now. |  | 9697ec1822ba | 2026-12-26 | 7fb2ded |
