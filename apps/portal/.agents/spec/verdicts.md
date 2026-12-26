# Verdicts: spec

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| spec.md | 17, 9, 2, 2 | C7 line 501: R63 lacks the number of links in all and where the next and previous page of them start, which R17 needs; C7 line 515: R70 lacks the item's id, needed with same names (R10, R83); check every other row-giving request for a missing id | claude-opus-5-6 | The fixes assumed that patching the line a finding names is enough, without reading the new text against the statements and sources it touches. | If that were false, round 2 findings would fall mostly on text that round 1 left alone; 8 of the 9 fall on text that the round 1 fixes wrote or rewrote, so this round's changed statements were also read against those they touch. |  | 67f2c0ed3a45 | 2026-12-25 | ae3e2f2 |
