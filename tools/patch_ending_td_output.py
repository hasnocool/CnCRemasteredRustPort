#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``ENDING.CPP``
translation needs.

``TIBERIANDAWN/ENDING.CPP`` is 150 own live lines: ``GDI_Ending`` and
``Nod_Ending``. There is no Red Alert twin -- ``REDALERT/ENDING.CPP`` keeps
both bodies under ``#ifdef NEVER`` -- so this translation is built fresh from
the shipped Tiberian Dawn body.

**The arithmetic is the module.** ``GDI_Ending`` selects ``GDIFINB``/``GDIFINA``
and ``GDIEND2``/``GDIEND1`` on ``TempleIoned``, waits ``TIMER_SECOND*3`` (180),
and ends with ``CC2TEASE``. ``Nod_Ending`` builds the selection rectangle at
doubled coordinates (``22*2``..``177*2``, split at ``160*2`` and ``100*2``,
yielding ``NODEND2``..``NODEND4``), prints ``Select a target`` at ``(0, 180)``,
and finally ``sprintf("NODEND%d")``. Every one of those expressions stays
verbatim; the harness pins each on both sides.

**The closure is the rest.** ``Play_Movie``, the palette fades and loads, the
graphic-buffer calls, the samples, the keyboard/mouse queue and the file probe
are declared in ``ending_tdstub.h`` and defined as recorders in
``ending_tdstub.cpp``. cpp2rust emits a reference to an uninitialised global
for each of them; they are rebound here to the crate's scripted globals, and
the S3 call names are bound to the recorder shims in ``src/shims.rs``. No
shipped argument or arithmetic expression is rewritten.

Usage: patch_ending_td_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# cpp2rust lowers an extern global to
# `(*std::cell::LazyCell::force_mut(&mut *&raw mut NAME_<n>))`. The suffix is
# assigned by AST order, so the names are matched by their shipped spelling.
GLOBALS = (
    ("SeenBuff", "crate::SEEN_BUFF"),
    ("HidPage", "crate::HID_PAGE"),
    ("SysMemPage", "crate::SYS_MEM_PAGE"),
    ("PseudoSeenBuff", "crate::PSEUDO_SEEN_BUFF"),
    ("TextPrintBuffer", "crate::TEXT_PRINT_BUFFER"),
    ("BlitList", "crate::BLIT_LIST"),
    ("ScoreObjs", "crate::SCORE_OBJS"),
    ("Score", "crate::SCORE"),
    ("_Kbd", "crate::kbd()"),
    ("TempleIoned", "crate::TEMPLE_IONED"),
    ("InterpolationPaletteChanged", "crate::INTERPOLATION_PALETTE_CHANGED"),
    ("InterpolationPalette", "crate::INTERPOLATION_PALETTE"),
    ("BlackPalette", "crate::BLACK_PALETTE"),
    ("Palette", "crate::PALETTE"),
    ("ScoreFontPtr", "crate::SCORE_FONT_PTR"),
    ("FontXSpacing", "crate::FONT_X_SPACING"),
    ("PreserveVQAScreen", "crate::PRESERVE_VQA_SCREEN"),
)

# The S3 call names the translation emits. They are bound to `src/shims.rs`.
SHIMS = (
    "Play_Movie_18", "Fade_Palette_To_19", "Call_Back_20",
    "Load_Uncompress_21", "Clear_KeyBuffer_22", "Set_Font_25",
    "Load_Alloc_Data_26", "Load_Uncompress_27", "Load_Sample_28",
    "Hide_Mouse_29", "Wait_Vert_Blank_30", "Set_Palette_31",
    "Show_Mouse_32", "Increase_Palette_Luminance_33",
    "Read_Interpolation_Palette_34", "Interpolate_2X_Scale_35",
    "Play_Sample_36", "Is_Sample_Playing_37", "Alloc_Object_38",
    "Text_String_39", "Call_Back_Delay_40", "Free_Sample_41",
)

LOCALPAL_DELETE_OLD = """    {
        let mut __p = localpal;
        if !__p.is_null() {
            ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                __p,
                cnc_malloc_usable_size(__p as *mut c_void)
                    / ::std::mem::size_of::<()>(),
            )))
        }
    };"""

LOCALPAL_DELETE_NEW = """    // `delete [] localpal`: the Rust side keeps the palette allocation alive;
    // the C++ harness's `operator delete[]` frees its own copy. Neither side
    // records an event for a destructor.
    let _ = localpal;"""

METHODS = (
    "CCFileClass::Is_Available", "CCFileClass::construct",
    "CountDownTimerClass::Set", "CountDownTimerClass::Time",
    "GraphicBufferClass::construct", "GraphicBufferClass::Get_Width",
    "GraphicBufferClass::Get_Height", "GraphicBufferClass::Clear",
    "GraphicBufferClass::Blit", "GraphicBufferClass::Scale",
    "GraphicBufferClass::Fill_Rect", "TextBlitClass::Clear",
    "ScoreClass::Presentation", "ScorePrintClass::construct",
    "Keyboard::Get", "Keyboard::Check", "Keyboard::Clear",
)


def assert_shape(text: str) -> None:
    for needle, why in (
            ("pub const KeyNumType_KN_LMOUSE: KeyNumType = 4097;",
             "KN_LMOUSE is not VK_LBUTTON|WWKEY_VK_BIT = 0x1001"),
            ("pub const KeyNumType_KN_RLSE_BIT: KeyNumType = 2048;",
             "KN_RLSE_BIT is not WWKEY_RLS_BIT = 0x800"),
            # Pinned: CountDownTimerClass::Set takes cnc_long (i32), so
            # cpp2rust emits a plain `((60) * (3))` (pre-pin: `as i64`).
            ("((60) * (3))", "TIMER_SECOND*3 is not the shipped 180"),
            ("((60) / (4)) as u32", "FADE_PALETTE_MEDIUM is not TIMER_SECOND/4"),
            ("(22) * (2)", "the shipped top selection bound is missing"),
            ("(177) * (2)", "the shipped bottom selection bound is missing"),
            ("(160) * (2)", "the shipped horizontal split is missing"),
            ("(100) * (2)", "the shipped vertical split is missing"),
            ('c"NODEND%d"', "the shipped filename format is missing"),
            ("KeyNumType_KN_LMOUSE", "the shipped click test is missing"),
            ("KeyNumType_KN_RLSE_BIT", "the shipped release-bit test is missing"),
            ("pub unsafe fn GDI_Ending_17()", "GDI_Ending is missing"),
            ("pub unsafe fn Nod_Ending_23()", "Nod_Ending is missing"),
            ("printedtext.postfix_inc();", "the shipped printedtext++ is missing"),
            ("done.postfix_inc();", "the shipped done++ is missing"),
            ("_tanpal_24_get_mut", "the shipped _tanpal array is missing")):
        if needle not in text:
            raise SystemExit("patch_ending_td_output: " + why)

    for name in SHIMS:
        if name not in text:
            raise SystemExit("patch_ending_td_output: the closure call `%s` is missing" % name)
    for name in METHODS:
        if name not in text:
            raise SystemExit("patch_ending_td_output: the method call `%s` is missing" % name)

    if "Text_String_39(675)" not in text:
        raise SystemExit("patch_ending_td_output: TXT_SEL_TARGET is not reached")
    if LOCALPAL_DELETE_OLD not in text:
        raise SystemExit(
            "patch_ending_td_output: the shipped delete[] localpal shape changed")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dest = Path(sys.argv[1]), Path(sys.argv[2])
    text = src.read_text()

    assert_shape(text)

    for shipped, replacement in GLOBALS:
        pattern = (
            r"\(\*std::cell::LazyCell::force_mut\(&mut \*&raw mut "
            + re.escape(shipped)
            + r"_\d+\)\)"
        )
        text, count = re.subn(pattern, replacement, text)
        if count == 0:
            raise SystemExit(
                "patch_ending_td_output: the global `%s` was not lowered" % shipped)

    text = text.replace("printedtext.postfix_inc();", "printedtext = true;")
    text = text.replace("done.postfix_inc();", "done = true;")
    text = text.replace(LOCALPAL_DELETE_OLD, LOCALPAL_DELETE_NEW)

    if "printedtext.postfix_inc" in text or "done.postfix_inc" in text:
        raise SystemExit(
            "patch_ending_td_output: a bool post-increment survived the rewrite")
    if "cnc_malloc_usable_size" in text:
        raise SystemExit(
            "patch_ending_td_output: the void[] delete survived the rewrite")

    if "std::cell::LazyCell" in text:
        raise SystemExit(
            "patch_ending_td_output: an unrebound global survived the rewrite")

    if "cnc_sprintf" not in text:
        raise SystemExit(
            "patch_ending_td_output: the shipped sprintf call is missing")

    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_ending_td_output: braces unbalanced by %d" % depth)

    dest.write_text(text)
    print("patch_ending_td_output: %d bytes written to %s" % (len(text), dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
