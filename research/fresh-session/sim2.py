# As sim.py, but the dropped prefix [F,C0] is priced as each response paid it: cache read .05, or write x2/x1.25 where the cache had expired.
import json,glob,os,re,io,contextlib
with contextlib.redirect_stdout(io.StringIO()): exec(open('ceil.py').read())
def parts(u):
  c=u.get('cache_creation') or {};h=c.get('ephemeral_1h_input_tokens',0);f=c.get('ephemeral_5m_input_tokens',0)
  cc=u.get('cache_creation_input_tokens',0)
  wr=(2*h+1.25*f)/(h+f) if h+f else 1.25
  return u.get('cache_read_input_tokens',0),cc,wr
def piece(u,lo,hi):  # price the prefix span lo..hi in this response
  cr,cc,wr=parts(u); r=max(0,min(cr,hi)-lo); rest=max(0,hi-max(lo,cr)); w=min(rest,cc)
  return .05*r+wr*w
seen=set();S=[]
for f in sorted(glob.glob(P+'/*kalonji-tools*/*.jsonl'),key=os.path.getmtime):
  ev=[e for e in load(f) if e['k']=='p' or e['id'] not in seen]
  for e in ev:
    if e['k']=='a': seen.add(e['id'])
  a=[e for e in ev if e['k']=='a' and A<=e['t']<B]
  if not a: continue
  segs=[];cur={'s':'','r':[]}
  for e in ev:
    if e['k']=='p': segs.append(cur);cur={'s':e['s'],'r':[]}
    elif A<=e['t']<B: cur['r'].append(e)
  segs.append(cur)
  S.append((ctx(a[0]['u']),price(a[0]['u']),[s for s in segs if s['r']]))
def run(pick,R):
  g=0;k=0;miss=0
  for F,first,ss in S:
    lo=F+R;hi=0;one=False
    for i,s in enumerate(ss):
      c=ctx(s['r'][0]['u']);eff=c-(hi-lo if hi else 0)
      if i and pick(i,s,eff,F,one) and eff>lo:
        one=True;k+=1;cr,_,_=parts(s['r'][0]['u']);miss+=cr<.5*c
        g-=first+5*4e3+.05*eff+2*R   # new startup, the state written, its prefix read once more, the refound text written
        hi=c
      if hi:
        for e in s['r']:
          if ctx(e['u'])>hi: g+=piece(e['u'],lo,hi)
  return 100*g/TOT,k,miss
bld=lambda s:isbuild([t for e in s['r'] for t in e['tools']])
agree=lambda i,s,c,F,one:(not one) and bld(s) and c>F+30e3
for R in(0,10e3,20e3,30e3,50e3,100e3):
  x=run(agree,R);print('R=%3dK first build prompt: %.1f%% (%d cuts, %d where cache had expired)'%(R/1e3,*x),end=' | ')
  for T in(150e3,200e3,300e3):
    y=run(lambda i,s,c,F,one:c>T,R);print('any prompt >%dK %.1f%%(%d)'%(T/1e3,y[0],y[1]),end=' ')
  print()
