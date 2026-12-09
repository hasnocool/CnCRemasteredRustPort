#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``ThemeClass``
translation needs.

``TIBERIANDAWN/THEME.CPP`` is 185 own live lines: the 37-row score table, the
constructor and the thirteen out-of-line members. ``ThemeClass`` has no base
class, so nothing is flattened.

What the translation still needs:

1. **The constructor.** The out-of-line ``ThemeClass::ThemeClass(void)`` body is
   dropped by the translator (the class is trivially default constructible), so
   the shipped ``Current = -1`` / ``Score = Pending = THEME_NONE`` is restored
   as an inherent constructor.
2. **The closure calls.** The option/play state, ``Special``,
   ``GameToPlay``/``Scenario``, the score-file question and the audio surface
   are declared in ``themestub.h`` but defined only in the recorder TU, so the
   raw translation leaves the ``*_N`` globals and calls unresolved. They are
   rebound to the crate's accessors and recorders; every shipped argument
   expression stays verbatim.
3. **Private fields.** The three shipped fields are promoted so the parity
   tests can read them.

Usage: patch_theme_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FIELDS = (("Current", "i32"), ("Score", "ThemeType"), ("Pending", "ThemeType"))

GLOBALS = (
    ("Options_2", "(*crate::options())"),
    ("ScoresPresent_3", "crate::scores_present()"),
    ("SampleType_4", "crate::sample_type()"),
    ("Debug_Quiet_5", "crate::debug_quiet()"),
    ("Special_6", "(*crate::special())"),
    ("Scenario_7", "crate::scenario()"),
    ("GameToPlay_8", "crate::game_to_play()"),
)

CALLS = (
    ("CNC_File_Available_9", "crate::rec_file_available"),
    ("Sound_Callback_20", "crate::rec_sound_callback"),
    ("Fade_Sample_21", "crate::rec_fade"),
    ("File_Stream_Sample_Vol_22", "crate::rec_stream"),
    ("Stop_Sample_24", "crate::rec_stop"),
    ("Sample_Status_25", "crate::sample_status"),
)


def assert_shape(text: str) -> None:
    if text.count("pub struct ThemeClass {") != 1:
        raise SystemExit("patch_theme_td_output: the ThemeClass struct is missing or duplicated")

    start = text.index("pub struct ThemeClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    for field, ty in FIELDS:
        if re.search(r"\n\s*(?:pub )?%s\s*:\s*%s\s*," % (field, ty), body) is None:
            raise SystemExit(
                "patch_theme_td_output: the field `%s: %s` is missing" % (field, ty))
    if len(re.findall(r"\n\s*(?:pub )?\w+\s*:", body)) != len(FIELDS):
        raise SystemExit(
            "patch_theme_td_output: ThemeClass does not carry exactly the three "
            "shipped fields")

    for needle, why in (
            ("pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;",
             "THEME_PICK_ANOTHER is not the shipped -2"),
            ("pub const ThemeType_THEME_NONE: ThemeType = -1;",
             "THEME_NONE is not the shipped -1"),
            ("pub const ThemeType_THEME_COUNT: ThemeType = 37;",
             "THEME_COUNT is not the shipped 37"),
            ("pub const ThemeType_THEME_LAST: ThemeType = 32;",
             "THEME_LAST is not the shipped THEME_BFEARED 32"),
            ("pub const anon_19_THEME_DELAY: anon_19 = 60;",
             "THEME_DELAY is not TIMER_SECOND 60"),
            ('c"AIRSTRIK".as_ptr()', "the first score name is missing"),
            ('c"VALKYRIE".as_ptr()', "the last score name is missing"),
            ("Fullname: 627,", "TXT_THEME_AIRSTRIKE is not 627"),
            ("Fullname: 645,", "TXT_THEME_VALK is not 645"),
            ("Duration: 200,", "the first score duration is not 200"),
            ("Duration: 306,", "the last score duration is not 306"),
            ("[ThemeClass_ThemeControl; 37]", "the table is not 37 entries"),
            ('c".VAR".as_ptr()', "the shipped .VAR extension is missing"),
            ('c".AUD".as_ptr()', "the shipped .AUD extension is missing"),
            ("c\"No theme\"", "the shipped no-theme name is missing"),
            ("255,", "the shipped 0xFF stream volume is missing"),
            ("name_23_SyncCell<[c_char; 512]>", "the compiled-in score-file buffer is not 512"),
            ):
        if needle not in text:
            raise SystemExit("patch_theme_td_output: " + why)

    if "impl ThemeClass {\npub unsafe fn Max_Themes" not in text and \
            "impl ThemeClass {\npub unsafe fn What_Is_Playing" not in text:
        raise SystemExit("patch_theme_td_output: the ThemeClass impl changed")

    for ident, _ in GLOBALS:
        if text.count("*&raw mut %s)" % ident) == 0:
            raise SystemExit(
                "patch_theme_td_output: the global `%s` is no longer read" % ident)
    for name, _ in CALLS:
        if name + "(" not in text:
            raise SystemExit(
                "patch_theme_td_output: the closure call `%s` is missing" % name)


def rebind_globals(text: str) -> str:
    for ident, replacement in GLOBALS:
        old = "(*std::cell::LazyCell::force_mut(&mut *&raw mut %s))" % ident
        if old not in text:
            raise SystemExit(
                "patch_theme_td_output: the global shape `%s` changed" % ident)
        text = text.replace(old, replacement)
    return text


def rebind_calls(text: str) -> str:
    for name, replacement in CALLS:
        text = text.replace(name + "(", replacement + "(")
    return text


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    text = text.replace(
        "struct ThemeClass_ThemeControl {",
        "pub struct ThemeClass_ThemeControl {",
    )
    text = text.replace(
        "pub struct ThemeClass {\n    Current: i32,\n    Score: ThemeType,\n    Pending: ThemeType,\n}",
        "pub struct ThemeClass {\n    pub Current: i32,\n    pub Score: ThemeType,\n    pub Pending: ThemeType,\n}",
    )

    marker = "impl ThemeClass {\n"
    if marker not in text:
        raise SystemExit("patch_theme_td_output: the ThemeClass impl is missing")
    text = text.replace(
        marker,
        marker
        + "    /// `ThemeClass::ThemeClass(void)` (`THEME.CPP:138-143`): no score\n"
        "    /// is playing and nothing is queued.\n"
        "    pub unsafe fn construct(this: *mut Self) {\n"
        "        (*this).Current = -1_i32;\n"
        "        (*this).Score = ThemeType_THEME_NONE;\n"
        "        (*this).Pending = ThemeType_THEME_NONE;\n"
        "    }\n",
        1,
    )

    text = rebind_globals(text)
    text = rebind_calls(text)

    for leftover in ("Options_2", "ScoresPresent_3", "SampleType_4",
                     "Debug_Quiet_5", "Special_6", "Scenario_7", "GameToPlay_8",
                     "CNC_File_Available_9", "Sound_Callback_20",
                     "Fade_Sample_21", "File_Stream_Sample_Vol_22",
                     "Stop_Sample_24", "Sample_Status_25"):
        if leftover in text:
            raise SystemExit(
                "patch_theme_td_output: the unresolved closure `%s` survived" % leftover)
    if "force_mut(&mut" in text:
        raise SystemExit("patch_theme_td_output: a LazyCell global survived")

    if text.count("pub unsafe fn construct(this: *mut Self)") != 1:
        raise SystemExit("patch_theme_td_output: the constructor was not restored")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_theme_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_theme_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
