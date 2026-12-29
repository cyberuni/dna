# Verdicts: forget

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Readiness

| Spec | Sections | Statements | Judge | Date | Commit | Inputs |
| --- | --- | --- | --- | --- | --- | --- |
| README.md | all |  | claude-sonnet-5-6 | 2026-12-27 | 08c614c4 | README.md@be3b3fb070e1 |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Found | Limit | Closing | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 2, 1 | [outcome] J131 R416: a fact is about its thing and its field, so "about something that is seen in the view now" can be met by the field alone, and one reader drops a fact about a thing that only history still has in the view | claude-sonnet-5-6 | What a drop may take can be said by what the fact is about. | J131 and the test a_drop_takes_only_what_is_seen_in_the_view_in_use: in a view that has the thing and not the field, a fact is about something that is seen there, and it must not be dropped. So R416 says that the fact itself is seen (store#K66). | [outcome] J129 R416: "about a thing in the view in use" does not say at which moment the thing is in the view; [outcome] J130 R416: "a thing" (store#K63) leaves out a saying, so a replaced fact about a membership or about another fact would never be dropped; [outcome] J131 R416: a fact is about its thing and its field, so "about something that is seen in the view now" can be met by the field alone, and one reader drops a fact about a thing that only history still has in the view |  |  |  | b9fc13081596 | 2026-12-28 | 0b26dbf0 |
