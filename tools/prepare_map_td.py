#!/usr/bin/env python3
"""Prepare the ``map_td`` extraction for cpp2rust.

`TIBERIANDAWN/MAP.CPP` (1596 lines) includes `function.h`, the whole
object model. This script:

  * routes `function.h` at `map_td.h` in `map_td.cpp`;
  * drops the `gscreen.h` include from `map_td.h` in favour of
    `mapstub.h`, strips the shipped `virtual` keywords (the stub is
    de-virtualised), and appends the narrowed `DisplayClass`/
    `MouseClass` declarations from `DISPLAY.H`/`MOUSE.H` that `MAP.CPP`
    reaches through the global `Map`;
  * asserts the extracted files are byte-identical to the vendor files
    modulo exactly those transforms;
  * asserts both translation units compile to 0 errors, every member
    survived, and the pinned shipped constants hold.

Usage: prepare_map_td.py [extracted-dir]
"""
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "map_td"
VENDOR = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN"

MEMBERS = (
    "MapClass::One_Time", "MapClass::One_Time_Editor", "MapClass::Init_Clear",
    "MapClass::Alloc_Cells", "MapClass::Free_Cells", "MapClass::Init_Cells",
    "MapClass::Set_Map_Dimensions", "MapClass::Sight_From",
    "MapClass::Cell_Distance", "MapClass::In_Radar", "MapClass::Place_Down",
    "MapClass::Pick_Up", "MapClass::Overlap_Down", "MapClass::Overlap_Up",
    "MapClass::Overpass", "MapClass::Read_Binary", "MapClass::Read_Binary_File",
    "MapClass::Write_Binary", "MapClass::Logic", "MapClass::Cell_Region",
    "MapClass::Cell_Threat", "MapClass::Place_Random_Crate",
    "MapClass::Validate", "MapClass::Clean", "MapClass::Close_Object",
    "MapClass::Nearby_Location",
)

STUB_REQUIRED = (
    "class CellClass", "class ObjectClass", "class TechnoClass",
    "class AircraftClass", "class HouseClass", "class CrateClass",
    "class TemplateTypeClass", "class OverlayTypeClass",
    "class GScreenClass", "class LayerClass", "class VectorClass",
    "class CCFileClass", "class TerrainClass", "class OverlayClass",
    "Random_Pick", "Get_Icon_Set_Map", "Add_CRC", "MAP_CELL_TOTAL",
    "TEMPLATE_BRIDGE1", "ShareAllyVisibility", "GameToPlay",
)

DISPLAY_BLOCK = '/* Narrowed DISPLAY.H/MOUSE.H declarations reached by MAP.CPP: the\n** recorder surface only (see mapstub.h). */\nclass DisplayClass: public MapClass\n{\n\tpublic:\n\t\tCOORDINATE TacticalCoord;\n\t\tLEPTON TacLeptonWidth;\n\t\tLEPTON TacLeptonHeight;\n\t\tstatic LayerClass Layer[LAYER_COUNT];\n\t\tCELL ZoneCell;\n\t\tshort ZoneOffset;\n\t\tshort const *CursorSize;\n\t\tshort CursorShapeSave[256];\n\t\tbool ProximityCheck;\n\t\tObjectClass * PendingObjectPtr;\n\t\tObjectTypeClass const * PendingObject;\n\t\tHousesType PendingHouse;\n\t\tDisplayClass(void) : TacticalCoord(0), TacLeptonWidth(0), TacLeptonHeight(0), ZoneCell(0), ZoneOffset(0), CursorSize(0), ProximityCheck(false), PendingObjectPtr(0), PendingObject(0), PendingHouse(HOUSE_NONE) { for (int i = 0; i < 256; i++) CursorShapeSave[i] = 0; };\n\t\tDisplayClass(NoInitClass const & x) { (void)x; };\n\t\tbool Map_Cell(CELL cell, HouseClass *house, bool check_radar_spied = true, bool and_for_allies = true);\n\t\tbool Shroud_Cell(CELL cell, HouseClass *house);\n\t\tbool Jam_Cell(CELL cell, HouseClass *house);\n\t\tbool UnJam_Cell(CELL cell, HouseClass *house);\n\t\tvoid Constrained_Look(COORDINATE coord, LEPTON distance, HouseClass *house);\n};\nclass MouseClass: public DisplayClass\n{\n\tpublic:\n\t\tMouseClass(void) {};\n\t\tMouseClass(NoInitClass const & x) : DisplayClass(x) {};\n};\nextern MouseClass Map;\n'


def transform_cpp(text):
    assert text.count('#include "function.h"') == 1
    return text.replace('#include "function.h"', '#include "map_td.h"', 1)


def transform_header(text):
    old = '#include\t"gscreen.h"'
    assert text.count(old) == 1, "shipped gscreen include not found verbatim"
    text = text.replace(old, '#include "mapstub.h"', 1)
    n_virtual = text.count("virtual ")
    assert n_virtual == 10, "expected 10 shipped virtuals, found %d" % n_virtual
    text = text.replace("virtual ", "")
    assert text.rstrip().endswith("#endif")
    text = text.rstrip()[: -len("#endif")].rstrip() + "\n" + DISPLAY_BLOCK + "\n#endif\n"
    return text


def compile_unit(root, name):
    result = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I.", "-isystem",
         str(REPO / "cpp" / "win32shim"), "-c", name, "-o", "/dev/null"],
        cwd=root, capture_output=True, text=True)
    if result.returncode != 0:
        raise SystemExit("prepare_map_td: %s does not compile:\n%s" % (name, result.stderr[:4000]))


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_map_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    vendor_cpp = (VENDOR / "MAP.CPP").read_bytes()
    vendor_h = (VENDOR / "MAP.H").read_bytes()
    extracted_cpp = (root / "map_td.cpp").read_bytes()
    extracted_h = (root / "map_td.h").read_bytes()
    # cnc_long pin: vendor transforms pinned before compare (extracted already pinned by regen cnc_long pass).
    from cnc_long import pin_long
    if pin_long(transform_cpp(vendor_cpp.decode())).encode() != extracted_cpp:
        raise SystemExit("prepare_map_td: map_td.cpp differs from vendor MAP.CPP "
                         "beyond the function.h routing")
    if pin_long(transform_header(vendor_h.decode())).encode() != extracted_h:
        raise SystemExit("prepare_map_td: map_td.h differs from vendor MAP.H beyond "
                         "the include/virtual/appendage transforms")
    print("prepare_map_td: vendor bytes MAP.CPP=%d MAP.H=%d; extracted map_td.cpp=%d map_td.h=%d"
          % (len(vendor_cpp), len(vendor_h), len(extracted_cpp), len(extracted_h)))

    compile_unit(root, "map_td.cpp")
    compile_unit(root, "mapstub.cpp")

    cpp_text = (root / "map_td.cpp").read_text()
    for member in MEMBERS:
        if member not in cpp_text:
            raise SystemExit("prepare_map_td: member %r lost" % member)
    stub_text = (root / "mapstub.h").read_text()
    for name in STUB_REQUIRED:
        if name not in stub_text:
            raise SystemExit("prepare_map_td: stub lost %r" % name)
    for pinned in ("#define MAP_CELL_W 64", "#define MAP_CELL_H 64",
                   "TEMPLATE_NONE = 255", "OVERLAY_NONE = -1",
                   "SMUDGE_NONE = -1", "LAND_NONE = -1"):
        if pinned not in stub_text:
            raise SystemExit("prepare_map_td: pinned constant %r gone" % pinned)

    print("prepare_map_td: umbrellas routed; 0 errors, %d members and %d stub names verified"
          % (len(MEMBERS), len(STUB_REQUIRED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
