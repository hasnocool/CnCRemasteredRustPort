#!/usr/bin/env python3
"""Validate delay_w32 extraction (REDALERT/WIN32LIB/DELAY.CPP). Idempotent.

Routing: the two umbrella includes become delay.h, and the trailing DOS
EOF byte (0x1A, stripped by tools/prepare_source.py everywhere) is removed.
"""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "delay_w32"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["void Delay(int duration)"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    from cnc_long import pin_long, pin_long_file, ws_eq
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    cpp = (root / "delay.cpp").read_text()
    assert '#include "delay.h"' in cpp, "routing missing"
    assert '"wwstd.h"' not in cpp and "<timer.h>" not in cpp, "original headers survive"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/WIN32LIB/DELAY.CPP").read_bytes()
    expect = pin_long(orig.replace(b'#include\t"wwstd.h"\n#include <timer.h>', b'#include "delay.h"', 1).replace(b"\x1a", b"").decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    assert ws_eq((root / "delay.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["delay.cpp", "delaystub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_delay_w32_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_delay_w32: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
