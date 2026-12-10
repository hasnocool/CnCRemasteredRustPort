#!/usr/bin/env python3
"""Normalise the ``list`` extraction for cpp2rust (the Red Alert copy).

`REDALERT/LIST.CPP` includes only the `function.h` umbrella. The extraction
in `cpp/extracted/list` is the vendor file verbatim apart from routing that
include at the module's own header, and `list.h` is the vendor header's
`ListClass` declaration (`LIST.H:1-147`) with its `control.h`/`slider.h`
includes replaced by `liststub.h`. The `TListClass<T>` template that follows
in the vendor header (`LIST.H:150-799`) is not part of this unit: `LIST.CPP`
defines no `TListClass` member and instantiates none, so the slice ends at
`ListClass`'s closing brace.

This script asserts the routing is in place, the stub carries every name
the unit reaches, no foreign names leaked in, and both translation units
compile with 0 errors.
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "list"

STUB_NAMES = (
    "class LinkClass", "class GadgetClass", "class ControlClass",
    "class ToggleClass", "class ShapeButtonClass", "class GaugeClass",
    "class SliderClass", "class DynamicVectorClass",
    "class GraphicViewPortClass", "RemapControlType", "TextPrintType",
    "LEFTPRESS", "LEFTHELD", "LEFTRELEASE", "RIGHTPRESS", "KEYBOARD",
    "KN_NONE", "KN_UP", "KN_DOWN", "KN_BUTTON",
    "TPF_MEDIUM_COLOR", "TPF_BRIGHT_COLOR", "TPF_USE_GRAD_PAL",
    "BOXSTYLE_BOX", "TBLACK", "TXT_NONE", "FontHeight", "FontYSpacing",
    "Conquer_Clip_Text_Print", "Draw_Box", "Conditional_Hide_Mouse",
    "Conditional_Show_Mouse", "Get_Mouse_Y", "Text_String", "Bound",
    "Get_Build_Frame_Width", "Get_Build_Frame_Height", "stricmp",
    "LogicPage", "SeenBuff",
)

FORBIDDEN = (
    "TListClass", "Fancy_Text_Print", "CC_GREEN", "BOXSTYLE_GREEN_BOX",
    "Surrender_Dialog", "LoadOptionsClass",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    changed = False

    source = root / "list.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include\t"list.h"\n', text)
    if '#include\t"list.h"' not in new and '#include "list.h"' not in new:
        raise SystemExit("prepare_list: the module no longer includes list.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "list.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"control\.h"\s*\n', "", text)
    new = re.sub(r'#include\s+"slider\.h"\s*\n', "", new)
    new = re.sub(r'#include\s+"shapebtn\.h"\s*\n', "", new)
    if '#include "liststub.h"' not in new:
        new = new.replace("#define LIST_H", '#define LIST_H\n\n#include "liststub.h"', 1)
    if '#include "liststub.h"' not in new:
        raise SystemExit("prepare_list: list.h does not include liststub.h")
    if "#endif" not in new:
        new = new.rstrip("\n") + "\n\n#endif\n"
    if new != text:
        header.write_text(new)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
             "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS",
             "-ftrivial-auto-var-init=zero",
             "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_list: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def assert_closure(root: Path) -> None:
    source = (root / "list.cpp").read_text()
    if "ListClass::Add_Item" not in source or "ListClass::Draw_Me" not in source:
        raise SystemExit("prepare_list: module bodies missing from list.cpp")
    if "TListClass" in source:
        raise SystemExit("prepare_list: TListClass leaked into list.cpp")

    stub = (root / "liststub.h").read_text()
    for name in STUB_NAMES:
        if name not in stub:
            raise SystemExit("prepare_list: the stub lacks `%s`" % name)
    body = strip_comments(stub)
    for name in FORBIDDEN:
        if name in body:
            raise SystemExit("prepare_list: the stub carries the foreign `%s`" % name)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    route(root)
    assert_closure(root)
    compile_one(root, "list.cpp")
    compile_one(root, "liststub.cpp")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
