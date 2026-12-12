#!/usr/bin/env python3
"""Validate dipthong_w32_td extraction (TIBERIANDAWN/WIN32LIB/DIPTHONG.CPP). Idempotent."""
import subprocess, sys
from pathlib import Path
from cnc_long import pin_long, ws_eq, without_preamble, clean_text
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "dipthong_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["void Fixup_Text(char const *source", "int Dip_Text(char const *source", "int UnDip_Text(char const *source", "char *Extract_String(void const *data"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "dipthong.cpp").read_text()
    assert '#include "dipthong_w32_td.h"' in cpp, "routing missing"
    assert "<keyboard.h>" not in cpp and '"dipthong.h"' not in cpp, "original headers survive"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/DIPTHONG.CPP").read_bytes()
    expect = orig.replace(b'#include <keyboard.h>\n#include "dipthong.h"', b'#include "dipthong_w32_td.h"', 1)
    # Pin-aware: regen's cnc_long pass rewrites dipthong.cpp in place, so
    # accept either the verbatim routing or its pinned form, ignoring the
    # prepended typedef preamble.
    pinned = pin_long(expect.decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    actual = clean_text(without_preamble((root / "dipthong.cpp").read_bytes()))
    assert any(ws_eq(actual, without_preamble(e)) for e in (expect, pinned)), "not verbatim apart from routing"
    for tu in ["dipthong.cpp", "dipthongstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_dipthong_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_dipthong_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
