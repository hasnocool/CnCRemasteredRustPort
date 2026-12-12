#!/usr/bin/env python3
"""Validate mapedtm extraction (REDALERT/MAPEDTM.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mapedtm"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS")
MEMBERS = ["MapEditClass::Handle_Teams", "MapEditClass::Select_Team",
           "MapEditClass::Team_Members", "MapEditClass::Draw_Member"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    from cnc_long import pin_long, pin_long_file, ws_eq
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    cpp = (root / "mapedtm.cpp").read_text(errors="replace")
    assert '#include "mapedtm.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/MAPEDTM.CPP").read_bytes()
    expect = pin_long(orig.replace(b'#include "function.h"', b'#include "mapedtm.h"').decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    assert ws_eq((root / "mapedtm.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["mapedtmstub.cpp", "mapedtm.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mapedtm_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mapedtm: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
