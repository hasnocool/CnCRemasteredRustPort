//! `IPXGlobalConnClass` from `REDALERT/IPXGCONN.CPP`, checked against the
//! shipped source.
//!
//! Every expectation is read off the shipped function and is also compared
//! against the C++ extraction by `cpp/harness/ipxgconn_diff.cpp`.
//!
//! The class's static state (`Socket`, `ConnectionNum`, `Configured`, ...) and
//! the stub ABI's knobs are process-wide, so each test takes one mutex and
//! resets both first.

use cnc_ipxgconn::*;
use std::sync::Mutex;

static STATE: Mutex<()> = Mutex::new(());

fn fresh() -> std::sync::MutexGuard<'static, ()> {
    let guard = STATE.lock().unwrap_or_else(|e| e.into_inner());
    reset_class_state();
    reset_stub();
    guard
}

fn addr(net: [u8; 4], node: [u8; 6]) -> Address {
    Address { network: net, node }
}

fn make() -> GlobalConn {
    GlobalConn::new(4, 4, 64, COMMAND_AND_CONQUER)
}

fn header(magic: u16, code: u8, id: u32, product: u16) -> GlobalHeaderType {
    GlobalHeaderType {
        Header: CommHeaderType {
            MagicNumber: magic,
            Code: code,
            PacketID: id,
        },
        ProductID: product,
    }
}

fn packet_bytes(packet: &mut GlobalHeaderType) -> &mut [u8] {
    unsafe {
        std::slice::from_raw_parts_mut(
            packet as *mut GlobalHeaderType as *mut u8,
            std::mem::size_of::<GlobalHeaderType>(),
        )
    }
}

const DATA_ACK: u8 = ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as u8;
const DATA_NOACK: u8 = ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK as u8;
const ACK: u8 = ConnectionClass_ConnectionEnum_PACKET_ACK as u8;

/// `IPXGCONN.CPP:68-100`: the constructor chains to the base with the packet
/// length adjusted by the global header, and stores the product id.
#[test]
fn the_constructor_sizes_the_packet_for_the_global_header() {
    let _g = fresh();
    let conn = make();
    assert_eq!(conn.product_id(), COMMAND_AND_CONQUER);
    assert_eq!(conn.magic_num(), GLOBAL_MAGICNUM);
    assert_eq!(conn.magic_num(), 0x1235);
    assert_eq!(conn.max_packet_len(), 64 + GLOBAL_HEADER_LEN);
    assert_eq!(conn.max_packet_len(), 76);
    assert_eq!(conn.is_bridge(), 0);
    assert_eq!(conn.send_total(), 0);
    assert_eq!(conn.num_send(), 0);
    assert_eq!(conn.num_receive(), 0);
}

/// `IPXGCONN.CPP:118-167`: `Send_Packet` writes the header, the product id and
/// the application body, and queues the destination address as extra data.
#[test]
fn send_packet_builds_and_queues_the_global_header() {
    let _g = fresh();
    let mut conn = make();
    let target = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut body = *b"hello";
    assert_eq!(conn.send_packet(&mut body, Some(&target), true), 1);
    assert_eq!(conn.num_send(), 1);
    assert_eq!(conn.send_total(), 1);
    assert_eq!(conn.send_entry_byte(0, 0), 0x35);
    assert_eq!(conn.send_entry_byte(0, 1), 0x12);
    assert_eq!(conn.send_entry_byte(0, 2), DATA_ACK);
    assert_eq!(conn.send_entry_byte(0, 4), 0); // PacketID = Send_Total before queue
    assert_eq!(conn.send_entry_byte(0, 8), 0x01); // COMMAND_AND_CONQUER low byte
    assert_eq!(conn.send_entry_byte(0, 9), 0xaa);
    assert_eq!(conn.send_entry_byte(0, 12), b'h');
    assert_eq!(conn.send_entry_byte(0, 16), b'o');
    for (i, byte) in target.network.iter().enumerate() {
        assert_eq!(conn.send_entry_extra_byte(0, i as i32), *byte);
    }
    for (i, byte) in target.node.iter().enumerate() {
        assert_eq!(conn.send_entry_extra_byte(0, 4 + i as i32), *byte);
    }
}

/// `IPXGCONN.CPP:152-160`: no address means the shipped default (broadcast)
/// address in the extra buffer, and an ACK-requested broadcast is still a
/// NOACK packet.
#[test]
fn a_null_destination_is_broadcast_and_never_ack_requested() {
    let _g = fresh();
    let mut conn = make();
    let mut body = *b"x";
    assert_eq!(conn.send_packet(&mut body, None, true), 1);
    assert_eq!(conn.send_entry_byte(0, 2), DATA_NOACK);
    for offset in 0..ADDRESS_LEN {
        assert_eq!(conn.send_entry_extra_byte(0, offset), 0xff);
    }
}

/// `IPXGCONN.CPP:139-143`: the packet id is `Queue->Send_Total()`, read before
/// the queue increments it.
#[test]
fn each_queued_packet_takes_the_next_send_total() {
    let _g = fresh();
    let mut conn = make();
    let mut first = *b"a";
    let mut second = *b"b";
    assert_eq!(conn.send_packet(&mut first, None, false), 1);
    assert_eq!(conn.send_packet(&mut second, None, false), 1);
    assert_eq!(conn.send_entry_byte(0, 4), 0);
    assert_eq!(conn.send_entry_byte(1, 4), 1);
    assert_eq!(conn.send_total(), 2);
}

/// `IPXGCONN.CPP:203-206`: a wrong magic number is ignored.
#[test]
fn receive_packet_rejects_a_foreign_magic_number() {
    let _g = fresh();
    let mut conn = make();
    let sender = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(0x9999, DATA_ACK, 0, COMMAND_AND_CONQUER);
    assert_eq!(conn.receive_packet(packet_bytes(&mut packet), &sender), 0);
    assert_eq!(conn.num_receive(), 0);
    assert_eq!(send_calls(), 0);
}

/// `IPXGCONN.CPP:274-280`: DATA_NOACK queues the packet with the sender's
/// address as extra data and sends no ACK.
#[test]
fn receive_data_noack_queues_without_ack() {
    let _g = fresh();
    let mut conn = make();
    let sender = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_NOACK, 7, COMMAND_AND_CONQUER);
    assert_eq!(conn.receive_packet(packet_bytes(&mut packet), &sender), 1);
    assert_eq!(conn.num_receive(), 1);
    assert_eq!(conn.receive_entry_byte(0, 0), 0x35);
    assert_eq!(conn.receive_entry_byte(0, 2), DATA_NOACK);
    for (i, byte) in sender.network.iter().enumerate() {
        assert_eq!(conn.receive_entry_extra_byte(0, i as i32), *byte);
    }
    for (i, byte) in sender.node.iter().enumerate() {
        assert_eq!(conn.receive_entry_extra_byte(0, 4 + i as i32), *byte);
    }
    assert_eq!(send_calls(), 0);
    assert_eq!(broadcast_calls(), 0);
}

/// `IPXGCONN.CPP:215-271`: DATA_ACK queues the packet and immediately sends a
/// `GlobalHeaderType` ACK to the sender.
#[test]
fn receive_data_ack_queues_and_sends_the_ack() {
    let _g = fresh();
    let mut conn = make();
    let sender = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_ACK, 0x11223344, COMMAND_AND_CONQUER);
    assert_eq!(conn.receive_packet(packet_bytes(&mut packet), &sender), 1);
    assert_eq!(conn.num_receive(), 1);
    assert_eq!(send_calls(), 1);
    assert_eq!(send_len(), GLOBAL_HEADER_LEN);
    assert_eq!(send_byte(0), 0x35);
    assert_eq!(send_byte(1), 0x12);
    assert_eq!(send_byte(2), ACK);
    assert_eq!(send_byte(4), 0x44);
    assert_eq!(send_byte(5), 0x33);
    assert_eq!(send_byte(6), 0x22);
    assert_eq!(send_byte(7), 0x11);
    assert_eq!(send_byte(8), 0x01);
    assert_eq!(send_byte(9), 0xaa);
    assert_eq!(send_dest_byte(0), 5);
    assert_eq!(send_dest_byte(5), 10);
    assert_eq!(send_net_byte(0), 1);
}

/// `IPXGCONN.CPP:215-271`: a duplicate DATA_ACK is not queued again, but it is
/// still acknowledged.
#[test]
fn a_duplicate_data_ack_is_detected_and_acked_again() {
    let _g = fresh();
    let mut conn = make();
    let sender = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_ACK, 0x11223344, COMMAND_AND_CONQUER);
    assert_eq!(conn.receive_packet(packet_bytes(&mut packet), &sender), 1);
    assert_eq!(conn.receive_packet(packet_bytes(&mut packet), &sender), 1);
    assert_eq!(conn.num_receive(), 1);
    assert_eq!(send_calls(), 2);
}

/// `IPXGCONN.CPP:286-310`: an ACK marks the matching DATA_ACK send entry, and
/// only when the entry's own code is DATA_ACK.
#[test]
fn an_ack_marks_the_matching_send_entry() {
    let _g = fresh();
    let mut conn = make();
    let target = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut body = *b"payload";
    assert_eq!(conn.send_packet(&mut body, Some(&target), true), 1);
    let sender = addr([9, 9, 9, 9], [8, 8, 8, 8, 8, 8]);
    let mut ack = header(GLOBAL_MAGICNUM, ACK, 0, COMMAND_AND_CONQUER);
    assert_eq!(conn.receive_packet(packet_bytes(&mut ack), &sender), 1);
    assert_eq!(conn.send_entry_is_ack(0), 1);
    assert_eq!(conn.num_receive(), 0);

    // A NOACK entry is not marked by an ACK with the same id.
    let mut conn = make();
    let mut body = *b"payload";
    assert_eq!(conn.send_packet(&mut body, Some(&target), false), 1);
    let mut ack = header(GLOBAL_MAGICNUM, ACK, 0, COMMAND_AND_CONQUER);
    assert_eq!(conn.receive_packet(packet_bytes(&mut ack), &sender), 1);
    assert_eq!(conn.send_entry_is_ack(0), 0);
}

/// `IPXGCONN.CPP:340-387`: `Get_Packet` returns the body, sender address and
/// product id, and marks the entry read.
#[test]
fn get_packet_returns_the_body_and_sender() {
    let _g = fresh();
    let mut conn = make();
    let sender = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_NOACK, 3, 0xaa01);
    assert_eq!(conn.receive_packet(packet_bytes(&mut packet), &sender), 1);
    let mut out = [0u8; 64];
    let (len, address, product) = conn.get_packet(&mut out).expect("packet");
    assert_eq!(len, 0);
    assert_eq!(address, sender);
    assert_eq!(product, 0xaa01);
    assert_eq!(conn.receive_entry_is_read(0), 1);
    assert!(conn.get_packet(&mut out).is_none());
}

/// `IPXGCONN.CPP:351-353`: an empty receive queue answers false.
#[test]
fn get_packet_on_an_empty_queue_is_none() {
    let _g = fresh();
    let mut conn = make();
    assert!(conn.get_packet(&mut [0u8; 8]).is_none());
}

/// `IPXGCONN.CPP:402-448`: a broadcast destination goes through `Broadcast`.
#[test]
fn send_broadcasts_a_broadcast_destination() {
    let _g = fresh();
    let mut conn = make();
    set_broadcast_result(1);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_NOACK, 0, 0xaa01);
    assert_eq!(
        conn.send(packet_bytes(&mut packet), &Address::broadcast()),
        1
    );
    assert_eq!(broadcast_calls(), 1);
    assert_eq!(broadcast_len(), GLOBAL_HEADER_LEN);
    assert_eq!(send_calls(), 0);
}

/// `IPXGCONN.CPP:420-444`: a unicast destination uses `Send_To`, and a
/// logged-out connection makes the destination node the immediate address.
#[test]
fn send_unicasts_to_the_embedded_address() {
    let _g = fresh();
    let mut conn = make();
    set_send_result(1);
    let target = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_ACK, 0, 0xaa01);
    assert_eq!(conn.send(packet_bytes(&mut packet), &target), 1);
    assert_eq!(send_calls(), 1);
    assert_eq!(send_len(), GLOBAL_HEADER_LEN);
    for (i, byte) in target.node.iter().enumerate() {
        assert_eq!(send_dest_byte(i as i32), *byte);
    }
    for (i, byte) in target.network.iter().enumerate() {
        assert_eq!(send_net_byte(i as i32), *byte);
    }
}

/// `IPXGCONN.CPP:432-438`: a bridge match sends to `BridgeNode` instead of the
/// destination node, while `net`/`node` still come from the address.
#[test]
fn a_bridge_match_sends_to_the_bridge_node() {
    let _g = fresh();
    let mut conn = make();
    configure(0x4321, 0, 0, 64);
    set_local_target(0, [0xde, 0xad, 0xbe, 0xef, 0x00, 0x01]);
    conn.set_bridge([1, 2, 3, 4]);
    assert_eq!(conn.is_bridge(), 1);
    assert_eq!(conn.bridge_net(), [1, 2, 3, 4]);
    assert_eq!(conn.bridge_node(), [0xde, 0xad, 0xbe, 0xef, 0x00, 0x01]);
    set_send_result(1);
    let target = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_ACK, 0, 0xaa01);
    assert_eq!(conn.send(packet_bytes(&mut packet), &target), 1);
    assert_eq!(send_dest_byte(0), 0xde);
    assert_eq!(send_dest_byte(5), 0x01);
    // The shipped bridge branch copies the bridge node into `node` and zeroes
    // `net` (the `FIXIT_DESTNET` path is not built).
    assert_eq!(send_node_byte(0), 0xde);
    assert_eq!(send_net_byte(0), 0);
}

/// `IPXGCONN.CPP:438`: a non-matching network is sent to the destination node.
#[test]
fn a_non_matching_bridge_network_sends_to_the_node() {
    let _g = fresh();
    let mut conn = make();
    configure(0x4321, 0, 0, 64);
    set_local_target(0, [0xde, 0xad, 0xbe, 0xef, 0x00, 0x01]);
    conn.set_bridge([9, 9, 9, 9]);
    set_send_result(1);
    let target = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_ACK, 0, 0xaa01);
    assert_eq!(conn.send(packet_bytes(&mut packet), &target), 1);
    assert_eq!(send_dest_byte(0), 5);
    assert_eq!(send_dest_byte(5), 10);
}

/// `IPXGCONN.CPP:506-530`: `Set_Bridge` does nothing until `Configure` ran.
#[test]
fn set_bridge_requires_configure() {
    let _g = fresh();
    let mut conn = make();
    conn.set_bridge([1, 2, 3, 4]);
    assert_eq!(conn.is_bridge(), 0);
    assert_eq!(conn.bridge_net(), [0u8; 4]);
    assert_eq!(local_target_calls(), 0);
}

/// `IPXGCONN.CPP:508-523`: a failed bridge lookup clears `IsBridge`.
#[test]
fn a_failed_bridge_lookup_clears_the_flag() {
    let _g = fresh();
    let mut conn = make();
    configure(0x4321, 0, 0, 64);
    set_local_target(1, [0u8; 6]);
    conn.set_bridge([1, 2, 3, 4]);
    assert_eq!(local_target_calls(), 1);
    assert_eq!(local_target_socket(), 0x4321);
    assert_eq!(conn.is_bridge(), 0);
    assert_eq!(conn.bridge_net(), [1, 2, 3, 4]);
    assert_eq!(conn.bridge_node(), [0xff; 6]);
}

/// `IPXGCONN.CPP:461-483`: an empty receive queue services to 1.
#[test]
fn service_receive_queue_on_empty_answers_one() {
    let _g = fresh();
    let mut conn = make();
    assert_eq!(conn.service_receive_queue(), 1);
}

/// `IPXGCONN.CPP:470-479`: a read packet is removed; an unread one stays.
#[test]
fn service_receive_queue_unqueues_a_consumed_packet() {
    let _g = fresh();
    let mut conn = make();
    let sender = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    for id in 0..2u32 {
        let mut packet = header(GLOBAL_MAGICNUM, DATA_NOACK, id, 0xaa01);
        assert_eq!(conn.receive_packet(packet_bytes(&mut packet), &sender), 1);
    }
    assert_eq!(conn.num_receive(), 2);
    let mut out = [0u8; 32];
    assert!(conn.get_packet(&mut out).is_some());
    assert_eq!(conn.service_receive_queue(), 1);
    assert_eq!(conn.num_receive(), 1);
    assert_eq!(conn.receive_entry_is_read(0), 0);
}

/// `IPXGCONN.CPP:413-417`: a connected `Winsock` sends the unicast packet
/// through `Write` and never reaches IPX.
#[test]
fn a_connected_winsock_sends_through_write() {
    let _g = fresh();
    let mut conn = make();
    set_winsock_connected(true);
    let target = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_ACK, 0, 0xaa01);
    assert_eq!(conn.send(packet_bytes(&mut packet), &target), 1);
    assert_eq!(winsock_writes(), 1);
    assert_eq!(winsock_write_len(), GLOBAL_HEADER_LEN);
    assert_eq!(send_calls(), 0);
    assert_eq!(winsock_write_byte(0), 0x35);
}

/// `IPXGCONN.CPP:456-458`: a connected broadcast also goes through `Write`.
#[test]
fn a_connected_winsock_broadcasts_through_write() {
    let _g = fresh();
    let mut conn = make();
    set_winsock_connected(true);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_NOACK, 0, 0xaa01);
    assert_eq!(
        conn.send(packet_bytes(&mut packet), &Address::broadcast()),
        1
    );
    assert_eq!(winsock_writes(), 1);
    assert_eq!(broadcast_calls(), 0);
}

/// `IPXGCONN.CPP:353-386`: `Receive_Packet` queues exactly the bytes given,
/// header included, and `Get_Packet` strips the global header.
#[test]
fn the_queue_stores_the_whole_global_packet() {
    let _g = fresh();
    let mut conn = make();
    let sender = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_NOACK, 9, 0xaa01);
    assert_eq!(conn.receive_packet(packet_bytes(&mut packet), &sender), 1);
    assert_eq!(conn.receive_entry_byte(0, 0), 0x35);
    assert_eq!(conn.receive_entry_byte(0, 1), 0x12);
    assert_eq!(conn.receive_entry_byte(0, 2), DATA_NOACK);
}
