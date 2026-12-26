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
| README.md | 1, 1 | C6/C7, R722: it covers only a copy, while UC30.4 and E712 also cover another store that is put where files of an earlier store are left | claude-sonnet-5-6 |  |  |  | a6a3a32552d8 | 2026-12-26 | 27976b2 |
| README.md | 11, 11, 12, 10 | R1110: a broken sentence; R1110 against UC30.6 and E717, when it is found; reach#R560 against R1108, R1112, R1113; R1113 leaves out state and stop; R722, R724: when it is answered and when refused; R1108: can hold captures; R1112: an empty file; V12: R1108; V12: R722; V12: R1110 | claude-sonnet-5-6 | Every store that lacks something can tell it by its own file, so a statement about the file alone covers each case. | Two files next to each other showed the opposite: the log of a killed service was read into another store, and a store of DNA 0.1.0 without its log opened without a word. R1113 and the last sentence of R1108 say so now. |  | 9697ec1822ba | 2026-12-26 | 7fb2ded |
