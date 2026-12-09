#!/usr/bin/env python3
"""Apply the closure-specific fixes the Red Alert `CrateClass` translation needs.

`REDALERT/CRATE.CPP` is four out-of-line members -- `Remove_It`, `Create_Crate`,
`Put_Crate`, `Get_Crate` -- over `CrateClass`'s countdown timer and cell. The
unit includes the whole object model through `function.h`; measured, its live
lines reach `Map`, `CellClass`, `OverlayClass`, `Rule`, `ScenarioInit`, `Frame`
and the two random helpers. `cratestub.h` supplies exactly those, with the
foreign bases flattened to the reached members, so this pass asserts the
shipped shape **before** it rewrites anything:

1. **The shipped overlay numbering.** The crate's whole choice is
   `OVERLAY_WOOD_CRATE` (21), `OVERLAY_STEEL_CRATE` (22) and
   `OVERLAY_WATER_CRATE` (24), with `OVERLAY_NONE` -1 -- read off
   `DEFINES.H:1523-1550`, not off the enumeration being contiguous.
2. **The shipped locomotion numbering.** `SPEED_FLOAT` is 4 and `SPEED_TRACK`
   is 1; `Put_Crate` passes one or the other to `Nearby_Location`.
3. **The shipped clock.** `TICKS_PER_SECOND` 15, `TICKS_PER_MINUTE` 900; the
   crate's regen interval is `Random_Pick(CrateTime * 450, CrateTime * 1800)`.
4. **The map is 128 by 128 cells**, and a cell packs two 7-bit coordinates.
5. **The timer's counters are four bytes**, `CELL` is 16 bits and `CellClass`
   keeps the shipped `Overlay`/`OverlayData` pair.

Then it:

  * publishes the two `CrateClass` fields and the timer fields the wrapper and
    the harness read;
  * gives the five foreign globals the translation reaches (`ScenarioInit`,
    `Rule`, `Frame`, `RandomSeed`, `Map`) their definitions, with the shipped
    defaults (`CrateTime` 10, `WaterCrateChance` one fifth), the map cells
    starting `OVERLAY_NONE`, and the crate's deterministic generator seeded at
    zero;
  * exposes `&mut` accessors for them, so `rust/cnc_crate/src/lib.rs` can drive
    the same globals the C++ harness drives;
  * leaves no `libc`/shim route and asserts the braces balance.

Usage: patch_crate_output.py IN.rs OUT.rs
"""
import re
import sys
from pathlib import Path

# The shipped constants, read off `DEFINES.H` and `CRATE.H`.
OVERLAY_VALUES = (
    ("OverlayType_OVERLAY_NONE", -1),
    ("OverlayType_OVERLAY_WOOD_CRATE", 21),
    ("OverlayType_OVERLAY_STEEL_CRATE", 22),
    ("OverlayType_OVERLAY_WATER_CRATE", 24),
    ("OverlayType_OVERLAY_COUNT", 25),
)

SPEED_VALUES = (
    ("SpeedType_SPEED_NONE", -1),
    ("SpeedType_SPEED_FOOT", 0),
    ("SpeedType_SPEED_TRACK", 1),
    ("SpeedType_SPEED_WHEEL", 2),
    ("SpeedType_SPEED_WINGED", 3),
    ("SpeedType_SPEED_FLOAT", 4),
    ("SpeedType_SPEED_COUNT", 5),
)

RAFT_HEADER = """\
// ---------------------------------------------------------------------------
// The object-model globals the translation reaches but could not define.
//
// `CRATE.CPP` names `ScenarioInit`, `Rule`, `Frame`, `RandomSeed` and `Map`,
// and `function.h`/`GLOBALS.CPP` supply them in the shipped tree. They are
// defined here so the four shipped bodies keep their spelling; `lib.rs` drives
// them through the accessors below, and the C++ harness drives its own
// definitions from `cpp/extracted/crate/cratestub.cpp`.
// ---------------------------------------------------------------------------

fn crate_default_cell() -> CellClass {
    CellClass {
        Overlay: OverlayType_OVERLAY_NONE,
        OverlayData: 0,
        Smudge: 0,
        IsFlagged: 0,
        ClearFoot: 1,
        ClearFloat: 1,
        RedrawCount: 0,
    }
}

fn crate_default_map() -> MapClass {
    MapClass {
        MapCellX: 0,
        MapCellY: 0,
        MapCellWidth: 128,
        MapCellHeight: 128,
        PickRandomCalls: 0,
        NearbyCalls: 0,
        Cells: [crate_default_cell(); 16384],
    }
}

/// `RulesClass`'s two reached fields, with the shipped defaults:
/// `CrateTime(10)` (`RULES.CPP:203`) and `WaterCrateChance(".2")`
/// (`RULES.CPP:122`), the latter held at the shipped 16.16 value
/// `(1 << 16) / 5` = 13107.
fn crate_default_rule() -> RulesClass {
    RulesClass {
        CrateTime: fixed { Raw: 10u32 << 16 },
        WaterCrateChance: fixed { Raw: 13107u32 },
    }
}

/// `EXTERNS.H:315`'s `ScenarioInit`.
pub static mut ScenarioInit_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// `JSHELL.H`'s four-byte frame clock.
pub static mut Frame_4: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);

/// The deterministic stand-in for `Scen.RandomNumber`.
pub static mut RandomSeed_5: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| 0);

/// `RULES.H`'s global.
pub static mut Rule_3: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| crate_default_rule());

/// `EXTERNS.H`'s map, with every cell starting `OVERLAY_NONE`.
pub static mut Map_12: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| crate_default_map());

/// The scenario-init flag, as the shipped `int` global.
pub unsafe fn crate_scenario_init_mut() -> &'static mut i32 {
    std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_2)
}

/// The frame clock.
pub unsafe fn crate_frame_mut() -> &'static mut i32 {
    std::cell::LazyCell::force_mut(&mut *&raw mut Frame_4)
}

/// The random seed.
pub unsafe fn crate_random_seed_mut() -> &'static mut u32 {
    std::cell::LazyCell::force_mut(&mut *&raw mut RandomSeed_5)
}

/// The rules the crate reads.
pub unsafe fn crate_rule_mut() -> &'static mut RulesClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Rule_3)
}

/// The map the crate manages.
pub unsafe fn crate_map_mut() -> &'static mut MapClass {
    std::cell::LazyCell::force_mut(&mut *&raw mut Map_12)
}
"""

MARKER = "// The object-model globals the translation reaches but could not define."


def struct_body(text: str, name: str) -> str:
    marker = "pub struct %s {" % name
    if marker not in text:
        raise SystemExit("patch_crate_output: the %s struct is missing" % name)
    i = text.index(marker)
    j = text.index("\n}\n", i)
    return text[i:j]


def assert_constants(text: str) -> None:
    for name, value in OVERLAY_VALUES:
        pattern = r"pub const %s: OverlayType = %d;" % (re.escape(name), value)
        if not re.search(pattern, text):
            found = re.search(r"pub const %s: OverlayType = ([^;]+);" % re.escape(name), text)
            seen = found.group(1) if found else "absent"
            raise SystemExit(
                "patch_crate_output: %s is %s, the shipped value is %d"
                % (name, seen, value))

    for name, value in SPEED_VALUES:
        pattern = r"pub const %s: SpeedType = %d;" % (re.escape(name), value)
        if not re.search(pattern, text):
            found = re.search(r"pub const %s: SpeedType = ([^;]+);" % re.escape(name), text)
            seen = found.group(1) if found else "absent"
            raise SystemExit(
                "patch_crate_output: %s is %s, the shipped value is %d"
                % (name, seen, value))

    # The map is the shipped 128 by 128, and its range check is written with
    # the two literals the macro expands to.
    if "Cells: [CellClass; 16384]" not in struct_body(text, "MapClass"):
        raise SystemExit(
            "patch_crate_output: the map is not the shipped 128 by 128 cells")
    if "(((128) * (128))" not in text:
        raise SystemExit(
            "patch_crate_output: MapClass::In_Radar does not bound the shipped map")

    # The timer is four-byte counters and the cell is a signed 16-bit index.
    timer = struct_body(text, "CDTimerClass_FrameTimerClass_")
    for field, width in (("DelayTime", "u32"), ("Started", "u32")):
        if not re.search(r"\n\s*%s:\s*%s," % (field, width), timer):
            raise SystemExit(
                "patch_crate_output: the timer's %s is not the shipped four bytes"
                % field)
    if not re.search(r"\n\s*Cell:\s*i16,", struct_body(text, "CrateClass")):
        raise SystemExit(
            "patch_crate_output: CrateClass::Cell is not the shipped 16-bit CELL")

    # The four out-of-line members and the two inline ones the wrapper reads.
    for member in ("pub unsafe fn Remove_It", "pub unsafe fn Create_Crate",
                   "unsafe fn Put_Crate", "unsafe fn Get_Crate",
                   "pub unsafe fn Is_Here", "pub unsafe fn Is_Expired",
                   "pub unsafe fn Is_Valid"):
        if member not in text:
            raise SystemExit(
                "patch_crate_output: `%s` is missing from the translation" % member)

    # The shipped interval arithmetic must survive as the two macro products.
    for needle in ("(((15) * (60)) / (2))", "(((15) * (60)) * (2))"):
        if needle not in text:
            raise SystemExit(
                "patch_crate_output: the crate interval lost `%s`" % needle)


def publish_fields(text: str) -> str:
    timer = struct_body(text, "CDTimerClass_FrameTimerClass_")
    new_timer = timer
    for field in ("DelayTime", "Started", "WasStarted"):
        new_timer = re.sub(r"\n(\s*)%s:" % field,
                           r"\n\1pub %s:" % field, new_timer, count=1)
    if new_timer == timer:
        raise SystemExit(
            "patch_crate_output: the timer fields were already published or absent")
    text = text.replace(timer, new_timer)

    crate = struct_body(text, "CrateClass")
    new_crate = crate
    for field in ("Timer", "Cell"):
        new_crate = re.sub(r"\n(\s*)%s:" % field,
                           r"\n\1pub %s:" % field, new_crate, count=1)
    if new_crate == crate:
        raise SystemExit(
            "patch_crate_output: the CrateClass fields were already published or absent")
    return text.replace(crate, new_crate)


def append_globals(text: str) -> str:
    if MARKER in text:
        raise SystemExit(
            "patch_crate_output: the globals block is already present")
    # Insert before the cpp2rust initialiser hook so the statics it forces stay
    # last; the hook itself is untouched.
    marker = "pub unsafe fn __cpp2rust_init_globals()"
    if marker not in text:
        raise SystemExit(
            "patch_crate_output: the cpp2rust globals hook is missing")
    i = text.index(marker)
    return text[:i] + RAFT_HEADER + "\n" + text[i:]


def check_shape(text: str) -> None:
    if re.search(r"\b(?:libc|libcc2rs)::", text):
        raise SystemExit(
            "patch_crate_output: a libc or libcc2rs spelling survived")
    if re.search(r"DefaultConstructibleUnsafe::", text):
        raise SystemExit(
            "patch_crate_output: a dropped runtime trait is still called")
    depth = 0
    for ch in text:
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth < 0:
                raise SystemExit(
                    "patch_crate_output: the braces do not balance")
    if depth != 0:
        raise SystemExit(
            "patch_crate_output: the braces do not balance (%d open)" % depth)


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_crate_output.py IN.rs OUT.rs", file=sys.stderr)
        return 1
    source = Path(sys.argv[1])
    dest = Path(sys.argv[2])
    text = source.read_text()
    assert_constants(text)
    text = publish_fields(text)
    text = append_globals(text)
    check_shape(text)
    dest.write_text(text)
    print("patch_crate_output: %s -> %s" % (source, dest))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
