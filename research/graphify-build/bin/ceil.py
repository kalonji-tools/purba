# upper bound: every response that only reads/searches the tree vanishes, with the later carry of its results and its own output
import json,glob,os,re,sys
R=os.path.expanduser('~/.local/share/purba-1378-fixture/trials/today')
WR=re.compile(r'\bmise\b|cargo|\bbats\b|git (commit|push|add|rebase|fetch|reset|checkout|switch|stash|apply|worktree)|\bwt\b|pytest|python3?\b|uv run|>\s*[\w"$/]|\btee\b|\bmv\b|\bcp\b|\brm\b|sed -i|perl|mkdir|\bgh\b|node\b')
RD=re.compile(r'\b(cat|grep|rg|sed -n|head|tail|find|ls|awk|nl|git show|git grep|git diff|git log|git blame|wc)\b')
# a search that a graph could replace: names the tree, not a log / tool-results / scratch
OUT=re.compile(r'tool-results|scratchpad|/tmp/|\.log\b')
def price(u):
  c=u.get('cache_creation') or {}
  h=c.get('ephemeral_1h_input_tokens',0);f=c.get('ephemeral_5m_input_tokens',0)
  w=1.25*f+2*h if h+f else 1.25*u.get('cache_creation_input_tokens',0)
  return u.get('input_tokens',0)+w+.05*u.get('cache_read_input_tokens',0)+5*u.get('output_tokens',0)
tot={}
for d in sorted(os.listdir(R)):
  if d.startswith('INV'): continue
  a=open(f'{R}/{d}/start').read().strip()
  P=S1=S2=0;nr=nt=0;gr=0
  fs=[f for f in glob.glob(f'{R}/{d}/claude/projects/**/*.jsonl',recursive=True) if os.path.getmtime(f)>os.path.getmtime(f'{R}/{d}/start')]
  for f in fs:
    sub='/subagents/' in f
    if d[0]=='p' and not sub: continue
    ms={};order=[];res={}
    for l in open(f):
      try:o=json.loads(l)
      except: continue
      if o.get('timestamp','')<a: continue
      m=o.get('message') or {}
      if o.get('type')=='assistant' and m.get('usage') and m.get('model')!='<synthetic>':
        i=m['id']
        if i not in ms: ms[i]={'u':m['usage'],'t':[]};order.append(i)
        ms[i]['u']=max(ms[i]['u'],m['usage'],key=lambda u:u.get('output_tokens',0))
        ms[i]['t']+=[b for b in m['content'] if b['type']=='tool_use']
      elif o.get('type')=='user' and isinstance(m.get('content'),list):
        for b in m['content']:
          if b.get('type')=='tool_result':
            res[b['tool_use_id']]=len(b['content'] if isinstance(b['content'],str) else ''.join(x.get('text','') for x in b['content'] or []))
    n=len(order)
    for k,i in enumerate(order):
      x=ms[i];p=price(x['u'])
      if k==0 and not sub:
        c=x['u'].get('cache_creation') or {}
        p-=1.95*c.get('ephemeral_1h_input_tokens',0)+1.2*c.get('ephemeral_5m_input_tokens',0)
      P+=p;nt+=1
      if not x['t']: continue
      def rd(t):
        if t['name'] in('Read','Grep','Glob'): return not OUT.search(json.dumps(t['input']))
        if t['name']!='Bash': return False
        c=t['input'].get('command','')
        c2=re.sub(r'\d?>\s*&?\s*(/dev/null|\d)','',c)
        return bool(RD.search(c2)) and not WR.search(c2) and not OUT.search(c2)
      toks=sum(res.get(t['id'],0) for t in x['t'])/3
      # carried read price of the results over the rest of the file, plus their write
      car=toks*((1.25 if sub else 2)+.05*(n-k-1))
      if all(rd(t) for t in x['t']):
        nr+=1
        out=x['u'].get('output_tokens',0)
        # response gone: its cache read + output + carry of that output + carry of result
        S1+=.05*x['u'].get('cache_read_input_tokens',0)+5*out+out*.05*(n-k-1)+car
        S2+=car
  s=d.split('-')[0]
  tot.setdefault(s,[]).append((P,S1,S2,nt,nr))
  print(f'{d} price={P/1e6:.2f}M tree-read responses {nr}/{nt} all-gone={100*S1/P:.0f}% results-only={100*S2/P:.0f}%')
A=[sum(z[j] for v in tot.values() for z in v) for j in range(5)]
print('ALL',f'{100*A[1]/A[0]:.1f}% gone-ceiling, results only {100*A[2]/A[0]:.1f}%, responses {A[4]}/{A[3]}')
g=[sum(z[1] for z in v)/sum(z[0] for z in v) for v in tot.values()]
print('mean of steps',sum(g)/len(g))
