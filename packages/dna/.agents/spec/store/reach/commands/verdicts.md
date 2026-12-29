# Verdicts: commands

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Found | Limit | Closing | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 5, 1, 0, 0, 1, 0, 1, 1 | [case] J266 R1318: whether every fault of the typed command is told, or only the first of each mended form that was tried | claude-sonnet-5-6 | An offer can work around a wrong DNA_VIEW by naming a view. | J234: --view does not mean the same for each command, so the workaround changed what the step did. The setting is put right first now, and nothing is worked around (R583). | [case] J137 store#R1277 with commands#R588: whether dna_log:erasures is shown by dna alone, or only by view list; [case] J230 R1314: with no view in use, the set show that is offered names no view and is refused; [case] J231 commands#R1314 with views#R1180: of a removed view, whether the way to bring it back is offered, or the way to look into it, or both; [case] J232 R584: with a DNA_VIEW that does not exist, what a group typed alone offers is refused; [case] J233 R883: whether a command with --all is refused for a wrong DNA_VIEW; [case] J234 R583: with a wrong DNA_VIEW, dna view offers view add with --view, which makes the new view a part of that one; [case] J247 R1282 with fields#R1337: whether field change finds a field only in the view in use; [case] J265 R583: whether a step that does something by itself, such as datum add of the missing name, is offered when it settles only one part of what is wrong; [case] J266 R1318: whether every fault of the typed command is told, or only the first of each mended form that was tried | 6 (default) |  |  | dc5e1f5c3286 | 2026-12-28 | 38a891d5 |
