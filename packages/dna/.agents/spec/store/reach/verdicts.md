# Verdicts: reach

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Readiness

| Spec | Sections | Judge | Date | Commit | Inputs |
| --- | --- | --- | --- | --- | --- |
| README.md | all | claude-sonnet-5-6 | 2026-12-27 | adb8b9af | README.md@4c041011e01d |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 2, 2 | J6, R1180 with R583: in which view the offered view remove is done when the view in use is the one shown (undecided); J7, R1180 with R583 and R1257: in which view the offered datum remove is done when the removed view is the one in use (undecided) | claude-sonnet-5-6 | A list of cases can say what `view show` offers. | Two rounds in a row found a case that the list left undecided (J4 to J7). R1180 and R1181 now say the principle first: only what would succeed is offered, with the view that it runs in. Tests run each offered command in the stores that the judge named. The rethink follows the rule of the owner in https://github.com/cyberuni/dna/pull/174#issuecomment-8121941576 (Q152): "I think we should apply the 2-fail -> rethink approach? And you can loop that a few times (e.g. 6 times)?" It allows rounds and approves no text. Loop 2 of at most 6. | https://github.com/cyberuni/dna/pull/174#issuecomment-8121941576 (Q152): "I think we should apply the 2-fail -> rethink approach? And you can loop that a few times (e.g. 6 times)?" It allows rounds and approves no text. This is loop 1, and its first round found wording only. | 8f4f4b8db9dd | 2026-12-27 | d0342d93 |
