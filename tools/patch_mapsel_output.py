#!/usr/bin/env python3
"""Post-pass the cpp2rust translation of ``REDALERT/MAPSEL.CPP``.

``tools/normalize_cpp2rust.py`` has already lowered the C++ to plain Rust.
What remains is the translator's mechanical debris, corrected here with every
shipped shape and value asserted before a byte is written:

1. **The base was not flattened into the derived.** ``CDTimerClass`` derives
   ``BasicTimerClass<SystemTimerClass>``; the translation emitted only the
   count-down fields (``DelayTime``/``WasStarted``) and left the base's
   ``Timer``/``Started`` fields and constructor out. They are restored first
   in the struct, in the shipped base-then-derived order, and the shipped base
   constructor body is restored.
2. **``RGBClass::Adjust`` is out of line.** It lives in ``RGB.CPP:67-87`` and
   the harness links the C++ copy; the Rust side gets the same body here.
3. **The two palette globals are external.** ``GamePalette`` and
   ``BlackColor`` are defined here as the crate's own statics instead of
   reaching into the C++ harness's symbols.
4. **Four environment calls are external.** The tick source, the two cursor
   reads and ``Call_Back_Delay`` route onto the crate's recorded environment
   (``lib.rs``), the same way ``toggle`` routes its mouse accessors.
5. **The static destructor hook is residual.** ``register_static_destructor``
   has no definition in this repository; the emptied registration is removed.

Usage: patch_mapsel_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path


# The shape the translation must still have before the patch runs.
MEMBERS = (
    "pub struct RGBClass {",
    "pub struct PaletteClass {",
    "pub struct SystemTimerClass {}",
    "pub struct BasicTimerClass_SystemTimerClass_ {",
    "pub struct CDTimerClass_SystemTimerClass_ {",
    "pub unsafe fn Map_Selection_8() -> *const c_char {",
    "pub unsafe fn Mouse_Over_Spot_9(mut house: i32, mut scenario: i32) -> i32 {",
    "pub unsafe fn Cycle_Call_Back_Delay_12(mut time: i32, pal: *mut PaletteClass) {",
    "pub unsafe fn Set_Mouse_17(",
    "pub static MapCoords_6: std::sync::OnceLock<",
)

# The shipped values. A translation that moved one would still compile.
SHIPPED = (
    # `DEFINES.H:2590-2632`'s `MouseType` values, and `WIN32LIB/WWSTD.H`'s WHITE.
    ("pub const MouseType_MOUSE_NORMAL: MouseType = 0;", "MOUSE_NORMAL is 0"),
    ("pub const MouseType_MOUSE_CAN_ATTACK: MouseType = 22;", "MOUSE_CAN_ATTACK is 22"),
    ("pub const MouseType_MOUSE_COUNT: MouseType = 42;", "MOUSE_COUNT is 42"),
    ("pub const ColorType_WHITE: ColorType = 15;", "WHITE is 15"),
    # `DEFINES.H:222`: the Win32 build divides the cursor by 2.
    ("((unsafe { Get_Mouse_X_10() }) / (2))", "the cursor is divided by RESFACTOR=2"),
    ("((unsafe { Get_Mouse_Y_11() }) / (2))", "the cursor is divided by RESFACTOR=2"),
    # `MAPSEL.CPP:324-346`: the 12x10 hit box and the three-slot scan.
    ("(selection) < (3)", "three slots are scanned"),
    ("!= (-1_i32)", "a -1 slot stops the scan"),
    ("+ (11)", "the hit box is 12 pixels wide"),
    ("+ (9)", "the hit box is 10 pixels tall"),
    # `MAPSEL.CPP:302-303`: the whole map-selection UI is `#if (0)`.
    ("return std::ptr::null();", "Map_Selection returns NULL"),
    # `MAPSEL.CPP:345-347`: `_ftimer = TIMER_SECOND/6`.
    ("(((60) / (6)) as u32)", "the pulse timer is TIMER_SECOND/6 = 10"),
    # `MAPSEL.CPP:354-365`: the +/-20 clamp at 150 and 0x20.
    ("(*val_15_get_mut()) += 20;", "the pulse steps up by 20"),
    ("(*val_15_get_mut()) -= 20;", "the pulse steps down by 20"),
    ("(*val_15_get_mut()) > (150)", "the pulse clamps at 150"),
    ("(*val_15_get_mut()) = 150;", "the pulse clamps at 150"),
    ("(*val_15_get_mut()) < (32)", "the pulse clamps at 0x20"),
    ("(*val_15_get_mut()) = 32;", "the pulse clamps at 0x20"),
    # `MAPSEL.CPP:357-358`: slot 254 is the pulsing white.
    ("PaletteClass::operator_index_2(&raw mut (*pal), 254_u32", "the pulse writes slot 254"),
    # `MAPSEL.CPP:373-401`: the cursor shapes and their geometry.
    ("(*start) = 0;", "the normal cursor starts at 0"),
    ("(*count) = 1;", "the normal cursor has one frame"),
    ("(*delay) = 0;", "the normal cursor does not animate"),
    ("(*xspot) = 0;", "the normal cursor hotspot is 0,0"),
    ("(*yspot) = 0;", "the normal cursor hotspot is 0,0"),
    ("(*start) = 21;", "the attack cursor starts at 21"),
    ("(*count) = 8;", "the attack cursor has eight frames"),
    ("(*delay) = 4;", "the attack cursor animates every 4 ticks"),
    ("(*xspot) = 14;", "the attack cursor hotspot is 14,11"),
    ("(*yspot) = 11;", "the attack cursor hotspot is 14,11"),
    # The 2x14x3 table: first and last shipped points.
    ("point { x: 185, y: 123 }", "the first map point is (185,123)"),
    ("point { x: 108, y: 97 }", "the last map point is (108,97)"),
)

TIMER_OLD = '''pub struct CDTimerClass_SystemTimerClass_ {
    DelayTime: u32,
    WasStarted: bool,
}
impl CDTimerClass_SystemTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
    }
'''

TIMER_NEW = '''pub struct CDTimerClass_SystemTimerClass_ {
    Timer: SystemTimerClass,
    Started: u32,
    DelayTime: u32,
    WasStarted: bool,
}
impl CDTimerClass_SystemTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).Timer).write(<SystemTimerClass>::default());
        (&raw mut (*this).Started).write(
            (unsafe { SystemTimerClass::operator_call(&raw const (*this).Timer) }) as u32,
        );
        (&raw mut (*this).DelayTime).write(set);
        (&raw mut (*this).WasStarted).write(false);
    }
'''

TAIL = '''

// ---------------------------------------------------------------------------
// The closure's out-of-line body and the two palette globals, re-emitted here
// because they live outside the translated unit (`RGB.CPP`, `EXTERNS.H`) and
// in the C++ harness's stub.
// ---------------------------------------------------------------------------

/// `GamePalette` (`EXTERNS.H:320`). The harness fills entries through the
/// C ABI; the unit only reads `GamePalette[WHITE]`.
pub static mut GamePalette_1: PaletteClass = PaletteClass {
    SetCalls: 0,
    Palette: [RGBClass { Red: 0, Green: 0, Blue: 0 }; 256],
};

/// `BlackColor` (`RGB.CPP:44`): black, the fade target.
pub static mut BlackColor_2: RGBClass = RGBClass { Red: 0, Green: 0, Blue: 0 };

impl RGBClass {
    /// `RGBClass::Adjust` -- `RGB.CPP:67-87`, body verbatim.
    pub unsafe fn Adjust(this: *mut Self, ratio: i32, rgb: *const RGBClass) {
        let mut ratio = ratio;
        ratio &= 0x00FF;

        let mut value = ((*rgb).Red as i32) - ((*this).Red as i32);
        (*this).Red = (((*this).Red as i32) + (value * ratio) / 256) as u8;

        value = ((*rgb).Green as i32) - ((*this).Green as i32);
        (*this).Green = (((*this).Green as i32) + (value * ratio) / 256) as u8;

        value = ((*rgb).Blue as i32) - ((*this).Blue as i32);
        (*this).Blue = (((*this).Blue as i32) + (value * ratio) / 256) as u8;
    }
}
'''


def fail(what: str) -> None:
    raise SystemExit("patch_mapsel_output: %s" % what)


def assert_shape(text: str) -> None:
    for marker in MEMBERS:
        if marker not in text:
            fail("the translation lost %r" % marker)
    for marker, why in SHIPPED:
        if marker not in text:
            fail("%s is not the shipped shape (%r missing)" % (why, marker))
    for bad in ("libc::", "libcc2rs::", "CppFromUnsafe", "unreachable!"):
        if bad in text:
            fail("an unnormalised spelling survived (%r)" % bad)
    if text.count("pub unsafe fn Cycle_Call_Back_Delay_12(") != 1:
        fail("Cycle_Call_Back_Delay_12 is not emitted exactly once")
    if text.count(TIMER_OLD) != 1:
        fail("the un-flattened CDTimerClass is not in the expected shape")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src = Path(sys.argv[1])
    dst = Path(sys.argv[2])
    text = src.read_text()
    assert_shape(text)

    # 1. Flatten the base into the derived, shipped base-constructor body.
    text = text.replace(TIMER_OLD, TIMER_NEW)

    # 2. The flattened timer base is at offset 0; the shipped derived Value
    #    calls the base through a pointer, so spell the cast the flattening
    #    made necessary.
    old = "BasicTimerClass_SystemTimerClass_::Value((this).cast_const())"
    new = (
        "BasicTimerClass_SystemTimerClass_::Value("
        "this as *const BasicTimerClass_SystemTimerClass_)"
    )
    if old not in text:
        fail("the translated timer does not call its base through a pointer")
    text = text.replace(old, new)

    # 3. Remove the residual static-destructor registration.
    text = re.sub(r"\n\s*register_static_destructor\(\|\| \{\s*\}\);", "", text)

    # 4. Route the four environment calls onto the crate's recorded state.
    for old, new in (
        ("Get_System_Tick_Count_3()", "crate::system_tick()"),
        ("Get_Mouse_X_10()", "crate::get_mouse_x()"),
        ("Get_Mouse_Y_11()", "crate::get_mouse_y()"),
        ("Call_Back_Delay_16(1)", "crate::call_back_delay(1)"),
    ):
        if old not in text:
            fail("the external call %r disappeared" % old)
        text = text.replace(old, new)

    # 5. The two external palette globals become crate statics.
    for old, new in (
        ("&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut GamePalette_1))",
         "&raw mut GamePalette_1"),
        ("&(*std::cell::LazyCell::force_mut(&mut *&raw mut BlackColor_2))",
         "&BlackColor_2"),
    ):
        if old not in text:
            fail("the external global reference %r disappeared" % old)
        text = text.replace(old, new)

    # 6. Publish the closure's out-of-line body and the globals.
    text = text.rstrip() + "\n" + TAIL

    # Post conditions: no residual hook, one of each new item, balanced braces.
    if "register_static_destructor" in text:
        fail("a register_static_destructor call survived")
    if "LazyCell::force_mut(&mut *&raw mut GamePalette_1)" in text:
        fail("the GamePalette reference was not rewritten")
    if text.count("pub static mut GamePalette_1: PaletteClass =") != 1:
        fail("GamePalette_1 was not emitted once")
    if text.count("pub static mut BlackColor_2: RGBClass =") != 1:
        fail("BlackColor_2 was not emitted once")
    if text.count("pub unsafe fn Adjust(this: *mut Self, ratio: i32") != 1:
        fail("RGBClass::Adjust was not emitted once")
    if text.count("Timer: SystemTimerClass,") != 2:
        fail("the timer base fields were not flattened once")
    if text.count("{") != text.count("}"):
        fail("unbalanced braces (%d open, %d close)"
             % (text.count("{"), text.count("}")))
    if "libc::" in text:
        fail("a libc path survived")

    dst.write_text(text)
    print("patch_mapsel_output: flattened CDTimerClass's base, re-emitted "
          "RGBClass::Adjust, defined GamePalette/BlackColor, routed four "
          "environment calls")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
