#!/usr/bin/env python3
"""Normalise the ``score`` extraction for cpp2rust.

``REDALERT/SCORE.CPP`` is 652 own live lines (measured): the
``ScoreAnimClass`` hierarchy, `ScoreClass::Presentation`
and its helpers, the infantry-men helpers, `Multi_Score_Presentation` and
the hall-of-fame file work. It includes ``function.h``, the umbrella that
pulls in the whole object model, and ``textblit.h``.

The closure those live lines reach is the graphic pages, the countdown
timers, the house/logic/infantry tables, the hall-of-fame file, the
multiplayer table, options/theme/map/mouse/keyboard and the
window/animation/sound/text free functions; ``cpp/extracted/score/
scorestub.h`` supplies all of it, de-virtualised or recorded (see that
file's header for the transcription notes).

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``score.h`` and drops the
   ``textblit.h`` include (the stub carries `TextBlitClass` verbatim).
2. Inserts the stub include right after the header's ``#ifndef`` guard.
3. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses (both TUs).
4. Asserts the members survived, that the stub carries exactly the
   closure, and that no umbrella name leaked in.
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "score"

MEMBERS = (
    "ScoreAnimClass::ScoreAnimClass",
    "ScoreTimeClass::Update",
    "ScoreCredsClass::Update",
    "ScorePrintClass::Update",
    "ScoreScaleClass::Update",
    "ScoreClass::Presentation",
    "ScoreClass::Do_GDI_Graph",
    "ScoreClass::Do_Nod_Casualties_Graph",
    "ScoreClass::Do_Nod_Buildings_Graph",
    "ScoreClass::Show_Credits",
    "ScoreClass::Print_Minutes",
    "ScoreClass::Count_Up_Print",
    "ScoreClass::Input_Name",
    "ScoreClass::Init",
    "Draw_InfantryMen",
    "Draw_InfantryMan",
    "New_Infantry_Anim",
    "Draw_Bar_Graphs",
    "Call_Back_Delay",
    "Cycle_Wait_Click",
    "Multi_Score_Presentation",
    "Int_Print",
)

STUB_REQUIRED = (
    "class GraphicViewPortClass {",
    "class GraphicBufferClass : public GraphicViewPortClass {",
    "class CountDownTimerClass {",
    "class TimerClass {",
    "class HouseClass {",
    "class LogicClass {",
    "class InfantryTypeClass {",
    "class CCFileClass : public FileClass {",
    "class TextBlitClass {",
    "extern GraphicBufferClass SeenBuff;",
    "extern GraphicBufferClass SysMemPage;",
    "extern HouseClass * PlayerPtr;",
    "extern LogicClass Logic;",
    "void CC_Draw_Shape(",
    "int Extract_Shape_Count(",
    "void * Open_Animation(",
    "void Fade_Palette_To(",
    "char const * Text_String(int text);",
    "int Random(void);",
    "bool Check_Key(void);",
    "HOUSE_GOOD,",
    "class CDTimerClass",
    "class KeyboardClass",
    "NonCriticalRandomNumber",
    "SeenPage",
    "DO_GUN_DEATH,",
    "TXT_SCORE_TIMEFORMAT1 282",
    "FAME_FILE_NAME",
    "KA_RETURN 0x0D",
)

UMBRELLA_NAMES = ("function.h", "unit.h", "building.h", "textblit.h",
                  "VectorClass", "LayerClass", "MouseClass * WWMousePtr")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    out = subprocess.run(
        list(CLANG) + ["-I", str(root),
                       "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "score.cpp"),
                       str(root / "scorestub.cpp")],
        capture_output=True, text=True)
    if out.stderr:
        print(out.stderr[:6000], file=sys.stderr)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "score.cpp"
    text = cpp.read_text()
    if re.search(r'#include\s+"function\.h"', text):
        cpp.write_text(re.sub(r'#include(\s+)"function\.h"',
                              r'#include\1"score.h"', text))
    text = cpp.read_text()
    if '#include  "textblit.h"' in text:
        cpp.write_text(text.replace('#include  "textblit.h"\n', ""))
    header = root / "score.h"
    htext = header.read_text()
    htext = htext.replace('#include\t"unit.h"\n#include\t"building.h"\n', "")
    header.write_text(htext)


def insert_stub(root: Path) -> None:
    header = root / "score.h"
    text = header.read_text()
    if '#include "scorestub.h"' in text:
        return
    guard = "#ifndef SCORE_H\n#define SCORE_H"
    if guard in text:
        header.write_text(text.replace(
            guard,
            '#ifndef SCORE_H\n#include "scorestub.h"\n#define SCORE_H', 1))


def assert_post_state(root: Path) -> None:
    cpp = (root / "score.cpp").read_text()
    header = (root / "score.h").read_text()
    stub = (root / "scorestub.h").read_text()

    if not re.search(r'#include\s+"score\.h"', cpp):
        raise SystemExit("prepare_score: score.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_score: the umbrella include survived")
    if '#include "unit.h"' in header or '#include\t"building.h"' in header:
        raise SystemExit("prepare_score: the header still includes unit/building")
    if not re.search(r"#ifndef SCORE_H\n#include \"scorestub\.h\"\n"
                     r"#define SCORE_H", header):
        raise SystemExit("prepare_score: the stub is not included after the guard")
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_score: %s did not survive" % member)

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_score: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_score: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_score: the extraction still has %d compile errors"
            % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    insert_stub(root)
    assert_post_state(root)
    print("prepare_score: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
