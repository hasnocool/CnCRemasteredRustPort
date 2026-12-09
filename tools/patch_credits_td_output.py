#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``CreditClass``
translation needs.

``TIBERIANDAWN/CREDITS.CPP`` is 58 own live lines: the constructor,
``CreditClass::Graphic_Logic`` and ``CreditClass::AI``. The two foreign class
names the unit reaches are ``HouseClass`` (its ``Available_Money`` is
translated inline by ``creditsstub.h``, not stubbed away) and ``TabClass`` (its
one static is a display recorder). ``CreditClass`` itself is not polymorphic,
so the normaliser needs no base flattening.

**The constants are the whole risk.** ``MAX``/``ABS`` are the shipped
``WWSTD.H`` templates; ``Bound`` clamps into ``[1, 71+72]``; the display's
factor selects ``120 << factor``; the print call passes fore 11 (``BLUE``),
back ``TBLACK`` 0, and ``TPF_GREEN12_GRAD|TPF_CENTER|TPF_USE_GRAD_PAL`` =
``0x4109``; the samples are ``VOC_UP`` 69 / ``VOC_DOWN`` 70 at ``VOL_1`` 25.
The harness pins each one on both sides.

What the translation still needs:

1. **The constructor.** cpp2rust lowers the out-of-line
   ``CreditClass::CreditClass(void)`` into the ``DefaultConstructibleUnsafe``
   trait, whose impl the normaliser drops. The shipped body
   (``CREDITS.CPP:54-61``) is restored as an inherent ``construct``.
2. **The closure calls.** ``Get_Resolution_Factor``, ``SeenBuff.Get_Width``,
   ``Sound_Effect``, ``TabClass::Draw_Credits_Tab``, ``Fancy_Text_Print`` and
   ``Map.Flag_To_Redraw`` are declared in ``creditsstub.h`` but defined only
   in the recorder TU, so the raw translation leaves them unresolved (and
   lowers the varargs printer to a one-element ``Box``). They are rebound to
   the crate's recorders; every shipped argument expression and every piece of
   the module's arithmetic stays verbatim. ``Bound`` is the shipped
   ``JSHELL.H`` clamp, rebound to the crate's copy.
3. **The private countdown.** It is promoted so the parity tests can read the
   shipped delay, exactly as the harness reads it through ``#define private
   public`` on the C++ side.

Usage: patch_credits_td_output.py IN.rs OUT.rs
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

CONSTRUCT_IMPL = """impl CreditClass {
    /// `CreditClass::CreditClass(void)` (`CREDITS.CPP:54-61`): the credit
    /// display starts null.
    pub unsafe fn construct(this: *mut Self) {
        (*this).IsToRedraw = (false as u32);
        (*this).IsUp = (false as u32);
        (*this).IsAudible = (false as u32);
        (*this).Credits = 0_i64;
        (*this).Current = 0_i64;
        (*this).Countdown = 0;
    }
}

impl CreditClass {
pub unsafe fn Graphic_Logic"""

XX_OLD = """        let mut xx: i32 = ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_3)),
            )
        }) - ((120) << (factor)));"""
XX_NEW = """        let mut xx: i32 = ((crate::seen_width()) - ((120) << (factor)));"""

RENDER_OLD = """            (unsafe { TabClass::Draw_Credits_Tab() });
            (unsafe {
                Fancy_Text_Print_8(
                    c"%ld".as_ptr(),
                    (xx as u32),
                    0_u32,
                    11_u32,
                    (ColorType_TBLACK as u32),
                    (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_0(
                                TextPrintType_TPF_GREEN12_GRAD,
                                TextPrintType_TPF_CENTER,
                            )
                        });
                        operator_bitor_0(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    }),
                    Box::new([((*this).Current).into()]),
                )
            });"""
RENDER_NEW = """            (unsafe { crate::rec_tab_draw() });
            (unsafe {
                crate::rec_text_print(
                    c"%ld".as_ptr(),
                    (xx as u32),
                    0_u32,
                    11_u32,
                    (ColorType_TBLACK as u32),
                    (unsafe {
                        let _a: TextPrintType = (unsafe {
                            operator_bitor_0(
                                TextPrintType_TPF_GREEN12_GRAD,
                                TextPrintType_TPF_CENTER,
                            )
                        });
                        operator_bitor_0(_a, TextPrintType_TPF_USE_GRAD_PAL)
                    }),
                    ((*this).Current) as i64,
                )
            });"""

MAP_OLD = """            (unsafe {
                DisplayClass::Flag_To_Redraw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)),
                    false,
                )
            });"""
MAP_NEW = """            (unsafe { crate::rec_map_flag(false) });"""


def assert_shape(text: str) -> None:
    if text.count("pub struct CreditClass {") != 1:
        raise SystemExit("patch_credits_td_output: the CreditClass struct is missing or duplicated")

    start = text.index("pub struct CreditClass {")
    end = text.index("\n}\n", start)
    body = text[start:end]
    for field, ty in FIELDS:
        if re.search(r"\n\s*(?:pub )?%s\s*:\s*%s\s*," % (re.escape(field), ty), body) is None:
            raise SystemExit(
                "patch_credits_td_output: the field `%s: %s` is missing" % (field, ty))
    if len(re.findall(r"\n\s*(?:pub )?\w+\s*:", body)) != len(FIELDS):
        raise SystemExit(
            "patch_credits_td_output: CreditClass does not carry exactly the six "
            "shipped fields")

    for needle, why in (
            ("pub const ColorType_TBLACK: ColorType = 0;", "TBLACK is not the shipped 0"),
            ("pub const ColorType_BLUE: ColorType = 11;", "BLUE is not the shipped 11"),
            ("pub const ColorType_BLACK: ColorType = 12;", "BLACK is not the shipped 12"),
            ("pub const TextPrintType_TPF_GREEN12_GRAD: TextPrintType = 9;",
             "TPF_GREEN12_GRAD is not the shipped 9"),
            ("pub const TextPrintType_TPF_CENTER: TextPrintType = 256;",
             "TPF_CENTER is not the shipped 256"),
            ("pub const TextPrintType_TPF_USE_GRAD_PAL: TextPrintType = 16384;",
             "TPF_USE_GRAD_PAL is not the shipped 16384"),
            ("pub const VolType_VOL_1: VolType = 25;", "VOL_1 is not the shipped 25"),
            ("pub const VocType_VOC_UP: VocType = 69;", "VOC_UP is not the shipped 69"),
            ("pub const VocType_VOC_DOWN: VocType = 70;", "VOC_DOWN is not the shipped 70")):
        if needle not in text:
            raise SystemExit("patch_credits_td_output: " + why)

    for needle, why in (
            ("adder >>= 5;", "the shipped shift is missing"),
            ("Bound_9((adder as i32), 1_i32, ((71) + (72)))",
             "the shipped Bound(1, 71+72) is missing"),
            ("MAX_2((*this).Credits, 0_i64)",
             "the shipped zero floor is missing"),
            ("ABS_1(adder)", "the shipped magnitude step is missing"),
            ("if ((((*this).Current) - (adder)) != ((*this).Current)) {",
             "the shipped post-step comparison is missing"),
            ("(*this).Countdown = 1;", "the shipped one-tick delay is missing")):
        if needle not in text:
            raise SystemExit("patch_credits_td_output: " + why)

    if text.count("impl CreditClass {\npub unsafe fn Graphic_Logic") != 1:
        raise SystemExit("patch_credits_td_output: the Graphic_Logic impl shape changed")
    if text.count(XX_OLD) != 1:
        raise SystemExit("patch_credits_td_output: the SeenBuff width call shape changed")
    if text.count(RENDER_OLD) != 1:
        raise SystemExit(
            "patch_credits_td_output: the tab print or the varargs printer shape changed")
    if text.count(MAP_OLD) != 1:
        raise SystemExit("patch_credits_td_output: the Map.Flag_To_Redraw shape changed")
    if text.count("Sound_Effect_7(VocType_VOC_UP, VolType_VOL_1, 1, 0_i16)") != 1:
        raise SystemExit("patch_credits_td_output: the VOC_UP sample is missing")
    if text.count("Sound_Effect_7(VocType_VOC_DOWN, VolType_VOL_1, 1, 0_i16)") != 1:
        raise SystemExit("patch_credits_td_output: the VOC_DOWN sample is missing")
    if text.count("Get_Resolution_Factor_6()") != 1:
        raise SystemExit("patch_credits_td_output: the resolution factor call is missing")
    if text.count("GraphicViewPortClass::Get_Width") != 1:
        raise SystemExit("patch_credits_td_output: the SeenBuff width call is missing")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    text = text.replace("    Countdown: i32,", "    pub Countdown: i32,")
    text = text.replace(
        "impl CreditClass {\npub unsafe fn Graphic_Logic",
        CONSTRUCT_IMPL,
    )
    text = text.replace(XX_OLD, XX_NEW)
    text = text.replace(RENDER_OLD, RENDER_NEW)
    text = text.replace(MAP_OLD, MAP_NEW)
    text = text.replace(
        "Get_Resolution_Factor_6()", "crate::resolution_factor()")
    text = text.replace(
        "Sound_Effect_7(VocType_VOC_UP, VolType_VOL_1, 1, 0_i16)",
        "crate::rec_sound_effect(VocType_VOC_UP as i32, VolType_VOL_1 as i32, 1)")
    text = text.replace(
        "Sound_Effect_7(VocType_VOC_DOWN, VolType_VOL_1, 1, 0_i16)",
        "crate::rec_sound_effect(VocType_VOC_DOWN as i32, VolType_VOL_1 as i32, 1)")
    text = text.replace(
        "Bound_9((adder as i32), 1_i32, ((71) + (72)))",
        "crate::bound((adder as i32), 1_i32, ((71) + (72)))")

    for leftover in ("Sound_Effect_7", "Fancy_Text_Print_8", "TabClass::Draw_Credits_Tab",
                     "DisplayClass::Flag_To_Redraw", "Get_Resolution_Factor_6",
                     "GraphicViewPortClass::Get_Width", "Bound_9", "SeenBuff_3", "Map_5"):
        if leftover in text:
            raise SystemExit(
                "patch_credits_td_output: the unresolved closure `%s` survived" % leftover)

    if "pub unsafe fn construct(this: *mut Self)" not in text:
        raise SystemExit("patch_credits_td_output: the constructor was not restored")
    if "(*this).Countdown = 0;" not in text:
        raise SystemExit("patch_credits_td_output: the constructor does not clear the countdown")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_credits_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_credits_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
