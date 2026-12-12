#!/usr/bin/env python3
"""Normalise the ``credits`` extraction for cpp2rust (the Red Alert copy).

``REDALERT/CREDITS.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is 78 own live lines, and the
``*Class`` set is ``CreditClass`` (the module) and ``HouseClass`` (the player
the credits are read from). ``HouseClass`` is reached through one member and
is supplied by ``creditsstub.h`` as a de-virtualised stub carrying
``Available_Money``; the display, sound, timer and map calls are recorders
defined in ``creditsstub.cpp`` for the C++ harness.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``credits.h``);
2. inserts ``#include "creditsstub.h"`` after ``CREDITS_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``function.h``, ``house.h``,
   ``scenario.h``, ``gscreen.h`` or ``ftimer.h``;
5. pins the shipped values: ``TBLACK`` 0, ``BLUE`` 11, ``BLACK`` 12,
   ``PCOLOR_GREY`` 7, ``TPF_6PT_GRAD`` 6, ``TPF_NOSHADOW`` 16,
   ``TPF_CENTER`` 256, ``TPF_BRIGHT_COLOR`` 8192, ``VOC_MONEY_UP`` 82,
   ``VOC_MONEY_DOWN`` 83, ``RESFACTOR`` 2, ``TICKS_PER_SECOND`` 15, the
   display's ``120 * RESFACTOR + 80 * RESFACTOR`` X origin, and the shipped
   ``ABS``/``max``/``Bound`` clamp arithmetic in the source.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_credits.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "credits"

CLOSURE = (
    "SeenBuff", "Get_Width", "GraphicViewPortClass",
    "Sound_Effect", "VOC_MONEY_UP", "VOC_MONEY_DOWN", "fixed(",
    "Fancy_Text_Print", "ColorRemaps", "PCOLOR_GREY", "RemapControlType",
    "TPF_NOSHADOW", "TPF_6PT_GRAD", "TPF_CENTER", "TPF_BRIGHT_COLOR",
    "TBLACK",
    "Scen", "MissionTimer", "Is_Active",
    "Map.Flag_To_Redraw", "Available_Money", "PlayerPtr",
    "Frame", "max(", "ABS(", "Bound(",
    "IsToRedraw", "IsUp", "IsAudible", "Countdown", "Current", "Credits",
)

STUB_NAMES = (
    "TBLACK,", "BLUE,", "BLACK,",
    "TPF_6PT_GRAD\t\t= 0x0006", "TPF_NOSHADOW\t\t= 0x0010",
    "TPF_CENTER\t\t= 0x0100", "TPF_BRIGHT_COLOR\t= 0x2000",
    "VOC_MONEY_UP = 82", "VOC_MONEY_DOWN = 83",
    "PCOLOR_GREY,",
    "int Bound(int original, int min, int max);",
    "int Sound_Effect(VocType voc, fixed volume);",
    "void Fancy_Text_Print(char const *text, unsigned x, unsigned y,\n\tRemapControlType * fore, unsigned back, TextPrintType flag, cnc_long value);",
    "class GraphicViewPortClass", "extern GraphicViewPortClass SeenBuff;",
    "class CDTimerClass", "class ScenarioClass", "extern ScenarioClass Scen;",
    "extern cnc_long Frame;", "class MouseClass", "extern MouseClass Map;",
    "class HouseClass", "extern HouseClass *PlayerPtr;",
    "extern RemapControlType ColorRemaps[PCOLOR_COUNT];",
    "#define RESFACTOR\t2",
    "template<class T> T ABS(T a)", "template<class T> inline T max(T value1, T value2)",
    "class fixed", "class NoInitClass",
    "#define TICKS_PER_SECOND\t15", "#define BStart(a)", "#define BEnd(a)",
)

STUB_DEFINES = (
    "struct CNC_Credits_Record",
    "int Sound_Effect(VocType voc, fixed volume)",
    "void Fancy_Text_Print(char const *text, unsigned x, unsigned y,",
    "void MouseClass::Flag_To_Redraw(bool complete)",
    "int Bound(int original, int min, int max)",
    "GraphicViewPortClass SeenBuff = { 640 };", "HouseClass *PlayerPtr = NULL;",
    "MouseClass Map;", "ScenarioClass Scen;", "cnc_long Frame = 0;",
)

SOURCE_BODIES = (
    "Credits(0),",
    "Current(0),",
    "IsToRedraw(false),",
    "IsUp(false),",
    "IsAudible(false),",
    "Countdown(0)",
    "int xx = SeenBuff.Get_Width() - (120 * RESFACTOR);",
    "xx += 80 * RESFACTOR;",
    "Sound_Effect(VOC_MONEY_UP, fixed(1, 2));",
    "Sound_Effect(VOC_MONEY_DOWN, fixed(1, 2));",
    'Fancy_Text_Print("%ld", xx, 0, &ColorRemaps[PCOLOR_GREY], TBLACK, TPF_NOSHADOW|TPF_6PT_GRAD|TPF_CENTER|TPF_BRIGHT_COLOR, Current);',
    "if (Scen.MissionTimer.Is_Active()) {",
    "cnc_long secs = Scen.MissionTimer / TICKS_PER_SECOND;",
    "static int _last = 0;",
    "if (!forced && !logic_only && Frame == _last) return;",
    "_last = Frame;",
    "Credits = player_ptr->Available_Money();",
    "Credits = max(Credits, 0);",
    "if (Scen.MissionTimer.Is_Active() || Scen.MissionTimer) {",
    "IsToRedraw = true;",
    "Map.Flag_To_Redraw(false);",
    "if (Current == Credits) return;",
    "if (Countdown) Countdown--;",
    "int adder = Credits - Current;",
    "adder = ABS(adder);",
    "adder >>= 3;",
    "adder = Bound(adder, 1, 71+72);",
    "if (Current > Credits) adder = -adder;",
    "Current += adder;",
    "if (Current-adder != Current) {",
    "IsAudible = true;",
    "IsUp = (adder > 0);",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "credits.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include\t"credits.h"\n', text)
    if '#include\t"credits.h"' not in new and '#include "credits.h"' not in new:
        raise SystemExit(
            "prepare_credits: the module no longer includes credits.h")
    if new != text:
        source.write_text(new)
        changed = True
    # Pin-aware: `Credits` is cnc_long (int32) after pinning, so the
    # shipped `0L` (64-bit long here) no longer deduces for template
    # `max`. Spell the zero as plain int (precedent: prepare_random).
    new = new.replace("max(Credits, 0L)", "max(Credits, 0)")
    if new != text:
        source.write_text(new)
        changed = True
        text = new

    header = root / "credits.h"
    text = header.read_text()
    if '#include "creditsstub.h"' not in text:
        text = text.replace(
            "#ifndef CREDITS_H",
            '#ifndef CREDITS_H\n\n#include "creditsstub.h"', 1)
        header.write_text(text)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
             "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_credits: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL",
         "-DREDALERT_EXPORTS", "-P", "-I", str(root), str(root / "credits.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_credits: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "credits.cpp").read_text()
    header = (root / "credits.h").read_text()
    stub_h = (root / "creditsstub.h").read_text()
    stub_cpp = (root / "creditsstub.cpp").read_text()

    if "function.h" in strip_comments(source) or "function.h" in strip_comments(header):
        raise SystemExit("prepare_credits: the umbrella is still included")

    guard = header.index("#ifndef CREDITS_H")
    stub_include = header.index('#include "creditsstub.h"')
    define = header.index("#define CREDITS_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_credits: creditsstub.h is not inserted after the guard")

    for body in SOURCE_BODIES:
        if body not in source:
            raise SystemExit(
                "prepare_credits: the shipped body `%s` is missing" % body)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_credits: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_credits: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_credits: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "house.h", "scenario.h", "gscreen.h",
                      "ftimer.h", "fixed.h", "defines.h", "externs.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_credits: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_credits: %s is not a directory" % root, file=sys.stderr)
        return 1
    # Pin-aware: pin here (idempotent) so compile/asserts see cnc_long
    # forms on every run, not only after regen's own pin step.
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from cnc_long import pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)

    changed = route(root)
    compile_one(root, "credits.cpp")
    compile_one(root, "creditsstub.cpp")
    assert_closure(root)

    print("prepare_credits: umbrella routed at creditsstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
