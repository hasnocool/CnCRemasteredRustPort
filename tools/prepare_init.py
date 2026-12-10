#!/usr/bin/env python3
"""Validate the ``init`` extraction (REDALERT/INIT.CPP) before translation.

The extraction is the shipped unit verbatim apart from routing:
``init.cpp`` includes ``initstub.h`` instead of the ``function.h`` umbrella,
``loaddlg.h``, ``tcpip.h``, `<conio.h>`, `<dos.h>`, `ccdde.h` and `sha.h`,
and its ``long`` tokens are pinned to the shipped 32-bit `cnc_long``
(the ``cpp/extracted/crc`` precedent; `unsigned long` becomes
`unsigned int`), so `Obfuscate`/`Calculate_CRC` keep their shipped
values (`Obfuscate("FROMINSTALL") == PARM_INSTALL`).
Measured with ``tools/measure_units.py --defines shipped``: 1263 own live
lines. The stub carries the reached closure with shipped widths/values
(HOUSE_COUNT 20, STRUCT_COUNT 87, ANIM_COUNT 89, TEMPLATE_COUNT 401,
VQ_COUNT 124, THEME_COUNT 39 under FIXIT_CSII, PCOLOR_COUNT 11,
PARM_INSTALL 0xD95C68A2, the CONST.CPP code tables and Keys).

This pre-pass asserts:
1. the routing above, and no live umbrella survives;
2. every shipped function survives (Init_Game, Select_Game, Play_Intro,
   Anim_Init, Parse_Command_Line, Obfuscate, Calculate_CRC, Init_Random,
   Load_Title_Page, the Init_* helpers, Bootstrap, Save/Load_Recording_Values,
   __PRO, Is_DVD_Installed, Determine_If_Using_DVD, Using_DVD, Free_Heaps);
3. the stub carries the pinned constants and closure names;
4. both extraction translation units compile to 0 errors under the regen
   script's flags.

Idempotent: it rewrites nothing and writes nothing.
Usage: prepare_init.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "init"

MEMBERS = (
    "bool Init_Game(int , char * [])",
    "bool Select_Game(bool fade)",
    "static void Play_Intro(bool sequenced)",
    "void Anim_Init(void)",
    "bool Parse_Command_Line(int argc, char * argv[])",
    "cnc_long Obfuscate(char const * string)",
    "cnc_long Calculate_CRC(void * buffer, cnc_long len)",
    "void Init_Random(void)",
    "void Load_Title_Page(bool visible)",
    "static void Init_Color_Remaps(void)",
    "static void Init_Heaps(void)",
    "static void Init_Expansion_Files(void)",
    "static void Init_One_Time_Systems(void)",
    "static void Init_Fonts(void)",
    "static void Init_CDROM_Access(void)",
    "static void Init_Bootstrap_Mixfiles(void)",
    "static void Init_Secondary_Mixfiles(void)",
    "static void Bootstrap(void)",
    "static void Init_Mouse(void)",
    "static void Init_Bulk_Data(void)",
    "static void Init_Keys(void)",
    "bool Save_Recording_Values(CCFileClass & file)",
    "bool Load_Recording_Values(CCFileClass & file)",
    "void __PRO(void)",
    "bool Is_DVD_Installed()",
    "bool Determine_If_Using_DVD()",
    "bool Using_DVD()",
    "void Free_Heaps(void)",
    "RemapControlType SidebarScheme;",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    files = sorted(p.name for p in root.iterdir()
                   if p.suffix in (".cpp", ".h") and not p.name.endswith(".raw.rs"))
    expected = ["init.cpp", "initstub.cpp", "initstub.h"]
    if files != expected:
        raise SystemExit(
            "prepare_init: the extraction is %r, expected %r" % (files, expected))

    source = (root / "init.cpp").read_text()
    stub = (root / "initstub.h").read_text()
    stub_cpp = (root / "initstub.cpp").read_text()

    included = strip_comments(source)
    if not re.search(r'#include\s+"initstub\.h"', included):
        raise SystemExit("prepare_init: init.cpp is not routed at initstub.h")
    for umbrella in ("function.h", "loaddlg.h", "tcpip.h", "ccdde.h", "sha.h",
                     "conio.h", "dos.h"):
        if umbrella in included:
            raise SystemExit("prepare_init: the umbrella survived: %s" % umbrella)

    if re.search(r"\blong\b", strip_comments(source)):
        raise SystemExit("prepare_init: a bare long survived the 32-bit pin")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_init: %s did not survive" % member)

    stub_text = strip_comments(stub)
    for wanted in (
        "#define WIN32 1",
        "#define FIXIT_VERSION_3 1",
        "#define FIXIT_CSII 1",
        "#define TIMING_FIX 1",
        "#define MPATH 0",
        "#define TEN 0",
        "#define RESFACTOR 2",
        "#define PARM_INSTALL ((cnc_long)0xD95C68A2)",
        "const int STRUCT_COUNT = 87;",
        "const int ANIM_COUNT = 89;",
        "const int TEMPLATE_COUNT = 401;",
        "HOUSE_COUNT, HOUSE_FIRST = 0",
        "PCOLOR_COUNT, PCOLOR_FIRST = 0",
        "VQ_COUNT, VQ_FIRST = 0",
        "THEME_COUNT, THEME_FIRST = 0",
        "class CRCEngine",
        "class CCFileClass",
        "class RAMFileClass",
        "class INIClass",
        "class MFCD",
        "class ThemeClass",
        "class SpecialClass",
        "class RulesClass",
        "class GameOptionsClass",
        "class SessionClass",
        "class ScenarioClass",
        "class DisplayClass : public SidebarClass",
        "extern InitStubRecord StubRecord;",
    ):
        if wanted not in stub_text:
            raise SystemExit("prepare_init: the stub is missing %r" % wanted)

    for needle in (
        "0xE0792D6D",
        "0xA0E2AB53",
        "0xA2C09326",
        "AihRvNoIbTn85FZRYNZRcT",
        "SOFTWARE\\\\Westwood\\\\Red Alert Windows 95 Edition",
        "void CRCEngine::operator() (char datum)",
        "int NewMaxAheadFrame1 = 0;",
        "bool Server = false;",
        "char const * Game_Registry_Key(void)",
    ):
        if needle not in stub_cpp:
            raise SystemExit("prepare_init: initstub.cpp lost %r" % needle)

    for unit in ("init.cpp", "initstub.cpp"):
        out = subprocess.run(
            list(CLANG) + ["-I", str(root), "-isystem",
                           str(REPO / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / unit)],
            capture_output=True, text=True, errors="replace")
        errors = out.stderr.count("error:")
        if errors:
            print(out.stderr, file=sys.stderr)
            raise SystemExit(
                "prepare_init: %s has %d errors" % (unit, errors))

    print("prepare_init: Init_Game/Select_Game/Parse_Command_Line/Obfuscate/"
          "Init_Random/recording/DVD bodies; stub closure present; 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
