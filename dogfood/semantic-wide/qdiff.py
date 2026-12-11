import json,sys
# usage: qdiff.py <dirA> <dirB> <spec> <qid>...   -> count and added/removed answers
def get(p,q):
    for l in open(p,errors='replace'):
        if l.startswith('Q '):
            d=json.loads(l[2:])
            if d['id']==q:
                a=d.get('ans'); return d.get('count'), (a if isinstance(a,list) else [a]), d.get('error') or d.get('err')
    return None,[],'missing'
A,B,spec=sys.argv[1:4]
for q in sys.argv[4:]:
    ca,aa,ea=get(f'{A}/{spec}.log',q); cb,ab,eb=get(f'{B}/{spec}.log',q)
    sa=set(map(str,aa)); sb=set(map(str,ab))
    print(f'### {spec} {q}: {ca}->{cb} err {ea}->{eb}')
    for x in sorted(sa-sb)[:12]: print('  -',x[:170])
    for x in sorted(sb-sa)[:12]: print('  +',x[:170])
