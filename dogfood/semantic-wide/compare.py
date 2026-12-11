import json,sys,os
# usage: compare.py [--a logs] [--b logs-fix2] <spec-name>...  -> prints queries whose answers differ between two log folders
def load(p):
    out={}; entries=None; joins=None
    if not os.path.exists(p): return None
    for l in open(p, errors='replace'):
        if l.startswith('Q '):
            d=json.loads(l[2:]); a=d.get('ans'); a=sorted(map(str,a)) if isinstance(a,list) else a; out[d['id']]=(d.get('count'), a, d.get('error') or d.get('err'))
        elif l.startswith('ENTRY '): entries=json.loads(l[6:]).get('size')
        elif l.startswith('JOIN '): jd=json.loads(l[5:]); jd.pop('ms',None); joins=jd
    return out,entries,joins
args=sys.argv[1:]; A='logs'; B='logs-fix2'
while args and args[0] in ('--a','--b'):
    if args[0]=='--a': A=args[1]
    else: B=args[1]
    args=args[2:]
for name in args:
    a=load(f'{A}/{name}.log'); b=load(f'{B}/{name}.log')
    if a is None or b is None: print(f'## {name}: missing log', a is None, b is None); continue
    qa,ea,ja=a; qb,eb,jb=b
    diffs=[k for k in sorted(set(qa)|set(qb)) if qa.get(k)!=qb.get(k)]
    extra=[]
    if ea!=eb: extra.append(f'entries {ea}->{eb}')
    if ja!=jb: extra.append(f'join changed')
    print(f'## {name}: {len(diffs)} changed {diffs} {" ".join(extra)}')
