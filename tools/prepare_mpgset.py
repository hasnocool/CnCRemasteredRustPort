#!/usr/bin/env python3
"""Validate mpgset extraction (REDALERT/MPGSET.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
from cnc_long import ws_eq
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mpgset"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS")
MEMBERS = ["MPGSettings::MPGSettings", "MPGSettings::~MPGSettings",
           "MPGSettings::SetDeviceName", "MPGSettings::Save",
           "MPGSettings::Dialog"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "mpgset.cpp").read_text()
    assert '#include "mpgset.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/MPGSET.CPP").read_bytes()
    expect = orig.replace(b'#include "function.h"', b'#include "mpgset.h"')
    assert ws_eq((root / "mpgset.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["mpgsetstub.cpp", "mpgset.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mpgset_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mpgset: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
