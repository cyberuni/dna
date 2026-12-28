"""Asks, erases, copies, checks and prepares a large store through the service, as agents do, and times it.

    python3 benches/words.py ask|erase|copy|check|prepare <dna> <folder>

The folder is one that `cargo bench --bench words` made. `erase` and `prepare` change the store, so give them a copy.
"""

import json, os, random, sqlite3, subprocess, sys, threading, time

what, DNA, folder = sys.argv[1:4]
store = os.path.join(folder, 'dna.db')
names = dict((line.split()[0], line.split()[1:]) for line in open(os.path.join(folder, 'names.txt')))
env = dict(os.environ, HOME=folder, DNA_STORE=store)


def told(*args):
    out = subprocess.run([DNA, *args, '--format', 'json'], env=env, capture_output=True, text=True)
    assert out.returncode == 0, out.stdout + out.stderr
    return json.loads(out.stdout)


def whole(number):
    mark = sqlite3.connect(f'file:{store}?mode=ro', uri=True)
    found = mark.execute('select mark from mark order by first limit 1').fetchone()[0]
    mark.close()
    return f'{found}/{number}'


class Agent:
    def __init__(self):
        args = [DNA, '--store', store, 'mcp', '--by', whole(names['fixed'][1])]
        self.process = subprocess.Popen(args, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)

    def call(self, tool, arguments):
        params = {'name': tool, 'arguments': arguments}
        line = {'jsonrpc': '2.0', 'id': 1, 'method': 'tools/call', 'params': params}
        self.process.stdin.write(json.dumps(line) + '\n')
        self.process.stdin.flush()
        heard = json.loads(self.process.stdout.readline())['result']
        assert not heard['isError'], heard
        return heard['structuredContent']


def word(rank):
    left, out = rank * 7 + 3, ''
    while left:
        of = left % 75
        out += 'bdfghklmnprstvz'[of // 5] + 'aeiou'[of % 5]
        left //= 75
    return out


def shown(label, waits):
    waits = sorted(waits)
    at = lambda part: waits[min(len(waits) - 1, int(len(waits) * part))] * 1000
    print(f'{label:34} n={len(waits):5} p50 {at(.5):8.1f} ms  p99 {at(.99):8.1f} ms  most {waits[-1] * 1000:8.1f} ms', flush=True)


def load():
    return open('/proc/loadavg').read().strip()


def timed(agent, tool, arguments):
    begun = time.perf_counter()
    answer = agent.call(tool, arguments)
    return time.perf_counter() - begun, answer


ASKED = {'view': 'nb'}


def search(agent, words, part=None):
    arguments = {'words': words, 'asked': ASKED}
    if part:
        arguments['part'] = part
    took, answer = timed(agent, 'dna_words', arguments)
    return took, answer['answers'][0]


def ask():
    random.seed(7)
    common = lambda: word(random.randrange(50))
    mid = lambda: word(random.randrange(500, 5000))
    rare = lambda: word(random.randrange(20_000, 200_000))
    letter = lambda: random.choice('bdfghklmnprstvz')
    kinds = [
        ('a common word', common),
        ('a word of middle rank', mid),
        ('a rare word', rare),
        ('two common words', lambda: f'{common()} {common()}'),
        ('a common and a rare word', lambda: f'{common()} {rare()}'),
        ('two words of middle rank', lambda: f'{mid()} {mid()}'),
        ('one letter', letter),
        ('two words of one letter', lambda: f'{letter()} {letter()}'),
        ('a word of another view only', lambda: 'zyxwv'),
        ('that word and a common one', lambda: f'zyxwv {common()}'),
        ('no datum says it', lambda: 'qqq' + mid()),
    ]
    agent = Agent()
    print('load', load())
    dropped = ['dd', f'if={store}', 'iflag=nocache', 'count=0', 'status=none']
    agent.call('dna_words', {'words': 'warm', 'asked': ASKED})
    subprocess.run(dropped, check=True)
    shown('first after dropping the cache', [search(agent, common())[0] for _ in range(1)])
    everything = []
    for label, make in kinds:
        waits, parts, matched, short = [], [], [], 0
        for _ in range(300):
            words = make()
            took, answer = search(agent, words)
            waits.append(took)
            matched.append(len(answer['datums']))
            if answer.get('next') is not None:
                short += 1
                parts.append(search(agent, words, {'from': answer['next']})[0])
        shown(label, waits)
        if parts:
            shown(f'  its next part', parts)
        print(f'    matches {sum(matched) / len(matched):.1f} on average; {short} go on')
        everything += waits + parts
    shown('all', everything)
    shown('the last part, common word', [search(agent, common(), {'from': 'last'})[0] for _ in range(100)])
    print('load', load())


def capture(agent, content):
    thing = whole(names['things'][random.randrange(300)])
    datums = [{'content': content, 'connects': {'subject': thing, 'field': whole(names['fixed'][3])}}]
    return timed(agent, 'dna_capture', {'datums': datums, 'view': 'nb'})


def erase():
    agent = Agent()
    last = sqlite3.connect(f'file:{store}?mode=ro', uri=True)
    random.seed(11)
    texts = []
    while len(texts) < 200:
        most = last.execute('select max(id) from datum').fetchone()[0]
        found = last.execute('select id from datum where id >= ? and typeof(content) = ? limit 1',
                             (random.randrange(1, most), 'text')).fetchone()
        if found:
            texts.append(found[0])
    last.close()
    print('load', load())
    by = whole(names['fixed'][1])
    waits = [timed(agent, 'dna_erase', {'datums': [whole(one)], 'by': by, 'yes': True})[0] for one in texts]
    shown('erase of one text', waits)
    print(f'    {sum(wait > .25 for wait in waits)} took more than 250 ms')
    print('load', load())


def every_100ms(stop, one, waits):
    agent, begun, at = Agent(), time.perf_counter(), 0
    while not stop.is_set():
        due = begun + at * .1
        time.sleep(max(0, due - time.perf_counter()))
        one(agent)
        waits.append(time.perf_counter() - due)
        at += 1


def during(command, ones):
    stop, threads, waits = threading.Event(), [], {}
    for label, one in ones:
        waits[label] = []
        threads.append(threading.Thread(target=every_100ms, args=(stop, one, waits[label]), daemon=True))
        threads[-1].start()
    time.sleep(1)
    print('load', load())
    begun = time.perf_counter()
    answer = told(*command)
    took = time.perf_counter() - begun
    stop.set()
    for thread in threads:
        thread.join()
    print(f'{" ".join(command[:2])}: {took:.1f} s')
    for label, found in waits.items():
        shown(f'  {label} meanwhile', found)
    print('load', load())
    return answer


def captured(agent):
    capture(agent, 'during the work on the store')


def asked(agent):
    thing = whole(names['things'][random.randrange(300)])
    agent.call('dna_state', {'thing': thing, 'asked': ASKED})


def copy():
    to = os.path.join(folder, 'copy.dna')
    during(['store', 'copy', to, '--by', whole(names['fixed'][1])], [('capture', captured), ('state of a thing', asked)])
    os.remove(to)


def check():
    answer = during(['store', 'check'], [('capture', captured)])
    print('whole', answer['whole'], 'datums', answer['datums'], answer['problems'])


def prepare():
    subprocess.run([DNA, 'service', 'stop'], env=env, check=True, capture_output=True)
    file = sqlite3.connect(store)
    file.execute("update prepared set rule = 'another'")
    file.commit()
    file.close()

    def left():
        file = sqlite3.connect(f'file:{store}?mode=ro', uri=True, timeout=30)
        found = file.execute('select upto from prepared').fetchone()[0]
        file.close()
        return found

    print('load', load())
    begun = time.perf_counter()
    agent = Agent()
    took, _ = search(agent, word(1))
    print(f'first question, which starts the service and the preparing: {(time.perf_counter() - begun):.1f} s')
    stop, waits = threading.Event(), []
    thread = threading.Thread(target=every_100ms, args=(stop, captured, waits), daemon=True)
    thread.start()
    questions = []
    while left():
        questions.append(search(agent, word(random.randrange(5000)))[0])
        time.sleep(1)
    print(f'prepared in {time.perf_counter() - begun:.0f} s')
    stop.set()
    thread.join()
    shown('  capture meanwhile', waits)
    shown('  question meanwhile', questions)
    print('load', load())


{'ask': ask, 'erase': erase, 'copy': copy, 'check': check, 'prepare': prepare}[what]()
subprocess.run([DNA, 'service', 'stop'], env=env, check=True, capture_output=True)
