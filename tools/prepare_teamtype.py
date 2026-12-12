#!/usr/bin/env python3
"""Validate teamtype extraction (REDALERT/TEAMTYPE.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "teamtype"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["TeamTypeClass::TeamTypeClass", "TeamTypeClass::Init",
           "TeamTypeClass::As_Pointer", "TeamTypeClass::Mission_From_Name",
           "TeamTypeClass::Name_From_Mission", "TeamTypeClass::operator new",
           "TeamTypeClass::operator delete", "TeamTypeClass::Create_One_Of",
           "TeamTypeClass::Destroy_All_Of", "TeamTypeClass::Suggested_New_Team",
           "TeamTypeClass::From_Name", "NeedType TeamMission_Needs",
           "TeamTypeClass::Detach", "TeamTypeClass::Read_INI",
           "TeamTypeClass::Fill_In", "TeamTypeClass::Write_INI",
           "TeamTypeClass::Build_INI_Entry"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "teamtype.cpp").read_text()
    assert '#include "teamtype.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/TEAMTYPE.CPP").read_bytes().decode("utf-8", "surrogateescape")
    expect = orig.replace('#include "function.h"', '#include "teamtype.h"')
    sys.path.insert(0, str(REPO / "tools"))
    from cnc_long import pin_long, ws_eq
    expect = pin_long(expect).encode("utf-8", "surrogateescape")
    assert ws_eq((root / "teamtype.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["teamtype.cpp", "teamtypestub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_teamtype_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_teamtype: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
