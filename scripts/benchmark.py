"""Measure a fixed native workload; results include process and linker costs."""
import argparse
import json
import statistics
import subprocess
import tempfile
import time
from pathlib import Path


def timed(command):
    start = time.perf_counter()
    output = subprocess.run(command, capture_output=True, check=True, timeout=120)
    return (time.perf_counter() - start) * 1000, output.stdout


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--compiler", required=True, type=Path)
    parser.add_argument("--repeat", type=int, default=3, choices=range(1, 21))
    args = parser.parse_args()
    compiler = str(args.compiler.resolve())
    root = Path(__file__).resolve().parents[1]
    fixture = root / "examples" / "benchmark.nrn"
    expected = str(sum(i % 97 for i in range(2_000_000))).encode()
    report = {
        "compiler": subprocess.check_output([compiler, "--version"], timeout=10).decode().strip(),
        "workload": fixture.name,
        "repetitions": args.repeat,
        "modes": {},
    }
    with tempfile.TemporaryDirectory() as temporary:
        for mode in ("none", "speed", "size"):
            executable = Path(temporary) / (mode + ".exe")
            builds, runs = [], []
            for _ in range(args.repeat):
                executable.unlink(missing_ok=True)
                elapsed, _ = timed(
                    [compiler, "build", str(fixture), "--opt", mode, "-o", str(executable)]
                )
                builds.append(elapsed)
                elapsed, stdout = timed([str(executable)])
                if stdout.strip() != expected:
                    raise RuntimeError(f"unexpected observable output for mode {mode}")
                runs.append(elapsed)
            report["modes"][mode] = {
                "build_median_ms": round(statistics.median(builds), 3),
                "run_median_ms": round(statistics.median(runs), 3),
                "executable_bytes": executable.stat().st_size,
            }
    print(json.dumps(report, indent=2))


if __name__ == "__main__":
    main()
