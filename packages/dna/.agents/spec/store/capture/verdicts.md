# Verdicts: capture

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Readiness

| Spec | Sections | Statements | Judge | Date | Commit | Inputs |
| --- | --- | --- | --- | --- | --- | --- |
| README.md | all |  | claude-sonnet-5-6 | 2026-12-27 | 4e24e21b | README.md@301d6949194c |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Found | Limit | Closing | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 0, 0, 0, 4, 3 | [case] J146 R1339, R1341: Bot corrects smith to king and king to queen, and king is not named, so king comes back; [case] J252 R1341: whether a value that Bot took away with fact remove comes back; [case] J253 R1342: the preview does not tell what comes or goes by an inclusion, an exclusion, or a merge of Bot | claude-sonnet-5-6 | one rule of what the removal names fits things and sayings alike | J146, read and run: Bot corrected smith to king and to queen, and king came back; and a summary by Ada derived from a wrong value of Bot would have kept that value | [case] J141 R1340: two facts of Bot that are only about each other keep each other; [case] J142 R1340: whether the name that Bot gave to a thing of Ada stays; [case] J143 R1339, R1340: what goes and stays when Ada merged two things of Bot, and whether what Ada recorded can be named; [case] J144 R1340: whether a view that includes a thing of Bot keeps it; [case] J146 R1339, R1341: Bot corrects smith to king and king to queen, and king is not named, so king comes back; [case] J252 R1341: whether a value that Bot took away with fact remove comes back; [case] J253 R1342: the preview does not tell what comes or goes by an inclusion, an exclusion, or a merge of Bot | 6 (default) |  |  | a928ec1a6234 | 2026-12-28 | ad1139aa |
