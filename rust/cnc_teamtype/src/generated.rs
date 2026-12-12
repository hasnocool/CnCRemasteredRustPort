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
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn min_0(mut a: i32, mut b: i32) -> i32 {
    return if ((a) < (b)) { a } else { b };
}
pub unsafe fn stricmp_1(mut a: *const c_char, mut b: *const c_char) -> i32 {
    if (!(!(a).is_null())) || (!(!(b).is_null())) {
        return if ((a) == (b)) {
            0
        } else {
            (if !(a).is_null() { 1 } else { -1_i32 })
        };
    }
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { cnc_tolower((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { cnc_tolower((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { cnc_tolower((((*a) as u8) as i32)) })
        - (unsafe { cnc_tolower((((*b) as u8) as i32)) }));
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
pub type InfantryType = c_char;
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
pub type UnitType = c_char;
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
pub type VesselType = c_char;
pub const VesselType_VESSEL_NONE: VesselType = -1;
pub const VesselType_VESSEL_SS: VesselType = 0;
pub const VesselType_VESSEL_DD: VesselType = 1;
pub const VesselType_VESSEL_CA: VesselType = 2;
pub const VesselType_VESSEL_TRANSPORT: VesselType = 3;
pub const VesselType_VESSEL_PT: VesselType = 4;
pub const VesselType_VESSEL_COUNT: VesselType = 5;
pub const VesselType_VESSEL_FIRST: VesselType = 0;
pub type AircraftType = c_char;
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
pub type MissionType = c_char;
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
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
}
impl TechnoTypeClass {
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).IRTTI;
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
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,

    pub Type: InfantryType,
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
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,

    pub Type: UnitType,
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
pub struct VesselTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,

    pub Type: VesselType,
}
impl Default for VesselTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,

    pub Type: AircraftType,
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
pub struct HouseTypeClass {
    pub House: HousesType,
    pub IniName: *const c_char,
    pub FullName: i32,
    pub Suffix: [c_char; 4],
}
impl HouseTypeClass {
    pub unsafe fn construct_1(this: *mut Self, mut h: HousesType, mut ini: *const c_char) {
        (&raw mut (*this).House).write(h);
        (&raw mut (*this).IniName).write(ini);
        (&raw mut (*this).FullName).write(0);
        (&raw mut (*this).Suffix).write([(0 as c_char); 4]);
        (*this).Suffix[(0) as usize] = ('\0' as c_char);
    }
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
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
pub struct TriggerTypeClass {
    pub IType: i32,
}
impl Default for TriggerTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerTypeClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub unsafe fn Is_Target_TriggerType_8(mut a: i32) -> bool {
    return (((unsafe { Target_Kind_4(a) }) as i32) == (RTTIType_RTTI_TRIGGERTYPE as i32));
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for TriggerCCPtr {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerCCPtr = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TeamClass {
    pub Class: *const TeamTypeClass,
    pub House: *mut HouseClass,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCINIClass {}
impl Default for CCINIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCINIClass = std::mem::zeroed();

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
pub type TeamMissionType = c_char;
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
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone, Default)]
pub struct TeamMissionClass {
    pub Mission: TeamMissionType,
    pub Data: anon_16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TeamMemberClass {
    pub Quantity: i32,
    pub Class: *const TechnoTypeClass,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AbstractTypeClass {
    pub IniName: [c_char; 9],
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
        mut ini: *const c_char,
    ) {
        (&raw mut (*this).IniName).write([(0 as c_char); 9]);
        (&raw mut (*this).Name).write(name);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).IRTTI).write(rtti);
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 9]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
    pub unsafe fn Set_Name(this: *const Self, mut buf: *const c_char) {
        (unsafe {
            let ___dest: *mut c_char = ((*this).IniName.as_ptr() as *mut c_char);
            let ___n: usize = ::std::mem::size_of::<[c_char; 9]>();
            cnc_strncpy(___dest, buf, ___n)
        });
        (*(&raw const (*this).IniName
            [((::std::mem::size_of::<[c_char; 9]>() as usize).wrapping_sub(1_usize))])
            .cast_mut()) = ('\0' as c_char);
    }
    pub unsafe fn What_Am_I(this: *const Self) -> RTTIType {
        return (*this).IRTTI;
    }
    pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return (*this).Name;
    }
}
impl Default for AbstractTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AbstractTypeClass = std::mem::zeroed();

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
#[derive(Clone)]
pub struct TeamTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub ID: i32,
    pub IRTTI: RTTIType,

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
pub unsafe fn INI_Name() -> *mut c_char {
        return (c"TeamTypes".as_ptr()).cast_mut();
    }
pub unsafe fn Init() {
        (unsafe {
            TeamTypeHeap::Free_All(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
            )
        });
    }
pub unsafe fn As_Pointer(mut name: *const c_char) -> *mut TeamTypeClass {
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
pub unsafe fn Mission_From_Name(mut name: *const c_char) -> TeamMissionType {
        if !(name).is_null() {
            {
                let mut order: TeamMissionType = TeamMissionType_TMISSION_FIRST;
                'loop_: while ((order as i32) < (TeamMissionType_TMISSION_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_1(
                                (*TMissions_18_get_mut())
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
pub unsafe fn Name_From_Mission(mut order: TeamMissionType) -> *const c_char {
        assert!(((order as u32) < (TeamMissionType_TMISSION_COUNT as u32)));
        return ((*TMissions_18_get_mut())[(order) as usize]);
    }
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        let mut ptr: *mut c_void = (unsafe {
            TeamTypeHeap::Allocate(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
            )
        });
        if !(ptr).is_null() {
            (*(ptr as *mut TeamTypeClass)).IsActive = (true as u32);
        }
        return (ptr);
    }
pub unsafe fn operator_delete(mut ptr: *mut c_void) {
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
pub unsafe fn Create_One_Of(this: *const Self) -> *mut TeamClass {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_7)) != 0)
            || (((*this).Number) < ((*this).MaxAllowed as i32))
        {
            return ({
                let mut __p: *mut TeamClass = Box::leak(Box::new(std::mem::zeroed()));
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
                        cnc_team_delete(team);
                        index.postfix_dec();
                    }
                }
                index.postfix_inc();
            }
        }
    }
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
pub unsafe fn From_Name(mut name: *const c_char) -> *mut TeamTypeClass {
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
pub unsafe fn Read_INI(ini: *mut CCINIClass) {
        let mut team: *mut TeamTypeClass = std::ptr::null_mut();
        let mut buf: [c_char; 500] = [(0 as c_char); 500];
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
                        let mut __p: *mut TeamTypeClass = TeamTypeHeap::Allocate(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19))) as *mut TeamTypeClass; if !__p.is_null() { TeamTypeClass::construct_0(__p); (*__p).IsActive = 1; }

                        __p
                    };
                    if !((team).is_null()) {
                        let mut entry: *const c_char = (unsafe {
                            CCINIClass::Get_Entry(
                                &raw mut (*ini),
                                (unsafe { TeamTypeClass::INI_Name() }).cast_const(),
                                index,
                            )
                        });
                        (unsafe {
                            let _buf: *mut c_char = buf.as_mut_ptr();
                            let _len: i32 = (::std::mem::size_of::<[c_char; 500]>() as i32);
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
                                (entry as *mut c_char),
                                buf.as_mut_ptr(),
                            )
                        });
                    }
                }
                index.postfix_inc();
            }
        }
    }
pub unsafe fn Fill_In(
        this: *mut Self,
        mut name: *mut c_char,
        mut entry: *mut c_char,
    ) {
        assert!(
            ((unsafe {
                TeamTypeHeap::ID(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
                    (this).cast_const(),
                )
            }) == ((*this).ID))
        );
        (unsafe { AbstractTypeClass::Set_Name(this as *const AbstractTypeClass, (name).cast_const()) });
        (*this).House =
            ((unsafe { cnc_atoi((unsafe { strtok_27(entry, c",".as_ptr()) }).cast_const()) })
                as HousesType);
        let mut code: i32 = 0_i32;
        'switch: {
            match { (*std::cell::LazyCell::force_mut(&mut *&raw mut NewINIFormat_6)) } {
                __v if __v == 0 || __v == 1 => {
                    (*this).IsRoundAbout = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as u32);
                    (*this).IsSuicide = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as u32);
                    (*this).IsAutocreate = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as u32);
                    (*this).IsPrebuilt = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as u32);
                    (*this).IsReinforcable = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }) as u32);
                    break 'switch;
                }
                _ => {
                    code = (unsafe {
                        cnc_atoi(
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
            cnc_atoi((unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        });
        (*this).InitNum = ((unsafe {
            cnc_atoi((unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u8);
        (*this).MaxAllowed = ((unsafe {
            cnc_atoi((unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        }) as u8);
        (*this).Origin = (unsafe {
            cnc_atoi((unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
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
                                cnc_atoi(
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
            cnc_atoi((unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).ClassCount)) {
                'for_body: {
                    let mut p1: *mut c_char =
                        (unsafe { strtok_27(std::ptr::null_mut(), c",:".as_ptr()) });
                    let mut p2: *mut c_char =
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
                                (unsafe { cnc_atoi((p2).cast_const()) });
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
            cnc_atoi((unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) }).cast_const())
        });
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).MissionCount)) {
                'for_body: {
                    (*this).MissionList[(index) as usize].Mission = ((unsafe {
                        cnc_atoi(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",:".as_ptr()) })
                                .cast_const(),
                        )
                    })
                        as TeamMissionType);
                    (*this).MissionList[(index) as usize].Data.Value = (unsafe {
                        cnc_atoi(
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
                        cnc_atoi(
                            (unsafe { strtok_27(std::ptr::null_mut(), c",".as_ptr()) })
                                .cast_const(),
                        )
                    }),
                )
            });
        }
    }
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
                    let mut buf: [c_char; 256] = [(0 as c_char); 256];
                    buf[(0) as usize] = (0 as c_char);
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
pub unsafe fn Build_INI_Entry(this: *mut Self, mut buf: *mut c_char) {
        let mut code: i32 = 0;
        code |= if ((*this).IsRoundAbout != 0) { 1 } else { 0 };
        code |= if ((*this).IsSuicide != 0) { 2 } else { 0 };
        code |= if ((*this).IsAutocreate != 0) { 4 } else { 0 };
        code |= if ((*this).IsPrebuilt != 0) { 8 } else { 0 };
        code |= if ((*this).IsReinforcable != 0) { 16 } else { 0 };
        (unsafe {
            cnc_sprintf(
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
        buf = (buf).wrapping_add(cnc_strlen((buf).cast_const()) as usize);
        (unsafe {
            cnc_sprintf(
                buf,
                c",%d".as_ptr(),
                Box::new([((*this).ClassCount).into()]),
            )
        });
        buf = (buf).wrapping_add(cnc_strlen((buf).cast_const()) as usize);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).ClassCount)) {
                'for_body: {
                    (unsafe {
                        cnc_sprintf(
                            buf,
                            c",%s:%d".as_ptr(),
                            Box::new([
                                CrtArg::Str((*(*this).Members[(i) as usize].Class).IniName.as_ptr()),
                                ((*this).Members[(i) as usize].Quantity).into(),
                            ]),
                        )
                    });
                    buf = (buf).wrapping_add(cnc_strlen((buf).cast_const()) as usize);
                }
                i.postfix_inc();
            }
        }
        (unsafe {
            cnc_sprintf(
                buf,
                c",%d".as_ptr(),
                Box::new([((*this).MissionCount).into()]),
            )
        });
        buf = (buf).wrapping_add(cnc_strlen((buf).cast_const()) as usize);
        {
            let mut i: i32 = 0;
            'loop_: while ((i) < ((*this).MissionCount)) {
                'for_body: {
                    (unsafe {
                        cnc_sprintf(
                            buf,
                            c",%d:%d".as_ptr(),
                            Box::new([
                                ((*this).MissionList[(i) as usize].Mission as i32).into(),
                                ((*this).MissionList[(i) as usize].Data.Value).into(),
                            ]),
                        )
                    });
                    buf = (buf).wrapping_add(cnc_strlen((buf).cast_const()) as usize);
                }
                i.postfix_inc();
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone)]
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
#[derive(Copy, Clone)]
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
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TeamMissions_22_SyncCell<T>(T);
impl<T> std::ops::Deref for TeamMissions_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TeamMissions_22_SyncCell<T> {}
unsafe impl<T> Send for TeamMissions_22_SyncCell<T> {}

unsafe fn __static_init_TeamMissions_22() -> TeamMissions_22_SyncCell<[TeamMissionClass; 17]> {
    TeamMissions_22_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static TeamMissions_22: std::sync::OnceLock<TeamMissions_22_SyncCell<[TeamMissionClass; 17]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TeamMissions_22_get() -> &'static [TeamMissionClass; 17] {
    &TeamMissions_22.get_or_init(|| unsafe { __static_init_TeamMissions_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TeamMissions_22_get_mut() -> &'static mut [TeamMissionClass; 17] {
    let cell = TeamMissions_22.get_or_init(|| unsafe { __static_init_TeamMissions_22() });
    &mut (*(cell as *const TeamMissions_22_SyncCell<[TeamMissionClass; 17]> as *mut TeamMissions_22_SyncCell<[TeamMissionClass; 17]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TMissions_18_SyncCell<T>(T);
impl<T> std::ops::Deref for TMissions_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TMissions_18_SyncCell<T> {}
unsafe impl<T> Send for TMissions_18_SyncCell<T> {}

unsafe fn __static_init_TMissions_18() -> TMissions_18_SyncCell<[*const c_char; 17]> {
    TMissions_18_SyncCell(unsafe {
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

    })
}

/// The static, initialised exactly once.
pub static TMissions_18: std::sync::OnceLock<TMissions_18_SyncCell<[*const c_char; 17]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TMissions_18_get() -> &'static [*const c_char; 17] {
    &TMissions_18.get_or_init(|| unsafe { __static_init_TMissions_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TMissions_18_get_mut() -> &'static mut [*const c_char; 17] {
    let cell = TMissions_18.get_or_init(|| unsafe { __static_init_TMissions_18() });
    &mut (*(cell as *const TMissions_18_SyncCell<[*const c_char; 17]> as *mut TMissions_18_SyncCell<[*const c_char; 17]>)).0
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

pub unsafe fn __cpp2rust_init_globals() {
    *TeamMissions_22_get();
    *TMissions_18_get();
}
// ---- heap storage, globals, INI store, type tables (patch-restored) ----
pub static mut CNC_TT_STORAGE: std::cell::LazyCell<[TeamTypeClass; 60]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|_| unsafe { std::mem::zeroed::<TeamTypeClass>() }));
fn cnc_tt_heap_init() -> TeamTypeHeap {
    let mut h = TeamTypeHeap::default();
    unsafe {
        let storage = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TT_STORAGE);
        for i in 0..60 { h.Slots[i] = &raw mut storage[i]; h.Active[i] = false; }
    }
    h
}
pub static mut CNC_TRIGGER_STORAGE: std::cell::LazyCell<[TriggerTypeClass; 64]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|_| TriggerTypeClass::default()));
fn cnc_trigger_heap_init() -> TriggerTypeHeap {
    let mut h = TriggerTypeHeap::default();
    unsafe {
        let storage = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_TRIGGER_STORAGE);
        for i in 0..64 { h.Slots[i] = &raw mut storage[i]; }
    }
    h
}
pub static mut TeamTypes_19: std::cell::LazyCell<TeamTypeHeap> =
    std::cell::LazyCell::new(|| cnc_tt_heap_init());
pub static mut TriggerTypes_20: std::cell::LazyCell<TriggerTypeHeap> =
    std::cell::LazyCell::new(|| cnc_trigger_heap_init());
pub static mut Teams_21: std::cell::LazyCell<TeamHeap> =
    std::cell::LazyCell::new(|| TeamHeap::default());
pub static mut ScenarioInit_7: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut NewINIFormat_6: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
impl TeamTypeHeap {
    pub unsafe fn Allocate(this: *mut Self) -> *mut c_void {
        for i in 0..60 { if !(*this).Active[i] { (*this).Active[i] = true; return (*this).Slots[i] as *mut c_void; } }
        std::ptr::null_mut()
    }
    pub unsafe fn Free(this: *mut Self, p: *mut TeamTypeClass) -> i32 {
        let id = TeamTypeHeap::ID(this as *const Self, p);
        if id >= 0 { (*this).Active[id as usize] = false; }
        0
    }
    pub unsafe fn Free_All(this: *mut Self) {
        for i in 0..60 { (*this).Active[i] = false; }
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        let mut n = 0; for i in 0..60 { if (*this).Active[i] { n += 1; } } n
    }
    pub unsafe fn Ptr(this: *const Self, index: i32) -> *mut TeamTypeClass {
        let mut n = -1;
        for i in 0..60 { if (*this).Active[i] { n += 1; if n == index { return (*this).Slots[i]; } } }
        std::ptr::null_mut()
    }
    pub unsafe fn ID(this: *const Self, p: *const TeamTypeClass) -> i32 {
        for i in 0..60 { if (*this).Slots[i] as *const TeamTypeClass == p { return i as i32; } }
        -1
    }
}
impl TriggerTypeHeap {
    pub unsafe fn Ptr(this: *const Self, id: i32) -> *mut TriggerTypeClass {
        if id < 0 || id >= 64 { return std::ptr::null_mut(); }
        (*this).Slots[id as usize]
    }
    pub unsafe fn Logical_ID(this: *const Self, t: *const TriggerCCPtr) -> i32 {
        (*t).ID
    }
    pub unsafe fn ID(this: *const Self, p: *const TriggerTypeClass) -> i32 {
        for i in 0..64 { if (*this).Slots[i] as *const TriggerTypeClass == p { return i as i32; } }
        -1
    }
}
impl TeamHeap {
    pub unsafe fn Unregister(this: *mut Self, p: *mut TeamClass) {
        for i in 0..(*this).ActiveCount as usize {
            if (*this).P[i] == p {
                for j in i..((*this).ActiveCount as usize - 1) { (*this).P[j] = (*this).P[j + 1]; }
                (*this).ActiveCount -= 1;
                break;
            }
        }
    }
}
pub unsafe fn cnc_team_delete(p: *mut TeamClass) {
    if p.is_null() { return; }
    let teams = std::cell::LazyCell::force_mut(&mut *&raw mut Teams_21);
    TeamHeap::Unregister(teams as *mut TeamHeap, p);
    let _ = Box::from_raw(p);
}
pub unsafe fn CNC_TriggerType_ID_9(p: *const TriggerTypeClass) -> i32 {
    TriggerTypeHeap::ID(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_20)), p)
}
pub unsafe fn As_TriggerType_25(a: i32) -> *mut TriggerTypeClass {
    if !Is_Target_TriggerType_8(a) { return std::ptr::null_mut(); }
    TriggerTypeHeap::Ptr(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_20)), Target_Value_5(a) as i32)
}
impl TeamTypeClass {
    /// Shipped default ctor (TEAMTYPE.CPP:162), dropped by cpp2rust.
    pub unsafe fn construct_0(this: *mut Self) {
        AbstractTypeClass::construct_1(this as *mut AbstractTypeClass, RTTIType_RTTI_TEAMTYPE,
            TeamTypeHeap::ID(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)), this), 0, c"".as_ptr());
        (*this).IsRoundAbout = 0; (*this).IsSuicide = 0; (*this).IsAutocreate = 0;
        (*this).IsPrebuilt = 1; (*this).IsReinforcable = 1; (*this).IsTransient = 0;
        (*this).RecruitPriority = 7; (*this).InitNum = 0; (*this).MaxAllowed = 0;
        (*this).Fear = 0; (*this).House = HousesType_HOUSE_NONE; (*this).Trigger.ID = -1;
        (*this).Origin = -1; (*this).Number = 0; (*this).MissionCount = 0; (*this).ClassCount = 0;
        for i in 0..5 { (*this).Members[i].Class = std::ptr::null(); (*this).Members[i].Quantity = 0; }
    }
}
impl TeamClass {
    pub unsafe fn construct_1(this: *mut Self, cls: *const TeamTypeClass, house: *mut HouseClass) {
        (*this).Class = cls; (*this).House = house;
        CNC_TEAM_REC_A[CNC_TEAM_REC_N] = this as *mut c_void;
        CNC_TEAM_REC_B[CNC_TEAM_REC_N] = cls as *mut c_void;
        if CNC_TEAM_REC_N < 63 { CNC_TEAM_REC_N += 1; }
    }
}
pub static mut CNC_TEAM_REC_A: [*mut c_void; 64] = [std::ptr::null_mut(); 64];
pub static mut CNC_TEAM_REC_B: [*mut c_void; 64] = [std::ptr::null_mut(); 64];
pub static mut CNC_TEAM_REC_N: usize = 0;
// strtok (C semantics, static state)
pub static mut CNC_STRTOK_SAVE: *mut c_char = std::ptr::null_mut();
pub unsafe fn strtok_27(mut s: *mut c_char, delim: *const c_char) -> *mut c_char {
    if s.is_null() { s = CNC_STRTOK_SAVE; }
    if s.is_null() || (*s) == 0 { CNC_STRTOK_SAVE = std::ptr::null_mut(); return std::ptr::null_mut(); }
    let start = s;
    while (*s) != 0 && !std::ffi::CStr::from_ptr(delim).to_bytes().contains(&((*s) as u8)) { s = s.add(1); }
    if (*s) != 0 {
        *s = 0;
        CNC_STRTOK_SAVE = s.add(1);
    } else { CNC_STRTOK_SAVE = s; }
    start
}
// Random_Pick (stub-scripted; default returns low bound)
pub static mut CNC_RANDOM_PICK_VALUE: i32 = 0;
pub static mut CNC_RANDOM_PICK_SET: bool = false;
pub unsafe fn Random_Pick_23(low: i32, high: i32) -> i32 {
    if high < low { return low; }
    let mut v = if CNC_RANDOM_PICK_SET { CNC_RANDOM_PICK_VALUE } else { low };
    if v < low { v = low; }
    if v > high { v = high; }
    v
}

// INI store (CCINIClass backing; C++ stub uses strcmp)
pub struct CncIniEntry { pub Section: [c_char; 32], pub Entry: [c_char; 64], pub Value: [c_char; 512], pub Used: bool }
pub static mut CNC_INI_STORE: std::cell::LazyCell<[CncIniEntry; 128]> = std::cell::LazyCell::new(|| {
    [const { CncIniEntry { Section: [0; 32], Entry: [0; 64], Value: [0; 512], Used: false } }; 128]
});
unsafe fn cnc_ini_copy(dst: *mut c_char, cap: usize, src: *const c_char) {
    let mut i = 0;
    if !src.is_null() { while i + 1 < cap && (*src.add(i)) != 0 { *dst.add(i) = *src.add(i); i += 1; } }
    *dst.add(i) = 0;
}
unsafe fn cnc_ini_eq(a: *const c_char, b: *const c_char) -> bool {
    if a.is_null() || b.is_null() { return a == b; }
    let mut i = 0;
    loop {
        if (*a.add(i)) != (*b.add(i)) { return false; }
        if (*a.add(i)) == 0 { return true; }
        i += 1;
    }
}
unsafe fn cnc_ini_find(section: *const c_char, entry: *const c_char) -> i32 {
    let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
    for i in 0..128 {
        if store[i].Used && cnc_ini_eq(store[i].Section.as_ptr(), section) && cnc_ini_eq(store[i].Entry.as_ptr(), entry) { return i as i32; }
    }
    -1
}
pub unsafe fn CNC_INI_Set(section: *const c_char, entry: *const c_char, value: *const c_char) {
    let mut idx = cnc_ini_find(section, entry);
    let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
    if idx < 0 { for j in 0..128 { if !store[j].Used { idx = j as i32; break; } } }
    if idx < 0 { return; }
    let e = &mut store[idx as usize];
    e.Used = true;
    cnc_ini_copy(e.Section.as_mut_ptr(), 32, section);
    cnc_ini_copy(e.Entry.as_mut_ptr(), 64, entry);
    cnc_ini_copy(e.Value.as_mut_ptr(), 512, value);
}
pub unsafe fn CNC_INI_ClearAll() {
    let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
    for i in 0..128 { store[i].Used = false; }
}
impl CCINIClass {
    pub unsafe fn Entry_Count(this: *mut Self, section: *const c_char) -> i32 {
        let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
        let mut n = 0;
        for i in 0..128 { if store[i].Used && cnc_ini_eq(store[i].Section.as_ptr(), section) { n += 1; } }
        n
    }
    pub unsafe fn Get_Entry(this: *mut Self, section: *const c_char, index: i32) -> *const c_char {
        let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
        let mut n = -1;
        for j in 0..128 {
            if store[j].Used && cnc_ini_eq(store[j].Section.as_ptr(), section) {
                n += 1;
                if n == index { return store[j].Entry.as_ptr(); }
            }
        }
        c"".as_ptr()
    }
    pub unsafe fn Get_String(this: *mut Self, section: *const c_char, entry: *const c_char, def: *const c_char, buf: *mut c_char, len: i32) -> bool {
        let idx = cnc_ini_find(section, entry);
        let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
        let v = if idx >= 0 { store[idx as usize].Value.as_ptr() } else if !def.is_null() { def } else { c"".as_ptr() };
        if !buf.is_null() && len > 0 { cnc_ini_copy(buf, len as usize, v); }
        idx >= 0
    }
    pub unsafe fn Clear(this: *mut Self, section: *const c_char) {
        let store = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INI_STORE);
        for i in 0..128 { if store[i].Used && cnc_ini_eq(store[i].Section.as_ptr(), section) { store[i].Used = false; } }
    }
    pub unsafe fn Put_String(this: *mut Self, section: *const c_char, entry: *const c_char, value: *const c_char) -> bool {
        CNC_INI_Set(section, entry, value);
        true
    }
}
// type tables
fn cnc_mk_techno(name: &[u8], rtti: RTTIType, itype: i32) -> TechnoTypeClass {
    let mut t = TechnoTypeClass::default();
    let mut i = 0; while i < name.len() && i < 8 { t.IniName[i] = name[i] as c_char; i += 1; }
    t.IRTTI = rtti; t.IType = itype; t
}
pub static mut CNC_INF_TABLE: std::cell::LazyCell<[InfantryTypeClass; 24]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 24] = [b"E1", b"E2", b"E3", b"E4", b"ENGY", b"TANY", b"SPY", b"THIEF", b"MEDIC", b"GENERAL", b"DOG", b"C1", b"C2", b"C3", b"C4", b"C5", b"C6", b"C7", b"C8", b"C9", b"C10", b"EINSTEIN", b"DELPHI", b"CHAN"];
    let mut a = [InfantryTypeClass::default(); 24];
    for i in 0..24 { a[i].IniName = cnc_mk_techno(names[i], RTTIType_RTTI_INFANTRYTYPE, i as i32).IniName; a[i].IRTTI = RTTIType_RTTI_INFANTRYTYPE; a[i].IType = i as i32; a[i].Type = i as InfantryType; }
    a
});
pub static mut CNC_UNIT_TABLE: std::cell::LazyCell<[UnitTypeClass; 14]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 14] = [b"HTNK", b"MTNK", b"MTNK2", b"LTNK", b"APC", b"MINELAY", b"JEEP", b"HARV", b"ARTY", b"MRJ", b"MGG", b"MCV", b"V2RL", b"TRUCK"];
    let mut a = [UnitTypeClass::default(); 14];
    for i in 0..14 { a[i].IniName = cnc_mk_techno(names[i], RTTIType_RTTI_UNITTYPE, i as i32).IniName; a[i].IRTTI = RTTIType_RTTI_UNITTYPE; a[i].IType = i as i32; a[i].Type = i as UnitType; }
    a
});
pub static mut CNC_VESSEL_TABLE: std::cell::LazyCell<[VesselTypeClass; 5]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 5] = [b"SS", b"DD", b"CA", b"TRAN", b"PT"];
    let mut a = [VesselTypeClass::default(); 5];
    for i in 0..5 { a[i].IniName = cnc_mk_techno(names[i], RTTIType_RTTI_VESSELTYPE, i as i32).IniName; a[i].IRTTI = RTTIType_RTTI_VESSELTYPE; a[i].IType = i as i32; a[i].Type = i as VesselType; }
    a
});
pub static mut CNC_AIR_TABLE: std::cell::LazyCell<[AircraftTypeClass; 7]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 7] = [b"TRAN", b"BADGER", b"U2", b"MIG", b"YAK", b"LONGBOW", b"HIND"];
    let mut a = [AircraftTypeClass::default(); 7];
    for i in 0..7 { a[i].IniName = cnc_mk_techno(names[i], RTTIType_RTTI_AIRCRAFTTYPE, i as i32).IniName; a[i].IRTTI = RTTIType_RTTI_AIRCRAFTTYPE; a[i].IType = i as i32; a[i].Type = i as AircraftType; }
    a
});
impl InfantryTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> InfantryType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INF_TABLE);
            for i in 0..24 { if cnc_stricmp_pub(t[i].IniName.as_ptr(), name) == 0 { return i as InfantryType; } }
        }
        InfantryType_INFANTRY_NONE
    }
    pub unsafe fn As_Reference(t: InfantryType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INF_TABLE);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
impl UnitTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> UnitType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UNIT_TABLE);
            for i in 0..14 { if cnc_stricmp_pub(t[i].IniName.as_ptr(), name) == 0 { return i as UnitType; } }
        }
        UnitType_UNIT_NONE
    }
    pub unsafe fn As_Reference(t: UnitType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UNIT_TABLE);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
impl VesselTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> VesselType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_VESSEL_TABLE);
            for i in 0..5 { if cnc_stricmp_pub(t[i].IniName.as_ptr(), name) == 0 { return i as VesselType; } }
        }
        VesselType_VESSEL_NONE
    }
    pub unsafe fn As_Reference(t: VesselType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_VESSEL_TABLE);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
impl AircraftTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> AircraftType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AIR_TABLE);
            for i in 0..7 { if cnc_stricmp_pub(t[i].IniName.as_ptr(), name) == 0 { return i as AircraftType; } }
        }
        AircraftType_AIRCRAFT_NONE
    }
    pub unsafe fn As_Reference(t: AircraftType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AIR_TABLE);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
pub unsafe fn cnc_stricmp_pub(a: *const c_char, b: *const c_char) -> i32 {
    if a.is_null() || b.is_null() { return if a == b { 0 } else if a.is_null() { -1 } else { 1 }; }
    let mut i = 0;
    loop {
        let ca = (*a.add(i) as u8).to_ascii_lowercase() as i32;
        let cb = (*b.add(i) as u8).to_ascii_lowercase() as i32;
        if ca != cb { return ca - cb; }
        if ca == 0 { return 0; }
        i += 1;
    }
}
pub static mut CNC_HOUSE_TYPES: std::cell::LazyCell<[HouseTypeClass; 20]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 20] = [b"Spain\\0", b"Greece\\0", b"USSR\\0", b"England\\0", b"Ukraine\\0", b"Germany\\0", b"France\\0", b"Turkey\\0", b"GoodGuy\\0", b"BadGuy\\0", b"Neutral\\0", b"Special\\0", b"Multi1\\0", b"Multi2\\0", b"Multi3\\0", b"Multi4\\0", b"Multi5\\0", b"Multi6\\0", b"Multi7\\0", b"Multi8\\0"];
    let mut a = [HouseTypeClass::default(); 20];
    for i in 0..20 { a[i].House = i as HousesType; a[i].IniName = names[i].as_ptr() as *const c_char; }
    a
});
pub static mut CNC_HOUSE_OBJS: std::cell::LazyCell<[HouseClass; 20]> = std::cell::LazyCell::new(|| [HouseClass::default(); 20]);
impl HouseTypeClass {
    pub unsafe fn From_Name(name: *const c_char) -> HousesType {
        if !name.is_null() {
            let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_TYPES);
            for i in 0..20 { if cnc_stricmp_pub(t[i].IniName, name) == 0 { return i as HousesType; } }
        }
        HousesType_HOUSE_NONE
    }
    pub unsafe fn As_Reference(h: HousesType) -> *const HouseTypeClass {
        let t = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_TYPES);
        &raw const t[h as usize]
    }
}
impl HouseClass {
    pub unsafe fn As_Pointer(h: HousesType) -> *mut HouseClass {
        let objs = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_OBJS);
        let types = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_TYPES);
        if (h as i32) < 0 || (h as i32) >= 20 { return std::ptr::null_mut(); }
        objs[h as usize].Class = &raw const types[h as usize];
        &raw mut objs[h as usize]
    }
}
