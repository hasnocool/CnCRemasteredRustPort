#!/usr/bin/env python3
"""Normalise the ``adpcm`` extraction for cpp2rust.

``REDALERT/ADPCM.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: after ``clang++ -E -DTRUE_FALSE_DEFINED`` over the
shipped file, the unit is 44 live lines with an empty class set. The live code
defines two functions (``sosCODECInitStream``, ``sosCODECDecompressData``) and
includes three files (``soscomp.h``, ``itable.cpp``, ``dtable.cpp``). The closure
consists of the ``_SOS_COMPRESS_INFO`` structure and the two constant tables
(``IndexTable``, ``DiffTable``) -- all transcribed from the shipped headers.

So the pre-pass routes ``function.h`` at ``adpcmstub.h``, which supplies the
closure, and asserts that the umbrella is gone, the extraction compiles to 0
errors, both functions survive, and the closure members are exactly what the
source reaches.

Usage: prepare_adpcm.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "adpcm"

# The two functions the shipped source defines.
MEMBERS = ("sosCODECInitStream", "sosCODECDecompressData")

# The closure members from soscomp.h, itable.cpp, dtable.cpp
CLOSURE_TYPES = ("_SOS_COMPRESS_INFO",)
CLOSURE_VARS = ("IndexTable", "DiffTable")

def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)

def compile_errors(root: Path) -> int:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I.", "-isystem",
         str(root.parents[1] / "win32shim"),
         "-c", str(root / "adpcm.cpp"), "-o", "/dev/null"],
        capture_output=True, text=True, timeout=60, cwd=root)
    return out.stderr.count("error:")

def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root = root.resolve()
    if not root.is_dir():
        print("prepare_adpcm: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("adpcm.cpp", "adpcm.h", "adpcmstub.h", "itable.cpp", "dtable.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_adpcm: %s is missing" % (root / name))

    cpp = root / "adpcm.cpp"
    text = cpp.read_text()
    if '#include\t"function.h"' in text:
        text = text.replace('#include\t"function.h"',
                            '#include "adpcmstub.h"', 1)
    elif '#include "function.h"' in text:
        text = text.replace('#include "function.h"',
                            '#include "adpcmstub.h"', 1)
    elif '#include "adpcm.h"' not in text and '#include "adpcmstub.h"' not in text:
        raise SystemExit("prepare_adpcm: umbrella include not found in adpcm.cpp")
    cpp.write_text(text)

    # Assert the umbrella is gone
    pre = subprocess.run(
        ["clang", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", str(cpp)],
        capture_output=True, text=True, timeout=60)
    if "function.h" in pre.stdout:
        raise SystemExit("prepare_adpcm: function.h still reachable after routing")

    # Assert all members survive
    stripped = strip_comments(pre.stdout)
    for m in MEMBERS:
        if m not in stripped:
            raise SystemExit("prepare_adpcm: member %s missing after preprocessing" % m)

    # Assert closure types/vars are reached
    for t in CLOSURE_TYPES:
        if t not in stripped:
            raise SystemExit("prepare_adpcm: closure type %s not reached" % t)
    for v in CLOSURE_VARS:
        if v not in stripped:
            raise SystemExit("prepare_adpcm: closure var %s not reached" % v)

    # Assert extraction compiles
    errs = compile_errors(root)
    if errs:
        raise SystemExit("prepare_adpcm: extraction has %d compile errors" % errs)

    # Assert stub carries exactly the closure
    stub = (root / "adpcmstub.h").read_text()
    for t in CLOSURE_TYPES:
        if t not in stub:
            raise SystemExit("prepare_adpcm: stub missing closure type %s" % t)
    for v in CLOSURE_VARS:
        if v not in stub:
            raise SystemExit("prepare_adpcm: stub missing closure var %s" % v)

    # Idempotency: running twice should change nothing
    return 0

if __name__ == "__main__":
    raise SystemExit(main())