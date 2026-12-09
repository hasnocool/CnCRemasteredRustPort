#!/usr/bin/env python3
"""Pin the Tiberian Dawn `GScreenClass` constants and assert the extraction is
still prepared.

Reads the shipped headers directly:

* `THEATER_NONE` is -1 (`DEFINES.H:1988`);
* `ICON_PIXEL_W` is 24 (`DISPLAY.H:42`);
* `LEFTPRESS` 1, `LEFTRELEASE` 4, `RIGHTPRESS` 0x10 (`GADGET.H:100-104`);
* `KN_NONE` 0 and `KN_BUTTON` 0x8000 (`WIN32LIB/KEYBOARD.H:530,44,655`).

The extraction adaptations are asserted too: the module header routes at the
stub, the unused pure mouse/save-load hooks are gone, and the two empty virtual
bodies (`AI`, `Draw_It`) carry the recorder seam.
"""
import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
TD = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN"


def require(text, pattern, what):
    found = re.search(pattern, text)
    if not found:
        print("MISSING: %s" % what, file=sys.stderr)
        raise SystemExit(1)
    return found


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else REPO / "cpp/extracted/gscreen_td"

    defines = (TD / "DEFINES.H").read_text(errors="replace")
    display = (TD / "DISPLAY.H").read_text(errors="replace")
    gadget = (TD / "GADGET.H").read_text(errors="replace")
    keyboard = (TD / "WIN32LIB" / "KEYBOARD.H").read_text(errors="replace")
    header = (root / "gscreen.h").read_text()

    require(defines, r"THEATER_NONE\s*=\s*-1", "THEATER_NONE = -1 (DEFINES.H:1988)")
    require(display, r"#define\s+ICON_PIXEL_W\s+24", "ICON_PIXEL_W = 24 (DISPLAY.H:42)")
    require(gadget, r"LEFTPRESS\s*=\s*0x0001", "LEFTPRESS = 0x0001")
    require(gadget, r"LEFTRELEASE\s*=\s*0x0004", "LEFTRELEASE = 0x0004")
    require(gadget, r"RIGHTPRESS\s*=\s*0x0010", "RIGHTPRESS = 0x0010")
    require(keyboard, r"KN_NONE\s*=\s*0", "KN_NONE = 0")
    require(keyboard, r"WWKEY_BTN_BIT\s*=\s*0x8000", "WWKEY_BTN_BIT = 0x8000")
    require(keyboard, r"KN_BUTTON\s*=\s*WWKEY_BTN_BIT", "KN_BUTTON = WWKEY_BTN_BIT")

    require(header, r'#include "gscreenstub\.h"',
            "the module header routes at the stub")
    if "Set_Default_Mouse" in header or "Code_Pointers" in header:
        print("MISSING: the unused pure hooks are still declared", file=sys.stderr)
        raise SystemExit(1)
    require(header, r"AI\(KeyNumType & key, int, int\) \{ CNC_Record_AI",
            "AI records the dispatch")
    require(header, r"Draw_It\(bool forced =false\) \{ CNC_Record_DrawIt",
            "Draw_It records the redraw request")

    stub = (root / "gscreenstub.h").read_text()
    require(stub, r"class GraphicBufferClass : public GraphicViewPortClass",
            "the buffer/viewport closure")
    require(stub, r"GadgetClass & Add_Tail\(GadgetClass & object\)",
            "the flattened LinkClass Add_Tail")
    print("prepare_gscreen_td: the TD constants are pinned and the extraction is prepared")


if __name__ == "__main__":
    raise SystemExit(main())
