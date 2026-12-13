import os, resource, subprocess, sys, time
# rtime.py OUTFILE TIMEOUT cmd... : writes "user sys wall maxrss_kb exit"
out, tmo, cmd = sys.argv[1], float(sys.argv[2]), sys.argv[3:]
t0 = time.monotonic()
p = subprocess.Popen(cmd, stdin=subprocess.DEVNULL, stdout=open(out + ".stdout", "w"), stderr=open(out + ".stderr", "w"))
try:
    rc = p.wait(timeout=tmo)
except subprocess.TimeoutExpired:
    p.kill(); rc = p.wait(); rc = "timeout"
wall = time.monotonic() - t0
r = resource.getrusage(resource.RUSAGE_CHILDREN)
open(out, "w").write(f"{r.ru_utime:.3f} {r.ru_stime:.3f} {wall:.3f} {r.ru_maxrss} {rc}\n")
