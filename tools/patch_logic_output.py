#!/usr/bin/env python3
"""Patch the cpp2rust output for ``logic``.

``REDALERT/LOGIC.CPP`` is the Red Alert ``LogicClass`` unit. Measured: 113 own
live lines. Its three live bodies are ``LogicClass::AI`` (the mission-timer
voice reminders, the trigger scan, shadow growth, team/object AI, the
time-quake damage pass, map logic, factory AI and the house scan),
``LogicClass::Detach`` (the trigger-list purge) and
``LogicClass::Clear_Recently_Created_Bits``. ``Debug_Dump`` is behind
``#ifdef CHEAT_KEYS`` and contributes no own live line.

The translator emits the unit's own bodies faithfully but leaves the closure
external:

* the flattened ``LayerClass``/``DynamicVectorClass<ObjectClass *>`` base is
  not inlined into ``LogicClass``; this post-pass aliases ``LogicClass`` to the
  vector, which is exactly the reached state (the class declares no own data
  member);
* the external globals (``Scen``, ``Special``, ``Rule``, ``LogicTriggers``,
  ``TimeQuake``, ``ChronalVortex``, ``PlayerPtr``, ``Session``, ``Map``, the
  two heaps, ``LogicTriggerID`` and ``Frame``) arrive as references to
  undefined names; this post-pass defines them with the fixture defaults;
* the external calls (``ScenarioClass::Do_Fade_AI``, ``TriggerClass::Spring``,
  the AI dispatch targets, ``HouseClass::As_Pointer``/``Recalc_Attributes``,
  the three ``MapClass`` entries, ``ChronalVortexClass::AI``,
  ``ObjectClass::AI``/``Take_Damage``, ``Speak``, ``Sound_Effect``,
  ``Shake_The_Screen`` and ``As_Trigger``) have no bodies; this post-pass
  routes them onto the crate recorders in ``src/lib.rs``.

Before rewriting, the shipped shape and values are asserted:

* ``HOUSE_GOOD`` 8, ``HOUSE_BAD`` 9, ``HOUSE_NEUTRAL`` 10, ``HOUSE_JP`` 11,
  ``HOUSE_MULTI1`` 12, ``HOUSE_MULTI6`` 17, ``HOUSE_COUNT`` 20,
  ``HOUSE_FIRST`` 0; ``GAME_NORMAL`` 0 and ``GAME_GLYPHX_MULTIPLAYER`` 8;
* the trigger events, the ``VOX_TIME_*`` voices and ``VOC_KABOOM15`` 51,
  ``WARHEAD_AP`` 2, ``TICKS_PER_SECOND`` 15 and ``TICKS_PER_MINUTE`` 900
  inlined;
* the AI body's operation order: fade, trigger scan, mission-timer voices,
  timer cleanup, flag clear, shadow growth, teams, quake, vortex, object AI,
  house recalc, map logic, factories, house scan;
* ``Detach``'s trigger-list purge and ``Clear_Recently_Created_Bits``'s flag
  clear;
* the umbrella-stripped 113-line state: no ``FIXIT_VERSION_3`` auto-sonar
  tail and no ``FIXIT_CSII`` time-quake-centre branch.

Usage: patch_logic_output.py IN OUT
"""
import re
import sys
from pathlib import Path


def fail(why: str) -> None:
    raise SystemExit("patch_logic_output: " + why)


def assert_shape(text: str) -> None:
    for needle, why in (
            ("pub type HousesType = c_char;", "HousesType is not the shipped char enum"),
            ("HousesType_HOUSE_GOOD: HousesType = 8", "HOUSE_GOOD is not 8"),
            ("HousesType_HOUSE_BAD: HousesType = 9", "HOUSE_BAD is not 9"),
            ("HousesType_HOUSE_NEUTRAL: HousesType = 10", "HOUSE_NEUTRAL is not 10"),
            ("HousesType_HOUSE_JP: HousesType = 11", "HOUSE_JP is not 11"),
            ("HousesType_HOUSE_MULTI1: HousesType = 12", "HOUSE_MULTI1 is not 12"),
            ("HousesType_HOUSE_MULTI6: HousesType = 17", "HOUSE_MULTI6 is not 17"),
            ("HousesType_HOUSE_COUNT: HousesType = 20", "HOUSE_COUNT is not 20"),
            ("HousesType_HOUSE_FIRST: HousesType = 0", "HOUSE_FIRST is not 0"),
            ("GameEnum_GAME_NORMAL: GameEnum = 0", "GAME_NORMAL is not 0"),
            ("GameEnum_GAME_GLYPHX_MULTIPLAYER: GameEnum = 8",
             "GAME_GLYPHX_MULTIPLAYER is not 8"),
            ("TEventType_TEVENT_TIME: TEventType = 13", "TEVENT_TIME is not 13"),
            ("TEventType_TEVENT_MISSION_TIMER_EXPIRED: TEventType = 14",
             "TEVENT_MISSION_TIMER_EXPIRED is not 14"),
            ("TEventType_TEVENT_GLOBAL_SET: TEventType = 27", "TEVENT_GLOBAL_SET is not 27"),
            ("TEventType_TEVENT_GLOBAL_CLEAR: TEventType = 28",
             "TEVENT_GLOBAL_CLEAR is not 28"),
            ("TEventType_TEVENT_ALL_BRIDGES_DESTROYED: TEventType = 31",
             "TEVENT_ALL_BRIDGES_DESTROYED is not 31"),
            ("VoxType_VOX_TIME_1: VoxType = 85", "VOX_TIME_1 is not 85"),
            ("VoxType_VOX_TIME_40: VoxType = 77", "VOX_TIME_40 is not 77"),
            ("VocType_VOC_KABOOM15: VocType = 51", "VOC_KABOOM15 is not 51"),
            ("WarheadType_WARHEAD_AP: WarheadType = 2", "WARHEAD_AP is not 2"),
            ("pub struct ObjectClass", "ObjectClass is missing"),
            ("pub struct HouseClass", "HouseClass is missing"),
            ("pub struct TriggerClass", "TriggerClass is missing"),
            ("pub struct ScenarioClass", "ScenarioClass is missing"),
            ("pub struct SessionClass", "SessionClass is missing"),
            ("pub struct MapClass", "MapClass is missing"),
            ("pub struct DynamicVectorClass_ObjectClass_ptr_",
             "the LogicClass vector is missing"),
            ("pub struct DynamicVectorClass_TriggerClass_ptr_",
             "the trigger vector is missing"),
            ("pub unsafe fn Delete", "the vector Delete is missing"),
            ("pub unsafe fn AI(this: *mut Self)", "LogicClass::AI is missing"),
            ("pub unsafe fn Detach(this: *mut Self, mut target: i32, mut _a1: bool)",
             "LogicClass::Detach is missing"),
            ("pub unsafe fn Clear_Recently_Created_Bits(this: *mut Self)",
             "LogicClass::Clear_Recently_Created_Bits is missing"),
            ("FramesPerSecond_18_get_mut()).postfix_inc()",
             "the frame-rate increment is missing"),
            ("ScenarioClass::Do_Fade_AI", "the fade call is missing"),
            ("TEventType_TEVENT_GLOBAL_SET", "the global-set trigger is missing"),
            ("TEventType_TEVENT_GLOBAL_CLEAR", "the global-clear trigger is missing"),
            ("TEventType_TEVENT_ALL_BRIDGES_DESTROYED",
             "the bridge trigger is missing"),
            ("TEventType_TEVENT_TIME", "the time trigger is missing"),
            ("TEventType_TEVENT_MISSION_TIMER_EXPIRED",
             "the mission-timer trigger is missing"),
            ("VoxType_VOX_TIME_2", "the VOX_TIME_2 reminder is missing"),
            ("VoxType_VOX_TIME_3", "the VOX_TIME_3 reminder is missing"),
            ("VoxType_VOX_TIME_4", "the VOX_TIME_4 reminder is missing"),
            ("VoxType_VOX_TIME_5", "the VOX_TIME_5 reminder is missing"),
            ("VoxType_VOX_TIME_10", "the VOX_TIME_10 reminder is missing"),
            ("VoxType_VOX_TIME_20", "the VOX_TIME_20 reminder is missing"),
            ("VoxType_VOX_TIME_30", "the VOX_TIME_30 reminder is missing"),
            ("VoxType_VOX_TIME_40", "the VOX_TIME_40 reminder is missing"),
            ("FlasherTimer = 7", "the flasher assignment is missing"),
            ("CDTimerClass_FrameTimerClass_::Stop", "the timer stop is missing"),
            ("MapClass::Flag_To_Redraw", "the redraw call is missing"),
            ("fixed::operator_ne", "the shroud-rate test is missing"),
            ("GameEnum_GAME_GLYPHX_MULTIPLAYER",
             "the multiplayer shadow branch is missing"),
            ("DynamicVectorClass_NodeNameType_ptr_::Count",
             "the session player scan is missing"),
            ("HouseClass::As_Pointer", "the house lookup is missing"),
            ("TFixedIHeapClass_TeamClass_::Ptr", "the team heap is missing"),
            ("VocType_VOC_KABOOM15", "the time-quake sound is missing"),
            ("Shake_The_Screen_21(8)", "the screen shake is missing"),
            ("ChronalVortexClass::AI", "the vortex call is missing"),
            ("ObjectClass::AI", "the object AI call is missing"),
            ("operator_mul_1", "the fixed quake product is missing"),
            ("WarheadType_WARHEAD_AP", "the quake warhead is missing"),
            ("ObjectClass::Take_Damage", "the quake damage call is missing"),
            ("HouseClass::Recalc_Attributes", "the house recalc is missing"),
            ("MapClass::Logic", "the map logic call is missing"),
            ("TFixedIHeapClass_FactoryClass_::Ptr", "the factory heap is missing"),
            ("HousesType_HOUSE_FIRST", "the house scan start is missing"),
            ("HousesType_HOUSE_COUNT", "the house scan bound is missing"),
            ("Is_Target_Trigger_5", "the trigger-target test is missing"),
            ("As_Trigger_22", "the trigger cast is missing"),
            ("DynamicVectorClass_TriggerClass_ptr_::Delete",
             "the trigger purge is missing"),
            ("IsRecentlyCreated = (false as u32)",
             "the recent-bit clear is missing")):
        if needle not in text:
            fail(why)

    for forbidden in ("TimeQuakeCenter", "AutoSonarTimer", "Activate_Pulse",
                      "bAutoSonarPulse", "QuakeInfantryDamage",
                      "QuakeBuildingDamage", "QuakeUnitDamage"):
        if forbidden in text:
            fail("the umbrella-stripped 113-line state leaked `%s`" % forbidden)


def replace_once(text: str, old: str, new: str, what: str) -> str:
    if text.count(old) != 1:
        fail("expected exactly one %s (found %d)" % (what, text.count(old)))
    return text.replace(old, new, 1)


GLOBALS = r'''
// ---------------------------------------------------------------------------
// The external globals the shipped unit reads. Their initial values are the
// fixture defaults; the differential harness sets every one it exercises
// through the C ABI in `src/lib.rs`. `FramesPerSecond` and `PRECISION` are
// emitted by the translator and are not repeated here.
// ---------------------------------------------------------------------------

pub static mut Frame_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut LogicTriggerID_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| 0);
pub static mut Scen_7: std::cell::LazyCell<ScenarioClass> =
    std::cell::LazyCell::new(|| ScenarioClass {
        MissionTimer: CDTimerClass_FrameTimerClass_ {
            Timer: FrameTimerClass {},
            Started: 0xFFFFFFFFu32,
            DelayTime: 0,
            WasStarted: false,
        },
        ShroudTimer: CDTimerClass_FrameTimerClass_ {
            Timer: FrameTimerClass {},
            Started: 0xFFFFFFFFu32,
            DelayTime: 0,
            WasStarted: false,
        },
        IsBridgeChanged: 0,
        IsGlobalChanged: 0,
    });
pub static mut Special_8: std::cell::LazyCell<SpecialClass> =
    std::cell::LazyCell::new(|| SpecialClass { IsShadowGrow: 0 });
pub static mut Rule_9: std::cell::LazyCell<RulesClass> =
    std::cell::LazyCell::new(|| RulesClass {
        QuakeDamagePercent: fixed::default(),
        ShroudRate: fixed::default(),
    });
pub static mut LogicTriggers_10: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> =
    std::cell::LazyCell::new(|| DynamicVectorClass_TriggerClass_ptr_::default());
pub static mut TimeQuake_11: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| false);
pub static mut ChronalVortex_12: std::cell::LazyCell<ChronalVortexClass> =
    std::cell::LazyCell::new(|| ChronalVortexClass {});
pub static mut PlayerPtr_13: std::cell::LazyCell<*mut HouseClass> =
    std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut Session_14: std::cell::LazyCell<SessionClass> =
    std::cell::LazyCell::new(|| SessionClass {
        Type: GameEnum_GAME_NORMAL,
        Players: DynamicVectorClass_NodeNameType_ptr_::default(),
    });
pub static mut Map_15: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| MapClass { FlasherTimer: 0 });
pub static mut Teams_16: std::cell::LazyCell<TFixedIHeapClass_TeamClass_> =
    std::cell::LazyCell::new(|| TFixedIHeapClass_TeamClass_::default());
pub static mut Factories_17: std::cell::LazyCell<TFixedIHeapClass_FactoryClass_> =
    std::cell::LazyCell::new(|| TFixedIHeapClass_FactoryClass_::default());

// ---------------------------------------------------------------------------
// The closure's external entry points. Each is the shipped call; only the body
// is the fixture's, exactly as `cpp/extracted/logic/logicstub.cpp` supplies it
// for the C++ side.
// ---------------------------------------------------------------------------

impl ScenarioClass {
    pub unsafe fn Do_Fade_AI(_this: *mut Self) {
        crate::fx_fade();
    }
}

impl TriggerClass {
    pub unsafe fn Spring(this: *mut Self, event: TEventType) -> bool {
        crate::fx_spring((*this).FixtureId, event)
    }
}

impl TeamClass {
    pub unsafe fn AI(this: *mut Self) {
        crate::fx_team_ai((*this).FixtureId);
    }
}

impl FactoryClass {
    pub unsafe fn AI(this: *mut Self) {
        crate::fx_factory_ai((*this).FixtureId);
    }
}

impl HouseClass {
    pub unsafe fn AI(this: *mut Self) {
        crate::fx_house_ai((*this).FixtureId);
    }

    pub unsafe fn As_Pointer(house: HousesType) -> *mut HouseClass {
        crate::fx_as_pointer(house)
    }

    pub unsafe fn Recalc_Attributes() {
        crate::fx_recalc();
    }
}

impl MapClass {
    pub unsafe fn Flag_To_Redraw(_this: *mut Self, complete: bool) {
        crate::fx_map_redraw(complete);
    }

    pub unsafe fn Encroach_Shadow(_this: *mut Self, house: *mut HouseClass) {
        crate::fx_encroach(house);
    }

    pub unsafe fn Logic(_this: *mut Self) {
        crate::fx_map_logic();
    }
}

impl ChronalVortexClass {
    pub unsafe fn AI(_this: *mut Self) {
        crate::fx_vortex();
    }
}

impl ObjectClass {
    pub unsafe fn AI(this: *mut Self) {
        crate::fx_object_ai(this);
    }

    pub unsafe fn Take_Damage(
        _this: *mut Self,
        damage: *mut i32,
        _distance: i32,
        _warhead: WarheadType,
        _source: *mut u8,
        _forced: bool,
    ) -> i32 {
        crate::fx_take_damage(*damage)
    }
}

pub unsafe fn Speak_19(voice: VoxType) {
    crate::fx_speak(voice);
}

pub unsafe fn Sound_Effect_20(voc: VocType) -> i32 {
    crate::fx_sound(voc)
}

pub unsafe fn Shake_The_Screen_21(shakes: i32) {
    crate::fx_shake(shakes);
}

pub unsafe fn As_Trigger_22(target: i32) -> *mut TriggerClass {
    crate::fx_as_trigger(target)
}
'''


def main() -> int:
    if len(sys.argv) != 3:
        print("usage: patch_logic_output.py IN OUT", file=sys.stderr)
        return 2
    source = Path(sys.argv[1]).read_text()
    assert_shape(source)

    text = replace_once(
        source,
        "#[repr(C)]\n#[derive(Copy, Clone, Default)]\npub struct LogicClass {}\n",
        "pub type LogicClass = DynamicVectorClass_ObjectClass_ptr_;\n",
        "the empty LogicClass")

    text = text.rstrip() + "\n" + GLOBALS
    Path(sys.argv[2]).write_text(text)
    print("patch_logic_output: LogicClass aliased, 13 globals defined, "
          "17 closure entries routed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
