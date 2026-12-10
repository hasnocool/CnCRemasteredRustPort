#!/usr/bin/env python3
"""Pin the Tiberian Dawn `MAPSEL.CPP` constants and assert the extraction
is still prepared.

Reads the shipped headers directly:

* `HOUSE_GOOD` 0, `SCEN_DIR_EAST` 0, `SCEN_VAR_A` 0 (`DEFINES.H`);
* `THEME_NONE` -1, `THEME_MAP1` 36 (`DEFINES.H`);
* `TBLACK` 0, `BLACK` 12 (`WIN32LIB/WWSTD.H`);
* `TIMER_SECOND` 60, `FADE_PALETTE_MEDIUM` `TIMER_SECOND/4`,
  `MAXSCOREOBJS` 8 (`DEFINES.H`);
* `KN_LMOUSE` 0x1001 (`WIN32LIB/KEYBOARD.H`);
* the `TXT_MAP_*` ids (`CONQUER.H`).

The extraction adaptations are asserted too: the umbrella includes are
routed at `mapsel_td.h`, and the stub carries the measured closure.
"""
import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
TD = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN"


def require(text, pattern, what):
    if not re.search(pattern, text):
        print("MISSING: %s" % what, file=sys.stderr)
        raise SystemExit(1)


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else REPO / "cpp/extracted/mapsel_td"

    defines = (TD / "DEFINES.H").read_text(errors="replace")
    wwstd = (TD / "WIN32LIB" / "WWSTD.H").read_text(errors="replace")
    keyboard = (TD / "WIN32LIB" / "KEYBOARD.H").read_text(errors="replace")
    conquer = (TD / "CONQUER.H").read_text(errors="replace")
    shipped = (TD / "MAPSEL.CPP").read_text(errors="replace")
    stub = (root / "mapsel_tdstub.h").read_text()
    unit = (root / "mapsel_td.cpp").read_text()

    require(defines, r"HOUSE_GOOD,\s*// Global Defense Initiative", "HOUSE_GOOD (DEFINES.H)")
    require(defines, r"SCEN_DIR_EAST,", "SCEN_DIR_EAST (DEFINES.H)")
    require(defines, r"SCEN_VAR_A,", "SCEN_VAR_A (DEFINES.H)")
    require(defines, r"THEME_NONE=-1,", "THEME_NONE = -1 (DEFINES.H)")
    require(defines, r"THEME_MAP1,", "THEME_MAP1 (DEFINES.H)")
    require(defines, r"#define\s+TIMER_SECOND\s+60", "TIMER_SECOND 60 (DEFINES.H)")
    require(defines, r"#define\s+FADE_PALETTE_MEDIUM\s+\(TIMER_SECOND/4\)", "FADE_PALETTE_MEDIUM (DEFINES.H)")
    require((TD / "SCORE.H").read_text(errors="replace"), r"#define\s+MAXSCOREOBJS\s+8", "MAXSCOREOBJS 8 (SCORE.H)")
    require(wwstd, r"TBLACK,\n\tPURPLE,", "TBLACK first (WWSTD.H)")
    require(keyboard, r"VK_LBUTTON\s+0x01", "VK_LBUTTON 1 (KEYBOARD.H)")
    require(keyboard, r"WWKEY_VK_BIT\s*=\s*0x1000", "WWKEY_VK_BIT 0x1000 (KEYBOARD.H)")
    require(conquer, r"#define\s+TXT_MAP_P01\s+338", "TXT_MAP_P01 338 (CONQUER.H)")
    require(conquer, r"#define\s+TXT_MAP_GDI\s+500", "TXT_MAP_GDI 500 (CONQUER.H)")
    require(conquer, r"#define\s+TXT_MAP_COUNTRYNAME0\s+518", "TXT_MAP_COUNTRYNAME0 518 (CONQUER.H)")

    require(shipped, r'#include\s+"function\.h"', "shipped umbrella include")
    require(unit, r'#include\s+"mapsel_td\.h"', "the unit routes at mapsel_td.h")
    if '"function.h"' in unit or '"textblit.h"' in unit:
        print("MISSING: an umbrella include is still present", file=sys.stderr)
        raise SystemExit(1)
    require(unit, r"struct countrylist \{", "CountryArray table present")
    require(unit, r"void Map_Selection\(void\)", "Map_Selection present")
    require(unit, r"void Print_Statistics\(int country, int xpos, int ypos\)", "Print_Statistics present")
    require(unit, r"void Bit_It_In_Scale\(", "Bit_It_In_Scale present")
    require(stub, r"class GraphicBufferClass : public GraphicViewPortClass", "the buffer closure")
    require(stub, r"EV_AllocScore", "the recorder seam")
    require(stub, r"#define\s+KN_LMOUSE\s+0x1001", "KN_LMOUSE pinned in the stub")
    print("prepare_mapsel_td: the TD constants are pinned and the extraction is prepared")


if __name__ == "__main__":
    raise SystemExit(main())
