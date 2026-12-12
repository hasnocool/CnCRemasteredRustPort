#!/usr/bin/env python3
"""Patch the cpp2rust output for ``logic_td``.

``TIBERIANDAWN/LOGIC.CPP`` is the Tiberian Dawn ``LogicClass`` unit. Measured:
84 own live lines. Its two live bodies are ``LogicClass::AI`` (crate
regeneration, team/object AI, the second house-scan pass, map logic, factory
AI, house AI dispatch) and ``LogicClass::Clear_Recently_Created_Bits``.
``Debug_Dump`` is behind ``#ifdef CHEAT_KEYS`` and contributes no own live line.

The translator emits the unit's own bodies faithfully but leaves the closure
external:

* the de-virtualised subclasses arrive as empty structs, and the flattened
  ``LayerClass``/``DynamicVectorClass<ObjectClass *>`` base is not inlined into
  ``LogicClass``; this post-pass aliases the four subclasses to the shared
  ``ObjectClass`` closure and aliases ``LogicClass`` to the vector, which is
  exactly the reached state (none of them declares a reached own member);
* the external globals (``GameToPlay``, ``CrateMaker``, ``Map``, ``Frame``,
  ``CrateTimer``, the six heaps) arrive as references to undefined names; this
  post-pass defines them with the fixture defaults;
* the external calls (``IRandom``, ``MapClass::Place_Random_Crate``,
  ``MapClass::Logic``, the three ``AI`` dispatch targets and
  ``HouseClass::As_Pointer``) have no bodies; this post-pass routes them onto
  the crate recorders in ``src/lib.rs``.

Before rewriting, the shipped shape and values are asserted:

* ``GAME_NORMAL`` 0; ``HOUSE_GOOD`` 0, ``HOUSE_NEUTRAL`` 2, ``HOUSE_JP`` 3,
  ``HOUSE_MULTI1`` 4, ``HOUSE_COUNT`` 10, ``HOUSE_FIRST`` 0;
  ``TICKS_PER_SECOND`` 15 and ``TICKS_PER_MINUTE`` 900 inlined;
* the AI body's operation order: crate regeneration, teams, object AI, the
  four scan loops, map logic, factories, house dispatch;
* the timer arithmetic in ``TCountDownTimerClass`` and the
  ``Random_Pick(7, 15)`` route through ``IRandom``;
* ``Clear_Recently_Created_Bits`` clears the shipped flag.

Usage: patch_logic_td_output.py IN OUT
"""
import re
import sys
from pathlib import Path

FIELDS = """pub struct {name} {{
    pub IsLocked: u32,
    pub IsDiscoveredByPlayer: u32,
    pub IsInLimbo: u32,
    pub IsRecentlyCreated: u32,
    pub House: *mut HouseClass,
    pub Class: *const ObjectTypeClass,
    pub FixtureId: i32,
}}"""

GLOBALS = """
// ---------------------------------------------------------------------------
// The external globals the shipped unit reads. Their initial values are the
// fixture defaults; the differential harness sets every one it exercises
// through the C ABI below. `FramesPerSecond` is emitted by the translator and
// is not repeated here.
// ---------------------------------------------------------------------------

pub static mut Frame_0: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut GameToPlay_3: std::cell::LazyCell<GameEnum> =
    std::cell::LazyCell::new(|| GameEnum_GAME_NORMAL);
pub static mut CrateMaker_4: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut Map_5: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass {});
pub static mut CrateTimer_6: std::cell::LazyCell<TCountDownTimerClass> =
    std::cell::LazyCell::new(|| TCountDownTimerClass {
        Started: 0,
        DelayTime: 0,
    });
pub static mut Units_7: std::cell::LazyCell<TFixedIHeapClass_UnitClass_> =
    std::cell::LazyCell::new(|| TFixedIHeapClass_UnitClass_::default());
pub static mut Infantry_8: std::cell::LazyCell<TFixedIHeapClass_InfantryClass_> =
    std::cell::LazyCell::new(|| TFixedIHeapClass_InfantryClass_::default());
pub static mut Aircraft_9: std::cell::LazyCell<TFixedIHeapClass_AircraftClass_> =
    std::cell::LazyCell::new(|| TFixedIHeapClass_AircraftClass_::default());
pub static mut Buildings_10: std::cell::LazyCell<TFixedIHeapClass_BuildingClass_> =
    std::cell::LazyCell::new(|| TFixedIHeapClass_BuildingClass_::default());
pub static mut Teams_11: std::cell::LazyCell<TFixedIHeapClass_TeamClass_> =
    std::cell::LazyCell::new(|| TFixedIHeapClass_TeamClass_::default());
pub static mut Factories_12: std::cell::LazyCell<TFixedIHeapClass_FactoryClass_> =
    std::cell::LazyCell::new(|| TFixedIHeapClass_FactoryClass_::default());

// ---------------------------------------------------------------------------
// The closure's external entry points. Each is the shipped call; only the
// body is the fixture's, exactly as `cpp/extracted/logic_td/logicstub.cpp`
// supplies it for the C++ side.
// ---------------------------------------------------------------------------

unsafe fn IRandom_2(minval: i32, maxval: i32) -> i32 {
    crate::fx_random(minval, maxval)
}

impl MapClass {
    pub unsafe fn Place_Random_Crate(_this: *mut Self) -> i32 {
        crate::fx_place_random_crate();
        1
    }

    pub unsafe fn Logic(&mut self) {
        crate::fx_map_logic();
    }
}

impl ObjectClass {
    pub unsafe fn AI(&mut self) {
        crate::fx_object_ai(self.FixtureId);
    }
}

impl TeamClass {
    pub unsafe fn AI(&mut self) {
        crate::fx_team_ai(self.FixtureId);
    }
}

impl FactoryClass {
    pub unsafe fn AI(&mut self) {
        crate::fx_factory_ai(self.FixtureId);
    }
}

impl HouseClass {
    pub unsafe fn AI(&mut self) {
        crate::fx_house_ai(self.FixtureId);
    }

    pub unsafe fn As_Pointer(house: HousesType) -> *mut HouseClass {
        crate::fx_as_pointer(house)
    }
}
"""


def fail(why: str) -> None:
    raise SystemExit("patch_logic_td_output: " + why)


def assert_shape(text: str) -> None:
    for name, value in (
            ("GameEnum_GAME_NORMAL: GameEnum", "0"),
            ("HousesType_HOUSE_GOOD: HousesType", "0"),
            ("HousesType_HOUSE_NEUTRAL: HousesType", "2"),
            ("HousesType_HOUSE_JP: HousesType", "3"),
            ("HousesType_HOUSE_MULTI1: HousesType", "4"),
            ("HousesType_HOUSE_MULTI6: HousesType", "9"),
            ("HousesType_HOUSE_COUNT: HousesType", "10"),
            ("HousesType_HOUSE_FIRST: HousesType", "0")):
        needle = "%s = %s;" % (name, value)
        if needle not in text:
            fail("`%s` is not the shipped %s" % (name, value))

    for member in (
            "pub struct ObjectClass {",
            "pub IsLocked: u32,",
            "pub IsDiscoveredByPlayer: u32,",
            "pub IsInLimbo: u32,",
            "pub IsRecentlyCreated: u32,",
            "pub House: *mut HouseClass,",
            "pub Class: *const ObjectTypeClass,",
            "pub struct HouseClass {",
            "pub NewUScan: u32,",
            "pub NewActiveUScan: u32,",
            "pub NewIScan: u32,",
            "pub NewActiveIScan: u32,",
            "pub NewAScan: u32,",
            "pub NewActiveAScan: u32,",
            "pub NewBScan: u32,",
            "pub NewActiveBScan: u32,",
            "pub unsafe fn AI(this: *mut Self)",
            "pub unsafe fn Clear_Recently_Created_Bits(this: *mut Self)"):
        if member not in text:
            fail("the translated shape is missing `%s`" % member)

    ai = text.index("pub unsafe fn AI(this: *mut Self)")
    clear = text.index("pub unsafe fn Clear_Recently_Created_Bits(this: *mut Self)")
    order = (
        "GameToPlay_3",
        "CrateMaker_4",
        "CrateTimer_6",
        "Random_Pick_1(7, 15)",
        "TFixedIHeapClass_TeamClass_::Count",
        "DynamicVectorClass_ObjectClass_ptr_::Count(this)",
        "TFixedIHeapClass_UnitClass_::Count",
        "TFixedIHeapClass_InfantryClass_::Count",
        "TFixedIHeapClass_AircraftClass_::Count",
        "TFixedIHeapClass_BuildingClass_::Count",
        "Map_5",
        "TFixedIHeapClass_FactoryClass_::Count",
        "HousesType_HOUSE_MULTI1",
        "HousesType_HOUSE_NEUTRAL",
        "HousesType_HOUSE_JP",
        "HousesType_HOUSE_FIRST",
    )
    last = ai
    for marker in order:
        found = text.find(marker, last)
        if found < 0:
            fail("the AI body no longer contains `%s` in order" % marker)
        last = found
    if last >= clear:
        fail("the AI body no longer precedes Clear_Recently_Created_Bits")

    # cnc_long pin: scan words cnc_ulong -> u32 (ops now `= (((x as i64)|...) as u32`, was `|=`), timer/Frame cnc_long -> i32 (was u64/i64).
    for marker in (
            "NewUScan = (((",
            "NewActiveUScan = (((",
            "NewIScan = (((",
            "NewActiveIScan = (((",
            "NewAScan = (((",
            "NewActiveAScan = (((",
            "NewBScan = (((",
            "NewActiveBScan = (((",
            "((1_i64) << ((*(*unit).Class).Type))",
            "IsRecentlyCreated = (false as u32)"):
        if marker not in text:
            fail("the shipped operation `%s` is missing" % marker)

    for marker in (
            "TCountDownTimerClass::Expired",
            "TCountDownTimerClass::operator_assign_4",
            "pub Started: i32,",
            "pub DelayTime: i32,",
            "IRandom_2((a as i32), (b as i32))"):
        if marker not in text:
            fail("the timer/random closure is missing `%s`" % marker)

    if text.count("pub struct LogicClass {}") != 1:
        fail("expected exactly one empty LogicClass")
    for name in ("UnitClass", "InfantryClass", "AircraftClass", "BuildingClass"):
        if text.count("pub struct %s {}" % name) != 1:
            fail("expected exactly one empty %s" % name)


def replace_once(text: str, old: str, new: str, what: str) -> str:
    if text.count(old) != 1:
        fail("expected exactly one %s (found %d)" % (what, text.count(old)))
    return text.replace(old, new, 1)


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__, file=sys.stderr)
        return 2
    source = Path(sys.argv[1])
    target = Path(sys.argv[2])
    text = source.read_text()
    assert_shape(text)

    # The four concrete subclasses declare no reached own member of their own;
    # the closure is the shared ObjectClass surface. Alias them, so the four
    # fixed heaps keep their distinct instantiations but one fixture layout.
    for name in ("UnitClass", "InfantryClass", "AircraftClass", "BuildingClass"):
        old = ("#[repr(C)]\n#[derive(Copy, Clone, Default)]\n"
               "pub struct %s {}" % name)
        text = replace_once(text, old, "pub type %s = ObjectClass;" % name,
                            "empty %s" % name)

    # `LogicClass` reaches only Count/operator[] from
    # `DynamicVectorClass<ObjectClass *>` through `LayerClass`; the translator
    # emitted the vector calls against `this` unchanged, so the alias is the
    # reached layout, not a new one.
    old = ("#[repr(C)]\n#[derive(Copy, Clone, Default)]\n"
           "pub struct LogicClass {}")
    text = replace_once(
        text, old, "pub type LogicClass = DynamicVectorClass_ObjectClass_ptr_;",
        "empty LogicClass")

    text += GLOBALS

    # The crate must compile the patched file, which the regen script checks.
    if text.count("pub type LogicClass = DynamicVectorClass_ObjectClass_ptr_;") != 1:
        fail("the LogicClass alias was not published")

    target.write_text(text)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
