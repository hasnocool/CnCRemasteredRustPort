#!/usr/bin/env python3
"""Validate getshape_w32_td extraction (TIBERIANDAWN/WIN32LIB/GETSHAPE.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "getshape_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["Get_Shape_Size(VOID const *shape)", "Get_Shape_Uncomp_Size", "Get_Shape_Data", "Extract_Shape_Count", "Extract_Shape(VOID const *buffer", "Get_Shape_Width", "Get_Shape_Height", "Set_Shape_Height", "Restore_Shape_Height", "Get_Shape_Original_Height"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "getshape.cpp").read_text()
    assert '#include "getshape_w32_td.h"' in cpp, "routing missing"
    assert '"shape.h"' not in cpp and '"wwstd.h"' not in cpp, "original headers survive"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/GETSHAPE.CPP").read_bytes()
    expect = orig.replace(b'#include "wwstd.h"\n#include\t"shape.h"', b'#include "getshape_w32_td.h"', 1)
    assert (root / "getshape.cpp").read_bytes() == expect, "not verbatim apart from routing"
    for tu in ["getshape.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_getshape_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_getshape_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
