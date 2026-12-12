#!/usr/bin/env python3
"""Prepare the ``map`` extraction for cpp2rust.

`REDALERT/MAP.CPP` (2294 lines, 980 own live lines measured with
`tools/measure_units.py --defines shipped`) includes `function.h`, the
whole object model. This script:

  * routes `function.h` at `map.h` in `map.cpp`;
  * drops the `gscreen.h`/`crate.h` includes from `map.h` in favour of
    `mapstub.h`, strips the shipped `virtual` keywords (the stub is
    de-virtualised), and appends the narrowed `DisplayClass`/
    `MouseClass` declarations from `DISPLAY.H`/`MOUSE.H` that `MAP.CPP`
    reaches through the global `Map`;
  * asserts the extracted files are byte-identical to the vendor files
    modulo exactly those transforms;
  * asserts both translation units compile to 0 errors, every member
    survived, and the pinned shipped constants hold.

Usage: prepare_map.py [extracted-dir]
"""
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "map"
VENDOR = REPO / "CnC_Remastered_Collection" / "REDALERT"

MEMBERS = (
    "MapClass::One_Time", "MapClass::Init_Clear", "MapClass::Alloc_Cells",
    "MapClass::Free_Cells", "MapClass::Init_Cells",
    "MapClass::Set_Map_Dimensions", "MapClass::Sight_From",
    "MapClass::Shroud_From", "MapClass::Jam_From", "MapClass::UnJam_From",
    "MapClass::In_Radar", "MapClass::Place_Down", "MapClass::Pick_Up",
    "MapClass::Overlap_Down", "MapClass::Overlap_Up", "MapClass::Overpass",
    "MapClass::Write_Binary", "MapClass::Read_Binary", "MapClass::Logic",
    "MapClass::Cell_Region", "MapClass::Cell_Threat",
    "MapClass::Place_Random_Crate", "MapClass::Remove_Crate",
    "MapClass::Validate", "MapClass::Close_Object", "MapClass::Zone_Reset",
    "MapClass::Zone_Span", "MapClass::Nearby_Location",
    "MapClass::Base_Region", "MapClass::Destroy_Bridge_At",
    "MapClass::Detach(TARGET target", "MapClass::Intact_Bridge_Count",
    "MapClass::Pick_Random_Location", "MapClass::Shroud_The_Map(HouseClass",
)

STUB_REQUIRED = (
    "class CellClass", "class ObjectClass", "class TechnoClass",
    "class AircraftClass", "class HouseClass", "class CrateClass",
    "class TemplateTypeClass", "class OverlayTypeClass",
    "class GScreenClass", "class LayerClass", "class VectorClass",
    "Random_Pick", "Detach_This_From_All", "On_Update_Map_Cell",
    "Get_Icon_Set_Map", "MAP_CELL_TOTAL", "TEMPLATE_BRIDGE_1A",
    "MZONEF_ALL", "REFRESH_EOL",
)

DISPLAY_BLOCK = '''
/* Narrowed DISPLAY.H/MOUSE.H declarations reached by MAP.CPP: the
** recorder surface only (see mapstub.h). */
class DisplayClass: public MapClass
{
	public:
		COORDINATE TacticalCoord;
		LEPTON TacLeptonWidth;
		LEPTON TacLeptonHeight;
		static LayerClass Layer[LAYER_COUNT];
		CELL ZoneCell;
		short ZoneOffset;
		short const *CursorSize;
		short CursorShapeSave[256];
		bool ProximityCheck;
		ObjectClass * PendingObjectPtr;
		ObjectTypeClass const * PendingObject;
		HousesType PendingHouse;
		DisplayClass(void) : TacticalCoord(0), TacLeptonWidth(0), TacLeptonHeight(0), ZoneCell(0), ZoneOffset(0), CursorSize(0), ProximityCheck(false), PendingObjectPtr(0), PendingObject(0), PendingHouse(HOUSE_NONE) { for (int i = 0; i < 256; i++) CursorShapeSave[i] = 0; };
		DisplayClass(NoInitClass const & x) : MapClass(x) { (void)x; };
		bool Map_Cell(CELL cell, HouseClass *house, bool check_radar_spied = true, bool and_for_allies = true);
		bool Shroud_Cell(CELL cell, HouseClass *house);
		bool Jam_Cell(CELL cell, HouseClass *house);
		bool UnJam_Cell(CELL cell, HouseClass *house);
		void Constrained_Look(COORDINATE coord, LEPTON distance, HouseClass *house);
};
class MouseClass: public DisplayClass
{
	public:
		MouseClass(void) {};
		MouseClass(NoInitClass const & x) : DisplayClass(x) {};
};
extern MouseClass Map;

#endif'''


def transform_cpp(text):
    assert text.count('#include "function.h"') == 1
    return text.replace('#include "function.h"', '#include "map.h"', 1)


def transform_header(text):
    old = '#include\t"gscreen.h"\n#include\t"crate.h"'
    assert text.count(old) == 1, "shipped include pair not found verbatim"
    text = text.replace(old, '#include "mapstub.h"', 1)
    n_virtual = text.count("virtual ")
    assert n_virtual == 10, "expected 10 shipped virtuals, found %d" % n_virtual
    text = text.replace("virtual ", "")
    assert text.rstrip().endswith("#endif")
    text = text.rstrip()[: -len("#endif")] + DISPLAY_BLOCK + "\n"
    return text


def compile_unit(root, name):
    result = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I.", "-isystem",
         str(REPO / "cpp" / "win32shim"), "-c", name, "-o", "/dev/null"],
        cwd=root, capture_output=True, text=True)
    if result.returncode != 0:
        raise SystemExit("prepare_map: %s does not compile:\n%s" % (name, result.stderr[:4000]))


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_map: %s is not a directory" % root, file=sys.stderr)
        return 1
    from cnc_long import pin_long, pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)

    # Byte-exactness against the vendor tree modulo the transforms above.
    vendor_cpp = (VENDOR / "MAP.CPP").read_bytes()
    vendor_h = (VENDOR / "MAP.H").read_bytes()
    extracted_cpp = (root / "map.cpp").read_bytes()
    extracted_h = (root / "map.h").read_bytes()
    if pin_long(transform_cpp(vendor_cpp.decode("utf-8", "surrogateescape"))).encode("utf-8", "surrogateescape") != extracted_cpp:
        raise SystemExit("prepare_map: map.cpp differs from vendor MAP.CPP "
                         "beyond the function.h routing")
    if pin_long(transform_header(vendor_h.decode("utf-8", "surrogateescape"))).encode("utf-8", "surrogateescape") != extracted_h:
        raise SystemExit("prepare_map: map.h differs from vendor MAP.H beyond "
                         "the include/virtual/appendage transforms")
    print("prepare_map: vendor bytes MAP.CPP=%d MAP.H=%d; extracted map.cpp=%d map.h=%d"
          % (len(vendor_cpp), len(vendor_h), len(extracted_cpp), len(extracted_h)))

    compile_unit(root, "map.cpp")
    compile_unit(root, "mapstub.cpp")

    cpp_text = (root / "map.cpp").read_text()
    for member in MEMBERS:
        if member not in cpp_text:
            raise SystemExit("prepare_map: member %r lost" % member)
    stub_text = (root / "mapstub.h").read_text()
    for name in STUB_REQUIRED:
        if name not in stub_text:
            raise SystemExit("prepare_map: stub lost %r" % name)
    for pinned in ("#define MAP_CELL_W 128", "#define MAP_CELL_H 128",
                   "TEMPLATE_NONE = 65535", "HOUSE_NONE = -1",
                   "OVERLAY_NONE = -1", "SMUDGE_NONE = -1", "LAND_NONE = -1"):
        if pinned not in stub_text:
            raise SystemExit("prepare_map: pinned constant %r gone" % pinned)

    print("prepare_map: umbrellas routed; 0 errors, %d members and %d stub names verified"
          % (len(MEMBERS), len(STUB_REQUIRED)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
