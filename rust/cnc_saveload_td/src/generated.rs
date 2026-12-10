use std::ffi::{c_char, c_void};
pub unsafe fn stricmp_0(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
pub type AircraftType = c_char;
pub const AircraftType_AIRCRAFT_TRANSPORT: AircraftType = 0;
pub const AircraftType_AIRCRAFT_A10: AircraftType = 1;
pub const AircraftType_AIRCRAFT_HELICOPTER: AircraftType = 2;
pub const AircraftType_AIRCRAFT_CARGO: AircraftType = 3;
pub const AircraftType_AIRCRAFT_ORCA: AircraftType = 4;
pub const AircraftType_AIRCRAFT_COUNT: AircraftType = 5;
pub const AircraftType_AIRCRAFT_NONE: AircraftType = -1;
pub const AircraftType_AIRCRAFT_FIRST: AircraftType = 0;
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
pub type ScenarioPlayerType = c_char;
pub const ScenarioPlayerType_SCEN_PLAYER_NONE: ScenarioPlayerType = -1;
pub const ScenarioPlayerType_SCEN_PLAYER_GDI: ScenarioPlayerType = 0;
pub const ScenarioPlayerType_SCEN_PLAYER_NOD: ScenarioPlayerType = 1;
pub const ScenarioPlayerType_SCEN_PLAYER_JP: ScenarioPlayerType = 2;
pub const ScenarioPlayerType_SCEN_PLAYER_2PLAYER: ScenarioPlayerType = 3;
pub const ScenarioPlayerType_SCEN_PLAYER_MPLAYER: ScenarioPlayerType = 4;
pub const ScenarioPlayerType_SCEN_PLAYER_COUNT: ScenarioPlayerType = 5;
pub const ScenarioPlayerType_SCEN_PLAYER_FIRST: ScenarioPlayerType = 0;
pub type ScenarioDirType = c_char;
pub const ScenarioDirType_SCEN_DIR_NONE: ScenarioDirType = -1;
pub const ScenarioDirType_SCEN_DIR_EAST: ScenarioDirType = 0;
pub const ScenarioDirType_SCEN_DIR_WEST: ScenarioDirType = 1;
pub const ScenarioDirType_SCEN_DIR_COUNT: ScenarioDirType = 2;
pub const ScenarioDirType_SCEN_DIR_FIRST: ScenarioDirType = 0;
pub type ScenarioVarType = c_char;
pub const ScenarioVarType_SCEN_VAR_NONE: ScenarioVarType = -1;
pub const ScenarioVarType_SCEN_VAR_A: ScenarioVarType = 0;
pub const ScenarioVarType_SCEN_VAR_B: ScenarioVarType = 1;
pub const ScenarioVarType_SCEN_VAR_C: ScenarioVarType = 2;
pub const ScenarioVarType_SCEN_VAR_D: ScenarioVarType = 3;
pub const ScenarioVarType_SCEN_VAR_COUNT: ScenarioVarType = 4;
pub const ScenarioVarType_SCEN_VAR_LOSE: ScenarioVarType = 5;
pub const ScenarioVarType_SCEN_VAR_FIRST: ScenarioVarType = 0;
pub type GameType = c_char;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MPLAYER: GameType = 1;
pub const GameType_GAME_COUNT: GameType = 2;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct FileClass {
    pub Name: [c_char; 64],
    pub Pos: i64,
    pub Mode: i32,
    pub IsOpen: bool,
}
impl Default for FileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type RawFileClass = FileClass;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectTypeClass {
    pub Pad: [c_char; 64],
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {
    pub ITarget: u16,
    pub IOType: *mut ObjectTypeClass,
    pub Pad: [c_char; 48],
}
impl ObjectClass {
    pub unsafe fn As_Target(this: *const Self) -> u16 {
        return (*this).ITarget;
    }
    pub unsafe fn Class_Of(this: *const Self) -> *mut ObjectTypeClass {
        return &mut (*(*this).IOType);
    }
}
impl Default for ObjectClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ObjectClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Pad: [c_char; 44],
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
    pub Pad: [c_char; 44],

    pub Type: InfantryType,
    pub Pad2: [c_char; 47],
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
    pub Pad: [c_char; 44],

    pub Type: UnitType,
    pub Pad2: [c_char; 47],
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
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Pad: [c_char; 44],

    pub Type: AircraftType,
    pub Pad2: [c_char; 47],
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
    pub IniName: [c_char; 9],
    pub IRTTI: RTTIType,
    pub IType: i32,
    pub Pad: [c_char; 44],

    pub Type: StructType,
    pub Pad2: [c_char; 47],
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
pub struct HouseTypeClass {
    pub House: HousesType,
    pub IniName: *const c_char,
    pub Pad: [c_char; 48],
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
    pub Class: *mut HouseTypeClass,
    pub ActLike: HousesType,
    pub IsActive: bool,
    pub RemapColor: i32,
    pub Credits: i32,
    pub Pad: [c_char; 40],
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
pub struct AircraftClass {
    pub Pad: [c_char; 64],
}
impl Default for AircraftClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AircraftClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AnimClass {
    pub Pad: [c_char; 64],
}
impl Default for AnimClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AnimTypeClass {
    pub Pad: [c_char; 64],
}
impl Default for AnimTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: AnimTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BuildingClass {
    pub Pad: [c_char; 64],
}
impl Default for BuildingClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BuildingClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BulletClass {
    pub Pad: [c_char; 64],
}
impl Default for BulletClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BulletTypeClass {
    pub Pad: [c_char; 64],
}
impl Default for BulletTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BulletTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryClass {
    pub Pad: [c_char; 64],
}
impl Default for InfantryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: InfantryClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OverlayClass {
    pub Pad: [c_char; 64],
}
impl Default for OverlayClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct OverlayTypeClass {
    pub Pad: [c_char; 64],
}
impl Default for OverlayTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: OverlayTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SmudgeClass {
    pub Pad: [c_char; 64],
}
impl Default for SmudgeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SmudgeTypeClass {
    pub Pad: [c_char; 64],
}
impl Default for SmudgeTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SmudgeTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TemplateClass {
    pub Pad: [c_char; 64],
}
impl Default for TemplateClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TemplateTypeClass {
    pub Pad: [c_char; 64],
}
impl Default for TemplateTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TemplateTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TerrainClass {
    pub Pad: [c_char; 64],
}
impl Default for TerrainClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TerrainTypeClass {
    pub Pad: [c_char; 64],
}
impl Default for TerrainTypeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TerrainTypeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitClass {
    pub Pad: [c_char; 64],
}
impl Default for UnitClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: UnitClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MouseClass {
    pub Pad: [c_char; 64],
}
impl Default for MouseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MouseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CellClass {
    pub Pad: [c_char; 64],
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
pub struct FactoryClass {
    pub Pad: [c_char; 64],
}
impl Default for FactoryClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: FactoryClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TeamTypeClass {
    pub IniName: [c_char; 9],
    pub Name: i32,
    pub Pad: [c_char; 48],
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
pub struct TeamClass {
    pub Class: *const TeamTypeClass,
    pub House: *mut HouseClass,
    pub Pad: [c_char; 48],
}
impl Default for TeamClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TeamClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LayerClass {
    pub Pad: [c_char; 64],
}
impl Default for LayerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LayerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub Layer: [LayerClass; 3],
    pub PendingObjectPtr: *mut ObjectClass,
    pub PendingObject: *mut ObjectTypeClass,
    pub Pad: [c_char; 24],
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
pub struct HeapStub {
    pub Name: *const c_char,
    pub Id: i32,
    pub FailSave: bool,
    pub FailLoad: bool,
}
impl Default for HeapStub {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HeapStub = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LogicClass {
    pub Pad: [c_char; 64],
}
impl Default for LogicClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LogicClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScoreClass {
    pub Pad: [c_char; 64],
}
impl Default for ScoreClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScoreClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BaseClass {
    pub Pad: [c_char; 64],
}
impl Default for BaseClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BaseClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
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
impl Default for DynamicVectorClass_ObjectClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_ObjectClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub type anon_5 = u32;
pub const anon_5_COUNT: anon_5 = 10;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SelectedObjectsType {
    pub Vecs: [DynamicVectorClass_ObjectClass_ptr_; 10],
}
impl SelectedObjectsType {
    pub unsafe fn Raw(this: *mut Self, mut i: i32) -> *mut DynamicVectorClass_ObjectClass_ptr_ {
        return &mut (*this).Vecs[(i) as usize];
    }
}
pub unsafe fn operator_post_inc_49(e: *mut HousesType, mut _a1: i32) -> HousesType {
    return {
        (*e) = ((((*e) as i32) + (1)) as HousesType);
        (*e)
    };
}
pub unsafe fn Save_Game_50(mut id: i32, mut descr: *mut c_char) -> bool {
    let mut name: [c_char; 512] = [(0 as c_char); 512];
    (unsafe {
        cnc_sprintf(
            name.as_mut_ptr(),
            c"SAVEGAME.%03d".as_ptr(),
            Box::new([(id).into()]),
        )
    });
    return (unsafe { Save_Game_52((name.as_mut_ptr()).cast_const(), (descr).cast_const()) });
}
pub unsafe fn Save_Game_52(
    mut file_name: *const c_char,
    mut descr: *const c_char,
) -> bool {
    let mut file: RawFileClass = <RawFileClass>::default();
    let mut i: i32 = 0_i32;
    let mut version: u64 = 0_u64;
    let mut scenario: u32 = 0_u32;
    let mut house: HousesType = (0 as c_char);
    let mut descr_buf: [c_char; 44] = [(0 as c_char); 44];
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
        cnc_sprintf(
            descr_buf.as_mut_ptr(),
            c"%s\r\n".as_ptr(),
            Box::new([CrtArg::Str(descr)]),
        )
    });
    descr_buf[((cnc_strlen((descr_buf.as_mut_ptr()).cast_const())).wrapping_add(1_usize))] =
        (26 as c_char);
    if ((unsafe {
        FileClass::Write(
            &raw mut file,
            (descr_buf.as_mut_ptr() as *const c_void),
            44,
        )
    }) != (44))
    {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    if (((unsafe {
        let _buf: *const c_void = ((&mut scenario as *mut u32) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        FileClass::Write(&raw mut file, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    if (((unsafe {
        let _buf: *const c_void =
            ((&mut house as *mut HousesType) as *const c_void);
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
            .wrapping_add((::std::mem::size_of::<[c_char; 512]>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<[i16; 28]>() as usize))) as usize),
    )) as u64);
    if (((unsafe {
        let _buf: *const c_void = ((&mut version as *mut u64) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<u64>() as i32);
        FileClass::Write(&raw mut file, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u64>()))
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
    let mut name: [c_char; 512] = [(0 as c_char); 512];
    (unsafe {
        cnc_sprintf(
            name.as_mut_ptr(),
            c"SAVEGAME.%03d".as_ptr(),
            Box::new([(id).into()]),
        )
    });
    return (unsafe { Load_Game_59((name.as_mut_ptr()).cast_const()) });
}
pub unsafe fn Load_Game_59(mut file_name: *const c_char) -> bool {
    let mut file: RawFileClass = <RawFileClass>::default();
    let mut i: i32 = 0_i32;
    let mut version: u64 = 0_u64;
    let mut scenario: u32 = 0_u32;
    let mut house: HousesType = (0 as c_char);
    let mut descr_buf: [c_char; 44] = [(0 as c_char); 44];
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
            (descr_buf.as_mut_ptr() as *mut c_void),
            44,
        )
    }) != (44))
    {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    if (((unsafe {
        let _buf: *mut c_void = ((&mut scenario as *mut u32) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        FileClass::Read(&raw mut file, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        (unsafe { FileClass::Close(&raw mut file) });
        return (false);
    }
    if (((unsafe {
        let _buf: *mut c_void = ((&mut house as *mut HousesType) as *mut c_void);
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
        let _buf: *mut c_void = ((&mut version as *mut u64) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<u64>() as i32);
        FileClass::Read(&raw mut file, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u64>()))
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
                .wrapping_add((::std::mem::size_of::<[c_char; 512]>() as usize))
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
            cpp2rust_exit(1);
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
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26))
                as *mut *mut HouseClass) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<*mut HouseClass>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<*mut HouseClass>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_27)) as *mut u32)
                as *const c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_28)) as *mut i64)
                as *const c_void);
        let _size: i32 = (::std::mem::size_of::<i64>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<i64>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *const c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_29)).as_mut_ptr()
                as *const c_void);
        let _size: i32 = (::std::mem::size_of::<[c_char; 512]>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<[c_char; 512]>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *const c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut LoseMovie_30)).as_mut_ptr()
                as *const c_void);
        let _size: i32 = (::std::mem::size_of::<[c_char; 512]>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<[c_char; 512]>()))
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
                let _buf: *const c_void =
                    ((&mut count as *mut i32) as *const c_void);
                let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                FileClass::Write(&raw mut (*file), _buf, _size)
            }) as usize)
                != (::std::mem::size_of::<i32>()))
            {
                return (false);
            }
            j = 0;
            'loop__2: while ((j) < (count)) {
                'for_body_2: {
                    ptr = (*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                            &raw mut (*selection),
                            j,
                        )
                    }));
                    if (((unsafe {
                        let _buf: *const c_void =
                            ((&mut ptr as *mut *mut ObjectClass) as *const c_void);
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
        let _buf: *const c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Waypoint_34)).as_mut_ptr()
                as *const c_void);
        let _size: i32 = (::std::mem::size_of::<[i16; 28]>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<[i16; 28]>()))
    {
        return (false);
    }
    (unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_35))
                as *mut ScenarioDirType) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<ScenarioDirType>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenVar_36))
                as *mut ScenarioVarType) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<ScenarioVarType>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverMoney_37))
                as *mut i32) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_38))
                as *mut i32) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_39)) as *mut u32)
                as *const c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_31)).as_mut_ptr()
                as *const c_void);
        let _size: i32 = (::std::mem::size_of::<[c_char; 512]>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Views_40)).as_mut_ptr()
                as *const c_void);
        let _size: i32 = (::std::mem::size_of::<[i16; 4]>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut EndCountDown_41))
                as *mut i32) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_33)).as_mut_ptr()
                as *const c_void);
        let _size: i32 = (::std::mem::size_of::<[c_char; 512]>() as i32);
        FileClass::Write(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut ActionMovie_32)).as_mut_ptr()
                as *const c_void);
        let _size: i32 = (::std::mem::size_of::<[c_char; 512]>() as i32);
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
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26))
                as *mut *mut HouseClass) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<*mut HouseClass>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<*mut HouseClass>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scenario_27)) as *mut u32)
                as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_28)) as *mut i64)
                as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<i64>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<i64>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *mut c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut WinMovie_29)).as_mut_ptr()
                as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<[c_char; 512]>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<[c_char; 512]>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *mut c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut LoseMovie_30)).as_mut_ptr()
                as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<[c_char; 512]>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<[c_char; 512]>()))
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
                let _buf: *mut c_void = ((&mut count as *mut i32) as *mut c_void);
                let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                FileClass::Read(&raw mut (*file), _buf, _size)
            }) as usize)
                != (::std::mem::size_of::<i32>()))
            {
                return (false);
            }
            j = 0;
            'loop__3: while ((j) < (count)) {
                'for_body_3: {
                    if (((unsafe {
                        let _buf: *mut c_void =
                            ((&mut ptr as *mut *mut ObjectClass) as *mut c_void);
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
        let _buf: *mut c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut Waypoint_34)).as_mut_ptr()
                as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<[i16; 28]>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<[i16; 28]>()))
    {
        return (false);
    }
    (unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenDir_35))
                as *mut ScenarioDirType) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<ScenarioDirType>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenVar_36))
                as *mut ScenarioVarType) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<ScenarioVarType>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverMoney_37))
                as *mut i32) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CarryOverPercent_38))
                as *mut i32) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_39)) as *mut u32)
                as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefMovie_31)).as_mut_ptr()
                as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<[c_char; 512]>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut c_void = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Views_40))
            .as_mut_ptr() as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<[i16; 4]>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut EndCountDown_41))
                as *mut i32) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut c_void =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut BriefingText_33)).as_mut_ptr()
                as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<[c_char; 512]>() as i32);
        FileClass::Read(&raw mut (*file), _buf, _size)
    });
    if ((unsafe { FileClass::Seek(&raw mut (*file), 0_i64, 1) })
        < (unsafe { FileClass::Size(&raw mut (*file)) }))
    {
        (unsafe {
            let _buf: *mut c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut ActionMovie_32)).as_mut_ptr()
                    as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<[c_char; 512]>() as i32);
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
            'loop__4: while ((j)
                < (unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(&raw const (*selection)) }))
            {
                'for_body_4: {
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
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_26)) as *mut c_void),
            c"saveload_td.cpp".as_ptr(),
            952,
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
            'loop__5: while ((j)
                < (unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(&raw const (*selection)) }))
            {
                'for_body_5: {
                    let mut target_as_object_ptr: u64 = ((*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                            &raw mut (*selection),
                            j,
                        )
                    })) as u64);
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
                            })) as *mut c_void),
                            c"saveload_td.cpp".as_ptr(),
                            968,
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
                    as *mut c_void),
                c"saveload_td.cpp".as_ptr(),
                978,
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
    mut ptr: *mut c_void,
    mut class_size: i32,
    file: *mut FileClass,
    mut has_vtable: bool,
) -> bool {
    let mut size: i32 = 0_i32;
    if (((unsafe {
        let _buf: *mut c_void = ((&mut size as *mut i32) as *mut c_void);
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
                ((&mut dummy as *mut i32) as *mut c_void),
                vtable_adjust,
            )
        });
    }
    if ((unsafe {
        let _buf: *mut c_void =
            (object_ptr.offset((vtable_adjust) as isize) as *mut c_void);
        let _size: i32 = ((class_size) - (vtable_adjust));
        FileClass::Read(&raw mut (*file), _buf, _size)
    }) != ((class_size) - (vtable_adjust)))
    {
        return (false);
    }
    return true;
}
pub unsafe fn Write_Object_72(
    mut ptr: *mut c_void,
    mut class_size: i32,
    file: *mut FileClass,
) -> bool {
    if (((unsafe {
        let _buf: *const c_void = ((&mut class_size as *mut i32) as *const c_void);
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
    mut buf: *mut c_char,
    mut scenp: *mut u32,
    mut housep: *mut HousesType,
) -> bool {
    let mut file: RawFileClass = <RawFileClass>::default();
    let mut name: [c_char; 512] = [(0 as c_char); 512];
    let mut version: u64 = 0_u64;
    let mut descr_buf: [c_char; 44] = [(0 as c_char); 44];
    (unsafe {
        cnc_sprintf(
            name.as_mut_ptr(),
            c"SAVEGAME.%03d".as_ptr(),
            Box::new([(id).into()]),
        )
    });
    if ((unsafe { FileClass::Open_2(&raw mut file, (name.as_mut_ptr()).cast_const(), 0) }) != 0) {
        if ((unsafe {
            FileClass::Read(
                &raw mut file,
                (descr_buf.as_mut_ptr() as *mut c_void),
                44,
            )
        }) != (44))
        {
            (unsafe { FileClass::Close(&raw mut file) });
            return (false);
        }
        descr_buf[((cnc_strlen((descr_buf.as_mut_ptr()).cast_const())).wrapping_sub(2_usize))] =
            ('\0' as c_char);
        (unsafe { cnc_strcpy(buf, (descr_buf.as_mut_ptr()).cast_const()) });
        if (((unsafe {
            FileClass::Read(
                &raw mut file,
                (scenp as *mut c_void),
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
                (housep as *mut c_void),
                (::std::mem::size_of::<HousesType>() as i32),
            )
        }) as usize)
            != (::std::mem::size_of::<HousesType>()))
        {
            (unsafe { FileClass::Close(&raw mut file) });
            return (false);
        }
        if (((unsafe {
            let _buf: *mut c_void = ((&mut version as *mut u64) as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<u64>() as i32);
            FileClass::Read(&raw mut file, _buf, _size)
        }) as usize)
            != (::std::mem::size_of::<u64>()))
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
                    .wrapping_add((::std::mem::size_of::<[c_char; 512]>() as usize))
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
    mut ptr: *mut c_void,
    mut base_size: i32,
) -> *mut c_void {
    return std::ptr::read_unaligned(((ptr as *mut c_char).offset((base_size) as isize).offset(-((4) as isize))) as *const *mut c_void);
}
pub unsafe fn Set_VTable_78(
    mut ptr: *mut c_void,
    mut base_size: i32,
    mut vtable: *mut c_void,
) {
    std::ptr::write_unaligned(((ptr as *mut c_char).offset((base_size) as isize).offset(-((4) as isize))) as *mut *mut c_void, vtable);
}
pub unsafe fn __cpp2rust_init_globals() {}
// ---- globals and collaborators (mirror saveloadstub.cpp) ----
pub static mut CNC_REC_LOG: std::cell::LazyCell<[[c_char; 64]; 256]> =
    std::cell::LazyCell::new(|| [[0; 64]; 256]);
pub static mut CNC_REC_N: usize = 0;
pub unsafe fn CNC_Record_Call(what: *const c_char) {
    if CNC_REC_N < 256 {
        let log = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_REC_LOG);
        for k in 0..64 { log[CNC_REC_N][k] = 0; }
        let mut i = 0;
        while i < 63 && !what.is_null() && (*what.add(i)) != 0 { log[CNC_REC_N][i] = *what.add(i); i += 1; }
        log[CNC_REC_N][i] = 0;
        CNC_REC_N += 1;
    }
}
pub unsafe fn CNC_Record_Str(s: &str) {
    let mut buf = [0 as c_char; 128];
    for (i, b) in s.bytes().enumerate() { if i < 127 { buf[i] = b as c_char; } }
    CNC_Record_Call(buf.as_ptr());
}
pub struct CncMemFile { pub Name: [c_char; 64], pub Data: Box<[u8]>, pub Len: i64, pub Used: bool }
pub static mut CNC_MEMFILES: std::cell::LazyCell<Box<[CncMemFile; 16]>> = std::cell::LazyCell::new(|| {
    let v: Vec<CncMemFile> = (0..16).map(|_| CncMemFile { Name: [0; 64], Data: vec![0u8; 65536].into_boxed_slice(), Len: 0, Used: false }).collect();
    match v.into_boxed_slice().try_into() { Ok(a) => a, Err(_) => panic!("memfiles16") }
});
pub static mut CNC_FAIL_OPEN: i32 = 0;
pub static mut CNC_FAIL_WRITE: i32 = 0;
pub static mut CNC_FORCE_CD: i32 = 1;
unsafe fn cnc_mem_find(name: *const c_char, create: bool) -> *mut CncMemFile {
    let files = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MEMFILES);
    for i in 0..16 {
        if files[i].Used {
            let mut eq = true; let mut k = 0;
            while (*name.add(k)) != 0 || files[i].Name[k] != 0 { if (*name.add(k)) != files[i].Name[k] { eq = false; break; } k += 1; }
            if eq { return &raw mut files[i]; }
        }
    }
    if !create { return std::ptr::null_mut(); }
    for i in 0..16 {
        if !files[i].Used {
            files[i].Used = true; files[i].Len = 0;
            let mut k = 0; while k < 63 && (*name.add(k)) != 0 { files[i].Name[k] = *name.add(k); k += 1; } files[i].Name[k] = 0;
            return &raw mut files[i];
        }
    }
    std::ptr::null_mut()
}
pub unsafe fn CNC_File_Put(name: *const c_char, data: *const u8, len: i64) {
    let f = cnc_mem_find(name, true);
    if f.is_null() { return; }
    let n = len.min(65536) as usize;
    std::ptr::copy_nonoverlapping(data, (*f).Data.as_mut_ptr().cast::<u8>(), n);
    (*f).Len = len;
}
pub unsafe fn CNC_File_Get(name: *const c_char, buf: *mut u8, cap: i64) -> i64 {
    let f = cnc_mem_find(name, false);
    if f.is_null() { return -1; }
    let n = ((*f).Len).min(cap) as usize;
    std::ptr::copy_nonoverlapping((*f).Data.as_ptr().cast::<u8>(), buf, n);
    (*f).Len
}
pub unsafe fn CNC_File_ClearAll() {
    let files = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_MEMFILES);
    for f in files.iter_mut() { f.Used = false; f.Len = 0; }
}
impl FileClass {
    pub unsafe fn Open_2(this: *mut Self, filename: *const c_char, rights: i32) -> i32 {
        CNC_HeapNames_Init();
        if CNC_FAIL_OPEN != 0 { return 0; }
        let mut k = 0; while k < 63 && (*filename.add(k)) != 0 { (*this).Name[k] = *filename.add(k); k += 1; } (*this).Name[k] = 0;
        (*this).Mode = rights;
        if rights == 1 {
            let f = cnc_mem_find((*this).Name.as_ptr(), true);
            if f.is_null() { return 0; }
            (*f).Len = 0;
        } else if cnc_mem_find((*this).Name.as_ptr(), false).is_null() { return 0; }
        (*this).Pos = 0; (*this).IsOpen = true;
        1
    }
    pub unsafe fn Open_1(this: *mut Self, rights: i32) -> i32 {
        Self::Open_2(this, c"SAVEGAME.000".as_ptr(), rights)
    }
    pub unsafe fn Seek(this: *mut Self, pos: i64, dir: i32) -> i64 {
        if dir == 1 { (*this).Pos += pos; } else { (*this).Pos = pos; }
        (*this).Pos
    }
    pub unsafe fn Size(this: *mut Self) -> i64 {
        let f = cnc_mem_find((*this).Name.as_ptr(), false);
        if f.is_null() { 0 } else { (*f).Len }
    }
    pub unsafe fn Read(this: *mut Self, buf: *mut c_void, size: i32) -> i32 {
        let f = cnc_mem_find((*this).Name.as_ptr(), false);
        if f.is_null() || !(*this).IsOpen { return 0; }
        let avail = ((*f).Len - (*this).Pos).max(0);
        let n = (size as i64).min(avail) as usize;
        std::ptr::copy_nonoverlapping((*f).Data.as_ptr().cast::<u8>().add((*this).Pos as usize), buf as *mut u8, n);
        (*this).Pos += n as i64;
        n as i32
    }
    pub unsafe fn Write(this: *mut Self, buf: *const c_void, size: i32) -> i32 {
        if CNC_FAIL_WRITE != 0 { return 0; }
        let f = cnc_mem_find((*this).Name.as_ptr(), false);
        if f.is_null() || !(*this).IsOpen { return 0; }
        if (*this).Pos + (size as i64) > 65536 { return 0; }
        std::ptr::copy_nonoverlapping(buf as *const u8, (*f).Data.as_mut_ptr().cast::<u8>().add((*this).Pos as usize), size as usize);
        (*this).Pos += size as i64;
        if (*this).Pos > (*f).Len { (*f).Len = (*this).Pos; }
        size
    }
    pub unsafe fn Close(this: *mut Self) { (*this).IsOpen = false; }
}
unsafe fn heap_save_common(name: &str, id: i32, file: *mut FileClass, fail: bool) -> bool {
    CNC_Record_Str(&format!("Save:{}", name));
    if fail { return false; }
    FileClass::Write(file, &raw const id as *const c_void, 4) == 4
}
unsafe fn heap_load_common(name: &str, id: i32, file: *mut FileClass, fail: bool) -> bool {
    CNC_Record_Str(&format!("Load:{}", name));
    if fail { return false; }
    let mut v = 0i32;
    if FileClass::Read(file, &raw mut v as *mut c_void, 4) != 4 { return false; }
    v == id
}
impl HeapStub {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool {
        let name = if (*this).Name.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr((*this).Name).to_string_lossy().into_owned() };
        heap_save_common(&name, (*this).Id, file, (*this).FailSave)
    }
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool {
        let name = if (*this).Name.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr((*this).Name).to_string_lossy().into_owned() };
        heap_load_common(&name, (*this).Id, file, (*this).FailLoad)
    }
    pub unsafe fn Code_Pointers(this: *mut Self) {
        let name = if (*this).Name.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr((*this).Name).to_string_lossy().into_owned() };
        CNC_Record_Str(&format!("Code:{}", name));
    }
    pub unsafe fn Decode_Pointers(this: *mut Self) {
        let name = if (*this).Name.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr((*this).Name).to_string_lossy().into_owned() };
        CNC_Record_Str(&format!("Decode:{}", name));
    }
}
impl LayerClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool { heap_save_common("Layer", 900, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool { heap_load_common("Layer", 900, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Layer"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Layer"); }
}
impl MapClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool { heap_save_common("Map", 800, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool { heap_load_common("Map", 800, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Map"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Map"); }
    pub unsafe fn Set_Cursor_Shape(this: *mut Self, shape: *const i16) {
        CNC_Record_Str(&format!("Set_Cursor_Shape:{}", if shape.is_null() { 0 } else { 1 }));
    }
    pub unsafe fn Init_IO(this: *mut Self) { CNC_Record_Str("Map.Init_IO"); }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, v: bool) {
        CNC_Record_Str(&format!("Flag_To_Redraw:{}", if v { 1 } else { 0 }));
    }
}
impl LogicClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool { heap_save_common("Logic", 910, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool { heap_load_common("Logic", 910, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Logic"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Logic"); }
}
impl ScoreClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool { heap_save_common("Score", 920, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool { heap_load_common("Score", 920, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Score"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Score"); }
}
impl BaseClass {
    pub unsafe fn Save(this: *mut Self, file: *mut FileClass) -> bool { heap_save_common("Base", 930, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut FileClass) -> bool { heap_load_common("Base", 930, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Base"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Base"); }
}
impl ObjectTypeClass {
    pub unsafe fn Occupy_List(this: *const Self, _a: bool) -> *const i16 {
        static LIST: [i16; 2] = [0, 32767];
        LIST.as_ptr()
    }
}
pub static mut CNC_AS_OBJ: std::cell::LazyCell<ObjectClass> =
    std::cell::LazyCell::new(|| ObjectClass::default());
pub unsafe fn As_Object_70(target: u16) -> *mut ObjectClass {
    let o = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AS_OBJ);
    o.ITarget = target;
    &raw mut *o
}
pub static mut CNC_HOUSE_TYPES_SL: std::cell::LazyCell<[HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|i| {
        let names: [&[u8]; 10] = [b"GoodGuy\0", b"BadGuy\0", b"Neutral\0", b"Special\0", b"Multi1\0", b"Multi2\0", b"Multi3\0", b"Multi4\0", b"Multi5\0", b"Multi6\0"];
        let mut h = HouseTypeClass::default();
        h.House = i as HousesType;
        h.IniName = names[i].as_ptr() as *const c_char;
        h
    }));
pub static mut CNC_HOUSE_OBJS_SL: std::cell::LazyCell<[HouseClass; 10]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|i| {
        let mut h = HouseClass::default();
        h.ActLike = i as HousesType;
        h
    }));
impl HouseClass {
    pub unsafe fn As_Pointer(h: HousesType) -> *mut HouseClass {
        let objs = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_OBJS_SL);
        let types = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_TYPES_SL);
        if (h as i32) < 0 || (h as i32) >= 10 { return std::ptr::null_mut(); }
        objs[h as usize].Class = &raw mut types[h as usize];
        &raw mut objs[h as usize]
    }
    pub unsafe fn Init_Data(this: *mut Self, color: i32, like: HousesType, credits: i32) {
        CNC_Record_Str(&format!("Init_Data:{}:{}:{}", color, like as i32, credits));
        (*this).RemapColor = color; (*this).ActLike = like; (*this).Credits = credits;
    }
    pub unsafe fn Init_Unit_Trackers(this: *mut Self) { CNC_Record_Str("Init_Unit_Trackers"); }
}
fn cnc_mk_techno2(name: &[u8], rtti: RTTIType, itype: i32) -> TechnoTypeClass {
    let mut t = TechnoTypeClass::default();
    let mut i = 0; while i < name.len() && i < 8 { t.IniName[i] = name[i] as c_char; i += 1; }
    t.IRTTI = rtti; t.IType = itype; t
}
pub static mut CNC_INF_TABLE_SL: std::cell::LazyCell<[InfantryTypeClass; 20]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 20] = [b"E1", b"E2", b"E3", b"E4", b"E5", b"E6", b"RAMBO", b"", b"", b"", b"", b"", b"", b"", b"", b"", b"", b"", b"", b""];
    std::array::from_fn(|i| {
        let mut a = InfantryTypeClass::default();
        a.IniName = cnc_mk_techno2(names[i], RTTIType_RTTI_INFANTRYTYPE, i as i32).IniName;
        a.IRTTI = RTTIType_RTTI_INFANTRYTYPE; a.IType = i as i32; a.Type = i as InfantryType;
        a
    })
});
pub static mut CNC_UNIT_TABLE_SL: std::cell::LazyCell<[UnitTypeClass; 22]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 22] = [b"HTNK", b"MTNK", b"LTNK", b"STNK", b"FTNK", b"", b"APC", b"MLRS", b"JEEP", b"BUGGY", b"HARV", b"ARTY", b"MSAM", b"HOVR", b"MHQ", b"GBOT", b"MCV", b"BIKE", b"TRIC", b"TREX", b"RAPT", b"STEG"];
    std::array::from_fn(|i| {
        let mut a = UnitTypeClass::default();
        a.IniName = cnc_mk_techno2(names[i], RTTIType_RTTI_UNITTYPE, i as i32).IniName;
        a.IRTTI = RTTIType_RTTI_UNITTYPE; a.IType = i as i32; a.Type = i as UnitType;
        a
    })
});
pub static mut CNC_AIR_TABLE_SL: std::cell::LazyCell<[AircraftTypeClass; 5]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 5] = [b"TRAN", b"A10", b"HELI", b"C17", b"ORCA"];
    std::array::from_fn(|i| {
        let mut a = AircraftTypeClass::default();
        a.IniName = cnc_mk_techno2(names[i], RTTIType_RTTI_AIRCRAFTTYPE, i as i32).IniName;
        a.IRTTI = RTTIType_RTTI_AIRCRAFTTYPE; a.IType = i as i32; a.Type = i as AircraftType;
        a
    })
});
pub static mut CNC_BLD_TABLE_SL: std::cell::LazyCell<[BuildingTypeClass; 52]> = std::cell::LazyCell::new(|| {
    std::array::from_fn(|i| {
        let mut a = BuildingTypeClass::default();
        a.IRTTI = RTTIType_RTTI_BUILDINGTYPE; a.IType = i as i32; a.Type = i as StructType;
        a
    })
});
impl InfantryTypeClass {
    pub unsafe fn As_Reference(t: InfantryType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_INF_TABLE_SL);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(t: UnitType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_UNIT_TABLE_SL);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
impl AircraftTypeClass {
    pub unsafe fn As_Reference(t: AircraftType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AIR_TABLE_SL);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
impl BuildingTypeClass {
    pub unsafe fn As_Reference(t: StructType) -> *const TechnoTypeClass {
        let tab = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_BLD_TABLE_SL);
        &raw const tab[t as usize] as *const TechnoTypeClass
    }
}
pub unsafe fn Call_Back_56() { CNC_Record_Str("Call_Back"); }
pub unsafe fn Clear_Scenario_61() { CNC_Record_Str("Clear_Scenario"); }
pub unsafe fn Fixup_Scenario_65() { CNC_Record_Str("Fixup_Scenario"); }
pub unsafe fn Force_CD_Available_62(cd: i32) -> bool {
    CNC_Record_Str(&format!("Force_CD_Available:{}", cd));
    CNC_FORCE_CD != 0
}
pub unsafe fn Prog_End_63(msg: *const c_char, alert: bool) {
    let s = if msg.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr(msg).to_string_lossy().into_owned() };
    CNC_Record_Str(&format!("Prog_End:{}:{}", s, if alert { 1 } else { 0 }));
}
pub unsafe fn Check_Ptr_68(ptr: *mut c_void, file: *const c_char, line: i32) {
    let s = if file.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr(file).to_string_lossy().into_owned() };
    CNC_Record_Str(&format!("Check_Ptr:{}:{}:{}", if ptr.is_null() { 0 } else { 1 }, s, line));
}
pub unsafe fn Set_Scenario_Name_69(name: *mut c_char, scenario: u32, player: ScenarioPlayerType, dir: ScenarioDirType, var: ScenarioVarType) {
    CNC_Record_Str(&format!("Set_Scenario_Name:{}:{}:{}:{}", scenario, player as i32, dir as i32, var as i32));
    if !name.is_null() {
        let s = format!("SCEN{:03}", scenario);
        let bytes = s.as_bytes();
        let mut i = 0; while i < bytes.len() && i < 511 { *name.add(i) = bytes[i] as c_char; i += 1; }
        *name.add(i) = 0;
    }
}
pub unsafe fn DLLSave_55(_file: *mut FileClass) -> bool { CNC_Record_Str("DLLSave"); true }
pub unsafe fn DLLLoad_60(_file: *mut FileClass) -> bool { CNC_Record_Str("DLLLoad"); true }
pub unsafe fn DLL_Code_Pointers_66() { CNC_Record_Str("DLL_Code_Pointers"); }
pub unsafe fn DLL_Decode_Pointers_67() { CNC_Record_Str("DLL_Decode_Pointers"); }
pub unsafe fn cpp2rust_exit(code: i32) -> ! { std::process::exit(code); }
pub static mut CNC_HEAP_NAMES_INIT: bool = false;
pub unsafe fn CNC_HeapNames_Init() {
    if CNC_HEAP_NAMES_INIT { return; }
    CNC_HEAP_NAMES_INIT = true;
    let defs: [&[u8]; 15] = [b"Houses\0", b"TeamTypes\0", b"Teams\0", b"Triggers\0", b"Aircraft\0", b"Anims\0", b"Buildings\0", b"Bullets\0", b"Infantry\0", b"Overlays\0", b"Smudges\0", b"Templates\0", b"Terrains\0", b"Units\0", b"Factories\0"];
    let heaps: [*mut HeapStub; 15] = [
        std::cell::LazyCell::force_mut(&mut *&raw mut Houses_10),
        std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_11),
        std::cell::LazyCell::force_mut(&mut *&raw mut Teams_12),
        std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_13),
        std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_14),
        std::cell::LazyCell::force_mut(&mut *&raw mut Anims_15),
        std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_16),
        std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_17),
        std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_18),
        std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_19),
        std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_20),
        std::cell::LazyCell::force_mut(&mut *&raw mut Templates_21),
        std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_22),
        std::cell::LazyCell::force_mut(&mut *&raw mut Units_23),
        std::cell::LazyCell::force_mut(&mut *&raw mut Factories_24),
    ];
    let ids: [i32; 15] = [100,101,102,103,104,105,106,107,108,109,110,111,112,113,114];
    for (i, n) in defs.iter().enumerate() {
        let h = &mut *heaps[i];
        h.Name = n.as_ptr() as *const c_char;
        h.Id = ids[i];
    }
}
pub static mut Map_6: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| MapClass::default());
pub static mut Logic_7: std::cell::LazyCell<LogicClass> = std::cell::LazyCell::new(|| LogicClass::default());
pub static mut Score_8: std::cell::LazyCell<ScoreClass> = std::cell::LazyCell::new(|| ScoreClass::default());
pub static mut Base_9: std::cell::LazyCell<BaseClass> = std::cell::LazyCell::new(|| BaseClass::default());
pub static mut Houses_10: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut TeamTypes_11: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Teams_12: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Triggers_13: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Aircraft_14: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Anims_15: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Buildings_16: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Bullets_17: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Infantry_18: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Overlays_19: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Smudges_20: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Templates_21: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Terrains_22: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Units_23: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Factories_24: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut CurrentObject_25: std::cell::LazyCell<SelectedObjectsType> = std::cell::LazyCell::new(|| SelectedObjectsType::default());
pub static mut PlayerPtr_26: std::cell::LazyCell<*mut HouseClass> = std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut Scenario_27: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut Frame_28: std::cell::LazyCell<i64> = std::cell::LazyCell::new(|| 0);
pub static mut WinMovie_29: std::cell::LazyCell<[c_char; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut LoseMovie_30: std::cell::LazyCell<[c_char; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut BriefMovie_31: std::cell::LazyCell<[c_char; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut ActionMovie_32: std::cell::LazyCell<[c_char; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut BriefingText_33: std::cell::LazyCell<[c_char; 512]> = std::cell::LazyCell::new(|| [0; 512]);
pub static mut Waypoint_34: std::cell::LazyCell<[i16; 28]> = std::cell::LazyCell::new(|| [0; 28]);
pub static mut ScenDir_35: std::cell::LazyCell<ScenarioDirType> = std::cell::LazyCell::new(|| ScenarioDirType_SCEN_DIR_NONE);
pub static mut ScenVar_36: std::cell::LazyCell<ScenarioVarType> = std::cell::LazyCell::new(|| ScenarioVarType_SCEN_VAR_NONE);
pub static mut CarryOverMoney_37: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut CarryOverPercent_38: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut BuildLevel_39: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut Views_40: std::cell::LazyCell<[i16; 4]> = std::cell::LazyCell::new(|| [0; 4]);
pub static mut EndCountDown_41: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut RunningAsDLL_42: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut RequiredCD_43: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| -2);
pub static mut GameToPlay_44: std::cell::LazyCell<GameType> = std::cell::LazyCell::new(|| GameType_GAME_NORMAL);
pub static mut ScenarioInit_45: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Whom_46: std::cell::LazyCell<HousesType> = std::cell::LazyCell::new(|| HousesType_HOUSE_NONE);
pub static mut ScenPlayer_47: std::cell::LazyCell<ScenarioPlayerType> = std::cell::LazyCell::new(|| ScenarioPlayerType_SCEN_PLAYER_NONE);
pub static mut ScenarioName_48: std::cell::LazyCell<[c_char; 512]> = std::cell::LazyCell::new(|| [0; 512]);
