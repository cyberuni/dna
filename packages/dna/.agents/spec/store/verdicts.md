# Verdicts: store

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Readiness

| Spec | Sections | Statements | Judge | Date | Commit | Inputs |
| --- | --- | --- | --- | --- | --- | --- |
| README.md | all |  | claude-sonnet-5-6 | 2026-12-27 | e2ce70da | README.md@b70afa0bf6aa |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Found | Limit | Closing | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 0, 1, 2 | [case] J132 R1293 with capture#R1132: a withdrawal of the withdrawal of an old alias is not named among the ways by which one comes back; [case] J134 R1293 with reach#R994: alias remove dd connects field:due date again, which R1293 refuses | claude-sonnet-5-6 | The ways by which an old name of a field comes back can be listed as exceptions in R1293. | Read, not run, against capture#R1132 and reach#R994: a removal that is taken back twice, and alias remove of another alias of the same connection, both give an old name again and are not in the list. R1293 has to say what a new name is. | [case] J132 R1293 with capture#R1132: whether bringing back an alias with a name that does not fit, by taking back its removal, is a new name; [wording] J133 spec.md lines 174 and 277: newest from its owner without the underscores; [case] J132 R1293 with capture#R1132: a withdrawal of the withdrawal of an old alias is not named among the ways by which one comes back; [case] J134 R1293 with reach#R994: alias remove dd connects field:due date again, which R1293 refuses | 6 (default) |  | Q180, https://github.com/cyberuni/dna/issues/161#issuecomment-8135669063 | 8043258a712c | 2026-12-28 | 4690d570 |
