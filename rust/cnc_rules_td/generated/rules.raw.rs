extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type DiffType = u8;
pub const DiffType_DIFF_EASY: DiffType = 0;
pub const DiffType_DIFF_NORMAL: DiffType = 1;
pub const DiffType_DIFF_HARD: DiffType = 2;
pub const DiffType_DIFF_COUNT: DiffType = 3;
pub const DiffType_DIFF_FIRST: DiffType = 0;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DifficultyClass {
    pub FirepowerBias: f32,
    pub GroundspeedBias: f32,
    pub AirspeedBias: f32,
    pub ArmorBias: f32,
    pub ROFBias: f32,
    pub CostBias: f32,
    pub BuildSpeedBias: f32,
    pub RepairDelay: f32,
    pub BuildDelay: f32,
    pub IsBuildSlowdown: u32,
    pub IsWallDestroyer: u32,
    pub IsContentScan: u32,
}
impl DefaultConstructibleUnsafe for DifficultyClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).FirepowerBias).write(1_f32);
        (&raw mut (*this).GroundspeedBias).write(1_f32);
        (&raw mut (*this).AirspeedBias).write(1_f32);
        (&raw mut (*this).ArmorBias).write(1_f32);
        (&raw mut (*this).ROFBias).write(1_f32);
        (&raw mut (*this).CostBias).write(1_f32);
        (&raw mut (*this).BuildSpeedBias).write(1_f32);
        (&raw mut (*this).RepairDelay).write(0.02_f32);
        (&raw mut (*this).BuildDelay).write(0.03_f32);
        (&raw mut (*this).IsBuildSlowdown).write((false as u32));
        (&raw mut (*this).IsWallDestroyer).write((true as u32));
        (&raw mut (*this).IsContentScan).write((false as u32));
    }
}
impl Default for DifficultyClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DifficultyClass = <DifficultyClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct RulesClass {
    pub BaseSizeAdd: i32,
    pub PowerSurplus: i32,
    pub AttackInterval: i32,
    pub AttackDelay: i32,
    pub PowerEmergencyFraction: u16,
    pub HelipadRatio: u16,
    pub HelipadLimit: i32,
    pub TeslaRatio: u16,
    pub TeslaLimit: i32,
    pub AARatio: u16,
    pub AALimit: i32,
    pub DefenseRatio: u16,
    pub DefenseLimit: i32,
    pub WarRatio: u16,
    pub WarLimit: i32,
    pub BarracksRatio: u16,
    pub BarracksLimit: i32,
    pub RefineryLimit: i32,
    pub RefineryRatio: u16,
    pub AirstripRatio: u16,
    pub AirstripLimit: i32,
    pub MaxIQ: i32,
    pub IQSuperWeapons: i32,
    pub IQProduction: i32,
    pub IQGuardArea: i32,
    pub IQRepairSell: i32,
    pub IQCrush: i32,
    pub IQScatter: i32,
    pub IQContentScan: i32,
    pub IQAircraft: i32,
    pub IQHarvester: i32,
    pub IQSellBack: i32,
    pub InfantryReserve: i32,
    pub InfantryBaseMult: i32,
    pub IsComputerParanoid: bool,
    pub AllowSuperWeapons: bool,
    pub Diff: [DifficultyClass; 3],
}
impl DefaultConstructibleUnsafe for RulesClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).BaseSizeAdd).write(3);
        (&raw mut (*this).PowerSurplus).write(50);
        (&raw mut (*this).AttackInterval).write(3);
        (&raw mut (*this).AttackDelay).write(5);
        (&raw mut (*this).PowerEmergencyFraction).write(192_u16);
        (&raw mut (*this).HelipadRatio).write(30_u16);
        (&raw mut (*this).HelipadLimit).write(5);
        (&raw mut (*this).TeslaRatio).write(0_u16);
        (&raw mut (*this).TeslaLimit).write(0_i32);
        (&raw mut (*this).AARatio).write(36_u16);
        (&raw mut (*this).AALimit).write(10);
        (&raw mut (*this).DefenseRatio).write(102_u16);
        (&raw mut (*this).DefenseLimit).write(40);
        (&raw mut (*this).WarRatio).write(25_u16);
        (&raw mut (*this).WarLimit).write(2);
        (&raw mut (*this).BarracksRatio).write(40_u16);
        (&raw mut (*this).BarracksLimit).write(2);
        (&raw mut (*this).RefineryLimit).write(4);
        (&raw mut (*this).RefineryRatio).write(40_u16);
        (&raw mut (*this).AirstripRatio).write(30_u16);
        (&raw mut (*this).AirstripLimit).write(5);
        (&raw mut (*this).MaxIQ).write(5);
        (&raw mut (*this).IQSuperWeapons).write(4);
        (&raw mut (*this).IQProduction).write(5);
        (&raw mut (*this).IQGuardArea).write(4);
        (&raw mut (*this).IQRepairSell).write(1);
        (&raw mut (*this).IQCrush).write(2);
        (&raw mut (*this).IQScatter).write(3);
        (&raw mut (*this).IQContentScan).write(4);
        (&raw mut (*this).IQAircraft).write(4);
        (&raw mut (*this).IQHarvester).write(2);
        (&raw mut (*this).IQSellBack).write(2);
        (&raw mut (*this).InfantryReserve).write(3000);
        (&raw mut (*this).InfantryBaseMult).write(1);
        (&raw mut (*this).IsComputerParanoid).write(true);
        (&raw mut (*this).AllowSuperWeapons).write(true);
        (&raw mut (*this).Diff).write(std::array::from_fn::<_, 3, _>(|_| {
            let mut __v: DifficultyClass = <DifficultyClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
    }
}
impl Default for RulesClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RulesClass = <RulesClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
