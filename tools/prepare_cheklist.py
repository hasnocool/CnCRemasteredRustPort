#!/usr/bin/env python3
"""Normalise the ``cheklist`` extraction for cpp2rust (the Red Alert copy).

``REDALERT/CHEKLIST.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured: the unit is 110 own live lines; the
``*Class`` set is ``CheckListClass`` (the module), ``ListClass`` (its concrete
base) and ``GadgetClass`` (whose static ``Get_Color_Scheme`` the module's
``Draw_Entry`` reads). ``ListClass``/``ControlClass`` are supplied by
``chekliststub.h`` as the reached members flattened, the way
``colrliststub.h`` does for the Red Alert colour list and ``chekliststub.h``
does for the Tiberian Dawn check-mark list; ``CheckObject`` is the module's
own header class.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``cheklist.h``), which
   includes ``chekliststub.h`` right after its guard, and removes the shipped
   ``#include "list.h"``;
2. asserts the extraction compiles to zero errors under the shipped release
   defines, for both the module and the stub TU;
3. asserts every closure name still survives the preprocessor and that the
   stub carries exactly that closure -- no ``ShapeButtonClass``,
   ``SliderClass``, ``Peer``, ``function.h`` or ``list.h``;
4. pins the shipped values: ``CHECK_CHAR`` ``'\\3'``, ``UNCHECK_CHAR`` ``' '``,
   ``LEFTPRESS`` 0x0001, ``LEFTRELEASE`` 0x0004, ``KEYBOARD`` 0x0100,
   ``KN_UP`` 0x26, ``KN_DOWN`` 0x28, ``KN_BUTTON`` 0x8000,
   ``TPF_MEDIUM_COLOR`` 0x1000, ``TPF_BRIGHT_COLOR`` 0x2000,
   ``TPF_USE_GRAD_PAL`` 0x4000, ``TBLACK`` 0, ``TXT_NONE`` 0.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_cheklist.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "cheklist"

CLOSURE = (
    "CheckListClass", "CheckObject", "IsChecked", "CHECK_CHAR", "UNCHECK_CHAR",
    "ListClass", "ControlClass", "SelectedIndex", "IsReadOnly",
    "LEFTPRESS", "KN_UP", "KN_DOWN", "KN_BUTTON",
    "Get_Mouse_Y", "CNC_ChekList_LineHeight", "Bound", "LineHeight", "LineCount",
    "TextFlags", "Tabs", "TPF_BRIGHT_COLOR", "TPF_MEDIUM_COLOR",
    "TPF_USE_GRAD_PAL", "LogicPage", "Fill_Rect", "Conquer_Clip_Text_Print",
    "Get_Color_Scheme", "RemapControlType",
    "stricmp", "sprintf", "Text_String",
    "Add_Item", "Remove_Item", "Set_Selected_Index", "Current_Item",
    "Get_Item", "Flag_To_Redraw", "Step_Selected_Index", "Set_View_Index",
    "CurrentTopIndex", "IsScrollActive", "StuckOn",
)

SOURCE_CLOSURE = (
    "ListClass (id, x, y, w, h, flags, up, down)",
    "IsReadOnly(false)",
    "new CheckObject(text, false)",
    "delete obj",
    "stricmp(obj->Text, text) == 0",
    "obj->IsChecked = checked",
    "Flag_To_Redraw()",
    "ListClass::Action(flags, key)",
    "if (IsReadOnly)",
    "flags & LEFTPRESS",
    "Is_Checked(SelectedIndex)",
    "Check_Item(SelectedIndex, !Is_Checked(SelectedIndex))",
    "sprintf(&buffer[2], obj->Text)",
    "GadgetClass::Get_Color_Scheme()",
    "TPF_BRIGHT_COLOR",
    "TPF_MEDIUM_COLOR",
    "LogicPage->Fill_Rect (x, y, x + width - 1, y + LineHeight - 1, scheme->Shadow)",
    "Conquer_Clip_Text_Print(buffer, x, y, scheme, TBLACK, flags, width, Tabs)",
)

STUB_NAMES = (
    "class DynamicVectorClass", "class ControlClass",
    "class ListClass : public ControlClass",
    "class GraphicViewPortClass", "extern GraphicViewPortClass *LogicPage;",
    "LEFTPRESS = 0x0001", "LEFTRELEASE = 0x0004", "KEYBOARD = 0x0100",
    "KN_NONE = 0", "KN_UP = 0x26", "KN_DOWN = 0x28", "KN_BUTTON = 0x8000",
    "TPF_MEDIUM_COLOR = 0x1000", "TPF_BRIGHT_COLOR = 0x2000",
    "TPF_USE_GRAD_PAL = 0x4000",
    "#define TBLACK 0", "#define TXT_NONE 0",
    "extern int CNC_ChekList_LineHeight;",
    "int Get_Mouse_Y(void);",
    "int Bound(int original, int min, int max);",
    "int stricmp(char const * first, char const * second);",
    "int sprintf(char * buffer, char const * format, ...);",
    "char const * Text_String(int string);",
    "class GadgetClass", "static RemapControlType * Get_Color_Scheme(void)",
    "LineHeight = CNC_ChekList_LineHeight;",
    "LineCount = (h-1) / LineHeight;",
    "template<class T> inline T min(T value1, T value2)",
    "template<class T> inline T max(T value1, T value2)",
)

STUB_DEFINES = (
    "int Get_Mouse_Y(void)", "int Bound(int original, int min, int max)",
    "int CNC_ChekList_LineHeight = 10;",
    "int stricmp(char const * first, char const * second)",
    "int sprintf(char * buffer, char const * format, ...)",
    "ControlClass *ControlClass::StuckOn",
    "RemapControlType *GadgetClass::ColorScheme",
    "void GraphicViewPortClass::Fill_Rect",
    "void Conquer_Clip_Text_Print",
    "char const * Text_String(int string)",
    "void CNC_ChekList_Mouse_Y_Set", "void CNC_ChekList_LineHeight_Set",
    "void CNC_ChekList_Scheme_Color_Set",
    "extern \"C\" const CNC_ChekList_Record *CNC_ChekList_Record_Get",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "cheklist.cpp"
    text = source.read_text()
    # The Red Alert module gets its declarations through the umbrella only;
    # route `function.h` straight at the module's own header.
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include\t"cheklist.h"\n', text)
    if '#include\t"cheklist.h"' not in new and '#include "cheklist.h"' not in new:
        raise SystemExit(
            "prepare_cheklist: the module no longer includes cheklist.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "cheklist.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"list\.h"\s*\n', "", text)
    if '#include "chekliststub.h"' not in new:
        new = new.replace(
            "#ifndef CHEKLIST_H",
            '#ifndef CHEKLIST_H\n\n#include "chekliststub.h"', 1)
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
             "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_cheklist: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL",
         "-DREDALERT_EXPORTS", "-P", "-I", str(root),
         str(root / "cheklist.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_cheklist: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "cheklist.cpp").read_text()
    header = (root / "cheklist.h").read_text()
    stub_h = (root / "chekliststub.h").read_text()
    stub_cpp = (root / "chekliststub.cpp").read_text()

    if "function.h" in strip_comments(source) or "function.h" in strip_comments(header):
        raise SystemExit("prepare_cheklist: the umbrella is still included")
    if re.search(r'#include\s+"list\.h"', header):
        raise SystemExit("prepare_cheklist: the shipped list.h is still included")

    guard = header.index("#ifndef CHEKLIST_H")
    stub_include = header.index('#include "chekliststub.h"')
    define = header.index("#define CHEKLIST_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_cheklist: chekliststub.h is not inserted after the guard")

    for member, where in (
            ("class CheckObject", header),
            ("char const * Text;", header),
            ("bool IsChecked;", header),
            ("class CheckListClass : public ListClass", header),
            ("virtual int Action(unsigned flags, KeyNumType &key);", header),
            ("virtual void Draw_Entry(int index, int x, int y, int width, int selected);", header),
            ("CHECK_CHAR = '\\3',", header),
            ("UNCHECK_CHAR = ' '", header),
            ("void Check_Item(int index, bool checked);", header),
            ("bool Is_Checked(int index) const;", header),
            ("virtual char const * Get_Item(int index) const;", header),
            ("virtual char const * Current_Item(void) const;", header),
            ("virtual void Set_Selected_Index(char const * text);", header),
            ("virtual int Add_Item(char const * text);", header),
            ("virtual int Add_Item(int text) {return ListClass::Add_Item(text);}", header),
            ("virtual void Remove_Item(char const * text);", header),
            ("virtual void Remove_Item(int text) {ListClass::Remove_Item(text);}", header),
            ("virtual void Set_Selected_Index(int index) {ListClass::Set_Selected_Index(index);}", header)):
        if member not in where:
            raise SystemExit("prepare_cheklist: `%s` is missing" % member)

    for spelling in SOURCE_CLOSURE:
        if spelling not in source:
            raise SystemExit(
                "prepare_cheklist: the closure spelling `%s` is no longer reached"
                % spelling)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_cheklist: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_cheklist: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_cheklist: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in (
            "ShapeButtonClass", "SliderClass", "Peer",
            "function.h", '#include "list.h"'):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_cheklist: the stub carries the foreign `%s`" % forbidden)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_cheklist: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "cheklist.cpp")
    compile_one(root, "chekliststub.cpp")
    assert_closure(root)

    print("prepare_cheklist: umbrella routed at chekliststub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
