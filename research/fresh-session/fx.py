# fixture ceiling: per build step, the mean of today's price and the saving at R tokens refound
import json,glob,os
T=os.path.expanduser('~/.local/share/purba-1378-fixture/trials/today')
M={'b1346':(2.09e6,241.925e3,[39,37,36],[1.97,2.12,2.17]),'b1300':(3.59e6,282.459e3,[54,51,62],[2.47,3.68,4.62])}
F=38.5e3;first=2*(26.8e3)+.05*11.7e3
import math
for R in(0,10e3,20e3,30e3,50e3,100e3):
  o=[]
  for k,(m,C0,ns,ps) in M.items():
    n=sum(ns)/3; mean=sum(ps)/3*1e6
    g=.05*(C0-F)*n-(first-.05*38.5e3)-2*R-.05*R*n-5*1.3e3-.05*C0
    o.append(g/mean)
  print('R=%3dK'%(R/1e3),' '.join('%s %.1f%%'%(k,100*x) for k,x in zip(M,o)),'builds only (geo) %.1f%%'%(100*(1-math.sqrt((1-o[0])*(1-o[1])))),'4 steps (geo) %.1f%%'%(100*(1-((1-o[0])*(1-o[1]))**.25)))
