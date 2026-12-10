// read off the shipped functions, not guessed
//
// `TIBERIANDAWN/CONNECT.CPP` and `CONNECT.H`. The constructor assignments are
// `CONNECT.CPP:88-120`; `Service` is the `&&` at `:166-170`; `Time` is
// `:204-206` under the shipped `WWLIB32_H`; `Command_Name` is the bounds check
// at `:232-244` over the table at `:51-55`.
//
// `CommHeaderType` is 8 bytes on Win32 (`unsigned short` + `unsigned char` +
// 1 byte padding + `unsigned long`), so `MaxPacketLen` is `maxlen + 8`, not the
// host's 16. The crate pins every shipped `unsigned long` to `u32`; this file
// pins the resulting arithmetic.

use cnc_connect_td::{set_tick_count, Connection, PACKET_COUNT};

const HEADER_SIZE: i32 = 8;

#[test]
fn the_constructor_sizes_the_buffer_with_the_win32_header() {
    let conn = Connection::new(100, 0x1234, 7, 3, 120);
    assert_eq!(conn.max_packet_len(), 100 + HEADER_SIZE);
    assert_eq!(conn.magic_num(), 0x1234);
    assert_eq!(conn.retry_delta(), 7);
    assert_eq!(conn.max_retries(), 3);
    assert_eq!(conn.time_out(), 120);
    assert_eq!(conn.packet_buf_len(), (100 + HEADER_SIZE) as usize);
}

#[test]
fn a_zero_length_packet_still_carries_the_header_and_allocates() {
    let conn = Connection::new(0, 0, 0, 0, 0);
    assert_eq!(conn.max_packet_len(), HEADER_SIZE);
    assert_eq!(conn.packet_buf_len(), HEADER_SIZE as usize);
}

#[test]
fn every_constructor_parameter_is_stored_at_its_own_field() {
    let conn = Connection::new(17, 0xABCD, 0x0102_0304, 0x0506_0708, 0x090A_0B0C);
    assert_eq!(conn.max_packet_len(), 17 + HEADER_SIZE);
    assert_eq!(conn.magic_num(), 0xABCD);
    assert_eq!(conn.retry_delta(), 0x0102_0304);
    assert_eq!(conn.max_retries(), 0x0506_0708);
    assert_eq!(conn.time_out(), 0x090A_0B0C);
}

#[test]
fn the_setters_replace_the_shipped_fields() {
    let mut conn = Connection::new(1, 2, 3, 4, 5);
    conn.set_retry_delta(0xFFFF_FFFE);
    conn.set_max_retries(0x8000_0000);
    conn.set_time_out(0xDEAD_BEEF);
    assert_eq!(conn.retry_delta(), 0xFFFF_FFFE);
    assert_eq!(conn.max_retries(), 0x8000_0000);
    assert_eq!(conn.time_out(), 0xDEAD_BEEF);
}

#[test]
fn service_is_the_shipped_and_of_the_two_queue_services() {
    for send in [0, 1] {
        for recv in [0, 1] {
            let mut conn = Connection::new(4, 0, 0, 0, 0);
            let result = conn.service(send, recv);
            assert_eq!(result, if send != 0 && recv != 0 { 1 } else { 0 });
            assert_eq!(conn.send_queue_calls(), 1);
            // The shipped `&&` short-circuits: no send means no receive call.
            let expected_recv_calls = if send != 0 { 1 } else { 0 };
            assert_eq!(conn.receive_queue_calls(), expected_recv_calls);
        }
    }
}

#[test]
fn time_reads_the_shipped_global_clock() {
    for value in [0, 1, 60, 0xFFFF_FFFF] {
        set_tick_count(value);
        assert_eq!(Connection::time(), value);
    }
}

#[test]
fn the_command_table_is_the_shipped_table() {
    assert_eq!(PACKET_COUNT, 3);
    let names: Vec<&str> = (0..PACKET_COUNT)
        .map(|i| Connection::command_name(i).unwrap().to_str().unwrap())
        .collect();
    assert_eq!(names, ["ADATA", "NDATA", "ACK"]);
}

#[test]
fn out_of_range_commands_have_no_name() {
    for command in [-2, -1, PACKET_COUNT, PACKET_COUNT + 1, 1000] {
        assert!(
            Connection::command_name(command).is_none(),
            "command {command} should have no name"
        );
    }
}
