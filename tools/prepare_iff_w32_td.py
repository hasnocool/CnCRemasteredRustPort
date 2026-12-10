#!/usr/bin/env python3
"""Validate iff_w32_td extraction (TIBERIANDAWN/WIN32LIB/IFF.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "iff_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["Open_Iff_File(char const *filename)", "Close_Iff_File(int fh)", "Get_Iff_Chunk_Size(int fh", "Read_Iff_Chunk(int fh", "Write_Iff_Chunk(int file"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "iff.cpp").read_text()
    assert '#include "iff_w32_td.h"' in cpp, "routing missing"
    assert '"iff.h"' not in cpp and '"file.h"' not in cpp, "original headers survive"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/IFF.CPP").read_bytes()
    expect = orig.replace(b'#include "iff.h"\n#include "file.h"', b'#include "iff_w32_td.h"', 1)
    assert (root / "iff.cpp").read_bytes() == expect, "not verbatim apart from routing"
    for tu in ["iff.cpp", "iffstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_iff_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_iff_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
