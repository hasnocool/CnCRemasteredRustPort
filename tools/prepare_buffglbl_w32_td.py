#!/usr/bin/env python3
"""Validate buffglbl_w32_td extraction (TIBERIANDAWN/WIN32LIB/BUFFGLBL.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "buffglbl_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["GVPC_Blit_to_VVPC_Func", "GVPC_Scale_To_VVPC", "LogicPage", "IconCacheAllowed", "Gbuffer_Focus_Loss_Function"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "buffglbl.cpp").read_text()
    assert '#include "buffglbl.h"' in cpp, "routing missing"
    assert '"gbuffer.h"' not in cpp, "original header survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/BUFFGLBL.CPP").read_bytes()
    expect = orig.replace(b'#include "gbuffer.h"', b'#include "buffglbl.h"', 1)
    assert (root / "buffglbl.cpp").read_bytes() == expect, "not verbatim apart from routing"
    for tu in ["buffglbl.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_buffglbl_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_buffglbl_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
