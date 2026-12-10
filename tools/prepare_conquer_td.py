#!/usr/bin/env python3
"""Validate conquer_td extraction (TIBERIANDAWN/CONQUER.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "conquer_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["void Main_Game(int argc, char *argv[])", "void Keyboard_Process(KeyNumType &input)",
           "bool Color_Cycle(void)", "void Call_Back(void)", "char const *Language_Name(char const *basename)",
           "SourceType Source_From_Name(char const *name)", "char const *Name_From_Source(SourceType source)",
           "TheaterType Theater_From_Name(char const *name)", "FacingType KN_To_Facing(int input)",
           "bool Main_Loop()", "long MixFileHandler(VQAHandle *vqa, long action, void *buffer, long nbytes)",
           "void Play_Movie(char const * name, ThemeType theme, bool clrscrn)", "void Unselect_All(void)",
           "char const * Fading_Table_Name(char const * base, TheaterType theater)",
           "TechnoTypeClass const * Fetch_Techno_Type(RTTIType type, int id)", "void Trap_Object(void)",
           "void Handle_Team(int team, int action)", "void Handle_View(int view, int action)",
           "int Get_CD_Index (int cd_drive, int timeout)", "bool Force_CD_Available(int cd)",
           "unsigned long Disk_Space_Available(void)", "void Validate_Error(char *name)",
           "void const * Hires_Retrieve(char *name)", "int Get_Resolution_Factor(void)",
           "void Blit_Hid_Page_To_Seen_Buff(void)", "void Shake_The_Screen(int shakes, HousesType house)"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "conquer_td.cpp").read_text(errors="replace")
    assert '#include "conquer_td.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/CONQUER.CPP").read_bytes()
    expect = orig.replace(b'#include\t"function.h"', b'#include "conquer_td.h"', 1)
    assert (root / "conquer_td.cpp").read_bytes() == expect, "not verbatim apart from routing"
    h = (root / "conquer_td.h").read_bytes()
    oh = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/CONQUER.H").read_bytes()
    assert h == b'#include "conquer_tdstub.h"\n' + oh, "conquer_td.h not verbatim apart from stub include"
    for tu in ["conquer_td.cpp", "conquer_tdstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_conquer_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_conquer_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
