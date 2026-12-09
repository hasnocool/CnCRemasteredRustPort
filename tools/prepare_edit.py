#!/usr/bin/env python3
"""Normalise the ``edit`` extraction for cpp2rust.

``REDALERT/EDIT.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured: the unit is **155 own live lines**, and the three
``*Class`` names it reaches are ``EditClass`` (the module), ``ControlClass``
and ``GadgetClass`` (its bases). The chain is supplied by ``editstub.h`` with
the shipped constructors and method bodies from ``GADGET.CPP``/``CONTROL.CPP``;
``editstub.cpp`` supplies the gadget statics, the drawing/font recorders and
the keyboard ASCII seam.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``edit.h``);
2. inserts ``#include "editstub.h"`` right after ``EDIT_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both TUs;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``function.h``, ``gadget.h`` or
   ``control.h``;
5. pins the shipped values: ``KN_NONE`` 0, ``KN_BUTTON`` 0x8000,
   ``WWKEY_VK_BIT`` 0x1000, the three ``KA_*``/``KN_*`` special keys,
   ``TPF_CENTER`` 0x0100, ``TPF_BRIGHT_COLOR`` 0x2000, ``BOXSTYLE_BOX`` 4,
   ``TBLACK`` 0, and the constructor's ``flags & ~(TPF_CENTER)`` shape.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_edit.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "edit"

CLOSURE = (
    "EditClass", "ControlClass", "GadgetClass", "EditStyle", "TextPrintType",
    "RemapControlType", "GadgetClass::Get_Color_Scheme", "Set_Text",
    "Handle_Key", "Draw_Me", "Draw_Background", "Draw_Text", "Action",
    "KN_ESC", "KN_RETURN", "KN_BACKSPACE", "KN_NONE", "KN_BUTTON",
    "Has_Focus", "Set_Focus", "Clear_Focus", "Flag_To_Redraw", "Keyboard",
)

SOURCE_CLOSURE = (
    "EditClass::EditClass(int id, char * text, int max_len",
    "EditClass::~EditClass(void)",
    "EditClass::Set_Text(char * text, int max_len)",
    "int EditClass::Draw_Me(int forced)",
    "int EditClass::Action(unsigned flags, KeyNumType & key)",
    "EditClass::Draw_Background(void)",
    "EditClass::Draw_Text(char const * text)",
    "bool EditClass::Handle_Key(KeyASCIIType ascii)",
    "EditClass::Set_Focus(void)",
)

STUB_NAMES = (
    "typedef enum KeyASCIIType",
    "KA_ESC       = 0x1B | 0x1000",
    "KA_RETURN    = 0x0D | 0x1000",
    "KA_BACKSPACE = 0x08 | 0x1000",
    "typedef enum KeyNumType",
    "KN_NONE      = 0",
    "KN_BUTTON    = 0x8000",
    "TPF_CENTER       = 0x0100",
    "TPF_BRIGHT_COLOR = 0x2000",
    "BOXSTYLE_BOX = 4",
    "TBLACK = 0",
    "typedef struct RemapControlType",
    "class GadgetClass",
    "GadgetClass(int x, int y, int w, int h, unsigned flags,",
    "static GadgetClass * StuckOn;",
    "static GadgetClass * Focused;",
    "static RemapControlType * ColorScheme;",
    "class ControlClass : public GadgetClass",
    "virtual void Make_Peer(GadgetClass & gadget);",
    "virtual int Draw_Me(int forced=false);",
    "class KeyboardClass",
    "KeyASCIIType To_ASCII(KeyNumType key);",
    "extern KeyboardClass *Keyboard;",
)

STUB_INLINE = (
    "inline GadgetClass::GadgetClass(int x, int y, int w, int h, unsigned flags,",
    "inline int GadgetClass::Action(unsigned flags, KeyNumType &)",
    "inline int GadgetClass::Draw_Me(int forced)",
    "inline void GadgetClass::Flag_To_Redraw(void)",
    "inline void GadgetClass::Sticky_Process(unsigned flags)",
    "inline void GadgetClass::Set_Focus(void)",
    "inline void GadgetClass::Clear_Focus(void)",
    "inline bool GadgetClass::Has_Focus(void)",
    "inline ControlClass::ControlClass(unsigned id, int x, int y, int w, int h,",
    "inline int ControlClass::Action(unsigned flags, KeyNumType & key)",
    "inline unsigned ControlClass::Get_ID(void) const",
    "inline int ControlClass::Draw_Me(int forced)",
    "inline void ControlClass::Make_Peer(GadgetClass & gadget)",
)

STUB_DEFINES = (
    "GadgetClass *GadgetClass::StuckOn = 0;",
    "GadgetClass *GadgetClass::Focused = 0;",
    "RemapControlType *GadgetClass::ColorScheme = 0;",
    "KeyASCIIType KeyboardClass::To_ASCII(KeyNumType key)",
    "void Conditional_Hide_Mouse(int x1, int y1, int x2, int y2)",
    "void Draw_Box(int x, int y, int w, int h, BoxStyleEnum up, bool filled)",
    "void Conquer_Clip_Text_Print(",
    "unsigned int String_Pixel_Width(char const * string)",
    "int Char_Pixel_Width(char chr)",
    "CNC_Edit_Record_Get",
    "CNC_Edit_Record_Reset",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "edit.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include "edit.h"\n', text)
    if new == text and '#include "edit.h"' not in text:
        raise SystemExit("prepare_edit: the module no longer includes function.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "edit.h"
    text = header.read_text()
    if '#include "editstub.h"' not in text:
        new = text.replace("#define EDIT_H",
                           '#define EDIT_H\n\n#include "editstub.h"', 1)
        if new == text:
            raise SystemExit("prepare_edit: the EDIT_H guard is missing")
        header.write_text(new)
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
        raise SystemExit("prepare_edit: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "edit.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_edit: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "edit.cpp").read_text()
    header = (root / "edit.h").read_text()
    stub_h = (root / "editstub.h").read_text()
    stub_cpp = (root / "editstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_edit: the umbrella is still included")
    if '#include "editstub.h"' not in header:
        raise SystemExit("prepare_edit: editstub.h is not included")
    if '#include "edit.h"' not in source:
        raise SystemExit("prepare_edit: the module does not include edit.h")

    for member in SOURCE_CLOSURE:
        if member not in source:
            raise SystemExit("prepare_edit: `%s` is missing" % member)
    for member in (
            "class EditClass : public ControlClass",
            "typedef enum EditStyle {",
            "ALPHANUMERIC=(int)ALPHA|(int)NUMERIC|(int)MISC",
            "virtual void Set_Focus(void);",
            "virtual int  Draw_Me(int forced);",
            "virtual void Set_Text(char * text, int max_len);",
            "TextPrintType TextFlags;",
            "EditStyle EditFlags;",
            "char *String;",
            "int MaxLength;",
            "int Length;",
            "RemapControlType * Color;",
            "int IsReadOnly;"):
        if member not in header:
            raise SystemExit("prepare_edit: the header lost `%s`" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_edit: the closure name `%s` is no longer reached" % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_edit: the stub is missing `%s`" % name)
    for name in STUB_INLINE:
        if name not in stub_h:
            raise SystemExit(
                "prepare_edit: the stub header is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_edit: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "gadget.h", "control.h", "LinkClass",
                      "TabClass"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_edit: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("KN_NONE      = 0", "KN_NONE is not the shipped 0"),
            ("KN_BUTTON    = 0x8000", "KN_BUTTON is not the shipped 0x8000"),
            ("KA_RETURN    = 0x0D | 0x1000",
             "KA_RETURN is not the shipped 0x100D"),
            ("KA_BACKSPACE = 0x08 | 0x1000",
             "KA_BACKSPACE is not the shipped 0x1008"),
            ("KA_ESC       = 0x1B | 0x1000",
             "KA_ESC is not the shipped 0x101B"),
            ("#define WWKEY_VK_BIT 0x1000",
             "WWKEY_VK_BIT is not the shipped 0x1000"),
            ("KN_ESC       = 0x1B | 0x1000",
             "KN_ESC is not the shipped 0x101B"),
            ("KN_RETURN    = 0x0D | 0x1000",
             "KN_RETURN is not the shipped 0x100D"),
            ("KN_BACKSPACE = 0x08 | 0x1000",
             "KN_BACKSPACE is not the shipped 0x1008"),
            ("TPF_CENTER       = 0x0100", "TPF_CENTER is not the shipped 0x100"),
            ("TPF_BRIGHT_COLOR = 0x2000",
             "TPF_BRIGHT_COLOR is not the shipped 0x2000"),
            ("BOXSTYLE_BOX = 4", "BOXSTYLE_BOX is not the shipped 4"),
            ("TBLACK = 0", "TBLACK is not the shipped 0"),
            ("LEFTPRESS   = 0x0001", "LEFTPRESS is not the shipped 1"),
            ("LEFTRELEASE = 0x0004", "LEFTRELEASE is not the shipped 4"),
            ("RIGHTPRESS  = 0x0010", "RIGHTPRESS is not the shipped 0x10"),
            ("KEYBOARD    = 0x0100", "KEYBOARD is not the shipped 0x100")):
        if needle not in stub_h:
            raise SystemExit("prepare_edit: " + why)

    if "TextFlags = flags & ~(TPF_CENTER);" not in source:
        raise SystemExit(
            "prepare_edit: the constructor no longer clears TPF_CENTER")
    if "Color = GadgetClass::Get_Color_Scheme();" not in source:
        raise SystemExit(
            "prepare_edit: the constructor no longer takes the color scheme")
    if "Height = FontHeight+1;" not in source:
        raise SystemExit("prepare_edit: the shipped height arithmetic changed")
    if "return(ControlClass::Action(flags, key));" not in source:
        raise SystemExit(
            "prepare_edit: Action no longer chains to ControlClass::Action")


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_edit: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "edit.cpp")
    compile_one(root, "editstub.cpp")
    assert_closure(root)

    print("prepare_edit: umbrella routed at editstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
