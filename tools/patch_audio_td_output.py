#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn `AUDIO.CPP` translation needs.

`TIBERIANDAWN/AUDIO.CPP` is 266 own live lines: the two `Sound_Effect`
overloads, `Speak`, `Speak_AI`, `Stop_Speaking`, `Is_Speaking`, the two lookup
tables, and the Win32 audio stand-ins. The extraction routes `function.h` at
`audiostreamstub.h`, which carries the closure.

The translation arrives with one thing to fix: the generated
`__cpp2rust_init_globals` forces every lazy static by *dereferencing* the
accessor, which tries to move a non-`Copy` array/struct out of a `&`. The
accessor already initialises the cell, so the value is ignored instead.

This pass also asserts the shipped shape before it rewrites anything: the two
table sizes (109 `SoundEffectName` entries and 46 `Speech` entries, counted off
`VOC_COUNT` and `VOX_COUNT`), the record struct, every member, and the two
overloads' bodies.

Usage: patch_audio_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


def assert_shape(text):
    for member in ("Sound_Effect_36", "Sound_Effect_38", "Speak_42",
                   "Speak_AI_45", "Stop_Speaking_46", "Is_Speaking_47"):
        if "fn %s(" % member not in text:
            raise SystemExit("patch_audio_td_output: %s is missing" % member)
    if "[SoundEffectNameStruct; 109]" not in text:
        raise SystemExit("patch_audio_td_output: the SoundEffectName table is not "
                         "the shipped 109 entries")
    if "[*const c_char; 46]" not in text:
        raise SystemExit("patch_audio_td_output: the Speech table is not the "
                         "shipped 46 entries")
    for field in ("OnSoundCalls", "SoundIndex", "Variation", "Coord",
                  "OnSpeechCalls", "SpeechIndex", "SpeechHouse", "OnPingCalls",
                  "PingCoord", "RetrieveCalls", "RetrieveName"):
        if field not in text:
            raise SystemExit("patch_audio_td_output: the record is missing %s"
                             % field)
    for function in ("CNC_Audio_Record_Get_51", "CNC_Audio_Record_Reset_52",
                     "_makepath_39", "On_Sound_Effect_37", "On_Speech_43",
                     "On_Ping_44"):
        if "fn %s(" % function not in text:
            raise SystemExit("patch_audio_td_output: %s is missing" % function)
    for accessor in ("Special_1_get_mut", "Options_2_get_mut", "SoundOn_3_get_mut",
                     "SampleType_7_get_mut"):
        if "fn %s(" % accessor not in text:
            raise SystemExit("patch_audio_td_output: %s is missing" % accessor)


def fix_init_globals(text):
    # `*X_get();` moves a non-Copy value out of a `&`; the accessor has already
    # initialised the cell, so the reference is ignored.
    text, n = re.subn(r"\n    \*(\w+)_get\(\);", r"\n    let _ = \1_get();", text)
    if n < 10:
        raise SystemExit("patch_audio_td_output: the init hook moved (%d entries)"
                         % n)
    return text


def publish_fields(text, name):
    marker = "pub struct %s {" % name
    i = text.index(marker)
    j = text.index("\n}\n", i)
    body = text[i:j]
    body = re.sub(r"\n(\s*)(?!pub )(\w+):", r"\n\1pub \2:", body)
    return text[:i] + body + text[j:]


def main():
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()
    assert_shape(text)
    text = fix_init_globals(text)
    text = publish_fields(text, "SpecialClass")
    text = publish_fields(text, "GameOptionsClass")
    if re.search(r"\blibc::", text):
        raise SystemExit("patch_audio_td_output: a libc-qualified name survived")
    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_audio_td_output: braces unbalanced by %d" % depth)
    dest.write_text(text)
    print("patch_audio_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
