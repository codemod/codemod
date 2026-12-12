#!/usr/bin/env python3
"""usage: measure.py <out.json> <logfile> -- <command...>
Runs the command, samples RSS of every process in its tree from /proc every 0.2s, timestamps each stdout line,
and reports wait4() ru_maxrss (the number /usr/bin/time -v prints as "Maximum resident set size")."""
import os, sys, time, json, threading, subprocess

out, logf = sys.argv[1], sys.argv[2]
cmd = sys.argv[sys.argv.index('--') + 1:]

def tree(root):
    kids = {}
    for p in os.listdir('/proc'):
        if not p.isdigit(): continue
        try:
            with open(f'/proc/{p}/stat') as f: st = f.read()
            ppid = int(st.rsplit(')', 1)[1].split()[1])
            kids.setdefault(ppid, []).append(int(p))
        except Exception: pass
    res, stack = [], [root]
    while stack:
        p = stack.pop(); res.append(p); stack += kids.get(p, [])
    return res

def rss_kb(p):
    try:
        with open(f'/proc/{p}/status') as f:
            for l in f:
                if l.startswith('VmRSS:'): return int(l.split()[1])
    except Exception: return None
    return 0

def name(p):
    try:
        with open(f'/proc/{p}/cmdline','rb') as f: c = f.read().split(b'\0')
        return ' '.join(x.decode(errors='replace') for x in c[:3])[:120]
    except Exception: return '?'

t0 = time.time()
proc = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, bufsize=1)
peak_by = {}           # name -> peak kb
samples = []           # (t, host_kb, others_kb)
done = False
def sampler():
    while not done:
        host = others = 0
        for p in tree(proc.pid):
            r = rss_kb(p)
            if r is None: continue
            n = name(p)
            peak_by[n] = max(peak_by.get(n, 0), r)
            if p == proc.pid: host = r
            else: others += r
        samples.append((round(time.time() - t0, 2), host, others))
        time.sleep(0.2)
th = threading.Thread(target=sampler, daemon=True); th.start()
lines = []
with open(logf, 'w') as lf:
    for line in proc.stdout:
        t = round(time.time() - t0, 2)
        lf.write(line); lf.flush()
        host = samples[-1][1] if samples else 0
        lines.append((t, host, line.rstrip()[:100]))
_, status, ru = os.wait4(proc.pid, 0)
done = True; th.join()
wall = time.time() - t0
peak_host = max(s[1] for s in samples); peak_tree = max(s[1] + s[2] for s in samples)
res = {"cmd": cmd, "exit": os.waitstatus_to_exitcode(status), "wall_s": round(wall, 1),
       "wait4_maxrss_mb": round(ru.ru_maxrss / 1024), "peak_host_sampled_mb": round(peak_host / 1024),
       "peak_tree_sampled_mb": round(peak_tree / 1024),
       "peak_by_process_mb": {k: round(v / 1024) for k, v in sorted(peak_by.items(), key=lambda kv: -kv[1])},
       "rss_at_output_lines": [(t, round(h / 1024), l) for t, h, l in lines if not l.startswith('E ')][:60],
       "timeline_mb": [(t, round(h / 1024), round(o / 1024)) for t, h, o in samples[::10]]}
json.dump(res, open(out, 'w'), indent=1)
print(json.dumps({k: res[k] for k in ("exit", "wall_s", "wait4_maxrss_mb", "peak_host_sampled_mb", "peak_tree_sampled_mb")}))
for k, v in list(res["peak_by_process_mb"].items())[:6]: print(f"  {v:>7} MB  {k}")
