extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn Init_TEN_0() -> i32 {
    return (1);
}
pub unsafe fn Shutdown_TEN_1() {}
pub unsafe fn Connect_TEN_2() {
    return;
}
pub unsafe fn Destroy_TEN_Connection_3(mut id: i32, mut error: i32) {
    id = id;
    error = error;
}
pub unsafe fn Debug_Mono_4() {}
pub unsafe fn Send_TEN_Win_Packet_5() {}
pub unsafe fn Send_TEN_Alliance_6(mut whom: *mut libc::c_char, mut ally: i32) {
    whom = whom;
    ally = ally;
}
pub unsafe fn Send_TEN_Out_Of_Sync_7() {}
pub unsafe fn Send_TEN_Packet_Too_Late_8() {}
pub unsafe fn __cpp2rust_init_globals() {}
