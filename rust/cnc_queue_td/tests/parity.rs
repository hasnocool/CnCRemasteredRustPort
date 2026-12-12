// Parity vs shipped TIBERIANDAWN/QUEUE.CPP + EVENT.CPP constructor semantics.
use cnc_queue_td::*;
use std::ffi::c_void;
static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
fn lock() -> std::sync::MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
fn setup_player() {
    // PlayerPtr = HouseObjs[MULTI1=4]; TD ctors set ID = Houses.ID(PlayerPtr).
    set_player_house(HousesType_HOUSE_MULTI1 as i32);
}

#[test]
fn add_crc_sequence() {
    let _g = lock();
    reset_all();
    let mut crc: u64 = 0;
    add_crc(&mut crc, 0);
    assert_eq!(crc, 0);
    add_crc(&mut crc, 5);
    assert_eq!(crc, 5);
    let mut crc2: u64 = 0x8000_0000;
    add_crc(&mut crc2, 0);
    assert_eq!(crc2, 1); // pinned u32: (0x8000_0000 << 1) wraps to 0, plus hibit 1
    add_crc(&mut crc2, 0xFFFF_FFFF);
    assert_eq!(crc2, 1); // (1 << 1) + 0xFFFF_FFFF wraps to 1 in u32
}

#[test]
fn event_length_table() {
    let _g = lock();
    reset_all();
    // TD EVENT.CPP EventLength[] shipped formulas at stub union widths.
    assert_eq!(event_length_of(0), 0); // EMPTY
    assert_eq!(event_length_of(8), 0); // OPTIONS
    assert_eq!(event_length_of(15), 0); // EXIT
    assert_eq!(event_length_of(20), 0); // FRAMESYNC
    assert_eq!(event_length_of(22), 1); // RESPONSE_TIME = FrameInfo.Delay (u8)
    assert_eq!(event_length_of(23), 8); // FRAMEINFO = u32+u16+u8+pad (pinned)
    assert_eq!(event_length_of(25), 4); // TIMING = u16+u16
    assert_eq!(event_length_of(26), 2); // PROCESS_TIME = u16
    assert_eq!(event_length_of(1), 4); // ALLY = General (int)
    assert_eq!(event_length_of(2), 8); // MEGAMISSION = TARGET+Mission+pad+TARGET+TARGET
    assert_eq!(event_length_of(3), 2); // IDLE = Target (TARGET)
}

#[test]
fn frame_id_executed_masked_to_bitfield_widths() {
    let _g = lock();
    reset_all();
    // TD EVENT.H bitfields Frame:27 ID:4 IsExecuted:1 truncate on write.
    let mut ev: EventClass = unsafe { std::mem::zeroed() };
    event_write_fields(
        &mut ev as *mut EventClass as *mut c_void,
        EventClass_EventType_MEGAMISSION as i32,
        (1 << 27) + 5,
        20,
        7,
        3,
        0x1234,
        MissionType_MISSION_MOVE as i32,
        0x5678,
        0x9ABC,
    );
    let (mut t, mut f, mut id, mut mp, mut ex, mut w, mut m, mut tg, mut d) =
        (0, 0, 0, 0, 0, 0, 0, 0, 0);
    event_read_fields(
        &ev as *const EventClass as *const c_void,
        &mut t,
        &mut f,
        &mut id,
        &mut mp,
        &mut ex,
        &mut w,
        &mut m,
        &mut tg,
        &mut d,
    );
    assert_eq!(f, 5);
    assert_eq!(id, 4);
    assert_eq!(ex, 1);
    assert_eq!(mp, 7);
    assert_eq!(w, 0x1234);
    do_add_raw(
        EventClass_EventType_MEGAMISSION as i32,
        (1 << 27) + 7,
        31,
        2,
        4,
    );
    assert_eq!(do_frame(0), 7);
    assert_eq!(do_id(0), 15);
    assert_eq!(do_executed(0), 0);
    out_add_raw(
        EventClass_EventType_MEGAMISSION as i32,
        (1 << 27) + 9,
        16,
        3,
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
        0x1234,
        MissionType_MISSION_MOVE,
        0x5678,
        0x9ABC
    ));
    assert_eq!(out_count(), 1);
    assert_eq!(out_type(0), EventClass_EventType_MEGAMISSION as i32);
    assert_eq!(out_frame(0), 10);
    assert_eq!(out_id(0), HousesType_HOUSE_MULTI1 as u32); // Houses.ID(PlayerPtr)
    assert_eq!(out_whom(0), 0x1234);
    assert_eq!(out_mission(0), MissionType_MISSION_MOVE as i32);
    assert_eq!(out_target(0), 0x5678);
    assert_eq!(out_dest(0), 0x9ABC);
    assert_eq!(out_mplayer_id(0), 0); // ctor does not set MPlayerID
}

#[test]
fn player_house_id_from_heap() {
    let _g = lock();
    reset_all();
    set_player_house(HousesType_HOUSE_MULTI6 as i32);
    set_frame(7);
    assert!(queue_options());
    assert_eq!(out_id(0), HousesType_HOUSE_MULTI6 as u32);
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
    for i in 0..256u16 {
        assert!(queue_mission(i, MissionType_MISSION_MOVE, 0, 0));
    }
    assert_eq!(out_count(), 256);
    assert!(!queue_mission(999, MissionType_MISSION_MOVE, 0, 0));
}

#[test]
fn queue_ai_normal_executes_and_cleans() {
    let _g = lock();
    reset_all();
    setup_player();
    set_frame(10);
    globals_set(
        GameType_GAME_NORMAL as i32,
        0,
        0,
        0,
        0,
        1,
        0,
        0,
        0,
        7,
        0,
        0,
        0,
    );
    assert!(queue_mission(0x100, MissionType_MISSION_MOVE, 0x200, 0x300));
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
}

#[test]
fn add_uncompressed_sets_frame_id_mplayer() {
    let _g = lock();
    reset_all();
    setup_player();
    set_frame(20);
    globals_set(
        GameType_GAME_NORMAL as i32,
        0,
        0,
        0,
        0,
        1,
        0,
        0,
        0,
        7,
        0,
        0,
        0,
    );
    assert!(queue_mission(
        0xAAAA,
        MissionType_MISSION_GUARD,
        0xBBBB,
        0xCCCC
    ));
    let mut buf = vec![0u8; 8192];
    let n = add_uncompressed_events(buf.as_mut_ptr() as *mut c_void, buf.len() as i32, 5, 0, 10);
    assert_eq!(n, event_size() as i32);
    assert_eq!(do_count(), 1);
    assert_eq!(do_frame(0), 25);
    assert_eq!(do_id(0), HousesType_HOUSE_MULTI1 as u32);
    assert_eq!(do_mplayer_id(0), 7);
    assert_eq!(do_whom(0), 0xAAAA);
    assert_eq!(do_executed(0), 0);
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
        4,
        7,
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
        4,
        7,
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
        4,
        7,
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
    assert_eq!(do_whom(0), 0x1234);
    assert_eq!(do_executed(0), 0);
    assert_eq!(do_mplayer_id(0), 7);
}

#[test]
fn compressed_roundtrip_expands_megamission_run() {
    let _g = lock();
    reset_all();
    setup_player();
    set_frame(40);
    globals_set(
        GameType_GAME_NORMAL as i32,
        0,
        0,
        0,
        CommProtocolType_COMM_PROTOCOL_MULTI_E_COMP as i32,
        1,
        0,
        0,
        0,
        7,
        0,
        0,
        0,
    );
    let hdr = event_data_offset() + frameinfo_size();
    let mut buf = vec![0u8; 8192];
    event_write_fields(
        buf.as_mut_ptr() as *mut c_void,
        EventClass_EventType_FRAMEINFO as i32,
        45,
        4,
        7,
        0,
        0,
        0,
        0,
        0,
    );
    assert!(queue_mission(
        0x1001,
        MissionType_MISSION_MOVE,
        0x2002,
        0x3003
    ));
    assert!(queue_mission(
        0x1002,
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
    assert_eq!(do_count(), 3);
    lists_reset();
    assert_eq!(
        extract_compressed_events(buf.as_mut_ptr() as *mut c_void, n),
        4
    );
    assert_eq!(do_type(0), EventClass_EventType_FRAMEINFO as i32);
    assert_eq!(do_whom(1), 0x1001);
    assert_eq!(do_whom(2), 0x1002);
    assert_eq!(do_mplayer_id(1), 7);
    assert_eq!(do_type(3), EventClass_EventType_OPTIONS as i32);
}

#[test]
fn record_then_playback() {
    let _g = lock();
    reset_all();
    setup_player();
    set_frame(10);
    globals_set(
        GameType_GAME_NORMAL as i32,
        0,
        1,
        0,
        0,
        1,
        0,
        0,
        0,
        7,
        0,
        0,
        0,
    );
    assert!(queue_mission(
        0x777,
        MissionType_MISSION_ATTACK,
        0x888,
        0x999
    ));
    exec_record_reset();
    queue_ai();
    assert_eq!(exec_count(), 1);
    assert!(rec_file_len() > 0);
    lists_reset();
    exec_record_reset();
    rec_file_rewind();
    globals_set(
        GameType_GAME_NORMAL as i32,
        1,
        0,
        0,
        0,
        1,
        0,
        0,
        0,
        7,
        0,
        0,
        0,
    );
    queue_ai();
    assert_eq!(exec_count(), 1);
    assert_eq!(exec_whom(0), 0x777);
}

#[test]
fn multiplayer_solo_sends_and_queues_future_event() {
    let _g = lock();
    reset_all();
    setup_player();
    set_frame(10);
    globals_set(
        GameType_GAME_IPX as i32,
        0,
        0,
        0,
        CommProtocolType_COMM_PROTOCOL_SINGLE_NO_COMP as i32,
        1,
        5,
        6,
        1,
        7,
        0,
        0,
        0,
    );
    set_mplayer_id(0, 7);
    set_mplayer_house(0, HousesType_HOUSE_MULTI1 as i32);
    house_set(
        HousesType_HOUSE_MULTI1 as i32,
        true,
        false,
        0,
        std::ptr::null(),
    );
    let mut meta = vec![0u8; 8192];
    set_meta(meta.as_mut_ptr() as *mut c_void, meta.len() as i32);
    let ids = [7i32];
    conn_setup(1, ids.as_ptr());
    assert!(queue_mission(
        0x4321,
        MissionType_MISSION_MOVE,
        0x1111,
        0x2222
    ));
    exec_record_reset();
    queue_ai();
    assert_eq!(out_count(), 0);
    assert_eq!(do_count(), 1);
    assert_eq!(do_frame(0), 15); // Frame + MPlayerMaxAhead
    assert_eq!(do_id(0), HousesType_HOUSE_MULTI1 as u32);
    assert_eq!(do_mplayer_id(0), 7);
    assert_eq!(exec_count(), 0); // not due yet
    assert_eq!(conn_send_count(), 1);
    assert_eq!(conn_last_send_len(), 2 * event_size() as i32);
    assert_eq!(conn_last_ack(), 0);
}

#[test]
fn print_crcs_writes_file() {
    let _g = lock();
    reset_all();
    setup_player();
    set_frame(37);
    unsafe extern "C" {
        fn srand(seed: u32);
    }
    unsafe {
        let mut inf: InfantryClass = std::mem::zeroed();
        inf.Coord = 0x1234;
        inf.PrimaryFacing = FacingType_FACING_E;
        inf.Mission = MissionType_MISSION_MOVE;
        inf.IOwner = HousesType_HOUSE_MULTI1;
        inf.IRTTI = RTTIType_RTTI_INFANTRY;
        inf.IType = 5;
        let mut ty: InfantryTypeClass = std::mem::zeroed();
        ty.Type = 5;
        inf.Class = &mut ty;
        heap_add_infantry(&mut inf as *mut InfantryClass as *mut c_void);
        srand(1);
        print_crcs(std::ptr::null_mut());
        let text = std::fs::read_to_string("CRC05.TXT").expect("CRC05.TXT written");
        std::fs::remove_file("CRC05.TXT").ok();
        assert!(text.contains("CRC[0]=0"), "{text}");
        assert!(text.contains("MULTI1 INFANTRY"), "{text}");
        assert!(text.contains("COORD:1234"), "{text}");
        assert!(text.contains("My Frame:37"), "{text}");
    }
}
