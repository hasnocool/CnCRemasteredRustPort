#!/usr/bin/env python3
"""Run clang's front end over every translation unit in a prepared tree.

This measures the real blocker for automated translation: how many TUs clang can
parse at all.  It does not link, so unresolved Win32 symbols do not matter.

Usage:
    python3 tools/sweep_clang.py --tree /tmp/cnc/td --mingw /tmp/cnc/mingw
"""

import argparse
import concurrent.futures
import json
import os
import re
import subprocess
import sys
from pathlib import Path


def build_flags(tree: Path, mingw: Path, game: str) -> list[str]:
    defines = [
        "-DTRUE_FALSE_DEFINED",
        "-DWIN32",
        "-DNDEBUG",
        "-D_WINDOWS",
        "-D_USRDLL",
        f"-D{game}_EXPORTS",
        # windows.h supplies these macros in the MSVC build.
        "-Dmin(a,b)=((a)<(b)?(a):(b))",
        "-Dmax(a,b)=((a)>(b)?(a):(b))",
    ]
    return [
        "-x", "c++",
        "--target=i686-w64-windows-gnu",
        "-std=gnu++14",
        "-fms-extensions",
        "-fdelayed-template-parsing",
        "-w",
        "-fsyntax-only",
        *defines,
        f"-isystem{tree / 'win32lib'}",
        "-isystem", str(mingw / "usr" / "i686-w64-mingw32" / "include"),
    ]


def check(path: Path, flags: list[str], timeout: int) -> dict:
    try:
        proc = subprocess.run(
            ["clang", *flags, str(path)],
            capture_output=True, text=True, timeout=timeout,
        )
    except subprocess.TimeoutExpired:
        return {"file": path.name, "status": "timeout", "error": ""}
    if proc.returncode == 0:
        return {"file": path.name, "status": "ok", "error": ""}
    errors = [line for line in proc.stderr.splitlines() if "error:" in line]
    first = errors[0] if errors else (proc.stderr.splitlines() or [""])[0]
    return {
        "file": path.name,
        "status": "error",
        "errors": len(errors),
        "error": first[:300],
    }


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--tree", required=True)
    parser.add_argument("--mingw", required=True)
    parser.add_argument("--game", default="TIBERIANDAWN")
    parser.add_argument("--jobs", type=int, default=os.cpu_count() or 4)
    parser.add_argument("--timeout", type=int, default=120)
    parser.add_argument("--extra-arg", action="append", default=[],
                        help="extra clang argument (repeatable)")
    parser.add_argument("--json", default=None)
    args = parser.parse_args()

    tree = Path(args.tree).resolve()
    mingw = Path(args.mingw).resolve()
    flags = build_flags(tree, mingw, args.game) + args.extra_arg
    sources = sorted(tree.glob("*.cpp"))
    if not sources:
        print(f"error: no .cpp files in {tree}", file=sys.stderr)
        return 1

    results = []
    with concurrent.futures.ThreadPoolExecutor(max_workers=args.jobs) as pool:
        futures = [pool.submit(check, p, flags, args.timeout) for p in sources]
        for i, fut in enumerate(concurrent.futures.as_completed(futures), 1):
            results.append(fut.result())
            if i % 25 == 0:
                print(f"  checked {i}/{len(sources)}", file=sys.stderr)

    results.sort(key=lambda r: r["file"])
    ok = [r for r in results if r["status"] == "ok"]
    errs = [r for r in results if r["status"] == "error"]
    timeouts = [r for r in results if r["status"] == "timeout"]

    print(f"\n{args.game}: {len(ok)}/{len(results)} TUs parse "
          f"({100 * len(ok) / len(results):.1f}%), {len(errs)} errors, {len(timeouts)} timeouts")

    buckets: dict[str, int] = {}
    for r in errs:
        msg = re.sub(r"^.*?: error: ", "", r["error"])
        msg = re.sub(r"'[^']*'", "'X'", msg)[:90]
        buckets[msg] = buckets.get(msg, 0) + 1
    if buckets:
        print("\ntop error classes:")
        for msg, n in sorted(buckets.items(), key=lambda kv: -kv[1])[:15]:
            print(f"  {n:4d}  {msg}")

    if args.json:
        Path(args.json).write_text(json.dumps(results, indent=2))
        print(f"\nwrote {args.json}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
