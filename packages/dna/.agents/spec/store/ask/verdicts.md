# Verdicts: ask

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Readiness

| Spec | Sections | Statements | Judge | Date | Commit | Inputs |
| --- | --- | --- | --- | --- | --- | --- |
| README.md | all |  | claude-sonnet-5-6 | 2026-12-27 | b7ed011b | README.md@0e57718994a0 |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Found | Sorted | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 8, 4 | J101 R208 for a question that names whose datums count; J102 R991, R1064, R1039 for a question of the whole store that names a view; J114 R239 and store#R1202 against store#R12; J115 R239 names a flag of the command line | claude-sonnet-5-6 | A question for only Hanna is a store of its own, in which only she counts, so each rule on what holds needs an exception for it. | Read against the new ask#R239, with no code to try it on. J101: R208 changes each answer, and R239 alone says what is picked. J114: R239 leans on store#R1202, and store#R12 only points to R239. Each other statement that named such a question lost its exception. | J101 the one rule: what a question that names whose datums count, or the whole store, gives and counts beside a view (R208, R239, R240, store#R12, store#K18); J102 the one rule, for the whole store asked beside a view: what a question that names whose datums count, or the whole store, gives and counts beside a view (R208, R239, R240, store#R12, store#K18); J103 the one rule: what a question that names whose datums count, or the whole store, gives and counts beside a view (R208, R239, R240, store#R12, store#K18); J104 the one rule: what a question that names whose datums count, or the whole store, gives and counts beside a view (R208, R239, R240, store#R12, store#K18); J105 R286 against store#R1255 and store#R1288; J106 R298 with store#K37: a read mark on a message that the view took out has no place; J107 R1055, what is recorded in a view is in it, against store#R1198; J108 V12: R1286; J101 R208 for a question that names whose datums count; J102 R991, R1064, R1039 for a question of the whole store that names a view; J114 R239 and store#R1202 against store#R12; J115 R239 names a flag of the command line | outcome, outcome, outcome, outcome, outcome, outcome, outcome, mechanics, outcome, outcome, outcome, outcome |  | 83968b6cae26 | 2026-12-28 | 4635499f |
