//! `IPXGlobalConnClass` from `TIBERIANDAWN/IPXGCONN.CPP`, checked against the
//! shipped source.
//!
//! Every expectation is read off the shipped function and is also compared
//! against the C++ extraction by `cpp/harness/ipxgconn_td_diff.cpp`.
//!
//! The class's static state (`Socket`, `ConnectionNum`, `Configured`, ...) and
//! the stub ABI's knobs are process-wide, so each test takes one mutex and
//! resets both first.

use cnc_ipxgconn_td::*;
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

fn header(magic: u16, code: u8, id: u32, address: Address, product: u16) -> GlobalHeaderType {
    let mut raw: IPXAddressClass = unsafe { std::mem::zeroed() };
    unsafe {
        IPXAddressClass::construct_0(&raw mut raw);
        IPXAddressClass::Set_Address(
            &raw mut raw,
            address.network.as_ptr() as *mut u8,
            address.node.as_ptr() as *mut u8,
        );
    }
    GlobalHeaderType {
        Header: CommHeaderType {
            MagicNumber: magic,
            Code: code,
            PacketID: id,
        },
        Address: raw,
        ProductID: product,
    }
}

fn bytes_of<T>(value: &mut T) -> &mut [u8] {
    unsafe { std::slice::from_raw_parts_mut(value as *mut T as *mut u8, std::mem::size_of::<T>()) }
}

fn packet_bytes(packet: &mut GlobalHeaderType) -> &mut [u8] {
    bytes_of(packet)
}

const DATA_ACK: u8 = ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as u8;
const DATA_NOACK: u8 = ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK as u8;
const ACK: u8 = ConnectionClass_ConnectionEnum_PACKET_ACK as u8;

/// `IPXGCONN.CPP:68-87`: the constructor chains to the base with the packet
/// length adjusted by the global header, and stores the product id.
#[test]
fn the_constructor_sizes_the_packet_for_the_global_header() {
    let _g = fresh();
    let conn = make();
    assert_eq!(conn.product_id(), COMMAND_AND_CONQUER);
    assert_eq!(conn.magic_num(), GLOBAL_MAGICNUM);
    assert_eq!(conn.max_packet_len(), 64 + GLOBAL_HEADER_LEN);
    assert_eq!(conn.is_bridge(), 0);
    assert_eq!(conn.send_total(), 0);
    assert_eq!(conn.num_send(), 0);
    assert_eq!(conn.num_receive(), 0);
}

/// `IPXGCONN.CPP:105-160`: `Send_Packet` writes the header, the address, the
/// product id, and the application body, then queues the whole packet.
#[test]
fn send_packet_builds_and_queues_the_global_header() {
    let _g = fresh();
    let mut conn = make();
    let target = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut body = *b"hello";
    assert_eq!(conn.send_packet(&mut body, Some(&target), true), 1);
    assert_eq!(conn.num_send(), 1);
    assert_eq!(conn.send_total(), 1);
    assert_eq!(conn.send_entry_byte(0, 0), 0x34);
    assert_eq!(conn.send_entry_byte(0, 1), 0x12);
    assert_eq!(conn.send_entry_byte(0, 2), DATA_ACK);
    assert_eq!(conn.send_entry_byte(0, 4), 0); // PacketID = Send_Total before queue
    assert_eq!(conn.send_entry_byte(0, 8), 1);
    assert_eq!(conn.send_entry_byte(0, 12), 5);
    assert_eq!(conn.send_entry_byte(0, 17), 10);
    assert_eq!(conn.send_entry_byte(0, 18), 0x01); // COMMAND_AND_CONQUER low byte
    assert_eq!(conn.send_entry_byte(0, 19), 0xaa);
    assert_eq!(conn.send_entry_byte(0, 20), b'h');
    assert_eq!(conn.send_entry_byte(0, 24), b'o');
}

/// `IPXGCONN.CPP:139-145`: no address means the shipped default (broadcast)
/// address, and an ACK-requested broadcast is still a NOACK packet.
#[test]
fn a_null_destination_is_broadcast_and_never_ack_requested() {
    let _g = fresh();
    let mut conn = make();
    let mut body = *b"x";
    assert_eq!(conn.send_packet(&mut body, None, true), 1);
    assert_eq!(conn.send_entry_byte(0, 2), DATA_NOACK);
    for offset in 8..18 {
        assert_eq!(conn.send_entry_byte(0, offset), 0xff);
    }
}

/// `IPXGCONN.CPP:124-128`: the packet id is `Queue->Send_Total()`, read before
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

/// `IPXGCONN.CPP:190-200`: a wrong magic number is ignored.
#[test]
fn receive_packet_rejects_a_foreign_magic_number() {
    let _g = fresh();
    let mut conn = make();
    let sender = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(0x9999, DATA_ACK, 0, sender, COMMAND_AND_CONQUER);
    let len = std::mem::size_of::<GlobalHeaderType>() as i32;
    assert_eq!(conn.receive_packet(packet_bytes(&mut packet), &sender), 0);
    assert_eq!(conn.num_receive(), 0);
    let _ = len;
}

/// `IPXGCONN.CPP:214-221`: DATA_ACK/DATA_NOACK packets store the sender's
/// address in the packet and queue it.
#[test]
fn receive_packet_queues_data_and_stamps_the_sender() {
    let _g = fresh();
    let mut conn = make();
    let sender = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    for code in [DATA_ACK, DATA_NOACK] {
        reset_stub();
        let mut conn = make();
        let mut packet = header(
            GLOBAL_MAGICNUM,
            code,
            7,
            Address::broadcast(),
            COMMAND_AND_CONQUER,
        );
        assert_eq!(conn.receive_packet(packet_bytes(&mut packet), &sender), 1);
        assert_eq!(conn.num_receive(), 1);
        assert_eq!(conn.receive_entry_byte(0, 8), 1);
        assert_eq!(conn.receive_entry_byte(0, 17), 10);
        assert_eq!(conn.receive_entry_is_read(0), 0);
        let _ = &mut conn;
    }
}

/// `IPXGCONN.CPP:229-244`: an ACK marks the matching DATA_ACK send entry, and
/// only when the entry's own code is DATA_ACK.
#[test]
fn an_ack_marks_the_matching_send_entry() {
    let _g = fresh();
    let mut conn = make();
    let target = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut body = *b"payload";
    assert_eq!(conn.send_packet(&mut body, Some(&target), true), 1);
    let sender = addr([9, 9, 9, 9], [8, 8, 8, 8, 8, 8]);
    let mut ack = header(GLOBAL_MAGICNUM, ACK, 0, sender, COMMAND_AND_CONQUER);
    assert_eq!(conn.receive_packet(packet_bytes(&mut ack), &sender), 1);
    assert_eq!(conn.send_entry_is_ack(0), 1);
    assert_eq!(conn.num_receive(), 0);

    // A NOACK entry is not marked by an ACK with the same id.
    let mut conn = make();
    let mut body = *b"payload";
    assert_eq!(conn.send_packet(&mut body, Some(&target), false), 1);
    let mut ack = header(GLOBAL_MAGICNUM, ACK, 0, sender, COMMAND_AND_CONQUER);
    assert_eq!(conn.receive_packet(packet_bytes(&mut ack), &sender), 1);
    assert_eq!(conn.send_entry_is_ack(0), 0);
}

/// `IPXGCONN.CPP:270-320`: `Get_Packet` returns the body, sender address and
/// product id, and marks the entry read.
#[test]
fn get_packet_returns_the_body_and_sender() {
    let _g = fresh();
    let mut conn = make();
    let sender = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_NOACK, 3, Address::broadcast(), 0xaa01);
    let mut wire = packet_bytes(&mut packet).to_vec();
    assert_eq!(conn.receive_packet(&mut wire, &sender), 1);
    let mut out = [0u8; 64];
    let (len, address, product) = conn.get_packet(&mut out).expect("packet");
    assert_eq!(len, 0);
    assert_eq!(address, sender);
    assert_eq!(product, 0xaa01);
    assert_eq!(conn.receive_entry_is_read(0), 1);
    assert!(conn.get_packet(&mut out).is_none());
}

/// `IPXGCONN.CPP:270-280`: an empty receive queue answers false.
#[test]
fn get_packet_on_an_empty_queue_is_none() {
    let _g = fresh();
    let mut conn = make();
    assert!(conn.get_packet(&mut [0u8; 8]).is_none());
}

/// `IPXGCONN.CPP:335-370`: a broadcast destination goes through `Broadcast`.
#[test]
fn send_broadcasts_a_broadcast_destination() {
    let _g = fresh();
    let mut conn = make();
    set_broadcast_result(1);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_NOACK, 0, Address::broadcast(), 0xaa01);
    assert_eq!(conn.send(packet_bytes(&mut packet)), 1);
    assert_eq!(broadcast_calls(), 1);
    assert_eq!(broadcast_len(), GLOBAL_HEADER_LEN);
    assert_eq!(send_calls(), 0);
}

/// `IPXGCONN.CPP:341-366`: a unicast destination uses `Send_To`, and a
/// logged-out connection makes the destination node the immediate address.
#[test]
fn send_unicasts_to_the_embedded_address() {
    let _g = fresh();
    let mut conn = make();
    set_send_result(1);
    let target = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_ACK, 0, target, 0xaa01);
    assert_eq!(conn.send(packet_bytes(&mut packet)), 1);
    assert_eq!(send_calls(), 1);
    assert_eq!(send_len(), GLOBAL_HEADER_LEN);
    for (i, byte) in target.node.iter().enumerate() {
        assert_eq!(send_dest_byte(i as i32), *byte);
    }
    for (i, byte) in target.network.iter().enumerate() {
        assert_eq!(send_net_byte(i as i32), *byte);
    }
}

/// `IPXGCONN.CPP:355-360`: a bridge match sends to `BridgeNode` instead of the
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
    let mut packet = header(GLOBAL_MAGICNUM, DATA_ACK, 0, target, 0xaa01);
    assert_eq!(conn.send(packet_bytes(&mut packet)), 1);
    assert_eq!(send_dest_byte(0), 0xde);
    assert_eq!(send_dest_byte(5), 0x01);
    assert_eq!(send_node_byte(0), 5);
}

/// `IPXGCONN.CPP:355`: a non-matching network is sent to the destination node.
#[test]
fn a_non_matching_bridge_network_sends_to_the_node() {
    let _g = fresh();
    let mut conn = make();
    configure(0x4321, 0, 0, 64);
    set_local_target(0, [0xde, 0xad, 0xbe, 0xef, 0x00, 0x01]);
    conn.set_bridge([9, 9, 9, 9]);
    set_send_result(1);
    let target = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_ACK, 0, target, 0xaa01);
    assert_eq!(conn.send(packet_bytes(&mut packet)), 1);
    assert_eq!(send_dest_byte(0), 5);
    assert_eq!(send_dest_byte(5), 10);
}

/// `IPXGCONN.CPP:460-475`: `Set_Bridge` does nothing until `Configure` ran.
#[test]
fn set_bridge_requires_configure() {
    let _g = fresh();
    let mut conn = make();
    conn.set_bridge([1, 2, 3, 4]);
    assert_eq!(conn.is_bridge(), 0);
    assert_eq!(conn.bridge_net(), [0u8; 4]);
    assert_eq!(local_target_calls(), 0);
}

/// `IPXGCONN.CPP:461-472`: a failed bridge lookup clears `IsBridge`.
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

/// `IPXGCONN.CPP:396-400`: an empty receive queue services to 1.
#[test]
fn service_receive_queue_on_empty_answers_one() {
    let _g = fresh();
    let mut conn = make();
    assert_eq!(conn.service_receive_queue(), 1);
}

/// `IPXGCONN.CPP:408-410`: a DATA_NOACK packet is marked ACK'd without a send.
#[test]
fn service_receive_queue_acks_a_noack_packet_implicitly() {
    let _g = fresh();
    let mut conn = make();
    let sender = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_NOACK, 4, Address::broadcast(), 0xaa01);
    let mut wire = packet_bytes(&mut packet).to_vec();
    assert_eq!(conn.receive_packet(&mut wire, &sender), 1);
    assert_eq!(conn.service_receive_queue(), 1);
    assert_eq!(conn.receive_entry_is_ack(0), 1);
    assert_eq!(send_calls(), 0);
    assert_eq!(broadcast_calls(), 0);
}

/// `IPXGCONN.CPP:420-436`: an un-ACK'd DATA_ACK packet is answered with a
/// `GlobalHeaderType` ACK carrying the same id and the sender's address.
#[test]
fn service_receive_queue_sends_the_global_ack() {
    let _g = fresh();
    let mut conn = make();
    let sender = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(
        GLOBAL_MAGICNUM,
        DATA_ACK,
        0x11223344,
        Address::broadcast(),
        0xaa01,
    );
    let mut wire = packet_bytes(&mut packet).to_vec();
    assert_eq!(conn.receive_packet(&mut wire, &sender), 1);
    assert_eq!(conn.service_receive_queue(), 1);
    assert_eq!(conn.receive_entry_is_ack(0), 1);
    // The ACK carries the sender's unicast address, so `Send` uses `Send_To`.
    assert_eq!(send_calls(), 1);
    assert_eq!(send_len(), GLOBAL_HEADER_LEN);
    assert_eq!(send_byte(0), 0x34);
    assert_eq!(send_byte(1), 0x12);
    assert_eq!(send_byte(2), ACK);
    assert_eq!(send_byte(4), 0x44);
    assert_eq!(send_byte(5), 0x33);
    assert_eq!(send_byte(6), 0x22);
    assert_eq!(send_byte(7), 0x11);
    assert_eq!(send_byte(8), 1);
    assert_eq!(send_byte(12), 5);
    assert_eq!(send_byte(17), 10);
    assert_eq!(send_dest_byte(0), 5);
}

/// `IPXGCONN.CPP:438-445`: a read+ACK'd packet is removed only when another
/// packet is behind it.
#[test]
fn service_receive_queue_unqueues_a_consumed_packet() {
    let _g = fresh();
    let mut conn = make();
    let sender = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    for id in 0..2u32 {
        let mut packet = header(
            GLOBAL_MAGICNUM,
            DATA_NOACK,
            id,
            Address::broadcast(),
            0xaa01,
        );
        let mut wire = packet_bytes(&mut packet).to_vec();
        assert_eq!(conn.receive_packet(&mut wire, &sender), 1);
    }
    assert_eq!(conn.num_receive(), 2);
    let mut out = [0u8; 32];
    assert!(conn.get_packet(&mut out).is_some());
    assert_eq!(conn.service_receive_queue(), 1);
    assert_eq!(conn.num_receive(), 1);
}

/// `IPXGCONN.CPP:341-350`: a connected `Winsock` sends the unicast packet
/// through `Write` and never reaches IPX.
#[test]
fn a_connected_winsock_sends_through_write() {
    let _g = fresh();
    let mut conn = make();
    set_winsock_connected(true);
    let target = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_ACK, 0, target, 0xaa01);
    assert_eq!(conn.send(packet_bytes(&mut packet)), 1);
    assert_eq!(winsock_writes(), 1);
    assert_eq!(winsock_write_len(), GLOBAL_HEADER_LEN);
    assert_eq!(send_calls(), 0);
    assert_eq!(winsock_write_byte(0), 0x34);
}

/// `IPXGCONN.CPP:341-350`: a connected broadcast also goes through `Write`.
#[test]
fn a_connected_winsock_broadcasts_through_write() {
    let _g = fresh();
    let mut conn = make();
    set_winsock_connected(true);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_NOACK, 0, Address::broadcast(), 0xaa01);
    assert_eq!(conn.send(packet_bytes(&mut packet)), 1);
    assert_eq!(winsock_writes(), 1);
    assert_eq!(broadcast_calls(), 0);
}

/// `IPXGCONN.CPP:214-221`: `Receive_Packet` queues exactly the bytes given,
/// header included, and `Get_Packet` strips the global header.
#[test]
fn the_queue_stores_the_whole_global_packet() {
    let _g = fresh();
    let mut conn = make();
    let sender = addr([1, 2, 3, 4], [5, 6, 7, 8, 9, 10]);
    let mut packet = header(GLOBAL_MAGICNUM, DATA_NOACK, 9, Address::broadcast(), 0xaa01);
    let mut wire = packet_bytes(&mut packet).to_vec();
    assert_eq!(conn.receive_packet(&mut wire, &sender), 1);
    assert_eq!(conn.receive_entry_byte(0, 0), 0x34);
    assert_eq!(conn.receive_entry_byte(0, 1), 0x12);
    assert_eq!(conn.receive_entry_byte(0, 2), DATA_NOACK);
}
