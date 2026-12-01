# lenient bound. LOOSE: any response with >=1 tool call that reads/searches and has no build/test/commit/write step.
# ANY: any response where some call reads the tree, even mixed with a write. scratch/log reads counted too in ANY.
# modes: trials | sessions FILE...
import json,glob,os,re,sys
R=os.path.expanduser('~/.local/share/purba-1378-fixture/trials/today')
H=re.compile(r"<<-?\s*['\"]?(\w+)['\"]?.*?\n\1\b",re.S)
DO=re.compile(r'\bmise (run|exec|x)\b|\bcargo\b|\bbats\b|git [^|;&\n]*\b(commit|push|rebase)\b|sed -i|\bperl\b')
RD=re.compile(r'\b(cat|grep|rg|sed -n|head|tail|find|ls|awk|nl|git (-C \S+ )?(show|grep|diff|log|blame)|wc)\b')
def price(u):
  c=u.get('cache_creation') or {}
  h=c.get('ephemeral_1h_input_tokens',0);f=c.get('ephemeral_5m_input_tokens',0)
  w=1.25*f+2*h if h+f else 1.25*u.get('cache_creation_input_tokens',0)
  return u.get('input_tokens',0)+w+.05*u.get('cache_read_input_tokens',0)+5*u.get('output_tokens',0)
def isread(t,mode):
  if t['name'] in('Read','Grep','Glob'): return True
  if t['name']!='Bash': return False
  c=H.sub('',t['input'].get('command',''))
  if mode=='any': return bool(RD.search(c))
  return bool(RD.search(c)) and not DO.search(c)
def run(f,a='',upto=None,first=False):
  ms={};order=[];res={}
  for n,l in enumerate(open(f)):
    if upto and n>=upto: break
    try:o=json.loads(l)
    except: continue
    if a and o.get('timestamp','')<a: continue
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
  P=0;out={'loose':0,'any':0};cnt={'loose':0,'any':0};N=len(order)
  for k,i in enumerate(order):
    x=ms[i];u=x['u'];p=price(u)
    if k==0 and first:
      c=u.get('cache_creation') or {};p-=1.95*c.get('ephemeral_1h_input_tokens',0)+1.2*c.get('ephemeral_5m_input_tokens',0)
    P+=p
    if not x['t']: continue
    for md in out:
      rs=[t for t in x['t'] if isread(t,md)]
      if not rs: continue
      car=sum(res.get(t['id'],0) for t in rs)/2.6*((1.25 if '/subagents/' in f else 2)+.05*(N-k-1))
      sv=car
      if len(rs)==len(x['t']):
        o=u.get('output_tokens',0);cnt[md]+=1
        sv+=.05*u.get('cache_read_input_tokens',0)+5*o+.05*o*(N-k-1)
      out[md]+=min(sv,p+car)
  return P,out['loose'],out['any'],cnt['loose'],cnt['any'],N
def add(a,b): return [x+y for x,y in zip(a,b)]
def show(n,v):
  if v[0]: print(f'{n}: price={v[0]/1e6:.2f}M  LOOSE(all reads/searches gone)={100*v[1]/v[0]:.1f}% ({v[3]}/{v[5]} resp)  ANY(mixed too)={100*v[2]/v[0]:.1f}%')
if sys.argv[1]=='trials':
  T=[0]*6
  for d in sorted(os.listdir(R)):
    if d.startswith('INV'): continue
    a=open(f'{R}/{d}/start').read().strip();v=[0]*6
    for f in glob.glob(f'{R}/{d}/claude/projects/**/*.jsonl',recursive=True):
      if os.path.getmtime(f)<os.path.getmtime(f'{R}/{d}/start'): continue
      s='/subagents/' in f
      if d[0]=='p' and not s: continue
      v=add(v,run(f,a,first=not s))
    show(d,v);T=add(T,v)
  show('ALL',T)
else:
  T=[0]*6
  for f in sys.argv[2:]:
    v=run(f)
    for g in glob.glob(f[:-6]+'/subagents/*.jsonl'): v=add(v,run(g))
    show(os.path.basename(f)[:8],v);T=add(T,v)
  show('ALL',T)
