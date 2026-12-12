#!/usr/bin/env python3
"""Normalise the ``bullet_td`` extraction (Tiberian Dawn) for cpp2rust.

``TIBERIANDAWN/BULLET.CPP`` defines ``BulletClass`` (Altitude/Riser arc
physics, Delete_This pool free, inline explosion in AI). It includes
``function.h``; the pre-pass routes ``bullet_td.cpp`` at ``bullet_td.h``
and ``bullet_td.h``'s object.h/fly.h/fuse.h at ``bulletstub.h``, which
carries the shipped Fly/Fuse/Facing/coord bodies, the narrowed
ObjectClass surface, the Map/Display/Radar recorders, the AnimClass pool
recorder and the Bullets pool. See the stub header doc for the recorder
seam. The extraction is verbatim apart from routing: this script asserts
byte equality against the pristine shipped files under that routing.

Idempotent: every rewrite is guarded and the post-state is asserted.
Usage: prepare_bullet_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path
from cnc_long import ws_eq

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "bullet_td"
PRISTINE_CPP = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "BULLET.CPP"
PRISTINE_H = REPO / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "BULLET.H"

CPP_MEMBERS = (
    "BulletClass::BulletClass",
    "BulletClass::operator new",
    "BulletClass::operator delete",
    "BulletClass::Occupy_List",
    "BulletClass::Mark",
    "BulletClass::AI",
    "BulletClass::Draw_It",
    "BulletClass::Init",
    "BulletClass::Detach",
    "BulletClass::Unlimbo",
    "BulletClass::As_Target",
    "BulletClass::Validate",
)
HEADER_MEMBERS = (
    "class BulletClass :",
    "public ObjectClass,",
    "public FlyClass,",
    "public FuseClass",
    "unsigned IsInaccurate:1;",
    "BulletTypeClass const * const Class;",
    "int Altitude;",
    "signed char Riser;",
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
    "void CC_Draw_Shape(void const * shapefile",
    "void CC_Draw_Shape(ObjectClass const * object",
    "void Explosion_Damage(COORDINATE coord, int strength, TechnoClass * source, WarheadType warhead)",
    "class MapClass : public DisplayClass",
    "extern MapClass Map;",
    "void Delete_This(void);",
    "As_Reference(BulletType type)",
    "char IniName[9];",
    "ArmorType Armor;",
    "void const * RadarIcon;",
    "unsigned IsSentient:1;",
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


def routed_cpp(pristine: str) -> str:
    return pristine.replace('#include\t"function.h"', '#include "bullet_td.h"', 1)


def routed_header(pristine: str) -> str:
    text = pristine
    for inc in ("object.h", "fly.h", "fuse.h"):
        text = re.sub(r'#include[ \t]*"' + inc + r'"[ \t]*\n', '', text, flags=re.I)
    text = text.replace('#define BULLET_H\n',
                        '#define BULLET_H\n\n#include "bulletstub.h"\n', 1)
    return text


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_bullet_td: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("bullet_td.cpp", "bullet_td.h", "bulletstub.h", "bulletstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_bullet_td: %s is missing" % (root / name))

    cpp = root / "bullet_td.cpp"
    text = cpp.read_text()
    text = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n',
                  '#include "bullet_td.h"\n', text, flags=re.I)
    text = re.sub(r'#include "bullet_td\.h"\n(#include "bullet_td\.h"\n)+',
                  '#include "bullet_td.h"\n', text)
    cpp.write_text(text)
    if '#include "bullet_td.h"' not in cpp.read_text():
        raise SystemExit("prepare_bullet_td: bullet_td.cpp is not routed at bullet_td.h")

    header = root / "bullet_td.h"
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
        raise SystemExit("prepare_bullet_td: bullet_td.h is not routed at bulletstub.h")

    # Verbatim apart from routing, byte for byte against the pristine files.
    if not ws_eq(cpp.read_bytes(), routed_cpp(PRISTINE_CPP.read_text()).encode()):
        raise SystemExit("prepare_bullet_td: bullet_td.cpp differs from pristine apart from routing")
    if not ws_eq(header.read_bytes(), routed_header(PRISTINE_H.read_text()).encode()):
        raise SystemExit("prepare_bullet_td: bullet_td.h differs from pristine apart from routing")

    for name in ("bullet_td.cpp", "bullet_td.h"):
        body = strip_comments((root / name).read_text())
        for bad in FORBIDDEN:
            for spelling in ('#include "%s"' % bad, '#include\t"%s"' % bad):
                if spelling in body:
                    raise SystemExit(
                        "prepare_bullet_td: %s still includes %s" % (name, bad))

    source = strip_comments(cpp.read_text())
    for marker in CPP_MEMBERS:
        if marker not in source:
            raise SystemExit(
                "prepare_bullet_td: %r is missing from the source" % marker)
    hsource = strip_comments(header.read_text())
    for marker in HEADER_MEMBERS:
        if marker not in hsource:
            raise SystemExit(
                "prepare_bullet_td: %r is missing from the header" % marker)

    stub = strip_comments((root / "bulletstub.h").read_text())
    for marker in CLOSURE:
        if marker not in stub:
            raise SystemExit(
                "prepare_bullet_td: the stub does not carry %r" % marker)

    for tu in ("bullet_td.cpp", "bulletstub.cpp"):
        errors = compile_errors(root, tu)
        if errors:
            raise SystemExit(
                "prepare_bullet_td: %d errors remain in %s" % (errors, tu))

    print("prepare_bullet_td: function.h routed at bullet_td.h, object/fly/fuse at "
          "the closure stub; extraction verbatim apart from routing, compiles to 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
