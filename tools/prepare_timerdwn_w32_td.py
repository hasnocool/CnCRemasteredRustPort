#!/usr/bin/env python3
"""Validate timerdwn_w32_td extraction (TIBERIANDAWN/WIN32LIB/TIMERDWN.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "timerdwn_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["CountDownTimerClass::CountDownTimerClass", "CountDownTimerClass::Time", "CountDownTimerClass::Set"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    # cnc_long pin: rewrite bare long to 32-bit typedefs before asserts
    # (regen re-pins idempotently after prepare).
    from cnc_long import pin_long, pin_long_file, ws_eq
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    cpp = (root / "timerdwn.cpp").read_text()
    assert '#include "timerdwn.h"' in cpp, "routing missing"
    assert "<wwstd.h>" not in cpp and '"timer.H"' not in cpp, "original headers survive"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/TIMERDWN.CPP").read_bytes()
    expect = orig.replace(b'#include <wwstd.h>\n#include "timer.H"', b'#include "timerdwn.h"', 1)
    expect = pin_long(expect.decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")  # pin-aware verbatim compare
    assert ws_eq((root / "timerdwn.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["timerdwn.cpp", "timerdwnstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_timerdwn_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_timerdwn_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
