"""Check portable import-library definitions against Windows system DLL exports."""

import ctypes
import os
import sys
from pathlib import Path


def main() -> None:
    if sys.platform != "win32":
        raise SystemExit("Windows import validation requires Windows")
    runtime = Path(__file__).resolve().parents[1] / "runtime"
    system32 = Path(os.environ["SystemRoot"]) / "System32"
    failures = []
    for path in (runtime / "kernel32.def", runtime / "ucrtbase.def"):
        lines = [
            line.strip()
            for line in path.read_text(encoding="utf-8").splitlines()
            if line.strip() and not line.lstrip().startswith(";")
        ]
        keyword, dll = lines[0].split()
        if keyword != "LIBRARY" or lines[1] != "EXPORTS":
            raise ValueError(f"unexpected definition format: {path.name}")
        library = ctypes.WinDLL(str(system32 / dll))
        for symbol in lines[2:]:
            try:
                getattr(library, symbol)
            except AttributeError:
                failures.append(f"{dll}: {symbol}")
            else:
                print(f"PASS {dll}: {symbol}")
    if failures:
        raise SystemExit("Missing Windows exports: " + ", ".join(failures))


if __name__ == "__main__":
    main()
