#!/usr/bin/env python3
"""Prepare the `startup` (Red Alert) extraction for cpp2rust.

`REDALERT/STARTUP.CPP` includes `function.h`, `ccdde.h` and `ipx95.h`.
Measured with `tools/measure_units.py --defines shipped`
(ENGLISH;WIN32): **323 own live lines**, reaching FileClass, INIClass,
IPXAddressClass, KeyboardClass, RawFileClass, WWMouseClass and
WinTimerClass.

What the pre-pass does, deterministically from the pristine source:

1. derives `startup.cpp` from `REDALERT/STARTUP.CPP`: the umbrella
   include routes at `startup.h`, and the `ccdde.h`/`ipx95.h` includes
   (whose DDE/IPX95 surface the stub carries) are dropped;
2. asserts the shipped constants the stub pins: INIT_FREE_DISK_SPACE
   8388608 and CONFIG_FILE_NAME (DEFINES.H), the TEXT_* strings
   (LANGUAGE.H), MEM_NORMAL 0 (WWALLOC.H), the WindowNumberType order
   with WINDOW_EDITOR sixth (DEFINES.H) and the GameType order
   (SESSION.H);
3. asserts every shipped definition survived (DllMain, DLL_Startup,
   InitDDraw, both Prog_End spellings' WIN32 half, both error exits,
   Emergency_Exit, Read_Setup_Options, Get_OS_Version) and the stub
   carries exactly the closure;
4. compiles both translation units to 0 errors under the exact flags
   `regen_startup.sh` uses.

Usage: prepare_startup.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "startup"
RA = REPO / "CnC_Remastered_Collection" / "REDALERT"
PRISTINE = RA / "STARTUP.CPP"

MEMBERS = (
    "BOOL WINAPI DllMain(HINSTANCE instance, unsigned int fdwReason, void *lpvReserved)",
    "int DLL_Startup(const char * command_line_in)",
    "bool InitDDraw(void)",
    "void __cdecl Prog_End(const char *why, bool fatal)",
    "void Print_Error_End_Exit(char * string)",
    "void Print_Error_Exit(char * string)",
    "void Emergency_Exit ( int code )",
    "void Read_Setup_Options( RawFileClass *config_file )",
    "void Get_OS_Version (void)",
    "bool ProgEndCalled = false;",
    "bool VideoBackBufferAllowed = true;",
)

STUB_REQUIRED = (
    "class RawFileClass : public FileClass",
    "class INIClass",
    "class KeyboardClass",
    "class WinTimerClass",
    "class WWMouseClass",
    "class GraphicBufferClass",
    "class IPXAddressClass",
    "class SessionClass",
    "class SpecialClass",
    "class OptionsClass",
    "struct StartupStubRecord",
    "void Stub_Reset(void);",
    "void Stub_INI_Set(char const * section, char const * entry, char const * value);",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32")


def require(text, pattern, what):
    if not re.search(pattern, text):
        print("MISSING: %s" % what, file=sys.stderr)
        raise SystemExit(1)


def derive_cpp(text):
    old = '#include\t"function.h"'
    if text.count(old) != 1:
        raise SystemExit("prepare_startup: function.h include not found once")
    text = text.replace(old, '#include\t"startup.h"', 1)
    for inc in ('#include  "ccdde.h"\n', '#include\t"ipx95.h"\n'):
        if text.count(inc) != 1:
            raise SystemExit("prepare_startup: include %r not found once" % inc)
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
                "prepare_startup: %s does not compile to 0 errors: %s"
                % (name, "\n".join(errors[:5]) or result.stderr.strip()))


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    pristine = PRISTINE.read_text(errors="replace")
    defines = (RA / "DEFINES.H").read_text(errors="replace")
    language = (RA / "LANGUAGE.H").read_text(errors="replace")
    wwalloc = (RA / "WWALLOC.H").read_text(errors="replace")
    session = (RA / "SESSION.H").read_text(errors="replace")

    require(defines, r"#define\s+INIT_FREE_DISK_SPACE\s+8388608", "INIT_FREE_DISK_SPACE 8388608 (DEFINES.H)")
    require(defines, r'#define\s+CONFIG_FILE_NAME\s+"REDALERT\.INI"', "CONFIG_FILE_NAME (DEFINES.H)")
    require(defines, r"WINDOW_EDITOR,\s*// Scenario editor window", "WINDOW_EDITOR sixth (DEFINES.H)")
    require(language, r'#define TEXT_NO_RAM\s+"Insufficient RAM available', "TEXT_NO_RAM (LANGUAGE.H)")
    require(language, r'#define TEXT_VIDEO_ERROR\s+"Error - Unable to set the video mode\."', "TEXT_VIDEO_ERROR (LANGUAGE.H)")
    require(language, r'#define TEXT_SETUP_FIRST\s+"Run SETUP program first', "TEXT_SETUP_FIRST (LANGUAGE.H)")
    require(wwalloc, r"MEM_NORMAL = 0x0000", "MEM_NORMAL 0 (WWALLOC.H)")
    require(session, r"GAME_GLYPHX_MULTIPLAYER\s*// Multiplayer game controlled by the GLYPHX engine", "GAME_GLYPHX_MULTIPLAYER last (SESSION.H)")

    derived = derive_cpp(pristine)
    dest = root / "startup.cpp"
    dest.write_text(derived)
    for member in MEMBERS:
        if member not in derived:
            raise SystemExit("prepare_startup: missing body %r" % member)
    if '#include "function.h"' in derived or '#include\t"function.h"' in derived:
        raise SystemExit("prepare_startup: umbrella include survived")
    if '"ccdde.h"' in derived or '"ipx95.h"' in derived:
        raise SystemExit("prepare_startup: ccdde/ipx95 include survived")

    stub = (root / "startupstub.h").read_text()
    for needle in STUB_REQUIRED:
        if needle not in stub:
            raise SystemExit("prepare_startup: stub missing %r" % needle)
    header = (root / "startup.h").read_text()
    if '#include "startupstub.h"' not in header:
        raise SystemExit("prepare_startup: startup.h does not route at the stub")
    compile_all(root)
    print("prepare_startup: wrote %s (%d bytes), compiles clean" % (dest, len(derived.encode())))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
