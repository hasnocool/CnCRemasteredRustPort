#!/usr/bin/env python3
"""Normalise the ``visudlg_td`` extraction for cpp2rust.

``TIBERIANDAWN/VISUDLG.CPP`` is ``VisualControlsClass::Init`` and
``VisualControlsClass::Process``: 264 own live lines that scale the dialog's
geometry to the display, build its eight-gadget list and four sliders, seed
them from the options store, paint the box and dispatch the input key. It
includes ``function.h``, the umbrella that pulls in the whole object model,
plus its own ``visudlg.h``.

The closure those live lines reach is the gadget list, the slider gauge, the
font measurement of the two text buttons and the options store;
``cpp/extracted/visudlg_td/visudlgstub.h`` supplies all of them,
de-virtualised:

* ``GadgetClass`` with ``LinkClass`` flattened into it (``Next``/``Prev``,
  ``Get_Next``, ``Add_Tail``) and the shipped ``Draw_All``/``Draw_Me``/
  ``Flag_To_Redraw`` bodies;
* ``ControlClass``, ``ToggleClass``, ``TextButtonClass``, ``GaugeClass`` and
  ``SliderClass`` with the shipped constructor and slider bodies;
* ``OptionsClass`` with the shipped getters and setters, starting at 0x80;
* the shipped ``Cardinal_To_Fixed``/``Fixed_To_Cardinal``/``Bound`` bodies;
* a scripted key source and main loop in place of the game input loop;
* the window layer, the text lookup and the font fixtures, declared so the
  differential harness can record them.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``visudlg.h``.
2. Inserts the stub include right after the header's ``#ifndef`` guard and
   drops the shipped ``gadget.h`` include it replaces.
3. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses.
4. Asserts both members survived, that the stub carries exactly the closure,
   and that no umbrella name leaked in.
"""
import json
import re
import subprocess
import sys
from pathlib import Path
from class_hierarchy import scan_hierarchy

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "visudlg_td"
HOIST_ONLY_PAIRS = [
    ('ControlClass', 'GadgetClass'),
    ('ToggleClass', 'ControlClass'),
    ('TextButtonClass', 'ToggleClass'),
    ('GaugeClass', 'ControlClass'),
    ('SliderClass', 'GaugeClass'),
]
def write_hierarchy(root):
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "visudlg.h": (root / "visudlg.h").read_text(),
        "visudlgstub.h": (root / "visudlgstub.h").read_text(),
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")

# The two definitions the shipped unit owns.
MEMBERS = ("VisualControlsClass::Init", "VisualControlsClass::Process")

# The stub's exact closure.
STUB_REQUIRED = (
    "class GadgetClass {",
    "class ControlClass : public GadgetClass {",
    "class ToggleClass : public ControlClass {",
    "class TextButtonClass : public ToggleClass {",
    "class GaugeClass : public ControlClass {",
    "class SliderClass : public GaugeClass {",
    "GadgetClass & Add_Tail(GadgetClass & object);",
    "void Draw_All(bool forced=true);",
    "KeyNumType Input(void);",
    "int Draw_Me(int forced=false);",
    "void Flag_To_Redraw(void);",
    "void Turn_On(void);",
    "void Turn_Off(void);",
    "void Set_Thumb_Size(int value);",
    "int Bump(int up);",
    "class OptionsClass",
    "void Set_Brightness(int brightness)",
    "int Get_Brightness(void) const",
    "inline unsigned Cardinal_To_Fixed",
    "inline unsigned Fixed_To_Cardinal",
    "inline int Bound",
    "#define KN_RETURN 0x100D",
    "#define KN_LEFT   0x1025",
    "#define KN_RIGHT  0x1027",
    "#define KN_UP     0x1026",
    "#define KN_DOWN   0x1028",
    "#define KN_BUTTON 0x8000",
    "#define TXT_GAME_CONTROLS    59",
    "#define TXT_BRIGHTNESS       72",
    "#define TXT_COLOR            79",
    "#define TXT_CONTRAST         76",
    "#define TXT_TINT             75",
    "#define TXT_RESET_MENU      214",
    "#define TBLACK   0",
    "#define CC_GREEN 3",
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = ("LinkClass", "ListClass", "CCFileClass", "GamePalette",
                  "MouseQ", "function.h", "gadget.h")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """How many errors the compiler reports for the prepared extraction."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "visudlg.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "visudlg.cpp"
    text = cpp.read_text()
    if '#include "function.h"' in text:
        cpp.write_text(text.replace('#include "function.h"',
                                    '#include "visudlg.h"'))


def insert_stub(root: Path) -> None:
    header = root / "visudlg.h"
    text = header.read_text()
    if '#include "visudlgstub.h"' not in text:
        guard = "#ifndef VISUDLG_H\n#define VISUDLG_H"
        if guard in text:
            text = text.replace(
                guard,
                '#ifndef VISUDLG_H\n#include "visudlgstub.h"\n#define VISUDLG_H',
                1)
    # The stub replaces the shipped gadget closure the header pulled in.
    text = text.replace('#include "gadget.h"\n', "")
    header.write_text(text)


def assert_post_state(root: Path) -> None:
    cpp = (root / "visudlg.cpp").read_text()
    header = (root / "visudlg.h").read_text()
    stub = (root / "visudlgstub.h").read_text()

    if '#include "visudlg.h"' not in cpp:
        raise SystemExit("prepare_visudlg_td: visudlg.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_visudlg_td: the umbrella include survived")
    if re.search(r'#include\s+"gadget\.h"', cpp + header + stub):
        raise SystemExit("prepare_visudlg_td: the gadget include survived")
    if not re.search(r"#ifndef VISUDLG_H\n#include \"visudlgstub\.h\"\n"
                     r"#define VISUDLG_H", header):
        raise SystemExit("prepare_visudlg_td: the stub is not included after the guard")
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_visudlg_td: %s did not survive" % member)

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_visudlg_td: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_visudlg_td: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_visudlg_td: the extraction still has %d compile errors"
            % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    insert_stub(root)
    assert_post_state(root)
    print("prepare_visudlg_td: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
