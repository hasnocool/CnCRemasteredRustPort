#!/usr/bin/env python3
"""Validate windows_w32_td extraction (TIBERIANDAWN/WIN32LIB/WINDOWS.CPP). Idempotent.

Routing: wwstd.h/ww_win.h/keyboard.h/font.h/dipthong.h become
windows_w32_td.h, and the trailing DOS EOF byte (0x1A) is removed, as
tools/prepare_source.py does (cpp2rust fails on the DOS EOF byte).
"""
import subprocess, sys
from pathlib import Path
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "windows_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["Standard_More_Prompt(char const *prompt", "Set_More_Prompt(char const *prompt", "void Set_More_On(void)", "void Set_More_Off(void)", "int Change_Window(int windnum)", "int Change_New_Window(int windnum)", "void New_Window(void)", "void Window_Int_Print(int num)", "void Window_Print(char const string[], ...)"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    from cnc_long import pin_long, pin_long_file, ws_eq
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    cpp = (root / "windows.cpp").read_text()
    assert '#include "windows_w32_td.h"' in cpp, "routing missing"
    assert '"ww_win.h"' not in cpp and "<keyboard.h>" not in cpp and "<dipthong.h>" not in cpp, "original headers survive"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/WINDOWS.CPP").read_bytes()
    expect = pin_long(orig.replace(b'#include \x3cwwstd.h>', b'#include "windows_w32_td.h"', 1).replace(b'#include "ww_win.h"', b'#include "windows_w32_td.h"', 1).replace(b'#include \x3ckeyboard.h>', b'#include "windows_w32_td.h"', 1).replace(b'#include\t\x3cfont.h>', b'#include "windows_w32_td.h"', 1).replace(b'#include \x3cdipthong.h>', b'#include "windows_w32_td.h"', 1).replace(b"\x1a", b"").decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    assert ws_eq((root / "windows.cpp").read_bytes(), expect), "not verbatim apart from routing"
    for tu in ["windows.cpp", "windowsstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_windows_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_windows_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
