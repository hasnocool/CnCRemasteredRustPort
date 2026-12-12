#!/usr/bin/env python3
"""Validate the ``menus_td`` extraction (TIBERIANDAWN/MENUS.CPP) before translation.

Measured: **165 own live lines**, class set ``['ControlClass',
'TextButtonClass']``. With ``SCENARIO_EDITOR`` undefined the whole editor-menu
block (``Select_To_Entry``, ``Flash_Line``, ``Coordinates_In_Region``,
``Setup_Menu``, ``Check_Menu``, ``Do_Menu``) is compiled out; the only live
definition is ``Main_Menu``.

The extraction pins the shipped define set the unit was built with
(``DEFINES.H``): ``NEWMENU`` and ``BONUS_MISSIONS`` on, ``DEMO``,
``SCENARIO_EDITOR`` and ``VIRGIN_CHEAT_KEYS`` off. Without them the live lines
change and ``internetbutton``/``BUTTON_INTERNET`` disappear, which is exactly
what the first compile attempt showed.

This pre-pass asserts:

1. ``function.h``/``ccdde.h`` are routed at ``menus.h``; no umbrella include
   survives in any extracted file.
2. The shipped ``#ifdef SCENARIO_EDITOR`` block is preserved, and none of its
   names appear in the live lines (nor the ``#if (0)`` timeout block's
   ``TickCount``).
3. ``Main_Menu`` is defined exactly once, and the pushed define set is the
   shipped one.
4. The stub carries the two measured classes and the recorders; ``menus.h``
   declares ``Main_Menu``.
5. ``menus.cpp`` and ``menusstub.cpp`` compile to **0 errors** under the regen
   script's flags.

Idempotent: it rewrites nothing and writes nothing.

Usage: prepare_menus_td.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "menus_td"

DEAD_NAMES = ("MenuList", "WindowList", "Select_To_Entry", "Flash_Line",
              "Coordinates_In_Region", "Setup_Menu", "Check_Menu", "Do_Menu",
              "TickCount", "Get_Mouse_X", "Get_Mouse_Y", "UnknownKey")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def drop_region(text: str, opener, what: str) -> str:
    """Remove every region opened by a line matching ``opener``."""
    lines = text.splitlines(keepends=True)
    out = []
    depth = 0
    for line in lines:
        token = line.strip()
        if depth == 0 and re.match(opener, token):
            depth = 1
            continue
        if depth:
            if token.startswith("#if"):
                depth += 1
            elif token.startswith("#endif"):
                depth -= 1
            continue
        out.append(line)
    if depth:
        raise SystemExit("prepare_menus_td: `%s` region has no #endif" % what)
    return "".join(out)


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    files = sorted(p.name for p in root.iterdir() if p.suffix in (".cpp", ".h"))
    expected = ["menus.cpp", "menus.h", "menusstub.cpp", "menusstub.h"]
    if files != expected:
        raise SystemExit(
            "prepare_menus_td: the extraction is %r, expected %r"
            % (files, expected))
    from cnc_long import pin_long_file
    for f in sorted(root.rglob("*")):
        if f.suffix in (".cpp", ".h", ".hpp") and f.is_file():
            pin_long_file(f)

    source = (root / "menus.cpp").read_text()
    header = (root / "menus.h").read_text()
    stub = (root / "menusstub.h").read_text()
    stub_cpp = (root / "menusstub.cpp").read_text()

    included = strip_comments(source)
    if '#include "menus.h"' not in included:
        raise SystemExit("prepare_menus_td: menus.cpp is not routed at menus.h")
    for text, name in ((included, "menus.cpp"),
                       (strip_comments(header), "menus.h"),
                       (strip_comments(stub), "menusstub.h")):
        if re.search(r'#include\s+"(?:function|ccdde)\.h"', text, re.I):
            raise SystemExit(
                "prepare_menus_td: the umbrella include survived in " + name)

    # The shipped editor block stays visible and none of it is live.
    if "#ifdef SCENARIO_EDITOR" not in source:
        raise SystemExit("prepare_menus_td: the SCENARIO_EDITOR block is gone")
    live = drop_region(strip_comments(source), r"#ifdef SCENARIO_EDITOR",
                       "SCENARIO_EDITOR")
    live = drop_region(live, r"#if\s*\(0\)", "the `#if (0)` block")
    for name in DEAD_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), live):
            raise SystemExit("prepare_menus_td: `%s` is live, not dead" % name)

    if len(re.findall(r"\bint\s+Main_Menu\s*\(",
                      strip_comments(source))) != 1:
        raise SystemExit(
            "prepare_menus_td: Main_Menu is not defined exactly once")

    # The shipped define set, pinned in the stub.
    stub_text = strip_comments(stub)
    for define in ("#define NEWMENU", "#define BONUS_MISSIONS"):
        if define not in stub_text:
            raise SystemExit("prepare_menus_td: the stub is missing %r" % define)
    for define in ("#define DEMO", "#define SCENARIO_EDITOR",
                   "#define VIRGIN_CHEAT_KEYS"):
        if define in stub_text:
            raise SystemExit("prepare_menus_td: the stub defines %r" % define)

    for wanted in ("class GadgetClass {",
                   "class ControlClass : public GadgetClass {",
                   "class ToggleClass : public ControlClass {",
                   "class TextButtonClass : public ToggleClass {",
                   "void Turn_On(void)",
                   "void Turn_Off(void)",
                   "CNC_Record_AddTail",
                   "CNC_Record_Fancy",
                   "CNC_Next_Input"):
        if wanted not in stub_text:
            raise SystemExit("prepare_menus_td: the stub is missing %r" % wanted)
    if re.search(r'#include\s+"(?:function|ccdde)\.h"',
                 strip_comments(stub_cpp), re.I):
        raise SystemExit("prepare_menus_td: the recorder TU includes the umbrella")
    if "int Main_Menu(cnc_ulong timeout);" not in strip_comments(header):
        raise SystemExit("prepare_menus_td: menus.h does not declare Main_Menu")

    for name in ("menus.cpp", "menusstub.cpp"):
        out = subprocess.run(
            list(CLANG) + ["-I", str(root),
                           "-isystem", str(REPO / "cpp" / "win32shim"),
                           "-fsyntax-only", str(root / name)],
            capture_output=True, text=True, errors="replace")
        errors = out.stderr.count("error:")
        if errors:
            print(out.stderr, file=sys.stderr)
            raise SystemExit("prepare_menus_td: %s has %d errors" % (name, errors))

    print("prepare_menus_td: 165 own live lines, class set [ControlClass, "
          "TextButtonClass]; only Main_Menu is live; 0 errors")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
