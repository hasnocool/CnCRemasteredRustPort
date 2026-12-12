#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert ``PowerClass`` translation
needs.

``REDALERT/POWER.CPP`` is the sidebar power bar: measured 189 own live lines
whose definitions are the constructor initialiser list, ``Init_Clear``,
``One_Time``, ``Draw_It``, ``AI``, ``Refresh_Cells``, ``Power_Height``,
``PowerButtonClass::Action`` and ``Flash_Power``. The ``*Class`` set --
``PowerClass`` (the module), ``RadarClass`` (its base), ``GadgetClass`` (the
nested button's base) and ``PowerButtonClass`` -- is supplied by
``powerstub.h`` as a de-virtualised closure; ``powerstub.cpp`` is the second
TU (the recorders) and is not translated.

**The shipped values are the whole risk.** ``POWER_STEP_LEVEL`` 100 and
``POWER_STEP_FACTOR`` 5 (``POWER.H``'s enum), ``POWER_X`` 240
(``10*ICON_PIXEL_W``), ``POWER_Y`` 97, ``POWER_HEIGHT`` 80, ``POWER_WIDTH`` 8
and ``RESFACTOR`` 1 (``WIN32`` off, ``DEFINES.H:222-226``),
``REFRESH_SIDEBAR`` 32766 (``DEFINES.H:280``), ``TXT_POWER_OUTPUT`` 682 /
``TXT_POWER_OUTPUT_LOW`` 683 (``CONQUER.H:698-699``), ``TICKS_PER_SECOND`` 15
(``DEFINES.H:3123``), the ``_modtable`` bounce table, the flash flags and
``Map.FadingRed`` remap, the fill colours 3/4, 214/211 and 235/230, the
draw coordinates 240/88, 241/176 and 245/246, the bounce seed 12 and the ±1
directions are all asserted here before any rewrite.

What the translation still needs:

1. **The flattened button prefix.** ``PowerClass_PowerButtonClass`` is the
   nested ``GadgetClass`` subclass; cpp2rust emits it empty, so this post-pass
   gives it the ``GadgetClass`` field prefix and restores the default
   constructor's flag/sticky state in the lowered ``__static_init_PowerButton_4``.
2. **The lowered extern globals.** ``LogicPage``, ``PlayerPtr``, ``Map`` and
   ``MouseClass::FadingRed`` are declared in ``powerstub.h`` and defined in
   ``powerstub.cpp``; on the Rust side they become crate statics, and each
   ``std::cell::LazyCell::force_mut`` spelling is consumed whole.
3. **The stub-defined closures.** ``RadarClass``'s five qualified calls, the
   ``DisplayClass::Flag_To_Redraw`` member, ``HouseClass::Power_Fraction``,
   ``MouseClass::Override_Mouse_Shape``/``Help_Text``, ``GadgetClass::Action``,
   ``GadgetClass::Get_Color_Scheme``, ``MFCD::Retrieve``, ``CC_Draw_Shape``,
   ``Bound`` and the display layer are declared in ``powerstub.h`` and defined
   in ``powerstub.cpp``, so the translation has calls with no bodies: they
   route onto the crate's recorders, shipped argument expressions verbatim.
4. **The constructor.** cpp2rust drops a constructor whose whole body is the
   initialiser list; the crate's ``construct_public`` restores it.

Usage: patch_power_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

GADGET_FIELDS = (
    "    pub X: i32,\n"
    "    pub Y: i32,\n"
    "    pub Width: i32,\n"
    "    pub Height: i32,\n"
    "    pub Flags: u32,\n"
    "    pub IsSticky: u32,\n"
)


def replace_all(text: str, pattern: str, replacement: str, what: str,
                expected: int) -> str:
    new, count = re.subn(pattern, replacement, text)
    if count != expected:
        raise SystemExit(
            "patch_power_output: %s routed %d times, expected %d"
            % (what, count, expected))
    return new


def assert_shape(text: str) -> None:
    required = (
        r"PowerClass_PowerEnums_POWER_X: PowerClass_PowerEnums = 240;",
        r"PowerClass_PowerEnums_POWER_Y: PowerClass_PowerEnums = 97;",
        r"PowerClass_PowerEnums_POWER_HEIGHT: PowerClass_PowerEnums = 80;",
        r"PowerClass_PowerEnums_POWER_WIDTH: PowerClass_PowerEnums = 8;",
        r"PowerClass_PowerEnums_POWER_LINE_SPACE: PowerClass_PowerEnums = 5;",
        r"PowerClass_PowerEnums_POWER_LINE_WIDTH: PowerClass_PowerEnums = 3;",
        r"PowerClass_PowerEnums_POWER_STEP_LEVEL: PowerClass_PowerEnums = 100;",
        r"PowerClass_PowerEnums_POWER_STEP_FACTOR: PowerClass_PowerEnums = 5;",
        r"WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;",
        r"MouseType_MOUSE_NORMAL: MouseType = 0;",
        r"\[0, -1_i32, 0, 1, 0, -1_i32, -2_i32, -1_i32, 0, 1, 2, 1, 0\]",
        r'struct PowerClass_PowerButtonClass \{\}',
        r"pub Bits_IsToRedraw: u32,",
        r"Bits_IsActive: u32,",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_power_output: the shipped value %r is missing" % pattern)

    call_shape = (
        ("the POWER name", r'c"POWER\.SHP"'),
        ("the POWERBAR name", r'c"POWERBAR\.SHP"'),
        ("the refresh sidebar magic", r"== \(32766\)"),
        ("the low-power help id", r"683,"),
        ("the power help id", r"682,"),
        ("the bar draw coordinate", r"\(\(240\) \* \(1\)\)"),
        ("the bar draw coordinate", r"\(\(88\) \* \(1\)\)"),
        ("the marker draw coordinate", r"\(1\)\) \+ \(1\)"),
        ("the flash remap", r"SHAPE_FADING|\(256\)"),
        ("the flash modulo", r"wrapping_rem\(3_u32\)"),
        ("the fill colour 3", r"= 3;"),
        ("the fill colour 4", r"= 4;"),
        ("the low colour 214", r"= 214;"),
        ("the low colour 211", r"= 211;"),
        ("the overload colour 235", r"= 235;"),
        ("the overload colour 230", r"= 230;"),
        ("the new bottom", r"\(\(175\) \* \(1\)\) \+ \(1\)"),
        ("the filled x 245", r"\(245\) \* \(1\)"),
        ("the filled x 246", r"\(246\) \* \(1\)"),
        ("the bounce seed", r"self\.PowerBounce = 12;"),
        ("the drain bounce seed", r"self\.DrainBounce = 12;"),
        ("the power curve divisor", r"POWER_STEP_FACTOR as i32\)"),
        ("the flash duration", r"15_u32"),
    )
    for what, pattern in call_shape:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_power_output: the shipped %s is missing" % what)

    counts = (
        ("RadarClass::One_Time", 1),
        ("RadarClass::Init_Clear", 1),
        ("RadarClass::Draw_It", 1),
        ("RadarClass::AI", 1),
        ("RadarClass::Refresh_Cells", 1),
        ("RadarClass::Flag_To_Redraw", 6),
        ("CC_Draw_Shape_", 2),
        ("GraphicViewPortClass::Fill_Rect", 2),
        ("MouseClass::Help_Text", 2),
    )
    for name, expected in counts:
        if text.count(name) != expected:
            raise SystemExit(
                "patch_power_output: expected %d %s calls, found %d"
                % (expected, name, text.count(name)))


def flatten_button(text: str) -> str:
    """`PowerClass::PowerButtonClass` is the nested `GadgetClass` subclass;
    cpp2rust emits it empty, so give it the base's field prefix."""
    empty = "struct PowerClass_PowerButtonClass {}"
    if text.count(empty) != 1:
        raise SystemExit(
            "patch_power_output: the empty PowerClass_PowerButtonClass "
            "struct occurs %d times, expected once" % text.count(empty))
    text = text.replace(
        empty,
        "struct PowerClass_PowerButtonClass {\n%s}" % GADGET_FIELDS, 1)

    # The lowered static's default constructor: the shipped initialiser is
    # `GadgetClass(0,0,0,0,LEFTPRESS|LEFTRELEASE|LEFTHELD|LEFTUP|RIGHTPRESS,
    # true)` (`POWER.H:64`), whose body stores the rect, the flags and the
    # sticky OR (`GADGET.CPP:95-113`).
    block = re.search(
        r"unsafe fn __static_init_PowerButton_\d+\(\).*?\n\}\n", text, re.S)
    if not block:
        raise SystemExit(
            "patch_power_output: the PowerButton static initialiser is "
            "missing")
    rebuilt = (
        "unsafe fn __static_init_PowerButton_4() -> "
        "PowerButton_4_SyncCell<PowerClass_PowerButtonClass> {\n"
        "    PowerButton_4_SyncCell(unsafe {\n"
        "        {\n"
        "            // The shipped default constructor (`POWER.H:64`):\n"
        "            // `GadgetClass(0,0,0,0,LEFTPRESS|LEFTRELEASE|LEFTHELD\n"
        "            // |LEFTUP|RIGHTPRESS,true)` with the sticky OR.\n"
        "            let mut __v: PowerClass_PowerButtonClass = std::mem::zeroed();\n"
        "            __v.X = 0_i32;\n"
        "            __v.Y = 0_i32;\n"
        "            __v.Width = 0_i32;\n"
        "            __v.Height = 0_i32;\n"
        "            __v.IsSticky = 1_u32;\n"
        "            __v.Flags = (1_u32 | 4_u32 | 2_u32 | 8_u32 | 16_u32);\n"
        "            if __v.IsSticky != 0 {\n"
        "                __v.Flags |= 1_u32 | 4_u32;\n"
        "            }\n"
        "            __v\n"
        "        }\n"
        "\n"
        "    })\n"
        "}")
    text = text[:block.start()] + rebuilt + text[block.end():]
    return text


def route_globals(text: str) -> str:
    # The display surface pointer: the whole `&raw mut (*(*force_mut))`
    # spelling is the *pointer* the crate static already holds.
    text = replace_all(
        text,
        r"&raw mut \(\*\(\*std::cell::LazyCell::force_mut\(\s*"
        r"&mut \*&raw mut LogicPage_\d+\s*,?\s*\)\)\)",
        "crate::LOGIC_PAGE", "LogicPage", 4)
    # `PlayerPtr`: `(*force_mut)` is the pointer place itself.
    text = replace_all(
        text,
        r"\(\*std::cell::LazyCell::force_mut\(\s*"
        r"&mut \*&raw mut PlayerPtr_\d+\s*,?\s*\)\)",
        "crate::PLAYER_PTR", "PlayerPtr", 12)
    # `Map`: `(*force_mut)` is the object place.
    text = replace_all(
        text,
        r"\(\*std::cell::LazyCell::force_mut\(\s*"
        r"&mut \*&raw mut Map_\d+\s*,?\s*\)\)",
        "crate::MAP", "Map", 6)
    # `MouseClass::FadingRed`: the object place is the array.
    text = replace_all(
        text,
        r"\(\*std::cell::LazyCell::force_mut\(\s*"
        r"&mut \*&raw mut FadingRed_\d+\s*,?\s*\)\)",
        "crate::FADING_RED", "FadingRed", 1)
    return text


def route_closure(text: str) -> str:
    def sub(pattern: str, replacement: str, what: str, expected: int) -> None:
        nonlocal text
        text = replace_all(text, pattern, replacement, what, expected)

    # `HouseClass::Power_Fraction()` -- `HOUSE.CPP:4669-4680` -- after the
    # PlayerPtr route rewrote its receiver.
    sub(r"HouseClass::Power_Fraction\(\s*&raw const \(\*"
        r"crate::PLAYER_PTR\s*\.cast_const\(\)\s*\)\s*,?\s*\)",
        "crate::power_fraction()", "HouseClass::Power_Fraction", 1)

    # `RadarClass`'s five qualified calls, recorder kinds 1 One_Time,
    # 2 Init_Clear, 3 Draw_It, 4 AI, 5 Refresh_Cells.
    sub(r"RadarClass::One_Time\(\(self as \*mut PowerClass\)\)",
        "crate::rec_base(1, 0, 0, 0, 0)", "RadarClass::One_Time", 1)
    sub(r"RadarClass::Init_Clear\(\(self as \*mut PowerClass\)\)",
        "crate::rec_base(2, 0, 0, 0, 0)", "RadarClass::Init_Clear", 1)
    sub(r"RadarClass::Draw_It\(\(self as \*mut PowerClass\), complete\)",
        "crate::rec_base(3, (complete as i32), 0, 0, 0)", "RadarClass::Draw_It", 1)
    sub(r"RadarClass::AI\(\(self as \*mut PowerClass\), input, x, y\)",
        "crate::rec_base(4, 0, x, y, 0)", "RadarClass::AI", 1)
    sub(r"RadarClass::Refresh_Cells\(\(self as \*mut PowerClass\), cell, list\)",
        "crate::rec_base(5, 0, 0, 0, (cell as i32))",
        "RadarClass::Refresh_Cells", 1)
    sub(r"RadarClass::Flag_To_Redraw\(\(self as \*mut PowerClass\), false\)",
        "crate::rec_redraw(0)", "RadarClass::Flag_To_Redraw", 5)
    sub(r"RadarClass::Flag_To_Redraw\(this, false\)",
        "crate::rec_redraw(0)", "Flash_Power's redraw", 1)

    # The display layer.
    sub(r"GraphicViewPortClass::Lock\(\s*crate::LOGIC_PAGE,?\s*\)",
        "crate::rec_lock(crate::LOCK_SUCCEEDS)", "the surface lock", 1)
    sub(r"GraphicViewPortClass::Unlock\(\s*crate::LOGIC_PAGE,?\s*\)",
        "crate::rec_unlock()", "the surface unlock", 1)
    sub(r"GraphicViewPortClass::Fill_Rect\(\s*crate::LOGIC_PAGE,\s*",
        "crate::fill_rect(", "the filled region", 2)

    # The shape lookup and renderer.
    sub(r"MFCD::Retrieve\(", "crate::mfcd_retrieve(", "MFCD::Retrieve", 2)
    sub(r"CC_Draw_Shape_\d+\(", "crate::rec_draw_shape(", "CC_Draw_Shape", 2)
    sub(r"\bBound_\d+\(", "crate::bound(", "Bound", 3)

    # The gadget surface.
    sub(r"\(\*\(unsafe \{ GadgetClass::Get_Color_Scheme\(\) \}\)\)\.Color",
        "crate::grey_scheme_color()", "the colour scheme", 2)
    sub(r"MouseClass::Override_Mouse_Shape\(\s*&raw mut crate::MAP,\s*"
        r"MouseType_MOUSE_NORMAL,\s*false,?\s*\)",
        "crate::rec_mouse_shape(0, false)", "Override_Mouse_Shape", 1)
    sub(r"MouseClass::Help_Text\(\s*&raw mut crate::MAP,\s*",
        "crate::rec_help(", "Help_Text", 2)
    sub(r"GadgetClass::Action\(\(self as \*mut "
        r"PowerClass_PowerButtonClass\), flags, key\)",
        "crate::rec_action(flags, (*key))", "GadgetClass::Action", 1)

    for leftover in ("LogicPage_", "PlayerPtr_", "Map_", "FadingRed_",
                     "RadarClass::", "HouseClass::Power_Fraction",
                     "MouseClass::Override_Mouse_Shape", "MouseClass::Help_Text",
                     "GadgetClass::Action", "GadgetClass::Get_Color_Scheme",
                     "MFCD::Retrieve", "CC_Draw_Shape_", "Bound_",
                     "GraphicViewPortClass::", "std::cell::LazyCell::force_mut"):
        if leftover in text:
            raise SystemExit(
                "patch_power_output: the closure name %r was not routed"
                % leftover)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_power_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()
    assert_shape(text)
    text = flatten_button(text)
    text = route_globals(text)
    text = route_closure(text)
    depth = text.count("{") - text.count("}")
    if depth != 0:
        raise SystemExit("patch_power_output: braces unbalanced by %d" % depth)
    Path(sys.argv[2]).write_text(text)
    print("patch_power_output: %s -> %s (%d bytes)"
          % (sys.argv[1], sys.argv[2], len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
