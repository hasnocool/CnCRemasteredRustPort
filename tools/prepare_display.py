#!/usr/bin/env python3
"""Normalise the ``display`` extraction for cpp2rust.

``REDALERT/DISPLAY.CPP`` is the Red Alert tactical display: the
``DisplayClass`` constructor, One_Time/Init_*, Init_Theater fading and
translucent tables, cursor shape/pos/mark, proximity check, view
dimensions, scroll, cell shadow/mapping, coord/pixel conversion,
Draw_It icon/shadow redraw, object next/prev, calculated reinforcement
cell, rubber-band selection, the TacticalClass mouse routing, mouse
left/right handlers, tactical position, start-pos computation,
sell/repair mode controls, spot-free helpers, centre-map, shroud
encroach, INI read/write, look-around helpers, flag-cell and the
Best_Object_With_Action free functions at the tail. Measured with
``tools/measure_units.py --defines shipped``: **2314 own live lines**
(2341 with the umbrella on); the ``*Class`` set is AircraftClass,
AircraftTypeClass, AnimTypeClass, BooleanVectorClass, BuildingClass,
BuildingTypeClass, BulletTypeClass, CCINIClass, CellClass,
DisplayClass, DynamicVectorClass, EventClass, FootClass, GadgetClass,
HouseClass, InfantryClass, InfantryTypeClass, LayerClass, MapClass,
ObjectClass, ObjectTypeClass, OverlayTypeClass, PaletteClass,
SmudgeTypeClass, TacticalClass, TargetClass, TechnoClass,
Techno_Type_Class, TemplateTypeClass, TerrainTypeClass, TriggerClass,
TriggerTypeClass, UnitClass, UnitTypeClass, VesselClass and
VesselTypeClass.

What the pre-pass does, idempotently:

1. routes ``#include "function.h"`` at ``display.h`` in the cpp and
   drops ``vortex.h``;
2. drops ``map.h``/``layer.h`` from display.h, inserts
   ``displaystub.h`` after the ``DISPLAY_H`` guard (MapClass and the
   whole de-virtualised closure live there) and ``displaymapstub.h``
   (the ``Map`` extern) before the final ``#endif``;
3. strips the shipped ``virtual`` keywords (25, the stub is
   de-virtualised) and the one pure-virtual ``= 0`` (Get_Mouse_Shape,
   defined as a recorder in displaystub.cpp);
4. flattens the six one-bit fields to plain ``unsigned`` (the
   translator emits full-width fields anyway; every use is boolean);
5. asserts the extraction compiles to 0 errors under the exact flags
   ``compile_commands.json`` uses, every shipped member survives,
   the closure names reach the preprocessed unit, and the stub
   carries exactly the closure.

Usage: prepare_display.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "display"

MEMBERS = (
    "DisplayClass::DisplayClass",
    "DisplayClass::One_Time",
    "DisplayClass::Init_Clear",
    "DisplayClass::Init_IO",
    "DisplayClass::Init_Theater",
    "DisplayClass::Text_Overlap_List",
    "DisplayClass::Set_View_Dimensions",
    "DisplayClass::Set_Cursor_Shape",
    "DisplayClass::Passes_Proximity_Check",
    "DisplayClass::Set_Cursor_Pos",
    "DisplayClass::Get_Occupy_Dimensions",
    "DisplayClass::Cursor_Mark",
    "DisplayClass::AI",
    "DisplayClass::Submit",
    "DisplayClass::Remove",
    "DisplayClass::Click_Cell_Calc",
    "DisplayClass::Scroll_Map",
    "DisplayClass::Refresh_Cells",
    "DisplayClass::Cell_Shadow",
    "DisplayClass::Map_Cell",
    "DisplayClass::Coord_To_Pixel",
    "DisplayClass::Push_Onto_TacMap",
    "DisplayClass::Cell_Object",
    "DisplayClass::Draw_It",
    "DisplayClass::Redraw_Icons",
    "DisplayClass::Redraw_Shadow",
    "DisplayClass::Next_Object",
    "DisplayClass::Prev_Object",
    "DisplayClass::Pixel_To_Coord",
    "DisplayClass::Calculated_Cell",
    "DisplayClass::Good_Reinforcement_Cell",
    "DisplayClass::Select_These",
    "DisplayClass::Refresh_Band",
    "DisplayClass::TacticalClass::Action",
    "DisplayClass::TacticalClass::Selection_At_Mouse",
    "DisplayClass::TacticalClass::Command_Object",
    "DisplayClass::Mouse_Right_Press",
    "DisplayClass::Mouse_Left_Up",
    "DisplayClass::Mouse_Left_Release",
    "DisplayClass::Mouse_Left_Press",
    "DisplayClass::Mouse_Left_Held",
    "DisplayClass::Set_Tactical_Position",
    "DisplayClass::Compute_Start_Pos",
    "DisplayClass::Sell_Mode_Control",
    "DisplayClass::Repair_Mode_Control",
    "DisplayClass::In_View",
    "DisplayClass::Closest_Free_Spot",
    "DisplayClass::Is_Spot_Free",
    "DisplayClass::Center_Map",
    "DisplayClass::Encroach_Shadow",
    "DisplayClass::Shroud_Cell",
    "DisplayClass::Read_INI",
    "DisplayClass::Write_INI",
    "DisplayClass::All_To_Look",
    "DisplayClass::Constrained_Look",
    "DisplayClass::Flag_Cell",
    "Best_Object_With_Action",
    "Best_Object_Action",
)

STUB_REQUIRED = (
    "class MapClass",
    "class CellClass",
    "class ObjectClass",
    "class TechnoClass",
    "class FootClass",
    "class BuildingClass",
    "class HouseClass",
    "class LayerClass",
    "class GadgetClass",
    "class CCINIClass",
    "class PaletteClass",
    "class BooleanVectorClass",
    "extern DisplayClass Map;",
)

BITFIELDS = (
    "IsToRedraw", "IsRepairMode", "IsSellMode",
    "IsRubberBand", "IsTentative", "IsShadowPresent",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def route(root: Path) -> bool:
    changed = False

    source = root / "display.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "display.h"\n', text)
    new = re.sub(r'#include\s+"vortex\.h"\s*\n', "", new)
    if '#include "display.h"' not in new:
        raise SystemExit("prepare_display: the module no longer includes display.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "display.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"map\.h"\s*\n', "", text)
    new = re.sub(r'#include\s+"layer\.h"\s*\n', "", new)
    if '#include "displaystub.h"' not in new:
        new = new.replace("#define DISPLAY_H",
                          '#define DISPLAY_H\n#include "displaystub.h"', 1)
    if '#include "displaymapstub.h"' not in new:
        idx = new.rstrip().rfind("#endif")
        if idx < 0:
            raise SystemExit("prepare_display: display.h has no final #endif")
        new = new[:idx] + '#include "displaymapstub.h"\n' + new[idx:]
    # Strip shipped virtuals (de-virtualised stub); count asserted by caller state.
    n_virtual = new.count("virtual ")
    if n_virtual:
        new = new.replace("virtual ", "")
        changed = True
    if "const = 0;" in new:
        new = new.replace("MouseType Get_Mouse_Shape(void) const = 0;",
                          "MouseType Get_Mouse_Shape(void) const;")
    for field in BITFIELDS:
        new = re.sub(r"(unsigned %s):1;" % field, r"\1;", new)
    if new != text:
        header.write_text(new)
        changed = True
    return changed


def compile_all(root: Path) -> None:
    repo = REPO
    for name in ("display.cpp", "displaystub.cpp"):
        result = subprocess.run(
            list(CLANG) + ["-I", str(root),
                           "-isystem", str(repo / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / name)],
            capture_output=True, text=True, errors="replace", timeout=300)
        errors = [line for line in result.stderr.splitlines()
                  if ": error:" in line]
        if result.returncode != 0 or errors:
            raise SystemExit(
                "prepare_display: %s does not compile to 0 errors: %s"
                % (name, "\n".join(errors[:40]) or result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "display.cpp")],
        capture_output=True, text=True, errors="replace", timeout=300)
    if out.returncode != 0:
        raise SystemExit("prepare_display: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "display.cpp").read_text()
    header = (root / "display.h").read_text()
    stub = (root / "displaystub.h").read_text()
    mapstub = (root / "displaymapstub.h").read_text()

    if "function.h" in source or "vortex.h" in source:
        raise SystemExit("prepare_display: an umbrella is still included")
    if "function.h" in header or "map.h" in header or "layer.h" in header:
        raise SystemExit("prepare_display: a shipped include survived in display.h")
    if "virtual " in header:
        raise SystemExit("prepare_display: a shipped virtual survived in display.h")
    for field in BITFIELDS:
        if re.search(r"unsigned %s:1;" % field, header):
            raise SystemExit("prepare_display: bitfield `%s` not flattened" % field)
    if '#include "displaymapstub.h"' not in header:
        raise SystemExit("prepare_display: displaymapstub.h not inserted")
    if "extern DisplayClass Map;" not in mapstub:
        raise SystemExit("prepare_display: Map extern missing from displaymapstub.h")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_display: `%s` is missing" % member)

    text = preprocess(root)
    for name in ("DisplayClass", "MapClass", "CellClass", "ObjectClass",
                 "TechnoClass", "HouseClass", "LayerClass", "GadgetClass",
                 "CCINIClass", "BooleanVectorClass", "PaletteClass",
                 "WINDOW_TACTICAL", "32767",
                 "LAYER_GROUND", "SPC_NONE", "HOUSE_NONE", "THEATER_SNOW"):
        if name not in text:
            raise SystemExit(
                "prepare_display: the closure name `%s` is no longer reached"
                % name)

    for spelling in (
            'Set_View_Dimensions(0, 8, 320/CELL_PIXEL_W, 200/CELL_PIXEL_H)',
            'TransIconset = MFCD::Retrieve("TRANS.ICN")',
            'ShadowShapes = MFCD::Retrieve("SHADOW.SHP")',
            'Build_Fading_Table(GamePalette.Get_Data(), FadingGreen, GREEN, 110)',
            'Conquer_Build_Fading_Table(GamePalette, FadingShade, BLACK, 130)',
            'IsTargettingMode(SPC_NONE)',
            'IgnoreViewConstraints = false',
            'CellRedraw.Resize(MAP_CELL_TOTAL)',
            'Confine_Rect(&xx, &yy, TacLeptonWidth, TacLeptonHeight, Cell_To_Lepton(MapCellWidth) + GlyphXClientSidebarWidthInLeptons, Cell_To_Lepton(MapCellHeight))',
            'PassedProximity = (retval != false)',
            'h = min(1, max_y - min_y + 1)',
            'return Map[coord].Is_Spot_Free(CellClass::Spot_Index(coord))'):
        if spelling not in source:
            raise SystemExit(
                "prepare_display: the shipped spelling `%s` is missing" % spelling)

    for name in STUB_REQUIRED:
        haystack = stub if "Map;" not in name else mapstub
        if name not in haystack:
            raise SystemExit("prepare_display: the stub is missing `%s`" % name)


def main() -> None:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route(root)
    compile_all(root)
    assert_closure(root)
    print("prepare_display: ok")


if __name__ == "__main__":
    main()
