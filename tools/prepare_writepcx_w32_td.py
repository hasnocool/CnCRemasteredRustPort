#!/usr/bin/env python3
"""Validate writepcx_w32_td extraction (TIBERIANDAWN/WIN32LIB/WRITEPCX.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "writepcx_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["Write_PCX_File (char* name", "Write_Pcx_ScanLine ( int file_handle"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "writepcx.cpp").read_text()
    assert '#include "writepcx_w32_td.h"' in cpp, "routing missing"
    assert '"filepcx.h"' not in cpp and "<wwmem.h>" not in cpp and "<wwlib32.h>" not in cpp, "original headers survive"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/WRITEPCX.CPP").read_bytes()
    expect = orig.replace(b'#include  <wwlib32.h>\n#include "filepcx.h"\n#include <wwmem.h>', b'#include "writepcx_w32_td.h"', 1)
    assert (root / "writepcx.cpp").read_bytes() == expect, "not verbatim apart from routing"
    for tu in ["writepcx.cpp", "writepcxstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_writepcx_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_writepcx_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
