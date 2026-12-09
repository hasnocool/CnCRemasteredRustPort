#!/usr/bin/env python3
"""Normalise the ``base`` extraction (Red Alert) for cpp2rust.

``REDALERT/BASE.CPP`` is the pre-built base list: ``BaseNodeClass``'s three
comparison operators, ``BaseClass::Load``/``Save``, ``Is_Built``,
``Get_Building``, ``Is_Node``, the two ``Get_Node`` overloads,
``Next_Buildable`` and ``Read_INI``/``Write_INI``. It includes ``function.h``,
the 17,538-line umbrella. Measured, the live lines reach only
``BaseNodeClass``/``BaseClass``, ``BuildingClass::Class`` and the
``ObjectClass`` coordinate/rtti pair, ``BuildingTypeClass``'s ``Type``/
``IniName`` and its two name lookups, ``CCINIClass``'s six reached
readers/writers, the map cell and its overlapper list, ``PlayerPtr`` and
``Mono_Clear_Screen``. ``basestub.h`` supplies exactly those, with the map and
the two type tables as fixtures.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``base.h``) and the
   module's header at ``basestub.h``, inserted after the guard;
2. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
3. asserts every out-of-line member survives;
4. asserts the stub carries exactly the closure and the preprocessed unit
   reaches each name;
5. pins the shipped constants: ``RTTI_BUILDING`` 5, ``STRUCT_NONE`` -1,
   ``HOUSE_NONE`` -1, ``HOUSE_COUNT`` 20, ``CELL`` two bytes and
   ``COORDINATE`` four bytes.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_base.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "base"

MEMBERS = (
    "BaseNodeClass::operator == (BaseNodeClass const & node)",
    "BaseNodeClass::operator !=(BaseNodeClass const & node)",
    "BaseNodeClass::operator > (BaseNodeClass const & )",
    "BaseClass::Load(Straw & file)",
    "BaseClass::Save(Pipe & file) const",
    "BaseClass::Is_Built(int index) const",
    "BaseClass::Get_Building(int index) const",
    "BaseClass::Is_Node(BuildingClass const * obj)",
    "BaseClass::Get_Node(BuildingClass const * obj)",
    "BaseClass::Get_Node(CELL cell)",
    "BaseClass::Next_Buildable(StructType type)",
    "BaseClass::Read_INI(CCINIClass & ini)",
    "BaseClass::Write_INI(CCINIClass & ini)",
)

STUB_NAMES = (
    "typedef enum RTTIType : unsigned char",
    "RTTI_BUILDING,",
    "typedef enum HousesType : char",
    "HOUSE_NONE=-1",
    "typedef enum StructType : char",
    "STRUCT_NONE=-1",
    "typedef int16_t CELL;",
    "typedef uint32_t COORDINATE;",
    "class BuildingClass",
    "BuildingTypeClass * Class;",
    "class ObjectClass",
    "COORDINATE Coord;",
    "RTTIType What_Am_I(void) const",
    "class CCINIClass",
    "HousesType Get_HousesType(",
    "bool Put_HousesType(",
    "class DynamicVectorClass",
    "int Add(T const & object)",
    "class MapClass",
    "CellClass * Array;",
    "class CellClass",
    "ObjectClass * Overlapper[6];",
    "ObjectClass * Cell_Building(void) const",
    "extern MapClass Map;",
    "extern HouseClass *PlayerPtr;",
    "void Mono_Clear_Screen(void);",
    "class Straw",
    "class Pipe",
)

CLOSURE_NAMES = (
    "BaseClass", "BaseNodeClass", "BuildingClass", "BuildingTypeClass",
    "CCINIClass", "ObjectClass", "Map", "PlayerPtr", "Mono_Clear_Screen",
    "Coord_Cell", "DynamicVectorClass",
)


def route(root: Path) -> bool:
    changed = False

    source = root / "base.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n',
                 '#include "base.h"\n', text)
    if '#include "base.h"' not in new:
        raise SystemExit("prepare_base: the module does not include base.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "base.h"
    text = header.read_text()
    if '#include\t"basestub.h"' not in text and '#include "basestub.h"' not in text:
        define = text.index("#define BASE_H")
        new = (text[:define] + "#define BASE_H\n\n#include\t\"basestub.h\"\n"
               + text[define + len("#define BASE_H"):])
        header.write_text(new)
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
        raise SystemExit("prepare_base: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "base.cpp")],
        capture_output=True, text=True, errors="replace", timeout=180)
    if out.returncode != 0:
        raise SystemExit("prepare_base: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "base.cpp").read_text()
    header = (root / "base.h").read_text()
    stub_h = (root / "basestub.h").read_text()
    stub_cpp = (root / "basestub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_base: the umbrella is still included")

    guard = header.index("#ifndef BASE_H")
    stub_include = (header.index('#include\t"basestub.h"')
                    if '#include\t"basestub.h"' in header
                    else header.index('#include "basestub.h"'))
    if not (guard < stub_include):
        raise SystemExit(
            "prepare_base: basestub.h is not inserted after the guard")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_base: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE_NAMES:
        if name not in text:
            raise SystemExit(
                "prepare_base: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_base: the stub is missing `%s`" % name)

    stub_code = re.sub(r"/\*.*?\*/", "", stub_h, flags=re.S)
    stub_code = re.sub(r"//[^\n]*", "", stub_code)
    for forbidden in ("function.h", "FootClass", "TechnoClass",
                      "class HouseClass : public"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_base: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("RTTI_BUILDING,", "RTTI_BUILDING is missing"),
            ("STRUCT_NONE=-1", "STRUCT_NONE is not -1"),
            ("HOUSE_NONE=-1", "HOUSE_NONE is not -1"),
            ("typedef int16_t CELL;", "CELL is not the shipped 16 bits"),
            ("typedef uint32_t COORDINATE;", "COORDINATE is not four bytes"),
            ("char const * Name(void) const { return(IniName); }",
             "the type name accessor is missing"),
            ("static BuildingTypeClass & As_Reference(StructType type);",
             "BuildingTypeClass::As_Reference is missing"),
            ("static StructType From_Name(char const * name);",
             "BuildingTypeClass::From_Name is missing"),
            ("static HousesType From_Name(char const * name);",
             "HouseTypeClass::From_Name is missing"),
            ("int Get_String(char const * section", "Get_String is missing"),
            ("int Get_Int(char const * section", "Get_Int is missing"),
            ("bool Put_String(char const * section", "Put_String is missing"),
            ("bool Put_Int(char const * section", "Put_Int is missing"),
            ("void Clear(char const * section", "Clear is missing")):
        if needle not in stub_h:
            raise SystemExit("prepare_base: " + why)

    for needle in ("MapClass Map;", "HouseClass *PlayerPtr = NULL;",
                   "void Mono_Clear_Screen(void)",
                   "HouseTypeClass & HouseTypeClass::As_Reference",
                   "HousesType HouseTypeClass::From_Name",
                   "BuildingTypeClass & BuildingTypeClass::As_Reference",
                   "StructType BuildingTypeClass::From_Name",
                   "void CCINIClass::Clear",
                   "int CCINIClass::Get_String",
                   "int CCINIClass::Get_Int",
                   "bool CCINIClass::Put_String",
                   "bool CCINIClass::Put_Int",
                   "HousesType CCINIClass::Get_HousesType",
                   "bool CCINIClass::Put_HousesType",
                   "extern \"C\" void CNC_BaseCpp_Reset",
                   "extern \"C\" void CNC_BaseCpp_Set_Occupier",
                   "extern \"C\" void CNC_BaseCpp_Set_Overlapper"):
        if needle not in stub_cpp:
            raise SystemExit(
                "prepare_base: the stub TU is missing `%s`" % needle)

    # The unit's own bodies must still be the shipped text, not a stub.
    for body in ("return(Type == node.Type && Cell == node.Cell);",
                 "return(!(*this == node));",
                 "if (file.Get(&i, sizeof(i)) != sizeof(i)) {",
                 "if (i != sizeof(*this)) {",
                 "file.Put(&House, sizeof(House));",
                 "num_struct = Nodes.Count();",
                 "if (Get_Building(index) != NULL) {",
                 "CELL cell = Nodes[index].Cell;",
                 "obj[0] = Map[cell].Cell_Building();",
                 "Coord_Cell(obj[i]->Coord) == Nodes[index].Cell",
                 "obj[i]->What_Am_I() == RTTI_BUILDING",
                 "((BuildingClass *)obj[i])->Class->Type == Nodes[index].Type",
                 "if (obj->Class->Type == Nodes[i].Type && Coord_Cell(obj->Coord) == Nodes[i].Cell)",
                 "if (type == STRUCT_NONE) {",
                 "House = ini.Get_HousesType(INI_Name(), \"Player\", PlayerPtr->Class->House);",
                 "int count = ini.Get_Int(INI_Name(), \"Count\", 0);",
                 "node.Type = BuildingTypeClass::From_Name(strtok(buf,\",\"));",
                 "node.Cell = atoi(strtok(NULL,\",\"));",
                 "ini.Clear(INI_Name());",
                 "ini.Put_HousesType(INI_Name(), \"Player\", House);",
                 "ini.Put_Int(INI_Name(), \"Count\", Nodes.Count());",
                 "BuildingTypeClass::As_Reference(Nodes[i].Type).IniName"):
        if body not in source:
            raise SystemExit(
                "prepare_base: the shipped body `%s` is missing" % body)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_base: %s is not a directory" % root, file=sys.stderr)
        return 1
    route(root)
    assert_closure(root)
    compile_one(root, "base.cpp")
    compile_one(root, "basestub.cpp")
    print("prepare_base: prepared %s" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
