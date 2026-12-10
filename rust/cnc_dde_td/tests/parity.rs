//! Parity pins for `Instance_Class` (`TIBERIANDAWN/DDE.CPP` / `DDE.H`), read
//! off the shipped source. The C++ differential harness
//! (`cpp/harness/dde_td_diff.cpp`) compares the same behaviour against
//! the extraction over the DDEML recorder stub.
//!
//! The recorder and the static members are process globals, so the
//! stateful scenario runs as one sequential test.

use cnc_dde_td::{
    ascii_name_get, close_poke_connection, connect_result_set, create, dde_callback, destroy,
    disconnect_result_set, enable_callback, id_inst_get, id_inst_set, open_poke_connection,
    poke_server, process_pokes_get, process_pokes_set, record_get, record_reset,
    test_server_running, transact_result_set, CNC_DDE_TD_Record, CF_TEXT, DDE_ADVISE_CONNECT,
    DDE_ADVISE_DISCONNECT, POKE_TIMEOUT, XTYP_POKE,
};
use std::ffi::c_void;

fn sentinel(v: usize) -> *mut c_void {
    v as *mut c_void
}

#[test]
fn constants() {
    assert_eq!(DDE_ADVISE_CONNECT, -1);
    assert_eq!(DDE_ADVISE_DISCONNECT, -2);
    assert_eq!(CF_TEXT, 1);
    assert_eq!(XTYP_POKE, 0x0190);
    assert_eq!(POKE_TIMEOUT, 60_000);
}

#[test]
fn dde_callback_live_body_returns_null() {
    // DDE.CPP:361-373: touch the parameters, return NULL. The switch
    // below the return is #if (0).
    for event in [0u32, 1, 0x0190, 0xFFFF] {
        let r = dde_callback(
            event,
            CF_TEXT,
            sentinel(0xA1),
            sentinel(0xA2),
            sentinel(0xA3),
            sentinel(0xA4),
            111,
            222,
        );
        assert!(r.is_null(), "event {event:#x}");
    }
}

#[test]
fn sequential_scenario() {
    record_reset();
    id_inst_set(0x1234);
    process_pokes_set(0);

    // Constructor (DDE.CPP:81-86): early return, touches no field.
    let inst = create(
        c"REDALERT".as_ptr() as *const _,
        c"WCHAT".as_ptr() as *const _,
    );
    assert!(!inst.is_null());
    unsafe {
        assert!((*inst).conv_handle.is_null());
        assert!((*inst).dde_error == 0);
        assert!((*inst).local_name.is_null());
        assert!((*inst).remote_name.is_null());
        assert!((*inst).poke_topic.is_null());
        assert!((*inst).instance.is_null());
        assert!((*inst).hwnd.is_null());
    }
    assert_eq!(id_inst_get(), 0x1234);
    // Win32 DWORD widths (DDE.H:85,145-146,155): recorder DWORD fields
    // are u32, so the shared record layout packs them at 4-byte offsets.
    assert_eq!(std::mem::offset_of!(CNC_DDE_TD_Record, UninitId), 4);
    assert_eq!(std::mem::offset_of!(CNC_DDE_TD_Record, ConnectId), 16);
    assert_eq!(std::mem::offset_of!(CNC_DDE_TD_Record, TransactLen), 80);
    assert_eq!(
        std::mem::offset_of!(CNC_DDE_TD_Record, TransactTimeout),
        112
    );
    assert_eq!(std::mem::size_of_val(&CNC_DDE_TD_Record::default()), 200);
    id_inst_set(u32::MAX);
    assert_eq!(id_inst_get(), u32::MAX);
    id_inst_set(0x1234);
    assert_eq!(process_pokes_get(), 0);
    // ascii_name is zero-filled storage; the dead constructor path is
    // the only writer and it never runs.
    let ascii = unsafe { std::slice::from_raw_parts(ascii_name_get() as *const u8, 32) };
    assert!(ascii.iter().all(|&b| b == 0));
    // Enable_Callback echoes its argument into the static (DDE.CPP:170-174).
    assert_eq!(enable_callback(inst, 1), 1);
    assert_eq!(process_pokes_get(), 1);
    assert_eq!(enable_callback(inst, 0), 0);
    assert_eq!(process_pokes_get(), 0);

    // Open_Poke_Connection success (DDE.CPP:254-268).
    unsafe { (*inst).poke_topic = sentinel(0xB0) };
    record_reset();
    connect_result_set(sentinel(0xC0FFEE));
    id_inst_set(0x1234);
    assert_eq!(open_poke_connection(inst, sentinel(0xB1)), 1);
    unsafe {
        assert_eq!((*inst).conv_handle, sentinel(0xC0FFEE));
        let rec = &*record_get();
        assert_eq!(rec.ConnectCalls, 1);
        assert_eq!(rec.ConnectId, 0x1234);
        assert_eq!(rec.ConnectName, sentinel(0xB1));
        assert_eq!(rec.ConnectTopic, sentinel(0xB0));
        assert!(rec.ConnectContext.is_null());
    }

    // Poke_Server (DDE.CPP:317-334): CF_TEXT / XTYP_POKE / 60000 ms.
    let mut data = [0xDEu8, 0xAD, 0xBE, 0xEF, 0x01, 0x02];
    record_reset();
    transact_result_set(sentinel(0xD0));
    assert_eq!(poke_server(inst, data.as_mut_ptr(), data.len() as u32), 1);
    unsafe {
        let rec = &*record_get();
        assert_eq!(rec.TransactCalls, 1);
        assert_eq!(rec.TransactLen, 6);
        assert_eq!(rec.TransactConv, sentinel(0xC0FFEE));
        assert_eq!(rec.TransactTopic, sentinel(0xB0));
        assert_eq!(rec.TransactFormat, CF_TEXT);
        assert_eq!(rec.TransactType, XTYP_POKE);
        assert_eq!(rec.TransactTimeout, POKE_TIMEOUT);
        assert_eq!(&rec.TransactData[..6], &data[..]);
    }
    transact_result_set(std::ptr::null_mut());
    assert_eq!(poke_server(inst, data.as_mut_ptr(), 6), 0);

    // Close_Poke_Connection with a handle (DDE.CPP:286-296).
    record_reset();
    disconnect_result_set(1);
    assert_eq!(close_poke_connection(inst), 1);
    unsafe {
        assert!((*inst).conv_handle.is_null());
        let rec = &*record_get();
        assert_eq!(rec.DisconnectCalls, 1);
        assert_eq!(rec.DisconnectHandle, sentinel(0xC0FFEE));
    }
    // Close with no handle: TRUE, no DdeDisconnect.
    record_reset();
    assert_eq!(close_poke_connection(inst), 1);
    assert_eq!(unsafe { (*record_get()).DisconnectCalls }, 0);

    // Test_Server_Running: open+close on success, bare FALSE on failure.
    record_reset();
    connect_result_set(sentinel(0xC1));
    disconnect_result_set(1);
    assert_eq!(test_server_running(inst, sentinel(0xB2)), 1);
    unsafe {
        let rec = &*record_get();
        assert_eq!(rec.ConnectCalls, 1);
        assert_eq!(rec.DisconnectCalls, 1);
        assert_eq!(rec.DisconnectHandle, sentinel(0xC1));
        assert!((*inst).conv_handle.is_null());
    }
    record_reset();
    assert_eq!(test_server_running(inst, sentinel(0xB2)), 0);
    unsafe {
        let rec = &*record_get();
        assert_eq!(rec.ConnectCalls, 1);
        assert_eq!(rec.DisconnectCalls, 0);
    }

    // Open failure leaves conv_handle NULL and reports FALSE.
    record_reset();
    assert_eq!(open_poke_connection(inst, sentinel(0xB3)), 0);
    assert!(unsafe { (*inst).conv_handle.is_null() });

    // Destructor (DDE.CPP:148-151): DdeUninitialize(id_inst).
    id_inst_set(0x5678);
    record_reset();
    destroy(inst);
    unsafe {
        let rec = &*record_get();
        assert_eq!(rec.UninitCalls, 1);
        assert_eq!(rec.UninitId, 0x5678);
    }
}
