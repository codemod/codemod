# siterg.py <log> <repo-dir> <qid> <regex> [extra rg args...]: compare callers' call sites with rg line hits
import json,re,subprocess,sys
log,repo,qid,pat=sys.argv[1:5]; extra=sys.argv[5:]
q=[json.loads(l[2:]) for l in open(log) if l.startswith('Q ')]
q={x['id']:x for x in q}[qid]
got=set()
for a in q['ans'] or []:
    m=re.search(r'site=(\S+?):(\d+):',a); got.add(f'{m.group(1)}:{m.group(2)}')
rg=subprocess.run(['rg','-n','--no-heading',pat,'.','-g','!.venv','-g','!target','-g','!node_modules',*extra],capture_output=True,text=True,cwd=repo,stdin=subprocess.DEVNULL).stdout.splitlines()
rgs={':'.join(l.split(':')[:2]).removeprefix('./') for l in rg}
print(qid,'answers',len(q['ans'] or []),'sites',len(got),'rg',len(rgs),'missing',len(rgs-got),'extra',len(got-rgs))
for x in sorted(rgs-got): print('  -',x)
for x in sorted(got-rgs): print('  +',x)
