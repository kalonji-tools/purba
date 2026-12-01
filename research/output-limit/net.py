# Net of a limit when a cut result is read again as often as today's cut results are. usage: net.py window|trials
import sys
src=open('ceiling.py').read()
mode=sys.argv[1]
# split keys into main and sub, so that each takes its own measured rate
src=src.replace("run(f, a, '~', not sub, d.split('-')[0])","run(f, a, '~', not sub, 'sub' if sub else 'main')")
g={'__name__':'x'}
exec(src,g)
R={'main':(.29,121/92,.49),'sub':(.55,417/310,.89)}
PER,tpc=g['PER'],g['tpc']
P=sum(s['price'] for s in PER.values())
print('\n-- net at the re-read rates of today')
for L in (20000,10000,5000,3000):
    tot=0;up=0
    for k,s in PER.items():
        p,c,b=R[k]
        tot+=tpc*s[f'prev{L}']-p*(c*s[f'extra{L}']+b*tpc*s[f'back{L}'])
        up+=tpc*s[f'prev{L}']
    print(L,f'ceiling {100*up/P:.1f}%  net {100*tot/P:.1f}%')
