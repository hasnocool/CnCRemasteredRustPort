#!/usr/bin/env python3
"""Restore and pin the Red Alert globals translation after normalisation.

Usage: patch_globals_output.py IN.rs OUT.rs

`tools/normalize_cpp2rust.py` drops cpp2rust's
`DefaultConstructibleUnsafe` impls and their call sites. For every stub
class in this unit the dropped default constructor writes only zeroes --
except `MissionControlClass`, whose shipped constructor
(`MISSION.CPP:529-541`, carried by `globalsstub.h`) sets
`Mission = MISSION_NONE`, `IsRecruitable`/`IsRetaliate`/`IsScatter = true`
and `Rate`/`AARate = fixed(".016")`. This step restores that constructor as
`construct_default`, calls it from the `Default` impl and from the
`MissionControl` static initialiser, and asserts the shape plus every
shipped constant the initialisers spell (`SysMemPage` 356x200,
`ScreenWidth`/`ScreenHeight` 3072, the `Ipx` socket/product constants, the
`fixed` quake/engineer damages).
"""
import sys
from pathlib import Path

CONSTRUCTOR = (
    "impl MissionControlClass {\n"
    "    pub unsafe fn construct_default(this: *mut Self) {\n"
    "        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);\n"
    "        (&raw mut (*this).IsNoThreat).write(false);\n"
    "        (&raw mut (*this).IsZombie).write(false);\n"
    "        (&raw mut (*this).IsRecruitable).write(true);\n"
    "        (&raw mut (*this).IsParalyzed).write(false);\n"
    "        (&raw mut (*this).IsRetaliate).write(true);\n"
    "        (&raw mut (*this).IsScatter).write(true);\n"
    "        fixed::construct_4(&raw mut (*this).Rate, c\".016\".as_ptr());\n"
    "        fixed::construct_4(&raw mut (*this).AARate, c\".016\".as_ptr());\n"
    "    }\n"
    "}\n"
)

# (needle, minimum occurrences, why)
CONSTANTS = (
    ("GraphicBufferClass::construct_1(&raw mut __v, 356, 200, std::ptr::null_mut())",
     1, "SysMemPage(DEFAULT_SCREEN_WIDTH, 200, NULL)"),
    ("3072", 6, "ScreenWidth/ScreenHeight and the two viewports"),
    ("34835", 1, "VIRGIN_SOCKET (0x8813) in the Ipx arguments"),
    ("anon_37_COMMAND_AND_CONQUER0: anon_37 = 43520",
     1, "IPXGlobalConnClass::COMMAND_AND_CONQUER0 (0xaa00)"),
    ("fixed::construct_1(&raw mut __v, 768)",
     3, "QuakeUnitDamage/QuakeBuildingDamage/ChronoTankDuration (0x300)"),
    ("fixed::construct_1(&raw mut __v, 85)",
     1, "EngineerDamage (0x55)"),
    ("fixed::construct_1(&raw mut __v, 64)",
     1, "EngineerCaptureLevel (0x40)"),
    ("640", 2, "WindowList RESFACTOR-scaled widths (40*8*RESFACTOR)"),
    ("160,\n                32,", 1, "Ipx global/Private queue entries"),
)


def fail(message):
    raise SystemExit("patch_globals_output: %s" % message)


def assert_constants(text):
    for needle, count, why in CONSTANTS:
        found = text.count(needle)
        if found < count:
            fail("expected %d of %r (%s), found %d" % (count, needle, why, found))


def restore_mission_control(text):
    marker = "impl Default for MissionControlClass {"
    if marker not in text:
        fail("MissionControlClass Default impl is missing")
    if "construct_default" in text:
        fail("construct_default already present")
    text = text.replace(marker, CONSTRUCTOR + marker, 1)

    default_at = text.index(marker)
    zeroed = "let mut __v: MissionControlClass = std::mem::zeroed();"
    at = text.index(zeroed, default_at) + len(zeroed)
    text = (text[:at] + "\n                MissionControlClass::construct_default(&raw mut __v);"
            + text[at:])

    init_marker = "unsafe fn __static_init_MissionControl_129()"
    init_at = text.index(init_marker)
    at = text.index(zeroed, init_at) + len(zeroed)
    text = (text[:at] + "\n            MissionControlClass::construct_default(&raw mut __v);"
            + text[at:])
    return text



BLACK_INIT = """unsafe fn __static_init_BlackPalette_200() -> BlackPalette_200_SyncCell<PaletteClass> {
    BlackPalette_200_SyncCell(unsafe {
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            {
                let mut __tmp: RGBClass = std::mem::zeroed();
                RGBClass::construct_1(&raw mut __tmp, 0, 0, 0);
                PaletteClass::construct_1(&raw mut __v, &__tmp);
            }
            __v
        }
    })
}

/// The static, initialised exactly once.
pub static BlackPalette_200: std::sync::OnceLock<BlackPalette_200_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_200_get() -> &'static PaletteClass {
    &BlackPalette_200.get_or_init(|| unsafe { __static_init_BlackPalette_200() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BlackPalette_200_get_mut() -> &'static mut PaletteClass {
    let cell = BlackPalette_200.get_or_init(|| unsafe { __static_init_BlackPalette_200() });
    &mut (*(cell as *const BlackPalette_200_SyncCell<PaletteClass> as *mut BlackPalette_200_SyncCell<PaletteClass>)).0
}

"""

WHITE_INIT = """unsafe fn __static_init_WhitePalette_201() -> WhitePalette_201_SyncCell<PaletteClass> {
    WhitePalette_201_SyncCell(unsafe {
        {
            let mut __v: PaletteClass = std::mem::zeroed();
            {
                let mut __tmp: RGBClass = std::mem::zeroed();
                RGBClass::construct_1(
                    &raw mut __tmp,
                    (anon_36_MAX_VALUE as i32),
                    (anon_36_MAX_VALUE as i32),
                    (anon_36_MAX_VALUE as i32),
                );
                PaletteClass::construct_1(&raw mut __v, &__tmp);
            }
            __v
        }
    })
}

/// The static, initialised exactly once.
pub static WhitePalette_201: std::sync::OnceLock<WhitePalette_201_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_201_get() -> &'static PaletteClass {
    &WhitePalette_201.get_or_init(|| unsafe { __static_init_WhitePalette_201() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WhitePalette_201_get_mut() -> &'static mut PaletteClass {
    let cell = WhitePalette_201.get_or_init(|| unsafe { __static_init_WhitePalette_201() });
    &mut (*(cell as *const WhitePalette_201_SyncCell<PaletteClass> as *mut WhitePalette_201_SyncCell<PaletteClass>)).0
}

"""


def fix_palettes(text):
    # The normaliser's static-lowering duplicates the temporary-`RGBClass`
    # fragments of the two argument-built palettes and strands one copy
    # mid-file, leaving the text syntactically invalid. Replace each span
    # (initialiser through the stranded fragment) with the clean lowering
    # of the shipped definitions.
    for init, wrapper, clean in (
        ("unsafe fn __static_init_BlackPalette_200()",
         "struct WhitePalette_201_SyncCell", BLACK_INIT),
        ("unsafe fn __static_init_WhitePalette_201()",
         "struct OriginalPalette_202_SyncCell", WHITE_INIT),
    ):
        start = text.index(init)
        wrapper_at = text.index(wrapper)
        end = text.rfind("/// `Send + Sync` wrapper", start, wrapper_at)
        if end < 0:
            fail("palette span end not found for %s" % init)
        text = text[:start] + clean + text[end:]
    for stray in ("pub static __tmp_0:", "pub static __tmp_2:"):
        if stray in text:
            fail("stranded %s fragment survived" % stray)
    return text


def main() -> int:
    if len(sys.argv) != 3:
        raise SystemExit("usage: patch_globals_output.py IN.rs OUT.rs")
    text = Path(sys.argv[1]).read_text()
    assert_constants(text)
    text = restore_mission_control(text)
    text = fix_palettes(text)
    if text.count("construct_default") != 3:
        fail("construct_default should appear 3 times, found %d"
             % text.count("construct_default"))
    assert_constants(text)
    Path(sys.argv[2]).write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
