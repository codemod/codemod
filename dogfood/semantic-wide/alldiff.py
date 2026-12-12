import json,sys,os
# usage: alldiff.py <newdir> <basedir>...  -> per log, qids whose answer set changed
def load(p):
    r={}
    for l in open(p,errors='replace'):
        if l.startswith('Q '):
            try: d=json.loads(l[2:])
            except Exception: continue
            a=d.get('ans'); r[d['id']]=(d.get('count'),frozenset(map(str,a if isinstance(a,list) else [a])),d.get('error') or d.get('err'))
    return r
new=sys.argv[1]; bases=sys.argv[2:]
for f in sorted(os.listdir(new)):
    if not f.endswith('.log'): continue
    b=next((os.path.join(d,f) for d in bases if os.path.exists(os.path.join(d,f))),None)
    if not b: print(f'{f}: NO BASE'); continue
    A=load(b); B=load(os.path.join(new,f))
    ch=[q for q in B if q not in A or A[q][1]!=B[q][1] or A[q][2]!=B[q][2]]
    print(f'{f[:-4]} [{os.path.dirname(b)}]: ' + (' '.join(f'{q}({A.get(q,(None,))[0]}->{B[q][0]})' for q in ch) if ch else 'same'))
