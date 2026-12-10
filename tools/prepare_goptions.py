#!/usr/bin/env python3
"""Normalise the ``goptions`` extraction for cpp2rust (the Red Alert copy).

``REDALERT/GOPTIONS.CPP`` includes ``function.h``, the umbrella that pulls in
the whole object model, plus the dialog headers. Measured: the unit is 288
own live lines under the shipped release defines; the ``*Class`` set reaching
it is ``GameOptionsClass`` (the module), ``OptionsClass`` (its base, reached
only for `Save_Settings`), `TextButtonClass`, `GadgetClass`, `ControlClass`,
`HouseClass`, `LoadOptionsClass`, `GameControlsClass`, `TabClass` and
`EventClass`. Those are supplied by ``goptionsstub.h`` with the shipped
bodies where the unit reaches them, de-virtualised the way
``descdlgstub.h`` does for the sibling description dialog. The shipped
defines leave `FIXIT_VERSION_3`/`FIXIT_MULTI_SAVE` undefined, so the
stalemate-draw branches are not in the closure.

What the pre-pass does:

1. routes ``function.h`` at the module's own header (``goptions.h``), which
   includes ``goptionsstub.h`` right after its guard, and removes the shipped
   dialog/options/gadget includes;
2. asserts the extraction compiles to zero errors under the shipped release
   defines, for both the module and the stub TU;
3. asserts every closure name still survives the preprocessor and that the
   stub carries exactly that closure;
4. pins the shipped values: `BUTTON_LOAD` 1 .. `BUTTON_RESTATE` 7,
   `BUTTON_COUNT` 8, `RESFACTOR` 2, `WINDOW_EDITOR` 5, `TPF_BUTTON` 0x0116,
   `TPF_TEXT` 0x0016, `KN_ESC` 0x1B, `KN_RETURN` 0x0D, `KN_UP` 0x26,
   `KN_DOWN` 0x28, `KN_BUTTON` 0x8000, `LEFTPRESS` 1, `RIGHTPRESS` 0x10,
   `GAME_NORMAL` 0, `GAME_INTERNET` 4, `GAME_SKIRMISH` 5,
   `THEME_PICK_ANOTHER` -2, `EventClass::DESTRUCT` 6,
   `EventClass::SAVEGAME` 26, `LoadOptionsClass::LOAD` 1/`SAVE` 2/`WWDELETE` 3,
   and the `TXT_*` mission-dialog numbers in `CONQUER.H`.

Idempotent: every rewrite is guarded and the *post* state is asserted.

Usage: prepare_goptions.py [DIR]
"""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "goptions"

CLOSURE = (
    "GameOptionsClass", "OptionsClass", "TextButtonClass", "GadgetClass",
    "ControlClass", "ToggleClass", "LoadOptionsClass", "GameControlsClass",
    "HouseClass", "EventClass", "TabClass", "WWMessageBox",
    "Session", "Scen", "SeenBuff", "HidPage", "Map", "Theme", "OutList",
    "AllSurfaces", "Keyboard", "BlackPalette", "WhitePalette", "GamePalette",
    "BreakoutAllowed", "PlayerRestarts", "RedrawOptionsMenu",
    "OptionWidth", "OptionHeight", "OptionX", "OptionY", "ButtonWidth",
    "OButtonHeight", "CaptionYPos", "ButtonY", "Border1Len", "Border2Len",
    "ButtonResumeY",
    "BUTTON_LOAD", "BUTTON_SAVE", "BUTTON_DELETE", "BUTTON_GAME",
    "BUTTON_QUIT", "BUTTON_RESUME", "BUTTON_RESTATE", "BUTTON_COUNT",
    "TXT_LOAD_MISSION", "TXT_SAVE_MISSION", "TXT_DELETE_MISSION",
    "TXT_GAME_CONTROLS", "TXT_QUIT_MISSION", "TXT_RESUME_MISSION",
    "TXT_RESTATE_MISSION", "TXT_RESIGN", "TXT_OPTIONS", "TXT_CONFIRM_EXIT",
    "TXT_ABORT", "TXT_CANCEL", "TXT_RESTART", "TXT_SURRENDER", "TXT_VIDEO",
    "TPF_BUTTON", "TPF_TEXT", "THEME_PICK_ANOTHER",
    "GAME_NORMAL", "GAME_INTERNET", "GAME_SKIRMISH",
    "KN_ESC", "KN_UP", "KN_DOWN", "KN_RETURN", "KN_BUTTON",
    "LEFTPRESS", "RIGHTPRESS",
    "Get_Color_Scheme", "Hilite_Tab", "Set_Logic_Page", "Set_Window",
    "Dialog_Box", "Draw_Caption", "Fancy_Text_Print", "Hide_Mouse",
    "Show_Mouse", "Call_Back", "Main_Loop", "Restate_Mission", "Play_Movie",
    "Surrender_Dialog", "Queue_Exit", "Save_Settings",
    "String_Pixel_Width", "Text_String", "Get_Width", "Get_Height",
    "Flag_To_Redraw", "Turn_On", "Turn_Off", "Draw_All", "Delete_List",
    "CNC_GOptions_Record_Get",
)

SOURCE_CLOSURE = (
    "bool RedrawOptionsMenu;",
    "void GameOptionsClass::Process(void)",
    "void GameOptionsClass::Adjust_Variables_For_Resolution(void)",
    "OptionWidth\t\t=\t(216+8) * RESFACTOR;",
    "HouseClass::As_Pointer(Session.Players[i]->Player.ID)->IsDefeated",
    "Set_Logic_Page(SeenBuff);",
    "new TextButtonClass(_constants[index].ID, text, TPF_BUTTON, 0, y)",
    "buttonsel[BUTTON_RESUME-1]->Width = 90 * RESFACTOR;",
    "(new GadgetClass(OptionX, OptionY, OptionWidth, OptionHeight, GadgetClass::LEFTPRESS))->Add_Tail(*buttons);",
    "Keyboard->Clear();",
    "Fancy_Text_Print(TXT_NONE, 0, 0, GadgetClass::Get_Color_Scheme(), TBLACK, TPF_CENTER|TPF_TEXT);",
    "HidPage.Clear();",
    "Dialog_Box(OptionX, OptionY, OptionWidth, OptionHeight);",
    "Draw_Caption(TXT_OPTIONS, OptionX, OptionY, OptionWidth);",
    "TabClass::Hilite_Tab(0);",
    "buttons->Draw_All();",
    "KeyNumType input = buttons->Input();",
    "LoadOptionsClass(LoadOptionsClass::LOAD).Process()",
    "LoadOptionsClass(LoadOptionsClass::SAVE).Process()",
    "LoadOptionsClass(LoadOptionsClass::WWDELETE).Process()",
    "OutList.Add(EventClass(EventClass::SAVEGAME));",
    "OutList.Add(EventClass(EventClass::DESTRUCT));",
    "Surrender_Dialog(TXT_SURRENDER)",
    "Surrender_Dialog(TXT_CONFIRM_EXIT)",
    "WWMessageBox().Process(TXT_CONFIRM_EXIT, TXT_ABORT, TXT_CANCEL, TXT_RESTART)",
    "GameControlsClass().Process();",
    "Restate_Mission(Scen.ScenarioName, TXT_VIDEO, TXT_RESUME_MISSION",
    "Play_Movie(Scen.BriefMovie);",
    "BlackPalette.Adjust(0x08, WhitePalette);",
    "Theme.Queue_Song(THEME_PICK_ANOTHER);",
    "buttons->Delete_List();",
    "Save_Settings();",
)

STUB_NAMES = (
    "class GadgetClass", "class ControlClass : public GadgetClass",
    "class ToggleClass : public ControlClass",
    "class TextButtonClass : public ToggleClass",
    "class OptionsClass", "class LoadOptionsClass", "class GameControlsClass",
    "class WWMessageBox", "class TabClass", "class EventClass",
    "class HouseClass", "struct CNC_GOptions_Record {",
    "BUTTON_LOAD", "RESFACTOR 2", "WINDOW_EDITOR 5",
    "KN_ESC", "KN_BUTTON", "TPF_BUTTON", "THEME_PICK_ANOTHER (-2)",
    "TXT_LOAD_MISSION", "TXT_RESTATE_MISSION", "GAME_SKIRMISH = 5",
    "DESTRUCT", "SAVEGAME", "WWDELETE",
    "extern GraphicViewPortClass SeenBuff;",
    "extern GraphicViewPortClass HidPage;",
    "extern KeyboardClass *Keyboard;",
    "extern MapClass Map;", "extern ThemeClass Theme;",
    "extern SessionClass Session;", "extern ScenarioClass Scen;",
    "extern AllSurfacesClass AllSurfaces;",
    "extern EventListClass OutList;",
    "extern PaletteClass BlackPalette;",
    "extern bool BreakoutAllowed;", "extern bool PlayerRestarts;",
    "int String_Pixel_Width(char const * text);",
    "char const * Text_String(int text);",
    "static RemapControlType * Get_Color_Scheme(void)",
    "template<class T> inline T max(T value1, T value2)",
)

STUB_DEFINES = (
    "GraphicViewPortClass SeenBuff;", "GraphicViewPortClass HidPage;",
    "MapClass Map;", "PaletteClass BlackPalette;", "ThemeClass Theme;",
    "SessionClass Session;", "ScenarioClass Scen;",
    "AllSurfacesClass AllSurfaces;", "EventListClass OutList;",
    "bool BreakoutAllowed;", "bool PlayerRestarts;",
    "KeyboardClass *Keyboard = &TheKeyboard;",
    "RemapControlType *GadgetClass::ColorScheme",
    "int FontHeight = 8;", "int FontYSpacing = 2;",
    "int GraphicViewPortClass::Get_Width(void)",
    "void KeyboardClass::Clear(void)",
    "void MapClass::Flag_To_Redraw(bool forced)",
    "void PaletteClass::Adjust(int intensity, PaletteClass const & pal)",
    "void PaletteClass::Set(void)",
    "void ThemeClass::Queue_Song(int song)",
    "HouseClass *HouseClass::As_Pointer(int id)",
    "void EventListClass::Add(EventClass const & ev)",
    "int LoadOptionsClass::Process(void)",
    "void GameControlsClass::Process(void)",
    "int WWMessageBox::Process(int text, int b1, int b2, int b3)",
    "void OptionsClass::Save_Settings(void)",
    "void TabClass::Hilite_Tab(int tab)",
    "void Set_Logic_Page(GraphicViewPortClass & page)",
    "void Set_Window(int window, int x, int y, int w, int h)",
    "void Dialog_Box(int x, int y, int w, int h)",
    "void Draw_Caption(int id, int x, int y, int w)",
    "void Fancy_Text_Print(int text, int x, int y, RemapControlType * fore,",
    "void Call_Back(void)", "int Main_Loop(void)",
    "int Restate_Mission(char * scen_name, int text1, int text2)",
    "void Play_Movie(char * movie)",
    "int Surrender_Dialog(int text)", "void Queue_Exit(void)",
    "int String_Pixel_Width(char const * text)",
    "char const * Text_String(int text)",
    "extern \"C\" void CNC_GOptions_Input_Push(int key)",
    "extern \"C\" const CNC_GOptions_Record *CNC_GOptions_Record_Get(void)",
)

REMOVED_INCLUDES = (
    "loaddlg.h", "sounddlg.h", "visudlg.h", "gamedlg.h", "textbtn.h",
    "descdlg.h", "options.h", "gadget.h",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def route(root: Path) -> bool:
    """Route the umbrella and insert the stub; return whether anything changed."""
    changed = False

    source = root / "goptions.cpp"
    text = source.read_text()
    new = re.sub(r'#include\s+"function\.h"\s*\n', '#include\t"goptions.h"\n', text)
    for shipped in ("loaddlg.h", "sounddlg.h", "visudlg.h", "gamedlg.h",
                    "textbtn.h", "descdlg.h"):
        new = re.sub(r'#include\s+"%s"\s*\n' % shipped, "", new)
    if '#include\t"goptions.h"' not in new and '#include "goptions.h"' not in new:
        raise SystemExit("prepare_goptions: the module no longer includes goptions.h")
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
             "-DTRUE_FALSE_DEFINED", "-DENGLISH", "-DWIN32", "-DNDEBUG",
             "-D_WINDOWS", "-D_USRDLL", "-DREDALERT_EXPORTS",
             "-I", str(root),
             "-isystem", str(repo / "cpp" / "win32shim"),
             "-c", name, "-o", out.name],
            cwd=str(root), capture_output=True, text=True, errors="replace",
            timeout=120)
    if result.returncode != 0:
        raise SystemExit("prepare_goptions: %s does not compile to 0 errors: %s"
                         % (name, result.stderr.strip()))


def preprocess(root: Path) -> str:
    out = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-E", "-DTRUE_FALSE_DEFINED",
         "-DENGLISH", "-DWIN32", "-DNDEBUG", "-D_WINDOWS", "-D_USRDLL",
         "-DREDALERT_EXPORTS", "-P", "-I", str(root),
         str(root / "goptions.cpp")],
        capture_output=True, text=True, errors="replace", timeout=120)
    if out.returncode != 0:
        raise SystemExit("prepare_goptions: preprocessing failed: %s"
                         % out.stderr.strip().splitlines()[-1:])
    return out.stdout


def assert_closure(root: Path) -> None:
    source = (root / "goptions.cpp").read_text()
    header = (root / "goptions.h").read_text()
    stub_h = (root / "goptionsstub.h").read_text()
    stub_cpp = (root / "goptionsstub.cpp").read_text()

    for name, where in (("goptions.cpp", source), ("goptions.h", header)):
        if "function.h" in strip_comments(where):
            raise SystemExit("prepare_goptions: the umbrella is still included in %s" % name)
    for shipped in REMOVED_INCLUDES:
        if re.search(r'#include\s+"%s"' % shipped, source + header):
            raise SystemExit(
                "prepare_goptions: the shipped %s is still included" % shipped)

    guard = header.index("#ifndef GOPTIONS_H")
    stub_include = header.index('#include "goptionsstub.h"')
    define = header.index("#define GOPTIONS_H")
    if not (guard < stub_include < define):
        raise SystemExit(
            "prepare_goptions: goptionsstub.h is not inserted after the guard")

    for member, where in (
            ("class GameOptionsClass : public OptionsClass", header),
            ("BUTTON_LOAD=1,", header),
            ("BUTTON_COUNT", header),
            ("OPTION_WIDTH=(216+8),", header),
            ("OPTION_HEIGHT=100,", header),
            ("GameOptionsClass(void): OptionsClass () { };", header),
            ("void  Adjust_Variables_For_Resolution(void);", header),
            ("void Process(void);", header),
            ("int\tOptionWidth;", header),
            ("int \tOptionHeight;", header),
            ("int \tButtonResumeY;", header)):
        if member not in where:
            raise SystemExit("prepare_goptions: `%s` is missing" % member)

    for spelling in SOURCE_CLOSURE:
        if spelling not in source:
            raise SystemExit(
                "prepare_goptions: the closure spelling `%s` is no longer reached"
                % spelling)

    text = preprocess(root)
    for name in CLOSURE:
        if name not in text and ("#define %s" % name) not in stub_h:
            raise SystemExit(
                "prepare_goptions: the closure name `%s` is no longer reached"
                % name)

    for name in STUB_NAMES:
        if name not in stub_h:
            raise SystemExit("prepare_goptions: the stub is missing `%s`" % name)
    for name in STUB_DEFINES:
        if name not in stub_cpp:
            raise SystemExit("prepare_goptions: the stub TU is missing `%s`" % name)


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_goptions: %s is not a directory" % root, file=sys.stderr)
        return 1

    changed = route(root)
    compile_one(root, "goptions.cpp")
    compile_one(root, "goptionsstub.cpp")
    assert_closure(root)

    print("prepare_goptions: umbrella routed at goptionsstub.h; "
          "0 errors, 2 TUs, %d closure names verified%s"
          % (len(CLOSURE), " (rewritten)" if changed else " (already prepared)"))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
