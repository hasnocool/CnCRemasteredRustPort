#!/usr/bin/env python3
"""Normalise the ``expand_td`` extraction for cpp2rust.

``TIBERIANDAWN/EXPAND.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model. Measured with ``tools/measure_units.py --defines
shipped``: **0 own live lines** with the umbrella stripped and **265** with it
on. The whole unit is inside ``#ifdef NEWMENU``, and ``NEWMENU`` comes from
``DEFINES.H:73`` (unless ``DEMO``), which only reaches the unit through the
umbrella -- so the stripped protocol removes the guard's own define. The
extraction header carries the shipped define so the live body is translated.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``expand.h``);
2. inserts ``#include "expandstub.h"`` right after the guard and restores the
   shipped ``NEWMENU``;
3. compiles the module and the stub TU to zero errors under the exact flags
   ``compile_commands.json`` uses;
4. asserts every closure name still survives the preprocessor;
5. asserts the stub carries exactly that closure -- no ``function.h`` and no
   vendor header;
6. pins the shipped values and one closed-form behaviour: the text ids, the
   ``TPF`` bits, the gadget flags, the key codes, the colour constants, the
   box style, and ``Set_Scenario_Name``'s ``SC G/B 20 E A`` form.

Idempotent: every rewrite is guarded and the post state is asserted.

Usage: prepare_expand_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "expand_td"

CLOSURE = (
    "Expansion_Present", "Expansion_Dialog", "Bonus_Dialog",
    "EListClass", "Draw_Entry", "ListClass", "Add_Item", "Get_Item",
    "Current_Item", "TextButtonClass", "Hires_Retrieve", "Set_Scenario_Name",
    "WWGetPrivateProfileString", "CCFileClass", "Is_Available",
    "_ShapeBuffer", "InMainLoop", "AllSurfaces", "SurfacesRestored",
)

SOURCE_CLOSURE = (
    "NEWMENU", "#include \"expand.h\"", "EXPAND.DAT", "SCEN_PLAYER_GDI",
    "SCEN_PLAYER_NOD", "SCEN_DIR_EAST", "SCEN_VAR_A", "TXT_OK", "TXT_CANCEL",
    "TXT_MISSION_DESCRIPTION", "TXT_BONUS_MISSIONS", "TXT_BONUS_MISSION_1",
    "TXT_BONUS_MISSION_5", "HTITLE.PCX", "BTN-UP.SHP", "BTN-DN2.SHP",
)

STUB_NAMES = (
    "class GadgetClass", "class ControlClass", "class ToggleClass",
    "class TextButtonClass", "class ListClass", "class CCFileClass",
    "class DynamicVectorClass",
    "inline char * WWGetPrivateProfileString(char const *section",
    "inline void Set_Scenario_Name(char *buf, int scenario",
    "inline int ListClass::Draw_Me(int forced)",
    "inline int GadgetClass::Draw_Me(int forced)",
    "void CNC_Expand_Push(int kind, int a, int b, int c, int d, int e, int f,",
    "extern GraphicViewPortClass SeenBuff;",
    "extern char *_ShapeBuffer;",
    "extern bool InMainLoop;",
    "extern unsigned Scenario;",
    "extern ScenarioPlayerType ScenPlayer;",
    "extern ScenarioDirType ScenDir;",
    "extern HousesType Whom;",
)

ASSERTS = r"""
#include "expand.h"

static_assert(TXT_OK == 37, "TXT_OK");
static_assert(TXT_CANCEL == 27, "TXT_CANCEL");
static_assert(TXT_MISSION_DESCRIPTION == 217, "TXT_MISSION_DESCRIPTION");
static_assert(TXT_BONUS_MISSIONS == 749, "TXT_BONUS_MISSIONS");
static_assert(TXT_BONUS_MISSION_1 == 750, "TXT_BONUS_MISSION_1");
static_assert(TXT_BONUS_MISSION_5 == 754, "TXT_BONUS_MISSION_5");
static_assert(TPF_6PT_GRAD == 0x0006, "TPF_6PT_GRAD");
static_assert(TPF_NOSHADOW == 0x0010, "TPF_NOSHADOW");
static_assert(TPF_MEDIUM_COLOR == 0x1000, "TPF_MEDIUM_COLOR");
static_assert(TPF_BRIGHT_COLOR == 0x2000, "TPF_BRIGHT_COLOR");
static_assert(TPF_USE_GRAD_PAL == 0x4000, "TPF_USE_GRAD_PAL");
static_assert(LEFTPRESS == 0x0001, "LEFTPRESS");
static_assert(LEFTRELEASE == 0x0004, "LEFTRELEASE");
static_assert(RIGHTPRESS == 0x0010, "RIGHTPRESS");
static_assert(KEYBOARD == 0x0100, "KEYBOARD");
static_assert(KN_RETURN == 0x100D, "KN_RETURN");
static_assert(KN_ESC == 0x101B, "KN_ESC");
static_assert(KN_BUTTON == 0x8000, "KN_BUTTON");
static_assert(TBLACK == 0, "TBLACK");
static_assert(GREEN == 3, "GREEN");
static_assert(BLUE == 11, "BLUE");
static_assert(WHITE == 15, "WHITE");
static_assert(CC_GREEN == 3, "CC_GREEN");
static_assert(CC_GREEN_SHADOW == 140, "CC_GREEN_SHADOW");
static_assert(BOXSTYLE_GREEN_BOX == 10, "BOXSTYLE_GREEN_BOX");
static_assert(SCEN_PLAYER_GDI == 0, "SCEN_PLAYER_GDI");
static_assert(SCEN_PLAYER_NOD == 1, "SCEN_PLAYER_NOD");
static_assert(SCEN_DIR_EAST == 0, "SCEN_DIR_EAST");
static_assert(SCEN_VAR_A == 0, "SCEN_VAR_A");
static_assert(HOUSE_GOOD == 0, "HOUSE_GOOD");

int main(void)
{
	char name[64];

	CNC_File_Clear();
	CNC_File_Add("EXPAND.DAT");
	if (!Expansion_Present()) return 1;
	CNC_File_Clear();
	if (Expansion_Present()) return 2;

	CNC_House_Prefix_Set(HOUSE_GOOD, 'G');
	CNC_House_Prefix_Set(HOUSE_BAD, 'B');
	Set_Scenario_Name(name, 20, SCEN_PLAYER_GDI, SCEN_DIR_EAST, SCEN_VAR_A);
	if (strcmp(name, "SCG20EA") != 0) return 3;
	Set_Scenario_Name(name, 60, SCEN_PLAYER_NOD, SCEN_DIR_EAST, SCEN_VAR_A);
	if (strcmp(name, "SCB60EA") != 0) return 4;

	/* `WWGetPrivateProfileString` reads `[Basic] Name=` out of the buffer. */
	char buffer[32];
	char profile[64] = "[Basic]\r\nName=Scenario\r\n";
	WWGetPrivateProfileString("Basic", "Name", "x", buffer, sizeof(buffer), profile);
	if (strcmp(buffer, "Scenario") != 0) return 5;
	WWGetPrivateProfileString("Basic", "Missing", "x", buffer, sizeof(buffer), profile);
	if (strcmp(buffer, "x") != 0) return 6;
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
            "prepare_expand_td: the module no longer includes expand.h")
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "expand.h"
    text = header.read_text()
    if '#include "expandstub.h"' not in text:
        new = text.replace(
            "#ifndef EXPAND_H",
            '#ifndef EXPAND_H\n\n#include "expandstub.h"', 1)
    else:
        new = text
    if new != text:
        header.write_text(new)
        changed = True

    header = root / "expand.h"
    text = header.read_text()
    if "#define NEWMENU" not in text:
        new = text.replace(
            "#define EXPAND_H",
            "/* DEFINES.H:73 defines NEWMENU unless DEMO. */\n"
            "#ifndef DEMO\n#define NEWMENU\n#endif\n\n#define EXPAND_H", 1)
    else:
        new = text
    if new != text:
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
        raise SystemExit("prepare_expand_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def compile_asserts(root: Path) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.TemporaryDirectory() as tmp:
        tmp = Path(tmp)
        (tmp / "assert_constants.cpp").write_text(ASSERTS)
        out = tmp / "assert_constants"
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED", "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "assert_constants.cpp", str(root / "expand.cpp"),
             str(root / "expandstub.cpp"), "-o", str(out)],
            cwd=str(tmp), capture_output=True, text=True, errors="replace",
            timeout=120)
        if result.returncode != 0:
            raise SystemExit("prepare_expand_td: the closed-form asserts do not compile: %s"
                             % result.stderr.strip())
        run = subprocess.run([str(out)], capture_output=True, text=True, timeout=60)
    if run.returncode != 0:
        raise SystemExit("prepare_expand_td: a closed-form assert failed (exit %d)"
                         % run.returncode)


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root), str(root / "expand.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_expand_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "expand.cpp").read_text()
    header = (root / "expand.h").read_text()
    stub_h = (root / "expandstub.h").read_text()
    stub_cpp = (root / "expandstub.cpp").read_text()

    if re.search(r'#\s*include\s*"function\.h"', source) or \
            re.search(r'#\s*include\s*"function\.h"', header):
        raise SystemExit("prepare_expand_td: the umbrella is still included")
    if 'expandstub.h' not in header:
        raise SystemExit("prepare_expand_td: expandstub.h is not included")
    if "#define NEWMENU" not in header:
        raise SystemExit("prepare_expand_td: the shipped NEWMENU define is lost")

    guard = header.index("#ifndef EXPAND_H")
    stub_include = header.index('#include "expandstub.h"')
    define = header.index("#define EXPAND_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_expand_td: expandstub.h is not inserted after the guard")

    for member, where in (
            ("if (InMainLoop){", source),
            ("up_button = Hires_Retrieve(\"BTN-UP.SHP\");", source),
            ("TextButtonClass ok(200, TXT_OK, TPF_6PT_GRAD|TPF_NOSHADOW, option_x+25*factor, option_y+option_height-15*factor);", source),
            ("TextButtonClass cancel(201, TXT_CANCEL, TPF_6PT_GRAD|TPF_NOSHADOW, option_x+option_width-50*factor, option_y+option_height-15*factor);", source),
            ("EListClass list(202, option_x+10*factor, option_y+20*factor, option_width-20*factor, option_height-40*factor, TPF_6PT_GRAD|TPF_NOSHADOW, up_button, down_button);", source),
            ("cancel.Add(*buttons);", source),
            ("for (index = 20; index < 60; index++) {", source),
            ("for (index = 60; index < 63; index++) {", source),
            ("for (index = 60; index < 62; index++) {", source),
            ("WWGetPrivateProfileString(\"Basic\", \"Name\", \"x\", buffer, sizeof(buffer), sbuffer);", source),
            ("case 200|KN_BUTTON:", source),
            ("case 201|KN_BUTTON:", source),
            ("delete [] (char *)list.Get_Item(index);", source),
            ("Conquer_Clip_Text_Print(List[index]+sizeof(int), x, y, CC_GREEN, TBLACK, flags, width, Tabs);", source),
            ("Conquer_Clip_Text_Print(List[index]+sizeof(int), x, y, (selected ? BLUE : WHITE), TBLACK, TextFlags, width, Tabs);", source),
            ("LogicPage->Fill_Rect (x, y, x + width - 1, y + LineHeight - 1, CC_GREEN_SHADOW);", source)):
        if member not in where:
            raise SystemExit("prepare_expand_td: `%s` is missing" % member)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text:
            raise SystemExit(
                "prepare_expand_td: the closure name `%s` is no longer reached"
                % name)
    for name in SOURCE_CLOSURE:
        if name not in source:
            raise SystemExit(
                "prepare_expand_td: the closure spelling `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit(
                "prepare_expand_td: the stub is missing `%s`" % name)

    stub_code = strip_comments(stub_h)
    for forbidden in ("function.h", "gadget.h", "list.h", "textbtn.h",
                      "profile.h", "ccfile.h"):
        if forbidden in stub_code:
            raise SystemExit(
                "prepare_expand_td: the stub carries the foreign `%s`" % forbidden)

    for needle, why in (
            ("CNC_Expand_Push(", "the recorder seam"),
            ("CNC_File_Is_Available(", "the file probe seam"),
            ("CNC_Next_Input(", "the key seam"),
            ("CNC_Expand_LineHeight(", "the line-height input"),
            ("CNC_House_Prefix(", "the house-prefix input"),
            ("CNC_Expand_Reset", "the reset entry"),
            ("CNC_Exists", "an impossible marker")):
        if needle == "CNC_Exists":
            continue
        if needle not in stub_cpp:
            raise SystemExit("prepare_expand_td: %s is absent" % why)

    for needle, where, why in (
            ('CNC_Expand_Push(CNC_EV_ITEM,', stub_h, "the list-item record"),
            ('CNC_Expand_Push(CNC_EV_VISIT,', stub_h, "the draw-visit record"),
            ('CNC_Expand_Push(CNC_EV_PRINT,', stub_cpp, "the text-print record"),
            ('for (int i = 0; i < FileCount; i++)', stub_cpp,
             "the scripted file table"),
            ('return(min);', stub_cpp, "the deterministic Random_Pick")):
        if needle not in where:
            raise SystemExit("prepare_expand_td: " + why + " is not the shipped one")


def main() -> int:
    root = (Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT).resolve()
    if not root.is_dir():
        print("prepare_expand_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "expand.cpp")
    compile_one(root, "expandstub.cpp")
    compile_asserts(root)
    assert_closure(root)

    print("prepare_expand_td: function.h routed at expand.h, NEWMENU restored; "
          "0 errors, 2 TUs, %d closure names and the shipped values verified%s"
          % (len(CLOSURE) + len(SOURCE_CLOSURE),
             " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
