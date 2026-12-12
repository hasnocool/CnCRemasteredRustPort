#!/usr/bin/env python3
"""Validate keyboard_w32_td extraction (TIBERIANDAWN/WIN32LIB/KEYBOARD.CPP). Idempotent.

Routing: the three includes become keyboard_w32_td.h, and any trailing DOS EOF
byte (0x1A) is removed, as tools/prepare_source.py does.
"""
import subprocess, sys
from pathlib import Path
from cnc_long import pin_long, ws_eq, without_preamble, clean_text
REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "keyboard_w32_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = ["WWKeyboardClass::WWKeyboardClass", "WWKeyboardClass::Buff_Get", "WWKeyboardClass::Check", "WWKeyboardClass::Get", "WWKeyboardClass::Put", "WWKeyboardClass::Put_Key_Message", "WWKeyboardClass::Message_Handler", "void Message_Loop(void)"]
def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "keyboard.cpp").read_text()
    assert '#include "keyboard_w32_td.h"' in cpp, "routing missing"
    assert '"keyboard.h"' not in cpp and '"timer.h"' not in cpp and '"mono.h"' not in cpp, "original headers survive"
    for m in MEMBERS: assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/WIN32LIB/KEYBOARD.CPP").read_bytes()
    expect = orig.replace(b'#include "keyboard.h"\n#include "timer.h"\n#include "mono.h"', b'#include "keyboard_w32_td.h"', 1).replace(b"\x1a", b"")
    # Pin-aware: regen's cnc_long pass rewrites keyboard.cpp in place, so
    # accept either the verbatim routing or its pinned form, ignoring the
    # prepended typedef preamble.
    pinned = pin_long(expect.decode("utf-8", "surrogateescape")).encode("utf-8", "surrogateescape")
    actual = clean_text(without_preamble((root / "keyboard.cpp").read_bytes()))
    assert any(ws_eq(actual, without_preamble(e)) for e in (expect, pinned)), "not verbatim apart from routing"
    for tu in ["keyboard.cpp", "keyboardstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_keyboard_w32_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:2000]}"
    print("prepare_keyboard_w32_td: ok")
    return 0
if __name__ == "__main__":
    raise SystemExit(main())
