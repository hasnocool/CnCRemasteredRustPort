//! Parity for the one shipped fact: `PacketTransport = 0` initially, and
//! assignment stores the pointer verbatim. Single test function: the
//! global is process-wide, so sequence inside one test.

use cnc__wsproto::{
    packet_transport, packet_transport_is_null, set_packet_transport, WinsockInterfaceClass,
};

#[test]
fn packet_transport_starts_null_and_stores_assignment() {
    assert!(packet_transport_is_null(), "shipped initialiser is 0");
    assert!(packet_transport().is_null());

    let sentinel = Box::into_raw(Box::new(WinsockInterfaceClass::default()));
    unsafe { set_packet_transport(sentinel) };
    assert_eq!(packet_transport(), sentinel);
    assert!(!packet_transport_is_null());

    unsafe { set_packet_transport(std::ptr::null_mut()) };
    assert!(
        packet_transport().is_null(),
        "back to shipped initial state"
    );
    unsafe { drop(Box::from_raw(sentinel)) };
}
