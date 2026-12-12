#!/usr/bin/env python3
"""Pin the Tiberian Dawn `RADAR.CPP` constants and assert the extraction
is still prepared (TD twin of `prepare_radar.py`).

Reads the shipped TD headers directly for the pinned values, then
asserts the extraction adaptations: the umbrella routed at
`radar_td.h`, `display.h` at `radarstub.h`, and the collapsed
`MapClass` stub present.
"""
import json
import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
TD = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN"


def require(text, pattern, what):
    if not re.search(pattern, text):
        print("MISSING: %s" % what, file=sys.stderr)
        raise SystemExit(1)


def write_bitfield_manifest(root):
    """Write bitfields.json from the module header for normalize.

    `RADAR.H` declares `RadarClass`'s flag members in two contiguous
    `unsigned` runs: six 1-bit flags plus `SpecialRadarFrame:3` and
    `RadarAnimFrame:6` (15 bits in the first word), then `IsZoomed:1` and
    `IsPlayerNames:1`. MSVC x86 packs each contiguous same-type run into
    ONE unsigned allocation unit, so each run shares a single 32-bit word.
    The translator lowers each flag to a full `u32`, inflating
    `RadarClass` (and its flattened copy in `MapClass`); the shared
    `normalize_cpp2rust.py --bitfields` pass lowers each run back to one
    `Bits_*` word with get_/set_ accessors (the cell/target/coord
    precedent), restoring the shipped layout. The Tiberian Dawn widths
    differ from Red Alert's (three runs, ten 1-bit flags); the variants
    are separate modules.

    `MapClass : public RadarClass` is emitted by the translator as a small
    stub struct and re-flattened by patch_radar_td_output.py, which copies
    the (now packed) RadarClass body into MapClass. The manifest therefore
    declares `pack_copies` with `copy_impls`: normalize rewrites MapClass
    impl-block sites to the same accessors, and the patch MUST add the
    packed fields + accessors to MapClass (its guards fail otherwise).
    The `Map_33_get_mut()` global accessor (named in
    patch_radar_td_output.py) is declared as a `call_returns` receiver.

    The manifest is scanned out of the module's own header (the same file
    the harness compiles), so a change to the shipped widths fails here
    rather than as a silently mis-sized radar.
    """
    sys.path.insert(0, str(REPO / "tools"))
    import scan_bitfields
    scanned = scan_bitfields.scan(root / "radar_td.h")
    want = ["IsToRedraw", "RadarCursorRedraw", "DoesRadarExist",
            "IsRadarActive", "IsRadarActivating", "IsRadarDeactivating",
            "SpecialRadarFrame", "RadarAnimFrame", "IsZoomed", "IsPlayerNames"]
    radar = [e for e in scanned
             if e.get("struct_name") == "RadarClass"
             and [f["name"] for f in e["fields"]] == want]
    if len(radar) != 1 or radar[0]["status"] != "ok":
        raise SystemExit(
            "prepare_radar_td: expected one ok RadarClass bitfield entry, "
            "got %s" % [(e.get("struct_name"), e["status"]) for e in radar])
    run_shapes = [[(f["name"], f["width"], f["offset"]) for f in r["fields"]]
                  for r in radar[0].get("runs", [])]
    if run_shapes != [
            [("IsToRedraw", 1, 0), ("RadarCursorRedraw", 1, 1),
             ("DoesRadarExist", 1, 2), ("IsRadarActive", 1, 3),
             ("IsRadarActivating", 1, 4), ("IsRadarDeactivating", 1, 5),
             ("SpecialRadarFrame", 3, 6), ("RadarAnimFrame", 6, 9)],
            [("IsZoomed", 1, 0), ("IsPlayerNames", 1, 1)]]:
        raise SystemExit(
            "prepare_radar_td: RadarClass flag widths moved: %s" % (run_shapes,))
    entry = dict(radar[0])
    entry["pack_copies"] = True
    header = (root / "radar_td.h").read_text()
    copies = re.findall(r"class\s+(\w+)\s*:\s*public\s+RadarClass\b", header)
    if copies:
        entry["copy_impls"] = copies
    patch_text = (REPO / "tools" / "patch_radar_td_output.py").read_text()
    acc = re.search(r"\b(\w+_get_mut)\(\)", patch_text)
    if acc:
        entry["call_returns"] = {acc.group(1): "RadarClass"}
    (root / "bitfields.json").write_text(json.dumps([entry], indent=2) + "\n")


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
    write_bitfield_manifest(root)
    print("prepare_radar_td: the TD constants are pinned and the extraction is prepared")


if __name__ == "__main__":
    main()
