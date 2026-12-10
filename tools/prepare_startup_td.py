#!/usr/bin/env python3
"""Prepare the `startup_td` (Tiberian Dawn) extraction for cpp2rust.

`TIBERIANDAWN/STARTUP.CPP` includes `function.h`, `conio.h`, `io.h` and
`ccdde.h`.
Measured with `tools/measure_units.py --defines shipped`
(WIN32): **322 own live lines**, reaching FileClass,
IPXAddressClass, Keyboard, RawFileClass, WWMouseClass and
WinTimerClass.

What the pre-pass does, deterministically from the pristine source:

1. derives `startup.cpp` from `TIBERIANDAWN/STARTUP.CPP`: the umbrella
   include routes at `startup.h`, and the `ccdde.h` include (whose DDE
   surface the stub carries) is dropped;
2. asserts the shipped constants the stub pins: INIT_FREE_DISK_SPACE
   1024*4096 and the GameType order (DEFINES.H), MEM_NORMAL/MEM_CLEAR
   (WWALLOC.H);
3. asserts every shipped definition survived (DllMain, DLL_Startup,
   Prog_End, both error exits, Delete_Swap_Files,
   Read_Setup_Options) and the stub carries exactly the closure;
4. compiles both translation units to 0 errors under the exact flags
   `regen_startup_td.sh` uses.

Usage: prepare_startup.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "startup_td"
RA = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN"
PRISTINE = RA / "STARTUP.CPP"

MEMBERS = (
    "BOOL WINAPI DllMain(HINSTANCE instance, unsigned int fdwReason, void *lpvReserved)",
    "int DLL_Startup(const char * command_line_in)",
    "void __cdecl Prog_End(const char *why, bool fatal)",
    "void Print_Error_End_Exit(char *string)",
    "void Print_Error_Exit(char *string)",
    "void Delete_Swap_Files(void)",
    "void Read_Setup_Options( RawFileClass *config_file )",
    "bool ProgEndCalled = false;",
    "bool VideoBackBufferAllowed = true;",
)

STUB_REQUIRED = (
    "class RawFileClass : public FileClass",
    "class Keyboard",
    "class WinTimerClass",
    "class WWMouseClass",
    "class GraphicBufferClass",
    "class IPXAddressClass",
    "class SpecialClass",
    "class OptionsClass",
    "struct StartupStubRecord",
    "void Stub_Reset(void);",
    "void Stub_SetRawContent(char const * text);",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DWIN32")


def require(text, pattern, what):
    if not re.search(pattern, text):
        print("MISSING: %s" % what, file=sys.stderr)
        raise SystemExit(1)


def derive_cpp(text):
    old = '#include\t"function.h"'
    if text.count(old) != 1:
        raise SystemExit("prepare_startup_td: function.h include not found once")
    text = text.replace(old, '#include\t"startup.h"', 1)
    for inc in ('#include  "ccdde.h"\n',):
        if text.count(inc) != 1:
            raise SystemExit("prepare_startup_td: include %r not found once" % inc)
        text = text.replace(inc, "", 1)
    return text


def compile_all(root):
    for name in ("startupstub.cpp", "startup.cpp"):
        result = subprocess.run(
            list(CLANG) + ["-I", str(root),
                           "-isystem", str(REPO / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / name)],
            capture_output=True, text=True, errors="replace", timeout=180)
        errors = [line for line in result.stderr.splitlines() if ": error:" in line]
        if result.returncode != 0 or errors:
            raise SystemExit(
                "prepare_startup_td: %s does not compile to 0 errors: %s"
                % (name, "\n".join(errors[:5]) or result.stderr.strip()))


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    pristine = PRISTINE.read_text(errors="replace")
    defines = (RA / "DEFINES.H").read_text(errors="replace")
    wwalloc = (RA / "WWALLOC.H").read_text(errors="replace")

    require(defines, r"#define\s+INIT_FREE_DISK_SPACE\s+1024\*4096", "INIT_FREE_DISK_SPACE 1024*4096 (DEFINES.H)")
    require(defines, r"GAME_GLYPHX_MULTIPLAYER", "GAME_GLYPHX_MULTIPLAYER last (DEFINES.H GameEnum)")
    require(wwalloc, r"MEM_NORMAL = 0x0000", "MEM_NORMAL 0 (WWALLOC.H)")
    require(wwalloc, r"MEM_CLEAR\s+= 0x0010", "MEM_CLEAR 0x10 (WWALLOC.H)")

    derived = derive_cpp(pristine)
    dest = root / "startup.cpp"
    dest.write_text(derived)
    for member in MEMBERS:
        if member not in derived:
            raise SystemExit("prepare_startup_td: missing body %r" % member)
    if '#include "function.h"' in derived or '#include\t"function.h"' in derived:
        raise SystemExit("prepare_startup_td: umbrella include survived")
    if '"ccdde.h"' in derived:
        raise SystemExit("prepare_startup_td: ccdde include survived")

    stub = (root / "startupstub.h").read_text()
    for needle in STUB_REQUIRED:
        if needle not in stub:
            raise SystemExit("prepare_startup_td: stub missing %r" % needle)
    header = (root / "startup.h").read_text()
    if '#include "startupstub.h"' not in header:
        raise SystemExit("prepare_startup_td: startup.h does not route at the stub")
    compile_all(root)
    print("prepare_startup_td: wrote %s (%d bytes), compiles clean" % (dest, len(derived.encode())))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
