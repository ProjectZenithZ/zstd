#!/usr/bin/env python3
"""Thin wrapper delegating to the shared ProjectZenithZ/zbench framework."""
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
ZBENCH_ROOT = REPO_ROOT.parent / "zbench"

if ZBENCH_ROOT.is_dir():
    sys.path.insert(0, str(ZBENCH_ROOT))

try:
    from zbench.runner import main
except ImportError as exc:
    raise SystemExit(
        "zbench not found. Clone ProjectZenithZ/zbench alongside zstd (../zbench) "
        "or install it with `pip install -e ../zbench`."
    ) from exc

if __name__ == "__main__":
    raise SystemExit(main(["--root", str(REPO_ROOT), *sys.argv[1:]]))
