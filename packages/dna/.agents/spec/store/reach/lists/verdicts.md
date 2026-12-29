# Verdicts: lists

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Found | Limit | Closing | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 0, 1, 4 | [case] J270 R903, R1365: --add with a place of an item that is on the list already; [case] J271 R1367: --add of a name of several of which one is on the list; [case] J272 R1365: a place beside an item that the view does not show; [case] J273 R900, commands#R581: whether --cursor is offered with --without | claude-sonnet-5-6 | Each option and each table of a list can be told by itself. | Read, not run: J260 is an end that a later removal undid, and J270 to J272 are an --add together with a place, with a name of several, and with an item that is not seen. Each came from two rules that meet, so each is now said where they meet, by pointing to the other rule. | [case] J260 R1313: whether an end that was undone, such as a removal that was itself removed, still gives a row; [case] J270 R903, R1365: --add with a place of an item that is on the list already; [case] J271 R1367: --add of a name of several of which one is on the list; [case] J272 R1365: a place beside an item that the view does not show; [case] J273 R900, commands#R581: whether --cursor is offered with --without | 6 (default) |  |  | e9735d74da58 | 2026-12-28 | 125727d2 |
