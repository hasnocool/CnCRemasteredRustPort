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
             # `OPTIONS.CPP:93`'s `MultiScoreVolume("0")` sits in the
             # `#ifdef WIN32` ctor branch (the shipped build); the
             # extraction compiles the non-WIN32 branch, whose ctor never
             # names the field, so the shipped default is restored here.
             "        (*this).MultiScoreVolume = crate::fixed_from_raw(0);",
             "        (*this).Brightness = *crate::fixed_1_2();",
             "        (*this).Tint = *crate::fixed_1_2();",
             "        (*this).Saturation = *crate::fixed_1_2();",
             "        (*this).Contrast = *crate::fixed_1_2();",
             # `OPTIONS.H:91-94`'s four flags live in one packed `Bits`
             # word (see the --bitfields manifest in prepare_options.py),
             # so the constructor writes them through the generated
             # setters. `Options::new` in lib.rs zeroes the struct before
             # calling this, and the constructor sets all four flags, so
             # the packed word ends up with exactly the same bits the
             # original four separate `unsigned` members carried.
             "        (*this).set_AutoScroll(true as u32);",
             "        (*this).set_IsScoreRepeat(false as u32);",
             "        (*this).set_IsScoreShuffle(false as u32);",
             "        (*this).set_IsPaletteScroll(true as u32);"]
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
    (r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut Session_49\)\)",
     "(*Session_49_get_mut())"),
)

# `SESSION.H`'s session object. The stub declares it `extern` (one instance
# across TUs, like the shipped global), so cpp2rust emits the reference but
# no storage; restore the storage here in the shape the translator uses for
# a static definition. The initializer is the stub constructor's
# `Type(GAME_NORMAL)`; zero-initialisation would give the same value.
SESSION_STORAGE = '''
// ---- session object storage (patch-restored extern) ----
#[allow(non_camel_case_types)]
struct Session_49_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}
unsafe impl<T> Sync for Session_49_SyncCell<T> {}
unsafe impl<T> Send for Session_49_SyncCell<T> {}

pub unsafe fn __static_init_Session_49() -> Session_49_SyncCell<SessionClass> {
    Session_49_SyncCell(unsafe {
        {
            let mut __v: SessionClass = std::mem::zeroed();
            __v.Type = GameType_GAME_NORMAL;
            __v
        }
    })
}

pub static Session_49: std::sync::OnceLock<Session_49_SyncCell<SessionClass>> =
    std::sync::OnceLock::new();

#[allow(non_snake_case)]
pub unsafe fn Session_49_get() -> &'static SessionClass {
    &Session_49.get_or_init(|| unsafe { __static_init_Session_49() }).0
}

#[allow(non_snake_case)]
pub unsafe fn Session_49_get_mut() -> &'static mut SessionClass {
    let cell = Session_49.get_or_init(|| unsafe { __static_init_Session_49() });
    &mut (*(cell as *const Session_49_SyncCell<SessionClass>
        as *mut Session_49_SyncCell<SessionClass>))
        .0
}
'''

RECORDERS = (
    (r"Set_Score_Vol_(\d+)", "crate::set_score_vol"),
    # cpp2rust numbers these by TU item order; the FIXIT_VERSION_3 stub
    # additions shifted them by one (2-arg is now _68, 1-arg now _69).
    (r"Sound_Effect_69", "crate::sound_effect"),
    (r"Sound_Effect_68", "crate::sound_effect_volume"),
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
    # `FIXIT_VERSION_3` (defined in the stub, `DEFINES.H:126` shipped):
    # the field and its INI key must both survive translation.
    require(text, "pub MultiScoreVolume: fixed,", "the MultiScoreVolume field")
    require(text, "c\"MultiplayerScoreVolume\"", "the MultiplayerScoreVolume key")

    # --- packed OPTIONS.H bitfield word guards -----------------------------
    # The normalize --bitfields pass (manifest from prepare_options.py)
    # lowered OPTIONS.H:91-94's four `unsigned Is...:1` members
    # (AutoScroll, IsScoreRepeat, IsScoreShuffle, IsPaletteScroll) into one
    # `pub Bits: u32` word with get_/set_ accessors on OptionsClass. The
    # translator would otherwise give each flag its own u32, inflating the
    # struct by 12 bytes and shifting every `Key*` hotkey field off its
    # shipped offset. Assert the packed shape so a manifest or pass
    # regression fails here rather than as a mis-sized options block.
    require(text, "pub Bits: u32,", "the packed OptionsClass bitfield word")
    for acc in ("get_AutoScroll", "set_AutoScroll",
                "get_IsScoreRepeat", "set_IsScoreRepeat",
                "get_IsScoreShuffle", "set_IsScoreShuffle",
                "get_IsPaletteScroll", "set_IsPaletteScroll"):
        if not re.search(r"pub fn %s\(&(?:mut )?self[,)]" % acc, text):
            raise SystemExit(
                "patch_options: the bitfield accessor %s is missing" % acc)
    if re.search(r"\.(?:AutoScroll|IsScoreRepeat|IsScoreShuffle|"
                 r"IsPaletteScroll)\b", text):
        raise SystemExit(
            "patch_options: an unpacked OPTIONS.H bitfield access survived")
    # The constructor below is injected by this script, i.e. after the
    # normaliser ran, so the normaliser cannot lower its own writes.
    # Assert they went through the packed accessors.
    for setter in ("set_AutoScroll", "set_IsScoreRepeat",
                   "set_IsScoreShuffle", "set_IsPaletteScroll"):
        if "(*this).%s(" % setter not in text:
            raise SystemExit(
                "patch_options: the constructor does not use %s" % setter)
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
    # Restore the extern Session object's storage (see SESSION_STORAGE).
    if text.count("pub static Session_49:") != 0:
        raise SystemExit("patch_options: a Session_49 storage survived normalisation")
    if "LazyCell::force_mut(&mut *&raw mut Session_49" in text:
        raise SystemExit("patch_options: the Session_49 force_mut site survived")
    text = text.rstrip() + "\n" + SESSION_STORAGE
    Path(sys.argv[2]).write_text(text)
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
