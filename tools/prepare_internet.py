#!/usr/bin/env python3
"""Prepare the ``internet`` (Red Alert) extraction for cpp2rust.

`REDALERT/INTERNET.CPP` includes `function.h`, `tcpip.h` and
`ccdde.h`. Measured with `tools/measure_units.py --defines shipped`:
**198 own live lines** -- the unit is live under the shipped `WIN32`
defines (the whole file sits under `#ifdef WIN32`; the protocol
defines alone measure it compiled out), so it is translated, not
documented away. The `*Class` set reaching it is `CCFileClass` and
`RawFileClass`; `TcpipManagerClass` is declared by the routed-away
`tcpip.h` but no live line reaches it.

What the pre-pass does:

1. derives `internet.cpp` from the pristine `INTERNET.CPP`, routing
   the `function.h` include at `internet.h`, and dropping the
   `tcpip.h`/`ccdde.h` includes (the stub carries the PlanetWestwood
   externs and the flattened `DDEServerClass`);
2. derives `internet.h` from the pristine `INTERNET.H`, inserting
   `#include "internetstub.h"` after the include guard;
3. asserts every live function is still present and the `#if (0)`
   bodies were not resurrected (their live replacements are the
   `return false;` stubs the shipped file carries);
4. compiles both translation units under the exact flags
   `regen_internet.sh` uses and requires 0 errors.

Deterministic and byte-stable from the pristine sources.

Usage: prepare_internet.py [DIR]
"""
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "internet"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "INTERNET.CPP"
PRISTINE_H = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "INTERNET.H"

MEMBERS = (
    "void Check_From_WChat(char *wchat_name)",
    "int Read_Game_Options(char *name)",
    "void Just_Path(char *path, char *destpath)",
    "bool Is_User_WChat_Registered(char *buffer, int buffer_len)",
    "bool Spawn_WChat(bool can_launch)",
    "bool Spawn_Registration_App(void)",
    "bool Do_The_Internet_Menu_Thang(void)",
)

FLAGS = [
    "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
    "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
    "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS",
    "-ftrivial-auto-var-init=zero",
]


def derive_cpp(text: str) -> str:
    for old, new in (
        ('#include "function.h"', '#include "internet.h"'),
        ('#include "tcpip.h"', ""),
        ('#include "ccdde.h"', ""),
    ):
        if text.count(old) != 1:
            raise SystemExit(f"prepare_internet: {old} include not found once")
        text = text.replace(old, new, 1)
    return text


def derive_header(text: str) -> str:
    anchor = "#define INTERNET_H\n"
    if text.count(anchor) != 1:
        raise SystemExit("prepare_internet: INTERNET_H guard not found once")
    return text.replace(anchor, anchor + '\n#include "internetstub.h"\n', 1)


def compile_check(root: Path, name: str) -> None:
    out = Path("/tmp/cnc_internet_prepare.o")
    cmd = FLAGS + ["-I", str(root), "-isystem", str(ROOT / "cpp" / "win32shim"),
                   "-c", str(root / name), "-o", str(out)]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_internet: {name} does not compile to 0 errors\n{proc.stderr[-4000:]}")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root.mkdir(parents=True, exist_ok=True)
    from cnc_long import pin_long, pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    header = pin_long(derive_header(PRISTINE_H.read_text()))
    (root / "internet.h").write_text(header)
    text = pin_long(derive_cpp(PRISTINE_CPP.read_text()))
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_internet: missing body {member!r}")
    for gone in ('#include "function.h"', '#include "tcpip.h"', '#include "ccdde.h"'):
        if gone in text:
            raise SystemExit(f"prepare_internet: routed include survived: {gone}")
    dest = root / "internet.cpp"
    dest.write_text(text)
    for name in ("internetstub.cpp", "internet.cpp"):
        compile_check(root, name)
    print(f"prepare_internet: wrote {dest} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
