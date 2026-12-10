#!/usr/bin/env python3
"""Validate mci extraction (REDALERT/MCI.CPP). Idempotent."""
import subprocess, sys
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
    cpp = (root / "mci.cpp").read_text()
    assert '#include "mci.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/MCI.CPP").read_bytes()
    expect = orig.replace(b'#include "function.h"', b'#include "mci.h"')
    assert (root / "mci.cpp").read_bytes() == expect, "not verbatim apart from routing"
    for tu in ["mcistub.cpp", "mci.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mci_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mci: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
