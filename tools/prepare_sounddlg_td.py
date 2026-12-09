#!/usr/bin/env python3
"""Normalise the ``sounddlg_td`` extraction for cpp2rust.

``TIBERIANDAWN/SOUNDDLG.CPP`` is the Tiberian Dawn sound-controls dialog:
``SoundControlsClass::Init`` (the factor-scaled geometry), the local
``MusicListClass`` and its ``Draw_Entry`` override, and
``SoundControlsClass::Process`` -- 205 own live lines that build the
eleven-gadget list, fill the theme list box, paint the box and dispatch the
input key. It includes ``function.h``, the umbrella that pulls in the whole
object model, plus its own ``sounddlg.h``.

The closure those live lines reach is the gadget hierarchy
(``GadgetClass``/``ControlClass``/``ToggleClass``/``TextButtonClass``/
``ShapeButtonClass``/``GaugeClass``/``SliderClass``/``ListClass``), the theme
catalogue, the options store and the window layer;
``cpp/extracted/sounddlg_td/sounddlgstub.h`` supplies all of them,
de-virtualised, and ``sounddlgstub.cpp`` is the second TU (the recorders,
not translated).

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``sounddlg.h``.
2. Inserts the stub include right after the header's ``#ifndef`` guard and
   drops the shipped ``gadget.h`` include it replaces.
3. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses.
4. Asserts all three members survived, that the stub carries exactly the
   closure, and that no umbrella name leaked in.
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "sounddlg_td"

# The three definitions the shipped unit owns.
MEMBERS = ("SoundControlsClass::Init", "SoundControlsClass::Process",
           "MusicListClass::Draw_Entry")

# The stub's exact closure (a representative line per class/member).
STUB_REQUIRED = (
    "class GadgetClass {",
    "class ControlClass : public GadgetClass {",
    "class ToggleClass : public ControlClass {",
    "class TextButtonClass : public ToggleClass {",
    "class ShapeButtonClass : public ToggleClass {",
    "class GaugeClass : public ControlClass {",
    "class SliderClass : public GaugeClass {",
    "class ListClass : public ControlClass {",
    "GadgetClass & Add_Tail(GadgetClass & object);",
    "void Draw_All(bool forced=true);",
    "KeyNumType Input(void);",
    "int Draw_Me(int forced=false);",
    "void Turn_On(void);",
    "void Turn_Off(void);",
    "void Flag_To_Redraw(void)",
    "void Set_Shape(void const * data);",
    "int Set_Maximum(int value);",
    "void Set_Thumb_Size(int value);",
    "void Recalc_Thumb(void);",
    "virtual void Draw_Entry(int index, int x, int y, int width,",
    "class OptionsClass",
    "void Set_Score_Volume(int volume);",
    "void Set_Sound_Volume(int volume, int feedback);",
    "inline void OptionsClass::Save_Settings(void)",
    "class ThemeClass",
    "int Max_Themes(void)",
    "void Queue_Song(ThemeType index);",
    "bool Is_Allowed(ThemeType index) const;",
    "class MixFileClass",
    "static void const * Retrieve(char const * filename);",
    "void const * Hires_Retrieve(char * name);",
    "KeyNumType CNC_Next_Input(void);",
    "void CNC_Record_AddTail(",
    "void CNC_Record_DrawVisit(",
    "void CNC_Record_Slider(",
    "inline int Bound",
    "inline unsigned Cardinal_To_Fixed",
    "inline unsigned Fixed_To_Cardinal",
    "#define KN_ESC    0x101B",
    "#define KN_BUTTON 0x8000",
    "#define TXT_SOUND_CONTROLS 60",
    "#define TXT_OPTIONS_MENU   182",
    "#define TXT_ON             189",
    "#define TXT_OFF            190",
    "THEME_NONE = -1,",
    "#define VOC_BLEEPY3 118",
    "#define TBLACK           0",
    "#define CC_GREEN         3",
    "#define CNC_RESTORE_SURFACES_KEY 0x5EED",
)

# Nothing from the umbrella may survive (ListClass/LinkClass are the stub's
# own, shipped closure here, so they are not umbrella names for this unit).
UMBRELLA_NAMES = ("CCFileClass", "GamePalette", "MouseQ")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """How many errors the compiler reports for the prepared extraction."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "sounddlg.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "sounddlg.cpp"
    text = cpp.read_text()
    if '#include "function.h"' in text:
        cpp.write_text(text.replace('#include "function.h"',
                                    '#include "sounddlg.h"'))


def insert_stub(root: Path) -> None:
    header = root / "sounddlg.h"
    text = header.read_text()
    if '#include "sounddlgstub.h"' not in text:
        guard = "#ifndef SOUNDDLG_H\n#define SOUNDDLG_H"
        if guard in text:
            text = header.read_text().replace(
                guard,
                '#ifndef SOUNDDLG_H\n#include "sounddlgstub.h"\n#define SOUNDDLG_H',
                1)
    # The stub replaces the shipped gadget closure the header pulled in.
    text = text.replace('#include "gadget.h"\n', "")
    header.write_text(text)


def assert_post_state(root: Path) -> None:
    cpp = (root / "sounddlg.cpp").read_text()
    header = (root / "sounddlg.h").read_text()
    stub = (root / "sounddlgstub.h").read_text()

    if '#include "sounddlg.h"' not in cpp:
        raise SystemExit("prepare_sounddlg_td: sounddlg.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_sounddlg_td: the umbrella include survived")
    if re.search(r'#include\s+"gadget\.h"', cpp + header + stub):
        raise SystemExit("prepare_sounddlg_td: the gadget include survived")
    if not re.search(r"#ifndef SOUNDDLG_H\n#include \"sounddlgstub\.h\"\n"
                     r"#define SOUNDDLG_H", header):
        raise SystemExit("prepare_sounddlg_td: the stub is not included after the guard")
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_sounddlg_td: %s did not survive" % member)

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_sounddlg_td: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_sounddlg_td: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_sounddlg_td: the extraction still has %d compile errors"
            % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    insert_stub(root)
    assert_post_state(root)
    print("prepare_sounddlg_td: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
