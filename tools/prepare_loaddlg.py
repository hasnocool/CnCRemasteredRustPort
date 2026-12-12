#!/usr/bin/env python3
"""Normalise the ``loaddlg`` extraction for cpp2rust.

``REDALERT/LOADDLG.CPP`` is ``LoadOptionsClass``: 325 own live lines — the
constructor and destructor, ``Process``, ``Clear_List``, ``Fill_List``,
``Num_From_Ext`` and ``Compare``. It includes ``function.h``, the umbrella that
pulls in the whole object model.

``cpp/extracted/loaddlg/loaddlgstub.h`` supplies the closure, de-virtualised:
the six gadget classes with the Red Alert constructors and the shipped
``Add_Tail``/``Draw_All``/``Draw_Me``/``Set_Focus``/``Extract_Gadget`` bodies
(``LinkClass`` flattened into ``GadgetClass``), ``CDTimerClass<SystemTimerClass>``,
the list container and the ``Files`` vector, the window/display/save-game
layer, ``Session``/``Theme``/``Keyboard``/``MFCD``/``WWMessageBox``/``Speak``,
the fixed font metrics and a scripted input and message source. The header's
``extern`` surface is defined in ``loaddlgstub.cpp``.

What this pre-pass does, idempotently:

1. Routes ``#include "function.h"`` at ``loaddlg.h``.
2. Inserts the stub include right after the header's ``#ifndef`` guard (K1).
3. Asserts the extraction compiles with **0 errors** under the exact flags
   ``compile_commands.json`` uses.
4. Asserts every member survived, that the stub carries exactly the closure,
   that the header's externs are defined in the recorder TU, and that no
   umbrella name leaked in.

Idempotent: every rewrite is guarded and the post state is asserted.
"""
import json
import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from class_hierarchy import scan_hierarchy

REPO = Path(__file__).resolve().parent.parent
DEFAULT = REPO / "cpp" / "extracted" / "loaddlg"

# The definitions the shipped unit owns.
MEMBERS = (
    "LoadOptionsClass::LoadOptionsClass",
    "LoadOptionsClass::~LoadOptionsClass",
    "LoadOptionsClass::Process",
    "LoadOptionsClass::Clear_List",
    "LoadOptionsClass::Fill_List",
    "LoadOptionsClass::Num_From_Ext",
    "LoadOptionsClass::Compare",
)

# The stub's exact closure.
STUB_REQUIRED = (
    "class GadgetClass {",
    "class ControlClass : public GadgetClass {",
    "class ToggleClass : public ControlClass {",
    "class TextButtonClass : public ToggleClass {",
    "class EditClass : public ControlClass {",
    "class ListClass : public ControlClass {",
    "class WWMessageBox {",
    "class ThemeClass {",
    "class SessionClass {",
    "class KeyboardClass {",
    "class PaletteClass {",
    "class MFCD {",
    "class CDTimerClass {",
    "class SystemTimerClass {",
    "struct CNC_LoadDlg_Record {",
    "struct SurfaceMonitorClass {",
    "extern SurfaceMonitorClass AllSurfaces;",
    "class GraphicViewPortClass {",
    "GadgetClass & Add_Tail(GadgetClass & object);",
    "GadgetClass * Extract_Gadget(int id);",
    "void Turn_On(void);",
    "void Turn_Off(void);",
    "void Draw_All(bool forced=true);",
    "KeyNumType Input(void);",
    "int Draw_Me(int forced=false);",
    "void Set_Focus(void);",
    "void Flag_List_To_Redraw(void);",
    "void CNC_Record_Message(int text);",
    "void CNC_Record_AddTail(",
    "KeyNumType CNC_Next_Input(void);",
    "extern \"C\" void CNC_LoadDlg_Record_Reset(void);",
    "extern \"C\" void CNC_LoadDlg_Push_Message(int result);",
    "#define RESFACTOR 2",
    "#define DESCRIP_MAX 44",
    "#define TICKS_PER_SECOND 15",
    "#define TPF_6PT_GRAD     0x0006",
    "#define TPF_NOSHADOW     0x0010",
    "#define TPF_CENTER       0x0100",
    "#define TPF_USE_GRAD_PAL 0x4000",
    "#define TXT_LOAD_MISSION          35",
    "#define TXT_SAVE_MISSION          36",
    "#define TXT_DELETE_MISSION        37",
    "#define TXT_LOAD_BUTTON           38",
    "#define TXT_SAVE_BUTTON           39",
    "#define TXT_DELETE_BUTTON         40",
    "#define TXT_NO_SAVES              304",
    "#define TXT_MUSTENTER_DESCRIPTION 182",
    "#define SAVE_GAME_DISK_SPACE (1024*4096)",
)

# The header's externs that the recorder TU must define.
STUB_CPP_REQUIRED = (
    "GraphicViewPortClass SeenBuff;",
    "GraphicViewPortClass SeenPage;",
    "SurfaceMonitorClass AllSurfaces;",
    "ThemeClass Theme;",
    "SessionClass Session;",
    "PaletteClass GamePalette;",
    "KeyboardClass * Keyboard = &KeyboardInstance;",
    "int FontHeight;",
    "int FontYSpacing;",
    "int FontXSpacing;",
    "GadgetClass * GadgetClass::Focused;",
    "const CNC_LoadDlg_Record * CNC_LoadDlg_Record_Get(void)",
    "void CNC_LoadDlg_Record_Reset(void)",
    "void CNC_LoadDlg_Push_Input(int key)",
    "void CNC_LoadDlg_Push_Message(int result)",
    "KeyNumType CNC_Next_Input(void)",
    "void GraphicViewPortClass::Clear(void)",
    "RemapControlType * GadgetClass::Get_Color_Scheme(void)",
    "void const * MFCD::Retrieve(char const * filename)",
    "int WWMessageBox::Process(int msg, int, int, int)",
    "void ThemeClass::Fade_Out(void)",
    "void KeyboardClass::Clear(void)",
    "void PaletteClass::Set(void)",
    "bool Is_Speaking(void)",
    "void strtrim(char * string)",
)

# Nothing from the umbrella may survive.
UMBRELLA_NAMES = ("LinkClass", "function.h")

CLANG = ("clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED")


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def compile_errors(root: Path) -> int:
    """How many errors the compiler reports for the prepared extraction."""
    out = subprocess.run(
        list(CLANG) + ["-I", str(root), "-isystem", str(REPO / "cpp" / "win32shim"),
                       "-fsyntax-only", str(root / "loaddlg.cpp")],
        capture_output=True, text=True)
    return sum(1 for line in out.stderr.splitlines() if ": error:" in line)


def route_umbrella(root: Path) -> None:
    cpp = root / "loaddlg.cpp"
    text = cpp.read_text()
    if re.search(r'#include\s+"function\.h"', text):
        cpp.write_text(re.sub(r'#include(\s+)"function\.h"',
                              r'#include\1"loaddlg.h"', text))


def insert_stub(root: Path) -> None:
    header = root / "loaddlg.h"
    text = header.read_text()
    if '#include "loaddlgstub.h"' in text:
        return
    guard = "#ifndef LOADDLG_H\n#define LOADDLG_H"
    if guard in text:
        header.write_text(text.replace(
            guard,
            '#ifndef LOADDLG_H\n#include "loaddlgstub.h"\n#define LOADDLG_H', 1))


def assert_post_state(root: Path) -> None:
    cpp = (root / "loaddlg.cpp").read_text()
    header = (root / "loaddlg.h").read_text()
    stub = (root / "loaddlgstub.h").read_text()
    stub_cpp = (root / "loaddlgstub.cpp").read_text()

    if not re.search(r'#include\s+"loaddlg\.h"', cpp):
        raise SystemExit("prepare_loaddlg: loaddlg.cpp does not include its header")
    if re.search(r'#include\s+"function\.h"', cpp + header + stub):
        raise SystemExit("prepare_loaddlg: the umbrella include survived")
    if not re.search(r"#ifndef LOADDLG_H\n#include \"loaddlgstub\.h\"\n"
                     r"#define LOADDLG_H", header):
        raise SystemExit("prepare_loaddlg: the stub is not included after the guard")
    for member in MEMBERS:
        if member not in cpp:
            raise SystemExit("prepare_loaddlg: %s did not survive" % member)

    for wanted in STUB_REQUIRED:
        if wanted not in stub:
            raise SystemExit("prepare_loaddlg: the stub is missing %r" % wanted)
    for wanted in STUB_CPP_REQUIRED:
        if wanted not in stub_cpp:
            raise SystemExit(
                "prepare_loaddlg: the recorder TU is missing %r" % wanted)

    stripped = strip_comments(stub)
    for name in UMBRELLA_NAMES:
        if re.search(r"\b%s\b" % re.escape(name), stripped):
            raise SystemExit(
                "prepare_loaddlg: the umbrella name %s leaked into the stub"
                % name)

    errors = compile_errors(root)
    if errors:
        raise SystemExit(
            "prepare_loaddlg: the extraction still has %d compile errors"
            % errors)


HOIST_ONLY_PAIRS = [
    ("ControlClass", "GadgetClass"),
    ("ToggleClass", "ControlClass"),
    ("TextButtonClass", "ToggleClass"),
    ("EditClass", "ControlClass"),
    ("ListClass", "ControlClass"),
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
    route_umbrella(root)
    insert_stub(root)
    assert_post_state(root)
    write_hierarchy(root)
    print("prepare_loaddlg: %s is prepared (0 compile errors)" % root)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
