//! `NETDLG.CPP` reference tests.
//!
//! Every value here is pinned by the differential harness
//! (`cpp/harness/netdlg_diff.cpp`), which drives the original C++ and this
//! translation over the same calls and compares the results.
//!
//! The shipped unit is six `//PG` stub definitions (measured: 6 own live
//! lines; the remaining ~7,700 lines are `#if (0)` to EOF and stay compiled
//! out). So the parity surface is exactly the stubs' shipped behaviour:
//! `Destroy_Connection` does nothing, and the five predicates all answer
//! `false` -- for null and non-null packet/address pointers alike, since
//! `Process_Global_Packet` never dereferences either argument.

use cnc_netdlg::{
    client_remote_connect, destroy_connection, init_network, process_global_packet, remote_connect,
    server_remote_connect, GlobalPacketType, IPXAddressClass,
};

/// All five predicates answer `false`, as the shipped stubs do.
#[test]
fn every_predicate_answers_false() {
    assert!(!client_remote_connect(), "Client_Remote_Connect stub");
    assert!(!server_remote_connect(), "Server_Remote_Connect stub");
    assert!(!init_network(), "Init_Network stub");
    assert!(!remote_connect(), "Remote_Connect stub");
    assert!(
        !unsafe { process_global_packet(std::ptr::null_mut(), std::ptr::null_mut()) },
        "Process_Global_Packet stub, null arguments"
    );
}

/// `Process_Global_Packet` ignores its arguments: real (opaque) packet and
/// address values get the same `false` as nulls.
#[test]
fn process_global_packet_ignores_its_arguments() {
    let mut packet = GlobalPacketType;
    let mut address = IPXAddressClass;
    assert!(!unsafe { process_global_packet(&mut packet, &mut address) });
    assert!(!unsafe { process_global_packet(&mut packet, std::ptr::null_mut()) });
    assert!(!unsafe { process_global_packet(std::ptr::null_mut(), &mut address) });
}

/// `Destroy_Connection`'s shipped body is empty: no `(id, error)` pair has
/// an observable effect. (The call itself is the parity surface -- the
/// harness calls both sides over the same pairs.)
#[test]
fn destroy_connection_is_a_noop_for_any_pair() {
    for (id, error) in [(0, 0), (1, 0), (0, 1), (-1, -1), (i32::MIN, i32::MAX)] {
        destroy_connection(id, error);
    }
}
