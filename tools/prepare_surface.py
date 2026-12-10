#!/usr/bin/env python3
"""Prepare the `surface` (Red Alert) extraction for cpp2rust.

`REDALERT/SURFACE.CPP` is compiled out in the shipped build: `#if (0)//PG`
wraps the whole file, and `tools/measure_units.py` reports 0 own live lines.
The extraction resurrects the body verbatim so the translation has something
to translate:

1. the `#if (0)//PG` line and the trailing `#endif` are dropped;
2. `#include "FUNCTION.H"` and `#include "surface.h"` collapse to the single
   `#include "surface.h"` the extraction carries (`surface.h` includes
   `surfacestub.h`, which supplies `Buffer` and `Rect`);
3. repairs the one uncompilable shipped line: the line-segment loop copies
   `width` bytes per row, but `width` is the other overload's local and is
   out of scope here; the pointer advances beside it use `rect.Width`, so
   the copy length is `rect.Width` (the file was never compiled);
4. asserts the four shipped bodies are still present;
5. compiles the extraction under the exact flags `regen_surface.sh` uses and
   requires 0 errors.

Deterministic and byte-stable from the pristine source: re-running rewrites
`cpp/extracted/surface/surface.cpp` with identical bytes.

Usage: prepare_surface.py [DIR]
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "surface"
PRISTINE = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "SURFACE.CPP"

GUARD = "#if (0)//PG"
MEMBERS = (
    "Surface::Surface(int w, int h, Buffer const * buffer, int pitch)",
    "Surface::Surface(Surface const & surface, int x, int y, int w, int h)",
    "Surface::Copy_To(Buffer & buffer, int x, int y, int w, int h) const",
    "Surface::Copy_To(Rect const & fromrect, Buffer & tobuffer) const",
)


def derive(text: str) -> str:
    if text.count(GUARD) != 1:
        raise SystemExit(f"prepare_surface: expected one {GUARD!r} guard")
    text = text.replace(GUARD + "\n", "", 1)
    stripped = text.rstrip()
    if not stripped.endswith("#endif"):
        raise SystemExit("prepare_surface: file does not end with #endif")
    text = stripped[: -len("#endif")].rstrip() + "\n"
    old = '#include "FUNCTION.H"\n#include "surface.h"'
    if text.count(old) != 1:
        raise SystemExit("prepare_surface: include pair not found verbatim")
    text = text.replace(old, '#include "surface.h"', 1)
    # The shipped line-segment loop copies `width` bytes per row, but no
    # `width` is in scope in this overload -- it is the other overload's
    # local. The file was never compiled (`#if (0)`); the only reading that
    # matches the pointer advances (`dest += rect.Width`,
    # `source += rect.Width + pitch`) is `rect.Width`.
    if text.count("memmove(dest, source, width);") != 1:
        raise SystemExit("prepare_surface: stray-width memmove not found")
    text = text.replace("memmove(dest, source, width);",
                        "memmove(dest, source, rect.Width);", 1)
    return text


def compile_check(root: Path):
    out = Path("/tmp/cnc_surface_prepare.o")
    cmd = [
        "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
        "-DTRUE_FALSE_DEFINED", "-I", str(root),
        "-isystem", str(ROOT / "cpp" / "win32shim"),
        "-c", str(root / "surface.cpp"), "-o", str(out),
    ]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_surface: compile check failed\n{proc.stderr[-4000:]}")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    text = derive(PRISTINE.read_text())
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_surface: missing body {member!r}")
    if "FUNCTION.H" in text or GUARD in text:
        raise SystemExit("prepare_surface: guard or umbrella survived")
    dest = root / "surface.cpp"
    dest.write_text(text)
    compile_check(root)
    print(f"prepare_surface: wrote {dest} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
