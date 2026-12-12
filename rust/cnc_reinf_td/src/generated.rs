use std::ffi::{c_char};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type HousesType = c_char;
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
pub const RTTIType_RTTI_INFANTRY: RTTIType = 1;
pub const RTTIType_RTTI_INFANTRYTYPE: RTTIType = 2;
pub const RTTIType_RTTI_UNIT: RTTIType = 3;
pub const RTTIType_RTTI_UNITTYPE: RTTIType = 4;
pub const RTTIType_RTTI_AIRCRAFT: RTTIType = 5;
pub const RTTIType_RTTI_AIRCRAFTTYPE: RTTIType = 6;
pub const RTTIType_RTTI_BUILDING: RTTIType = 7;
pub const RTTIType_RTTI_BUILDINGTYPE: RTTIType = 8;
pub type MissionType = c_char;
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
pub type TeamMissionType = c_char;
pub const TeamMissionType_TMISSION_NONE: TeamMissionType = -1;
pub const TeamMissionType_TMISSION_ATTACKBASE: TeamMissionType = 0;
pub const TeamMissionType_TMISSION_ATTACKUNITS: TeamMissionType = 1;
pub const TeamMissionType_TMISSION_ATTACKCIVILIANS: TeamMissionType = 2;
pub const TeamMissionType_TMISSION_RAMPAGE: TeamMissionType = 3;
pub const TeamMissionType_TMISSION_DEFENDBASE: TeamMissionType = 4;
pub const TeamMissionType_TMISSION_MOVE: TeamMissionType = 5;
pub const TeamMissionType_TMISSION_MOVECELL: TeamMissionType = 6;
pub const TeamMissionType_TMISSION_RETREAT: TeamMissionType = 7;
pub const TeamMissionType_TMISSION_GUARD: TeamMissionType = 8;
pub const TeamMissionType_TMISSION_LOOP: TeamMissionType = 9;
pub const TeamMissionType_TMISSION_ATTACKTARCOM: TeamMissionType = 10;
pub const TeamMissionType_TMISSION_UNLOAD: TeamMissionType = 11;
pub const TeamMissionType_TMISSION_COUNT: TeamMissionType = 12;
pub const TeamMissionType_TMISSION_FIRST: TeamMissionType = 0;
pub type SourceType = c_char;
pub const SourceType_SOURCE_NONE: SourceType = -1;
pub const SourceType_SOURCE_NORTH: SourceType = 0;
pub const SourceType_SOURCE_EAST: SourceType = 1;
pub const SourceType_SOURCE_SOUTH: SourceType = 2;
pub const SourceType_SOURCE_WEST: SourceType = 3;
pub const SourceType_SOURCE_SHIPPING: SourceType = 4;
pub const SourceType_SOURCE_BEACH: SourceType = 5;
pub const SourceType_SOURCE_AIR: SourceType = 6;
pub const SourceType_SOURCE_VISIBLE: SourceType = 7;
pub const SourceType_SOURCE_ENEMYBASE: SourceType = 8;
pub const SourceType_SOURCE_HOMEBASE: SourceType = 9;
pub const SourceType_SOURCE_OCEAN: SourceType = 10;
pub const SourceType_SOURCE_COUNT: SourceType = 11;
pub type FacingType = c_char;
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
pub type SpeedType = c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type AircraftType = c_char;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_A10: AircraftType = 1;
pub const AircraftType_AIRCRAFT_HELICOPTER: AircraftType = 2;
pub const AircraftType_AIRCRAFT_CARGO: AircraftType = 3;
pub const AircraftType_AIRCRAFT_ORCA: AircraftType = 4;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 5;
pub type InfantryType = c_char;
pub const InfantryType_INFANTRY_NONE: InfantryType = -1;
pub const InfantryType_INFANTRY_E1: InfantryType = 0;
pub const InfantryType_INFANTRY_E2: InfantryType = 1;
pub const InfantryType_INFANTRY_E3: InfantryType = 2;
pub const InfantryType_INFANTRY_E4: InfantryType = 3;
pub const InfantryType_INFANTRY_E5: InfantryType = 4;
pub const InfantryType_INFANTRY_TANYA: InfantryType = 5;
pub const InfantryType_INFANTRY_COUNT: InfantryType = 6;
pub type StructType = c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_AIRSTRIP: StructType = 11;
pub const StructType_STRUCT_COUNT: StructType = 66;
pub type UnitType = c_char;
pub const UnitType_UNIT_NONE: UnitType = -1;
pub const UnitType_UNIT_HTANK: UnitType = 0;
pub const UnitType_UNIT_HOVER: UnitType = 13;
pub const UnitType_UNIT_GUNBOAT: UnitType = 15;
pub const UnitType_UNIT_COUNT: UnitType = 23;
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AdjacentCell_6_SyncCell<T>(T);
impl<T> std::ops::Deref for AdjacentCell_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AdjacentCell_6_SyncCell<T> {}
unsafe impl<T> Send for AdjacentCell_6_SyncCell<T> {}

unsafe fn __static_init_AdjacentCell_6() -> AdjacentCell_6_SyncCell<[i16; 8]> {
    AdjacentCell_6_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static AdjacentCell_6: std::sync::OnceLock<AdjacentCell_6_SyncCell<[i16; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_6_get() -> &'static [i16; 8] {
    &AdjacentCell_6.get_or_init(|| unsafe { __static_init_AdjacentCell_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AdjacentCell_6_get_mut() -> &'static mut [i16; 8] {
    let cell = AdjacentCell_6.get_or_init(|| unsafe { __static_init_AdjacentCell_6() });
    &mut (*(cell as *const AdjacentCell_6_SyncCell<[i16; 8]> as *mut AdjacentCell_6_SyncCell<[i16; 8]>)).0
}
pub unsafe fn XY_Cell_7(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
pub unsafe fn Coord_Cell_8(mut coord: u32) -> i16 {
    let mut xcell: i32 = ((((((coord) & (65535_u32)) as u16) as i32) >> (8)) & (127));
    let mut ycell: i32 = ((((((coord) >> (16)) as u16) as i32) >> (8)) & (127));
    return (((xcell) | ((ycell) << (7))) as i16);
}
pub unsafe fn Coord_X_9(mut coord: u32) -> i32 {
    return ((((coord) & (65535_u32)) as i16) as i32);
}
pub unsafe fn Coord_Y_10(mut coord: u32) -> i32 {
    return ((((coord) >> (16)) as i16) as i32);
}
pub unsafe fn Cell_To_Lepton_11(mut cell: i32) -> i32 {
    return ((cell) << (8));
}
pub unsafe fn Build_Target_12(mut kind: i32, mut value: i32) -> u32 {
    return ((((kind as u32) << (12)) | (value as u32)) as u32);
}
pub unsafe fn As_Target_13(mut cell: i16) -> u32 {
    return (unsafe { Build_Target_12(1, ((cell as u16) as i32)) });
}
pub unsafe fn Adjacent_Cell_14(mut cell: i16, mut dir: FacingType) -> i16 {
    return (((cell as i32)
        + ((*AdjacentCell_6_get_mut())
            [((dir as i32) & (7)) as usize] as i32)) as i16);
}
#[repr(C)]
#[derive(Clone)]
pub struct TechnoTypeClass {
    pub MaxPassengersValue: i32,
    pub Speed: SpeedType,
    pub IsTransporter: u32,
    pub TypeRTTI: RTTIType,
}
impl TechnoTypeClass {
    pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        return (*this).MaxPassengersValue;
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).TypeRTTI;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitTypeClass {
    pub MaxPassengersValue: i32,
    pub Speed: SpeedType,
    pub IsTransporter: u32,
    pub TypeRTTI: RTTIType,
    pub Type: UnitType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftTypeClass {
    pub MaxPassengersValue: i32,
    pub Speed: SpeedType,
    pub IsTransporter: u32,
    pub TypeRTTI: RTTIType,
    pub Type: AircraftType,
    pub MaxSpeed: i32,
    pub IsFixedWing: u32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ControlStub {
    pub Edge: SourceType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
    pub Edge: SourceType,
    pub Control: ControlStub,
}
#[repr(C)]
#[derive(Clone)]
pub struct ObjectClass {
    pub Next: *mut ObjectClass,
    pub Strength: i32,
    pub RTTI: RTTIType,
    pub Coord: u32,
}
impl ObjectClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).RTTI;
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TechnoClass {
    pub Next: *mut ObjectClass,
    pub Strength: i32,
    pub RTTI: RTTIType,
    pub Coord: u32,
    pub IsALoaner: u32,
    pub IsLocked: u32,
    pub House: *mut HouseClass,
    pub TypePtr: *const TechnoTypeClass,
}
impl TechnoClass {
    pub unsafe fn Techno_Type_Class(this: *const Self) -> *const TechnoTypeClass {
        return (*this).TypePtr;
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct FootClass {
    pub Next: *mut ObjectClass,
    pub Strength: i32,
    pub RTTI: RTTIType,
    pub Coord: u32,
    pub IsALoaner: u32,
    pub IsLocked: u32,
    pub House: *mut HouseClass,
    pub TypePtr: *const TechnoTypeClass,
    pub IsInitiated: u32,
}
#[repr(C)]
#[derive(Clone)]
pub struct UnitClass {
    pub Next: *mut ObjectClass,
    pub Strength: i32,
    pub RTTI: RTTIType,
    pub Coord: u32,
    pub IsALoaner: u32,
    pub IsLocked: u32,
    pub House: *mut HouseClass,
    pub TypePtr: *const TechnoTypeClass,
    pub IsInitiated: u32,
    pub Class: *const UnitTypeClass,
}
impl UnitClass {
    pub unsafe fn to_UnitType(this: *const Self) -> UnitType {
        return (*(*this).Class).Type;
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct AircraftClass {
    pub Next: *mut ObjectClass,
    pub Strength: i32,
    pub RTTI: RTTIType,
    pub Coord: u32,
    pub IsALoaner: u32,
    pub IsLocked: u32,
    pub House: *mut HouseClass,
    pub TypePtr: *const TechnoTypeClass,
    pub IsInitiated: u32,
    pub Class: *const AircraftTypeClass,
    pub Passenger: InfantryType,
    pub IsOwnedByPlayer: u32,
}
impl AircraftClass {
    pub unsafe fn to_AircraftType(this: *const Self) -> AircraftType {
        return (*(*this).Class).Type;
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct BuildingClass {
    pub Next: *mut ObjectClass,
    pub Strength: i32,
    pub RTTI: RTTIType,
    pub Coord: u32,
    pub IsALoaner: u32,
    pub IsLocked: u32,
    pub House: *mut HouseClass,
    pub TypePtr: *const TechnoTypeClass,
}
#[repr(C)]
#[derive(Clone)]
pub struct InfantryClass {
    pub Next: *mut ObjectClass,
    pub Strength: i32,
    pub RTTI: RTTIType,
    pub Coord: u32,
    pub IsALoaner: u32,
    pub IsLocked: u32,
    pub House: *mut HouseClass,
    pub TypePtr: *const TechnoTypeClass,
    pub IsInitiated: u32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamMissionClass {
    pub Mission: TeamMissionType,
    pub Argument: i32,
}
impl Default for TeamMissionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamMissionClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TeamTypeClass {
    pub IniName: [c_char; 16],
    pub IsReinforcable: u32,
    pub IsTransient: u32,
    pub House: HousesType,
    pub Origin: i32,
    pub MissionCount: i32,
    pub MissionList: [TeamMissionClass; 20],
    pub ClassCount: i32,
    pub Class: [*const TechnoTypeClass; 5],
    pub DesiredNum: [i32; 5],
}
#[repr(C)]
#[derive(Clone)]
pub struct TeamClass {}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for CellClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CellClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass {
    pub MapCellX: i32,
    pub MapCellY: i32,
    pub MapCellWidth: i32,
    pub MapCellHeight: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
pub struct AircraftList {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SpecialStub {
    pub ModernBalance: u32,
}
pub type GameType = u8;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_IPX: GameType = 1;
pub const GameType_GAME_SERIAL: GameType = 2;
pub const GameType_GAME_MODEM: GameType = 3;
pub const GameType_GAME_COUNT: GameType = 4;
pub unsafe fn Do_Reinforcements_23(mut teamtype: *mut TeamTypeClass) -> bool {
    if (!(!(teamtype).is_null())) || (!((*teamtype).ClassCount != 0)) {
        return (false);
    }
    let mut team: *mut TeamClass = std::ptr::null_mut();
    if ((*teamtype).MissionCount != 0) {
        team = {
            let mut __p: *mut TeamClass = Box::leak(Box::new(std::mem::zeroed()));
            TeamClass::construct(
                __p,
                (teamtype).cast_const(),
                (unsafe { HouseClass::As_Pointer((*teamtype).House) }),
            );
            __p
        };
        if !(!(team).is_null()) {
            return (false);
        }
        (unsafe { TeamClass::Force_Active(&raw mut (*team)) });
    }
    let mut okvoice: bool = true;
    let mut airtransport: bool = false;
    let mut watertransport: bool = false;
    let mut onlytransport: bool = true;
    let mut hastransport: bool = false;
    let mut index: i32 = 0_i32;
    index = 0;
    'loop_: while ((index) < ((*teamtype).ClassCount)) {
        'for_body: {
            if ((*(*teamtype).Class[(index) as usize]).IsTransporter != 0)
                || (((unsafe {
                    TechnoTypeClass::What_Am_I(&raw const (*(*teamtype).Class[(index) as usize]))
                }) as i32)
                    == (RTTIType_RTTI_AIRCRAFTTYPE as i32))
            {
                hastransport = true;
                if (((unsafe {
                    TechnoTypeClass::What_Am_I(&raw const (*(*teamtype).Class[(index) as usize]))
                }) as i32)
                    == (RTTIType_RTTI_AIRCRAFTTYPE as i32))
                {
                    airtransport = true;
                } else {
                    watertransport = (((*((*teamtype).Class[(index) as usize]
                        as *const UnitTypeClass))
                        .Type as i32)
                        == (UnitType_UNIT_HOVER as i32));
                }
            } else {
                onlytransport = false;
            }
        }
        index.postfix_inc();
    }
    let mut source: SourceType = SourceType_SOURCE_NONE;
    if airtransport {
        source = SourceType_SOURCE_AIR;
    } else {
        if watertransport {
            source = SourceType_SOURCE_BEACH;
        } else {
            if (((unsafe {
                TechnoTypeClass::What_Am_I(&raw const (*(*teamtype).Class[(0) as usize]))
            }) as i32)
                == (RTTIType_RTTI_UNITTYPE as i32))
                && (((*((*teamtype).Class[(0) as usize] as *const UnitTypeClass)).Type as i32)
                    == (UnitType_UNIT_GUNBOAT as i32))
            {
                source = SourceType_SOURCE_SHIPPING;
            } else {
                source = (*(unsafe { HouseClass::As_Pointer((*teamtype).House) })).Edge;
            }
        }
    }
    if ((source as i32) == (SourceType_SOURCE_NONE as i32)) {
        if !(team).is_null() {
            { crate::rec_delete_team(team); }
        }
        return (false);
    }
    let mut transport: *mut TechnoClass = std::ptr::null_mut();
    let mut object: *mut TechnoClass = std::ptr::null_mut();
    index = 0;
    'loop_: while ((index) < ((*teamtype).ClassCount)) {
        'for_body: {
            let mut tclass: *const TechnoTypeClass = (*teamtype).Class[(index) as usize];
            {
                let mut sub: i32 = 0;
                'loop__2: while ((sub) < ((*teamtype).DesiredNum[(index) as usize])) {
                    'for_body_2: {
                        crate::scenario_init_inc();
                        let mut temp: *mut FootClass = ((unsafe {
                            TechnoTypeClass::Create_One_Of(
                                &raw const (*tclass),
                                (unsafe { HouseClass::As_Pointer((*teamtype).House) }),
                            )
                        })
                            as *mut FootClass);
                        crate::scenario_init_dec();
                        if !(temp).is_null() {
                            if (!(team).is_null())
                                && ((((unsafe { ObjectClass::What_Am_I((&raw const (*temp)) as *const ObjectClass) })
                                    as i32)
                                    != (RTTIType_RTTI_UNIT as i32))
                                    || (((unsafe {
                                        UnitClass::to_UnitType(
                                            &raw const (*(temp as *mut UnitClass)),
                                        )
                                    }) as i32)
                                        != (UnitType_UNIT_HOVER as i32)))
                            {
                                crate::scenario_init_inc();
                                (unsafe { TeamClass::Add(&raw mut (*team), temp) });
                                crate::scenario_init_dec();
                            }
                            if ((*tclass).IsTransporter != 0)
                                && ((!(airtransport))
                                    || (((unsafe {
                                        TechnoTypeClass::What_Am_I(&raw const (*tclass))
                                    }) as i32)
                                        == (RTTIType_RTTI_AIRCRAFTTYPE as i32)))
                            {
                                if (!(onlytransport))
                                    && (((unsafe { ObjectClass::What_Am_I((&raw const (*temp)) as *const ObjectClass) })
                                        as i32)
                                        != (RTTIType_RTTI_UNIT as i32))
                                {
                                    (*temp).IsALoaner = (true as u32);
                                }
                                (*temp).Next = transport as *mut ObjectClass;
                                transport = temp as *mut TechnoClass;
                            } else {
                                if (((unsafe { ObjectClass::What_Am_I((&raw const (*temp)) as *const ObjectClass) })
                                    as i32)
                                    == (RTTIType_RTTI_AIRCRAFT as i32))
                                    && (((unsafe {
                                        AircraftClass::to_AircraftType(
                                            &raw const (*(temp as *mut AircraftClass)),
                                        )
                                    }) as i32)
                                        == (AircraftType_AIRCRAFT_A10 as i32))
                                {
                                    (*temp).IsALoaner = (true as u32);
                                }
                                (*temp).Next = object as *mut ObjectClass;
                                object = temp as *mut TechnoClass;
                            }
                        }
                    }
                    sub.postfix_inc();
                }
            }
        }
        index.postfix_inc();
    }
    if (!(!(object).is_null())) && (!(!(transport).is_null())) {
        if !(team).is_null() {
            { crate::rec_delete_team(team); }
        }
        return (false);
    }
    if !(transport).is_null() {
        if !(object).is_null() {
            if (((unsafe { ObjectClass::What_Am_I((&raw const (*transport)) as *const ObjectClass) }) as i32)
                == (RTTIType_RTTI_AIRCRAFT as i32))
                && (((unsafe {
                    AircraftClass::to_AircraftType(&raw const (*(transport as *mut AircraftClass)))
                }) as i32)
                    == (AircraftType_AIRCRAFT_CARGO as i32))
            {
                okvoice = false;
            }
            (unsafe { TechnoClass::Attach((&raw mut (*transport)) as *mut TechnoClass, (object as *mut FootClass)) });
        }
        object = transport;
    }
    let mut placed: bool = false;
    let mut cell: i16 = 0_i16;
    let mut eface: FacingType = (0 as c_char);
    'switch: {
        match { (source as i32) } {
            __v if __v == (SourceType_SOURCE_SHIPPING as i32) => {
                cell = (unsafe {
                    MapClass::Calculated_Cell(
                        &raw mut (*crate::map_ptr()),
                        source,
                        (*teamtype).House,
                    )
                });
                (*object).IsALoaner = (true as u32);
                if (unsafe {
                    TechnoClass::Unlimbo((&raw mut (*object)) as *mut TechnoClass,
                        (unsafe { Cell_Coord_5(cell) }),
                        DirType_DIR_W,
                    )
                }) {
                    (unsafe {
                        TechnoClass::Assign_Mission((&raw mut (*object)) as *mut TechnoClass, MissionType_MISSION_GUARD)
                    });
                    (unsafe {
                        let _target: u32 = (unsafe {
                            As_Target_13(
                                (unsafe {
                                    XY_Cell_7(
                                        (((*crate::map_ptr())
                                        .MapCellX)
                                            - (1)),
                                        (unsafe {
                                            Cell_Y_3((unsafe { Coord_Cell_8((*object).Coord) }))
                                        }),
                                    )
                                }),
                            )
                        });
                        TechnoClass::Assign_Destination((&raw mut (*object)) as *mut TechnoClass, _target)
                    });
                } else {
                    if !(team).is_null() {
                        { crate::rec_delete_team(team); }
                    }
                    { crate::rec_delete_techno(object); }
                    return (false);
                }
                break 'switch;
            }
            __v if __v == (SourceType_SOURCE_NORTH as i32)
                || __v == (SourceType_SOURCE_SOUTH as i32)
                || __v == (SourceType_SOURCE_EAST as i32)
                || __v == (SourceType_SOURCE_WEST as i32) =>
            {
                {
                    eface = (((source as i32) << (1)) as FacingType);
                    if airtransport {
                        crate::scenario_init_inc();
                    }
                    cell = (unsafe {
                        MapClass::Calculated_Cell(
                            &raw mut (*crate::map_ptr()),
                            source,
                            (*teamtype).House,
                        )
                    });
                    if airtransport {
                        crate::scenario_init_dec();
                    }
                    let mut newcell: i16 = cell;
                    let mut o: *mut FootClass = ((*object).Next as *mut FootClass);
                    (*object).Next = std::ptr::null_mut();
                    let mut ok: bool = true;
                    'loop_: while ((newcell as i32) > (0)) && (!(object).is_null()) {
                        let mut desiredfacing: DirType = (unsafe { Facing_Dir_1(eface) });
                        if (((unsafe { ObjectClass::What_Am_I((&raw const (*object)) as *const ObjectClass) }) as i32)
                            == (RTTIType_RTTI_AIRCRAFT as i32))
                        {
                            desiredfacing =
                                (unsafe { crate::rec_random_pick(DirType_DIR_N, DirType_DIR_MAX) });
                        }
                        if (ok)
                            && (unsafe {
                                TechnoClass::Unlimbo((&raw mut (*object)) as *mut TechnoClass,
                                    (unsafe { Cell_Coord_5(newcell) }),
                                    desiredfacing,
                                )
                            })
                        {
                            if (((unsafe { ObjectClass::What_Am_I((&raw const (*object)) as *const ObjectClass) }) as i32)
                                == (RTTIType_RTTI_AIRCRAFT as i32))
                            {
                                ok = false;
                            } else {
                                if !(team).is_null() {
                                    (unsafe {
                                        TechnoClass::Assign_Mission((&raw mut (*object)) as *mut TechnoClass,
                                            MissionType_MISSION_GUARD,
                                        )
                                    });
                                } else {
                                    (unsafe {
                                        TechnoClass::Assign_Mission((&raw mut (*object)) as *mut TechnoClass,
                                            MissionType_MISSION_MOVE,
                                        )
                                    });
                                    (unsafe {
                                        TechnoClass::Assign_Destination((&raw mut (*object)) as *mut TechnoClass,
                                            ((unsafe { Adjacent_Cell_14(newcell, eface) }) as u32),
                                        )
                                    });
                                }
                                (unsafe { TechnoClass::Commence((&raw mut (*object)) as *mut TechnoClass) });
                            }
                        } else {
                            ok = true;
                            let mut adj: FacingType = (0 as c_char);
                            adj = FacingType_FACING_N;
                            'loop__3: while ((adj as i32) < (FacingType_FACING_COUNT as i32)) {
                                'for_body: {
                                    let mut trycell: i16 =
                                        (unsafe { Adjacent_Cell_14(newcell, adj) });
                                    if (!(unsafe {
                                        MapClass::In_Radar(
                                            &raw const (*crate::map_ptr()),
                                            trycell,
                                        )
                                    })) && (((unsafe {
                                        TechnoClass::Can_Enter_Cell((&raw mut (*object)) as *mut TechnoClass,
                                            trycell,
                                            adj,
                                        )
                                    }) as i32)
                                        == (MoveType_MOVE_OK as i32))
                                    {
                                        newcell = trycell;
                                        break 'loop__3;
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
                            newcell = (-1_i32 as i16);
                        }
                        object = o as *mut TechnoClass;
                        if !(object).is_null() {
                            o = ((*object).Next as *mut FootClass);
                            (*object).Next = std::ptr::null_mut();
                        }
                    }
                    if !(o).is_null() {
                        'loop_: while !(o).is_null() {
                            let mut old: *mut FootClass = o;
                            o = ((*o).Next as *mut FootClass);
                            (*old).Next = std::ptr::null_mut();
                            { crate::rec_delete_foot(old); }
                        }
                    }
                }
                break 'switch;
            }
            __v if __v == (SourceType_SOURCE_AIR as i32) => {
                {
                    let mut thisone: *mut AircraftClass = (object as *mut AircraftClass);
                    let mut target: u32 = (0_u32);
                    'loop_: while !(thisone).is_null() {
                        let mut next: *mut AircraftClass = ((*thisone).Next as *mut AircraftClass);
                        let mut newcoord: u32 = 0_u32;
                        let mut reinforcement_delay: i32 = -1_i32;
                        crate::scenario_init_inc();
                        newcoord = (unsafe {
                            Cell_Coord_5(
                                (unsafe {
                                    let _source: SourceType =
                                        (*(unsafe { HouseClass::As_Pointer((*teamtype).House) }))
                                            .Edge;
                                    let _house: HousesType = (*teamtype).House;
                                    MapClass::Calculated_Cell(
                                        &raw mut (*crate::map_ptr()),
                                        _source,
                                        _house,
                                    )
                                }),
                            )
                        });
                        crate::scenario_init_dec();
                        if (((unsafe { AircraftClass::to_AircraftType(&raw const (*thisone)) })
                            as i32)
                            == (AircraftType_AIRCRAFT_CARGO as i32))
                        {
                            let mut building: *const BuildingClass = (unsafe {
                                AircraftClass::Find_Docking_Bay(
                                    &raw const (*(thisone).cast_const()),
                                    StructType_STRUCT_AIRSTRIP,
                                    false,
                                )
                            });
                            if !(building).is_null() {
                                let mut docking_coord: u32 = (unsafe {
                                    BuildingClass::Docking_Coord(&raw const (*building))
                                });
                                let border_x: i32 = ((unsafe {
                                    Cell_To_Lepton_11(
                                        (((*crate::map_ptr())
                                        .MapCellX)
                                            + ((*crate::map_ptr())
                                            .MapCellWidth)),
                                    )
                                }) | (128));
                                if ((*crate::special_ptr())
                                    .ModernBalance
                                    != 0)
                                {
                                    let speed: i32 = (*(unsafe {
                                        AircraftTypeClass::As_Reference(AircraftType_AIRCRAFT_CARGO)
                                    }))
                                    .MaxSpeed;
                                    let mut spawn_x: i32 = ((unsafe { Coord_X_9(docking_coord) })
                                        + ((((speed) * (1000)) * (75)) / ((45) * (10))));
                                    if ((spawn_x) > (border_x)) {
                                        reinforcement_delay = (((spawn_x) - (border_x)) / (speed));
                                        spawn_x = border_x;
                                    }
                                    newcoord = (unsafe {
                                        XY_Coord_4(spawn_x, (unsafe { Coord_Y_10(docking_coord) }))
                                    });
                                } else {
                                    newcoord = (unsafe {
                                        XY_Coord_4(border_x, (unsafe { Coord_Y_10(docking_coord) }))
                                    });
                                }
                                if ((*teamtype).MissionCount != 0) {
                                    (*teamtype).MissionList[(0) as usize].Argument = ((unsafe {
                                        BuildingClass::As_Target(&raw const (*building))
                                    })
                                        as i32);
                                }
                            }
                        }
                        (*thisone).Next = std::ptr::null_mut();
                        crate::scenario_init_inc();
                        placed = (unsafe {
                            TechnoClass::Unlimbo((&raw mut (*thisone)) as *mut TechnoClass, newcoord, DirType_DIR_W)
                        });
                        if ((*crate::special_ptr())
                            .ModernBalance
                            != 0)
                            && ((reinforcement_delay) >= (0))
                        {
                            (unsafe {
                                AircraftClass::Set_Reinforcement_Delay(
                                    &raw mut (*thisone),
                                    reinforcement_delay,
                                )
                            });
                        }
                        crate::scenario_init_dec();
                        if placed {
                            if !(!(team).is_null()) {
                                if ((*(*thisone).Class).IsFixedWing != 0) {
                                    (unsafe {
                                        TechnoClass::Assign_Mission((&raw mut (*thisone)) as *mut TechnoClass,
                                            MissionType_MISSION_HUNT,
                                        )
                                    });
                                    if (((unsafe {
                                        AircraftClass::to_AircraftType(&raw const (*thisone))
                                    }) as i32)
                                        == (AircraftType_AIRCRAFT_A10 as i32))
                                    {
                                        if ((target) == (0_u32)) {
                                            target = (unsafe {
                                                AircraftClass::Greatest_Threat(
                                                    &raw mut (*thisone),
                                                    0,
                                                )
                                            });
                                        }
                                        (unsafe {
                                            TechnoClass::Assign_Target((&raw mut (*thisone)) as *mut TechnoClass, target)
                                        });
                                    }
                                } else {
                                    if ((*(*thisone).Class).IsTransporter != 0)
                                        && (unsafe {
                                            AircraftClass::Is_Something_Attached(
                                                &raw const (*(thisone).cast_const()),
                                            )
                                        })
                                    {
                                        (unsafe {
                                            TechnoClass::Assign_Mission((&raw mut (*thisone)) as *mut TechnoClass,
                                                MissionType_MISSION_UNLOAD,
                                            )
                                        });
                                    } else {
                                        (unsafe {
                                            TechnoClass::Assign_Mission((&raw mut (*thisone)) as *mut TechnoClass,
                                                MissionType_MISSION_MOVE,
                                            )
                                        });
                                    }
                                    (unsafe {
                                        TechnoClass::Assign_Destination((&raw mut (*thisone)) as *mut TechnoClass,
                                            (unsafe {
                                                As_Target_13(
                                                    (unsafe {
                                                        MapClass :: Calculated_Cell ( &raw mut (*crate::map_ptr()) , source , ( * teamtype ) . House , )
                                                    }),
                                                )
                                            }),
                                        )
                                    });
                                }
                                (unsafe { TechnoClass::Commence((&raw mut (*thisone)) as *mut TechnoClass) });
                            }
                        } else {
                            { crate::rec_delete_techno(thisone as *mut TechnoClass); }
                        }
                        thisone = next;
                    }
                    if (!(placed)) && (!(team).is_null()) {
                        { crate::rec_delete_team(team); }
                    }
                    if (((crate::rec_game_to_play()) as i32)
                        == (GameType_GAME_NORMAL as i32))
                        && (!(placed))
                    {
                        return (false);
                    }
                }
                break 'switch;
            }
            __v if __v == (SourceType_SOURCE_OCEAN as i32)
                || __v == (SourceType_SOURCE_BEACH as i32) =>
            {
                cell = (unsafe {
                    MapClass::Calculated_Cell(
                        &raw mut (*crate::map_ptr()),
                        SourceType_SOURCE_BEACH,
                        (*teamtype).House,
                    )
                });
                if (cell != 0) {
                    let mut edge: i16 = (unsafe {
                        XY_Cell_7(
                            (unsafe { Cell_X_2(cell) }),
                            (((*crate::map_ptr()).MapCellY)
                                + ((*crate::map_ptr())
                                    .MapCellHeight)),
                        )
                    });
                    placed = (unsafe {
                        TechnoClass::Unlimbo((&raw mut (*object)) as *mut TechnoClass,
                            (unsafe { Cell_Coord_5(edge) }),
                            DirType_DIR_N,
                        )
                    });
                    if placed {
                        if !(!(team).is_null()) {
                            (*object).IsLocked = (false as u32);
                            (unsafe {
                                TechnoClass::Assign_Mission((&raw mut (*object)) as *mut TechnoClass,
                                    MissionType_MISSION_UNLOAD,
                                )
                            });
                            (unsafe { TechnoClass::Commence((&raw mut (*object)) as *mut TechnoClass) });
                            (unsafe {
                                TechnoClass::Assign_Destination((&raw mut (*object)) as *mut TechnoClass,
                                    (unsafe { As_Target_13(cell) }),
                                )
                            });
                        }
                    } else {
                        if !(team).is_null() {
                            { crate::rec_delete_team(team); }
                        }
                        { crate::rec_delete_techno(object); }
                        return (false);
                    }
                }
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    if (okvoice)
        && (((*teamtype).House as i32)
            == ((*(*crate::rec_player_ptr()).Class).House
                as i32))
    {
        (unsafe {
            crate::rec_speak(
                12,
                std::ptr::null_mut(),
                if (cell != 0) {
                    (unsafe { Cell_Coord_5(cell) })
                } else {
                    0_u32
                },
            )
        });
    }
    return (true);
}
pub unsafe fn Create_Special_Reinforcement_26(
    mut house: *mut HouseClass,
    mut type_: *const TechnoTypeClass,
    mut another: *const TechnoTypeClass,
    mut mission: TeamMissionType,
    mut argument: i32,
) -> bool {
    if (!(house).is_null()) && (!(type_).is_null()) {
        let mut team: *mut TeamTypeClass = {
            let mut __p: *mut TeamTypeClass = Box::leak(Box::new(std::mem::zeroed()));
            TeamTypeClass::construct(__p);
            __p
        };
        if !(team).is_null() {
            if (!(!(another).is_null()))
                && ((((unsafe { TechnoTypeClass::What_Am_I(&raw const (*type_)) }) as i32)
                    == (RTTIType_RTTI_UNITTYPE as i32))
                    || (((unsafe { TechnoTypeClass::What_Am_I(&raw const (*type_)) }) as i32)
                        == (RTTIType_RTTI_INFANTRYTYPE as i32)))
            {
                if (((*house).Edge as i32) == (SourceType_SOURCE_SOUTH as i32)) {
                    let mut found: bool = false;
                    {
                        let mut index: i32 =
                            (*crate::map_ptr()).MapCellX;
                        'loop_: while ((index)
                            < ((((*crate::map_ptr())
                                .MapCellX)
                                + ((*crate::map_ptr())
                                    .MapCellWidth))
                                - (1)))
                        {
                            'for_body: {
                                let mut cell: i16 = (unsafe {
                                    XY_Cell_7(
                                        index,
                                        (((*crate::map_ptr())
                                        .MapCellY)
                                            + ((*crate::map_ptr())
                                            .MapCellHeight)),
                                    )
                                });
                                if (unsafe {
                                    CellClass::Is_Generally_Clear(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index(
                                                &raw mut (*crate::map_ptr()),
                                                cell,
                                            )
                                        })),
                                    )
                                }) && (unsafe {
                                    CellClass::Is_Generally_Clear(
                                        &raw mut (*(unsafe {
                                            MapClass::operator_index(
                                                &raw mut (*crate::map_ptr()),
                                                (((cell as i32) - (128)) as i16),
                                            )
                                        })),
                                    )
                                }) {
                                    found = true;
                                    break 'loop_;
                                }
                            }
                            index.postfix_inc();
                        }
                    }
                    if !(found) {
                        mission = TeamMissionType_TMISSION_NONE;
                        another = (unsafe { UnitTypeClass::As_Reference(UnitType_UNIT_HOVER) });
                    }
                }
                if !(!(another).is_null()) {
                    mission = TeamMissionType_TMISSION_MOVECELL;
                    argument = ((unsafe {
                        MapClass::Calculated_Cell(
                            &raw mut (*crate::map_ptr()),
                            SourceType_SOURCE_AIR,
                            (*(*house).Class).House,
                        )
                    }) as i32);
                }
            }
            if (!(!(another).is_null()))
                && ((mission as i32) == (TeamMissionType_TMISSION_NONE as i32))
            {
                mission = TeamMissionType_TMISSION_MOVECELL;
                argument = ((unsafe {
                    MapClass::Calculated_Cell(
                        &raw mut (*crate::map_ptr()),
                        SourceType_SOURCE_AIR,
                        (*(*house).Class).House,
                    )
                }) as i32);
            }
            (unsafe {
                cnc_strcpy(
                    (&mut (*team).IniName[(0) as usize] as *mut c_char),
                    c"TEMP".as_ptr(),
                )
            });
            (*team).IsReinforcable = (false as u32);
            (*team).IsTransient = (true as u32);
            (*team).ClassCount = 1;
            (*team).Class[(0) as usize] = type_;
            (*team).DesiredNum[(0) as usize] = 1;
            (*team).MissionCount = 1;
            if ((mission as i32) == (TeamMissionType_TMISSION_NONE as i32)) {
                if (!(another).is_null())
                    && ((((unsafe { TechnoTypeClass::What_Am_I(&raw const (*another)) }) as i32)
                        != (RTTIType_RTTI_UNITTYPE as i32))
                        || (((*(another as *const UnitTypeClass)).Type as i32)
                            != (UnitType_UNIT_HOVER as i32)))
                {
                    (*team).MissionList[(0) as usize].Mission = TeamMissionType_TMISSION_UNLOAD;
                    (*team).MissionList[(0) as usize].Argument = 27;
                }
            } else {
                (*team).MissionList[(0) as usize].Mission = mission;
                (*team).MissionList[(0) as usize].Argument = argument;
            }
            (*team).House = (*(*house).Class).House;
            if !(another).is_null() {
                (*team).ClassCount.postfix_inc();
                (*team).Class[(1) as usize] = another;
                (*team).DesiredNum[(1) as usize] = 1;
            }
            let mut ok: bool = (unsafe { Do_Reinforcements_23(team) });
            if (!(ok))
                && (((crate::rec_game_to_play()) as i32)
                    == (GameType_GAME_NORMAL as i32))
            {
                { crate::rec_delete_teamtype(team); }
            }
            return (ok);
        }
    }
    return (false);
}
pub unsafe fn Create_Air_Reinforcement_28(
    mut house: *mut HouseClass,
    mut air: AircraftType,
    mut number: i32,
    mut mission: MissionType,
    mut tarcom: u32,
    mut navcom: u32,
) -> i32 {
    let mut type_: *const TechnoTypeClass =
        ((unsafe { AircraftTypeClass::As_Reference(air) }) as *const TechnoTypeClass);
    let mut sub: i32 = 0_i32;
    sub = 0;
    'loop_: while ((sub) < (number)) {
        'for_body: {
            crate::scenario_init_inc();
            let mut obj: *mut TechnoClass =
                (unsafe { TechnoTypeClass::Create_One_Of(&raw const (*type_), house) }) as *mut TechnoClass;
            crate::scenario_init_dec();
            if !(!(obj).is_null()) {
                return (sub);
            }
            (*obj).IsALoaner = (true as u32);
            let mut source: SourceType = (*house).Edge;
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
                MapClass::Calculated_Cell(
                    &raw mut (*crate::map_ptr()),
                    source,
                    (*(*house).Class).House,
                )
            });
            crate::scenario_init_inc();
            let mut placed: i32 = ((unsafe {
                TechnoClass::Unlimbo((&raw mut (*obj)) as *mut TechnoClass,
                    (unsafe { Cell_Coord_5(newcell) }),
                    DirType_DIR_N,
                )
            }) as i32);
            crate::scenario_init_dec();
            if (placed != 0) {
                (unsafe { TechnoClass::Assign_Mission((&raw mut (*obj)) as *mut TechnoClass, mission) });
                if ((navcom) != (0_u32)) {
                    (unsafe { TechnoClass::Assign_Destination((&raw mut (*obj)) as *mut TechnoClass, navcom) });
                }
                if ((tarcom) != (0_u32)) {
                    (unsafe { TechnoClass::Assign_Target((&raw mut (*obj)) as *mut TechnoClass, tarcom) });
                }
                (unsafe { TechnoClass::Commence((&raw mut (*obj)) as *mut TechnoClass) });
            } else {
                { crate::rec_delete_foot(obj as *mut FootClass); }
                sub.postfix_dec();
                return (sub);
            }
        }
        sub.postfix_inc();
    }
    return (sub);
}

impl TechnoTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self, house: *mut HouseClass) -> *mut FootClass {
        crate::rec_create_one_of(house)
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(type_: AircraftType) -> *mut AircraftTypeClass {
        crate::rec_aircraft_type_ptr(type_)
    }
}
impl HouseClass {
    pub unsafe fn Get_Quantity(this: *const Self, type_: StructType) -> i32 {
        crate::rec_get_quantity(type_)
    }
    pub unsafe fn As_Pointer(house: HousesType) -> *mut HouseClass {
        crate::rec_house_as_pointer(house)
    }
}
impl TeamClass {
    pub unsafe fn construct(this: *mut Self, teamtype: *const TeamTypeClass, house: *mut HouseClass) {
        crate::rec_team_construct(teamtype, house)
    }
    pub unsafe fn Force_Active(this: *mut Self) {
        crate::rec_team_force_active()
    }
    pub unsafe fn Add(this: *mut Self, foot: *mut FootClass) -> bool {
        crate::rec_team_add(foot)
    }
}
impl TechnoClass {
    pub unsafe fn Exit_Object(this: *mut Self, techno: *mut TechnoClass) -> i32 {
        crate::rec_exit_object(techno)
    }
    pub unsafe fn Attach(this: *mut Self, foot: *mut FootClass) {
        crate::rec_attach(this, foot)
    }
    pub unsafe fn Assign_Mission(this: *mut Self, mission: MissionType) {
        crate::rec_assign_mission(mission)
    }
    pub unsafe fn Assign_Destination(this: *mut Self, target: u32) {
        crate::rec_assign_destination(target)
    }
    pub unsafe fn Assign_Target(this: *mut Self, target: u32) {
        crate::rec_assign_target(target)
    }
    pub unsafe fn Commence(this: *mut Self) {
        crate::rec_commence()
    }
    pub unsafe fn Unlimbo(this: *mut Self, coord: u32, dir: DirType) -> bool {
        crate::rec_unlimbo(coord, dir)
    }
    pub unsafe fn Can_Enter_Cell(this: *mut Self, cell: i16, facing: FacingType) -> MoveType {
        crate::rec_can_enter_cell(cell)
    }
}
impl CellClass {
    pub unsafe fn Adjacent_Cell(this: *const Self, facing: FacingType) -> *mut CellClass {
        crate::rec_cell_adjacent(this.cast_mut(), facing)
    }
    pub unsafe fn Is_Generally_Clear(this: *mut Self) -> bool {
        crate::rec_cell_generally_clear()
    }
}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, cell: i16) -> *mut CellClass {
        crate::rec_map_cell(cell)
    }
    pub unsafe fn Calculated_Cell(this: *mut Self, source: SourceType, house: HousesType) -> i16 {
        crate::rec_map_calculated_cell(source, house as i32, -99, -99)
    }
    pub unsafe fn In_Radar(this: *const Self, cell: i16) -> bool {
        crate::rec_map_in_radar(cell)
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(type_: UnitType) -> *const TechnoTypeClass {
        crate::rec_unit_type_as_reference(type_) as *const TechnoTypeClass
    }
}
impl AircraftClass {
    pub unsafe fn Find_Docking_Bay(this: *const Self, type_: StructType, keeponly: bool) -> *const BuildingClass {
        crate::rec_find_docking_bay(type_, keeponly)
    }
    pub unsafe fn Is_Something_Attached(this: *const Self) -> bool {
        crate::rec_something_attached()
    }
    pub unsafe fn Greatest_Threat(this: *mut Self, threat: i32) -> u32 {
        crate::rec_greatest_threat(threat)
    }
    pub unsafe fn Set_Reinforcement_Delay(this: *mut Self, delay: i32) {
        crate::rec_set_reinforcement_delay(delay as i64)
    }
}
impl BuildingClass {
    pub unsafe fn Docking_Coord(this: *const Self) -> u32 {
        crate::rec_docking_coord()
    }
    pub unsafe fn As_Target(this: *const Self) -> u32 {
        crate::rec_building_as_target()
    }
}
impl AircraftList {
    pub unsafe fn Count(this: *const Self) -> i32 {
        crate::rec_aircraft_count()
    }
    pub unsafe fn Ptr(this: *const Self, index: i32) -> *mut AircraftClass {
        crate::rec_aircraft_ptr(index)
    }
}
impl TeamTypeClass {
    pub unsafe fn construct(this: *mut Self) {
        // Shipped defaults (TEAMTYPE.CPP:162-179) for the reached fields.
        (&raw mut (*this).IniName).write([0; 16]);
        (&raw mut (*this).IsReinforcable).write(1_u32);
        (&raw mut (*this).IsTransient).write(0_u32);
        (&raw mut (*this).House).write(HousesType_HOUSE_NONE);
        (&raw mut (*this).Origin).write(-1_i32);
        (&raw mut (*this).MissionCount).write(0_i32);
        (&raw mut (*this).ClassCount).write(0_i32);
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *AdjacentCell_6_get();
}
