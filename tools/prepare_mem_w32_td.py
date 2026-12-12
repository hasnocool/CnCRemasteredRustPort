#!/usr/bin/env python3
"""Validate mem_w32_td extraction (TIBERIANDAWN/WIN32LIB/MEM.CPP). Idempotent.

Width pin: MEM.CPP/WWMEM.H spell pool fields and ids as `unsigned long`
and sizes as `long` -- 32-bit Win32 types. This host's `long` is 64-bit,
so the whole TU (mem.cpp transform below, plus the header/stub spellings
asserted here) is pinned to uint32_t/int32_t. Pointer-size arithmetic
(sizeof, pointer offsets) stays host-sized in both translations.
"""
import re, subprocess, sys
from pathlib import Path
from cnc_long import ws_eq
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mem_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["Mem_Init(void *buffer, int32_t size)", "Mem_Alloc(void *poolptr, int32_t lsize, uint32_t id)", "Mem_Cleanup(void *poolptr)", "MemNode_Insert(MemPool_Type *pool, int freechain, MemChain_Type *node, unsigned int size, uint32_t id, int merge)"]
def pin(text):
    assert "long long" not in text, "long long present: pin manually"
    text = re.sub(r"\b0L\b", "0", text)
    text = re.sub(r"\bunsigned[ \t]+long\b", "uint32_t", text)
    text = re.sub(r"\blong\b", "int32_t", text)
    return text
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/MEM.CPP").read_text()
    routing = "#include " + chr(60) + 'wwstd.h' + chr(62) + '\n#include "wwmem.h"\n#include ' + chr(60) + "timer.h" + chr(62)
    expect = pin(orig.replace(routing, '#include "mem_w32_td.h"', 1))
    (root / "mem.cpp").write_text(expect)
    cpp = (root / "mem.cpp").read_text()
    assert '#include "mem_w32_td.h"' in cpp, "routing missing"
    assert '"wwmem.h"' not in cpp and '"timer.h"' not in cpp, "original headers survive"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    hdr = (root / "mem_w32_td.h").read_text()
    assert "int Mem_Init(void *buffer, int32_t size);" in hdr, "header Mem_Init pin missing"
    assert "uint32_t Mem_Get_ID(void *node);" in hdr, "header Mem_Get_ID pin missing"
    assert "stdint.h" in hdr, "header stdint missing"
    stub = (root / "memstub.cpp").read_text()
    assert "static int32_t StubTick" in stub, "stub width pin missing"
    assert ws_eq((root / "mem.cpp").read_text(), expect), "not pinned transform of pristine"
    for tu in ["mem.cpp", "memstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mem_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mem_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
