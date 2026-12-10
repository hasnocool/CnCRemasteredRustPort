#!/usr/bin/env python3
"""Validate mem_w32_td extraction (TIBERIANDAWN/WIN32LIB/MEM.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mem_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["Mem_Init(void *buffer, long size)", "Mem_Alloc(void *poolptr, long lsize, unsigned long id)", "Mem_Cleanup(void *poolptr)", "MemNode_Insert(MemPool_Type *pool, int freechain, MemChain_Type *node, unsigned int size, unsigned long id, int merge)"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "mem.cpp").read_text()
    assert '#include "mem_w32_td.h"' in cpp, "routing missing"
    assert '"wwmem.h"' not in cpp and '"timer.h"' not in cpp and "<wwstd.h>" not in cpp, "original headers survive"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/MEM.CPP").read_bytes()
    expect = orig.replace(b'#include <wwstd.h>\n#include "wwmem.h"\n#include <timer.h>', b'#include "mem_w32_td.h"', 1)
    assert (root / "mem.cpp").read_bytes() == expect, "not verbatim apart from routing"
    for tu in ["mem.cpp", "memstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mem_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mem_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
