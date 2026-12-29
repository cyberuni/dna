# How the core is built

Draft, 2026-12-22. The [specification](../../../spec.md) says what DNA means, and the specs under `.agents/spec/` say what it must
do. This page says how. It is the agent's design and can change while the core is built.

## Shape

One Rust crate at `packages/dna`, giving a library and one program, `dna`. Folders are named for what DNA does:

| Folder | What it holds |
| --- | --- |
| `datum/` | The model: identity, content, connections, the starting vocabulary. Depends on nothing. |
| `capture/` | Capture, correct, edit |
| `ask/` | State, sets, aliases, what connects a datum, several steps out, search |
| `follow/` | The change feed |
| `forget/` | Erase and drop |
| `check/` | What a check of a store found to be wrong |
| `copy/` | The record of a copy, and which copies may still hold what was erased |
| `sqlite/`, `memory/` | The two adapters |
| `api/` | The one set of requests that every way in carries |
| `install/` | The installed program: where its versions are, `dna update`, and what the install command leaves to the program |
| `service/`, `cli/`, `agents/`, `browse/` | Ways in: the local service, the command line, the endpoint for agents over MCP, and the dashboard. They translate and hold no rules. |

`store.rs` is the port that both adapters provide. Capability folders depend on `datum/` and on the port for asking. Capturing reads what is there
through `ask/`, and forgetting uses both. Adapters depend on capabilities, never the reverse. `service/` opens the SQLite adapter, and `cli/` starts
the rest. A test reads the imports, and fails on one that points the wrong way and on a folder it does not know.

## Asking is a pure function

`ask/` reads through a port that finds datums: by identity, by what they are attached to, by alias, and by their place in a set or in time.
It holds every rule of the five steps. An adapter never decides whether a datum counts. Each question is tested two ways (D40): through
the indexes of SQLite, and by the in-memory adapter, which scans everything. The finding and ordering are written twice, so it is the tests
that show both agree.

The rule by which a field is read comes from the schema of the view, and `ask/schema.rs` is the only place that gives it. A field for which the schema
names none has a rule by default: `every` for `mentions` (D119) and `awaits` (D120), and `current` for all others.

## Identity

There are two kinds of identity (D117). One is a **word of the starting vocabulary**. The other is **minted: the store's own random ID and a number that
only goes up**. The numbers begin at 1, and none is ever reused, also after a drop.

- In the code, `Id` is one private number of 8 bytes, and `kind()` tells which of the two it is. A question can look up very many identities, and an enum takes
  16 bytes and more time (D117): going through every kept answer of a store of 1.4 million datums took 15 to 18% longer with one. Every word comes before every minted identity, because it was there first, so identities compare in recorded
  order. Only the vocabulary can make a word, so no number that a request or a file gives becomes one that DNA does not know.
- Inside a file, a datum is one signed 64-bit number, which keeps the indexes small. A minted identity is its number. A word is below 0: the word with
  the number 1 is -1. So both kinds can grow without end, and there is no border between them to choose or to run into. `sqlite/stored.rs` is the only place that
  turns one into the other. Below 0 the words lie the other way round, so a query that lists words has them sorted by identity afterwards.
- Outside, both parts are written, so datums from two stores never collide.
- A word is written as the word, such as `subject`, with no store ID, because it is the same in every store. The number of a word is seen only in the file. It
  never changes, and a new word gets a number that none had.
- A copy that DNA makes draws a store ID of its own when it is first opened (D70). The file lists each store ID with the first number it goes with, so an
  identity from before the copy reads the same in both.
- Weakness: a file that somebody duplicates by hand, after it was first opened, mints the same identities twice when both are written to.
- Alternative: a random 128-bit ID for each datum. Rejected because every index entry holds several of them.

## Storage

- **`datum`**: number, content, and its connections packed inside the row. A datum never changes, so its connections can live in it. At 1 million
  datums this took about a third less space, and following connections was about 3 times faster, than a separate table.
- **`attached`**: for each connection, what it points at, the role, the field, and the datum that points. This index answers "what is
  attached to this?"
  A second index, `derivation`, holds only the entries in the role `derived_from`. SQLite is told to choose its way once for each question, and not again for
  each role, so a question that needs that index writes the role out.
  The field is the one that the pointing datum names. So one field of a thing is found without reading its other facts. 0 stands there for no field, and the
  lowest number there is for several. No datum has either.
  More indexes hold a part of the table `datum`: `alone` what connects nothing, and `loose` what connects something and is no plain fact, membership, alias or
  merge. The newest things and notes are found in these two. `longer` holds each membership, alias and merge that connects more than its two. The few notes
  among the many facts, memberships and recordings that connect a person or a set are found in `loose` and `longer`.
  `named` holds the names, and `called` the texts of the aliases (D149).
  `stating` holds each fact by its field and its value, and `stating_beyond` those whose text has letters beyond ASCII. A search by `field=value` uses them (D150). `amounting` holds the numbers in any field, but for places in a set.
- **`recording`**: who, when, from where, why and in which view, for a run of datums. The change feed is this table in order (D49).
- **`brought`**: for each view and each thing, the entries that can bring the thing into the view (D181). A row is written with its entry and never changed.
  Whether the entry still stands is asked when somebody asks. A mark tells a row that holds only for a question about history. **`brought_other`** is the way back
  from a thing to its views. A replacement has rows in the views of what it replaced too. No answer reads these two yet. What will read them is under [What is in a view](#what-is-in-a-view). They hold no row for a word, and none that says that a recording is in its own view.
- **`view_name`** finds a view by its name. It has one row for each entry that makes something a view.
- **`named_field`** holds each datum that some datum makes a field: a fact in it, a rule by which it is read, or an alias that begins with `field:`. Whether it is still one is asked when
  somebody asks. The index `recorder` finds the recordings of one person, for a search in `dna:by`.
- **`alias`** finds a datum by a text, also a recording by its time, **`place`** finds members by their order, **`newest`** finds the sets in which something
  was said by their newest member (D90), **`erasing`** holds
  what is not yet gone from every file, and **`mark`** holds the store's own ID.
- A recording covers a run of numbers, because a capture is written in one go. It is read back as connected to each of them.
  A capture can be very large, so a question that wants only the recording never goes through the run. What does go through a long one first looks whether it can
  be real, in a few steps however long it is, because damage can make a recording name any number.

The file has a **form**, a number that rises when an older DNA would read a store wrongly or not at all: the tables change (D127), or a new word is added, because an older program cannot read a store that holds a word it does not know. It is 9 since D276, with the word `dna:description` and the list of the fields. It was 8 since a view is what is seen, and no more a list of authors. It was 7 since D181, which added the word `recorded in view`, the view of a recording, the two tables of what is brought into a view, and the names of the views. It was 6 since D147, with the words `added_beside` and `removes`. The first release wrote 5. A store of a later form is refused, and so is one of the forms 1 to 3.
Only a DNA from before the first release wrote the forms 1 to 4. A store of form 4, or of one that a release wrote, is given the newest one when it is opened (D138). All of that is one transaction, so a store is raised whole or stays as it was.
So a unit test plays the later DNA, and nothing can show yet that a service keeps such a store in its list (D115).

One process, the service, owns the file (D32). It gathers waiting captures into one flush, and confirms each only after it (D33).
Its first capture folds the log into the file, for which nobody of the process may read. So a question that is running then is broken off by SQLite's progress
handler, and nothing that it found is told. It is asked again from the beginning (copy#R1116). That is done once. A capture that only met another program's read did not do it, so the next one still can.


## Copying a store

1. The place is noted in the table `copying`. An empty file that only the user can read is made beside the place, as `<place>.copying-<token>`, and
   `<place>.copying` is linked to it. That link can exist only once, so no two copies are made at one place, also by different stores.
2. The copy is recorded, and a second connection holds on to the store as it is at that moment. Captures go on.
3. Another thread writes the pages through SQLite's backup interface. In the copy it then empties the notes, and leaves the store ID blank.
4. A hard link gives the file its own name. That is one step, and it fails when anything is there.
5. The first two names and the note are removed.

After a crash the note is still there. The number of names the file has tells whether step 4 happened. If not, the files are removed and the record
is withdrawn, before the next request is answered. A drive without hard links is refused.

A copy with a blank store ID was never opened, so a log beside it belongs to some earlier store, and DNA refuses to open it. A copy that was opened has
a store ID of its own. A service writes the ID of its store into its door, and takes the door down only when its log is empty. The door also tells the store file and the log
themselves, by the number that the drive gave each and the moment when it was made, because an older backup has the same ID. So when a door was left, the
log of that service is still there, and another store is, DNA refuses this too. A log that came with its store is another file, and is opened. Where the
files cannot be told apart, as on Windows or in a folder that was put back from a backup, only the ID counts. DNA cannot tell without a door, such as when
a person removed it, nor when an older backup was written into the store file itself, as `cp` does. SQLite would then mix the two.

The service compares the file at its place with the one it opened, before each request and after each change. When another one is there, it leaves, so
that the next service opens the new file. Every service empties its log into the file it has open as the last thing it does, whatever ends it and
whatever is at the place by then. So a copy can also be put there after the service ended.

## Loading many datums

Small batches slow down as the store grows, because each one rewrites pages all over the `attached` index. Measured on 2026-12-22 on
the real disk (SQLite through rusqlite 0.44, random data, one run each, other work running, loads not flushed at each commit):

| Datums in each batch | Loaded in 60 s | Speed at the end |
| --- | --- | --- |
| 20,000 | 5 to 6 million, under three cache settings | 38,000 to 58,000 a second |
| 1,000,000 | 16 million | about 190,000 a second |

At 16 million datums (1 GB), everything about a thing took 0.03 ms (p99 0.08), and three steps out took 0.26 ms (p99 0.8), reaching
23 things on average. So an import uses large batches. Everyday captures are small and far below these rates. Not measured yet: 100
million datums, and a file larger than memory.

## Speed of questions

Measured on 2026-12-22 with `benches/scale.rs`, on a Ryzen 9 5900XT under WSL2 with other work running: 10 million datums (0.67 GB) with a few very popular
things, one person who recorded everything, and one field used by 1.3 million facts. 300 questions of each kind, p99 in ms:

| Question | First questions, from disk | After reading ahead |
| --- | --- | --- |
| A thing with 100 facts (R230) | 57 | 1.4 |
| A thread of 100 messages (R251) | 57 | 2.6 |
| Three steps out, reaching 1,000 (R268) | 401 | 15 |
| One field of a thing with 100,000 facts | 112 | 4.3 |
| What connects that person, or that field, and a thing | 4.3 | 0.2 |
| Two steps out from any thing | 411 | 158 |

- **A question that finds its datums on the disk misses the goal of 50 ms.** Each datum is on a page of its own, and three steps
  need thousands of pages. So the service reads the whole file once when it starts, which took 0.3 s, and the system keeps it in memory. A file larger
  than memory would meet the disk again.
- **A question with `without` looks at each member until enough are left.** What is unread at the end of a set of 1 million takes 3 ms, and
  the same set with every member left out took 26 s, on one of the four connections that answer questions. A part that ends early and says
  that there is more would bound it, and needs a change to ask#R294.
- **Whether a kept answer still stands** (derive#R828), with 10 things of 100 facts as its sources, took 12 to 13 ms at the median and 15 to 20 ms at p99, after
  reading ahead. Straight from the disk, 99 of 100 took up to 89 ms. What a thing with 100 facts reaches took 35 ms, and what the most popular thing reaches 0.6 to 1.5 s, because each fact it could have ended is looked at. Going through all 300 such answers took 1.2 s, so a part of 1,000 can take some seconds. The moments of one question share what they read from the store,
  because a datum and what connects it are the same at each. Without that, it took 4.6 s.
- **A walk through a very popular thing is slow,** because every datum it connects is looked at before the nearest can be told.
- **A question runs inside one view of the store,** as the service does it. Without that, SQLite takes and gives back its locks for each datum, and three
  steps took about 4 times as long.
- **Through the service and the TypeScript client,** a question at this size took 0.6 to 2 ms at the median, and at most 8.5 ms at p99. The site's page on
  speed has the figures, measured again on 2026-12-22.
- **As a store grows** from 2 to 30 million datums (2.1 GB), the median of a thing with 100 facts went from 0.7 to 1.2 ms, a thread of 100
  messages from 1.4 to 1.9, and three steps from 9.5 to 12.3. The most popular thing took 0.9 s at 30 million, and over 15 s
  from the disk. Loading 30 million took 251 s, so large batches slow down too: 120,000 a second on average.
- **Captures:** at this size, 300 a second for 60 seconds were all confirmed in time (R4), from 32 agent endpoints through the service (p50 3.4 ms, p99 8.7 ms), and
  straight to the store with 1, 8 or 32 in each flush. With nothing to wait for, the store
  confirmed 537, 3,525 and 9,664 a second.

## What is in a view

`ask/inside.rs` defines what is in a view. `ask/within.rs` finds the same quickly, for one question. No answer of DNA uses it before the switch (K61).

1. **What the view leads to.** From the view it goes through what each view includes, and gathers the views, the lists, and what each of them takes out. A view can be a list too, and what is on it is among its own links (K67). This is done once for a question.
2. **What is taken out.** For a thing that some of the views take out, each view drops its links to and from what it takes out, and those that no longer hang on it (K70). Views can include each other, so this is repeated until nothing changes. It is done once for all things that the same views take out. When no view takes anything out, it is left out.
3. **From a thing.** The store gives the entries that can bring it into a view, in growing parts, and which views know it. The first entry that holds ends the search.
4. **From the view.** The store gives what was brought into each view, the newest first. It goes from one thing to the next in the index, so a thing with 5,000 entries costs one step. The streams are merged, and each thing is then asked as in 3.
5. **What is seen.** A few steps from a saying to its keys mostly tell it. Only a chain that is longer, or goes in a circle, is worked out as a whole.

A question about a time or a story has one reader for the dates and one for each scope that it names, because a membership of a story holds on the timeline of that story. `Reader::inside` chooses the date at which all is read that has no scope: the one that the question names, or the present.

Measured on 2026-12-27 with `benches/views.rs`, on the machine of "Speed of questions", with 952,000 datums (106 MB), read ahead. The numbers are p50 / p99 in ms. The load was 6 to 10, with other work running.

| View | Reach | 100 things | Newest 30 | Newest 2,000 | Newest 10,000 | `status=open`, looking at 2,000 | The same, at 10,000 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Main | 0.02 / 0.05 | 0.73 / 0.94 | 0.54 / 0.70 | 11 / 14 | 50 / 55 | 23 / 26 | 170 / 177 |
| A channel | 0.02 / 0.07 | 0.67 / 0.80 | 0.18 / 0.35 | 0.97 / 1.20 | 0.96 / 1.03 | 3.85 / 4.34 | 3.85 / 4.46 |
| 5 channels, 4 levels | 0.14 / 0.28 | 0.75 / 0.92 | 0.33 / 0.42 | 6.08 / 6.71 | 6.19 / 6.87 | 22 / 28 | 22 / 25 |
| 100 channels | 1.48 / 1.60 | 2.22 / 2.38 | 2.02 / 2.83 | 18 / 19 | 66 / 71 | 46 / 50 | 247 / 261 |
| 100 channels, 21 taken out | 1.72 / 1.80 | 2.34 / 2.70 | 2.32 / 3.25 | 18 / 20 | 69 / 81 | 45 / 67 | 224 / 285 |
| 1,000 channels | 16 / 18 | 15 / 17 | 17 / 19 | 29 / 31 | 96 / 105 | 50 / 50 | 186 / 198 |
| A list of 10,000 | 0.02 / 0.02 | 16 / 18 | 15 / 17 | 27 / 33 | 78 / 82 | 51 / 57 | 215 / 373 |
| 100 views with that list | 3.34 / 3.85 | 17 / 18 | 19 / 20 | 32 / 39 | 90 / 102 | 53 / 57 | 231 / 246 |
| An earlier point | 1.50 / 1.63 | 2.07 / 2.23 | 2.25 / 2.43 | 38 / 42 | 74 / 81 | 19 / 34 | 101 / 109 |
| An earlier date | 1.47 / 1.64 | 2.07 / 2.27 | 1.92 / 2.15 | 19 / 20 | 72 / 92 | 51 / 86 | 269 / 418 |
| A scope | 1.69 / 2.16 | 2.32 / 2.62 | 2.27 / 2.66 | 19 / 26 | 74 / 129 | 49 / 51 | 229 / 259 |

The last three rows are for the view with 100 channels. A search by status looks at each thing in the view, the newest first.

- **The goal of 50 ms is met for the two questions of R1270 and R1271.** The hard shapes take 27 ms at most: a thing that was corrected 5,000 times 13 / 15, one with 5,000 entries that were removed at once 23 / 27, and one known in 1,000 views 1.5 / 1.6 in the view with 100 channels.
- **It is missed by what looks at many things.** The newest 10,000, and a search that looks at 10,000 things, take 50 to 270 ms. The newest 30 past 20,000 that were removed at once take 146 ms. So a search has to say where it stopped, and go on from there.
- **A long included list costs each question.** It is read whole. In a copy of a store with 7.3 million datums, a view with a list of a million members took 2 to 3 s, and one with the 49 next lists 0.5 s. All else in that store took 25 ms at most.
- **Four shapes are slower,** as the review measured them. A list of 10,000 of which a quarter was merged took 62 ms, half 165 ms, and one with every member replaced 363 ms. 10,000 things that were included one by one took 73 ms, and as many taken out 107 ms. A chain of 800 views with 100 takings out took 157 ms.
- **An entry costs the same in a view as in none:** 3.0 ms for a thing with three facts, with the flush to disk.
- **The size:** the two tables of what is brought into a view take 27 of 106 MB here. When all recordings of that store with 7.3 million datums were given a view, it grew from 856 to 1,171 MB.

## Tests

- The criteria of asking and capturing are tested by name against the in-memory adapter. Random histories then compare every answer of both adapters.
- Random networks and random questions are answered by SQLite's indexes and by the in-memory adapter, which scans. Both must agree.
- Uses U1 to U4 each have a test that reads as the use does. U5 is covered by the criteria of asking.
- The same random histories check staleness: whatever a change made stale is found by asking what the change reached, and an earlier point gives the report that was given then.
- Crash tests stop the process during a capture, and then check that each is held whole or not at all. They do not test a loss of power.
- **Nothing has run on Windows yet** (Q40). A release runs every test on macOS, with an Intel and an Apple processor, before it is offered (D114). Pull requests and the merge queue are tested on Linux only (D134, D137). `main` is tested on macOS each night (D135).
- **A deleted `-wal` file is not noticed** (Q41). It holds the newest captures until SQLite folds them into the store.

## Installing, updating and releasing

An install and an update share `install/` (D115). What they must do is in the spec [install](../.agents/spec/store/install/README.md).

- **The script** is `apps/web/public/install.sh`. It gets the program, checks it, runs it once, and then asks it to put itself in place with `dna install-this`.
  Every later release must understand that request, because the site serves one script for all of them.
- **The newest version** is learned from where the address of the latest release leads, and not from the API of GitHub, which limits requests.
- **The lock** is `versions/.lock`. A store beside that folder has a lock of its own, and a store named `install` had the same one. The system frees the lock when an
  install or update is killed. The script takes it with `flock` before it looks for a version, and hands it to the program.
- **On macOS** `perl` does what `flock` does, `shasum` what `sha256sum` does, and `ps` and `lsof` tell what Linux tells in `/proc`. With neither `flock` nor `perl`, the
  program takes the lock later, so another install may first get a program for nothing, and is told that DNA is installed. A person whose shell runs under Rosetta gets the
  program for the Apple processor. The programs carry the signature that the linker makes, and none by Apple. That is enough for a program that curl brought, and likely
  not for one that a browser brought. No released program has shown this on a Mac yet.
- **A version is made ready in a folder among the versions,** because a person may keep stores beside that folder, where the usual store is. The version before is the
  newest of the older ones there, so nothing else has to be written down about it.
- **Whether a service gave a store a newer form** (install#R864) is read from the store itself. The cause for which a service failed does not count. A service is listed
  before it opens its store, and stays in the list when it gave the store a newer form or may have. A form that cannot be read counts as a newer one, because nothing shows
  that going back is safe.
- **Before DNA goes back,** a service that does not answer is killed, which loses nothing that was confirmed (R5). Only a process that runs the new version itself is
  killed, and not a shell or another program around it.
- **With the rights of another user** an install is refused, because with `sudo` everything would belong to root. In a container the home can belong to another user on
  purpose, so the refusal also says to set HOME.
- **A log that belongs to another store** stops a service from starting (copy#R722). DNA does not move that log, because its store may be somewhere else and need it. In an
  update this counts as any other service that does not start, so DNA can go back for it.

A release is `.github/workflows/release.yml` (D114). Its tests run against the very file that is published. That is not the program of `pnpm test`, which is built for debugging,
and to which cargo adds parts that only tests need. Each file is built and tested on its own system and processor, and is then installed there with the install command. The machine that tested it writes
its checksum. The workflow looks before the build, and again after the yes, whether the environment `release` has a required reviewer and whether the version is newer than
every version that has a tag.

GitHub makes the tag in the same step that makes a release public, and the tag stays when that release is deleted. A release that was stopped before that step leaves only a
draft without a tag, so the same version can be released again, and the next run deletes the draft. A tag that someone made by hand also counts, and has to be deleted
before that version can be released.

To release a version:

1. In a pull request, raise the version in `packages/dna/Cargo.toml`. For 0.2.0 only, also make the switch of the site: in `.github/workflows/deploy-docs.yml`,
   under `root`, change `refs/heads/main` to `refs/heads/released-site`. The workflow `release` refuses to start without it.
   Also delete `apps/web/src/components/ReleaseNote.astro`, the note about 0.1.0, and in `apps/web/astro.config.mjs` its line and the comment above that line.
2. Once it is on `main`, start the workflow `release` there, and give the yes when it asks.
3. The workflow offers the version. Then it makes the branch `released-site` begin at the commit of that version, and publishes the site from it.

**While a release waits, merge nothing that changes `.github/workflows/`.** GitHub may refuse to let the workflow make a tag or move a branch when the commit of the release
differs from `main` there. Running the same job again then fails the same way. If `publish` was refused, start `release` again on the new `main`. If `site` was refused, use the
command below, with a login that may change workflow files.

If only the last job, `site`, fails, the version is offered all the same. Run that job again, or do what it does by hand, with the number of the version:

```sh
git fetch --tags && git push --force origin 'v0.2.0^{commit}:refs/heads/released-site' && gh workflow run deploy-docs.yml --ref released-site
```

**To mend a text of the released site** (D161), or its `install.sh`, mend it on `main` first, if it is wrong there too. Then begin a branch at `origin/released-site`, take
only that change over with `git cherry-pick`, and open a pull request into `released-site`. A branch that begins at `main` would publish pages about what is not released. Merging the pull request
publishes the site. The next release makes the branch begin anew, so a change that is only there ends then. The programs that people have installed keep their own pages.

## Ways in

There is one set of requests, `api/`, and every way in carries it: the service, the command line and the endpoint for agents. So the same
request gives the same outcome everywhere (R24), and each refusal has a fixed name that programs can test for (R23).

- **The service** is `dna serve`, and any command starts it when it is not running. It holds a lock beside the store file, so there is only ever
  one. It listens on this machine only, on a port the system picks. It writes the port and a random key into a file that only
  the same user can read. A request without the key is refused, so a web page cannot reach the store through the browser.
  Only this process has the files of the store open. Each start makes a new key of 256 random bits. The key travels in a header, never in
  a request line, where logs and other programs could see it.
- **A program and a service compare numbers, and not versions** (D107). The door tells what the service speaks and the lowest number of a
  program it works with. Each program compares them with its own, and only a service that is too old for it is replaced. `dna speaks` tells the same of the
  program itself. The numbers are in `service/program.rs`, and those of the client for TypeScript in `client/index.js`. Raise one only when what the two say to
  each other changes. The client for TypeScript gives its numbers to `dna door` in the environment, because a DNA from before the numbers ignores them there and
  would refuse an argument.
- **A service is started from the current program** (D106), and not from the file of the process that asks. A person controls it with `dna service`. Each one is listed
  in `~/.local/share/dna/services` while it runs, so that an update finds them all (D109). That folder does not follow `XDG_DATA_HOME`, because an update must
  find a service whatever the settings of the process that started it.
- **A service that makes a copy is asked to end again and again** (D113), and says yes or no each time. One from before the numbers cannot say that it makes a copy.
  So DNA looks at which files that process has open, and where the system does not tell, it asks for `--now`.
- **An install and an update share `install/`** (D115). The site serves `apps/web/public/install.sh`, which gets the first program and has it put itself in place.
  `dna update` gets the next one. Both check it, run it once, and move it into its own folder. Only then does the link lead to it, in one step.
- **One thread writes.** It takes every capture that is waiting, writes them together, and confirms them after one flush. Other
  threads answer questions from their own connection, each from one unchanging view of the store.
- **The command line** starts the service if needed, sends one request, and prints the answer.
- **The endpoint for agents** is `dna mcp`. It speaks MCP over standard input and output, and passes requests to the service.
- **The dashboard** is served by the service. It uses the same requests as everyone else.
  It lives in `browse/` as plain files that are part of the program. Each part of a page is shown when its answer comes. Every
  text of the store is put into the page as text, never as HTML, and the page may load nothing but its own files.

On 10 million datums, a view shows its first part in 11 to 60 ms at the median, also a thread of 1 million messages. Measured on 2026-12-22 in a real
browser. **Known limit:** the state of one thing with 100,000 facts takes about 7 seconds. The page shows the rest meanwhile. Four
threads answer questions, so several such questions at once make others wait.

In a request, a datum is named by its identity, such as `7f3k9m2q/1042`. The starting vocabulary is named by its words, such as `subject`.
A datum made in the same capture is named by a key the caller chooses, such as `#message`.
