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
| README.md | 2, 2, 1 | J8, R1181 with R1180 and capture#R1141: whether view remove of the view that always stays is refused as such or as no-view when no other view includes anybody, and what view show offers there (contradiction) | claude-sonnet-5-6 | A list of cases can say what `view show` offers. | Two rounds in a row found a case that the list left undecided (J4 to J7). R1180 and R1181 now say the principle first: only what would succeed is offered, with the view that it runs in. Tests run each offered command in the stores that the judge named. The rethink follows the rule of the owner in https://github.com/cyberuni/dna/pull/174#issuecomment-8121941576 (Q152): "I think we should apply the 2-fail -> rethink approach? And you can loop that a few times (e.g. 6 times)?" It allows rounds and approves no text. Loop 2 of at most 6. | https://github.com/cyberuni/dna/pull/174#issuecomment-8121941576 (Q152): "I think we should apply the 2-fail -> rethink approach? And you can loop that a few times (e.g. 6 times)?" It allows rounds and approves no text. This is loop 1, and its first round found wording only. | 9cee310ccb64 | 2026-12-27 | 98f8eecd |
