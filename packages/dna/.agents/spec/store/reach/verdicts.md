# Verdicts: reach

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Readiness

| Spec | Sections | Judge | Date | Commit | Inputs |
| --- | --- | --- | --- | --- | --- |
| README.md | all | claude-sonnet-5-6 | 2026-12-26 | fd9603d | README.md@efcd42843600 |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 5, 2, 1, 1 | C5/C7, R1101: copy#R724 covers only a copy at the place, and R510 a file that is no store, so what a request gets when another store that is no copy is there is still not said, and R571 and R572 do not say that gone means that no file is there | claude-sonnet-5-6 | An unclear statement is mended by adding a sentence that covers the missing case. | Both findings of the second round were on sentences that the first fixes had added to restate copy#R724, ask#R1033 and ask#R217, and none was on the rule itself. So those sentences are cut, not mended. |  | 3e267ea72970 | 2026-12-26 | c0306b1 |
| README.md | 3, 1, 2, 2 | R1047: whether the limit of 100,000 holds for facts; R1047: more is not defined for fact show | claude-sonnet-5-6 | That a reader takes a word of a new statement as its writer meant it, such as it, counted, or the others | Each such word was looked up in the diff. The ones that could name two things now name one |  | 78502f1d4a78 | 2026-12-26 | c0306b1 |
