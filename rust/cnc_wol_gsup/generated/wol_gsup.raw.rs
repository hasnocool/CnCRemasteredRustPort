extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub unsafe fn bSpecialAftermathScenario_0(mut szScenarioDescription: *const libc::c_char) -> bool {
    if (((((((libc::strcmp(
        szScenarioDescription,
        c"Booby Traps (Mega 8 players)".as_ptr(),
    )) == (0))
        || ((libc::strcmp(
            szScenarioDescription,
            c"Central Conflict Extreme (Mega 8 players)".as_ptr(),
        )) == (0)))
        || ((libc::strcmp(
            szScenarioDescription,
            c"Circles of Death (Mega 8 players)".as_ptr(),
        )) == (0)))
        || ((libc::strcmp(
            szScenarioDescription,
            c"Holy Grounds (Mega 8 players)".as_ptr(),
        )) == (0)))
        || ((libc::strcmp(
            szScenarioDescription,
            c"Island Wars Extreme (Mega 8 players)".as_ptr(),
        )) == (0)))
        || ((libc::strcmp(
            szScenarioDescription,
            c"King of the Hills Extreme (Mega 8 players)".as_ptr(),
        )) == (0)))
        || ((libc::strcmp(
            szScenarioDescription,
            c"The Hills Have Eyes (Mega 8 players)".as_ptr(),
        )) == (0))
    {
        return true;
    }
    return false;
}
pub unsafe fn ScenarioIndex_From_Filename_1(mut szScenarioFilename: *const libc::c_char) -> i32 {
    return -1_i32;
}
pub unsafe fn __cpp2rust_init_globals() {}
