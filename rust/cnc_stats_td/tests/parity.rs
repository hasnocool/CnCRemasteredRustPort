//! `TIBERIANDAWN/STATS.CPP` reference tests.
//!
//! The live unit is four globals and three functions, and the two functions are
//! the whole behaviour: `Register_Game_Start_Time` zeroes `GameTimer` and sets
//! `GameTimerInUse`, and `Register_Game_End_Time` captures `GameTimer.Time()`
//! into `GameEndTime` and clears the flag.
//!
//! The timer arithmetic is the shipped `WIN32LIB/TIMER.CPP`, with only
//! `Get_Ticks` replaced by the harness's counter, so these expectations are the
//! shipped ones: `Time()` accumulates `ticks - Started + 1` per read, and
//! `Set(value, start)` stores `value` and (when `start`) starts from the current
//! tick.
//!
//! `cpp/harness/stats_td_diff.cpp` drives the shipped C++ over the same
//! sequence and compares every value.

use cnc_stats_td::*;

/// The globals are process-wide, so tests that touch them cannot run in
/// parallel with each other.
fn guard() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let lock = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    // The first guarded test observes the untouched process state.
    static FIRST: std::sync::Once = std::sync::Once::new();
    FIRST.call_once(|| {
        assert!(!game_timer_in_use(), "`bool GameTimerInUse = false`");
        assert_eq!(game_end_time(), 0, "`long GameEndTime` is zeroed");
        assert!(packet_later().is_null(), "`void *PacketLater = NULL`");
        assert!(
            !timer_system_on(),
            "the timer thread is not running at load"
        );
        assert_eq!(game_timer_time(), 0, "`GameTimer` starts at zero ticks");
    });
    lock
}

/// A known state: timer zeroed and stopped, both counters zero.
fn reset() {
    set_system_ticks(0);
    set_user_ticks(0);
    set_timer_system_on(false);
    set_game_timer_in_use(false);
    set_game_end_time(0);
    set_packet_later(std::ptr::null_mut());
    game_timer_set(0, false);
}

/// `Register_Game_Start_Time` zeroes the timer and marks it running.
#[test]
fn start_zeroes_the_timer_and_marks_it_running() {
    let _lock = guard();
    reset();
    set_system_ticks(100);
    register_game_start_time();
    assert!(game_timer_in_use());
    assert_eq!(game_timer_time(), 0, "the timer was reset to zero");
}

/// `Time()` accumulates the ticks advanced since the last read, not the absolute
/// tick count.
#[test]
fn time_accumulates_deltas() {
    let _lock = guard();
    reset();
    set_system_ticks(100);
    register_game_start_time();
    set_system_ticks(105);
    assert_eq!(game_timer_time(), 5);
    set_system_ticks(110);
    assert_eq!(game_timer_time(), 10, "the second read adds five more");
}

/// `Register_Game_End_Time` captures the elapsed ticks and clears the flag.
#[test]
fn end_captures_the_time_and_stops_the_timer() {
    let _lock = guard();
    reset();
    set_system_ticks(100);
    register_game_start_time();
    set_system_ticks(130);
    register_game_end_time();
    assert_eq!(game_end_time(), 30);
    assert!(!game_timer_in_use());

    // `Register_Game_End_Time` captures `Time()`; it does not stop the timer
    // (`GameTimerInUse` is only a flag). The timer keeps running, so a later
    // read accumulates the ticks since the capture, while `GameEndTime` stays.
    set_system_ticks(200);
    assert_eq!(game_timer_time(), 100, "the timer was never stopped");
    assert_eq!(game_end_time(), 30, "the capture does not move");
}

/// `Set(value, start)` returns `value` immediately, then accumulates from there.
#[test]
fn set_with_start_returns_the_value_and_accumulates() {
    let _lock = guard();
    reset();
    set_system_ticks(50);
    assert_eq!(game_timer_set(7, true), 7);
    set_system_ticks(55);
    assert_eq!(game_timer_time(), 12);
}

/// `Set(value, false)` stores the value and leaves the timer stopped.
#[test]
fn set_without_start_freezes_the_value() {
    let _lock = guard();
    reset();
    set_system_ticks(50);
    assert_eq!(game_timer_set(7, false), 7);
    set_system_ticks(500);
    assert_eq!(game_timer_time(), 7, "a stopped timer ignores the ticks");
}

/// Starting again is a reset, not a resume: `Set(0, true)` clears the elapsed
/// time even while the timer is running.
#[test]
fn starting_twice_resets_the_elapsed_time() {
    let _lock = guard();
    reset();
    set_system_ticks(100);
    register_game_start_time();
    set_system_ticks(150);
    assert_eq!(game_timer_time(), 50);
    register_game_start_time();
    assert_eq!(game_timer_time(), 0);
    assert!(game_timer_in_use());
}

/// `GameTimer` is `BT_SYSTEM`, so the user counter is not the one it reads.
#[test]
fn the_game_timer_reads_the_system_counter() {
    let _lock = guard();
    reset();
    set_user_ticks(999);
    set_system_ticks(10);
    register_game_start_time();
    set_system_ticks(13);
    assert_eq!(game_timer_time(), 3);
}

/// `PacketLater` is a plain pointer global; `CONQUER.CPP` clears it to null.
#[test]
fn packet_later_round_trips() {
    let _lock = guard();
    reset();
    let mut packet = [0u8; 4];
    let pointer = packet.as_mut_ptr() as *mut std::ffi::c_void;
    set_packet_later(pointer);
    assert_eq!(packet_later(), pointer);
    set_packet_later(std::ptr::null_mut());
    assert!(packet_later().is_null());
}

/// `Send_Statistics_Packet`'s whole body is `#if (0)`, so the translation does
/// nothing and changes nothing.
#[test]
fn send_statistics_packet_is_a_no_op() {
    let _lock = guard();
    reset();
    set_system_ticks(77);
    register_game_start_time();
    set_system_ticks(80);
    let before = (game_timer_in_use(), game_end_time(), game_timer_time());
    send_statistics_packet();
    let after = (game_timer_in_use(), game_end_time(), game_timer_time());
    assert_eq!(before, after);
}
