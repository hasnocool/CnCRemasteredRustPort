//! `IPXAddressClass` — `TIBERIANDAWN/IPXADDR.CPP`, translated.
//!
//! The unit is the IPX address utility (`IPXADDR.H:50-100`): two array fields,
//! `NetworkNumber` (`unsigned char[4]`) and `NodeAddress` (`unsigned char[6]`),
//! and nothing else. Measured: **127 own live lines**, class set
//! `['IPXAddressClass']`. There is no base class, no virtual function and no
//! global; the closure is `IPX.H`'s address vocabulary
//! (`NetNumType`/`NetNodeType`/`IPXHeaderType`) plus the C library's
//! `memcpy`/`memset`/`memcmp`.
//!
//! The shipped behaviour, read off the source:
//!
//! * the default constructor (`:66-79`) fills **all ten bytes with `0xff`** —
//!   the IPX broadcast address;
//! * `IPXAddressClass(net, node)` (`:98-103`) copies four and six bytes;
//! * `IPXAddressClass(IPXHeaderType *)` (`:124-129`) copies the header's
//!   Source fields;
//! * `Set_Address(net, node)` (`:148-153`) and `Set_Address(header*)`
//!   (`:174-211`) assign the same two fields. The `VIRTUAL_SUBNET_SERVER`
//!   variant is compiled out by the shipped define set, so a null header takes
//!   the shipped else branch: `memset(..., 1, ...)` — the "meaningless when
//!   using winsock" address, **not** broadcast and **not** zero;
//! * `Get_Address(net, node)` (`:230-235`) copies the fields out, and
//!   `Get_Address(header*)` (`:254-259`) writes the **Dest** fields;
//! * `Is_Broadcast` (`:278-295`) returns `bool` (the Tiberian Dawn spelling,
//!   `IPXADDR.H:79`) and is true exactly when all ten bytes are `0xff`;
//! * `operator==`/`operator!=` (`:318-402`) compare **only the node address**
//!   when either network number is all zero (NETX not running), otherwise both
//!   fields; `operator> < >= <=` (`:423-490`) are a raw `memcmp` of the ten
//!   bytes, in field order — the network number is the high-order part.
//!
//! The default constructor is restored by `tools/patch_ipxaddr_output.py`:
//! cpp2rust lowers it through `DefaultConstructibleUnsafe`, which the
//! normaliser drops, and the emitted `Default` impl hands back `zeroed()`.
//! That difference is observable (all-`0xff` is broadcast, all-zero is not), so
//! the patch re-emits the shipped body as `construct_0` and points `Default` at
//! it.
//!
//! The C ABI below is what `cpp/harness/ipxaddr_diff.cpp` drives on both sides;
//! `tests/parity.rs` pins the same values read off the shipped source.

#![allow(non_camel_case_types)]
#![allow(non_snake_case)]
#![allow(dead_code)]
#![allow(clippy::all)]

pub use cnc_support::libcshim;
pub use cnc_support::postfix;

#[allow(
    unused_parens,
    unused_mut,
    unused_unsafe,
    unused_labels,
    unused_variables,
    unused_assignments,
    unused_must_use,
    redundant_semicolons,
    unreachable_code,
    non_upper_case_globals,
    non_snake_case,
    non_camel_case_types,
    dead_code,
    private_interfaces,
    while_true,
    unused_imports,
    unreachable_patterns,
    static_mut_refs,
    path_statements,
    unconditional_recursion,
    repeated_reprs,
    clippy::all
)]
mod generated {
    use crate::libcshim::*;
    use crate::postfix::*;
    include!("generated.rs");
}

pub use generated::*;

pub type NetNumType = [u8; 4];
pub type NetNodeType = [u8; 6];

/// The ten address bytes in field order: network number, then node address.
pub const ADDRESS_BYTES: usize = 10;

// ---------------------------------------------------------------------------
// The typed surface. Each function is the shipped member, called through the
// generated raw pointer; the wrapper owns nothing and copies nothing beyond
// what the member copies.
// ---------------------------------------------------------------------------

/// `IPXAddressClass::IPXAddressClass(void)` — the broadcast address.
pub fn new_broadcast() -> IPXAddressClass {
    let mut value: IPXAddressClass = unsafe { std::mem::zeroed() };
    unsafe { IPXAddressClass::construct_0(&raw mut value) };
    value
}

/// `IPXAddressClass::IPXAddressClass(NetNumType, NetNodeType)`.
pub fn from_network_node(net: &NetNumType, node: &NetNodeType) -> IPXAddressClass {
    let mut value: IPXAddressClass = unsafe { std::mem::zeroed() };
    unsafe {
        IPXAddressClass::construct_2(
            &raw mut value,
            net.as_ptr() as *mut u8,
            node.as_ptr() as *mut u8,
        )
    };
    value
}

/// `IPXAddressClass::IPXAddressClass(IPXHeaderType *)` — the Source fields.
pub fn from_header(header: &IPXHEADER) -> IPXAddressClass {
    let mut value: IPXAddressClass = unsafe { std::mem::zeroed() };
    unsafe {
        IPXAddressClass::construct_1(
            &raw mut value,
            (header as *const IPXHEADER) as *mut IPXHEADER,
        )
    };
    value
}

impl IPXAddressClass {
    /// `IPXAddressClass::Set_Address(NetNumType, NetNodeType)`.
    pub unsafe fn set_network_node(&mut self, net: &NetNumType, node: &NetNodeType) {
        IPXAddressClass::Set_Address_4(self, net.as_ptr() as *mut u8, node.as_ptr() as *mut u8);
    }

    /// `IPXAddressClass::Set_Address(IPXHeaderType *)`. A null header takes the
    /// shipped `memset(..., 1, ...)` branch.
    pub unsafe fn set_header(&mut self, header: *mut IPXHEADER) {
        IPXAddressClass::Set_Address_5(self, header);
    }

    /// `IPXAddressClass::Get_Address(NetNumType, NetNodeType)`.
    pub unsafe fn network_node(&self) -> (NetNumType, NetNodeType) {
        let mut net: NetNumType = [0; 4];
        let mut node: NetNodeType = [0; 6];
        IPXAddressClass::Get_Address_6(
            self as *const Self as *mut Self,
            net.as_mut_ptr(),
            node.as_mut_ptr(),
        );
        (net, node)
    }

    /// `IPXAddressClass::Get_Address(IPXHeaderType *)` — writes the Dest fields.
    pub unsafe fn write_header(&self, header: &mut IPXHEADER) {
        IPXAddressClass::Get_Address_7(self as *const Self as *mut Self, header as *mut IPXHEADER);
    }

    /// `IPXAddressClass::Is_Broadcast` — all ten bytes `0xff`.
    pub unsafe fn is_broadcast(&mut self) -> bool {
        IPXAddressClass::Is_Broadcast(self)
    }
}

// ---------------------------------------------------------------------------
// C ABI. The layout is `#[repr(C)]` over two byte arrays, so a caller may hold
// the object in a 10-byte buffer (alignment 1) exactly as the C++ side does.
// ---------------------------------------------------------------------------

#[no_mangle]
pub unsafe extern "C" fn cnc_ipxaddr_td_default(out: *mut IPXAddressClass) {
    IPXAddressClass::construct_0(out);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ipxaddr_td_from_network_node(
    out: *mut IPXAddressClass,
    net: *const u8,
    node: *const u8,
) {
    IPXAddressClass::construct_2(out, net as *mut u8, node as *mut u8);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ipxaddr_td_from_header(
    out: *mut IPXAddressClass,
    header: *mut IPXHEADER,
) {
    IPXAddressClass::construct_1(out, header);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ipxaddr_td_set_network_node(
    this: *mut IPXAddressClass,
    net: *const u8,
    node: *const u8,
) {
    IPXAddressClass::Set_Address_4(this, net as *mut u8, node as *mut u8);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ipxaddr_td_set_header(
    this: *mut IPXAddressClass,
    header: *mut IPXHEADER,
) {
    IPXAddressClass::Set_Address_5(this, header);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ipxaddr_td_get_network_node(
    this: *mut IPXAddressClass,
    net: *mut u8,
    node: *mut u8,
) {
    IPXAddressClass::Get_Address_6(this, net, node);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ipxaddr_td_get_header(
    this: *mut IPXAddressClass,
    header: *mut IPXHEADER,
) {
    IPXAddressClass::Get_Address_7(this, header);
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ipxaddr_td_is_broadcast(this: *mut IPXAddressClass) -> i32 {
    IPXAddressClass::Is_Broadcast(this) as i32
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ipxaddr_td_eq(
    this: *mut IPXAddressClass,
    other: *mut IPXAddressClass,
) -> i32 {
    IPXAddressClass::operator_eq(this, other)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ipxaddr_td_ne(
    this: *mut IPXAddressClass,
    other: *mut IPXAddressClass,
) -> i32 {
    IPXAddressClass::operator_ne(this, other)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ipxaddr_td_gt(
    this: *mut IPXAddressClass,
    other: *mut IPXAddressClass,
) -> i32 {
    IPXAddressClass::operator_gt(this, other)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ipxaddr_td_lt(
    this: *mut IPXAddressClass,
    other: *mut IPXAddressClass,
) -> i32 {
    IPXAddressClass::operator_lt(this, other)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ipxaddr_td_ge(
    this: *mut IPXAddressClass,
    other: *mut IPXAddressClass,
) -> i32 {
    IPXAddressClass::operator_ge(this, other)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ipxaddr_td_le(
    this: *mut IPXAddressClass,
    other: *mut IPXAddressClass,
) -> i32 {
    IPXAddressClass::operator_le(this, other)
}

#[no_mangle]
pub unsafe extern "C" fn cnc_ipxaddr_td_bytes(this: *const IPXAddressClass, out: *mut u8) {
    let (net, node) = (*this).network_node();
    std::ptr::copy_nonoverlapping(net.as_ptr(), out, 4);
    std::ptr::copy_nonoverlapping(node.as_ptr(), out.add(4), 6);
}

#[test]
fn the_crate_is_wired() {
    let address = new_broadcast();
    assert_eq!(unsafe { address.network_node() }, ([0xff; 4], [0xff; 6]));
}
