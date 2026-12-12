#!/usr/bin/env python3
"""Validate tevent extraction (REDALERT/TEVENT.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
from cnc_long import ws_eq
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "tevent"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS")
MEMBERS = ["EventChoiceClass::Draw_It", "TEventClass::Reset", "TEventClass::operator ()",
           "TEventClass::Build_INI_Entry", "TEventClass::Read_INI",
           "TEventType Event_From_Name", "NeedType Event_Needs",
           "char const * Name_From_Event", "AttachType Attaches_To",
           "EventChoiceClass EventChoices"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "tevent.cpp").read_text()
    assert '#include "tevent.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/TEVENT.CPP").read_bytes()
    expect = orig.replace(b'#include\t"function.h"', b'#include "tevent.h"')
    assert ws_eq((root / "tevent.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["tevent.cpp", "teventstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_tevent_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_tevent: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
