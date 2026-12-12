extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct IPXHEADER {
    pub CheckSum: u16,
    pub Length: u16,
    pub TransportControl: u8,
    pub PacketType: u8,
    pub DestNetworkNumber: [u8; 4],
    pub DestNetworkNode: [u8; 6],
    pub DestNetworkSocket: u16,
    pub SourceNetworkNumber: [u8; 4],
    pub SourceNetworkNode: [u8; 6],
    pub SourceNetworkSocket: u16,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct anon_0 {
    pub Address: *mut ::libc::c_void,
    pub Length: u16,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct ECB {
    pub Link_Address: *mut ::libc::c_void,
    pub Event_Service_Routine: Option<unsafe fn()>,
    pub InUse: u8,
    pub CompletionCode: u8,
    pub SocketNumber: u16,
    pub ConnectionID: u16,
    pub RestOfWorkspace: u16,
    pub DriverWorkspace: [u8; 12],
    pub ImmediateAddress: [u8; 6],
    pub PacketCount: u16,
    pub Packet: [anon_0; 2],
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct RMIType {
    pub edi: i32,
    pub esi: i32,
    pub ebp: i32,
    pub Reserved: i32,
    pub ebx: i32,
    pub edx: i32,
    pub ecx: i32,
    pub eax: i32,
    pub Flags: i16,
    pub es: i16,
    pub ds: i16,
    pub fs: i16,
    pub gs: i16,
    pub ip: i16,
    pub cs: i16,
    pub sp: i16,
    pub ss: i16,
}
pub static mut initialise_result_1: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut initialise_calls_2: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn IPX_Initialise_3() -> i32 {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut initialise_calls_2)).postfix_inc();
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut initialise_result_1));
}
pub unsafe fn CNC_IPX_Initialise_Set_4(mut result: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut initialise_result_1)) = result;
}
pub unsafe fn CNC_IPX_Initialise_Calls_5() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut initialise_calls_2));
}
pub unsafe fn CNC_IPX_Initialise_Reset_6() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut initialise_result_1)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut initialise_calls_2)) = 0;
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn IPX_SPX_Installed_7() -> i32 {
    return (unsafe { IPX_Initialise_3() });
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const initialise_result_1);
    std::cell::LazyCell::force(&*&raw const initialise_calls_2);
}
