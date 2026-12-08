#!/usr/bin/env python3
"""Compare native Codemod CLIs on a deterministic Test262 JavaScript corpus."""

import argparse
import hashlib
import json
import math
import os
import platform
import re
import statistics
import subprocess
import sys
import tempfile
from pathlib import Path


HERE = Path(__file__).resolve().parent
CORPUS_URL = "https://github.com/tc39/test262.git"
CORPUS_COMMIT = "4db99ac4dc8924279ae07ed3246385924e878519"
CORPUS_REF = "refs/heads/corpus"
TRIALS = 5
WORKLOADS = ("jssg", "workflow")
TAKEAWAY_METRICS = ("wall_seconds", "peak_rss_bytes")

GIT_ENV = {
    **os.environ,
    "GIT_CONFIG_NOSYSTEM": "1",
    "GIT_CONFIG_GLOBAL": os.devnull,
}


def git(*args, cwd=None, input=None, env=GIT_ENV):
    return subprocess.run(
        ["git", *args], cwd=cwd, input=input, env=env, check=True, stdout=subprocess.PIPE
    ).stdout


def corpus_checkout(cache, target, files):
    if not cache.exists():
        git("init", "--bare", str(cache))
    available = None
    try:
        available = git("rev-parse", "--verify", "--quiet", CORPUS_REF, cwd=cache).strip()
    except subprocess.CalledProcessError:
        pass
    if available != CORPUS_COMMIT.encode():
        git("fetch", "--depth=1", "--no-tags", CORPUS_URL, f"+{CORPUS_COMMIT}:{CORPUS_REF}", cwd=cache)

    tree = git("ls-tree", "-rz", "--name-only", CORPUS_REF, "--", "test", cwd=cache)
    paths = [
        path
        for path in tree.split(b"\0")
        if path.endswith(b".js")
    ]
    count = len(paths) if files == "all" else int(files)
    if len(paths) < 50_000 or not 0 < count <= len(paths):
        raise ValueError(f"Invalid corpus size: requested {files}, available {len(paths)}")
    # A hash-ranked sample covers the whole tree, not just the first test suites.
    selected = sorted(sorted(paths, key=sample_rank)[:count])
    target.mkdir()
    index_env = {**GIT_ENV, "GIT_INDEX_FILE": str(target.parent / "corpus.index")}
    git("read-tree", CORPUS_REF, cwd=cache, env=index_env)
    git(
        f"--work-tree={target}", "checkout-index", "--stdin", "-z",
        cwd=cache, env=index_env, input=b"\0".join(selected) + b"\0",
    )
    git("init", "--quiet", cwd=target)
    git("add", "-f", "--all", cwd=target)
    git(
        "-c", "user.name=Benchmark", "-c", "user.email=benchmark@example.invalid",
        "commit", "--quiet", "--no-gpg-sign", "-m", "Benchmark input", cwd=target,
    )
    return count


def sample_rank(path):
    return hashlib.sha256(path).digest(), path


def positive_ratio(value):
    ratio = float(value)
    if not math.isfinite(ratio) or ratio <= 0:
        raise argparse.ArgumentTypeError("ratio must be positive and finite")
    return ratio


def store_size(store):
    entries = [path.stat() for path in store.rglob("*") if path.is_file()]
    return {
        "run_store_bytes": sum(info.st_size for info in entries),
        "run_store_allocated_bytes": sum(info.st_blocks * 512 for info in entries),
        "run_store_files": len(entries),
    }


def edits(target, workload):
    changed = git("diff", "--name-only", "-z", "--", cwd=target).split(b"\0")[:-1]
    if not changed:
        raise ValueError(f"{workload} made no edits")
    digest = hashlib.sha256()
    expected = b"assert.benchmarkSameValue" if workload == "jssg" else b"assert.baselineSameValue"
    for name in changed:
        text = (target / os.fsdecode(name)).read_bytes()
        if expected not in text or (workload == "workflow" and b"assert.benchmarkSameValue" in text):
            raise ValueError(f"{workload} did not complete its edits in {os.fsdecode(name)}")
        digest.update(name + b"\0" + hashlib.sha256(text).digest())
    git(
        "restore", "--worktree", "--pathspec-from-file=-", "--pathspec-file-nul",
        input=b"\0".join(changed) + b"\0", cwd=target,
    )
    return {"changed_files": len(changed), "edit_sha256": digest.hexdigest()}


def timed_run(binary, workload, workflow_type, target, run_dir):
    # Time the native process, not the npm launcher. Capture all CLI output in a file.
    run_dir.mkdir()
    home = run_dir / "home"
    home.mkdir()
    store = run_dir / "run-store"
    env = {
        **GIT_ENV,
        "HOME": str(home),
        "XDG_DATA_HOME": str(home / "data"),
        "XDG_CONFIG_HOME": str(home / "config"),
        "XDG_CACHE_HOME": str(home / "cache"),
        "CODEMOD_RUN_STORE": "local",
        "CODEMOD_RUN_STORE_DIR": str(store),
        "CI": "1",
        "DO_NOT_TRACK": "1",
        "NO_COLOR": "1",
        "LC_ALL": "C",
    }
    common = ["--target", str(target), "--no-interactive", "--disable-analytics"]
    if workload == "jssg":
        args = [
            "jssg", "run", str(HERE / "rename.ts"),
            "--language", "javascript", "--max-threads", "4",
        ]
    else:
        args = ["workflow", "run", "-w", str(HERE / f"workflow.{workflow_type}")]

    timing = run_dir / "time.txt"
    log = run_dir / "output.txt"
    system = platform.system()
    if system == "Darwin":
        timer = ["/usr/bin/time", "-l"]  # BSD reports RSS in bytes, on stderr.
    elif system == "Linux":
        timer = ["/usr/bin/time", "-f", "%e %M", "-o", str(timing)]  # GNU reports KiB.
    else:
        raise ValueError(f"Unsupported /usr/bin/time platform: {system}")
    with log.open("w") as output:
        result = subprocess.run(
            [*timer, str(binary), *args, *common],
            cwd=target, env=env, stdin=subprocess.DEVNULL, stdout=output, stderr=subprocess.STDOUT,
        )
    if result.returncode:
        tail = log.read_text(errors="replace")[-6000:]
        raise ValueError(f"{binary} {workload} exited {result.returncode}:\n{tail}")
    if system == "Darwin":
        contents = log.read_text(errors="replace")
        wall = float(re.findall(r"^\s*([\d.]+)\s+real\s", contents, re.MULTILINE)[-1])
        rss = int(re.findall(r"^\s*(\d+)\s+maximum resident set size", contents, re.MULTILINE)[-1])
    else:
        seconds, kib = timing.read_text().split()
        wall, rss = float(seconds), int(kib) * 1024
    if wall <= 0 or rss <= 0:
        raise ValueError(f"Invalid timing: {wall} seconds, {rss} bytes peak RSS")
    return {"wall_seconds": wall, "peak_rss_bytes": rss, **store_size(store)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference", type=Path, required=True, help="Native reference executable")
    parser.add_argument("--candidate", type=Path, required=True, help="Native 2.0 executable")
    parser.add_argument("--reference-workflow", choices=("yaml", "ts"), default="yaml")
    parser.add_argument(
        "--workspace", type=Path, required=True, help="Scratch root for the pinned clone and sample",
    )
    parser.add_argument(
        "--files", default="2000", help="Number of JavaScript files, or 'all' for the 50k+ corpus",
    )
    parser.add_argument(
        "--output", type=Path, required=True, help="Write raw trials, medians and ratios to JSON",
    )
    parser.add_argument(
        "--max-ratio", type=positive_ratio, help="Fail if any median wall/RSS ratio exceeds this value",
    )
    args = parser.parse_args()
    binaries = {"reference": args.reference.resolve(), "candidate": args.candidate.resolve()}
    report = {
        "corpus": {"url": CORPUS_URL, "commit": CORPUS_COMMIT},
        "platform": f"{platform.system()} {platform.machine()}",
        "trials": TRIALS,
        "max_ratio": args.max_ratio,
        "versions": {
            key: subprocess.check_output([str(binary), "--version"], text=True).strip()
            for key, binary in binaries.items()
        },
        "reference_workflow": args.reference_workflow,
        "workloads": {},
    }
    root = args.workspace.resolve()
    root.mkdir(parents=True, exist_ok=True)
    regressions = []
    with tempfile.TemporaryDirectory(prefix="sample-", dir=root) as scratch:
        sample = Path(scratch)
        target = sample / "input"
        count = corpus_checkout(root / "test262.git", target, args.files)
        report["corpus"]["files"] = count
        for workload in WORKLOADS:
            samples = {"reference": [], "candidate": []}
            expected_edits = None
            for trial in range(TRIALS):
                # Pair the trials and alternate which binary goes first.
                order = list(binaries) if trial % 2 == 0 else list(reversed(binaries))
                for key in order:
                    print(
                        f"{workload}: {key}, trial {trial + 1}/{TRIALS} ({count} files)", file=sys.stderr,
                    )
                    workflow_type = args.reference_workflow if key == "reference" else "ts"
                    data = timed_run(
                        binaries[key], workload, workflow_type, target, sample / f"{workload}-{key}-{trial}",
                    )
                    outcome = edits(target, workload)
                    if expected_edits is not None and expected_edits != outcome:
                        raise ValueError(f"{workload} output mismatch: expected {expected_edits}, got {outcome}")
                    expected_edits = outcome
                    samples[key].append(data)
            medians = {
                key: {metric: statistics.median(run[metric] for run in runs) for metric in runs[0]}
                for key, runs in samples.items()
            }
            if workload == "workflow" and medians["candidate"]["run_store_bytes"] <= 0:
                raise ValueError("2.0 workflow did not persist to the isolated run store")
            ratios = {
                metric: medians["candidate"][metric] / medians["reference"][metric]
                for metric in TAKEAWAY_METRICS
            }
            report["workloads"][workload] = {
                **expected_edits, "samples": samples, "medians": medians, "candidate_over_reference": ratios
            }
            for metric, ratio in ratios.items():
                print(f"{workload} {metric}: {ratio:.3f}× reference", file=sys.stderr)
                if args.max_ratio is not None and ratio > args.max_ratio:
                    regressions.append(f"{workload} {metric}: {ratio:.3f}× > {args.max_ratio}×")
    report["regressions"] = regressions
    report["passes_threshold"] = not regressions if args.max_ratio is not None else None
    args.output.write_text(json.dumps(report, indent=2) + "\n")
    for regression in regressions:
        print(f"Regression: {regression}", file=sys.stderr)
    return int(bool(regressions))


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, subprocess.CalledProcessError, OSError) as error:
        sys.exit(str(error))
