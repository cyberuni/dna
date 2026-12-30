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
| README.md | 0, 0, 0 | [wording] R25: "and in no other place" is true of the requests on views only, because a post makes a new author too (capture#R1403). | claude-sonnet-5-6 |  |  | [wording] R25: "and in no other place" is true of the requests on views only, because a post makes a new author too (capture#R1403). | 6 (default) |  | https://github.com/cyberuni/dna/issues/161#issuecomment-8167707346 | 509b9c6d062d | 2026-12-29 | c695e94f |
| README.md | 0, 1, 2, 1, 0, 2, 0, 1, 0, 1 |  | claude-sonnet-5-6 | The ways by which an old name of a field comes back can be listed as exceptions in R1293.<br>An inclusion only ends by what somebody does. | Read, not run, against capture#R1132 and reach#R994: a removal that is taken back twice, and alias remove of another alias of the same connection, both give an old name again and are not in the list. R1293 has to say what a new name is.<br>J138: an inclusion can run out by its own ends_at, and then nobody ended it. R33 says so now. The rounds before this one belong to other work, the names of fields. The limit of six (Q232) is for each step. | [case] J132 R1293 with capture#R1132: whether bringing back an alias with a name that does not fit, by taking back its removal, is a new name; [wording] J133 spec.md lines 174 and 277: newest from its owner without the underscores; [case] J132 R1293 with capture#R1132: a withdrawal of the withdrawal of an old alias is not named among the ways by which one comes back; [case] J134 R1293 with reach#R994: alias remove dd connects field:due date again, which R1293 refuses; [case] J136 R1293: whether another letter case makes a name new for a field; [case] J137 store#R1277 with commands#R588: whether dna_log:erasures is shown by dna alone, or only by view list; [case] J138 R33: who ended an inclusion that ran out by its own end; [case] J145 K85: whether an alias that was taken away still makes a datum a field; [case] J264 R32: whether a view that was removed and is merged with one that is there counts as removed | 6 (default) | 0 | Q180, https://github.com/cyberuni/dna/issues/161#issuecomment-8135669063 | 050d1210f970 | 2026-12-29 | da6dc40b |
