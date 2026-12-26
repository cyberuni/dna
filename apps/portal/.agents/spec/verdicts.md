# Verdicts: spec

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| spec.md | 19, 6 | C3,C5 line 461 R56: says a box offers things while typing, but no criterion says which box or what (F17 not gone); C7 lines 384 R26, 411 R95: a list is a thing, so R26 says it can be brought back and R95 says the portal cannot; C6,C5 line 420 R41: 'the first view they see' names no order, and nothing covers seeing no view at all; C7 lines 60 K1, 347 R8: a note's longer text is stated twice; C7,C6 lines 260, 327, 506: UC9 claims no extensions though a read can fail; R93 cites only the builder's use case; C6,C5 line 506 R93: does not fit a change that got no answer, which may or may not be recorded | claude-opus-5-6 | The fixes assumed that adding the one line a finding asks for closes it without opening another. | If that were so, round 2 findings would lie on text the round 1 fixes left alone; five of the six (F20 to F24) lie on behavior those fixes added, so each new behavior is now written with all its paths (done, refused, no answer, nothing to show) and checked against every use case it touches, or cut. | turn in the pod session on 2026-12-25, after Q63 (another round of checks) and Q64 were asked: "It's okay, keep the portal simple. We will try to enhance it later on." | 7133a9d3b454 | 2026-12-25 | c486845 |
