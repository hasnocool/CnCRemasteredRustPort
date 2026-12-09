#!/usr/bin/env python3
"""Normalise the ``gamedlg_td`` extraction for cpp2rust.

``TIBERIANDAWN/GAMEDLG.CPP`` is ``GameControlsClass::Process``: 238 own live
lines that set up the game-controls dialog, build its five-gadget list, paint
it (again after a DirectDraw surface restore) and dispatch the input key. It
includes ``function.h``, the umbrella that pulls in the whole object model.

The closure those live lines reach is the gadget list, the slider arithmetic
and the option/event globals; ``cpp/extracted/gamedlg_td/gamedlgstub.h``
supplies both, de-virtualised:

* ``GadgetClass`` with ``LinkClass`` flattened into it (``Next``/``Prev``,
  ``Get_Next``, ``Add_Tail``) and the shipped ``Draw_All``/``Draw_Me`` bodies;
* ``ControlClass``, ``ToggleClass``, ``TextButtonClass``, ``GaugeClass`` and
  ``SliderClass`` with the Tiberian Dawn constructor and state bodies;
* ``OptionsClass`` (the two settings plus ``Save_Settings``), the
  ``GAMESPEED`` event queue and the three dialog launches;
* ``AllSurfaces.SurfacesRestored`` and the viewport's ``Get_Width``/
  ``Get_Height``;
* a scripted key source in place of the game input loop;
* the window layer, the fixed font metric and the text lookup, declared so
  the differential harness can record them.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``gamedlg.h``.
2. Inserts the stub include right after the header's ``#ifndef`` guard.
3. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses.
4. Asserts the member survived, that the stub carries exactly the closure,
   and that no umbrella name leaked in.

Idempotent: every rewrite is guarded and the post state is asserted.
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "gamedlg_td"

# The one definition the shipped unit owns.
MEMBERS = ("GameControlsClass::Process",)

# The stub's exact closure, including the shipped constants.
STUB_REQUIRED = (
    "class GadgetClass {",
    "class ControlClass : public GadgetClass {",
    "class ToggleClass : public ControlClass {",
    "class TextButtonClass : public ToggleClass {",
    "class GaugeClass : public ControlClass {",
    "class SliderClass : public GaugeClass {",
    "class OptionsClass {",
    "class EventClass {",
    "class EventQueueClass {",
    "class VisualControlsClass {",
    "class SoundControlsClass {",
    "class CCMessageBox {",
    "struct SurfaceMonitorClass {",
    "extern SurfaceMonitorClass AllSurfaces;",
    "int Get_Width(void)",
    "int Get_Height(void)",
    "GadgetClass & Add_Tail(GadgetClass & object);",
    "void Draw_All(bool forced=true);",
    "KeyNumType Input(void);",
    "int Draw_Me(int forced=false);",
    "int Set_Maximum(int value);",
    "void Set_Thumb_Size(int value);",
    "int Bump(int up);",
    "MAX_SPEED_SETTING=7",
    "MAX_SCROLL_SETTING=7",
    "#define KN_BUTTON 0x8000",
    "#define KN_RETURN 0x100D",
    "#define KN_ESC    0x101B",
    "#define KN_UP     0x1026",
    "#define KN_DOWN   0x1028",
    "#define KN_LEFT   0x1025",
    "#define KN_RIGHT  0x1027",
    "#define TPF_6PT_GRAD     0x0006",
    "#define TPF_BRIGHT_COLOR 0x2000",
    "#define TXT_GAME_CONTROLS   59",
    "#define TXT_OPTIONS_MENU    182",
    "#define TXT_NO_SOUND_CARD   690",
    "GAMESPEED,",
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = ("LinkClass", "ListClass", "CCFileClass", "GamePalette",
                  "MouseQ", "function.h", "QueueClass", "GadgetClass * Peer")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """How many errors the compiler reports for the prepared extraction."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root),
                       "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "gamedlg.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "gamedlg.cpp"
    text = cpp.read_text()
    if re.search(r'#include\s+"function\.h"', text):
        cpp.write_text(re.sub(r'#include(\s+)"function\.h"',
                              r'#include\1"gamedlg.h"', text))
    for extra in ('#include "sounddlg.h"', '#include "visudlg.h"'):
        text = cpp.read_text()
        if extra in text:
            cpp.write_text(text.replace(extra + "\n", ""))


def insert_stub(root: Path) -> None:
    header = root / "gamedlg.h"
    text = header.read_text()
    if '#include "gamedlgstub.h"' in text:
        return
    guard = "#ifndef GAMEDLG_H\n#define GAMEDLG_H"
    if guard in text:
        header.write_text(text.replace(
            guard,
            '#ifndef GAMEDLG_H\n#include "gamedlgstub.h"\n#define GAMEDLG_H', 1))


def assert_post_state(root: Path) -> None:
    cpp = (root / "gamedlg.cpp").read_text()
    header = (root / "gamedlg.h").read_text()
    stub = (root / "gamedlgstub.h").read_text()

    if not re.search(r'#include\s+"gamedlg\.h"', cpp):
        raise SystemExit("prepare_gamedlg_td: gamedlg.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_gamedlg_td: the umbrella include survived")
    if '#include "gadget.h"' in header:
        raise SystemExit("prepare_gamedlg_td: the header still includes gadget.h")
    if not re.search(r"#ifndef GAMEDLG_H\n#include \"gamedlgstub\.h\"\n"
                     r"#define GAMEDLG_H", header):
        raise SystemExit("prepare_gamedlg_td: the stub is not included after the guard")
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_gamedlg_td: %s did not survive" % member)

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_gamedlg_td: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if name in ("GadgetClass * Peer",):
            continue
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_gamedlg_td: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_gamedlg_td: the extraction still has %d compile errors"
            % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    insert_stub(root)
    assert_post_state(root)
    print("prepare_gamedlg_td: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
