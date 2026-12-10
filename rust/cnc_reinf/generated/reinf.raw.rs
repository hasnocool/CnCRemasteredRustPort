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
pub type RTTIType = u8;
pub const RTTIType_RTTI_NONE: RTTIType = 0;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 1;
pub const RTTIType_RTTI_BUILDING: RTTIType = 5;
pub const RTTIType_RTTI_INFANTRY: RTTIType = 13;
pub const RTTIType_RTTI_TERRAIN: RTTIType = 24;
pub const RTTIType_RTTI_UNIT: RTTIType = 28;
pub const RTTIType_RTTI_VESSEL: RTTIType = 30;
pub type MissionType = libc::c_char;
pub const MissionType_MISSION_NONE: MissionType = -1;
pub const MissionType_MISSION_SLEEP: MissionType = 0;
pub const MissionType_MISSION_ATTACK: MissionType = 1;
pub const MissionType_MISSION_MOVE: MissionType = 2;
pub const MissionType_MISSION_RETREAT: MissionType = 3;
pub const MissionType_MISSION_GUARD: MissionType = 4;
pub const MissionType_MISSION_STICKY: MissionType = 5;
pub const MissionType_MISSION_ENTER: MissionType = 6;
pub const MissionType_MISSION_CAPTURE: MissionType = 7;
pub const MissionType_MISSION_HARVEST: MissionType = 8;
pub const MissionType_MISSION_GUARD_AREA: MissionType = 9;
pub const MissionType_MISSION_RETURN: MissionType = 10;
pub const MissionType_MISSION_STOP: MissionType = 11;
pub const MissionType_MISSION_AMBUSH: MissionType = 12;
pub const MissionType_MISSION_HUNT: MissionType = 13;
pub const MissionType_MISSION_TIMED_HUNT: MissionType = 14;
pub const MissionType_MISSION_UNLOAD: MissionType = 15;
pub const MissionType_MISSION_SABOTAGE: MissionType = 16;
pub const MissionType_MISSION_CONSTRUCTION: MissionType = 17;
pub const MissionType_MISSION_DECONSTRUCTION: MissionType = 18;
pub const MissionType_MISSION_REPAIR: MissionType = 19;
pub const MissionType_MISSION_RESCUE: MissionType = 20;
pub const MissionType_MISSION_MISSILE: MissionType = 21;
pub const MissionType_MISSION_COUNT: MissionType = 22;
pub const MissionType_MISSION_FIRST: MissionType = 0;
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
pub type SourceType = libc::c_char;
pub const SourceType_SOURCE_NONE: SourceType = -1;
pub const SourceType_SOURCE_NORTH: SourceType = 0;
pub const SourceType_SOURCE_EAST: SourceType = 1;
pub const SourceType_SOURCE_SOUTH: SourceType = 2;
pub const SourceType_SOURCE_WEST: SourceType = 3;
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
pub const FacingType_FACING_COUNT: FacingType = 8;
pub const FacingType_FACING_FIRST: FacingType = 0;
pub type DirType = u32;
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
pub const DirType_DIR_MAX: DirType = 255;
pub type SpeedType = libc::c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type AircraftType = libc::c_char;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_A10: AircraftType = 1;
pub const AircraftType_AIRCRAFT_HELICOPTER: AircraftType = 2;
pub const AircraftType_AIRCRAFT_MIG: AircraftType = 3;
pub const AircraftType_AIRCRAFT_YAK: AircraftType = 4;
pub const AircraftType_AIRCRAFT_ORCA: AircraftType = 5;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 6;
pub type InfantryType = libc::c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_E5: InfantryType = 4;
pub const InfantryType_INFANTRY_TANYA: InfantryType = 5;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 6;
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
pub const StructType_STRUCT_AIRSTRIP: StructType = 16;
pub const StructType_STRUCT_COUNT: StructType = 17;
pub type UnitType = libc::c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_MTANK: UnitType = 1;
pub const UnitType_UNIT_COUNT: UnitType = 2;
pub unsafe fn operator_post_inc_0(f: *mut FacingType, mut _a1: i32) -> FacingType {
    return ((((*f) as i32) + (1)) as FacingType);
}
pub type MoveType = u8;
pub const MoveType_MOVE_OK: MoveType = 0;
pub const MoveType_MOVE_CLOAK: MoveType = 1;
pub const MoveType_MOVE_MOVING_BLOCK: MoveType = 2;
pub const MoveType_MOVE_DESTROYABLE: MoveType = 3;
pub const MoveType_MOVE_TEMP: MoveType = 4;
pub const MoveType_MOVE_NO: MoveType = 5;
pub const MoveType_MOVE_COUNT: MoveType = 6;
pub unsafe fn Facing_Dir_1(mut facing: FacingType) -> DirType {
    return (((facing as i32) << (5)) as DirType);
}
pub unsafe fn Cell_X_2(mut cell: i16) -> i32 {
    return (((cell as u16) as i32) & (127));
}
pub unsafe fn Cell_Y_3(mut cell: i16) -> i32 {
    return ((((cell as u16) as i32) >> (7)) & (127));
}
pub unsafe fn XY_Coord_4(mut x: i32, mut y: i32) -> u32 {
    return ((((((y) as u16) as u32) << (16)) | (((x) as u16) as u32)) as u32);
}
pub unsafe fn Cell_Coord_5(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (((unsafe { Cell_X_2(cell) }) << (8)) + ((256) / (2)));
        let _y: i32 = (((unsafe { Cell_Y_3(cell) }) << (8)) + ((256) / (2)));
        XY_Coord_4(_x, _y)
    });
}
pub static mut AdjacentCell_6: std::cell::LazyCell<[i16; 8]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (-(128) as i16),
            (-((128) - (1)) as i16),
            1_i16,
            (((128) + (1)) as i16),
            128_i16,
            (((128) - (1)) as i16),
            (-1_i32 as i16),
            (-((128) + (1)) as i16),
        ]
    });
pub unsafe fn Adjacent_Cell_7(mut cell: i16, mut dir: FacingType) -> i16 {
    return (((cell as i32)
        + ((*std::cell::LazyCell::force_mut(&mut *&raw mut AdjacentCell_6))
            [((dir as i32) & (7)) as usize] as i32)) as i16);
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
pub struct TechnoTypeClass {
    pub MaxPassengersValue: i32,
    pub Speed: SpeedType,
}
impl TechnoTypeClass {
    pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        return (*this).MaxPassengersValue;
    }
}
impl DestructibleUnsafe for TechnoTypeClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for TechnoTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).MaxPassengersValue).write(0_i32);
        (&raw mut (*this).Speed).write((0 as libc::c_char));
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct UnitTypeClass {
    pub Type: UnitType,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultInitializableUnsafe,
    CopyableUnsafe,
    Default,
)]
pub struct AircraftTypeClass {
    pub Type: AircraftType,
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
pub struct HouseTypeClass {
    pub House: HousesType,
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
pub struct ControlStub {
    pub Edge: SourceType,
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
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
    pub Control: ControlStub,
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
pub struct ObjectClass {
    pub Next: *mut ObjectClass,
    pub Strength: i32,
    pub RTTI: RTTIType,
}
impl ObjectClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).RTTI;
    }
}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
    }
}
impl DestructibleUnsafe for ObjectClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct TechnoClass {
    pub IsALoaner: u32,
    pub House: *mut HouseClass,
    pub TypePtr: *const TechnoTypeClass,
}
impl TechnoClass {
    pub unsafe fn Techno_Type_Class(this: *const Self) -> *const TechnoTypeClass {
        return (*this).TypePtr;
    }
}
impl DefaultConstructibleUnsafe for TechnoClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsALoaner).write(0_u32);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).TypePtr).write(std::ptr::null());
    }
}
impl DestructibleUnsafe for TechnoClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct FootClass {
    pub IsInitiated: u32,
}
impl DefaultConstructibleUnsafe for FootClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsInitiated).write(0_u32);
    }
}
impl DestructibleUnsafe for FootClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct UnitClass {
    pub Class: *const UnitTypeClass,
}
impl DefaultConstructibleUnsafe for UnitClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
    }
}
impl DestructibleUnsafe for UnitClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CppFromUnsafe, CopyableUnsafe)]
#[cpp_into(AircraftType, to_AircraftType)]
pub struct AircraftClass {
    pub Class: *const AircraftTypeClass,
    pub Passenger: InfantryType,
    pub IsOwnedByPlayer: u32,
}
impl AircraftClass {
    pub unsafe fn to_AircraftType(this: *const Self) -> AircraftType {
        return (*(*this).Class).Type;
    }
}
impl DefaultConstructibleUnsafe for AircraftClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Passenger).write(InfantryType_INFANTRY_NONE);
        (&raw mut (*this).IsOwnedByPlayer).write(0_u32);
    }
}
impl DestructibleUnsafe for AircraftClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct BuildingClass {}
impl DefaultConstructibleUnsafe for BuildingClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl DestructibleUnsafe for BuildingClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, CopyableUnsafe)]
pub struct InfantryClass {}
impl DefaultConstructibleUnsafe for InfantryClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl DestructibleUnsafe for InfantryClass {
    unsafe fn destroy(this: *mut Self) {}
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
pub struct TeamMissionClass_DataStruct {
    pub Value: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamMissionClass {
    pub Mission: TeamMissionType,
    pub Data: TeamMissionClass_DataStruct,
}
impl DefaultConstructibleUnsafe for TeamMissionClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Mission).write(TeamMissionType_TMISSION_NONE);
        (&raw mut (*this).Data).write(<TeamMissionClass_DataStruct>::default());
        (*this).Data.Value = 0;
    }
}
impl Default for TeamMissionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamMissionClass = <TeamMissionClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TeamMemberClass {
    pub Class: *const TechnoTypeClass,
    pub Quantity: i32,
}
impl DefaultConstructibleUnsafe for TeamMemberClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Quantity).write(0);
    }
}
impl Default for TeamMemberClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamMemberClass = <TeamMemberClass>::zero_init();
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
pub struct TeamTypeClass {
    pub IniName: [libc::c_char; 16],
    pub IsReinforcable: u32,
    pub IsTransient: u32,
    pub House: HousesType,
    pub Origin: i32,
    pub MissionCount: i32,
    pub MissionList: [TeamMissionClass; 20],
    pub ClassCount: i32,
    pub Members: [TeamMemberClass; 5],
}
impl DefaultConstructibleUnsafe for TeamTypeClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 16]);
        (&raw mut (*this).IsReinforcable).write(1_u32);
        (&raw mut (*this).IsTransient).write(0_u32);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Origin).write(-1_i32);
        (&raw mut (*this).MissionCount).write(0);
        (&raw mut (*this).MissionList).write(std::array::from_fn::<_, 20, _>(|_| {
            let mut __v: TeamMissionClass = <TeamMissionClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (&raw mut (*this).ClassCount).write(0);
        (&raw mut (*this).Members).write(std::array::from_fn::<_, 5, _>(|_| {
            let mut __v: TeamMemberClass = <TeamMemberClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }));
        (*this).IniName[(0) as usize] = (0 as libc::c_char);
    }
}
impl DestructibleUnsafe for TeamTypeClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DefaultConstructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct TeamClass {}
impl TeamClass {}
impl DestructibleUnsafe for TeamClass {
    unsafe fn destroy(this: *mut Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CellClass {
    pub BuildingPtr: *mut BuildingClass,
    pub UnitPtr: *mut UnitClass,
}
impl CellClass {
    pub unsafe fn Cell_Building(this: *const Self) -> *mut BuildingClass {
        return (*this).BuildingPtr;
    }
    pub unsafe fn Cell_Unit(this: *const Self) -> *mut UnitClass {
        return (*this).UnitPtr;
    }
}
impl DefaultConstructibleUnsafe for CellClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).BuildingPtr).write(std::ptr::null_mut());
        (&raw mut (*this).UnitPtr).write(std::ptr::null_mut());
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
pub struct MapClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub struct ScenStub {
    pub Waypoint: [i32; 64],
}
impl Default for ScenStub {
    fn default() -> Self {
        unsafe {
            ScenStub {
                Waypoint: [0_i32; 64],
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
pub struct AircraftList {}
pub unsafe fn _Pop_Group_Out_Of_Object_14(
    mut group: *mut FootClass,
    mut object: *mut TechnoClass,
) -> bool {
    assert!((!((group).is_null())) && (!((object).is_null())));
    let mut quantity: i32 = 0;
    'loop_: while !((group).is_null()) {
        let mut todo: *mut TechnoClass = group;
        group = (((*group).Next as *mut ObjectClass) as *mut FootClass);
        (*todo).Next = std::ptr::null_mut();
        'switch: {
            match { ((unsafe { ObjectClass::What_Am_I(&raw const (*object)) }) as i32) } {
                __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                    if ((unsafe { TechnoClass::Exit_Object(&raw mut (*object), todo) }) != (2)) {
                        {
                            let __p = todo;
                            if !__p.is_null() {
                                DestructibleUnsafe::destroy(__p);
                                ::std::mem::drop(Box::from_raw(__p))
                            }
                        };
                    } else {
                        quantity.prefix_inc();
                    }
                    break 'switch;
                }
                __v if __v == (RTTIType_RTTI_UNIT as i32)
                    || __v == (RTTIType_RTTI_VESSEL as i32)
                    || __v == (RTTIType_RTTI_AIRCRAFT as i32) =>
                {
                    (unsafe { TechnoClass::Attach(&raw mut (*object), (todo as *mut FootClass)) });
                    (unsafe {
                        TechnoClass::Assign_Mission(&raw mut (*object), MissionType_MISSION_UNLOAD)
                    });
                    quantity.prefix_inc();
                    break 'switch;
                }
                _ => {
                    {
                        let __p = todo;
                        if !__p.is_null() {
                            DestructibleUnsafe::destroy(__p);
                            ::std::mem::drop(Box::from_raw(__p))
                        }
                    };
                    break 'switch;
                }
            }
        };
    }
    return ((quantity) != (0));
}
pub unsafe fn _Need_To_Take_15(mut air: *const AircraftClass) -> bool {
    if (((unsafe { AircraftClass::to_AircraftType(&raw const (*air)) }) as i32)
        == (AircraftType_AIRCRAFT_YAK as i32))
        || (((unsafe { AircraftClass::to_AircraftType(&raw const (*air)) }) as i32)
            == (AircraftType_AIRCRAFT_MIG as i32))
    {
        let mut deficit: i32 = (unsafe {
            HouseClass::Get_Quantity(
                &raw const (*((*air).House).cast_const()),
                StructType_STRUCT_AIRSTRIP,
            )
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    AircraftList::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_13)),
                    )
                }))
            {
                'for_body: {
                    let mut airptr: *const AircraftClass = (unsafe {
                        AircraftList::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut Aircraft_13,
                            )),
                            index,
                        )
                    })
                    .cast_const();
                    if ((((((unsafe { AircraftClass::to_AircraftType(&raw const (*airptr)) })
                        as i32)
                        == (AircraftType_AIRCRAFT_YAK as i32))
                        || (((unsafe { AircraftClass::to_AircraftType(&raw const (*airptr)) })
                            as i32)
                            == (AircraftType_AIRCRAFT_MIG as i32)))
                        && ((*airptr).IsOwnedByPlayer != 0))
                        && (!((*airptr).IsALoaner != 0)))
                        && ((airptr) != (air))
                    {
                        deficit -= 1;
                        if ((deficit) == (0)) {
                            break 'loop_;
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        if ((deficit) > (0)) {
            return (true);
        }
    }
    return (false);
}
pub unsafe fn _Create_Group_16(mut teamtype: *const TeamTypeClass) -> *mut FootClass {
    assert!(!((teamtype).is_null()));
    let mut team: *mut TeamClass = {
        let __p: *mut TeamClass = Box::leak(Box::new(<TeamClass>::zero_init()));
        TeamClass::construct(__p, teamtype);
        __p
    };
    if !((team).is_null()) {
        (unsafe { TeamClass::Force_Active(&raw mut (*team)) });
    }
    let mut hasunload: bool = false;
    {
        let mut tm: i32 = 0;
        'loop_: while ((tm) < ((*teamtype).MissionCount)) {
            'for_body: {
                if (((*teamtype).MissionList[(tm) as usize].Mission as i32)
                    == (TeamMissionType_TMISSION_UNLOAD as i32))
                {
                    hasunload = true;
                    break 'loop_;
                }
            }
            tm.postfix_inc();
        }
    }
    let mut transport: *mut FootClass = std::ptr::null_mut();
    let mut object: *mut FootClass = std::ptr::null_mut();
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < ((*teamtype).ClassCount)) {
            'for_body: {
                let mut tclass: *const TechnoTypeClass =
                    (*teamtype).Members[(index) as usize].Class;
                {
                    let mut sub: i32 = 0;
                    'loop_: while ((sub) < ((*teamtype).Members[(index) as usize].Quantity)) {
                        'for_body: {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_11))
                                .postfix_inc();
                            let mut temp: *mut FootClass = ((unsafe {
                                TechnoTypeClass::Create_One_Of(
                                    &raw const (*tclass),
                                    (unsafe { HouseClass::As_Pointer((*teamtype).House) }),
                                )
                            })
                                as *mut FootClass);
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_11))
                                .postfix_dec();
                            if !((temp).is_null()) {
                                if !((team).is_null()) {
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_11,
                                    ))
                                    .postfix_inc();
                                    let mut ok: bool =
                                        (unsafe { TeamClass::Add(&raw mut (*team), temp) });
                                    (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut ScenarioInit_11,
                                    ))
                                    .postfix_dec();
                                    (*temp).IsInitiated = (true as u32);
                                }
                                if (((unsafe { ObjectClass::What_Am_I(&raw const (*temp)) })
                                    as i32)
                                    == (RTTIType_RTTI_AIRCRAFT as i32))
                                    && (!(unsafe {
                                        _Need_To_Take_15((temp as *const AircraftClass))
                                    }))
                                {
                                    (*temp).IsALoaner = (true as u32);
                                }
                                if ((unsafe {
                                    TechnoTypeClass::Max_Passengers(&raw const (*tclass))
                                }) > (0))
                                {
                                    (*temp).Next = transport;
                                    transport = temp;
                                } else {
                                    (*temp).Next = object;
                                    object = temp;
                                }
                            }
                        }
                        sub.postfix_inc();
                    }
                }
            }
            index.postfix_inc();
        }
    }
    if (!((transport).is_null())) && (!((object).is_null())) {
        (unsafe { TechnoClass::Attach(&raw mut (*transport), object) });
        if (hasunload)
            && ((((unsafe { ObjectClass::What_Am_I(&raw const (*transport)) }) as i32)
                == (RTTIType_RTTI_AIRCRAFT as i32))
                || (((unsafe { ObjectClass::What_Am_I(&raw const (*transport)) }) as i32)
                    == (RTTIType_RTTI_VESSEL as i32)))
        {
            (*transport).IsALoaner = (true as u32);
        }
    }
    if (((!((transport).is_null())) && ((object).is_null()))
        && (((unsafe { ObjectClass::What_Am_I(&raw const (*transport)) }) as i32)
            == (RTTIType_RTTI_AIRCRAFT as i32)))
        && (((unsafe {
            AircraftClass::to_AircraftType(&raw const (*(transport as *mut AircraftClass)))
        }) as i32)
            == (AircraftType_AIRCRAFT_TRANSPORT as i32))
    {
        (*transport).IsALoaner = (false as u32);
    }
    if ((transport).is_null()) && ((object).is_null()) {
        if !((team).is_null()) {
            {
                let __p = team;
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
        return std::ptr::null_mut();
    }
    if (transport).is_null() {
        return (object);
    }
    return (transport);
}
pub unsafe fn _Consists_Only_Of_Infantry_17(mut first: *const FootClass) -> bool {
    'loop_: while !((first).is_null()) {
        if (((unsafe { ObjectClass::What_Am_I(&raw const (*first)) }) as i32)
            != (RTTIType_RTTI_INFANTRY as i32))
        {
            return (false);
        }
        first = (((*first).Next as *mut ObjectClass) as *const FootClass);
    }
    return (true);
}
pub unsafe fn _Who_Can_Pop_Out_Of_18(mut origin: i16) -> *mut TechnoClass {
    let mut cellptr: *mut CellClass = (&mut (*(unsafe {
        MapClass::operator_index(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
            origin,
        )
    })) as *mut CellClass);
    let mut candidate: *mut TechnoClass = std::ptr::null_mut();
    {
        let mut f: i32 = -1_i32;
        'loop_: while ((f) < (8)) {
            'for_body: {
                let mut ptr: *mut CellClass = cellptr;
                if ((f) != (-1_i32)) {
                    ptr = (unsafe {
                        CellClass::Adjacent_Cell(
                            &raw const (*(ptr).cast_const()),
                            ((f) as FacingType),
                        )
                    });
                    if !(!(ptr).is_null()) {
                        break 'for_body;
                    }
                }
                let mut building: *mut BuildingClass =
                    (unsafe { CellClass::Cell_Building(&raw const (*(ptr).cast_const())) });
                if (!(building).is_null()) && (((*building).Strength) > (0)) {
                    candidate = building;
                }
                let mut unit: *mut UnitClass =
                    (unsafe { CellClass::Cell_Unit(&raw const (*(ptr).cast_const())) });
                if ((!(unit).is_null()) && ((*unit).Strength != 0))
                    && ((unsafe { TechnoTypeClass::Max_Passengers(&raw const (*(*unit).Class)) })
                        > (0))
                {
                    return (unit);
                }
            }
            f.postfix_inc();
        }
    }
    return (candidate);
}
pub unsafe fn Do_Reinforcements_19(mut teamtype: *const TeamTypeClass) -> bool {
    assert!(!((teamtype).is_null()));
    if (!(!(teamtype).is_null())) || (!((*teamtype).ClassCount != 0)) {
        return (false);
    }
    if (((*teamtype).MissionCount) == (0)) {
        let mut tt: *mut TeamTypeClass = (teamtype as *mut TeamTypeClass);
        (*tt).MissionCount = 1;
        (*tt).MissionList[(0) as usize].Mission = TeamMissionType_TMISSION_ATT_WAYPT;
        (*tt).MissionList[(0) as usize].Data.Value = (*teamtype).Origin;
    }
    let mut object: *mut FootClass = (unsafe { _Create_Group_16(teamtype) });
    if !(!(object).is_null()) {
        return (false);
    }
    if ((!((object).is_null())) && (((*teamtype).Origin) != (-1_i32)))
        && (unsafe { _Consists_Only_Of_Infantry_17((object).cast_const()) })
    {
        let mut candidate: *mut TechnoClass = (unsafe {
            _Who_Can_Pop_Out_Of_18(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_9)).Waypoint
                    [((*teamtype).Origin) as usize] as i16),
            )
        });
        if !((candidate).is_null()) {
            return (unsafe { _Pop_Group_Out_Of_Object_14(object, candidate) });
        }
    }
    let mut source: SourceType = (*(unsafe { HouseClass::As_Pointer((*teamtype).House) }))
        .Control
        .Edge;
    if ((source as i32) == (SourceType_SOURCE_NONE as i32)) {
        source = SourceType_SOURCE_NORTH;
    }
    let mut placed: bool = false;
    let mut eface: FacingType = (((source as i32) << (1)) as FacingType);
    let mut cell: i16 = (unsafe {
        MapClass::Calculated_Cell_2(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
            source,
            (*teamtype).Origin,
            -1_i32,
            (*(unsafe { TechnoClass::Techno_Type_Class(&raw const (*object)) })).Speed,
        )
    });
    let mut newcell: i16 = cell;
    let mut o: *mut FootClass = (((*object).Next as *mut ObjectClass) as *mut FootClass);
    (*object).Next = std::ptr::null_mut();
    let mut okvoice: bool = false;
    'loop_: while ((newcell as i32) > (0)) && (!((object).is_null())) {
        let mut desiredfacing: DirType = (unsafe { Facing_Dir_1(eface) });
        if (((unsafe { ObjectClass::What_Am_I(&raw const (*object)) }) as i32)
            == (RTTIType_RTTI_AIRCRAFT as i32))
        {
            desiredfacing = (unsafe { Random_Pick_20(DirType_DIR_N, DirType_DIR_MAX) });
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_11)).postfix_inc();
        if (unsafe {
            TechnoClass::Unlimbo(
                &raw mut (*object),
                (unsafe { Cell_Coord_5(newcell) }),
                desiredfacing,
            )
        }) {
            okvoice = true;
            if (((unsafe { ObjectClass::What_Am_I(&raw const (*object)) }) as i32)
                != (RTTIType_RTTI_AIRCRAFT as i32))
            {
                (unsafe {
                    TechnoClass::Assign_Mission(&raw mut (*object), MissionType_MISSION_GUARD)
                });
                (unsafe { TechnoClass::Commence(&raw mut (*object)) });
            }
        } else {
            let mut adj: FacingType = (0 as libc::c_char);
            adj = FacingType_FACING_N;
            'loop_: while ((adj as i32) < (FacingType_FACING_COUNT as i32)) {
                'for_body: {
                    let mut trycell: i16 = (unsafe { Adjacent_Cell_7(newcell, adj) });
                    if (!(unsafe {
                        MapClass::In_Radar(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
                            trycell,
                        )
                    })) && (((unsafe {
                        TechnoClass::Can_Enter_Cell(&raw mut (*object), trycell, adj)
                    }) as i32)
                        == (MoveType_MOVE_OK as i32))
                    {
                        newcell = trycell;
                        break 'loop_;
                    }
                }
                (unsafe {
                    let _f: *mut FacingType = &mut adj;
                    operator_post_inc_0(_f, 0)
                });
            }
            if ((adj as i32) < (FacingType_FACING_COUNT as i32)) {
                continue 'loop_;
            }
            newcell = 0_i16;
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_11)).postfix_dec();
        object = o;
        if !((object).is_null()) {
            o = (((*object).Next as *mut ObjectClass) as *mut FootClass);
            (*object).Next = std::ptr::null_mut();
        }
    }
    if !((o).is_null()) {
        'loop_: while !((o).is_null()) {
            let mut old: *mut FootClass = o;
            o = (((*o).Next as *mut ObjectClass) as *mut FootClass);
            (*old).Next = std::ptr::null_mut();
            {
                let __p = old;
                if !__p.is_null() {
                    DestructibleUnsafe::destroy(__p);
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
    if (okvoice)
        && (((*teamtype).House as i32)
            == ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_10))).Class).House
                as i32))
    {
        (unsafe {
            Speak_21(
                11,
                std::ptr::null_mut(),
                if (newcell != 0) {
                    (unsafe { Cell_Coord_5(newcell) })
                } else {
                    0_u32
                },
            )
        });
    }
    return (true);
}
pub unsafe fn Create_Special_Reinforcement_22(
    mut house: *mut HouseClass,
    mut type_: *const TechnoTypeClass,
    mut another: *const TechnoTypeClass,
    mut mission: TeamMissionType,
    mut argument: i32,
) -> bool {
    assert!(!((house).is_null()));
    assert!(!((type_).is_null()));
    if (!(house).is_null()) && (!(type_).is_null()) {
        let mut team: *mut TeamTypeClass = {
            let __p: *mut TeamTypeClass = Box::leak(Box::new(<TeamTypeClass>::zero_init()));
            DefaultConstructibleUnsafe::default_constructor(__p);
            __p
        };
        if !(team).is_null() {
            if (!(!(another).is_null()))
                && ((mission as i32) == (TeamMissionType_TMISSION_NONE as i32))
            {
                mission = TeamMissionType_TMISSION_MOVECELL;
                argument = ((unsafe {
                    MapClass::Calculated_Cell_3(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
                        (*house).Control.Edge,
                    )
                }) as i32);
            }
            (unsafe {
                strcpy_23(
                    (&mut (*team).IniName[(0) as usize] as *mut libc::c_char),
                    c"TEMP".as_ptr(),
                )
            });
            (*team).IsReinforcable = (false as u32);
            (*team).IsTransient = (true as u32);
            (*team).ClassCount = 1;
            (*team).Members[(0) as usize].Class = type_;
            (*team).Members[(0) as usize].Quantity = 1;
            (*team).MissionCount = 1;
            if ((mission as i32) == (TeamMissionType_TMISSION_NONE as i32)) {
                (*team).MissionList[(0) as usize].Mission = TeamMissionType_TMISSION_UNLOAD;
                (*team).MissionList[(0) as usize].Data.Value = 99;
            } else {
                (*team).MissionList[(0) as usize].Mission = mission;
                (*team).MissionList[(0) as usize].Data.Value = argument;
            }
            (*team).House = (*(*house).Class).House;
            if !(another).is_null() {
                (*team).ClassCount.postfix_inc();
                (*team).Members[(1) as usize].Class = another;
                (*team).Members[(1) as usize].Quantity = 1;
            }
            let mut ok: bool = (unsafe { Do_Reinforcements_19((team).cast_const()) });
            if !(ok) {
                {
                    let __p = team;
                    if !__p.is_null() {
                        DestructibleUnsafe::destroy(__p);
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
            return (ok);
        }
    }
    return (false);
}
pub unsafe fn Create_Air_Reinforcement_24(
    mut house: *mut HouseClass,
    mut air: AircraftType,
    mut number: i32,
    mut mission: MissionType,
    mut tarcom: u32,
    mut navcom: u32,
    mut passenger: InfantryType,
) -> i32 {
    assert!(!((house).is_null()));
    assert!(((air as u32) < (AircraftType_AIRCRAFT_COUNT as u32)));
    assert!(((number) != (0)));
    assert!(((mission as u32) < (MissionType_MISSION_COUNT as u32)));
    let mut type_: *const TechnoTypeClass =
        (unsafe { AircraftTypeClass::As_Reference(air) }).cast_const();
    if ((passenger as i32) == (InfantryType_INFANTRY_TANYA as i32))
        && (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTanyaDead_12))
    {
        number = 0;
    }
    let mut sub: i32 = 0_i32;
    sub = 0;
    'loop_: while ((sub) < (number)) {
        'for_body: {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_11)).postfix_inc();
            let mut obj: *mut TechnoClass =
                (unsafe { TechnoTypeClass::Create_One_Of(&raw const (*type_), house) });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_11)).postfix_dec();
            if !(!(obj).is_null()) {
                return (sub);
            }
            (*obj).IsALoaner = (true as u32);
            let mut source: SourceType = (*house).Control.Edge;
            'switch: {
                match { (source as i32) } {
                    __v if __v == (SourceType_SOURCE_NORTH as i32)
                        || __v == (SourceType_SOURCE_EAST as i32)
                        || __v == (SourceType_SOURCE_SOUTH as i32)
                        || __v == (SourceType_SOURCE_WEST as i32) =>
                    {
                        break 'switch;
                    }
                    _ => {
                        source = SourceType_SOURCE_NORTH;
                        break 'switch;
                    }
                }
            };
            let mut newcell: i16 = (unsafe {
                MapClass::Calculated_Cell_2(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_8)),
                    source,
                    -1_i32,
                    -1_i32,
                    SpeedType_SPEED_WINGED,
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_11)).postfix_inc();
            let mut placed: i32 = ((unsafe {
                TechnoClass::Unlimbo(
                    &raw mut (*obj),
                    (unsafe { Cell_Coord_5(newcell) }),
                    DirType_DIR_N,
                )
            }) as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_11)).postfix_dec();
            if (placed != 0) {
                (unsafe { TechnoClass::Assign_Mission(&raw mut (*obj), mission) });
                if ((navcom) != (0_u32)) {
                    (unsafe { TechnoClass::Assign_Destination(&raw mut (*obj), navcom) });
                }
                if ((tarcom) != (0_u32)) {
                    (unsafe { TechnoClass::Assign_Target(&raw mut (*obj), tarcom) });
                }
                if (((unsafe { ObjectClass::What_Am_I(&raw const (*obj)) }) as i32)
                    == (RTTIType_RTTI_AIRCRAFT as i32))
                {
                    let mut aircraft: *mut AircraftClass = (obj as *mut AircraftClass);
                    if ((passenger as i32) != (InfantryType_INFANTRY_NONE as i32)) {
                        (*aircraft).Passenger = passenger;
                    }
                }
                (unsafe { TechnoClass::Commence(&raw mut (*obj)) });
            } else {
                {
                    let __p = obj;
                    if !__p.is_null() {
                        DestructibleUnsafe::destroy(__p);
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                sub.postfix_dec();
                return (sub);
            }
        }
        sub.postfix_inc();
    }
    return (sub);
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const AdjacentCell_6);
}
