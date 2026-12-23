# Store fit, general databases: changes

## 2026-12-22

- Changed: first pass. 39 evidence entries, ten of them from local tests, one of those a failed run kept for the record. Findings F1 to F9.
- Why: the owner wants a working DNA product, and the choice of engine and language rests on this.
- Material conclusion change: yes (new topic).
- Trigger: the store-fit brief of December 2026.
- Differs from earlier topics: dna-as-system F10 set redb aside for lacking a Node binding. redb 4.5.0 (2026-11-05) added multi-process writing, so it is now the key-value fallback for a Rust build.

## 2026-12-22: durable writes measured

- Added E040, the first figures on a real disk. The earlier runs used memory-backed storage.
- Added rule 5 to the verdict. The engine did not change. How processes share it did.

## 2026-12-22: the language is Rust

- Changed: the verdict on the language, from TypeScript to Rust. F9, the confidence and the recheck triggers follow. The measurements and the engine did not change.
- Why: the first verdict said to choose Rust if users without Node matter. The owner said that DNA must run without Node.
- Material conclusion change: yes, for the language.
- Trigger: the owner's answer, recorded as D38 in the decision log. No new evidence.
