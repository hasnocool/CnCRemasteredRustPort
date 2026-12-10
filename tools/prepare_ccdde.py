#!/usr/bin/env python3
"""Prepare the ``ccdde`` (Red Alert) extraction for cpp2rust.

`REDALERT/CCDDE.CPP` includes `<WINDOWS.H>`, `"ccdde.h"`, `<stdio.h>`
and `<timer.h>`. Measured with `tools/measure_units.py --defines
shipped`: **130 own live lines** -- the unit is live under the
shipped `WIN32` defines (the whole file sits under `#ifdef WIN32`),
so it is translated, not documented away. The `*Class` set reaching
it is `DDEServerClass`, `Instance_Class`/`DDE_Class` and
`TimerClass`.

What the pre-pass does:

1. derives `ccdde.cpp` from the pristine `CCDDE.CPP`, routing the
   `<timer.h>` include at `ccddestub.h` (the stub carries the
   flattened `TimerClass`, the DDEML surface `Instance_Class`'s
   shipped live bodies reach, and the module's own externs);
2. copies `CCDDE.H` verbatim to `ccdde.h`;
3. derives `dde.h` from the pristine `DDE.H`, inserting
   `#include "ccddestub.h"` after the `__DDE_H` guard so the class
   declaration sees the DDEML handle types;
4. asserts every live member is still present;
5. compiles both translation units under the exact flags
   `regen_ccdde.sh` uses and requires 0 errors.

Deterministic and byte-stable from the pristine sources.

Usage: prepare_ccdde.py [DIR]
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "ccdde"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "CCDDE.CPP"
PRISTINE_H = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "CCDDE.H"
PRISTINE_DDE_H = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "DDE.H"

MEMBERS = (
    "BOOL CALLBACK DDE_Callback (unsigned char *data, long length)",
    "DDEServerClass::DDEServerClass(void)",
    "void DDEServerClass::Enable(void)",
    "void DDEServerClass::Disable(void)",
    "DDEServerClass::~DDEServerClass(void)",
    "BOOL DDEServerClass::Callback(unsigned char *data, long length)",
    "char *DDEServerClass::Get_MPlayer_Game_Info (void)",
    "void DDEServerClass::Delete_MPlayer_Game_Info(void)",
    "int DDEServerClass::Time_Since_Heartbeat(void)",
    "BOOL Send_Data_To_DDE_Server (char *data, int length, int packet_type)",
)

FLAGS = [
    "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
    "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS",
    "-ftrivial-auto-var-init=zero",
]


def derive_cpp(text: str) -> str:
    old = '#include <timer.h>'
    if text.count(old) != 1:
        raise SystemExit("prepare_ccdde: timer.h include not found once")
    return text.replace(old, '#include "ccddestub.h"', 1)


def derive_dde_header(text: str) -> str:
    anchor = "#define\t__DDE_H\n"
    if text.count(anchor) != 1:
        raise SystemExit("prepare_ccdde: __DDE_H guard not found once")
    return text.replace(anchor, anchor + '\n#include "ccddestub.h"\n', 1)


def compile_check(root: Path, name: str) -> None:
    out = Path("/tmp/cnc_ccdde_prepare.o")
    cmd = FLAGS + [
        "-I", str(root),
        "-isystem", str(ROOT / "cpp" / "win32shim"),
        "-c", name, "-o", str(out),
    ]
    proc = subprocess.run(cmd, cwd=str(root), capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_ccdde: {name} does not compile to 0 errors\n{proc.stderr[-4000:]}")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root.mkdir(parents=True, exist_ok=True)
    (root / "dde.h").write_text(derive_dde_header(PRISTINE_DDE_H.read_text()))
    (root / "ccdde.h").write_text(PRISTINE_H.read_text())
    text = derive_cpp(PRISTINE_CPP.read_text())
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_ccdde: missing live body {member!r}")
    if "<timer.h>" in text:
        raise SystemExit("prepare_ccdde: timer.h umbrella survived")
    (root / "ccdde.cpp").write_text(text)
    for name in ("ccddestub.h", "ccddestub.cpp"):
        if not (root / name).is_file():
            raise SystemExit(f"prepare_ccdde: stub TU {name} missing")
    compile_check(root, "ccddestub.cpp")
    compile_check(root, "ccdde.cpp")
    print(f"prepare_ccdde: wrote {(root / 'ccdde.cpp')} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
