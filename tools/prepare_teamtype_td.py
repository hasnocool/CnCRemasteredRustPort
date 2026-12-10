#!/usr/bin/env python3
"""Validate teamtype_td extraction (TIBERIANDAWN/TEAMTYPE.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "teamtype_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["TeamTypeClass::TMissions", "TeamTypeClass::TeamTypeClass", "TeamTypeClass::Init",
           "TeamTypeClass::Read_INI", "TeamTypeClass::Fill_In", "TeamTypeClass::Write_INI",
           "TeamTypeClass::Read_Old_INI", "TeamTypeClass::As_Pointer", "TeamTypeClass::Remove",
           "TeamTypeClass::Mission_From_Name", "TeamTypeClass::Name_From_Mission",
           "TeamTypeClass::operator new", "TeamTypeClass::operator delete",
           "TeamTypeClass::Create_One_Of", "TeamTypeClass::As_Target",
           "TeamTypeClass::Destroy_All_Of", "TeamTypeClass::Suggested_New_Team"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "teamtype_td.cpp").read_text()
    assert '#include "teamtype_td.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/TEAMTYPE.CPP").read_bytes()
    expect = orig.replace(b'#include "function.h"', b'#include "teamtype_td.h"')
    assert (root / "teamtype_td.cpp").read_bytes() == expect, "not verbatim apart from routing"
    for tu in ["teamtype_td.cpp", "teamtypestub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_teamtype_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_teamtype_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
