//! `ScenarioClass` -- `REDALERT/SCENARIO.CPP` / `SCENARIO.H`, translated.
//!
//! Measured with `tools/measure_units.py --defines shipped`: **1713
//! own live lines**. The `*Class` set reaching the unit is
//! `ScenarioClass` itself plus 34 foreign classes; the closure stub
//! (`cpp/extracted/scenario/scenstub.h`) carries them as recorders
//! (typed INI getters, heaps, houses, triggers, map, palettes), so
//! the unit's own logic -- constructor defaults, `Set_Global_To`,
//! both `Set_Scenario_Name` overloads, `Disect_Scenario_Name`, the
//! fade AI, `Clip_Move`/`Clip_Scatter`, `Scan_Place_Object`, the INI
//! readers and the house assignment -- is the code under test.
//!
//! Shipped shape pinned here and in `cpp/harness/scenario_diff.cpp`:
//!
//! * The constructor (`SCENARIO.CPP:130-185`) sets both difficulties
//!   to `DIFF_NORMAL`, timers to 0 except `ShroudTimer` =
//!   `TICKS_PER_MINUTE * Rule.ShroudRate`, `Scenario` 1,
//!   `THEATER_TEMPERATE`, every movie `VQ_NONE`, `THEME_NONE`,
//!   `HOUSE_GREECE`, zeroed carry-over fields, every `:1` bitflag
//!   false, waypoints to -1, empty name/description/briefing, and
//!   zeroed global flags and views. `tools/patch_scenario_output.py`
//!   restores the constructor the normaliser dropped.
//! * `Set_Global_To` bounds-checks against the 30 global flags,
//!   returns the previous value (false out of range), and on change
//!   sets `IsGlobalChanged` and resets dependent trigger events.
//! * `Set_Scenario_Name(int, ...)` spells `SC%c%02d%c%c.INI` from
//!   the house prefix chars (Spain `S`, Greece `G`, USSR `U`, JP
//!   `J`, multiplayer `M`, per `HDATA.CPP`), `E`/`W` direction and
//!   `A`..`D` variation; the string overload copies the name and
//!   parses the two digits at offset 3 into `Scenario`.
//! * `Disect_Scenario_Name` is the inverse parse (player by prefix
//!   char with Greece default, direction by `name[5]`, variation
//!   from `name[6]`).
//! * `Clip_Move`/`Clip_Scatter` clip to the map rectangle
//!   (`MapCellX/Y` + width/height); `Scan_Place_Object` tries the
//!   centre cell, then rings at distances 1..31.
//!
//! The generated globals initialise to zeroed storage, so the init
//! entry points run `__cpp2rust_init_globals` and stamp the stub
//! `MapClass` constructor values (128x128 at origin) the C++ side
//! gets from its static constructor.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
    impl std::clone::Clone for fixed {
        fn clone(&self) -> Self {
            unsafe { std::ptr::read(self) }
        }
    }
    impl std::marker::Copy for fixed {}
    impl std::cmp::PartialEq for fixed {
        fn eq(&self, other: &Self) -> bool {
            unsafe { (*self).Data.Raw == (*other).Data.Raw }
        }
    }
    impl std::cmp::Eq for fixed {}
    impl std::cmp::PartialOrd for fixed {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            unsafe { (*self).Data.Raw.partial_cmp(&(*other).Data.Raw) }
        }
    }
    impl std::cmp::Ord for fixed {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            unsafe { (*self).Data.Raw.cmp(&(*other).Data.Raw) }
        }
    }
}

pub use generated::*;
use std::ffi::{c_char, c_void};

static INIT_ONCE: std::sync::Once = std::sync::Once::new();

fn init() {
    INIT_ONCE.call_once(|| unsafe {
        generated::__cpp2rust_init_globals();
        let rule = generated::Rule_43_get_mut();
        fixed::construct_1(&raw mut rule.ShroudRate, 4);
        let map = generated::Map_117_get_mut();
        map.MapCellX = 0;
        map.MapCellY = 0;
        map.MapCellWidth = 128;
        map.MapCellHeight = 128;
    });
}

/// Construct a heap `ScenarioClass` (shipped constructor, above).
pub fn create_scenario() -> *mut ScenarioClass {
    init();
    let mut boxed: Box<ScenarioClass> = unsafe { Box::new(std::mem::zeroed()) };
    unsafe { ScenarioClass::construct(&mut *boxed) };
    Box::into_raw(boxed)
}

/// Destroy a heap `ScenarioClass`.
pub fn destroy_scenario(s: *mut ScenarioClass) {
    if !s.is_null() {
        unsafe { drop(Box::from_raw(s)) };
    }
}

/// Construct a heap recorder `ObjectClass` for `Scan_Place_Object`.
pub fn create_object() -> *mut ObjectClass {
    init();
    let boxed: Box<ObjectClass> = unsafe { Box::new(std::mem::zeroed()) };
    Box::into_raw(boxed)
}

/// Destroy a heap recorder `ObjectClass`.
pub fn destroy_object(o: *mut ObjectClass) {
    if !o.is_null() {
        unsafe { drop(Box::from_raw(o)) };
    }
}

/// Snapshot of the fields the harness compares, in fixed order.
pub fn scenario_snapshot(s: *const ScenarioClass, out: &mut [i64]) -> usize {
    let mut n = 0usize;
    macro_rules! put {
        ($v:expr) => {
            if n < out.len() {
                out[n] = $v;
            }
            n += 1;
        };
    }
    unsafe {
        put!((*s).Difficulty as i64);
        put!((*s).CDifficulty as i64);
        put!((*s).Timer.Value as i64);
        put!((*s).MissionTimer.Value as i64);
        put!((*s).ShroudTimer.Value as i64);
        put!((*s).Scenario as i64);
        put!((*s).Theater as i64);
        put!((*s).IntroMovie as i64);
        put!((*s).BriefMovie as i64);
        put!((*s).WinMovie as i64);
        put!((*s).WinMovie2 as i64);
        put!((*s).WinMovie3 as i64);
        put!((*s).WinMovie4 as i64);
        put!((*s).LoseMovie as i64);
        put!((*s).ActionMovie as i64);
        put!((*s).TransitTheme as i64);
        put!((*s).PlayerHouse as i64);
        put!((*s).CarryOverPercent.Data.Raw as i64);
        put!((*s).CarryOverMoney as i64);
        put!((*s).CarryOverCap as i64);
        put!((*s).Percent as i64);
        put!((*s).BridgeCount as i64);
        put!((*s).CarryOverTimer as i64);
        put!((*s).IsBridgeChanged as i64);
        put!((*s).IsGlobalChanged as i64);
        put!((*s).IsToCarryOver as i64);
        put!((*s).IsToInherit as i64);
        put!((*s).IsTanyaEvac as i64);
        put!((*s).IsFadingBW as i64);
        put!((*s).IsFadingColor as i64);
        put!((*s).IsEndOfGame as i64);
        put!((*s).IsInheritTimer as i64);
        put!((*s).IsNoSpyPlane as i64);
        put!((*s).IsSkipScore as i64);
        put!((*s).IsOneTimeOnly as i64);
        put!((*s).IsNoMapSel as i64);
        put!((*s).IsTruckCrate as i64);
        put!((*s).IsMoneyTiberium as i64);
        put!((*s).FadeTimer.Value as i64);
        for w in (*s).Waypoint.iter() {
            put!(*w as i64);
        }
        for f in (*s).GlobalFlags.iter() {
            put!(*f as i64);
        }
        for v in (*s).Views.iter() {
            put!(*v as i64);
        }
        put!((*s).Description[0] as i64);
        put!((*s).ScenarioName[0] as i64);
        put!((*s).BriefingText[0] as i64);
    }
    n
}

// --- C ABI ------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_scenario_create() -> *mut c_void {
    create_scenario() as *mut c_void
}

#[no_mangle]
pub extern "C" fn cnc_scenario_destroy(s: *mut c_void) {
    destroy_scenario(s as *mut ScenarioClass);
}

#[no_mangle]
pub extern "C" fn cnc_scenario_snapshot(s: *const c_void, out: *mut i64, len: i32) -> i32 {
    if s.is_null() || out.is_null() || len < 0 {
        return 0;
    }
    let slice = unsafe { std::slice::from_raw_parts_mut(out, len as usize) };
    scenario_snapshot(s as *const ScenarioClass, slice) as i32
}

#[no_mangle]
pub extern "C" fn cnc_scenario_set_global(s: *mut c_void, global: i32, value: bool) -> bool {
    if s.is_null() {
        return false;
    }
    init();
    unsafe { ScenarioClass::Set_Global_To(s as *mut ScenarioClass, global, value) }
}

#[no_mangle]
pub extern "C" fn cnc_scenario_do_bw_fade(s: *mut c_void) {
    if s.is_null() {
        return;
    }
    init();
    unsafe { ScenarioClass::Do_BW_Fade(s as *mut ScenarioClass) };
}

#[no_mangle]
pub extern "C" fn cnc_scenario_do_fade_ai(s: *mut c_void) {
    if s.is_null() {
        return;
    }
    init();
    unsafe { ScenarioClass::Do_Fade_AI(s as *mut ScenarioClass) };
}

#[no_mangle]
pub extern "C" fn cnc_scenario_set_name_int(
    s: *mut c_void,
    scenario: i32,
    player: i32,
    dir: i32,
    var: i32,
) {
    if s.is_null() {
        return;
    }
    init();
    unsafe {
        ScenarioClass::Set_Scenario_Name_2(
            s as *mut ScenarioClass,
            scenario,
            player as ScenarioPlayerEnum,
            dir as ScenarioDirEnum,
            var as ScenarioVarEnum,
        )
    };
}

#[no_mangle]
pub extern "C" fn cnc_scenario_set_name_str(s: *mut c_void, name: *const c_char) {
    if s.is_null() {
        return;
    }
    init();
    unsafe { ScenarioClass::Set_Scenario_Name_3(s as *mut ScenarioClass, name) };
}

#[no_mangle]
pub extern "C" fn cnc_scenario_get_name(s: *const c_void, buf: *mut c_char, len: i32) -> i32 {
    if s.is_null() || buf.is_null() || len <= 0 {
        return 0;
    }
    unsafe {
        let src = (*(s as *const ScenarioClass)).ScenarioName.as_ptr();
        let mut i = 0;
        while i < len - 1 && *src.add(i as usize) != 0 {
            *buf.add(i as usize) = *src.add(i as usize);
            i += 1;
        }
        *buf.add(i as usize) = 0;
        i
    }
}

#[no_mangle]
pub extern "C" fn cnc_scenario_get_scenario(s: *const c_void) -> i32 {
    if s.is_null() {
        0
    } else {
        unsafe { (*(s as *const ScenarioClass)).Scenario }
    }
}

#[no_mangle]
pub extern "C" fn cnc_scenario_disect(
    name: *const c_char,
    scenario: *mut i32,
    player: *mut i32,
    dir: *mut i32,
    var: *mut i32,
) {
    if scenario.is_null() {
        return;
    }
    init();
    unsafe {
        let (mut p, mut d, mut v): (ScenarioPlayerEnum, ScenarioDirEnum, ScenarioVarEnum) =
            (0, 0, 0);
        Disect_Scenario_Name_179(name, scenario, &raw mut p, &raw mut d, &raw mut v);
        if !player.is_null() {
            *player = p as i32;
        }
        if !dir.is_null() {
            *dir = d as i32;
        }
        if !var.is_null() {
            *var = v as i32;
        }
    }
}

#[no_mangle]
pub extern "C" fn cnc_scenario_clip_move(cell: i16, facing: i32, dist: i32) -> i16 {
    init();
    unsafe { Clip_Move_178(cell, facing as FacingType, dist) }
}

#[no_mangle]
pub extern "C" fn cnc_scenario_clip_scatter(cell: i16, maxdist: i32) -> i16 {
    init();
    unsafe { Clip_Scatter_177(cell, maxdist) }
}

#[no_mangle]
pub extern "C" fn cnc_scenario_set_difficulty(difficulty: i32) {
    init();
    unsafe { Set_Scenario_Difficulty_151(difficulty) };
}

#[no_mangle]
pub extern "C" fn cnc_scenario_new_object() -> *mut c_void {
    create_object() as *mut c_void
}

#[no_mangle]
pub extern "C" fn cnc_scenario_destroy_object(o: *mut c_void) {
    destroy_object(o as *mut ObjectClass);
}

#[no_mangle]
pub extern "C" fn cnc_scenario_scan_place_object(o: *mut c_void, cell: i16) -> i32 {
    if o.is_null() {
        return 0;
    }
    init();
    unsafe { Scan_Place_Object_176(o as *mut ObjectClass, cell) }
}

/// Recorder snapshot for a stub object: unlimbo call count, last coord.
#[no_mangle]
pub extern "C" fn cnc_scenario_object_get(o: *const c_void, which: i32) -> i64 {
    if o.is_null() {
        return 0;
    }
    unsafe {
        let obj = &*(o as *const ObjectClass);
        match which {
            1 => obj.CNC_UnlimboCalls as i64,
            2 => obj.CNC_LastUnlimboCoord as i64,
            _ => 0,
        }
    }
}

/// Recorder snapshot for the stub player house: last handicap assigned.
#[no_mangle]
pub extern "C" fn cnc_scenario_player_handicap() -> i32 {
    init();
    unsafe {
        match generated::PlayerPtr_88_get() {
            p if p.is_null() => -999,
            p => (**p).LastHandicap,
        }
    }
}

/// Point the generated `PlayerPtr` at a fresh stub house (harness setup).
#[no_mangle]
pub extern "C" fn cnc_scenario_set_player() {
    init();
    unsafe {
        let boxed: Box<HouseClass> = Box::new(std::mem::zeroed());
        let raw = Box::leak(boxed);
        (*raw).LastHandicap = -1;
        *generated::PlayerPtr_88_get_mut() = raw;
    }
}

#[no_mangle]
pub extern "C" fn cnc_scenario_build_tech(index: i32) -> i32 {
    init();
    unsafe { _build_tech_41_get()[index as usize] }
}

/// Set `FadeTimer` directly (harness drives the fade state machine).
#[no_mangle]
pub extern "C" fn cnc_scenario_set_fade_timer(s: *mut c_void, value: i32) {
    if s.is_null() {
        return;
    }
    init();
    unsafe {
        CDTimerClass_FrameTimerClass_::operator_assign_3(
            &raw mut (*(s as *mut ScenarioClass)).FadeTimer,
            value,
        );
    }
}
