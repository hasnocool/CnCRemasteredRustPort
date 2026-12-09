#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``OptionsClass`` translation
needs (see ``tools/patch_options_td_output.py`` for the twin)."""
import re
import sys
from pathlib import Path

HOTKEYS = [
    ("KeyForceMove1", 18), ("KeyForceMove2", 18), ("KeyForceAttack1", 17),
    ("KeyForceAttack2", 17), ("KeySelect1", 16), ("KeySelect2", 16),
    ("KeyScatter", 88), ("KeyStop", 83), ("KeyGuard", 71), ("KeyNext", 78),
    ("KeyPrevious", 66), ("KeyFormation", 70), ("KeyHome1", 36),
    ("KeyHome2", 103), ("KeyBase", 72), ("KeyResign", 82), ("KeyAlliance", 65),
    ("KeyBookmark1", 120), ("KeyBookmark2", 121), ("KeyBookmark3", 122),
    ("KeyBookmark4", 123), ("KeySelectView", 69), ("KeyRepair", 84),
    ("KeyRepairOn", 0), ("KeyRepairOff", 0), ("KeySell", 89), ("KeySellOn", 0),
    ("KeySellOff", 0), ("KeyMap", 85), ("KeySidebarUp", 38),
    ("KeySidebarDown", 40), ("KeyOption1", 27), ("KeyOption2", 32),
    ("KeyScrollLeft", 0), ("KeyScrollRight", 0), ("KeyScrollUp", 0),
    ("KeyScrollDown", 0), ("KeyQueueMove1", 81), ("KeyQueueMove2", 81),
    ("KeyTeam1", 49), ("KeyTeam2", 50), ("KeyTeam3", 51), ("KeyTeam4", 52),
    ("KeyTeam5", 53), ("KeyTeam6", 54), ("KeyTeam7", 55), ("KeyTeam8", 56),
    ("KeyTeam9", 57), ("KeyTeam10", 48),
]

def constructor() -> str:
    lines = ["", "impl OptionsClass {",
             "    // `OPTIONS.CPP:78-166`, body verbatim. The translator emitted",
             "    // it as `DefaultConstructibleUnsafe::default_constructor`, which",
             "    // the normaliser dropped; the defaults are restored here.",
             "    pub unsafe fn default_constructor(this: *mut Self) {",
             "        (*this).GameSpeed = 3_u32;",
             "        (*this).ScrollRate = 3;",
             "        (*this).Volume = crate::fixed_from_raw(26214);",
             "        (*this).ScoreVolume = crate::fixed_from_raw(16384);",
             "        (*this).Brightness = *crate::fixed_1_2();",
             "        (*this).Tint = *crate::fixed_1_2();",
             "        (*this).Saturation = *crate::fixed_1_2();",
             "        (*this).Contrast = *crate::fixed_1_2();",
             "        (*this).AutoScroll = (true as u32);",
             "        (*this).IsScoreRepeat = (false as u32);",
             "        (*this).IsScoreShuffle = (false as u32);",
             "        (*this).IsPaletteScroll = (true as u32);"]
    for name, value in HOTKEYS:
        lines.append("        (*this).%s = %d_u32;" % (name, value))
    lines += ["    }", "}", ""]
    return "\n".join(lines) + "\n"

STATICS = (
    (r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut _1_2_23\)\)",
     "(*crate::fixed_1_2())"),
    (r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut _1_4_25\)\)",
     "(*crate::fixed_1_4())"),
    (r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut SlowPalette_45\)\)",
     "(*crate::slow_palette_mut())"),
)

RECORDERS = (
    (r"Set_Score_Vol_(\d+)", "crate::set_score_vol"),
    (r"Sound_Effect_68", "crate::sound_effect"),
    (r"Sound_Effect_67", "crate::sound_effect_volume"),
    (r"CNC_Record_SetPalette_(\d+)", "crate::rec_set_palette"),
    (r"CNC_Theme_Still_Playing_(\d+)", "crate::theme_still_playing"),
    (r"CNC_File_Is_Available_(\d+)", "crate::file_is_available"),
    (r"CNC_File_Read_(\d+)", "crate::file_read"),
    (r"CNC_File_Write_(\d+)", "crate::file_write"),
    (r"CNC_File_Close_(\d+)", "crate::file_close"),
    (r"CNC_File_Set_Name_(\d+)", "crate::file_set_name"),
    (r"CNC_INI_Load_(\d+)", "crate::ini_load"),
    (r"CNC_INI_Save_(\d+)", "crate::ini_save"),
    (r"CNC_INI_Get_Int_(\d+)", "crate::ini_get_int"),
    (r"CNC_INI_Get_Fixed_Bits_(\d+)", "crate::ini_get_fixed_bits"),
    (r"CNC_INI_Get_Bool_(\d+)", "crate::ini_get_bool"),
    (r"CNC_INI_Put_Int_(\d+)", "crate::ini_put_int"),
    (r"CNC_INI_Put_Fixed_(\d+)", "crate::ini_put_fixed"),
    (r"CNC_INI_Put_Bool_(\d+)", "crate::ini_put_bool"),
)

def require(text, needle, what):
    if needle not in text:
        raise SystemExit("patch_options: the translation lost %s" % what)

def main() -> int:
    text = Path(sys.argv[1]).read_text()
    for member in ("pub struct OptionsClass", "pub unsafe fn One_Time",
                   "pub unsafe fn Process", "pub unsafe fn Set_Shuffle",
                   "pub unsafe fn Set_Repeat", "pub unsafe fn Set_Score_Volume",
                   "pub unsafe fn Set_Sound_Volume", "pub unsafe fn Set_Brightness",
                   "pub unsafe fn Get_Brightness", "pub unsafe fn Set_Saturation",
                   "pub unsafe fn Get_Saturation", "pub unsafe fn Set_Contrast",
                   "pub unsafe fn Get_Contrast", "pub unsafe fn Set_Tint",
                   "pub unsafe fn Get_Tint", "unsafe fn Adjust_Palette",
                   "pub unsafe fn Load_Settings", "pub unsafe fn Save_Settings",
                   "pub unsafe fn Set(", "pub unsafe fn Normalize_Delay",
                   "pub unsafe fn Fixup_Palette", "pub unsafe fn Normalize_Volume"):
        require(text, member, member)
    require(text, "c\"REDALERT.INI\"", "the INI file name")
    require(text, "c\"GameSpeed\"", "the GameSpeed key")
    require(text, "c\"KeyForceMove1\"", "the hotkey keys")
    require(text, "c\"DOSHotkeys\"", "the DOS hotkey section")
    require(text, "fn __cpp2rust_init_globals", "the init hook")

    if "fn default_constructor(" in text:
        raise SystemExit("patch_options: a constructor survived normalisation")
    text = text.replace("pub unsafe fn __cpp2rust_init_globals()",
                        constructor() + "pub unsafe fn __cpp2rust_init_globals()", 1)

    for pattern, replacement in STATICS:
        text = re.sub(pattern, replacement, text, flags=re.S)
    for name in ("_1_2_23", "_1_4_25", "SlowPalette_45"):
        if name in text:
            raise SystemExit("patch_options: the static %s survived" % name)

    for pattern, replacement in RECORDERS:
        text = re.sub(pattern, replacement, text)
    for name in ("CNC_INI_", "CNC_File_", "CNC_Record_SetPalette",
                 "CNC_Theme_Still_Playing", "Set_Score_Vol_",
                 "Sound_Effect_6"):
        if re.search(name, text):
            raise SystemExit("patch_options: the recorder %s survived" % name)

    text = re.sub(r"fn to_HSVClass_\d+\(", "fn to_HSVClass(", text)
    text = re.sub(r"fn to_RGBClass_\d+\(", "fn to_RGBClass(", text)
    text = re.sub(
        r"(std::ptr::write\(&raw mut _\w+, )&\(\*this\)\.",
        r"\1(*this).", text)
    text = re.sub(r"(?m)^unsafe fn ", "pub unsafe fn ", text)
    Path(sys.argv[2]).write_text(text)
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
