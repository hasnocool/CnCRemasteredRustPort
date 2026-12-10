#!/usr/bin/env python3
"""Validate mci extraction (REDALERT/MCI.CPP). Idempotent.

Width pin: MCI.H spells `type`, the GetDeviceTypeName parameter and the
GetCapability capItem/result as `unsigned long` -- a 32-bit Win32 type.
This host's `long` is 64-bit, so those spellings (header fields in mci.h /
mcistub.h, definitions here) are pinned to uint32_t. The recorder's
pointer-sized LastParam/CapsValues stay host-width.
"""
import re, subprocess, sys
from pathlib import Path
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
    assert cpp == expect, "not pinned transform of pristine"
    for tu in ["mcistub.cpp", "mci.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mci_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mci: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
