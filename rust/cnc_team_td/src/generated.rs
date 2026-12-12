use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
pub unsafe fn CNC_KindOf_0(mut rtti: RTTIType) -> i32 {
    'switch: {
        match { (rtti as i32) } {
            __v if __v == (RTTIType_RTTI_INFANTRY as i32) => {
                return (KindType_KIND_INFANTRY as i32);
            }
            __v if __v == (RTTIType_RTTI_UNIT as i32) => {
                return (KindType_KIND_UNIT as i32);
            }
            __v if __v == (RTTIType_RTTI_AIRCRAFT as i32) => {
                return (KindType_KIND_AIRCRAFT as i32);
            }
            __v if __v == (RTTIType_RTTI_BUILDING as i32) => {
                return (KindType_KIND_BUILDING as i32);
            }
            __v if __v == (RTTIType_RTTI_TEAM as i32) => {
                return (KindType_KIND_TEAM as i32);
            }
            _ => {
                return (rtti as i32);
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub type HousesType = c_char;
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
pub type ThreatType = u16;
pub const ThreatType_THREAT_NORMAL: ThreatType = 0;
pub const ThreatType_THREAT_RANGE: ThreatType = 1;
pub const ThreatType_THREAT_AREA: ThreatType = 2;
pub const ThreatType_THREAT_AIR: ThreatType = 4;
pub const ThreatType_THREAT_INFANTRY: ThreatType = 8;
pub const ThreatType_THREAT_VEHICLES: ThreatType = 16;
pub const ThreatType_THREAT_BUILDINGS: ThreatType = 32;
pub const ThreatType_THREAT_TIBERIUM: ThreatType = 64;
pub const ThreatType_THREAT_BOATS: ThreatType = 128;
pub const ThreatType_THREAT_CIVILIANS: ThreatType = 256;
pub const ThreatType_THREAT_CAPTURE: ThreatType = 512;
pub unsafe fn operator_bitor_1(mut a: ThreatType, mut b: ThreatType) -> ThreatType {
    return (((a as i32) | (b as i32)) as ThreatType);
}
pub type ResultType = u8;
pub const ResultType_RESULT_NONE: ResultType = 0;
pub const ResultType_RESULT_LIGHT: ResultType = 1;
pub const ResultType_RESULT_HALF: ResultType = 2;
pub const ResultType_RESULT_MAJOR: ResultType = 3;
pub const ResultType_RESULT_DESTROYED: ResultType = 4;
pub type DoType = c_char;
pub const DoType_DO_NOTHING: DoType = -1;
pub const DoType_DO_STAND_READY: DoType = 0;
pub const DoType_DO_STAND_GUARD: DoType = 1;
pub const DoType_DO_PRONE: DoType = 2;
pub const DoType_DO_WALK: DoType = 3;
pub const DoType_DO_FIRE_WEAPON: DoType = 4;
pub const DoType_DO_LIE_DOWN: DoType = 5;
pub const DoType_DO_CRAWL: DoType = 6;
pub const DoType_DO_GET_UP: DoType = 7;
pub const DoType_DO_FIRE_PRONE: DoType = 8;
pub const DoType_DO_IDLE1: DoType = 9;
pub const DoType_DO_IDLE2: DoType = 10;
pub const DoType_DO_ON_GUARD: DoType = 11;
pub const DoType_DO_FIGHT_READY: DoType = 12;
pub const DoType_DO_PUNCH: DoType = 13;
pub const DoType_DO_KICK: DoType = 14;
pub const DoType_DO_PUNCH_HIT1: DoType = 15;
pub const DoType_DO_PUNCH_HIT2: DoType = 16;
pub const DoType_DO_KICK_HIT1: DoType = 17;
pub const DoType_DO_KICK_HIT2: DoType = 18;
pub const DoType_DO_KICK_DEATH: DoType = 19;
pub const DoType_DO_READY_WEAPON: DoType = 20;
pub const DoType_DO_GUN_DEATH: DoType = 21;
pub const DoType_DO_EXPLOSION_DEATH: DoType = 22;
pub const DoType_DO_EXPLOSION2_DEATH: DoType = 23;
pub const DoType_DO_GRENADE_DEATH: DoType = 24;
pub const DoType_DO_FIRE_DEATH: DoType = 25;
pub const DoType_DO_GESTURE1: DoType = 26;
pub const DoType_DO_SALUTE1: DoType = 27;
pub const DoType_DO_GESTURE2: DoType = 28;
pub const DoType_DO_SALUTE2: DoType = 29;
pub const DoType_DO_PULL_GUN: DoType = 30;
pub const DoType_DO_PLEAD: DoType = 31;
pub const DoType_DO_PLEAD_DEATH: DoType = 32;
pub const DoType_DO_COUNT: DoType = 33;
pub const DoType_DO_FIRST: DoType = 0;
pub type StructType = c_char;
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
pub const StructType_STRUCT_COUNT: StructType = 23;
pub type InfantryType = c_char;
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
pub type UnitType = c_char;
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
pub type WeaponType = c_char;
pub const WeaponType_WEAPON_NONE: WeaponType = -1;
pub const WeaponType_WEAPON_COUNT: WeaponType = 0;
pub const WeaponType_WEAPON_FIRST: WeaponType = -1;
pub unsafe fn Build_Target_2(mut kind: i32, mut value: i32) -> u16 {
    return ((((kind as u32) << (12)) | ((value as u32) & (4095_u32))) as u16);
}
pub unsafe fn Target_Value_3(mut t: u16) -> i32 {
    return ((t as i32) & (4095));
}
pub unsafe fn Target_Kind_4(mut t: u16) -> i32 {
    return (((t as i32) >> (12)) & (15));
}
pub unsafe fn Is_Target_Cell_5(mut t: u16) -> bool {
    return ((unsafe { Target_Kind_4(t) }) == (KindType_KIND_CELL as i32));
}
pub unsafe fn Is_Target_Object_6(mut t: u16) -> bool {
    return ((t as i32) != ((0_u16) as i32))
        && ((unsafe { Target_Kind_4(t) }) != (KindType_KIND_CELL as i32));
}
pub unsafe fn Coord_X_7(mut c: u32) -> i32 {
    return (((c) & (65535_u32)) as i32);
}
pub unsafe fn Coord_Y_8(mut c: u32) -> i32 {
    return ((((c) >> (16)) & (65535_u32)) as i32);
}
pub unsafe fn XY_Coord_9(mut x: i32, mut y: i32) -> u32 {
    return (((((x) & (65535)) as u32) | ((((y) & (65535)) as u32) << (16))) as u32);
}
pub unsafe fn Cell_X_10(mut cell: i16) -> i32 {
    return ((cell as i32) & (127));
}
pub unsafe fn Cell_Y_11(mut cell: i16) -> i32 {
    return (((cell as i32) >> (7)) & (127));
}
pub unsafe fn XY_Cell_12(mut x: i32, mut y: i32) -> i16 {
    return ((((x) & (127)) | (((y) & (127)) << (7))) as i16);
}
pub unsafe fn Cell_Coord_13(mut cell: i16) -> u32 {
    return (unsafe {
        let _x: i32 = (((unsafe { Cell_X_10(cell) }) * (256)) + ((256) / (2)));
        let _y: i32 = (((unsafe { Cell_Y_11(cell) }) * (256)) + ((256) / (2)));
        XY_Coord_9(_x, _y)
    });
}
pub unsafe fn Coord_Cell_14(mut coord: u32) -> i16 {
    return (unsafe {
        let _x: i32 = (((unsafe { Coord_X_7(coord) }) >> (8)) & (255));
        let _y: i32 = (((unsafe { Coord_Y_8(coord) }) >> (8)) & (255));
        XY_Cell_12(_x, _y)
    });
}
pub unsafe fn Distance_15(mut a: u32, mut b: u32) -> i32 {
    let mut dx: i32 = ((unsafe { Coord_X_7(a) }) - (unsafe { Coord_X_7(b) }));
    let mut dy: i32 = ((unsafe { Coord_Y_8(a) }) - (unsafe { Coord_Y_8(b) }));
    return (((unsafe { sqrt_16(((((dx) * (dx)) + ((dy) * (dy))) as f64)) }) / (256_f64)) as i32);
}
pub unsafe fn Distance_17(mut a: i16, mut b: i16) -> i32 {
    return (unsafe {
        let _a: u32 = (unsafe { Cell_Coord_13(a) });
        let _b: u32 = (unsafe { Cell_Coord_13(b) });
        Distance_15(_a, _b)
    });
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
impl NoInitClass {
    pub unsafe fn operator_call(this: *const Self) {}
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNCRec {
    pub Kind: i32,
    pub Obj: *mut c_void,
    pub A: i32,
    pub B: i32,
}
pub unsafe fn CNC_Record_24(mut kind: i32, mut obj: *mut c_void, mut a: i32, mut b: i32) {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_23)) < (512)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_22))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_23)) as usize]
            .Kind = kind;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_22))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_23)) as usize]
            .Obj = obj;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_22))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_23)) as usize]
            .A = a;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Rec_22))
            [(*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_23)) as usize]
            .B = b;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_RecN_23)).postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TCountDownTimerClass {
    pub Started: i32,
    pub DelayTime: i32,
}
impl TCountDownTimerClass {
    pub unsafe fn construct_1(this: *mut Self, mut set: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).DelayTime).write(0_i32);
        (unsafe { TCountDownTimerClass::Set(this, set) });
    }
    pub unsafe fn construct_2(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Started).write(0);
        (&raw mut (*this).DelayTime).write(0);
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return (unsafe { TCountDownTimerClass::Time(this) });
    }
    pub unsafe fn Set(this: *mut Self, mut set: i32) {
        (*this).Started = (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_18));
        (*this).DelayTime = set;
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).Started = -1_i32;
        (*this).DelayTime = 0;
    }
    pub unsafe fn Get_Start(this: *const Self) -> i32 {
        return (*this).Started;
    }
    pub unsafe fn Get_Delay(this: *const Self) -> i32 {
        return (*this).DelayTime;
    }
    pub unsafe fn Active(this: *const Self) -> bool {
        return (((*this).Started) != (-1_i32));
    }
    pub unsafe fn Expired(this: *const Self) -> i32 {
        return (((unsafe { TCountDownTimerClass::Time(this) }) == (0)) as i32);
    }
    pub unsafe fn Time(this: *const Self) -> i32 {
        let mut remain: i32 = (((*this).DelayTime)
            - ((*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_18)) - ((*this).Started)));
        if ((remain) < (0)) {
            remain = 0;
        }
        return remain;
    }
    pub unsafe fn operator_assign_11(this: *mut Self, mut set: i32) -> *mut TCountDownTimerClass {
        (unsafe { TCountDownTimerClass::Set(this, set) });
        return &mut (*this);
    }
}
impl Default for TCountDownTimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TCountDownTimerClass = std::mem::zeroed();
                TCountDownTimerClass::construct_1(&raw mut __v, 0);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Primary: WeaponType,
    pub ThreatRange: i32,
    pub MaxPassengersVal: i32,
}
impl TechnoTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).IRTTI;
    }
    pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        return (*this).MaxPassengersVal;
    }
}
impl Default for TechnoTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TechnoTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryTypeClass {
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Primary: WeaponType,
    pub ThreatRange: i32,
    pub MaxPassengersVal: i32,
    pub IsDog: bool,
}
impl Default for InfantryTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitTypeClass {
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Primary: WeaponType,
    pub ThreatRange: i32,
    pub MaxPassengersVal: i32,
}
impl Default for UnitTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftTypeClass {
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Primary: WeaponType,
    pub ThreatRange: i32,
    pub MaxPassengersVal: i32,
    pub IsFixedWing: bool,
}
impl Default for AircraftTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingTypeClass {
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Primary: WeaponType,
    pub ThreatRange: i32,
    pub MaxPassengersVal: i32,
}
impl Default for BuildingTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamMissionTag {
    pub Mission: TeamMissionType,
    pub Argument: i32,
}
impl Default for TeamMissionTag {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamMissionTag = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseTypeClass = std::mem::zeroed();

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
#[derive(Copy, Clone)]
pub struct TeamTypeClass {
    pub IniName: [c_char; 9],
    pub IsActive: u32,
    pub IsRoundAbout: u32,
    pub IsLearning: u32,
    pub IsSuicide: u32,
    pub IsAutocreate: u32,
    pub IsMercenary: u32,
    pub IsPrebuilt: u32,
    pub IsReinforcable: u32,
    pub IsTransient: u32,
    pub RecruitPriority: i32,
    pub InitNum: u8,
    pub MaxAllowed: u8,
    pub Fear: u8,
    pub House: HousesType,
    pub MissionCount: i32,
    pub MissionList: [TeamMissionTag; 20],
    pub ClassCount: u8,
    pub Class: [*const TechnoTypeClass; 5],
    pub DesiredNum: [u8; 5],
    pub SaveLoadPadding: [u8; 32],
}
impl Default for TeamTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
    pub IsHuman: u32,
    pub IsPlayerControl: u32,
    pub AllyFlag: bool,
}
impl HouseClass {
    pub unsafe fn Is_Ally(this: *const Self, mut other: *const HouseClass) -> bool {
        return (*this).AllyFlag;
    }
}
impl Default for HouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HouseClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AbstractClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
}
impl AbstractClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
                (&raw mut (*this).RTTIPad).write(0_u32);
    }
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(RTTIType_RTTI_NONE);
        (&raw mut (*this).ID).write(0);
                (&raw mut (*this).RTTIPad).write(0_u32);
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).RTTI;
    }
    pub unsafe fn Set_Active(this: *mut Self) {
        (*this).IsActive = 1_u32;
    }
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        return (unsafe {
            let _kind: i32 = (unsafe { CNC_KindOf_0((*this).RTTI) });
            let _value: i32 = (*this).ID;
            Build_Target_2(_kind, _value)
        });
    }
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return 0_u32;
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (unsafe { AbstractClass::Center_Coord(this as *mut AbstractClass) });
    }
}
impl Default for AbstractClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
}
impl ObjectClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        AbstractClass::construct_2(this as *mut AbstractClass, rtti, id);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsLocked).write(0_u32);
        (&raw mut (*this).ObjPad).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        AbstractClass::construct_1(this as *mut AbstractClass, x);
        (&raw mut (*this).Coord).write(0_u32);
        (&raw mut (*this).Strength).write(0);
        (&raw mut (*this).IsInLimbo).write(0_u32);
        (&raw mut (*this).IsLocked).write(0_u32);
        (&raw mut (*this).ObjPad).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).OwnerHouse).write(HousesType_HOUSE_NONE);
    }
    pub unsafe fn Center_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
    pub unsafe fn Target_Coord(this: *const Self) -> u32 {
        return (*this).Coord;
    }
    pub unsafe fn Owner(this: *const Self) -> HousesType {
        return (*this).OwnerHouse;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MissionClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
}
impl MissionClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        ObjectClass::construct_2(this as *mut ObjectClass, rtti, id);
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).SuspendedMission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).MissionQueue).write(MissionType_MISSION_NONE);
        (&raw mut (*this).Status).write(0);
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        ObjectClass::construct_1(this as *mut ObjectClass, x);
        (&raw mut (*this).Mission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).SuspendedMission).write(MissionType_MISSION_NONE);
        (&raw mut (*this).MissionQueue).write(MissionType_MISSION_NONE);
        (&raw mut (*this).Status).write(0);
    }
    pub unsafe fn Assign_Mission(this: *mut Self, mut m: MissionType) {
        (*this).Mission = m;
        (unsafe { CNC_Record_24(1, (this as *mut c_void), (m as i32), 0) });
    }
    pub unsafe fn Commence(this: *mut Self) {
        (unsafe { CNC_Record_24(6, (this as *mut c_void), 0, 0) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TechnoClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
    pub House: *mut HouseClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub Ammo: i32,
    pub TypePtr: *const TechnoTypeClass,
}
impl TechnoClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        MissionClass::construct_2(this as *mut MissionClass, rtti, id);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).TarCom).write((0_u16));
        (&raw mut (*this).SuspendedTarCom).write((0_u16));
        (&raw mut (*this).Ammo).write(0);
        (&raw mut (*this).TypePtr).write(std::ptr::null());
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        MissionClass::construct_1(this as *mut MissionClass, x);
        (&raw mut (*this).House).write(std::ptr::null_mut());
        (&raw mut (*this).TarCom).write((0_u16));
        (&raw mut (*this).SuspendedTarCom).write((0_u16));
        (&raw mut (*this).Ammo).write(0);
        (&raw mut (*this).TypePtr).write(std::ptr::null());
    }
    pub unsafe fn Class_Of(this: *const Self) -> *const TechnoTypeClass {
        return &(*(*this).TypePtr);
    }
    pub unsafe fn Techno_Type_Class(this: *const Self) -> *const TechnoTypeClass {
        return (*this).TypePtr;
    }
    pub unsafe fn Assign_Target(this: *mut Self, mut t: u16) {
        (*this).TarCom = t;
        (unsafe { CNC_Record_24(2, (this as *mut c_void), (t as i32), 0) });
    }
    pub unsafe fn In_Range(this: *const Self, mut coord: u32, mut which: i32) -> bool {
        return false;
    }
    pub unsafe fn In_Radio_Contact(this: *const Self) -> bool {
        return false;
    }
    pub unsafe fn Risk(this: *const Self) -> i32 {
        return 0;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FootClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
    pub House: *mut HouseClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub Ammo: i32,
    pub TypePtr: *const TechnoTypeClass,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub ArchiveTarget: u16,
    pub Team: *mut TeamClass,
    pub Member: *mut FootClass,
    pub IsInitiated: u32,
    pub IsALoaner: u32,
    pub FootPad: u32,
    pub RiskVal: i32,
    pub InRadio: bool,
    pub GreatestThreatVal: u16,
    pub SafetyCell: i16,
    pub Attached: *mut FootClass,
}
impl FootClass {
    pub unsafe fn construct_2(this: *mut Self, mut rtti: RTTIType, mut id: i32) {
        TechnoClass::construct_2(this as *mut TechnoClass, rtti, id);
        (&raw mut (*this).NavCom).write((0_u16));
        (&raw mut (*this).SuspendedNavCom).write((0_u16));
        (&raw mut (*this).ArchiveTarget).write((0_u16));
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).IsInitiated).write(0_u32);
        (&raw mut (*this).IsALoaner).write(0_u32);
        (&raw mut (*this).FootPad).write(0_u32);
        (&raw mut (*this).RiskVal).write(0);
        (&raw mut (*this).InRadio).write(false);
        (&raw mut (*this).GreatestThreatVal).write((0_u16));
        (&raw mut (*this).SafetyCell).write((-1_i32 as i16));
        (&raw mut (*this).Attached).write(std::ptr::null_mut());
    }
    pub unsafe fn construct_1(this: *mut Self, mut x: *const NoInitClass) {
        TechnoClass::construct_1(this as *mut TechnoClass, x);
        (&raw mut (*this).NavCom).write((0_u16));
        (&raw mut (*this).SuspendedNavCom).write((0_u16));
        (&raw mut (*this).ArchiveTarget).write((0_u16));
        (&raw mut (*this).Team).write(std::ptr::null_mut());
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).IsInitiated).write(0_u32);
        (&raw mut (*this).IsALoaner).write(0_u32);
        (&raw mut (*this).FootPad).write(0_u32);
        (&raw mut (*this).RiskVal).write(0);
        (&raw mut (*this).InRadio).write(false);
        (&raw mut (*this).GreatestThreatVal).write((0_u16));
        (&raw mut (*this).SafetyCell).write((-1_i32 as i16));
        (&raw mut (*this).Attached).write(std::ptr::null_mut());
    }
    pub unsafe fn Assign_Destination(this: *mut Self, mut t: u16) {
        (*this).NavCom = t;
        (unsafe { CNC_Record_24(3, (this as *mut c_void), (t as i32), 0) });
    }
    pub unsafe fn Enter_Idle_Mode(this: *mut Self) {
        (*this).Mission = MissionType_MISSION_GUARD;
        (unsafe { CNC_Record_24(4, (this as *mut c_void), 0, 0) });
    }
    pub unsafe fn Is_Something_Attached(this: *const Self) -> bool {
        return !(((*this).Attached).is_null());
    }
    pub unsafe fn Attached_Object(this: *const Self) -> *mut FootClass {
        return (*this).Attached;
    }
    pub unsafe fn In_Radio_Contact(this: *const Self) -> bool {
        return (*this).InRadio;
    }
    pub unsafe fn Risk(this: *const Self) -> i32 {
        return (*this).RiskVal;
    }
    pub unsafe fn Greatest_Threat(this: *const Self, mut threat: ThreatType) -> u16 {
        return (*this).GreatestThreatVal;
    }
    pub unsafe fn Safety_Point(
        this: *const Self,
        mut from: i16,
        mut near_cell: i16,
        mut a: i32,
        mut b: i32,
    ) -> i16 {
        return (*this).SafetyCell;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct InfantryClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
    pub House: *mut HouseClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub Ammo: i32,
    pub TypePtr: *const TechnoTypeClass,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub ArchiveTarget: u16,
    pub Team: *mut TeamClass,
    pub Member: *mut FootClass,
    pub IsInitiated: u32,
    pub IsALoaner: u32,
    pub FootPad: u32,
    pub RiskVal: i32,
    pub InRadio: bool,
    pub GreatestThreatVal: u16,
    pub SafetyCell: i16,
    pub Attached: *mut FootClass,
    pub Type: InfantryType,
    pub Class: *const InfantryTypeClass,
}
impl InfantryClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
        FootClass::construct_2(this as *mut FootClass, RTTIType_RTTI_INFANTRY, id);
        (&raw mut (*this).Type).write(InfantryType_INFANTRY_NONE);
        (&raw mut (*this).Class).write(std::ptr::null());
    }
    pub unsafe fn operator_eq(this: *const Self, mut t: InfantryType) -> bool {
        return (((*this).Type as i32) == (t as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut t: InfantryType) -> bool {
        return (((*this).Type as i32) != (t as i32));
    }
    pub unsafe fn Do_Action(this: *mut Self, mut action: DoType) {
        (unsafe { CNC_Record_24(7, (this as *mut c_void), (action as i32), 0) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct UnitClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
    pub House: *mut HouseClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub Ammo: i32,
    pub TypePtr: *const TechnoTypeClass,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub ArchiveTarget: u16,
    pub Team: *mut TeamClass,
    pub Member: *mut FootClass,
    pub IsInitiated: u32,
    pub IsALoaner: u32,
    pub FootPad: u32,
    pub RiskVal: i32,
    pub InRadio: bool,
    pub GreatestThreatVal: u16,
    pub SafetyCell: i16,
    pub Attached: *mut FootClass,
    pub Type: UnitType,
    pub Class: *const UnitTypeClass,
}
impl UnitClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
        FootClass::construct_2(this as *mut FootClass, RTTIType_RTTI_UNIT, id);
        (&raw mut (*this).Type).write(UnitType_UNIT_NONE);
        (&raw mut (*this).Class).write(std::ptr::null());
    }
    pub unsafe fn operator_eq(this: *const Self, mut t: UnitType) -> bool {
        return (((*this).Type as i32) == (t as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut t: UnitType) -> bool {
        return (((*this).Type as i32) != (t as i32));
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
    pub House: *mut HouseClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub Ammo: i32,
    pub TypePtr: *const TechnoTypeClass,
    pub NavCom: u16,
    pub SuspendedNavCom: u16,
    pub ArchiveTarget: u16,
    pub Team: *mut TeamClass,
    pub Member: *mut FootClass,
    pub IsInitiated: u32,
    pub IsALoaner: u32,
    pub FootPad: u32,
    pub RiskVal: i32,
    pub InRadio: bool,
    pub GreatestThreatVal: u16,
    pub SafetyCell: i16,
    pub Attached: *mut FootClass,
    pub Class: *const AircraftTypeClass,
    pub Altitude: i32,
    pub LZClearVal: bool,
    pub NewLZVal: u16,
}
impl AircraftClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
        FootClass::construct_2(this as *mut FootClass, RTTIType_RTTI_AIRCRAFT, id);
        (&raw mut (*this).Class).write(std::ptr::null());
        (&raw mut (*this).Altitude).write(0);
        (&raw mut (*this).LZClearVal).write(false);
        (&raw mut (*this).NewLZVal).write((0_u16));
    }
    pub unsafe fn Is_LZ_Clear(this: *const Self, mut target: u16) -> bool {
        return (*this).LZClearVal;
    }
    pub unsafe fn New_LZ(this: *const Self, mut target: u16, mut force: bool) -> u16 {
        return (*this).NewLZVal;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BuildingClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,
    pub Coord: u32,
    pub Strength: i32,
    pub IsInLimbo: u32,
    pub IsLocked: u32,
    pub ObjPad: u32,
    pub Next: *mut ObjectClass,
    pub OwnerHouse: HousesType,
    pub Mission: MissionType,
    pub SuspendedMission: MissionType,
    pub MissionQueue: MissionType,
    pub Status: i32,
    pub House: *mut HouseClass,
    pub TarCom: u16,
    pub SuspendedTarCom: u16,
    pub Ammo: i32,
    pub TypePtr: *const TechnoTypeClass,
    pub Type: StructType,
    pub Class: *const BuildingTypeClass,
}
impl BuildingClass {
    pub unsafe fn construct(this: *mut Self, mut id: i32) {
        TechnoClass::construct_2(this as *mut TechnoClass, RTTIType_RTTI_BUILDING, id);
        (&raw mut (*this).Type).write(StructType_STRUCT_NONE);
        (&raw mut (*this).Class).write(std::ptr::null());
    }
    pub unsafe fn operator_eq(this: *const Self, mut t: StructType) -> bool {
        return (((*this).Type as i32) == (t as i32));
    }
    pub unsafe fn operator_ne(this: *const Self, mut t: StructType) -> bool {
        return (((*this).Type as i32) != (t as i32));
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub ThreatVal: i32,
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
#[derive(Copy, Clone)]
pub struct MapClass {
    pub Cells: [CellClass; 16384],
}
impl MapClass {
    pub unsafe fn Cell_Threat(this: *const Self, mut cell: i16, mut house: HousesType) -> i32 {
        return (*this).Cells[(((cell as u16) as i32) & (16383)) as usize].ThreatVal;
    }
    pub unsafe fn Cell_Distance(this: *const Self, mut a: i16, mut b: i16) -> i32 {
        return (unsafe { Distance_17(a, b) });
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MapClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamHeap {
    pub Active: [bool; 64],
}
impl Default for TeamHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamHeap = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamTypeHeap {
    pub Regs: [*mut TeamTypeClass; 64],
    pub N: i32,
}
impl TeamTypeHeap {
    pub unsafe fn Register(this: *mut Self, mut p: *mut TeamTypeClass) {
        if (((*this).N) < (64)) {
            (*this).Regs[((*this).N.postfix_inc()) as usize] = p;
        }
    }
    pub unsafe fn ID(this: *const Self, mut p: *const TeamTypeClass) -> i32 {
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).N)) {
                'for_body: {
                    if ((((*this).Regs[(i) as usize]).cast_const()) == (p)) {
                        return i;
                    }
                }
                i.postfix_inc();
            }
        }
        return -1_i32;
    }
}
impl Default for TeamTypeHeap {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamTypeHeap = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNCList_BuildingClass_ {
    pub P: [*mut BuildingClass; 64],
    pub N: i32,
}
impl CNCList_BuildingClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut BuildingClass {
        return (*this).P[(index) as usize];
    }
}
impl Default for CNCList_BuildingClass_ {
    fn default() -> Self {
        unsafe {
            CNCList_BuildingClass_ {
                P: [std::ptr::null_mut(); 64],
                N: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNCList_InfantryClass_ {
    pub P: [*mut InfantryClass; 64],
    pub N: i32,
}
impl CNCList_InfantryClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut InfantryClass {
        return (*this).P[(index) as usize];
    }
}
impl Default for CNCList_InfantryClass_ {
    fn default() -> Self {
        unsafe {
            CNCList_InfantryClass_ {
                P: [std::ptr::null_mut(); 64],
                N: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNCList_UnitClass_ {
    pub P: [*mut UnitClass; 64],
    pub N: i32,
}
impl CNCList_UnitClass_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut UnitClass {
        return (*this).P[(index) as usize];
    }
}
impl Default for CNCList_UnitClass_ {
    fn default() -> Self {
        unsafe {
            CNCList_UnitClass_ {
                P: [std::ptr::null_mut(); 64],
                N: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TeamClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IsActive: u32,
    pub RTTIPad: u32,

    pub Class: *const TeamTypeClass,
    pub House: *mut HouseClass,
    /// Packed bitfields: IsForcedActive bits 0..1, IsHasBeen bits 1..2, IsFullStrength bits 2..3, IsUnderStrength bits 3..4, IsReforming bits 4..5, IsLagging bits 5..6, IsAltered bits 6..7, IsMoving bits 7..8, IsNextMission bits 8..9, Suspended bits 9..10.
    pub Bits: u32,
    pub Center: i16,
    pub ObjectiveCenter: i16,
    pub MissionTarget: u16,
    pub Target: u16,
    pub Total: i32,
    pub Risk: i32,
    pub SuspendTimer: TCountDownTimerClass,
    pub CurrentMission: i32,
    pub TimeOut: TCountDownTimerClass,
    pub Member: *mut FootClass,
    pub Quantity: [u8; 5],
    pub SaveLoadPadding: [u8; 32],
}
impl TeamClass {
    #[inline]
    pub fn get_IsForcedActive(&self) -> u32 {
        (((self.Bits >> 0) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsForcedActive(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 0)) | ((((value & 0x1u32) as u32)) << 0);
    }

    #[inline]
    pub fn get_IsHasBeen(&self) -> u32 {
        (((self.Bits >> 1) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsHasBeen(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 1)) | ((((value & 0x1u32) as u32)) << 1);
    }

    #[inline]
    pub fn get_IsFullStrength(&self) -> u32 {
        (((self.Bits >> 2) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsFullStrength(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 2)) | ((((value & 0x1u32) as u32)) << 2);
    }

    #[inline]
    pub fn get_IsUnderStrength(&self) -> u32 {
        (((self.Bits >> 3) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsUnderStrength(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 3)) | ((((value & 0x1u32) as u32)) << 3);
    }

    #[inline]
    pub fn get_IsReforming(&self) -> u32 {
        (((self.Bits >> 4) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsReforming(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 4)) | ((((value & 0x1u32) as u32)) << 4);
    }

    #[inline]
    pub fn get_IsLagging(&self) -> u32 {
        (((self.Bits >> 5) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsLagging(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 5)) | ((((value & 0x1u32) as u32)) << 5);
    }

    #[inline]
    pub fn get_IsAltered(&self) -> u32 {
        (((self.Bits >> 6) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsAltered(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 6)) | ((((value & 0x1u32) as u32)) << 6);
    }

    #[inline]
    pub fn get_IsMoving(&self) -> u32 {
        (((self.Bits >> 7) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsMoving(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 7)) | ((((value & 0x1u32) as u32)) << 7);
    }

    #[inline]
    pub fn get_IsNextMission(&self) -> u32 {
        (((self.Bits >> 8) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_IsNextMission(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 8)) | ((((value & 0x1u32) as u32)) << 8);
    }

    #[inline]
    pub fn get_Suspended(&self) -> u32 {
        (((self.Bits >> 9) & 0x1u32) as u32)
    }

    #[inline]
    pub fn set_Suspended(&mut self, value: u32) {
        self.Bits = (self.Bits & !((0x1u32) << 9)) | ((((value & 0x1u32) as u32)) << 9);
    }

}

impl TeamClass {
pub unsafe fn construct_1(
        this: *mut Self,
        mut type_: *const TeamTypeClass,
        mut owner: *mut HouseClass,
    ) {
        (*this).RTTI = RTTIType_RTTI_NONE; (*this).ID = 0; (*this).RTTIPad = 0;
        (&raw mut (*this).Class).write(type_);
        (&raw mut (*this).House).write(owner);
        (*this).set_IsForcedActive(0_u32);
        (*this).set_IsHasBeen(0_u32);
        (*this).set_IsFullStrength(0_u32);
        (*this).set_IsUnderStrength(0_u32);
        (*this).set_IsReforming(0_u32);
        (*this).set_IsLagging(0_u32);
        (*this).set_IsAltered(0_u32);
        (*this).set_IsMoving(0_u32);
        (*this).set_IsNextMission(0_u32);
        (*this).set_Suspended(0_u32);
        (&raw mut (*this).Center).write(0_i16);
        (&raw mut (*this).ObjectiveCenter).write(0_i16);
        (&raw mut (*this).MissionTarget).write(0_u16);
        (&raw mut (*this).Target).write(0_u16);
        (&raw mut (*this).Total).write(0_i32);
        (&raw mut (*this).Risk).write(0_i32);
        TCountDownTimerClass::construct_1(&raw mut (*this).SuspendTimer, 0);
        (&raw mut (*this).CurrentMission).write(0_i32);
        TCountDownTimerClass::construct_1(&raw mut (*this).TimeOut, 0);
        (&raw mut (*this).Member).write(std::ptr::null_mut());
        (&raw mut (*this).Quantity).write([0_u8; 5]);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 32]);
        {
            let mut __tmp_0 = { ((*this).Quantity.as_mut_ptr() as *mut c_void) };
            let mut byte_0 = __tmp_0 as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 5]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            __tmp_0
        };
        (*this).set_IsAltered( (true as u32));
        (*this).set_IsForcedActive( (false as u32));
        (*this).set_IsFullStrength( (false as u32));
        (*this).set_IsUnderStrength( (true as u32));
        (*this).set_IsReforming( (false as u32));
        (*this).set_IsLagging( (false as u32));
        (*this).set_IsMoving( (false as u32));
        (*this).set_IsHasBeen( (false as u32));
        (*this).Center = 0_i16;
        (*this).Target = (0_u16);
        (*this).ObjectiveCenter = 0_i16;
        (*this).MissionTarget = (0_u16);
        (*this).Member = std::ptr::null_mut();
        (*this).Total = 0;
        (*this).Risk = 0;
        (*this).CurrentMission = -1_i32;
        (*this).set_IsNextMission( (true as u32));
        (unsafe { TCountDownTimerClass::operator_assign_11(&raw mut (*this).TimeOut, 0) });
        (unsafe { TCountDownTimerClass::Clear(&raw mut (*this).SuspendTimer) });
        (*this).set_Suspended( (false as u32));
        (*Number_32_get_mut())[(unsafe {
            TeamTypeHeap::ID(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_28)),
                (*this).Class,
            )
        }) as usize]
            .postfix_inc();
    }
pub unsafe fn Force_Active(this: *mut Self) {
        (*this).set_IsForcedActive( (true as u32));
        (*this).set_IsUnderStrength( (false as u32));
    }
pub unsafe fn Init() {
        let mut ptr: *mut TeamClass = std::ptr::null_mut();
        (unsafe {
            TeamHeap::Free_All(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_27)))
        });
        {
            let mut byte_0 = ((*Number_32_get_mut()).as_mut_ptr()
                as *mut c_void) as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 60]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((*Number_32_get_mut()).as_mut_ptr()
                as *mut c_void)
        };
        {
            let mut byte_0 = ((*Success_33_get_mut()).as_mut_ptr()
                as *mut c_void) as *mut u8;
            for offset in 0..::std::mem::size_of::<[u8; 60]>() {
                *byte_0.offset(offset as isize) = 0 as u8;
            }
            ((*Success_33_get_mut()).as_mut_ptr()
                as *mut c_void)
        };
        ptr = {
            let mut __p: *mut TeamClass = Box::leak(Box::new(std::mem::zeroed()));

            __p
        };
        (*VTable_34_get_mut()) = unsafe {
            ((ptr as *mut u8).add(::std::mem::size_of::<AbstractClass>() - 4) as *const *mut c_void).read_unaligned()
        };
        {
            let mut __p = ptr;
            if !__p.is_null() {

                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            TeamHeap::Allocate(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_27)))
        });
        if !(ptr).is_null() {
            (unsafe { AbstractClass::Set_Active(&raw mut (*(ptr as *mut AbstractClass))) });
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
        if !(ptr).is_null() {
            (*(ptr as *mut TeamClass)).IsActive = (false as u32);
        }
        (unsafe {
            TeamHeap::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_27)),
                (ptr as *mut TeamClass),
            )
        });
    }
pub unsafe fn Assign_Mission_Target(this: *mut Self, mut new_target: u16) {
        let mut unit: *mut FootClass = (*this).Member;
        'loop_: while !(unit).is_null() {
            let mut tar: bool = (((*unit).TarCom as i32) == ((*this).MissionTarget as i32));
            let mut nav: bool = (((*unit).NavCom as i32) == ((*this).MissionTarget as i32));
            if (tar) || (nav) {
                (unsafe {
                    MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)), MissionType_MISSION_GUARD)
                });
                if nav {
                    (unsafe { FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (0_u16)) });
                }
                if tar {
                    (unsafe { TechnoClass::Assign_Target(&raw mut (*(unit as *mut TechnoClass)), (0_u16)) });
                }
            }
            unit = ((*unit).Member as *mut FootClass);
        }
        if (((*this).Target as i32) == ((*this).MissionTarget as i32))
            || (!(unsafe { Target_Legal_35((*this).Target) }))
        {
            (*this).MissionTarget = {
                (*this).Target = new_target;
                (*this).Target
            };
        } else {
            (*this).MissionTarget = new_target;
        }
    }
pub unsafe fn AI(this: *mut Self) {
        let mut desired: i32 = 0;
        let mut old_under: i32 = ((*this).get_IsUnderStrength() as i32);
        let mut old_full: i32 = ((*this).get_IsFullStrength() as i32);
        if ((*this).get_Suspended() != 0) {
            if !((unsafe { TCountDownTimerClass::Expired(&raw const (*this).SuspendTimer) }) != 0) {
                return;
            }
            (*this).set_Suspended( (false as u32));
        }
        if ((*this).get_IsAltered() != 0) {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*(*this).Class).ClassCount as i32)) {
                    'for_body: {
                        desired += ((*(*this).Class).DesiredNum[(index) as usize] as i32);
                    }
                    index.postfix_inc();
                }
            }
            if ((*this).Total != 0) {
                (*this).set_IsFullStrength( ((((*this).Total) == (desired)) as u32));
                if ((*(*this).House).IsHuman != 0) {
                    (*this).set_IsUnderStrength( (false as u32));
                } else {
                    if ((*(*this).Class).IsReinforcable != 0) {
                        (*this).set_IsUnderStrength( ((((*this).Total) <= ((desired) / (3))) as u32));
                    } else {
                        (*this).set_IsUnderStrength( (!((*this).get_IsHasBeen() != 0) as u32));
                    }
                }
                (*this).set_IsAltered( (false as u32));
            } else {
                (*this).set_IsUnderStrength( (true as u32));
                (*this).set_IsFullStrength( (false as u32));
                (*this).Center = 0_i16;
                if ((*(*this).House).IsHuman != 0) || ((*this).get_IsHasBeen() != 0) {
                    (unsafe { AbstractClass::Delete_This(this as *mut AbstractClass) });
                    return;
                }
            }
            if ((old_under) != ((*this).get_IsUnderStrength() as i32)) {
                (*this).set_IsReforming( (true as u32));
            }
        }
        if ((*this).get_IsMoving() != 0) && ((*this).get_IsUnderStrength() != 0) {
            (*this).set_IsMoving( (false as u32));
            (*this).CurrentMission = -1_i32;
            if ((*this).Total != 0) {
                (unsafe {
                    let _center: *mut i16 = &mut (*this).Center;
                    let _obj_center: *mut i16 = &mut (*this).ObjectiveCenter;
                    TeamClass::Calc_Center((this).cast_const(), _center, _obj_center)
                });
                let mut dest: i16 = (*this).Center;
                let mut max: i32 = 2147483647;
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            CNCList_BuildingClass_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Buildings_29,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut b: *mut BuildingClass = (unsafe {
                                CNCList_BuildingClass_::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Buildings_29,
                                    )),
                                    index,
                                )
                            });
                            if (((!(b).is_null()) && (!((*b).IsInLimbo != 0)))
                                && (((*b).House) == ((*this).House)))
                                && (((*(*b).Class).Primary as i32)
                                    == (WeaponType_WEAPON_NONE as i32))
                            {
                                let mut cell: i16 = (unsafe {
                                    Coord_Cell_14(
                                        (unsafe { ObjectClass::Center_Coord(&raw const (*(b as *const ObjectClass))) }),
                                    )
                                });
                                let mut dist: i32 = ((unsafe {
                                    MapClass::Cell_Distance(
                                        &raw const (**std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                                        cell,
                                        (*this).Center,
                                    )
                                }) * ((unsafe {
                                    MapClass::Cell_Threat(
                                        &raw const (**std::cell::LazyCell::force_mut(&mut *&raw mut Map_26)),
                                        cell,
                                        (*(*(*this).House).Class).House,
                                    )
                                }) + (1)));
                                if (unsafe {
                                    BuildingClass::operator_eq(
                                        &raw const (*b),
                                        StructType_STRUCT_REPAIR,
                                    )
                                }) {
                                    dist >>= 1;
                                }
                                if ((dist) < (max)) {
                                    cell = (unsafe {
                                        let _from: i16 = (*this).Center;
                                        FootClass::Safety_Point(
                                            &raw const (*((*this).Member).cast_const()),
                                            _from,
                                            cell,
                                            2,
                                            4,
                                        )
                                    });
                                    if ((cell as i32) != (-1_i32)) {
                                        max = dist;
                                        dest = cell;
                                    }
                                }
                            }
                        }
                        index.postfix_inc();
                    }
                }
                (*this).Target = (unsafe { As_Target_36(dest) });
                (unsafe { TeamClass::Coordinate_Move(this) });
                return;
            } else {
                (*this).Center = 0_i16;
            }
        }
        if (!((*this).get_IsMoving() != 0))
            && (((*this).get_IsFullStrength() != 0) || ((*this).get_IsForcedActive() != 0))
        {
            (*this).set_IsMoving( (true as u32));
            (*this).set_IsHasBeen( (true as u32));
            (*this).set_IsUnderStrength( (false as u32));
            let mut techno: *mut FootClass = (*this).Member;
            let mut doaction: DoType = if ((unsafe { Random_Pick_37(1, 2) }) == (1)) {
                DoType_DO_GESTURE1
            } else {
                DoType_DO_GESTURE2
            };
            'loop_: while !(techno).is_null() {
                if (!((*techno).IsInLimbo != 0))
                    && (((unsafe { AbstractClass::What_Am_I(&raw const (*(techno as *const AbstractClass))) }) as i32)
                        == (RTTIType_RTTI_INFANTRY as i32))
                {
                    (unsafe {
                        InfantryClass::Do_Action(
                            &raw mut (*(techno as *mut InfantryClass)),
                            doaction,
                        )
                    });
                }
                if ((*this).get_IsReforming() != 0) || ((*this).get_IsForcedActive() != 0) {
                    (*techno).IsInitiated = (true as u32);
                }
                techno = (*techno).Member;
            }
            (*this).CurrentMission = -1_i32;
            (*this).set_IsNextMission( (true as u32));
            (*this).set_IsForcedActive( (false as u32));
        }
        if (((*this).get_IsReforming() != 0) || ((*this).get_IsMoving() != 0))
            || (((*this).Center as i32) == (0))
        {
            (unsafe {
                let _center: *mut i16 = &mut (*this).Center;
                let _obj_center: *mut i16 = &mut (*this).ObjectiveCenter;
                TeamClass::Calc_Center((this).cast_const(), _center, _obj_center)
            });
        }
        if (!((*this).get_IsMoving() != 0))
            || (((!((*this).get_IsFullStrength() != 0)) && ((*(*this).Class).IsReinforcable != 0))
                && (!((*(*this).House).IsHuman != 0)))
        {
            {
                let mut index: i32 = 0;
                'loop_: while ((index) < ((*(*this).Class).ClassCount as i32)) {
                    'for_body: {
                        if (((*this).Quantity[(index) as usize] as i32)
                            < ((*(*this).Class).DesiredNum[(index) as usize] as i32))
                        {
                            (unsafe { TeamClass::Recruit(this, index) });
                        }
                    }
                    index.postfix_inc();
                }
            }
        }
        if (!(!((*this).Member).is_null())) && ((*this).get_IsHasBeen() != 0) {
            (unsafe { AbstractClass::Delete_This(this as *mut AbstractClass) });
            return;
        }
        if (((*this).get_IsMoving() != 0) && (!((*this).get_IsReforming() != 0)))
            && ((*this).get_IsNextMission() != 0)
        {
            (*this).set_IsNextMission( (false as u32));
            (*this).CurrentMission.postfix_inc();
            if (((*this).CurrentMission) < ((*(*this).Class).MissionCount)) {
                let mut mission: *const TeamMissionTag = (&(*(*this).Class).MissionList
                    [((*this).CurrentMission) as usize]
                    as *const TeamMissionTag);
                (unsafe {
                    TCountDownTimerClass::operator_assign_11(
                        &raw mut (*this).TimeOut,
                        (((*mission).Argument) * (((15) * (60)) / (10))),
                    )
                });
                (*this).Target = (0_u16);
                'switch: {
                    match { ((*mission).Mission as i32) } {
                        __v if __v == (TeamMissionType_TMISSION_MOVECELL as i32) => {
                            (unsafe {
                                TeamClass::Assign_Mission_Target(
                                    this,
                                    (unsafe { As_Target_36(((*mission).Argument as i16)) }),
                                )
                            });
                            break 'switch;
                        }
                        __v if __v == (TeamMissionType_TMISSION_MOVE as i32)
                            || __v == (TeamMissionType_TMISSION_UNLOAD as i32) =>
                        {
                            if (((*mission).Argument) < (28)) {
                                (unsafe {
                                    TeamClass::Assign_Mission_Target(
                                        this,
                                        (unsafe {
                                            As_Target_36(
                                                (*std::cell::LazyCell::force_mut(
                                                    &mut *&raw mut Waypoint_21,
                                                ))
                                                    [((*mission).Argument) as usize],
                                            )
                                        }),
                                    )
                                });
                            } else {
                                (unsafe {
                                    TeamClass::Assign_Mission_Target(
                                        this,
                                        ((*mission).Argument as u16),
                                    )
                                });
                            }
                            break 'switch;
                        }
                        __v if __v == (TeamMissionType_TMISSION_ATTACKTARCOM as i32) => {
                            (unsafe {
                                TeamClass::Assign_Mission_Target(this, ((*mission).Argument as u16))
                            });
                            break 'switch;
                        }
                        _ => {
                            (unsafe { TeamClass::Assign_Mission_Target(this, (0_u16)) });
                            break 'switch;
                        }
                    }
                };
            } else {
                (unsafe { AbstractClass::Delete_This(this as *mut AbstractClass) });
                return;
            }
        }
        if (((!((*this).Member).is_null()) && ((*this).get_IsMoving() != 0))
            && (!((*this).get_IsReforming() != 0)))
            && (!((*this).get_IsUnderStrength() != 0))
        {
            if !(unsafe { Target_Legal_35((*this).Target) }) {
                (*this).Target = (*this).MissionTarget;
            }
            let mut mission: *const TeamMissionTag = (&(*(*this).Class).MissionList
                [((*this).CurrentMission) as usize]
                as *const TeamMissionTag);
            'switch: {
                match { ((*mission).Mission as i32) } {
                    __v if __v == (TeamMissionType_TMISSION_ATTACKBASE as i32) => {
                        if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                            (unsafe {
                                let _new_target: u16 = (unsafe {
                                    FootClass::Greatest_Threat(
                                        &raw const (*((*this).Member).cast_const()),
                                        ThreatType_THREAT_BUILDINGS,
                                    )
                                });
                                TeamClass::Assign_Mission_Target(this, _new_target)
                            });
                            if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                                (*this).set_IsNextMission( (true as u32));
                            }
                        }
                        (unsafe { TeamClass::Coordinate_Attack(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_ATTACKUNITS as i32) => {
                        if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                            (unsafe {
                                let _new_target: u16 = (unsafe {
                                    FootClass::Greatest_Threat(
                                        &raw const (*((*this).Member).cast_const()),
                                        (unsafe {
                                            operator_bitor_1(
                                                ThreatType_THREAT_VEHICLES,
                                                ThreatType_THREAT_INFANTRY,
                                            )
                                        }),
                                    )
                                });
                                TeamClass::Assign_Mission_Target(this, _new_target)
                            });
                            if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                                (*this).set_IsNextMission( (true as u32));
                            }
                        }
                        (unsafe { TeamClass::Coordinate_Attack(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_ATTACKCIVILIANS as i32) => {
                        if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                            (unsafe {
                                let _new_target: u16 = (unsafe {
                                    FootClass::Greatest_Threat(
                                        &raw const (*((*this).Member).cast_const()),
                                        ThreatType_THREAT_CIVILIANS,
                                    )
                                });
                                TeamClass::Assign_Mission_Target(this, _new_target)
                            });
                            if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                                (*this).set_IsNextMission( (true as u32));
                            }
                        }
                        (unsafe { TeamClass::Coordinate_Attack(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_ATTACKTARCOM as i32)
                        || __v == (TeamMissionType_TMISSION_RAMPAGE as i32) =>
                    {
                        if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                            (unsafe {
                                let _new_target: u16 = (unsafe {
                                    FootClass::Greatest_Threat(
                                        &raw const (*((*this).Member).cast_const()),
                                        ThreatType_THREAT_NORMAL,
                                    )
                                });
                                TeamClass::Assign_Mission_Target(this, _new_target)
                            });
                            if !(unsafe { Target_Legal_35((*this).MissionTarget) }) {
                                (*this).set_IsNextMission( (true as u32));
                            }
                        }
                        (unsafe { TeamClass::Coordinate_Attack(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_DEFENDBASE as i32) => {
                        (unsafe { TeamClass::Coordinate_Move(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_UNLOAD as i32) => {
                        (unsafe { TeamClass::Coordinate_Unload(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_MOVE as i32) => {
                        (unsafe { TeamClass::Coordinate_Move(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_RETREAT as i32) => {
                        (unsafe { TeamClass::Coordinate_Move(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_GUARD as i32) => {
                        (unsafe { TeamClass::Coordinate_Regroup(this) });
                        break 'switch;
                    }
                    __v if __v == (TeamMissionType_TMISSION_LOOP as i32) => {
                        (*this).CurrentMission = (((*mission).Argument) - (1));
                        (*this).set_IsNextMission( (true as u32));
                        break 'switch;
                    }
                    _ => {}
                }
            };
            'switch: {
                match { ((*mission).Mission as i32) } {
                    __v if __v == (TeamMissionType_TMISSION_ATTACKBASE as i32)
                        || __v == (TeamMissionType_TMISSION_ATTACKUNITS as i32)
                        || __v == (TeamMissionType_TMISSION_ATTACKCIVILIANS as i32)
                        || __v == (TeamMissionType_TMISSION_RAMPAGE as i32)
                        || __v == (TeamMissionType_TMISSION_DEFENDBASE as i32)
                        || __v == (TeamMissionType_TMISSION_UNLOAD as i32)
                        || __v == (TeamMissionType_TMISSION_RETREAT as i32)
                        || __v == (TeamMissionType_TMISSION_GUARD as i32) =>
                    {
                        if ((unsafe { TCountDownTimerClass::Expired(&raw const (*this).TimeOut) })
                            != 0)
                        {
                            (*this).set_IsNextMission( (true as u32));
                        }
                        break 'switch;
                    }
                    _ => {}
                }
            };
        } else {
            if ((*this).get_IsMoving() != 0) {
                (*this).set_IsReforming( (!(unsafe { TeamClass::Coordinate_Regroup(this) }) as u32));
            } else {
                (unsafe { TeamClass::Coordinate_Move(this) });
            }
        }
    }
pub unsafe fn Add(this: *mut Self, mut obj: *mut FootClass, mut typeindex: i32) -> bool {
        if ((((!(!(obj).is_null())) || (!((*obj).Strength != 0)))
            || (((*obj).IsInLimbo != 0)
                && (!((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_20)) != 0))))
            || (unsafe { FootClass::In_Radio_Contact(&raw const (*(obj).cast_const())) }))
            || (((*obj).House) != ((*this).House))
        {
            return (false);
        }
        let mut team: *mut TeamClass = (*obj).Team;
        if ((team) == (this)) {
            return (true);
        }
        if ((((((*obj).Mission as i32) == (MissionType_MISSION_STICKY as i32))
            || (((*obj).Mission as i32) == (MissionType_MISSION_SLEEP as i32)))
            || (((*obj).Mission as i32) == (MissionType_MISSION_GUARD_AREA as i32)))
            || (((*obj).Mission as i32) == (MissionType_MISSION_HUNT as i32)))
            || (((*obj).Mission as i32) == (MissionType_MISSION_HARVEST as i32))
        {
            return (false);
        }
        if (!(team).is_null())
            && (((*(*team).Class).RecruitPriority) >= ((*(*this).Class).RecruitPriority))
        {
            return (false);
        }
        if ((typeindex) == (-1_i32)) {
            typeindex = 0;
            'loop_: while ((typeindex) < ((*(*this).Class).ClassCount as i32)) {
                'for_body: {
                    if (((*(*this).Class).Class[(typeindex) as usize])
                        == (unsafe { TechnoClass::Class_Of(&raw const (*(obj as *const TechnoClass))) }))
                    {
                        break 'loop_;
                    }
                }
                typeindex.postfix_inc();
            }
        }
        if (((*this).Quantity[(typeindex) as usize] as i32)
            >= ((*(*this).Class).DesiredNum[(typeindex) as usize] as i32))
        {
            return (false);
        }
        if !(team).is_null() {
            (unsafe { TeamClass::Remove(&raw mut (*team), obj, -1_i32) });
        }
        (*this).Quantity[(typeindex) as usize].postfix_inc();
        (*obj).IsInitiated = ((((*this).Member).is_null()) as u32);
        (*obj).Member = (*this).Member;
        (*this).Member = obj;
        (*obj).Team = this;
        (*this).Total.postfix_inc();
        (*this).Risk += (unsafe { FootClass::Risk(&raw const (*(obj).cast_const())) });
        if !((*this).Center != 0) {
            (unsafe {
                let _center: *mut i16 = &mut (*this).Center;
                let _obj_center: *mut i16 = &mut (*this).ObjectiveCenter;
                TeamClass::Calc_Center((this).cast_const(), _center, _obj_center)
            });
        }
        (*this).set_IsAltered( (true as u32));
        return (true);
    }
pub unsafe fn Remove(this: *mut Self, mut obj: *mut FootClass, mut typeindex: i32) -> bool {
        if (((*obj).Team) != (this)) {
            return (true);
        }
        if ((typeindex) == (-1_i32)) {
            typeindex = 0;
            'loop_: while ((typeindex) < ((*(*this).Class).ClassCount as i32)) {
                'for_body: {
                    if (((*(*this).Class).Class[(typeindex) as usize])
                        == (unsafe { TechnoClass::Class_Of(&raw const (*(obj as *const TechnoClass))) }))
                    {
                        break 'loop_;
                    }
                }
                typeindex.postfix_inc();
            }
        }
        if ((typeindex as u32) < ((*(*this).Class).ClassCount as u32)) {
            (*this).Quantity[(typeindex) as usize].postfix_dec();
        }
        let mut initiated: bool = false;
        let mut prev: *mut FootClass = std::ptr::null_mut();
        let mut curr: *mut FootClass = (*this).Member;
        let mut found: bool = false;
        'loop_: while (!(curr).is_null()) && ((!(found)) || (!(initiated))) {
            if ((curr) == (obj)) {
                if !(prev).is_null() {
                    (*prev).Member = (*curr).Member;
                } else {
                    (*this).Member = (*curr).Member;
                }
                let mut temp: *mut FootClass = (*curr).Member;
                (*curr).Member = std::ptr::null_mut();
                (*curr).Team = std::ptr::null_mut();
                curr = temp;
                (*this).Total.postfix_dec();
                found = true;
                (*this).Risk -= (unsafe { FootClass::Risk(&raw const (*(obj).cast_const())) });
                continue 'loop_;
            }
            initiated = ((initiated as i32) | ((*curr).IsInitiated as i32)) != 0;
            prev = curr;
            curr = (*curr).Member;
        }
        if (!(initiated)) && (!((*this).Member).is_null()) {
            (*(*this).Member).IsInitiated = (true as u32);
            (*this).Center = 0_i16;
        }
        (*this).set_IsAltered( (true as u32));
        return (true);
    }
pub unsafe fn Recruit(this: *mut Self, mut typeindex: i32) -> i32 {
        let mut added: i32 = 0;
        if (((*(*this).Class).DesiredNum[(typeindex) as usize] as i32)
            > ((*this).Quantity[(typeindex) as usize] as i32))
        {
            if (((unsafe {
                TechnoTypeClass::What_Am_I(
                    &raw const (*(*(*this).Class).Class[(typeindex) as usize]),
                )
            }) as i32)
                == (RTTIType_RTTI_INFANTRYTYPE as i32))
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            CNCList_InfantryClass_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Infantry_30,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut infantry: *mut InfantryClass = (unsafe {
                                CNCList_InfantryClass_::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Infantry_30,
                                    )),
                                    index,
                                )
                            });
                            if (((*infantry).House) == ((*this).House))
                                && ((((*infantry).Class) as *const TechnoTypeClass)
                                    == ((*(*this).Class).Class[(typeindex) as usize]))
                            {
                                if (unsafe { TeamClass::Add(this, (infantry as *mut FootClass), typeindex) }) {
                                    added.postfix_inc();
                                }
                            }
                            if (((*this).Quantity[(typeindex) as usize] as i32)
                                >= ((*(*this).Class).DesiredNum[(typeindex) as usize] as i32))
                            {
                                break 'loop_;
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
            if (((unsafe {
                TechnoTypeClass::What_Am_I(
                    &raw const (*(*(*this).Class).Class[(typeindex) as usize]),
                )
            }) as i32)
                == (RTTIType_RTTI_UNITTYPE as i32))
            {
                {
                    let mut index: i32 = 0;
                    'loop_: while ((index)
                        < (unsafe {
                            CNCList_UnitClass_::Count(
                                &raw const (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Units_31,
                                )),
                            )
                        }))
                    {
                        'for_body: {
                            let mut unit: *mut UnitClass = (unsafe {
                                CNCList_UnitClass_::Ptr(
                                    &raw const (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Units_31,
                                    )),
                                    index,
                                )
                            });
                            if (((*unit).House) == ((*this).House))
                                && ((((*unit).Class) as *const TechnoTypeClass)
                                    == ((*(*this).Class).Class[(typeindex) as usize]))
                            {
                                if (unsafe { TeamClass::Add(this, (unit as *mut FootClass), typeindex) }) {
                                    added.postfix_inc();
                                    let mut f: *mut FootClass =
                                        (unsafe { FootClass::Attached_Object(&raw const (*(unit as *const FootClass))) });
                                    'loop__2: while !(f).is_null() {
                                        (unsafe { TeamClass::Add(this, f, -1_i32) });
                                        f = ((*f).Next as *mut FootClass);
                                    }
                                }
                            }
                            if (((*this).Quantity[(typeindex) as usize] as i32)
                                >= ((*(*this).Class).DesiredNum[(typeindex) as usize] as i32))
                            {
                                break 'loop_;
                            }
                        }
                        index.postfix_inc();
                    }
                }
            }
        }
        return (added);
    }
pub unsafe fn Detach(this: *mut Self, mut target: u16, mut _a1: bool) {
        if (((*this).Target as i32) == (target as i32)) {
            (*this).Target = (0_u16);
        }
        if (((*this).MissionTarget as i32) == (target as i32)) {
            (*this).MissionTarget = (0_u16);
        }
    }
pub unsafe fn As_Target(this: *const Self) -> u16 {
        return (unsafe {
            Build_Target_2(
                (KindType_KIND_TEAM as i32),
                (unsafe {
                    TeamHeap::ID(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_27)),
                        this,
                    )
                }),
            )
        });
    }
pub unsafe fn Calc_Center(this: *const Self, center: *mut i16, obj_center: *mut i16) {
        let mut x: i32 = 0;
        let mut y: i32 = 0;
        let mut dist: i32 = 2147483647;
        let mut quantity: i32 = 0;
        let mut unit: *mut FootClass = std::ptr::null_mut();
        (*obj_center) = 0_i16;
        (*center) = 0_i16;
        unit = (*this).Member;
        'loop_: while !(unit).is_null() {
            if ((*unit).IsInitiated != 0) && (!((*unit).IsInLimbo != 0)) {
                let mut c: i16 = (unsafe {
                    Coord_Cell_14((unsafe { ObjectClass::Center_Coord(&raw const (*(unit as *const ObjectClass))) }))
                });
                if ((unsafe { ObjectClass::Distance_5(&raw const (*(unit as *const ObjectClass)), (*this).Target) })
                    < (dist))
                {
                    dist = (unsafe { ObjectClass::Distance_5(&raw const (*(unit as *const ObjectClass)), (*this).Target) });
                    (*obj_center) = c;
                }
                x += (unsafe { Cell_X_10(c) });
                y += (unsafe { Cell_Y_11(c) });
                quantity.postfix_inc();
            }
            unit = (*unit).Member;
        }
        if (quantity != 0) {
            x /= quantity;
            y /= quantity;
            let mut cell: i16 = (unsafe { XY_Cell_12((x as i32), (y as i32)) });
            (*center) = cell;
        }
    }
pub unsafe fn Took_Damage(
        this: *mut Self,
        mut _a0: *mut FootClass,
        mut result: ResultType,
        mut source: *mut TechnoClass,
    ) {
        if ((result as i32) != (ResultType_RESULT_NONE as i32))
            && (!((*(*this).Class).IsSuicide != 0))
        {
            if !((*this).get_IsMoving() != 0) {
            } else {
                if (((!(source).is_null())
                    && (!(unsafe {
                        TeamClass::Is_A_Member(
                            (this).cast_const(),
                            (source as *const c_void),
                        )
                    })))
                    && (!((*this).Member).is_null()))
                    && (((unsafe { AbstractClass::What_Am_I(&raw const (*((*this).Member as *const AbstractClass))) })
                        as i32)
                        != (RTTIType_RTTI_AIRCRAFT as i32))
                {
                    if (((*this).Target as i32)
                        != ((unsafe { AbstractClass::As_Target(&raw const (*(source as *const AbstractClass))) }) as i32))
                    {
                        if (unsafe { Target_Legal_35((*this).Target) }) {
                            let mut techno: *mut TechnoClass =
                                (unsafe { As_Techno_38((*this).Target, true) });
                            if (!(techno).is_null())
                                && (((*(unsafe {
                                    TechnoClass::Class_Of(&raw const (*(techno).cast_const()))
                                }))
                                .Primary as i32)
                                    != (WeaponType_WEAPON_NONE as i32))
                            {
                                if (unsafe {
                                    TechnoClass::In_Range(
                                        &raw const (*(techno).cast_const()),
                                        (unsafe { Cell_Coord_13((*this).Center) }),
                                        0,
                                    )
                                }) {
                                    return;
                                }
                            }
                        }
                        (*this).Target =
                            (unsafe { AbstractClass::As_Target(&raw const (*(source as *const AbstractClass))) });
                    }
                }
            }
        }
    }
pub unsafe fn Coordinate_Attack(this: *mut Self) {
        if !(unsafe { Target_Legal_35((*this).Target) }) {
            (*this).Target = (*this).MissionTarget;
        }
        if !(unsafe { Target_Legal_35((*this).Target) }) {
            (*this).set_IsNextMission( (true as u32));
        } else {
            let mut unit: *mut FootClass = (*this).Member;
            'loop_: while !(unit).is_null() {
                (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
                if ((*unit).IsInitiated != 0) && (!((*unit).IsInLimbo != 0)) {
                    if ((((*unit).Mission as i32) != (MissionType_MISSION_ATTACK as i32))
                        && (((*unit).Mission as i32) != (MissionType_MISSION_ENTER as i32)))
                        && (((*unit).Mission as i32) != (MissionType_MISSION_CAPTURE as i32))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                MissionType_MISSION_ATTACK,
                            )
                        });
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*(unit as *mut TechnoClass)), (0_u16)) });
                        (unsafe { FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (0_u16)) });
                    }
                    if (((*unit).TarCom as i32) != ((*this).Target as i32)) {
                        (unsafe { TechnoClass::Assign_Target(&raw mut (*(unit as *mut TechnoClass)), (*this).Target) });
                    }
                }
                unit = (*unit).Member;
            }
        }
    }
pub unsafe fn Coordinate_Regroup(this: *mut Self) -> bool {
        let mut unit: *mut FootClass = (*this).Member;
        let mut retval: bool = true;
        'loop_: while !(unit).is_null() {
            (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
            if ((*unit).IsInitiated != 0) && (!((*unit).IsInLimbo != 0)) {
                if ((unsafe { ObjectClass::Distance_7(&raw const (*(unit as *const ObjectClass)), (*this).Center) }) > (2))
                    && ((((*unit).Mission as i32) != (MissionType_MISSION_GUARD_AREA as i32))
                        || (!(unsafe { Target_Legal_35((*unit).TarCom) })))
                {
                    if ((((*unit).Mission as i32) != (MissionType_MISSION_MOVE as i32))
                        || (!(unsafe { Target_Legal_35((*unit).NavCom) })))
                        || ((unsafe {
                            Distance_17((unsafe { As_Cell_39((*unit).NavCom) }), (*this).Center)
                        }) > (2))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)), MissionType_MISSION_MOVE)
                        });
                        (unsafe {
                            FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)),
                                (unsafe { As_Target_36((*this).Center) }),
                            )
                        });
                    }
                    retval = false;
                } else {
                    (*unit).IsInitiated = (true as u32);
                    if (((*unit).Mission as i32) != (MissionType_MISSION_GUARD_AREA as i32)) {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                MissionType_MISSION_GUARD,
                            )
                        });
                        (unsafe { FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (0_u16)) });
                    }
                }
            }
            unit = (*unit).Member;
        }
        return (retval);
    }
pub unsafe fn Coordinate_Move(this: *mut Self) {
        let mut unit: *mut FootClass = (*this).Member;
        let mut finished: bool = true;
        if !(unsafe { Target_Legal_35((*this).Target) }) {
            (*this).Target = (*this).MissionTarget;
        }
        if (unsafe { Target_Legal_35((*this).Target) }) {
            if !(unsafe { TeamClass::Lagging_Units(this) }) {
                'loop_: while !(unit).is_null() {
                    (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
                    if ((*unit).IsInitiated != 0) && (!((*unit).IsInLimbo != 0)) {
                        if (((unsafe { AbstractClass::What_Am_I(&raw const (*(unit as *const AbstractClass))) }) as i32)
                            != (RTTIType_RTTI_AIRCRAFT as i32))
                            && ((unsafe {
                                ObjectClass::Distance_7(&raw const (*(unit as *const ObjectClass)), (*this).Center)
                            }) > (2))
                        {
                            (*this).set_IsLagging( (true as u32));
                            finished = false;
                        } else {
                            if (((unsafe {
                                ObjectClass::Distance_5(&raw const (*(unit as *const ObjectClass)), (*this).Target)
                            }) / (256))
                                > (2))
                                || (((((unsafe { AbstractClass::What_Am_I(&raw const (*(unit as *const AbstractClass))) })
                                    as i32)
                                    == (RTTIType_RTTI_AIRCRAFT as i32))
                                    && (((*(unit as *mut AircraftClass)).Altitude) > (0)))
                                    && (((*(*this).Class).MissionList
                                        [(((*this).CurrentMission) + (1)) as usize]
                                        .Mission as i32)
                                        != (TeamMissionType_TMISSION_MOVE as i32)))
                            {
                                if (((*unit).Mission as i32) != (MissionType_MISSION_MOVE as i32)) {
                                    (unsafe {
                                        MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                            MissionType_MISSION_MOVE,
                                        )
                                    });
                                }
                                if (((*unit).NavCom as i32) != ((*this).Target as i32)) {
                                    let mut target: u16 = (*this).Target;
                                    if (((unsafe { AbstractClass::What_Am_I(&raw const (*(unit as *const AbstractClass))) })
                                        as i32)
                                        == (RTTIType_RTTI_AIRCRAFT as i32))
                                    {
                                        let mut aircraft: *mut AircraftClass =
                                            (unit as *mut AircraftClass);
                                        if (!((*(*aircraft).Class).IsFixedWing))
                                            && (!(unsafe {
                                                AircraftClass::Is_LZ_Clear(
                                                    &raw const (*(aircraft).cast_const()),
                                                    target,
                                                )
                                            }))
                                        {
                                            target = (unsafe {
                                                AircraftClass::New_LZ(
                                                    &raw const (*(aircraft).cast_const()),
                                                    target,
                                                    true,
                                                )
                                            });
                                        }
                                    }
                                    (unsafe {
                                        FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), target)
                                    });
                                }
                                finished = false;
                            } else {
                                if (((*unit).Mission as i32) == (MissionType_MISSION_MOVE as i32))
                                    && (!(unsafe { Target_Legal_35((*unit).NavCom) }))
                                {
                                    (unsafe { FootClass::Enter_Idle_Mode(&raw mut (*(unit as *mut FootClass))) });
                                }
                            }
                        }
                    }
                    unit = (*unit).Member;
                }
            } else {
                finished = false;
            }
        }
        if (finished) && ((*this).get_IsMoving() != 0) {
            (*this).set_IsNextMission( (true as u32));
        }
    }
pub unsafe fn Lagging_Units(this: *mut Self) -> bool {
        let mut unit: *mut FootClass = (*this).Member;
        let mut lag: bool = false;
        if !((*this).get_IsLagging() != 0) {
            return (false);
        }
        'loop_: while !(unit).is_null() {
            if !((*unit).IsInLimbo != 0) {
                if ((unsafe {
                    ObjectClass::Distance_7(&raw const (*(unit as *const ObjectClass)), (*this).ObjectiveCenter)
                }) > (2))
                {
                    if ((((*unit).Mission as i32) != (MissionType_MISSION_MOVE as i32))
                        || (!(unsafe { Target_Legal_35((*unit).NavCom) })))
                        || ((unsafe {
                            Distance_17(
                                (unsafe { As_Cell_39((*unit).NavCom) }),
                                (*this).ObjectiveCenter,
                            )
                        }) > (2))
                    {
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)), MissionType_MISSION_MOVE)
                        });
                        (unsafe {
                            FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)),
                                (unsafe { As_Target_36((*this).ObjectiveCenter) }),
                            )
                        });
                    }
                    lag = true;
                } else {
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)), MissionType_MISSION_GUARD)
                    });
                    (unsafe { FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (0_u16)) });
                }
            }
            unit = (*unit).Member;
        }
        (*this).set_IsLagging( (lag as u32));
        return (lag);
    }
pub unsafe fn Coordinate_Unload(this: *mut Self) {
        let mut unit: *mut FootClass = (*this).Member;
        let mut finished: bool = true;
        'loop_: while !(unit).is_null() {
            (unsafe { TeamClass::Coordinate_Conscript(this, unit) });
            if ((*unit).IsInitiated != 0) && (!((*unit).IsInLimbo != 0)) {
                if (unsafe { FootClass::Is_Something_Attached(&raw const (*(unit).cast_const())) })
                {
                    if ((*unit).IsALoaner != 0) {
                        (unsafe { TeamClass::Remove(this, unit, -1_i32) });
                        (unsafe { MissionClass::Commence(&raw mut (*(unit as *mut MissionClass))) });
                        (unsafe {
                            MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                MissionType_MISSION_UNLOAD,
                            )
                        });
                        (unsafe {
                            FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (*this).Target)
                        });
                    } else {
                        if (((*unit).Mission as i32) != (MissionType_MISSION_UNLOAD as i32)) {
                            (unsafe {
                                MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)),
                                    MissionType_MISSION_UNLOAD,
                                )
                            });
                            (unsafe {
                                FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)), (*this).Target)
                            });
                        }
                    }
                    finished = false;
                }
            }
            unit = (*unit).Member;
        }
        if finished {
            (*this).set_IsNextMission( (true as u32));
        }
    }
pub unsafe fn Coordinate_Conscript(this: *mut Self, mut unit: *mut FootClass) {
        if ((!(unit).is_null()) && (!((*unit).IsInitiated != 0))) && (!((*unit).IsInLimbo != 0)) {
            if ((unsafe { ObjectClass::Distance_7(&raw const (*(unit as *const ObjectClass)), (*this).Center) }) > (2)) {
                if !(unsafe { Target_Legal_35((*unit).NavCom) }) {
                    (unsafe {
                        MissionClass::Assign_Mission(&raw mut (*(unit as *mut MissionClass)), MissionType_MISSION_MOVE)
                    });
                    (unsafe { TechnoClass::Assign_Target(&raw mut (*(unit as *mut TechnoClass)), (0_u16)) });
                    (unsafe {
                        FootClass::Assign_Destination(&raw mut (*(unit as *mut FootClass)),
                            (unsafe { As_Target_36((*this).Center) }),
                        )
                    });
                }
            } else {
                (*unit).IsInitiated = (true as u32);
            }
        }
    }
pub unsafe fn Is_A_Member(this: *const Self, mut who: *const c_void) -> bool {
        let mut unit: *mut FootClass = (*this).Member;
        'loop_: while !(unit).is_null() {
            if ((unit as *const c_void) == (who)) {
                return (true);
            }
            unit = (*unit).Member;
        }
        return (false);
    }
pub unsafe fn Suspend_Teams(mut priority: i32) {
        {
            let mut index: i32 = 0;
            'loop_: while ((index)
                < (unsafe {
                    TeamHeap::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_27)),
                    )
                }))
            {
                'for_body: {
                    let mut team: *mut TeamClass = (unsafe {
                        TeamHeap::Ptr(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_27)),
                            index,
                        )
                    });
                    if (!(team).is_null()) && (((*(*team).Class).RecruitPriority) < (priority)) {
                        let mut unit: *mut FootClass = (*team).Member;
                        'loop__3: while !((*team).Member).is_null() {
                            (unsafe {
                                let _obj: *mut FootClass = (*team).Member;
                                TeamClass::Remove(&raw mut (*team), _obj, -1_i32)
                            });
                        }
                        (*team).set_IsAltered( (true as u32));
                        (unsafe {
                            TCountDownTimerClass::operator_assign_11(
                                &raw mut (*team).SuspendTimer,
                                (((15) * (60)) * (2)),
                            )
                        });
                        (*team).set_Suspended( (true as u32));
                    }
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn What_Am_I(&self) -> RTTIType {
        return RTTIType_RTTI_TEAM;
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Number_32_SyncCell<T>(T);
impl<T> std::ops::Deref for Number_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Number_32_SyncCell<T> {}
unsafe impl<T> Send for Number_32_SyncCell<T> {}

pub unsafe fn __static_init_Number_32() -> Number_32_SyncCell<[u8; 60]> {
    Number_32_SyncCell(unsafe {  [0_u8; 60]
    })
}

/// The static, initialised exactly once.
pub static Number_32: std::sync::OnceLock<Number_32_SyncCell<[u8; 60]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Number_32_get() -> &'static [u8; 60] {
    &Number_32.get_or_init(|| unsafe { __static_init_Number_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Number_32_get_mut() -> &'static mut [u8; 60] {
    let cell = Number_32.get_or_init(|| unsafe { __static_init_Number_32() });
    &mut (*(cell as *const Number_32_SyncCell<[u8; 60]> as *mut Number_32_SyncCell<[u8; 60]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Success_33_SyncCell<T>(T);
impl<T> std::ops::Deref for Success_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Success_33_SyncCell<T> {}
unsafe impl<T> Send for Success_33_SyncCell<T> {}

pub unsafe fn __static_init_Success_33() -> Success_33_SyncCell<[u8; 60]> {
    Success_33_SyncCell(unsafe {  [0_u8; 60]
    })
}

/// The static, initialised exactly once.
pub static Success_33: std::sync::OnceLock<Success_33_SyncCell<[u8; 60]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Success_33_get() -> &'static [u8; 60] {
    &Success_33.get_or_init(|| unsafe { __static_init_Success_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Success_33_get_mut() -> &'static mut [u8; 60] {
    let cell = Success_33.get_or_init(|| unsafe { __static_init_Success_33() });
    &mut (*(cell as *const Success_33_SyncCell<[u8; 60]> as *mut Success_33_SyncCell<[u8; 60]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct VTable_34_SyncCell<T>(T);
impl<T> std::ops::Deref for VTable_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for VTable_34_SyncCell<T> {}
unsafe impl<T> Send for VTable_34_SyncCell<T> {}

pub unsafe fn __static_init_VTable_34() -> VTable_34_SyncCell<*mut c_void> {
    VTable_34_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static VTable_34: std::sync::OnceLock<VTable_34_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn VTable_34_get() -> &'static *mut c_void {
    &VTable_34.get_or_init(|| unsafe { __static_init_VTable_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn VTable_34_get_mut() -> &'static mut *mut c_void {
    let cell = VTable_34.get_or_init(|| unsafe { __static_init_VTable_34() });
    &mut (*(cell as *const VTable_34_SyncCell<*mut c_void> as *mut VTable_34_SyncCell<*mut c_void>)).0
}

pub unsafe fn __cpp2rust_init_globals() {
    *Number_32_get();
    *Success_33_get();
    *VTable_34_get();
}
// ---- globals, heaps, target registry, stub out-of-line methods (patch-restored) ----
pub static mut Frame_18: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut ScenarioInit_20: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Waypoint_21: std::cell::LazyCell<[i16; 28]> = std::cell::LazyCell::new(|| [0; 28]);
pub static mut CNC_Rec_22: std::cell::LazyCell<[CNCRec; 512]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_RecN_23: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Map_26: std::cell::LazyCell<Box<MapClass>> = std::cell::LazyCell::new(|| Box::new(unsafe { std::mem::zeroed() }));
pub static mut Teams_27: std::cell::LazyCell<TeamHeap> = std::cell::LazyCell::new(|| TeamHeap { Active: [false; 64] });
pub static mut TeamTypes_28: std::cell::LazyCell<TeamTypeHeap> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Buildings_29: std::cell::LazyCell<CNCList_BuildingClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Infantry_30: std::cell::LazyCell<CNCList_InfantryClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut Units_31: std::cell::LazyCell<CNCList_UnitClass_> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_Houses_40: std::cell::LazyCell<[HouseClass; 10]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_TeamPool_46: std::cell::LazyCell<[TeamClass; 64]> = std::cell::LazyCell::new(|| unsafe { std::mem::zeroed() });
pub static mut CNC_TargetReg_47: std::cell::LazyCell<Box<[*mut ObjectClass; 131072]>> = std::cell::LazyCell::new(|| Box::new([std::ptr::null_mut(); 131072]));
pub static mut CNC_GameActive_48: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| true);
impl TeamHeap {
    pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        let pool = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TeamPool_46);
        for i in 0..64 { if !(*this).Active[i] { (*this).Active[i] = true; return &raw mut pool[i] as *mut c_void; } }
        std::ptr::null_mut()
    }
    pub unsafe fn Free(this: *mut Self, p: *mut TeamClass) -> i32 {
        let id = TeamHeap::ID(this as *const Self, p);
        if id >= 0 { (*this).Active[id as usize] = false; }
        0
    }
    pub unsafe fn Free_All(this: *mut Self) { for i in 0..64 { (*this).Active[i] = false; } }
    pub unsafe fn Count(this: *const Self) -> i32 { let mut n = 0; for i in 0..64 { if (*this).Active[i] { n += 1; } } n }
    pub unsafe fn Ptr(this: *const Self, index: i32) -> *mut TeamClass {
        let pool = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TeamPool_46);
        let mut n = -1;
        for i in 0..64 { if (*this).Active[i] { n += 1; if n == index { return &raw mut pool[i]; } } }
        std::ptr::null_mut()
    }
    pub unsafe fn ID(this: *const Self, p: *const TeamClass) -> i32 {
        let pool = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TeamPool_46);
        for i in 0..64 { if &raw const pool[i] == p { return i as i32; } }
        -1
    }
}
pub unsafe fn CNC_Register_41(mut obj: *mut ObjectClass) {
    if obj.is_null() { return; }
    let kind = CNC_KindOf_0((*obj).RTTI) as usize;
    let id = (*obj).ID;
    if kind < 32 && id >= 0 && id < 4096 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TargetReg_47))[kind * 4096 + id as usize] = obj;
    }
}
pub unsafe fn CNC_FindTarget_42(mut target: u16) -> *mut ObjectClass {
    let kind = Target_Kind_4(target) as usize;
    let id = Target_Value_3(target);
    if kind >= 32 || id < 0 || id >= 4096 { return std::ptr::null_mut(); }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TargetReg_47))[kind * 4096 + id as usize]
}
pub unsafe fn As_Techno_38(mut target: u16, mut check_active: bool) -> *mut TechnoClass {
    let obj = CNC_FindTarget_42(target);
    if obj.is_null() { return std::ptr::null_mut(); }
    if check_active && (*obj).IsActive == 0 { return std::ptr::null_mut(); }
    obj as *mut TechnoClass
}
pub unsafe fn Target_Legal_35(mut target: u16) -> bool {
    if target == 0 { return false; }
    if Is_Target_Cell_5(target) { return true; }
    let obj = CNC_FindTarget_42(target);
    if !obj.is_null() { return (*obj).IsActive != 0; }
    true
}
pub unsafe fn As_Coord_43(mut target: u16) -> u32 {
    if !Target_Legal_35(target) { return 0; }
    if Is_Target_Cell_5(target) { return Cell_Coord_13(Target_Value_3(target) as i16); }
    let obj = CNC_FindTarget_42(target);
    if !obj.is_null() { return ObjectClass::Target_Coord(&raw const (*(obj as *const ObjectClass))); }
    0
}
pub unsafe fn As_Cell_39(mut target: u16) -> i16 { Coord_Cell_14(As_Coord_43(target)) }
pub unsafe fn As_Target_36(mut cell: i16) -> u16 { Build_Target_2(KindType_KIND_CELL as i32, cell as i32) }
pub unsafe fn As_Target_45(mut coord: u32) -> u16 { Build_Target_2(KindType_KIND_CELL as i32, Coord_Cell_14(coord) as i32) }
pub unsafe fn Random_Pick_37(mut _low: i32, mut _high: i32) -> i32 { _low }
pub unsafe fn sqrt_16(mut x: f64) -> f64 { x.sqrt() }
impl HouseClass {
    pub unsafe fn As_Pointer(mut h: HousesType) -> *mut HouseClass {
        if (h as i32) < 0 || (h as i32) >= 10 { return std::ptr::null_mut(); }
        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CNC_Houses_40))[(h as i32) as usize]
    }
}
impl AbstractClass {
    pub unsafe fn Delete_This(this: *mut Self) {
        TeamClass::destruct(this as *mut TeamClass);
        TeamClass::operator_delete(this as *mut c_void);
    }
}
impl ObjectClass {
    pub unsafe fn Distance_5(this: *const Self, mut target: u16) -> i32 {
        Distance_15((*this).Coord, As_Coord_43(target))
    }
    pub unsafe fn Distance_6(this: *const Self, mut coord: u32) -> i32 {
        Distance_15((*this).Coord, coord)
    }
    pub unsafe fn Distance_7(this: *const Self, mut cell: i16) -> i32 {
        Distance_15((*this).Coord, Cell_Coord_13(cell))
    }
    pub unsafe fn Distance_8(this: *const Self, obj: *const AbstractClass) -> i32 {
        Distance_15((*this).Coord, ObjectClass::Target_Coord(obj as *const ObjectClass))
    }
}
impl TeamClass {
    /// Shipped ~TeamClass (TD TEAM.CPP:154), dropped by cpp2rust.
    /// The ID<0 guard deviates from the shipped unchecked index (the
    /// harness registers every type before creating a team).
    pub unsafe fn destruct(this: *mut Self) {
        let game_active = *std::cell::LazyCell::force_mut(&mut *&raw mut CNC_GameActive_48);
        if game_active && !((*this).Class).is_null() {
            let id = TeamTypeHeap::ID(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_28)), (*this).Class);
            if id >= 0 {
                let n = (*Number_32_get_mut())[id as usize];
                (*Number_32_get_mut())[id as usize] = n.wrapping_sub(1);
            }
            while !((*this).Member).is_null() {
                let m = (*this).Member;
                TeamClass::Remove(this, m, -1);
            }
            if (*(*this).Class).IsTransient != 0 && id >= 0 && (*Number_32_get_mut())[id as usize] == 0 {
                // shipped: delete (TeamTypeClass*)Class; Rust: leak (no free)
            }
        }
    }
}
impl TeamTypeClass {
    pub unsafe fn construct_default(this: *mut Self) {
        (*this).IsPrebuilt = 1; (*this).IsReinforcable = 1;
        (*this).RecruitPriority = 7; (*this).House = HousesType_HOUSE_NONE;
    }
}
impl TechnoTypeClass {
    pub unsafe fn construct_default(this: *mut Self) { (*this).Primary = WeaponType_WEAPON_NONE; }
}
impl HouseTypeClass {
    pub unsafe fn construct_default(this: *mut Self) { (*this).House = HousesType_HOUSE_NONE; }
}
