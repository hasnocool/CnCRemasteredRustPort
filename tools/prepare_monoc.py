#!/usr/bin/env python3
"""Prepare the `monoc` (Red Alert) extraction for cpp2rust.

`REDALERT/MONOC.CPP` includes `function.h`, the umbrella over the whole
game. Measured with `tools/measure_units.py --defines shipped`: **423
own live lines**, reaching only `MonoClass`. What the pre-pass does:

1. derives `monoc.h` from the pristine `MONOC.H`, inserting
   `#include "monocstub.h"` after the include guard (the stub carries
   `Text_String`, the `min`/`max` macros and the mono RAM backing
   store) and routing `Raw_Ptr` at `MonoStub_Page` instead of the
   physical `0xB0000` address no modern process can touch;
2. routes the `.cpp`'s `function.h` include at `monocstub.h`;
3. asserts every shipped member and the `CharData` table are still
   present, no umbrella include survives, and `0xB0000` is gone from
   the header code;
4. compiles the extraction under the exact flags `regen_monoc.sh`
   uses and requires 0 errors.

Deterministic and byte-stable from the pristine sources.

Usage: prepare_monoc.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT = ROOT / "cpp" / "extracted" / "monoc"
PRISTINE_CPP = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "MONOC.CPP"
PRISTINE_H = ROOT / "CnC_Remastered_Collection" / "REDALERT" / "MONOC.H"

MEMBERS = (
    "MonoClass::MonoClass(void)",
    "MonoClass::~MonoClass(void)",
    "MonoClass::Pan(int cols)",
    "MonoClass::Sub_Window(int x, int y, int w, int h)",
    "MonoClass::Draw_Box(int x, int y, int w, int h, MonoAttribute attrib, BoxStyleType thick)",
    "MonoClass::Set_Cursor(int x, int y)",
    "MonoClass::Clear(void)",
    "MonoClass::Fill_Attrib(int x, int y, int w, int h, MonoAttribute attrib)",
    "MonoClass::Scroll(int lines)",
    "MonoClass::Printf(char const *text, ...)",
    "MonoClass::Printf(int text, ...)",
    "MonoClass::Print(char const * ptr)",
    "MonoClass::Text_Print(char const *text, int x, int y, MonoAttribute attrib)",
    "MonoClass::Text_Print(int text, int x, int y, MonoAttribute attrib)",
    "MonoClass::Print(int text)",
    "MonoClass::operator = (MonoClass const & src)",
    "MonoClass::View(void)",
    "void Mono_Set_Cursor(int x, int y)",
    "int Mono_Printf(char const * string, ...)",
    "void Mono_Clear_Screen(void)",
    "void Mono_Text_Print(void const *text, int x, int y, int attrib)",
    "void Mono_Draw_Rect(int x, int y, int w, int h, int attrib, int thick)",
    "void Mono_Print(void const *text)",
    "int Mono_X(void)",
    "int Mono_Y(void)",
    "int Mono_Printf(int string, ...)",
    "{0xDA,0xC4,0xBF,0xB3,0xD9,0xC4,0xC0,0xB3}",
    "{0xC9,0xCD,0xBB,0xBA,0xBC,0xCD,0xC8,0xBA}",
)

RAW_PTR = "\t\tMonoPageType * Raw_Ptr(int page) const {\n\t\t\treturn &((MonoPageType *)0xB0000)[page];\n\t\t}"
RAW_PTR_STUB = "\t\tMonoPageType * Raw_Ptr(int page) const {\n\t\t\treturn (MonoPageType *)MonoStub_Page(page);\n\t\t}"


def strip_comments(text):
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def derive_header(text: str) -> str:
    anchor = "#define MONOC_Hx\n"
    if text.count(anchor) != 1:
        raise SystemExit("prepare_monoc: MONOC_Hx guard not found verbatim")
    text = text.replace(anchor, anchor + '\n#include "monocstub.h"\n', 1)
    if text.count(RAW_PTR) != 1:
        raise SystemExit("prepare_monoc: Raw_Ptr body not found verbatim")
    return text.replace(RAW_PTR, RAW_PTR_STUB, 1)


def derive_cpp(text: str) -> str:
    # Drop the umbrella include; the stub rides in via monoc.h. A second
    # stub inclusion after the system headers re-asserts the min/max
    # macros glibc's stdlib header undefines (see monocstub.h).
    old = '#include\t"function.h"\n'
    if text.count(old) != 1:
        raise SystemExit("prepare_monoc: function.h include not found verbatim")
    text = text.replace(old, "", 1)
    anchor = '#include\t<string.h>\n'
    if text.count(anchor) != 1:
        raise SystemExit("prepare_monoc: string.h include not found verbatim")
    return text.replace(anchor, anchor + '#include\t"monocstub.h"\n', 1)


def compile_check(root: Path):
    for name in ("monoc.cpp", "monocstub.cpp"):
        out = Path(f"/tmp/cnc_monoc_prepare_{name}.o")
        cmd = [
            "clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
            "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I", str(root),
            "-isystem", str(ROOT / "cpp" / "win32shim"),
            "-c", str(root / name), "-o", str(out),
        ]
        proc = subprocess.run(cmd, capture_output=True, text=True)
        if proc.returncode != 0:
            raise SystemExit(
                f"prepare_monoc: compile check failed for {name}\n{proc.stderr[-4000:]}")


def main():
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    header = derive_header(PRISTINE_H.read_text())
    cpp = derive_cpp(PRISTINE_CPP.read_text())
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit(f"prepare_monoc: missing body {member!r}")
    code = strip_comments(cpp) + strip_comments(header)
    for bad in ("function.h", "0xB0000"):
        if bad in code:
            raise SystemExit(f"prepare_monoc: {bad!r} survived in code")
    (root / "monoc.h").write_text(header)
    (root / "monoc.cpp").write_text(cpp)
    compile_check(root)
    print(f"prepare_monoc: wrote {root / 'monoc.h'} ({len(header)} bytes) and "
          f"{root / 'monoc.cpp'} ({len(cpp)} bytes), compiles clean")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
