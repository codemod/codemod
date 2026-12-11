import json,sys
log=sys.argv[1]; ids=sys.argv[2:]
for l in open(log):
    if l.startswith("Q "):
        q=json.loads(l[2:])
        if ids and q["id"] not in ids: continue
        print(f'== {q["id"]} {q["api"]} {q["at"]} node={q.get("node")} fn={q.get("fn","")} count={q.get("count","")} ms={q.get("ms")} {q.get("error","")}')
        a=q.get("ans")
        if isinstance(a,list):
            for x in a: print("   ",str(x)[:200])
        else: print("   ",str(a)[:600])
