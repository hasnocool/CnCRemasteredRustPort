#!/usr/bin/env python3
"""Prepare the ``mplib`` extraction for cpp2rust.

`REDALERT/MPLIB.CPP` includes `types.h`, `mgenord.h`, `magic.h`,
`rtq.h`, `<mem.h>`, `<i86.h>`, `<assert.h>` and `mplib.h`. The vendor
headers `mgenord.h`/`magic.h`/`rtq.h`/`mplib.h` are absent from the
shipped tree (empty files in `cpp/measure_stubs/`); `types.h`,
`<mem.h>` and `<i86.h>` resolve to `cpp/win32shim`. Measured with
`tools/measure_units.py --defines shipped`: **75 own live lines**,
empty class set -- nine free functions, each a register wrapper over
`int386` (the MGen VxD), returning one register field.

What the pre-pass does:

1. derives `mplib.cpp` from the pristine `MPLIB.CPP`, routing the four
   vendor includes at `mplibstub.h` (the stub carries `union REGS`,
   `int386`, `RTQ_NODE` and the `MGENVXD_*` constants -- see
   `mplibstub.h` for the stub-chosen constant values);
2. asserts every live function is still present and the extraction is
   verbatim apart from that routing;
3. compiles both translation units under the exact flags
   `regen_mplib.sh` uses and requires 0 errors.

Deterministic and byte-stable from the pristine source.

Usage: prepare_mplib.py [DIR]
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "mplib"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "MPLIB.CPP"

MEMBERS = (
    "void\nYield(void)",
    "void\nPostWindowsMessage(void)",
    "int MGenGetQueueCtr(int qNo)",
    "RTQ_NODE *MGenMoveTo(int qFrom, int qTo)",
    "RTQ_NODE *MGenGetNode(int q)",
    "RTQ_NODE *MGenGetMasterNode(unsigned *size)",
    "int MGenFlushNodes(int qFrom, int qTo)",
    "int MGenMCount(unsigned lowerOrderBits, unsigned upperOrderBits)",
    "int MGenSanityCheck(void)",
)

ROUTING = (
    ('#include "mgenord.h"', '#include "mplibstub.h"'),
    ('#include "magic.h"', '#include "mplibstub.h"'),
    ('#include "rtq.h"', '#include "mplibstub.h"'),
    ('#include "mplib.h"', '#include "mplibstub.h"'),
)

FLAGS = [
    "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED",
]


def derive_cpp(text: str) -> str:
    # The pristine file ends with the DOS EOF marker (Ctrl-Z, no final
    # newline); cpp2rust aborts on it (measured: `LLVM ERROR: no type
    # rule for builtin type: unsigned int`). Strip that one byte.
    text = text.rstrip("\x1a")
    for old, new in ROUTING:
        if text.count(old) != 1:
            raise SystemExit(f"prepare_mplib: {old!r} not found once")
        text = text.replace(old, new, 1)
    return text


def compile_check(root: Path, name: str) -> None:
    out = Path("/tmp/cnc_mplib_prepare.o")
    cmd = FLAGS + [
        "-I", str(root),
        "-isystem", str(ROOT / "cpp" / "win32shim"),
        "-c", name, "-o", str(out),
    ]
    proc = subprocess.run(cmd, cwd=str(root), capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_mplib: {name} does not compile to 0 errors\n{proc.stderr[-4000:]}")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root.mkdir(parents=True, exist_ok=True)
    pristine = PRISTINE_CPP.read_text()
    text = derive_cpp(pristine)
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_mplib: missing live body {member!r}")
    for gone in ('"mgenord.h"', '"magic.h"', '"rtq.h"', '"mplib.h"'):
        if gone in text:
            raise SystemExit(f"prepare_mplib: vendor include {gone} survived")
    (root / "mplib.cpp").write_text(text)
    for name in ("mplibstub.h", "mplibstub.cpp"):
        if not (root / name).is_file():
            raise SystemExit(f"prepare_mplib: stub TU {name} missing")
    compile_check(root, "mplibstub.cpp")
    compile_check(root, "mplib.cpp")
    print(f"prepare_mplib: wrote {(root / 'mplib.cpp')} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
