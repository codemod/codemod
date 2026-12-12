import json,sys
for l in open(sys.argv[1]):
  if l.startswith('Q '):
    d=json.loads(l[2:]); a=d.get('ans',d.get('error')); print(d['id'],d.get('count'),json.dumps(a)[:int(sys.argv[2]) if len(sys.argv)>2 else 900])
  elif l.startswith('ENTRY'): print(l[:300])
  elif l.startswith('# WALL'): print(l.strip())
