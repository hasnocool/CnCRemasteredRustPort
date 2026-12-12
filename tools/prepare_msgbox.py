#!/usr/bin/env python3
"""Normalise the ``msgbox`` extraction for cpp2rust.

``REDALERT/MSGBOX.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model, and ``msgbox.h`` includes ``jshell.h``. Measured: the unit
is 232 own live lines -- ``WWMessageBox::Process(const char *)`` plus the two
delegating overloads -- and the ``*Class`` names it reaches are
``WWMessageBox`` (the module), ``TextButtonClass``/``ToggleClass``/
``ControlClass``/``GadgetClass`` (the buttons and their bases),
``GraphicBufferClass`` (the saved screen) and ``GadgetClass``'s color scheme.
The bases are supplied by ``msgboxstub.h`` with the shipped constructor and
method bodies, and ``msgboxstub.cpp`` supplies the window layer, the saved
screen, the scripted key source, the font shims, the keyboard and the color
scheme; it is translated with the module.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``msgbox.h``), removes
   the shipped ``#include "gadget.h"`` and replaces ``jshell.h`` with the stub;
2. inserts ``#include "msgboxstub.h"`` right after ``MSGBOX_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses -- including the shipped ``WIN32`` branch and
   automatic variables zero-initialised (the shipped unit reads ``display``
   and ``retval`` before assigning them) -- for both the module and stub TU;
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``function.h``/``jshell.h``;
5. pins the shipped Red Alert values: ``RESFACTOR`` 2, ``TXT_NONE`` 0,
   ``TXT_OK`` 23, the TPF flags, ``TPF_TEXT`` 0x0016, ``TPF_BUTTON`` 0x0116
   and the key constants.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_msgbox.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path
import json
sys.path.insert(0, str(Path(__file__).resolve().parent))
from class_hierarchy import scan_hierarchy

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "msgbox"

CLOSURE = (
    "WWMessageBox", "TextButtonClass", "ToggleClass", "ControlClass",
    "GadgetClass", "GraphicBufferClass", "RemapControlType",
    "Process", "Format_Window_String", "Fancy_Text_Print", "Dialog_Box",
    "Draw_Caption", "Set_Logic_Page", "Hide_Mouse", "Show_Mouse", "Call_Back",
    "VisiblePage", "SeenBuff", "SurfacesRestored", "Buffer_To_Page",
    "Keyboard", "String_Pixel_Width", "FontHeight", "FontYSpacing",
    "Draw_All", "Turn_On", "Add", "Extract_Gadget", "Get_Color_Scheme",
)

STUB_NAMES = (
    "class GadgetClass", "class ControlClass : public GadgetClass",
    "class ToggleClass : public ControlClass",
    "class TextButtonClass : public ToggleClass",
    "class GraphicBufferClass", "class KeyboardClass",
    "#define RESFACTOR 2",
    "#define TXT_NONE 0", "#define TXT_OK   23",
    "#define TPF_6PT_GRAD     0x0006",
    "#define TPF_NOSHADOW     0x0010",
    "#define TPF_CENTER       0x0100",
    "#define TPF_USE_GRAD_PAL 0x4000",
    "#define TPF_TEXT   (TPF_6PT_GRAD|TPF_NOSHADOW)",
    "#define TPF_BUTTON (TPF_CENTER|TPF_6PT_GRAD|TPF_NOSHADOW)",
    "#define KN_LEFT   0x1004", "#define KN_RIGHT  0x1006",
    "#define KN_ESC    0x101B", "#define KN_RETURN 0x100D",
    "#define KN_BUTTON 0x8000",
    "extern GraphicBufferClass SeenBuff;",
    "extern GraphicBufferClass VisiblePage;",
    "extern SurfaceMonitorClass AllSurfaces;",
    "extern KeyboardClass * Keyboard;",
    "int Format_Window_String(char * text, int maxw, int & w, int & h);",
    "static RemapControlType * Get_Color_Scheme(void) { return (ColorScheme); }",
)

STUB_DEFINES = (
    "void GraphicBufferClass::Blit(",
    "void GraphicBufferClass::To_Buffer(",
    "void Buffer_To_Page(",
    "void Set_Logic_Page(",
    "void Dialog_Box(",
    "void Draw_Caption(",
    "void Fancy_Text_Print(",
    "int Format_Window_String(",
    "void Hide_Mouse(",
    "void Show_Mouse(",
    "void Call_Back(",
    "void KeyboardClass::Clear(",
    "int String_Pixel_Width(",
    "GadgetClass * GadgetClass::StuckOn = 0;",
    "RemapControlType * GadgetClass::ColorScheme = &Scheme;",
    "struct CNC_MsgBox_Record",
)

SOURCE_MEMBERS = (
    "int WWMessageBox::Process(const char * msg, const char * b1txt, const char * b2txt, const char * b3txt, bool preserve)",
    "int WWMessageBox::Process(int msg, int b1txt, int b2txt, int b3txt, bool preserve)",
    "int WWMessageBox::Process(char const * msg, int b1txt, int b2txt, int b3txt, bool preserve)",
)

HEADER_MEMBERS = (
    "class WWMessageBox",
    "WWMessageBox(int caption=TXT_NONE) {Caption = caption;};",
    "int Process(const char *msg, const char *b1txt, const char *b2txt=NULL, const char *b3txt=NULL, bool preserve=false);",
    "int Process(int msg, int b1txt=TXT_OK, int b2txt=TXT_NONE, int b3txt=TXT_NONE, bool preserve=false);",
)

GEOMETRY = (
    "int lines = Format_Window_String(buffer, 255 * RESFACTOR, width, height);",
    "width = max(width, (90 * RESFACTOR));",
    "width += 40 * RESFACTOR;",
    "height += (numbuttons == 0) ? (40 * RESFACTOR) : (60 * RESFACTOR);",
    "TextButtonClass button1(BUTTON_1, b1txt, TPF_BUTTON,",
    "GadgetClass::Get_Color_Scheme(), TBLACK, tpf",
    "memset(buttons, '\\0', sizeof(buttons));",
    "Extract_Gadget(BUTTON_1)",
    "Keyboard->Clear();",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "msgbox.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"[^\n]*\n',
                 '#include "msgbox.h"\n', text, count=1)
    new = re.sub(r'#include\s+"gadget\.h"[^\n]*\n', "", new, count=1)
    if '#include "msgbox.h"' not in new:
        raise SystemExit("prepare_msgbox: the module does not include msgbox.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "msgbox.h"
    text = header.read_text()
    new = re.sub(r'#include\s+"jshell\.h"[^\n]*\n', "", text, count=1)
    if '#include "msgboxstub.h"' not in new:
        new = new.replace(
            "#ifndef MSGBOX_H",
            '#ifndef MSGBOX_H\n\n#include "msgboxstub.h"', 1)
    if new != text:
        header.write_text(new)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-ftrivial-auto-var-init=zero", "-DWIN32", "-DENGLISH",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_msgbox: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DWIN32", "-DENGLISH",
         "-DTRUE_FALSE_DEFINED", "-ftrivial-auto-var-init=zero", "-P",
         "-I", str(root), str(root / "msgbox.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_msgbox: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "msgbox.cpp").read_text()
    header = (root / "msgbox.h").read_text()
    stub_h = (root / "msgboxstub.h").read_text()
    stub_cpp = (root / "msgboxstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_msgbox: the umbrella is still included")
    if "jshell.h" in header:
        raise SystemExit("prepare_msgbox: jshell.h is still included")

    guard = header.index("#ifndef MSGBOX_H")
    stub_include = header.index('#include "msgboxstub.h"')
    define = header.index("#define MSGBOX_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_msgbox: msgboxstub.h is not inserted after the guard")

    for member in SOURCE_MEMBERS:
        if member not in source:
            raise SystemExit("prepare_msgbox: `%s` is missing" % member)

    for member in HEADER_MEMBERS:
        if member not in header:
            raise SystemExit("prepare_msgbox: `%s` is missing" % member)

    for member in GEOMETRY:
        if member not in source:
            raise SystemExit(
                "prepare_msgbox: the shipped body lost `%s`" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_msgbox: the closure name `%s` is no longer reached"
                % name)

    # The shipped Win32 branch must be the one translated: the DOS
    # `preservex` block is gone and the saved buffer is built.
    for gone in ("preservex", "MCGA_Buffer_To_Page"):
        if gone in text:
            raise SystemExit(
                "prepare_msgbox: the non-Win32 `%s` branch survived" % gone)
    if "seen_buff_save" not in text:
        raise SystemExit(
            "prepare_msgbox: the Win32 saved screen is missing")

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_msgbox: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit(
                "prepare_msgbox: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "jshell.h", "class WWMessageBox"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_msgbox: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("#define RESFACTOR 2", "RESFACTOR is not the shipped Win32 2"),
            ("#define TXT_NONE 0", "TXT_NONE is not the shipped 0"),
            ("#define TXT_OK   23", "TXT_OK is not the shipped 23"),
            ("#define TPF_6PT_GRAD     0x0006", "TPF_6PT_GRAD is not 0x0006"),
            ("#define TPF_NOSHADOW     0x0010", "TPF_NOSHADOW is not 0x0010"),
            ("#define TPF_CENTER       0x0100", "TPF_CENTER is not 0x0100"),
            ("#define TPF_USE_GRAD_PAL 0x4000", "TPF_USE_GRAD_PAL is not 0x4000"),
            ("#define TPF_TEXT   (TPF_6PT_GRAD|TPF_NOSHADOW)",
             "TPF_TEXT is not the shipped pair"),
            ("#define TPF_BUTTON (TPF_CENTER|TPF_6PT_GRAD|TPF_NOSHADOW)",
             "TPF_BUTTON is not the shipped trio"),
            ("#define KN_LEFT   0x1004", "KN_LEFT is not the shipped 0x1004"),
            ("#define KN_RIGHT  0x1006", "KN_RIGHT is not the shipped 0x1006"),
            ("#define KN_ESC    0x101B", "KN_ESC is not the shipped 0x101B"),
            ("#define KN_RETURN 0x100D", "KN_RETURN is not the shipped 0x100D"),
            ("#define KN_BUTTON 0x8000", "KN_BUTTON is not the shipped 0x8000")):
        if needle not in stub_h:
            raise SystemExit("prepare_msgbox: " + why)


HOIST_ONLY_PAIRS = [
    ("ControlClass", "GadgetClass"),
    ("ToggleClass", "ControlClass"),
    ("TextButtonClass", "ToggleClass"),
]

def write_hierarchy(root: Path) -> None:
    """Write hierarchy.json from the module headers for normalize."""
    texts = {
        h.name: h.read_text(errors="replace")
        for h in sorted(root.glob("*.h"))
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
    if not root.is_dir():
        print("prepare_msgbox: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "msgbox.cpp")
    compile_one(root, "msgboxstub.cpp")
    assert_closure(root)

    write_hierarchy(root)
    print("prepare_msgbox: umbrella routed at msgboxstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
