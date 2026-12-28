# Verdicts: reach

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Readiness

| Spec | Sections | Statements | Judge | Date | Commit | Inputs |
| --- | --- | --- | --- | --- | --- | --- |
| README.md | all |  | claude-sonnet-5-6; findings left: Q201, Q202, Q203; accepted by the Council: https://github.com/cyberuni/dna/pull/179#issuecomment-8140973613 | 2026-12-27 | 2b317d0d | README.md@d80f3424e9ba |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Found | Sorted | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 8, 3, 4 | [outcome] J212 R1281 against R885, R888 and R1045, for name= and text= typed without the prefix; [outcome] J213 R1281: the word is named only when the store has a fact in its field; [outcome] J214 R1281: an offer makes a second thing or a second value; [outcome] J215 R1281: after a removal, the offer removes from the field of the word | claude-sonnet-5-6 | An offer may choose a view for the person when it leaves out what is dangerous, command by command. | J201, J209, and J210 are one fault, met with another command each time: datum erase, then fact remove and set move, then DNA_VIEW. So a list of dangerous commands does not end. With one rule for each command (R1183), no offer picks among several views. | J201 R1183 offers datum erase Tom --yes --view main when no view is named; J202 R1285: datum remove crew and datum erase crew take the view Crew; J203 R1242: the view Crew was removed and a note crew is there, so datum erase Crew --yes erases the note; J204 R886 looks for an alias in every view, R985 and R1004 in the one in use; J205 R882 lost what R897 lets view add --by take; J206 R1180 shows a removed view by its name, R1185 refuses it; J207 R1257: view add with names stopped between the view and the names; J208 R1177, R883: DNA_VIEW names a removed view for init; J209 R1183: with no view in use, an offer picks the view that was set up first, also for fact remove, alias remove and set move; J210 R1183: the offer that sets DNA_VIEW picks the view that was set up first; J211 R1285: for a view that was removed already, datum remove offers a command that is refused; [outcome] J212 R1281 against R885, R888 and R1045, for name= and text= typed without the prefix; [outcome] J213 R1281: the word is named only when the store has a fact in its field; [outcome] J214 R1281: an offer makes a second thing or a second value; [outcome] J215 R1281: after a removal, the offer removes from the field of the word | outcome, outcome, outcome, outcome, outcome, outcome, outcome, outcome, outcome, outcome, outcome |  | f8aa6f973d20 | 2026-12-28 | b6cf1c9b |
