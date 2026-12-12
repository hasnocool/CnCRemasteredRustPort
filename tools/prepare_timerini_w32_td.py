#!/usr/bin/env python3
"""Validate timerini_w32_td extraction (TIBERIANDAWN/WIN32LIB/TIMERINI.CPP). Idempotent.

Routing: wwstd.h/timer.H become timerini_w32_td.h. <mmsystem.h> and
<profile.h> stay verbatim and resolve to the recorder shims in the
extraction dir.
"""
import subprocess, sys
from pathlib import Path
from cnc_long import ws_eq
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "timerini_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["WinTimerClass::WinTimerClass", "WinTimerClass::~WinTimerClass", "Timer_Callback", "WinTimerClass::Update_Tick_Count", "WinTimerClass::Get_System_Tick_Count", "WinTimerClass::Get_User_Tick_Count"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "timerini.cpp").read_text()
    assert '#include "timerini_w32_td.h"' in cpp, "routing missing"
    assert "<wwstd.h>" not in cpp and '"timer.H"' not in cpp, "original headers survive"
    assert (root / "mmsystem.h").exists() and (root / "profile.h").exists(), "shim headers missing"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/TIMERINI.CPP").read_bytes()
    expect = orig.replace(b'#include <wwstd.h>', b'#include "timerini_w32_td.h"', 1).replace(b'#include "timer.H"', b'#include "timerini_w32_td.h"', 1)
    assert ws_eq((root / "timerini.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["timerini.cpp", "timerinistub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_timerini_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_timerini_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
