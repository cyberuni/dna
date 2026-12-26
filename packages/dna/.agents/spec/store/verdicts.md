# Verdicts: store

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Readiness

| Spec | Sections | Judge | Date | Commit | Inputs |
| --- | --- | --- | --- | --- | --- |
| README.md | all | claude-sonnet-5-6 | 2026-12-26 | f4a66aa | README.md@a522b0f8bee2 |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 3, 1 | K60 and R1131 against capture#R1136 when only one of several merged datums is removed | claude-sonnet-5-6 | That one statement can say what holds for a removed datum without naming the cases in which it is removed only in part, or for good | Each finding was on such a case: one of several merged datums, an erasure, a removal that was undone, or a view. Random stores had met these cases, and the code had one answer to each, which the text now says |  | 3682013ddf24 | 2026-12-26 | 1a05925 |
