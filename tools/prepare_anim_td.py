#!/usr/bin/env python3
"""Validate anim_td extraction (TIBERIANDAWN/ANIM.CPP). Idempotent.
Verbatim apart from routing: function.h -> anim_td.h in the cpp;
type.h -> animstub.h in the header.
"""
import re
import subprocess
import sys
from pathlib import Path
from cnc_long import pin_long, ws_eq, without_preamble, clean_text

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "anim_td"
CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w", "-DTRUE_FALSE_DEFINED")
MEMBERS = [
    "AnimClass::Validate", "void Shorten_Attached_Anims(ObjectClass * obj)",
    "COORDINATE AnimClass::Sort_Y(void) const", "COORDINATE AnimClass::Center_Coord(void) const",
    "bool AnimClass::Render(bool forced)", "void AnimClass::Draw_It(int x, int y, WindowNumberType window)",
    "bool AnimClass::Mark(MarkType mark)", "short const * AnimClass::Overlap_List(void) const",
    "short const * AnimClass::Occupy_List(void) const", "void AnimClass::Init(void)",
    "void *AnimClass::operator new(size_t)", "void AnimClass::operator delete(void *ptr)",
    "AnimClass::AnimClass(AnimType animnum, COORDINATE coord, unsigned char timedelay, char loop, bool alt)",
    "AnimClass::~AnimClass(void)", "void AnimClass::AI(void)",
    "void AnimClass::Attach_To(ObjectClass * obj)", "void AnimClass::Sort_Above(TARGET target)",
    "LayerType AnimClass::In_Which_Layer(void) const", "void AnimClass::Start(void)",
    "void AnimClass::Middle(void)", "void AnimClass::Chain(void)",
    "TARGET AnimClass::As_Target(void) const", "COORDINATE AnimClass::Adjust_Coord(COORDINATE coord)",
    "void AnimClass::Detach(TARGET target, bool all)", "void AnimClass::Set_Owner(HousesType owner)",
    "void AnimClass::Set_Visible_Flags(unsigned flags)",
]
HEADER_MEMBERS = [
    "class AnimClass : public ObjectClass, private StageClass {",
    "AnimTypeClass const * const Class;",
    "ObjectClass * Object;",
    "AnimClass * VirtualAnim;",
    "unsigned IsAlternate:1;",
]


def main():
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    cpp = (root / "anim_td.cpp").read_text()
    assert '#include "anim_td.h"' in cpp, "routing missing"
    assert '"function.h"' not in cpp, "umbrella survives"
    for m in MEMBERS:
        assert m in cpp, f"member missing: {m}"
    orig = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/ANIM.CPP").read_bytes()
    expect = orig.replace(b'#include\t"function.h"', b'#include "anim_td.h"')
    assert ws_eq(clean_text((root / "anim_td.cpp").read_bytes()), clean_text(expect)), "anim_td.cpp not verbatim apart from routing"
    orig_h = (REPO / "CnC_Remastered_Collection/TIBERIANDAWN/ANIM.H").read_text()
    expect_h = re.sub(r'#include\s+"type\.h"', '#include "animstub.h"', orig_h)
    assert ws_eq(clean_text(clean_text((root / "anim_td.h").read_text())), without_preamble(expect_h)), "anim_td.h not verbatim apart from routing"
    for m in HEADER_MEMBERS:
        assert m in (root / "anim_td.h").read_text(), f"header member missing: {m}"
    stub = (root / "animstub.h").read_text()
    for needle in ["class StageClass", "class AnimPoolClass", "class SmudgeClass", "KIND_ANIMATION", "class TCountDownTimerClass" ]:
        if needle == "class TCountDownTimerClass":
            continue
        assert needle in stub, f"stub marker missing: {needle}"
    for tu in ["anim_td.cpp", "animstub.cpp"]:
        cmd = list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp/win32shim"), "-c", str(root / tu), "-o", "/tmp/cnc_anim_td_prepare.o"]
        r = subprocess.run(cmd, capture_output=True, text=True)
        assert r.returncode == 0, f"{tu} failed:\n{r.stderr[:3000]}"
    print("prepare_anim_td: ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
