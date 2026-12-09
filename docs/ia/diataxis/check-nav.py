# Checks every .mdx page appears in docs.json navigation exactly once.
# Run from docs/: python3 ia/diataxis/check-nav.py
import json, pathlib, collections, sys

ALLOWED_OFF_NAV = {
    "community/workflows/changelog",  # linked from the Product updates changelog (one changelog entry point)
    "guides/external-links/pnpm-catalog",  # already off-nav on the base branch (dup of guides/migrations/pnpm-catalog)
}

nav = collections.Counter()


def walk(x):
    if isinstance(x, str):
        nav[x] += 1
    elif isinstance(x, list):
        for i in x:
            walk(i)
    elif isinstance(x, dict):
        if "root" in x:
            nav[x["root"]] += 1
        for k in ("tabs", "dropdowns", "groups", "pages"):
            if k in x:
                walk(x[k])


walk(json.load(open("docs.json"))["navigation"])
pages = {
    str(p.with_suffix(""))
    for p in pathlib.Path(".").rglob("*.mdx")
    if not str(p).startswith(("snippets/", "node_modules/"))
}
bad = 0
for p in sorted(pages - set(nav) - ALLOWED_OFF_NAV):
    print("orphan:", p)
    bad = 1
for p, n in sorted(nav.items()):
    if n > 1:
        print(f"duplicate ({n}x):", p)
        bad = 1
for p in sorted(set(nav) - pages):
    print("missing file:", p)
    bad = 1
print("ok" if not bad else "FAIL", f"{len(nav)} nav entries, {len(pages)} pages")
sys.exit(bad)
