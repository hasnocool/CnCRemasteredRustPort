#!/usr/bin/env python3
"""Validate timer_w32_td extraction (TIBERIANDAWN/WIN32LIB/TIMER.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "timer_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["TimerClass::TimerClass", "TimerClass::Time", "TimerClass::Stop", "TimerClass::Start", "TimerClass::Set", "TimerClass::Get_Ticks"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "timer.cpp").read_text()
    assert '#include "timer_w32_td.h"' in cpp, "routing missing"
    assert "<wwstd.h>" not in cpp and '"timer.H"' not in cpp, "original headers survive"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/TIMER.CPP").read_bytes().decode("utf-8", "surrogateescape")
    expect = orig.replace('#include <wwstd.h>\n#include "timer.H"', '#include "timer_w32_td.h"', 1)
    sys.path.insert(0, str(REPO / "tools"))
    from cnc_long import pin_long, ws_eq, without_preamble, clean_text
    expect = pin_long(expect).encode("utf-8", "surrogateescape")
    actual = clean_text(without_preamble((root / "timer.cpp").read_bytes()))
    assert ws_eq(actual, without_preamble(expect)), "not verbatim apart from routing"
    for tu in ["timer.cpp", "timerstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_timer_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_timer_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
