extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type UnitType = libc::c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_LTANK: UnitType = 2;
pub const UnitType_UNIT_STANK: UnitType = 3;
pub const UnitType_UNIT_FTANK: UnitType = 4;
pub const UnitType_UNIT_VICE: UnitType = 5;
pub const UnitType_UNIT_APC: UnitType = 6;
pub const UnitType_UNIT_MLRS: UnitType = 7;
pub const UnitType_UNIT_JEEP: UnitType = 8;
pub const UnitType_UNIT_BUGGY: UnitType = 9;
pub const UnitType_UNIT_HARVESTER: UnitType = 10;
pub const UnitType_UNIT_ARTY: UnitType = 11;
pub const UnitType_UNIT_MSAM: UnitType = 12;
pub const UnitType_UNIT_HOVER: UnitType = 13;
pub const UnitType_UNIT_MHQ: UnitType = 14;
pub const UnitType_UNIT_GUNBOAT: UnitType = 15;
pub const UnitType_UNIT_MCV: UnitType = 16;
pub const UnitType_UNIT_BIKE: UnitType = 17;
pub const UnitType_UNIT_TRIC: UnitType = 18;
pub const UnitType_UNIT_TREX: UnitType = 19;
pub const UnitType_UNIT_RAPT: UnitType = 20;
pub const UnitType_UNIT_STEG: UnitType = 21;
pub const UnitType_UNIT_COUNT: UnitType = 22;
pub const UnitType_UNIT_FIRST: UnitType = 0;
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
pub type DirType = u8;
pub const DirType_DIR_MIN: DirType = 0;
pub const DirType_DIR_N: DirType = 0;
pub const DirType_DIR_NE: DirType = 32;
pub const DirType_DIR_E: DirType = 64;
pub const DirType_DIR_SE: DirType = 96;
pub const DirType_DIR_S: DirType = 128;
pub const DirType_DIR_SW: DirType = 160;
pub const DirType_DIR_SW_X1: DirType = 152;
pub const DirType_DIR_SW_X2: DirType = 144;
pub const DirType_DIR_W: DirType = 192;
pub const DirType_DIR_NW: DirType = 224;
pub const DirType_DIR_MAX: DirType = 254;
pub type FacingType = libc::c_char;
pub const FacingType_FACING_NONE: FacingType = -1;
pub const FacingType_FACING_N: FacingType = 0;
pub const FacingType_FACING_NE: FacingType = 1;
pub const FacingType_FACING_E: FacingType = 2;
pub const FacingType_FACING_SE: FacingType = 3;
pub const FacingType_FACING_S: FacingType = 4;
pub const FacingType_FACING_SW: FacingType = 5;
pub const FacingType_FACING_W: FacingType = 6;
pub const FacingType_FACING_NW: FacingType = 7;
pub unsafe fn Dir_Facing_0(mut facing: DirType) -> FacingType {
    return (((((((facing as i32) + (16)) as u8) as i32) & (255)) >> (5)) as FacingType);
}
pub unsafe fn Facing_Dir_1(mut facing: FacingType) -> DirType {
    return (((facing as i32) << (5)) as DirType);
}
pub type FireErrorType = u8;
pub const FireErrorType_FIRE_OK: FireErrorType = 0;
pub const FireErrorType_FIRE_AMMO: FireErrorType = 1;
pub const FireErrorType_FIRE_FACING: FireErrorType = 2;
pub const FireErrorType_FIRE_REARM: FireErrorType = 3;
pub const FireErrorType_FIRE_ROTATING: FireErrorType = 4;
pub const FireErrorType_FIRE_ILLEGAL: FireErrorType = 5;
pub const FireErrorType_FIRE_CANT: FireErrorType = 6;
pub const FireErrorType_FIRE_MOVING: FireErrorType = 7;
pub const FireErrorType_FIRE_RANGE: FireErrorType = 8;
pub const FireErrorType_FIRE_CLOAKED: FireErrorType = 9;
pub const FireErrorType_FIRE_BUSY: FireErrorType = 10;
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub type WeaponType = libc::c_char;
pub const WeaponType_WEAPON_NONE: WeaponType = -1;
pub const WeaponType_WEAPON_RIFLE: WeaponType = 0;
pub const WeaponType_WEAPON_CHAIN_GUN: WeaponType = 1;
pub const WeaponType_WEAPON_PISTOL: WeaponType = 2;
pub const WeaponType_WEAPON_M16: WeaponType = 3;
pub const WeaponType_WEAPON_DRAGON: WeaponType = 4;
pub const WeaponType_WEAPON_FLAMETHROWER: WeaponType = 5;
pub const WeaponType_WEAPON_FLAME_TONGUE: WeaponType = 6;
pub const WeaponType_WEAPON_CHEMSPRAY: WeaponType = 7;
pub const WeaponType_WEAPON_GRENADE: WeaponType = 8;
pub const WeaponType_WEAPON_75MM: WeaponType = 9;
pub const WeaponType_WEAPON_105MM: WeaponType = 10;
pub const WeaponType_WEAPON_120MM: WeaponType = 11;
pub const WeaponType_WEAPON_TURRET_GUN: WeaponType = 12;
pub const WeaponType_WEAPON_MAMMOTH_TUSK: WeaponType = 13;
pub const WeaponType_WEAPON_MLRS: WeaponType = 14;
pub const WeaponType_WEAPON_155MM: WeaponType = 15;
pub const WeaponType_WEAPON_M60MG: WeaponType = 16;
pub const WeaponType_WEAPON_TOMAHAWK: WeaponType = 17;
pub const WeaponType_WEAPON_TOW_TWO: WeaponType = 18;
pub const WeaponType_WEAPON_NAPALM: WeaponType = 19;
pub const WeaponType_WEAPON_OBELISK_LASER: WeaponType = 20;
pub const WeaponType_WEAPON_NIKE: WeaponType = 21;
pub const WeaponType_WEAPON_HONEST_JOHN: WeaponType = 22;
pub const WeaponType_WEAPON_STEG: WeaponType = 23;
pub const WeaponType_WEAPON_TREX: WeaponType = 24;
pub const WeaponType_WEAPON_COUNT: WeaponType = 25;
pub type SpeedType = libc::c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_HARVESTER: SpeedType = 2;
pub const SpeedType_SPEED_WHEEL: SpeedType = 3;
pub const SpeedType_SPEED_WINGED: SpeedType = 4;
pub const SpeedType_SPEED_HOVER: SpeedType = 5;
pub const SpeedType_SPEED_FLOAT: SpeedType = 6;
pub const SpeedType_SPEED_COUNT: SpeedType = 7;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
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
pub struct UnitTypeClass {
    pub Type: UnitType,
    pub Primary: WeaponType,
    pub Secondary: WeaponType,
    pub IsFireAnim: u32,
    pub IsLockTurret: u32,
    pub IsTurretEquipped: u32,
    pub Speed: SpeedType,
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
pub struct WeaponTypeClass {
    pub Sound: libc::c_char,
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(DirType, construct_1, value)]
#[cpp_into(DirType, to_DirType)]
pub struct FacingClass {
    CurrentFacing: DirType,
    DesiredFacing: DirType,
}
impl FacingClass {
    pub unsafe fn construct_1(this: *mut Self, mut dir: DirType) {
        (&raw mut (*this).CurrentFacing).write(0_u8);
        (&raw mut (*this).DesiredFacing).write(0_u8);
        (*this).CurrentFacing = {
            (*this).DesiredFacing = dir;
            (*this).DesiredFacing
        };
    }
    pub unsafe fn to_DirType(this: *const Self) -> DirType {
        return (*this).CurrentFacing;
    }
    pub unsafe fn Current(this: *const Self) -> DirType {
        return (*this).CurrentFacing;
    }
    pub unsafe fn Desired(this: *const Self) -> DirType {
        return (*this).DesiredFacing;
    }
    pub unsafe fn Set_Desired(this: *mut Self, mut facing: DirType) -> i32 {
        if (((*this).DesiredFacing as i32) != (facing as i32)) {
            (*this).DesiredFacing = facing;
            return 1;
        }
        return 0;
    }
    pub unsafe fn Set_Current(this: *mut Self, mut facing: DirType) -> i32 {
        if (((*this).CurrentFacing as i32) != (facing as i32)) {
            (*this).CurrentFacing = facing;
            return 1;
        }
        return 0;
    }
    pub unsafe fn Set(this: *mut Self, mut facing: DirType) {
        (unsafe { FacingClass::Set_Current(this, facing) });
        (unsafe { FacingClass::Set_Desired(this, facing) });
    }
    pub unsafe fn Is_Rotating(this: *const Self) -> i32 {
        return ((((*this).DesiredFacing as i32) != ((*this).CurrentFacing as i32)) as i32);
    }
    pub unsafe fn Difference(this: *const Self, mut facing: DirType) -> i32 {
        return (((((facing as i8) as i32) - (((*this).CurrentFacing as i8) as i32)) as i8) as i32);
    }
}
impl DefaultConstructibleUnsafe for FacingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).CurrentFacing).write(0_u8);
        (&raw mut (*this).DesiredFacing).write(0_u8);
        (*this).CurrentFacing = DirType_DIR_N;
        (*this).DesiredFacing = DirType_DIR_N;
    }
}
impl Default for FacingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FacingClass = <FacingClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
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
pub struct CNC_TarCom_Config {
    pub WhatAmI: i32,
    pub DirectionTarCom: i32,
    pub DirectionNavCom: i32,
    pub TargetLegalTarCom: i32,
    pub TargetLegalNavCom: i32,
    pub FirePrimary: i32,
    pub FireSecondary: i32,
    pub FireAtResult: i32,
    pub UnitType: i32,
    pub Primary: i32,
    pub Secondary: i32,
    pub IsFireAnim: i32,
    pub IsLockTurret: i32,
    pub IsTurretEquipped: i32,
    pub Speed: i32,
    pub WeaponSound: [i32; 25],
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
pub struct CNC_TarCom_Record {
    pub BaseConstructCalls: i32,
    pub BaseConstructClass: i32,
    pub BaseConstructHouse: i32,
    pub BaseAICalls: i32,
    pub CanFireCalls: i32,
    pub CanFireWhich: [i32; 16],
    pub CanFireResult: [i32; 16],
    pub FireAtCalls: i32,
    pub FireAtTarget: [i32; 16],
    pub FireAtWhich: [i32; 16],
    pub FireAtResult: [i32; 16],
    pub SoundCalls: i32,
    pub SoundVoc: [i32; 16],
    pub SoundCoord: [i32; 16],
    pub DirectionCalls: i32,
    pub DirectionTarget: [i32; 16],
    pub DirectionResult: [i32; 16],
    pub TargetLegalCalls: i32,
    pub TargetLegalTarget: [i32; 16],
    pub TargetLegalResult: [i32; 16],
    pub WhatAmICalls: i32,
    pub WhatAmIResult: i32,
    pub DoUncloakCalls: i32,
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    CppFromUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
#[cpp_into(UnitType, to_UnitType)]
pub struct DriveClass {
    pub Class: *const UnitTypeClass,
    pub IsFiring: u32,
    pub IsRotating: u32,
    pub IsDriving: u32,
    pub NavCom: u16,
    pub TarCom: u16,
    pub PrimaryFacing: FacingClass,
    pub Coord: u32,
}
impl DriveClass {
    pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).IsFiring).write(0_u32);
        (&raw mut (*this).IsRotating).write(0_u32);
        (&raw mut (*this).IsDriving).write(0_u32);
        (&raw mut (*this).NavCom).write(0_u16);
        (&raw mut (*this).TarCom).write(0_u16);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).PrimaryFacing);
        (&raw mut (*this).Coord).write(0_u32);
        (*this).Class = (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UnitType_2))
            as *mut UnitTypeClass)
            .cast_const();
        (*this).IsFiring = 0_u32;
        (*this).IsRotating = 0_u32;
        (*this).IsDriving = 0_u32;
        (*this).NavCom = (0_u16);
        (*this).TarCom = (0_u16);
        (*this).Coord = 0_u32;
        (unsafe { CNC_TarCom_Base_Construct_4((classid as i32), (house as i32)) });
    }
    pub unsafe fn to_UnitType(this: *const Self) -> UnitType {
        return (*(*this).Class).Type;
    }
}
impl DefaultConstructibleUnsafe for DriveClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).IsFiring).write(0_u32);
        (&raw mut (*this).IsRotating).write(0_u32);
        (&raw mut (*this).IsDriving).write(0_u32);
        (&raw mut (*this).NavCom).write(0_u16);
        (&raw mut (*this).TarCom).write(0_u16);
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).PrimaryFacing);
        (&raw mut (*this).Coord).write(0_u32);
        (*this).Class = (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UnitType_2))
            as *mut UnitTypeClass)
            .cast_const();
        (*this).IsFiring = 0_u32;
        (*this).IsRotating = 0_u32;
        (*this).IsDriving = 0_u32;
        (*this).NavCom = (0_u16);
        (*this).TarCom = (0_u16);
        (*this).Coord = 0_u32;
    }
}
impl DestructibleUnsafe for DriveClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl DriveClass {}
impl DriveClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return ((unsafe { CNC_TarCom_What_Am_I_5() }) as RTTIType);
    }
}
impl DriveClass {
    pub unsafe fn Direction(this: *const Self, mut target: u16) -> DirType {
        return ((unsafe { CNC_TarCom_Direction_6((target as i32)) }) as DirType);
    }
}
impl DriveClass {
    pub unsafe fn Do_Uncloak(this: *mut Self) {
        (unsafe { CNC_TarCom_Do_Uncloak_7() });
    }
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct TurretClass {
    pub SecondaryFacing: FacingClass,
}
impl TurretClass {
    pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).SecondaryFacing);
    }
}
impl DefaultConstructibleUnsafe for TurretClass {
    unsafe fn default_constructor(this: *mut Self) {
        DefaultConstructibleUnsafe::default_constructor(&raw mut (*this).SecondaryFacing);
    }
}
impl DestructibleUnsafe for TurretClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl TurretClass {}
impl TurretClass {
    pub unsafe fn AI(this: *mut Self) {
        (unsafe { CNC_TarCom_Base_AI_8() });
    }
}
impl TurretClass {
    pub unsafe fn Can_Fire(this: *const Self, mut target: u16, mut which: i32) -> FireErrorType {
        return ((unsafe { CNC_TarCom_Can_Fire_9((target as i32), which) }) as FireErrorType);
    }
}
impl TurretClass {
    pub unsafe fn Fire_At(this: *mut Self, mut target: u16, mut which: i32) -> *mut BulletClass {
        return ((unsafe { CNC_TarCom_Fire_At_10((target as i32), which) }) as *mut BulletClass);
    }
}
pub unsafe fn Target_Legal_11(mut target: u16) -> bool {
    return ((unsafe { CNC_TarCom_Target_Legal_12((target as i32)) }) != (0));
}
pub unsafe fn Sound_Effect_13(mut voc: libc::c_char, mut coord: u32, mut variation: i32) {
    (unsafe { CNC_TarCom_Sound_Effect_14((voc as i32), (coord as u32), variation) });
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct TarComClass {}
impl TarComClass {
    pub unsafe fn construct_1(this: *mut Self, mut classid: UnitType, mut house: HousesType) {}
}
impl DefaultConstructibleUnsafe for TarComClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl DestructibleUnsafe for TarComClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl TarComClass {
    unsafe fn AI(&mut self) {
        (unsafe { TurretClass::AI((self as *mut TarComClass)) });
        if (((*self.Class).Primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
            let weapon: *const WeaponTypeClass =
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_3))
                    [((*self.Class).Primary) as usize] as *mut WeaponTypeClass)
                    .cast_const();
            let primary: i32 = 0;
            let ok: FireErrorType = (unsafe {
                let _target: u16 = self.TarCom;
                TurretClass::Can_Fire((self as *mut TarComClass), _target, 0)
            });
            if ((ok as i32) != (FireErrorType_FIRE_OK as i32)) {
                if (((unsafe {
                    let _target: u16 = self.TarCom;
                    TurretClass::Can_Fire((self as *mut TarComClass), _target, 1)
                }) as i32)
                    == (FireErrorType_FIRE_OK as i32))
                {
                    ok = FireErrorType_FIRE_OK;
                    primary = 1;
                    weapon = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_3))
                        [((*self.Class).Secondary) as usize]
                        as *mut WeaponTypeClass)
                        .cast_const();
                }
            }
            'switch: {
                match { (ok as i32) } {
                    __v if __v == (FireErrorType_FIRE_OK as i32) => {
                        if (((unsafe { DriveClass::What_Am_I((self as *mut TarComClass)) }) as i32)
                            != (RTTIType_RTTI_UNIT as i32))
                        {
                            self.IsFiring = (false as u32);
                        } else {
                            if !((*(*((self as *mut TarComClass) as *mut TarComClass)).Class)
                                .IsFireAnim
                                != 0)
                            {
                                self.IsFiring = (false as u32);
                            }
                        }
                        if !(unsafe {
                            let _target: u16 = self.TarCom;
                            TurretClass::Fire_At((self as *mut TarComClass), _target, primary)
                        })
                        .is_null()
                        {
                            (unsafe { Sound_Effect_13((*weapon).Sound, self.Coord, 1) });
                        }
                        break 'switch;
                    }
                    __v if __v == (FireErrorType_FIRE_FACING as i32) => {
                        if ((*self.Class).IsLockTurret != 0) {
                            if (!(unsafe { Target_Legal_11(self.NavCom) }))
                                && (!(self.IsDriving != 0))
                            {
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        let _target: u16 = self.TarCom;
                                        DriveClass::Direction((self as *mut TarComClass), _target)
                                    });
                                    FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                                });
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        FacingClass::Desired(&raw const self.PrimaryFacing)
                                    });
                                    FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                                });
                            }
                        } else {
                            if (((unsafe {
                                DriveClass::to_UnitType(&raw const (*(self as *mut TarComClass)))
                            }) as i32)
                                == (UnitType_UNIT_FTANK as i32))
                            {
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        Facing_Dir_1(
                                            (unsafe {
                                                Dir_Facing_0(
                                                    (unsafe {
                                                        let _target: u16 = self.TarCom;
                                                        DriveClass::Direction(
                                                            (self as *mut TarComClass),
                                                            _target,
                                                        )
                                                    }),
                                                )
                                            }),
                                        )
                                    });
                                    FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                                });
                            } else {
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        let _target: u16 = self.TarCom;
                                        DriveClass::Direction((self as *mut TarComClass), _target)
                                    });
                                    FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                                });
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (FireErrorType_FIRE_CLOAKED as i32) => {
                        self.IsFiring = (false as u32);
                        (unsafe { DriveClass::Do_Uncloak((self as *mut TarComClass)) });
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        if (unsafe { Target_Legal_11(self.TarCom) }) && (!(self.IsRotating != 0)) {
            let dir: DirType = (unsafe {
                let _target: u16 = self.TarCom;
                DriveClass::Direction((self as *mut TarComClass), _target)
            });
            if ((*self.Class).IsTurretEquipped != 0) {
                (unsafe { FacingClass::Set_Desired(&raw mut self.SecondaryFacing, dir) });
            } else {
                if ((((((*self.Class).Speed as i32) == (SpeedType_SPEED_TRACK as i32))
                    || (((unsafe {
                        DriveClass::to_UnitType(&raw const (*(self as *mut TarComClass)))
                    }) as i32)
                        == (UnitType_UNIT_BIKE as i32)))
                    && (!(unsafe { Target_Legal_11(self.NavCom) })))
                    && (!(self.IsDriving != 0)))
                    && ((unsafe { FacingClass::Difference(&raw const self.PrimaryFacing, dir) })
                        != 0)
                {
                    if (((unsafe {
                        DriveClass::to_UnitType(&raw const (*(self as *mut TarComClass)))
                    }) as i32)
                        == (UnitType_UNIT_FTANK as i32))
                    {
                        (unsafe {
                            FacingClass::Set_Desired(
                                &raw mut self.PrimaryFacing,
                                (unsafe { Facing_Dir_1((unsafe { Dir_Facing_0(dir) })) }),
                            )
                        });
                    } else {
                        (unsafe { FacingClass::Set_Desired(&raw mut self.PrimaryFacing, dir) });
                    }
                }
            }
        }
    }
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct BulletClass;
unsafe impl TurretClass for TarComClass {
    unsafe fn AI(&mut self) {
        (unsafe { TurretClass::AI((self as *mut TarComClass)) });
        if (((*self.Class).Primary as i32) != (WeaponType_WEAPON_NONE as i32)) {
            let weapon: *const WeaponTypeClass =
                (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_3))
                    [((*self.Class).Primary) as usize] as *mut WeaponTypeClass)
                    .cast_const();
            let primary: i32 = 0;
            let ok: FireErrorType = (unsafe {
                let _target: u16 = self.TarCom;
                TurretClass::Can_Fire((self as *mut TarComClass), _target, 0)
            });
            if ((ok as i32) != (FireErrorType_FIRE_OK as i32)) {
                if (((unsafe {
                    let _target: u16 = self.TarCom;
                    TurretClass::Can_Fire((self as *mut TarComClass), _target, 1)
                }) as i32)
                    == (FireErrorType_FIRE_OK as i32))
                {
                    ok = FireErrorType_FIRE_OK;
                    primary = 1;
                    weapon = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Weapons_3))
                        [((*self.Class).Secondary) as usize]
                        as *mut WeaponTypeClass)
                        .cast_const();
                }
            }
            'switch: {
                match { (ok as i32) } {
                    __v if __v == (FireErrorType_FIRE_OK as i32) => {
                        if (((unsafe { DriveClass::What_Am_I((self as *mut TarComClass)) }) as i32)
                            != (RTTIType_RTTI_UNIT as i32))
                        {
                            self.IsFiring = (false as u32);
                        } else {
                            if !((*(*((self as *mut TarComClass) as *mut TarComClass)).Class)
                                .IsFireAnim
                                != 0)
                            {
                                self.IsFiring = (false as u32);
                            }
                        }
                        if !(unsafe {
                            let _target: u16 = self.TarCom;
                            TurretClass::Fire_At((self as *mut TarComClass), _target, primary)
                        })
                        .is_null()
                        {
                            (unsafe { Sound_Effect_13((*weapon).Sound, self.Coord, 1) });
                        }
                        break 'switch;
                    }
                    __v if __v == (FireErrorType_FIRE_FACING as i32) => {
                        if ((*self.Class).IsLockTurret != 0) {
                            if (!(unsafe { Target_Legal_11(self.NavCom) }))
                                && (!(self.IsDriving != 0))
                            {
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        let _target: u16 = self.TarCom;
                                        DriveClass::Direction((self as *mut TarComClass), _target)
                                    });
                                    FacingClass::Set_Desired(&raw mut self.PrimaryFacing, _facing)
                                });
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        FacingClass::Desired(&raw const self.PrimaryFacing)
                                    });
                                    FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                                });
                            }
                        } else {
                            if (((unsafe {
                                DriveClass::to_UnitType(&raw const (*(self as *mut TarComClass)))
                            }) as i32)
                                == (UnitType_UNIT_FTANK as i32))
                            {
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        Facing_Dir_1(
                                            (unsafe {
                                                Dir_Facing_0(
                                                    (unsafe {
                                                        let _target: u16 = self.TarCom;
                                                        DriveClass::Direction(
                                                            (self as *mut TarComClass),
                                                            _target,
                                                        )
                                                    }),
                                                )
                                            }),
                                        )
                                    });
                                    FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                                });
                            } else {
                                (unsafe {
                                    let _facing: DirType = (unsafe {
                                        let _target: u16 = self.TarCom;
                                        DriveClass::Direction((self as *mut TarComClass), _target)
                                    });
                                    FacingClass::Set_Desired(&raw mut self.SecondaryFacing, _facing)
                                });
                            }
                        }
                        break 'switch;
                    }
                    __v if __v == (FireErrorType_FIRE_CLOAKED as i32) => {
                        self.IsFiring = (false as u32);
                        (unsafe { DriveClass::Do_Uncloak((self as *mut TarComClass)) });
                        break 'switch;
                    }
                    _ => {}
                }
            };
        }
        if (unsafe { Target_Legal_11(self.TarCom) }) && (!(self.IsRotating != 0)) {
            let dir: DirType = (unsafe {
                let _target: u16 = self.TarCom;
                DriveClass::Direction((self as *mut TarComClass), _target)
            });
            if ((*self.Class).IsTurretEquipped != 0) {
                (unsafe { FacingClass::Set_Desired(&raw mut self.SecondaryFacing, dir) });
            } else {
                if ((((((*self.Class).Speed as i32) == (SpeedType_SPEED_TRACK as i32))
                    || (((unsafe {
                        DriveClass::to_UnitType(&raw const (*(self as *mut TarComClass)))
                    }) as i32)
                        == (UnitType_UNIT_BIKE as i32)))
                    && (!(unsafe { Target_Legal_11(self.NavCom) })))
                    && (!(self.IsDriving != 0)))
                    && ((unsafe { FacingClass::Difference(&raw const self.PrimaryFacing, dir) })
                        != 0)
                {
                    if (((unsafe {
                        DriveClass::to_UnitType(&raw const (*(self as *mut TarComClass)))
                    }) as i32)
                        == (UnitType_UNIT_FTANK as i32))
                    {
                        (unsafe {
                            FacingClass::Set_Desired(
                                &raw mut self.PrimaryFacing,
                                (unsafe { Facing_Dir_1((unsafe { Dir_Facing_0(dir) })) }),
                            )
                        });
                    } else {
                        (unsafe { FacingClass::Set_Desired(&raw mut self.PrimaryFacing, dir) });
                    }
                }
            }
        }
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
