import csv, statistics as st, sys, collections
# tables.py results.csv -> markdown: summary, per-branch tables, own-part comparisons, tip appendix
rows = [r for r in csv.DictReader(open(sys.argv[1])) if r["exit"] == "0"]
d = collections.defaultdict(list)
for r in rows:
    d[(r["label"], r["repo"])].append((float(r["user"]) + float(r["sys"]), float(r["wall"]), int(r["maxrss_kb"]) / 1024))
repos = ["action-tmate", "hexstrike-ai", "paramiko", "memchr", "zod", "trpc", "excalidraw", "regex"]
names = {"pydef": "python-definition-perf", "revpost": "reverse-postings", "memadm": "memory-admission",
         "pyself": "py-self-attr-def", "bundle": "bundle-perf", "rvc": "rust-view-cache", "fileids": "dataflow-fileids",
         "callers": "callers-index", "jssgexec": "jssg-exec-perf", "simplify": "perf-simplify"}
def med(lab, repo, i): xs = [t[i] for t in d[(lab, repo)]]; return st.median(xs), min(xs), max(xs), len(xs)
def ratio(lab, base, repo, i):
    if not d.get((lab, repo)) or not d.get((base, repo)): return None
    xm, xlo, xhi, _ = med(lab, repo, i); bm, blo, bhi, _ = med(base, repo, i)
    clear = xhi < blo or xlo > bhi  # ranges do not overlap
    return xm / bm, clear
def fmt(r):
    if r is None: return "–"
    v, clear = r; s = f"{v:.2f}x"
    return f"**{s}**" if clear and abs(v - 1) >= 0.03 else s
out = []
p = out.append
def summary(i, title):
    p(f"\n#### {title}\n")
    p("| branch | " + " | ".join(repos) + " |"); p("|---|" + "---|" * len(repos))
    for l, n in names.items(): p(f"| {n} | " + " | ".join(fmt(ratio(l, "base", r, i)) for r in repos) + " |")
p("\n### Summary: branch ÷ base (median)\n")
p("Below 1.00x means the branch used less. **Bold** marks a change of 3% or more where every branch run is outside the range of every base run; plain numbers are within run-to-run noise.")
summary(0, "CPU time (user + sys)"); summary(1, "Wall time"); summary(2, "Peak RSS")
p("\n### Built-on branches: own part only\n")
p("dataflow-fileids is built on bundle-perf and callers-index on reverse-postings, so these rows divide by the branch underneath instead of by base. perf-simplify is compared with base above; here it is also divided by the best single branch on each repo.\n")
p("| comparison | measure | " + " | ".join(repos) + " |"); p("|---|---|" + "---|" * len(repos))
for a, b in [("fileids", "bundle"), ("callers", "revpost")]:
    for i, m in [(0, "CPU"), (1, "wall"), (2, "RSS")]:
        p(f"| {names[a]} ÷ {names[b]} | {m} | " + " | ".join(fmt(ratio(a, b, r, i)) for r in repos) + " |")
for i, m in [(0, "CPU"), (1, "wall")]:
    cells = []
    for r in repos:
        best = min((l for l in names if l not in ("simplify",) and d.get((l, r))), key=lambda l: med(l, r, i)[0])
        x = ratio("simplify", best, r, i); cells.append(f"{fmt(x)} (vs {names[best]})" if x else "–")
    p(f"| perf-simplify ÷ best single branch | {m} | " + " | ".join(cells) + " |")
p("\n### Per-branch tables\n")
p("Each cell: median, then ± half the range as a percent of the median (⚠ when the full range is over 5%). n is runs for base/branch.")
for l, n in names.items():
    p(f"\n#### {n} vs base\n")
    p("| repo | n | CPU s base | CPU s branch | wall s base | wall s branch | peak RSS MiB base | peak RSS MiB branch |"); p("|---|---|---|---|---|---|---|---|")
    for r in repos:
        if not d.get((l, r)): continue
        cols = []
        for i in range(3):
            bm, blo, bhi, bn = med("base", r, i); xm, xlo, xhi, xn = med(l, r, i)
            bs = (bhi - blo) / bm * 100; xs = (xhi - xlo) / xm * 100
            cols += [f"{bm:.1f} ±{bs/2:.0f}%{' ⚠' if bs > 5 else ''}", f"{xm:.1f} ({xm/bm:.2f}x) ±{xs/2:.0f}%{' ⚠' if xs > 5 else ''}"]
        p(f"| {r} | {bn}/{xn} | " + " | ".join(cols) + " |")
p("\n### Appendix: branch tips without the 06c07e503 merge\n")
p("Round-1 and round-2 runs of five of those branches built at their own tips (rust-view-cache was only timed merged) (based on `2ef30c375`). CPU seconds, median. The zod column shows the dataflow fix `4a881c556` that these tips lack, not the branches' own work.\n")
p("| binary | " + " | ".join(repos) + " |"); p("|---|" + "---|" * len(repos))
for l in ["base"] + [k for k in names if d.get(("tip-" + k, "zod"))]:
    lab = l if l == "base" else "tip-" + l
    p(f"| {('tip of ' + names[l]) if l != 'base' else 'base (06c07e503)'} | " + " | ".join(f"{med(lab, r, 0)[0]:.0f}" if d.get((lab, r)) else "–" for r in repos) + " |")
print("\n".join(out))
