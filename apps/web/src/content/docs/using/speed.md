---
title: Speed and limits
description: How fast a DNA store answers with 10 million datums, how it was measured, and what is known to be slow.
---

## What a program waits for

Each time is for one request through the [TypeScript client](/dna/using/programs/) and the service, on a store of 10 million datums (654 MB). 300 requests of each kind were asked, one after another.

| Request | Median | 99 of 100 within |
| --- | --- | --- |
| The state of a datum | 0.6 ms | 1.0 ms |
| What connects a datum, the first 100 | 0.7 ms | 1.2 ms |
| The 20 newest changes | 1.3 ms | 1.7 ms |
| The 100 newest messages of a thread, with their texts | 2.0 ms | 8.5 ms |

A [copy](/dna/using/copies/) of the whole store took 1 to 2 seconds. Meanwhile, no request waited longer than 112 ms, with a capture and a question sent every 100 ms.

## Larger questions

These were measured inside the store, without the service, after the file was read into memory.

| Question | Median | 99 of 100 within |
| --- | --- | --- |
| The state of a thing with 100 facts | 1.0 ms | 1.3 ms |
| 100 members of a set of 1 million, from anywhere in it | 1.8 ms | 2.4 ms |
| Three steps out, reaching 1,000 datums | 11 ms | 15 ms |
| Two steps out from anything, very popular things included | 0.05 ms | 126 ms |

## Writing

- One import wrote about 180,000 datums a second, 10 million in 55 seconds. Import in large captures: small ones slow down as the store grows.
- 32 processes, as agents run, captured 300 times a second between them for a minute, on the same store. All 18,000 captures were confirmed in time: half within 3.4 ms, 99 of 100 within 9 ms, and the slowest in 81 ms.

## Known limits

- **Things with very many facts are slow.** The state of one thing with 100,000 facts takes about 7 seconds. Ask for one field instead.
- **Going through very popular things is slow,** because everything they connect is looked at.
- **The first questions after a start read from the disk,** and can take 50 ms to half a second. The service reads the file ahead when it starts, which takes less than a second at this size.
- **A store larger than memory has not been measured.** The largest one measured held 16 million datums.
- **A store is more than one file.** The newest captures may be in the file ending in `-wal` beside the store. To copy or move a store, close what uses it, wait for the service to stop (it does so after an hour without use), then take every file whose name starts with the name of the store. If the `-wal` file is lost, what it held is lost, and DNA does not notice.
- **Linux only, so far.** DNA has not been tried on macOS or Windows.
- **Not on a shared drive.** DNA refuses a store on a network drive, and from WSL on a Windows drive such as `/mnt/c`, because programs on both sides could damage it.
- **How much at once.** A request holds at most 64 MiB. Without `most`, `changes` and `steps` give 1,000, and `recent`, `threads` and each part give 100. The answer says when there is more, except `changes`: ask again from its `point` until nothing comes.
- **One machine.** A store cannot be shared between machines yet.

## Measure it yourself

The machine was a Ryzen 9 5900XT with 32 GB of memory, under WSL2, with other work running, on 2026-12-22. The data is made up, and the same each time.

```sh
cd packages/dna
cargo bench --bench scale -- load /path/to/empty-folder 10000000
cargo bench --bench scale -- ask /path/to/empty-folder
cargo bench --bench scale -- burst /path/to/empty-folder
```
