#!/usr/bin/env python3
"""Validate winhide_w32_td extraction (TIBERIANDAWN/WIN32LIB/WINHIDE.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
from cnc_long import ws_eq
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "winhide_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ['void Window_Hide_Mouse(int window)', 'void Window_Show_Mouse(void)']
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "winhide.cpp").read_text()
    assert '#include "winhide_w32_td.h"' in cpp, "routing missing"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/WINHIDE.CPP").read_bytes()
    # Trailing DOS Ctrl-Z (0x1A) stripped: cpp2rust aborts on it
    # ("LLVM ERROR: no type rule for builtin type: int"); clang accepts either.
    expect = orig.replace(b'#include\t<wwstd.h>\n#include\t<keyboard.h>\n#include "ww_win.h"', b'#include "winhide_w32_td.h"', 1).replace(b"\x1a", b"")
    assert ws_eq((root / "winhide.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["winhide.cpp", "winhidestub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_winhide_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_winhide_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
