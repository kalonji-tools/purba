"""Rebuild the memory folder as it stood at a cut. usage: freeze_memory.py CUT_ISO SESSION.jsonl CUT_LINE OUT
Forward replay of Write/Edit for files born before the cut, reverse replay of later Edits otherwise.
shortcut: a Bash append to a note is not replayed; upgrade if a trial reads such a note."""
import json, pathlib, shutil, sys, glob, datetime
cut, sess, cutline, out = sys.argv[1], sys.argv[2], int(sys.argv[3]), pathlib.Path(sys.argv[4])
PROJ = pathlib.Path('/home/snregales/.claude/projects/-home-snregales-Projects-kalonji-tools')
MEM = str(PROJ / 'memory') + '/'
TODAY = pathlib.Path('/home/snregales/.local/share/purba-1378-fixture/src/memory-today')
ts = lambda s: datetime.datetime.fromisoformat(s.replace('Z', '+00:00')).timestamp()
cutt = ts(cut)
ev, err = [], set()
for f in glob.glob(str(PROJ / '**/*.jsonl'), recursive=True):
    if pathlib.Path(f).stat().st_mtime < cutt - 3 * 86400: continue
    for line in open(f, errors='replace'):
        if 'memory/' not in line and 'is_error' not in line: continue
        try: d = json.loads(line)
        except ValueError: continue
        c = (d.get('message') or {}).get('content')
        if not isinstance(c, list) or 'timestamp' not in d: continue
        for b in c:
            if not isinstance(b, dict): continue
            if b.get('type') == 'tool_result' and b.get('is_error'): err.add(b['tool_use_id'])
            if b.get('type') == 'tool_use' and b['name'] in ('Write', 'Edit') and b['input'].get('file_path', '').startswith(MEM):
                ev.append((d['timestamp'], b['id'], b['name'], b['input']))
seen, E = set(), []
for e in sorted(ev, key=lambda e: e[0]):
    if e[1] in err or e[1] in seen: continue
    seen.add(e[1]); E.append(e)
def rep(s, a, b, all_): return s.replace(a, b) if all_ else s.replace(a, b, 1)
shutil.copytree(TODAY, out)
for p in sorted(out.iterdir()):
    if p.name == 'MEMORY.md' or not p.is_file() or p.stat().st_mtime <= cutt: continue
    evs = [e for e in E if e[3]['file_path'] == MEM + p.name]
    pre = [e for e in evs if ts(e[0]) <= cutt]; post = [e for e in evs if ts(e[0]) > cutt]
    miss = 0; state = None
    if any(e[2] == 'Write' for e in pre):
        for e in pre:
            if e[2] == 'Write': state = e[3]['content']
            elif state is not None:
                a = e[3]['old_string']
                if a in state: state = rep(state, a, e[3]['new_string'], e[3].get('replace_all'))
                else: miss += 1
        how = 'forward'
    elif post and post[0][2] == 'Write' and not pre:
        how = 'removed (born later)'
    else:
        state = p.read_text()
        for e in reversed(post):
            a = e[3]['new_string'] if e[2] == 'Edit' else None
            if a and a in state: state = rep(state, a, e[3]['old_string'], False)
            else: miss += 1
        how = 'reverse'
    print(f'{how:22} miss={miss} pre={len(pre)} post={len(post)} {p.name}')
    p.unlink()
    if state is not None: p.write_text(state)
# MEMORY.md: what the session held at its start, plus its own edits up to the cut
state = None; miss = 0
for n, line in enumerate(open(sess), 1):
    if n >= cutline: break
    d = json.loads(line); a = d.get('attachment') or {}
    if a.get('type') == 'instructions' and state is None:
        state = [f['content'] for f in a['files'] if f['path'].endswith('/memory/MEMORY.md')][0]
start = None
for line in open(sess):
    d = json.loads(line)
    if (d.get('attachment') or {}).get('type') == 'instructions': start = ts(d['timestamp']); break
k = 0
for e in E:
    if e[3]['file_path'].endswith('/MEMORY.md') and start < ts(e[0]) <= cutt:
        if e[2] == 'Write': state = e[3]['content']; k += 1
        elif e[3]['old_string'] in state: state = rep(state, e[3]['old_string'], e[3]['new_string'], e[3].get('replace_all')); k += 1
        else: miss += 1
(out / 'MEMORY.md').write_text(state)
print(f'MEMORY.md: {len(state.encode())} bytes, {k} edits replayed, {miss} missed')
