//! Parity pins for `CommBufferClass` (`REDALERT/COMBUF.CPP`), read off
//! the shipped source. The C++ differential harness
//! (`cpp/harness/combuf_diff.cpp`) compares the same operations
//! against the extraction step by step.

use cnc_combuf::{mono_log, mono_log_reset, CommBuffer};
use std::ffi::{c_char, CString};

/// The mono log is process-wide; serialise the tests that reset/read it.
fn serial() -> std::sync::MutexGuard<'static, ()> {
    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

#[test]
fn queue_send_unqueue_roundtrip_and_shift() {
    let mut q = CommBuffer::new(4, 3, 16, 4);
    assert_eq!(q.num_send(), 0);
    assert_eq!(q.queue_send(b"AAAA", Some(b"xy")), 1);
    assert_eq!(q.queue_send(b"BB", None), 1);
    assert_eq!(q.queue_send(b"CCC", Some(b"z")), 1);
    assert_eq!((q.num_send(), q.send_total()), (3, 3));

    let mut buf = [0u8; 16];
    let mut extra = [0u8; 4];
    // Remove the middle entry; the index array shifts down.
    let (rc, len, elen) = q.unqueue_send(1, &mut buf, Some(&mut extra));
    assert_eq!(rc, 1);
    assert_eq!((len, elen), (2, 0));
    assert_eq!(&buf[..2], b"BB");
    assert_eq!(q.num_send(), 2);

    let (rc, len, elen) = q.unqueue_send(1, &mut buf, Some(&mut extra));
    assert_eq!((rc, len, elen), (1, 3, 1));
    assert_eq!(&buf[..3], b"CCC");
    assert_eq!(&extra[..1], b"z");
}

#[test]
fn queue_rejects_oversize_and_full() {
    let mut q = CommBuffer::new(2, 1, 4, 0);
    assert_eq!(q.queue_send(b"12345", None), 0); // buflen > MaxPacketSize
    assert_eq!(q.queue_send(b"1234", None), 1);
    assert_eq!(q.queue_send(b"1234", None), 1);
    assert_eq!(q.queue_send(b"1234", None), 0); // full
    assert_eq!(q.queue_receive(b"12345", None), 0);
    assert_eq!(q.queue_receive(b"ab", None), 1);
    assert_eq!(q.queue_receive(b"cd", None), 0);
}

#[test]
fn extra_oversize_drops_extra_but_queues() {
    let mut q = CommBuffer::new(2, 2, 8, 2);
    assert_eq!(q.queue_send(b"data", Some(b"toolong")), 1);
    let mut buf = [0u8; 8];
    let mut extra = [0u8; 8];
    let (rc, len, elen) = q.unqueue_send(0, &mut buf, Some(&mut extra));
    assert_eq!((rc, len, elen), (1, 4, 0));
}

#[test]
fn init_and_init_send_queue_clear() {
    let mut q = CommBuffer::new(3, 3, 8, 0);
    assert_eq!(q.queue_send(b"aa", None), 1);
    assert_eq!(q.queue_receive(b"bb", None), 1);
    q.init_send_queue();
    assert_eq!((q.num_send(), q.num_receive()), (0, 1));
    q.init();
    assert_eq!(
        (
            q.num_send(),
            q.num_receive(),
            q.send_total(),
            q.receive_total()
        ),
        (0, 0, 0, 0)
    );
    let mut buf = [0u8; 8];
    assert_eq!(q.unqueue_send(0, &mut buf, None).0, 0);
    assert_eq!(q.unqueue_receive(0, &mut buf, None).0, 0);
}

#[test]
fn delay_statistics_running_mean() {
    let mut q = CommBuffer::new(2, 2, 8, 0);
    q.add_delay(10);
    q.add_delay(20);
    q.add_delay(30);
    assert_eq!(q.avg_response_time(), 20);
    assert_eq!(q.max_response_time(), 30);
    q.reset_response_time();
    assert_eq!((q.avg_response_time(), q.max_response_time()), (0, 0));

    // Past 256 samples the mean switches to the running form.
    for _ in 0..300 {
        q.add_delay(100);
    }
    assert_eq!(q.avg_response_time(), 100);
    assert_eq!(q.max_response_time(), 100);
    q.add_delay(5000);
    assert_eq!(q.max_response_time(), 5000);
}

fn packet(id: u32, code: u8, fill: u8) -> Vec<u8> {
    // CommHdr on this host: MagicNumber u16 @0, Code u8 @2, PacketID
    // cnc_ulong (u32) @4. Debug int at offset 16.
    let mut p = vec![fill; 24];
    p[0] = 0x34;
    p[1] = 0x12;
    p[2] = code;
    p[4..8].copy_from_slice(&id.to_ne_bytes());
    p[16..20].copy_from_slice(&2i32.to_ne_bytes());
    p
}

#[test]
fn mono_debug_print2_formats_queue() {
    let _guard = serial();
    mono_log_reset();
    let mut q = CommBuffer::new(3, 2, 32, 0);
    assert_eq!(q.queue_send(&packet(42, 7, b'S'), None), 1);
    assert_eq!(q.queue_receive(&packet(43, 9, b'R'), None), 1);

    let names: Vec<CString> = ["zero", "one", "two", "three"]
        .iter()
        .map(|s| CString::new(*s).unwrap())
        .collect();
    let mut name_ptrs: Vec<*mut c_char> = names.iter().map(|s| s.as_ptr() as *mut c_char).collect();
    q.configure_debug(16, 4, name_ptrs.as_mut_ptr(), 0, 4);

    q.mono_debug_print2(1);
    let log = mono_log();
    assert!(log.contains("<CLR>"), "log: {log}");
    assert!(log.contains("Send Queue"), "log: {log}");
    assert!(log.contains("  42  0 C7"), "log: {log}");
    assert!(log.contains("two"), "log: {log}");
    assert!(log.contains("____ __"), "log: {log}"); // inactive send slots
}

#[test]
fn mono_debug_print_delegates_when_small() {
    let _guard = serial();
    mono_log_reset();
    let mut q = CommBuffer::new(4, 4, 16, 0); // MaxSend <= 16
    q.mono_debug_print(1);
    let log = mono_log();
    // Print2 header (Type/Data/Name) rather than the wide Print header.
    assert!(log.contains("ID  Ct Type   Data  Name"), "log: {log}");
}
