"""Price of the responses that came right after a tool result with the 403 (an upper bound: each also did other work)."""
import json, sys, glob
for d in sys.argv[1:]:
    tot = n = 0; seen = set()
    for f in glob.glob(d + '/claude/projects/**/*.jsonl', recursive=True):
        flag = False
        for l in open(f):
            try: r = json.loads(l)
            except ValueError: continue
            if r.get('timestamp', '') < open(d + '/start').read().strip(): continue
            c = (r.get('message') or {}).get('content')
            if r.get('type') == 'user' and 'API rate limit' in json.dumps(c): flag = True
            elif r.get('type') == 'assistant' and flag and r['message']['id'] not in seen:
                u = r['message']['usage']; cc = u.get('cache_creation') or {}
                tot += u.get('input_tokens', 0) + 2*cc.get('ephemeral_1h_input_tokens', 0) + 1.25*cc.get('ephemeral_5m_input_tokens', 0) + .05*u.get('cache_read_input_tokens', 0) + 5*u.get('output_tokens', 0)
                n += 1; seen.add(r['message']['id']); flag = False
    print(d.split('/')[-1], n, f'{tot/1e6:.3f}M')
