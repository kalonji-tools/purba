# 1) how much a build reads before its first edit. 2) pre-cut tool text about the files edited after. 3) simulated restarts.
import json,glob,os,re,io,contextlib
with contextlib.redirect_stdout(io.StringIO()): exec(open('ceil.py').read())
def results(f):
  r={}
  for l in open(f,errors='replace'):
    try:o=json.loads(l)
    except: continue
    c=(o.get('message') or {}).get('content')
    if o.get('type')=='user' and isinstance(c,list):
      for b in c:
        if b.get('type')=='tool_result':
          r[b['tool_use_id']]=len(b['content'] if isinstance(b['content'],str) else ''.join(x.get('text','') for x in b['content'] or []))
  return r
seen=set();E1=[];L1=[];RR=[];SEG=[]
def firstedit(rest):
  for j,e in enumerate(rest):
    if isbuild(e['tools']): return j
for f in sorted(glob.glob(P+'/*kalonji-tools*/*.jsonl'),key=os.path.getmtime):
  ev=[e for e in load(f) if e['k']=='p' or e['id'] not in seen]
  for e in ev:
    if e['k']=='a': seen.add(e['id'])
  a=[e for e in ev if e['k']=='a' and A<=e['t']<B]
  if not a: continue
  segs=[];cur=[]
  for e in ev:
    if e['k']=='p': segs.append(cur);cur=[]
    elif A<=e['t']<B: cur.append(e)
  segs.append(cur)
  F=ctx(a[0]['u']);first=price(a[0]['u'])
  SEG.append((F,first,[[(ctx(e['u'])) for e in s] for s in segs if s]))
  for k,s in enumerate(segs):
    if s and isbuild([t for e in s for t in e['tools']]):
      rest=[e for x in segs[k:] for e in x];pre=[e for x in segs[:k] for e in x]
      j=firstedit(rest);g=ctx(rest[j]['u'])-ctx(rest[0]['u'])
      if ctx(rest[0]['u'])>F+30e3:
        L1.append((g,j))
        fs={os.path.basename(t['input'].get('file_path','')) for e in rest for t in e['tools'] if t['name'] in('Edit','Write') and t['input'].get('file_path','').startswith(PB)}
        if fs:
          r=results(f)
          ch=sum(r.get(t['id'],0) for e in pre for t in e['tools'] if any(x in json.dumps(t['input']) for x in fs))
          RR.append(ch/3.1)
      else: E1.append((g,j))
      break
for nm,x in(('early: growth before 1st edit',E1),('late: growth before 1st edit',L1)):
  print(nm,'n',len(x),'med %.0fK p90 %.0fK'%(q([g for g,_ in x],.5)/1e3,q([g for g,_ in x],.9)/1e3),'responses med',q([j for _,j in x],.5))
print('pre-cut tool text on the files edited later: n',len(RR),'med %.0fK p25 %.0fK p75 %.0fK tokens'%(q(RR,.5)/1e3,q(RR,.25)/1e3,q(RR,.75)/1e3))
print('restart at a person prompt when context > T, with R tokens refound (incl. old reads once): % of all price')
for R in(0,20e3,50e3,100e3):
  row=[]
  for T in(100e3,150e3,200e3,250e3,300e3,400e3):
    g=0;k=0
    for F,first,ss in SEG:
      off=0
      for i,s in enumerate(ss):
        c=s[0]-off
        if i and c>T and T>F+R:
          cost=first+2*R+5*4e3+.05*c; off=s[0]-F-R; k+=1; g-=cost
        g+=.05*off*len(s) if off>0 and min(s)>off else 0
    row.append('T=%dK %.1f%%(%d)'%(T/1e3,100*g/TOT,k))
  print('R=%dK'%(R/1e3),' '.join(row))
