#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``OptionsClass``
translation needs.

``TIBERIANDAWN/OPTIONS.CPP`` is the options store: the constructor's defaults,
the eight settings, ``Load_Settings``/``Save_Settings``, ``Set``,
``Normalize_Delay`` and the palette fixup. This post-pass asserts the shipped
shape and constants, then:

1. restores the constructor body the normaliser drops (it was emitted as
   ``DefaultConstructibleUnsafe::default_constructor``);
2. routes the sound/palette layer, the ``CCFileClass`` calls, the INI
   staging-buffer calls and ``Obfuscate`` onto the crate's recorders;
3. makes the translated surface ``pub``.

The shipped values pinned before the writes (``OPTIONS.CPP:78-100,262-296``):

* ``GameSpeed = TIMER_SECOND / TICKS_PER_SECOND`` = 60 / 15 = **4**;
* ``ScrollRate`` = **4**;
* ``Volume`` = **0xE0** = 224, ``ScoreVolume`` = **0x90** = 144;
* ``Contrast``/``Color``/``Tint``/``Brightness`` = **0x80** = 128;
* ``AutoScroll`` true; ``IsDeathAnnounce``/``IsScoreRepeat``/
  ``IsScoreShuffle``/``IsFreeScroll`` false in this build (no
  ``GERMAN``/``FRENCH``);
* the load defaults: GameSpeed 4, ScrollRate 4, Brightness 0x80, Volume 0xA0,
  ScoreVolume 0xFF, Contrast/Color/Tint 0x80, AutoScroll 1, and the four
  zero/one flags (`OPTIONS.CPP:518-532`);
* the save keys and their order (`OPTIONS.CPP:684-696`).

Usage: patch_options_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

CONSTRUCTOR = '''
impl OptionsClass {
    // `OPTIONS.CPP:78-100`, body verbatim. The translator emitted it as
    // `DefaultConstructibleUnsafe::default_constructor`, which the normaliser
    // dropped; the default values are the shipped state and are restored here.
    pub unsafe fn default_constructor(this: *mut Self) {
        (*this).GameSpeed = (((60) / (15)) as u32);
        (*this).ScrollRate = ((60) / (15));
        (*this).Volume = 224_u8;
        (*this).ScoreVolume = 144_u8;
        (*this).Contrast = 128_u8;
        (*this).Color = 128_u8;
        (*this).Contrast = 128_u8;
        (*this).Tint = 128_u8;
        (*this).Brightness = 128_u8;
        // `OPTIONS.H:88-92`'s five flags live in one packed `Bits` word
        // (see the --bitfields manifest in prepare_options_td.py), so the
        // constructor writes them through the generated setters. The
        // struct is zeroed before this runs and the constructor sets all
        // five flags, so the packed word ends up with exactly the same
        // bits the original five separate `unsigned` members carried.
        (*this).set_AutoScroll(true as u32);
        (*this).set_IsDeathAnnounce(false as u32);
        (*this).set_IsScoreRepeat(false as u32);
        (*this).set_IsScoreShuffle(false as u32);
        (*this).set_IsFreeScroll(false as u32);
    }
}

'''

STATIC_REPLACEMENTS = (
    (r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut _ShapeBuffer_5\)\)\.as_mut_ptr\(\)",
     "crate::shape_buffer_ptr()"),
    (r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut _ShapeBufferSize_6\)\)",
     "crate::shape_buffer_size()"),
    (r"\(\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut OriginalPalette_3\)\)"
     r"\.as_mut_ptr\(\)\s*as \*mut c_void\)",
     "crate::original_palette_ptr()"),
    (r"\(\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut GamePalette_4\)\)"
     r"\.as_mut_ptr\(\)\s*as \*mut c_void\)",
     "crate::game_palette_ptr()"),
    (r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut InMainLoop_2\)\)",
     "crate::in_main_loop()"),
    (r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut Special_7\)\)",
     "(*crate::special_mut())"),
    (r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut MPlayerMax_8\)\)",
     "(*crate::mplayer_max_mut())"),
    (r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut SlowPalette_9\)\)",
     "(*crate::slow_palette_mut())"),
)

RECORDER_REPLACEMENTS = (
    (r"Set_Score_Vol_(\d+)", "crate::set_score_vol"),
    (r"Sound_Effect_(\d+)", "crate::sound_effect"),
    (r"Set_Palette_(\d+)", "crate::set_palette"),
    (r"WWGetPrivateProfileInt_(\d+)", "crate::ini_get_int"),
    (r"WWGetPrivateProfileString_(\d+)", "crate::ini_get_string"),
    (r"WWWritePrivateProfileInt_(\d+)", "crate::ini_write_int"),
    (r"Obfuscate_(\d+)", "crate::obfuscate"),
    (r"CCFileClass::Is_Available\(", "crate::file_is_available("),
    (r"CCFileClass::Read\(", "crate::file_read("),
    (r"CCFileClass::Write\(", "crate::file_write("),
    (r"CCFileClass::Close\(", "crate::file_close("),
    (r"CCFileClass::Set_Name\(", "crate::file_set_name("),
)


def require(text: str, needle: str, what: str) -> None:
    if needle not in text:
        raise SystemExit("patch_options_td: the translation lost %s" % what)


def main() -> int:
    source = Path(sys.argv[1])
    target = Path(sys.argv[2])
    text = source.read_text()

    # --- assert the shipped shape before any write -------------------------
    for member in (
        "pub struct OptionsClass",
        "pub unsafe fn One_Time",
        "pub unsafe fn Process",
        "pub unsafe fn Set_Shuffle",
        "pub unsafe fn Set_Repeat",
        "pub unsafe fn Set_Score_Volume",
        "pub unsafe fn Set_Sound_Volume",
        "pub unsafe fn Set_Brightness",
        "pub unsafe fn Get_Brightness",
        "pub unsafe fn Set_Color",
        "pub unsafe fn Get_Color",
        "pub unsafe fn Set_Contrast",
        "pub unsafe fn Get_Contrast",
        "pub unsafe fn Set_Tint",
        "pub unsafe fn Get_Tint",
        "unsafe fn Adjust_Palette",
        "pub unsafe fn Load_Settings",
        "pub unsafe fn Save_Settings",
        "pub unsafe fn Set(",
        "pub unsafe fn Normalize_Delay",
        "pub unsafe fn Fixup_Palette",
        "pub unsafe fn Normalize_Sound",
    ):
        require(text, member, member)
    for value, what in (
        ("160,", "the Volume load default 0xA0"),
        ("255,", "the ScoreVolume load default 0xFF"),
        # Pinned forms: Obfuscate now returns cnc_long (i32), so cpp2rust
        # spells the >i32::MAX constants as u32 casts and the rest plain.
        ("2980267061_u32", "PARM_TRUENAME 0xB1A34435"),
        ("2628766011_u32", "PARM_6PLAYER 0x9CAFC93B"),
        ("55912596)", "PARM_3POINT 0x03552894"),
        ("1407970492)", "PARM_HELIPAD 0x53EBECBC"),
        ("273543439)", "PARM_MCV 0x104DF10F"),
    ):
        require(text, value, what)
    require(text, "c\"CONQUER.INI\"", "the INI file name")
    require(text, "c\"GameSpeed\"", "the GameSpeed key")
    require(text, "c\"ScrollRate\"", "the ScrollRate key")
    require(text, "c\"Brightness\"", "the Brightness key")
    require(text, "c\"DeathAnnounce\"", "the DeathAnnounce key")
    require(text, "c\"FreeScrolling\"", "the FreeScrolling key")

    # --- packed OPTIONS.H bitfield word guards -----------------------------
    # The normalize --bitfields pass (manifest from prepare_options_td.py)
    # lowered OPTIONS.H:88-92's five `unsigned Is...:1` members
    # (AutoScroll, IsScoreRepeat, IsScoreShuffle, IsDeathAnnounce,
    # IsFreeScroll) into one `pub Bits: u32` word with get_/set_ accessors
    # on OptionsClass. The translator would otherwise give each flag its own
    # u32, inflating the struct by 16 bytes and shifting every field after
    # the flags off its shipped offset. Assert the packed shape so a
    # manifest or pass regression fails here rather than as a mis-sized
    # options block.
    require(text, "pub Bits: u32,", "the packed OptionsClass bitfield word")
    for acc in ("get_AutoScroll", "set_AutoScroll",
                "get_IsScoreRepeat", "set_IsScoreRepeat",
                "get_IsScoreShuffle", "set_IsScoreShuffle",
                "get_IsDeathAnnounce", "set_IsDeathAnnounce",
                "get_IsFreeScroll", "set_IsFreeScroll"):
        if not re.search(r"pub fn %s\(&(?:mut )?self[,)]" % acc, text):
            raise SystemExit(
                "patch_options_td: the bitfield accessor %s is missing" % acc)
    if re.search(r"\.(?:AutoScroll|IsScoreRepeat|IsScoreShuffle|"
                 r"IsDeathAnnounce|IsFreeScroll)\b", text):
        raise SystemExit(
            "patch_options_td: an unpacked OPTIONS.H bitfield access survived")
    # The constructor below is injected by this script, i.e. after the
    # normaliser ran, so the normaliser cannot lower its own writes.
    # Assert they went through the packed accessors.
    for setter in ("set_AutoScroll", "set_IsScoreRepeat",
                   "set_IsScoreShuffle", "set_IsDeathAnnounce",
                   "set_IsFreeScroll"):
        if "(*this).%s(" % setter not in text:
            raise SystemExit(
                "patch_options_td: the constructor does not use %s" % setter)

    # --- restore the constructor the normaliser dropped ---------------------
    if "fn default_constructor(" in text:
        raise SystemExit(
            "patch_options_td: a constructor survived normalisation; the "
            "normaliser's Drop list and this patch disagree")
    require(text, "pub unsafe fn __cpp2rust_init_globals()", "the init hook")
    text = text.replace(
        "pub unsafe fn __cpp2rust_init_globals()",
        CONSTRUCTOR.lstrip("\n") + "pub unsafe fn __cpp2rust_init_globals()",
        1)

    # --- route the engine globals -----------------------------------------
    for pattern, replacement in STATIC_REPLACEMENTS:
        text = re.sub(pattern, replacement, text, flags=re.S)
    for name in ("_ShapeBuffer_5", "_ShapeBufferSize_6", "OriginalPalette_3",
                 "GamePalette_4", "InMainLoop_2", "Special_7",
                 "MPlayerMax_8", "SlowPalette_9"):
        if name in text:
            raise SystemExit(
                "patch_options_td: the engine global %s survived" % name)

    # --- route the recorders ----------------------------------------------
    for pattern, replacement in RECORDER_REPLACEMENTS:
        text = re.sub(pattern, replacement, text)
    for name in ("Set_Score_Vol_", "Sound_Effect_", "Set_Palette_",
                 "WWGetPrivateProfileInt_", "WWGetPrivateProfileString_",
                 "WWWritePrivateProfileInt_", "Obfuscate_",
                 "CCFileClass::Is_Available", "CCFileClass::Read",
                 "CCFileClass::Write", "CCFileClass::Close",
                 "CCFileClass::Set_Name"):
        if name in text:
            raise SystemExit(
                "patch_options_td: the recorder %s survived" % name)

    # --- publish the translated surface ------------------------------------
    text = re.sub(r"(?m)^unsafe fn ", "pub unsafe fn ", text)
    for field in ("Name: *const c_char,",):
        text = text.replace("    " + field, "    pub " + field)

    target.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
