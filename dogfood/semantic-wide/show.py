import json,sys
for l in open(sys.argv[1]):
    if l.startswith('Q '):
        q=json.loads(l[2:]); print(q['id'],q['api'],q.get('count'),q.get('err',''))
        for x in q.get('ans',[]): print('   ',str(x)[-115:])
    elif l.startswith('ENTRY') or l.startswith('E ') or 'error' in l.lower(): print(l.rstrip()[:200])
