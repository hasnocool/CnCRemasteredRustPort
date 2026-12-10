#!/usr/bin/env python3
"""Prepare the `monoc_td` (Tiberian Dawn) extraction for cpp2rust.

`TIBERIANDAWN/MONOC.CPP` includes `function.h`, the umbrella over
the whole game. Measured with `tools/measure_units.py --defines
shipped`: **284 own live lines**, reaching only `MonoClass`. What
the pre-pass does:

1. derives `monoc.h` from the pristine `MONOC.H`, inserting
   `#include "monocstub.h"` after the include guard (the stub
   carries the mono RAM backing store);
2. drops the `.cpp`'s `function.h` umbrella include (the stub
   rides in via `monoc.h`) and routes `MonoSegment`'s physical
   `0x000b0000` initializer at `MonoStub_Page(0)` instead of an
   address no modern process can touch;
3. asserts every shipped live member and the `CharData` table are
   still present, no umbrella include survives, and the physical
   address is gone from the code;
4. compiles the extraction under the exact flags `regen_monoc_td.sh`
   uses and requires 0 errors.

Deterministic and byte-stable from the pristine sources.

Usage: prepare_monoc_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "monoc_td"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "MONOC.CPP"
PRISTINE_H = ROOT / "CnC_Remastered_Collection" / "TIBERIANDAWN" / "MONOC.H"

MEMBERS = (
    "MonoClass::MonoClass(void)",
    "MonoClass::~MonoClass(void)",
    "MonoClass::Draw_Box(int x, int y, int w, int h, char attrib, BoxStyleType thick)",
    "MonoClass::Set_Cursor(int x, int y)",
    "MonoClass::Clear(void)",
    "MonoClass::Scroll(int lines)",
    "MonoClass::Printf(char const *text, ...)",
    "MonoClass::Print(char const *ptr)",
    "MonoClass::Text_Print(char const *text, int x, int y, char attrib)",
    "MonoClass::operator = (MonoClass const & src)",
    "MonoClass::View(void)",
    "void Mono_Set_Cursor(int x, int y)",
    "int Mono_Printf(char const *string, ...)",
    "void Mono_Clear_Screen(void)",
    "void Mono_Text_Print(void const *text, int x, int y, int attrib)",
    "void Mono_Draw_Rect(int x, int y, int w, int h, int attrib, int thick)",
    "void Mono_Print(void const *text)",
    "int Mono_X(void)",
    "int Mono_Y(void)",
    "void Mono_Put_Char(char , int )",
    "void Mono_Scroll(int )",
    "void Mono_View_Page(int )",
    "{0xDA,0xC4,0xBF,0xB3,0xD9,0xC4,0xC0,0xB3}",
    "{0xC9,0xCD,0xBB,0xBA,0xBC,0xCD,0xC8,0xBA}",
)

MONOSEGMENT = "void * MonoClass::MonoSegment = (void*)0x000b0000;"
MONOSEGMENT_STUB = "void * MonoClass::MonoSegment = (void*)MonoStub_Page(0);"


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def derive_header(text: str) -> str:
    anchor = "#define MONOC_H\n"
    if text.count(anchor) != 1:
        raise SystemExit("prepare_monoc_td: MONOC_H guard not found verbatim")
    return text.replace(anchor, anchor + '\n#include "monocstub.h"\n', 1)


def derive_cpp(text: str) -> str:
    old = '#include\t"function.h"\n'
    if text.count(old) != 1:
        raise SystemExit("prepare_monoc_td: function.h include not found verbatim")
    text = text.replace(old, "", 1)
    if text.count(MONOSEGMENT) != 1:
        raise SystemExit("prepare_monoc_td: MonoSegment initializer not found verbatim")
    return text.replace(MONOSEGMENT, MONOSEGMENT_STUB, 1)


def compile_check(root: Path):
    for name in ("monoc.cpp", "monocstub.cpp"):
        out = Path(f"/tmp/cnc_monoc_td_prepare_{name}.o")
        cmd = [
            "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
            "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I", str(root),
            "-isystem", str(ROOT / "cpp" / "win32shim"),
            "-c", str(root / name), "-o", str(out),
        ]
        proc = subprocess.run(cmd, capture_output=True, text=True)
        if proc.returncode != 0:
            raise SystemExit(
                f"prepare_monoc_td: compile check failed for {name}\n{proc.stderr[-4000:]}")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    header = derive_header(PRISTINE_H.read_text())
    cpp = derive_cpp(PRISTINE_CPP.read_text())
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit(f"prepare_monoc_td: missing body {member!r}")
    code = strip_comments(cpp) + strip_comments(header)
    for bad in ("function.h", "0x000b0000"):
        if bad in code:
            raise SystemExit(f"prepare_monoc_td: {bad!r} survived in code")
    (root / "monoc.h").write_text(header)
    (root / "monoc.cpp").write_text(cpp)
    compile_check(root)
    print(f"prepare_monoc_td: wrote {root / 'monoc.h'} ({len(header)} bytes) and "
          f"{root / 'monoc.cpp'} ({len(cpp)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
