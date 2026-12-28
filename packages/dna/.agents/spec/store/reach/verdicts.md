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
| README.md | 8 | J201 R1183 offers datum erase Tom --yes --view main when no view is named; J202 R1285: datum remove crew and datum erase crew take the view Crew; J203 R1242: the view Crew was removed and a note crew is there, so datum erase Crew --yes erases the note; J204 R886 looks for an alias in every view, R985 and R1004 in the one in use; J205 R882 lost what R897 lets view add --by take; J206 R1180 shows a removed view by its name, R1185 refuses it; J207 R1257: view add with names stopped between the view and the names; J208 R1177, R883: DNA_VIEW names a removed view for init | claude-sonnet-5-6 |  |  | J201 R1183 offers datum erase Tom --yes --view main when no view is named; J202 R1285: datum remove crew and datum erase crew take the view Crew; J203 R1242: the view Crew was removed and a note crew is there, so datum erase Crew --yes erases the note; J204 R886 looks for an alias in every view, R985 and R1004 in the one in use; J205 R882 lost what R897 lets view add --by take; J206 R1180 shows a removed view by its name, R1185 refuses it; J207 R1257: view add with names stopped between the view and the names; J208 R1177, R883: DNA_VIEW names a removed view for init |  |  | cf2d2dd57d91 | 2026-12-28 | fa4ea591 |
