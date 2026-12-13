import csv, statistics as st, sys, collections
# stats.py results.csv [min_round]: markdown tables, one per branch vs base
rows = list(csv.DictReader(open(sys.argv[1])))
minr = int(sys.argv[2]) if len(sys.argv) > 2 else 1
d = collections.defaultdict(list)
for r in rows:
    if int(r["round"]) < minr or r["exit"] != "0": continue
    d[(r["label"], r["repo"])].append((float(r["user"]) + float(r["sys"]), float(r["wall"]), int(r["maxrss_kb"]) / 1024))
repos = ["action-tmate", "hexstrike-ai", "paramiko", "memchr", "zod", "trpc", "excalidraw", "regex"]
labels = [l for l in dict.fromkeys(r["label"] for r in rows) if l != "base"]
def summ(xs):
    m = st.median(xs); sp = (max(xs) - min(xs)) / m * 100 if m else 0
    return m, sp
def cell(v, b, sp):
    flag = " ⚠" if sp > 5 else ""
    return f"{v:.1f} ({v/b:.2f}x, ±{sp/2:.0f}%{flag})"
for l in labels:
    print(f"\n### {l} vs base\n")
    print("| repo | n | CPU s base | CPU s branch | wall s base | wall s branch | peak RSS MiB base | peak RSS MiB branch |")
    print("|---|---|---|---|---|---|---|---|")
    for repo in repos:
        b, x = d.get(("base", repo)), d.get((l, repo))
        if not b or not x: continue
        cols = []
        for i in range(3):
            bm, bs = summ([t[i] for t in b]); xm, xs = summ([t[i] for t in x])
            cols += [f"{bm:.1f} (±{bs/2:.0f}%{' ⚠' if bs > 5 else ''})", cell(xm, bm, xs)]
        print(f"| {repo} | {len(b)}/{len(x)} | " + " | ".join(cols) + " |")
