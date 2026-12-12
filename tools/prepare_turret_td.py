#!/usr/bin/env python3
"""Normalise the ``turret_td`` extraction for cpp2rust.

``TIBERIANDAWN/TURRET.CPP`` (28427 bytes, 565 lines) includes ``function.h``
and ``turret.h``. Measured with ``tools/measure_units.py --defines shipped``:
**233 own live lines**, class set ``['BulletClass', 'BulletTypeClass',
'DriveClass', 'TurretClass', 'WeaponTypeClass']``.

Deterministic extraction: the vendor ``TURRET.CPP``/``TURRET.H`` are copied
byte-for-byte to ``cpp/extracted/turret_td/turret.cpp``/``turret.h`` (byte
counts asserted), then idempotently routed: the umbrella include is dropped
from the .cpp and the header's ``drive.h`` include is replaced by
``turretstub.h``. Asserts the extraction compiles to 0 errors, every closure
name is reached, all eleven shipped bodies survive, and the stub carries the
closure (enum widths, Facing/Coord_Move bodies, recorder hooks).

Usage: prepare_turret_td.py [DIR]
"""
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from cnc_long import ws_eq

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "turret_td"
VENDOR = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN"

VENDOR_CPP_BYTES = 28427
VENDOR_H_BYTES = 3720

CLOSURE = ("TurretClass", "DriveClass", "FacingClass", "BulletClass",
           "BulletTypeClass", "WeaponTypeClass", "UnitTypeClass",
           "TCountDownTimerClass", "FireDataType", "Target_Legal",
           "Coord_Move", "Fixed_To_Cardinal")

BODIES = (
    "TurretClass::~TurretClass(void)",
    "TurretClass::TurretClass(void)",
    "TurretClass::TurretClass(UnitType classid, HousesType house)",
    "bool TurretClass::Ok_To_Move(DirType dir)",
    "void TurretClass::AI(void)",
    "BulletClass * TurretClass::Fire_At(TARGET target, int which)",
    "FireErrorType TurretClass::Can_Fire(TARGET target, int which) const",
    "FireDataType TurretClass::Fire_Data(int which) const",
    "COORDINATE TurretClass::Fire_Coord(int which) const",
    "bool TurretClass::Unlimbo(COORDINATE coord, DirType dir)",
    "DirType TurretClass::Fire_Direction(void) const",
)

STUB_NEEDLES = (
    "UNIT_MSAM",
    "BULLET_FLAME",
    "FIRE_ROTATING",
    "MARK_CHANGE",
    "Pixel2Lepton[24]",
    "Facing32[256]",
    "Desired_Facing256",
    "Move_Point",
    "Fixed_To_Cardinal",
    "Rotation_Adjust",
    "CNC_TurretTd_UnitType_Ptr",
    "CNC_TurretTd_Drive_Construct",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def extract(root: Path) -> bool:
    changed = False
    for vendor_name, local_name, want_bytes in (
            ("TURRET.CPP", "turret.cpp", VENDOR_CPP_BYTES),
            ("TURRET.H", "turret.h", VENDOR_H_BYTES)):
        src = VENDOR / vendor_name
        data = src.read_bytes()
        if len(data) != want_bytes:
            raise SystemExit("prepare_turret_td: %s is %d bytes, expected %d"
                             % (vendor_name, len(data), want_bytes))
        dst = root / local_name
        if not ws_eq(not dst.exists() or dst.read_bytes(), data):
            # Route first in memory check: a routed copy differs from vendor
            # only by the include lines route() manages; rewrite from vendor
            # whenever the routed result would differ.
            dst.write_bytes(data)
            changed = True
    return changed


def route(root: Path) -> bool:
    changed = False
    source = root / "turret.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include\t"turret.h"' not in new and '#include "turret.h"' not in new:
        raise SystemExit("prepare_turret_td: the module no longer includes turret.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "turret.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"drive\.h"\s*\n', "", text)
    if '#include "turretstub.h"' not in new:
        new = new.replace("#ifndef TURRET_H",
                          '#ifndef TURRET_H\n\n#include "turretstub.h"', 1)
    if new != text:
        header.write_text(new)
        changed = True
    return changed


def compile_one(root: Path, name: str) -> None:
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(REPO / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_turret_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
         str(root / "turret.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_turret_td: preprocessing failed: %s"
                         % out.stderr.strip())
    return out.stdout


def assert_shipped(root: Path) -> None:
    source = strip_comments((root / "turret.cpp").read_text())
    for needle in BODIES:
        if needle not in source:
            raise SystemExit("prepare_turret_td: shipped body missing: `%s`" % needle)
    if source.count("Reload = TICKS_PER_SECOND * 30;") != 1:
        raise SystemExit("prepare_turret_td: the MSAM reload assignment is missing")
    if source.count("DriveClass::Fire_At(target, which)") != 1:
        raise SystemExit("prepare_turret_td: the DriveClass::Fire_At forward is missing")
    header = strip_comments((root / "turret.h").read_text())
    for needle in ("class TurretClass : public DriveClass",
                   "TCountDownTimerClass Reload;",
                   "FacingClass SecondaryFacing;",
                   "virtual ~TurretClass(void);"):
        if needle not in header:
            raise SystemExit("prepare_turret_td: the header lost `%s`" % needle)
    stub = (root / "turretstub.h").read_text()
    for needle in STUB_NEEDLES:
        if needle not in stub:
            raise SystemExit("prepare_turret_td: the stub lost `%s`" % needle)
    if 'function.h' in strip_comments((root / "turret.cpp").read_text()):
        raise SystemExit("prepare_turret_td: the umbrella is still included")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    changed = extract(root)
    changed = route(root) or changed
    assert_shipped(root)
    compile_one(root, "turret.cpp")
    compile_one(root, "turretstub.cpp")
    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit("prepare_turret_td: `%s` is not reached by the module" % name)
    print("prepare_turret_td: %s, closure ok, 0 compile errors"
          % ("rewritten" if changed else "already prepared"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
