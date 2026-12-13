import re, subprocess, sys
# engine_lines.py BASE REF: added/removed .rs lines outside tests (tests/ dirs, benches, and #[cfg(test)] mod blocks)
base, ref = sys.argv[1], sys.argv[2]
def git(*a): return subprocess.run(["git", *a], capture_output=True, text=True).stdout
def test_start(rev, path):
    try: src = git("show", f"{rev}:{path}")
    except Exception: return None
    lines = src.split("\n")
    for i, l in enumerate(lines):
        if l.strip() == "#[cfg(test)]" and i + 1 < len(lines) and re.match(r"\s*(pub(\(crate\))?\s+)?mod \w+", lines[i+1]):
            return i + 1  # 1-based line of the attribute
    return None
mb = git("merge-base", base, ref).strip()
files = [f for f in git("diff", "--name-only", mb, ref).split() if f.endswith(".rs") and "/tests/" not in f and "/benches/" not in f]
A = R = TA = TR = 0
for f in files:
    tn, to = test_start(ref, f), test_start(mb, f)
    diff = git("diff", "-U0", mb, ref, "--", f)
    o = n = 0
    for l in diff.split("\n"):
        m = re.match(r"@@ -(\d+)(?:,\d+)? \+(\d+)", l)
        if m: o, n = int(m[1]), int(m[2]); continue
        if l.startswith("+") and not l.startswith("+++"):
            if tn and n >= tn: TA += 1
            else: A += 1
            n += 1
        elif l.startswith("-") and not l.startswith("---"):
            if to and o >= to: TR += 1
            else: R += 1
            o += 1
print(f"engine +{A} -{R} net {A-R:+d}; inline tests +{TA} -{TR}")
