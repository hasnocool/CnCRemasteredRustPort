#!/usr/bin/env python3
"""Normalise the ``descdlg_td`` extraction for cpp2rust.

``TIBERIANDAWN/DESCDLG.CPP`` is ``DescriptionClass::Process``: 68 own live
lines that set up the editor's mission-description dialog, build its gadget
list, paint it (again after a DirectDraw surface restore) and dispatch the
input key. It includes ``function.h``, the umbrella that pulls in the whole
object model.

The closure those live lines reach is the gadget list and the window layer;
``cpp/extracted/descdlg_td/descdlgstub.h`` supplies both, de-virtualised:

* ``GadgetClass`` with ``LinkClass`` flattened into it (``Next``/``Prev``,
  ``Get_Next``, ``Add_Tail``) and the shipped ``Draw_All``/``Draw_Me`` bodies;
* ``ControlClass``, ``ToggleClass``, ``TextButtonClass`` and ``EditClass``
  with the Tiberian Dawn constructor bodies;
* ``AllSurfaces.SurfacesRestored`` and the viewport's ``Get_Width``/
  ``Get_Height``;
* a scripted key source in place of the game input loop;
* the window layer, the fixed font metrics and the text lookup, declared so
  the differential harness can record them.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``descdlg.h``.
2. Inserts the stub include right after the header's ``#ifndef`` guard (K1).
3. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses.
4. Asserts the member survived, that the stub carries exactly the closure,
   and that no umbrella name leaked in.

Idempotent: every rewrite is guarded and the post state is asserted.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

from class_hierarchy import scan_hierarchy

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "descdlg_td"

# The one definition the shipped unit owns.
MEMBERS = ("DescriptionClass::Process",)

# The stub's exact closure.
STUB_REQUIRED = (
    "class GadgetClass {",
    "class ControlClass : public GadgetClass {",
    "class ToggleClass : public ControlClass {",
    "class TextButtonClass : public ToggleClass {",
    "class EditClass : public ControlClass {",
    "struct SurfaceMonitorClass {",
    "extern SurfaceMonitorClass AllSurfaces;",
    "int Get_Width(void)",
    "int Get_Height(void)",
    "GadgetClass & Add_Tail(GadgetClass & object);",
    "void Draw_All(bool forced=true);",
    "KeyNumType Input(void);",
    "int Draw_Me(int forced=false);",
    "#define WINDOW_EDITOR 5",
    "BOXSTYLE_GREEN_BORDER = 11",
    "#define KN_BUTTON 0x8000",
    "#define KN_RETURN 0x100D",
    "#define KN_ESC    0x101B",
    "#define TPF_6PT_GRAD 0x0006",
    "#define TXT_OK                  37",
    "#define TXT_CANCEL              27",
    "#define TXT_MISSION_DESCRIPTION 217",
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = ("LinkClass", "ListClass", "CCFileClass", "GamePalette",
                  "MouseQ", "function.h")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """How many errors the compiler reports for the prepared extraction."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "descdlg.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "descdlg.cpp"
    text = cpp.read_text()
    if re.search(r'#include\s+"function\.h"', text):
        cpp.write_text(re.sub(r'#include(\s+)"function\.h"',
                              r'#include\1"descdlg.h"', text))


def insert_stub(root: Path) -> None:
    header = root / "descdlg.h"
    text = header.read_text()
    if '#include "descdlgstub.h"' in text:
        return
    guard = "#ifndef DESCDLG_H\n#define DESCDLG_H"
    if guard in text:
        header.write_text(text.replace(
            guard,
            '#ifndef DESCDLG_H\n#include "descdlgstub.h"\n#define DESCDLG_H', 1))


def assert_post_state(root: Path) -> None:
    cpp = (root / "descdlg.cpp").read_text()
    header = (root / "descdlg.h").read_text()
    stub = (root / "descdlgstub.h").read_text()

    if not re.search(r'#include\s+"descdlg\.h"', cpp):
        raise SystemExit("prepare_descdlg_td: descdlg.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_descdlg_td: the umbrella include survived")
    if '#include "gadget.h"' in header:
        raise SystemExit("prepare_descdlg_td: the header still includes gadget.h")
    if not re.search(r"#ifndef DESCDLG_H\n#include \"descdlgstub\.h\"\n"
                     r"#define DESCDLG_H", header):
        raise SystemExit("prepare_descdlg_td: the stub is not included after the guard")
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_descdlg_td: %s did not survive" % member)

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_descdlg_td: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_descdlg_td: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_descdlg_td: the extraction still has %d compile errors"
            % errors)

HOIST_ONLY_PAIRS = [
    ("ControlClass", "GadgetClass"),
    ("ToggleClass", "ControlClass"),
    ("TextButtonClass", "ToggleClass"),
    ("EditClass", "ControlClass"),
]


def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        "descdlg.h": (root / "descdlg.h").read_text(),
        "descdlgstub.h": (root / "descdlgstub.h").read_text(),
    }
    manifest = scan_hierarchy(texts, hoist_only_pairs=HOIST_ONLY_PAIRS)
    keep = set(HOIST_ONLY_PAIRS)
    manifest["pairs"] = [
        p for p in manifest["pairs"]
        if (p["derived"], p["base"]) in keep]
    (root / "hierarchy.json").write_text(
        json.dumps(manifest, indent=2) + "\n")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    insert_stub(root)
    assert_post_state(root)
    write_hierarchy(root)
    print("prepare_descdlg_td: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
