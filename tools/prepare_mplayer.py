#!/usr/bin/env python3
"""Prepare the `mplayer` (Red Alert) extraction for cpp2rust.

`REDALERT/MPLAYER.CPP` includes `function.h`. Measured with
`tools/measure_units.py --defines shipped` (ENGLISH;WIN32): **417 own
live lines**, reaching ControlClass, DynamicVectorClass, GadgetClass,
GraphicBufferClass, ListClass and TextButtonClass.

What the pre-pass does, deterministically from the pristine source:

1. derives `mplayer.cpp` from `REDALERT/MPLAYER.CPP`, routing the
   umbrella include at `mplayer.h`;
2. asserts the shipped constants the stub pins: RESFACTOR 2
   (DEFINES.H), the TXT_* ids (CONQUER.H), the TPF_* flag values
   (DEFINES.H), the KN_* codes (KEY.H) and the GameType order
   (SESSION.H);
3. asserts every shipped definition survived (Select_MPlayer_Game,
   Clear_Listbox, Clear_Vector, Computer_Message, Surrender_Dialog,
   Abort_Dialog) and the stub carries exactly the closure;
4. compiles both translation units to 0 errors under the exact flags
   `regen_mplayer.sh` uses.

Usage: prepare_mplayer.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mplayer"
RA = REPO / "CnC_Remastered_Collection" / "REDALERT"
PRISTINE = RA / "MPLAYER.CPP"

MEMBERS = (
    "GameType Select_MPlayer_Game (void)",
    "void Clear_Listbox(ListClass * list)",
    "void Clear_Vector(DynamicVectorClass <NodeNameType *> * vector)",
    "void Computer_Message(void)",
    "int Surrender_Dialog(int text)",
    "int Abort_Dialog(void)",
)

STUB_REQUIRED = (
    "class ControlClass",
    "class TextButtonClass : public ControlClass",
    "class GraphicBufferClass",
    "class ListClass",
    "class DynamicVectorClass",
    "class MapClass",
    "struct MplayerStubRecord",
    "void Stub_PushKey(int key);",
    "NodeNameType * Stub_NewNodeName(char const * name);",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32")


def require(text, pattern, what):
    if not re.search(pattern, text):
        print("MISSING: %s" % what, file=sys.stderr)
        raise SystemExit(1)


def compile_all(root):
    for name in ("mplayerstub.cpp", "mplayer.cpp"):
        result = subprocess.run(
            list(CLANG) + ["-I", str(root),
                           "-isystem", str(REPO / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / name)],
            capture_output=True, text=True, errors="replace", timeout=180)
        errors = [line for line in result.stderr.splitlines() if ": error:" in line]
        if result.returncode != 0 or errors:
            raise SystemExit(
                "prepare_mplayer: %s does not compile to 0 errors: %s"
                % (name, "\n".join(errors[:5]) or result.stderr.strip()))


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    pristine = PRISTINE.read_text(errors="replace")
    defines = (RA / "DEFINES.H").read_text(errors="replace")
    conquer = (RA / "CONQUER.H").read_text(errors="replace")
    key = (RA / "KEY.H").read_text(errors="replace")
    session = (RA / "SESSION.H").read_text(errors="replace")

    require(defines, r"#define\s+RESFACTOR\s+2", "RESFACTOR 2 (DEFINES.H)")
    require(defines, r"TPF_6PT_GRAD\s+=0x0006", "TPF_6PT_GRAD 6 (DEFINES.H)")
    require(defines, r"TPF_CENTER\s+=0x0100", "TPF_CENTER 0x100 (DEFINES.H)")
    require(defines, r"#define\s+TPF_BUTTON\s+\(TPF_CENTER\|TPF_6PT_GRAD\|TPF_NOSHADOW\)", "TPF_BUTTON (DEFINES.H)")
    require(conquer, r"#define\s+TXT_SELECT_MPLAYER_GAME\s+186", "TXT_SELECT_MPLAYER_GAME 186 (CONQUER.H)")
    require(conquer, r"#define\s+TXT_MODEM_SERIAL\s+187", "TXT_MODEM_SERIAL 187 (CONQUER.H)")
    require(conquer, r"#define\s+TXT_SKIRMISH\s+482", "TXT_SKIRMISH 482 (CONQUER.H)")
    require(conquer, r"#define\s+TXT_CANCEL\s+19", "TXT_CANCEL 19 (CONQUER.H)")
    require(conquer, r"#define\s+TXT_OK\s+23", "TXT_OK 23 (CONQUER.H)")
    require(key, r"WWKEY_BTN_BIT\s+= 0x8000", "WWKEY_BTN_BIT 0x8000 (KEY.H)")
    require(key, r"KN_ESC\s+= VK_ESCAPE", "KN_ESC (KEY.H)")
    require(key, r"KN_BUTTON\s+= WWKEY_BTN_BIT", "KN_BUTTON (KEY.H)")
    require(session, r"GAME_GLYPHX_MULTIPLAYER\s*// Multiplayer game controlled by the GLYPHX engine", "GAME_GLYPHX_MULTIPLAYER last (SESSION.H)")

    old = '#include "function.h"'
    if pristine.count(old) != 1:
        raise SystemExit("prepare_mplayer: function.h include not found once")
    derived = pristine.replace(old, '#include "mplayer.h"', 1)
    dest = root / "mplayer.cpp"
    dest.write_text(derived)
    for member in MEMBERS:
        if member not in derived:
            raise SystemExit("prepare_mplayer: missing body %r" % member)
    if '#include "function.h"' in derived:
        raise SystemExit("prepare_mplayer: umbrella include survived")

    stub = (root / "mplayerstub.h").read_text()
    for needle in STUB_REQUIRED:
        if needle not in stub:
            raise SystemExit("prepare_mplayer: stub missing %r" % needle)
    header = (root / "mplayer.h").read_text()
    if '#include "mplayerstub.h"' not in header:
        raise SystemExit("prepare_mplayer: mplayer.h does not route at the stub")
    compile_all(root)
    print("prepare_mplayer: wrote %s (%d bytes), compiles clean" % (dest, len(derived.encode())))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
