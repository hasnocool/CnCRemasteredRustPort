extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type HousesType = libc::c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_GOOD: HousesType = 0;
pub const HousesType_HOUSE_BAD: HousesType = 1;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 2;
pub const HousesType_HOUSE_JP: HousesType = 3;
pub const HousesType_HOUSE_MULTI1: HousesType = 4;
pub const HousesType_HOUSE_MULTI2: HousesType = 5;
pub const HousesType_HOUSE_MULTI3: HousesType = 6;
pub const HousesType_HOUSE_MULTI4: HousesType = 7;
pub const HousesType_HOUSE_MULTI5: HousesType = 8;
pub const HousesType_HOUSE_MULTI6: HousesType = 9;
pub const HousesType_HOUSE_COUNT: HousesType = 10;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
pub type ScenarioPlayerEnum = libc::c_char;
pub const ScenarioPlayerEnum_SCEN_PLAYER_NONE: ScenarioPlayerEnum = -1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_GDI: ScenarioPlayerEnum = 0;
pub const ScenarioPlayerEnum_SCEN_PLAYER_NOD: ScenarioPlayerEnum = 1;
pub const ScenarioPlayerEnum_SCEN_PLAYER_JP: ScenarioPlayerEnum = 2;
pub const ScenarioPlayerEnum_SCEN_PLAYER_2PLAYER: ScenarioPlayerEnum = 3;
pub const ScenarioPlayerEnum_SCEN_PLAYER_MPLAYER: ScenarioPlayerEnum = 4;
pub const ScenarioPlayerEnum_SCEN_PLAYER_COUNT: ScenarioPlayerEnum = 5;
pub const ScenarioPlayerEnum_SCEN_PLAYER_FIRST: ScenarioPlayerEnum = 0;
pub unsafe fn Choose_Side_2() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_0)) = HousesType_HOUSE_GOOD;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_1)) =
        ScenarioPlayerEnum_SCEN_PLAYER_GDI;
    return;
}
pub static mut Whom_0: std::cell::LazyCell<HousesType> =
    std::cell::LazyCell::new(|| unsafe { HousesType_HOUSE_NONE });
pub static mut ScenPlayer_1: std::cell::LazyCell<ScenarioPlayerEnum> =
    std::cell::LazyCell::new(|| unsafe { ScenarioPlayerEnum_SCEN_PLAYER_NONE });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Whom_0);
    std::cell::LazyCell::force(&*&raw const ScenPlayer_1);
}
