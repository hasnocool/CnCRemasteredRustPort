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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn min_0(mut a: i32, mut b: i32) -> i32 {
    return if ((a) < (b)) { a } else { b };
}
pub unsafe fn stricmp_1(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    if (!(!(a).is_null())) || (!(!(b).is_null())) {
        return if ((a) == (b)) {
            0
        } else {
            (if !(a).is_null() { 1 } else { -1_i32 })
        };
    }
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_2((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_2((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_2((((*a) as u8) as i32)) })
        - (unsafe { tolower_2((((*b) as u8) as i32)) }));
}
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
pub type InfantryType = libc::c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_RENOVATOR: InfantryType = 4;
pub const InfantryType_INFANTRY_TANYA: InfantryType = 5;
pub const InfantryType_INFANTRY_SPY: InfantryType = 6;
pub const InfantryType_INFANTRY_THIEF: InfantryType = 7;
pub const InfantryType_INFANTRY_MEDIC: InfantryType = 8;
pub const InfantryType_INFANTRY_GENERAL: InfantryType = 9;
pub const InfantryType_INFANTRY_DOG: InfantryType = 10;
pub const InfantryType_INFANTRY_C1: InfantryType = 11;
pub const InfantryType_INFANTRY_C2: InfantryType = 12;
pub const InfantryType_INFANTRY_C3: InfantryType = 13;
pub const InfantryType_INFANTRY_C4: InfantryType = 14;
pub const InfantryType_INFANTRY_C5: InfantryType = 15;
pub const InfantryType_INFANTRY_C6: InfantryType = 16;
pub const InfantryType_INFANTRY_C7: InfantryType = 17;
pub const InfantryType_INFANTRY_C8: InfantryType = 18;
pub const InfantryType_INFANTRY_C9: InfantryType = 19;
pub const InfantryType_INFANTRY_C10: InfantryType = 20;
pub const InfantryType_INFANTRY_EINSTEIN: InfantryType = 21;
pub const InfantryType_INFANTRY_DELPHI: InfantryType = 22;
pub const InfantryType_INFANTRY_CHAN: InfantryType = 23;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 24;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
pub type UnitType = libc::c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_MTANK2: UnitType = 2;
pub const UnitType_UNIT_LTANK: UnitType = 3;
pub const UnitType_UNIT_APC: UnitType = 4;
pub const UnitType_UNIT_MINELAYER: UnitType = 5;
pub const UnitType_UNIT_JEEP: UnitType = 6;
pub const UnitType_UNIT_HARVESTER: UnitType = 7;
pub const UnitType_UNIT_ARTY: UnitType = 8;
pub const UnitType_UNIT_MRJ: UnitType = 9;
pub const UnitType_UNIT_MGG: UnitType = 10;
pub const UnitType_UNIT_MCV: UnitType = 11;
pub const UnitType_UNIT_V2_LAUNCHER: UnitType = 12;
pub const UnitType_UNIT_TRUCK: UnitType = 13;
pub const UnitType_UNIT_COUNT: UnitType = 14;
pub const UnitType_UNIT_FIRST: UnitType = 0;
pub type VesselType = libc::c_char;
pub const VesselType_VESSEL_NONE: VesselType = -1;
pub const VesselType_VESSEL_SS: VesselType = 0;
pub const VesselType_VESSEL_DD: VesselType = 1;
pub const VesselType_VESSEL_CA: VesselType = 2;
pub const VesselType_VESSEL_TRANSPORT: VesselType = 3;
pub const VesselType_VESSEL_PT: VesselType = 4;
pub const VesselType_VESSEL_COUNT: VesselType = 5;
pub const VesselType_VESSEL_FIRST: VesselType = 0;
pub type AircraftType = libc::c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_BADGER: AircraftType = 1;
pub const AircraftType_AIRCRAFT_U2: AircraftType = 2;
pub const AircraftType_AIRCRAFT_MIG: AircraftType = 3;
pub const AircraftType_AIRCRAFT_YAK: AircraftType = 4;
pub const AircraftType_AIRCRAFT_LONGBOW: AircraftType = 5;
pub const AircraftType_AIRCRAFT_HIND: AircraftType = 6;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 7;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_FIRST: AircraftType = 0;
pub type NeedType = u8;
pub const NeedType_NEED_NONE: NeedType = 0;
pub const NeedType_NEED_THEME: NeedType = 1;
pub const NeedType_NEED_MOVIE: NeedType = 2;
pub const NeedType_NEED_SOUND: NeedType = 3;
pub const NeedType_NEED_SPEECH: NeedType = 4;
pub const NeedType_NEED_INFANTRY: NeedType = 5;
pub const NeedType_NEED_UNIT: NeedType = 6;
pub const NeedType_NEED_AIRCRAFT: NeedType = 7;
pub const NeedType_NEED_STRUCTURE: NeedType = 8;
pub const NeedType_NEED_WAYPOINT: NeedType = 9;
pub const NeedType_NEED_NUMBER: NeedType = 10;
pub const NeedType_NEED_TRIGGER: NeedType = 11;
pub const NeedType_NEED_TEAM: NeedType = 12;
pub const NeedType_NEED_HOUSE: NeedType = 13;
pub const NeedType_NEED_TIME: NeedType = 14;
pub const NeedType_NEED_QUARRY: NeedType = 15;
pub const NeedType_NEED_FORMATION: NeedType = 16;
pub const NeedType_NEED_BOOL: NeedType = 17;
pub const NeedType_NEED_SPECIAL: NeedType = 18;
pub const NeedType_NEED_MISSION: NeedType = 19;
pub const NeedType_NEED_HEX_NUMBER: NeedType = 20;
pub type FormationType = u8;
pub const FormationType_FORMATION_NONE: FormationType = 0;
pub const FormationType_FORMATION_TIGHT: FormationType = 1;
pub const FormationType_FORMATION_LOOSE: FormationType = 2;
pub const FormationType_FORMATION_WEDGE_N: FormationType = 3;
pub const FormationType_FORMATION_WEDGE_E: FormationType = 4;
pub const FormationType_FORMATION_WEDGE_S: FormationType = 5;
pub const FormationType_FORMATION_WEDGE_W: FormationType = 6;
pub const FormationType_FORMATION_LINE_NS: FormationType = 7;
pub const FormationType_FORMATION_LINE_EW: FormationType = 8;
pub const FormationType_FORMATION_COUNT: FormationType = 9;
pub const FormationType_FORMATION_FIRST: FormationType = 0;
pub type QuarryType = u8;
pub const QuarryType_QUARRY_NONE: QuarryType = 0;
pub const QuarryType_QUARRY_ANYTHING: QuarryType = 1;
pub const QuarryType_QUARRY_BUILDINGS: QuarryType = 2;
pub const QuarryType_QUARRY_HARVESTERS: QuarryType = 3;
pub const QuarryType_QUARRY_INFANTRY: QuarryType = 4;
pub const QuarryType_QUARRY_VEHICLES: QuarryType = 5;
pub const QuarryType_QUARRY_VESSELS: QuarryType = 6;
pub const QuarryType_QUARRY_FACTORIES: QuarryType = 7;
pub const QuarryType_QUARRY_DEFENSE: QuarryType = 8;
pub const QuarryType_QUARRY_THREAT: QuarryType = 9;
pub const QuarryType_QUARRY_POWER: QuarryType = 10;
pub const QuarryType_QUARRY_FAKES: QuarryType = 11;
pub const QuarryType_QUARRY_COUNT: QuarryType = 12;
pub const QuarryType_QUARRY_FIRST: QuarryType = 0;
pub type MissionType = libc::c_char;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_QMOVE: MissionType = 3;
pub const MissionType_MISSION_RETREAT: MissionType = 4;
pub const MissionType_MISSION_GUARD: MissionType = 5;
pub const MissionType_MISSION_STICKY: MissionType = 6;
pub const MissionType_MISSION_ENTER: MissionType = 7;
pub const MissionType_MISSION_CAPTURE: MissionType = 8;
pub const MissionType_MISSION_HARVEST: MissionType = 9;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 10;
pub const MissionType_MISSION_RETURN: MissionType = 11;
pub const MissionType_MISSION_STOP: MissionType = 12;
pub const MissionType_MISSION_AMBUSH: MissionType = 13;
pub const MissionType_MISSION_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_HARMLESS: MissionType = 22;
pub const MissionType_MISSION_COUNT: MissionType = 23;
pub const MissionType_MISSION_FIRST: MissionType = 0;
pub unsafe fn Build_Target_3(mut kind: RTTIType, mut value: i32) -> i32 {
    return ((((kind as u32) << (24)) | (value as u32)) as i32);
}
pub unsafe fn Target_Kind_4(mut a: i32) -> RTTIType {
    return ((((a) >> (24)) & (255)) as RTTIType);
}
pub unsafe fn Target_Value_5(mut a: i32) -> u32 {
    return ((a as u32) & (16777215_u32));
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoTypeClass {
    pub IniName: [libc::c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
}
impl TechnoTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).IRTTI;
    }
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).IRTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).IType).write(0);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = <TechnoTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryTypeClass {
    pub Type: InfantryType,
}
impl DefaultConstructibleUnsafe for InfantryTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(InfantryType_INFANTRY_NONE);
    }
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = <InfantryTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitTypeClass {
    pub Type: UnitType,
}
impl DefaultConstructibleUnsafe for UnitTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(UnitType_UNIT_NONE);
    }
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct VesselTypeClass {
    pub Type: VesselType,
}
impl DefaultConstructibleUnsafe for VesselTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(VesselType_VESSEL_NONE);
    }
}
impl Default for VesselTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselTypeClass = <VesselTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AircraftTypeClass {
    pub Type: AircraftType,
}
impl DefaultConstructibleUnsafe for AircraftTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(AircraftType_AIRCRAFT_NONE);
    }
}
impl Default for AircraftTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftTypeClass = <AircraftTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseTypeClass {
    pub House: HousesType,
    pub IniName: *const libc::c_char,
    pub FullName: i32,
    pub Suffix: [libc::c_char; 4],
}
impl HouseTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut h: HousesType, mut ini: *const libc::c_char) {
        (&raw mut (*this).House).write(h);
        (&raw mut (*this).IniName).write(ini);
        (&raw mut (*this).FullName).write(0);
        (&raw mut (*this).Suffix).write([(0 as libc::c_char); 4]);
        (*this).Suffix[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IniName).write(c"".as_ptr());
        (&raw mut (*this).FullName).write(0);
        (&raw mut (*this).Suffix).write([(0 as libc::c_char); 4]);
        (*this).Suffix[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
    }
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = <HouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerTypeClass {
    pub IType: i32,
}
impl DefaultConstructibleUnsafe for TriggerTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IType).write(0);
    }
}
impl Default for TriggerTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeClass = <TriggerTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn Is_Target_TriggerType_8(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_4(a) }) as i32) == (RTTIType_RTTI_TRIGGERTYPE as i32));
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, TriviallyCopyableUnsafe,
)]
#[cpp_from(*mut TriggerTypeClass , construct_1, value)]
pub struct TriggerCCPtr {
    pub ID: i32,
}
impl TriggerCCPtr {
    pub unsafe fn construct_1(this: *mut Self, mut ptr: *mut TriggerTypeClass) {
        (&raw mut (*this).ID).write(if !(ptr).is_null() {
            (unsafe { CNC_TriggerType_ID_9((ptr).cast_const()) })
        } else {
            -1_i32
        });
    }
    pub unsafe fn Is_Valid(this: *const Self) -> bool {
        return (((*this).ID) != (-1_i32));
    }
    pub unsafe fn Raw(this: *const Self) -> i32 {
        return (*this).ID;
    }
    pub unsafe fn Set_Raw(this: *mut Self, mut value: i32) {
        (*this).ID = (value as i32);
    }
    pub unsafe fn operator_assign_6(
        this: *mut Self,
        mut ptr: *mut TriggerTypeClass,
    ) -> *mut TriggerCCPtr {
        (*this).ID = if !(ptr).is_null() {
            (unsafe { CNC_TriggerType_ID_9((ptr).cast_const()) })
        } else {
            -1_i32
        };
        return &mut (*this);
    }
    pub unsafe fn operator_eq(this: *const Self, mut ptr: *const TriggerTypeClass) -> bool {
        return (((*this).ID)
            == (if !(ptr).is_null() {
                (unsafe { CNC_TriggerType_ID_9(ptr) })
            } else {
                -1_i32
            }));
    }
    pub unsafe fn operator_ne(this: *const Self, mut ptr: *const TriggerTypeClass) -> bool {
        return !(unsafe { TriggerCCPtr::operator_eq(&raw const (*this), ptr) });
    }
}
impl DefaultConstructibleUnsafe for TriggerCCPtr {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ID).write(-1_i32);
    }
}
impl Default for TriggerCCPtr {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerCCPtr = <TriggerCCPtr>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct TeamClass {
    pub Class: *const TeamTypeClass,
    pub House: *mut HouseClass,
}
impl TeamClass {}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).House).write(std::ptr::null_mut());
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCINIClass {}
impl DefaultConstructibleUnsafe for CCINIClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for CCINIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCINIClass = <CCINIClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub unsafe fn operator_post_inc_10(e: *mut InfantryType, mut _a1: i32) -> InfantryType {
    return {
        (*e) = ((((*e) as i32) + (1)) as InfantryType);
        (*e)
    };
}
pub unsafe fn operator_post_inc_11(e: *mut UnitType, mut _a1: i32) -> UnitType {
    return {
        (*e) = ((((*e) as i32) + (1)) as UnitType);
        (*e)
    };
}
pub unsafe fn operator_post_inc_12(e: *mut VesselType, mut _a1: i32) -> VesselType {
    return {
        (*e) = ((((*e) as i32) + (1)) as VesselType);
        (*e)
    };
}
pub unsafe fn operator_post_inc_13(e: *mut AircraftType, mut _a1: i32) -> AircraftType {
    return {
        (*e) = ((((*e) as i32) + (1)) as AircraftType);
        (*e)
    };
}
pub unsafe fn operator_post_inc_14(e: *mut HousesType, mut _a1: i32) -> HousesType {
    return {
        (*e) = ((((*e) as i32) + (1)) as HousesType);
        (*e)
    };
}
pub type TeamMissionType = libc::c_char;
pub const TeamMissionType_TMISSION_NONE: TeamMissionType = -1;
pub const TeamMissionType_TMISSION_ATTACK: TeamMissionType = 0;
pub const TeamMissionType_TMISSION_ATT_WAYPT: TeamMissionType = 1;
pub const TeamMissionType_TMISSION_FORMATION: TeamMissionType = 2;
pub const TeamMissionType_TMISSION_MOVE: TeamMissionType = 3;
pub const TeamMissionType_TMISSION_MOVECELL: TeamMissionType = 4;
pub const TeamMissionType_TMISSION_GUARD: TeamMissionType = 5;
pub const TeamMissionType_TMISSION_LOOP: TeamMissionType = 6;
pub const TeamMissionType_TMISSION_ATTACKTARCOM: TeamMissionType = 7;
pub const TeamMissionType_TMISSION_UNLOAD: TeamMissionType = 8;
pub const TeamMissionType_TMISSION_DEPLOY: TeamMissionType = 9;
pub const TeamMissionType_TMISSION_HOUND_DOG: TeamMissionType = 10;
pub const TeamMissionType_TMISSION_DO: TeamMissionType = 11;
pub const TeamMissionType_TMISSION_SET_GLOBAL: TeamMissionType = 12;
pub const TeamMissionType_TMISSION_INVULNERABLE: TeamMissionType = 13;
pub const TeamMissionType_TMISSION_LOAD: TeamMissionType = 14;
pub const TeamMissionType_TMISSION_SPY: TeamMissionType = 15;
pub const TeamMissionType_TMISSION_PATROL: TeamMissionType = 16;
pub const TeamMissionType_TMISSION_COUNT: TeamMissionType = 17;
pub const TeamMissionType_TMISSION_FIRST: TeamMissionType = 0;
pub unsafe fn operator_post_inc_15(e: *mut TeamMissionType, mut _a1: i32) -> TeamMissionType {
    return {
        (*e) = ((((*e) as i32) + (1)) as TeamMissionType);
        (*e)
    };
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
pub union anon_16 {
    pub Formation: FormationType,
    pub Quarry: QuarryType,
    pub Mission: MissionType,
    pub Value: i32,
}
impl Default for anon_16 {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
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
pub struct TeamMissionClass {
    pub Mission: TeamMissionType,
    pub Data: anon_16,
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
pub struct TeamMemberClass {
    pub Quantity: i32,
    pub Class: *const TechnoTypeClass,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AbstractTypeClass {
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
    pub ID: i32,
    pub IRTTI: RTTIType,
}
impl AbstractTypeClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ini: *const libc::c_char,
    ) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(name);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).IRTTI).write(rtti);
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 9]>();
            strncpy_17(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as libc::c_char);
    }
    pub unsafe fn Set_Name(this: *const Self, mut buf: *const libc::c_char) {
        (unsafe {
            let ___dest: *mut libc::c_char = ((*this).IniName.as_ptr() as *mut libc::c_char);
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 9]>();
            strncpy_17(___dest, buf, ___n)
        });
        (*(&raw const (*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 9]>() as usize).wrapping_sub(1_usize))])
            .cast_mut()) = ('\0' as libc::c_char);
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).IRTTI;
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (*this).Name;
    }
}
impl DefaultConstructibleUnsafe for AbstractTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0);
        (&raw mut (*this).ID).write(-1_i32);
        (&raw mut (*this).IRTTI).write(RTTIType_RTTI_NONE);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for AbstractTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractTypeClass = <AbstractTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type TeamTypeClass_TeamTypeClassEnums = u32;
pub const TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_CLASSCOUNT: TeamTypeClass_TeamTypeClassEnums =
    5;
pub const TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_MISSIONS: TeamTypeClass_TeamTypeClassEnums = 20;
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct TeamTypeClass {
    pub IsActive: u32,
    pub IsRoundAbout: u32,
    pub IsSuicide: u32,
    pub IsAutocreate: u32,
    pub IsPrebuilt: u32,
    pub IsReinforcable: u32,
    pub IsTransient: u32,
    pub RecruitPriority: i32,
    pub InitNum: u8,
    pub MaxAllowed: u8,
    pub Fear: u8,
    pub House: HousesType,
    pub Trigger: TriggerCCPtr,
    pub Origin: i32,
    pub Number: i32,
    pub MissionCount: i32,
    pub MissionList: [TeamMissionClass; 20],
    pub ClassCount: i32,
    pub Members: [TeamMemberClass; 5],
    pub SaveLoadPadding: [u8; 32],
}
impl TeamTypeClass {
    pub unsafe fn INI_Name() -> *mut libc::c_char {
        return (c"TeamTypes".as_ptr()).cast_mut();
    }
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsActive).write(0_u32);
        (&raw mut (*this).IsRoundAbout).write((false as u32));
        (&raw mut (*this).IsSuicide).write((false as u32));
        (&raw mut (*this).IsAutocreate).write((false as u32));
        (&raw mut (*this).IsPrebuilt).write((true as u32));
        (&raw mut (*this).IsReinforcable).write((true as u32));
        (&raw mut (*this).IsTransient).write((false as u32));
        (&raw mut (*this).RecruitPriority).write(7);
        (&raw mut (*this).InitNum).write(0_u8);
        (&raw mut (*this).MaxAllowed).write(0_u8);
        (&raw mut (*this).Fear).write(0_u8);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        TriggerCCPtr::construct_1(&raw mut (*this).Trigger, std::ptr::null_mut());
        (&raw mut (*this).Origin).write(-1_i32);
        (&raw mut (*this).Number).write(0);
        (&raw mut (*this).MissionCount).write(0);
        (&raw mut (*this).MissionList).write([<TeamMissionClass>::default(); 20]);
        (&raw mut (*this).ClassCount).write(0);
        (&raw mut (*this).Members).write([<TeamMemberClass>::default(); 5]);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_CLASSCOUNT as i32)) {
                'for_body: {
                    (*this).Members[(i) as usize].Class = std::ptr::null();
                    (*this).Members[(i) as usize].Quantity = 0;
                }
                i.postfix_inc();
            }
        }
    }
}
impl DestructibleUnsafe for TeamTypeClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeHeap {
    pub Active: [bool; 60],
    pub Slots: [*mut TeamTypeClass; 60],
}
impl Default for TeamTypeHeap {
    fn default() -> Self {
        unsafe {
            TeamTypeHeap {
                Active: [false; 60],
                Slots: [std::ptr::null_mut(); 60],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TriggerTypeHeap {
    pub Slots: [*mut TriggerTypeClass; 64],
}
impl Default for TriggerTypeHeap {
    fn default() -> Self {
        unsafe {
            TriggerTypeHeap {
                Slots: [std::ptr::null_mut(); 64],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamHeap {
    pub P: [*mut TeamClass; 64],
    pub ActiveCount: i32,
}
impl TeamHeap {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).ActiveCount;
    }
    pub unsafe fn Ptr(this: *const Self, mut i: i32) -> *mut TeamClass {
        return (*this).P[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for TeamHeap {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).P).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (64)) {
                'for_body: {
                    (*this).P[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for TeamHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamHeap = <TeamHeap>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut TeamMissions_22: std::cell::LazyCell<[TeamMissionClass; 17]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_ATTACK,
                Data: <anon_16>::default(),
            },
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_ATT_WAYPT,
                Data: <anon_16>::default(),
            },
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_FORMATION,
                Data: <anon_16>::default(),
            },
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_MOVE,
                Data: <anon_16>::default(),
            },
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_MOVECELL,
                Data: <anon_16>::default(),
            },
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_GUARD,
                Data: <anon_16>::default(),
            },
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_LOOP,
                Data: <anon_16>::default(),
            },
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_ATTACKTARCOM,
                Data: <anon_16>::default(),
            },
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_UNLOAD,
                Data: <anon_16>::default(),
            },
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_DEPLOY,
                Data: <anon_16>::default(),
            },
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_HOUND_DOG,
                Data: <anon_16>::default(),
            },
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_DO,
                Data: <anon_16>::default(),
            },
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_SET_GLOBAL,
                Data: <anon_16>::default(),
            },
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_LOAD,
                Data: <anon_16>::default(),
            },
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_SPY,
                Data: <anon_16>::default(),
            },
            TeamMissionClass {
                Mission: TeamMissionType_TMISSION_PATROL,
                Data: <anon_16>::default(),
            },
            <TeamMissionClass>::default(),
        ]
    });
static mut TMissions_18: std::cell::LazyCell<[*const libc::c_char; 17]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"Attack...".as_ptr(),
            c"Attack Waypoint...".as_ptr(),
            c"Change Formation to...".as_ptr(),
            c"Move to waypoint...".as_ptr(),
            c"Move to Cell...".as_ptr(),
            c"Guard area (1/10th min)...".as_ptr(),
            c"Jump to line #...".as_ptr(),
            c"Attack Tarcom".as_ptr(),
            c"Unload".as_ptr(),
            c"Deploy".as_ptr(),
            c"Follow friendlies".as_ptr(),
            c"Do this...".as_ptr(),
            c"Set global...".as_ptr(),
            c"Invulnerable".as_ptr(),
            c"Load onto Transport".as_ptr(),
            c"Spy on bldg @ waypt...".as_ptr(),
            c"Patrol to waypoint...".as_ptr(),
        ]
    });
impl TeamTypeClass {
    pub unsafe fn Init() {
        (unsafe {
            TeamTypeHeap::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
            )
        });
    }
}
impl TeamTypeClass {
    pub unsafe fn As_Pointer(mut name: *const libc::c_char) -> *mut TeamTypeClass {
        if !(name).is_null() {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        TeamTypeHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TeamTypes_19,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if !((unsafe {
                            stricmp_1(
                                name,
                                ((*(unsafe {
                                    TeamTypeHeap::Ptr(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut TeamTypes_19,
                                        )),
                                        index,
                                    )
                                }))
                                .IniName
                                .as_mut_ptr())
                                .cast_const(),
                            )
                        }) != 0)
                        {
                            return (unsafe {
                                TeamTypeHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TeamTypes_19,
                                    )),
                                    index,
                                )
                            });
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return std::ptr::null_mut();
    }
}
impl TeamTypeClass {
    pub unsafe fn Mission_From_Name(mut name: *const libc::c_char) -> TeamMissionType {
        if !(name).is_null() {
            {
                let mut order: TeamMissionType = TeamMissionType_TMISSION_FIRST;
                'loop_: while ((order as i32) < (TeamMissionType_TMISSION_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_1(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut TMissions_18))
                                    [(order) as usize],
                                name,
                            )
                        }) == (0))
                        {
                            return (order);
                        }
                    }
                    (unsafe {
                        let _e: *mut TeamMissionType = &mut order;
                        operator_post_inc_15(_e, 0)
                    });
                }
            }
        }
        return (TeamMissionType_TMISSION_NONE);
    }
}
impl TeamTypeClass {
    pub unsafe fn Name_From_Mission(mut order: TeamMissionType) -> *const libc::c_char {
        assert!(((order as u32) < (TeamMissionType_TMISSION_COUNT as u32)));
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut TMissions_18))[(order) as usize]);
    }
}
impl TeamTypeClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        let mut ptr: *mut ::libc::c_void = (unsafe {
            TeamTypeHeap::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
            )
        });
        if !(ptr).is_null() {
            (*(ptr as *mut TeamTypeClass)).IsActive = (true as u32);
        }
        return (ptr);
    }
}
impl TeamTypeClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut TeamTypeClass)).IsActive = (false as u32);
        }
        (unsafe {
            TeamTypeHeap::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
                (ptr as *mut TeamTypeClass),
            )
        });
    }
}
impl TeamTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self) -> *mut TeamClass {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_7)) != 0)
            || (((*this).Number) < ((*this).MaxAllowed as i32))
        {
            return ({
                let __p: *mut TeamClass = Box::leak(Box::new(<TeamClass>::zero_init()));
                TeamClass::construct_1(
                    __p,
                    this,
                    (unsafe { HouseClass::As_Pointer((*this).House) }),
                );
                __p
            });
        }
        return std::ptr::null_mut();
    }
}
impl TeamTypeClass {
    pub unsafe fn Destroy_All_Of(this: *const Self) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    TeamHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_21)),
                    )
                }))
            {
                'for_body: {
                    let mut team: *mut TeamClass = (unsafe {
                        TeamHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_21)),
                            index,
                        )
                    });
                    if (((*team).Class) == (this)) {
                        {
                            let __p = team;
                            if !__p.is_null() {
                                DestructibleUnsafe::destroy(__p);
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                        index.postfix_dec();
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn Suggested_New_Team(
        mut house: *mut HouseClass,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: i32,
        mut alerted: bool,
    ) -> *const TeamTypeClass {
        let mut choices: [*const TeamTypeClass; 20] = [std::ptr::null(); 20];
        let mut choicecount: i32 = 0;
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    TeamTypeHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
                    )
                }))
            {
                'for_body: {
                    let mut ttype: *const TeamTypeClass = (unsafe {
                        TeamTypeHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TeamTypes_19,
                            )),
                            index,
                        )
                    })
                    .cast_const();
                    assert!(!((ttype).is_null()));
                    let mut maxnum: i32 = ((*ttype).MaxAllowed as i32);
                    if ((alerted) && (!((*ttype).IsAutocreate != 0)))
                        || ((!(alerted)) && ((*ttype).IsAutocreate != 0))
                    {
                        maxnum = 0;
                    }
                    if ((choicecount as usize)
                        >= ((::std::mem::size_of::<[*const TeamTypeClass; 20]>() as usize)
                            .wrapping_div(
                                (::std::mem::size_of::<*const TeamTypeClass>() as usize),
                            )))
                    {
                        break 'loop_;
                    }
                    if ((!((ttype).is_null()))
                        && (((*ttype).House as i32) == ((*(*house).Class).House as i32)))
                        && (((*ttype).Number) < (maxnum))
                    {
                        choices[(choicecount.postfix_inc()) as usize] = ttype;
                    }
                }
                index.postfix_inc();
            }
        }
        if ((choicecount) > (0)) {
            return (choices[(unsafe { Random_Pick_23(0, ((choicecount) - (1))) }) as usize]);
        }
        return std::ptr::null();
    }
}
impl TeamTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> *mut TeamTypeClass {
        if !(name).is_null() {
            {
                let mut index: i32 = 0;
                'loop_: while ((index)
                    < (unsafe {
                        TeamTypeHeap::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TeamTypes_19,
                            )),
                        )
                    }))
                {
                    'for_body: {
                        if ((unsafe {
                            stricmp_1(
                                name,
                                ((*(unsafe {
                                    TeamTypeHeap::Ptr(
                                        &raw const (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut TeamTypes_19,
                                        )),
                                        index,
                                    )
                                }))
                                .IniName
                                .as_mut_ptr())
                                .cast_const(),
                            )
                        }) == (0))
                        {
                            return (unsafe {
                                TeamTypeHeap::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut TeamTypes_19,
                                    )),
                                    index,
                                )
                            });
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        return std::ptr::null_mut();
    }
}
pub unsafe fn TeamMission_Needs_24(mut tmtype: TeamMissionType) -> NeedType {
    'switch: {
        match { (tmtype as i32) } {
            __v if __v == (TeamMissionType_TMISSION_FORMATION as i32) => {
                return (NeedType_NEED_FORMATION);
            }
            __v if __v == (TeamMissionType_TMISSION_ATTACK as i32) => {
                return (NeedType_NEED_QUARRY);
            }
            __v if __v == (TeamMissionType_TMISSION_MOVECELL as i32) => {
                return (NeedType_NEED_HEX_NUMBER);
            }
            __v if __v == (TeamMissionType_TMISSION_SET_GLOBAL as i32)
                || __v == (TeamMissionType_TMISSION_GUARD as i32)
                || __v == (TeamMissionType_TMISSION_LOOP as i32) =>
            {
                return (NeedType_NEED_NUMBER);
            }
            __v if __v == (TeamMissionType_TMISSION_PATROL as i32)
                || __v == (TeamMissionType_TMISSION_MOVE as i32)
                || __v == (TeamMissionType_TMISSION_ATT_WAYPT as i32)
                || __v == (TeamMissionType_TMISSION_SPY as i32) =>
            {
                return (NeedType_NEED_WAYPOINT);
            }
            __v if __v == (TeamMissionType_TMISSION_DO as i32) => {
                return (NeedType_NEED_MISSION);
            }
            _ => {
                break 'switch;
            }
        }
    };
    return (NeedType_NEED_NONE);
}
impl TeamTypeClass {
    pub unsafe fn Detach(this: *mut Self, mut target: i32, mut _a1: bool) {
        if ((unsafe { Is_Target_TriggerType_8(target) })
            && (unsafe { TriggerCCPtr::Is_Valid(&raw const (*this).Trigger) }))
            && (unsafe {
                TriggerCCPtr::operator_eq(
                    &raw const (*this).Trigger,
                    (unsafe { As_TriggerType_25(target) }).cast_const(),
                )
            })
        {
            (unsafe {
                TriggerCCPtr::operator_assign_6(&raw mut (*this).Trigger, std::ptr::null_mut())
            });
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn Read_INI(ini: *mut CCINIClass) {
        let mut team: *mut TeamTypeClass = std::ptr::null_mut();
        let mut buf: [libc::c_char; 500] = [(0 as libc::c_char); 500];
        let mut len: i32 = (unsafe {
            CCINIClass::Entry_Count(
                &raw mut (*ini),
                (unsafe { TeamTypeClass::INI_Name() }).cast_const(),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (len)) {
                'for_body: {
                    team = {
                        let __p: *mut TeamTypeClass =
                            Box::leak(Box::new(<TeamTypeClass>::zero_init()));
                        DefaultConstructibleUnsafe::default_constructor(__p);
                        __p
                    };
                    if !((team).is_null()) {
                        let mut entry: *const libc::c_char = (unsafe {
                            CCINIClass::Get_Entry(
                                &raw mut (*ini),
                                (unsafe { TeamTypeClass::INI_Name() }).cast_const(),
                                index,
                            )
                        });
                        (unsafe {
                            let _buf: *mut libc::c_char = buf.as_mut_ptr();
                            let _len: i32 = (::std::mem::size_of::<[libc::c_char; 500]>() as i32);
                            CCINIClass::Get_String(
                                &raw mut (*ini),
                                (unsafe { TeamTypeClass::INI_Name() }).cast_const(),
                                entry,
                                std::ptr::null(),
                                _buf,
                                _len,
                            )
                        });
                        (unsafe {
                            TeamTypeClass::Fill_In(
                                &raw mut (*team),
                                (entry as *mut libc::c_char),
                                buf.as_mut_ptr(),
                            )
                        });
                    }
                }
                index.postfix_inc();
            }
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn Fill_In(
        this: *mut Self,
        mut name: *mut libc::c_char,
        mut entry: *mut libc::c_char,
    ) {
        assert!(
            ((unsafe {
                TeamTypeHeap::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
                    (this).cast_const(),
                )
            }) == ((*this).ID))
        );
        (unsafe { AbstractTypeClass::Set_Name(this, (name).cast_const()) });
        (*this).House =
            ((unsafe { atoi_26((unsafe { strtok_27(entry, c",".as_ptr()) }).cast_const()) })
                as HousesType);
        let mut code: i32 = 0_i32;
        'switch: {
            match { (*std::cell::LazyCell::force_mut(&mut *&raw mut NewINIFormat_6)) } {
                __v if __v == 0 || __v == 1 => {
                    (*this).IsRoundAbout = ((unsafe {
                        atoi_26(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as u32);
                    (*this).IsSuicide = ((unsafe {
                        atoi_26(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as u32);
                    (*this).IsAutocreate = ((unsafe {
                        atoi_26(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as u32);
                    (*this).IsPrebuilt = ((unsafe {
                        atoi_26(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as u32);
                    (*this).IsReinforcable = ((unsafe {
                        atoi_26(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as u32);
                    break 'switch;
                }
                _ => {
                    code = (unsafe {
                        atoi_26(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    });
                    (*this).IsRoundAbout = ((((code) & (1)) != (0)) as u32);
                    (*this).IsSuicide = ((((code) & (2)) != (0)) as u32);
                    (*this).IsAutocreate = ((((code) & (4)) != (0)) as u32);
                    (*this).IsPrebuilt = ((((code) & (8)) != (0)) as u32);
                    (*this).IsReinforcable = ((((code) & (16)) != (0)) as u32);
                    break 'switch;
                }
            }
        };
        (*this).RecruitPriority = (unsafe {
            atoi_26((unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        });
        (*this).InitNum = ((unsafe {
            atoi_26((unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u8);
        (*this).MaxAllowed = ((unsafe {
            atoi_26((unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u8);
        (*this).Origin = (unsafe {
            atoi_26((unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        });
        'switch: {
            match { (*std::cell::LazyCell::force_mut(&mut *&raw mut NewINIFormat_6)) } {
                __v if __v == 0 || __v == 1 => {
                    (unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) });
                    break 'switch;
                }
                _ => {
                    (unsafe {
                        TriggerCCPtr::Set_Raw(
                            &raw mut (*this).Trigger,
                            (unsafe {
                                atoi_26(
                                    (unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) })
                                        .cast_const(),
                                )
                            }),
                        )
                    });
                    break 'switch;
                }
            }
        };
        (*this).ClassCount = (unsafe {
            atoi_26((unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).ClassCount)) {
                'for_body: {
                    let mut p1: *mut libc::c_char =
                        (unsafe { strtok_27(std::ptr::null_mut(), c",:".as_ptr()) });
                    let mut p2: *mut libc::c_char =
                        (unsafe { strtok_27(std::ptr::null_mut(), c",:".as_ptr()) });
                    let mut otype: *const TechnoTypeClass = std::ptr::null();
                    let mut i_id: InfantryType =
                        (unsafe { InfantryTypeClass::From_Name((p1).cast_const()) });
                    if ((i_id as i32) != (InfantryType_INFANTRY_NONE as i32)) {
                        otype = (unsafe { InfantryTypeClass::As_Reference(i_id) });
                    } else {
                        let mut u_id: UnitType =
                            (unsafe { UnitTypeClass::From_Name((p1).cast_const()) });
                        if ((u_id as i32) != (UnitType_UNIT_NONE as i32)) {
                            otype = (unsafe { UnitTypeClass::As_Reference(u_id) });
                        } else {
                            let mut a_id: AircraftType =
                                (unsafe { AircraftTypeClass::From_Name((p1).cast_const()) });
                            if ((a_id as i32) != (AircraftType_AIRCRAFT_NONE as i32)) {
                                otype = (unsafe { AircraftTypeClass::As_Reference(a_id) });
                            } else {
                                let mut v_id: VesselType =
                                    (unsafe { VesselTypeClass::From_Name((p1).cast_const()) });
                                if ((v_id as i32) != (VesselType_VESSEL_NONE as i32)) {
                                    otype = (unsafe { VesselTypeClass::As_Reference(v_id) });
                                }
                            }
                        }
                    }
                    if !(otype).is_null() {
                        if ((index) < (TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_CLASSCOUNT as i32))
                        {
                            (*this).Members[(index) as usize].Class = otype;
                            (*this).Members[(index) as usize].Quantity =
                                (unsafe { atoi_26((p2).cast_const()) });
                        }
                    } else {
                        (*this).ClassCount.postfix_dec();
                        if ((index) == (0)) {
                            break 'loop_;
                        }
                        index.postfix_dec();
                    }
                }
                index.postfix_inc();
            }
        }
        (*this).ClassCount = (unsafe {
            min_0(
                (TeamTypeClass_TeamTypeClassEnums_MAX_TEAM_CLASSCOUNT as i32),
                (*this).ClassCount,
            )
        });
        (*this).MissionCount = (unsafe {
            atoi_26((unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).MissionCount)) {
                'for_body: {
                    (*this).MissionList[(index) as usize].Mission = ((unsafe {
                        atoi_26(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",:".as_ptr()) })
                                .cast_const(),
                        )
                    })
                        as TeamMissionType);
                    (*this).MissionList[(index) as usize].Data.Value = (unsafe {
                        atoi_26(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",:".as_ptr()) })
                                .cast_const(),
                        )
                    });
                }
                index.postfix_inc();
            }
        }
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut NewINIFormat_6)) < (2)) {
            (unsafe {
                TriggerCCPtr::Set_Raw(
                    &raw mut (*this).Trigger,
                    (unsafe {
                        atoi_26(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }),
                )
            });
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn Write_INI(ini: *mut CCINIClass) {
        (unsafe { CCINIClass::Clear(&raw mut (*ini), c"TeamTypes".as_ptr()) });
        (unsafe {
            CCINIClass::Clear(
                &raw mut (*ini),
                (unsafe { TeamTypeClass::INI_Name() }).cast_const(),
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    TeamTypeHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
                    )
                }))
            {
                'for_body: {
                    let mut team: *mut TeamTypeClass = (unsafe {
                        TeamTypeHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TeamTypes_19,
                            )),
                            index,
                        )
                    });
                    let mut buf: [libc::c_char; 256] = [(0 as libc::c_char); 256];
                    buf[(0) as usize] = (0 as libc::c_char);
                    (unsafe { TeamTypeClass::Build_INI_Entry(&raw mut (*team), buf.as_mut_ptr()) });
                    (unsafe {
                        CCINIClass::Put_String(
                            &raw mut (*ini),
                            (unsafe { TeamTypeClass::INI_Name() }).cast_const(),
                            ((*team).IniName.as_mut_ptr()).cast_const(),
                            (buf.as_mut_ptr()).cast_const(),
                        )
                    });
                }
                index.postfix_inc();
            }
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn Build_INI_Entry(this: *mut Self, mut buf: *mut libc::c_char) {
        let mut code: i32 = 0;
        code |= if ((*this).IsRoundAbout != 0) { 1 } else { 0 };
        code |= if ((*this).IsSuicide != 0) { 2 } else { 0 };
        code |= if ((*this).IsAutocreate != 0) { 4 } else { 0 };
        code |= if ((*this).IsPrebuilt != 0) { 8 } else { 0 };
        code |= if ((*this).IsReinforcable != 0) { 16 } else { 0 };
        (unsafe {
            sprintf_28(
                buf,
                c"%d,%d,%d,%d,%d,%d,%d".as_ptr(),
                Box::new([
                    ((*this).House as i32).into(),
                    (code).into(),
                    ((*this).RecruitPriority).into(),
                    ((*this).InitNum as i32).into(),
                    ((*this).MaxAllowed as i32).into(),
                    ((*this).Origin).into(),
                    (unsafe {
                        TriggerTypeHeap::Logical_ID(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut TriggerTypes_20,
                            )),
                            &(*this).Trigger,
                        )
                    })
                    .into(),
                ]),
            )
        });
        buf = (buf).wrapping_add(libc::strlen((buf).cast_const()) as usize);
        (unsafe {
            sprintf_28(
                buf,
                c",%d".as_ptr(),
                Box::new([((*this).ClassCount).into()]),
            )
        });
        buf = (buf).wrapping_add(libc::strlen((buf).cast_const()) as usize);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ClassCount)) {
                'for_body: {
                    (unsafe {
                        sprintf_28(
                            buf,
                            c",%s:%d".as_ptr(),
                            Box::new([
                                ((*(*this).Members[(i) as usize].Class).IniName.as_ptr()).into(),
                                ((*this).Members[(i) as usize].Quantity).into(),
                            ]),
                        )
                    });
                    buf = (buf).wrapping_add(libc::strlen((buf).cast_const()) as usize);
                }
                i.postfix_inc();
            }
        }
        (unsafe {
            sprintf_28(
                buf,
                c",%d".as_ptr(),
                Box::new([((*this).MissionCount).into()]),
            )
        });
        buf = (buf).wrapping_add(libc::strlen((buf).cast_const()) as usize);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).MissionCount)) {
                'for_body: {
                    (unsafe {
                        sprintf_28(
                            buf,
                            c",%d:%d".as_ptr(),
                            Box::new([
                                ((*this).MissionList[(i) as usize].Mission as i32).into(),
                                ((*this).MissionList[(i) as usize].Data.Value).into(),
                            ]),
                        )
                    });
                    buf = (buf).wrapping_add(libc::strlen((buf).cast_const()) as usize);
                }
                i.postfix_inc();
            }
        }
    }
}
impl DestructibleUnsafe for TeamClass {
    unsafe fn destroy(this: *mut Self) {
        unreachable!("TeamClass::destroy is never defined")
    }
}
impl DefaultConstructibleUnsafe for TeamTypeHeap {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TeamTypeHeap::default_constructor is never defined")
    }
}
impl DefaultConstructibleUnsafe for TriggerTypeHeap {
    unsafe fn default_constructor(this: *mut Self) {
        unreachable!("TriggerTypeHeap::default_constructor is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const TeamMissions_22);
    std::cell::LazyCell::force(&*&raw const TMissions_18);
}
