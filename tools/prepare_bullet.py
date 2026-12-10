#!/usr/bin/env python3
"""Normalise the ``bullet`` extraction (Red Alert) for cpp2rust.

``REDALERT/BULLET.CPP`` defines ``BulletClass`` (444 own live lines under
shipped defines; classes Aircraft/Anim/AnimType/Bullet/Cell/Display/
Infantry/Object/OverlayType/Radar/Techno/Unit). It includes ``function.h``;
the pre-pass routes ``bullet.cpp`` at ``bullet.h`` and ``bullet.h``'s
object.h/fly.h/fuse.h at ``bulletstub.h``, which carries the shipped
Fly/Fuse/Facing/coord bodies, the narrowed ObjectClass surface, the
Map/Display/Radar recorders, the AnimClass pool recorder and the Bullets
pool. See the stub header doc for the recorder seam.

Idempotent: every rewrite is guarded and the post-state is asserted.
Usage: prepare_bullet.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "bullet"

CPP_MEMBERS = (
    "BulletClass::BulletClass",
    "BulletClass::~BulletClass",
    "BulletClass::operator new",
    "BulletClass::operator delete",
    "BulletClass::Occupy_List",
    "BulletClass::Mark",
    "BulletClass::AI",
    "BulletClass::Shape_Number",
    "BulletClass::Draw_It",
    "BulletClass::Init",
    "BulletClass::Detach",
    "BulletClass::Unlimbo",
    "BulletClass::Target_Coord",
    "BulletClass::Sort_Y",
    "BulletClass::In_Which_Layer",
    "BulletClass::Is_Forced_To_Explode",
    "BulletClass::Bullet_Explodes",
)
HEADER_MEMBERS = (
    "class BulletClass :",
    "public ObjectClass,",
    "public FlyClass,",
    "public FuseClass",
    "unsigned IsInaccurate:1;",
)

CLOSURE = (
    "class ObjectClass : public AbstractClass",
    "class FlyClass {",
    "class FuseClass {",
    "class FacingClass",
    "ImpactType Physics(COORDINATE &coord, DirType facing)",
    "void Arm_Fuse(COORDINATE location, COORDINATE target, int timeto=0xFF, int arming=0)",
    "bool Fuse_Checkup(COORDINATE newlocation)",
    "inline COORDINATE Coord_Move(COORDINATE start, DirType dir, unsigned short distance)",
    "inline short const * Coord_Spillage_List(COORDINATE coord, int maxsize)",
    "class BulletPoolClass",
    "extern BulletPoolClass Bullets;",
    "class AnimClass : public ObjectClass",
    "void CC_Draw_Shape(ObjectClass const * object",
    "void Explosion_Damage(COORDINATE coord, int strength, TechnoClass * source, WarheadType warhead)",
    "AnimType Combat_Anim(int damage, WarheadType warhead, LandType land)",
    "class MapClass : public DisplayClass",
    "extern MapClass Map;",
)

FORBIDDEN = ("function.h", "FUNCTION.H", "object.h", "OBJECT.H", "fly.h",
             "FLY.H", "fuse.h", "FUSE.H")


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path, source: str) -> int:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root), "-c",
         str(root / source), "-o", "/dev/null"],
        capture_output=True, text=True, errors="replace", timeout=300)
    return out.stderr.count("error:")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_bullet: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("bullet.cpp", "bullet.h", "bulletstub.h", "bulletstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_bullet: %s is missing" % (root / name))

    cpp = root / "bullet.cpp"
    text = cpp.read_text()
    text = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n',
                  '#include "bullet.h"\n', text, flags=re.I)
    text = re.sub(r'#include "bullet\.h"\n(#include "bullet\.h"\n)+',
                  '#include "bullet.h"\n', text)
    cpp.write_text(text)
    if '#include "bullet.h"' not in cpp.read_text():
        raise SystemExit("prepare_bullet: bullet.cpp is not routed at bullet.h")

    header = root / "bullet.h"
    htext = header.read_text()
    for inc in ("object.h", "fly.h", "fuse.h"):
        htext = re.sub(r'#include[ \t]*"' + inc + r'"[ \t]*\n',
                       '', htext, flags=re.I)
    if '#include "bulletstub.h"' not in htext:
        htext = htext.replace('#define BULLET_H\n',
                              '#define BULLET_H\n\n#include "bulletstub.h"\n', 1)
    htext = re.sub(r'#include "bulletstub\.h"\n(#include "bulletstub\.h"\n)+',
                   '#include "bulletstub.h"\n', htext)
    header.write_text(htext)
    if '#include "bulletstub.h"' not in header.read_text():
        raise SystemExit("prepare_bullet: bullet.h is not routed at bulletstub.h")

    for name in ("bullet.cpp", "bullet.h"):
        body = strip_comments((root / name).read_text())
        for bad in FORBIDDEN:
            for spelling in ('#include "%s"' % bad, '#include\t"%s"' % bad):
                if spelling in body:
                    raise SystemExit(
                        "prepare_bullet: %s still includes %s" % (name, bad))

    source = strip_comments(cpp.read_text())
    for marker in CPP_MEMBERS:
        if marker not in source:
            raise SystemExit(
                "prepare_bullet: %r is missing from the source" % marker)
    hsource = strip_comments(header.read_text())
    for marker in HEADER_MEMBERS:
        if marker not in hsource:
            raise SystemExit(
                "prepare_bullet: %r is missing from the header" % marker)

    stub = strip_comments((root / "bulletstub.h").read_text())
    for marker in CLOSURE:
        if marker not in stub:
            raise SystemExit(
                "prepare_bullet: the stub does not carry %r" % marker)

    for tu in ("bullet.cpp", "bulletstub.cpp"):
        errors = compile_errors(root, tu)
        if errors:
            raise SystemExit(
                "prepare_bullet: %d errors remain in %s" % (errors, tu))

    print("prepare_bullet: function.h routed at bullet.h, object/fly/fuse at "
          "the closure stub; extraction compiles to 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
