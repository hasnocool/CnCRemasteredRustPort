//! Parity pins for `DDEServerClass` (`TIBERIANDAWN/CCDDE.CPP` / `CCDDE.H`),
//! read off the shipped source. The C++ differential harness
//! (`cpp/harness/ccdde_td_diff.cpp`) compares the same behaviour against
//! the extraction over the DDEML/`TimerClass` recorder stub.
//!
//! The recorder and the globals (`DDE_Class`, `GameTimer`, ...) are
//! process globals, so the scenario runs as one sequential test.

use cnc_ccdde_td::{
    anon_9_DDE_CONNECTION_FAILED, anon_9_DDE_PACKET_GAME_RESULTS, anon_9_DDE_PACKET_HEART_BEAT,
    anon_9_DDE_PACKET_START_MPLAYER_GAME, anon_9_DDE_TICKLE, callback, cc95_already_running_get,
    cc95_already_running_set, connect_result_set, create, dde_callback, dde_class_get,
    delete_mplayer_game_info, destroy, disable, disconnect_result_set, enable, game_timer_get,
    game_timer_in_use_set, get_mplayer_game_info, get_mplayer_game_info_length, global_server,
    global_server_init, id_inst_set, process_pokes_get, record_get, record_reset,
    send_data_to_dde_server, time_since_heartbeat, timer_ticks_set, transact_result_set, CF_TEXT,
    DDE_ADVISE_CONNECT, DDE_ADVISE_DISCONNECT, XTYP_POKE,
};
use std::ffi::c_void;

fn sentinel(v: usize) -> *mut c_void {
    v as *mut c_void
}

fn debug_msg(i: usize) -> String {
    let rec = unsafe { &*record_get() };
    let bytes: Vec<u8> = rec.DebugMsgs[i]
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| c as u8)
        .collect();
    String::from_utf8(bytes).unwrap()
}

fn packet(payload: &[u8], packet_type: u32) -> Vec<u8> {
    let total = (payload.len() + 8) as u32;
    let mut buf = Vec::with_capacity(total as usize);
    buf.extend_from_slice(&total.swap_bytes().to_ne_bytes());
    buf.extend_from_slice(&packet_type.swap_bytes().to_ne_bytes());
    buf.extend_from_slice(payload);
    buf
}

#[test]
fn constants() {
    assert_eq!(anon_9_DDE_PACKET_START_MPLAYER_GAME, 0);
    assert_eq!(anon_9_DDE_PACKET_GAME_RESULTS, 1);
    assert_eq!(anon_9_DDE_PACKET_HEART_BEAT, 2);
    assert_eq!(anon_9_DDE_TICKLE, 3);
    assert_eq!(anon_9_DDE_CONNECTION_FAILED, 4);
    assert_eq!(DDE_ADVISE_CONNECT, -1);
    assert_eq!(DDE_ADVISE_DISCONNECT, -2);
    assert_eq!(CF_TEXT, 1);
    assert_eq!(XTYP_POKE, 0x0190);
}

#[test]
fn sequential_scenario() {
    // --- constructor, connect fails: CC95AlreadyRunning stays clear ---
    record_reset();
    cc95_already_running_set(0);
    id_inst_set(0x77);
    let server = create();
    assert!(!server.is_null());
    unsafe {
        assert!((*server).MPlayerGameInfo.is_null());
        assert_eq!((*server).MPlayerGameInfoLength, 0);
        assert_eq!((*server).IsEnabled, 1);
        let rec = &*record_get();
        assert_eq!(rec.InstCtorCalls, 1);
        let n1: Vec<u8> = rec
            .InstCtorName1
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c as u8)
            .collect();
        let n2: Vec<u8> = rec
            .InstCtorName2
            .iter()
            .take_while(|&&c| c != 0)
            .map(|&c| c as u8)
            .collect();
        assert_eq!(n1, b"CONQUER");
        assert_eq!(n2, b"WCHAT");
        assert_eq!(rec.EnableCbCalls, 1);
        assert_eq!(rec.EnableCbLast, 1);
        assert_eq!(rec.ConnectCalls, 1);
    }
    assert_eq!(process_pokes_get(), 1);
    assert_eq!(cc95_already_running_get(), 0);
    assert!(!dde_class_get().is_null());

    // --- constructor, connect succeeds: CC95AlreadyRunning set ---
    record_reset();
    connect_result_set(sentinel(0xC1));
    disconnect_result_set(1);
    let server2 = create();
    assert_eq!(cc95_already_running_get(), 1);
    assert_eq!(unsafe { (*record_get()).DisconnectCalls }, 1);
    // Clean up the second server's DDE_Class via destroy would free
    // the global; keep server (first) for the packet scenarios and
    // point DDE_Class at a fresh instance below as needed.

    // --- Enable/Disable toggle ---
    record_reset();
    disable(server);
    assert_eq!(unsafe { (*server).IsEnabled }, 0);
    assert_eq!(process_pokes_get(), 0);
    assert_eq!(unsafe { (*record_get()).EnableCbLast }, 0);
    enable(server);
    assert_eq!(unsafe { (*server).IsEnabled }, 1);
    assert_eq!(process_pokes_get(), 1);
    // Enabling again is a no-op (no second callback enable).
    let before = unsafe { (*record_get()).EnableCbCalls };
    enable(server);
    assert_eq!(unsafe { (*record_get()).EnableCbCalls }, before);

    // --- advisories ---
    record_reset();
    assert_eq!(callback(server, std::ptr::null_mut(), -1), 1);
    assert_eq!(
        debug_msg(0),
        "C&C95 - DDE advisory: client connect detected."
    );
    assert_eq!(callback(server, std::ptr::null_mut(), -2), 1);
    assert_eq!(
        debug_msg(1),
        "C&C95 - DDE advisory: client disconnect detected."
    );
    assert_eq!(callback(server, std::ptr::null_mut(), -3), 0);
    assert_eq!(
        debug_msg(2),
        "C&C95 - DDE advisory: Unknown DDE advise type."
    );

    // --- short packet ---
    record_reset();
    let mut short = [0u8; 7];
    assert_eq!(callback(server, short.as_mut_ptr(), 7), 0);
    assert_eq!(debug_msg(0), "C&C95 - Received invalid packet.");

    // --- start-game packet ---
    let payload = b"[MultiPlayer]\nSide=USSR\n";
    let mut pkt = packet(payload, anon_9_DDE_PACKET_START_MPLAYER_GAME);
    record_reset();
    unsafe { (*server).LastHeartbeat = 999 };
    assert_eq!(callback(server, pkt.as_mut_ptr(), pkt.len() as i64), 1);
    assert_eq!(debug_msg(0), "C&C95 - Received start game packet.");
    assert_eq!(get_mplayer_game_info_length(server), payload.len() as i32);
    assert_eq!(unsafe { (*server).LastHeartbeat }, 0);
    let info = get_mplayer_game_info(server);
    assert!(!info.is_null());
    let got = unsafe { std::slice::from_raw_parts(info as *const u8, payload.len() + 1) };
    assert_eq!(&got[..payload.len()], payload);
    assert_eq!(got[payload.len()], 0);

    // --- tickle leaves the info alone ---
    let mut tickle = packet(&[], anon_9_DDE_TICKLE);
    record_reset();
    assert_eq!(
        callback(server, tickle.as_mut_ptr(), tickle.len() as i64),
        1
    );
    assert_eq!(debug_msg(0), "C&C95 - Received 'tickle' packet.");
    assert_eq!(get_mplayer_game_info(server), info);

    // --- heart-beat with the timer in use ---
    game_timer_in_use_set(1);
    unsafe {
        (*game_timer_get()).Accumulated = 0;
        (*game_timer_get()).Started = 1;
    }
    timer_ticks_set(5000);
    let mut beat = packet(&[], anon_9_DDE_PACKET_HEART_BEAT);
    record_reset();
    timer_ticks_set(5000);
    assert_eq!(callback(server, beat.as_mut_ptr(), beat.len() as i64), 1);
    assert_eq!(debug_msg(0), "C&C95 - Received heart beat packet.");
    assert_eq!(unsafe { (*server).LastHeartbeat }, 5000);
    timer_ticks_set(5100);
    assert_eq!(time_since_heartbeat(server), 100);

    // --- heart-beat with the timer not in use ---
    game_timer_in_use_set(0);
    assert_eq!(callback(server, beat.as_mut_ptr(), beat.len() as i64), 1);
    assert_eq!(unsafe { (*server).LastHeartbeat }, 0);

    // --- unrecognised packet type still returns TRUE ---
    record_reset();
    let mut unknown = packet(&[1, 2, 3], 99);
    assert_eq!(
        callback(server, unknown.as_mut_ptr(), unknown.len() as i64),
        1
    );
    assert_eq!(debug_msg(0), "C&C95 - Received unrecognised packet.");

    // --- delete clears the pointer, not the length ---
    delete_mplayer_game_info(server);
    assert!(get_mplayer_game_info(server).is_null());
    assert_eq!(get_mplayer_game_info_length(server), payload.len() as i32);

    // --- Send_Data_To_DDE_Server: connect failure ---
    let dde_class = dde_class_get();
    assert!(!dde_class.is_null());
    unsafe {
        (*dde_class).remote_name = sentinel(0xE1);
        (*dde_class).poke_topic = sentinel(0xE0);
    }
    record_reset();
    let mut out_data = *b"PING";
    assert_eq!(
        send_data_to_dde_server(out_data.as_mut_ptr() as *mut _, 4, 2),
        0
    );
    assert_eq!(debug_msg(0), "C&C95 - Failed to connect for POKE!");
    assert_eq!(unsafe { (*record_get()).TransactCalls }, 0);

    // --- Send_Data_To_DDE_Server: success frames length+type ---
    record_reset();
    connect_result_set(sentinel(0xC2));
    transact_result_set(sentinel(0xD0));
    disconnect_result_set(1);
    assert_eq!(
        send_data_to_dde_server(out_data.as_mut_ptr() as *mut _, 4, 2),
        1
    );
    unsafe {
        let rec = &*record_get();
        assert_eq!(rec.ConnectName, sentinel(0xE1));
        assert_eq!(rec.TransactCalls, 1);
        assert_eq!(rec.TransactLen, 12);
        assert_eq!(rec.TransactFormat, CF_TEXT);
        assert_eq!(rec.TransactType, XTYP_POKE);
        assert_eq!(rec.TransactTimeout, 60_000);
        let framed = packet(b"PING", 2);
        assert_eq!(&rec.TransactData[..12], &framed[..]);
        assert_eq!(rec.DisconnectCalls, 1);
        assert_eq!(rec.DisconnectHandle, sentinel(0xC2));
    }

    // --- Send_Data_To_DDE_Server: poke failure ---
    record_reset();
    connect_result_set(sentinel(0xC3));
    disconnect_result_set(1);
    assert_eq!(
        send_data_to_dde_server(out_data.as_mut_ptr() as *mut _, 4, 2),
        0
    );
    assert_eq!(debug_msg(0), "C&C95 - POKE failed!\n");
    assert_eq!(unsafe { (*record_get()).DisconnectCalls }, 1);

    // --- global wrapper + global server ---
    record_reset();
    let g = global_server_init();
    assert_eq!(g, global_server());
    assert_eq!(unsafe { (*g).IsEnabled }, 1);
    record_reset();
    assert_eq!(dde_callback(std::ptr::null_mut(), -1), 1);
    assert_eq!(
        debug_msg(0),
        "C&C95 - DDE advisory: client connect detected."
    );

    // --- GameTimer fields untouched by GameTimerInUse setter shape ---
    let gt = game_timer_get();
    assert!(!gt.is_null());

    // --- destroy: DdeUninitialize(id_inst) via the DDE_Class delete ---
    id_inst_set(0x99);
    record_reset();
    destroy(server2);
    let rec = unsafe { &*record_get() };
    assert_eq!(rec.UninitCalls, 1);
    assert_eq!(rec.UninitId, 0x99);
}
