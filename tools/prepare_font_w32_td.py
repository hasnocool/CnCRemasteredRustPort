#!/usr/bin/env python3
"""Validate font_w32_td extraction (TIBERIANDAWN/WIN32LIB/FONT.CPP). Idempotent.

Routing: font.h/wwstd.h become font_w32_td.h. The shipped <sys\\stat.h>
include is kept verbatim and resolves to the literal-backslash shim
header in the extraction dir (measure_stubs/sys\\timeb.h precedent).
"""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "font_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["Char_Pixel_Width(char chr)", "String_Pixel_Width(char const *string)", "Get_Next_Text_Print_XY"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    from cnc_long import pin_long, pin_long_file, ws_eq
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    cpp = (root / "font.cpp").read_text()
    assert '#include "font_w32_td.h"' in cpp, "routing missing"
    assert '"font.h"' not in cpp and "<wwstd.h>" not in cpp, "original headers survive"
    assert (root / "sys\\stat.h").exists(), "backslash shim header missing"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/FONT.CPP").read_bytes()
    expect = pin_long(orig.replace(b'#include "font.h"', b'#include "font_w32_td.h"', 1).replace(b'#include <wwstd.h>', b'#include "font_w32_td.h"', 1).decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    assert ws_eq((root / "font.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["font.cpp", "fontstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_font_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_font_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
