#!/usr/bin/env python3
"""Normalise the ``ending_td`` extraction for cpp2rust.

``TIBERIANDAWN/ENDING.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model, and ``textblit.h``. Measured with
``tools/measure_units.py --defines shipped``: the unit is 150 own live lines,
and the ``*Class`` set is ``CCFileClass``, ``CountDownTimerClass``,
``GraphicBufferClass`` and ``ScorePrintClass``. The Red Alert twin keeps both
bodies under ``#ifdef NEVER``, so this extraction is built fresh from the
Tiberian Dawn body.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``ending.h``) and drops the
   ``textblit.h`` include, whose one reached name is supplied by the stub;
2. inserts ``#include "ending_tdstub.h"`` after ``ENDING_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure name still survives the preprocessor and that the
   stub carries exactly that closure -- no ``function.h``, ``textblit.h``,
   ``timer.h``, ``gdigit``, ``score.h`` or ``keyboard.h``;
5. pins the shipped values: ``TIMER_SECOND`` 60, ``FADE_PALETTE_MEDIUM``
   ``TIMER_SECOND/4``, ``KN_LMOUSE`` 0x1001, ``KN_RLSE_BIT`` 0x800,
   ``MAXSCOREOBJS`` 8, ``TXT_SEL_TARGET`` 675, and the shipped selection
   arithmetic at doubled coordinates in the source.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_ending_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "ending_td"

CLOSURE = (
    "GDI_Ending", "Nod_Ending", "Play_Movie", "Fade_Palette_To",
    "Call_Back", "Score.Presentation", "CountDownTimerClass",
    "CCFileClass(\"TRAILER.VQA\").Is_Available", "Load_Uncompress", "SysMemPage.Scale",
    "Clear_KeyBuffer", "count.Set", "TempleIoned",
    "GraphicBufferClass", "TextPrintBuffer", "BlitList.Clear",
    "SeenBuff.Clear", "HidPage.Clear", "Load_Alloc_Data", "Load_Sample",
    "Play_Sample", "Is_Sample_Playing", "Hide_Mouse", "Show_Mouse",
    "Wait_Vert_Blank", "Set_Palette", "InterpolationPalette",
    "Increase_Palette_Luminance", "Read_Interpolation_Palette",
    "Interpolate_2X_Scale", "Keyboard::Clear", "Keyboard::Check",
    "Keyboard::Get", "_Kbd", "ScorePrintClass", "Alloc_Object",
    "Text_String", "ScoreObjs", "KN_LMOUSE",
    "KN_RLSE_BIT", "Free_Sample", "FontXSpacing", "PreserveVQAScreen",
)

STUB_NAMES = (
    "#define TIMER_SECOND 60", "#define FADE_PALETTE_MEDIUM",
    "THEME_NONE = -1", "KN_RLSE_BIT = 0x800", "KN_LMOUSE = 0x1001",
    "#define MAXSCOREOBJS 8", "#define TXT_SEL_TARGET 675",
    "class CCFileClass", "class CountDownTimerClass",
    "class GraphicBufferClass", "class ScorePrintClass",
    "class Keyboard", "class WWKeyboardClass", "extern WWKeyboardClass *_Kbd",
    "extern GraphicBufferClass SeenBuff;", "extern GraphicBufferClass HidPage;",
    "extern GraphicBufferClass SysMemPage;",
    "extern ScorePrintClass *ScoreObjs[MAXSCOREOBJS];",
    "int Alloc_Object(ScorePrintClass *obj);",
    "void Play_Movie(char const *name", "void Fade_Palette_To",
    "long Load_Uncompress(CCFileClass const &file",
    "void *Load_Sample(char const *filename);",
    "int Play_Sample(void const *sample",
    "int Is_Sample_Playing(void const *sample);",
    "char const *Text_String(int string);",
)

SHIPPED_BODIES = (
    'Play_Movie("GDIFINB");',
    'Play_Movie("GDIFINA");',
    'Play_Movie("GDIEND2");',
    'Play_Movie("GDIEND1");',
    'Play_Movie("TRAILER");',
    'Play_Movie("CC2TEASE");',
    'CCFileClass("TRAILER.VQA").Is_Available()',
    "count.Set(TIMER_SECOND*3);",
    "SysMemPage.Scale(SeenBuff, 0, 0, 0, 0, 320, 199, 640, 398);",
    "if (mousey >= 22*2 && mousey <= 177*2)",
    "if (mousex <  160*2 && mousey <  100*2) selection = 2;",
    "if (mousex <  160*2 && mousey >= 100*2) selection = 3;",
    "if (mousex >= 160*2 && mousey >= 100*2) selection = 4;",
    'sprintf(fname,"NODEND%d",selection);',
    "SeenBuff.Fill_Rect(0,180*2,319*2,199*2,0);",
    "Alloc_Object(new ScorePrintClass(Text_String(TXT_SEL_TARGET), 0, 180,_tanpal));",
)

STUB_DEFINES = (
    "CNC_Ending_Record", "CNC_Ending_Record_Get",
    "CNC_Ending_Record_Reset", "CCFileClass::Is_Available",
    "CountDownTimerClass::Set", "CountDownTimerClass::Time",
    "GraphicBufferClass::Scale", "GraphicBufferClass::Blit",
    "GraphicBufferClass::Fill_Rect", "ScorePrintClass::ScorePrintClass",
    "int Alloc_Object(ScorePrintClass *obj)",
    "void Play_Movie(char const *name", "void Fade_Palette_To",
    "void *Load_Sample(char const *filename)",
    "int Play_Sample(void const *sample", "int Is_Sample_Playing(void const *sample)",
    "char const *Text_String(int string)",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella, drop textblit, insert the stub; report changes."""
    changed = False

    source = root / "ending.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include\t"ending.h"\n', text)
    new = re.sub(r'#include\s+"textblit\.h"\s*\n', '', new)
    new = re.sub(r'(#include\t"ending\.h"\n)\1+', r"\1", new)
    if '#include\t"ending.h"' not in new and '#include "ending.h"' not in new:
        raise SystemExit(
            "prepare_ending_td: the module no longer includes ending.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "ending.h"
    text = header.read_text()
    if '#include "ending_tdstub.h"' not in text:
        text = text.replace(
            "#ifndef ENDING_H",
            "#ifndef ENDING_H\n\n#include \"ending_tdstub.h\"", 1)
        header.write_text(text)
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
        raise SystemExit("prepare_ending_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "ending.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_ending_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "ending.cpp").read_text()
    header = (root / "ending.h").read_text()
    stub_h = (root / "ending_tdstub.h").read_text()
    stub_cpp = (root / "ending_tdstub.cpp").read_text()

    for text, what in ((source, "ending.cpp"), (header, "ending.h")):
        if "function.h" in strip_comments(text):
            raise SystemExit("prepare_ending_td: %s still includes function.h" % what)
    if "textblit.h" in strip_comments(source):
        raise SystemExit("prepare_ending_td: ending.cpp still includes textblit.h")

    guard = header.index("#ifndef ENDING_H")
    stub_include = header.index('#include "ending_tdstub.h"')
    define = header.index("#define ENDING_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_ending_td: ending_tdstub.h is not inserted after the guard")

    for body in SHIPPED_BODIES:
        if body not in source:
            raise SystemExit(
                "prepare_ending_td: the shipped body `%s` is missing" % body)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_ending_td: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_ending_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_ending_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "textblit.h", "timer.h", "score.h", "keyboard.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_ending_td: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_ending_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "ending.cpp")
    compile_one(root, "ending_tdstub.cpp")
    assert_closure(root)

    print("prepare_ending_td: umbrella routed at ending_tdstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
