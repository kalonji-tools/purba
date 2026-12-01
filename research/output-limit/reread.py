# What follows a result that the 30,000 limit cut today. usage: reread.py
import sys, glob, os, re, json
from collections import defaultdict
sys.argv=['ceiling.py','none']
src=open('ceiling.py').read().split("if sys.argv[1] == 'trials'")[0]
g={}; exec(src,g); load,price=g['load'],g['price']
H=os.path.expanduser('~')
def recut(files,lo,hi,label):
    cut=re_=calls=0; orig=back=0; sizes=[]
    for f in files:
        ms,order,seq=load(f,lo,hi)
        tool={t['id']:t for i in order for t in ms[i]['t']}
        per={}; fol={}
        for kind,v in seq:
            if kind!='res' or v[0] not in tool: continue
            t=tool[v[0]]; x=v[1]; q=json.dumps(t['input'])
            for b in per:
                if b in q: per[b][1]+=1; per[b][2]+=len(x)
            if t['name']=='Bash' and '<persisted-output>' in x:
                m=re.search(r'too large \(([\d.]+)(KB|MB)\).*?saved to: (\S+)',x,re.S)
                if m: per[os.path.basename(m[3])]=[float(m[1])*(1e6 if m[2]=='MB' else 1024),0,0]
        for o,c,b in per.values():
            cut+=1; re_+=c>0; calls+=c
            if c: orig+=min(o,1e6); back+=b
    print(f'{label}: cut {cut} | read later {re_} ({100*re_/max(1,cut):.0f}%) | calls {calls} | of the read ones, characters back / original {back/max(1,orig):.2f}')
W=glob.glob(f'{H}/.claude/projects/*kalonji*/**/*.jsonl',recursive=True)
recut([f for f in W if '/subagents/' not in f],'2026-10-25','2026-12-01T12','main')
recut([f for f in W if '/subagents/' in f],'2026-10-25','2026-12-01T12','sub')
F=g['F']
recut([f for d in os.listdir(F) if not d.startswith('INV') for f in glob.glob(f'{F}/{d}/claude/projects/**/*.jsonl',recursive=True) if os.path.getmtime(f)>os.path.getmtime(f'{F}/{d}/start')],'2026-12-01T13','~','trials')
