#!/usr/bin/env python3
"""Validate loadfont_w32_td extraction (TIBERIANDAWN/WIN32LIB/LOADFONT.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
from cnc_long import ws_eq
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "loadfont_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ['int FontXSpacing = 0;', 'char FontWidth  = 8;', 'void * __cdecl Load_Font(char const *name)']
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "loadfont.cpp").read_text()
    assert '#include "loadfont_w32_td.h"' in cpp, "routing missing"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/LOADFONT.CPP").read_bytes()
    expect = orig.replace(b'#include "font.h"\n#include <file.h>\n#include <wwmem.h>\n#include <wwstd.h>', b'#include "loadfont_w32_td.h"', 1)
    assert ws_eq((root / "loadfont.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["loadfont.cpp", "loadfontstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_loadfont_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_loadfont_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
