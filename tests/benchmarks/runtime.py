#!/usr/bin/env python3
"""Compare one-shot runtime latency, process-tree RSS, and output fingerprints."""

import argparse
import hashlib
import json
import math
import os
import platform
import selectors
import statistics
import subprocess
import tempfile
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def command(value: str, name: str) -> list[str]:
    try:
        parsed = json.loads(value)
    except ValueError as error:
        raise argparse.ArgumentTypeError(f"{name} must be a JSON string array: {error}") from error
    if not isinstance(parsed, list) or not parsed or not all(isinstance(arg, str) for arg in parsed):
        raise argparse.ArgumentTypeError(f"{name} must be a non-empty JSON string array")
    return parsed


def environment(home: Path) -> dict[str, str]:
    names = {"PATH", "LANG", "LC_ALL", "LC_CTYPE", "TERM", "TMPDIR"}
    env = {key: value for key, value in os.environ.items() if key in names or key.startswith("LC_")}
    env.update(
        HOME=str(home),
        A0LITE_HOME=str(home / ".a0lite"),
        PYTHONDONTWRITEBYTECODE="1",
    )
    return env


def process_tree_rss_kib(pending_pids: set[int], root_pid: int) -> int:
    pending = [root_pid, *pending_pids]
    sampled, total = set(), 0
    while pending:
        current = pending.pop()
        if current in sampled:
            continue
        sampled.add(current)
        pending_pids.add(current)
        proc = Path("/proc") / str(current)
        try:
            children = (proc / "task" / str(current) / "children").read_text().split()
            pending.extend(int(child) for child in children if int(child) not in pending_pids)
            for line in (proc / "status").read_text().splitlines():
                if line.startswith("VmRSS:"):
                    total += int(line.split()[1])
                    break
        except (OSError, ValueError, IndexError):
            continue
    return total


def run_once(argv: list[str], cwd: Path, interval: float, timeout: float) -> dict:
    with tempfile.TemporaryDirectory(prefix="a0lite-bench-") as temporary_home:
        started = time.perf_counter_ns()
        process = subprocess.Popen(
            argv,
            cwd=cwd,
            env=environment(Path(temporary_home)),
            stdin=subprocess.DEVNULL,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            bufsize=0,
        )
        selector = selectors.DefaultSelector()
        output = {
            name: {"bytes": 0, "sha256": hashlib.sha256()}
            for name in ("stdout", "stderr")
        }
        assert process.stdout and process.stderr
        selector.register(process.stdout, selectors.EVENT_READ, "stdout")
        selector.register(process.stderr, selectors.EVENT_READ, "stderr")
        peak_rss = 0
        process_pids = set()
        deadline = time.monotonic() + timeout
        try:
            while selector.get_map():
                peak_rss = max(peak_rss, process_tree_rss_kib(process_pids, process.pid))
                remaining = deadline - time.monotonic()
                if remaining <= 0:
                    process.kill()
                    raise TimeoutError(f"command exceeded {timeout:g}s: {argv[0]}")
                for key, _ in selector.select(min(interval, remaining)):
                    chunk = os.read(key.fd, 65536)
                    if chunk:
                        output[key.data]["bytes"] += len(chunk)
                        output[key.data]["sha256"].update(chunk)
                    else:
                        selector.unregister(key.fileobj)
                        key.fileobj.close()
        finally:
            selector.close()
            if process.poll() is None:
                process.kill()
            process.wait()
        elapsed_ms = (time.perf_counter_ns() - started) / 1_000_000
        return {
            "exit_code": process.returncode,
            "elapsed_ms": round(elapsed_ms, 3),
            "sampled_peak_process_tree_rss_kib": peak_rss,
            "stdout_bytes": output["stdout"]["bytes"],
            "stderr_bytes": output["stderr"]["bytes"],
            "stdout_sha256": output["stdout"]["sha256"].hexdigest(),
            "stderr_sha256": output["stderr"]["sha256"].hexdigest(),
        }


def summary(rows: list[dict]) -> dict:
    times = [row["elapsed_ms"] for row in rows]
    rss = [row["sampled_peak_process_tree_rss_kib"] for row in rows]
    ordered_times = sorted(times)
    p95 = ordered_times[max(0, math.ceil(len(ordered_times) * 0.95) - 1)]
    return {
        "runs": len(rows),
        "median_elapsed_ms": round(statistics.median(times), 3),
        "p95_elapsed_ms": round(p95, 3),
        "median_sampled_peak_process_tree_rss_kib": round(statistics.median(rss)),
        "max_sampled_peak_process_tree_rss_kib": max(rss),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reference-command", required=True)
    parser.add_argument("--candidate-command")
    parser.add_argument("--reference-label", default="Python reference")
    parser.add_argument("--candidate-label", default="Rust candidate")
    parser.add_argument("--rounds", type=int, default=9)
    parser.add_argument("--sample-ms", type=float, default=5.0)
    parser.add_argument("--timeout", type=float, default=30.0)
    parser.add_argument("--cwd", type=Path, default=ROOT)
    parser.add_argument("--output", type=Path, help="Write JSON outside the checkout")
    args = parser.parse_args()
    if args.rounds < 1 or args.sample_ms <= 0 or args.timeout <= 0:
        parser.error("rounds, sample-ms, and timeout must be positive")
    cwd = args.cwd.resolve(strict=True)
    arms = [(args.reference_label, command(args.reference_command, "reference-command"))]
    if args.candidate_command:
        arms.append((args.candidate_label, command(args.candidate_command, "candidate-command")))

    records = {label: [] for label, _ in arms}
    for round_index in range(args.rounds):
        order = arms if round_index % 2 == 0 else list(reversed(arms))
        for label, argv in order:
            records[label].append(
                run_once(argv, cwd, args.sample_ms / 1000, args.timeout)
            )

    report = {
        "schema": "a0lite.runtime-benchmark.v1",
        "platform": platform.platform(),
        "python": platform.python_version(),
        "cwd": str(cwd),
        "sampling_interval_ms": args.sample_ms,
        "arms": {
            label: {"command": argv, "summary": summary(records[label]), "runs": records[label]}
            for label, argv in arms
        },
    }
    encoded = json.dumps(report, indent=2, sort_keys=True) + "\n"
    if args.output:
        output = args.output.resolve()
        if output == ROOT or ROOT in output.parents:
            parser.error("benchmark output must be outside the checkout")
        output.write_text(encoded, encoding="utf-8")
        print(output)
    else:
        print(encoded, end="")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
