#!/usr/bin/env python3
"""Prepare the `mplayer_td` (Tiberian Dawn) extraction for cpp2rust.

`TIBERIANDAWN/MPLAYER.CPP` includes `function.h`. Measured with
`tools/measure_units.py --defines shipped` (ENGLISH;WIN32): **221 own
live lines**, reaching CCFileClass, ControlClass, HouseClass and
TextButtonClass.

What the pre-pass does, deterministically from the pristine source:

1. derives `mplayer.cpp` from `TIBERIANDAWN/MPLAYER.CPP`, routing the
   umbrella include at `mplayer_td.h`;
2. asserts the shipped constants the stub pins: the TXT_* ids (CONQUER.H), the TPF_* flag values
   (DEFINES.H), the KN_* codes (WIN32LIB/KEYBOARD.H) and the GameType
   order (SESSION.H);
3. asserts every shipped definition survived (Select_MPlayer_Game,
   Read/Write_MultiPlayer_Settings, Read/Free_Scenario_Descriptions,
   Computer_Message, Garble_Message, Surrender_Dialog) and the stub
   carries exactly the closure;
4. compiles both translation units to 0 errors under the exact flags
   `regen_mplayer_td.sh` uses.

Usage: prepare_mplayer.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mplayer_td"
RA = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN"
PRISTINE = RA / "MPLAYER.CPP"

MEMBERS = (
    "GameType Select_MPlayer_Game (void)",
    "void Read_MultiPlayer_Settings (void)",
    "void Write_MultiPlayer_Settings (void)",
    "void Read_Scenario_Descriptions (void)",
    "void Free_Scenario_Descriptions(void)",
    "void Computer_Message(void)",
    "static void Garble_Message(char *buf)",
    "int Surrender_Dialog(void)",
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
    "class CCFileClass",
    "class HouseClass",
    "class MessagesClass",
    "HiddenPage",
    "MPlayerScenarios",
    "void Set_Scenario_Name(char * name, int scenario, ScenarioPlayerType player, ScenarioDirType dir, ScenarioVarType var);",
    "int IRandom(int low, int high);",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32")


def require(text, pattern, what):
    if not re.search(pattern, text):
        print("MISSING: %s" % what, file=sys.stderr)
        raise SystemExit(1)


def compile_all(root):
    for name in ("mplayerstub.cpp", "mplayer_td.cpp"):
        result = subprocess.run(
            list(CLANG) + ["-I", str(root),
                           "-isystem", str(REPO / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / name)],
            capture_output=True, text=True, errors="replace", timeout=180)
        errors = [line for line in result.stderr.splitlines() if ": error:" in line]
        if result.returncode != 0 or errors:
            raise SystemExit(
                "prepare_mplayer_td: %s does not compile to 0 errors: %s"
                % (name, "\n".join(errors[:5]) or result.stderr.strip()))


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    pristine = PRISTINE.read_text(errors="replace")
    defines = (RA / "DEFINES.H").read_text(errors="replace")
    conquer = (RA / "CONQUER.H").read_text(errors="replace")
    key = (RA / "WIN32LIB" / "KEYBOARD.H").read_text(errors="replace")
    session = (RA / "SESSION.H").read_text(errors="replace")

    require(defines, r"TPF_6PT_GRAD\s+=0x0006", "TPF_6PT_GRAD 6 (DEFINES.H)")
    require(defines, r"TPF_CENTER\s+=0x0100", "TPF_CENTER 0x100 (DEFINES.H)")
    require(conquer, r"#define\s+TXT_SELECT_MPLAYER_GAME\s+250", "TXT_SELECT_MPLAYER_GAME 250 (CONQUER.H)")
    require(conquer, r"#define\s+TXT_MODEM_SERIAL\s+251", "TXT_MODEM_SERIAL 251 (CONQUER.H)")
    require(conquer, r"#define\s+TXT_CANCEL\s+27", "TXT_CANCEL 27 (CONQUER.H)")
    require(conquer, r"#define\s+TXT_OK\s+37", "TXT_OK 37 (CONQUER.H)")
    require(conquer, r"#define\s+TXT_SURRENDER\s+659", "TXT_SURRENDER 659 (CONQUER.H)")
    require(conquer, r"#define\s+TXT_FROM_COMPUTER\s+613", "TXT_FROM_COMPUTER 613 (CONQUER.H)")
    require(key, r"WWKEY_BTN_BIT\s+= 0x8000", "WWKEY_BTN_BIT 0x8000 (KEYBOARD.H)")
    require(key, r"KN_ESC\s+= KA_ESC", "KN_ESC (KEYBOARD.H)")
    require(key, r"KN_BUTTON\s+= WWKEY_BTN_BIT", "KN_BUTTON (KEYBOARD.H)")
    require(session, r"GAME_GLYPHX_MULTIPLAYER\s*// Multiplayer game controlled by the GLYPHX engine", "GAME_GLYPHX_MULTIPLAYER last (SESSION.H)")

    old = '#include "function.h"'
    if pristine.count(old) != 1:
        raise SystemExit("prepare_mplayer_td: function.h include not found once")
    derived = pristine.replace(old, '#include "mplayer_td.h"', 1)
    derived = derived.replace('#include "tcpip.h"\n', "", 1)
    dest = root / "mplayer_td.cpp"
    dest.write_text(derived)
    for member in MEMBERS:
        if member not in derived:
            raise SystemExit("prepare_mplayer_td: missing body %r" % member)
    if '#include "function.h"' in derived:
        raise SystemExit("prepare_mplayer_td: umbrella include survived")

    stub = (root / "mplayerstub.h").read_text()
    for needle in STUB_REQUIRED:
        if needle not in stub:
            raise SystemExit("prepare_mplayer_td: stub missing %r" % needle)
    header = (root / "mplayer_td.h").read_text()
    if '#include "mplayerstub.h"' not in header:
        raise SystemExit("prepare_mplayer_td: mplayer_td.h does not route at the stub")
    compile_all(root)
    print("prepare_mplayer_td: wrote %s (%d bytes), compiles clean" % (dest, len(derived.encode())))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
