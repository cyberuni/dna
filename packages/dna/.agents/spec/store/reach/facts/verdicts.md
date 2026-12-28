# Verdicts: facts

| Criterion | Verdict | Judged | Date | Commit | Reason | Inputs |
| --- | --- | --- | --- | --- | --- | --- |

## Review rounds

| Spec | Findings | Left | Judge | Assumption | Showed | Found | Limit | Closing | Council | Graded | Date | Commit |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| README.md | 0, 0, 1, 0, 4, 0, 1 | [case] J244 R1281 against datums#R1175: "only a command that reads the field is offered for `type`" and the note of an erase in dna:type | claude-sonnet-5-6 | Each kind of command and of field needs its own word on what is offered. | The reason alone decides every case that the failed rounds found: a field that holds a value is one like any other, and dna:type takes no new fact, so only what records there is never offered. The erase of an old fact in dna:type is then offered, in a store of 0.1.0. | [case] J250 R1281: type and by are told by two rules; [case] J240 R1281: a done fact add in a field of the person that held a value could offer itself again as typed; [case] J241 R1281: fact remove of a field of the person that holds a value: whether fact show of the word is offered; [case] J242 R1281: "held a value before the command" can mean a value that was removed long ago; [case] J243 R1281: type, when the thing holds a value both in the field of the person and in dna:type; [case] J244 R1281 against datums#R1175: "only a command that reads the field is offered for `type`" and the note of an erase in dna:type | 6 (default) |  |  | 5243bc68fb5b | 2026-12-28 | 15b936b9 |
