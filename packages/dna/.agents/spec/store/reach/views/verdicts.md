# Verdicts: views

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Found | Limit | Closing | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 1, 0, 3 | [case] J237 R1316 with commands#R1242: view change mission --include Crew, where the view Crew was removed: whether datum add of that name is offered; [case] J238 R1316 with commands#R583: view change mission --include Tomm --include Ben, where Ben is in it already: the same command without Tomm is offered and would be refused; [case] J239 R1316 with commands#R944: view add team --include Tomm with no view in use: where the search that is offered looks | claude-sonnet-5-6 | One rule of offers fits a text that leads to nothing and one that leads to something removed. | J237: for a removed view, datum add would make a second thing of its name, while commands#R1242 brings the view back. The two are told and offered apart now, and commands#R583 alone says when a step is offered. | [case] J231 commands#R1314 with views#R1180: of a removed view, whether the way to bring it back is offered, or the way to look into it, or both; [case] J237 R1316 with commands#R1242: view change mission --include Crew, where the view Crew was removed: whether datum add of that name is offered; [case] J238 R1316 with commands#R583: view change mission --include Tomm --include Ben, where Ben is in it already: the same command without Tomm is offered and would be refused; [case] J239 R1316 with commands#R944: view add team --include Tomm with no view in use: where the search that is offered looks | 6 (default) |  |  | 98d289b4b620 | 2026-12-28 | c6e3eab4 |
