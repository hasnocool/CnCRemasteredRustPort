#!/usr/bin/env python3
"""Normalise the ``statbtn`` extraction for cpp2rust.

``REDALERT/STATBTN.CPP`` is ``StaticButtonClass``: a text button that captures
and restores its own background. Measured: 82 own live lines -- the two
constructors, ``Draw_Me``, ``Set_Text``, ``Draw_Background`` and ``Draw_Text``.
The ``*Class`` set is ``StaticButtonClass`` (the module) and ``GadgetClass``
(its base). It includes ``function.h``, the umbrella that pulls in the whole
object model.

The closure those live lines actually reach:

* ``GadgetClass`` -- the base, whose five-argument constructor is the
  initialiser, whose ``Draw_Me`` is the redraw flag gate, whose
  ``Flag_To_Redraw`` sets that flag, and whose ``Get_Color_Scheme`` supplies
  the remap pointer ``Draw_Text`` forwards. All four are transcribed into
  ``statbtnstub.h`` from ``REDALERT/GADGET.H`` / ``GADGET.CPP``.
* ``TextPrintType`` -- ``DEFINES.H:2853``'s ``unsigned short`` bitmap,
  narrowed to the three bits this unit stores or tests: ``TPF_8POINT`` 0x0002,
  ``TPF_CENTER`` 0x0100, ``TPF_RIGHT`` 0x0200.
* ``Buffer`` -- ``BUFF.H:58``'s pointer/size/ownership holder. The button
  placement-constructs ``Buffer(Width*Height)``, tests ``Get_Buffer``, captures
  through ``LogicPage->To_Buffer``, restores through ``Buffer_To_Page``, and
  resets with ``Buffer()``. Declared in the stub, defined in
  ``statbtnstub.cpp`` with the shipped bodies.
* ``GraphicViewPortClass`` / ``LogicPage`` / ``SeenBuff`` -- the display
  surface whose identity comparison gates the mouse hiding and whose
  ``To_Buffer`` / ``Lock`` / ``Unlock`` are the capture calls.
* ``String_Pixel_Width``, ``FontHeight`` (a ``char``), ``FontYSpacing``,
  ``Fancy_Text_Print``, ``Buffer_To_Page``,
  ``Conditional_Hide_Mouse`` / ``Conditional_Show_Mouse`` -- the font and
  drawing layer, declared in the stub and defined as recorders in
  ``statbtnstub.cpp``.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``statbtn.h``.
2. Removes the shipped ``#include "gadget.h"`` / ``#include "buff.h"`` and
   inserts ``#include "statbtnstub.h"`` right after the header's ``#ifndef``
   guard (K1).
3. Asserts ``Buffer::Size`` is pinned to 32 bits: the shipped ``long`` is four
   bytes on Win32 and eight on this host.
4. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU.
5. Asserts every member of the module survived, that the stub carries exactly
   the closure, and that no umbrella name leaked in.

Idempotent: every rewrite is guarded and the post state is asserted.
"""
import re
import subprocess
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "statbtn"

# The definitions the shipped unit owns; the constructors appear twice.
MEMBERS = (
    ("StaticButtonClass::StaticButtonClass", 2),
    ("StaticButtonClass::Draw_Me", 1),
    ("StaticButtonClass::Set_Text", 1),
    ("StaticButtonClass::Draw_Background", 1),
    ("StaticButtonClass::Draw_Text", 1),
)

# The stub's exact closure.
STUB_REQUIRED = (
    "typedef unsigned short TextPrintType;",
    "TPF_8POINT = 0x0002",
    "TPF_CENTER = 0x0100",
    "TPF_RIGHT  = 0x0200",
    "typedef struct RemapControlType {",
    "class GraphicViewPortClass {",
    "extern GraphicViewPortClass *LogicPage;",
    "extern GraphicViewPortClass SeenBuff;",
    "void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2);",
    "void Conditional_Show_Mouse(void);",
    "class Buffer {",
    "Buffer(void * ptr=0, int32_t size=0);",
    "Buffer(int32_t size);",
    "Buffer & operator = (Buffer const & buffer);",
    "int32_t Get_Size(void) const {return(Size);}",
    "unsigned int String_Pixel_Width(char const *string);",
    "extern int FontYSpacing;",
    "extern char FontHeight;",
    "void Fancy_Text_Print(char const *text, unsigned x, unsigned y,",
    "long Buffer_To_Page(int x, int y, int w, int h, void *Buffer,",
    "class GadgetClass {",
    "GadgetClass(int x, int y, int w, int h, unsigned flags,",
    "virtual int Draw_Me(int forced=false);",
    "virtual void Flag_To_Redraw(void);",
    "static RemapControlType * Get_Color_Scheme(void)",
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = ("LinkClass", "ControlClass", "ListClass", "KeyNumType",
                  "Draw_All", "Set_Focus", "Clicked_On")

# The module's live closure, as reached in the source.
SOURCE_CLOSURE = (
    "new(&Background) Buffer",
    "Set_Text(text, false)",
    "String_Pixel_Width",
    "FontHeight",
    "FontYSpacing",
    "Fancy_Text_Print",
    "Buffer_To_Page",
    "LogicPage->To_Buffer",
    "LogicPage->Lock",
    "LogicPage->Unlock",
    "Conditional_Hide_Mouse",
    "Conditional_Show_Mouse",
    "GadgetClass::Draw_Me(forced)",
    "GadgetClass::Get_Color_Scheme()",
    "Flag_To_Redraw",
    "TPF_CENTER",
    "TPF_RIGHT",
    "SeenBuff",
)

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path, source: str) -> int:
    """How many errors the compiler reports for one prepared TU."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / source)],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "statbtn.cpp"
    text = cpp.read_text()
    if '#include "function.h"' in text:
        cpp.write_text(text.replace('#include "function.h"',
                                    '#include "statbtn.h"'))
    if '#include\t"function.h"' in cpp.read_text():
        cpp.write_text(cpp.read_text().replace('#include\t"function.h"',
                                               '#include "statbtn.h"'))


def insert_stub(root: Path) -> None:
    header = root / "statbtn.h"
    text = header.read_text()
    text = re.sub(r'#include\s+"(?:gadget|buff)\.h"\s*\n', "", text)
    guard_variants = (
        "#ifndef STATBTN_H\n#define STATBTN_H",
        "#ifndef STATBTN_H\n#include \"statbtnstub.h\"\n#define STATBTN_H",
    )
    for guard in guard_variants:
        if guard in text:
            text = text.replace(
                guard,
                '#ifndef STATBTN_H\n#include "statbtnstub.h"\n#define STATBTN_H',
                1)
            break
    header.write_text(text)


def assert_post_state(root: Path) -> None:
    cpp = (root / "statbtn.cpp").read_text()
    header = (root / "statbtn.h").read_text()
    stub = (root / "statbtnstub.h").read_text()

    if '#include "statbtn.h"' not in cpp:
        raise SystemExit("prepare_statbtn: statbtn.cpp does not include its header")
    if re.search(r'#include\s+"(?:function|gadget|buff)\.h"', cpp + header):
        raise SystemExit("prepare_statbtn: an umbrella or base include survived")
    if not re.search(r"#ifndef STATBTN_H\n#include \"statbtnstub\.h\"\n"
                     r"#define STATBTN_H", header):
        raise SystemExit("prepare_statbtn: the stub is not included after the guard")
    if "class StaticButtonClass : public GadgetClass" not in header:
        raise SystemExit("prepare_statbtn: the shipped base changed")
    for field in ("Buffer Background;", "char * String;",
                  "TextPrintType PrintFlags;"):
        if field not in header:
            raise SystemExit("prepare_statbtn: %r did not survive" % field)
    if not re.search(r"int32_t Size;", stub):
        raise SystemExit(
            "prepare_statbtn: Buffer::Size is not pinned to 32 bits (the "
            "shipped long is 4 bytes on Win32)")
    if re.search(r"\blong\s+Size;", stub):
        raise SystemExit("prepare_statbtn: the host-width long survived")

    live = strip_comments(cpp)
    for member, count in MEMBERS:
        seen = live.count(member)
        if seen != count:
            raise SystemExit(
                "prepare_statbtn: %s appears %d times, expected %d"
                % (member, seen, count))
    for name in SOURCE_CLOSURE:
        if name not in live:
            raise SystemExit(
                "prepare_statbtn: the source no longer reaches %r" % name)

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_statbtn: the stub is missing %r" % wanted)
    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_statbtn: the umbrella name %s leaked into the stub"
                % name)

    for source in ("statbtn.cpp", "statbtnstub.cpp"):
        errors = compile_errors(root, source)
        if errors:
            raise SystemExit(
                "prepare_statbtn: %s still has %d compile errors"
                % (source, errors))


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route_umbrella(root)
    insert_stub(root)
    assert_post_state(root)
    print("prepare_statbtn: %s is prepared (0 compile errors, 2 TUs)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
