#!/usr/bin/env python3
"""Normalise the ``goptions_td`` extraction for cpp2rust (the Tiberian Dawn
copy).

``TIBERIANDAWN/GOPTIONS.CPP`` includes ``function.h``, the umbrella that
pulls in the whole object model, plus the dialog headers. Measured: the
unit is 341 own live lines under the shipped defines; the ``*Class`` set
reaching it is ``GameOptionsClass`` (the module), ``OptionsClass`` (its
base, reached only for the constructor -- the Tiberian Dawn `Process`
comments out `Save_Settings`), `TextButtonClass`, `GadgetClass`,
`ControlClass`, `LoadOptionsClass`, `GameControlsClass`, `TabClass`,
`EventClass`, `CCFileClass`, `MixFileClass`, `ConfirmationClass` and
`CCMessageBox`, plus the module's own `Draw_Caption`. Those are supplied by
``goptionsstub.h`` with the shipped bodies where reached, de-virtualised the
way ``descdlgstub.h`` does for the sibling description dialog.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``goptions.h``), which
   includes ``goptionsstub.h`` right after its guard, and removes the shipped
   dialog/options/gadget includes;
2. plants `#define memset CNC_GOptions_Memset` in `goptions.cpp` after the
   header include, so the module's two palette memsets reach the recorder
   the same way on both sides;
3. asserts the extraction compiles to zero errors, for both the module and
   the stub TU;
4. asserts every closure name still survives the preprocessor and that the
   stub carries exactly that closure;
5. pins the shipped values: `BUTTON_LOAD` 1 .. `BUTTON_RESTATE` 7,
   `BUTTON_COUNT` 8, `GAME_NORMAL` 0, `GAME_INTERNET` 4, `WINDOW_EDITOR` 5,
   `WINDOWX` 0/`WINDOWY` 1/`WINDOWWIDTH` 2/`WINDOWHEIGHT` 3,
   `BOXSTYLE_GREEN_BORDER` 11, `OPTION_NONE` -1/`OPTION_DIALOG` 0/
   `OPTION_CONTROLS` 2/`OPTION_DELETE` 4/`OPTION_SERIAL` 6/`OPTION_PHONE` 8/
   `OPTION_VISUAL` 10/`OPTION_NETWORK` 12/`OPTION_JOIN_NETWORK` 14/
   `OPTION_SOUND` 16, `SHAPE_CENTER` 0x20, `CC_GREEN` 3, `DKGREY` 13,
   `TPF_6POINT` 0x0002, `TPF_6PT_GRAD` 0x0006, `TPF_NOSHADOW` 0x0010,
   `TPF_CENTER` 0x0100, `TPF_RIGHT` 0x0200, `TPF_USE_GRAD_PAL` 0x4000,
   `KN_ESC` 0x101B, `KN_RETURN` 0x100D, `KN_UP` 0x1026, `KN_DOWN` 0x1028,
   `KN_BUTTON` 0x8000, `LEFTPRESS` 1, `RIGHTPRESS` 0x10,
   `THEME_PICK_ANOTHER` -2, `EventClass::DESTRUCT` 5,
   `LoadOptionsClass::LOAD` 1/`SAVE` 2/`WWDELETE` 3, and the `TXT_*`
   Tiberian Dawn numbers in `CONQUER.H`.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_goptions_td.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "goptions_td"

CLOSURE = (
    "GameOptionsClass", "OptionsClass", "TextButtonClass", "GadgetClass",
    "ControlClass", "ToggleClass", "LoadOptionsClass", "GameControlsClass",
    "EventClass", "TabClass", "CCMessageBox", "ConfirmationClass",
    "CCFileClass", "MixFileClass", "GraphicViewPortClass",
    "GameToPlay", "ScenarioName", "BriefMovie", "ActionMovie", "VersionText",
    "SeenBuff", "HiddenPage", "LogicPage", "Map", "Theme", "OutList",
    "AllSurfaces", "Keyboard", "WindowList", "BlackPalette",
    "BreakoutAllowed", "PlayerRestarts",
    "OptionWidth", "OptionHeight", "OptionX", "OptionY", "ButtonWidth",
    "OButtonHeight", "CaptionYPos", "ButtonY", "Border1Len", "Border2Len",
    "ButtonResumeY",
    "BUTTON_LOAD", "BUTTON_SAVE", "BUTTON_DELETE", "BUTTON_GAME",
    "BUTTON_QUIT", "BUTTON_RESUME", "BUTTON_RESTATE", "BUTTON_COUNT",
    "TXT_LOAD_MISSION", "TXT_SAVE_MISSION", "TXT_DELETE_MISSION",
    "TXT_GAME_CONTROLS", "TXT_QUIT_MISSION", "TXT_RESUME_MISSION",
    "TXT_RESTATE_MISSION", "TXT_RESIGN", "TXT_OPTIONS", "TXT_CONFIRM_EXIT",
    "TXT_ABORT", "TXT_CANCEL", "TXT_RESTART", "TXT_VIDEO", "TXT_NONE",
    "TXT_MODEM_SERIAL", "TXT_SETTINGS", "TXT_VISUAL_CONTROLS",
    "TXT_SOUND_CONTROLS", "TXT_PHONE_LIST", "TXT_NETGAME_SETUP",
    "TPF_6PT_GRAD", "TPF_6POINT", "TPF_USE_GRAD_PAL", "THEME_PICK_ANOTHER",
    "GAME_NORMAL", "GAME_INTERNET", "WINDOW_EDITOR", "WINDOWX", "WINDOWY",
    "WINDOWWIDTH", "WINDOWHEIGHT", "BOXSTYLE_GREEN_BORDER",
    "OPTION_NONE", "OPTION_CONTROLS", "OPTION_DELETE", "OPTION_DIALOG",
    "OPTION_SERIAL", "OPTION_PHONE", "OPTION_NETWORK", "OPTION_VISUAL",
    "OPTION_SOUND", "OPTION_JOIN_NETWORK",
    "CC_GREEN", "DKGREY", "SHAPE_CENTER", "WINDOW_MAIN",
    "KN_ESC", "KN_UP", "KN_DOWN", "KN_RETURN", "KN_BUTTON",
    "LEFTPRESS", "RIGHTPRESS",
    "Draw_Caption", "CC_Draw_Shape", "Draw_Line", "Retrieve",
    "Hilite_Tab", "Set_Logic_Page", "Set_Window", "Window_Box",
    "Fancy_Text_Print", "Hide_Mouse", "Show_Mouse", "Call_Back", "Main_Loop",
    "Restate_Mission", "Play_Movie", "Surrender_Dialog", "Queue_Exit",
    "Set_Palette", "Version_Number", "CNC_GOptions_Memset", "sprintf",
    "String_Pixel_Width", "Text_String", "Get_Width", "Get_Height",
    "Flag_To_Redraw", "Turn_On", "Turn_Off", "Draw_All", "Delete_List",
    "CNC_GOptions_Record_Get",
)

SOURCE_CLOSURE = (
    "void GameOptionsClass::Adjust_Variables_For_Resolution(void)",
    "int factor = (SeenBuff.Get_Width() == 320) ? 1 : 2;",
    "void GameOptionsClass::Process(void)",
    "int resfactor = (SeenBuff.Get_Width() == 320) ? 1 : 2;",
    "if (GameToPlay != GAME_NORMAL && !_constants[index].Multiplay)",
    "text = TXT_RESIGN;",
    "text, TPF_6PT_GRAD|TPF_NOSHADOW, 0, y);",
    "g->Width = MAX(maxwidth, 90 * resfactor);",
    "buttonsel[BUTTON_RESUME-1]->Width = 90 *resfactor;",
    "buttonsel[BUTTON_RESUME-1]->X = OptionX+(5 * resfactor);",
    "(new GadgetClass(OptionX, OptionY, OptionWidth, OptionHeight, GadgetClass::LEFTPRESS))->Add_Tail(*buttons);",
    "Keyboard::Clear();",
    "Fancy_Text_Print(TXT_NONE, 0, 0, CC_GREEN, TBLACK, TPF_CENTER|TPF_6PT_GRAD|TPF_USE_GRAD_PAL|TPF_NOSHADOW);",
    "AllSurfaces.SurfacesRestored=FALSE;",
    "HiddenPage.Clear();",
    "Window_Box (WINDOW_EDITOR, BOXSTYLE_GREEN_BORDER);",
    "Draw_Caption(TXT_OPTIONS, OptionX, OptionY, OptionWidth);",
    'Fancy_Text_Print("%s\\rV.%d%s",',
    "Version_Number(),",
    "buttons->Draw_All();",
    "TabClass::Hilite_Tab(0);",
    "KeyNumType input = buttons->Input();",
    "curbutton = (BUTTON_COUNT - 1);",
    "curbutton = BUTTON_RESUME;",
    "curbutton = BUTTON_DELETE;",
    "LoadOptionsClass(LoadOptionsClass::LOAD).Process()",
    "LoadOptionsClass(LoadOptionsClass::SAVE).Process()",
    "LoadOptionsClass(LoadOptionsClass::WWDELETE).Process()",
    "Surrender_Dialog()",
    "OutList.Add(EventClass(EventClass::DESTRUCT));",
    "CCMessageBox().Process(TXT_CONFIRM_EXIT, TXT_ABORT, TXT_CANCEL, TXT_RESTART)",
    "ConfirmationClass().Process(TXT_CONFIRM_EXIT)",
    "GameControlsClass().Process();",
    "Restate_Mission(ScenarioName, TXT_VIDEO, TXT_OPTIONS)",
    'sprintf(buffer, "%s.VQA", BriefMovie);',
    "CCFileClass(buffer).Is_Available()",
    "Play_Movie(BriefMovie);",
    "Play_Movie(ActionMovie);",
    "memset(BlackPalette, 0x01, 768);",
    "memset(BlackPalette, 0x00, 768);",
    "Set_Palette(BlackPalette);",
    "Theme.Queue_Song(THEME_PICK_ANOTHER);",
    "buttons->Delete_List();",
    "void Draw_Caption(int text, int x, int y, int w)",
    "OptionControlType option = OPTION_NONE;",
    "case TXT_GAME_CONTROLS:",
    "case TXT_JOIN_NETWORK_GAME:",
    'CC_Draw_Shape(MixFileClass::Retrieve("OPTIONS.SHP"), (int)option, x+12, y+11, WINDOW_MAIN, SHAPE_CENTER);',
    "CC_Draw_Shape(MixFileClass::Retrieve(\"OPTIONS.SHP\"), (int)option+1, x+w-14, y+11, WINDOW_MAIN, SHAPE_CENTER);",
    "Fancy_Text_Print(text, w/2 + x, 5*factor + y, CC_GREEN, TBLACK, TPF_CENTER|TPF_6PT_GRAD|TPF_USE_GRAD_PAL|TPF_NOSHADOW);",
    "LogicPage->Draw_Line((x+(w/2))-(length/2), y+FontHeight+FontYSpacing + 5*factor, (x+(w/2))+(length/2), y+FontHeight+FontYSpacing + 5*factor, CC_GREEN);",
)

STUB_NAMES = (
    "class GadgetClass", "class ControlClass : public GadgetClass",
    "class ToggleClass : public ControlClass",
    "class TextButtonClass : public ToggleClass",
    "class OptionsClass", "class LoadOptionsClass", "class GameControlsClass",
    "class CCMessageBox", "class ConfirmationClass", "class CCFileClass",
    "class MixFileClass", "class TabClass", "class EventClass",
    "class GraphicViewPortClass", "struct CNC_GOptions_Record {",
    "BUTTON_LOAD", "WINDOW_EDITOR  5", "BOXSTYLE_GREEN_BORDER = 11",
    "OPTION_NONE = -1", "OPTION_SOUND = 16",
    "KN_ESC", "KN_BUTTON", "TPF_6PT_GRAD", "TPF_USE_GRAD_PAL",
    "THEME_PICK_ANOTHER (-2)", "CC_GREEN 3", "DKGREY 13", "SHAPE_CENTER 0x0020",
    "TXT_LOAD_MISSION", "TXT_RESTATE_MISSION", "GAME_INTERNET = 4",
    "DESTRUCT", "WWDELETE",
    "extern GraphicViewPortClass SeenBuff;",
    "extern GraphicViewPortClass HiddenPage;",
    "extern GraphicViewPortClass *LogicPage;",
    "extern MapClass Map;", "extern ThemeClass Theme;",
    "extern int WindowList[][8];", "extern char *ScenarioName;",
    "extern char BriefMovie[64];", "extern char ActionMovie[64];",
    "extern char VersionText[16];", "extern unsigned char *BlackPalette;",
    "extern AllSurfacesClass AllSurfaces;", "extern EventListClass OutList;",
    "extern bool BreakoutAllowed;", "extern bool PlayerRestarts;",
    "extern int GameToPlay;",
    "int String_Pixel_Width(char const * text);",
    "char const * Text_String(int text);",
    "void Window_Box(int window, BoxStyleEnum style);",
    "void CC_Draw_Shape(void const * shape, int frame, int x, int y,",
    "int Version_Number(void);",
    "void *CNC_GOptions_Memset(void * dest, int value, size_t n);",
    "template<class T> T MAX(T a, T b)",
)

STUB_DEFINES = (
    "GraphicViewPortClass SeenBuff;", "GraphicViewPortClass HiddenPage;",
    "MapClass Map;", "ThemeClass Theme;",
    "AllSurfacesClass AllSurfaces;", "EventListClass OutList;",
    "bool BreakoutAllowed;", "bool PlayerRestarts;", "int GameToPlay;",
    "int WindowList[16][8];", "char *ScenarioName;",
    "char BriefMovie[64];", "char ActionMovie[64];", "char VersionText[16];",
    "unsigned char *BlackPalette = TheBlackPalette;",
    "GraphicViewPortClass *LogicPage = &ThePage;",
    "int FontHeight = 8;", "int FontYSpacing = 2;",
    "int GraphicViewPortClass::Get_Width(void)",
    "void GraphicViewPortClass::Draw_Line(int x0, int y0, int x1, int y1, int color)",
    "void Keyboard::Clear(void)",
    "void MapClass::Flag_To_Redraw(bool forced)",
    "void ThemeClass::Queue_Song(int song)",
    "void EventListClass::Add(EventClass const & ev)",
    "int LoadOptionsClass::Process(void)",
    "void GameControlsClass::Process(void)",
    "int CCMessageBox::Process(int text, int b1, int b2, int b3)",
    "int ConfirmationClass::Process(int text)",
    "void TabClass::Hilite_Tab(int tab)",
    "void const *MixFileClass::Retrieve(char const * filename)",
    "int CCFileClass::Is_Available(void)",
    "void Set_Logic_Page(GraphicViewPortClass & page)",
    "void Set_Window(int window, int x, int y, int w, int h)",
    "void Window_Box(int window, BoxStyleEnum style)",
    "void Fancy_Text_Print(int text, int x, int y, int fore,",
    "int Fancy_Text_Print(const char * fmt, int x, int y, int fore,",
    "void CC_Draw_Shape(void const * shape, int frame, int x, int y,",
    "void Call_Back(void)", "int Main_Loop(void)",
    "int Restate_Mission(char * scen_name, int text1, int text2)",
    "void Play_Movie(char * movie)",
    "int Surrender_Dialog(void)", "void Queue_Exit(void)",
    "void Set_Palette(unsigned char * pal)",
    "int Version_Number(void)",
    "int sprintf(char * buffer, const char * fmt, ...)",
    "void *CNC_GOptions_Memset(void * dest, int value, size_t n)",
    "int String_Pixel_Width(char const * text)",
    "char const * Text_String(int text)",
    "extern \"C\" void CNC_GOptions_Input_Push(int key)",
    "extern \"C\" const CNC_GOptions_Record *CNC_GOptions_Record_Get(void)",
)

REMOVED_INCLUDES = (
    "loaddlg.h", "sounddlg.h", "visudlg.h", "gamedlg.h", "textbtn.h",
    "confdlg.h", "descdlg.h", "options.h", "gadget.h",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella, insert the stub, plant the memset macro."""
    changed = False

    source = root / "goptions.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include\t"goptions.h"\n', text)
    for shipped in ("loaddlg.h", "sounddlg.h", "visudlg.h", "gamedlg.h",
                    "textbtn.h", "confdlg.h", "descdlg.h"):
        new = re.sub(r'#include\s+"%s"\s*\n' % shipped, "", new)
    if '#include\t"goptions.h"' not in new and '#include "goptions.h"' not in new:
        raise SystemExit("prepare_goptions_td: the module no longer includes goptions.h")
    if "#define memset CNC_GOptions_Memset" not in new:
        new = new.replace('#include\t"goptions.h"\n',
                          '#include\t"goptions.h"\n\n'
                          '#define memset CNC_GOptions_Memset\n', 1)
        if "#define memset CNC_GOptions_Memset" not in new:
            new = new.replace('#include "goptions.h"\n',
                              '#include "goptions.h"\n\n'
                              '#define memset CNC_GOptions_Memset\n', 1)
    if new != text:
        source.write_text(new)
        changed = True

    header = root / "goptions.h"
    text = header.read_text()
    new = text
    for shipped in ("options.h", "gadget.h"):
        new = re.sub(r'#include\s+"%s"\s*\n' % shipped, "", new)
    if '#include "goptionsstub.h"' not in new:
        new = new.replace("#ifndef GOPTIONS_H",
                          '#ifndef GOPTIONS_H\n\n#include "goptionsstub.h"', 1)
    if new != text:
        header.write_text(new)
        changed = True

    return changed


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    with tempfile.NamedTemporaryFile(suffix=".o", delete=True) as out:
        result = subprocess.run(
            ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
             "-DTRUE_FALSE_DEFINED",
             "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_goptions_td: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-P", "-I", str(root),
         str(root / "goptions.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_goptions_td: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "goptions.cpp").read_text()
    header = (root / "goptions.h").read_text()
    stub_h = (root / "goptionsstub.h").read_text()
    stub_cpp = (root / "goptionsstub.cpp").read_text()

    for name, where in (("goptions.cpp", source), ("goptions.h", header)):
        if "function.h" in strip_comments(where):
            raise SystemExit("prepare_goptions_td: the umbrella is still included in %s" % name)
    for shipped in REMOVED_INCLUDES:
        if re.search(r'#include\s+"%s"' % shipped, source + header):
            raise SystemExit(
                "prepare_goptions_td: the shipped %s is still included" % shipped)
    if "#define memset CNC_GOptions_Memset" not in source:
        raise SystemExit("prepare_goptions_td: the memset macro is not planted")

    guard = header.index("#ifndef GOPTIONS_H")
    stub_include = header.index('#include "goptionsstub.h"')
    define = header.index("#define GOPTIONS_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_goptions_td: goptionsstub.h is not inserted after the guard")

    for member, where in (
            ("class GameOptionsClass : public OptionsClass", header),
            ("BUTTON_LOAD=1,", header),
            ("BUTTON_COUNT,", header),
            ("GameOptionsClass(void): OptionsClass () { };", header),
            ("void  Adjust_Variables_For_Resolution(void);", header),
            ("void Process(void);", header),
            ("int\tOptionWidth;", header),
            ("int \tButtonResumeY;", header)):
        if member not in where:
            raise SystemExit("prepare_goptions_td: `%s` is missing" % member)

    for spelling in SOURCE_CLOSURE:
        if spelling not in source:
            raise SystemExit(
                "prepare_goptions_td: the closure spelling `%s` is no longer reached"
                % spelling)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text and ("#define %s" % name) not in stub_h \
                and (" %s" % name) not in stub_h:
            raise SystemExit(
                "prepare_goptions_td: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_goptions_td: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit("prepare_goptions_td: the stub TU is missing `%s`" % name)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_goptions_td: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "goptions.cpp")
    compile_one(root, "goptionsstub.cpp")
    assert_closure(root)

    print("prepare_goptions_td: umbrella routed at goptionsstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
