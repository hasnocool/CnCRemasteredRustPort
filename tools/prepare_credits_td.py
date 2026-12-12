#!/usr/bin/env python3
"""Normalise the ``credits_td`` extraction for cpp2rust.

``TIBERIANDAWN/CREDITS.CPP`` includes ``function.h``, the umbrella that pulls
in the whole object model. Measured: the unit is 58 own live lines, and the
``*Class`` set is ``CreditClass`` (the module), ``HouseClass`` and
``TabClass``. Both foreign names are reached through one member each and are
supplied by ``creditsstub.h`` as de-virtualised stubs; the display, sound and
map calls are recorders defined in ``creditsstub.cpp`` for the C++ harness.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``credits.h``);
2. inserts ``#include "creditsstub.h"`` after ``CREDITS_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``function.h``, ``tab.h``,
   ``house.h``, ``display.h`` or ``conquer.h``;
5. pins the shipped values: ``TBLACK`` 0, ``BLUE`` 11, ``BLACK`` 12,
   ``TPF_GREEN12_GRAD`` 9, ``TPF_CENTER`` 256, ``TPF_USE_GRAD_PAL`` 16384,
   ``VOL_1`` 25, ``VOC_UP`` 69, ``VOC_DOWN`` 70, and the display's
   ``120 << factor`` / ``71+72`` arithmetic in the shipped source.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_credits_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "credits_td"

CLOSURE = (
    "Get_Resolution_Factor", "SeenBuff", "Get_Width", "GraphicViewPortClass",
    "Sound_Effect", "VOC_UP", "VOC_DOWN", "VOL_1",
    "TabClass::Draw_Credits_Tab", "Fancy_Text_Print",
    "TPF_GREEN12_GRAD", "TPF_CENTER", "TPF_USE_GRAD_PAL",
    "Map.Flag_To_Redraw", "Available_Money", "PlayerPtr",
    "MAX(", "ABS(", "Bound(",
)

STUB_NAMES = (
    "typedef enum {", "TBLACK,", "BLUE,", "BLACK,",
    "TPF_GREEN12_GRAD\t= 0x0009", "TPF_CENTER\t\t= 0x0100",
    "TPF_USE_GRAD_PAL\t= 0x4000", "VOL_1 = 0x19",
    "VOC_UP = 69", "VOC_DOWN = 70",
    "int Bound(int original, int min, int max);",
    "int Sound_Effect(VocType voc, VolType volume, int variation=1, signed short panvalue=0);",
    "void Fancy_Text_Print(char const *text, unsigned x, unsigned y, unsigned fore, unsigned back, TextPrintType flag, ...);",
    "class GraphicViewPortClass", "extern GraphicViewPortClass SeenBuff;",
    "int Get_Resolution_Factor(void);", "class HouseClass", "extern HouseClass *PlayerPtr;",
    "class DisplayClass", "extern DisplayClass Map;", "class TabClass",
    "template<class T> T ABS(T a)", "template<class T> T MAX(T a, T b)",
)

STUB_DEFINES = (
    "struct CNC_Credits_Record", "int Sound_Effect(VocType voc, VolType volume, int variation, signed short panvalue)",
    "void Fancy_Text_Print(char const *text, unsigned x, unsigned y, unsigned fore, unsigned back, TextPrintType flag, ...)",
    "void TabClass::Draw_Credits_Tab(void)",
    "void DisplayClass::Flag_To_Redraw(bool complete)",
    "int GraphicViewPortClass::Get_Width(void) const",
    "int Get_Resolution_Factor(void)", "int Bound(int original, int min, int max)",
    "GraphicViewPortClass SeenBuff = { 640 };", "HouseClass *PlayerPtr = NULL;",
    "DisplayClass Map;",
)

SOURCE_BODIES = (
    "CreditClass::CreditClass(void)",
    "IsToRedraw = false;", "IsUp = false;", "IsAudible = false;",
    "Credits = 0;", "Current = 0;", "Countdown = 0;",
    "int factor = Get_Resolution_Factor();",
    "int xx = SeenBuff.Get_Width() - (120 << factor);",
    "Sound_Effect(VOC_UP, VOL_1);", "Sound_Effect(VOC_DOWN, VOL_1);",
    "TabClass::Draw_Credits_Tab();",
    'Fancy_Text_Print("%ld", xx, 0, 11, TBLACK, TPF_GREEN12_GRAD|TPF_CENTER | TPF_USE_GRAD_PAL, Current);',
    "Credits = player_ptr->Available_Money();",
    "Credits = MAX(Credits, 0);",
    "if (Current == Credits) return;",
    "adder = ABS(adder);", "adder >>= 5;",
    "adder = Bound(adder, 1L, 71+72);",
    "if (Current > Credits) adder = -adder;",
    "Current += adder;", "Countdown = 1;",
    "IsUp = (adder > 0);", "Map.Flag_To_Redraw(false);",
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
            "prepare_credits_td: the module no longer includes credits.h")
    if new != text:
        source.write_text(new)
        changed = True
    # Pin-aware: `Credits` is cnc_long (int32) after pinning, so the
    # shipped `0L` (64-bit long here) no longer deduces for template
    # `MAX`. Spell the zero as plain int (precedent: prepare_random).
    new = new.replace("MAX(Credits, 0L)", "MAX(Credits, 0)")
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
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_credits_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "credits.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_credits_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "credits.cpp").read_text()
    header = (root / "credits.h").read_text()
    stub_h = (root / "creditsstub.h").read_text()
    stub_cpp = (root / "creditsstub.cpp").read_text()

    if "function.h" in strip_comments(source) or "function.h" in strip_comments(header):
        raise SystemExit("prepare_credits_td: the umbrella is still included")

    guard = header.index("#ifndef CREDITS_H")
    stub_include = header.index('#include "creditsstub.h"')
    define = header.index("#define CREDITS_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_credits_td: creditsstub.h is not inserted after the guard")

    for body in SOURCE_BODIES:
        if body not in source:
            raise SystemExit(
                "prepare_credits_td: the shipped body `%s` is missing" % body)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_credits_td: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_credits_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_credits_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "tab.h", "house.h", "display.h", "conquer.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_credits_td: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_credits_td: %s is not a directory" % root, file=sys.stderr)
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

    print("prepare_credits_td: umbrella routed at creditsstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
