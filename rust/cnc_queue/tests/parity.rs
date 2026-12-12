// Parity vs shipped REDALERT/QUEUE.CPP + EVENT.CPP constructor semantics.
use cnc_queue::*;
use std::ffi::c_void;
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
fn mk_target(v: i32) -> TargetClass {
    let mut t: TargetClass = unsafe { std::mem::zeroed() };
    t.Target.Target = v;
    t
}
fn setup_player() {
    player_set_id(3);
    player_set_house_class(0);
    house_set(0, true, 3, 100, 50, 10, 0, 0, 0, std::ptr::null());
}

#[test]
fn add_crc_sequence() {
    let _g = lock();
    reset_all();
    // QUEUE.CPP Add_CRC: hibit = crc>>31; crc = (crc<<1) + val + hibit.
    // Win32 unsigned long is 32-bit (pinned): the shift wraps at 32 bits
    // on both sides; the u64 storage here only carries the u32 result.
    let mut crc: u64 = 0;
    add_crc(&mut crc, 0);
    assert_eq!(crc, 0);
    add_crc(&mut crc, 5);
    assert_eq!(crc, 5);
    let mut crc2: u64 = 0x8000_0000;
    add_crc(&mut crc2, 0);
    assert_eq!(crc2, 1); // (0x8000_0000 << 1) wraps to 0, plus hibit 1
    add_crc(&mut crc2, 0xFFFF_FFFF);
    assert_eq!(crc2, 1); // (1 << 1) + 0xFFFF_FFFF wraps to 1 in u32; bit31 of 1 is 0
}

#[test]
fn event_length_table() {
    let _g = lock();
    reset_all();
    // EVENT.CPP EventLength[] shipped formulas, at the stub union's widths.
    assert_eq!(event_length_of(0), 0); // EMPTY
    assert_eq!(event_length_of(9), 0); // OPTIONS
    assert_eq!(event_length_of(16), 0); // EXIT
    assert_eq!(event_length_of(22), 0); // FRAMESYNC
    assert_eq!(event_length_of(24), 1); // RESPONSE_TIME = FrameInfo.Delay (u8)
    assert_eq!(event_length_of(25), 8); // FRAMEINFO = u32+u16+u8+pad (pinned)
    assert_eq!(event_length_of(28), 4); // ADDPLAYER = Variable.Size (cnc_ulong, pinned)
    assert_eq!(event_length_of(30), 2); // PROCESS_TIME = u16
    assert_eq!(event_length_of(1), 4); // ALLY = General (int)
}

#[test]
fn frame_id_executed_masked_to_bitfield_widths() {
    let _g = lock();
    reset_all();
    // FIXIT_VERSION_3: PROPOSE_DRAW=31, RETRACT_DRAW=32, LAST_EVENT=33.
    assert_eq!(EventClass_EventType_PROPOSE_DRAW, 31);
    assert_eq!(EventClass_EventType_RETRACT_DRAW, 32);
    assert_eq!(EventClass_EventType_LAST_EVENT, 33);
    assert_eq!(event_length_of(31), 0);
    assert_eq!(event_length_of(32), 0);
    // RA EVENT.H bitfields Frame:26 ID:5 IsExecuted:1 truncate on write.
    let mut ev: EventClass = unsafe { std::mem::zeroed() };
    event_write_fields(
        &mut ev as *mut EventClass as *mut c_void,
        EventClass_EventType_MEGAMISSION as i32,
        (1 << 26) + 5,
        35,
        3,
        0x1234,
        MissionType_MISSION_MOVE as i32,
        0x5678,
        0x9ABC,
    );
    let (mut t, mut f, mut id, mut ex, mut w, mut m, mut tg, mut d) = (0, 0, 0, 0, 0, 0, 0, 0);
    event_read_fields(
        &ev as *const EventClass as *const c_void,
        &mut t,
        &mut f,
        &mut id,
        &mut ex,
        &mut w,
        &mut m,
        &mut tg,
        &mut d,
    );
    assert_eq!(f, 5);
    assert_eq!(id, 3);
    assert_eq!(ex, 1);
    assert_eq!(w, 0x1234);
    // add_raw bridges mask identically.
    do_add_raw(
        EventClass_EventType_MEGAMISSION as i32,
        (1 << 26) + 7,
        63,
        2,
    );
    assert_eq!(do_frame(0), 7);
    assert_eq!(do_id(0), 31);
    assert_eq!(do_executed(0), 0);
    out_add_raw(
        EventClass_EventType_MEGAMISSION as i32,
        (1 << 26) + 9,
        32,
        5,
    );
    assert_eq!(out_frame(0), 9);
    assert_eq!(out_id(0), 0);
    assert_eq!(out_executed(0), 1);
}

#[test]
fn queue_mission_fields() {
    let _g = lock();
    reset_all();
    setup_player();
    set_frame(10);
    assert!(queue_mission(
        mk_target(0x1234),
        MissionType_MISSION_MOVE,
        0x5678,
        0x9ABC
    ));
    assert_eq!(out_count(), 1);
    assert_eq!(out_type(0), EventClass_EventType_MEGAMISSION as i32);
    assert_eq!(out_frame(0), 10); // EVENT.CPP ctor: Frame = ::Frame
    assert_eq!(out_id(0), 3); // ID = PlayerPtr->ID
    assert_eq!(out_whom(0), 0x1234);
    assert_eq!(out_mission(0), MissionType_MISSION_MOVE as i32);
    assert_eq!(out_target(0), 0x5678);
    assert_eq!(out_dest(0), 0x9ABC);
    // Formation variant: MEGAMISSION_F with speed/maxspeed stored.
    assert!(queue_mission_f(
        mk_target(0x1111),
        MissionType_MISSION_ATTACK,
        0x2222,
        0x3333,
        SpeedType_SPEED_WHEEL,
        MPHType_MPH_FAST
    ));
    assert_eq!(out_type(1), EventClass_EventType_MEGAMISSION_F as i32);
    assert_eq!(out_speed(1), SpeedType_SPEED_WHEEL as i32);
    assert_eq!(out_max_speed(1), MPHType_MPH_FAST as i32);
}

#[test]
fn player_id_masked_to_5_bits() {
    let _g = lock();
    reset_all();
    player_set_id(35); // 35 & 31 = 3 (ID bitfield width 5)
    player_set_house_class(0);
    set_frame(7);
    assert!(queue_options());
    assert_eq!(out_id(0), 3);
    assert_eq!(out_type(0), EventClass_EventType_OPTIONS as i32);
    assert!(queue_exit());
    assert_eq!(out_type(1), EventClass_EventType_EXIT as i32);
}

#[test]
fn outlist_full_at_256() {
    let _g = lock();
    reset_all();
    setup_player();
    set_frame(1);
    for i in 0..256 {
        assert!(queue_mission(mk_target(i), MissionType_MISSION_MOVE, 0, 0));
    }
    assert_eq!(out_count(), 256);
    assert!(!queue_mission(
        mk_target(999),
        MissionType_MISSION_MOVE,
        0,
        0
    ));
    assert_eq!(out_count(), 256);
}

#[test]
fn queue_ai_normal_executes_and_cleans() {
    let _g = lock();
    reset_all();
    setup_player();
    set_frame(10);
    session_set(GameType_GAME_NORMAL as i32, 2, 0, 1, 1, 1, 0, 0, 0, 0);
    assert!(queue_mission(
        mk_target(0x100),
        MissionType_MISSION_MOVE,
        0x200,
        0x300
    ));
    assert!(queue_options());
    exec_record_reset();
    queue_ai();
    assert_eq!(out_count(), 0);
    assert_eq!(do_count(), 0);
    assert_eq!(exec_count(), 2);
    assert_eq!(exec_type(0), EventClass_EventType_MEGAMISSION as i32);
    assert_eq!(exec_whom(0), 0x100);
    assert_eq!(exec_mission(0), MissionType_MISSION_MOVE as i32);
    assert_eq!(exec_type(1), EventClass_EventType_OPTIONS as i32);
    assert!(!game_active()); // Execute_DoList succeeded; GameActive untouched
}

#[test]
fn add_uncompressed_sets_frame_and_id() {
    let _g = lock();
    reset_all();
    setup_player();
    set_frame(20);
    assert!(queue_mission(
        mk_target(0xAAAA),
        MissionType_MISSION_GUARD,
        0xBBBB,
        0xCCCC
    ));
    let mut buf = vec![0u8; 8192];
    let n = add_uncompressed_events(buf.as_mut_ptr() as *mut c_void, buf.len() as i32, 5, 0, 10);
    assert_eq!(n, event_size() as i32);
    assert_eq!(out_count(), 0);
    assert_eq!(do_count(), 1);
    assert_eq!(do_frame(0), 25); // Frame + frame_delay
    assert_eq!(do_id(0), 3);
    assert_eq!(do_whom(0), 0xAAAA);
    assert_eq!(do_executed(0), 0);
    // Too-small buffer: nothing moves.
    reset_all();
    setup_player();
    set_frame(20);
    assert!(queue_mission(mk_target(1), MissionType_MISSION_MOVE, 0, 0));
    assert_eq!(
        add_uncompressed_events(buf.as_mut_ptr() as *mut c_void, 4, 5, 0, 10),
        0
    );
    assert_eq!(out_count(), 1);
}

#[test]
fn extract_uncompressed_skips_framesync() {
    let _g = lock();
    reset_all();
    setup_player();
    let es = event_size();
    let mut buf = vec![0u8; 3 * es];
    event_write_fields(
        buf.as_mut_ptr() as *mut c_void,
        EventClass_EventType_FRAMESYNC as i32,
        30,
        3,
        0,
        0x11,
        0,
        0,
        0,
    );
    event_write_fields(
        unsafe { buf.as_mut_ptr().add(es) } as *mut c_void,
        EventClass_EventType_MEGAMISSION as i32,
        31,
        3,
        1,
        0x1234,
        MissionType_MISSION_MOVE as i32,
        0x5678,
        0x9ABC,
    );
    event_write_fields(
        unsafe { buf.as_mut_ptr().add(2 * es) } as *mut c_void,
        EventClass_EventType_OPTIONS as i32,
        32,
        3,
        0,
        0,
        0,
        0,
        0,
    );
    assert_eq!(
        extract_uncompressed_events(buf.as_mut_ptr() as *mut c_void, (3 * es) as i32),
        2
    );
    assert_eq!(do_count(), 2);
    assert_eq!(do_type(0), EventClass_EventType_MEGAMISSION as i32);
    assert_eq!(do_whom(0), 0x1234);
    assert_eq!(do_executed(0), 0); // cleared on extract
    assert_eq!(do_type(1), EventClass_EventType_OPTIONS as i32);
}

#[test]
fn compressed_roundtrip_expands_megamission_run() {
    let _g = lock();
    reset_all();
    setup_player();
    set_frame(40);
    let hdr = event_data_offset() + frameinfo_size();
    let mut buf = vec![0u8; 8192];
    event_write_fields(
        buf.as_mut_ptr() as *mut c_void,
        EventClass_EventType_FRAMEINFO as i32,
        45,
        3,
        0,
        0,
        0,
        0,
        0,
    );
    assert!(queue_mission(
        mk_target(0x1001),
        MissionType_MISSION_MOVE,
        0x2002,
        0x3003
    ));
    assert!(queue_mission(
        mk_target(0x1002),
        MissionType_MISSION_MOVE,
        0x2002,
        0x3003
    ));
    assert!(queue_options());
    let n = add_compressed_events(
        buf.as_mut_ptr() as *mut c_void,
        buf.len() as i32,
        5,
        hdr,
        10,
    );
    assert!(n > hdr);
    assert_eq!(out_count(), 0);
    assert_eq!(do_count(), 3);
    lists_reset();
    assert_eq!(
        extract_compressed_events(buf.as_mut_ptr() as *mut c_void, n),
        4
    );
    assert_eq!(do_count(), 4);
    assert_eq!(do_type(0), EventClass_EventType_FRAMEINFO as i32);
    assert_eq!(do_type(1), EventClass_EventType_MEGAMISSION as i32);
    assert_eq!(do_whom(1), 0x1001);
    assert_eq!(do_whom(2), 0x1002); // rep-count expansion
    assert_eq!(do_type(3), EventClass_EventType_OPTIONS as i32);
}

#[test]
fn record_then_playback() {
    let _g = lock();
    reset_all();
    setup_player();
    set_frame(10);
    set_trap_print_crc(1_000_000);
    // Record=1: Queue_AI_Normal writes DoList to the record file.
    session_set(GameType_GAME_NORMAL as i32, 0, 0, 1, 1, 1, 0, 1, 0, 0);
    assert!(queue_mission(
        mk_target(0x777),
        MissionType_MISSION_ATTACK,
        0x888,
        0x999
    ));
    exec_record_reset();
    queue_ai();
    assert_eq!(exec_count(), 1);
    assert!(rec_file_len() > 0);
    // Playback=1: Queue_AI reads it back and executes again.
    lists_reset();
    exec_record_reset();
    rec_file_rewind();
    session_set(GameType_GAME_NORMAL as i32, 0, 0, 1, 1, 1, 1, 0, 0, 0);
    queue_ai();
    assert_eq!(exec_count(), 1);
    assert_eq!(exec_whom(0), 0x777);
    assert_eq!(prog_end_count(), 0);
}
