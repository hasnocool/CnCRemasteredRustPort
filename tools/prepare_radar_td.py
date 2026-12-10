#!/usr/bin/env python3
"""Pin the Tiberian Dawn `RADAR.CPP` constants and assert the extraction
is still prepared (TD twin of `prepare_radar.py`).

Reads the shipped TD headers directly for the pinned values, then
asserts the extraction adaptations: the umbrella routed at
`radar_td.h`, `display.h` at `radarstub.h`, and the collapsed
`MapClass` stub present.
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
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else REPO / "cpp/extracted/radar_td"

    defines = (TD / "DEFINES.H").read_text(errors="replace")
    conquer = (TD / "CONQUER.H").read_text(errors="replace")
    shipped = (TD / "RADAR.CPP").read_text(errors="replace")
    stub = (root / "radarstub.h").read_text()
    unit = (root / "radar_td.cpp").read_text()
    header = (root / "radar_td.h").read_text()

    require(defines, r"#define\s+MAP_CELL_W\s+\(1<<MAP_CELL_MAX_X_BITS\)", "MAP_CELL_W 64 (DEFINES.H)")
    require(defines, r"#define\s+MAP_CELL_MAX_X_BITS\s+6", "MAP_CELL_MAX_X_BITS 6 (DEFINES.H)")
    require(defines, r"TEMPLATE_NONE=255", "TEMPLATE_NONE 255 (DEFINES.H)")
    require(defines, r"OVERLAY_NONE=-1", "OVERLAY_NONE -1 (DEFINES.H)")
    require(defines, r"GAME_GLYPHX_MULTIPLAYER", "GAME_GLYPHX_MULTIPLAYER (DEFINES.H)")
    require(defines, r"MOUSE_RADAR_CURSOR,", "MOUSE_RADAR_CURSOR (DEFINES.H)")
    require(conquer, r"#define\s+TXT_NAME_COLON\s+327", "TXT_NAME_COLON 327 (CONQUER.H)")
    require(conquer, r"#define\s+TXT_KILLS_COLON\s+641", "TXT_KILLS_COLON 641 (CONQUER.H)")

    require(shipped, r'#include\s+"function\.h"', "shipped umbrella include")
    require(unit, r'#include\s+"radar_td\.h"', "the unit routes at radar_td.h")
    if '"function.h"' in unit:
        print("MISSING: the umbrella include is still present", file=sys.stderr)
        raise SystemExit(1)
    require(header, r'#include\s+"radarstub\.h"', "the module header routes at the stub")
    require(header, r"class MapClass : public RadarClass", "the collapsed MapClass")
    require(header, r"extern MapClass Map;", "the Map extern")
    require(header, r"int Get_Tab_Height\(void\)", "the tab-height seam")
    require(header, r"void Mouse_Left_Up\(bool shadow", "the TD mouse seam")
    require(stub, r"class DisplayClass \{", "the DisplayClass closure")
    require(stub, r"EV_FancyText", "the recorder seam")
    require(stub, r"#define MAP_CELL_W 64", "TD 64-wide map in the stub")
    print("prepare_radar_td: the TD constants are pinned and the extraction is prepared")


if __name__ == "__main__":
    main()
