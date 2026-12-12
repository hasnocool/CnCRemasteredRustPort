#!/usr/bin/env python3
"""Normalise the ``cell_td`` extraction for cpp2rust.

`TIBERIANDAWN/CELL.CPP` (2776 lines, 1167 own live lines measured with
`tools/measure_units.py --defines shipped`) includes `function.h`, the whole
object model, plus `SidebarGlyphx.h`. `CELL.H` includes `building.h`,
`unit.h` and `template.h`. This script:

  * routes `function.h` at `cell.h` in `cell.cpp`;
  * drops the `SidebarGlyphx.h` include (the stub spells
    `Sidebar_Glyphx_Add`);
  * drops the three `CELL.H` includes and inserts `cellstub.h` after the
    guard (the stub de-virtualises the foreign object model);
  * hoists the function-local anonymous enumeration in `Goodie_Check` to
    file scope (cpp2rust asserts when a local enum decl is revisited
    through its switch cases; enumerator names are unique in the TU, so
    the body stays verbatim);
  * asserts both translation units compile to 0 errors, the closure names
    are still reached in the preprocessed unit, the pinned shipped values
    hold, and the shipped bodies are still verbatim.

Usage: prepare_cell_td.py [extracted-dir]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "cell_td"

MEMBERS = (
    "int CellClass::Validate(void) const",
    "CellClass::CellClass(void)",
    "int CellClass::Cell_Color(bool override) const",
    "TechnoClass * CellClass::Cell_Techno(int x, int y) const",
    "ObjectClass * CellClass::Cell_Find_Object(RTTIType rtti) const",
    "BuildingClass * CellClass::Cell_Building(void) const",
    "TerrainClass * CellClass::Cell_Terrain(void) const",
    "ObjectClass * CellClass::Cell_Object(int x, int y) const",
    "void CellClass::Redraw_Objects(bool forced)",
    "bool CellClass::Is_Generally_Clear(bool ignore_cloaked) const",
    "void CellClass::Recalc_Attributes(void)",
    "void CellClass::Occupy_Down(ObjectClass * object)",
    "void CellClass::Occupy_Up(ObjectClass * object)",
    "void CellClass::Overlap_Down(ObjectClass * object)",
    "void CellClass::Overlap_Up(ObjectClass *object)",
    "UnitClass * CellClass::Cell_Unit(void) const",
    "InfantryClass * CellClass::Cell_Infantry(void) const",
    "bool CellClass::Get_Template_Info(char *template_name, int &icon, void *&image_data)",
    "void CellClass::Draw_It(int x, int y, int draw_type) const",
    "void CellClass::Concrete_Calc(void)",
    "void CellClass::Wall_Update(void)",
    "COORDINATE CellClass::Cell_Coord(void) const",
    "int CellClass::Reduce_Tiberium(int levels)",
    "int CellClass::Reduce_Wall(int damage)",
    "TriggerClass * CellClass::Get_Trigger(void) const",
    "int CellClass::Spot_Index(COORDINATE coord)",
    "COORDINATE CellClass::Closest_Free_Spot(COORDINATE coord, bool any) const",
    "int CellClass::Clear_Icon(void) const",
    "void CellClass::Incoming(COORDINATE threat, bool forced, bool nokidding)",
    "CellClass const * CellClass::Adjacent_Cell(FacingType face) const",
    "void CellClass::Adjust_Threat(HousesType house, int threat_value)",
    "cnc_long CellClass::Tiberium_Adjust(bool pregame)",
    "bool CellClass::Goodie_Check(FootClass * object, bool check_steel)",
    "bool CellClass::Flag_Place(HousesType house)",
    "bool CellClass::Flag_Remove(void)",
    "void CellClass::Flag_Update(void)",
    "void CellClass::Flag_Create(void)",
    "void CellClass::Flag_Destroy(void)",
    "void CellClass::Shimmer(void)",
    "ObjectClass * CellClass::Cell_Occupier(void) const",
    "void CellClass::Set_Mapped(HousesType house, bool set)",
    "void CellClass::Set_Mapped(HouseClass *player, bool set)",
    "bool CellClass::Is_Mapped(HousesType house) const",
    "bool CellClass::Is_Mapped(HouseClass *player) const",
    "void CellClass::Set_Visible(HousesType house, bool set)",
    "void CellClass::Set_Visible(HouseClass *player, bool set)",
    "bool CellClass::Is_Visible(HousesType house) const",
    "bool CellClass::Is_Visible(HouseClass *player) const",
    "void CellClass::Override_Land_Type(LandType type)",
    "bool CellClass::Is_Clear_To_Move(bool ignoreinfantry, bool ignorevehicles) const",
)

STUB_NAMES = (
    "class TechnoClass",
    "class BuildingClass",
    "class UnitClass",
    "class InfantryClass",
    "class FootClass",
    "class ObjectClass",
    "class TerrainClass",
    "class TemplateTypeClass",
    "class SmudgeTypeClass",
    "class OverlayTypeClass",
    "class MapClass",
    "class DisplayClass",
    "class SidebarClass",
    "class TriggerClass",
    "class AnimClass",
    "class HouseClass",
    "class BuildingTypeClass",
    "class UnitTypeClass",
    "class InfantryTypeClass",
    "class TechnoTypeClass",
    "class UnitTrackerClass",
    "class SuperClass",
    "class FileClass",
    "class DynamicVectorClass",
    "Sidebar_Glyphx_Add",
    "Fancy_Text_Print",
    "Pixel_To_Lepton",
)

CLOSURE_NAMES = (
    "CellClass",
    "BuildingClass",
    "TechnoClass",
    "MapClass",
    "OverlayTypeClass",
    "TemplateTypeClass",
    "SmudgeTypeClass",
    "HouseClass",
    "Sidebar_Glyphx_Add",
    "PlayerPtr",
    "CellTriggers",
    "AdjacentCell",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella, drop foreign includes, insert the stub."""
    changed = False

    source = root / "cell.cpp"
    text = source.read_text(encoding="latin1")
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "cell.h"\n', text)
    new = re.sub(r'#include\s+"SidebarGlyphx\.h"\s*\n', '', new)
    # Hoist the Goodie_Check-local anonymous enum to file scope.
    m = re.search(r"\tenum \{\n(.*?)\t\};\n", new, flags=re.S)
    if m:
        enum_block = "enum {\n" + m.group(1) + "};\n\n"
        new = new[:m.start()] + new[m.end():]
        anchor = new.index("bool CellClass::Goodie_Check(FootClass * object, bool check_steel)")
        # Insert before the doc comment block preceding the definition:
        # walk back to the opening /**** banner of Goodie_Check.
        banner = new.rindex("/***", 0, anchor)
        new = new[:banner] + enum_block + new[banner:]
    if '#include "cell.h"' not in new:
        raise SystemExit("prepare_cell_td: the module does not include cell.h")
    if "SidebarGlyphx.h" in new:
        raise SystemExit("prepare_cell_td: SidebarGlyphx.h is still included")
    if new != text:
        source.write_text(new, encoding="latin1")
        changed = True

    header = root / "cell.h"
    text = header.read_text(encoding="latin1")
    new = text
    for inc in ('#include\t"building.h"\n', '#include\t"unit.h"\n',
                '#include\t"template.h"\n'):
        if inc in new:
            new = new.replace(inc, '', 1)
    if '#include "cellstub.h"' not in new:
        define = new.index("#define CELL_H")
        new = (new[:define] + "#define CELL_H\n\n#include \"cellstub.h\"\n"
               + new[define + len("#define CELL_H"):])
    if new != text:
        header.write_text(new, encoding="latin1")
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=180)
    if result.returncode != 0:
        raise SystemExit("prepare_cell_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "cell.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_cell_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "cell.cpp").read_text(encoding="latin1")
    header = (root / "cell.h").read_text(encoding="latin1")
    stub_h = (root / "cellstub.h").read_text(encoding="latin1")
    stub_cpp = (root / "cellstub.cpp").read_text(encoding="latin1")

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_cell_td: the umbrella is still included")

    guard = header.index("#ifndef CELL_H")
    stub_include = header.index('#include "cellstub.h"')
    if not (guard < stub_include):
        raise SystemExit("prepare_cell_td: cellstub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_cell_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_cell_td: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_cell_td: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "SidebarGlyphx.h"):
        if forbidden in stub_code:
            raise SystemExit("prepare_cell_td: the stub carries the foreign `%s`" % forbidden)

    # The shipped values, read off `DEFINES.H` / `CONST.CPP` / `WWSTD.H`.
    for needle, why in (
            ("HOUSE_NONE=-1,", "HOUSE_NONE is not -1"),
            ("HOUSE_COUNT,", "HOUSE_COUNT is not 10"),
            ("OVERLAY_NONE=-1,", "OVERLAY_NONE is not -1"),
            ("OVERLAY_CONCRETE,", "OVERLAY_CONCRETE is not 0"),
            ("TEMPLATE_NONE=255,", "TEMPLATE_NONE is not 255"),
            ("SMUDGE_NONE=-1,", "SMUDGE_NONE is not -1"),
            ("LAND_TIBERIUM,", "LAND_TIBERIUM is not 5"),
            ("typedef uint32_t COORDINATE;", "COORDINATE is not four bytes"),
            ("typedef int16_t CELL;", "CELL is not two bytes"),
            ("typedef unsigned short TARGET;", "TARGET is not two bytes"),
            ("#define USE_RA_AI", "USE_RA_AI is not restored"),
            ("#define CHEAT_KEYS", "CHEAT_KEYS is not restored")):
        if needle not in stub_code and needle not in header:
            raise SystemExit("prepare_cell_td: " + why)

    # The fixture globals and recorder definitions.
    for needle in ("MapClass Map;",
                   "DynamicVectorClass<HouseClass *> Houses;",
                   "HouseClass * PlayerPtr = 0;",
                   "CELL const AdjacentCell[8] = { -64, -63, 1, 65, 64, 63, -1, -65 };",
                   "COORDINATE const StoppingCoordAbs[5] = { 0x00800080L, 0x00400040L, 0x004000C0L, 0x00C00040L, 0x00C000C0L };",
                   "CELL CellClass::Cell_Number(void) const { return(Map.ID(this)); }"):
        if needle not in stub_cpp and needle not in stub_h:
            raise SystemExit("prepare_cell_td: the stub is missing `%s`" % needle)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("memset(this, 0, sizeof(CellClass));",
                 "ObjectClass::Detach_This_From_All(::As_Target(newcell->Cell_Number()), true);",
                 "OverlayTypeClass::As_Reference(OVERLAY_CONCRETE).Create_And_Place(Cell_Number());",
                 "new AnimClass(ANIM_FLAG, Cell_Coord(), 0, 1, true);",
                 "Sidebar_Glyphx_Add(RTTI_SPECIAL, SPC_NUCLEAR_BOMB, object->House);",
                 "IsMappedByPlayerMask |= (1 << shift);",
                 "return(::Ground[Land_Type()].Color);",
                 "int CellClass::Validate(void) const",
                 "bool CellClass::Goodie_Check(FootClass * object, bool check_steel)"):
        if body not in source:
            raise SystemExit("prepare_cell_td: the shipped body `%s` is missing" % body)

    # The hoisted Goodie_Check enumeration sits at file scope.
    if source.index("TOTAL_CRATES,") > source.index("bool CellClass::Goodie_Check"):
        raise SystemExit("prepare_cell_td: the Goodie_Check enum was not hoisted")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_cell_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
    # Pin Win32 long widths (32-bit) before the shipped-body asserts:
    # route() is in-place (no vendor re-extract), so a pinned extraction
    # must stay pinned or the asserts and the compile disagree.
    from cnc_long import pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)
    assert_closure(root)
    compile_one(root, "cell.cpp")
    compile_one(root, "cellstub.cpp")
    # Bitfield manifest for normalize_cpp2rust --bitfields: scan the
    # extracted headers. Only the Flag union's Occupy bitfields were
    # hand-packed by patch_cell_td_output.py (as Flag.Composite bit
    # ops); the shared pass now lowers them to one Bits word with
    # get_/set_ accessors. The recorder structs' widened bitfield
    # fields stay as-is: lib.rs and the harness fixtures spell them.
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    import scan_bitfields
    scanned = []
    for name in ("cell.h", "cellstub.h"):
        header = root / name
        if header.exists():
            scanned += scan_bitfields.scan(header)
    flag = [e for e in scanned
            if e["union_name"] == "Flag" and e["union_field"] == "Occupy"]
    if len(flag) != 1 or flag[0]["status"] != "ok":
        raise SystemExit(
            "prepare_cell_td: expected one ok Flag/Occupy bitfield "
            "entry, got %s" % [(e["union_name"], e["status"]) for e in flag])
    (root / "bitfields.json").write_text(json.dumps(flag, indent=2) + "\n")
    print("prepare_cell_td: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
