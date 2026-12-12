#!/usr/bin/env python3
"""Validate mouseww_w32_td extraction (TIBERIANDAWN/WIN32LIB/MOUSEWW.CPP). Idempotent.

Routing: mouse.h becomes mouseww_w32_td.h. mmsystem.h stays verbatim and
resolves to the recorder shim in the extraction dir.

Width pin: the Process_Mouse callback and timeSetEvent carry DWORD
parameters -- 32-bit Win32 types. The shared shim spells DWORD as host
`unsigned long` (64-bit), so the own-mod header, mmsystem shim, stub
definition and this TU's declaration/definition are pinned to uint32_t.
The own-mod header defines tagPOINT/tagRECT with int32_t fields
(the shared shim spells LONG as host long, 64-bit; its names are
mangled on include), and the stub cursor globals/recorder API are
pinned to int32_t, so GetCursorPos writes 4-byte fields. The patch
script pins the restored tagPOINT fields to i32 (LONG).
"""
import subprocess, sys
from pathlib import Path
from cnc_long import ws_eq
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mouseww_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["WWMouseClass::WWMouseClass", "WWMouseClass::~WWMouseClass", "WWMouseClass::Process_Mouse", "WWMouseClass::Set_Cursor", "WWMouseClass::Conditional_Hide_Mouse", "WWMouseClass::Get_Mouse_XY", "Process_Mouse( UINT event_id"]
OLD_SIG = "void CALLBACK Process_Mouse( UINT event_id, UINT res1 , DWORD user, DWORD  res2, DWORD  res3 )"
NEW_SIG = "void CALLBACK Process_Mouse( UINT event_id, UINT res1 , uint32_t user, uint32_t  res2, uint32_t  res3 )"
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/MOUSEWW.CPP").read_text()
    expect = orig.replace('#include "mouse.h"', '#include "mouseww_w32_td.h"', 1)
    assert expect.count(OLD_SIG) == 2, "Process_Mouse pin sites missing"
    expect = expect.replace(OLD_SIG, NEW_SIG)
    (root / "mouseww.cpp").write_text(expect)
    cpp = (root / "mouseww.cpp").read_text()
    assert '#include "mouseww_w32_td.h"' in cpp, "routing missing"
    assert '"mouse.h"' not in cpp, "original header survives"
    assert (root / "mmsystem.h").exists(), "mmsystem shim missing"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    hdr = (root / "mouseww_w32_td.h").read_text()
    assert "uint32_t user, uint32_t res2, uint32_t res3" in hdr, "header callback pin missing"
    mm = (root / "mmsystem.h").read_text()
    assert "uint32_t dwUser" in mm, "mmsystem pin missing"
    stub = (root / "mousewwstub.cpp").read_text()
    assert "uint32_t dwUser" in stub, "stub timeSetEvent pin missing"
    assert "typedef struct tagPOINT" in hdr, "own tagPOINT missing"
    assert "int32_t x;" in hdr and "int32_t left;" in hdr, "POINT/RECT int32 pin missing"
    assert 'static_assert(sizeof(POINT) == 8' in hdr, "POINT size pin missing"
    assert "static int32_t StubCursorX = 0;" in stub, "stub cursor X pin missing"
    assert "static int32_t StubCursorY = 0;" in stub, "stub cursor Y pin missing"
    assert "static int32_t CursorPosCalls = 0;" in stub, "stub cursor calls pin missing"
    assert "CNC_MOUSEWW_W32_TD_SetCursorPos(int32_t x, int32_t y)" in stub, "stub SetCursorPos pin missing"
    assert "CNC_MOUSEWW_W32_TD_SetCursorPos(int32_t x, int32_t y)" in hdr, "header SetCursorPos pin missing"
    assert ws_eq(cpp, expect), "not pinned transform of pristine"
    for tu in ["mouseww.cpp", "mousewwstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mouseww_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mouseww_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
