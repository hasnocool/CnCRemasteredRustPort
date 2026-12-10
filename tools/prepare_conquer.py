#!/usr/bin/env python3
"""Validate conquer extraction (REDALERT/CONQUER.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "conquer"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["void Main_Game(int argc, char * argv[])", "void Keyboard_Process(KeyNumType & input)",
           "void Toggle_Formation(void)", "void Color_Cycle(void)", "void Call_Back(void)",
           "char const * Language_Name(char const * basename)", "SourceType Source_From_Name(char const * name)",
           "char const * Name_From_Source(SourceType source)", "TheaterType Theater_From_Name(char const * name)",
           "FacingType KN_To_Facing(int input)", "bool Main_Loop()", "void Play_Movie(char const * name",
           "void Unselect_All(void)", "char const * Fading_Table_Name(char const * base, TheaterType theater)",
           "TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id)", "void Handle_Team(int team, int action)",
           "void Handle_View(int view, int action)", "int Get_CD_Index (int cd_drive, int timeout)",
           "bool Force_CD_Available(int cd)", "unsigned long Disk_Space_Available(void)",
           "void * Hires_Load(char * name)", "CrateType Crate_From_Name(char const * name)",
           "int Owner_From_Name(char const * text)", "void Shake_The_Screen(int shakes, HousesType house)",
           "void List_Copy(short const * source, int len, short * dest)", "const char* Game_Registry_Key()",
           "bool Is_Counterstrike_Installed (void)"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "conquer.cpp").read_text(errors="replace")
    assert '#include "conquer.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/CONQUER.CPP").read_bytes()
    expect = orig.replace(b'#include\t"function.h"', b'#include "conquer.h"', 1)
    assert (root / "conquer.cpp").read_bytes() == expect, "not verbatim apart from routing"
    h = (root / "conquer.h").read_bytes()
    oh = (REPO / "CnC_Remastered_Collection/REDALERT/CONQUER.H").read_bytes()
    assert h == b'#include "conquerstub.h"\n' + oh, "conquer.h not verbatim apart from stub include"
    for tu in ["conquer.cpp", "conquerstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_conquer_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_conquer: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
