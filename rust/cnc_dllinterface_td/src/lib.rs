//! `TIBERIANDAWN/DLLInterface.cpp` -- the Tiberian Dawn DLL boundary:
//! instance start/advance, game requests, input, structure/unit/sidebar/
//! superweapon/control-group/debug/beacon handling, save/load, and the
//! event-callback surface (`DLLExportClass`).
//!
//! The umbrella closure is the recorded wall (Lane H1/H2: cpp2rust abort
//! at `rawfile.h:269 INVALID_HANDLE_VALUE`, routed clang++ 1925 errors);
//! the stub-header route closes it: `dllinterfacestub_td.h` supplies the
//! flattened reached slice (scalar/COM surface, shipped `DLLInterface.h`
//! structs, `DEFINES.H` enums, EXTERNS.H globals, and the game-core class
//! declarations), and `dllinterfacestub_td.cpp` defines those classes as
//! recorders over scripted state, translated with the unit so both halves
//! of the differential harness run the identical closure.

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
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

/// `strcat(dest, src)`: appends `src` (with its NUL) at `dest`'s NUL.
pub unsafe fn cnc_dllinterface_td_strcat(dest: *mut c_char, src: *const c_char) -> *mut c_char {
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

/// `snprintf(dest, size, "%s%s.INI", a, b)` for the TU sites.
pub unsafe fn cnc_dllinterface_td_snprintf_ss(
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

/// Deterministic LCG mirroring dllinterfacestub_td.cpp exactly.
pub unsafe fn cnc_dllinterface_td_srand(seed: u32) {
    RAND_STATE.store(seed, std::sync::atomic::Ordering::SeqCst);
}

pub unsafe fn cnc_dllinterface_td_rand() -> i32 {
    let next = RAND_STATE
        .load(std::sync::atomic::Ordering::SeqCst)
        .wrapping_mul(1103515245)
        .wrapping_add(12345);
    RAND_STATE.store(next, std::sync::atomic::Ordering::SeqCst);
    ((next >> 16) & 0x7FFF) as i32
}

/// `malloc(size)` for the stub SafeArrayCreate.
pub unsafe fn cnc_dllinterface_td_malloc(size: usize) -> *mut c_void {
    extern "C" {
        #[link_name = "malloc"]
        fn malloc_libc(size: usize) -> *mut c_void;
    }
    unsafe { malloc_libc(size) }
}

/// `calloc(n, size)` for the stub pixel buffer / SafeArray data.
pub unsafe fn cnc_dllinterface_td_calloc(n: usize, size: usize) -> *mut c_void {
    extern "C" {
        #[link_name = "calloc"]
        fn calloc_libc(n: usize, size: usize) -> *mut c_void;
    }
    unsafe { calloc_libc(n, size) }
}

// ---------------------------------------------------------------------------
// C ABI wrappers for the differential harness
// (cpp/harness/dllinterface_td_diff.cpp).
// ---------------------------------------------------------------------------

/// `CNC_Version(version_in)`: always `CNC_DLL_API_VERSION` (0x102 = 258).
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_td_version(version_in: u32) -> u32 {
    unsafe { CNC_Version_279(version_in) }
}

/// `CNC_Get_Palette(palette_in)`: copies the 256x3 current palette.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_td_get_palette(palette_in: *mut [[u8; 3]; 256]) -> bool {
    unsafe { CNC_Get_Palette_285(palette_in) }
}

/// `CNC_Set_Difficulty(difficulty)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_td_set_difficulty(difficulty: i32) {
    unsafe { CNC_Set_Difficulty_303(difficulty) }
}

/// `CNC_Get_Visible_Page(buffer_in, width, height)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_td_get_visible_page(
    buffer_in: *mut u8,
    width: *mut u32,
    height: *mut u32,
) -> bool {
    unsafe { CNC_Get_Visible_Page_284(buffer_in, width, height) }
}

/// `CNC_Set_Multiplayer_Data(...)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_td_set_multiplayer_data(
    scenario_index: i32,
    game_options: *mut CNCMultiplayerOptionsStruct,
    num_players: i32,
    player_list: *mut CNCPlayerInfoStruct,
    max_players: i32,
) -> bool {
    unsafe {
        CNC_Set_Multiplayer_Data_286(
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
pub unsafe extern "C" fn cnc_dllinterface_td_clear_object_selection(player_id: u64) -> bool {
    unsafe { CNC_Clear_Object_Selection_287(player_id) }
}

/// `CNC_Select_Object(player_id, object_type_id, object_to_select_id)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_td_select_object(
    player_id: u64,
    object_type_id: i32,
    object_to_select_id: i32,
) -> bool {
    unsafe { CNC_Select_Object_288(player_id, object_type_id, object_to_select_id) }
}

/// `CNC_Set_Home_Cell(x, y, player_id)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_td_set_home_cell(x: i32, y: i32, player_id: u64) {
    unsafe { CNC_Set_Home_Cell_295(x, y, player_id) }
}

/// `CNC_Get_Game_State(state_type, player_id, buffer_in, buffer_size)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_td_get_game_state(
    state_type: u32,
    player_id: u64,
    buffer_in: *mut u8,
    buffer_size: u32,
) -> bool {
    unsafe { CNC_Get_Game_State_312(state_type, player_id, buffer_in, buffer_size) }
}

/// `CNC_Handle_Human_Team_Wins(quitting_player_id)`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_td_handle_human_team_wins(quitting_player_id: u64) {
    unsafe { CNC_Handle_Human_Team_Wins_305(quitting_player_id) }
}

// No TD equivalent: RA's `CNC_Restore_Carryover_Objects` export does
// not exist in TIBERIANDAWN/DLLInterface.cpp (TD only emits the
// StoreCarryoverObjects event callback), so no wrapper is provided.

/// Harness-only: point the Rust stub's `CurrentPalette` at a buffer
/// (the C++ half sets its own `CurrentPalette` global directly).
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_td_set_current_palette(palette: *mut u8) {
    unsafe {
        *CurrentPalette_73_get_mut() = palette;
    }
}

/// Harness-only: stub recorder readback for `CNC_Set_Difficulty`
/// (the TD stub's `Set_Scenario_Difficulty` records into
/// `Stub_SetDifficultyLast`; TD has no RA-style `Scen.Difficulty`).
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_td_stub_set_difficulty_last() -> i32 {
    unsafe { *Stub_SetDifficultyLast_123_get() }
}

/// Harness-only: `DLLExportClass::MultiplayerStartPositions[0]`
/// readback for `CNC_Set_Home_Cell`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_td_multiplayer_start_position0() -> i32 {
    unsafe { MultiplayerStartPositions_261_get()[0] as i32 }
}

/// Harness-only: stub `PlayerWins` readback for
/// `CNC_Handle_Human_Team_Wins`.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_td_player_wins() -> bool {
    unsafe { *PlayerWins_18_get() }
}

/// Harness-only: `size_of` for the pack(1) wire structs, by index
/// (order shared with cpp/harness/dllinterface_td_diff.cpp):
/// 0 CNCStaticCellStruct, 1 CNCMapDataStruct, 2 CNCObjectLineStruct,
/// 3 CNCObjectStruct, 4 CNCObjectListStruct,
/// 5 CNCPlacementCellInfoStruct, 6 CNCPlacementInfoStruct,
/// 7 CNCSidebarEntryStruct, 8 CNCSidebarStruct,
/// 9 CNCDynamicMapEntryStruct, 10 CNCDynamicMapStruct,
/// 11 GameOverMultiPlayerStatsStruct, 12 EventCallbackStruct,
/// 13 SoundEffectEvent, 14 SpeechEvent, 15 GameOverEvent,
/// 16 DebugPrintEvent, 17 MovieEvent, 18 MessageEvent,
/// 19 UpdateMapCellEvent, 20 AchievementEvent,
/// 21 StoreCarryoverObjectsEvent, 22 SpecialWeaponTargettingEvent,
/// 23 CenterCameraEvent, 24 PingEvent, 25 CNCMultiplayerOptionsStruct,
/// 26 CNCSpiedInfoStruct, 27 CNCPlayerInfoStruct,
/// 28 CNCDifficultyDataStruct, 29 CNCRulesDataStruct,
/// 30 CNCShroudEntryStruct, 31 CNCShroudStruct,
/// 32 CNCOccupierObjectStruct, 33 CNCOccupierEntryHeaderStruct,
/// 34 CNCOccupierHeaderStruct, 35 CarryoverObjectStruct.
#[no_mangle]
pub unsafe extern "C" fn cnc_dllinterface_td_wire_size(index: u32) -> usize {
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
        13 => std::mem::size_of::<EventCallbackStruct__anonymous_union__SoundEffectEvent>(),
        14 => std::mem::size_of::<EventCallbackStruct__anonymous_union__SpeechEvent>(),
        15 => std::mem::size_of::<EventCallbackStruct__anonymous_union__GameOverEvent>(),
        16 => std::mem::size_of::<EventCallbackStruct__anonymous_union__DebugPrintEvent>(),
        17 => std::mem::size_of::<EventCallbackStruct__anonymous_union__MovieEvent>(),
        18 => std::mem::size_of::<EventCallbackStruct__anonymous_union__MessageEvent>(),
        19 => std::mem::size_of::<EventCallbackStruct__anonymous_union__UpdateMapCellEvent>(),
        20 => std::mem::size_of::<EventCallbackStruct__anonymous_union__AchievementEvent>(),
        21 => {
            std::mem::size_of::<EventCallbackStruct__anonymous_union__StoreCarryoverObjectsEvent>()
        }
        22 => {
            std::mem::size_of::<EventCallbackStruct__anonymous_union__SpecialWeaponTargettingEvent>(
            )
        }
        23 => std::mem::size_of::<EventCallbackStruct__anonymous_union__CenterCameraEvent>(),
        24 => std::mem::size_of::<EventCallbackStruct__anonymous_union__PingEvent>(),
        25 => std::mem::size_of::<CNCMultiplayerOptionsStruct>(),
        26 => std::mem::size_of::<CNCSpiedInfoStruct>(),
        27 => std::mem::size_of::<CNCPlayerInfoStruct>(),
        28 => std::mem::size_of::<CNCDifficultyDataStruct>(),
        29 => std::mem::size_of::<CNCRulesDataStruct>(),
        30 => std::mem::size_of::<CNCShroudEntryStruct>(),
        31 => std::mem::size_of::<CNCShroudStruct>(),
        32 => std::mem::size_of::<CNCOccupierObjectStruct>(),
        33 => std::mem::size_of::<CNCOccupierEntryHeaderStruct>(),
        34 => std::mem::size_of::<CNCOccupierHeaderStruct>(),
        35 => std::mem::size_of::<CarryoverObjectStruct>(),
        _ => 0,
    }
}

/// Harness-only: field offsets inside the pack(1) wire structs, by
/// index (order shared with the harness):
/// 0 EventCallbackStruct.EventType, 1 EventCallbackStruct.GlyphXPlayerID,
/// 2 EventCallbackStruct.anon_7, 3 EventCallbackStruct.Movie.Theme,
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
pub unsafe extern "C" fn cnc_dllinterface_td_wire_offset(index: u32) -> usize {
    match index {
        0 => std::mem::offset_of!(EventCallbackStruct, EventType),
        1 => std::mem::offset_of!(EventCallbackStruct, GlyphXPlayerID),
        2 => std::mem::offset_of!(EventCallbackStruct, anon_7),
        3 => {
            std::mem::offset_of!(EventCallbackStruct, anon_7)
                + std::mem::offset_of!(EventCallbackStruct__anonymous_union__MovieEvent, Theme)
        }
        4 => {
            std::mem::offset_of!(EventCallbackStruct, anon_7)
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
