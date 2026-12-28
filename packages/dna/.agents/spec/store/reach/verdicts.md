# Verdicts: reach

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Readiness

| Spec | Sections | Statements | Judge | Date | Commit | Inputs |
| --- | --- | --- | --- | --- | --- | --- |
| README.md | all |  | claude-sonnet-5-6; findings left: Q201, Q202, Q203; accepted by the Council: https://github.com/cyberuni/dna/pull/179#issuecomment-8140973613 | 2026-12-27 | 2b317d0d | README.md@d80f3424e9ba |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Found | Limit | Closing | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 1, 0, 5, 2 | [case] J227 R983 with R1281: for fact remove Tom name, R983 offers fact remove Tom dna:name, which strips the name, and R1281 forbids it; [case] J228 R1281 with R890: for fact add m1 mentions=@Ben with one fact in dna:mentions, the offer is fact add or fact change, which would replace the earlier mention | claude-sonnet-5-6 | Each statement that refuses a text given as a field can say itself what is offered in its place. | Read, not run, against fact remove Tom name and fact add m1 mentions=@Ben: R983, R890 and R1281 offer different commands for one text, and two of those lose what the word held. One statement has to say it, by kind of command. | J221 R1281: after fact correct was done, the offer is fact change; [case] J222 R1031 with R890: fact change with a name that does not fit offers itself with the new name, which is refused when the thing holds nothing there; [case] J223 R1031 with R983: the old name of a word, such as dealt with, is offered as a field of the person, so a message still waits; [case] J224 R1281 with store#R1294: fact change Tom dna:type=robot offers itself with type, which is refused when type holds nothing; [case] J225 R1281 with R890: whether the fact add in type is offered when the thing has a fact in dna:type; [case] J226 R1031 with R888: the identity of a datum that the store holds, typed as a field, is refused as a name; [case] J227 R983 with R1281: for fact remove Tom name, R983 offers fact remove Tom dna:name, which strips the name, and R1281 forbids it; [case] J228 R1281 with R890: for fact add m1 mentions=@Ben with one fact in dna:mentions, the offer is fact add or fact change, which would replace the earlier mention | 6 (default) |  | Q180, https://github.com/cyberuni/dna/issues/161#issuecomment-8135669063 | 13e2ffceab6e | 2026-12-28 | 4690d570 |
