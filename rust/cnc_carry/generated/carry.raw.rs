extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 1;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 2;
pub const RTTIType_RTTI_ANIM: RTTIType = 3;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 4;
pub const RTTIType_RTTI_BUILDING: RTTIType = 5;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BULLET: RTTIType = 7;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 8;
pub const RTTIType_RTTI_CELL: RTTIType = 9;
pub const RTTIType_RTTI_FACTORY: RTTIType = 10;
pub const RTTIType_RTTI_HOUSE: RTTIType = 11;
pub const RTTIType_RTTI_HOUSETYPE: RTTIType = 12;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 13;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 19;
pub const RTTIType_RTTI_TEAM: RTTIType = 20;
pub const RTTIType_RTTI_TEAMTYPE: RTTIType = 21;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 22;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 23;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 24;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 25;
pub const RTTIType_RTTI_TRIGGER: RTTIType = 26;
pub const RTTIType_RTTI_TRIGGERTYPE: RTTIType = 27;
pub const RTTIType_RTTI_UNIT: RTTIType = 28;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 29;
pub const RTTIType_RTTI_VESSEL: RTTIType = 30;
pub const RTTIType_RTTI_VESSELTYPE: RTTIType = 31;
pub const RTTIType_RTTI_COUNT: RTTIType = 32;
pub type HousesType = libc::c_char;
pub const HousesType_HOUSE_NONE: HousesType = -1;
pub const HousesType_HOUSE_SPAIN: HousesType = 0;
pub const HousesType_HOUSE_GREECE: HousesType = 1;
pub const HousesType_HOUSE_USSR: HousesType = 2;
pub const HousesType_HOUSE_ENGLAND: HousesType = 3;
pub const HousesType_HOUSE_UKRAINE: HousesType = 4;
pub const HousesType_HOUSE_GERMANY: HousesType = 5;
pub const HousesType_HOUSE_FRANCE: HousesType = 6;
pub const HousesType_HOUSE_TURKEY: HousesType = 7;
pub const HousesType_HOUSE_GOOD: HousesType = 8;
pub const HousesType_HOUSE_BAD: HousesType = 9;
pub const HousesType_HOUSE_NEUTRAL: HousesType = 10;
pub const HousesType_HOUSE_JP: HousesType = 11;
pub const HousesType_HOUSE_MULTI1: HousesType = 12;
pub const HousesType_HOUSE_MULTI2: HousesType = 13;
pub const HousesType_HOUSE_MULTI3: HousesType = 14;
pub const HousesType_HOUSE_MULTI4: HousesType = 15;
pub const HousesType_HOUSE_MULTI5: HousesType = 16;
pub const HousesType_HOUSE_MULTI6: HousesType = 17;
pub const HousesType_HOUSE_MULTI7: HousesType = 18;
pub const HousesType_HOUSE_MULTI8: HousesType = 19;
pub const HousesType_HOUSE_COUNT: HousesType = 20;
pub const HousesType_HOUSE_FIRST: HousesType = 0;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct NoInitClass {}
impl DefaultConstructibleUnsafe for NoInitClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for NoInitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: NoInitClass = <NoInitClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(NoInitClass, construct_1, ptr)]
pub struct LinkClass {
    pub Next: *mut LinkClass,
    pub Prev: *mut LinkClass,
}
impl LinkClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
    }
}
impl DefaultConstructibleUnsafe for LinkClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
    }
}
impl Default for LinkClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LinkClass = <LinkClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn Coord_Cell_1(mut coord: u32) -> i16 {
    let mut cell: i16 = 0_i16;
    cell = (((((coord) >> (8)) & (127_u32)) | ((((coord) >> (24)) & (127_u32)) << (7))) as i16);
    return (cell);
}
pub unsafe fn Cell_Coord_2(mut cell: i16) -> u32 {
    let half: u32 = 128_u32;
    let mut x: u32 = (((((cell as u32) & (127_u32)) << (8)) as u32) | (half));
    let mut y: u32 = ((((((cell as u32) >> (7)) & (127_u32)) << (8)) as u32) | (half));
    return (((x) | ((y) << (16))) as u32);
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
pub struct TechnoTypeClass {}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(libc::c_char, construct, value)]
pub struct UnitTypeClass {
    pub Type: libc::c_char,
}
impl UnitTypeClass {
    pub unsafe fn construct(this: *mut Self, mut type_: libc::c_char) {
        (&raw mut (*this).Type).write(type_);
    }
}
impl DefaultConstructibleUnsafe for UnitTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            UnitTypeClass::construct(this, (0 as libc::c_char));
        }
    }
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
                UnitTypeClass::construct(&raw mut __v, (0 as libc::c_char));
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(libc::c_char, construct, value)]
pub struct InfantryTypeClass {
    pub Type: libc::c_char,
}
impl InfantryTypeClass {
    pub unsafe fn construct(this: *mut Self, mut type_: libc::c_char) {
        (&raw mut (*this).Type).write(type_);
    }
}
impl DefaultConstructibleUnsafe for InfantryTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            InfantryTypeClass::construct(this, (0 as libc::c_char));
        }
    }
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
                InfantryTypeClass::construct(&raw mut __v, (0 as libc::c_char));
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(libc::c_char, construct, value)]
pub struct BuildingTypeClass {
    pub Type: libc::c_char,
}
impl BuildingTypeClass {
    pub unsafe fn construct(this: *mut Self, mut type_: libc::c_char) {
        (&raw mut (*this).Type).write(type_);
    }
}
impl DefaultConstructibleUnsafe for BuildingTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            BuildingTypeClass::construct(this, (0 as libc::c_char));
        }
    }
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
                BuildingTypeClass::construct(&raw mut __v, (0 as libc::c_char));
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(libc::c_char, construct, value)]
pub struct VesselTypeClass {
    pub Type: libc::c_char,
}
impl VesselTypeClass {
    pub unsafe fn construct(this: *mut Self, mut type_: libc::c_char) {
        (&raw mut (*this).Type).write(type_);
    }
}
impl DefaultConstructibleUnsafe for VesselTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            VesselTypeClass::construct(this, (0 as libc::c_char));
        }
    }
}
impl Default for VesselTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselTypeClass = <VesselTypeClass>::zero_init();
                VesselTypeClass::construct(&raw mut __v, (0 as libc::c_char));
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoClass {
    pub RTTI: RTTIType,
    pub House: HousesType,
    pub Strength: i32,
    pub Coord: u32,
    pub UnlimboCalls: i32,
    pub LastUnlimbo: u32,
}
impl TechnoClass {
    pub unsafe fn construct(this: *mut Self, mut rtti: RTTIType, mut house: HousesType) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).House).write(house);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).UnlimboCalls).write(0);
        (&raw mut (*this).LastUnlimbo).write(0_u32);
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).RTTI;
    }
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return (*this).House;
    }
    pub unsafe fn Unlimbo(this: *mut Self, mut coord: u32) -> bool {
        (*this).LastUnlimbo = coord;
        (*this).UnlimboCalls.postfix_inc();
        return (true);
    }
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            TechnoClass::construct(this, RTTIType_RTTI_NONE, HousesType_HOUSE_NONE);
        }
    }
}
impl Default for TechnoClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoClass = <TechnoClass>::zero_init();
                TechnoClass::construct(&raw mut __v, RTTIType_RTTI_NONE, HousesType_HOUSE_NONE);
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct UnitClass {
    pub Class: *const UnitTypeClass,
}
impl UnitClass {
    pub unsafe fn construct(this: *mut Self, mut type_: libc::c_char, mut house: HousesType) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (*this).Class = (unsafe { UnitTypeClass::As_Reference(type_) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct InfantryClass {
    pub Class: *const InfantryTypeClass,
}
impl InfantryClass {
    pub unsafe fn construct(this: *mut Self, mut type_: libc::c_char, mut house: HousesType) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (*this).Class = (unsafe { InfantryTypeClass::As_Reference(type_) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct BuildingClass {
    pub Class: *const BuildingTypeClass,
}
impl BuildingClass {
    pub unsafe fn construct(this: *mut Self, mut type_: libc::c_char, mut house: HousesType) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (*this).Class = (unsafe { BuildingTypeClass::As_Reference(type_) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct VesselClass {
    pub Class: *const VesselTypeClass,
}
impl VesselClass {
    pub unsafe fn construct(this: *mut Self, mut type_: libc::c_char, mut house: HousesType) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (*this).Class = (unsafe { VesselTypeClass::As_Reference(type_) });
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union anon_3 {
    pub Building: libc::c_char,
    pub Unit: libc::c_char,
    pub Infantry: libc::c_char,
    pub Vessel: libc::c_char,
}
impl Default for anon_3 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*mut TechnoClass , construct_1, value)]
#[cpp_from(NoInitClass, construct_2, ptr)]
pub struct CarryoverClass {
    pub RTTI: RTTIType,
    pub Type: anon_3,
    pub Cell: i16,
    pub Strength: i32,
    pub House: HousesType,
}
impl CarryoverClass {
    pub unsafe fn construct_1(this: *mut Self, mut techno: *mut TechnoClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).Type).write(<anon_3>::default());
        (&raw mut (*this).Cell).write(0_i16);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        if !(techno).is_null() {
            (*this).RTTI = (unsafe { TechnoClass::What_Am_I(&raw const (*(techno).cast_const())) });
            'switch: {
                match { ((*this).RTTI as i32) } {
                    __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                        (*this).Type.Unit = (*(*(techno as *mut UnitClass)).Class).Type;
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                        (*this).Type.Building = (*(*(techno as *mut BuildingClass)).Class).Type;
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                        (*this).Type.Infantry = (*(*(techno as *mut InfantryClass)).Class).Type;
                        break 'switch;
                    }
                    __v if __v == (RTTIType_RTTI_VESSEL as i32) => {
                        (*this).Type.Vessel = (*(*(techno as *mut VesselClass)).Class).Type;
                        break 'switch;
                    }
                    _ => {
                        break 'switch;
                    }
                }
            };
            (*this).House = (unsafe { TechnoClass::Owner(&raw const (*(techno).cast_const())) });
            (*this).Strength = (*techno).Strength;
            (*this).Cell = (unsafe { Coord_Cell_1((*techno).Coord) });
        }
    }
    pub unsafe fn construct_2(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).Type).write(<anon_3>::default());
        (&raw mut (*this).Cell).write(0_i16);
        (&raw mut (*this).Strength).write(0_i32);
        (&raw mut (*this).House).write((0 as libc::c_char));
    }
}
impl DefaultConstructibleUnsafe for CarryoverClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            CarryoverClass::construct_1(this, std::ptr::null_mut());
        }
    }
}
impl Default for CarryoverClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CarryoverClass = <CarryoverClass>::zero_init();
                CarryoverClass::construct_1(&raw mut __v, std::ptr::null_mut());
                __v
            }
        }
    }
}
impl CarryoverClass {}
impl CarryoverClass {
    pub unsafe fn Create(this: *const Self) -> bool {
        let mut techno: *mut TechnoClass = std::ptr::null_mut();
        let mut ttype: *const TechnoTypeClass = std::ptr::null();
        'switch: {
            match { ((*this).RTTI as i32) } {
                __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                    ttype = (unsafe { UnitTypeClass::As_Reference((*this).Type.Unit) });
                    techno = {
                        let __p: *mut UnitClass = Box::leak(Box::new(<UnitClass>::zero_init()));
                        UnitClass::construct(__p, (*this).Type.Unit, (*this).House);
                        __p
                    };
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                    ttype = (unsafe { InfantryTypeClass::As_Reference((*this).Type.Infantry) });
                    techno = {
                        let __p: *mut InfantryClass =
                            Box::leak(Box::new(<InfantryClass>::zero_init()));
                        InfantryClass::construct(__p, (*this).Type.Infantry, (*this).House);
                        __p
                    };
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    ttype = (unsafe { BuildingTypeClass::As_Reference((*this).Type.Building) });
                    techno = {
                        let __p: *mut BuildingClass =
                            Box::leak(Box::new(<BuildingClass>::zero_init()));
                        BuildingClass::construct(__p, (*this).Type.Building, (*this).House);
                        __p
                    };
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_VESSEL as i32) => {
                    ttype = (unsafe { VesselTypeClass::As_Reference((*this).Type.Vessel) });
                    techno = {
                        let __p: *mut VesselClass = Box::leak(Box::new(<VesselClass>::zero_init()));
                        VesselClass::construct(__p, (*this).Type.Vessel, (*this).House);
                        __p
                    };
                    break 'switch;
                }
                _ => {}
            }
        };
        if !(techno).is_null() {
            let mut oldscen: bool =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_0)) != 0);
            (*techno).Strength = (*this).Strength;
            if (((*this).RTTI as i32) == (RTTIType_RTTI_INFANTRY as i32)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_0)) = 0;
            }
            (unsafe {
                TechnoClass::Unlimbo(&raw mut (*techno), (unsafe { Cell_Coord_2((*this).Cell) }))
            });
            if (((*this).RTTI as i32) == (RTTIType_RTTI_INFANTRY as i32)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_0)) = (oldscen as i32);
            }
        }
        return (false);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
