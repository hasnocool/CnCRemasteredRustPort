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
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub unsafe fn stricmp_0(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    if (!(!(a).is_null())) || (!(!(b).is_null())) {
        return if ((a) == (b)) {
            0
        } else {
            (if !(a).is_null() { 1 } else { -1_i32 })
        };
    }
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_1((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_1((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_1((((*a) as u8) as i32)) })
        - (unsafe { tolower_1((((*b) as u8) as i32)) }));
}
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 5;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BUILDING: RTTIType = 7;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 8;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 9;
pub const RTTIType_RTTI_ABSTRACTTYPE: RTTIType = 10;
pub const RTTIType_RTTI_ANIM: RTTIType = 11;
pub const RTTIType_RTTI_ANIMTYPE: RTTIType = 12;
pub const RTTIType_RTTI_BULLET: RTTIType = 13;
pub const RTTIType_RTTI_BULLETTYPE: RTTIType = 14;
pub const RTTIType_RTTI_OVERLAY: RTTIType = 15;
pub const RTTIType_RTTI_OVERLAYTYPE: RTTIType = 16;
pub const RTTIType_RTTI_SMUDGE: RTTIType = 17;
pub const RTTIType_RTTI_SMUDGETYPE: RTTIType = 18;
pub const RTTIType_RTTI_TEAM: RTTIType = 19;
pub const RTTIType_RTTI_TEMPLATE: RTTIType = 20;
pub const RTTIType_RTTI_TEMPLATETYPE: RTTIType = 21;
pub const RTTIType_RTTI_TERRAINTYPE: RTTIType = 22;
pub const RTTIType_RTTI_OBJECT: RTTIType = 23;
pub const RTTIType_RTTI_SPECIAL: RTTIType = 24;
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
pub type InfantryType = libc::c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_E5: InfantryType = 4;
pub const InfantryType_INFANTRY_E7: InfantryType = 5;
pub const InfantryType_INFANTRY_RAMBO: InfantryType = 6;
pub const InfantryType_INFANTRY_C1: InfantryType = 7;
pub const InfantryType_INFANTRY_C2: InfantryType = 8;
pub const InfantryType_INFANTRY_C3: InfantryType = 9;
pub const InfantryType_INFANTRY_C4: InfantryType = 10;
pub const InfantryType_INFANTRY_C5: InfantryType = 11;
pub const InfantryType_INFANTRY_C6: InfantryType = 12;
pub const InfantryType_INFANTRY_C7: InfantryType = 13;
pub const InfantryType_INFANTRY_C8: InfantryType = 14;
pub const InfantryType_INFANTRY_C9: InfantryType = 15;
pub const InfantryType_INFANTRY_C10: InfantryType = 16;
pub const InfantryType_INFANTRY_MOEBIUS: InfantryType = 17;
pub const InfantryType_INFANTRY_DELPHI: InfantryType = 18;
pub const InfantryType_INFANTRY_CHAN: InfantryType = 19;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 20;
pub const InfantryType_INFANTRY_FIRST: InfantryType = 0;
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
pub type AircraftType = libc::c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_A10: AircraftType = 1;
pub const AircraftType_AIRCRAFT_HELICOPTER: AircraftType = 2;
pub const AircraftType_AIRCRAFT_CARGO: AircraftType = 3;
pub const AircraftType_AIRCRAFT_ORCA: AircraftType = 4;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 5;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_FIRST: AircraftType = 0;
pub type StructType = libc::c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_WEAP: StructType = 0;
pub const StructType_STRUCT_GTOWER: StructType = 1;
pub const StructType_STRUCT_ATOWER: StructType = 2;
pub const StructType_STRUCT_OBELISK: StructType = 3;
pub const StructType_STRUCT_RADAR: StructType = 4;
pub const StructType_STRUCT_TURRET: StructType = 5;
pub const StructType_STRUCT_CONST: StructType = 6;
pub const StructType_STRUCT_REFINERY: StructType = 7;
pub const StructType_STRUCT_STORAGE: StructType = 8;
pub const StructType_STRUCT_HELIPAD: StructType = 9;
pub const StructType_STRUCT_SAM: StructType = 10;
pub const StructType_STRUCT_AIRSTRIP: StructType = 11;
pub const StructType_STRUCT_POWER: StructType = 12;
pub const StructType_STRUCT_ADVANCED_POWER: StructType = 13;
pub const StructType_STRUCT_HOSPITAL: StructType = 14;
pub const StructType_STRUCT_BARRACKS: StructType = 15;
pub const StructType_STRUCT_TANKER: StructType = 16;
pub const StructType_STRUCT_REPAIR: StructType = 17;
pub const StructType_STRUCT_BIO_LAB: StructType = 18;
pub const StructType_STRUCT_HAND: StructType = 19;
pub const StructType_STRUCT_TEMPLE: StructType = 20;
pub const StructType_STRUCT_EYE: StructType = 21;
pub const StructType_STRUCT_MISSION: StructType = 22;
pub const StructType_STRUCT_V01: StructType = 23;
pub const StructType_STRUCT_V02: StructType = 24;
pub const StructType_STRUCT_V03: StructType = 25;
pub const StructType_STRUCT_V04: StructType = 26;
pub const StructType_STRUCT_V05: StructType = 27;
pub const StructType_STRUCT_V06: StructType = 28;
pub const StructType_STRUCT_V07: StructType = 29;
pub const StructType_STRUCT_V08: StructType = 30;
pub const StructType_STRUCT_V09: StructType = 31;
pub const StructType_STRUCT_V10: StructType = 32;
pub const StructType_STRUCT_V11: StructType = 33;
pub const StructType_STRUCT_V12: StructType = 34;
pub const StructType_STRUCT_V13: StructType = 35;
pub const StructType_STRUCT_V14: StructType = 36;
pub const StructType_STRUCT_V15: StructType = 37;
pub const StructType_STRUCT_V16: StructType = 38;
pub const StructType_STRUCT_V17: StructType = 39;
pub const StructType_STRUCT_V18: StructType = 40;
pub const StructType_STRUCT_PUMP: StructType = 41;
pub const StructType_STRUCT_V20: StructType = 42;
pub const StructType_STRUCT_V21: StructType = 43;
pub const StructType_STRUCT_V22: StructType = 44;
pub const StructType_STRUCT_V23: StructType = 45;
pub const StructType_STRUCT_V24: StructType = 46;
pub const StructType_STRUCT_V25: StructType = 47;
pub const StructType_STRUCT_V26: StructType = 48;
pub const StructType_STRUCT_V27: StructType = 49;
pub const StructType_STRUCT_V28: StructType = 50;
pub const StructType_STRUCT_V29: StructType = 51;
pub const StructType_STRUCT_V30: StructType = 52;
pub const StructType_STRUCT_V31: StructType = 53;
pub const StructType_STRUCT_V32: StructType = 54;
pub const StructType_STRUCT_V33: StructType = 55;
pub const StructType_STRUCT_V34: StructType = 56;
pub const StructType_STRUCT_V35: StructType = 57;
pub const StructType_STRUCT_V36: StructType = 58;
pub const StructType_STRUCT_V37: StructType = 59;
pub const StructType_STRUCT_SANDBAG_WALL: StructType = 60;
pub const StructType_STRUCT_CYCLONE_WALL: StructType = 61;
pub const StructType_STRUCT_BRICK_WALL: StructType = 62;
pub const StructType_STRUCT_BARBWIRE_WALL: StructType = 63;
pub const StructType_STRUCT_WOOD_WALL: StructType = 64;
pub const StructType_STRUCT_COUNT: StructType = 65;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub type KindType = u8;
pub const KindType_KIND_NONE: KindType = 0;
pub const KindType_KIND_CELL: KindType = 1;
pub const KindType_KIND_UNIT: KindType = 2;
pub const KindType_KIND_INFANTRY: KindType = 3;
pub const KindType_KIND_BUILDING: KindType = 4;
pub const KindType_KIND_TERRAIN: KindType = 5;
pub const KindType_KIND_AIRCRAFT: KindType = 6;
pub const KindType_KIND_TEMPLATE: KindType = 7;
pub const KindType_KIND_BULLET: KindType = 8;
pub const KindType_KIND_ANIMATION: KindType = 9;
pub const KindType_KIND_TRIGGER: KindType = 10;
pub const KindType_KIND_TEAM: KindType = 11;
pub const KindType_KIND_TEAMTYPE: KindType = 12;
pub unsafe fn Build_Target_2(mut kind: KindType, mut value: i32) -> u16 {
    return ((((kind as u32) << (12)) | (value as u32)) as u16);
}
pub unsafe fn Target_Kind_3(mut a: u16) -> KindType {
    return (((a as u32) >> (12)) as KindType);
}
pub unsafe fn Target_Value_4(mut a: u16) -> u32 {
    return ((a as u32) & (4095_u32));
}
pub type ScenarioPlayerType = libc::c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type ScenarioDirType = libc::c_char;
pub const ScenarioDirType_SCEN_DIR_NONE: ScenarioDirType = -1;
pub const ScenarioDirType_SCEN_DIR_EAST: ScenarioDirType = 0;
pub const ScenarioDirType_SCEN_DIR_WEST: ScenarioDirType = 1;
pub const ScenarioDirType_SCEN_DIR_COUNT: ScenarioDirType = 2;
pub const ScenarioDirType_SCEN_DIR_FIRST: ScenarioDirType = 0;
pub type ScenarioVarType = libc::c_char;
pub const ScenarioVarType_SCEN_VAR_NONE: ScenarioVarType = -1;
pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;
pub const ScenarioVarType_SCEN_VAR_B: ScenarioVarType = 1;
pub const ScenarioVarType_SCEN_VAR_C: ScenarioVarType = 2;
pub const ScenarioVarType_SCEN_VAR_D: ScenarioVarType = 3;
pub const ScenarioVarType_SCEN_VAR_COUNT: ScenarioVarType = 4;
pub const ScenarioVarType_SCEN_VAR_LOSE: ScenarioVarType = 5;
pub const ScenarioVarType_SCEN_VAR_FIRST: ScenarioVarType = 0;
pub type GameType = libc::c_char;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MPLAYER: GameType = 1;
pub const GameType_GAME_COUNT: GameType = 2;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FileClass {
    pub Name: [libc::c_char; 64],
    pub Pos: i32,
    pub Mode: i32,
    pub IsOpen: bool,
}
impl DefaultConstructibleUnsafe for FileClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write([(0 as libc::c_char); 64]);
        (&raw mut (*this).Pos).write(0);
        (&raw mut (*this).Mode).write(0);
        (&raw mut (*this).IsOpen).write(false);
        (*this).Name[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = <FileClass>::zero_init();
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
    DefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct RawFileClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectTypeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for ObjectTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_0 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectTypeClass = <ObjectTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {
    pub ITarget: u16,
    pub IOType: *mut ObjectTypeClass,
    pub Pad: [libc::c_char; 48],
}
impl ObjectClass {
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        return (*this).ITarget;
    }
    pub unsafe fn Class_Of(this: *const Self) -> *mut ObjectTypeClass {
        return &mut (*(*this).IOType);
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).ITarget).write(0_u16);
        (&raw mut (*this).IOType).write(std::ptr::null_mut());
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 48]);
        {
            let mut __tmp_1 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_1 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 48]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_1
        };
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = <ObjectClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TechnoTypeClass {
    pub IniName: [libc::c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Pad: [libc::c_char; 44],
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
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 44]);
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
    pub Pad2: [libc::c_char; 47],
}
impl DefaultConstructibleUnsafe for InfantryTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(InfantryType_INFANTRY_NONE);
        (&raw mut (*this).Pad2).write([(0 as libc::c_char); 47]);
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
    pub Pad2: [libc::c_char; 47],
}
impl DefaultConstructibleUnsafe for UnitTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(UnitType_UNIT_NONE);
        (&raw mut (*this).Pad2).write([(0 as libc::c_char); 47]);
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
pub struct AircraftTypeClass {
    pub Type: AircraftType,
    pub Pad2: [libc::c_char; 47],
}
impl DefaultConstructibleUnsafe for AircraftTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(AircraftType_AIRCRAFT_NONE);
        (&raw mut (*this).Pad2).write([(0 as libc::c_char); 47]);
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
pub struct BuildingTypeClass {
    pub Type: StructType,
    pub Pad2: [libc::c_char; 47],
}
impl DefaultConstructibleUnsafe for BuildingTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Type).write(StructType_STRUCT_NONE);
        (&raw mut (*this).Pad2).write([(0 as libc::c_char); 47]);
    }
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = <BuildingTypeClass>::zero_init();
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
    pub Pad: [libc::c_char; 48],
}
impl DefaultConstructibleUnsafe for HouseTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IniName).write(c"".as_ptr());
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 48]);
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
    pub Class: *mut HouseTypeClass,
    pub ActLike: HousesType,
    pub IsActive: bool,
    pub RemapColor: i32,
    pub Credits: i32,
    pub Pad: [libc::c_char; 40],
}
impl DefaultConstructibleUnsafe for HouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null_mut());
        (&raw mut (*this).ActLike).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).IsActive).write(false);
        (&raw mut (*this).RemapColor).write(0);
        (&raw mut (*this).Credits).write(0);
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 40]);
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
pub struct AircraftClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for AircraftClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_2 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_2 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_2
        };
    }
}
impl Default for AircraftClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftClass = <AircraftClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AnimClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for AnimClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_3 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_3 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_3
        };
    }
}
impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = <AnimClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct AnimTypeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for AnimTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_4 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_4 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_4
        };
    }
}
impl Default for AnimTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimTypeClass = <AnimTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BuildingClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_5 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_5 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_5
        };
    }
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = <BuildingClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BulletClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for BulletClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_6 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_6 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_6
        };
    }
}
impl Default for BulletClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletClass = <BulletClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BulletTypeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for BulletTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_7 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_7 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_7
        };
    }
}
impl Default for BulletTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletTypeClass = <BulletTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct InfantryClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_8 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_8 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_8
        };
    }
}
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = <InfantryClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OverlayClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for OverlayClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_9 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_9 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_9
        };
    }
}
impl Default for OverlayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayClass = <OverlayClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct OverlayTypeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for OverlayTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_10 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_10 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_10
        };
    }
}
impl Default for OverlayTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeClass = <OverlayTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SmudgeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for SmudgeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_11 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_11 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_11
        };
    }
}
impl Default for SmudgeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeClass = <SmudgeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct SmudgeTypeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for SmudgeTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_12 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_12 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_12
        };
    }
}
impl Default for SmudgeTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TemplateClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for TemplateClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_13 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_13 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_13
        };
    }
}
impl Default for TemplateClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateClass = <TemplateClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TemplateTypeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for TemplateTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_14 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_14 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_14
        };
    }
}
impl Default for TemplateTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeClass = <TemplateTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TerrainClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for TerrainClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_15 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_15 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_15
        };
    }
}
impl Default for TerrainClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainClass = <TerrainClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TerrainTypeClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for TerrainTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_16 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_16 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_16
        };
    }
}
impl Default for TerrainTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct UnitClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_17 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_17 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_17
        };
    }
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = <UnitClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MouseClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for MouseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_18 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_18 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_18
        };
    }
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = <MouseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_19 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_19 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_19
        };
    }
}
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = <CellClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct FactoryClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for FactoryClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
        {
            let mut __tmp_20 = { ((*this).Pad.as_mut_ptr() as *mut ::libc::c_void) };
            let byte_0 = __tmp_20 as *mut u8;
            for offset in 0..::std::mem::size_of::<[libc::c_char; 64]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_20
        };
    }
}
impl Default for FactoryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryClass = <FactoryClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamTypeClass {
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
    pub Pad: [libc::c_char; 48],
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0);
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 48]);
        (*this).IniName[(0) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = <TeamTypeClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamClass {
    pub Class: *const TeamTypeClass,
    pub House: *mut HouseClass,
    pub Pad: [libc::c_char; 48],
}
impl DefaultConstructibleUnsafe for TeamClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 48]);
    }
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = <TeamClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct LayerClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for LayerClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
    }
}
impl Default for LayerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LayerClass = <LayerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct MapClass {
    pub Layer: [LayerClass; 3],
    pub PendingObjectPtr: *mut ObjectClass,
    pub PendingObject: *mut ObjectTypeClass,
    pub Pad: [libc::c_char; 24],
}
impl DefaultConstructibleUnsafe for MapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Layer).write(std::array::from_fn::<_, 3, _>(|_| {
            let mut __v: LayerClass = <LayerClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).PendingObjectPtr).write(std::ptr::null_mut());
        (&raw mut (*this).PendingObject).write(std::ptr::null_mut());
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 24]);
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = <MapClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct HeapStub {
    pub Name: *const libc::c_char,
    pub Id: i32,
    pub FailSave: bool,
    pub FailLoad: bool,
}
impl DefaultConstructibleUnsafe for HeapStub {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Name).write(c"".as_ptr());
        (&raw mut (*this).Id).write(0);
        (&raw mut (*this).FailSave).write(false);
        (&raw mut (*this).FailLoad).write(false);
    }
}
impl Default for HeapStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub = <HeapStub>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct LogicClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for LogicClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
    }
}
impl Default for LogicClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LogicClass = <LogicClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ScoreClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for ScoreClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
    }
}
impl Default for ScoreClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScoreClass = <ScoreClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct BaseClass {
    pub Pad: [libc::c_char; 64],
}
impl DefaultConstructibleUnsafe for BaseClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Pad).write([(0 as libc::c_char); 64]);
    }
}
impl Default for BaseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseClass = <BaseClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct DynamicVectorClass_ObjectClass_ptr_ {
    pub Items: [*mut ObjectClass; 16],
    pub N: i32,
}
impl DynamicVectorClass_ObjectClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut i: i32) -> *mut *mut ObjectClass {
        return &mut (*this).Items[(i) as usize];
    }
    pub unsafe fn Add(this: *mut Self, v: *const *mut ObjectClass) -> i32 {
        if (((*this).N) < (16)) {
            (*this).Items[((*this).N.postfix_inc()) as usize] = (*v);
        }
        return (*this).N;
    }
}
impl DefaultConstructibleUnsafe for DynamicVectorClass_ObjectClass_ptr_ {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Items).write([std::ptr::null_mut(); 16]);
        (&raw mut (*this).N).write(0);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < (16)) {
                'for_body: {
                    (*this).Items[(i) as usize] = std::ptr::null_mut();
                }
                i.postfix_inc();
            }
        }
    }
}
impl Default for DynamicVectorClass_ObjectClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_ObjectClass_ptr_ =
                    <DynamicVectorClass_ObjectClass_ptr_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub type anon_5 = u32;
pub const anon_5_COUNT: anon_5 = 10;
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe, Default,
)]
pub struct SelectedObjectsType {
    pub Vecs: [DynamicVectorClass_ObjectClass_ptr_; 10],
}
impl SelectedObjectsType {
    pub unsafe fn Raw(this: *mut Self, mut i: i32) -> *mut DynamicVectorClass_ObjectClass_ptr_ {
        return &mut (*this).Vecs[(i) as usize];
    }
}
impl DefaultConstructibleUnsafe for SelectedObjectsType {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Vecs).write(std::array::from_fn::<_, 10, _>(|_| {
            let mut __v: DynamicVectorClass_ObjectClass_ptr_ =
                <DynamicVectorClass_ObjectClass_ptr_>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
    }
}
pub unsafe fn operator_post_inc_49(e: *mut HousesType, mut _a1: i32) -> HousesType {
    return {
        (*e) = ((((*e) as i32) + (1)) as HousesType);
        (*e)
    };
}
pub unsafe fn Save_Game_50(mut id: i32, mut descr: *mut libc::c_char) -> bool {
    let mut name: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    (unsafe {
        sprintf_51(
            name.as_mut_ptr(),
            c"SAVEGAME.%03d".as_ptr(),
            Box::new([(id).into()]),
        )
    });
    return (unsafe { Save_Game_52((name.as_mut_ptr()).cast_const(), (descr).cast_const()) });
}
pub unsafe fn Save_Game_52(
    mut file_name: *const libc::c_char,
    mut descr: *const libc::c_char,
) -> bool {
    let mut file: RawFileClass = <RawFileClass>::default();
    let mut i: i32 = 0_i32;
    let mut version: u32 = 0_u32;
    let mut scenario: u32 = 0_u32;
    let mut house: HousesType = (0 as libc::c_char);
    let mut descr_buf: [libc::c_char; 44] = [(0 as libc::c_char); 44];
    scenario = (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_27));
    house = (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26))).Class).House;
    (unsafe { Code_All_Pointers_53() });
    if !((unsafe { FileClass::Open_2(&raw mut file, file_name, 1) }) != 0) {
        (unsafe { Decode_All_Pointers_54() });
        return (false);
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_42)) {
        if !(unsafe { DLLSave_55(&mut file) }) {
            (unsafe { FileClass::Close(&raw mut file) });
            (unsafe { Decode_All_Pointers_54() });
            return false;
        }
    }
    (unsafe {
        sprintf_51(
            descr_buf.as_mut_ptr(),
            c"%s\r\n".as_ptr(),
            Box::new([(descr).into()]),
        )
    });
    descr_buf[((libc::strlen((descr_buf.as_mut_ptr()).cast_const())).wrapping_add(1_usize))] =
        (26 as libc::c_char);
    if ((unsafe {
        FileClass::Write(
            &raw mut file,
            (descr_buf.as_mut_ptr() as *const ::libc::c_void),
            44,
        )
    }) != (44))
    {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    if (((unsafe {
        let _buf: *const ::libc::c_void = ((&mut scenario as *mut u32) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        FileClass::Write(&raw mut file, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    if (((unsafe {
        let _buf: *const ::libc::c_void =
            ((&mut house as *mut HousesType) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
        FileClass::Write(&raw mut file, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<HousesType>()))
    {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    version = (((((44) + (16777219)) as usize).wrapping_add(
        ((((((((((((((((((((((((((((((((::std::mem::size_of::<AircraftClass>() as usize)
            .wrapping_add((::std::mem::size_of::<AircraftTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<AnimClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<AnimTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<BuildingClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<BuildingTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<BulletClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<BulletTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<HouseClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<HouseTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<InfantryClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<InfantryTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<OverlayClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<OverlayTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<SmudgeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<SmudgeTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<TeamClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<TeamTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<TemplateClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<TemplateTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<TerrainClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<TerrainTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<UnitClass>() as usize)) as usize)
            .wrapping_add((::std::mem::size_of::<UnitTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<MouseClass>() as usize)) as usize)
            .wrapping_add((::std::mem::size_of::<CellClass>() as usize)) as usize)
            .wrapping_add((::std::mem::size_of::<FactoryClass>() as usize)) as usize)
            .wrapping_add((::std::mem::size_of::<BaseClass>() as usize)) as usize)
            .wrapping_add((::std::mem::size_of::<LayerClass>() as usize)) as usize)
            .wrapping_add((::std::mem::size_of::<[libc::c_char; 512]>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<[i16; 28]>() as usize))) as usize),
    )) as u32);
    if (((unsafe {
        let _buf: *const ::libc::c_void = ((&mut version as *mut u32) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        FileClass::Write(&raw mut file, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    (unsafe { Call_Back_56() });
    (unsafe {
        MapClass::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)),
            &mut file,
        )
    });
    (unsafe { Call_Back_56() });
    if ((((((((((((((!(unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_10)),
            &mut file,
        )
    })) || (!(unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_11)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_12)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_13)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_14)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_15)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_16)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_17)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_18)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_19)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_20)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_21)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_22)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_23)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_24)),
            &mut file,
        )
    })) {
        (unsafe { FileClass::Close(&raw mut file) });
        (unsafe { Decode_All_Pointers_54() });
        return (false);
    }
    (unsafe { Call_Back_56() });
    if !(unsafe {
        LogicClass::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_7)),
            &mut file,
        )
    }) {
        (unsafe { FileClass::Close(&raw mut file) });
        (unsafe { Decode_All_Pointers_54() });
        return (false);
    }
    i = 0;
    'loop_: while ((i) < (3)) {
        'for_body: {
            if !(unsafe {
                LayerClass::Save(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)).Layer
                        [(i) as usize],
                    &mut file,
                )
            }) {
                (unsafe { FileClass::Close(&raw mut file) });
                (unsafe { Decode_All_Pointers_54() });
                return (false);
            }
        }
        i.postfix_inc();
    }
    if !(unsafe {
        ScoreClass::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_8)),
            &mut file,
        )
    }) {
        (unsafe { FileClass::Close(&raw mut file) });
        (unsafe { Decode_All_Pointers_54() });
        return (false);
    }
    if !(unsafe {
        BaseClass::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_9)),
            &mut file,
        )
    }) {
        (unsafe { FileClass::Close(&raw mut file) });
        (unsafe { Decode_All_Pointers_54() });
        return (false);
    }
    if !(unsafe { Save_Misc_Values_57(&mut file) }) {
        (unsafe { FileClass::Close(&raw mut file) });
        (unsafe { Decode_All_Pointers_54() });
        return (false);
    }
    (unsafe { Call_Back_56() });
    (unsafe { FileClass::Close(&raw mut file) });
    (unsafe { Decode_All_Pointers_54() });
    return (true);
}
pub unsafe fn Load_Game_58(mut id: i32) -> bool {
    let mut name: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    (unsafe {
        sprintf_51(
            name.as_mut_ptr(),
            c"SAVEGAME.%03d".as_ptr(),
            Box::new([(id).into()]),
        )
    });
    return (unsafe { Load_Game_59((name.as_mut_ptr()).cast_const()) });
}
pub unsafe fn Load_Game_59(mut file_name: *const libc::c_char) -> bool {
    let mut file: RawFileClass = <RawFileClass>::default();
    let mut i: i32 = 0_i32;
    let mut version: u32 = 0_u32;
    let mut scenario: u32 = 0_u32;
    let mut house: HousesType = (0 as libc::c_char);
    let mut descr_buf: [libc::c_char; 44] = [(0 as libc::c_char); 44];
    if !((unsafe { FileClass::Open_2(&raw mut file, file_name, 0) }) != 0) {
        return (false);
    }
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_42)) {
        if !(unsafe { DLLLoad_60(&mut file) }) {
            (unsafe { FileClass::Close(&raw mut file) });
            return false;
        }
    }
    if ((unsafe {
        FileClass::Read(
            &raw mut file,
            (descr_buf.as_mut_ptr() as *mut ::libc::c_void),
            44,
        )
    }) != (44))
    {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    if (((unsafe {
        let _buf: *mut ::libc::c_void = ((&mut scenario as *mut u32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        FileClass::Read(&raw mut file, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    if (((unsafe {
        let _buf: *mut ::libc::c_void = ((&mut house as *mut HousesType) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
        FileClass::Read(&raw mut file, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<HousesType>()))
    {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    (unsafe { Call_Back_56() });
    (unsafe { Clear_Scenario_61() });
    if (((unsafe {
        let _buf: *mut ::libc::c_void = ((&mut version as *mut u32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        FileClass::Read(&raw mut file, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    if ((version as usize)
        != ((((44) + (16777219)) as usize).wrapping_add(
            ((((((((((((((((((((((((((((((((::std::mem::size_of::<AircraftClass>() as usize)
                .wrapping_add((::std::mem::size_of::<AircraftTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<AnimClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<AnimTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BuildingClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BuildingTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BulletClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BulletTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<HouseClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<HouseTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<InfantryClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<InfantryTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<OverlayClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<OverlayTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<SmudgeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<SmudgeTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TeamClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TeamTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TemplateClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TemplateTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TerrainClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TerrainTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<UnitClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<UnitTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<MouseClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<CellClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<FactoryClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BaseClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<LayerClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<[libc::c_char; 512]>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<[i16; 28]>() as usize)))
                as usize),
        )))
    {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    (unsafe { Call_Back_56() });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_43)) != (-2_i32)) {
        if (((scenario) >= (20_u32)) && ((scenario) < (60_u32)))
            && (((*std::cell::LazyCell::force_mut(&mut *&raw mut GameToPlay_44)) as i32)
                == (GameType_GAME_NORMAL as i32))
        {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_43)) = 2;
        } else {
            if ((scenario) >= (60_u32)) {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_43)) = -1_i32;
            } else {
                if ((house as i32) == (HousesType_HOUSE_GOOD as i32)) {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_43)) = 0;
                } else {
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_43)) = 1;
                }
            }
        }
    }
    if !(unsafe {
        Force_CD_Available_62((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_43)))
    }) {
        (unsafe { Prog_End_63(c"Load_Game - CD not found".as_ptr(), true) });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_42)) {
            libcc2rs::cpp2rust_exit(1);
        }
        return false;
    }
    (unsafe { Call_Back_56() });
    (unsafe {
        MapClass::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)),
            &mut file,
        )
    });
    (unsafe { Call_Back_56() });
    if ((((((((((((((!(unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_10)),
            &mut file,
        )
    })) || (!(unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_11)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_12)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_13)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_14)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_15)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_16)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_17)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_18)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_19)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_20)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_21)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_22)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_23)),
            &mut file,
        )
    }))) || (!(unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_24)),
            &mut file,
        )
    })) {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    (unsafe { Call_Back_56() });
    if !(unsafe {
        LogicClass::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_7)),
            &mut file,
        )
    }) {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    i = 0;
    'loop_: while ((i) < (3)) {
        'for_body: {
            if !(unsafe {
                LayerClass::Load(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)).Layer
                        [(i) as usize],
                    &mut file,
                )
            }) {
                (unsafe { FileClass::Close(&raw mut file) });
                return (false);
            }
        }
        i.postfix_inc();
    }
    (unsafe { Call_Back_56() });
    if !(unsafe {
        ScoreClass::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_8)),
            &mut file,
        )
    }) {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    if !(unsafe {
        BaseClass::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_9)),
            &mut file,
        )
    }) {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    if !(unsafe { Load_Misc_Values_64(&mut file) }) {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    (unsafe { FileClass::Close(&raw mut file) });
    (unsafe { Decode_All_Pointers_54() });
    (unsafe {
        MapClass::Init_IO(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)))
    });
    (unsafe {
        MapClass::Flag_To_Redraw(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)),
            true,
        )
    });
    (unsafe { Fixup_Scenario_65() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_45)) = 0;
    {
        let mut house: HousesType = HousesType_HOUSE_FIRST;
        'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
                if (!(hptr).is_null()) && ((*hptr).IsActive) {
                    (unsafe {
                        let _arg0: i32 = (*hptr).RemapColor;
                        let _arg1: HousesType = (*hptr).ActLike;
                        let _arg2: i32 = (*hptr).Credits;
                        HouseClass::Init_Data(&raw mut (*hptr), _arg0, _arg1, _arg2)
                    });
                }
            }
            (unsafe {
                let _e: *mut HousesType = &mut house;
                operator_post_inc_49(_e, 0)
            });
        }
    }
    {
        let mut house: HousesType = HousesType_HOUSE_FIRST;
        'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                let mut hptr: *mut HouseClass = (unsafe { HouseClass::As_Pointer(house) });
                if (!(hptr).is_null()) && ((*hptr).IsActive) {
                    (unsafe { HouseClass::Init_Unit_Trackers(&raw mut (*hptr)) });
                }
            }
            (unsafe {
                let _e: *mut HousesType = &mut house;
                operator_post_inc_49(_e, 0)
            });
        }
    }
    (unsafe { Call_Back_56() });
    return (true);
}
pub unsafe fn Save_Misc_Values_57(file: *mut FileClass) -> bool {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut count: i32 = 0_i32;
    let mut ptr: *mut ObjectClass = std::ptr::null_mut();
    if (((unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26))
                as *mut *mut HouseClass) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<*mut HouseClass>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<*mut HouseClass>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_27)) as *mut u32)
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_28)) as *mut i32)
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<i32>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *const ::libc::c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_29)).as_mut_ptr()
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 512]>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<[libc::c_char; 512]>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *const ::libc::c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut LoseMovie_30)).as_mut_ptr()
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 512]>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<[libc::c_char; 512]>()))
    {
        return (false);
    }
    i = 0;
    'loop_: while ((i) < (anon_5_COUNT as i32)) {
        'for_body: {
            let selection: *mut DynamicVectorClass_ObjectClass_ptr_ = (unsafe {
                SelectedObjectsType::Raw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                    i,
                )
            });
            count =
                (unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(&raw const (*selection)) });
            if (((unsafe {
                let _buf: *const ::libc::c_void =
                    ((&mut count as *mut i32) as *const ::libc::c_void);
                let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                FileClass::Write(&raw mut (*file), _buf, _size)
            }) as usize)
                != (::std::mem::size_of::<i32>()))
            {
                return (false);
            }
            j = 0;
            'loop_: while ((j) < (count)) {
                'for_body: {
                    ptr = (*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                            &raw mut (*selection),
                            j,
                        )
                    }));
                    if (((unsafe {
                        let _buf: *const ::libc::c_void =
                            ((&mut ptr as *mut *mut ObjectClass) as *const ::libc::c_void);
                        let _size: i32 = (::std::mem::size_of::<*mut ObjectClass>() as i32);
                        FileClass::Write(&raw mut (*file), _buf, _size)
                    }) as usize)
                        != (::std::mem::size_of::<*mut ObjectClass>()))
                    {
                        return (false);
                    }
                }
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    if (((unsafe {
        let _buf: *const ::libc::c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Waypoint_34)).as_mut_ptr()
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[i16; 28]>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<[i16; 28]>()))
    {
        return (false);
    }
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_35))
                as *mut ScenarioDirType) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<ScenarioDirType>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenVar_36))
                as *mut ScenarioVarType) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<ScenarioVarType>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverMoney_37))
                as *mut i32) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_38))
                as *mut i32) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_39)) as *mut u32)
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_31)).as_mut_ptr()
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 512]>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Views_40)).as_mut_ptr()
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[i16; 4]>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut EndCountDown_41))
                as *mut i32) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_33)).as_mut_ptr()
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 512]>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const ::libc::c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ActionMovie_32)).as_mut_ptr()
                as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 512]>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    return (true);
}
pub unsafe fn Load_Misc_Values_64(file: *mut FileClass) -> bool {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut count: i32 = 0_i32;
    let mut ptr: *mut ObjectClass = std::ptr::null_mut();
    if (((unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26))
                as *mut *mut HouseClass) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<*mut HouseClass>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<*mut HouseClass>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_27)) as *mut u32)
                as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_28)) as *mut i32)
                as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<i32>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *mut ::libc::c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_29)).as_mut_ptr()
                as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 512]>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<[libc::c_char; 512]>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *mut ::libc::c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut LoseMovie_30)).as_mut_ptr()
                as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 512]>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<[libc::c_char; 512]>()))
    {
        return (false);
    }
    i = 0;
    'loop_: while ((i) < (anon_5_COUNT as i32)) {
        'for_body: {
            let selection: *mut DynamicVectorClass_ObjectClass_ptr_ = (unsafe {
                SelectedObjectsType::Raw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                    i,
                )
            });
            if (((unsafe {
                let _buf: *mut ::libc::c_void = ((&mut count as *mut i32) as *mut ::libc::c_void);
                let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                FileClass::Read(&raw mut (*file), _buf, _size)
            }) as usize)
                != (::std::mem::size_of::<i32>()))
            {
                return (false);
            }
            j = 0;
            'loop_: while ((j) < (count)) {
                'for_body: {
                    if (((unsafe {
                        let _buf: *mut ::libc::c_void =
                            ((&mut ptr as *mut *mut ObjectClass) as *mut ::libc::c_void);
                        let _size: i32 = (::std::mem::size_of::<*mut ObjectClass>() as i32);
                        FileClass::Read(&raw mut (*file), _buf, _size)
                    }) as usize)
                        != (::std::mem::size_of::<*mut ObjectClass>()))
                    {
                        return (false);
                    }
                    (unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::Add(&raw mut (*selection), &ptr)
                    });
                }
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    if (((unsafe {
        let _buf: *mut ::libc::c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Waypoint_34)).as_mut_ptr()
                as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[i16; 28]>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<[i16; 28]>()))
    {
        return (false);
    }
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_35))
                as *mut ScenarioDirType) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<ScenarioDirType>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenVar_36))
                as *mut ScenarioVarType) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<ScenarioVarType>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverMoney_37))
                as *mut i32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_38))
                as *mut i32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_39)) as *mut u32)
                as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_31)).as_mut_ptr()
                as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 512]>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut ::libc::c_void = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Views_40))
            .as_mut_ptr() as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[i16; 4]>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut EndCountDown_41))
                as *mut i32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut ::libc::c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_33)).as_mut_ptr()
                as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<[libc::c_char; 512]>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    if ((unsafe { FileClass::Seek(&raw mut (*file), 0, ::libc::SEEK_CUR) })
        < (unsafe { FileClass::Size(&raw mut (*file)) }))
    {
        (unsafe {
            let _buf: *mut ::libc::c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ActionMovie_32)).as_mut_ptr()
                    as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<[libc::c_char; 512]>() as i32);
            FileClass::Read(&raw mut (*file), _buf, _size)
        });
    }
    return (true);
}
pub unsafe fn Code_All_Pointers_53() {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    (unsafe {
        MapClass::Code_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)))
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_11)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_12)))
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_13)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_14)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_15)))
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_16)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_17)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_18)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_19)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_20)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_21)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_22)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_23)))
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_24)),
        )
    });
    (unsafe {
        LogicClass::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_7)),
        )
    });
    i = 0;
    'loop_: while ((i) < (3)) {
        'for_body: {
            (unsafe {
                LayerClass::Code_Pointers(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)).Layer
                        [(i) as usize],
                )
            });
        }
        i.postfix_inc();
    }
    (unsafe {
        ScoreClass::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_8)),
        )
    });
    (unsafe {
        BaseClass::Code_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_9)))
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26)) =
        (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26))).Class).House)
            as *mut HouseClass);
    i = 0;
    'loop_: while ((i) < (anon_5_COUNT as i32)) {
        'for_body: {
            let selection: *mut DynamicVectorClass_ObjectClass_ptr_ = (unsafe {
                SelectedObjectsType::Raw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                    i,
                )
            });
            j = 0;
            'loop_: while ((j)
                < (unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(&raw const (*selection)) }))
            {
                'for_body: {
                    (*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                            &raw mut (*selection),
                            j,
                        )
                    })) = ((unsafe {
                        ObjectClass::As_Target(
                            &raw const (*(*(unsafe {
                                DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                                    &raw mut (*selection),
                                    j,
                                )
                            }))
                            .cast_const()),
                        )
                    }) as *mut ObjectClass);
                }
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    (unsafe { DLL_Code_Pointers_66() });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_10)),
        )
    });
}
pub unsafe fn Decode_All_Pointers_54() {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    (unsafe {
        MapClass::Decode_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)))
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_10)),
        )
    });
    (unsafe { DLL_Decode_Pointers_67() });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_11)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_12)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_13)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_14)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_15)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_16)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_17)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_18)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_19)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_20)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_21)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_22)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_23)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_24)),
        )
    });
    (unsafe {
        LogicClass::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_7)),
        )
    });
    i = 0;
    'loop_: while ((i) < (3)) {
        'for_body: {
            (unsafe {
                LayerClass::Decode_Pointers(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)).Layer
                        [(i) as usize],
                )
            });
        }
        i.postfix_inc();
    }
    (unsafe {
        ScoreClass::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_8)),
        )
    });
    (unsafe {
        BaseClass::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_9)),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26)) = (unsafe {
        HouseClass::As_Pointer(
            (*((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26))
                as *mut *mut HouseClass) as *mut HousesType)),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_46)) =
        (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26))).Class).House;
    'switch: {
        match {
            ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26))).Class).House
                as i32)
        } {
            __v if __v == (HousesType_HOUSE_GOOD as i32) => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_47)) =
                    ScenarioPlayerType_SCEN_PLAYER_GDI;
                break 'switch;
            }
            __v if __v == (HousesType_HOUSE_BAD as i32) => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_47)) =
                    ScenarioPlayerType_SCEN_PLAYER_NOD;
                break 'switch;
            }
            __v if __v == (HousesType_HOUSE_JP as i32) => {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_47)) =
                    ScenarioPlayerType_SCEN_PLAYER_JP;
                break 'switch;
            }
            _ => {}
        }
    };
    (unsafe {
        Check_Ptr_68(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26)) as *mut ::libc::c_void),
            c"saveload_td.cpp".as_ptr(),
            955,
        )
    });
    if (((*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26))).ActLike as i32)
        == (HousesType_HOUSE_JP as i32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_47)) =
            ScenarioPlayerType_SCEN_PLAYER_JP;
    }
    (unsafe {
        Set_Scenario_Name_69(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioName_48)).as_mut_ptr(),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_27)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenPlayer_47)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_35)),
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenVar_36)),
        )
    });
    i = 0;
    'loop_: while ((i) < (anon_5_COUNT as i32)) {
        'for_body: {
            let selection: *mut DynamicVectorClass_ObjectClass_ptr_ = (unsafe {
                SelectedObjectsType::Raw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_25)),
                    i,
                )
            });
            j = 0;
            'loop_: while ((j)
                < (unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(&raw const (*selection)) }))
            {
                'for_body: {
                    let mut target_as_object_ptr: u32 = ((*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                            &raw mut (*selection),
                            j,
                        )
                    })) as u32);
                    let mut target: u16 = (target_as_object_ptr as u16);
                    (*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                            &raw mut (*selection),
                            j,
                        )
                    })) = (unsafe { As_Object_70(target) });
                    (unsafe {
                        Check_Ptr_68(
                            ((*(unsafe {
                                DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                                    &raw mut (*selection),
                                    j,
                                )
                            })) as *mut ::libc::c_void),
                            c"saveload_td.cpp".as_ptr(),
                            971,
                        )
                    });
                }
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)).PendingObjectPtr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)).PendingObject = (unsafe {
            ObjectClass::Class_Of(
                &raw const (*((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6))
                    .PendingObjectPtr)
                    .cast_const()),
            )
        });
        (unsafe {
            Check_Ptr_68(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)).PendingObject
                    as *mut ::libc::c_void),
                c"saveload_td.cpp".as_ptr(),
                981,
            )
        });
        (unsafe {
            let _shape: *const i16 = (unsafe {
                ObjectTypeClass::Occupy_List(
                    &raw const (*((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6))
                        .PendingObject)
                        .cast_const()),
                    true,
                )
            });
            MapClass::Set_Cursor_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)),
                _shape,
            )
        });
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)).PendingObject =
            std::ptr::null_mut();
        (unsafe {
            MapClass::Set_Cursor_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_6)),
                std::ptr::null(),
            )
        });
    }
}
pub unsafe fn Read_Object_71(
    mut ptr: *mut ::libc::c_void,
    mut class_size: i32,
    file: *mut FileClass,
    mut has_vtable: bool,
) -> bool {
    let mut size: i32 = 0_i32;
    if (((unsafe {
        let _buf: *mut ::libc::c_void = ((&mut size as *mut i32) as *mut ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<i32>()))
    {
        return (false);
    }
    if ((size) != (class_size)) {
        return false;
    }
    let mut vtable_adjust: i32 = if has_vtable { 4 } else { 0 };
    let mut object_ptr: *mut u8 = (ptr as *mut u8);
    if has_vtable {
        let mut dummy: i32 = 0_i32;
        (unsafe {
            FileClass::Read(
                &raw mut (*file),
                ((&mut dummy as *mut i32) as *mut ::libc::c_void),
                vtable_adjust,
            )
        });
    }
    if ((unsafe {
        let _buf: *mut ::libc::c_void =
            (object_ptr.offset((vtable_adjust) as isize) as *mut ::libc::c_void);
        let _size: i32 = ((class_size) - (vtable_adjust));
        FileClass::Read(&raw mut (*file), _buf, _size)
    }) != ((class_size) - (vtable_adjust)))
    {
        return (false);
    }
    return true;
}
pub unsafe fn Write_Object_72(
    mut ptr: *mut ::libc::c_void,
    mut class_size: i32,
    file: *mut FileClass,
) -> bool {
    if (((unsafe {
        let _buf: *const ::libc::c_void = ((&mut class_size as *mut i32) as *const ::libc::c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<i32>()))
    {
        return (false);
    }
    if ((unsafe { FileClass::Write(&raw mut (*file), (ptr).cast_const(), class_size) })
        != (class_size))
    {
        return (false);
    }
    return (true);
}
pub unsafe fn Get_Savefile_Info_73(
    mut id: i32,
    mut buf: *mut libc::c_char,
    mut scenp: *mut u32,
    mut housep: *mut HousesType,
) -> bool {
    let mut file: RawFileClass = <RawFileClass>::default();
    let mut name: [libc::c_char; 512] = [(0 as libc::c_char); 512];
    let mut version: u32 = 0_u32;
    let mut descr_buf: [libc::c_char; 44] = [(0 as libc::c_char); 44];
    (unsafe {
        sprintf_51(
            name.as_mut_ptr(),
            c"SAVEGAME.%03d".as_ptr(),
            Box::new([(id).into()]),
        )
    });
    if ((unsafe { FileClass::Open_2(&raw mut file, (name.as_mut_ptr()).cast_const(), 0) }) != 0) {
        if ((unsafe {
            FileClass::Read(
                &raw mut file,
                (descr_buf.as_mut_ptr() as *mut ::libc::c_void),
                44,
            )
        }) != (44))
        {
            (unsafe { FileClass::Close(&raw mut file) });
            return (false);
        }
        descr_buf[((libc::strlen((descr_buf.as_mut_ptr()).cast_const())).wrapping_sub(2_usize))] =
            ('\0' as libc::c_char);
        (unsafe { strcpy_74(buf, (descr_buf.as_mut_ptr()).cast_const()) });
        if (((unsafe {
            FileClass::Read(
                &raw mut file,
                (scenp as *mut ::libc::c_void),
                (::std::mem::size_of::<u32>() as i32),
            )
        }) as usize)
            != (::std::mem::size_of::<u32>()))
        {
            (unsafe { FileClass::Close(&raw mut file) });
            return (false);
        }
        if (((unsafe {
            FileClass::Read(
                &raw mut file,
                (housep as *mut ::libc::c_void),
                (::std::mem::size_of::<HousesType>() as i32),
            )
        }) as usize)
            != (::std::mem::size_of::<HousesType>()))
        {
            (unsafe { FileClass::Close(&raw mut file) });
            return (false);
        }
        if (((unsafe {
            let _buf: *mut ::libc::c_void = ((&mut version as *mut u32) as *mut ::libc::c_void);
            let _size: i32 = (::std::mem::size_of::<u32>() as i32);
            FileClass::Read(&raw mut file, _buf, _size)
        }) as usize)
            != (::std::mem::size_of::<u32>()))
        {
            (unsafe { FileClass::Close(&raw mut file) });
            return (false);
        }
        if ((version as usize)
            != ((((44) + (16777219)) as usize).wrapping_add(
                ((((((((((((((((((((((((((((((((::std::mem::size_of::<AircraftClass>() as usize)
                    .wrapping_add((::std::mem::size_of::<AircraftTypeClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<AnimClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<AnimTypeClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<BuildingClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<BuildingTypeClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<BulletClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<BulletTypeClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<HouseClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<HouseTypeClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<InfantryClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<InfantryTypeClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<OverlayClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<OverlayTypeClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<SmudgeClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<SmudgeTypeClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<TeamClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<TeamTypeClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<TemplateClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<TemplateTypeClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<TerrainClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<TerrainTypeClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<UnitClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<UnitTypeClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<MouseClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<CellClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<FactoryClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<BaseClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<LayerClass>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<[libc::c_char; 512]>() as usize))
                    as usize)
                    .wrapping_add((::std::mem::size_of::<[i16; 28]>() as usize)))
                    as usize),
            )))
        {
            (unsafe { FileClass::Close(&raw mut file) });
            return (false);
        }
        (unsafe { FileClass::Close(&raw mut file) });
        return (true);
    }
    return (false);
}
pub unsafe fn TechnoType_To_Target_75(mut ptr: *const TechnoTypeClass) -> u16 {
    let mut target: u16 = 0_u16;
    'switch: {
        match { ((unsafe { TechnoTypeClass::What_Am_I(&raw const (*ptr)) }) as i32) } {
            __v if __v == (RTTIType_RTTI_INFANTRYTYPE as i32) => {
                target = (unsafe {
                    Build_Target_2(
                        KindType_KIND_INFANTRY,
                        ((*(ptr as *const InfantryTypeClass)).Type as i32),
                    )
                });
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_UNITTYPE as i32) => {
                target = (unsafe {
                    Build_Target_2(
                        KindType_KIND_UNIT,
                        ((*(ptr as *const UnitTypeClass)).Type as i32),
                    )
                });
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_AIRCRAFTTYPE as i32) => {
                target = (unsafe {
                    Build_Target_2(
                        KindType_KIND_AIRCRAFT,
                        ((*(ptr as *const AircraftTypeClass)).Type as i32),
                    )
                });
                break 'switch;
            }
            __v if __v == (RTTIType_RTTI_BUILDINGTYPE as i32) => {
                target = (unsafe {
                    Build_Target_2(
                        KindType_KIND_BUILDING,
                        ((*(ptr as *const BuildingTypeClass)).Type as i32),
                    )
                });
                break 'switch;
            }
            _ => {
                target = 0_u16;
                break 'switch;
            }
        }
    };
    return (target);
}
pub unsafe fn Target_To_TechnoType_76(mut target: u16) -> *const TechnoTypeClass {
    'switch: {
        match { ((unsafe { Target_Kind_3(target) }) as i32) } {
            __v if __v == (KindType_KIND_INFANTRY as i32) => {
                return (unsafe {
                    InfantryTypeClass::As_Reference(
                        ((unsafe { Target_Value_4(target) }) as InfantryType),
                    )
                });
            }
            __v if __v == (KindType_KIND_UNIT as i32) => {
                return (unsafe {
                    UnitTypeClass::As_Reference(((unsafe { Target_Value_4(target) }) as UnitType))
                });
            }
            __v if __v == (KindType_KIND_AIRCRAFT as i32) => {
                return (unsafe {
                    AircraftTypeClass::As_Reference(
                        ((unsafe { Target_Value_4(target) }) as AircraftType),
                    )
                });
            }
            __v if __v == (KindType_KIND_BUILDING as i32) => {
                return (unsafe {
                    BuildingTypeClass::As_Reference(
                        ((unsafe { Target_Value_4(target) }) as StructType),
                    )
                });
            }
            _ => {}
        }
    };
    return std::ptr::null();
}
pub unsafe fn Get_VTable_77(
    mut ptr: *mut ::libc::c_void,
    mut base_size: i32,
) -> *mut ::libc::c_void {
    return (*(((ptr as *mut libc::c_char)
        .offset((base_size) as isize)
        .offset(-((4) as isize))) as *mut *mut ::libc::c_void)
        .offset((0) as isize));
}
pub unsafe fn Set_VTable_78(
    mut ptr: *mut ::libc::c_void,
    mut base_size: i32,
    mut vtable: *mut ::libc::c_void,
) {
    (*(((ptr as *mut libc::c_char)
        .offset((base_size) as isize)
        .offset(-((4) as isize))) as *mut *mut ::libc::c_void)
        .offset((0) as isize)) = vtable;
}
pub unsafe fn __cpp2rust_init_globals() {}
