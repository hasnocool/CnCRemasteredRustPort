// read off the shipped functions, not guessed
//
// `TIBERIANDAWN/NOSEQCON.CPP` and `NOSEQCON.H`. The constructor is `:69-80`,
// `Init` is `:119-133`, `Send_Packet` is `:149-195`, `Receive_Packet` is
// `:214-409`, `Get_Packet` is `:423-484`, `Service_Send_Queue` is `:504-661`
// and `Service_Receive_Queue` is `:676-714`. `CommHeaderType` is 8 bytes on
// Win32 (`CONNECT.H:112-117`), so `MaxPacketLen` is `maxlen + 8`.
//
// The queue rule `Max_Receive() - Num_Receive() <= 1` is the shipped
// `:292-294` / `:345-354` guard; the resend rule `PacketID <= LastSeqID &&
// LastSeqID != 0xffffffff` is `:318-322`; the in-order read rule
// `PacketID == LastReadID + 1` is `:449-455`.

use cnc_noseqcon_td::{
    set_tick_count, ConnectionClass_ConnectionEnum_PACKET_ACK as PACKET_ACK,
    ConnectionClass_ConnectionEnum_PACKET_DATA_ACK as PACKET_DATA_ACK,
    ConnectionClass_ConnectionEnum_PACKET_DATA_NOACK as PACKET_DATA_NOACK, NoseqConnection,
};

const HEADER: usize = 8;

// The tick knob and the send recorder are process-wide; tests that drive the
// clock serialize on this guard so parallel runs cannot interleave.
static TICK_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn conn() -> NoseqConnection {
    let mut c = NoseqConnection::new(4, 4, 32, 0x1234, 7, 3, 120);
    c.init();
    c
}

fn wire(magic: u16, code: u8, id: u32, payload: &[u8]) -> Vec<u8> {
    let mut buf = vec![0u8; HEADER + payload.len()];
    buf[0..2].copy_from_slice(&magic.to_ne_bytes());
    buf[2] = code;
    buf[3] = 0; // padding, shipped `CommHeaderType` layout
    buf[4..8].copy_from_slice(&id.to_ne_bytes());
    buf[HEADER..].copy_from_slice(payload);
    buf
}

#[test]
fn the_constructor_sizes_the_packet_and_the_queue() {
    let c = conn();
    // `:72` chains the base constructor: `maxlen + sizeof(CommHeaderType)`.
    assert_eq!(c.max_packet_len(), 32 + HEADER as i32);
    assert_eq!(c.magic_num(), 0x1234);
    assert_eq!(c.retry_delta(), 7);
    assert_eq!(c.max_retries(), 3);
    assert_eq!(c.time_out(), 120);
    // `:79` allocates the queue with the requested capacities.
    assert_eq!(c.queue_max_send(), 4);
    assert_eq!(c.queue_max_receive(), 4);
    assert_eq!(c.queue_num_send(), 0);
    assert_eq!(c.queue_num_receive(), 0);
    // `Init` (`:126-127`) pins both IDs at `0xffffffff`.
    assert_eq!(c.last_seq_id(), 0xFFFF_FFFF);
    assert_eq!(c.last_read_id(), 0xFFFF_FFFF);
}

#[test]
fn a_queued_packet_carries_the_shipped_header() {
    let mut c = conn();
    assert_eq!(c.send_packet(b"hello", true), 1);
    let entry = c.send_entry(0).unwrap();
    assert_eq!(entry.buf_len, HEADER as i32 + 5);
    assert_eq!(entry.bytes.len(), HEADER + 5);
    assert_eq!(u16::from_ne_bytes([entry.bytes[0], entry.bytes[1]]), 0x1234);
    assert_eq!(entry.bytes[2], PACKET_DATA_ACK as u8);
    assert_eq!(u32::from_ne_bytes(entry.bytes[4..8].try_into().unwrap()), 0);
    assert_eq!(&entry.bytes[HEADER..], b"hello");
    assert_eq!(c.num_send_ack(), 1);

    // The NOACK counter is independent and also starts at zero (`:176-182`).
    assert_eq!(c.send_packet(&[9, 8, 7], false), 1);
    let entry = c.send_entry(1).unwrap();
    assert_eq!(entry.bytes[2], PACKET_DATA_NOACK as u8);
    assert_eq!(u32::from_ne_bytes(entry.bytes[4..8].try_into().unwrap()), 0);
    assert_eq!(c.num_send_noack(), 1);
}

#[test]
fn a_full_send_queue_rejects_the_packet_and_does_not_count_it() {
    let mut c = NoseqConnection::new(1, 1, 8, 0xABCD, 0, 0xFFFF_FFFF, 0xFFFF_FFFF);
    c.init();
    assert_eq!(c.send_packet(b"a", true), 1);
    assert_eq!(c.send_packet(b"b", true), 0);
    assert_eq!(c.num_send_ack(), 1);
    assert_eq!(c.queue_num_send(), 1);
}

#[test]
fn the_resend_delta_is_strictly_greater_than() {
    let _tick = TICK_LOCK.lock().unwrap();
    let mut c = NoseqConnection::new(2, 2, 8, 1, 10, 0xFFFF_FFFF, 0xFFFF_FFFF);
    c.init();
    assert_eq!(c.send_packet(b"x", false), 1);

    // `:600`: `curtime - LastTime > RetryDelta`; 10 is not greater than 10.
    set_tick_count(10);
    assert_eq!(c.service_send_queue(), 1);
    assert_eq!(c.send_entry(0).unwrap().send_count, 0);

    set_tick_count(11);
    assert_eq!(c.service_send_queue(), 1);
    let entry = c.send_entry(0).unwrap();
    assert_eq!(entry.send_count, 1);
    assert_eq!(entry.first_time, 11);
    assert_eq!(entry.last_time, 11);
    // A first-time NOACK packet is marked ACK'd (`:631-640`).
    assert_eq!(entry.is_ack, 1);

    // The next pass removes the ACK'd entry (`:547-562`).
    assert_eq!(c.service_send_queue(), 1);
    assert!(c.send_entry(0).is_none());
    assert_eq!(c.queue_num_send(), 0);
}

#[test]
fn an_incoming_ack_marks_the_matching_send_entry_and_the_next_pass_removes_it() {
    let _tick = TICK_LOCK.lock().unwrap();
    let mut c = NoseqConnection::new(2, 2, 8, 0x1234, 0, 0xFFFF_FFFF, 0xFFFF_FFFF);
    c.init();
    assert_eq!(c.send_packet(b"x", true), 1);
    set_tick_count(5);
    assert_eq!(c.service_send_queue(), 1);
    assert_eq!(c.send_entry(0).unwrap().is_ack, 0);

    // A wrong ID does not match (`:252-253`).
    assert_eq!(
        c.receive_packet(&wire(0x1234, PACKET_ACK as u8, 99, &[])),
        1
    );
    assert_eq!(c.send_entry(0).unwrap().is_ack, 0);

    // Packet 0 is the first DATA_ACK entry; the ACK matches it.
    assert_eq!(c.receive_packet(&wire(0x1234, PACKET_ACK as u8, 0, &[])), 1);
    assert_eq!(c.send_entry(0).unwrap().is_ack, 1);

    assert_eq!(c.service_send_queue(), 1);
    assert!(c.send_entry(0).is_none());
    assert_eq!(c.queue_num_send(), 0);
}

#[test]
fn bad_magic_is_rejected_before_any_queueing() {
    let mut c = conn();
    assert_eq!(
        c.receive_packet(&wire(0xBEEF, PACKET_DATA_NOACK as u8, 0, b"x")),
        0
    );
    assert_eq!(c.queue_num_receive(), 0);
    assert_eq!(c.num_rec_noack(), 0);
}

#[test]
fn a_data_noack_packet_reads_back_its_payload() {
    let mut c = conn();
    let packet = wire(0x1234, PACKET_DATA_NOACK as u8, 0, b"abc");
    assert_eq!(c.receive_packet(&packet), 1);
    assert_eq!(c.queue_num_receive(), 1);
    assert_eq!(c.num_rec_noack(), 1);

    let mut out = [0u8; 32];
    let (result, len) = c.get_packet(&mut out);
    assert_eq!(result, 1);
    assert_eq!(len, 3);
    assert_eq!(&out[..3], b"abc");

    // Read, but still queued until `Service_Receive_Queue` (`:687-693`).
    assert_eq!(c.queue_num_receive(), 1);
    assert_eq!(c.service_receive_queue(), 1);
    assert_eq!(c.queue_num_receive(), 0);
    assert_eq!(c.get_packet(&mut out).0, 0);
}

#[test]
fn the_last_receive_slot_is_reserved_for_the_wanted_packet() {
    let mut c = NoseqConnection::new(1, 2, 8, 7, 0, 0xFFFF_FFFF, 0xFFFF_FFFF);
    c.init();
    // `:292-294`: one slot left (`2 - 1 <= 1`) rejects a DATA_NOACK packet.
    assert_eq!(
        c.receive_packet(&wire(7, PACKET_DATA_NOACK as u8, 0, b"a")),
        1
    );
    assert_eq!(
        c.receive_packet(&wire(7, PACKET_DATA_NOACK as u8, 1, b"b")),
        0
    );
    assert_eq!(c.num_rec_noack(), 1);
    assert_eq!(c.queue_num_receive(), 1);
}

#[test]
fn data_ack_packets_are_read_in_id_order_and_resends_are_dropped() {
    let mut c = conn();
    // IDs 0, 2, 1 arrive out of order.
    for (id, payload) in [(0u32, b"zero" as &[u8]), (2, b"two"), (1, b"one")] {
        assert_eq!(
            c.receive_packet(&wire(0x1234, PACKET_DATA_ACK as u8, id, payload)),
            1
        );
    }
    assert_eq!(c.num_rec_ack(), 3);
    // The resend scan walks the queue, so `LastSeqID` jumps to 2 (`:355-395`).
    assert_eq!(c.last_seq_id(), 2);

    let mut out = [0u8; 32];
    for expected in [b"zero" as &[u8], b"one", b"two"] {
        let (result, len) = c.get_packet(&mut out);
        assert_eq!(result, 1);
        assert_eq!(&out[..len as usize], expected);
    }
    assert_eq!(c.last_read_id(), 2);
    assert_eq!(c.get_packet(&mut out).0, 0);

    // ID 0 is older than `LastSeqID` 2, so it is a resend: not queued.
    let before = c.num_rec_ack();
    assert_eq!(
        c.receive_packet(&wire(0x1234, PACKET_DATA_ACK as u8, 0, b"again")),
        1
    );
    assert_eq!(c.num_rec_ack(), before);
    // The three read packets are still in the queue until the receive
    // service drops them; the resend did not add a fourth.
    assert_eq!(c.queue_num_receive(), 3);
}

#[test]
fn service_receive_queue_drops_read_ack_packets_older_than_last_seq_id() {
    let mut c = conn();
    // Queue 0, 1, 2 and read just 0; `LastSeqID` becomes 2.
    for id in 0..3u32 {
        assert_eq!(
            c.receive_packet(&wire(0x1234, PACKET_DATA_ACK as u8, id, b"p")),
            1
        );
    }
    assert_eq!(c.last_seq_id(), 2);
    let mut out = [0u8; 32];
    assert_eq!(c.get_packet(&mut out).0, 1);
    assert_eq!(c.queue_num_receive(), 3);

    // `:700-706`: the read packet (ID 0) is older than `LastSeqID`, so it goes.
    assert_eq!(c.service_receive_queue(), 1);
    assert_eq!(c.queue_num_receive(), 2);

    // ID 1 is still unread, so it is kept despite being older than 2.
    assert_eq!(c.get_packet(&mut out).0, 1);
    assert_eq!(c.service_receive_queue(), 1);
    assert_eq!(c.queue_num_receive(), 1);
}

#[test]
fn max_retries_and_timeout_turn_the_service_into_an_error() {
    let _tick = TICK_LOCK.lock().unwrap();
    let mut c = NoseqConnection::new(1, 1, 8, 1, 0, 1, 0xFFFF_FFFF);
    c.init();
    assert_eq!(c.send_packet(b"x", true), 1);
    set_tick_count(1);
    assert_eq!(c.service_send_queue(), 1); // SendCount 1 is not > 1
    assert_eq!(c.send_entry(0).unwrap().send_count, 1);
    set_tick_count(2);
    assert_eq!(c.service_send_queue(), 0); // SendCount 2 > MaxRetries 1

    let mut t = NoseqConnection::new(1, 1, 8, 1, 0, 0xFFFF_FFFF, 5);
    t.init();
    assert_eq!(t.send_packet(b"x", true), 1);
    set_tick_count(1);
    assert_eq!(t.service_send_queue(), 1); // FirstTime = 1, LastTime = 1
    set_tick_count(7);
    assert_eq!(t.service_send_queue(), 0); // 7 - 1 > Timeout 5
}

#[test]
fn init_resets_the_counters_ids_and_queue() {
    let mut c = conn();
    assert_eq!(c.send_packet(b"x", true), 1);
    assert_eq!(
        c.receive_packet(&wire(0x1234, PACKET_DATA_NOACK as u8, 0, b"y")),
        1
    );
    assert_eq!(c.send_packet(b"x", false), 1);
    assert_eq!(c.num_rec_noack(), 1);
    assert_eq!(c.num_send_ack(), 1);
    assert_eq!(c.num_send_noack(), 1);

    c.init();
    assert_eq!(c.num_rec_noack(), 0);
    assert_eq!(c.num_rec_ack(), 0);
    assert_eq!(c.num_send_ack(), 0);
    assert_eq!(c.num_send_noack(), 0);
    assert_eq!(c.last_seq_id(), 0xFFFF_FFFF);
    assert_eq!(c.last_read_id(), 0xFFFF_FFFF);
    assert_eq!(c.queue_num_send(), 0);
    assert_eq!(c.queue_num_receive(), 0);
}
