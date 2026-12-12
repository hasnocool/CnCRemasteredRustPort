//! `REDALERT/DLLInterface.cpp` -- the Red Alert DLL boundary: instance
//! lifecycle (init/config/start/advance), game-state export (static/
//! dynamic map, layers, sidebar, placement, shroud, occupier, player
//! info), input/structure/unit/sidebar/superweapon/control-group/
//! debug/beacon requests, multiplayer setup, save/load, difficulty,
//! carryover objects, and the GlyphX event callbacks.
//!
//! Measured with `tools/measure_units.py --defines shipped
//! REDALERT/DLLInterface.cpp`: **5264 own live lines**. The umbrella
//! closure is the recorded wall (Lane H1: cpp2rust abort at
//! `win32lib/ddraw.h:46 CLSID_DirectDraw`; Lane H2 routed attempt:
//! 2189 clang++ errors over the game-core object model). The
//! stub-header route closes it the way the other units' closures
//! close: `cpp/extracted/dllinterface/dllinterfacestub.h`/`.cpp`
//! supplies the vendor `DLLInterface.h` pack(1) wire types, the
//! vendor DEFINES.H enums, and a flattened recorder model of the
//! game-core slice (House/Object/Techno/Foot/Building/Unit/Infantry/
//! Vessel/Aircraft/Anim/Bullet/Overlay/Smudge/Terrain + *TypeClass,
//! Factory, Cell, Event, SidebarGlyphx, Map/Session/Scen/Rule/
//! Special/Logic, heap/queue/vector containers), translated with the
//! unit so both halves of the differential harness run the identical
//! closure. `tools/prepare_dllinterface.py` routes the umbrellas and
//! asserts the extraction (verbatim apart from routing and two
//! documented respells); `tools/patch_dllinterface_output.py` fixes
//! the cpp2rust gaps (trailing commas, base-field hoisting, missing
//! virtuals, std::set/chrono wrappers, std::string lowering,
//! derived-to-base casts) and reroutes strcat/snprintf/srand/rand/
//! malloc onto the helpers below.
//!
//! Shipped quirks the translation keeps:
//!
//! * `CNC_Version` ignores its argument and returns
//!   `CNC_DLL_API_VERSION` (0x102).
//! * `DLLExportClass::On_Message` deduplicates tutorial messages via
//!   the `MessagesSent` set and synthesises
//!   `TEXT_RA_TUTORIAL_MESSAGE_<id>` names.
//! * `GetRandSeed` seeds from the system clock; the harness never
//!   compares seed-dependent output across sides.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]
#![allow(static_mut_refs)]

use std::ffi::{c_char, c_void};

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
    useless_ptr_null_checks,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    use crate::switch;
    include!("generated.rs");
}

pub use generated::*;

/// `strcat(dest, src)`: appends `src` (with its NUL) at `dest`'s NUL.
pub unsafe fn cnc_dllinterface_strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
    if dest.is_null() || src.is_null() {
        return dest;
    }
    let mut d = dest;
    while *d != 0 {
        d = d.add(1);
    }
    let mut s = src;
    while *s != 0 {
        *d = *s;
        d = d.add(1);
        s = s.add(1);
    }
    *d = 0;
    dest
}

#[macro_export]
macro_rules! switch {
    ($e:expr) => {{
        $e
    }};
}

/// `snprintf(dest, size, "%s%s.mpr", a, b)` for the one TU site.
pub unsafe fn cnc_dllinterface_snprintf_ss(
    dest: *mut c_char,
    size: usize,
    fmt: *const c_char,
    a: *const c_char,
    b: *const c_char,
) -> i32 {
    let n = cnc_support::libcshim::cnc_sprintf(
        dest,
        fmt,
        Box::new([
            cnc_support::libcshim::CrtArg::Str(a),
            cnc_support::libcshim::CrtArg::Str(b),
        ]),
    );
    if size > 0 && !dest.is_null() {
        *dest.add(size - 1) = 0;
    }
    n
}

static RAND_STATE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);

/// Deterministic LCG mirroring dllinterfacestub.cpp exactly.
pub unsafe fn cnc_dllinterface_srand(seed: u32) {
    RAND_STATE.store(seed, std::sync::atomic::Ordering::SeqCst);
}

pub unsafe fn cnc_dllinterface_rand() -> i32 {
    let next = RAND_STATE
        .load(std::sync::atomic::Ordering::SeqCst)
        .wrapping_mul(1103515245)
        .wrapping_add(12345);
    RAND_STATE.store(next, std::sync::atomic::Ordering::SeqCst);
    ((next >> 16) & 0x7FFF) as i32
}

/// `malloc(size)` for the stub SafeArrayCreate.
pub unsafe fn cnc_dllinterface_malloc(size: usize) -> *mut c_void {
    extern "C" {
        #[link_name = "malloc"]
        fn malloc_libc(size: usize) -> *mut c_void;
    }
    unsafe { malloc_libc(size) }
}

// ---------------------------------------------------------------------------
// C ABI wrappers for the differential harness
// (cpp/harness/dllinterface_diff.cpp).
// ---------------------------------------------------------------------------

/// `CNC_Version(version_in)`: always `CNC_DLL_API_VERSION` (0x102).
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_version(version_in: u32) -> u32 {
    unsafe { CNC_Version_208(version_in) }
}

/// `CNC_Get_Palette(palette_in)`: copies the 256x3 current palette.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_get_palette(palette_in: *mut [[u8; 3]; 256]) -> bool {
    unsafe { CNC_Get_Palette_214(palette_in) }
}

/// `CNC_Set_Difficulty(difficulty)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_set_difficulty(difficulty: i32) {
    unsafe { CNC_Set_Difficulty_233(difficulty) }
}

/// `CNC_Get_Visible_Page(buffer_in, width, height)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_get_visible_page(
    buffer_in: *mut u8,
    width: *mut u32,
    height: *mut u32,
) -> bool {
    unsafe { CNC_Get_Visible_Page_213(buffer_in, width, height) }
}

/// `CNC_Set_Multiplayer_Data(...)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_set_multiplayer_data(
    scenario_index: i32,
    game_options: *mut CNCMultiplayerOptionsStruct,
    num_players: i32,
    player_list: *mut CNCPlayerInfoStruct,
    max_players: i32,
) -> bool {
    unsafe {
        CNC_Set_Multiplayer_Data_215(
            scenario_index,
            game_options,
            num_players,
            player_list,
            max_players,
        )
    }
}

/// `CNC_Clear_Object_Selection(player_id)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_clear_object_selection(player_id: u64) -> bool {
    unsafe { CNC_Clear_Object_Selection_217(player_id) }
}

/// `CNC_Select_Object(player_id, object_type_id, object_to_select_id)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_select_object(
    player_id: u64,
    object_type_id: i32,
    object_to_select_id: i32,
) -> bool {
    unsafe { CNC_Select_Object_218(player_id, object_type_id, object_to_select_id) }
}

/// `CNC_Set_Home_Cell(x, y, player_id)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_set_home_cell(x: i32, y: i32, player_id: u64) {
    unsafe { CNC_Set_Home_Cell_220(x, y, player_id) }
}

/// `CNC_Get_Game_State(state_type, player_id, buffer_in, buffer_size)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_get_game_state(
    state_type: u32,
    player_id: u64,
    buffer_in: *mut u8,
    buffer_size: u32,
) -> bool {
    unsafe { CNC_Get_Game_State_241(state_type, player_id, buffer_in, buffer_size) }
}

/// `CNC_Restore_Carryover_Objects(objects)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_restore_carryover_objects(
    objects: *const CarryoverObjectStruct,
) {
    unsafe { CNC_Restore_Carryover_Objects_234(objects) }
}

/// `CNC_Handle_Human_Team_Wins(quitting_player_id)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_handle_human_team_wins(quitting_player_id: u64) {
    unsafe { CNC_Handle_Human_Team_Wins_236(quitting_player_id) }
}

/// Harness-only: point the Rust stub's `CurrentPalette` at a buffer
/// (the C++ half sets its own `CurrentPalette` global directly).
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_set_current_palette(palette: *mut u8) {
    unsafe {
        *CurrentPalette_91_get_mut() = palette;
    }
}

/// Harness-only: stub recorder readback for `CNC_Set_Difficulty`
/// (the stub's `Set_Scenario_Difficulty` records into `Scen.Difficulty`).
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_scen_difficulty() -> i32 {
    unsafe { Scen_37_get().Difficulty as i32 }
}

/// Harness-only: `DLLExportClass::MultiplayerStartPositions[0]`
/// readback for `CNC_Set_Home_Cell`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_multiplayer_start_position0() -> i32 {
    unsafe { MultiplayerStartPositions_181_get()[0] as i32 }
}

/// Harness-only: stub `PlayerWins` readback for
/// `CNC_Handle_Human_Team_Wins`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_player_wins() -> bool {
    unsafe { *PlayerWins_68_get() }
}

/// Harness-only: `size_of` for the pack(1) wire structs, by index
/// (order shared with cpp/harness/dllinterface_diff.cpp):
/// 0 CNCStaticCellStruct, 1 CNCMapDataStruct, 2 CNCObjectLineStruct,
/// 3 CNCObjectStruct, 4 CNCObjectListStruct,
/// 5 CNCPlacementCellInfoStruct, 6 CNCPlacementInfoStruct,
/// 7 CNCSidebarEntryStruct, 8 CNCSidebarStruct,
/// 9 CNCDynamicMapEntryStruct, 10 CNCDynamicMapStruct,
/// 11 GameOverMultiPlayerStatsStruct, 12 EventCallbackStruct,
/// 13 CNCMultiplayerOptionsStruct, 14 CNCSpiedInfoStruct,
/// 15 CNCPlayerInfoStruct, 16 CNCDifficultyDataStruct,
/// 17 CNCRulesDataStruct, 18 CNCShroudEntryStruct, 19 CNCShroudStruct,
/// 20 CNCOccupierObjectStruct, 21 CNCOccupierEntryHeaderStruct,
/// 22 CNCOccupierHeaderStruct, 23 CarryoverObjectStruct,
/// 24 MovieEvent, 25 SoundEffectEvent, 26 GameOverEvent, 27 MessageEvent.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_wire_size(index: u32) -> usize {
    match index {
        0 => std::mem::size_of::<CNCStaticCellStruct>(),
        1 => std::mem::size_of::<CNCMapDataStruct>(),
        2 => std::mem::size_of::<CNCObjectLineStruct>(),
        3 => std::mem::size_of::<CNCObjectStruct>(),
        4 => std::mem::size_of::<CNCObjectListStruct>(),
        5 => std::mem::size_of::<CNCPlacementCellInfoStruct>(),
        6 => std::mem::size_of::<CNCPlacementInfoStruct>(),
        7 => std::mem::size_of::<CNCSidebarEntryStruct>(),
        8 => std::mem::size_of::<CNCSidebarStruct>(),
        9 => std::mem::size_of::<CNCDynamicMapEntryStruct>(),
        10 => std::mem::size_of::<CNCDynamicMapStruct>(),
        11 => std::mem::size_of::<GameOverMultiPlayerStatsStruct>(),
        12 => std::mem::size_of::<EventCallbackStruct>(),
        13 => std::mem::size_of::<CNCMultiplayerOptionsStruct>(),
        14 => std::mem::size_of::<CNCSpiedInfoStruct>(),
        15 => std::mem::size_of::<CNCPlayerInfoStruct>(),
        16 => std::mem::size_of::<CNCDifficultyDataStruct>(),
        17 => std::mem::size_of::<CNCRulesDataStruct>(),
        18 => std::mem::size_of::<CNCShroudEntryStruct>(),
        19 => std::mem::size_of::<CNCShroudStruct>(),
        20 => std::mem::size_of::<CNCOccupierObjectStruct>(),
        21 => std::mem::size_of::<CNCOccupierEntryHeaderStruct>(),
        22 => std::mem::size_of::<CNCOccupierHeaderStruct>(),
        23 => std::mem::size_of::<CarryoverObjectStruct>(),
        24 => std::mem::size_of::<EventCallbackStruct__anonymous_union__MovieEvent>(),
        25 => std::mem::size_of::<EventCallbackStruct__anonymous_union__SoundEffectEvent>(),
        26 => std::mem::size_of::<EventCallbackStruct__anonymous_union__GameOverEvent>(),
        27 => std::mem::size_of::<EventCallbackStruct__anonymous_union__MessageEvent>(),
        _ => 0,
    }
}

/// Harness-only: field offsets inside the pack(1) wire structs, by
/// index (order shared with the harness):
/// 0 EventCallbackStruct.EventType, 1 EventCallbackStruct.GlyphXPlayerID,
/// 2 EventCallbackStruct.anon_1, 3 EventCallbackStruct.Movie.Theme,
/// 4 EventCallbackStruct.Movie.Immediate, 5 CNCPlayerInfoStruct.House,
/// 6 CNCPlayerInfoStruct.ColorIndex, 7 CNCPlayerInfoStruct.GlyphxPlayerID,
/// 8 CNCPlayerInfoStruct.Team, 9 CNCPlayerInfoStruct.HomeCellX,
/// 10 CNCPlayerInfoStruct.AllyFlags, 11 CNCPlayerInfoStruct.SpiedInfo,
/// 12 CNCPlayerInfoStruct.SelectedID,
/// 13 CNCPlayerInfoStruct.ActionWithSelected,
/// 14 CNCPlayerInfoStruct.ActionWithSelectedCount,
/// 15 CNCPlayerInfoStruct.IsRadarJammed, 16 CarryoverObjectStruct.Next,
/// 17 CarryoverObjectStruct.RTTI.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_wire_offset(index: u32) -> usize {
    match index {
        0 => std::mem::offset_of!(EventCallbackStruct, EventType),
        1 => std::mem::offset_of!(EventCallbackStruct, GlyphXPlayerID),
        2 => std::mem::offset_of!(EventCallbackStruct, anon_1),
        3 => {
            std::mem::offset_of!(EventCallbackStruct, anon_1)
                + std::mem::offset_of!(EventCallbackStruct__anonymous_union__MovieEvent, Theme)
        }
        4 => {
            std::mem::offset_of!(EventCallbackStruct, anon_1)
                + std::mem::offset_of!(EventCallbackStruct__anonymous_union__MovieEvent, Immediate)
        }
        5 => std::mem::offset_of!(CNCPlayerInfoStruct, House),
        6 => std::mem::offset_of!(CNCPlayerInfoStruct, ColorIndex),
        7 => std::mem::offset_of!(CNCPlayerInfoStruct, GlyphxPlayerID),
        8 => std::mem::offset_of!(CNCPlayerInfoStruct, Team),
        9 => std::mem::offset_of!(CNCPlayerInfoStruct, HomeCellX),
        10 => std::mem::offset_of!(CNCPlayerInfoStruct, AllyFlags),
        11 => std::mem::offset_of!(CNCPlayerInfoStruct, SpiedInfo),
        12 => std::mem::offset_of!(CNCPlayerInfoStruct, SelectedID),
        13 => std::mem::offset_of!(CNCPlayerInfoStruct, ActionWithSelected),
        14 => std::mem::offset_of!(CNCPlayerInfoStruct, ActionWithSelectedCount),
        15 => std::mem::offset_of!(CNCPlayerInfoStruct, IsRadarJammed),
        16 => std::mem::offset_of!(CarryoverObjectStruct, Next),
        17 => std::mem::offset_of!(CarryoverObjectStruct, RTTI),
        _ => 0,
    }
}
