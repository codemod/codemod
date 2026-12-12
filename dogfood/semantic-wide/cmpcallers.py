import json,sys,subprocess,re
# usage: cmpcallers.py <log> <qid> <repo> <rg-pattern> [rg globs...]  -> compares caller sites (file:line) to rg hits
log,qid,repo,pat=sys.argv[1:5]; globs=sys.argv[5:]
got=set()
for l in open(log):
  if l.startswith('Q '):
    d=json.loads(l[2:])
    if d['id']==qid:
      for a in d['ans']:
        m=re.search(r'site=(\S+):(\d+):\d+',a) or re.match(r'(\S+):(\d+):\d+',a)
        got.add(f'{m.group(1)}:{m.group(2)}')
cmd=['rg','-n','--no-heading',pat]+sum([['-g',g] for g in globs],[])+['.']
out=subprocess.run(cmd,cwd=f'targets/{repo}',capture_output=True,text=True,stdin=subprocess.DEVNULL).stdout
exp={':'.join(x.split(':')[:2])[2:] for x in out.splitlines()}
print('got',len(got),'rg',len(exp))
print('missing:',sorted(exp-got)[:40])
print('extra:',sorted(got-exp)[:40])
