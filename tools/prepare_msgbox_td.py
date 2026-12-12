#!/usr/bin/env python3
"""Normalise the ``msgbox_td`` extraction for cpp2rust.

``TIBERIANDAWN/MSGBOX.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model, and ``msgbox.h`` includes ``jshell.h``. Measured: the
unit is 211 own live lines -- ``CCMessageBox::Process(const char *)`` and the
two delegating overloads -- and the ``*Class`` names it reaches are
``CCMessageBox`` (the module), ``TextButtonClass``/``ToggleClass``/
``ControlClass``/``GadgetClass`` (the buttons and their bases),
``GraphicBufferClass`` (the saved screen) and ``CountDownTimerClass`` (the
no-button delay). The bases are supplied by ``msgboxstub.h`` with the shipped
constructor and method bodies, and ``msgboxstub.cpp`` supplies the window
layer, the saved screen, the scripted key source, the font shims and the
countdown; it is translated with the module.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``msgbox.h``), removes
   the shipped ``#include "gadget.h"`` and replaces ``jshell.h`` with the stub;
2. inserts ``#include "msgboxstub.h"`` right after ``MSGBOX_H``'s guard;
3. asserts the extraction compiles to zero errors under the exact flags
   ``compile_commands.json`` uses, for both the module and the stub TU, with
   automatic variables zero-initialised (the shipped unit reads ``display``
   and ``retval`` before assigning them; cpp2rust zero-initialises locals, so
   both sides are built the same way);
4. asserts every closure member still survives the preprocessor and that the
   stub carries exactly that closure -- no ``function.h``/``jshell.h``;
5. pins the shipped values: ``TXT_NONE`` 0, ``TXT_OK`` 37,
   ``TPF_6PT_GRAD`` 0x0006, ``TPF_NOSHADOW`` 0x0010, ``TPF_CENTER`` 0x0100,
   ``TPF_USE_GRAD_PAL`` 0x4000, ``CC_GREEN`` 3, ``TICKS_PER_SECOND`` 15 and
   the key constants.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_msgbox_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path
import json
sys.path.insert(0, str(Path(__file__).resolve().parent))
from class_hierarchy import scan_hierarchy

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "msgbox_td"

CLOSURE = (
    "CCMessageBox", "TextButtonClass", "ToggleClass", "ControlClass",
    "GadgetClass", "GraphicBufferClass", "CountDownTimerClass",
    "Process", "Format_Window_String", "Fancy_Text_Print", "Dialog_Box",
    "Draw_Caption", "Set_Logic_Page", "Hide_Mouse", "Show_Mouse", "Call_Back",
    "VisiblePage", "SeenBuff", "SurfacesRestored", "Buffer_To_Page",
    "Keyboard", "String_Pixel_Width", "FontHeight", "FontYSpacing",
    "Draw_All", "Turn_On", "Add",
)

STUB_NAMES = (
    "class GadgetClass", "class ControlClass : public GadgetClass",
    "class ToggleClass : public ControlClass",
    "class TextButtonClass : public ToggleClass",
    "class GraphicBufferClass", "class CountDownTimerClass",
    "#define TXT_NONE 0", "#define TXT_OK   37",
    "#define TPF_6PT_GRAD     0x0006",
    "#define TPF_NOSHADOW     0x0010",
    "#define TPF_CENTER       0x0100",
    "#define TPF_USE_GRAD_PAL 0x4000",
    "#define CC_GREEN 3", "#define TICKS_PER_SECOND 15",
    "#define KN_LEFT   0x1004", "#define KN_RIGHT  0x1006",
    "#define KN_ESC    0x101B", "#define KN_RETURN 0x100D",
    "#define KN_BUTTON 0x8000",
    "extern GraphicBufferClass SeenBuff;",
    "extern GraphicBufferClass VisiblePage;",
    "extern SurfaceMonitorClass AllSurfaces;",
    "void Format_Window_String(char * text, int maxw, int & w, int & h);",
)

STUB_DEFINES = (
    "void GraphicBufferClass::Blit(",
    "void GraphicBufferClass::To_Buffer(",
    "void Buffer_To_Page(",
    "void Set_Logic_Page(",
    "void Dialog_Box(",
    "void Draw_Caption(",
    "void Fancy_Text_Print(",
    "void Format_Window_String(",
    "void Hide_Mouse(",
    "void Show_Mouse(",
    "void Call_Back(",
    "void Keyboard::Clear(",
    "CountDownTimerClass::CountDownTimerClass(",
    "long CountDownTimerClass::Time(",
    "int String_Pixel_Width(",
    "GadgetClass * GadgetClass::StuckOn = 0;",
    "struct CNC_MsgBox_Record",
)

SOURCE_MEMBERS = (
    "int CCMessageBox::Process(const char *msg, const char *b1txt, const char *b2txt, const char *b3txt, bool preserve)",
    "int CCMessageBox::Process(int msg, int b1txt, int b2txt, int b3txt, bool preserve)",
    "int CCMessageBox::Process(char const *msg, int b1txt, int b2txt, int b3txt, bool preserve)",
)

HEADER_MEMBERS = (
    "class CCMessageBox",
    "CCMessageBox(int caption=TXT_NONE) {Caption = caption;};",
    "int Process(const char *msg, const char *b1txt, const char *b2txt=NULL, const char *b3txt=NULL, bool preserve=false);",
    "int Process(int msg, int b1txt=TXT_OK, int b2txt=TXT_NONE, int b3txt=TXT_NONE, bool preserve=false);",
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
        raise SystemExit("prepare_msgbox_td: the module does not include msgbox.h")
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

def disambiguate_countdown_ctor(root: Path) -> bool:
    """Widen the stub's `(timer, set, on)` ctor `set` param to `long long`.

    Evidence: shipped `WIN32LIB/TIMER.H` declares
    `CountDownTimerClass(BaseTimerEnum, long set, int on=FALSE)` beside
    `CountDownTimerClass(BaseTimerEnum=BT_SYSTEM, int on=FALSE)`, and
    `msgbox.cpp:404` calls `CountDownTimerClass timer(BT_SYSTEM, 0)`.
    Pre-pin, `0` (int) exact-matches the second ctor. After cnc_long
    pinning `cnc_long` is `int32_t` == `int`, so both ctors take
    `(BaseTimerEnum, int)` and the call is ambiguous (clang error in
    prepare). Widening `set` to `long long` (untouched by the pin)
    restores the shipped resolution: int->int exact beats int->long long.
    Observable behaviour is unchanged: the stub's second ctor sets
    DelayTime=0, as does the first with set=0, and `timer.Set(...)`
    follows immediately at the call site.
    """
    changed = False
    for name, pattern in (
        ("msgboxstub.h",
         r"(CountDownTimerClass\(BaseTimerEnum timer, )(?:cnc_long|long)( set, int on = FALSE\);)"),
        ("msgboxstub.cpp",
         r"(CountDownTimerClass::CountDownTimerClass\(BaseTimerEnum, )(?:cnc_long|long)( set, int\))"),
    ):
        path = root / name
        text = path.read_text()
        new = re.sub(pattern, r"\1long long\2", text)
        if new != text:
            path.write_text(new)
            changed = True
    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-ftrivial-auto-var-init=zero",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_msgbox_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-ftrivial-auto-var-init=zero", "-P", "-I", str(root),
         str(root / "msgbox.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_msgbox_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "msgbox.cpp").read_text()
    header = (root / "msgbox.h").read_text()
    stub_h = (root / "msgboxstub.h").read_text()
    stub_cpp = (root / "msgboxstub.cpp").read_text()

    if "function.h" in source or "function.h" in header:
        raise SystemExit("prepare_msgbox_td: the umbrella is still included")
    if "jshell.h" in header:
        raise SystemExit("prepare_msgbox_td: jshell.h is still included")

    guard = header.index("#ifndef MSGBOX_H")
    stub_include = header.index('#include "msgboxstub.h"')
    define = header.index("#define MSGBOX_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_msgbox_td: msgboxstub.h is not inserted after the guard")

    for member in SOURCE_MEMBERS:
        if member not in source:
            raise SystemExit("prepare_msgbox_td: `%s` is missing" % member)

    for member in HEADER_MEMBERS:
        if member not in header:
            raise SystemExit("prepare_msgbox_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_msgbox_td: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_msgbox_td: the stub is missing `%s`" % name)
    # Pin-aware: regen's cnc_long pass rewrites the stub TU in place
    # (`long` -> `cnc_long`), so normalise pinned forms back for the check.
    stub_cpp_check = re.sub(r"\bcnc_ulong\b", "unsigned long", stub_cpp)
    stub_cpp_check = re.sub(r"\bcnc_long\b", "long", stub_cpp_check)
    for name in STUB_DEFINES:
        if name not in stub_cpp_check:
            raise SystemExit(
                "prepare_msgbox_td: the stub TU is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "jshell.h", "class CCMessageBox"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_msgbox_td: the stub carries the foreign `%s`" % forbidden)

    # The shipped geometry and the countdown the unit names.
    for needle in (
            "int factor = (SeenBuff.Get_Width() == 320) ? 1 : 2;",
            "Format_Window_String(buffer, 255 * factor, width, height);",
            "width = MAX(width, 50 * factor);",
            "width += 40 * factor;",
            "height += (numbuttons == 0) ? (30 * factor) : (60 * factor);",
            "timer.Set(TICKS_PER_SECOND*4);",
            "while (timer.Time() > 0) {"):
        if needle not in source:
            raise SystemExit(
                "prepare_msgbox_td: the shipped body lost `%s`" % needle)

    for needle, why in (
            ("#define TXT_NONE 0", "TXT_NONE is not the shipped 0"),
            ("#define TXT_OK   37", "TXT_OK is not the shipped 37"),
            ("#define TPF_6PT_GRAD     0x0006", "TPF_6PT_GRAD is not 0x0006"),
            ("#define TPF_NOSHADOW     0x0010", "TPF_NOSHADOW is not 0x0010"),
            ("#define TPF_CENTER       0x0100", "TPF_CENTER is not 0x0100"),
            ("#define TPF_USE_GRAD_PAL 0x4000", "TPF_USE_GRAD_PAL is not 0x4000"),
            ("#define CC_GREEN 3", "CC_GREEN is not the shipped 3"),
            ("#define TICKS_PER_SECOND 15", "TICKS_PER_SECOND is not the shipped 15"),
            ("#define KN_LEFT   0x1004", "KN_LEFT is not the shipped 0x1004"),
            ("#define KN_RIGHT  0x1006", "KN_RIGHT is not the shipped 0x1006"),
            ("#define KN_ESC    0x101B", "KN_ESC is not the shipped 0x101B"),
            ("#define KN_RETURN 0x100D", "KN_RETURN is not the shipped 0x100D"),
            ("#define KN_BUTTON 0x8000", "KN_BUTTON is not the shipped 0x8000")):
        if needle not in stub_h:
            raise SystemExit("prepare_msgbox_td: " + why)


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
        print("prepare_msgbox_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    changed = disambiguate_countdown_ctor(root) or changed
    compile_one(root, "msgbox.cpp")
    compile_one(root, "msgboxstub.cpp")
    assert_closure(root)

    write_hierarchy(root)
    print("prepare_msgbox_td: umbrella routed at msgboxstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
