# The most that less Bash text can save, on recorded work. usage: ceiling.py window|trials
# price of a result = its write + its carry over every later response of the same file, until a compaction
import glob, json, os, re, sys, statistics as st
from collections import defaultdict

H = os.path.expanduser('~')
F = f'{H}/.local/share/purba-1378-fixture/trials/today'
WIN = ('2026-10-25', '2026-12-01T12')
LIM = (20000, 10000, 5000, 3000)
PREVIEW = 2200
READ = re.compile(r'\b(cat|grep|rg|sed -n|head|tail|find|ls|awk|nl|git (-C \S+ )?(show|grep))\b')


def price(u):
    c = u.get('cache_creation') or {}
    h, f = c.get('ephemeral_1h_input_tokens', 0), c.get('ephemeral_5m_input_tokens', 0)
    cc = u.get('cache_creation_input_tokens', 0)
    w = 1.25 * f + 2 * h if h + f else 1.25 * cc
    return u.get('input_tokens', 0) + w + .05 * u.get('cache_read_input_tokens', 0) + 5 * u.get('output_tokens', 0)


def text(b):
    c = b.get('content')
    if isinstance(c, str):
        return c
    return ''.join(x.get('text', '') for x in c or [] if isinstance(x, dict))


def load(f, lo='', hi='~'):
    ms, order, seq, seen = {}, [], [], set()
    for l in open(f, errors='replace'):
        try:
            o = json.loads(l)
        except ValueError:
            continue
        if o.get('type') == 'system' and 'compact' in str(o.get('subtype')):
            seq.append(('compact', None))
        m = o.get('message') or {}
        if o.get('type') == 'assistant' and m.get('usage') and m.get('model') != '<synthetic>':
            if not lo <= o.get('timestamp', '') < hi:
                continue
            i = m['id']
            if i not in ms:
                ms[i] = {'u': m['usage'], 't': [], 'model': m.get('model', '')}
                order.append(i)
                seq.append(('resp', i))
            elif m['usage'].get('output_tokens', 0) > ms[i]['u'].get('output_tokens', 0):
                ms[i]['u'] = m['usage']
            for b in m.get('content') or []:
                if b.get('type') == 'tool_use' and b['id'] not in seen:
                    seen.add(b['id'])
                    ms[i]['t'].append(b)
        elif o.get('type') == 'user' and isinstance(m.get('content'), list):
            for b in m['content']:
                if b.get('type') == 'tool_result':
                    seq.append(('res', (b['tool_use_id'], text(b))))
    return ms, order, seq


TOT = defaultdict(float)
CAL = []
REREAD = [0, 0, 0]  # cut results, cut results whose file is named later, such later calls
PER = {}


def run(f, lo='', hi='~', first=False, key='all'):
    ms, order, seq = load(f, lo, hi)
    if not order:
        return
    N = len(order)
    ctx, cr, wm = [], [], []
    sub = '/subagents/' in f
    for i in order:
        u = ms[i]['u']
        c = u.get('cache_creation') or {}
        ctx.append(u.get('input_tokens', 0) + u.get('cache_creation_input_tokens', 0) + u.get('cache_read_input_tokens', 0))
        cr.append(u.get('cache_read_input_tokens', 0))
        wm.append(2 if c.get('ephemeral_1h_input_tokens', 0) > c.get('ephemeral_5m_input_tokens', 0) else 1.25)
    P = 0
    for k, i in enumerate(order):
        p = price(ms[i]['u'])
        if k == 0 and first:
            c = ms[i]['u'].get('cache_creation') or {}
            p -= 1.95 * c.get('ephemeral_1h_input_tokens', 0) + 1.2 * c.get('ephemeral_5m_input_tokens', 0)
        P += p
    s = PER.setdefault(key, defaultdict(float))
    s['price'] += P
    s['resp'] += N
    tool = {t['id']: (t, k) for k, i in enumerate(order) for t in ms[i]['t']}
    got = defaultdict(int)
    for kind, v in seq:
        if kind == 'res' and v[0] in tool:
            got[tool[v[0]][1]] += len(v[1])
    for k in range(N - 1):
        d = ctx[k + 1] - ctx[k]
        if got[k] > 8000 and len(ms[order[k]]['t']) and d > 0:
            CAL.append((d - ms[order[k]]['u'].get('output_tokens', 0)) / got[k])
    k = -1
    seen_lines = set()

    def carry(j):
        """price of one token that enters at response j+1 and stays"""
        if j + 1 >= N:
            return 0.0, 0
        base, tot, n = ctx[j + 1], float(wm[j + 1]), 0
        for q in range(j + 2, N):
            if ctx[q] < base * .7:
                break
            tot += .05 if cr[q] >= ctx[j] * .98 else wm[q]
            n += 1
        return tot, n

    memo = {}
    persisted = []
    for kind, v in seq:
        if kind == 'compact':
            seen_lines = set()
        elif kind == 'resp':
            k += 1
            for t in ms[v]['t']:
                q = json.dumps(t['input'])
                for pz in persisted:
                    if pz[0] in q:
                        pz[1] += 1
        else:
            tid, x = v
            if tid not in tool:
                continue
            t, j = tool[tid]
            if j not in memo:
                memo[j] = carry(j)
            c, _ = memo[j]
            n = len(x)
            if t['name'] in ('Bash', 'Read'):
                # a line of 20+ characters that the same context already holds
                dup = 0
                for ln in x.split('\n'):
                    b = re.sub(r'^\s*\d+[\t:\-]', '', ln).strip()
                    if len(b) >= 20:
                        if b in seen_lines:
                            dup += len(ln) + 1
                        seen_lines.add(b)
                s['dup'] += c * dup
                s['dupc'] += dup
                s['readbash'] += c * n
                s['rbc'] += n
            if t['name'] == 'Bash':
                s['bash'] += c * n
                cmd = t['input'].get('command', '')
                if READ.search(cmd):
                    s['bashread'] += c * n
                for L in LIM:
                    if n > L:
                        s[f'prev{L}'] += c * (n - PREVIEW)
                        s[f'trim{L}'] += c * (n - L)
                        s[f'n{L}'] += 1
                        # one more response: it reads the whole context and writes about 200 tokens
                        s[f'extra{L}'] += .05 * ctx[min(j + 1, N - 1)] + 5 * 200
                        s[f'back{L}'] += c * n
                if 'persisted-output' in x:
                    mm = re.search(r'saved to: (\S+)', x)
                    if mm:
                        persisted.append([os.path.basename(mm.group(1)), 0])
    for pz in persisted:
        REREAD[0] += 1
        REREAD[1] += pz[1] > 0
        REREAD[2] += pz[1]


if sys.argv[1] == 'trials':
    for d in sorted(os.listdir(F)):
        if d.startswith('INV'):
            continue
        a = open(f'{F}/{d}/start').read().strip()
        for f in glob.glob(f'{F}/{d}/claude/projects/**/*.jsonl', recursive=True):
            if os.path.getmtime(f) < os.path.getmtime(f'{F}/{d}/start'):
                continue
            sub = '/subagents/' in f
            if d[0] == 'p' and not sub:
                continue
            run(f, a, '~', not sub, d.split('-')[0])
else:
    for f in glob.glob(f'{H}/.claude/projects/*kalonji*/**/*.jsonl', recursive=True):
        run(f, *WIN, key='sub' if '/subagents/' in f else 'main')

tpc = st.median(CAL)
print(f'tokens per character: {tpc:.3f} (median of {len(CAL)} responses with > 8,000 characters)')
every = defaultdict(float)
for v in PER.values():
    for a, b in v.items():
        every[a] += b
for name, s in list(PER.items()) + [('ALL', every)]:
    P = s['price']
    g = lambda a: 100 * tpc * s[a] / P
    print(f"\n{name}: price {P/1e6:.1f}M, {int(s['resp'])} responses")
    print(f"  every Bash result gone {g('bash'):.1f}% | Bash reads gone {g('bashread'):.1f}% | Bash+Read gone {g('readbash'):.1f}%")
    print(f"  lines already in context {g('dup'):.1f}% ({100*s['dupc']/max(1,s['rbc']):.0f}% of Bash+Read characters)")
    for L in LIM:
        e = 100 * s[f'extra{L}'] / P
        b = g(f'back{L}')
        print(f"  limit {L:>6}: cut {int(s[f'n{L}']):>6} results | preview, never read again {g(f'prev{L}'):5.1f}% | trimmed to the limit {g(f'trim{L}'):5.1f}% | each read again whole: {g(f'prev{L}')-e-b:+.1f}%")
print('\nrecorded cut results', REREAD[0], '| file named by a later call', REREAD[1], '| such calls', REREAD[2])
