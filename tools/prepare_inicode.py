#!/usr/bin/env python3
"""Validate inicode extraction (REDALERT/INICODE.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "inicode"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS")
MEMBERS = ["Get_Scenario_Digest", "Read_Scenario_INI_Write_INB"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "inicode.cpp").read_text()
    assert '#include "inicodestub.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/INICODE.CPP").read_bytes()
    expect = orig.replace(b'#include\t"function.h"', b'#include "inicodestub.h"')
    assert (root / "inicode.cpp").read_bytes() == expect, "not verbatim apart from routing"
    for tu in ["inicodestub.cpp", "inicode.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_inicode_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_inicode: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
