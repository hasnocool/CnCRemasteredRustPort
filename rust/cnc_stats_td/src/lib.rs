//! `TIBERIANDAWN/STATS.CPP` -- the internet-statistics timer globals.
//!
//! The file's statistics packet builder is entirely inside `#if (0)`, so the
//! live unit is four globals and three functions:
//!
//! ```cpp
//! bool        GameTimerInUse = false;
//! TimerClass  GameTimer;
//! long        GameEndTime;
//! void       *PacketLater = NULL;
//!
//! void Send_Statistics_Packet(void);   // body is #if (0): empty as compiled
//! void Register_Game_Start_Time(void);
//! void Register_Game_End_Time(void);
//! ```
//!
//! Measured with `tools/measure_units.py --defines shipped`: **30 own live
//! lines**, and the only `*Class` name is `TimerClass`.
//!
//! **The clock is the closure.** `TimerClass` is `WIN32LIB/TIMER.H`'s; the
//! bodies are `WIN32LIB/TIMER.CPP`'s, de-virtualised into
//! `cpp/extracted/stats_td/statsstub.cpp`, with only `Get_Ticks` replaced (the
//! shipped one reads the timer-thread object, which is not C++ in this build).
//! `Started`, `Accumulated` and every timer value are pinned to `int32_t`: the
//! shipped `long` is four bytes on Win32 and eight on this host.
//!
//! These globals are the game's: `CCDDE.CPP` reads `GameTimer` and
//! `GameTimerInUse` for its heartbeat, and `CONQUER.CPP` clears `PacketLater`
//! when it gives up on a pending packet.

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
    include!("generated.rs");
}

pub use generated::{BaseTimerEnum, BaseTimerEnum_BT_SYSTEM, BaseTimerEnum_BT_USER, TimerClass};

use std::ffi::c_void;

/// `GameTimerInUse`: whether `GameTimer` is timing a game.
pub fn game_timer_in_use() -> bool {
    unsafe { *generated::GameTimerInUse_8_get() }
}

/// Set `GameTimerInUse`.
pub fn set_game_timer_in_use(value: bool) {
    unsafe { *generated::GameTimerInUse_8_get_mut() = value };
}

/// `GameEndTime`: the timer value captured when the game ended, in ticks.
pub fn game_end_time() -> i32 {
    unsafe { *generated::GameEndTime_10_get() }
}

/// Set `GameEndTime`.
pub fn set_game_end_time(value: i32) {
    unsafe { *generated::GameEndTime_10_get_mut() = value };
}

/// `PacketLater`: the statistics packet held for a disconnected player.
pub fn packet_later() -> *mut c_void {
    unsafe { *generated::PacketLater_11_get() }
}

/// Set `PacketLater`.
pub fn set_packet_later(packet: *mut c_void) {
    unsafe { *generated::PacketLater_11_get_mut() = packet };
}

fn game_timer() -> *mut TimerClass {
    unsafe { generated::GameTimer_9_get_mut() as *mut TimerClass }
}

/// `GameTimer.Time()`: the ticks accumulated so far.
pub fn game_timer_time() -> i32 {
    unsafe { generated::TimerClass::Time(game_timer()) }
}

/// `GameTimer.Set(value, start)`.
pub fn game_timer_set(value: i32, start: bool) -> i32 {
    unsafe { generated::TimerClass::Set(game_timer(), value, start as i32) }
}

/// The harness's system-timer counter: what `Get_Ticks` reads for `BT_SYSTEM`.
pub fn set_system_ticks(value: i32) {
    unsafe { *generated::StatsStubSystemTicks_1_get_mut() = value };
}

/// The harness's user-timer counter: what `Get_Ticks` reads for `BT_USER`.
pub fn set_user_ticks(value: i32) {
    unsafe { *generated::StatsStubUserTicks_2_get_mut() = value };
}

/// `TimerSystemOn`: whether the timer thread is running.
pub fn timer_system_on() -> bool {
    unsafe { *generated::TimerSystemOn_0_get() != 0 }
}

/// Set `TimerSystemOn`.
pub fn set_timer_system_on(value: bool) {
    unsafe { *generated::TimerSystemOn_0_get_mut() = value as i32 };
}

/// `Send_Statistics_Packet`: empty, because the shipped body is `#if (0)`.
pub fn send_statistics_packet() {
    unsafe { generated::Send_Statistics_Packet_12() };
}

/// `Register_Game_Start_Time`: zero the game timer and mark it running.
pub fn register_game_start_time() {
    unsafe { generated::Register_Game_Start_Time_13() };
}

/// `Register_Game_End_Time`: capture the timer value and mark it stopped.
pub fn register_game_end_time() {
    unsafe { generated::Register_Game_End_Time_14() };
}

// ---------------------------------------------------------------------------
// C ABI boundary for the C++ side of the differential harness.
// ---------------------------------------------------------------------------

/// `Register_Game_Start_Time`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_stats_td_register_game_start_time() {
    generated::Register_Game_Start_Time_13()
}

/// `Register_Game_End_Time`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_stats_td_register_game_end_time() {
    generated::Register_Game_End_Time_14()
}

/// `Send_Statistics_Packet`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_stats_td_send_statistics_packet() {
    generated::Send_Statistics_Packet_12()
}

/// `GameTimerInUse`, read.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_stats_td_game_timer_in_use() -> i32 {
    game_timer_in_use() as i32
}

/// Set `GameTimerInUse`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_stats_td_set_game_timer_in_use(value: i32) {
    set_game_timer_in_use(value != 0)
}

/// `GameEndTime`, read.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_stats_td_game_end_time() -> i32 {
    game_end_time()
}

/// Set `GameEndTime`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_stats_td_set_game_end_time(value: i32) {
    set_game_end_time(value)
}

/// `PacketLater`, read.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_stats_td_packet_later() -> *mut c_void {
    packet_later()
}

/// Set `PacketLater`.
#[no_mangle]
/// # Safety
/// Every pointer argument must be non-null (unless the description above says otherwise), valid for the accesses this function performs, and valid for the duration of the call; lengths and counts must match the pointed-to storage.
pub unsafe extern "C" fn cnc_stats_td_set_packet_later(packet: *mut c_void) {
    set_packet_later(packet)
}

/// `GameTimer.Time()`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_stats_td_game_timer_time() -> i32 {
    game_timer_time()
}

/// `GameTimer.Set(value, start)`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_stats_td_game_timer_set(value: i32, start: i32) -> i32 {
    game_timer_set(value, start != 0)
}

/// Set the harness's system-timer counter.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_stats_td_set_system_ticks(value: i32) {
    set_system_ticks(value)
}

/// Set the harness's user-timer counter.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_stats_td_set_user_ticks(value: i32) {
    set_user_ticks(value)
}

/// `TimerSystemOn`, read.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_stats_td_timer_system_on() -> i32 {
    timer_system_on() as i32
}

/// Set `TimerSystemOn`.
#[no_mangle]
/// # Safety
/// The caller must uphold the shipped contract this function wraps: any state it relies on must be initialised first, and no concurrent mutable access to shared state may occur during the call.
pub unsafe extern "C" fn cnc_stats_td_set_timer_system_on(value: i32) {
    set_timer_system_on(value != 0)
}
