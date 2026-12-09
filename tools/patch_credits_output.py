#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``CreditClass`` translation
needs.

``REDALERT/CREDITS.CPP`` is 78 own live lines: the constructor (an init list),
``CreditClass::Graphic_Logic`` and ``CreditClass::AI``. The foreign name the
unit reaches is ``HouseClass`` (its ``Available_Money`` is translated inline
by ``creditsstub.h``, not stubbed away). ``CreditClass`` itself is not
polymorphic, so the normaliser needs no base flattening.

**The constants are the whole risk.** The shipped `VocType : short` samples
are ``VOC_MONEY_UP`` 82 / ``VOC_MONEY_DOWN`` 83; the volume is ``fixed(1, 2)``
(``0x8000`` raw); the display X origin is
``SeenBuff.Get_Width() - 120*RESFACTOR + 80*RESFACTOR`` (``RESFACTOR`` is 2
under the shipped ``WIN32``); the print call passes fore
``&ColorRemaps[PCOLOR_GREY]``, back ``TBLACK`` 0, and
``TPF_NOSHADOW|TPF_6PT_GRAD|TPF_CENTER|TPF_BRIGHT_COLOR`` = ``0x2116``; the
step is ``ABS(Credits-Current) >> 3`` clamped by the shipped ``Bound`` into
``[1, 71+72]``. The harness pins each one on both sides.

What the translation still needs:

1. **The constructor.** The out-of-line ``CreditClass::CreditClass(void)``
   init list is lowered into ``construct_1`` with the header's
   ``NoInitClass`` overload's signature; the shipped default constructor is
   restored as an inherent ``construct`` forwarding to it.
2. **The closure calls.** ``SeenBuff.Get_Width``, ``Sound_Effect``,
   ``Scen.MissionTimer``'s ``Is_Active``/conversion, ``Frame``,
   ``Map.Flag_To_Redraw`` and ``Bound`` are declared in ``creditsstub.h`` but
   defined only in the recorder TU, so the raw translation leaves them
   unresolved (and lowers the varargs printer to a one-element ``Box``).
   They are rebound to the crate's recorders and the harness-owned timer and
   frame state; every shipped argument expression and every piece of the
   module's arithmetic stays verbatim.
3. **The private countdown.** It is promoted so the parity tests can read the
   shipped delay, exactly as the harness reads it through
   ``#define private public`` on the C++ side.

Usage: patch_credits_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

FIELDS = (
    ("Credits", "i64"),
    ("Current", "i64"),
    ("IsToRedraw", "u32"),
    ("IsUp", "u32"),
    ("IsAudible", "u32"),
    ("Countdown", "i32"),
)

XX_OLD = """        let mut xx: i32 = ((unsafe {
                GraphicViewPortClass::Get_Width(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_4)),
                )
            }) - ((120) * (2)));"""
XX_NEW = """        let mut xx: i32 = ((crate::seen_width()) - ((120) * (2)));"""

SOUND_UP_OLD = """                    (unsafe {
                        Sound_Effect_9(VocType_VOC_MONEY_UP, {
                            let mut __v: fixed = std::mem::zeroed();
                            fixed::construct(&raw mut __v, 1, 2);
                            __v
                        })
                    });"""
SOUND_UP_NEW = """                    (unsafe {
                        crate::rec_sound_effect(VocType_VOC_MONEY_UP as i32, {
                            let mut __v: fixed = std::mem::zeroed();
                            fixed::construct(&raw mut __v, 1, 2);
                            __v.Raw as i32
                        })
                    });"""

SOUND_DOWN_OLD = """                    (unsafe {
                        Sound_Effect_9(VocType_VOC_MONEY_DOWN, {
                            let mut __v: fixed = std::mem::zeroed();
                            fixed::construct(&raw mut __v, 1, 2);
                            __v
                        })
                    });"""
SOUND_DOWN_NEW = """                    (unsafe {
                        crate::rec_sound_effect(VocType_VOC_MONEY_DOWN as i32, {
                            let mut __v: fixed = std::mem::zeroed();
                            fixed::construct(&raw mut __v, 1, 2);
                            __v.Raw as i32
                        })
                    });"""

MAP_OLD = """            (unsafe {
                MouseClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_7)),
                    false,
                )
            });"""
MAP_NEW = """            (unsafe { crate::rec_map_flag(false) });"""

TIMER_ACTIVE_OLD = """            if (unsafe {
                CDTimerClass::Is_Active(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_6))
                        .MissionTimer,
                )
            }) {"""
TIMER_ACTIVE_NEW = """            if crate::timer_is_active() {"""

TIMER_VALUE_OLD = """                let mut secs: i64 = (((unsafe {
                    CDTimerClass::to_u64(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_6))
                            .MissionTimer,
                    )
                })
                .wrapping_div(15_u64)) as i64);"""
TIMER_VALUE_NEW = """                let mut secs: i64 = (((crate::timer_value())
                .wrapping_div(15_u64)) as i64);"""

TIMER_TEST_OLD = """        if (unsafe {
            CDTimerClass::Is_Active(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_6)).MissionTimer,
            )
        }) || ((unsafe {
            CDTimerClass::to_u64(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_6)).MissionTimer,
            )
        }) != 0)
        {"""
TIMER_TEST_NEW = """        if crate::timer_is_active() || (crate::timer_value() != 0)
        {"""

FRAME = "(*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_5))"


def assert_shape(text: str) -> None:
    if text.count("pub struct CreditClass {") != 1:
        raise SystemExit("patch_credits_output: the CreditClass struct is missing or duplicated")

    start = text.index("pub struct CreditClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    for field, ty in FIELDS:
        if re.search(r"\n\s*(?:pub )?%s\s*:\s*%s\s*," % (re.escape(field), ty), body) is None:
            raise SystemExit(
                "patch_credits_output: the field `%s: %s` is missing" % (field, ty))
    if len(re.findall(r"\n\s*(?:pub )?\w+\s*:", body)) != len(FIELDS):
        raise SystemExit(
            "patch_credits_output: CreditClass does not carry exactly the six "
            "shipped fields")

    for needle, why in (
            ("pub const ColorType_TBLACK: ColorType = 0;", "TBLACK is not the shipped 0"),
            ("pub const ColorType_BLUE: ColorType = 11;", "BLUE is not the shipped 11"),
            ("pub const ColorType_BLACK: ColorType = 12;", "BLACK is not the shipped 12"),
            ("pub const TextPrintType_TPF_6PT_GRAD: TextPrintType = 6;",
             "TPF_6PT_GRAD is not the shipped 6"),
            ("pub const TextPrintType_TPF_NOSHADOW: TextPrintType = 16;",
             "TPF_NOSHADOW is not the shipped 16"),
            ("pub const TextPrintType_TPF_CENTER: TextPrintType = 256;",
             "TPF_CENTER is not the shipped 256"),
            ("pub const TextPrintType_TPF_BRIGHT_COLOR: TextPrintType = 8192;",
             "TPF_BRIGHT_COLOR is not the shipped 8192"),
            ("pub const VocType_VOC_MONEY_UP: VocType = 82;",
             "VOC_MONEY_UP is not the shipped 82"),
            ("pub const VocType_VOC_MONEY_DOWN: VocType = 83;",
             "VOC_MONEY_DOWN is not the shipped 83"),
            ("pub const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;",
             "PCOLOR_GREY is not the shipped 6")):
        if needle not in text:
            raise SystemExit("patch_credits_output: " + why)

    for needle, why in (
            ("adder >>= 3;", "the shipped shift is missing"),
            ("Bound_11(adder, 1, ((71) + (72)))",
             "the shipped Bound(1, 71+72) is missing"),
            ("max_2((*this).Credits, 0_i64)",
             "the shipped zero floor is missing"),
            ("ABS_1(adder)", "the shipped magnitude step is missing"),
            ("if ((((*this).Current) - (adder as i64)) != ((*this).Current)) {",
             "the shipped post-step comparison is missing"),
            ("(*this).Countdown = 1;", "the shipped one-tick delay is missing"),
            ("- ((120) * (2))", "the shipped 120*RESFACTOR origin is missing"),
            ("xx += ((80) * (2));", "the shipped 80*RESFACTOR WIN32 offset is missing"),
            ("fixed::construct(&raw mut __v, 1, 2)", "the shipped fixed(1, 2) is missing"),
            ("HouseClass::Available_Money", "the shipped money read is missing"),
            ("(((*this).Started) != (4294967295_u64))",
             "the shipped timer-active test is missing")):
        if needle not in text:
            raise SystemExit("patch_credits_output: " + why)

    for needle, count in ((XX_OLD, 1), (SOUND_UP_OLD, 1), (SOUND_DOWN_OLD, 1),
                          (MAP_OLD, 2), (TIMER_ACTIVE_OLD, 1),
                          (TIMER_VALUE_OLD, 1), (TIMER_TEST_OLD, 1)):
        if text.count(needle) != count:
            raise SystemExit(
                "patch_credits_output: the closure call shape changed:\n%s" % needle)

    if text.count("construct_1(this: *mut Self, _a0: *const NoInitClass)") != 1:
        raise SystemExit("patch_credits_output: the lowered constructor changed")
    if "(*this).Countdown" not in text:
        raise SystemExit("patch_credits_output: the countdown is missing")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    text = text.replace("    Countdown: i32,", "    pub Countdown: i32,")

    # The shipped default constructor, restored from the lowered init list.
    text = text.replace(
        "impl CreditClass {\npub unsafe fn construct_1(",
        "impl CreditClass {\n    /// `CreditClass::CreditClass(void)` (`CREDITS.CPP:56-63`): the credit\n"
        "    /// display starts null.\n"
        "    pub unsafe fn construct(this: *mut Self) {\n"
        "        Self::construct_1(this, std::ptr::null());\n"
        "    }\n"
        "pub unsafe fn construct_1(",
    )

    text = text.replace(XX_OLD, XX_NEW)
    text = text.replace(SOUND_UP_OLD, SOUND_UP_NEW)
    text = text.replace(SOUND_DOWN_OLD, SOUND_DOWN_NEW)
    text = text.replace(TIMER_ACTIVE_OLD, TIMER_ACTIVE_NEW)
    text = text.replace(TIMER_VALUE_OLD, TIMER_VALUE_NEW)
    text = text.replace(TIMER_TEST_OLD, TIMER_TEST_NEW)
    text = text.replace(MAP_OLD, MAP_NEW)
    while FRAME in text:
        text = text.replace(FRAME, "crate::frame()")

    text = text.replace(
        "Bound_11((adder), 1_i32, ((71) + (72)))",
        "crate::bound((adder), 1_i32, ((71) + (72)))")
    text = text.replace(
        "Bound_11(adder, 1, ((71) + (72)))",
        "crate::bound(adder, 1, ((71) + (72)))")

    for leftover in ("Sound_Effect_9", "GraphicViewPortClass::Get_Width",
                     "MouseClass::Flag_To_Redraw", "CDTimerClass::Is_Active(",
                     "CDTimerClass::to_u64(", "Bound_11", "SeenBuff_4",
                     "Scen_6", "Map_7", "Frame_5"):
        if leftover in text:
            raise SystemExit(
                "patch_credits_output: the unresolved closure `%s` survived" % leftover)
    if "force_mut(&mut" in text:
        raise SystemExit("patch_credits_output: a LazyCell global survived")

    if "pub unsafe fn construct(this: *mut Self)" not in text:
        raise SystemExit("patch_credits_output: the constructor was not restored")
    if "construct_1(this, std::ptr::null())" not in text:
        raise SystemExit("patch_credits_output: construct does not forward")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_credits_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_credits_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
