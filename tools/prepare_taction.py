#!/usr/bin/env python3
"""Validate taction extraction (REDALERT/TACTION.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "taction"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS")
MEMBERS = ["ActionChoiceClass::Draw_It", "TActionClass::Detach",
           "TActionClass::Build_INI_Entry", "TActionClass::Read_INI",
           "TActionClass::Code_Pointers", "TActionClass::Decode_Pointers",
           "TActionClass::operator()", "TActionType Action_From_Name",
           "char const * Name_From_Action", "NeedType Action_Needs",
           "ActionChoiceClass ActionChoices"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    from cnc_long import pin_long, pin_long_file, ws_eq
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    cpp = (root / "taction.cpp").read_text()
    assert '#include "taction.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/TACTION.CPP").read_bytes()
    expect = pin_long(orig.replace(b'#include\t"function.h"', b'#include "taction.h"').replace(b'#include "SidebarGlyphx.h"', b'').decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    assert ws_eq((root / "taction.cpp").read_bytes(), expect), "not verbatim apart from routing + pinning"
    for tu in ["taction.cpp", "tactionstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_taction_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_taction: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
