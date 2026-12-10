//! Parity pins for `SequencedConnClass` (`REDALERT/SEQCONN.CPP`), read off
//! the shipped source. The C++ differential harness
//! (`cpp/harness/seqconn_diff.cpp`) compares the same values against the
//! extraction, including the recorded sent packets.

use cnc_seqconn::{reset_send, send_count, set_seqconn_time, SequencedConn};

const MAGIC: u16 = 0xBEEF;
const NO_LIMIT: u32 = u32::MAX;
// ConnectionEnum codes (CONNECT.H).
const DATA_ACK: u8 = 0;
const DATA_NOACK: u8 = 1;
const ACK: u8 = 2;

fn packet(magic: u16, code: u8, id: u32, payload: &[u8]) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(&magic.to_le_bytes());
    v.push(code);
    v.push(0);
    v.extend_from_slice(&id.to_le_bytes());
    v.extend_from_slice(payload);
    v
}

fn conn() -> SequencedConn {
    SequencedConn::new(4, 4, 64, MAGIC, 60, NO_LIMIT, NO_LIMIT)
}

#[test]
fn ctor_sizes_packet_buffer_with_header() {
    let c = SequencedConn::new(4, 4, 100, MAGIC, 60, NO_LIMIT, NO_LIMIT);
    assert_eq!(c.max_packet_len(), 108); // 100 + sizeof(CommHeaderType)
    assert_eq!(c.magic_num(), MAGIC);
    assert_eq!((c.queue_num_send(), c.queue_num_receive()), (0, 0));
}

#[test]
fn send_packet_queues_with_header_and_ids() {
    let mut c = conn();
    assert!(c.send_packet(b"hello", true));
    assert!(c.send_packet(b"aa", false));
    assert!(c.send_packet(b"bb", false));
    assert_eq!(c.num_send_ack(), 1);
    assert_eq!(c.num_send_noack(), 2);
    assert_eq!(c.queue_num_send(), 3);
    assert_eq!(c.queue_send_total(), 3);
}

#[test]
fn send_packet_refuses_when_queue_full() {
    let mut c = SequencedConn::new(2, 2, 64, MAGIC, 60, NO_LIMIT, NO_LIMIT);
    assert!(c.send_packet(b"aa", false));
    assert!(c.send_packet(b"bb", false));
    assert!(!c.send_packet(b"cc", false));
    assert_eq!(c.num_send_noack(), 2);
}

#[test]
fn receive_rejects_bad_magic_and_ignores_unknown_code() {
    let mut c = conn();
    assert!(!c.receive_packet(&packet(0x1234, DATA_NOACK, 0, b"xx")));
    assert!(c.receive_packet(&packet(MAGIC, 99, 0, b"xx")));
    assert_eq!(c.queue_num_receive(), 0);
}

#[test]
fn receive_saves_noack_and_in_sequence_ack() {
    let mut c = conn();
    assert!(c.receive_packet(&packet(MAGIC, DATA_NOACK, 7, b"data")));
    assert_eq!(c.num_rec_noack(), 1);
    // Out-of-sequence DATA_ACK is dropped (still returns success).
    assert!(c.receive_packet(&packet(MAGIC, DATA_ACK, 5, b"late")));
    assert_eq!(c.num_rec_ack(), 0);
    assert!(c.receive_packet(&packet(MAGIC, DATA_ACK, 0, b"one")));
    assert!(c.receive_packet(&packet(MAGIC, DATA_ACK, 1, b"two")));
    assert_eq!(c.num_rec_ack(), 2);
    assert_eq!(c.queue_num_receive(), 3);
}

#[test]
fn get_packet_reads_once() {
    let mut c = conn();
    c.receive_packet(&packet(MAGIC, DATA_NOACK, 7, b"data"));
    let mut buf = [0u8; 64];
    assert_eq!(c.get_packet(&mut buf).map(|n| &buf[..n]), Some(&b"data"[..]));
    assert_eq!(c.get_packet(&mut buf), None);
}

#[test]
fn service_send_sends_then_unqueues_on_ack() {
    reset_send();
    let mut c = conn();
    c.send_packet(b"ping", true);
    set_seqconn_time(1000);
    assert!(c.service_send_queue());
    assert_eq!(send_count(), 1);
    // Too soon for a resend.
    set_seqconn_time(1030);
    assert!(c.service_send_queue());
    assert_eq!(send_count(), 1);
    // ACK unqueues silently.
    c.receive_packet(&packet(MAGIC, ACK, 0, b""));
    assert!(c.service_send_queue());
    assert_eq!(send_count(), 1);
    assert_eq!(c.queue_num_send(), 0);
}

#[test]
fn service_send_noack_self_acks() {
    reset_send();
    let mut c = conn();
    c.send_packet(b"aa", false);
    set_seqconn_time(5000);
    assert!(c.service_send_queue());
    assert_eq!(send_count(), 1);
    assert!(c.service_send_queue());
    assert_eq!(send_count(), 1);
    assert_eq!(c.queue_num_send(), 0);
}

#[test]
fn service_send_max_retries_and_timeout() {
    reset_send();
    let mut c = SequencedConn::new(4, 4, 64, MAGIC, 60, 2, NO_LIMIT);
    c.send_packet(b"ping", true);
    set_seqconn_time(1000);
    assert!(c.service_send_queue());
    set_seqconn_time(2000);
    assert!(c.service_send_queue());
    set_seqconn_time(3000); // third send: SendCount 3 > MaxRetries 2
    assert!(!c.service_send_queue());

    let mut t = SequencedConn::new(4, 4, 64, MAGIC, 60, NO_LIMIT, 100);
    t.send_packet(b"ping", true);
    set_seqconn_time(1000);
    assert!(t.service_send_queue());
    set_seqconn_time(1150); // LastTime - FirstTime = 150 > Timeout 100
    assert!(!t.service_send_queue());
}

#[test]
fn service_receive_emits_ack_and_reacks_resend() {
    reset_send();
    let mut c = conn();
    c.receive_packet(&packet(MAGIC, DATA_ACK, 0, b"one"));
    assert!(c.service_receive_queue());
    assert_eq!(send_count(), 1);
    // A resend of id 0 clears the entry's ACK flag; service re-ACKs.
    c.receive_packet(&packet(MAGIC, DATA_ACK, 0, b"one"));
    assert!(c.service_receive_queue());
    assert_eq!(send_count(), 2);
}

#[test]
fn service_receive_unqueues_after_read_and_ack() {
    let mut c = conn();
    c.receive_packet(&packet(MAGIC, DATA_NOACK, 0, b"first"));
    c.receive_packet(&packet(MAGIC, DATA_NOACK, 1, b"second"));
    let mut buf = [0u8; 64];
    assert!(c.get_packet(&mut buf).is_some());
    assert!(c.service_receive_queue());
    assert_eq!(c.queue_num_receive(), 1);
    assert_eq!(c.get_packet(&mut buf).map(|n| &buf[..n]), Some(&b"second"[..]));
}

#[test]
fn init_resets_queue_not_counters() {
    let mut c = conn();
    c.send_packet(b"hello", true);
    c.init();
    assert_eq!(c.queue_num_send(), 0);
    assert_eq!(c.queue_send_total(), 0);
    assert_eq!(c.num_send_ack(), 1); // shipped Init never touches these
}
