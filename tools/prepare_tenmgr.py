#!/usr/bin/env python3
"""Validate tenmgr extraction (REDALERT/TENMGR.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "tenmgr"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS")
MEMBERS = ["TenConnManClass::TenConnManClass", "TenConnManClass::~TenConnManClass",
           "TenConnManClass::Init", "TenConnManClass::Service",
           "TenConnManClass::Send_Private_Message", "TenConnManClass::Get_Private_Message",
           "TenConnManClass::Send_Global_Message", "TenConnManClass::Get_Global_Message",
           "TenConnManClass::Num_Connections", "TenConnManClass::Connection_ID",
           "TenConnManClass::Connection_Index", "TenConnManClass::Create_Connection",
           "TenConnManClass::Delete_Connection", "TenConnManClass::Connection_Name",
           "TenConnManClass::Connection_Address", "TenConnManClass::Global_Num_Send",
           "TenConnManClass::Global_Num_Receive", "TenConnManClass::Private_Num_Send",
           "TenConnManClass::Private_Num_Receive", "TenConnManClass::Flush_All",
           "TenConnManClass::Reset_Response_Time", "TenConnManClass::Response_Time",
           "TenConnManClass::Set_Timing", "TenConnManClass::Configure_Debug",
           "TenConnManClass::Mono_Debug_Print", "terminateApp", "debugMessage",
           "doAlert", "doPregameHook", "doIncomingPacket", "doPlayerEntered"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "tenmgr.cpp").read_text(errors="replace")
    assert '#include "tenmgr.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/TENMGR.CPP").read_bytes().decode("utf-8", "surrogateescape")
    expect = orig.replace('#include "function.h"', '#include "tenmgr.h"')
    sys.path.insert(0, str(REPO / "tools"))
    from cnc_long import pin_long, ws_eq
    expect = pin_long(expect).encode("utf-8", "surrogateescape")
    assert ws_eq((root / "tenmgr.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["tenmgrstub.cpp", "tenmgr.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_tenmgr_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_tenmgr: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
