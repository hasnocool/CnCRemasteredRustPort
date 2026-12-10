#!/usr/bin/env python3
"""Normalise the ``anim`` extraction (Red Alert) for cpp2rust.

``REDALERT/ANIM.CPP`` defines ``AnimClass`` (533 own live lines under
shipped defines; classes Anim/AnimType/Building/Cell/Display/House/
Object/Smudge/Stage/Techno). It includes ``function.h``; the pre-pass
routes ``anim.cpp`` at ``anim.h`` and ``anim.h``'s ``type.h`` at
``animstub.h``, which carries the shipped StageClass/CDTimer bodies,
the narrowed ObjectClass surface, the Map/Display/Radar recorders, the
Anims pool, the widened AnimTypeClass fixture and the SmudgeClass pool
recorder. See the stub header doc for the recorder seam.

Idempotent: every rewrite is guarded and the post-state is asserted.
Usage: prepare_anim.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "anim"

CPP_MEMBERS = (
    "AnimType Anim_From_Name(char const * name)",
    "void Shorten_Attached_Anims(ObjectClass * obj)",
    "COORDINATE AnimClass::Sort_Y(void) const",
    "COORDINATE AnimClass::Center_Coord(void) const",
    "bool AnimClass::Render(bool forced) const",
    "void AnimClass::Draw_It(int x, int y, WindowNumberType window) const",
    "bool AnimClass::Mark(MarkType mark)",
    "short const * AnimClass::Overlap_List(void) const",
    "short const * AnimClass::Occupy_List(bool) const",
    "void AnimClass::Init(void)",
    "void * AnimClass::operator new(size_t)",
    "void AnimClass::operator delete(void * ptr)",
    "AnimClass::AnimClass(AnimType animnum, COORDINATE coord, unsigned char timedelay, char loop)",
    "AnimClass::~AnimClass(void)",
    "void AnimClass::AI(void)",
    "void AnimClass::Attach_To(ObjectClass * obj)",
    "void AnimClass::Sort_Above(TARGET target)",
    "LayerType AnimClass::In_Which_Layer(void) const",
    "void AnimClass::Start(void)",
    "void AnimClass::Middle(void)",
    "void AnimClass::Chain(void)",
    "void AnimClass::Detach(TARGET target, bool all)",
    "void AnimClass::Do_Atom_Damage(HousesType ownerhouse, CELL cell)",
    "void AnimClass::Set_Owner(HousesType owner)",
    "void AnimClass::Set_Visible_Flags(unsigned flags)",
)
HEADER_MEMBERS = (
    "class AnimClass : public ObjectClass, public StageClass {",
    "CCPtr<AnimTypeClass> Class;",
    "unsigned IsToDelete:1;",
    "unsigned long long KillTime;",
)

CLOSURE = (
    "class ObjectClass : public AbstractClass",
    "class StageClass {",
    "class CDTimerClass {",
    "bool Graphic_Logic(void) {",
    "class AnimTypeClass : public ObjectTypeClass {",
    "class AnimPoolClass {",
    "extern AnimPoolClass Anims;",
    "class SmudgeClass {",
    "class AnimTypeHeap {",
    "extern AnimTypeHeap AnimTypes;",
    "void CC_Draw_Shape(ObjectClass const * object",
    "class MapClass : public DisplayClass",
    "extern MapClass Map;",
)

FORBIDDEN = ("function.h", "FUNCTION.H", "type.h", "TYPE.H")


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
        print("prepare_anim: %s is not a directory" % root, file=sys.stderr)
        return 1
    for name in ("anim.cpp", "anim.h", "animstub.h", "animstub.cpp"):
        if not (root / name).exists():
            raise SystemExit("prepare_anim: %s is missing" % (root / name))

    cpp = root / "anim.cpp"
    text = cpp.read_text()
    text = re.sub(r'#include[ \t]*"function\.h"[ \t]*\n',
                  '#include "anim.h"\n', text, flags=re.I)
    text = re.sub(r'#include "anim\.h"\n(#include "anim\.h"\n)+',
                  '#include "anim.h"\n', text)
    cpp.write_text(text)
    if '#include "anim.h"' not in cpp.read_text():
        raise SystemExit("prepare_anim: anim.cpp is not routed at anim.h")

    header = root / "anim.h"
    htext = header.read_text()
    htext = re.sub(r'#include[ \t]*"type\.h"[ \t]*\n',
                   '#include "animstub.h"\n', htext, flags=re.I)
    htext = re.sub(r'#include "animstub\.h"\n(#include "animstub\.h"\n)+',
                   '#include "animstub.h"\n', htext)
    header.write_text(htext)
    if '#include "animstub.h"' not in header.read_text():
        raise SystemExit("prepare_anim: anim.h is not routed at animstub.h")

    for name in ("anim.cpp", "anim.h"):
        body = strip_comments((root / name).read_text())
        for bad in FORBIDDEN:
            for spelling in ('#include "%s"' % bad, '#include\t"%s"' % bad):
                if spelling in body:
                    raise SystemExit(
                        "prepare_anim: %s still includes %s" % (name, bad))

    source = strip_comments(cpp.read_text())
    for marker in CPP_MEMBERS:
        if marker not in source:
            raise SystemExit(
                "prepare_anim: %r is missing from the source" % marker)
    hsource = strip_comments(header.read_text())
    for marker in HEADER_MEMBERS:
        if marker not in hsource:
            raise SystemExit(
                "prepare_anim: %r is missing from the header" % marker)

    stub = strip_comments((root / "animstub.h").read_text())
    for marker in CLOSURE:
        if marker not in stub:
            raise SystemExit(
                "prepare_anim: the stub does not carry %r" % marker)

    for tu in ("anim.cpp", "animstub.cpp"):
        errors = compile_errors(root, tu)
        if errors:
            raise SystemExit(
                "prepare_anim: %d errors remain in %s" % (errors, tu))

    print("prepare_anim: function.h routed at anim.h, type.h at "
          "the closure stub; extraction compiles to 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
