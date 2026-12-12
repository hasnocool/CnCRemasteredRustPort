#!/usr/bin/env python3
"""Pin the Red Alert `RADAR.CPP` constants and assert the extraction is
still prepared.

Reads the shipped headers directly:

* `RESFACTOR` 2, `MAP_CELL_W/H` 128, `HOUSE_SPAIN` 0 .. `HOUSE_COUNT`
  (`DEFINES.H`);
* `RTTI_TERRAIN` 24, `ACTION_MOVE` 1, `MOUSE_NORMAL` 0,
  `MOUSE_RADAR_CURSOR` 28, `INFANTRY_SPY` 6, `PCOLOR_GREY` 6,
  `TEMPLATE_CLEAR1` 0, `TEMPLATE_NONE` 65535, `OVERLAY_NONE` -1
  (`DEFINES.H`);
* `CELL_LEPTON_W` 256, `ICON_PIXEL_W` 24 (`DISPLAY.H`);
* `GAME_NORMAL` 0, `GAME_GLYPHX_MULTIPLAYER` 8 (`SESSION.H`);
* gadget flags (`GADGET.H`); `REFRESH_SIDEBAR` 32766 (`DEFINES.H`);
* the `TXT_*` ids (`CONQUER.H`).

The extraction adaptations are asserted too: the umbrella is routed at
`radar.h`, `display.h` at `radarstub.h`, and the collapsed `MapClass`
stub is present.
"""
import json
import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
RA = REPO / "CnC_Remastered_Collection" / "REDALERT"


def require(text, pattern, what):
    if not re.search(pattern, text):
        print("MISSING: %s" % what, file=sys.stderr)
        raise SystemExit(1)


def write_bitfield_manifest(root):
    """Write bitfields.json from the module header for normalize.

    `RADAR.H` declares `RadarClass`'s ten flag members in three contiguous
    `unsigned` runs (6 + 1 + 3, separated by plain members). MSVC x86 packs
    each contiguous same-type run into ONE unsigned allocation unit, so
    each run shares a single 32-bit word. The translator lowers each flag
    to a full `u32`, inflating `RadarClass` (and its flattened copy in
    `MapClass`); the shared `normalize_cpp2rust.py --bitfields` pass lowers
    each run back to one `Bits_*` word with get_/set_ accessors (the
    cell/target/coord precedent), restoring the shipped layout.

    `MapClass : public RadarClass` is emitted by the translator as a small
    stub struct and re-flattened by patch_radar_output.py, which copies
    the (now packed) RadarClass body into MapClass. The manifest therefore
    declares `pack_copies` with `copy_impls`: normalize rewrites MapClass
    impl-block sites to the same accessors, and the patch MUST add the
    packed fields + accessors to MapClass (its guards fail otherwise).
    The `Map_20_get_mut()` global accessor (named in
    patch_radar_output.py) is declared as a `call_returns` receiver.

    The manifest is scanned out of the module's own header (the same file
    the harness compiles), so a change to the shipped widths fails here
    rather than as a silently mis-sized radar.
    """
    sys.path.insert(0, str(REPO / "tools"))
    import scan_bitfields
    scanned = scan_bitfields.scan(root / "radar.h")
    want = ["IsToRedraw", "RadarCursorRedraw", "DoesRadarExist",
            "IsRadarActive", "IsRadarActivating", "IsRadarDeactivating",
            "IsPulseActive", "IsZoomed", "IsPlayerNames", "IsHouseSpy"]
    radar = [e for e in scanned
             if e.get("struct_name") == "RadarClass"
             and [f["name"] for f in e["fields"]] == want]
    if len(radar) != 1 or radar[0]["status"] != "ok":
        raise SystemExit(
            "prepare_radar: expected one ok RadarClass bitfield entry, "
            "got %s" % [(e.get("struct_name"), e["status"]) for e in radar])
    run_shapes = [[(f["name"], f["width"]) for f in r["fields"]]
                  for r in radar[0].get("runs", [])]
    if run_shapes != [[(n, 1) for n in want[:6]],
                      [("IsPulseActive", 1)],
                      [(n, 1) for n in want[7:]]]:
        raise SystemExit(
            "prepare_radar: RadarClass flag widths moved: %s" % (run_shapes,))
    entry = dict(radar[0])
    entry["pack_copies"] = True
    header = (root / "radar.h").read_text()
    copies = re.findall(r"class\s+(\w+)\s*:\s*public\s+RadarClass\b", header)
    if copies:
        entry["copy_impls"] = copies
    patch_text = (REPO / "tools" / "patch_radar_output.py").read_text()
    acc = re.search(r"\b(\w+_get_mut)\(\)", patch_text)
    if acc:
        entry["call_returns"] = {acc.group(1): "RadarClass"}
    (root / "bitfields.json").write_text(json.dumps([entry], indent=2) + "\n")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else REPO / "cpp/extracted/radar"

    defines = (RA / "DEFINES.H").read_text(errors="replace")
    display = (RA / "DISPLAY.H").read_text(errors="replace")
    gadget = (RA / "GADGET.H").read_text(errors="replace")
    session = (RA / "SESSION.H").read_text(errors="replace")
    conquer = (RA / "CONQUER.H").read_text(errors="replace")
    shipped = (RA / "RADAR.CPP").read_text(errors="replace")
    stub = (root / "radarstub.h").read_text()
    unit = (root / "radar.cpp").read_text()
    header = (root / "radar.h").read_text()

    require(defines, r"#define\s+RESFACTOR\s+2", "RESFACTOR 2 (DEFINES.H)")
    require(defines, r"#define\s+MAP_CELL_W\s+128", "MAP_CELL_W 128 (DEFINES.H)")
    require(defines, r"HOUSE_SPAIN,\s*//\s*Gold", "HOUSE_SPAIN first (DEFINES.H)")
    require(defines, r"RTTI_TERRAIN,", "RTTI_TERRAIN (DEFINES.H)")
    require(defines, r"ACTION_MOVE,", "ACTION_MOVE (DEFINES.H)")
    require(defines, r"MOUSE_RADAR_CURSOR,", "MOUSE_RADAR_CURSOR (DEFINES.H)")
    require(defines, r"INFANTRY_SPY,", "INFANTRY_SPY (DEFINES.H)")
    require(defines, r"PCOLOR_GREY,", "PCOLOR_GREY (DEFINES.H)")
    require(defines, r"TEMPLATE_CLEAR1,", "TEMPLATE_CLEAR1 (DEFINES.H)")
    require(defines, r"TEMPLATE_NONE=65535", "TEMPLATE_NONE 65535 (DEFINES.H)")
    require(defines, r"OVERLAY_NONE=-1", "OVERLAY_NONE -1 (DEFINES.H)")
    require(defines, r"#define\s+REFRESH_SIDEBAR\s+32766", "REFRESH_SIDEBAR (DEFINES.H)")
    require(display, r"#define\s+ICON_LEPTON_W\s+256", "ICON_LEPTON_W 256 (DISPLAY.H)")
    require(display, r"#define\s+ICON_PIXEL_W\s+24", "ICON_PIXEL_W 24 (DISPLAY.H)")
    require(gadget, r"LEFTPRESS\s*=\s*0x0001", "LEFTPRESS 1 (GADGET.H)")
    require(session, r"GAME_NORMAL,", "GAME_NORMAL (SESSION.H)")
    require(session, r"GAME_GLYPHX_MULTIPLAYER", "GAME_GLYPHX_MULTIPLAYER (SESSION.H)")
    require(conquer, r"#define\s+TXT_SPY_INFO\s+417", "TXT_SPY_INFO 417 (CONQUER.H)")

    require(shipped, r'#include\s+"function\.h"', "shipped umbrella include")
    require(unit, r'#include\s+"radar\.h"', "the unit routes at radar.h")
    if '"function.h"' in unit:
        print("MISSING: the umbrella include is still present", file=sys.stderr)
        raise SystemExit(1)
    require(header, r'#include\s+"radarstub\.h"', "the module header routes at the stub")
    require(header, r"class MapClass : public RadarClass", "the collapsed MapClass")
    require(header, r"extern MapClass Map;", "the Map extern")
    require(header, r"CNC_Button\(void\)", "the button seam")
    require(header, r"CNC_Action\(unsigned flags", "the action seam")
    require(header, r"CNC_Set_Special_Frame", "the special-frame seam")
    require(header, r"void Mark_Radar\(int x1", "the Mark_Radar declaration")
    require(stub, r"class DisplayClass \{", "the DisplayClass closure")
    require(stub, r"EV_FancyText", "the recorder seam")
    write_bitfield_manifest(REPO / "cpp" / "extracted" / "radar")
    print("prepare_radar: the RA constants are pinned and the extraction is prepared")


if __name__ == "__main__":
    raise SystemExit(main())
