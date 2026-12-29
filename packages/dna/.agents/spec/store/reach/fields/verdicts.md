# Verdicts: fields

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Found | Limit | Closing | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 2, 0, 2 | [case] J285 R1337: whether alias remove is offered for the only alias that leads to the field, when the new name differs from it by letter case only; [case] J288 R1335: whether field show says more than 100, as field list does | claude-sonnet-5-6 | which name leads to a field can be made exact sentence by sentence, without saying each time that letter case makes no difference | J248, J285 and J286 are the same case, a name that differs by letter case only; the program has one rule for it, so each sentence that compares names now says it | [case] J248 R1337: whether a name of before, or another letter case, of the same field is refused; [case] J249 R1336: what is told and offered when several fields have the name; [case] J285 R1337: whether alias remove is offered for the only alias that leads to the field, when the new name differs from it by letter case only; [case] J288 R1335: whether field show says more than 100, as field list does | 6 (default) |  |  | 14626211723d | 2026-12-28 | 4c4ab07e |
