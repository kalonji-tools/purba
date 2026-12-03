# Recorded-work ceiling of a fresh session at the first build prompt. Price in API-weighted tokens.
import json,glob,os,re,sys,statistics as st
P=os.path.expanduser('~/.claude/projects')
A,B='2026-10-25','2026-12-02'
def price(u):
  c=u.get('cache_creation') or {}
  h=c.get('ephemeral_1h_input_tokens',0);f=c.get('ephemeral_5m_input_tokens',0)
  w=1.25*f+2*h if h+f else 1.25*u.get('cache_creation_input_tokens',0)
  return u.get('input_tokens',0)+w+.05*u.get('cache_read_input_tokens',0)+5*u.get('output_tokens',0)
def ctx(u): return u.get('input_tokens',0)+u.get('cache_creation_input_tokens',0)+u.get('cache_read_input_tokens',0)
seen=set()
def load(f):
  ms={};ev=[]
  for l in open(f,errors='replace'):
    try:o=json.loads(l)
    except: continue
    m=o.get('message') or {}
    t=o.get('timestamp','')
    if o.get('type')=='assistant' and m.get('usage') and m.get('model')!='<synthetic>':
      i=m['id']
      if i not in ms: ms[i]={'id':i,'t':t,'u':m['usage'],'tools':[],'k':'a'};ev.append(ms[i])
      if m['usage'].get('output_tokens',0)>=ms[i]['u'].get('output_tokens',0): ms[i]['u']=m['usage']
      ms[i]['tools']+=[b for b in m['content'] if b.get('type')=='tool_use']
    elif o.get('type')=='user' and not o.get('isMeta') and not o.get('isSidechain') and not o.get('isCompactSummary'):
      c=m.get('content')
      s=c if isinstance(c,str) else ' '.join(b.get('text','') for b in c if b.get('type')=='text') if isinstance(c,list) and not any(b.get('type')=='tool_result' for b in c) else None
      if s and s.strip() and ((o.get('origin') or {}).get('kind')=='human' or s.lstrip().startswith('<command-')):
        ev.append({'k':'p','t':t,'s':s.strip()})
  return ev
PB='/home/snregales/Projects/kalonji-tools/purba'
def isbuild(tl):
  for t in tl:
    i=t.get('input',{})
    if t['name'] in('Edit','Write') and str(i.get('file_path','')).startswith(PB): return True
    if t['name']=='Bash' and re.search(r'git [^|;&\n]*\bcommit\b(?! -h)',i.get('command','')): return True
  return False
def q(x,p): x=sorted(x);return x[int(p*(len(x)-1))]
rows=[];TOT=0;n_s=0
subs_all=0
for f in sorted(glob.glob(P+'/*kalonji-tools*/*.jsonl'),key=os.path.getmtime):
  ev=[e for e in load(f) if e['k']=='p' or e['id'] not in seen]
  for e in ev:
    if e['k']=='a': seen.add(e['id'])
  a=[e for e in ev if e['k']=='a' and A<=e['t']<B]
  if not a: continue
  n_s+=1
  main=sum(price(e['u']) for e in a)
  sub=[]
  for g in glob.glob(f[:-6]+'/subagents/*.jsonl')+glob.glob(f[:-6]+'/subagents/**/*.jsonl',recursive=True):
    for e in load(g):
      if e['k']=='a' and e['id'] not in seen and A<=e['t']<B: seen.add(e['id']);sub.append(e)
  TOT+=main+sum(price(e['u']) for e in sub)
  # segments
  segs=[];cur={'s':'','r':[]}
  for e in ev:
    if e['k']=='p': segs.append(cur);cur={'s':e['s'],'r':[]}
    elif A<=e['t']<B: cur['r'].append(e)
  segs.append(cur)
  for k,s in enumerate(segs):
    if s['r'] and isbuild([t for e in s['r'] for t in e['tools']]):
      rest=[e for x in segs[k:] for e in x['r']]
      C0=ctx(rest[0]['u']);F=ctx(a[0]['u']);t0=rest[0]['t']
      own=[e for e in s['r']]
      subs=sum(price(e['u']) for e in sub if e['t']>=t0)
      rows.append(dict(f=os.path.basename(f)[:8],k=k,s=s['s'][:60].replace('\n',' '),C0=C0,F=F,first=price(a[0]['u']),
        n=len(rest),w=sum(price(e['u']) for e in rest),nseg=len(own),wseg=sum(price(e['u']) for e in own),sub=subs,gap=k,
        minc=min(ctx(e['u']) for e in rest), comp=sum(1 for x,y in zip(rest,rest[1:]) if ctx(y['u'])<0.6*ctx(x['u']))))
      break
json.dump(rows,open('rows.json','w'))
print('sessions',n_s,'TOTAL %.0fM'%(TOT/1e6),'with a build start',len(rows),'compactions inside',sum(r['comp']>0 for r in rows))
late=[r for r in rows if r['C0']>r['F']+30e3]
early=[r for r in rows if r['C0']<=r['F']+30e3]
print('late starts (C0>F+30K)',len(late),'early',len(early))
for nm,x in(('late',late),('early',early)):
  if x: print(nm,'C0 med %.0fK p90 %.0fK'%(q([r['C0'] for r in x],.5)/1e3,q([r['C0'] for r in x],.9)/1e3),'n med',q([r['n'] for r in x],.5),'price to end %.0fM'%(sum(r['w']+r['sub'] for r in x)/1e6),'med %.2fM'%(q([r['w']+r['sub'] for r in x],.5)/1e6))
for R in(0,20e3,50e3,100e3,150e3):
  def net(r,seg=False):
    n=r['nseg'] if seg else r['n']
    g=.05*(r['C0']-r['F'])*n
    c=r['first']+2*R+.05*R*n+5*4e3+.05*r['C0']  # new startup, reread, writing 4K of state
    return g-c
  b=sum(net(r) for r in late);c=sum(max(0,net(r)) for r in late);pw=sum(r['w']+r['sub'] for r in late)
  d=sum(net(r,True) for r in late)
  print('R=%3dK net to end %.1fM = %.1f%% of all, %.1f%% of these builds | only where it pays %.1f%% (%d of %d) | cut segment only %.1f%%'%(R/1e3,b/1e6,100*b/TOT,100*b/pw,100*c/TOT,sum(net(r)>0 for r in late),len(late),100*d/TOT))
from collections import Counter
print(Counter(r['s'].lower()[:22] for r in late).most_common(25))
