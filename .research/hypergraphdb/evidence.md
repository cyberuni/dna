# Evidence

Source code was read at commit 1252311d (2026-10-24). Nothing was built or run: Java and Docker are not installed here.

## Claim E01

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Iordanov 2010, sections 2 and 3
- URL: https://www.ime.usp.br/~jmstern/wp-content/uploads/2020/04/Iordanov00.pdf
- Type: paper

Notes:
- An atom is stored as an identity tuple: type, value, then ordered targets. A link can target a link.
- Incidence, type and value indexes are mandatory. The key-value store under them must support several ordered values per key.
- Values are immutable, but the value of an atom may be replaced.

## Claim E02

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Iordanov 2010, section 6 (querying)
- URL: https://www.ime.usp.br/~jmstern/wp-content/uploads/2020/04/Iordanov00.pdf
- Type: paper

Notes:
- Traversals are iterator APIs. Set queries are condition trees run as lazy joins over sorted ID sets, by zig-zag or merge.
- A pattern-matching query language was "currently a work in progress" in 2010. None is in the source read in 2026 (E03).

## Claim E03

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: AndToQuery, the conjunction planner
- URL: https://github.com/hypergraphdb/hypergraphdb/blob/1252311db6071745a5b5559a1fe4e91b0f3e1266/core/src/java/org/hypergraphdb/query/cond2qry/AndToQuery.java
- Type: source code

Notes:
- Sorts conditions into ordered and random access sets, orders them by expected size, intersects, then filters by predicates, cheapest first.
- It is a fixed rule with size estimates taken from indexes. It keeps no column statistics and does not search alternative join orders.
- Weak spot, read from code: when no indexed set exists, the loops that pick a base set never update their running maximum, so the last qualifying condition wins.

## Claim E04

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: PositionedIncidentToQuery
- URL: https://github.com/hypergraphdb/hypergraphdb/blob/1252311db6071745a5b5559a1fe4e91b0f3e1266/core/src/java/org/hypergraphdb/query/cond2qry/PositionedIncidentToQuery.java
- Type: source code

Notes:
- Lookup by position reads the whole incidence set and filters it. ByTargetIndexer is the indexed way, one index per link type and position.

## Claim E05

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: HyperGraph.removeTransaction and targetRemoved
- URL: https://github.com/hypergraphdb/hypergraphdb/blob/1252311db6071745a5b5559a1fe4e91b0f3e1266/core/src/java/org/hypergraphdb/HyperGraph.java#L1021
- Type: source code

Notes:
- Default: removing an atom removes every link pointing at it, recursively, and all instances if it is a type. The Javadoc warns this could empty the database.
- With keepIncidentLinks, the target is cut out of the link and later targets move down one position. Only the first matching position is removed.
- The veto event is sent once, in remove() at line 1000. The recursive removals call removeTransaction directly and skip the veto.

## Claim E06

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: HyperGraph.replaceTransaction
- URL: https://github.com/hypergraphdb/hypergraphdb/blob/1252311db6071745a5b5559a1fe4e91b0f3e1266/core/src/java/org/hypergraphdb/HyperGraph.java#L2022
- Type: source code

Notes:
- Releases the old value, stores the new one, swaps index entries, and overwrites the atom record under the same handle. Nothing keeps the old value.
- Links to the atom stay. A listener can refuse the replace (line 1251).

## Claim E07

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: PrimitiveTypeBase, value sharing
- URL: https://github.com/hypergraphdb/hypergraphdb/blob/1252311db6071745a5b5559a1fe4e91b0f3e1266/core/src/java/org/hypergraphdb/type/javaprimitive/PrimitiveTypeBase.java
- Type: source code

Notes:
- Equal primitive values share one stored record with a reference count. Two atoms with equal values stay distinct atoms.
- Release deletes the bytes only when the count reaches zero. An erase must account for this.

## Claim E08

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: BJEConfig, default storage settings
- URL: https://github.com/hypergraphdb/hypergraphdb/blob/1252311db6071745a5b5559a1fe4e91b0f3e1266/storage/bdb-je/src/java/org/hypergraphdb/storage/bje/BJEConfig.java#L63
- Type: source code

Notes:
- Serializable isolation, 100 ms lock timeout, durability WRITE_NO_SYNC.
- The code comment says JE "doesn't support proper snapshot isolation (MVCC)" and that with true isolation "throughput is terrible".

## Claim E09

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: HGTransaction.commit
- URL: https://github.com/hypergraphdb/hypergraphdb/blob/1252311db6071745a5b5559a1fe4e91b0f3e1266/core/src/java/org/hypergraphdb/transaction/HGTransaction.java#L215
- Type: source code

Notes:
- Commits validate the versions read, under one process-wide lock. A conflict aborts and the manager retries, by default without limit.
- This cache layer lives in one JVM. A second process would not see its versions (inferred from the code).

## Claim E10

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Oracle, JE Getting Started: Multiprocess Applications
- URL: https://docs.oracle.com/cd/E17277_02/html/GettingStartedGuide/multiprocess.html
- Type: official docs

Notes:
- "only one process may have an environment opened for write access at a time."
- A read-only process gets a snapshot and must reopen the environment to see new writes.
- Read through a fetch tool that summarises. The page is for an earlier JE version than 18.3.12.

## Claim E11

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Mailing list: ENV_LOCKED
- URL: https://groups.google.com/g/hypergraphdb/c/qPPSX7Lk_8o
- Type: mailing list

Notes:
- A user met the single-writer lock in 2012: "The environment cannot be locked for single writer access." Read in the thread title and search result only.

## Claim E12

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Dominguez-Sal et al. 2010, UPC report 45
- URL: https://www.ac.upc.edu/app/research-reports/html/RR/2010/45.pdf
- Type: benchmark

Notes:
- Independent. HPC Scalable Graph Analysis Benchmark. Two quad-core Xeon E5410 at 2.33 GHz, 11 GB RAM. Transactions off for HyperGraphDB. HyperGraphDB version not found in the text read.
- 1k nodes (scale 10): load 376.9 s against 19.30 s for Neo4j and 0.316 s for DEX. Betweenness 1.242 s against 0.393 s for Neo4j. Two hops 0.015 s. Size 26.0 MB against 0.6 MB.
- 32k and 1M nodes: load did not finish in 24 hours.

## Claim E13

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: De Abreu et al. 2013, COLD workshop
- URL: http://ceur-ws.org/Vol-1034/DeAbreuEtAl_COLD2013.pdf
- Type: benchmark

Notes:
- Independent. HyperGraphDB 1.2, Neo4j 1.9, DEX 4.8, RDF-3x 0.3.7. Sun Fire X4100 M2, two Opteron 2218, 16 GB RAM, CentOS 5.5, cold cache.
- Berlin10M did not load in 24 hours. Creation was slowest on the other five graphs. Adjacency took at least ten times as long as the other engines.
- Shortest path on DSJC.9: 155,730 ms against 14,436 for Neo4j and 4,865 for DEX. On graph summarization of DSJC.5 it was on par (1,047,470 ms against 1,134,155 for Neo4j).

## Claim E14

Date: 2026-12-22
Status: supports
Confidence: medium

Source:
- Label: Mailing list: Bulk loading performance (again)
- URL: https://groups.google.com/g/hypergraphdb/c/r4sGaIx-HaA
- Type: mailing list

Notes:
- User report, June 2013. i7-3840QM, 32 GB RAM, Windows 7. Default settings slowed sharply near 2.5M insertions. Tuned and with transactions off, the run was at edge 7,154,711 after 16 hours, 16.7 GB.
- The maintainer agreed that a drop after a few million atoms had been reported before for Berkeley DB Java Edition.

## Claim E15

Date: 2026-12-22
Status: supports
Confidence: medium

Source:
- Label: Mailing list: new Hypergraph(location) taking too long
- URL: https://groups.google.com/g/hypergraphdb/c/6zdJnhQisa4
- Type: mailing list

Notes:
- User report, September 2014, JE, hardware not given. 10 million edges took over 10 hours and about 16 GB, then opening the database hung. No resolution in the thread.

## Claim E16

Date: 2026-12-22
Status: contradicts
Confidence: medium

Source:
- Label: Mailing list: Memory size for large sized graphs
- URL: https://groups.google.com/g/hypergraphdb/c/aZrqnRObDiM
- Type: mailing list

Notes:
- Against the poor-scale reading. Alain Picard, January 2017: a production database of 6,149,268,203 entries and over 150 GB, on a private fork with LMDB.
- Entries are not atoms. No latency or hardware was given. The maintainer replied that he did not know it had got that far.

## Claim E17

Date: 2026-12-22
Status: mixed
Confidence: medium

Source:
- Label: Mailing list: Data import and performance
- URL: https://groups.google.com/g/hypergraphdb/c/ydksomH2daA
- Type: mailing list

Notes:
- Maintainer, 2015: "HGDB is not a “high performance” database, at this point at least", and "10s of millions of atoms work acceptably well for example".
- He loaded WordNet, 600k atoms, in 2 minutes, with sub-second traversals. The user had seen a few seconds. Hardware not given.

## Claim E18

Date: 2026-12-22
Status: mixed
Confidence: low

Source:
- Label: Mailing list: HyperGraph write performance
- URL: https://groups.google.com/g/hypergraphdb/c/7jh5uSg9xYo
- Type: mailing list

Notes:
- Maintainer, April 2010: 2,000 to 3,000 transactions per second on a 4-core machine with 8 GB. The workload was not given.
- The user lost a whole database after a crash with transactions switched off. The maintainer said that mode gives no protection. The user's low write rate came from a sleep in their own loop.

## Claim E19

Date: 2026-12-22
Status: supports
Confidence: medium

Source:
- Label: Mailing list: Multi-threading issue
- URL: https://groups.google.com/g/hypergraphdb/c/pAFO_XTFFDM
- Type: mailing list

Notes:
- August 2012, Berkeley DB native with MVCC. Six writer threads: commits went from 1 to 3 ms up to about 60 s, with as many as 50,000 retries. One writer thread took about a third of the time.
- This is the closest evidence to DNA's many-writer case.

## Claim E20

Date: 2026-12-22
Status: mixed
Confidence: high

Source:
- Label: Mailing list: Issue with abruptly killing application
- URL: https://groups.google.com/g/hypergraphdb/c/wCRNI7hc_0g
- Type: mailing list

Notes:
- Records could not be read after a hard kill. The reporter first blamed a checkpoint at startup, then found the fault in their own fork's handling of non-UUID handles.
- So this is not evidence of a HyperGraphDB corruption bug.

## Claim E21

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Commits of October 2026
- URL: https://github.com/hypergraphdb/hypergraphdb/commit/b8683ebe9f62809cb29aa87fcddf49e2b3cfc072
- Type: source code

Notes:
- JE 5.0.104 could invalidate the whole environment under concurrent writes when assertions are on. Moving to JE 18.3.12 fixes it. The upgrade is one way.
- After the upgrade TypingTxTests went from 3 to 62 minutes until retries got a random backoff. Hardware not given.
- The [next commit](https://github.com/hypergraphdb/hypergraphdb/commit/4f186c76f24502321ec375fc253c408a483fd87b) fixes incidence sets that could return a link incident to a different atom after repositioning. [Another](https://github.com/hypergraphdb/hypergraphdb/commit/7272d4e8da62467527415e1f1df863226030d05b) fixes backward intersections that missed results.

## Claim E22

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Open issues on replace, events and queries
- URL: https://github.com/hypergraphdb/hypergraphdb/issues
- Type: issue tracker

Notes:
- Read 2026-12-22 through the API: 79 of 133 issues are open. Four were filed since 2019.
- [#10](https://github.com/hypergraphdb/hypergraphdb/issues/10): updating an atom that holds the only hard reference to another deletes the other. [#55](https://github.com/hypergraphdb/hypergraphdb/issues/55): replacing a type nulled its instances.
- [#121](https://github.com/hypergraphdb/hypergraphdb/issues/121): events can fire before the top-level transaction commits. [#132](https://github.com/hypergraphdb/hypergraphdb/issues/132): the listener map can be corrupted. [#133](https://github.com/hypergraphdb/hypergraphdb/issues/133): a query compiled while its index is empty stays empty.
- Whether each still reproduces on master was not tested.

## Claim E23

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Repository history
- URL: https://github.com/hypergraphdb/hypergraphdb/commits/master
- Type: source code

Notes:
- Non-merge commits on master by year: 2015 137, 2016 40, 2017 3, 2018 10, 2019 11, 2020 6, 2021 20, 2022 0, 2023 38, 2024 6, 2025 0, 2026 4. Last commit 2026-10-24.
- One maintainer, Borislav Iordanov. 253 stars. No CI configuration in the tree.

## Claim E24

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Project Maven repository
- URL: https://hypergraphdb.org/maven/org/hypergraphdb/hgdb/maven-metadata.xml
- Type: package registry

Notes:
- Last release 1.3, tagged 2016-02-29. 1.4-SNAPSHOT was last built 2025-01-27. No 2.0 build is published, though master is 2.0-SNAPSHOT. Nothing on Maven Central.

## Claim E25

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Mailing list: Project Status and Futures?
- URL: https://groups.google.com/g/hypergraphdb/c/n3y8_ryQAxQ
- Type: mailing list

Notes:
- Maintainer, September 2021: "HyperGraphDB has been in slow maintenance mode for years already". He and some others use it in commercial production.
- Alain Picard uses a fork under Eclipse EMF/CDO, on libmdbx. The fork added branching, auditing and per-tenant encryption. None of it is in master, and no public copy was found.
- The maintainer also says being built on a key-value store costs performance "quite a bit", that a schema and formal model are needed, and that the Prolog module does not work with concurrent transactions.
- He says he led the team for the first version of Grakn, now TypeDB.

## Claim E26

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Replication status
- URL: https://groups.google.com/g/hypergraphdb/c/fBBVD_Rh_eA
- Type: mailing list

Notes:
- Paper section 7 describes an eventually consistent, peer to peer log. In June 2013 the maintainer said of replication: "nothing out of the box so far".
- The source still has a [Log class](https://github.com/hypergraphdb/hypergraphdb/blob/1252311db6071745a5b5559a1fe4e91b0f3e1266/p2p/src/java/org/hypergraphdb/peer/log/Log.java) with an empty purge() and an ordering check disabled by "&& false". The module runs over XMPP with Smack 3.1.0.

## Claim E27

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Licence
- URL: https://github.com/hypergraphdb/hypergraphdb/issues/131
- Type: issue tracker

Notes:
- Apache 2.0 since 2018-01-07. The maintainer said the change from LGPL was "completely intentional". core/LicensingInformation still holds LGPL 3 text.
- Berkeley DB JE 18.3.12 is Apache 2.0 on Maven Central, where its metadata was last updated in November 2018.

## Claim E28

Date: 2026-12-22
Status: supports
Confidence: medium

Source:
- Label: Storage backends in the tree
- URL: https://github.com/hypergraphdb/hypergraphdb/blob/1252311db6071745a5b5559a1fe4e91b0f3e1266/storage
- Type: source code

Notes:
- The build includes Berkeley DB JE (default), LMDB and RocksDB. Native Berkeley DB, Hazelcast and Pithos sit outside it.
- LMDB depends on a snapshot build of lmdbjava. RocksDB was merged in February 2024 and has open TODOs on read-only and nested transactions. No report of production use of the RocksDB backend was found.

## Claim E29

Date: 2026-12-22
Status: supports
Confidence: medium

Source:
- Label: Use from other languages
- URL: https://github.com/hypergraphdb/hypergraphdb/
- Type: source code

Notes:
- Atoms are Java objects read through Java type classes. No server with a public client protocol is in the tree. Searches of npm and crates.io for the name on 2026-12-22 found no client.

## Claim E30

Date: 2026-12-22
Status: supports
Confidence: high

Source:
- Label: Mailing list: hypergraphdb and immutability
- URL: https://groups.google.com/g/hypergraphdb/c/2APdgrgkFMs
- Type: mailing list

Notes:
- In 2016 a user wanted every object immutable, plus a change feed to another process. The answer was a custom type constructor, event listeners, and wrapping the storage transaction. Neither feature is built in.
