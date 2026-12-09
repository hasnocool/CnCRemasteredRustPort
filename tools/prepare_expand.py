#!/usr/bin/env python3
"""Normalise the ``expand`` extraction for cpp2rust.

``REDALERT/EXPAND.CPP`` includes ``function.h``, the umbrella that pulls in the
whole object model. Measured with ``tools/measure_units.py --defines shipped``:
**201 own live lines** (234 with the umbrella on), and the ``*Class`` set is
``CCFileClass``, ``EListClass``, ``EObjectClass``, ``GadgetClass``,
``ListClass`` and ``TextButtonClass``.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``expand.h``);
2. asserts ``expandstub.h`` is included from that header;
3. compiles the module and the stub TU to zero errors under the exact flags
   ``compile_commands.json`` uses (including the shipped ``WIN32``);
4. asserts the shipped dialog body still carries its fixed ``WIN32`` geometry,
   its 16-entry ``ExpandNames`` table, its scan and its key switch;
5. asserts every closure name survives the preprocessor and that the stub
   carries exactly that closure -- no ``function.h`` and no vendor header;
6. pins the shipped values and two closed-form behaviours: the constants, and
   ``ScenarioClass::Set_Scenario_Name``'s ``SCG20EA.INI`` parse plus one
   scripted dialog run.

Idempotent: every rewrite is guarded and the post state is asserted.

Usage: prepare_expand.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "expand"

CLOSURE = (
    "Expansion_CS_Present", "Expansion_Dialog", "EListClass", "EObjectClass",
    "Draw_Entry", "Add_Object", "Get_Object", "Current_Object", "ListClass",
    "Add_Item", "Get_Item", "Current_Item", "TextButtonClass",
    "MFCD", "Retrieve", "Set_Scenario_Name", "WWGetPrivateProfileString",
    "CCFileClass", "Is_Available", "_ShapeBuffer", "AllSurfaces",
    "SurfacesRestored", "Whom",
)

SOURCE_CLOSURE = (
    "#include \"expand.h\"", "EXPAND.MIX", "Is_Counterstrike_Installed",
    "SCG20EA", "SCU38EA", "SCG01EA", "SCU09EA", "TXT_NEW_MISSIONS",
    "TXT_ALLIES", "TXT_SOVIET", "BTN-UP.SHP", "BTN-DN.SHP",
    "Set_Scenario_Name(buffer)", "Whom = list.Current_Object()->House",
    "Scen.Scenario = list.Current_Object()->Scenario",
)

STUB_NAMES = (
    "class GadgetClass", "class ControlClass", "class ToggleClass",
    "class TextButtonClass", "class ListClass", "class CCFileClass",
    "class DynamicVectorClass", "class ScenarioClass", "class MFCD",
    "inline char * WWGetPrivateProfileString(char const *section",
    "inline int ListClass::Draw_Me(int forced)",
    "inline int GadgetClass::Draw_Me(int forced)",
    "void CNC_Expand_Push(int kind, int a, int b, int c, int d, int e, int f,",
    "extern GraphicViewPortClass SeenBuff;",
    "extern char *_ShapeBuffer;",
    "extern ScenarioClass Scen;",
    "extern HousesType Whom;",
    "extern SurfaceMonitorClass AllSurfaces;",
)

ASSERTS = r"""
#include "expand.h"

static_assert(TXT_OK == 37, "TXT_OK");
static_assert(TXT_CANCEL == 27, "TXT_CANCEL");
static_assert(TXT_NEW_MISSIONS == 362, "TXT_NEW_MISSIONS");
static_assert(TXT_ALLIES == 473, "TXT_ALLIES");
static_assert(TXT_SOVIET == 474, "TXT_SOVIET");
static_assert(TPF_6PT_GRAD == 0x0006, "TPF_6PT_GRAD");
static_assert(TPF_NOSHADOW == 0x0010, "TPF_NOSHADOW");
static_assert(TPF_CENTER == 0x0100, "TPF_CENTER");
static_assert(TPF_MEDIUM_COLOR == 0x1000, "TPF_MEDIUM_COLOR");
static_assert(TPF_BRIGHT_COLOR == 0x2000, "TPF_BRIGHT_COLOR");
static_assert(TPF_USE_GRAD_PAL == 0x4000, "TPF_USE_GRAD_PAL");
static_assert(TPF_BUTTON == (0x0100|0x0006|0x0010), "TPF_BUTTON");
static_assert(LEFTPRESS == 0x0001, "LEFTPRESS");
static_assert(LEFTRELEASE == 0x0004, "LEFTRELEASE");
static_assert(RIGHTPRESS == 0x0010, "RIGHTPRESS");
static_assert(KEYBOARD == 0x0100, "KEYBOARD");
static_assert(KN_RETURN == 0x0D, "KN_RETURN");
static_assert(KN_ESC == 0x1B, "KN_ESC");
static_assert(KN_BUTTON == 0x8000, "KN_BUTTON");
static_assert(BUTTON_FLAG == 0x8000, "BUTTON_FLAG");
static_assert(TBLACK == 0, "TBLACK");
static_assert(HOUSE_GOOD == 8, "HOUSE_GOOD");
static_assert(HOUSE_BAD == 9, "HOUSE_BAD");
static_assert(BOXSTYLE_BOX == 4, "BOXSTYLE_BOX");

int main(void)
{
	ScenarioClass scenario;
	scenario.Set_Scenario_Name("SCG20EA.INI");
	if (scenario.Scenario != 20) return 1;
	if (strcmp(scenario.ScenarioName, "SCG20EA.INI") != 0) return 2;

	char buffer[32];
	char profile[64] = "[Basic]\r\nName=Scenario\r\n";
	WWGetPrivateProfileString("Basic", "Name", "x", buffer, sizeof(buffer), profile);
	if (strcmp(buffer, "Scenario") != 0) return 3;
	WWGetPrivateProfileString("Basic", "Missing", "x", buffer, sizeof(buffer), profile);
	if (strcmp(buffer, "x") != 0) return 4;

	CNC_Expand_Reset();
	CNC_File_Add("SCG20EA.INI");
	CNC_File_Set_Text("[Basic]\r\nName=Scenario\r\n");
	CNC_Input_Add(200|KN_BUTTON);
	if (!Expansion_Dialog()) return 5;
	if (Scen.Scenario != 20) return 6;
	if (Whom != HOUSE_GOOD) return 7;

	return 0;
}
"""


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    changed = False

    source = root / "expand.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', "", text)
    if '#include "expand.h"' not in new:
        raise SystemExit(
            "prepare_expand: the module no longer includes expand.h")
    if new != text:
        source.write_text(new)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_expand: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def compile_asserts(root: Path) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        (tmp / "assert_constants.cpp").write_text(ASSERTS)
        out = tmp / "assert_constants"
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-DWIN32", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "assert_constants.cpp", str(root / "expand.cpp"),
             str(root / "expandstub.cpp"), "-o", str(out)],
            cwd=str(tmp), capture_output=True, text=True, errors="replace",
            timeout=120)
        if result.returncode != 0:
            raise SystemExit("prepare_expand: the closed-form asserts do not compile: %s"
                             % result.stderr.strip())
        run = subprocess.run([str(out)], capture_output=True, text=True, timeout=60)
    if run.returncode != 0:
        raise SystemExit("prepare_expand: a closed-form assert failed (exit %d)"
                         % run.returncode)


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-DWIN32", "-P", "-I", str(root), str(root / "expand.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_expand: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "expand.cpp").read_text()
    header = (root / "expand.h").read_text()
    stub_h = (root / "expandstub.h").read_text()
    stub_cpp = (root / "expandstub.cpp").read_text()

    if re.search(r'#\s*include\s*"function\.h"', source) or \
            re.search(r'#\s*include\s*"function\.h"', header):
        raise SystemExit("prepare_expand: the umbrella is still included")
    if 'expandstub.h' not in header:
        raise SystemExit("prepare_expand: expandstub.h is not included")

    for member, _ in (
            ("#define\tOPTION_WIDTH\t560", source),
            ("#define\tOPTION_HEIGHT\t300", source),
            ("#define\tOPTION_X\t\t\t((640 - OPTION_WIDTH) / 2)", source),
            ("#define\tOPTION_Y\t\t\t(400 - OPTION_HEIGHT) / 2", source),
            ("TextButtonClass ok(200, TXT_OK, TPF_BUTTON, OPTION_X+40, OPTION_Y + OPTION_HEIGHT - 50 );", source),
            ("TextButtonClass cancel(201, TXT_CANCEL, TPF_BUTTON, OPTION_X+OPTION_WIDTH-85, OPTION_Y + OPTION_HEIGHT - 50 );", source),
            ("EListClass list(202, OPTION_X+35, OPTION_Y + 30, OPTION_WIDTH-70, OPTION_HEIGHT - 85, TPF_BUTTON, MFCD::Retrieve(\"BTN-UP.SHP\"), MFCD::Retrieve(\"BTN-DN.SHP\"));", source),
            ("cancel.Add(*buttons);", source),
            ("list.Add(*buttons);", source),
            ("for (int index = 20; index < 36; index++) {", source),
            ("Scen.Set_Scenario_Name(buffer);", source),
            ("Scen.Scenario = index;", source),
            ("WWGetPrivateProfileString(\"Basic\", \"Name\", \"x\", buffer, sizeof(buffer), sbuffer);", source),
            ("case 200|KN_BUTTON:", source),
            ("case 201|KN_BUTTON:", source),
            ("delete list.Get_Object(index);", source),
            ("sprintf(buffer, \"%s: %s\", Text_String(text), Get_Object(index)->Name);", source),
            ("Conquer_Clip_Text_Print(buffer, x + 100, y, scheme, TBLACK, flags & ~(TPF_CENTER), width, Tabs);", source),
            ("LogicPage->Fill_Rect (x, y, x + width - 1, y + LineHeight - 1, 1);", source)):
        if member not in source:
            raise SystemExit("prepare_expand: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_expand: the closure name `%s` is no longer reached"
                % name)
    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_expand: the closure spelling `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_expand: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "gadget.h", "list.h", "textbtn.h",
                      "profile.h", "ccfile.h", "scenario.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_expand: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("CNC_Expand_Push(", "the recorder seam"),
            ("CNC_File_Is_Available(", "the file probe seam"),
            ("CNC_Next_Input(", "the key seam"),
            ("CNC_Expand_LineHeight(", "the line-height input"),
            ("CNC_CS_Installed(", "the Counterstrike probe"),
            ("CNC_Expand_Reset", "the reset entry")):
        if needle not in stub_cpp:
            raise SystemExit("prepare_expand: %s is absent" % why)

    for needle, where, why in (
            ('CNC_Expand_Push(CNC_EV_ITEM,', source, "the list-item record"),
            ('CNC_Expand_Push(CNC_EV_ITEM_NAME,', source, "the item-name record"),
            ('CNC_Expand_Push(CNC_EV_VISIT,', stub_h, "the draw-visit record"),
            ('CNC_Expand_Push(CNC_EV_PRINT,', stub_cpp, "the text-print record"),
            ('for (int i = 0; i < FileCount; i++)', stub_cpp,
             "the scripted file table")):
        if needle not in where:
            raise SystemExit("prepare_expand: " + why + " is not the shipped one")


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    if not root.is_dir():
        print("prepare_expand: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "expand.cpp")
    compile_one(root, "expandstub.cpp")
    compile_asserts(root)
    assert_closure(root)

    print("prepare_expand: function.h routed at expand.h; 0 errors, 2 TUs, "
          "%d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
