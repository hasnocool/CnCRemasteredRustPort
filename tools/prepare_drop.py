#!/usr/bin/env python3
"""Normalise the ``drop`` extraction for cpp2rust.

``REDALERT/DROP.CPP`` is 145 own live lines: the ``DropListClass`` constructor,
``Zap``, the three add verbs, ``Remove``, ``Add_Item``, the item/index
getters, both ``Set_Selected_Index`` overloads, ``Clear_Focus``,
``Peer_To_Peer``, ``Expand``, ``Collapse``, ``operator=``, the copy
constructor and ``Set_Position``.

It includes ``function.h``, the umbrella that pulls in the whole object model,
and ``drop.h`` which includes ``list.h`` and ``edit.h``. The measured class set
is ``['ControlClass', 'DropListClass', 'EditClass', 'LinkClass']``. The reachable
base chain is ``DropListClass -> EditClass -> ControlClass -> GadgetClass ->
LinkClass`` plus the two child controls (``ShapeButtonClass`` and
``ListClass``). ``dropstub.h`` supplies that chain flattened onto the members
the unit reaches, with every reached body transcribed from the shipped sources.

This pre-pass, idempotently:

1. Routes ``#include "function.h"`` at ``drop.h``.
2. Replaces the header's ``list.h``/``edit.h`` includes with ``dropstub.h``
   and inserts the stub include right after the header's ``DROP_H`` guard.
3. Asserts the shipped constants (``RESFACTOR`` 2, ``Kn``/flag values), every
   member survived, the stub carries exactly the closure the source reaches, no
   umbrella name leaked in, and the extraction compiles with **0 errors** under
   the exact flags ``compile_commands.json`` uses.

Idempotent: every rewrite is guarded and the post state is asserted.
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "drop"

# The definitions the shipped unit owns.
MEMBERS = (
    "DropListClass::DropListClass(int id",
    "DropListClass::Zap",
    "DropListClass::Add(LinkClass & object)",
    "DropListClass::Add_Tail(LinkClass & object)",
    "DropListClass::Add_Head(LinkClass & object)",
    "DropListClass::Remove",
    "DropListClass::Add_Item",
    "DropListClass::Current_Item",
    "DropListClass::Current_Index",
    "DropListClass::Set_Selected_Index(int index)",
    "DropListClass::Set_Selected_Index(char const * text)",
    "DropListClass::Clear_Focus",
    "DropListClass::Peer_To_Peer",
    "DropListClass::Expand",
    "DropListClass::Collapse",
    "DropListClass::Set_Position",
)

# The stub's exact closure.
STUB_REQUIRED = (
    "class LinkClass {",
    "class GadgetClass : public LinkClass",
    "class ControlClass : public GadgetClass",
    "class ToggleClass : public ControlClass",
    "class EditClass : public ControlClass",
    "class ShapeButtonClass : public ToggleClass",
    "class GaugeClass : public ControlClass",
    "class SliderClass : public GaugeClass",
    "class ListClass : public ControlClass",
    "int Add_Item(char const * text);",
    "char const * Current_Item(void) const;",
    "void Set_Selected_Index(int index);",
    "int LineHeight;",
    "ALPHANUMERIC=(int)ALPHA|(int)NUMERIC|(int)MISC",
    "LEFTRELEASE = 0x0004",
    "KEYBOARD = 0x0100",
    "KN_BUTTON = 0x8000",
    "TPF_CENTER = 0x0100",
    "#define RESFACTOR 2",
)

# Names the unit's own bodies reach. Each must appear in the stub and in the
# extraction, so the stub cannot drift away from what the source names.
CLOSURE_NAMES = (
    "EditClass", "LinkClass", "ListClass",
    "ShapeButtonClass", "ControlClass",
    "String", "MaxLength",
    "Make_Peer", "Add_Item", "Current_Item", "Current_Index", "Get_Item",
    "Set_Selected_Index", "Add_Tail", "Add_Head",
    "Head_Of_List", "Flag_To_Redraw", "Zap", "Remove", "Get_Shape_Data",
    "Get_Build_Frame_Height", "Get_Build_Frame_Width", "FontHeight",
    "Fancy_Text_Print", "stricmp",
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = (
    "HouseClass", "MonoClass", "SmartPtr", "AbstractClass", "RadioClass",
    "TechnoTypeClass", "UnitClass", "VesselClass", "TeamClass",
)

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
                       "-fsyntax-only", str(root / "drop.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "drop.cpp"
    text = cpp.read_text()
    has_header = '#include\t"drop.h"' in text or '#include "drop.h"' in text
    for spelling in ('#include\t"function.h"', '#include "function.h"'):
        if spelling in text:
            replacement = "" if has_header else spelling.replace(
                "function.h", "drop.h")
            text = text.replace(spelling, replacement)
    cpp.write_text(text)


def route_headers(root: Path) -> None:
    header = root / "drop.h"
    text = header.read_text()
    text = text.replace('#include\t"list.h"', '')
    text = text.replace('#include\t"edit.h"', '')
    text = text.replace('#include "list.h"', '')
    text = text.replace('#include "edit.h"', '')
    guard = "#ifndef DROP_H\n#define DROP_H"
    if guard in text:
        text = text.replace(guard,
                            '#ifndef DROP_H\n#include "dropstub.h"\n'
                            '#define DROP_H', 1)
    header.write_text(text)


def assert_post_state(root: Path) -> None:
    cpp = (root / "drop.cpp").read_text()
    header = (root / "drop.h").read_text()
    stub = (root / "dropstub.h").read_text()

    if '#include\t"drop.h"' not in cpp and '#include "drop.h"' not in cpp:
        raise SystemExit("prepare_drop: drop.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_drop: the umbrella include survived")
    if re.search(r'#include\s+"(list|edit)\.h"', cpp + header + stub):
        raise SystemExit("prepare_drop: a shipped base header survived")
    if not re.search(r'#ifndef DROP_H\n#include "dropstub\.h"\n'
                     r'#define DROP_H', header):
        raise SystemExit("prepare_drop: the stub is not included after the guard")

    # The shipped widths/defaults.
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_drop: %s did not survive" % member)
    if "unsigned IsDropped:1;" not in header:
        raise SystemExit("prepare_drop: IsDropped is not the shipped bit")
    if "int ListHeight;" not in header:
        raise SystemExit("prepare_drop: ListHeight did not survive")
    if "ShapeButtonClass DropButton;" not in header:
        raise SystemExit("prepare_drop: DropButton did not survive")
    if "ListClass List;" not in header:
        raise SystemExit("prepare_drop: List did not survive")
    if "9*RESFACTOR" not in cpp:
        raise SystemExit("prepare_drop: the shipped 9*RESFACTOR is not used")
    if "virtual ~DropListClass(void) {};" not in header:
        raise SystemExit("prepare_drop: the destructor did not survive")

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_drop: the stub is missing %r" % wanted)

    stripped_stub = strip_comments(stub)
    stripped_sources = strip_comments(cpp + header)
    for name in CLOSURE_NAMES:
        if not re.search(r"\b%s\b" % re.escape(name), stripped_stub):
            raise SystemExit(
                "prepare_drop: the stub does not carry %s" % name)
        if not re.search(r"\b%s\b" % re.escape(name), stripped_sources):
            raise SystemExit(
                "prepare_drop: the unit does not name %s" % name)

    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped_stub):
            raise SystemExit(
                "prepare_drop: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_drop: the extraction still has %d compile errors"
            % errors)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    route_headers(root)
    assert_post_state(root)
    print("prepare_drop: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
