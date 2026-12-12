//! `Debug_Key` and `Self_Regulate` from `TIBERIANDAWN/DEBUG.CPP`.
//!
//! The Tiberian Dawn `DEBUG.CPP` is live in the shipped build for one
//! reason: `TIBERIANDAWN/DEFINES.H:88` defines `CHEAT_KEYS`
//! unconditionally, and the whole file sits under `#ifdef CHEAT_KEYS`.
//! The Red Alert copy is the opposite -- its `DEFINES.H` defines
//! `CHEAT_KEYS` only under `INTERNAL_VERSION`/`PLAYTEST_VERSION`, neither
//! of which the shipped build defines, so the RA unit measures 0 own live
//! lines and is compiled out (`cnc_debug` stays a scaffold). Measured
//! with `tools/measure_units.py`: this unit is 240 own live lines.
//!
//! Both functions are pure side effects on game globals: `Debug_Key` is
//! the keyboard cheat switch (toggle debug flags, spawn aircraft at the
//! mouse, nuke pieces, map-cell save/restore, mono-page toggle, delete /
//! damage the selected object, sight/fire-range circles), and
//! `Self_Regulate` refreshes the monochrome debug page once per
//! `TIMER_SECOND`. The `#ifdef NEVER` blocks and the `#if (0)` screenshot
//! block never reach the translation unit.
//!
//! The closure is therefore a recorder stub (`debugtdstub.h`), the same
//! shape as `cnc_rules`: the globals the live lines reach plus stand-ins
//! for the classes they touch, with counters where the shipped code has
//! behaviour. `tools/prepare_debug_td.py` proves the `NEVER` names never
//! reach the preprocessed output, and `tools/patch_debug_td_output.py`
//! asserts the shipped key codes and enum values the switch dispatches
//! on (`KN_DELETE`=4142, `HOUSE_GOOD`=0 in TD, `WEAPON_COUNT`=25,
//! `TIMER_SECOND`=60).
//!
//! Two recorder notes. `new AircraftClass`/`new AnimClass` leak on both
//! sides (the game leaks them too; cpp2rust emits `Box::leak`), so the
//! stub constructors record into globals to make those cases observable.
//! And `delete CurrentObject[0]` / `delete Teams.Ptr(0)` free the object
//! on both sides -- the Rust pools below are `Box` allocations for
//! exactly that reason; the observable effect both sides share is
//! `Map.Recalc`.
//!
//! Function-local statics (`map_x`.. in `Debug_Key`, the countdown timer
//! and `_lastobject` in `Self_Regulate`) are *not* reset by
//! [`stub_reset`]: the C++ side cannot reset them either, so the
//! differential harness orders its cases around them (the map-cell case
//! runs save+restore pairs, `Self_Regulate` runs once, last).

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
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::AircraftClass;
pub use generated::AnimClass;
pub use generated::BuildingClass;
pub use generated::GraphicBufferClass;
pub use generated::HouseClass;
pub use generated::HouseTypeClass;
pub use generated::LogicClass;
pub use generated::MapClass;
pub use generated::MonoClass;
pub use generated::ObjectClass;
pub use generated::SelectedObjectsClass;
pub use generated::TeamClass;
pub use generated::TechnoTypeClass;
pub use generated::WeaponTypeClass;

pub use generated::AircraftType;
pub use generated::AircraftType_AIRCRAFT_HELICOPTER as AIRCRAFT_HELICOPTER;
pub use generated::AircraftType_AIRCRAFT_NONE as AIRCRAFT_NONE;
pub use generated::AircraftType_AIRCRAFT_ORCA as AIRCRAFT_ORCA;
pub use generated::AircraftType_AIRCRAFT_TRANSPORT as AIRCRAFT_TRANSPORT;
pub use generated::AnimType;
pub use generated::AnimType_ANIM_ART_EXP1 as ANIM_ART_EXP1;
pub use generated::AnimType_ANIM_NONE as ANIM_NONE;
pub use generated::DebugTdColor_DEBUGTD_RED as RED;
pub use generated::DebugTdColor_DEBUGTD_WHITE as WHITE;
pub use generated::DirType;
pub use generated::DirType_DIR_N as DIR_N;
pub use generated::GameType;
pub use generated::GameType_GAME_NORMAL as GAME_NORMAL;
pub use generated::HousesType;
pub use generated::HousesType_HOUSE_BAD as HOUSE_BAD;
pub use generated::HousesType_HOUSE_GOOD as HOUSE_GOOD;
pub use generated::HousesType_HOUSE_NONE as HOUSE_NONE;
pub use generated::KeyNumType_KN_ALT_BIT as KN_ALT_BIT;
pub use generated::KeyNumType_KN_B as KN_B;
pub use generated::KeyNumType_KN_BUTTON as KN_BUTTON;
pub use generated::KeyNumType_KN_C as KN_C;
pub use generated::KeyNumType_KN_CTRL_BIT as KN_CTRL_BIT;
pub use generated::KeyNumType_KN_D as KN_D;
pub use generated::KeyNumType_KN_DELETE as KN_DELETE;
pub use generated::KeyNumType_KN_F as KN_F;
pub use generated::KeyNumType_KN_F3 as KN_F3;
pub use generated::KeyNumType_KN_F4 as KN_F4;
pub use generated::KeyNumType_KN_F7 as KN_F7;
pub use generated::KeyNumType_KN_GRAVE as KN_GRAVE;
pub use generated::KeyNumType_KN_INSERT as KN_INSERT;
pub use generated::KeyNumType_KN_K as KN_K;
pub use generated::KeyNumType_KN_L as KN_L;
pub use generated::KeyNumType_KN_M as KN_M;
pub use generated::KeyNumType_KN_O as KN_O;
pub use generated::KeyNumType_KN_P as KN_P;
pub use generated::KeyNumType_KN_R as KN_R;
pub use generated::KeyNumType_KN_SHIFT_BIT as KN_SHIFT_BIT;
pub use generated::KeyNumType_KN_T as KN_T;
pub use generated::KeyNumType_KN_W as KN_W;
pub use generated::KeyNumType_KN_Z as KN_Z;
pub use generated::WarheadType;
pub use generated::WarheadType_WARHEAD_HE as WARHEAD_HE;
pub use generated::WarheadType_WARHEAD_NONE as WARHEAD_NONE;
pub use generated::WarheadType_WARHEAD_SA as WARHEAD_SA;
pub use generated::WeaponType;
pub use generated::WeaponType_WEAPON_NONE as WEAPON_NONE;
pub use generated::WeaponType_WEAPON_RIFLE as WEAPON_RIFLE;

/// `Debug_Key`: the shipped cheat-key switch.
pub fn debug_key(input: u32) {
    unsafe { generated::Debug_Key_65(input) };
}

/// `Self_Regulate`: the once-per-second monochrome page refresh.
pub fn self_regulate() {
    unsafe { generated::Self_Regulate_70() };
}

unsafe fn box_zeroed<T>() -> *mut T {
    Box::leak(Box::new(std::mem::zeroed()))
}

/// Zero a fresh `ObjectClass` box the way the stub constructor does
/// (zeroed memory alone would leave `Primary` at `WEAPON_RIFLE`).
unsafe fn new_object() -> *mut ObjectClass {
    let p = box_zeroed::<ObjectClass>();
    (*p).Type.Primary = WEAPON_NONE;
    (*p).Type.LastHouse = HOUSE_NONE;
    (*p).LastWarhead = WARHEAD_NONE;
    (*p).OwnerHouse = HOUSE_NONE;
    p
}

/// Reset every recorder global and pool to its initial state. Function-
/// local statics are deliberately left alone (see the crate docs).
pub fn stub_reset() {
    unsafe {
        *generated::Debug_Flag_41_get_mut() = false;
        *generated::Debug_Cheat_42_get_mut() = false;
        *generated::Debug_Find_Path_43_get_mut() = false;
        *generated::Debug_Icon_44_get_mut() = false;
        *generated::Debug_Unshroud_45_get_mut() = false;
        *generated::Debug_Instant_Build_46_get_mut() = false;
        *generated::ScreenRecording_47_get_mut() = false;
        *generated::NetMonoMode_48_get_mut() = 0;
        *generated::NewMonoMode_49_get_mut() = 0;
        *generated::MonoPage_50_get_mut() = 0;
        for m in generated::MonoArray_51_get_mut().iter_mut() {
            *m = std::mem::zeroed();
        }
        *generated::ScenarioInit_52_get_mut() = 0;
        *generated::PlayerPtr_53_get_mut() = std::ptr::null_mut();
        let map = generated::Map_54_get_mut();
        map.MapCellX = 0;
        map.MapCellY = 0;
        map.MapCellWidth = 0;
        map.MapCellHeight = 0;
        map.PendingObject = std::ptr::null_mut();
        map.PendingHouse = HOUSE_NONE;
        map.PendingObjectPtr = std::ptr::null_mut();
        map.RecalcCalls = 0;
        map.RedrawCalls = 0;
        map.LastRedrawArg = false;
        map.CursorPosCalls = 0;
        map.CursorShapeCalls = 0;
        map.LastCursorShape = 0;
        map.PixelCoord = 0;
        map.CoordPixelResult = true;
        map.PixelCalls = 0;
        map.CoordPixelCalls = 0;
        generated::CurrentObject_55_get_mut().ItemCount = 0;
        generated::Buildings_56_get_mut().ItemCount = 0;
        generated::Teams_57_get_mut().ItemCount = 0;
        generated::Logic_58_get_mut().DebugDumpCalls = 0;
        let seen = generated::SeenBuff_59_get_mut();
        seen.DrawLineCalls = 0;
        seen.LastX = 0;
        seen.LastY = 0;
        seen.LastX1 = 0;
        seen.LastY1 = 0;
        seen.LastColor = 0;
        *generated::LogicPage_60_get_mut() = std::ptr::null_mut();
        *generated::GameToPlay_61_get_mut() = GAME_NORMAL;
        for w in generated::Weapons_62_get_mut().iter_mut() {
            w.Range = 0;
        }
        *generated::StubMouseX_21_get_mut() = 0;
        *generated::StubMouseY_22_get_mut() = 0;
        *generated::StubSoundCalls_23_get_mut() = 0;
        *generated::StubExplosionCalls_24_get_mut() = 0;
        *generated::StubExplosionStrength_25_get_mut() = 0;
        *generated::StubExplosionCoord_26_get_mut() = 0;
        *generated::StubExplosionWarhead_27_get_mut() = WARHEAD_NONE;
        *generated::StubGdiEndingCalls_28_get_mut() = 0;
        *generated::StubHeapSize_29_get_mut() = 0;
        *generated::StubRamFree_30_get_mut() = 0;
        *generated::StubTotalRamFree_31_get_mut() = 0;
        *generated::StubSetLogicPageCalls_32_get_mut() = 0;
        *generated::StubAircraftConstructCalls_7_get_mut() = 0;
        *generated::StubLastAircraftType_8_get_mut() = AIRCRAFT_NONE;
        *generated::StubLastAircraftHouse_9_get_mut() = HOUSE_NONE;
        *generated::StubAircraftUnlimboCalls_10_get_mut() = 0;
        *generated::StubLastUnlimboCoord_11_get_mut() = 0;
        *generated::StubLastUnlimboDir_12_get_mut() = DIR_N;
        *generated::StubAnimCalls_13_get_mut() = 0;
        *generated::StubLastAnim_14_get_mut() = ANIM_NONE;
        *generated::StubLastAnimCoord_15_get_mut() = 0;
        *generated::Enabled_3_get_mut() = 0;
        *generated::EnableCalls_5_get_mut() = 0;
        *generated::DisableCalls_6_get_mut() = 0;
        for p in generated::PageUsage_4_get_mut().iter_mut() {
            *p = std::ptr::null_mut();
        }
        generated::PageUsage_4_get_mut()[0] = box_zeroed::<MonoClass>();
        *generated::AsPointerResult_0_get_mut() = std::ptr::null_mut();
        *generated::AsPointerCalls_1_get_mut() = 0;
        *generated::LastAsPointerHouse_2_get_mut() = HOUSE_NONE;
        *generated::ClearCalls_16_get_mut() = 0;
        *generated::CheckCalls_17_get_mut() = 0;
        *generated::GetCalls_18_get_mut() = 0;
        *generated::CheckResult_19_get_mut() = 0;
        *generated::GetResult_20_get_mut() = 0;
    }
}

pub fn stub_set_debug_flag(v: bool) {
    unsafe { *generated::Debug_Flag_41_get_mut() = v };
}
pub fn stub_debug_flag() -> bool {
    unsafe { *generated::Debug_Flag_41_get() }
}
pub fn stub_debug_cheat() -> bool {
    unsafe { *generated::Debug_Cheat_42_get() }
}
pub fn stub_debug_find_path() -> bool {
    unsafe { *generated::Debug_Find_Path_43_get() }
}
pub fn stub_debug_icon() -> bool {
    unsafe { *generated::Debug_Icon_44_get() }
}
pub fn stub_debug_unshroud() -> bool {
    unsafe { *generated::Debug_Unshroud_45_get() }
}
pub fn stub_debug_instant_build() -> bool {
    unsafe { *generated::Debug_Instant_Build_46_get() }
}
pub fn stub_screen_recording() -> bool {
    unsafe { *generated::ScreenRecording_47_get() }
}
pub fn stub_net_mono_mode() -> i32 {
    unsafe { *generated::NetMonoMode_48_get() }
}
pub fn stub_new_mono_mode() -> i32 {
    unsafe { *generated::NewMonoMode_49_get() }
}
pub fn stub_set_net_mono_mode(v: i32) {
    unsafe { *generated::NetMonoMode_48_get_mut() = v };
}
pub fn stub_set_scenario_init(v: i32) {
    unsafe { *generated::ScenarioInit_52_get_mut() = v };
}
pub fn stub_set_game_to_play(v: GameType) {
    unsafe { *generated::GameToPlay_61_get_mut() = v };
}
pub fn stub_set_mono_page(v: i32) {
    unsafe { *generated::MonoPage_50_get_mut() = v };
}
pub fn stub_set_mono_enabled(v: i32) {
    unsafe { *generated::Enabled_3_get_mut() = v };
}
pub fn stub_mono_enabled() -> i32 {
    unsafe { *generated::Enabled_3_get() }
}
pub fn stub_mono_enable_calls() -> i32 {
    unsafe { *generated::EnableCalls_5_get() }
}
pub fn stub_mono_disable_calls() -> i32 {
    unsafe { *generated::DisableCalls_6_get() }
}
pub fn stub_set_mouse(x: i32, y: i32) {
    unsafe {
        *generated::StubMouseX_21_get_mut() = x;
        *generated::StubMouseY_22_get_mut() = y;
    }
}
pub fn stub_set_keyboard_check_result(v: i32) {
    unsafe { *generated::CheckResult_19_get_mut() = v };
}
pub fn stub_keyboard_clear_calls() -> i32 {
    unsafe { *generated::ClearCalls_16_get() }
}
pub fn stub_keyboard_check_calls() -> i32 {
    unsafe { *generated::CheckCalls_17_get() }
}
pub fn stub_sound_calls() -> i32 {
    unsafe { *generated::StubSoundCalls_23_get() }
}
pub fn stub_set_heap(heap: i64, ram_free: i64, total_ram_free: i64) {
    unsafe {
        *generated::StubHeapSize_29_get_mut() = heap as i32;
        *generated::StubRamFree_30_get_mut() = ram_free as i32;
        *generated::StubTotalRamFree_31_get_mut() = total_ram_free as i32;
    }
}

/// Point `PlayerPtr` at a fresh recorder house whose type house is `house`.
pub fn stub_set_player(house: HousesType) {
    unsafe {
        let ty = box_zeroed::<HouseTypeClass>();
        (*ty).House = house;
        let h = box_zeroed::<HouseClass>();
        (*h).Class = ty;
        *generated::PlayerPtr_53_get_mut() = h;
    }
}
pub fn stub_player_nuke_pieces() -> i32 {
    unsafe {
        let p = *generated::PlayerPtr_53_get();
        if p.is_null() {
            0
        } else {
            (*p).NukePieces
        }
    }
}
pub fn stub_player_win_calls() -> i32 {
    unsafe {
        let p = *generated::PlayerPtr_53_get();
        if p.is_null() {
            0
        } else {
            (*p).WinCalls
        }
    }
}
pub fn stub_player_lose_calls() -> i32 {
    unsafe {
        let p = *generated::PlayerPtr_53_get();
        if p.is_null() {
            0
        } else {
            (*p).LoseCalls
        }
    }
}
pub fn stub_player_is_recalc_needed() -> bool {
    unsafe {
        let p = *generated::PlayerPtr_53_get();
        !p.is_null() && (*p).IsRecalcNeeded
    }
}

pub fn stub_set_map_cells(x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        let m = generated::Map_54_get_mut();
        m.MapCellX = x;
        m.MapCellY = y;
        m.MapCellWidth = w;
        m.MapCellHeight = h;
    }
}
pub fn stub_map_cells() -> (i32, i32, i32, i32) {
    unsafe {
        let m = generated::Map_54_get();
        (m.MapCellX, m.MapCellY, m.MapCellWidth, m.MapCellHeight)
    }
}
pub fn stub_set_map_pixel_coord(v: u32) {
    unsafe { generated::Map_54_get_mut().PixelCoord = v };
}
pub fn stub_set_map_coord_pixel_result(v: bool) {
    unsafe { generated::Map_54_get_mut().CoordPixelResult = v };
}
pub fn stub_map_recalc_calls() -> i32 {
    unsafe { generated::Map_54_get().RecalcCalls }
}
pub fn stub_map_redraw_calls() -> i32 {
    unsafe { generated::Map_54_get().RedrawCalls }
}
pub fn stub_map_cursor_pos_calls() -> i32 {
    unsafe { generated::Map_54_get().CursorPosCalls }
}
pub fn stub_map_cursor_shape_calls() -> i32 {
    unsafe { generated::Map_54_get().CursorShapeCalls }
}
pub fn stub_map_last_cursor_shape() -> i32 {
    unsafe { generated::Map_54_get().LastCursorShape }
}
pub fn stub_map_pending_object_is_null() -> bool {
    unsafe { generated::Map_54_get().PendingObject.is_null() }
}
pub fn stub_map_pending_house() -> HousesType {
    unsafe { generated::Map_54_get().PendingHouse }
}
pub fn stub_map_pending_ptr_is_null() -> bool {
    unsafe { generated::Map_54_get().PendingObjectPtr.is_null() }
}

/// Fill `CurrentObject` with `count` fresh recorder objects (Box-backed,
/// so the shipped `delete` frees them the way cpp2rust emits it).
pub fn stub_setup_current(count: i32) {
    unsafe {
        let cur = generated::CurrentObject_55_get_mut();
        let n = count.clamp(0, 16);
        for slot in cur.Items.iter_mut().take(n as usize) {
            *slot = new_object();
        }
        cur.ItemCount = n;
    }
}
pub fn stub_current_count() -> i32 {
    unsafe { generated::CurrentObject_55_get().ItemCount }
}
unsafe fn current_item(index: i32) -> *mut ObjectClass {
    let cur = generated::CurrentObject_55_get();
    if index < 0 || index >= cur.ItemCount {
        std::ptr::null_mut()
    } else {
        cur.Items[index as usize]
    }
}
pub fn stub_current_set_active(index: i32, v: bool) {
    unsafe {
        let p = current_item(index);
        if !p.is_null() {
            (*p).IsActive = v;
        }
    }
}
pub fn stub_current_set_techno(index: i32, v: bool) {
    unsafe {
        let p = current_item(index);
        if !p.is_null() {
            (*p).IsTechnoFlag = v;
        }
    }
}
pub fn stub_current_set_type(index: i32, sight: i32, primary: WeaponType) {
    unsafe {
        let p = current_item(index);
        if !p.is_null() {
            (*p).Type.SightRange = sight;
            (*p).Type.Primary = primary;
        }
    }
}
pub fn stub_current_set_center(index: i32, v: u32) {
    unsafe {
        let p = current_item(index);
        if !p.is_null() {
            (*p).Center = v;
        }
    }
}
pub fn stub_current_set_fire(index: i32, v: u32) {
    unsafe {
        let p = current_item(index);
        if !p.is_null() {
            (*p).Fire = v;
        }
    }
}
pub fn stub_current_set_owner(index: i32, v: HousesType) {
    unsafe {
        let p = current_item(index);
        if !p.is_null() {
            (*p).OwnerHouse = v;
        }
    }
}
/// Give item `index`'s type a `Create_One_Of` result (a fresh recorder
/// object) or null, matching the two `KN_INSERT` outcomes.
pub fn stub_current_set_create_result(index: i32, nonnull: bool) {
    unsafe {
        let p = current_item(index);
        if !p.is_null() {
            (*p).Type.CreateResult = if nonnull {
                new_object()
            } else {
                std::ptr::null_mut()
            };
        }
    }
}
pub fn stub_current_set_occupy(index: i32, v: i32) {
    unsafe {
        let p = current_item(index);
        if !p.is_null() {
            (*p).Type.OccupyValue = v;
        }
    }
}
pub fn stub_current_is_cloakable(index: i32) -> bool {
    unsafe {
        let p = current_item(index);
        !p.is_null() && (*p).IsCloakable
    }
}
pub fn stub_current_create_calls(index: i32) -> i32 {
    unsafe {
        let p = current_item(index);
        if p.is_null() {
            0
        } else {
            (*p).Type.CreateCalls
        }
    }
}
pub fn stub_current_occupy_calls(index: i32) -> i32 {
    unsafe {
        let p = current_item(index);
        if p.is_null() {
            0
        } else {
            (*p).Type.OccupyCalls
        }
    }
}
pub fn stub_current_take_damage_calls(index: i32) -> i32 {
    unsafe {
        let p = current_item(index);
        if p.is_null() {
            0
        } else {
            (*p).TakeDamageCalls
        }
    }
}
pub fn stub_current_last_damage(index: i32) -> i32 {
    unsafe {
        let p = current_item(index);
        if p.is_null() {
            0
        } else {
            (*p).LastDamage
        }
    }
}
pub fn stub_current_last_warhead(index: i32) -> WarheadType {
    unsafe {
        let p = current_item(index);
        if p.is_null() {
            WARHEAD_NONE
        } else {
            (*p).LastWarhead
        }
    }
}
pub fn stub_current_debug_dump_calls(index: i32) -> i32 {
    unsafe {
        let p = current_item(index);
        if p.is_null() {
            0
        } else {
            (*p).DebugDumpCalls
        }
    }
}
pub fn stub_set_as_pointer_result(nonnull: bool) {
    unsafe {
        *generated::AsPointerResult_0_get_mut() = if nonnull {
            // Create_One_Of reads house->Class->House, so the recorder
            // house needs a type class, not a bare zeroed box.
            let ty = box_zeroed::<HouseTypeClass>();
            (*ty).House = HOUSE_NONE;
            let h = box_zeroed::<HouseClass>();
            (*h).Class = ty;
            h
        } else {
            std::ptr::null_mut()
        };
    }
}
pub fn stub_as_pointer_calls() -> i32 {
    unsafe { *generated::AsPointerCalls_1_get() }
}
pub fn stub_last_as_pointer_house() -> HousesType {
    unsafe { *generated::LastAsPointerHouse_2_get() }
}

pub fn stub_setup_buildings(count: i32) {
    unsafe {
        let b = generated::Buildings_56_get_mut();
        let n = count.clamp(0, 64);
        for slot in b.Items.iter_mut().take(n as usize) {
            *slot = box_zeroed::<BuildingClass>();
        }
        b.ItemCount = n;
    }
}
pub fn stub_buildings_count() -> i32 {
    unsafe { generated::Buildings_56_get().ItemCount }
}
pub fn stub_building_update_calls(index: i32) -> i32 {
    unsafe {
        let b = generated::Buildings_56_get();
        if index < 0 || index >= b.ItemCount {
            0
        } else {
            (*b.Items[index as usize]).UpdateBuildablesCalls
        }
    }
}
pub fn stub_setup_teams(count: i32) {
    unsafe {
        let t = generated::Teams_57_get_mut();
        let n = count.clamp(0, 64);
        for slot in t.Items.iter_mut().take(n as usize) {
            *slot = box_zeroed::<TeamClass>();
        }
        t.ItemCount = n;
    }
}
pub fn stub_teams_count() -> i32 {
    unsafe { generated::Teams_57_get().ItemCount }
}
pub fn stub_set_weapon_range(index: i32, range: i32) {
    unsafe {
        let w = generated::Weapons_62_get_mut();
        if index >= 0 && (index as usize) < w.len() {
            w[index as usize].Range = range;
        }
    }
}

pub fn stub_aircraft_construct_calls() -> i32 {
    unsafe { *generated::StubAircraftConstructCalls_7_get() }
}
pub fn stub_last_aircraft_type() -> AircraftType {
    unsafe { *generated::StubLastAircraftType_8_get() }
}
pub fn stub_last_aircraft_house() -> HousesType {
    unsafe { *generated::StubLastAircraftHouse_9_get() }
}
pub fn stub_aircraft_unlimbo_calls() -> i32 {
    unsafe { *generated::StubAircraftUnlimboCalls_10_get() }
}
pub fn stub_last_unlimbo_coord() -> u32 {
    unsafe { *generated::StubLastUnlimboCoord_11_get() }
}
pub fn stub_last_unlimbo_dir() -> DirType {
    unsafe { *generated::StubLastUnlimboDir_12_get() }
}
pub fn stub_anim_calls() -> i32 {
    unsafe { *generated::StubAnimCalls_13_get() }
}
pub fn stub_last_anim() -> AnimType {
    unsafe { *generated::StubLastAnim_14_get() }
}
pub fn stub_last_anim_coord() -> u32 {
    unsafe { *generated::StubLastAnimCoord_15_get() }
}
pub fn stub_explosion_calls() -> i32 {
    unsafe { *generated::StubExplosionCalls_24_get() }
}
pub fn stub_explosion_strength() -> u32 {
    unsafe { *generated::StubExplosionStrength_25_get() }
}
pub fn stub_explosion_coord() -> u32 {
    unsafe { *generated::StubExplosionCoord_26_get() }
}
pub fn stub_explosion_warhead() -> WarheadType {
    unsafe { *generated::StubExplosionWarhead_27_get() }
}
pub fn stub_gdi_ending_calls() -> i32 {
    unsafe { *generated::StubGdiEndingCalls_28_get() }
}
pub fn stub_set_logic_page_calls() -> i32 {
    unsafe { *generated::StubSetLogicPageCalls_32_get() }
}
pub fn stub_logic_page_is_seenbuff() -> bool {
    unsafe {
        let lp = *generated::LogicPage_60_get();
        !lp.is_null() && std::ptr::eq(lp, generated::SeenBuff_59_get())
    }
}
pub fn stub_seenbuff_draw_line_calls() -> i32 {
    unsafe { generated::SeenBuff_59_get().DrawLineCalls }
}
pub fn stub_seenbuff_last_color() -> i32 {
    unsafe { generated::SeenBuff_59_get().LastColor }
}
pub fn stub_logic_debug_dump_calls() -> i32 {
    unsafe { generated::Logic_58_get().DebugDumpCalls }
}
pub fn stub_mono_array0_clear_calls() -> i32 {
    unsafe { generated::MonoArray_51_get()[0].ClearCalls }
}
pub fn stub_mono_array0_printf_calls() -> i32 {
    unsafe { generated::MonoArray_51_get()[0].PrintfCalls }
}
pub fn stub_mono_array0_cursor_calls() -> i32 {
    unsafe { generated::MonoArray_51_get()[0].CursorCalls }
}
pub fn stub_mono_array0_last_printf_a() -> i64 {
    unsafe { generated::MonoArray_51_get()[0].LastPrintfA as i64 }
}
pub fn stub_mono_array0_last_printf_b() -> i64 {
    unsafe { generated::MonoArray_51_get()[0].LastPrintfB as i64 }
}
pub fn stub_mono_array0_last_printf_c() -> i64 {
    unsafe { generated::MonoArray_51_get()[0].LastPrintfC as i64 }
}
pub fn stub_mono_array0_last_printf_d() -> i64 {
    unsafe { generated::MonoArray_51_get()[0].LastPrintfD as i64 }
}
pub fn stub_mono_current_last_attrib() -> i32 {
    unsafe {
        let p = generated::PageUsage_4_get()[0];
        if p.is_null() {
            0
        } else {
            (*p).LastAttrib
        }
    }
}
pub fn stub_mono_current_cursor_calls() -> i32 {
    unsafe {
        let p = generated::PageUsage_4_get()[0];
        if p.is_null() {
            0
        } else {
            (*p).CursorCalls
        }
    }
}
pub fn stub_mono_current_clear_calls() -> i32 {
    unsafe {
        let p = generated::PageUsage_4_get()[0];
        if p.is_null() {
            0
        } else {
            (*p).ClearCalls
        }
    }
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

#[no_mangle]
pub extern "C" fn cnc_debug_td_reset() {
    stub_reset();
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_debug_key(input: u32) {
    debug_key(input);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_self_regulate() {
    self_regulate();
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_debug_flag(v: i32) {
    stub_set_debug_flag(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_debug_flag() -> i32 {
    stub_debug_flag() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_debug_cheat() -> i32 {
    stub_debug_cheat() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_debug_find_path() -> i32 {
    stub_debug_find_path() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_debug_icon() -> i32 {
    stub_debug_icon() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_debug_unshroud() -> i32 {
    stub_debug_unshroud() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_debug_instant_build() -> i32 {
    stub_debug_instant_build() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_screen_recording() -> i32 {
    stub_screen_recording() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_net_mono_mode() -> i32 {
    stub_net_mono_mode()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_new_mono_mode() -> i32 {
    stub_new_mono_mode()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_net_mono_mode(v: i32) {
    stub_set_net_mono_mode(v);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_scenario_init(v: i32) {
    stub_set_scenario_init(v);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_game_to_play(v: i32) {
    stub_set_game_to_play(v as GameType);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_mono_page(v: i32) {
    stub_set_mono_page(v);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_mono_enabled(v: i32) {
    stub_set_mono_enabled(v);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_mono_enabled() -> i32 {
    stub_mono_enabled()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_mono_enable_calls() -> i32 {
    stub_mono_enable_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_mono_disable_calls() -> i32 {
    stub_mono_disable_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_mouse(x: i32, y: i32) {
    stub_set_mouse(x, y);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_keyboard_check_result(v: i32) {
    stub_set_keyboard_check_result(v);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_keyboard_clear_calls() -> i32 {
    stub_keyboard_clear_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_keyboard_check_calls() -> i32 {
    stub_keyboard_check_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_sound_calls() -> i32 {
    stub_sound_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_heap(heap: i64, ram_free: i64, total: i64) {
    stub_set_heap(heap, ram_free, total);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_player(house: i32) {
    stub_set_player(house as HousesType);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_player_nuke_pieces() -> i32 {
    stub_player_nuke_pieces()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_player_win_calls() -> i32 {
    stub_player_win_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_player_lose_calls() -> i32 {
    stub_player_lose_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_player_is_recalc_needed() -> i32 {
    stub_player_is_recalc_needed() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_map_cells(x: i32, y: i32, w: i32, h: i32) {
    stub_set_map_cells(x, y, w, h);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_map_cell_x() -> i32 {
    stub_map_cells().0
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_map_cell_y() -> i32 {
    stub_map_cells().1
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_map_cell_width() -> i32 {
    stub_map_cells().2
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_map_cell_height() -> i32 {
    stub_map_cells().3
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_map_pixel_coord(v: u32) {
    stub_set_map_pixel_coord(v);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_map_coord_pixel_result(v: i32) {
    stub_set_map_coord_pixel_result(v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_map_recalc_calls() -> i32 {
    stub_map_recalc_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_map_redraw_calls() -> i32 {
    stub_map_redraw_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_map_cursor_pos_calls() -> i32 {
    stub_map_cursor_pos_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_map_cursor_shape_calls() -> i32 {
    stub_map_cursor_shape_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_map_last_cursor_shape() -> i32 {
    stub_map_last_cursor_shape()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_map_pending_object_is_null() -> i32 {
    stub_map_pending_object_is_null() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_map_pending_house() -> i32 {
    stub_map_pending_house() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_map_pending_ptr_is_null() -> i32 {
    stub_map_pending_ptr_is_null() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_setup_current(count: i32) {
    stub_setup_current(count);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_count() -> i32 {
    stub_current_count()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_set_active(index: i32, v: i32) {
    stub_current_set_active(index, v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_set_techno(index: i32, v: i32) {
    stub_current_set_techno(index, v != 0);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_set_type(index: i32, sight: i32, primary: i32) {
    stub_current_set_type(index, sight, primary as WeaponType);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_set_center(index: i32, v: u32) {
    stub_current_set_center(index, v);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_set_fire(index: i32, v: u32) {
    stub_current_set_fire(index, v);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_set_owner(index: i32, v: i32) {
    stub_current_set_owner(index, v as HousesType);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_set_create_result(index: i32, nonnull: i32) {
    stub_current_set_create_result(index, nonnull != 0);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_set_occupy(index: i32, v: i32) {
    stub_current_set_occupy(index, v);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_is_cloakable(index: i32) -> i32 {
    stub_current_is_cloakable(index) as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_create_calls(index: i32) -> i32 {
    stub_current_create_calls(index)
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_occupy_calls(index: i32) -> i32 {
    stub_current_occupy_calls(index)
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_take_damage_calls(index: i32) -> i32 {
    stub_current_take_damage_calls(index)
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_last_damage(index: i32) -> i32 {
    stub_current_last_damage(index)
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_last_warhead(index: i32) -> i32 {
    stub_current_last_warhead(index) as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_current_debug_dump_calls(index: i32) -> i32 {
    stub_current_debug_dump_calls(index)
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_as_pointer_result(nonnull: i32) {
    stub_set_as_pointer_result(nonnull != 0);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_as_pointer_calls() -> i32 {
    stub_as_pointer_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_last_as_pointer_house() -> i32 {
    stub_last_as_pointer_house() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_setup_buildings(count: i32) {
    stub_setup_buildings(count);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_buildings_count() -> i32 {
    stub_buildings_count()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_building_update_calls(index: i32) -> i32 {
    stub_building_update_calls(index)
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_setup_teams(count: i32) {
    stub_setup_teams(count);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_teams_count() -> i32 {
    stub_teams_count()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_weapon_range(index: i32, range: i32) {
    stub_set_weapon_range(index, range);
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_aircraft_construct_calls() -> i32 {
    stub_aircraft_construct_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_last_aircraft_type() -> i32 {
    stub_last_aircraft_type() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_last_aircraft_house() -> i32 {
    stub_last_aircraft_house() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_aircraft_unlimbo_calls() -> i32 {
    stub_aircraft_unlimbo_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_last_unlimbo_coord() -> u32 {
    stub_last_unlimbo_coord()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_last_unlimbo_dir() -> i32 {
    stub_last_unlimbo_dir() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_anim_calls() -> i32 {
    stub_anim_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_last_anim() -> i32 {
    stub_last_anim() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_last_anim_coord() -> u32 {
    stub_last_anim_coord()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_explosion_calls() -> i32 {
    stub_explosion_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_explosion_strength() -> u32 {
    stub_explosion_strength()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_explosion_coord() -> u32 {
    stub_explosion_coord()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_explosion_warhead() -> i32 {
    stub_explosion_warhead() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_gdi_ending_calls() -> i32 {
    stub_gdi_ending_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_set_logic_page_calls() -> i32 {
    stub_set_logic_page_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_logic_page_is_seenbuff() -> i32 {
    stub_logic_page_is_seenbuff() as i32
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_seenbuff_draw_line_calls() -> i32 {
    stub_seenbuff_draw_line_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_seenbuff_last_color() -> i32 {
    stub_seenbuff_last_color()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_logic_debug_dump_calls() -> i32 {
    stub_logic_debug_dump_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_mono_array0_clear_calls() -> i32 {
    stub_mono_array0_clear_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_mono_array0_printf_calls() -> i32 {
    stub_mono_array0_printf_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_mono_array0_cursor_calls() -> i32 {
    stub_mono_array0_cursor_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_mono_array0_last_printf_a() -> i64 {
    stub_mono_array0_last_printf_a()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_mono_array0_last_printf_b() -> i64 {
    stub_mono_array0_last_printf_b()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_mono_array0_last_printf_c() -> i64 {
    stub_mono_array0_last_printf_c()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_mono_array0_last_printf_d() -> i64 {
    stub_mono_array0_last_printf_d()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_mono_current_last_attrib() -> i32 {
    stub_mono_current_last_attrib()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_mono_current_cursor_calls() -> i32 {
    stub_mono_current_cursor_calls()
}
#[no_mangle]
pub extern "C" fn cnc_debug_td_mono_current_clear_calls() -> i32 {
    stub_mono_current_clear_calls()
}
