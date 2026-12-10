#!/usr/bin/env python3
"""Prepare the ``w95trace`` extraction for cpp2rust.

`REDALERT/W95TRACE.CPP` includes <windows.h> (the repo shim),
<stdio.h>, <stdarg.h>, <process.h> (the empty stub in
`cpp/measure_stubs/`) and "w95trace.h". Measured with
`tools/measure_units.py --defines shipped`: **3 own live lines** --
the implementation is `#if 0` (`W95TRACE.CPP:29-125`), leaving only
the empty variadic `OutputDebugStringW95` signature and braces.

What the pre-pass does:

1. derives `w95trace.cpp` from the pristine `W95TRACE.CPP`, inserting
   `#include "w95tracestub.h"` before the unit's own header (the stub
   supplies `LPCTSTR`, which the repo windows.h shim does not spell);
2. copies `W95TRACE.H` verbatim to `w95trace.h`;
3. asserts the live signature is present and the `#if 0` guard was
   not lifted;
4. compiles both translation units under the exact flags
   `regen_w95trace.sh` uses and requires 0 errors.

Deterministic and byte-stable from the pristine sources.

Usage: prepare_w95trace.py [DIR]
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "w95trace"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "W95TRACE.CPP"
PRISTINE_H = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "W95TRACE.H"

MEMBER = "void OutputDebugStringW95( LPCTSTR /*lpOutputString*/, ...)"

FLAGS = [
    "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED",
]


def derive_cpp(text: str) -> str:
    old = '#include "w95trace.h"'
    if text.count(old) != 1:
        raise SystemExit("prepare_w95trace: w95trace.h include not found once")
    return text.replace(old, '#include "w95tracestub.h"\n#include "w95trace.h"', 1)


def compile_check(root: Path, name: str) -> None:
    out = Path("/tmp/cnc_w95trace_prepare.o")
    cmd = FLAGS + [
        "-I", str(root),
        "-I", str(ROOT / "cpp" / "measure_stubs"),
        "-isystem", str(ROOT / "cpp" / "win32shim"),
        "-c", name, "-o", str(out),
    ]
    proc = subprocess.run(cmd, cwd=str(root), capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_w95trace: {name} does not compile to 0 errors\n{proc.stderr[-4000:]}")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root.mkdir(parents=True, exist_ok=True)
    (root / "w95trace.h").write_text(PRISTINE_H.read_text())
    text = derive_cpp(PRISTINE_CPP.read_text())
    if MEMBER not in text:
        raise SystemExit(f"prepare_w95trace: missing live body {MEMBER!r}")
    if text.count("#if 0") != 1:
        raise SystemExit("prepare_w95trace: #if 0 guard changed")
    (root / "w95trace.cpp").write_text(text)
    for name in ("w95tracestub.h", "w95tracestub.cpp"):
        if not (root / name).is_file():
            raise SystemExit(f"prepare_w95trace: stub TU {name} missing")
    compile_check(root, "w95tracestub.cpp")
    compile_check(root, "w95trace.cpp")
    print(f"prepare_w95trace: wrote {(root / 'w95trace.cpp')} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
