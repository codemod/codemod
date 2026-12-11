# sitechain.py <log> <repo-dir> <qid> <method> [extra rg args]: like siterg.py, but maps each method-call site
# (which starts at the chain head) to the line of its `.method` token, so chained calls compare by line.
import json,re,subprocess,sys,collections
log,repo,qid,name=sys.argv[1:5]; extra=sys.argv[5:]
q={x['id']:x for x in (json.loads(l[2:]) for l in open(log) if l.startswith('Q '))}[qid]
starts=collections.Counter()
for a in q['ans'] or []:
    m=re.search(r'site=(\S+?):(\d+):(\d+)',a); starts[(m.group(1),int(m.group(2)),int(m.group(3)))]+=1
got=set(); tok=re.compile(r'\.\s*'+re.escape(name)+r'\b')
for (f,l,c),k in starts.items():
    lines=open(f'{repo}/{f}',encoding='utf-8',errors='replace').read().split('\n')
    text='\n'.join(lines[l-1:]); off=c-1
    for m in list(tok.finditer(text,off))[:k]: got.add(f'{f}:{l+text.count(chr(10),0,m.start())}')
pat=r'\.'+name+r'(<[^(]*>)?\('
rg=subprocess.run(['rg','-n','--no-heading',pat,'.','-g','!.venv','-g','!target','-g','!node_modules','-g','!*.md',*extra],capture_output=True,text=True,cwd=repo,stdin=subprocess.DEVNULL).stdout.splitlines()
rgs={':'.join(l.split(':')[:2]).removeprefix('./') for l in rg}
print(qid,'answers',len(q['ans'] or []),'lines',len(got),'rg',len(rgs),'missing',len(rgs-got),'extra',len(got-rgs))
for x in sorted(rgs-got): print('  -',x)
for x in sorted(got-rgs): print('  +',x)
