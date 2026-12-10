#!/usr/bin/env python3
"""Prepare the ``ccdde_td`` (Tiberian Dawn) extraction for cpp2rust.

`TIBERIANDAWN/CCDDE.CPP` includes `<WINDOWS.H>`, `"ccdde.h"`,
`<stdio.h>` and `<timer.h>`. The TD twin of `cnc_ccdde`: the live
bodies are the same, with `CC95AlreadyRunning`/`CCDebugString` and
the `"CONQUER"` server name in place of the Red Alert spellings, and
no `#ifdef WIN32` guard around the cpp (the header keeps its guard,
so the shipped `WIN32` defines still apply). The `*Class` set reaching
it is `DDEServerClass`, `Instance_Class`/`DDE_Class` and `TimerClass`.

What the pre-pass does:

1. derives `ccdde_td.cpp` from the pristine `CCDDE.CPP`, routing the
   `<timer.h>` include at `ccddestub_td.h` (the stub carries the
   flattened `TimerClass`, the DDEML surface `Instance_Class`'s
   shipped live bodies reach, and the module's own externs) and
   `"ccdde.h"` at `"ccdde_td.h"`;
2. derives `ccdde_td.h` from the pristine `CCDDE.H`, routing its
   `"dde.h"` include at `"dde_td.h"`;
3. derives `dde_td.h` from the pristine `DDE.H`, inserting
   `#include "ccddestub_td.h"` after the `__DDE_H` guard so the class
   declaration sees the DDEML handle types;
4. asserts every live member is still present;
5. compiles both translation units under the exact flags
   `regen_ccdde_td.sh` uses and requires 0 errors.

Deterministic and byte-stable from the pristine sources.

Usage: prepare_ccdde_td.py [DIR]
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "ccdde_td"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "CCDDE.CPP"
PRISTINE_H = ROOT / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "CCDDE.H"
PRISTINE_DDE_H = ROOT / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "DDE.H"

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
    "-D_WINDOWS", "-D_USRDLL",
    "-ftrivial-auto-var-init=zero",
]


def derive_cpp(text: str) -> str:
    old = '#include <timer.h>'
    if text.count(old) != 1:
        raise SystemExit("prepare_ccdde_td: timer.h include not found once")
    text = text.replace(old, '#include "ccddestub_td.h"', 1)
    old = '#include "ccdde.h"'
    if text.count(old) != 1:
        raise SystemExit("prepare_ccdde_td: ccdde.h include not found once")
    return text.replace(old, '#include "ccdde_td.h"', 1)


def derive_ccdde_header(text: str) -> str:
    old = '#include "dde.h"'
    if text.count(old) != 1:
        raise SystemExit("prepare_ccdde_td: dde.h include not found once")
    return text.replace(old, '#include "dde_td.h"', 1)


def derive_dde_header(text: str) -> str:
    anchor = "#define\t__DDE_H\n"
    if text.count(anchor) != 1:
        raise SystemExit("prepare_ccdde_td: __DDE_H guard not found once")
    return text.replace(anchor, anchor + '\n#include "ccddestub_td.h"\n', 1)


def compile_check(root: Path, name: str) -> None:
    out = Path("/tmp/cnc_ccdde_td_prepare.o")
    cmd = FLAGS + [
        "-I", str(root),
        "-isystem", str(ROOT / "cpp" / "win32shim"),
        "-c", name, "-o", str(out),
    ]
    proc = subprocess.run(cmd, cwd=str(root), capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_ccdde_td: {name} does not compile to 0 errors\n{proc.stderr[-4000:]}")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root.mkdir(parents=True, exist_ok=True)
    (root / "dde_td.h").write_text(derive_dde_header(PRISTINE_DDE_H.read_text()))
    (root / "ccdde_td.h").write_text(derive_ccdde_header(PRISTINE_H.read_text()))
    text = derive_cpp(PRISTINE_CPP.read_text())
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_ccdde_td: missing live body {member!r}")
    if "<timer.h>" in text:
        raise SystemExit("prepare_ccdde_td: timer.h umbrella survived")
    (root / "ccdde_td.cpp").write_text(text)
    for name in ("ccddestub_td.h", "ccddestub_td.cpp"):
        if not (root / name).is_file():
            raise SystemExit(f"prepare_ccdde_td: stub TU {name} missing")
    compile_check(root, "ccddestub_td.cpp")
    compile_check(root, "ccdde_td.cpp")
    print(f"prepare_ccdde_td: wrote {(root / 'ccdde_td.cpp')} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
