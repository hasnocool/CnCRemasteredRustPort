#!/usr/bin/env python3
"""Validate init_td extraction (TIBERIANDAWN/INIT.CPP, 1192 own live
lines under shipped defines). Verbatim apart from routing:
init_td.cpp includes initstub.h instead of function.h/loaddlg.h,
drops tcpip/conio/dos/ccdde includes, and pins `long` to the
shipped 32-bit `cnc_long` (`unsigned long` -> `unsigned int`).
Asserts routing, verbatim-except-routing, shipped members, stub
closure names, 0-error compiles of both TUs. Idempotent.
Usage: prepare_init_td.py [DIR]
"""
import subprocess, sys
from pathlib import Path
from cnc_long import pin_long, ws_eq, without_preamble, clean_text
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "init_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = [
 "bool Init_Game(int , char *[])",
 "bool Select_Game(bool fade)",
 "static void Play_Intro(bool for_real)",
 "void Anim_Init(void)",
 "bool Parse_Command_Line(int argc, char *argv[])",
 "cnc_long Obfuscate(char const * string)",
 "void Parse_INI_File(void)",
 "int Version_Number(void)",
 "void Save_Recording_Values(void)",
 "void Load_Recording_Values(void)",
 "void Uninit_Game(void)",
]
def derive(text):
    text = text.replace('#include\t"function.h"\n#include\t"loaddlg.h"', '#include "initstub.h"')
    for inc in ('#include\t"tcpip.h"\n', '#include\t<conio.h>\n', '#include\t<dos.h>\n', '#include  "ccdde.h"\n'):
        text = text.replace(inc, '')
    import re as _re
    text = _re.sub(r'\bunsigned\s+long\b', 'unsigned int', text)
    text = _re.sub(r'\blong\b', 'cnc_long', text)
    return text
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp_bytes = (root / "init_td.cpp").read_bytes()
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/INIT.CPP").read_bytes().decode('latin-1')
    expect = derive(orig).encode('latin-1')
    # Pin-aware: accept the derived form or its re-pinned form, ignoring the
    # prepended typedef preamble.
    pinned = pin_long(expect.decode('latin-1')).encode('latin-1')
    actual = clean_text(without_preamble(cpp_bytes))
    assert any(ws_eq(actual, without_preamble(e)) for e in (expect, pinned)), "init_td.cpp not verbatim apart from routing+long pinning"
    cpp = cpp_bytes.decode('latin-1')
    stub_h = (root / "initstub.h").read_text()
    stub_cpp = (root / "initstub.cpp").read_text()
    for m in MEMBERS:
        assert m in cpp, f"member missing: {m}"
    for n in ("class CRCEngine", "class CCFileClass", "class INIClass", "class MFCD",
              "class ThemeClass", "class SpecialClass", "class RulesClass",
              "class GameOptionsClass", "class SessionClass", "class ScenarioClass",
              "extern InitStubRecord StubRecord;", "class MixFileClass",
              "extern CCFileClass RecordFile;", "void CCDebugString(char const * text);",
              "SCEN_PLAYER_GDI", "THEME_MAP1"):
        assert n in stub_h, f"stub missing: {n}"
    for tu in ("init_td.cpp", "initstub.cpp"):
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_init_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:3000]}"
    print("prepare_init_td: ok (verbatim-except-routing, %d members, 0 errors)" % len(MEMBERS))
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
