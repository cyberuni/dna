# Verdicts: lists

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Found | Limit | Closing | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 0, 1, 4, 1, 1 | [case] J279 R903: the order that the offers give for several items with a place | claude-sonnet-5-6 | Each option and each table of a list can be told by itself.<br>What a refusal offers for several items can always give the order that was typed. | Read, not run: J260 is an end that a later removal undid, and J270 to J272 are an --add together with a place, with a name of several, and with an item that is not seen. Each came from two rules that meet, so each is now said where they meet, by pointing to the other rule.<br>Read, not run: J270, J276, and J279 are three gaps in one sentence of R903, each about the order of several items with a place. The sentence is cut: a place is kept only for one item, and nothing is promised of the order of several. | [case] J260 R1313: whether an end that was undone, such as a removal that was itself removed, still gives a row; [case] J270 R903, R1365: --add with a place of an item that is on the list already; [case] J271 R1367: --add of a name of several of which one is on the list; [case] J272 R1365: a place beside an item that the view does not show; [case] J273 R900, commands#R581: whether --cursor is offered with --without; [case] J276 R903: in which order the offers of a place are run; [case] J279 R903: the order that the offers give for several items with a place | 6 (default) |  |  | 07fa64ac825e | 2026-12-28 | 687d9d99 |
