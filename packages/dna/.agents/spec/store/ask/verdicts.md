# Verdicts: ask

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Readiness

| Spec | Sections | Statements | Judge | Date | Commit | Inputs |
| --- | --- | --- | --- | --- | --- | --- |
| README.md | all |  | claude-sonnet-5-6 | 2026-12-27 | b7ed011b | README.md@0e57718994a0 |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Found | Limit | Closing | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 2, 1, 2, 0, 0, 1, 1, 0, 1 | [case] J147 R1344: whether a fact that follows one that is passed over, and that followed nothing itself, keeps its line | claude-sonnet-5-6 | One sentence in R239 can say for each question, also for one that follows several connections, what the filter by who recorded it leaves.<br>A condition needs words of its own for when a content fits. | Read, not run, against a network with two ways of the same length from Ann to one datum, one with a last step by Hanna and one with a last step by Ada: R239 gives no answer, and does not say either whether the way is shown whole. So it does not hold for such a question.<br>J139: a search has that rule already (R1062), and R294 points to it now. The rounds before this one belong to other work, the switch. The limit of six (Q180) is for each piece of work. | J124 R239: the ways in which a thing is found are a closed list, and a name or an alias is not in it; J125 R239: whether what became of a thing that is given is told when somebody else did it is not said; J126 R239: for a question that follows several steps, which step has to be recorded by one of these people is not said; [outcome] J127 R239 with R263: of several shortest ways to a datum, it is not said which one's last step decides whether the datum stays; [outcome] J128 R239 with R263: whether the way to a datum is shown whole or filtered is not said; [case] J139 R294: whether a content in a condition fits as in a search, such as 2 and 2.0, or only when it is the same; [case] J140 R294: what a condition that names a content and no field leaves out; [case] J251 R1330 with facts#R1281: dna:by holds links, and the offer for by=Ben has a text; [case] J147 R1344: whether a fact that follows one that is passed over, and that followed nothing itself, keeps its line | 6 (default) | 1 | Q180, https://github.com/cyberuni/dna/issues/161#issuecomment-8135669063 | 1890a7d072c6 | 2026-12-28 | ad1139aa |
