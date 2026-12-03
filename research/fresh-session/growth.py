# context growth from the first response to the first edit of a purba checkout (Edit/Write, sed -i, perl -i, commit). usage: growth.py TRIAL...
import json,sys,glob,os,re
def ctx(u): return u.get('input_tokens',0)+u.get('cache_creation_input_tokens',0)+u.get('cache_read_input_tokens',0)
for T in sys.argv[1:]:
  a=open(T+'/start').read().strip();ms={}
  for f in glob.glob(T+'/claude/projects/*/*.jsonl'):
    if os.path.getmtime(f)<os.path.getmtime(T+'/start'): continue
    for l in open(f):
      try:o=json.loads(l)
      except: continue
      m=o.get('message') or {}
      if o.get('type')=='assistant' and m.get('usage') and m.get('model')!='<synthetic>' and o['timestamp']>=a:
        e=ms.setdefault(m['id'],{'t':o['timestamp'],'u':m['usage'],'x':[]});e['x']+=[b for b in m['content'] if b.get('type')=='tool_use']
  r=sorted(ms.values(),key=lambda e:e['t'])
  for j,e in enumerate(r):
    if any((t['name'] in('Edit','Write') and '/purba' in str(t['input'].get('file_path','')) and 'scratchpad' not in t['input']['file_path']) or (t['name']=='Bash' and re.search(r'sed -i|perl -\S*i|git [^|;&\n]*commit\b',t['input'].get('command',''))) for t in e['x']):
      print(T[-13:],'responses before',j,'growth %.1fK'%((ctx(e['u'])-ctx(r[0]['u']))/1e3),'C0 %.0fK'%(ctx(r[0]['u'])/1e3));break
