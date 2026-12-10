// read off the shipped class, not guessed
//
// `TIBERIANDAWN/IPXADDR.CPP` and `IPXADDR.H:50-100`. Every expected value below is
// read from those lines:
//
//   default ctor  :68-77   ten bytes 0xff (broadcast)
//   ctor(net,node):100-101 memcpy 4 + 6
//   ctor(header)  :126-127 header Source fields
//   Set_Address   :150-151 / :199-204 (null header -> memset(...,1,...))
//   Get_Address   :232-233 / :256-257 (header Dest fields)
//   Is_Broadcast  :280-294 all ten bytes 0xff (bool)
//   operator==    :318-345 node-only compare when either network is all zero
//   operator>     :423     memcmp(this, &addr, 10) > 0 (network is high order)

use cnc_ipxaddr_td::{from_header, from_network_node, new_broadcast, IPXAddressClass, IPXHEADER};

fn header(source_net: [u8; 4], source_node: [u8; 6]) -> IPXHEADER {
    let mut value: IPXHEADER = unsafe { std::mem::zeroed() };
    value.SourceNetworkNumber = source_net;
    value.SourceNetworkNode = source_node;
    value
}

#[test]
fn the_default_constructor_builds_the_broadcast_address() {
    let address = new_broadcast();
    assert_eq!(unsafe { address.network_node() }, ([0xff; 4], [0xff; 6]));
    let mut address = address;
    assert!(unsafe { address.is_broadcast() });
}

#[test]
fn a_real_address_is_not_broadcast() {
    let mut address = from_network_node(&[1, 2, 3, 4], &[5, 6, 7, 8, 9, 10]);
    assert_eq!(
        unsafe { address.network_node() },
        ([1, 2, 3, 4], [5, 6, 7, 8, 9, 10])
    );
    assert!(!unsafe { address.is_broadcast() });
}

#[test]
fn a_single_non_ff_byte_defeats_broadcast() {
    // `IPXADDR.CPP:280-291` requires every one of the ten bytes.
    let mut bytes = ([0xff; 4], [0xff; 6]);
    let mut address = from_network_node(&bytes.0, &bytes.1);
    bytes.0[3] = 0xfe;
    address = from_network_node(&bytes.0, &bytes.1);
    assert!(!unsafe { address.is_broadcast() });

    let mut node = [0xff; 6];
    node[5] = 0xfe;
    let mut address = from_network_node(&[0xff; 4], &node);
    assert!(!unsafe { address.is_broadcast() });
}

#[test]
fn the_header_constructor_takes_the_source_fields() {
    let h = header([9, 8, 7, 6], [1, 2, 3, 4, 5, 6]);
    let address = from_header(&h);
    assert_eq!(
        unsafe { address.network_node() },
        ([9, 8, 7, 6], [1, 2, 3, 4, 5, 6])
    );
}

#[test]
fn set_address_overwrites_both_fields() {
    let mut address = from_network_node(&[1, 1, 1, 1], &[1; 6]);
    unsafe { address.set_network_node(&[2, 3, 4, 5], &[6, 7, 8, 9, 10, 11]) };
    assert_eq!(
        unsafe { address.network_node() },
        ([2, 3, 4, 5], [6, 7, 8, 9, 10, 11])
    );
}

#[test]
fn set_address_from_header_and_from_null() {
    let mut address = from_network_node(&[1, 2, 3, 4], &[5, 6, 7, 8, 9, 10]);

    let h = header(
        [0x10, 0x20, 0x30, 0x40],
        [0x11, 0x22, 0x33, 0x44, 0x55, 0x66],
    );
    unsafe { address.set_header((&h as *const IPXHEADER) as *mut IPXHEADER) };
    assert_eq!(
        unsafe { address.network_node() },
        (
            [0x10, 0x20, 0x30, 0x40],
            [0x11, 0x22, 0x33, 0x44, 0x55, 0x66]
        )
    );

    // `:202-203`: the shipped else branch, "address is meaningless when using
    // winsock" -- ones, not zeros and not broadcast.
    unsafe { address.set_header(std::ptr::null_mut()) };
    assert_eq!(unsafe { address.network_node() }, ([1; 4], [1; 6]));
    assert!(!unsafe { address.is_broadcast() });
}

#[test]
fn get_address_writes_the_caller_buffers() {
    let address = from_network_node(&[1, 2, 3, 4], &[5, 6, 7, 8, 9, 10]);
    let (net, node) = unsafe { address.network_node() };
    assert_eq!(net, [1, 2, 3, 4]);
    assert_eq!(node, [5, 6, 7, 8, 9, 10]);
}

#[test]
fn get_address_writes_the_header_destination_fields() {
    let address = from_network_node(&[1, 2, 3, 4], &[5, 6, 7, 8, 9, 10]);
    let mut h = header([0xaa; 4], [0xbb; 6]);
    unsafe { address.write_header(&mut h) };
    assert_eq!(h.DestNetworkNumber, [1, 2, 3, 4]);
    assert_eq!(h.DestNetworkNode, [5, 6, 7, 8, 9, 10]);
    // The Source fields are untouched.
    assert_eq!(h.SourceNetworkNumber, [0xaa; 4]);
    assert_eq!(h.SourceNetworkNode, [0xbb; 6]);
}

#[test]
fn equality_falls_back_to_the_node_when_a_network_number_is_zero() {
    // `IPXADDR.CPP:322-334`: either network all zero -> compare node only.
    let mut a = from_network_node(&[0, 0, 0, 0], &[7, 7, 7, 7, 7, 7]);
    let mut b = from_network_node(&[9, 9, 9, 9], &[7, 7, 7, 7, 7, 7]);
    assert_eq!(
        unsafe { IPXAddressClass::operator_eq(&raw mut a, &raw mut b) },
        1
    );
    assert_eq!(
        unsafe { IPXAddressClass::operator_ne(&raw mut a, &raw mut b) },
        0
    );

    let mut c = from_network_node(&[0, 0, 0, 0], &[7, 7, 7, 7, 7, 6]);
    assert_eq!(
        unsafe { IPXAddressClass::operator_eq(&raw mut a, &raw mut c) },
        0
    );
    assert_eq!(
        unsafe { IPXAddressClass::operator_ne(&raw mut a, &raw mut c) },
        1
    );
}

#[test]
fn equality_compares_both_fields_otherwise() {
    // `IPXADDR.CPP:343-345`.
    let mut a = from_network_node(&[1, 2, 3, 4], &[5, 6, 7, 8, 9, 10]);
    let mut b = from_network_node(&[1, 2, 3, 4], &[5, 6, 7, 8, 9, 10]);
    assert_eq!(
        unsafe { IPXAddressClass::operator_eq(&raw mut a, &raw mut b) },
        1
    );

    let mut c = from_network_node(&[1, 2, 3, 5], &[5, 6, 7, 8, 9, 10]);
    assert_eq!(
        unsafe { IPXAddressClass::operator_eq(&raw mut a, &raw mut c) },
        0
    );
}

#[test]
fn relational_operators_are_a_ten_byte_memcmp() {
    // `IPXADDR.CPP:423-486`; the network number is the high-order part, so a
    // larger network wins even when the node address is smaller.
    let mut low = from_network_node(&[0, 0, 0, 1], &[0xff; 6]);
    let mut high = from_network_node(&[0, 0, 0, 2], &[0; 6]);

    assert_eq!(
        unsafe { IPXAddressClass::operator_gt(&raw mut high, &raw mut low) },
        1
    );
    assert_eq!(
        unsafe { IPXAddressClass::operator_lt(&raw mut high, &raw mut low) },
        0
    );
    assert_eq!(
        unsafe { IPXAddressClass::operator_ge(&raw mut high, &raw mut low) },
        1
    );
    assert_eq!(
        unsafe { IPXAddressClass::operator_le(&raw mut high, &raw mut low) },
        0
    );
    assert_eq!(
        unsafe { IPXAddressClass::operator_gt(&raw mut low, &raw mut high) },
        0
    );
    assert_eq!(
        unsafe { IPXAddressClass::operator_lt(&raw mut low, &raw mut high) },
        1
    );

    // Equal objects: >= and <= are both true, > and < both false.
    let mut same = from_network_node(&[0, 0, 0, 1], &[0xff; 6]);
    assert_eq!(
        unsafe { IPXAddressClass::operator_ge(&raw mut low, &raw mut same) },
        1
    );
    assert_eq!(
        unsafe { IPXAddressClass::operator_le(&raw mut low, &raw mut same) },
        1
    );
    assert_eq!(
        unsafe { IPXAddressClass::operator_gt(&raw mut low, &raw mut same) },
        0
    );
    assert_eq!(
        unsafe { IPXAddressClass::operator_lt(&raw mut low, &raw mut same) },
        0
    );
}
