#!/usr/bin/env python3
"""Prepare the Red Alert `gamedlg` extraction for translation.

`REDALERT/GAMEDLG.CPP` includes `function.h`, the umbrella that pulls in the
whole object model. Measured (`tools/measure_units.py`): 238 own live lines
(242 with the umbrella on), and the `*Class` set is `EventClass`,
`GadgetClass`, `GameControlsClass`, `OptionsClass`, `SliderClass`,
`SoundControlsClass`, `TextButtonClass` and `VisualControlsClass`. The
header's `sounddlg.h`/`visudlg.h` includes and the umbrella are routed at the
module header, which includes `gamedlgstub.h`.

What the pre-pass does, idempotently:

1. asserts `gamedlg.cpp` includes only the module header (no `function.h`,
   `sounddlg.h` or `visudlg.h`);
2. asserts the shipped bodies -- the Red Alert geometry at `RESFACTOR` 1,
   the `TPF_BUTTON`/`TPF_TEXT` styles, the scheme-coloured labels, the
   `Session.Type` branch, the `Map` redraw pass, the `WWMessageBox` no-sound
   path and the four button ids/launches -- are still there;
3. pins the shipped values in the stub and module header: `RESFACTOR` 1,
   `TPF_BUTTON` 0x0116 / `TPF_TEXT` 0x0016, `GAME_SKIRMISH` 5, the six
   recorder families and the two `Fancy_Text_Print` spellings;
4. compiles both TUs with 0 errors under the exact flags
   `compile_commands.json` uses.

Usage: prepare_gamedlg.py [DIR]
"""
import re
import subprocess
import sys
from pathlib import Path

DEFAULT = Path(__file__).resolve().parent.parent / "cpp" / "extracted" / "gamedlg"

SOURCE_BODIES = (
    "int\td_dialog_w = 232 * RESFACTOR;",
    "int\td_dialog_h = 141 * RESFACTOR;",
    "int\td_top_margin = 25 * RESFACTOR;",
    "int\td_txt6_h = (6 * RESFACTOR) + 1;",
    "int\td_speed_w = d_dialog_w - (34 * RESFACTOR);",
    "int\td_speed_x = d_dialog_x + (17 * RESFACTOR);",
    "int\td_visual_w = d_dialog_w - (40 * RESFACTOR);",
    "int\td_ok_y = d_dialog_y + d_dialog_h - d_ok_h - d_margin1 - (4 * RESFACTOR);",
    "RemapControlType * scheme = GadgetClass::Get_Color_Scheme();",
    "SliderClass gspeed_btn(BUTTON_SPEED, d_speed_x, d_speed_y, d_speed_w, d_speed_h, true);",
    "SliderClass scrate_btn(BUTTON_SCROLLRATE, d_scroll_x, d_scroll_y, d_scroll_w, d_scroll_h, true);",
    "TextButtonClass visual_btn(BUTTON_VISUAL, TXT_VISUAL_CONTROLS, TPF_BUTTON, d_visual_x, d_visual_y, d_visual_w, d_visual_h);",
    "TextButtonClass sound_btn(BUTTON_SOUND, TXT_SOUND_CONTROLS, TPF_BUTTON, d_sound_x, d_sound_y, d_sound_w, d_sound_h);",
    "TextButtonClass okbtn(BUTTON_OK, TXT_OPTIONS_MENU, TPF_BUTTON, d_ok_x, d_ok_y);",
    "if (Session.Type == GAME_NORMAL || Session.Type == GAME_SKIRMISH) {",
    "Map.Flag_To_Redraw(true);",
    "Map.Render();",
    "style = TPF_TEXT;",
    "Fancy_Text_Print(TXT_SPEED, d_speed_x, d_speed_y - d_txt6_h, scheme, TBLACK, style);",
    "Fancy_Text_Print(TXT_SLOWER, d_speed_x, d_speed_y + d_speed_h + (1 * RESFACTOR), scheme, TBLACK, TPF_TEXT);",
    "Fancy_Text_Print(TXT_FASTER, d_speed_x + d_speed_w, d_speed_y + d_speed_h + (1 * RESFACTOR), scheme, TBLACK, TPF_TEXT|TPF_RIGHT);",
    "if (Session.Type == GAME_NORMAL) {",
    "WWMessageBox().Process(Text_String(TXT_NO_SOUND_CARD));",
    "SoundControlsClass().Process();",
    "VisualControlsClass().Process();",
)

STUB_NAMES = (
    "#define RESFACTOR 1",
    "#define TPF_BUTTON (TPF_CENTER|TPF_6PT_GRAD|TPF_NOSHADOW)",
    "#define TPF_TEXT   (TPF_6PT_GRAD|TPF_NOSHADOW)",
    "#define GAME_SKIRMISH 5",
    "class SessionClass {",
    "extern SessionClass Session;",
    "class MouseClass {",
    "void Flag_To_Redraw(bool complete=false);",
    "void Render(void);",
    "class WWMessageBox {",
    "static RemapControlType * Get_Color_Scheme(void);",
    "void Fancy_Text_Print(int text, unsigned x, unsigned y, RemapControlType * fore,",
    "void CNC_Record_Fancy_Scheme(",
    "void CNC_Record_Map_Flag(",
    "void CNC_Record_Map_Render(",
    "void CNC_Record_WWMessageBox(",
    "class SliderClass : public GaugeClass {",
    "class TextButtonClass : public ToggleClass {",
)


def strip_comments(text: str) -> str:
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    return re.sub(r"//[^\n]*", "", text)


def assert_extraction(root: Path) -> None:
    source = (root / "gamedlg.cpp").read_text()
    header = (root / "gamedlg.h").read_text()
    stub = (root / "gamedlgstub.h").read_text()

    stripped = strip_comments(source)
    for bad in ("function.h", "sounddlg.h", "visudlg.h"):
        if bad in stripped:
            raise SystemExit(
                "prepare_gamedlg: gamedlg.cpp still includes %s" % bad)
    if '#include "gamedlg.h"' not in stripped:
        raise SystemExit("prepare_gamedlg: gamedlg.cpp is not routed at gamedlg.h")
    if '#include "gamedlgstub.h"' not in header:
        raise SystemExit("prepare_gamedlg: gamedlg.h does not include the stub")

    for body in SOURCE_BODIES:
        if body not in source:
            raise SystemExit(
                "prepare_gamedlg: the shipped body `%s` is missing" % body)

    prints = len(re.findall(r"Fancy_Text_Print\s*\(", stripped))
    if prints != 6:
        raise SystemExit(
            "prepare_gamedlg: expected the six label prints, found %d" % prints)
    if stripped.count("Session.Type") != 3:
        raise SystemExit(
            "prepare_gamedlg: expected the three Session.Type reads, found %d"
            % stripped.count("Session.Type"))

    for name in STUB_NAMES:
        if name not in stub:
            raise SystemExit("prepare_gamedlg: the stub is missing `%s`" % name)


def compile_one(root: Path, name: str) -> None:
    repo = Path(__file__).resolve().parent.parent
    result = subprocess.run(
        ["clang++", "-x", "c++", "-std=gnu++14", "-fms-extensions", "-w",
         "-DTRUE_FALSE_DEFINED", "-I", str(root),
         "-isystem", str(repo / "cpp" / "win32shim"),
         "-fsyntax-only", str(root / name)],
        capture_output=True, text=True, errors="replace", timeout=180)
    if result.returncode != 0:
        errors = [line for line in result.stderr.splitlines() if ": error:" in line]
        raise SystemExit("prepare_gamedlg: %s does not compile to 0 errors: %s"
                         % (name, "\n".join(errors[:5])))


def main() -> int:
    root = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT
    if not root.is_dir():
        print("prepare_gamedlg: %s is not a directory" % root, file=sys.stderr)
        return 1

    assert_extraction(root)
    compile_one(root, "gamedlg.cpp")
    compile_one(root, "gamedlgstub.cpp")

    print("prepare_gamedlg: umbrella routed at gamedlgstub.h; 0 errors, "
          "2 TUs, %d bodies verified" % len(SOURCE_BODIES))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
