#!/usr/bin/env python3
"""Validate mcimovie extraction (REDALERT/MCIMOVIE.CPP). Idempotent.

Width pin: MCIMOVIE.H `LONG mWidth/mHeight` and GetWidth/GetHeight are
32-bit Win32 longs; the header pins them to int32_t (host long is 64-bit).
The POINT/RECT spellings the translator drops are pinned in
patch_mcimovie_output.py."""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "mcimovie"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS")
MEMBERS = ["MCIMovie::MCIMovie", "MCIMovie::~MCIMovie",
           "MCIMovie::Open", "MCIMovie::Play", "MCIMovie::Pause",
           "MCIMovie::Close", "MCIMovie::SizeDestination",
           "MCIMovie::AttachWindow"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "mcimovie.cpp").read_text()
    assert '#include "mcimovie.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/REDALERT/MCIMOVIE.CPP").read_bytes()
    expect = orig.replace(b'#include "function.h"', b'#include "mcimovie.h"')
    assert (root / "mcimovie.cpp").read_bytes() == expect, "not verbatim apart from routing"
    hdr = (root / "mcimovie.h").read_text()
    assert "int32_t mWidth, mHeight;" in hdr, "header width pin missing"
    assert "int32_t GetWidth(void)" in hdr, "header GetWidth pin missing"
    for tu in ["mcimoviestub.cpp", "mcimovie.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_mcimovie_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_mcimovie: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
