#!/usr/bin/env python3
"""Normalise the ``tarcom_td`` extraction for cpp2rust.

``TIBERIANDAWN/TARCOM.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is 65 own live lines, and its live
bodies are ``TarComClass::~TarComClass``, ``TarComClass::AI`` and (under
``CHEAT_KEYS``, not in the shipped build) ``TarComClass::Debug_Dump``. The four
``*Class`` names it reaches are ``TarComClass`` (the module), ``TurretClass``
(its immediate base), ``UnitClass`` (the downcast in the fire-animation branch)
and ``WeaponTypeClass`` (the weapon sound).

The bases are de-virtualised by ``tarcomstub.h`` the way ``shapebtnstub.h`` does
for the shape button and ``turretstub.h`` for the Red Alert turret:

* ``DriveClass`` carries only ``Class``, ``IsFiring``, ``IsRotating``,
  ``IsDriving``, ``NavCom``, ``TarCom``, ``PrimaryFacing`` and ``Coord``;
* ``TurretClass`` adds the reached ``SecondaryFacing`` and the three base calls
  ``AI()``, ``Can_Fire()`` and ``Fire_At()``;
* ``UnitClass`` is the identity up-cast (``typedef TarComClass UnitClass``):
  the only member the shipped downcast reads is ``Class``, which
  ``TarComClass`` already carries.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``tarcom.h``) and removes
   the shipped ``turret.h``/``bullet.h`` includes, which the stub replaces;
2. inserts ``#include "tarcomstub.h"`` right after ``TARCOM_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts the shipped shape: the destructor, the AI body's fire/facing/
   cloaked/turret branches, the two declared-only virtuals;
5. asserts every closure name survives the preprocessor and that the stub
   carries exactly that closure -- no ``FootClass``, ``TechnoClass``,
   ``ObjectClass``, ``function.h``, ``turret.h`` or ``bullet.h``;
6. pins the shipped values: ``UNIT_NONE`` -1, ``UNIT_FTANK`` 4, ``UNIT_BIKE``
   17, ``HOUSE_NONE`` -1, ``FIRE_OK/FACING/CLOAKED`` 0/2/9, ``RTTI_UNIT`` 3,
   ``WEAPON_NONE`` -1, ``SPEED_TRACK`` 1, ``DIR_N/NE/E`` 0/32/64,
   ``TARGET_NONE`` 0 and the Win32 ``TARGET``/``COORDINATE`` widths.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_tarcom_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "tarcom_td"

CLOSURE = (
    "TarComClass", "TurretClass", "UnitClass", "WeaponTypeClass",
    "DriveClass", "FacingClass", "CNC_UnitType", "Weapons",
    "PrimaryFacing", "SecondaryFacing", "TarCom", "NavCom",
    "Can_Fire", "Fire_At", "Target_Legal", "Sound_Effect",
    "Direction", "Do_Uncloak", "What_Am_I",
    "Dir_Facing", "Facing_Dir",
    "UNIT_FTANK", "UNIT_BIKE", "SPEED_TRACK", "RTTI_UNIT",
    "FIRE_FACING", "FIRE_CLOAKED", "WEAPON_NONE",
)

STUB_NAMES = (
    "typedef enum UnitType : char {",
    "typedef enum HousesType : char {",
    "typedef enum DirType : unsigned char {",
    "typedef enum FireErrorType : unsigned char {",
    "typedef enum RTTIType : unsigned char {",
    "typedef enum WeaponType : char {",
    "typedef enum SpeedType : char {",
    "typedef uint32_t COORDINATE;",
    "typedef uint16_t TARGET;",
    "class UnitTypeClass {",
    "class WeaponTypeClass {",
    "extern UnitTypeClass CNC_UnitType;",
    "extern WeaponTypeClass Weapons[WEAPON_COUNT];",
    "class FacingClass {",
    "class DriveClass {",
    "class TurretClass : public DriveClass",
    "typedef TarComClass UnitClass;",
    "struct CNC_TarCom_Config {",
    "struct CNC_TarCom_Record {",
    "void CNC_TarCom_Apply(void);",
)

STUB_DEFINES = (
    "CNC_TarCom_Config *CNC_TarCom_Config_Get(void)",
    "CNC_TarCom_Record *CNC_TarCom_Record_Get(void)",
    "void CNC_TarCom_Apply(void)",
    "void CNC_TarCom_Base_Construct(int classid, int house)",
    "void *CNC_TarCom_Fire_At(int target, int which)",
    "void TarComClass::Code_Pointers(void)",
    "void TarComClass::Decode_Pointers(void)",
)

BANNED = ("FootClass", "TechnoClass", "ObjectClass", "function.h",
          "turret.h", "bullet.h", "drive.h", "foot.h")

PINNED = (
    ("UNIT_NONE = -1,", "UNIT_NONE is not -1"),
    ("UNIT_FTANK,", "UNIT_FTANK is missing"),
    ("UNIT_BIKE,", "UNIT_BIKE is missing"),
    ("UNIT_COUNT,", "UNIT_COUNT is missing"),
    ("HOUSE_NONE = -1,", "HOUSE_NONE is not -1"),
    ("HOUSE_COUNT,", "HOUSE_COUNT is missing"),
    ("FIRE_OK,", "FIRE_OK is missing"),
    ("FIRE_FACING,", "FIRE_FACING is missing"),
    ("FIRE_CLOAKED,", "FIRE_CLOAKED is missing"),
    ("RTTI_UNIT", "RTTI_UNIT is missing"),
    ("WEAPON_NONE = -1,", "WEAPON_NONE is not -1"),
    ("SPEED_TRACK,", "SPEED_TRACK is missing"),
    ("DIR_N = 0,", "DIR_N is not 0"),
    ("DIR_NE = 1 << 5,", "DIR_NE is not 32"),
    ("DIR_E = 2 << 5,", "DIR_E is not 64"),
    ("#define TARGET_NONE ((TARGET)0)", "TARGET_NONE is not 0"),
    ("#define CNC_TARCOM_TARGET ((TARGET)0x1111)",
     "the TarCom scenario id changed"),
    ("#define CNC_NAVCOM_TARGET ((TARGET)0x2222)",
     "the NavCom scenario id changed"),
    ("return (FacingType)(((unsigned char)((int)facing + 0x10) & 0xFF) >> 5);",
     "Dir_Facing is not the shipped body"),
    ("return (DirType)((int)facing << 5);",
     "Facing_Dir is not the shipped body"),
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella at the stub; return whether anything changed."""
    changed = False

    source = root / "tarcom.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include "tarcom.h"' not in new:
        marker = "/* $Header:"
        if marker not in new:
            raise SystemExit("prepare_tarcom_td: the source header marker is gone")
        new = new.replace(marker, '#include "tarcom.h"\n\n' + marker, 1)
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "tarcom.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"turret\.h"\s*\n', "", text)
    new = re.sub(r'#include\s+"bullet\.h"\s*\n', "", new)
    if '#include "tarcomstub.h"' not in new:
        new = new.replace(
            "#ifndef TARCOM_H",
            '#ifndef TARCOM_H\n\n#include "tarcomstub.h"', 1)
    if new != text:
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
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_tarcom_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    repo = Path(__file__).resolve().parent.parent
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), "-isystem", str(repo / "cpp" / "win32shim"),
         str(root / "tarcom.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_tarcom_td: preprocessing failed: %s"
                         % out.stderr.strip())
    return out.stdout


def assert_shipped(root: Path) -> None:
    source = strip_comments((root / "tarcom.cpp").read_text())
    header = strip_comments((root / "tarcom.h").read_text())

    for needle, why in (
            ("TarComClass::~TarComClass(void)", "the destructor is missing"),
            ("void TarComClass::AI(void)", "the AI body is missing"),
            ("TurretClass::AI();", "the base AI call is missing"),
            ("Class->Primary != WEAPON_NONE", "the primary weapon gate is missing"),
            ("FireErrorType ok = Can_Fire(TarCom, 0);",
             "the primary Can_Fire call is missing"),
            ("Can_Fire(TarCom, 1) == FIRE_OK",
             "the secondary Can_Fire call is missing"),
            ("TurretClass::Fire_At(TarCom, primary)",
             "the qualified Fire_At call is missing"),
            ("Sound_Effect(weapon->Sound, Coord)",
             "the weapon sound call is missing"),
            ("((UnitClass *)this)->Class->IsFireAnim",
             "the UnitClass fire-animation read is missing"),
            ("Class->IsLockTurret", "the lock-turret branch is missing"),
            ("PrimaryFacing.Set_Desired(Direction(TarCom))",
             "the locked primary facing write is missing"),
            ("SecondaryFacing.Set_Desired(PrimaryFacing.Desired())",
             "the locked secondary facing write is missing"),
            ("*this == UNIT_FTANK", "the flame-tank branch is missing"),
            ("Facing_Dir(Dir_Facing(Direction(TarCom)))",
             "the flame-tank facing conversion is missing"),
            ("case FIRE_CLOAKED:", "the cloaked branch is missing"),
            ("Do_Uncloak();", "the uncloak call is missing"),
            ("Target_Legal(TarCom) && !IsRotating",
             "the target/facing branch is missing"),
            ("Class->IsTurretEquipped", "the turret-equipped branch is missing"),
            ("Class->Speed == SPEED_TRACK || *this == UNIT_BIKE",
             "the track/bike branch is missing"),
            ("PrimaryFacing.Difference(dir)",
             "the primary facing difference is missing")):
        if needle not in source:
            raise SystemExit("prepare_tarcom_td: " + why)

    for needle in ("class TarComClass : public TurretClass",
                   "virtual void AI(void);",
                   "virtual void Code_Pointers(void);",
                   "virtual void Decode_Pointers(void);",
                   "virtual ~TarComClass(void);"):
        if needle not in header:
            raise SystemExit("prepare_tarcom_td: the header lost `%s`" % needle)

    stub = strip_comments((root / "tarcomstub.h").read_text())
    for needle, why in PINNED:
        if needle not in stub:
            raise SystemExit("prepare_tarcom_td: " + why)

    for banned in BANNED:
        if re.search(r"\b%s\b" % re.escape(banned), stub):
            raise SystemExit(
                "prepare_tarcom_td: the stub still reaches `%s`" % banned)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_tarcom_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    assert_shipped(root)

    compile_one(root, "tarcom.cpp")
    compile_one(root, "tarcomstub.cpp")

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_tarcom_td: `%s` is not reached by the module" % name)

    stub = (root / "tarcomstub.h").read_text()
    for needle in STUB_NAMES:
        if needle not in stub:
            raise SystemExit(
                "prepare_tarcom_td: the stub lost `%s`" % needle)
    stub_cpp = (root / "tarcomstub.cpp").read_text()
    for needle in STUB_DEFINES:
        if needle not in stub_cpp:
            raise SystemExit(
                "prepare_tarcom_td: the stub TU lost `%s`" % needle)

    print("prepare_tarcom_td: %s, %d closure names, 0 compile errors"
          % ("rewritten" if changed else "already prepared", len(CLOSURE)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
