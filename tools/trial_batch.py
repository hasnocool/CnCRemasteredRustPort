#!/usr/bin/env python3
"""Trial-translate every candidate module to find which are really self-contained.

A module is a true hybrid slice only if its header closure stays small and free
of the object model. This runs each candidate through cpp2rust in a scratch
directory and reports the result, so the migration plan is based on evidence
rather than on the file's #include list alone.

Usage: trial_batch.py [--cpp2rust PATH] [--keep]
"""
import argparse
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
ROOT = REPO / "CnC_Remastered_Collection"
SCRATCH = Path("/tmp/opencode/batch")
DEFAULT_CPP2RUST = "/tmp/opencode/cpp2rust/build/cpp2rust/cpp2rust"

# Modules already migrated, and known-good slices.
SKIP = {"BASE64.CPP", "CRC.CPP", "LCW.CPP"}

# Header-only / trivial modules with nothing to translate.
SKIP_PATTERNS = {"STUB.CPP", "CLASS.CPP", "COMINIT.CPP", "INT.CPP", "W95TRACE.CPP"}


# The prepared (lowercased) trees keep Linux' case-sensitive includes working.
PREPARED = {g: Path(f"/tmp/opencode/cnc/{'ra' if g == 'REDALERT' else 'td'}")
            for g in ("REDALERT", "TIBERIANDAWN")}


def candidates() -> list[tuple[str, Path]]:
    out = []
    for game in ("REDALERT", "TIBERIANDAWN"):
        tree = PREPARED[game]
        if not tree.is_dir():
            print(f"prepared tree missing: {tree}", file=sys.stderr)
            continue
        for path in sorted(tree.glob("*.cpp")):
            if path.name in SKIP or path.name.upper() in SKIP_PATTERNS:
                continue
            text = path.read_text(errors="replace")
            if re.search(r"^(?:class|struct)\s+\w+\s*:", text, re.M):
                continue
            if re.search(r"\bvirtual\b", text):
                continue
            if 'function.h"' in text:
                continue
            out.append((game, path))
    return out


def trial(game: str, path: Path, cpp2rust: Path) -> dict:
    mod = path.stem.lower()
    work = SCRATCH / mod
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    # Copy the whole prepared tree: a module's header closure is what decides
    # whether the translation stays small.
    shutil.copytree(path.parent, work, dirs_exist_ok=True)

    # `-I{work}` for the module's own tree, then the project's win32lib and the
    # repo's Win32 shim headers on -isystem. Without the shim, any header that
    # includes <io.h> or <new.h> has no closure at all.
    args = [
        "clang", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-DWIN32", "-DNDEBUG", "-D_WINDOWS",
        "-D_USRDLL", f"-D{game}_EXPORTS",
        f"-I{work}", "-isystem", "win32lib",
        "-isystem", str(REPO / "cpp" / "win32shim"),
        "-c", f"{mod}.cpp", "-o", f"{mod}.o",
    ]
    (work / "compile_commands.json").write_text(
        json.dumps([{"directory": str(work), "file": f"{mod}.cpp", "arguments": args}], indent=1)
    )

    env = dict(os.environ, PATH=str(Path.home() / ".cargo/bin") + ":" + os.environ["PATH"])
    proc = subprocess.run(
        [str(cpp2rust), "--model=unsafe", "--dir=.", "-o", "out.rs"],
        cwd=work, env=env, capture_output=True, text=True, timeout=300,
    )
    out = work / "out.rs"
    result = {"module": path.name, "game": game}
    if not out.exists():
        result["status"] = "no-output"
        result["log"] = (proc.stdout + proc.stderr).strip().splitlines()[-1:]
        return result

    text = out.read_text()
    result["bytes"] = out.stat().st_size
    result["fns"] = len(re.findall(r"pub unsafe fn|pub fn", text))
    result["traits"] = len(set(re.findall(r"pub trait (\w+)", text)))
    smells = []
    if re.search(r"\bvirtual\b", text):
        smells.append("virtual")
    if "impl DefaultConstructibleUnsafe" in text:
        smells.append("class-runtime")
    if re.search(r"0x[0-9a-fA-F]{8,}", text):
        smells.append("large-const")
    if len(text) > 200_000:
        smells.append(f"closure={len(text)//1000}KB")
    result["status"] = "ok" if not smells else "smell"
    result["smells"] = smells
    return result


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--cpp2rust", default=DEFAULT_CPP2RUST)
    ap.add_argument("--keep", action="store_true")
    args = ap.parse_args()

    cpp2rust = Path(args.cpp2rust)
    if not cpp2rust.is_file():
        print(f"cpp2rust not found: {cpp2rust}", file=sys.stderr)
        return 1
    SCRATCH.mkdir(parents=True, exist_ok=True)

    results = []
    for game, path in candidates():
        try:
            results.append(trial(game, path, cpp2rust))
        except subprocess.TimeoutExpired:
            results.append({"module": path.name, "game": game, "status": "timeout"})
        print(f"{path.name:<20} {results[-1]['status']:<10} "
              f"{results[-1].get('bytes', 0):>8} bytes  "
              f"{','.join(results[-1].get('smells', []))}", flush=True)

    ok = [r for r in results if r["status"] == "ok"]
    print(f"\n{len(ok)} clean, {len(results) - len(ok)} need attention")
    for r in results:
        if r["status"] != "ok":
            print(f"  {r['module']:<20} {r['status']} {r.get('smells', '')}")
    if not args.keep:
        shutil.rmtree(SCRATCH, ignore_errors=True)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())