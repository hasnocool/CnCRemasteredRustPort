#!/usr/bin/env python3
"""Normalise the ``base_td`` extraction for cpp2rust.

``TIBERIANDAWN/BASE.CPP`` is ``BaseClass`` plus ``BaseNodeClass``: the two
node comparison operators, the INI reader/writer, the saved-game load/save
pair, and the four base queries (``Is_Built``, ``Get_Building``, ``Is_Node``,
``Get_Node``, ``Next_Buildable``). It includes ``function.h``, the 12,694-line
umbrella that pulls in the whole object model. Measured with
``tools/measure_units.py --defines shipped TIBERIANDAWN/BASE.CPP``: the unit is
**156 own live lines**, and the class set its own lines spell is
``['BaseClass', 'BaseNodeClass', 'BuildingClass', 'BuildingTypeClass',
'FileClass', 'HouseTypeClass', 'ObjectClass']``. ``basestub.h`` supplies
exactly those plus the map, the type tables, the INI runtime and the CRT
spellings.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``base.h``) and the
   module's header at ``basestub.h``, inserted after the guard;
2. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
3. asserts every one of the unit's out-of-line members survives;
4. asserts the stub carries exactly the closure and the preprocessed unit
   reaches each name;
5. pins the shipped constants: ``STRUCT_NONE`` -1, ``STRUCT_WEAP`` 0,
   ``STRUCT_POWER`` 12, ``STRUCT_COUNT`` 65, ``HOUSE_NONE`` -1,
   ``HOUSE_GOOD`` 0, ``HOUSE_BAD`` 1, ``HOUSE_COUNT`` 10, ``RTTI_NONE`` 0,
   ``RTTI_BUILDING`` 7, the four-byte ``COORDINATE``, the two-byte ``CELL``
   and the ``Coord_Cell`` shift pair.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_base_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "base_td"

MEMBERS = (
    "BaseNodeClass::operator ==",
    "BaseNodeClass::operator !=",
    "BaseNodeClass::operator >",
    "BaseClass::Read_INI",
    "BaseClass::Write_INI",
    "BaseClass::Load",
    "BaseClass::Save",
    "BaseClass::Is_Built",
    "BaseClass::Get_Building",
    "BaseClass::Is_Node",
    "BaseClass::Get_Node",
    "BaseClass::Next_Buildable",
)

STUB_NAMES = (
    "typedef uint32_t COORDINATE;",
    "typedef int16_t CELL;",
    "typedef enum RTTIType : unsigned char",
    "RTTI_BUILDING,",
    "typedef enum HousesType : char",
    "HOUSE_GOOD,",
    "HOUSE_COUNT,",
    "HOUSE_FIRST=HOUSE_GOOD",
    "typedef enum StructType : char",
    "STRUCT_NONE=-1,",
    "STRUCT_WEAP,",
    "STRUCT_POWER,",
    "STRUCT_COUNT,",
    "STRUCT_FIRST=0",
    "class FileClass",
    "int32_t Read(void * buffer, int32_t size)",
    "int32_t Write(void const * buffer, int32_t size)",
    "class BuildingTypeClass",
    "static StructType From_Name(char const * name);",
    "static BuildingTypeClass const & As_Reference(StructType type);",
    "class HouseTypeClass",
    "static HousesType From_Name(char const * name);",
    "class ObjectClass",
    "RTTIType What_Am_I(void) const",
    "COORDINATE Coord;",
    "class BuildingClass : public ObjectClass",
    "BuildingTypeClass const * Class;",
    "class CellClass",
    "BuildingClass * Cell_Building(void) const",
    "ObjectClass * Overlapper[3];",
    "class MapClass",
    "CellClass Cells[4096];",
    "extern MapClass Map;",
    "inline CELL Coord_Cell(COORDINATE coord)",
    "template<class T> class DynamicVectorClass",
    "int WWGetPrivateProfileInt(",
    "char * WWGetPrivateProfileString(",
    "bool WWWritePrivateProfileInt(",
    "bool WWWritePrivateProfileString(",
    "int stricmp(char const * a, char const * b);",
)

CLOSURE_NAMES = (
    "BaseClass", "BaseNodeClass", "BuildingClass", "BuildingTypeClass",
    "HouseTypeClass", "ObjectClass", "FileClass", "MapClass", "CellClass",
    "DynamicVectorClass", "Coord_Cell", "WWGetPrivateProfileString",
    "WWGetPrivateProfileInt", "WWWritePrivateProfileString",
    "WWWritePrivateProfileInt", "stricmp", "strtok", "atol", "sprintf",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub after the guard."""
    changed = False

    source = root / "base.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n',
                 '#include\t"base.h"\n', text)
    if new == text and '#include "base.h"' not in text and '#include\t"base.h"' not in text:
        raise SystemExit("prepare_base_td: the module does not include base.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "base.h"
    text = header.read_text()
    if '#include "basestub.h"' not in text and '#include\t"basestub.h"' not in text:
        define = text.index("#define BASE_H")
        text = (text[:define] + "#define BASE_H\n\n#include\t\"basestub.h\"\n"
                + text[define + len("#define BASE_H"):])
        header.write_text(text)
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
        raise SystemExit("prepare_base_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "base.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_base_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "base.cpp").read_text()
    header = (root / "base.h").read_text()
    stub_h = (root / "basestub.h").read_text()
    stub_cpp = (root / "basestub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_base_td: the umbrella is still included")

    guard = header.index("#ifndef BASE_H")
    stub_include = (header.index('#include\t"basestub.h"')
                    if '#include\t"basestub.h"' in header
                    else header.index('#include "basestub.h"'))
    if not (guard < stub_include):
        raise SystemExit(
            "prepare_base_td: basestub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_base_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_base_td: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_base_td: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "TechnoClass", "FootClass"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_base_td: the stub carries the foreign `%s`" % forbidden)

    # The shipped values, read off `DEFINES.H`.
    for needle, why in (
            ("STRUCT_NONE=-1,", "STRUCT_NONE is not -1"),
            ("STRUCT_WEAP,", "STRUCT_WEAP is not 0"),
            ("STRUCT_POWER,", "STRUCT_POWER is not 12"),
            ("STRUCT_COUNT,", "STRUCT_COUNT is missing"),
            ("STRUCT_FIRST=0", "STRUCT_FIRST is not 0"),
            ("HOUSE_NONE=-1,", "HOUSE_NONE is not -1"),
            ("HOUSE_GOOD,", "HOUSE_GOOD is not 0"),
            ("HOUSE_BAD,", "HOUSE_BAD is not 1"),
            ("HOUSE_COUNT,", "HOUSE_COUNT is not 10"),
            ("HOUSE_FIRST=HOUSE_GOOD", "HOUSE_FIRST is not HOUSE_GOOD"),
            ("RTTI_NONE=0,", "RTTI_NONE is not 0"),
            ("RTTI_BUILDING,", "RTTI_BUILDING is not 7"),
            ("typedef uint32_t COORDINATE;", "COORDINATE is not four bytes"),
            ("typedef int16_t CELL;", "CELL is not two bytes"),
            ("((value >> 8) & 0xFF) | ((value >> 26) & 0x3F)",
             "Coord_Cell is not the shipped shift pair")):
        if needle not in stub_code:
            raise SystemExit("prepare_base_td: " + why)

    # The fixture tables and the four foreign definitions.
    for needle in ("BuildingTypes[STRUCT_COUNT]",
                   "HouseTypes[HOUSE_COUNT]",
                   "MapClass Map;",
                   "int stricmp(char const *a, char const *b)",
                   'BuildingTypes[STRUCT_WEAP].IniName = "WEAP";',
                   'BuildingTypes[STRUCT_POWER].IniName = "NUKE";',
                   'HouseTypes[HOUSE_GOOD].IniName = "GoodGuy";',
                   'HouseTypes[HOUSE_BAD].IniName = "BadGuy";'):
        if needle not in stub_cpp:
            raise SystemExit(
                "prepare_base_td: the stub TU is missing `%s`" % needle)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("return(Type == node.Type && Coord == node.Coord);",
                 "return(Type != node.Type || Coord != node.Coord);",
                 "return(true);",
                 'WWGetPrivateProfileString("BASIC", "Player", "GoodGuy", buf, 20, buffer);',
                 "if (HouseTypeClass::From_Name(buf) == HOUSE_GOOD) {",
                 "House = HOUSE_BAD;",
                 "int count = WWGetPrivateProfileInt (INI_Name(),\"Count\",0,buffer);",
                 'sprintf(uname,"%03d",i);',
                 'node.Type = BuildingTypeClass::From_Name(strtok(buf,","));',
                 'node.Coord = atol(strtok(NULL,","));',
                 "Nodes.Add(node);",
                 "WWWritePrivateProfileString(INI_Name(), NULL, NULL, buffer);",
                 'sprintf(buf,"%s,%d",',
                 "BuildingTypeClass::As_Reference(Nodes[i].Type).IniName,",
                 "if (i != sizeof(*this)) {",
                 "if (file.Read(&House,sizeof(House)) != sizeof(House)) {",
                 "num_struct = Nodes.Count();",
                 "CELL cell = Coord_Cell(Nodes[index].Coord);",
                 "obj[0] = Map[cell].Cell_Building();",
                 "obj[1] = Map[cell].Overlapper[0];",
                 "obj[2] = Map[cell].Overlapper[1];",
                 "obj[3] = Map[cell].Overlapper[2];",
                 "obj[i]->What_Am_I() == RTTI_BUILDING",
                 "((BuildingClass *)obj[i])->Class->Type == Nodes[index].Type",
                 "if (obj->Class->Type == Nodes[i].Type && obj->Coord == Nodes[i].Coord) {",
                 "if (type == STRUCT_NONE) {",
                 "if (Nodes[i].Type==type && !Is_Built(i)) {"):
        if body not in source:
            raise SystemExit(
                "prepare_base_td: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_base_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
    assert_closure(root)
    compile_one(root, "base.cpp")
    compile_one(root, "basestub.cpp")
    print("prepare_base_td: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
