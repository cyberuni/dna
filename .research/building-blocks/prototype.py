#!/usr/bin/env python3
"""A trial of a small language for questions, over the stores that trial.sh makes.

It is no part of DNA, and slow on purpose: it reads each thing with `dna datum show --history`, and works the question
out in memory. It is here to see whether the blocks are enough and whether they combine.

Usage: prototype.py <the dna program> <the folder of trial.sh> questions-in-blocks.txt
       prototype.py tally questions-in-blocks.txt        which abilities the questions need
       prototype.py rules <the dna program> <the folder of trial.sh>      questions with a name

Each part of a question is a set of datums. What makes a set can stand wherever a set can:

  on L            what is on the list L, or on each list of a set: on (on Work)
  has F           what holds something in the field F
  F = V           also != < <= > >=. V is a value, today, today-30d, @thing, a set in brackets, or its.F, which is a
                  field of the same thing, also over a link: its.manager.salary
  F = all (S)     links to each of the set
  count F >= N    how many values the field has
  word W          says the word
  @thing          the one thing. everything: each thing
  F of S          what the things of S link to in the field F. F+ of S: over any number of steps
  A or B, A and B, A but not B, not A
  during D..D S   S, as it held at any time between the two dates
  changed F       a value of F ended. With during: in that time
  rule N          the question that is kept under the name N

After | come the words that tell of a set. sort and first give a set again. The others give a table, and end it.
"""
import datetime, json, os, re, subprocess, sys

TODAY = datetime.date(2026, 12, 29)

class Store:
    def __init__(self, dna, path, rules=None):
        self.env = dict(os.environ, DNA_STORE=path, DNA_BY='Ada', DNA_VIEW='general')
        self.dna, self.rules = dna, rules or {}
        ask = lambda *a: json.loads(subprocess.run([dna, '--format', 'json', *a], env=self.env, capture_output=True, text=True, check=True).stdout)
        self.things = {}
        for d in ask('datum', '--limit', 'all')['datums']:
            t = ask('datum', 'show', d['id'], '--history', '--limit', 'all')
            self.things[d['id']] = t
        fields = {}
        for f in {f['field'] for t in self.things.values() for f in t['facts']}:
            fields[f] = f if f.startswith('dna:') else ask('field', 'show', f)['field']['name']
        for t in self.things.values():
            for f in t['facts']: f['name'] = fields[f['field']]
        self.on = {}
        for l in ask('list', '--limit', 'all')['lists']:
            r = ask('list', 'show', l['id'], '--limit', 'all')
            self.on[l['id']] = [m['id'] for s in r['sets'] for m in s['members']]
        subprocess.run([dna, 'service', 'stop'], env=self.env, capture_output=True)

    def name(self, i): return self.things[i]['name'] if i in self.things else i

    def named(self, n):
        found = [i for i, t in self.things.items() if t['name'] == n]
        if len(found) != 1: raise SystemExit(f'"{n}" leads to {len(found)} things')
        return found[0]

    def facts(self, i, field, time):
        a, b = time
        for f in self.things[i]['facts']:
            if f['name'] != field or f['became'] == 'corrected': continue
            since, until = (f['since'] or '')[:10], (f['until'] or '9999')[:10]
            if since <= b and until > a: yield f

    def values(self, i, field, time):
        return [f['links_to'] or f['value'] for f in self.facts(i, field, time)]

TOKEN = re.compile(r'''\s*(?:"([^"]*)"|(today(?:[+-]\d+d)?)|(<=|>=|!=|=|<|>|\(|\)|\||,|\.\.)|(@?[\w:+-]+(?:\.(?!\.)[\w:]+)*))''')

class Parser:
    """Makes a tree of a text. The tree is what would be kept or sent, and the text is one way to write it."""
    def __init__(self, text):
        self.t, at = [], 0
        text = text.strip()
        while at < len(text):
            m = TOKEN.match(text, at)
            if not m: raise SystemExit(f'not understood: {text[at:]}')
            q, day, op, w = m.groups()
            if day: w = str(TODAY + datetime.timedelta(int(day[5:-1] or 0) if len(day) > 5 else 0))
            self.t.append(op or (w if w is not None else q)); at = m.end()
    def peek(self, n=0): return self.t[n] if n < len(self.t) else None
    def next(self): return self.t.pop(0)
    def take(self, *words):
        if self.t[:len(words)] == list(words): del self.t[:len(words)]; return True
    def question(self):
        s = self.either(); tells = []
        while self.take('|'):
            w = [self.next()]
            while self.peek() not in (None, '|'): w.append(self.next())
            tells.append([x for x in w if x != ','])
        if self.t: raise SystemExit(f'left over: {self.t}')
        return s, tells
    def either(self):
        a = self.both()
        while self.take('or'): a = ('or', a, self.both())
        return a
    def both(self):
        a = self.one()
        while True:
            if self.take('and'): a = ('and', a, self.one())
            elif self.take('but', 'not'): a = ('and', a, ('not', self.one()))
            else: return a
    def one(self):
        if self.take('('):
            s = self.either()
            if not self.take(')'): raise SystemExit('a bracket is open')
            return s
        w = self.next()
        if w == 'not': return ('not', self.one())
        if w == 'everything': return ('everything',)
        if w == 'on': return ('on', self.one() if self.peek() == '(' else ('thing', self.next()))
        if w == 'has': return ('has', self.next())
        if w == 'word': return ('word', self.next())
        if w == 'rule': return ('rule', self.next())
        if w == 'changed': return ('changed', self.next())
        if w == 'count': return ('count', self.next(), self.next(), float(self.next()))
        if w == 'during':
            a = self.next(); assert self.take('..'); b = self.next()
            return ('during', a, b, self.one())
        if w.startswith('@'): return ('thing', w[1:])
        if self.take('of'): return ('of', w, self.one())
        op = self.next()
        if op not in ('=', '!=', '<', '<=', '>', '>='): raise SystemExit(f'after {w} comes a comparison, and not {op}')
        if self.take('all'): return ('all', w, self.one())
        if self.peek() == '(' or self.peek().startswith('@'): return ('links', w, op, self.one())
        return ('compare', w, op, self.next())

def number(v):
    try: return float(v)
    except (TypeError, ValueError): return None

def compare(a, op, b):
    if isinstance(a, bool): a = str(a).lower()
    x, y = number(a), number(b)
    if x is None or y is None: x, y = str(a), str(b)
    if len(str(b)) == 4 and re.match(r'\d{4}-\d\d', str(a)): x, y = str(a)[:4], str(b)
    return {'=': x == y, '!=': x != y, '<': x < y, '<=': x <= y or str(x).startswith(str(y)), '>': x > y, '>=': x >= y}[op]

def answer(s, q, time=(str(TODAY), str(TODAY)), inside=()):
    """The one function that matters: a question in, a set of identities out. So any question can be a part of another."""
    go = lambda p, t=time: answer(s, p, t, inside)
    every = set(s.things)
    match q:
        case ('everything',): return every
        case ('thing', n): return {s.named(n)}
        case ('or', a, b): return go(a) | go(b)
        case ('and', a, b): return go(a) & go(b)
        case ('not', a): return every - go(a)
        case ('on', lists): return {m for l in go(lists) for m in s.on.get(l, [])}
        case ('has', f): return {i for i in every if s.values(i, f, time)}
        case ('word', w): return {i for i, t in s.things.items() for f in s.facts(i, 'dna:text', time) if re.search(rf'\b{w}', str(f['value']), re.I)} | {i for i in every if re.search(rf'\b{w}', str(s.name(i)), re.I)}
        case ('count', f, op, n): return {i for i in every if compare(len(s.values(i, f, time)), op, n)}
        case ('during', a, b, p): return go(p, (a, b))
        case ('changed', f): return {i for i, t in s.things.items() for x in t['facts'] if x['name'] == f and x['became'] == 'changed' and time[0] <= (x['until'] or '')[:10] <= time[1]}
        case ('of', f, p):
            if not f.endswith('+'): return {v for i in go(p) for v in s.values(i, f, time) if v in every}
            found, new = set(), go(p)
            while new:
                new = {v for i in new for v in s.values(i, f[:-1], time) if v in every} - found
                found |= new
            return found
        case ('all', f, p): want = go(p); return {i for i in every if want <= set(s.values(i, f, time))}
        case ('links', f, op, p): to = go(p); return {i for i in every if any((v in to) == (op == '=') for v in s.values(i, f, time))}
        case ('compare', f, op, v):
            def of(i):
                if not v.startswith('its.'): return [v]
                have = [i]
                for step in v[4:].split('.'): have = [x for h in have if h in every for x in s.values(h, step, time)]
                return have
            return {i for i in every for a in s.values(i, f, time) for b in of(i) if compare(a, op, b)}
        case ('rule', n):
            if n in inside: raise SystemExit('the rule goes in a circle: ' + ' -> '.join([*inside, n]))
            return answer(s, Parser(s.rules[n]).question()[0], time, (*inside, n))
    raise SystemExit(f'no such block: {q}')

def tell(s, found, tells):
    now = (str(TODAY), str(TODAY)); rows = sorted(found, key=lambda i: (len(i), i))
    val = lambda i, f: s.values(i, f, now)
    for w in tells:
        match w:
            case ['sort', f]: back = f.startswith('-'); rows.sort(key=lambda i: str((val(i, f.lstrip('-')) or [''])[0]), reverse=back)
            case ['first', n]: rows = rows[:int(n)]
            case ['show', *fs]: return ['; '.join([s.name(i)] + [f"{f}: {' / '.join(str(s.name(v)) for v in val(i, f)) or '-'}" for f in fs]) for i in rows]
            case ['count']: return [str(len(rows))]
            case ['highest', f]: return [str(max(v for i in rows for v in val(i, f)))]
            case ['sum', f]: return [str(sum(number(v) or 0 for i in rows for v in val(i, f)))]
            case [what, *rest] if 'by' in rest:
                by = rest[-1]; groups = {}
                for i in rows:
                    for g in ([i] if by == 'it' else val(i, by) or ['nothing']): groups.setdefault(s.name(g), []).append(i)
                def one(g):
                    if what == 'count': return len(g)
                    if what == 'group': return ', '.join(map(s.name, g))
                    n = [number(v) for i in g for v in val(i, rest[0])]
                    return sum(n) if what == 'sum' else sum(n) / len(n)
                return [f'{g}: {one(v)}' for g, v in groups.items()]
            case _: raise SystemExit(f'no such word after |: {w}')
    return [s.name(i) for i in rows]

def needs(q, tells, top=True):
    """Which abilities a question needs that no command of DNA has today."""
    found = set()
    if q[0] == 'or': found.add('either')
    if q[0] == 'not': found.add('not')
    if q[0] == 'on' and not (top and q[1][0] == 'thing'): found.add('list')
    if q[0] == 'has' and not top: found.add('not')
    if q[0] in ('of', 'all') or q[0] == 'links' and q[3][0] != 'thing': found.add('link')
    if q[0] == 'of' and q[1].endswith('+'): found.add('steps')
    if q[0] == 'compare' and (q[2] != '=' or q[3].startswith('its.')): found.add('compare')
    if q[0] == 'compare' and q[3].count('.') > 1 and q[3].startswith('its.'): found.add('link')
    if q[0] in ('during', 'changed'): found.add('stretch')
    if q[0] == 'count': found.add('add up')
    for part in q[1:]:
        if isinstance(part, tuple): found |= needs(part, [], False)
    for w in tells: found.add({'sort': 'compare', 'first': 'compare', 'show': 'columns'}.get(w[0], 'add up'))
    return found

def tally(file):
    by = {31: {'not', 'stretch'}, 50: {'disagree'}, 69: {'arithmetic', 'compare'}, 2: {'arithmetic'}, 9: {'arithmetic'}, 89: {'arithmetic'}}
    for line in open(file):
        if line.startswith('#') or ' | - | ' in line: continue
        n, _, text = line.split(' | ', 2)
        by[int(n)] = by.get(int(n), set()) | needs(*Parser(text).question())
    every = {a for v in by.values() for a in v}
    print(len(by), 'questions')
    for a in sorted(every, key=lambda a: -sum(a in v for v in by.values())):
        print(f"{a}: part of {sum(a in v for v in by.values())}, all that is missing in {sum(v == {a} for v in by.values())}:", *sorted(n for n, v in by.items() if a in v))
    have = set()
    while have != every:
        left = every - have
        best = max(sorted(left), key=lambda a: (sum(v <= have | {a} for v in by.values()), sum(a in v for v in by.values())))
        have.add(best); print('with', best, 'too:', sum(v <= have for v in by.values()))
    return by

if __name__ == '__main__':
    if sys.argv[1] == 'tally': tally(sys.argv[2]); raise SystemExit
    if sys.argv[1] == 'rules':
        # Names for questions: a rule in a rule, a rule read at another time, and rules that go in a circle.
        s = Store(sys.argv[2], f'{sys.argv[3]}/garden.dna', {
            'nightshades': 'grows=(@Tomato or @Potato)', 'free beds': 'on beds but not rule nightshades',
            'a': 'on beds but not rule b', 'b': 'on beds but not rule a'})
        for text in ['rule nightshades', 'rule "free beds"', 'during 2025-07-01..2025-07-01 rule "free beds"', 'rule a']:
            print(text, '->', '; '.join(tell(s, answer(s, Parser(text).question()[0]), [])), flush=True)
        raise SystemExit
    dna, folder, file = sys.argv[1:4]
    stores = {}
    for line in open(file):
        if line.startswith('#') or ' | - | ' in line: continue
        n, store, text = (x.strip() for x in line.split(' | ', 2))
        if store not in stores: stores[store] = Store(dna, f'{folder}/{store}.dna')
        q, tells = Parser(text).question()
        print(f'Q{n}: {text}\n    {"; ".join(tell(stores[store], answer(stores[store], q), tells)) or "nothing"}')
