#!/usr/bin/env python3
"""Validate mci extraction (REDALERT/MCI.CPP). Idempotent.

Width pin: MCI.H spells `type`, the GetDeviceTypeName parameter and the
GetCapability capItem/result as `unsigned long` -- a 32-bit Win32 type.
This host's `long` is 64-bit, so those spellings (header fields in mci.h /
mcistub.h, definitions here) are pinned to uint32_t. The stub header
likewise spelled the MCI_*_PARMS fields (dwCallback/dwRetSize/dwNumber/
dwItem), the mciSendCommand dwFlags parameter and MCIERROR return, and
the recorder mirrors (LastFlags/SysinfoRetSize/CapsValues) as DWORD --
also 32-bit Win32 -- so they are pinned to uint32_t there, and the
EnumerateDevices DWORD count/i locals are pinned here. Pointer-sized
spellings stay host-width: DWORD_PTR dwParam/LastParam and the
(DWORD)&parms casts feeding dwParam.
"""
import re, subprocess, sys
from pathlib import Path
from cnc_long import ws_eq
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mci"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS")
MEMBERS = ["MCI::GetDeviceCount", "MCI::GetDeviceName",
           "MCI::GetProductName", "MCI::OpenDevice", "MCI::CloseDevice",
           "MCI::GetDeviceDescription", "MCI::GetCapability",
           "MCI::GetDeviceTypeName", "MCI::EnumerateDevices"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/MCI.CPP").read_text()
    expect = orig.replace('#include "function.h"', '#include "mci.h"')
    expect, n = re.subn(r"\bunsigned[ \t]+long\b", "uint32_t", expect)
    assert n == 5, f"unsigned long pin sites {n}, want 5"
    expect, n = re.subn(r"\bDWORD count;", "uint32_t count;", expect)
    assert n == 1, f"DWORD count pin sites {n}, want 1"
    expect, n = re.subn(r"\bDWORD i;", "uint32_t i;", expect)
    assert n == 1, f"DWORD i pin sites {n}, want 1"
    (root / "mci.cpp").write_text(expect)
    cpp = (root / "mci.cpp").read_text()
    assert '#include "mci.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    hdr = (root / "mci.h").read_text()
    assert "uint32_t type;" in hdr, "header type pin missing"
    assert "GetCapability(MCIDEVICEID id, uint32_t capItem," in hdr, "header GetCapability pin missing"
    stub = (root / "mcistub.h").read_text()
    assert "uint32_t dwReturn;" in stub, "stub dwReturn pin missing"
    assert stub.count("uint32_t dwCallback;") == 5, "stub dwCallback pin count"
    assert "uint32_t dwItem;" in stub, "stub dwItem pin missing"
    assert stub.count("uint32_t dwRetSize;") == 2, "stub dwRetSize pin count"
    assert "uint32_t dwNumber;" in stub, "stub dwNumber pin missing"
    assert "typedef uint32_t MCIERROR;" in stub, "stub MCIERROR pin missing"
    assert "uint32_t dwFlags, DWORD_PTR dwParam" in stub, "stub dwFlags pin missing"
    assert "uint32_t LastFlags;" in stub, "stub LastFlags pin missing"
    assert "uint32_t SysinfoRetSize;" in stub, "stub SysinfoRetSize pin missing"
    assert "uint32_t CapsValues[16];" in stub, "stub CapsValues pin missing"
    assert "CNC_MCI_Caps_Set(int result, unsigned int item, uint32_t value)" in stub, "stub Caps_Set pin missing"
    assert "DWORD dwCallback;" not in stub and "DWORD dwItem;" not in stub, "stub DWORD pin incomplete"
    assert "uint32_t count;" in cpp and "uint32_t i;" in cpp, "EnumerateDevices pin missing"
    assert ws_eq(cpp, expect), "not pinned transform of pristine"
    for tu in ["mcistub.cpp", "mci.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mci_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mci: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
