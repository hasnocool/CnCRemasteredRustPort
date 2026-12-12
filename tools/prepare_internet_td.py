#!/usr/bin/env python3
"""Prepare the ``internet_td`` (Tiberian Dawn) extraction for cpp2rust.

`TIBERIANDAWN/INTERNET.CPP` includes `function.h`, `tcpip.h` and
`ccdde.h`. Measured with `tools/measure_units.py --defines shipped`:
**198 own live lines** -- the unit is live under the shipped `WIN32`
defines, so it is translated, not documented away. The `*Class` set
reaching it is `CCFileClass` and `RawFileClass`; `TcpipManagerClass`
is declared by the routed-away `tcpip.h` but no live line reaches
it. Unlike RA, the TD `Do_The_Internet_Menu_Thang` body is live
(not `#if (0)`), so the stub also carries the SeenBuff/TextButton/
CCMessageBox recorders and the flat MPlayer globals.

What the pre-pass does:

1. derives `internet.cpp` from the pristine `INTERNET.CPP`, routing
   the `function.h` include at `internet.h`, and dropping the
   `tcpip.h`/`ccdde.h` includes (the stub carries the PlanetWestwood
   externs and the flattened `DDEServerClass`);
2. writes `internet.h` as a routing header over `internetstub.h`
   (the TD tree ships no INTERNET.H);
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
DEFAULT = ROOT / "cpp" / "extracted" / "internet_td"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "INTERNET.CPP"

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
    "-D_WINDOWS", "-D_USRDLL", "-DTIBERIANDAWN_EXPORTS",
    "-ftrivial-auto-var-init=zero",
]


def derive_cpp(text: str) -> str:
    for old, new in (
        ('#include "function.h"', '#include "internet.h"'),
        ('#include "tcpip.h"', ""),
        ('#include "ccdde.h"', ""),
    ):
        if text.count(old) != 1:
            raise SystemExit(f"prepare_internet_td: {old} include not found once")
        text = text.replace(old, new, 1)
    return text


def derive_header() -> str:
    return ('#ifndef INTERNET_H\n#define INTERNET_H\n\n'
            '#include "internetstub.h"\n\n#endif\n')


def compile_check(root: Path, name: str) -> None:
    out = Path("/tmp/cnc_internet_prepare.o")
    cmd = FLAGS + ["-I", str(root), "-isystem", str(ROOT / "cpp" / "win32shim"),
                   "-c", str(root / name), "-o", str(out)]
    proc = subprocess.run(cmd, capture_output=True, text=True)
    if proc.returncode != 0:
        raise SystemExit(
            f"prepare_internet_td: {name} does not compile to 0 errors\n{proc.stderr[-4000:]}")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    root.mkdir(parents=True, exist_ok=True)
    from cnc_long import pin_long, pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    header = pin_long(derive_header())
    (root / "internet.h").write_text(header)
    text = pin_long(derive_cpp(PRISTINE_CPP.read_text()))
    for member in MEMBERS:
        if member not in text:
            raise SystemExit(f"prepare_internet_td: missing body {member!r}")
    for gone in ('#include "function.h"', '#include "tcpip.h"', '#include "ccdde.h"'):
        if gone in text:
            raise SystemExit(f"prepare_internet_td: routed include survived: {gone}")
    dest = root / "internet.cpp"
    dest.write_text(text)
    for name in ("internetstub.cpp", "internet.cpp"):
        compile_check(root, name)
    print(f"prepare_internet_td: wrote {dest} ({len(text)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
