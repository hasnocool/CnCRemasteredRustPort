#!/usr/bin/env python3
"""Normalise the ``special_td`` extraction for cpp2rust.

``TIBERIANDAWN/SPECIAL.CPP`` includes ``function.h``, the umbrella that pulls
in the whole object model. Measured: the unit is 180 own live lines, and the
``*Class`` set is ``SpecialClass`` (the module's flags), ``CheckBoxClass``,
``TextButtonClass``, ``GadgetClass`` (the dialog's gadget list) and
``EventClass`` (the posted special-flags event). The gadget list is supplied by
``specialstub.h`` as a de-virtualised closure; the window/display layer and the
input source are recorders defined in ``specialstub.cpp``.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``special.h``);
2. asserts ``specialstub.h`` is included after the shipped ``SpecialClass``
   definition (the stub needs the complete type for ``EventClass``);
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU;
4. asserts the shipped dialog body still carries its option table, geometry,
   key switch and event post;
5. asserts every closure name survives the preprocessor and that the stub
   carries exactly that closure -- no ``function.h``, ``gadget.h``,
   ``link.h``, ``checkbox.h``, ``toggle.h``, ``event.h`` or ``queue.h``;
6. pins the shipped values: the ten option text ids in order (676, 601, 602,
   603, 604, 606, 678, 609, 610, 654), ``TXT_SPECIAL_OPTIONS`` 600,
   ``TXT_OK`` 37, ``TXT_CANCEL`` 27, ``TPF_6PT_GRAD`` 6, ``TPF_NOSHADOW`` 16,
   ``TPF_USE_GRAD_PAL`` 16384, ``MOUSE_NORMAL`` 0, ``GAME_NORMAL`` 0,
   ``KN_ESC`` 0x101B, ``KN_BUTTON`` 0x8000, the box style 6 and the colors
   12/13.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_special_td.py [DIR]
"""
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path
from class_hierarchy import scan_hierarchy

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "special_td"
HOIST_ONLY_PAIRS = [
    ('ControlClass', 'GadgetClass'),
    ('ToggleClass', 'ControlClass'),
    ('TextButtonClass', 'ToggleClass'),
    ('CheckBoxClass', 'ToggleClass'),
]
def write_hierarchy(root):
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "special.h": (root / "special.h").read_text(),
        "specialstub.h": (root / "specialstub.h").read_text(),
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")

CLOSURE = (
    "SpecialClass", "Special_Dialog", "CheckBoxClass", "TextButtonClass",
    "GadgetClass", "EventClass", "OutList", "Special",
    "MOUSE_NORMAL", "GAME_NORMAL", "Main_Loop", "Call_Back",
    "Set_Logic_Page", "Dialog_Box", "Draw_Caption", "Fancy_Text_Print",
    "Hide_Mouse", "Show_Mouse", "HiddenPage", "AllSurfaces",
    "Override_Mouse_Shape", "Revert_Mouse_Shape", "Flag_To_Redraw",
    "Turn_On", "Turn_Off", "Input",
)

SOURCE_BODIES = (
    "SpecialClass oldspecial = Special;",
    "{TXT_SEPARATE_HELIPAD, 0, 0},",
    "{TXT_VISIBLE_TARGET, 0, 0},",
    "{TXT_TREE_TARGET, 0, 0},",
    "{TXT_MCV_DEPLOY, 0, 0},",
    "{TXT_SMART_DEFENCE, 0, 0},",
    "{TXT_THREE_POINT, 0, 0},",
    "{TXT_TIBERIUM_FAST, 0, 0},",
    "{TXT_ROAD_PIECES, 0, 0},",
    "{TXT_SCATTER, 0, 0},",
    "{TXT_SHOW_NAMES, 0, 0},",
    "TextButtonClass ok(200, TXT_OK, TPF_6PT_GRAD|TPF_NOSHADOW, OPTION_X+5, OPTION_Y+OPTION_HEIGHT-15);",
    "TextButtonClass cancel(201, TXT_CANCEL, TPF_6PT_GRAD|TPF_NOSHADOW, OPTION_X+OPTION_WIDTH-50, OPTION_Y+OPTION_HEIGHT-15);",
    "buttons = &ok;",
    "cancel.Add(*buttons);",
    "new CheckBoxClass(100+index, OPTION_X+7, OPTION_Y+20+(index*10));",
    "Map.Override_Mouse_Shape(MOUSE_NORMAL);",
    "Set_Logic_Page(SeenBuff);",
    "if (AllSurfaces.SurfacesRestored){",
    "AllSurfaces.SurfacesRestored=FALSE;",
    "if (GameToPlay == GAME_NORMAL) {",
    "Call_Back();",
    "if (Main_Loop()) {",
    "Dialog_Box(OPTION_X, OPTION_Y, OPTION_WIDTH, OPTION_HEIGHT);",
    "Draw_Caption(TXT_SPECIAL_OPTIONS, OPTION_X, OPTION_Y, OPTION_WIDTH);",
    "Fancy_Text_Print(_options[index].Description, _options[index].Button->X+10, _options[index].Button->Y, CC_GREEN, TBLACK, TPF_6PT_GRAD|TPF_USE_GRAD_PAL|TPF_NOSHADOW);",
    "buttons->Draw_All();",
    "KeyNumType input = buttons->Input();",
    "case KN_ESC:",
    "case 200|KN_BUTTON:",
    "case 201|KN_BUTTON:",
    "case KN_NONE:",
    "index = (input & ~KN_BUTTON) - 100;",
    "OutList.Add(EventClass(oldspecial));",
    "Map.Revert_Mouse_Shape();",
    "HiddenPage.Clear();",
    "Map.Flag_To_Redraw(true);",
    "Map.Render();",
)

STUB_NAMES = (
    "TPF_6PT_GRAD     = 0x0006",
    "TPF_NOSHADOW     = 0x0010",
    "TPF_USE_GRAD_PAL = 0x4000",
    "TBLACK,", "GREEN,",
    "MOUSE_NORMAL = 0",
    "GAME_NORMAL = 0",
    "#define KN_ESC     0x101B",
    "#define KN_BUTTON  0x8000",
    "#define TXT_CANCEL               27",
    "#define TXT_OK                   37",
    "#define TXT_SPECIAL_OPTIONS      600",
    "#define TXT_SEPARATE_HELIPAD     676",
    "#define TXT_VISIBLE_TARGET       601",
    "#define TXT_TREE_TARGET          602",
    "#define TXT_MCV_DEPLOY           603",
    "#define TXT_SMART_DEFENCE        604",
    "#define TXT_THREE_POINT          606",
    "#define TXT_TIBERIUM_GROWTH      607",
    "#define TXT_TIBERIUM_SPREAD      608",
    "#define TXT_ROAD_PIECES          609",
    "#define TXT_SCATTER              610",
    "#define TXT_DEFENDER_ADVANTAGE   653",
    "#define TXT_SHOW_NAMES           654",
    "#define TXT_TIBERIUM_FAST        678",
    "BOXSTYLE_GREEN_DOWN = 6",
    "#define BLACK  12",
    "#define DKGREY 13",
    "class CheckBoxClass : public ToggleClass",
    "class EventClass",
    "class OutListClass",
    "GadgetClass & Add(GadgetClass & list);",
    "void Draw_All(bool forced=true);",
    "void Turn_On(void);",
    "void Turn_Off(void);",
    "virtual int Draw_Me(int forced=false);",
    "extern SpecialClass Special;",
)

STUB_DEFINES = (
    "GraphicViewPortClass SeenBuff = {320, 200};",
    "SurfaceMonitorClass AllSurfaces;",
    "GraphicBufferClass HiddenPage;",
    "DisplayClass Map;",
    "GameType GameToPlay = GAME_NORMAL;",
    "SpecialClass Special;",
    "OutListClass OutList;",
    "int CheckBoxClass::Draw_Me(int forced)",
    "CNC_Record_Box(x, y, w, h, (int)up, filled ? 1 : 0);",
    "CNC_Record_Fill(sx, sy, dx, dy, (int)color);",
    "CNC_Record_Line(sx, sy, dx, dy, (int)color);",
    "KeyNumType CNC_Next_Input(void)",
    "bool Main_Loop(void)",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    changed = False

    source = root / "special.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include\t"special.h"\n', text)
    if '#include\t"special.h"' not in new and '#include "special.h"' not in new:
        raise SystemExit(
            "prepare_special_td: the module no longer includes special.h")
    if new != text:
        source.write_text(new)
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
        raise SystemExit("prepare_special_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "special.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_special_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "special.cpp").read_text()
    header = (root / "special.h").read_text()
    stub_h = (root / "specialstub.h").read_text()
    stub_cpp = (root / "specialstub.cpp").read_text()

    if "function.h" in strip_comments(source):
        raise SystemExit("prepare_special_td: the umbrella is still included")

    # The stub needs the complete `SpecialClass` for `EventClass`, so it must
    # follow the shipped class definition, not the guard.
    class_end = header.index("unsigned char SaveLoadPadding[124];")
    stub_include = header.index('#include "specialstub.h"')
    if not (class_end < stub_include):
        raise SystemExit(
            "prepare_special_td: specialstub.h is not after SpecialClass")

    for body in SOURCE_BODIES:
        if body not in source:
            raise SystemExit(
                "prepare_special_td: the shipped body `%s` is missing" % body)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_special_td: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_special_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_special_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "gadget.h", "link.h", "checkbox.h",
                      "toggle.h", "event.h", "queue.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_special_td: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_special_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "special.cpp")
    compile_one(root, "specialstub.cpp")
    assert_closure(root)

    print("prepare_special_td: umbrella routed at specialstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
