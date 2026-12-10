#!/usr/bin/env python3
"""Prepare the ``dde_td`` (Tiberian Dawn) extraction for cpp2rust.

`TIBERIANDAWN/DDE.CPP` includes `<windows.h>` (the repo shim) and
`"dde.h"`. Measured with `tools/measure_units.py --defines shipped`:
the unit is live (the TD copy carries no `#ifdef WIN32` guard, unlike
the Red Alert copy, but its live bodies are the same). The live
surface is the `Instance_Class` constructor (an early `return`; the
real `DdeInitialize` path is `#if (0)`), destructor,
`Enable_Callback`, `Test_Server_Running`, `Open_Poke_Connection`,
`Close_Poke_Connection`, `Poke_Server` and `dde_callback` (likewise an
early `return`), plus the three static member definitions.
`Register_Server` and the static `callback` definition are `#if (0)`
and stay dead -- the pre-pass never lifts a guard.

What the pre-pass does:

1. derives `dde_td.cpp` from the pristine `DDE.CPP`, routing the
   `"dde.h"` include at `"dde_td.h"`;
2. derives `dde_td.h` from the pristine `DDE.H`, inserting
   `#include "ddestub_td.h"` after the `__DDE_H` guard (the stub
   carries the DDEML handle types, entry points and recorder the live
   bodies reach -- see `ddestub_td.h`);
3. pins Win32 `DWORD`/`LPDWORD` to `uint32_t`/`uint32_t *` in both
   derived files: the shim's `DWORD` is `unsigned long` (64-bit on
   Linux) while Win32 `DWORD` is 32-bit, so `id_inst`, `Poke_Server`'s
   length and `dde_callback`'s `dwData1`/`dwData2` must be `uint32_t`
   for the C++ side to match the Rust `u32` side;
4. asserts every live member is still present and the `#if (0)` bodies
   were not resurrected;
5. compiles both translation units under the exact flags
   `regen_dde_td.sh` uses and requires 0 errors.

Deterministic and byte-stable from the pristine sources.

Usage: prepare_dde_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "dde_td"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "DDE.CPP"
PRISTINE_H = ROOT / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "DDE.H"

MEMBERS = (
    "Instance_Class::Instance_Class( LPSTR name1, LPSTR name2 )",
    "Instance_Class::~Instance_Class()",
    "Instance_Class::Enable_Callback( BOOL flag )",
    "Instance_Class::Test_Server_Running( HSZ name )",
    "Instance_Class::Open_Poke_Connection( HSZ name )",
    "Instance_Class::Close_Poke_Connection( void )",
    "Instance_Class::Poke_Server( LPBYTE poke_data, uint32_t poke_length )",
    "Instance_Class::dde_callback(",
    "uint32_t\tInstance_Class::id_inst;",
)

FLAGS = [
    "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
    "-D_WINDOWS", "-D_USRDLL",
    "-ftrivial-auto-var-init=zero",
]


def pin_win32_widths(text: str, name: str) -> str:
    # LPDWORD first: `(LPDWORD) NULL` -> `(uint32_t *) NULL`.
    text, n_ptr = re.subn(r"\bLPDWORD\b", "uint32_t *", text)
    text, n_dword = re.subn(r"\bDWORD\b", "uint32_t", text)
    if n_dword == 0:
        raise SystemExit(f"prepare_dde_td: no DWORD to pin in {name}")
    if re.search(r"\b(?:LP)?DWORD\b", text):
        raise SystemExit(f"prepare_dde_td: unpinned DWORD remains in {name}")
    return text


def derive_cpp(text: str) -> str:
    old = '#include\t"dde.h"'
    if text.count(old) != 1:
        raise SystemExit("prepare_dde_td: dde.h include not found once")
    return pin_win32_widths(text.replace(old, '#include "dde_td.h"', 1), "dde_td.cpp")


def derive_header(text: str) -> str:
    anchor = "#define\t__DDE_H\n"
    if text.count(anchor) != 1:
        raise SystemExit("prepare_dde_td: __DDE_H guard not found once")
    text = text.replace(anchor, anchor + '\n#include "ddestub_td.h"\n', 1)
    return pin_win32_widths(text, "dde_td.h")


def compile_check(root: Path, name: str) -> None:
    out = Path("/tmp/cnc_dde_td_prepare.o")
    cmd = FLAGS + [
        "-I", str(root),
        "-isystem", str(ROOT / "cpp" / "win32shim"),
        "-c", name, "-o", str(out),
    ]
    proc = subprocess.run(cmd, cwd=str(root), capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_dde_td: {name} does not compile to 0 errors\n{proc.stderr[-4000:]}")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root.mkdir(parents=True, exist_ok=True)
    (root / "dde_td.h").write_text(derive_header(PRISTINE_H.read_text()))
    text = derive_cpp(PRISTINE_CPP.read_text())
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_dde_td: missing live body {member!r}")
    if "name1;\n\tname2;\n\treturn;" not in text:
        raise SystemExit("prepare_dde_td: shipped early-return constructor shape lost")
    (root / "dde_td.cpp").write_text(text)
    for name in ("ddestub_td.h", "ddestub_td.cpp"):
        if not (root / name).is_file():
            raise SystemExit(f"prepare_dde_td: stub TU {name} missing")
    compile_check(root, "ddestub_td.cpp")
    compile_check(root, "dde_td.cpp")
    print(f"prepare_dde_td: wrote {(root / 'dde_td.cpp')} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
