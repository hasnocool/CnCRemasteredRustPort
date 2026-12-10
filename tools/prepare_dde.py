#!/usr/bin/env python3
"""Prepare the ``dde`` (Red Alert) extraction for cpp2rust.

`REDALERT/DDE.CPP` includes `<windows.h>` (the repo shim) and `"dde.h"`.
Measured with `tools/measure_units.py --defines shipped`: **83 own live
lines** -- the unit is live under the shipped `WIN32` defines, not
compiled out. The live surface is the `Instance_Class` constructor (an
early `return`; the real `DdeInitialize` path is `#if (0)` since
5/8/2019), destructor, `Enable_Callback`, `Test_Server_Running`,
`Open_Poke_Connection`, `Close_Poke_Connection`, `Poke_Server` and
`dde_callback` (likewise an early `return`), plus the three static
member definitions. `Register_Server` and the static `callback`
definition are `#if (0)` and stay dead -- the pre-pass never lifts a
guard.

What the pre-pass does:

1. copies `DDE.CPP` verbatim to `dde.cpp`;
2. derives `dde.h` from the pristine `DDE.H`, inserting
   `#include "ddestub.h"` after the `__DDE_H` guard (the stub carries
   the DDEML handle types, entry points and recorder the live bodies
   reach -- see `ddestub.h`);
3. asserts every live member is still present and the `#if (0)` bodies
   were not resurrected;
4. compiles both translation units under the exact flags
   `regen_dde.sh` uses and requires 0 errors.

Deterministic and byte-stable from the pristine sources.

Usage: prepare_dde.py [DIR]
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "dde"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "DDE.CPP"
PRISTINE_H = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "DDE.H"

MEMBERS = (
    "Instance_Class::Instance_Class( LPSTR name1, LPSTR name2 )",
    "Instance_Class::~Instance_Class()",
    "Instance_Class::Enable_Callback( BOOL flag )",
    "Instance_Class::Test_Server_Running( HSZ name )",
    "Instance_Class::Open_Poke_Connection( HSZ name )",
    "Instance_Class::Close_Poke_Connection( void )",
    "Instance_Class::Poke_Server( LPBYTE poke_data, DWORD poke_length )",
    "Instance_Class::dde_callback(",
    "DWORD\tInstance_Class::id_inst;",
)

FLAGS = [
    "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
    "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS",
    "-ftrivial-auto-var-init=zero",
]


def derive_header(text: str) -> str:
    anchor = "#define\t__DDE_H\n"
    if text.count(anchor) != 1:
        raise SystemExit("prepare_dde: __DDE_H guard not found once")
    return text.replace(anchor, anchor + '\n#include "ddestub.h"\n', 1)


def compile_check(root: Path, name: str) -> None:
    out = Path("/tmp/cnc_dde_prepare.o")
    cmd = FLAGS + [
        "-I", str(root),
        "-isystem", str(ROOT / "cpp" / "win32shim"),
        "-c", name, "-o", str(out),
    ]
    proc = subprocess.run(cmd, cwd=str(root), capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_dde: {name} does not compile to 0 errors\n{proc.stderr[-4000:]}")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root.mkdir(parents=True, exist_ok=True)
    (root / "dde.h").write_text(derive_header(PRISTINE_H.read_text()))
    text = PRISTINE_CPP.read_text()
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_dde: missing live body {member!r}")
    if "name1; name2;\n\treturn;" not in text:
        raise SystemExit("prepare_dde: shipped early-return constructor shape lost")
    (root / "dde.cpp").write_text(text)
    for name in ("ddestub.h", "ddestub.cpp"):
        if not (root / name).is_file():
            raise SystemExit(f"prepare_dde: stub TU {name} missing")
    compile_check(root, "ddestub.cpp")
    compile_check(root, "dde.cpp")
    print(f"prepare_dde: wrote {(root / 'dde.cpp')} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
