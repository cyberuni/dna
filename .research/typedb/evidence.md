# TypeDB as a basis for DNA: evidence

Read or run on 2026-12-22. "Local" entries are this research's own measurements.

Setup: TypeDB CE 3.15.0, official Linux x86-64 build, SHA-256 `20db1527ddd71a730745a5356ab31f4b20d09b1dfc80f204234116cdc31fb8b2`. Python driver 3.15.0 on Python 3.12.14. AMD Ryzen 9 5900XT, 32 threads, 31 GB, WSL2 kernel 6.18.58.1. Data on tmpfs. The server was pinned to 4 logical CPUs and the clients to 3. At most 3 client processes, on localhost. Reporting to the vendor was off. RocksDB cache 1 GB, the default. All servers were stopped and confirmed gone.

## Claim E01

claim_id: E01
Date: 2026-12-22
Status: supports reuse on S1 to S4
Confidence: high
Source:
- Label: Local test: model.py
- URL: local, scripts at the end of this file
- Type: test, run by this research
Notes:
- Two facts with equal subject, field and content returned as two instances with different internal IDs and different keys. The store held one `content` attribute for both.
- A note on a fact, and a note on that note, both committed. Asking for everything attached to the fact returned type `note`, role `note:about` and the key.
- An attribute as a player was refused (INF11). Setting the internal ID in an insert was refused (REP45). A duplicate key was refused (CNT9).

## Claim E02

claim_id: E02
Date: 2026-12-22
Status: weakens reuse
Confidence: high
Source:
- Label: Local test: model.py; commit cleanup code
- URL: https://github.com/typedb/typedb/blob/3.15.0/concept/thing/thing_manager.rs
- Type: test and source code
Notes:
- A second player was added to an existing note, then removed, both in later transactions.
- `insert $n isa note, has did 30` committed with no error. A read afterwards found nothing. The commit code deletes relations that have no players.
- Deleting a thing that was the only player of a note removed the note and its content.
- The 3.14.1 release notes say relations without players are not preserved.

## Claim E03

claim_id: E03
Date: 2026-12-22
Status: weakens reuse
Confidence: high
Source:
- Label: Local tests: model.py, iso.py, sch.py
- URL: local, scripts at the end of this file
- Type: test, run by this research
Notes:
- Undeclared role refused (INF3), undeclared type refused (INF2).
- On about 1 million facts: add a role 10.1 s, 8.6 s and 8.4 s. Add an unrelated type 23 ms and 5 ms. In the last two role runs a writer in the same client process waited 8.0 s and 8.3 s.
- Making one role unbounded, and then limiting it again, each ended after 23 to 25 s with a broken client connection. The first change had been applied anyway. The cause was not found, and the CPU cap may have contributed.
- Changing a value type with data present was refused (SVL50). Dropping a type with data was refused (SVL46).
- Schema transactions exclude writers, by the documentation: https://typedb.com/docs/core-concepts/typedb/transactions/

## Claim E04

claim_id: E04
Date: 2026-12-22
Status: weakens reuse
Confidence: high
Source:
- Label: Local reproduction: neg.py; typedb#8061; pull request 8068
- URL: https://github.com/typedb/typedb/issues/8061
- Type: issue with reproduction, reproduced here
Notes:
- Rows returned where 1 is right. 64 linked rows: 1 at once, 1 after a second. 65 rows: 1 at once, 0 after. 1,000 rows: 1 at once, 0 after. No error.
- The issue was reported on 2026-11-12 and closed on 2026-12-17. The fix is commit 78bd68a70, dated 2026-12-17. It is not an ancestor of 3.15.0, 3.16.0-rc0 or 3.16.0-rc1.
- The same pull request fixes duplicate answers after `or`, and a server crash in `not`.
- An earlier silent wrong answer, fixed in July 2026: string comparisons dropped answers for strings over 16 bytes (typedb#7869).

## Claim E05

claim_id: E05
Date: 2026-12-22
Status: weakens reuse
Confidence: high
Source:
- Label: Local reproduction: iso.py; typedb#8122
- URL: https://github.com/typedb/typedb/issues/8122
- Type: issue by a maintainer, reproduced here
Notes:
- Two open transactions each added a player in a different role. Both committed in 20 of 20 tries. Each player was found when asked for alone. Asking for both together returned nothing in 20 of 20.
- Opened 2026-12-18, labelled blocker, open on 2026-12-22. The issue names 3.16; this run shows 3.15.0 has it.
- That DNA would avoid it by writing all players in one transaction is inferred from the issue's description.

## Claim E06

claim_id: E06
Date: 2026-12-22
Status: blocks S10
Confidence: high for the log
Source:
- Label: Local test: erase.py; log code
- URL: https://github.com/typedb/typedb/blob/3.15.0/durability/wal.rs
- Type: test and source code
Notes:
- Eager cleanup was on in the configuration. A 32-character secret was inserted, then deleted. Queries no longer returned it.
- 212 s later, and after a restart, all four 8-byte pieces of the secret were in the log file. The first 8 bytes were also in storage and checkpoint files. The 32 bytes were not found as one unbroken run, at any time.
- The only code that removes log data is `truncate_from`, which drops entries newer than a given number.
- Cleanup is off by default (config.yml). It arrived in 3.13.0.

## Claim E07

claim_id: E07
Date: 2026-12-22
Status: supports copying
Confidence: high
Source:
- Label: Local test: model.py; function_manager.rs
- URL: https://github.com/typedb/typedb/blob/3.15.0/function/function_manager.rs
- Type: test and source code
Notes:
- A function reaching itself through `not`, and one through `sum`, were refused at commit with FUN9, 'Detected a recursive cycle through a negation, reduction or single return', naming the function. Plain recursion was accepted.
- Walking 1,000 notes, median / slowest: 22 / 50 ms for a wide tree (20 runs), 49 / 58 ms for one chain (5 runs).
- Open: stack overflow on deep recursion (typedb#7659), a call planned twice that slows a query from about 1 s to 65 s (typedb#8077, reporter's figure).

## Claim E08

claim_id: E08
Date: 2026-12-22
Status: weakens reuse
Confidence: high
Source:
- Label: storage.rs; typedb#7554; typedb#8019; vendor article
- URL: https://github.com/typedb/typedb/blob/3.15.0/storage/storage.rs
- Type: source code, issues, vendor article
Notes:
- The storage layer has `open_snapshot_read_at(sequence_number)`. It is used internally, and no client option for it was found.
- A maintainer wrote in typedb#7554 that point-in-time queries 'should be easy to add'. The request is open.
- typedb#8019 (2026-10-14) asks for events on data changes. It is open.
- The article of 2026-12-17 on two kinds of time uses four time fields on a relation: https://typedb.com/blog/bitemporal-relations-in-typedb-generalizing-to-relationships

## Claim E09

claim_id: E09
Date: 2026-12-22
Status: mixed
Confidence: high
Source:
- Label: Local test: iso.py, crash.py; isolation and log code
- URL: https://github.com/typedb/typedb/blob/3.15.0/storage/isolation_manager.rs
- Type: test, source code, documentation
Notes:
- Write skew: two transactions each read the other's flag as set and cleared their own. Both committed.
- Deleting a thing while another attaches to it: the second commit was refused (STC2). The same new key twice: the second was refused.
- Killed with SIGKILL under 8 writers: 2,640 commits confirmed, none missing afterwards. This tests a process crash, not a power cut.
- The log is flushed by one thread at most every 1,000 microseconds, and commits wait for it.
- An HTTP commit reported as timed out may have been committed (typedb#8000, open).

## Claim E10

claim_id: E10
Date: 2026-12-22
Status: mixed
Confidence: medium
Source:
- Label: Local benchmark: load.py, read.py, write.py
- URL: local, scripts at the end of this file
- Type: benchmark, run by this research
Notes:
- Data: 100,100 things, 20 of them fields, 1 million facts with two roles, a key, about 40 characters of content and a revision, and 100,000 notes on facts. Three times that for the larger run.
- 1 million: 56.9 s, 17,576 facts/s, 817 MB, server memory 974 MB. 3 million: 128.3 s, 23,379 facts/s, 3,151 MB measured at the end of the load, server memory 1,756 MB. 300,000 on one connection: 30.2 s, 9,934/s.
- Same reads in a new transaction each: 1.91 / 3.47 ms at 1 million, 2.35 / 4.61 at 3 million.
- One fact per commit, median / p99 / longest: 1 client 3.2 / 7.3 / 113 ms, 8 clients 4.6 / 14.5 / 22, 32 clients 13.4 / 43.2 / 71. At 3 million, 8 clients: 868 commits/s, 6.3 / 24.7 / 94. Every confirmed fact was counted afterwards.
- 8 clients replacing one shared value: 1,689 commits, 9,637 refused in 10 s. The client did not pause before retrying.
- The newest fact on a field reads every fact of that field and sorts them. DNA would need a different layout or a kept answer.
- One run each. Load average was 8 to 33 from other work, so repeat runs may differ.

## Claim E11

claim_id: E11
Date: 2026-12-22
Status: weak support
Confidence: low, vendor
Source:
- Label: TypeDB blog; loading baseline; release notes; typedb#7968
- URL: https://typedb.com/blog/first-look-at-typedb-3-benchmarks
- Type: vendor benchmarks
Notes:
- TPC-C, one thread, OVH c3-16, 8 vCPU, 16 GB, NVMe, TypeDB 3.4.1 and Neo4j 5.26.5. Finished in 10 minutes at 1 and 400 warehouses: TypeDB 22,886 and 14,495, Neo4j 59,846 and 8,295.
- Loading baseline, by a TypeDB maintainer: https://github.com/flyingsilverfin/typedb-loading-baseline
- 3.15.0 notes claim up to 100,000 relations/s on import, without naming hardware. They warn that dangling references in the input will corrupt the database.
- typedb#7968 quotes a community answer that TypeDB has 3 to 6 times less throughput than PostgreSQL. No method is given.

## Claim E12

claim_id: E12
Date: 2026-12-22
Status: context
Confidence: medium
Source:
- Label: Dorn and Pribadi, TypeQL paper; TypeDB Academy lesson 9.1
- URL: https://doi.org/10.1145/3651611
- Type: paper abstract and vendor course
Notes:
- The PDF returned 403, and no other copy was found. Only the abstract was read.
- The abstract introduces the polymorphic entity-relation-attribute model, grounded in type theory.
- The course says entity types depend on nothing, relation types depend on their players, and attribute types hold values that depend on owners. Only entities and relations can own attributes or play roles: https://typedb.com/docs/academy/9-modeling-schemas/9.1-the-pera-model/
- This explains F1 and F2: a relation that depends on nothing is not a relation in this model (inferred).

## Claim E13

claim_id: E13
Date: 2026-12-22
Status: mixed
Confidence: high for what ships, medium for plans
Source:
- Label: Release files; licence; package registries; maintainer comments
- URL: https://github.com/typedb/typedb/issues/7968#issuecomment-5688303915
- Type: release artifacts and maintainer statement
Notes:
- The Linux x86-64 download is 35.7 MB. Unpacked, the server program is 74.0 MB. Builds were found for Linux and macOS on both processors and for Windows x86-64 (29.7 MB).
- Defaults in config.yml: listens on 0.0.0.0, ports 1729 and 8000, reports usage and errors to the vendor. Both were changed for these tests.
- Maintainer, 2026-09-15: 'we aim to support an embedded TypeDB by the end of the year'. In May 2026 the roadmap post called it something being explored. No branch, release or commit for it was found.
- The Rust code has `database` and `server` libraries. No current package for them was found on crates.io. Linking them directly was not tried.
- Licence MPL 2.0. Section 3.2: whoever ships the program must make its source available and tell recipients how to get it. Changes to its files stay under MPL. DNA's own files keep their licence. This is a reading of the text, not legal advice.
- Clients are Apache 2.0. Rust: typedb-driver 3.15.0 on crates.io. TypeScript: @typedb/driver-http on npm, over HTTP. The older npm package typedb-driver stops at 2.29.7.
- Clustering is only in Enterprise and Cloud, from 3.14.1: https://typedb.com/docs/core-concepts/typedb/horizontal-scaling/

## Scripts

Paths point at a temporary folder. Set `T` to your own.

### server.sh

```bash
#!/usr/bin/env bash
# usage: server.sh start <datadir> [cleanup:true|false] | stop
T=/tmp/claude-1000/s/676025575739/scratchpad/typedb
B=$T/dl/bin/typedb-all-linux-x86_64-3.15.0/server/typedb_server_bin
if [ "$1" = start ]; then
  [ -f $T/pid ] && kill -0 $(cat $T/pid) 2>/dev/null && { echo already running; exit 1; }
  mkdir -p $T/$2 $T/logs
  cat > $T/conf-$2.yml <<C
server:
    listen-address: 127.0.0.1:17290
    advertise-address:
    http:
        enabled: true
        listen-address: 127.0.0.1:18000
        advertise-address:
    admin:
        enabled: false
        socket-path:
    authentication:
        token-expiration-seconds: 5000
    encryption:
        enabled: false
        certificate:
        certificate-key:
        ca-certificate:
storage:
    data-directory: "$T/$2"
    rocksdb:
        cache-size: 1gb
        write-buffers-limit: 512mb
    mvcc:
        cleanup:
            enabled: ${3:-false}
            strategy: eager
logging:
    directory: "$T/logs"
diagnostics:
    monitoring:
        enabled: false
        port: 14104
    reporting:
        metrics: false
        errors: false
C
  setsid taskset -c 0,2,4,6 $B --config $T/conf-$2.yml > $T/logs/$2.out 2>&1 < /dev/null &
  echo $! > $T/pid
  for i in $(seq 100); do curl -s -o /dev/null http://127.0.0.1:18000/v1/version && break; sleep 0.1; done
  echo pid $(cat $T/pid); curl -s http://127.0.0.1:18000/v1/version; echo
else
  p=$(cat $T/pid); kill $p; for i in $(seq 100); do kill -0 $p 2>/dev/null || { echo gone $p; rm $T/pid; exit 0; }; sleep 0.1; done; echo still alive $p; exit 1
fi
```

### common.py

```python
import time, statistics
from typedb.driver import *
R,W,S=TransactionType.READ,TransactionType.WRITE,TransactionType.SCHEMA
def conn():
    return TypeDB.driver("127.0.0.1:17290", Credentials("admin","password"), DriverOptions(DriverTlsConfig.disabled()))
def q(tx, s, rows=None):
    a=tx.query(s, given_rows=rows).resolve() if rows is not None else tx.query(s).resolve()
    if a.is_concept_rows(): return list(a.as_concept_rows())
    if a.is_concept_documents(): return list(a.as_concept_documents())
    return a
def fresh(d,name,schema):
    if d.databases.contains(name): d.databases.get(name).delete()
    d.databases.create(name)
    with d.transaction(name,S) as t: q(t,schema); t.commit()
def pct(xs):
    xs=sorted(xs); return f"p50 {xs[len(xs)//2]*1e3:.2f} p99 {xs[int(len(xs)*.99)]*1e3:.2f} max {xs[-1]*1e3:.2f} ms n={len(xs)}"
```

### schema.tql

```text
define attribute did, value integer; attribute content, value string; attribute rev, value integer;
entity thing, owns did @key, plays fact:subject, plays fact:field;
relation fact, relates subject, relates field, owns did @key, owns content, owns rev, plays fact:subject, plays note:about;
relation note, relates about, owns did @key, owns content, plays note:about;
```

### model.py

```python
from common import *
SCHEMA="""define
attribute did, value integer; attribute content, value string; attribute rev, value integer;
entity thing, owns did @key, plays fact:subject, plays fact:field, plays fact:val, plays note:about;
relation fact, relates subject, relates field, relates val, owns did @key, owns content, owns rev,
  plays fact:subject, plays note:about, plays fact:val;
relation note, relates about @card(0..), owns did @key, owns content, plays note:about, plays fact:subject;
"""
d=conn()
def step(name,f):
    try: r=f(); print("OK  ",name,"=>",r)
    except Exception as e: print("ERR ",name,"=>",str(e).replace("\n"," ")[:420])
def rd(s):
    with d.transaction("m",R) as t: return q(t,s)
def wr(*ss):
    with d.transaction("m",W) as t:
        for s in ss: r=q(t,s)
        t.commit(); return "committed"
fresh(d,"m",SCHEMA)
step("1 things", lambda: wr("insert $a isa thing, has did 1; $f isa thing, has did 2;"))
step("2 two equal facts", lambda: wr("match $a isa thing, has did 1; $g isa thing, has did 2; insert $x isa fact, links (subject:$a, field:$g), has did 10, has content 'red'; $y isa fact, links (subject:$a, field:$g), has did 11, has content 'red';"))
step("2 count equal facts", lambda: [str(r) for r in rd("match $x isa fact, has content 'red'; fetch {'iid': iid($x), 'did': $x.did};")])
step("2 count content attrs named red", lambda: len(rd("match $c isa content; $c == 'red';")))
step("3 link to a link", lambda: wr("match $x isa fact, has did 10; insert $n isa note, links (about:$x), has did 20, has content 'said ann';"))
step("3 link to link to link", lambda: wr("match $x isa note, has did 20; insert $n isa note, links (about:$x), has did 21;"))
step("4 everything attached to fact 10, by role", lambda: [str(r) for r in rd("match $x isa fact, has did 10; $r links ($role: $x); $r isa! $t; fetch {'t': label($t), 'role': label($role), 'did': $r.did};")])
step("5 add player later", lambda: wr("match $n isa note, has did 21; $a isa thing, has did 1; insert $n links (about:$a);"))
step("5 players now", lambda: len(rd("match $n isa note, has did 21; $n links (about: $p);")))
step("5b replace a player of an existing relation", lambda: wr("match $n isa note, has did 21; $a isa thing, has did 1; delete links ($a) of $n;"))
step("6 relation with no players", lambda: wr("insert $n isa note, has did 30;"))
step("6 is it there after commit", lambda: len(rd("match $n isa note, has did 30;")))
step("6b delete the thing a note is only about", lambda: wr("insert $a isa thing, has did 40; $n isa note, links (about:$a), has did 41, has content 'orphan?';","match $a isa thing, has did 40; delete $a;"))
step("6b note 41 survives", lambda: len(rd("match $n isa note, has did 41;")))
step("7 undeclared role", lambda: wr("match $a isa thing, has did 1; insert $n isa note, links (because:$a), has did 50;"))
step("7 undeclared type", lambda: wr("insert $n isa ghost;"))
step("8 attach to an attribute as player", lambda: rd("match $c isa content; $n isa note, links (about:$c);"))
step("9 duplicate key", lambda: wr("insert $a isa thing, has did 1;"))
step("10 supply own iid", lambda: wr("insert $a isa thing, iid 0x1e00000000000000000099;"))
def sch(s):
    t0=time.time()
    with d.transaction("m",S) as t: q(t,s); t.commit()
    return f"{(time.time()-t0)*1e3:.0f} ms"
step("11 stratified: negation in recursion", lambda: sch("""define fun bad($x: fact) -> { fact }: match $x isa fact; $y isa fact; not { let $z in bad($y); $z is $x; }; return { $y };"""))
step("11 recursion through count", lambda: sch("""define fun badc($x: thing) -> integer: match $f isa fact, links (subject:$x, val:$v); $v isa thing; let $n = badc($v); return sum($n);"""))
step("11 positive recursion", lambda: sch("""define fun attached($x: note) -> { note }: match { $y isa note, links (about:$x); } or { let $m in attached($x); $y isa note, links (about:$m); }; return { $y };"""))
step("12 reify: role chosen by a datum", lambda: rd("match relation fact, relates $r; fetch {'r': label($r)};"))
step("13 active facts: not withdrawn (negation in query)", lambda: len(rd("match $f isa fact; not { $n isa note, links (about:$f); };")))
d.close()
```

### load.py

```python
import sys, random, threading, multiprocessing as mp
from common import *
N=int(sys.argv[1]); TH=N//10; NF=20; NOTES=N//10; B=1000; PROCS=int(__import__("os").environ.get("P","3")); THR=int(__import__("os").environ.get("TT","2")); DB=sys.argv[2]
SCHEMA=open("/tmp/claude-1000/s/676025575739/scratchpad/typedb/scripts/schema.tql").read()
QT="given $d: integer; insert $x isa thing, has did == $d;"
QF="given $d: integer, $s: integer, $g: integer, $c: string, $r: integer; match $a isa thing, has did == $s; $f isa thing, has did == $g; insert $x isa fact, links (subject: $a, field: $f), has did == $d, has content == $c, has rev == $r;"
QN="given $d: integer, $s: integer, $c: string; match $a isa fact, has did == $s; insert $x isa note, links (about: $a), has did == $d, has content == $c;"
def rows(kind,i):
    r=random.Random(i)
    if kind=="t": return {"d":i}
    if kind=="f": return {"d":10_000_000+i,"s":100+r.randrange(TH),"g":r.randrange(NF),"c":f"value {r.randrange(10**9)} written by agent {r.randrange(50)}","r":i}
    return {"d":20_000_000+i,"s":10_000_000+r.randrange(N),"c":f"note {i} about it"}
def worker(kind,qs,starts,n,err):
    d=conn(); lock=threading.Lock(); it=iter(starts)
    def run():
        while True:
            with lock: s=next(it,None)
            if s is None: return
            rs=[rows(kind,i) for i in range(s,min(n,s+B))]
            for a in range(20):
                try:
                    with d.transaction(DB,W) as t: q(t,qs,rs); t.commit()
                    break
                except Exception as e:
                    err.put(str(e)[:300]); time.sleep(.05)
            else: return
    ts=[threading.Thread(target=run) for _ in range(THR)]; [t.start() for t in ts]; [t.join() for t in ts]; d.close()
def phase(kind,qs,n):
    ctx=mp.get_context("spawn"); err=ctx.Queue(); st=list(range(0,n,B)); t0=time.time()
    ps=[ctx.Process(target=worker,args=(kind,qs,st[k::PROCS],n,err)) for k in range(PROCS)]
    [p.start() for p in ps]; [p.join() for p in ps]; dt=time.time()-t0
    es=[]
    while not err.empty(): es.append(err.get())
    print(f"{kind}: {n} rows {dt:.1f}s {n/dt:.0f}/s retries={len(es)} {es[:1]}",flush=True)
if __name__=="__main__":
    d=conn(); fresh(d,DB,SCHEMA); d.close()
    phase("t",QT,TH+100); phase("f",QF,N); phase("n",QN,NOTES)
    d=conn()
    with d.transaction(DB,R) as t:
        for k in ("thing","fact","note"):
            t0=time.time(); c=str(q(t,f"match $x isa {k}; reduce $c = count;")[0]); print(k,c.strip(),f"{time.time()-t0:.2f}s")
```

### read.py

```python
import sys, random
from common import *
DB,N=sys.argv[1],int(sys.argv[2]); TH=N//10
d=conn(); r=random.Random(7)
def bench(name,mk,n,budget=12,newtx=False):
    xs=[]; rows=0; t0=time.time()
    try:
        tx=d.transaction(DB,R)
        for i in range(n):
            s=mk(); a=time.perf_counter()
            if newtx: 
                with d.transaction(DB,R) as t: rows+=len(q(t,s))
            else: rows+=len(q(tx,s))
            xs.append(time.perf_counter()-a)
            if time.time()-t0>budget: break
        tx.close()
        first=xs[0]; body=xs[len(xs)//20:] or xs
        print(f"{name}: {pct(body)} first {first*1e3:.1f} rows/q {rows/len(xs):.1f}",flush=True)
    except Exception as e: print(name,"ERR",str(e)[:400],flush=True)
th=lambda:100+r.randrange(TH)
att=lambda:f"match $x isa thing, has did {th()}; $e links ($role: $x), has did $id, has content $c; select $role, $id, $c;"
bench("everything attached to X, by role",att,2000)
bench("same, new transaction each",att,1000,newtx=True)
bench("only role subject",lambda:f"match $x isa thing, has did {th()}; $e isa fact, links (subject: $x), has did $id, has content $c; select $id, $c;",2000)
bench("latest value of a field",lambda:f"match $x isa thing, has did {th()}; $g isa thing, has did {r.randrange(20)}; $e isa fact, links (subject: $x, field: $g), has rev $v, has content $c; sort $v desc; limit 1; select $c;",2000)
bench("latest value as of rev",lambda:f"match $x isa thing, has did {th()}; $g isa thing, has did {r.randrange(20)}; $e isa fact, links (subject: $x, field: $g), has rev $v, has content $c; $v <= {r.randrange(N)}; sort $v desc; limit 1; select $c;",2000)
bench("all state, not noted (negation)",lambda:f"match $x isa thing, has did {th()}; $e isa fact, links (subject: $x), has did $id; not {{ $n isa note, links (about: $e); }}; select $id;",1000)
bench("feed page of 1000 by rev",lambda:(lambda a:f"match $e isa fact, has rev $v; $v >= {a}; $v < {a+1000}; $e has did $id; select $id, $v;")(r.randrange(N-1000)),100)
bench("hub: newest of 50k facts on a field",lambda:f"match $g isa thing, has did {r.randrange(20)}; $e isa fact, links (field: $g), has rev $v; sort $v desc; limit 1; select $v;",10)
bench("equal content lookup",lambda:"match $e has content 'note 77 about it', has did $i; select $i;",500)
d.close()
```

### write.py

```python
# usage: write.py db N clients(threads total) seconds mode(own|same)
import sys, random, threading, multiprocessing as mp
from common import *
DB,N,C,SEC,MODE=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]),float(sys.argv[4]),sys.argv[5]; TH=N//10; PROCS=min(3,C)
def worker(k,out,base):
    d=conn(); res=[]; errs=[]; ths=[]; end=time.time()+SEC
    def run(j):
        r=random.Random(j); i=0
        while time.time()<end:
            i+=1; a=time.perf_counter(); did=base+j*1_000_000+i
            s=100 if MODE!="own" else 100+r.randrange(TH)
            try:
                with d.transaction(DB,W) as t:
                    if MODE=="cas":
                        q(t,f"match $x isa thing, has did 100; $x has seen $v; delete has $v of $x; insert $x has seen == {did};")
                    else: q(t,f"match $x isa thing, has did {s}; $g isa thing, has did {r.randrange(20)}; insert $e isa fact, links (subject: $x, field: $g), has did {did}, has content 'live {did}', has rev {did};")
                    t.commit()
                res.append(time.perf_counter()-a)
            except Exception as e: errs.append(str(e)[:260])
    for j in range(k,C,PROCS): ths.append(threading.Thread(target=run,args=(j,)))
    [t.start() for t in ths]; [t.join() for t in ths]; d.close(); out.put((res,errs))
if __name__=="__main__":
    d=conn(); base=100_000_000+int(time.time())%100000*1_000_000_000
    if MODE=="cas":
        with d.transaction(DB,S) as t: q(t,"define attribute seen, value integer; thing owns seen;"); t.commit()
        with d.transaction(DB,W) as t: q(t,"match $x isa thing, has did 100; not {$x has seen $v;}; insert $x has seen 0;"); t.commit()
    ctx=mp.get_context("spawn"); out=ctx.Queue(); ps=[ctx.Process(target=worker,args=(k,out,base)) for k in range(PROCS)]
    [p.start() for p in ps]; got=[out.get(timeout=SEC+60) for _ in ps]; [p.join() for p in ps]
    xs=[x for g in got for x in g[0]]; es=[x for g in got for x in g[1]]
    print(f"clients={C} mode={MODE}: {len(xs)/SEC:.0f} commits/s {pct(xs)} errors={len(es)} {es[:1]}",flush=True)
    if MODE!="cas":
        with d.transaction(DB,R) as t: print("  stored:",str(q(t,f"match $f isa fact, has did $i; $i >= {base}; reduce $c = count;")[0]).strip(),"acknowledged:",len(xs))
    d.close()
```

### iso.py

```python
from common import *
d=conn()
def rd(db,s):
    with d.transaction(db,R) as t: return q(t,s)
def attempt(t):
    try: t.commit(); return "ok"
    except Exception as e: return "FAIL "+str(e).replace("\n"," ")[:140]
# A: issue 8122 concurrent players
fresh(d,"iso","""define attribute did, value integer; attribute flag, value integer; entity thing, owns did @key, owns flag, plays pair:a, plays pair:b, plays pair:c;
relation pair, relates a, relates b, relates c, owns did @key;""")
bad=0;n=20
for i in range(n):
    b=i*10+1000
    with d.transaction("iso",W) as t: q(t,f"insert $x isa thing, has did {b}; $y isa thing, has did {b+1}; $z isa thing, has did {b+2}; $p isa pair, links (c:$z), has did {b};"); t.commit()
    t1=d.transaction("iso",W); t2=d.transaction("iso",W)
    q(t1,f"match $p isa pair, has did {b}; $x isa thing, has did {b}; insert $p links (a:$x);")
    q(t2,f"match $p isa pair, has did {b}; $y isa thing, has did {b+1}; insert $p links (b:$y);")
    c=(attempt(t1),attempt(t2))
    joint=len(rd("iso",f"match $x isa thing, has did {b}; $p isa pair, links (a:$x, b:$y); select $y;"))
    sep=(len(rd("iso",f"match $p isa pair, has did {b}, links (a:$x); select $x;")),len(rd("iso",f"match $p isa pair, has did {b}, links (b:$x); select $x;")))
    if i==0: print("8122 commits",c,"asked together",joint,"asked apart",sep)
    bad+= joint==0 and sep==(1,1) and c==("ok","ok")
print(f"8122: relation has both players but joint query misses it: {bad}/{n}")
# B: write skew
with d.transaction("iso",W) as t: q(t,"insert $x isa thing, has did 1, has flag 1; $y isa thing, has did 2, has flag 1;"); t.commit()
t1=d.transaction("iso",W); t2=d.transaction("iso",W)
q(t1,"match $y isa thing, has did 2, has flag 1; $x isa thing, has did 1, has flag $f; delete has $f of $x;")
q(t2,"match $y isa thing, has did 1, has flag 1; $x isa thing, has did 2, has flag $f; delete has $f of $x;")
print("write skew commits",attempt(t1),attempt(t2),"flags left",len(rd("iso","match $x isa thing, has flag $f;")))
# C: attach while deleted
with d.transaction("iso",W) as t: q(t,"insert $x isa thing, has did 3;"); t.commit()
t1=d.transaction("iso",W); t2=d.transaction("iso",W)
q(t1,"match $x isa thing, has did 3; delete $x;"); q(t2,"match $x isa thing, has did 3; insert $p isa pair, links (a:$x), has did 3;")
print("delete vs attach",attempt(t1),"|",attempt(t2))
# D: same key twice at once
t1=d.transaction("iso",W); t2=d.transaction("iso",W)
q(t1,"insert $x isa thing, has did 4;"); q(t2,"insert $x isa thing, has did 4;"); print("same key at once",attempt(t1),"|",attempt(t2))
# E: walk
fresh(d,"walk","""define attribute did, value integer; relation note, relates about, owns did @key, plays note:about; entity thing, owns did @key, plays note:about;
fun under($x: thing) -> { note }: match { $y isa note, links (about:$x); } or { let $m in under($x); $y isa note, links (about:$m); }; return { $y };""")
with d.transaction("walk",W) as t:
    q(t,"insert $x isa thing, has did 0;")
    q(t,"insert $x isa thing, has did 5000000;")
    for i in range(1,1001):
        import random; p=random.Random(i).randrange(i)
        k="thing" if p==0 else "note"
        q(t,f"match $x isa {k}, has did {p}; insert $n isa note, links (about:$x), has did {i};")
        q(t,f"match $x isa {'thing' if i==1 else 'note'}, has did {5000000+i-1}; insert $n isa note, links (about:$x), has did {5000000+i};")
    t.commit()
time.sleep(1)
for root,name in ((0,"bushy tree"),(5000000,"chain")):
    xs=[]
    try:
        for _ in range(5 if root else 20):
            a=time.perf_counter(); c=len(rd("walk",f"match $x isa thing, has did {root}; let $n in under($x); $n has did $i; select $i;")); xs.append(time.perf_counter()-a)
        print("walk",name,c,pct(xs))
    except Exception as e: print("walk",name,"ERR",str(e)[:300])
# F: schema change cost at 1M
def sch(db,s,n):
    a=time.time()
    try:
        with d.transaction(db,S) as t: q(t,s); t.commit()
        print("schema",n,f"{(time.time()-a)*1e3:.0f} ms")
    except Exception as e: print("schema",n,f"{(time.time()-a)*1e3:.0f} ms ERR",str(e).replace("\n"," ")[:260])
sch("m1","define relation event, relates place, owns did @key; thing plays event:place;","add a type")
sch("m1","define fact relates because; thing plays fact:because;","add a role to fact with 1M facts")
sch("m1","define fact relates subject @card(0..);","make subject unbounded")
sch("m1","redefine fact relates subject @card(1..1);","tighten subject")
sch("m1","redefine attribute content value integer;","change value type")
sch("m1","undefine fact;","drop a type with data")
d.close()
```

### sch.py

```python
from common import *
d=conn()
with d.transaction("m1",R) as t:
    s=d.databases.get("m1").schema(); print([l for l in s.split("\n") if "relates" in l or "because" in l])
import threading
def w(stop,xs):
    d2=conn()
    while not stop.is_set():
        a=time.perf_counter()
        try:
            with d2.transaction("m1",W) as t: q(t,"match $x isa thing, has did 100; $g isa thing, has did 1; insert $e isa fact, links (subject:$x, field:$g), has did %d;"%int(time.time()*1e6)); t.commit()
            xs.append(time.perf_counter()-a)
        except Exception as e: xs.append(-1); print("  writer ERR",str(e).replace("\n"," ")[:160])
        time.sleep(.05)
for s,n in (("define relation fact, relates purpose; thing plays fact:purpose;","add another role"),("define relation event2, relates place2;","add a type"),("define relation fact, relates reason; thing plays fact:reason;","add a third role")):
    stop=threading.Event(); xs=[]; th=threading.Thread(target=w,args=(stop,xs)); th.start(); time.sleep(1)
    a=time.time()
    try:
        with d.transaction("m1",S) as t:
            q(t,s); b=time.time(); t.commit()
        print(n,f"{(time.time()-a)*1e3:.0f} ms, commit {(time.time()-b)*1e3:.0f} ms")
    except Exception as e: print(n,f"{(time.time()-a)*1e3:.0f} ms ERR",str(e).replace("\n"," ")[:250])
    stop.set(); th.join(); print("  longest a concurrent writer waited",f"{max(xs)*1e3:.0f} ms, writes {len(xs)}")
d.close()
```

### neg.py

```python
from common import *
d=conn()
for n in (64,65,1000):
    fresh(d,"neg","""define attribute name, value string; entity technique, owns name @key, plays coverage:technique; entity source, owns name @key, plays coverage:source, plays emission:source;
entity rule, owns name @key, plays coverage:rule; entity asset, owns name @key, plays emission:emitter; relation emission, relates emitter, relates source; relation coverage, relates rule, relates technique, relates source;""")
    s='insert $sd isa source, has name "s-dark"; $sl isa source, has name "s-lit"; $r isa rule, has name "r"; $to isa technique, has name "t1-ok"; $tg isa technique, has name "t2-gap"; coverage (rule: $r, technique: $to, source: $sl); coverage (rule: $r, technique: $tg, source: $sd);'
    with d.transaction("neg",W) as t:
        q(t,s)
        for i in range(n): q(t,f'match $sl isa source, has name "s-lit"; insert $e isa asset, has name "e{i}"; $m isa emission, links (emitter: $e, source: $sl);')
        t.commit()
    Q='match coverage (technique: $t); not { coverage (technique: $t, source: $s); emission (source: $s); }; $t has name $tn; select $tn;'
    for w in (0,1):
        time.sleep(w)
        try:
            with d.transaction("neg",R) as t: print(n,"after",w,"s:",len(q(t,Q)),"rows (1 is right)",flush=True)
        except Exception as e: print(n,"after",w,"s: ERR",str(e)[:150],flush=True)
```

### crash.py

```python
import threading
from common import *
d=conn(); import os,signal; ack=[]; base=int(time.time())*1_000_000
def w(j):
    i=0
    while True:
        i+=1; did=base+j*10000+i
        try:
            with d.transaction("m1",W) as t: q(t,f"match $x isa thing, has did 100; $g isa thing, has did 1; insert $e isa fact, links (subject:$x, field:$g), has did {did};"); t.commit()
            ack.append(did)
        except Exception as e: return
ts=[threading.Thread(target=w,args=(j,)) for j in range(8)]; [t.start() for t in ts]; time.sleep(3)
pid=int(open("/tmp/claude-1000/s/676025575739/scratchpad/typedb/pid").read()); os.kill(pid,signal.SIGKILL); [t.join() for t in ts]
import json; json.dump(ack,open("/tmp/claude-1000/s/676025575739/scratchpad/typedb/ack.json","w")); print("acknowledged",len(ack))
```

### chk.py

```python
import json
from common import *
d=conn(); ack=json.load(open("/tmp/claude-1000/s/676025575739/scratchpad/typedb/ack.json"))
with d.transaction("m1",R) as t: got={r.get("i").get_integer() for r in q(t,f"match $f isa fact, has did $i; $i >= {min(ack)}; select $i;")}
print("acknowledged",len(ack),"missing after kill -9",len(set(ack)-got),"extra unacknowledged",len(got-set(ack)))
```

### erase.py

```python
import sys,subprocess,glob,os
from common import *
DD=sys.argv[1]
KEY="zq7Kx9PvLw3TnB5yRd8Hf2Mc6Gs4Ja1U"   # test secret, 32 random-looking chars
def scan():
    out={}
    for root,_,fs in os.walk(f"/tmp/claude-1000/s/676025575739/scratchpad/typedb/{DD}/er"):
        for f in fs:
            p=os.path.join(root,f)
            try: b=open(p,"rb").read()
            except OSError: continue
            for name,k in (("whole",KEY.encode()),("first8",KEY[:8].encode())):
                if k in b:
                    rel=p.split("/er/")[1]; kind="wal" if "wal" in rel.lower() else ("checkpoint" if "checkpoint" in rel else "storage"); out[(kind,name)]=out.get((kind,name),0)+1
    return out
d=conn(); fresh(d,"er","define attribute did, value integer; attribute content, value string; entity thing, owns did @key, owns content;")
with d.transaction("er",W) as t: q(t,f"insert $x isa thing, has did 1, has content '{KEY}';"); t.commit()
time.sleep(2); print("after insert",scan())
with d.transaction("er",W) as t: q(t,"match $x isa thing, has content $c; delete has $c of $x;"); t.commit()
time.sleep(1)
with d.transaction("er",R) as t: print("visible to queries",len(q(t,"match $c isa content;")))
print("after delete",scan())
a=time.time()
while time.time()-a<200:
    time.sleep(25)
    with d.transaction("er",W) as t: q(t,f"insert $x isa thing, has did {int(time.time()*1000)}, has content 'filler {time.time()}';"); t.commit()
    print(f"{time.time()-a:.0f}s",scan(),flush=True)
d.close()
```
