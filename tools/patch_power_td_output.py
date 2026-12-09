#!/usr/bin/env python3
"""Apply the closure-specific fixes the Tiberian Dawn ``PowerClass``
translation needs.

``TIBERIANDAWN/POWER.CPP`` is the sidebar power bar: measured 187 own live
lines whose definitions are the constructor, ``Init_Clear``, ``One_Time``,
``Draw_It``, ``AI``, ``Refresh_Cells``, ``Power_Height`` and the nested
``PowerButtonClass::Action``. The ``*Class`` set the measurement reached --
``PowerClass`` (the module, ``POWER.H``), ``RadarClass`` (its base),
``GadgetClass`` (the nested button's base), ``PowerButtonClass``,
``MixFileClass`` and ``MouseClass``/``HouseClass`` -- is supplied by
``powerstub.h`` as a de-virtualised closure; ``powerstub.cpp`` is the second
TU (the recorders) and is not translated.

**The shipped values are the whole risk.** ``POWER_STEP_LEVEL`` 100 and
``POWER_STEP_FACTOR`` 6 (``POWER.H``'s enum), ``REFRESH_SIDEBAR`` 32766
(``DEFINES.H:280``), ``TXT_POWER_OUTPUT`` 682 / ``TXT_POWER_OUTPUT_LOW`` 683
(``CONQUER.H:698-699``), the ``CC_GREEN`` help color 3, the ``_modtable``
bounce table, the ``13 << factor`` / ``8 << factor`` / ``5 << factor``
geometry shifts, ``HPOWER.SHP``/``POWER.SHP``/``PWRBAR.SHP``, the shape
frames 0/1/2+color/3+color, ``SHAPE_WIN_REL`` 16, ``WINDOW_CUSTOM`` 6, the
bounce seed 12 and the ±1 directions are all asserted here before any
rewrite.

What the translation still needs:

1. **The flattened button prefix.** ``PowerClass_PowerButtonClass`` is the
   nested ``GadgetClass`` subclass; cpp2rust emits it empty, so this post-pass
   gives it the ``GadgetClass`` field prefix (``POWER.H:58-68``'s ctor shape)
   and restores the default constructor's flag/sticky state in the lowered
   ``__static_init_PowerButton_5``.
2. **The lowered globals.** ``SeenBuff``, ``LogicPage``, ``WindowList``,
   ``PlayerPtr`` and ``Map`` become crate statics; each
   ``std::cell::LazyCell::force_mut`` wrapper spelling is consumed whole.
3. **The stub-defined closures.** ``RadarClass``'s five qualified calls, the
   ``DisplayClass::Flag_To_Redraw`` member, ``HouseClass::Power_Fraction``,
   ``MouseClass::Override_Mouse_Shape``/``Help_Text``,
   ``GadgetClass::Action`` and the ``Bound``/``CC_Draw_Shape``/``Hires_
   Retrieve``/``MixFileClass::Retrieve``/``Get_Resolution_Factor`` recorders
   are declared in ``powerstub.h`` and defined in ``powerstub.cpp``, so the
   translation has calls with no bodies: they route onto the crate's
   recorders, shipped argument expressions verbatim.
4. **The shipped geometry.** Every argument expression stays verbatim; only
   the receiver spellings change.

Usage: patch_power_td_output.py IN.rs OUT.rs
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

# Recorder routes for the stub-defined closure (whole-call spellings, most
# specific first). Numbers drift, so the extern suffixes match by shape.
RECORDER_REPLACEMENTS = (
    # `MouseClass::Override_Mouse_Shape(Map, MOUSE_NORMAL, false)` --
    # `MOUSE.H:53` / `HELP.H`, recorded (`POWER.CPP`, Action).
    (r"MouseClass::Override_Mouse_Shape\(\s*"
     r"&raw mut \(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Map_\d+\s*,?\s*\)\),\s*"
     r"MouseType_MOUSE_NORMAL,\s*false,?\s*\)",
     "crate::rec_mouse_shape(0)"),
    (r"MouseClass::Help_Text\(\s*"
     r"&raw mut \(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Map_\d+\s*,?\s*\)\),\s*"
     r"683,\s*-1_i32,\s*-1_i32,\s*3,\s*false,\s*0,?\s*\)",
     "crate::rec_help(683, -1, -1, 3)"),
    (r"MouseClass::Help_Text\(\s*"
     r"&raw mut \(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Map_\d+\s*,?\s*\)\),\s*"
     r"682,\s*-1_i32,\s*-1_i32,\s*3,\s*false,\s*0,?\s*\)",
     "crate::rec_help(682, -1, -1, 3)"),
    # `GadgetClass::Action(flags, key)` -- `GADGET.CPP:351-363`'s shape.
    (r"GadgetClass::Action\(\(self as \*mut PowerClass_PowerButtonClass\), "
     r"flags, key\)",
     "crate::rec_action(flags, (*key))"),
    # `RadarClass`'s five qualified calls (`POWER.CPP`), recorder kinds
    # 1 One_Time, 2 Init_Clear, 3 Draw_It, 4 AI, 5 Refresh_Cells.
    (r"RadarClass::One_Time\(\(self as \*mut PowerClass\)\)",
     "crate::rec_base(1, 0, 0, 0, 0)"),
    (r"RadarClass::Init_Clear\(\(self as \*mut PowerClass\)\)",
     "crate::rec_base(2, 0, 0, 0, 0)"),
    (r"RadarClass::Draw_It\(\(self as \*mut PowerClass\), complete\)",
     "crate::rec_base(3, (complete as i32), 0, 0, 0)"),
    (r"RadarClass::AI\(\(self as \*mut PowerClass\), input, x, y\)",
     "crate::rec_base(4, 0, x, y, 0)"),
    (r"RadarClass::Refresh_Cells\(\(self as \*mut PowerClass\), cell, list\)",
     "crate::rec_base(5, 0, 0, 0, (cell as i32))"),
    # `DisplayClass::Flag_To_Redraw(false)` reached through the chain.
    (r"RadarClass::Flag_To_Redraw\(\(self as \*mut PowerClass\), false\)",
     "crate::rec_redraw(0)"),
    # The display/recorder layer defined in `powerstub.cpp`.
    (r"Get_Resolution_Factor_\d+\(", "crate::get_resolution_factor("),
    (r"CC_Draw_Shape_\d+\(", "crate::rec_draw_shape("),
    (r"Hires_Retrieve_\d+\(", "crate::hires_retrieve("),
    (r"MixFileClass::Retrieve\(", "crate::mix_retrieve("),
    (r"\bBound_\d+\(", "crate::bound("),
)

# The lowered globals, crate statics on the Rust side. Each pattern consumes
# the full force_mut wrapper spelling.
GLOBAL_REPLACEMENTS = (
    # The pointer global: the double deref is the place; the crate static is
    # already the pointer.
    (r"&raw mut \(\*\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut LogicPage_\d+\s*,?\s*\)\)\)",
     "crate::LOGIC_PAGE"),
    (r"\(\*\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut PlayerPtr_\d+\s*,?\s*\)\)\)",
     "(*crate::PLAYER_PTR)"),
    (r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Map_\d+\s*,?\s*\)\)",
     "crate::MAP"),
    (r"&raw mut \(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut SeenBuff_\d+\s*,?\s*\)\)",
     "&raw mut crate::SEEN_BUFF"),
    (r"std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut LogicPage_\d+\s*,?\s*\)",
     "crate::LOGIC_PAGE"),
    # The `int [8][8]` global: the leading deref is the place.
    (r"\(\*std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut WindowList_\d+\s*,?\s*\)\)",
     "crate::WINDOW_LIST"),
    (r"std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut PlayerPtr_\d+\s*,?\s*\)",
     "crate::PLAYER_PTR"),
    (r"std::cell::LazyCell::force_mut\(\s*&mut \*&raw mut Map_\d+\s*,?\s*\)",
     "crate::MAP"),
)


def replace_once(text: str, old: str, new: str, what: str) -> str:
    count = text.count(old)
    if count != 1:
        raise SystemExit(
            "patch_power_td_output: %s occurs %d times, expected once"
            % (what, count))
    return text.replace(old, new, 1)


def replace_struct(text: str, name: str, fields: str) -> str:
    pattern = re.compile(
        r"pub struct %s \{\n(?:    (?:pub )?[^\n]*\n|\n)*\}" % name)
    matches = pattern.findall(text)
    if len(matches) != 1:
        raise SystemExit(
            "patch_power_td_output: the %s struct occurs %d times, expected once"
            % (name, len(matches)))
    return pattern.sub("pub struct %s {\n%s}" % (name, fields), text, count=1)


def assert_shape(text: str) -> None:
    required = (
        r"PowerClass_PowerEnums_POWER_STEP_LEVEL: PowerClass_PowerEnums = 100;",
        r"PowerClass_PowerEnums_POWER_STEP_FACTOR: PowerClass_PowerEnums = 6;",
        r"WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;",
        r"WindowIndexType_WINDOWX: WindowIndexType = 0;",
        r"MouseType_MOUSE_NORMAL: MouseType = 0;",
        r"\[0, -1_i32, 0, 1, 0, -1_i32, -2_i32, -1_i32, 0, 1, 2, 1, 0\]",
    )
    for pattern in required:
        if not re.search(pattern, text):
            raise SystemExit(
                "patch_power_td_output: the shipped value %r is missing"
                % pattern)

    call_shape = (
        ("the HPOWER name", re.compile(r'c"HPOWER\.SHP"')),
        ("the POWER name", re.compile(r'c"POWER\.SHP"')),
        ("the PWRBAR name", re.compile(r'c"PWRBAR\.SHP"')),
        ("the refresh sidebar magic", re.compile(r"== \(32766\)")),
        ("the low-power help id", re.compile(r"683,")),
        ("the power help id", re.compile(r"682,")),
        ("the geometry line shift", re.compile(r"\(13\) << \(factor\)")),
        ("the geometry bar shift", re.compile(r"\(8\) << \(factor\)")),
        ("the geometry spacing shift", re.compile(r"\(5\) << \(factor\)")),
        ("the bar shape rel flag", re.compile(r"16_u16")),
        ("the bounce seed", re.compile(r"self\.PowerBounce = 12;")),
        ("the drain bounce seed", re.compile(r"self\.DrainBounce = 12;")),
        ("the power curve divisor", re.compile(
            r"PowerClass_PowerEnums_POWER_STEP_FACTOR as i32\)")),
        ("the power color rule", re.compile(r"power_color = 2;")),
        ("the overload color rule", re.compile(r"power_color = 4;")),
    )
    for what, pattern in call_shape:
        if not pattern.search(text):
            raise SystemExit(
                "patch_power_td_output: the shipped %s call is missing" % what)

    counts = (
        ("RadarClass::One_Time", 1),
        ("RadarClass::Init_Clear", 1),
        ("RadarClass::Draw_It", 1),
        ("RadarClass::AI", 1),
        ("RadarClass::Refresh_Cells", 1),
        ("RadarClass::Flag_To_Redraw", 4),
        ("CC_Draw_Shape_", 5),
        ("MouseClass::Help_Text", 2),
    )
    for name, expected in counts:
        if text.count(name) != expected:
            raise SystemExit(
                "patch_power_td_output: expected %d %s calls, found %d"
                % (expected, name, text.count(name)))


def flatten_button(text: str) -> str:
    """`PowerClass::PowerButtonClass` is the nested `GadgetClass` subclass;
    cpp2rust emits it empty (private, one line), so give it the base's field
    prefix."""
    empty = "struct PowerClass_PowerButtonClass {}"
    if text.count(empty) != 1:
        raise SystemExit(
            "patch_power_td_output: the empty PowerClass_PowerButtonClass "
            "struct occurs %d times, expected once" % text.count(empty))
    text = text.replace(
        empty,
        "struct PowerClass_PowerButtonClass {\n%s}" % GADGET_FIELDS, 1)

    # The lowered static's default constructor: the shipped initialiser is
    # `GadgetClass(0,0,0,0,LEFTPRESS|LEFTRELEASE|LEFTHELD|LEFTUP|RIGHTPRESS,
    # true)` (`POWER.H:64`), whose body stores the rect, the flags and the
    # sticky OR (`GADGET.CPP:95-113`).
    block_match = re.search(
        r"unsafe fn __static_init_PowerButton_5\(\).*?\n\}\n", text, re.S)
    if not block_match:
        raise SystemExit(
            "patch_power_td_output: the PowerButton static initialiser is "
            "missing")
    start = block_match.start()
    end = block_match.end()
    block = text[start:end]
    rebuilt = (
        "unsafe fn __static_init_PowerButton_5() -> "
        "PowerButton_5_SyncCell<PowerClass_PowerButtonClass> {\n"
        "    PowerButton_5_SyncCell(unsafe {\n"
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
    return replace_once(text, block, rebuilt,
                        "the PowerButton static initialiser")


def route_closure(text: str) -> str:
    for pattern, replacement in RECORDER_REPLACEMENTS:
        text = re.sub(pattern, replacement, text)

    for pattern, replacement in GLOBAL_REPLACEMENTS:
        text = re.sub(pattern, replacement, text)

    # `HouseClass::Power_Fraction()` -- `HOUSE.CPP:4669-4680` -- after the
    # PlayerPtr route rewrote its receiver.
    text = re.sub(
        r"HouseClass::Power_Fraction\(\s*"
        r"&raw const \(\*\(\*crate::PLAYER_PTR\)\s*"
        r"\.cast_const\(\)\),?\s*\)",
        "crate::power_fraction()", text)

    for leftover in ("SeenBuff_0", "LogicPage_1", "WindowList_2",
                     "PlayerPtr_3", "Map_4", "RadarClass::",
                     "HouseClass::Power_Fraction",
                     "MouseClass::Override_Mouse_Shape",
                     "MouseClass::Help_Text", "GadgetClass::Action",
                     "Get_Resolution_Factor_", "CC_Draw_Shape_",
                     "Hires_Retrieve_", "MixFileClass::Retrieve",
                     "std::cell::LazyCell::force_mut"):
        if leftover in text:
            raise SystemExit(
                "patch_power_td_output: the closure name %r was not routed"
                % leftover)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_power_td_output.py IN.rs OUT.rs")
    source = Path(sys.argv[1])
    text = source.read_text()
    assert_shape(text)
    text = flatten_button(text)
    text = route_closure(text)
    Path(sys.argv[2]).write_text(text)
    print("patch_power_td_output: %s -> %s (%d bytes)"
          % (sys.argv[1], sys.argv[2], len(text)))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
