#!/usr/bin/env python3
"""Normalise the ``ccini`` extraction for cpp2rust.

``REDALERT/CCINI.CPP`` is the shipped ``CCINIClass``: the typed INI
database and its SHA message digest. Measured (authoritative): **378 own live
lines**, classes ``['BuildingTypeClass', 'BulletTypeClass', 'CCINIClass',
'FileClass', 'HouseTypeClass', 'INIClass', 'OverlayTypeClass',
'TerrainTypeClass', 'TriggerTypeClass', 'UnitTypeClass', 'WarheadTypeClass',
'WeaponTypeClass']``. It includes ``function.h``, the umbrella that pulls in
the whole object model.

What this pre-pass does, idempotently:

1. routes ``function.h`` at the module's own header and inserts the stub after
   the header guard;
2. drops the ``FileClass`` overloads -- the same trim ``prepare_ini.py`` makes
   for the base database, because they bind a ``FileStraw``/``FilePipe``
   temporary to a non-const reference;
3. pins every shipped ``long`` to ``int32_t`` (Win32 is 32-bit);
4. de-virtualises the eleven ``*TypeClass`` members to the free functions in
   ``ccinistub.h``: every reached member is a name-table lookup or a
   ``Name()``/``IniName`` read, never the class's own arithmetic;
5. routes the message digest through ``Calculate_Digest``, because the SHA
   pipe is not this unit's body;
6. asserts the closure compiles to **0 errors**, every member survives, the
   INI base is still trimmed, and no object-model spelling remains.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_ccini.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "ccini"

MEMBERS = (
    "CCINIClass::Load",
    "CCINIClass::Save",
    "CCINIClass::Get_Lepton",
    "CCINIClass::Put_Lepton",
    "CCINIClass::Get_MPHType",
    "CCINIClass::Put_MPHType",
    "CCINIClass::Get_Owners",
    "CCINIClass::Put_Owners",
    "CCINIClass::Get_ArmorType",
    "CCINIClass::Put_ArmorType",
    "CCINIClass::Get_VocType",
    "CCINIClass::Put_VocType",
    "CCINIClass::Get_AnimType",
    "CCINIClass::Put_AnimType",
    "CCINIClass::Get_UnitType",
    "CCINIClass::Put_UnitType",
    "CCINIClass::Get_WeaponType",
    "CCINIClass::Put_WeaponType",
    "CCINIClass::Get_WarheadType",
    "CCINIClass::Put_WarheadType",
    "CCINIClass::Get_OverlayType",
    "CCINIClass::Put_OverlayType",
    "CCINIClass::Get_BulletType",
    "CCINIClass::Put_BulletType",
    "CCINIClass::Get_HousesType",
    "CCINIClass::Put_HousesType",
    "CCINIClass::Get_VQType",
    "CCINIClass::Put_VQType",
    "CCINIClass::Get_TheaterType",
    "CCINIClass::Put_TheaterType",
    "CCINIClass::Get_TriggerType",
    "CCINIClass::Put_TriggerType",
    "CCINIClass::Get_ThemeType",
    "CCINIClass::Put_ThemeType",
    "CCINIClass::Get_SourceType",
    "CCINIClass::Put_SourceType",
    "CCINIClass::Get_CrateType",
    "CCINIClass::Put_CrateType",
    "CCINIClass::Get_TerrainType",
    "CCINIClass::Put_TerrainType",
    "CCINIClass::Get_Buildings",
    "CCINIClass::Put_Buildings",
    "CCINIClass::Get_Unique_ID",
    "CCINIClass::Calculate_Message_Digest",
    "CCINIClass::Invalidate_Message_Digest",
)

# The de-virtualised replacements. Each is the shipped expression and the free
# function over the same synthetic table.
TYPE_REWRITES = (
    ("HouseTypeClass::As_Reference(house).Name()", "House_Name(house)"),
    ("UnitTypeClass::As_Reference(defvalue).Name()", "Unit_Name(defvalue)"),
    ("UnitTypeClass::From_Name(buffer)", "Unit_From_Name(buffer)"),
    ("UnitTypeClass::As_Reference(value).Name()", "Unit_Name(value)"),
    ("WeaponTypeClass::As_Pointer(value)->Name()", "Weapon_Name(value)"),
    ("WarheadTypeClass::As_Pointer(wh)->Name()", "Warhead_Name(wh)"),
    ("WarheadTypeClass::As_Pointer(value)->Name()", "Warhead_Name(value)"),
    ("OverlayTypeClass::From_Name(buffer)", "Overlay_From_Name(buffer)"),
    ("OverlayTypeClass::As_Reference(value).Name()", "Overlay_Name(value)"),
    ("BulletTypeClass::As_Reference(proj).Name()", "Bullet_Name(proj)"),
    ("BulletTypeClass::As_Reference(value).Name()", "Bullet_Name(value)"),
    ("HouseTypeClass::From_Name(buffer)", "House_From_Name(buffer)"),
    ("HouseTypeClass::As_Reference(value).Name()", "House_Name(value)"),
    ("Theaters[value].Name", "Theater_Name(value)"),
    ("TriggerTypeClass::From_Name(buffer)", "Trigger_From_Name(buffer)"),
    ("value->Name()", "Trigger_Name(value)"),
    ("Theme.From_Name(buffer)", "Theme_From_Name(buffer)"),
    ("Theme.Base_Name(value)", "Theme_Base_Name(value)"),
    ("SourceName[value]", "Source_Name(value)"),
    ("CrateNames[value]", "Crate_Name(value)"),
    ('TerrainTypeClass::From_Name(strtok(buffer, ","))',
     'Terrain_From_Name(strtok(buffer, ","))'),
    ("TerrainTypeClass::As_Reference(value).Name()", "Terrain_Name(value)"),
    ("BuildingTypeClass::From_Name(token)", "Building_From_Name(token)"),
    ("BuildingTypeClass::As_Reference(index).IniName", "Building_IniName(index)"),
    ("ArmorName[defvalue]", "Armor_Name(defvalue)"),
    ("ArmorName[value]", "Armor_Name(value)"),
    ("VQName[vq]", "VQ_Name(vq)"),
    ("VQName[value]", "VQ_Name(value)"),
)

FILE_LOAD = re.compile(
    r"bool CCINIClass::Load\(FileClass & file, bool withdigest\)\s*\n"
    r"\{\s*\n\treturn\(Load\(FileStraw\(file\), withdigest\)\);\s*\n\}\s*\n")
FILE_SAVE = re.compile(
    r"int CCINIClass::Save\(FileClass & file, bool withdigest\) const\s*\n"
    r"\{\s*\n\treturn\(Save\(FilePipe\(file\), withdigest\)\);\s*\n\}\s*\n")

DIGEST_OLD = """\tSHAPipe sha;
\tINIClass::Save(sha);
\tsha.Result(Digest);"""
DIGEST_NEW = "\tCalculate_Digest(this, Digest);"

FORBIDDEN = (
    "function.h", "FileClass", "FileStraw", "FilePipe", "TypeClass::",
    "Theaters[", "VQName[", "ArmorName[", "SourceName[", "CrateNames[",
    "Theme.From_Name", "Theme.Base_Name", "SHAPipe",
)


def rewrite(root: Path) -> None:
    header = root / "ccini.h"
    text = header.read_text()
    if not re.search(r'#include\s+"ccinistub\.h"', text):
        text = text.replace(
            '#include\t"pk.h"\n',
            '#include\t"pk.h"\n#include\t"ccinistub.h"\n', 1)
    text = text.replace("\t\tbool Load(FileClass & file, bool withdigest);\n", "")
    text = text.replace("\t\tint Save(FileClass & file, bool withdigest) const;\n", "")
    text = re.sub(r"\blong\b", "int32_t", text)
    header.write_text(text)

    source = root / "ccini.cpp"
    text = source.read_text()
    text = text.replace('#include\t"function.h"', '#include "ccini.h"')
    text = FILE_LOAD.sub("", text)
    text = FILE_SAVE.sub("", text)
    for old, new in TYPE_REWRITES:
        text = text.replace(old, new)
    if DIGEST_OLD in text:
        text = text.replace(DIGEST_OLD, DIGEST_NEW)
    text = re.sub(r"\blong\b", "int32_t", text)
    source.write_text(text)


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DNDEBUG", "-I", str(root),
             "-I", str(root / "cstraw"), "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=180)
    if result.returncode != 0:
        raise SystemExit("prepare_ccini: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def assert_closure(root: Path) -> None:
    source = (root / "ccini.cpp").read_text()
    header = (root / "ccini.h").read_text()
    stub_h = (root / "ccinistub.h").read_text()

    if not re.search(r'#include\s+"ccinistub\.h"', header):
        raise SystemExit("prepare_ccini: the header does not include the stub")
    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_ccini: the umbrella is still included")
    for name in FORBIDDEN:
        if name in source or name in header:
            raise SystemExit("prepare_ccini: `%s` survives" % name)
    if "unsigned long" in source or "unsigned long" in header:
        raise SystemExit("prepare_ccini: an unpinned unsigned long survives")

    for member in MEMBERS:
        if member not in source:
            raise SystemExit("prepare_ccini: `%s` is missing" % member)
    if "Calculate_Digest(this, Digest);" not in source:
        raise SystemExit("prepare_ccini: the digest route is missing")
    if "CCINIClass : public INIClass" not in header:
        raise SystemExit("prepare_ccini: the INIClass base is missing")

    for declaration in (
        "StructType Building_From_Name(char const * name);",
        "void Calculate_Digest(CCINIClass const * self, unsigned char * out);",
        "int stricmp(char const * a, char const * b);",
        "class TriggerTypeClass;",
    ):
        if declaration not in stub_h:
            raise SystemExit("prepare_ccini: stub declaration `%s` is missing"
                             % declaration)

    # The base database is the `cnc_ini` trim, carried in this closure.
    ini_h = (root / "ini.h").read_text()
    ini_cpp = (root / "ini.cpp").read_text()
    for name in ("FileClass", "FileStraw", "FilePipe", "wwfile.h"):
        if name in ini_h or name in ini_cpp:
            raise SystemExit("prepare_ccini: the INI base still mentions %s" % name)
    if "bool Load(Straw & file);" not in ini_h:
        raise SystemExit("prepare_ccini: the INI stream Load is missing")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print(f"prepare_ccini: {root} is not a directory", file=sys.stderr)
        return 1
    root = root.resolve()
    rewrite(root)
    assert_closure(root)
    compile_one(root, "ccini.cpp")
    compile_one(root, "ccinistub.cpp")
    print("prepare_ccini: 378 own live lines, closure prepared, 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
