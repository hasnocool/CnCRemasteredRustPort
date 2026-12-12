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
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn Destroy_Connection_0(mut _a0: i32, mut _a1: i32) {}
pub unsafe fn Process_Global_Packet_1(
    mut _a0: *mut GlobalPacketType,
    mut _a1: *mut IPXAddressClass,
) -> bool {
    return false;
}
pub unsafe fn Client_Remote_Connect_2() -> bool {
    return false;
}
pub unsafe fn Server_Remote_Connect_3() -> bool {
    return false;
}
pub unsafe fn Init_Network_4() -> bool {
    return false;
}
pub unsafe fn Remote_Connect_5() -> bool {
    return false;
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct IPXAddressClass;
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct GlobalPacketType;
pub unsafe fn __cpp2rust_init_globals() {}
