extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn IPX_Initialise_1() -> i32 {
    return 0;
}
pub unsafe fn IPX_Get_Outstanding_Buffer95_2(mut buffer: *mut u8) -> i32 {
    return 0;
}
pub unsafe fn IPX_Shut_Down95_3() {}
pub unsafe fn IPX_Send_Packet95_4(
    mut _a0: *mut u8,
    mut _a1: *mut u8,
    mut _a2: i32,
    mut _a3: *mut u8,
    mut _a4: *mut u8,
) -> i32 {
    return 0;
}
pub unsafe fn IPX_Broadcast_Packet95_5(mut _a0: *mut u8, mut _a1: i32) -> i32 {
    return 0;
}
pub unsafe fn IPX_Start_Listening95_6() -> i32 {
    return 0;
}
pub unsafe fn IPX_Open_Socket95_7(mut socket: i32) -> i32 {
    return 0;
}
pub unsafe fn IPX_Close_Socket95_8(mut socket: i32) {}
pub unsafe fn IPX_Get_Connection_Number95_9() -> i32 {
    return 0;
}
pub unsafe fn IPX_Get_Local_Target95_10(
    mut _a0: *mut u8,
    mut _a1: *mut u8,
    mut _a2: u16,
    mut _a3: *mut u8,
) -> i32 {
    return 0;
}
pub static mut WindowsNT_0: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn Load_IPX_Dll_11() -> bool {
    return false;
}
pub unsafe fn Unload_IPX_Dll_12() {}
pub unsafe fn IPX_Open_Socket_13(mut socket: u16) -> i32 {
    return -1_i32;
}
pub unsafe fn IPX_Close_Socket_14(mut socket: u16) -> i32 {
    return (0);
}
pub unsafe fn IPX_Get_Connection_Number_15() -> i32 {
    return -1_i32;
}
pub unsafe fn IPX_Broadcast_Packet_16(mut buf: *mut u8, mut buflen: i32) -> i32 {
    return 0;
}
pub unsafe fn IPX_Get_Local_Target_17(
    mut dest_network: *mut u8,
    mut dest_node: *mut u8,
    mut dest_socket: u16,
    mut bridge_address: *mut u8,
) -> i32 {
    return 0;
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const WindowsNT_0);
}
