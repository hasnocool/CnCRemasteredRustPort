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
pub unsafe fn Build_Target_2(mut kind: RTTIType, mut value: i32) -> i64 {
    return ((((kind as u32) << (24)) | (value as u32)) as i64);
}
pub unsafe fn Target_Kind_3(mut a: i64) -> RTTIType {
    return ((((a as u32) >> (24)) & (255_u32)) as RTTIType);
}
pub unsafe fn Target_Value_4(mut a: i64) -> u32 {
    return ((a as u32) & (16777215_u32));
}
pub type GameType = i32;
pub const GameType_GAME_NORMAL: GameType = 0;
pub const GameType_GAME_MODEM: GameType = 1;
pub const GameType_GAME_NULL_MODEM: GameType = 2;
pub const GameType_GAME_IPX: GameType = 3;
pub const GameType_GAME_INTERNET: GameType = 4;
pub const GameType_GAME_SKIRMISH: GameType = 5;
pub const GameType_GAME_TEN: GameType = 6;
pub const GameType_GAME_MPATH: GameType = 7;
pub const GameType_GAME_GLYPHX_MULTIPLAYER: GameType = 8;
pub type ThemeType = c_char;
pub const ThemeType_THEME_QUIET: ThemeType = -3;
pub const ThemeType_THEME_PICK_ANOTHER: ThemeType = -2;
pub const ThemeType_THEME_NONE: ThemeType = -1;
pub const ThemeType_THEME_BIGF: ThemeType = 0;
pub const ThemeType_THEME_CRUS: ThemeType = 1;
pub const ThemeType_THEME_FAC1: ThemeType = 2;
pub const ThemeType_THEME_FAC2: ThemeType = 3;
pub const ThemeType_THEME_HELL: ThemeType = 4;
pub const ThemeType_THEME_RUN1: ThemeType = 5;
pub const ThemeType_THEME_SMSH: ThemeType = 6;
pub const ThemeType_THEME_TREN: ThemeType = 7;
pub const ThemeType_THEME_WORK: ThemeType = 8;
pub const ThemeType_THEME_AWAIT: ThemeType = 9;
pub const ThemeType_THEME_DENSE_R: ThemeType = 10;
pub const ThemeType_THEME_FOGGER1A: ThemeType = 11;
pub const ThemeType_THEME_MUD1A: ThemeType = 12;
pub const ThemeType_THEME_RADIO2: ThemeType = 13;
pub const ThemeType_THEME_ROLLOUT: ThemeType = 14;
pub const ThemeType_THEME_SNAKE: ThemeType = 15;
pub const ThemeType_THEME_TERMINAT: ThemeType = 16;
pub const ThemeType_THEME_TWIN: ThemeType = 17;
pub const ThemeType_THEME_VECTOR1A: ThemeType = 18;
pub const ThemeType_THEME_MAP: ThemeType = 19;
pub const ThemeType_THEME_SCORE: ThemeType = 20;
pub const ThemeType_THEME_INTRO: ThemeType = 21;
pub const ThemeType_THEME_CREDITS: ThemeType = 22;
pub const ThemeType_THEME_2ND_HAND: ThemeType = 23;
pub const ThemeType_THEME_ARAZOID: ThemeType = 24;
pub const ThemeType_THEME_BACKSTAB: ThemeType = 25;
pub const ThemeType_THEME_CHAOS2: ThemeType = 26;
pub const ThemeType_THEME_SHUT_IT: ThemeType = 27;
pub const ThemeType_THEME_TWINMIX1: ThemeType = 28;
pub const ThemeType_THEME_UNDER3: ThemeType = 29;
pub const ThemeType_THEME_VR2: ThemeType = 30;
pub const ThemeType_THEME_COUNT: ThemeType = 31;
pub const ThemeType_THEME_LAST: ThemeType = 30;
pub const ThemeType_THEME_FIRST: ThemeType = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MemFileClass {
    pub Name: [c_char; 64],
    pub Pos: i64,
}
impl MemFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: *const c_char) {
        (&raw mut (*this).Name).write([(0 as c_char); 64]);
        (&raw mut (*this).Pos).write(0_i64);
        (unsafe {
            cnc_strncpy(
                (*this).Name.as_mut_ptr(),
                if !(name).is_null() {
                    name
                } else {
                    c"".as_ptr()
                },
                63_usize,
            )
        });
        (*this).Name[(63) as usize] = ('\0' as c_char);
    }
}
impl Default for MemFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: MemFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct BufferIOFileClass {
    pub Name: [c_char; 64],
    pub Pos: i64,
}
impl BufferIOFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: *const c_char) { MemFileClass::construct_1(this as *mut MemFileClass, name); }
}
impl Default for BufferIOFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: BufferIOFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RawFileClass {
    pub Name: [c_char; 64],
    pub Pos: i64,
}
impl RawFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: *const c_char) { MemFileClass::construct_1(this as *mut MemFileClass, name); }
}
impl Default for RawFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RawFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {
    pub Name: [c_char; 64],
    pub Pos: i64,
}
impl CCFileClass {
    pub unsafe fn construct_1(this: *mut Self, mut name: *const c_char) { MemFileClass::construct_1(this as *mut MemFileClass, name); }
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Pipe {
    pub File: *mut MemFileClass,
    pub Next: *mut Pipe,
    pub IsFile: bool,
}
impl Pipe {
    pub unsafe fn Flush(this: *mut Self) {}
    pub unsafe fn End(this: *mut Self) {}
    pub unsafe fn Put_To(this: *mut Self, next: *mut Pipe) {
        (*this).Next = (next);
    }
}
impl Default for Pipe {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Pipe = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FilePipe {
    pub File: *mut MemFileClass,
    pub Next: *mut Pipe,
    pub IsFile: bool,
}
impl FilePipe {
    pub unsafe fn construct(this: *mut Self, mut file: *mut BufferIOFileClass) {
        (*this).File = file as *mut MemFileClass;
        (*this).IsFile = true;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SHAPipe {
    pub File: *mut MemFileClass,
    pub Next: *mut Pipe,
    pub IsFile: bool,
}
pub type anon_6 = u32;
pub const anon_6_MAX_KEY_LENGTH: anon_6 = 56;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BlowfishEngine {}
pub type anon_7 = u32;
pub const anon_7_ENCRYPT: anon_7 = 0;
pub const anon_7_DECRYPT: anon_7 = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BlowPipe {
    pub File: *mut MemFileClass,
    pub Next: *mut Pipe,
    pub IsFile: bool,
}
impl BlowPipe {
    pub unsafe fn construct(this: *mut Self, mut mode: i32) {}
    pub unsafe fn Key(this: *mut Self, mut key: *mut c_void, mut len: i32) {}
}
pub type anon_8 = u32;
pub const anon_8_COMPRESS: anon_8 = 0;
pub const anon_8_DECOMPRESS: anon_8 = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LZOPipe {
    pub File: *mut MemFileClass,
    pub Next: *mut Pipe,
    pub IsFile: bool,
}
impl LZOPipe {
    pub unsafe fn construct(this: *mut Self, mut mode: i32, mut block: i32) {}
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct Straw {
    pub File: *mut MemFileClass,
    pub Next: *mut Straw,
    pub IsFile: bool,
}
impl Straw {
    pub unsafe fn Get_From_3(this: *mut Self, mut next: *mut Straw) {
        (*this).Next = next;
    }
    pub unsafe fn Get_From_4(this: *mut Self, next: *mut Straw) {
        (unsafe { Straw::Get_From_3(this, (next)) });
    }
}
impl Default for Straw {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: Straw = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct FileStraw {
    pub File: *mut MemFileClass,
    pub Next: *mut Straw,
    pub IsFile: bool,
}
impl FileStraw {
    pub unsafe fn construct_1(this: *mut Self, file: *mut BufferIOFileClass) {
        (*this).File = (file) as *mut MemFileClass;
        (*this).IsFile = true;
    }
    pub unsafe fn construct_2(this: *mut Self, file: *mut RawFileClass) {
        (*this).File = (file) as *mut MemFileClass;
        (*this).IsFile = true;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SHAStraw {
    pub File: *mut MemFileClass,
    pub Next: *mut Straw,
    pub IsFile: bool,
}
pub type anon_9 = u32;
pub const anon_9_ENCRYPT: anon_9 = 0;
pub const anon_9_DECRYPT: anon_9 = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct BlowStraw {
    pub File: *mut MemFileClass,
    pub Next: *mut Straw,
    pub IsFile: bool,
}
impl BlowStraw {
    pub unsafe fn construct(this: *mut Self, mut mode: i32) {}
    pub unsafe fn Key(this: *mut Self, mut key: *mut c_void, mut len: i32) {}
}
pub type anon_10 = u32;
pub const anon_10_COMPRESS: anon_10 = 0;
pub const anon_10_DECOMPRESS: anon_10 = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct LZOStraw {
    pub File: *mut MemFileClass,
    pub Next: *mut Straw,
    pub IsFile: bool,
}
impl LZOStraw {
    pub unsafe fn construct(this: *mut Self, mut mode: i32, mut block: i32) {}
}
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
    pub ITarget: i64,
    pub IOType: *mut ObjectTypeClass,
    pub Pad: [c_char; 48],
}
impl ObjectClass {
    pub unsafe fn As_Target(this: *const Self) -> i64 {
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
    pub IsHuman: bool,
    pub IsStarted: bool,
    pub IQ: i32,
    pub RemapColor: i32,
    pub Credits: i32,
    pub IniName: [c_char; 9],
    pub Pad: [c_char; 19],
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
pub struct VesselClass {
    pub Pad: [c_char; 64],
}
impl Default for VesselClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VesselClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TriggerTypeClass {
    pub Pad: [c_char; 64],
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ChronalVortexClassBase {
    pub Pad: [c_char; 64],
}
impl Default for ChronalVortexClassBase {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ChronalVortexClassBase = std::mem::zeroed();
                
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
pub struct TriggerClass {
    pub ITarget: i64,
    pub Pad: [c_char; 60],
}
impl TriggerClass {
    pub unsafe fn As_Target(this: *const Self) -> i64 {
        return (*this).ITarget;
    }
}
impl Default for TriggerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TriggerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ChronalVortexClass {
    pub Pad: [c_char; 64],
}
impl Default for ChronalVortexClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ChronalVortexClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScenarioClass {
    pub Scenario: i32,
    pub ScenarioName: [c_char; 512],
    pub Description: [c_char; 44],
    pub TransitTheme: ThemeType,
    pub Pad: [c_char; 8],
}
impl Default for ScenarioClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioClass = std::mem::zeroed();
                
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
impl ScoreClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Pad).write([(0 as c_char); 64]);
    }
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_PlayerClass_ptr_ {
    pub Items: [*mut PlayerClass; 16],
    pub N: i32,
}
impl DynamicVectorClass_PlayerClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut i: i32) -> *mut *mut PlayerClass {
        return &mut (*this).Items[(i) as usize];
    }
}
impl Default for DynamicVectorClass_PlayerClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_PlayerClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct DynamicVectorClass_ScenarioDescClass_ptr_ {
    pub Items: [*mut ScenarioDescClass; 16],
    pub N: i32,
}
impl DynamicVectorClass_ScenarioDescClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut i: i32) -> *mut *mut ScenarioDescClass {
        return &mut (*this).Items[(i) as usize];
    }
}
impl Default for DynamicVectorClass_ScenarioDescClass_ptr_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: DynamicVectorClass_ScenarioDescClass_ptr_ =
                    std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DynamicVectorClass_TriggerClass_ptr_ {
    pub Items: [*mut TriggerClass; 16],
    pub N: i32,
}
impl DynamicVectorClass_TriggerClass_ptr_ {
    pub unsafe fn Count(this: *const Self) -> i32 {
        return (*this).N;
    }
    pub unsafe fn operator_index_3(this: *mut Self, mut i: i32) -> *mut *mut TriggerClass {
        return &mut (*this).Items[(i) as usize];
    }
    pub unsafe fn Add(this: *mut Self, v: *const *mut TriggerClass) -> i32 {
        if (((*this).N) < (16)) {
            (*this).Items[((*this).N.postfix_inc()) as usize] = (*v);
        }
        return (*this).N;
    }
    pub unsafe fn Clear(this: *mut Self) {
        (*this).N = 0;
    }
}
pub type anon_13 = u32;
pub const anon_13_COUNT: anon_13 = 10;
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PlayerClass_PlayerInfo {
    pub ID: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct PlayerClass {
    pub Name: [c_char; 32],
    pub Player: PlayerClass_PlayerInfo,
}
impl Default for PlayerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: PlayerClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScenarioDescClass {
    pub Desc: [c_char; 44],
    pub Digest: [c_char; 20],
    pub Official: bool,
}
impl ScenarioDescClass {
    pub unsafe fn Description(this: *const Self) -> *const c_char {
        return (*this).Desc.as_ptr();
    }
    pub unsafe fn Get_Digest(this: *const Self) -> *const c_char {
        return (*this).Digest.as_ptr();
    }
    pub unsafe fn Get_Official(this: *const Self) -> bool {
        return (*this).Official;
    }
}
impl Default for ScenarioDescClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ScenarioDescClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GameOptionsType {
    pub ScenarioDescription: [c_char; 64],
    pub ScenarioIndex: i32,
    pub Pad: [c_char; 52],
}
impl Default for GameOptionsType {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsType = std::mem::zeroed();
                
                __v
            }
        }
    }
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SessionClass {
    pub Type: GameType,
    pub MaxPlayers: i32,
    pub NumPlayers: i32,
    pub LoadGame: bool,
    pub Options: GameOptionsType,
    pub ScenarioFileName: [c_char; 512],
    pub ScenarioFileLength: i64,
    pub ScenarioDigest: [c_char; 20],
    pub ScenarioIsOfficial: bool,
    pub Players: DynamicVectorClass_PlayerClass_ptr_,
    pub Scenarios: DynamicVectorClass_ScenarioDescClass_ptr_,
}
impl Default for SessionClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SessionClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct SpecialClass {
    pub IsFromWChat: bool,
    pub Pad: [c_char; 63],
}
impl Default for SpecialClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: SpecialClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GameOptionsClass {
    pub Pad: [c_char; 64],
}
impl Default for GameOptionsClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GameOptionsClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct RuleClass {
    pub MaxIQ: i32,
    pub IsSmartDefense: bool,
}
impl Default for RuleClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: RuleClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ThemeClass {}
impl Default for ThemeClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: ThemeClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CarryoverClass {
    pub Pad: [c_char; 64],
}
impl CarryoverClass {
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).Pad).write([(0 as c_char); 64]);
    }
}
impl Default for CarryoverClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CarryoverClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
pub unsafe fn operator_post_inc_60(e: *mut HousesType, mut _a1: i32) -> HousesType {
    return {
        (*e) = ((((*e) as i32) + (1)) as HousesType);
        (*e)
    };
}
pub unsafe fn Put_All_62(pipe: *mut Pipe, mut save_net: i32) {
    (unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                as *mut ScenarioClass) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<ScenarioClass>() as i32);
        Pipe::Put(&raw mut (*pipe), _buf, _size)
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        MapClass::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_18)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_20)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_21)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_22)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_23)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_24)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_25)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_26)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_27)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_28)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_29)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_30)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_31)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_32)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_33)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        HeapStub::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_34)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        LogicClass::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_15)),
            pipe,
        )
    });
    let mut count: i32 = (unsafe {
        DynamicVectorClass_TriggerClass_ptr_::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggers_51)),
        )
    });
    (unsafe {
        let _buf: *const c_void = ((&mut count as *mut i32) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Pipe::Put(&raw mut (*pipe), _buf, _size)
    });
    let mut index: i32 = 0_i32;
    {
        let mut index: i32 = 0;
        'loop_: while ((index)
            < (unsafe {
                DynamicVectorClass_TriggerClass_ptr_::Count(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggers_51)),
                )
            }))
        {
            'for_body: {
                let mut target: i64 = (unsafe {
                    TriggerClass::As_Target(
                        &raw const (*(*(unsafe {
                            DynamicVectorClass_TriggerClass_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut MapTriggers_51,
                                )),
                                index,
                            )
                        }))
                        .cast_const()),
                    )
                });
                (unsafe {
                    let _buf: *const c_void =
                        ((&mut target as *mut i64) as *const c_void);
                    let _size: i32 = (::std::mem::size_of::<i64>() as i32);
                    Pipe::Put(&raw mut (*pipe), _buf, _size)
                });
            }
            index.postfix_inc();
        }
    }
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    count = (unsafe {
        DynamicVectorClass_TriggerClass_ptr_::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggers_52)),
        )
    });
    (unsafe {
        let _buf: *const c_void = ((&mut count as *mut i32) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Pipe::Put(&raw mut (*pipe), _buf, _size)
    });
    index = 0;
    'loop_: while ((index)
        < (unsafe {
            DynamicVectorClass_TriggerClass_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggers_52)),
            )
        }))
    {
        'for_body: {
            let mut target: i64 = (unsafe {
                TriggerClass::As_Target(
                    &raw const (*(*(unsafe {
                        DynamicVectorClass_TriggerClass_ptr_::operator_index_3(
                            &raw mut (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut LogicTriggers_52,
                            )),
                            index,
                        )
                    }))
                    .cast_const()),
                )
            });
            (unsafe {
                let _buf: *const c_void =
                    ((&mut target as *mut i64) as *const c_void);
                let _size: i32 = (::std::mem::size_of::<i64>() as i32);
                Pipe::Put(&raw mut (*pipe), _buf, _size)
            });
        }
        index.postfix_inc();
    }
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    {
        let mut h: HousesType = HousesType_HOUSE_FIRST;
        'loop_: while ((h as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                count = (unsafe {
                    DynamicVectorClass_TriggerClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(
                            &mut *&raw mut HouseTriggers_53,
                        ))[(h) as usize],
                    )
                });
                (unsafe {
                    let _buf: *const c_void =
                        ((&mut count as *mut i32) as *const c_void);
                    let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                    Pipe::Put(&raw mut (*pipe), _buf, _size)
                });
                index = 0;
                'loop__2: while ((index)
                    < (unsafe {
                        DynamicVectorClass_TriggerClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(
                                &mut *&raw mut HouseTriggers_53,
                            ))[(h) as usize],
                        )
                    }))
                {
                    'for_body_2: {
                        let mut target: i64 = (unsafe {
                            TriggerClass::As_Target(
                                &raw const (*(*(unsafe {
                                    DynamicVectorClass_TriggerClass_ptr_::operator_index_3(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut HouseTriggers_53,
                                        ))[(h) as usize],
                                        index,
                                    )
                                }))
                                .cast_const()),
                            )
                        });
                        (unsafe {
                            let _buf: *const c_void =
                                ((&mut target as *mut i64) as *const c_void);
                            let _size: i32 = (::std::mem::size_of::<i64>() as i32);
                            Pipe::Put(&raw mut (*pipe), _buf, _size)
                        });
                    }
                    index.postfix_inc();
                }
            }
            (unsafe {
                let _e: *mut HousesType = &mut h;
                operator_post_inc_60(_e, 0)
            });
        }
    }
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                (unsafe {
                    LayerClass::Save(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).Layer
                            [(i) as usize],
                        pipe,
                    )
                });
            }
            i.postfix_inc();
        }
    }
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_16))
                as *mut ScoreClass) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<ScoreClass>() as i32);
        Pipe::Put(&raw mut (*pipe), _buf, _size)
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        BaseClass::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)),
            pipe,
        )
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    let mut carry_count: i32 = 0;
    let mut cptr: *const CarryoverClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50)).cast_const();
    'loop_: while !((cptr).is_null()) {
        carry_count.postfix_inc();
        cptr = ((unsafe { CarryoverClass::Get_Next(&raw const (*cptr)) }) as *const CarryoverClass);
    }
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        let _buf: *const c_void = ((&mut carry_count as *mut i32) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Pipe::Put(&raw mut (*pipe), _buf, _size)
    });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    let mut object_to_write: *const CarryoverClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50)).cast_const();
    'loop_: while !((object_to_write).is_null()) {
        (unsafe {
            let _buf: *const c_void = (object_to_write as *const c_void);
            let _size: i32 = (::std::mem::size_of::<CarryoverClass>() as i32);
            Pipe::Put(&raw mut (*pipe), _buf, _size)
        });
        object_to_write = ((unsafe { CarryoverClass::Get_Next(&raw const (*object_to_write)) })
            as *const CarryoverClass);
    }
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe { Save_Misc_Values_64(pipe) });
    if !(save_net != 0) {
        (unsafe { Call_Back_63() });
    }
    (unsafe {
        let _buf: *const c_void = ((&mut save_net as *mut i32) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Pipe::Put(&raw mut (*pipe), _buf, _size)
    });
    if (save_net != 0) {
        (unsafe { Save_MPlayer_Values_65(pipe) });
    }
    (unsafe { Pipe::Flush(&raw mut (*pipe)) });
}
pub unsafe fn Save_Game_66(mut id: i32, mut descr: *const c_char, mut _a2: bool) -> bool {
    let mut name: [c_char; 512] = [(0 as c_char); 512];
    if ((id) == (-1_i32)) {
        (unsafe { cnc_strcpy(name.as_mut_ptr(), c"SAVEGAME.NET".as_ptr()) });
    } else {
        (unsafe {
            cnc_sprintf(
                name.as_mut_ptr(),
                c"SAVEGAME.%03d".as_ptr(),
                Box::new([(id).into()]),
            )
        });
    }
    return (unsafe { Save_Game_69((name.as_mut_ptr()).cast_const(), descr) });
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NowSavingGame_61_SyncCell<T>(T);
impl<T> std::ops::Deref for NowSavingGame_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NowSavingGame_61_SyncCell<T> {}
unsafe impl<T> Send for NowSavingGame_61_SyncCell<T> {}

unsafe fn __static_init_NowSavingGame_61() -> NowSavingGame_61_SyncCell<bool> {
    NowSavingGame_61_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static NowSavingGame_61: std::sync::OnceLock<NowSavingGame_61_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NowSavingGame_61_get() -> &'static bool {
    &NowSavingGame_61.get_or_init(|| unsafe { __static_init_NowSavingGame_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NowSavingGame_61_get_mut() -> &'static mut bool {
    let cell = NowSavingGame_61.get_or_init(|| unsafe { __static_init_NowSavingGame_61() });
    &mut (*(cell as *const NowSavingGame_61_SyncCell<bool> as *mut NowSavingGame_61_SyncCell<bool>)).0
}
pub unsafe fn Save_Game_69(
    mut file_name: *const c_char,
    mut descr: *const c_char,
) -> bool {
    (*NowSavingGame_61_get_mut()) = true;
    let mut save_net: i32 = 0;
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).Type as i32)
        == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
    {
        save_net = 1;
    }
    let mut scenario: u32 = 0_u32;
    let mut house: HousesType = (0 as c_char);
    scenario = ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43)).Scenario as u32);
    house = (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_36))).Class).House;
    (unsafe { Code_All_Pointers_70() });
    let mut file: BufferIOFileClass = std::mem::zeroed();
    BufferIOFileClass::construct_1(&raw mut file, file_name);
    let mut fpipe: Pipe = Pipe::default();
    fpipe.File = &raw mut file as *mut MemFileClass; fpipe.IsFile = true;
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_39)) {
        (unsafe { DLLSave_71(&mut fpipe) });
    }
    let mut descr_buf: [c_char; 44] = [(0 as c_char); 44];
    {
        let mut __tmp_25 = { (descr_buf.as_mut_ptr() as *mut c_void) };
        let mut byte_0 = __tmp_25 as *mut u8;
        for offset in 0..::std::mem::size_of::<[c_char; 44]>() {
            *byte_0.offset(offset as isize) = (('\0' as c_char) as i32) as u8;
        }
        __tmp_25
    };
    (unsafe {
        cnc_sprintf(
            descr_buf.as_mut_ptr(),
            c"%s\r\n".as_ptr(),
            Box::new([CrtArg::Str(descr)]),
        )
    });
    (unsafe {
        Pipe::Put(
            &raw mut fpipe,
            (descr_buf.as_mut_ptr() as *const c_void),
            44,
        )
    });
    (unsafe {
        let _buf: *const c_void = ((&mut scenario as *mut u32) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        Pipe::Put(&raw mut fpipe, _buf, _size)
    });
    (unsafe {
        let _buf: *const c_void =
            ((&mut house as *mut HousesType) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
        Pipe::Put(&raw mut fpipe, _buf, _size)
    });
    let mut version: u64 = (((((44) + (16777222)) as usize).wrapping_add(
        (((((((((((((((((((((((((((((((((((::std::mem::size_of::<AircraftClass>() as usize)
            .wrapping_add((::std::mem::size_of::<AircraftTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<AnimClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<AnimTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<BaseClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<BuildingClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<BuildingTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<BulletClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<BulletTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<CellClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<FactoryClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<HouseClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<HouseTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<InfantryClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<InfantryTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<LayerClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<MouseClass>() as usize))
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
            .wrapping_add((::std::mem::size_of::<TriggerClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<TriggerTypeClass>() as usize))
            as usize)
            .wrapping_add((::std::mem::size_of::<UnitClass>() as usize)) as usize)
            .wrapping_add((::std::mem::size_of::<UnitTypeClass>() as usize)) as usize)
            .wrapping_add((::std::mem::size_of::<VesselClass>() as usize)) as usize)
            .wrapping_add((::std::mem::size_of::<ScenarioClass>() as usize)) as usize)
            .wrapping_add((::std::mem::size_of::<ChronalVortexClass>() as usize)))
            as usize),
    )) as u64);
    (unsafe {
        let _buf: *const c_void = ((&mut version as *mut u64) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<u64>() as i32);
        Pipe::Put(&raw mut fpipe, _buf, _size)
    });
    let mut pos: i32 =
        ((unsafe { MemFileClass::Seek(&raw mut file as *mut MemFileClass, 0_i64, 1) }) as i32);
    let mut digest: [c_char; 20] = [(0 as c_char); 20];
    (unsafe {
        let _buf: *const c_void = (digest.as_mut_ptr() as *const c_void);
        let _size: i32 = (::std::mem::size_of::<[c_char; 20]>() as i32);
        Pipe::Put(&raw mut fpipe, _buf, _size)
    });
    let mut sha: Pipe = Pipe::default();
    let mut bpipe: Pipe = Pipe::default();
    let mut pipe: Pipe = Pipe::default();
    (unsafe {
        cnc_noop_key_pipe(
            &raw mut bpipe,
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_11))
                as *mut [c_char; 64]) as *mut c_void),
            (anon_6_MAX_KEY_LENGTH as i32),
        )
    });
    (unsafe { Pipe::Put_To(&raw mut sha, &mut fpipe) });
    (unsafe { Pipe::Put_To(&raw mut bpipe, &mut sha) });
    (unsafe { Pipe::Put_To(&raw mut pipe, &mut bpipe) });
    (unsafe { Put_All_62(&mut pipe, save_net) });
    (unsafe { Pipe::Flush(&raw mut pipe) });
    (unsafe { MemFileClass::Seek(&raw mut file as *mut MemFileClass, (pos as i64), 0) });
    (unsafe { SHA_Pipe_Result(&raw mut sha, digest.as_mut_ptr()) });
    (unsafe {
        let _buf: *const c_void = (digest.as_mut_ptr() as *const c_void);
        let _size: i32 = (::std::mem::size_of::<[c_char; 20]>() as i32);
        Pipe::Put(&raw mut fpipe, _buf, _size)
    });
    (unsafe { Pipe::End(&raw mut pipe) });
    (unsafe { Decode_All_Pointers_72() });
    (*NowSavingGame_61_get_mut()) = false;
    return (true);
}
pub unsafe fn Load_Game_73(mut id: i32) -> bool {
    let mut name: [c_char; 512] = [(0 as c_char); 512];
    if ((id) == (-1_i32)) {
        (unsafe { cnc_strcpy(name.as_mut_ptr(), c"SAVEGAME.NET".as_ptr()) });
    } else {
        (unsafe {
            cnc_sprintf(
                name.as_mut_ptr(),
                c"SAVEGAME.%03d".as_ptr(),
                Box::new([(id).into()]),
            )
        });
    }
    return (unsafe { Load_Game_74((name.as_mut_ptr()).cast_const()) });
}
pub unsafe fn Load_Game_74(mut file_name: *const c_char) -> bool {
    let mut i: i32 = 0_i32;
    let mut scenario: u32 = 0_u32;
    let mut house: HousesType = (0 as c_char);
    let mut descr_buf: [c_char; 44] = [(0 as c_char); 44];
    let mut load_net: i32 = 0;
    let mut file: RawFileClass = std::mem::zeroed();
    RawFileClass::construct_1(&raw mut file, file_name);
    if !(unsafe { MemFileClass::Is_Available(&raw mut file as *mut MemFileClass) }) {
        return (false);
    }
    let mut fstraw: Straw = Straw::default();
    fstraw.File = &raw mut file as *mut MemFileClass; fstraw.IsFile = true;
    (unsafe { Call_Back_63() });
    if (*std::cell::LazyCell::force_mut(&mut *&raw mut RunningAsDLL_39)) {
        (unsafe { DLLLoad_75(&mut fstraw) });
    }
    if ((unsafe {
        Straw::Get(
            &raw mut fstraw,
            (descr_buf.as_mut_ptr() as *mut c_void),
            44,
        )
    }) != (44))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *mut c_void = ((&mut scenario as *mut u32) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        Straw::Get(&raw mut fstraw, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *mut c_void = ((&mut house as *mut HousesType) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
        Straw::Get(&raw mut fstraw, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<HousesType>()))
    {
        return (false);
    }
    let mut version: u64 = 0_u64;
    if (((unsafe {
        let _buf: *mut c_void = ((&mut version as *mut u64) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<u64>() as i32);
        Straw::Get(&raw mut fstraw, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u64>()))
    {
        return (false);
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut GameVersion_59)) = version;
    if ((version as usize)
        != ((((44) + (16777222)) as usize).wrapping_add(
            (((((((((((((((((((((((((((((((((((::std::mem::size_of::<AircraftClass>() as usize)
                .wrapping_add((::std::mem::size_of::<AircraftTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<AnimClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<AnimTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BaseClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BuildingClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BuildingTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BulletClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BulletTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<CellClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<FactoryClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<HouseClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<HouseTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<InfantryClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<InfantryTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<LayerClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<MouseClass>() as usize))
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
                .wrapping_add((::std::mem::size_of::<TriggerClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TriggerTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<UnitClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<UnitTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<VesselClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<ScenarioClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<ChronalVortexClass>() as usize)))
                as usize),
        )))
    {
        return (false);
    }
    let mut digest: [c_char; 20] = [(0 as c_char); 20];
    (unsafe {
        let _buf: *mut c_void = (digest.as_mut_ptr() as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<[c_char; 20]>() as i32);
        Straw::Get(&raw mut fstraw, _buf, _size)
    });
    let mut pos: i64 = (unsafe { MemFileClass::Seek(&raw mut file as *mut MemFileClass, 0_i64, 1) });
    let mut sha: Straw = Straw::default();
    (unsafe { Straw::Get_From_4(&raw mut sha, &mut fstraw) });
    'loop_: while true {
        if (((unsafe {
            let _buf: *mut c_void =
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut _staging_buffer_12)).as_mut_ptr()
                    as *mut c_void);
            let _size: i32 = (::std::mem::size_of::<[c_char; 4096]>() as i32);
            Straw::Get(&raw mut sha, _buf, _size)
        }) as usize)
            != (::std::mem::size_of::<[c_char; 4096]>()))
        {
            break;
        };
    }
    let mut actual: [c_char; 20] = [(0 as c_char); 20];
    (unsafe { SHA_Straw_Result(&raw mut sha, actual.as_mut_ptr()) });
    (unsafe { Straw::Get_From_3(&raw mut sha, std::ptr::null_mut()) });
    (unsafe { Call_Back_63() });
    if (({
        let mut sa = core::slice::from_raw_parts(
            (actual.as_mut_ptr() as *const c_void) as *const u8,
            ::std::mem::size_of::<[c_char; 20]>(),
        );
        let mut sb = core::slice::from_raw_parts(
            (digest.as_mut_ptr() as *const c_void) as *const u8,
            ::std::mem::size_of::<[c_char; 20]>(),
        );
        let mut diff = 0_i32;
        for (x, y) in sa.iter().zip(sb.iter()) {
            if x != y {
                diff = (*x as i32) - (*y as i32);
                break;
            }
        }
        diff
    }) != (0))
    {
        return (false);
    }
    (unsafe { MemFileClass::Seek(&raw mut file as *mut MemFileClass, pos, 0) });
    let mut bstraw: Straw = Straw::default();
    let mut straw: Straw = Straw::default();
    (unsafe {
        cnc_noop_key_straw(
            &raw mut bstraw,
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut FastKey_11))
                as *mut [c_char; 64]) as *mut c_void),
            (anon_6_MAX_KEY_LENGTH as i32),
        )
    });
    (unsafe { Straw::Get_From_4(&raw mut bstraw, &mut fstraw) });
    (unsafe { Straw::Get_From_4(&raw mut straw, &mut bstraw) });
    (unsafe { Clear_Scenario_76() });
    (unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                as *mut ScenarioClass) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<ScenarioClass>() as i32);
        Straw::Get(&raw mut straw, _buf, _size)
    });
    if (load_net != 0) {
        let mut scenario_file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut scenario_file, 
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                    .ScenarioName
                    .as_mut_ptr())
                .cast_const()
            );
        if !(unsafe { MemFileClass::Is_Available(&raw mut scenario_file as *mut MemFileClass) }) {
            let mut cd: i32 = -1_i32;
            if (unsafe {
                Is_Mission_Counterstrike_77(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                        .ScenarioName
                        .as_mut_ptr(),
                )
            }) {
                cd = 2;
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)) = cd;
            if !(unsafe {
                Force_CD_Available_78(
                    (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)),
                )
            }) {
                (unsafe { Emergency_Exit_79(1) });
            }
            (unsafe {
                SessionClass::Read_Scenario_Descriptions(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)),
                )
            });
        } else {
            let mut current_drive: i32 = (unsafe { CCFileClass::Get_CD_Drive() });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)) =
                (unsafe { Get_CD_Index_80(current_drive, ((1) * (60))) });
        }
    }
    (unsafe {
        MapClass::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)),
            &mut straw,
        )
    });
    (unsafe { Call_Back_63() });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_18)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_20)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_21)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_22)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_23)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_24)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_25)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_26)),
            &mut straw,
        )
    });
    (unsafe { Call_Back_63() });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_27)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_28)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_29)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_30)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_31)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_32)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_33)),
            &mut straw,
        )
    });
    (unsafe {
        HeapStub::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_34)),
            &mut straw,
        )
    });
    (unsafe {
        LogicClass::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_15)),
            &mut straw,
        )
    });
    let mut count: i32 = 0_i32;
    (unsafe {
        let _buf: *mut c_void = ((&mut count as *mut i32) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Straw::Get(&raw mut straw, _buf, _size)
    });
    (unsafe {
        DynamicVectorClass_TriggerClass_ptr_::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggers_51)),
        )
    });
    let mut index: i32 = 0_i32;
    index = 0;
    'loop_: while ((index) < (count)) {
        'for_body: {
            let mut target: i64 = 0_i64;
            (unsafe {
                let _buf: *mut c_void = ((&mut target as *mut i64) as *mut c_void);
                let _size: i32 = (::std::mem::size_of::<i64>() as i32);
                Straw::Get(&raw mut straw, _buf, _size)
            });
            (unsafe {
                let mut _v: *mut TriggerClass = (unsafe { As_Trigger_81(target) });
                DynamicVectorClass_TriggerClass_ptr_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MapTriggers_51)),
                    &mut _v,
                )
            });
        }
        index.postfix_inc();
    }
    (unsafe {
        let _buf: *mut c_void = ((&mut count as *mut i32) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Straw::Get(&raw mut straw, _buf, _size)
    });
    (unsafe {
        DynamicVectorClass_TriggerClass_ptr_::Clear(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggers_52)),
        )
    });
    index = 0;
    'loop_: while ((index) < (count)) {
        'for_body: {
            let mut target: i64 = 0_i64;
            (unsafe {
                let _buf: *mut c_void = ((&mut target as *mut i64) as *mut c_void);
                let _size: i32 = (::std::mem::size_of::<i64>() as i32);
                Straw::Get(&raw mut straw, _buf, _size)
            });
            (unsafe {
                let mut _v: *mut TriggerClass = (unsafe { As_Trigger_81(target) });
                DynamicVectorClass_TriggerClass_ptr_::Add(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut LogicTriggers_52)),
                    &mut _v,
                )
            });
        }
        index.postfix_inc();
    }
    {
        let mut h: HousesType = HousesType_HOUSE_FIRST;
        'loop_: while ((h as i32) < (HousesType_HOUSE_COUNT as i32)) {
            'for_body: {
                (unsafe {
                    let _buf: *mut c_void =
                        ((&mut count as *mut i32) as *mut c_void);
                    let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                    Straw::Get(&raw mut straw, _buf, _size)
                });
                (unsafe {
                    DynamicVectorClass_TriggerClass_ptr_::Clear(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTriggers_53))
                            [(h) as usize],
                    )
                });
                index = 0;
                'loop__3: while ((index) < (count)) {
                    'for_body_3: {
                        let mut target: i64 = 0_i64;
                        (unsafe {
                            let _buf: *mut c_void =
                                ((&mut target as *mut i64) as *mut c_void);
                            let _size: i32 = (::std::mem::size_of::<i64>() as i32);
                            Straw::Get(&raw mut straw, _buf, _size)
                        });
                        (unsafe {
                            let mut _v: *mut TriggerClass = (unsafe { As_Trigger_81(target) });
                            DynamicVectorClass_TriggerClass_ptr_::Add(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut HouseTriggers_53,
                                ))[(h) as usize],
                                &mut _v,
                            )
                        });
                    }
                    index.postfix_inc();
                }
            }
            (unsafe {
                let _e: *mut HousesType = &mut h;
                operator_post_inc_60(_e, 0)
            });
        }
    }
    i = 0;
    'loop_: while ((i) < (3)) {
        'for_body: {
            (unsafe {
                LayerClass::Load(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).Layer
                        [(i) as usize],
                    &mut straw,
                )
            });
        }
        i.postfix_inc();
    }
    (unsafe { Call_Back_63() });
    (unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_16))
                as *mut ScoreClass) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<ScoreClass>() as i32);
        Straw::Get(&raw mut straw, _buf, _size)
    });
    {
        let mut __p: *mut ScoreClass = Box::leak(Box::new(std::mem::zeroed()));
        {
            let mut __tmp_26: NoInitClass = <NoInitClass>::default();
            ScoreClass::construct_1(__p, &mut __tmp_26)
        };
        __p
    };
    (unsafe {
        BaseClass::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)),
            &mut straw,
        )
    });
    'loop_: while !((*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50)).is_null()) {
        let mut cptr: *mut CarryoverClass = ((unsafe {
            CarryoverClass::Get_Next(
                &raw const (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50))
                    .cast_const()),
            )
        }) as *mut CarryoverClass);
        (unsafe {
            CarryoverClass::Remove(
                &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50))),
            )
        });
        {
            let mut __p = (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50)) = cptr;
    }
    let mut carry_count: i32 = 0;
    (unsafe {
        let _buf: *mut c_void = ((&mut carry_count as *mut i32) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Straw::Get(&raw mut straw, _buf, _size)
    });
    'loop_: while (carry_count != 0) {
        let mut cptr: *mut CarryoverClass = {
            let mut __p: *mut CarryoverClass = Box::leak(Box::new(std::mem::zeroed()));
            
            __p
        };
        assert!(!((cptr).is_null()));
        (unsafe {
            Straw::Get(
                &raw mut straw,
                (cptr as *mut c_void),
                (::std::mem::size_of::<CarryoverClass>() as i32),
            )
        });
        {
            let mut __p: *mut CarryoverClass = Box::leak(Box::new(std::mem::zeroed()));
            {
                let mut __tmp_27: NoInitClass = <NoInitClass>::default();
                CarryoverClass::construct_1(__p, &mut __tmp_27)
            };
            __p
        };
        (unsafe { CarryoverClass::Zap(&raw mut (*cptr)) });
        if !(!(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50)).is_null()) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50)) = cptr;
        } else {
            (unsafe {
                CarryoverClass::Add_Tail(
                    &raw mut (*cptr),
                    &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Carryover_50))),
                )
            });
        }
        carry_count.postfix_dec();
    }
    (unsafe { Call_Back_63() });
    (unsafe { Load_Misc_Values_82(&mut straw) });
    (unsafe {
        let _buf: *mut c_void = ((&mut load_net as *mut i32) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Straw::Get(&raw mut straw, _buf, _size)
    });
    if (load_net != 0) {
        (unsafe { Load_MPlayer_Values_83(&mut straw) });
    }
    (unsafe { MemFileClass::Close(&raw mut file as *mut MemFileClass) });
    (unsafe { Decode_All_Pointers_72() });
    (unsafe {
        MapClass::Init_IO(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)))
    });
    (unsafe {
        MapClass::Flag_To_Redraw(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)),
            true,
        )
    });
    (unsafe { Post_Load_Game_84(load_net) });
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
                operator_post_inc_60(_e, 0)
            });
        }
    }
    (unsafe { Call_Back_63() });
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)) != (-2_i32))
        && (!(load_net != 0))
    {
        if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43)).Scenario) == (1)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)) = -1_i32;
        } else {
            if (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_36))).Class).House
                as i32)
                != (HousesType_HOUSE_USSR as i32))
                && (((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_36))).Class)
                    .House as i32)
                    != (HousesType_HOUSE_UKRAINE as i32))
            {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)) = 0;
            } else {
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)) = 1;
            }
        }
    } else {
        if (load_net != 0) {
            let mut scenario_file: CCFileClass = std::mem::zeroed();
    CCFileClass::construct_1(&raw mut scenario_file, 
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                        .ScenarioName
                        .as_mut_ptr())
                    .cast_const()
                );
            {
                let mut s: i32 = 0;
                'loop_: while ((s)
                    < (unsafe {
                        DynamicVectorClass_ScenarioDescClass_ptr_::Count(
                            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                                .Scenarios,
                        )
                    }))
                {
                    'for_body: {
                        if ((unsafe {
                            ScenarioDescClass::Description(
                                &raw const (*(*(unsafe {
                                    DynamicVectorClass_ScenarioDescClass_ptr_::operator_index_3(
                                        &raw mut (*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_44,
                                        ))
                                        .Scenarios,
                                        s,
                                    )
                                }))
                                .cast_const()),
                            )
                        }) == (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                            .Description
                            .as_mut_ptr())
                        .cast_const()))
                        {
                            {
                                if ::std::mem::size_of::<[c_char; 64]>() != 0 {
                                    ::std::ptr::copy_nonoverlapping(
                                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                                            .Description
                                            .as_mut_ptr()
                                            as *const c_void),
                                        ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_44,
                                        ))
                                        .Options
                                        .ScenarioDescription
                                        .as_mut_ptr()
                                            as *mut c_void),
                                        ::std::mem::size_of::<[c_char; 64]>(),
                                    )
                                }
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                                    .Options
                                    .ScenarioDescription
                                    .as_mut_ptr()
                                    as *mut c_void)
                            };
                            {
                                if ::std::mem::size_of::<[c_char; 512]>() != 0 {
                                    ::std::ptr::copy_nonoverlapping(
                                        ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                                            .ScenarioName
                                            .as_mut_ptr()
                                            as *const c_void),
                                        ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_44,
                                        ))
                                        .ScenarioFileName
                                        .as_mut_ptr()
                                            as *mut c_void),
                                        ::std::mem::size_of::<[c_char; 512]>(),
                                    )
                                }
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                                    .ScenarioFileName
                                    .as_mut_ptr()
                                    as *mut c_void)
                            };
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                                .ScenarioFileLength =
                                (unsafe { MemFileClass::Size(&raw mut scenario_file as *mut MemFileClass) });
                            {
                                let mut __tmp_28 = {
                                    ((unsafe {
                                        ScenarioDescClass :: Get_Digest ( &raw const ( * ( ( * ( unsafe { DynamicVectorClass_ScenarioDescClass_ptr_ :: operator_index_3 ( &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)) . Scenarios , s , ) } ) ) ) .cast_const() ) , )
                                    })
                                        as *const c_void)
                                };
                                if ::std::mem::size_of::<[c_char; 20]>() != 0 {
                                    ::std::ptr::copy_nonoverlapping(
                                        __tmp_28,
                                        ((*std::cell::LazyCell::force_mut(
                                            &mut *&raw mut Session_44,
                                        ))
                                        .ScenarioDigest
                                        .as_mut_ptr()
                                            as *mut c_void),
                                        ::std::mem::size_of::<[c_char; 20]>(),
                                    )
                                }
                                ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                                    .ScenarioDigest
                                    .as_mut_ptr()
                                    as *mut c_void)
                            };
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                                .ScenarioIsOfficial = (unsafe {
                                ScenarioDescClass::Get_Official(
                                    &raw const (*(*(unsafe {
                                        DynamicVectorClass_ScenarioDescClass_ptr_::operator_index_3(
                                            &raw mut (*std::cell::LazyCell::force_mut(
                                                &mut *&raw mut Session_44,
                                            ))
                                            .Scenarios,
                                            s,
                                        )
                                    }))
                                    .cast_const()),
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43)).Scenario = s;
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                                .Options
                                .ScenarioIndex = s;
                            break 'loop_;
                        }
                    }
                    s.postfix_inc();
                }
            }
        }
    }
    if !(unsafe {
        Force_CD_Available_78((*std::cell::LazyCell::force_mut(&mut *&raw mut RequiredCD_40)))
    }) {
        (unsafe { Prog_End_85(c"Load_Game Force_CD_Available failed".as_ptr(), true) });
        (unsafe { Emergency_Exit_79(1) });
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut ScenarioInit_41)) = 0;
    if (load_net != 0) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).LoadGame = true;
    }
    (unsafe {
        MapClass::Reload_Sidebar(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)))
    });
    let mut ini: CCINIClass = std::mem::zeroed();
    let mut result: i32 = (unsafe {
        CCINIClass::Load(
            &raw mut ini,
            {
                let mut __v: CCFileClass = std::mem::zeroed();
                CCFileClass::construct_1(
                    &raw mut __v,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43))
                        .ScenarioName
                        .as_mut_ptr())
                    .cast_const(),
                );
                __v
            },
            true,
        )
    });
    (unsafe {
        RuleClass::General(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::Recharge(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::AI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::Powerups(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::Land_Types(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::Themes(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::IQ(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::Objects(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::Difficulty(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RuleINI_48)),
        )
    });
    (unsafe {
        RuleClass::General(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::Recharge(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::AI(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::Powerups(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::Land_Types(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::Themes(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::IQ(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::Objects(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    (unsafe {
        RuleClass::Difficulty(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)),
            &mut ini,
        )
    });
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43)).TransitTheme as i32)
        == (ThemeType_THEME_NONE as i32))
    {
        (unsafe {
            ThemeClass::Queue_Song(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_49)),
                ThemeType_THEME_FIRST,
            )
        });
    } else {
        (unsafe {
            ThemeClass::Queue_Song(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Theme_49)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Scen_43)).TransitTheme,
            )
        });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).Type as i32)
        == (GameType_GAME_GLYPHX_MULTIPLAYER as i32))
    {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)).IsSmartDefense = true;
    }
    return (true);
}
pub unsafe fn Save_Misc_Values_64(file: *mut Pipe) -> bool {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    let mut count: i32 = 0_i32;
    let mut ptr: *mut ObjectClass = std::ptr::null_mut();
    let mut x: i32 =
        ((*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_36))).Class).House as i32);
    (unsafe {
        let _buf: *const c_void = ((&mut x as *mut i32) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_37)) as *mut i64)
                as *const c_void);
        let _size: i32 = (::std::mem::size_of::<i64>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    i = 0;
    'loop_: while ((i) < (anon_13_COUNT as i32)) {
        'for_body: {
            let selection: *mut DynamicVectorClass_ObjectClass_ptr_ = (unsafe {
                SelectedObjectsType::Raw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_35)),
                    i,
                )
            });
            count =
                (unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(&raw const (*selection)) });
            (unsafe {
                let _buf: *const c_void =
                    ((&mut count as *mut i32) as *const c_void);
                let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                Pipe::Put(&raw mut (*file), _buf, _size)
            });
            j = 0;
            'loop__4: while ((j) < (count)) {
                'for_body_4: {
                    ptr = (*(unsafe {
                        DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                            &raw mut (*selection),
                            j,
                        )
                    }));
                    (unsafe {
                        let _buf: *const c_void =
                            ((&mut ptr as *mut *mut ObjectClass) as *const c_void);
                        let _size: i32 = (::std::mem::size_of::<*mut ObjectClass>() as i32);
                        Pipe::Put(&raw mut (*file), _buf, _size)
                    });
                }
                j.postfix_inc();
            }
        }
        i.postfix_inc();
    }
    (unsafe {
        ChronalVortexClass::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_54)),
            file,
        )
    });
    (unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTanyaDead_55))
                as *mut bool) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<bool>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SaveTanya_56)) as *mut bool)
                as *const c_void);
        let _size: i32 = (::std::mem::size_of::<bool>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    return (true);
}
pub unsafe fn Load_Misc_Values_82(file: *mut Straw) -> bool {
    let mut ptr: *mut ObjectClass = std::ptr::null_mut();
    let mut x: i32 = 0_i32;
    (unsafe {
        let _buf: *mut c_void = ((&mut x as *mut i32) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_36)) =
        (unsafe { HouseClass::As_Pointer(((x) as HousesType)) });
    (unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Frame_37)) as *mut i64)
                as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<i64>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (anon_13_COUNT as i32)) {
            'for_body: {
                let selection: *mut DynamicVectorClass_ObjectClass_ptr_ = (unsafe {
                    SelectedObjectsType::Raw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_35)),
                        i,
                    )
                });
                let mut count: i32 = 0_i32;
                (unsafe {
                    let _buf: *mut c_void =
                        ((&mut count as *mut i32) as *mut c_void);
                    let _size: i32 = (::std::mem::size_of::<i32>() as i32);
                    Straw::Get(&raw mut (*file), _buf, _size)
                });
                {
                    let mut j: i32 = 0;
                    'loop__5: while ((j) < (count)) {
                        'for_body_5: {
                            (unsafe {
                                let _buf: *mut c_void =
                                    ((&mut ptr as *mut *mut ObjectClass) as *mut c_void);
                                let _size: i32 = (::std::mem::size_of::<*mut ObjectClass>() as i32);
                                Straw::Get(&raw mut (*file), _buf, _size)
                            });
                            (unsafe {
                                DynamicVectorClass_ObjectClass_ptr_::Add(
                                    &raw mut (*selection),
                                    &ptr,
                                )
                            });
                        }
                        j.postfix_inc();
                    }
                }
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        ChronalVortexClass::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut ChronalVortex_54)),
            file,
        )
    });
    (unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTanyaDead_55))
                as *mut bool) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<bool>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SaveTanya_56)) as *mut bool)
                as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<bool>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    return (true);
}
pub unsafe fn Save_MPlayer_Values_65(file: *mut Pipe) -> bool {
    (unsafe {
        SessionClass::Save(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)),
            file,
        )
    });
    (unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_38)) as *mut u32)
                as *const c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_57))
                as *mut bool) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<bool>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_58)) as *mut i32)
                as *const c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *const c_void = ((&raw mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut Whom_42,
        )) as *mut HousesType) as *const c_void);
        let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
        Pipe::Put(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        Pipe::Put(
            &raw mut (*file),
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_45))
                as *mut SpecialClass) as *const c_void),
            (::std::mem::size_of::<SpecialClass>() as i32),
        )
    });
    (unsafe {
        Pipe::Put(
            &raw mut (*file),
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_46))
                as *mut GameOptionsClass) as *const c_void),
            (::std::mem::size_of::<GameOptionsClass>() as i32),
        )
    });
    return (true);
}
pub unsafe fn Load_MPlayer_Values_83(file: *mut Straw) -> bool {
    (unsafe {
        SessionClass::Load(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)),
            file,
        )
    });
    (unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut BuildLevel_38)) as *mut u32)
                as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<u32>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Debug_Unshroud_57))
                as *mut bool) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<bool>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut c_void =
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Seed_58)) as *mut i32)
                as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<i32>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        let _buf: *mut c_void = ((&raw mut (*std::cell::LazyCell::force_mut(
            &mut *&raw mut Whom_42,
        )) as *mut HousesType) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<HousesType>() as i32);
        Straw::Get(&raw mut (*file), _buf, _size)
    });
    (unsafe {
        Straw::Get(
            &raw mut (*file),
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Special_45))
                as *mut SpecialClass) as *mut c_void),
            (::std::mem::size_of::<SpecialClass>() as i32),
        )
    });
    (unsafe {
        Straw::Get(
            &raw mut (*file),
            ((&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Options_46))
                as *mut GameOptionsClass) as *mut c_void),
            (::std::mem::size_of::<GameOptionsClass>() as i32),
        )
    });
    return (true);
}
pub unsafe fn Code_All_Pointers_70() {
    let mut i: i32 = 0_i32;
    let mut j: i32 = 0_i32;
    (unsafe {
        MapClass::Code_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)))
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_20)))
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_22)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_23)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_24)))
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_25)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_26)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_27)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_28)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_29)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_30)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_31)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_32)))
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_33)),
        )
    });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_34)),
        )
    });
    (unsafe {
        LogicClass::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_15)),
        )
    });
    i = 0;
    'loop_: while ((i) < (3)) {
        'for_body: {
            (unsafe {
                LayerClass::Code_Pointers(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).Layer
                        [(i) as usize],
                )
            });
        }
        i.postfix_inc();
    }
    (unsafe {
        ScoreClass::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_16)),
        )
    });
    (unsafe {
        BaseClass::Code_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)))
    });
    i = 0;
    'loop_: while ((i) < (anon_13_COUNT as i32)) {
        'for_body: {
            let selection: *mut DynamicVectorClass_ObjectClass_ptr_ = (unsafe {
                SelectedObjectsType::Raw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_35)),
                    i,
                )
            });
            j = 0;
            'loop__6: while ((j)
                < (unsafe { DynamicVectorClass_ObjectClass_ptr_::Count(&raw const (*selection)) }))
            {
                'for_body_6: {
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
    (unsafe { DLL_Code_Pointers_86() });
    (unsafe {
        HeapStub::Code_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_18)),
        )
    });
}
pub unsafe fn Decode_All_Pointers_72() {
    (unsafe {
        MapClass::Decode_Pointers(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)))
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Houses_18)),
        )
    });
    (unsafe { DLL_Decode_Pointers_87() });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Teams_20)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_22)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_23)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Anims_24)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_25)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_26)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_27)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_28)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_29)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Templates_30)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_31)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Units_32)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Factories_33)),
        )
    });
    (unsafe {
        HeapStub::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_34)),
        )
    });
    (unsafe {
        LogicClass::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Logic_15)),
        )
    });
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (3)) {
            'for_body: {
                (unsafe {
                    LayerClass::Decode_Pointers(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).Layer
                            [(i) as usize],
                    )
                });
            }
            i.postfix_inc();
        }
    }
    (unsafe {
        ScoreClass::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Score_16)),
        )
    });
    (unsafe {
        BaseClass::Decode_Pointers(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Base_17)),
        )
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Whom_42)) =
        (*(*(*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_36))).Class).House;
    assert!(!((*std::cell::LazyCell::force_mut(&mut *&raw mut PlayerPtr_36)).is_null()));
    {
        let mut index: i32 = 0;
        'loop_: while ((index) < (anon_13_COUNT as i32)) {
            'for_body: {
                let selection: *mut DynamicVectorClass_ObjectClass_ptr_ = (unsafe {
                    SelectedObjectsType::Raw(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentObject_35)),
                        index,
                    )
                });
                {
                    let mut j: i32 = 0;
                    'loop__7: while ((j)
                        < (unsafe {
                            DynamicVectorClass_ObjectClass_ptr_::Count(&raw const (*selection))
                        }))
                    {
                        'for_body_7: {
                            (*(unsafe {
                                DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                                    &raw mut (*selection),
                                    j,
                                )
                            })) = (unsafe {
                                As_Object_88(
                                    ((*(unsafe {
                                        DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                                            &raw mut (*selection),
                                            j,
                                        )
                                    })) as i64),
                                )
                            });
                            assert!(
                                !((*(unsafe {
                                    DynamicVectorClass_ObjectClass_ptr_::operator_index_3(
                                        &raw mut (*selection),
                                        j,
                                    )
                                }))
                                .is_null())
                            );
                        }
                        j.postfix_inc();
                    }
                }
            }
            index.postfix_inc();
        }
    }
    if !((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).PendingObjectPtr).is_null() {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).PendingObject = (unsafe {
            ObjectClass::Class_Of(
                &raw const (*((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14))
                    .PendingObjectPtr)
                    .cast_const()),
            )
        });
        assert!(
            !(((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).PendingObject).is_null())
        );
        (unsafe {
            let _shape: *const i16 = (unsafe {
                ObjectTypeClass::Occupy_List(
                    &raw const (*((*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14))
                        .PendingObject)
                        .cast_const()),
                    true,
                )
            });
            MapClass::Set_Cursor_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)),
                _shape,
            )
        });
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)).PendingObject =
            std::ptr::null_mut();
        (unsafe {
            MapClass::Set_Cursor_Shape(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_14)),
                std::ptr::null(),
            )
        });
    }
}
pub unsafe fn Get_Savefile_Info_89(
    mut id: i32,
    mut buf: *mut c_char,
    mut scenp: *mut u32,
    mut housep: *mut HousesType,
) -> bool {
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
    let mut file: BufferIOFileClass = std::mem::zeroed();
    BufferIOFileClass::construct_1(&raw mut file, (name.as_mut_ptr()).cast_const());
    let mut straw: Straw = Straw::default();
    straw.File = &raw mut file as *mut MemFileClass; straw.IsFile = true;
    if ((unsafe {
        Straw::Get(
            &raw mut straw,
            (descr_buf.as_mut_ptr() as *mut c_void),
            44,
        )
    }) != (44))
    {
        return (false);
    }
    descr_buf[((cnc_strlen((descr_buf.as_mut_ptr()).cast_const())).wrapping_sub(2_usize))] =
        ('\0' as c_char);
    (unsafe { cnc_strcpy(buf, (descr_buf.as_mut_ptr()).cast_const()) });
    if (((unsafe {
        Straw::Get(
            &raw mut straw,
            (scenp as *mut c_void),
            (::std::mem::size_of::<u32>() as i32),
        )
    }) as usize)
        != (::std::mem::size_of::<u32>()))
    {
        return (false);
    }
    if (((unsafe {
        Straw::Get(
            &raw mut straw,
            (housep as *mut c_void),
            (::std::mem::size_of::<HousesType>() as i32),
        )
    }) as usize)
        != (::std::mem::size_of::<HousesType>()))
    {
        return (false);
    }
    if (((unsafe {
        let _buf: *mut c_void = ((&mut version as *mut u64) as *mut c_void);
        let _size: i32 = (::std::mem::size_of::<u64>() as i32);
        Straw::Get(&raw mut straw, _buf, _size)
    }) as usize)
        != (::std::mem::size_of::<u64>()))
    {
        return (false);
    }
    if ((version as usize)
        != ((((44) + (16777222)) as usize).wrapping_add(
            (((((((((((((((((((((((((((((((((((::std::mem::size_of::<AircraftClass>() as usize)
                .wrapping_add((::std::mem::size_of::<AircraftTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<AnimClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<AnimTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BaseClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BuildingClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BuildingTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BulletClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<BulletTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<CellClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<FactoryClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<HouseClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<HouseTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<InfantryClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<InfantryTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<LayerClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<MouseClass>() as usize))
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
                .wrapping_add((::std::mem::size_of::<TriggerClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<TriggerTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<UnitClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<UnitTypeClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<VesselClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<ScenarioClass>() as usize))
                as usize)
                .wrapping_add((::std::mem::size_of::<ChronalVortexClass>() as usize)))
                as usize),
        )))
    {
        return (false);
    }
    return (true);
}
pub unsafe fn Reconcile_Players_90() -> i32 {
    let mut i: i32 = 0_i32;
    let mut found: i32 = 0_i32;
    let mut house: HousesType = (0 as c_char);
    let mut housep: *mut HouseClass = std::ptr::null_mut();
    if ((unsafe {
        DynamicVectorClass_PlayerClass_ptr_::Count(
            &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).Players,
        )
    }) == (0))
    {
        return ((true) as i32);
    }
    i = 0;
    'loop_: while ((i)
        < (unsafe {
            DynamicVectorClass_PlayerClass_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).Players,
            )
        }))
    {
        'for_body: {
            found = 0;
            house = HousesType_HOUSE_MULTI1;
            'loop__8: while ((house as i32)
                < ((HousesType_HOUSE_MULTI1 as i32)
                    + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).MaxPlayers)))
            {
                'for_body_8: {
                    housep = (unsafe { HouseClass::As_Pointer(house) });
                    if !(!(housep).is_null()) {
                        break 'for_body_8;
                    }
                    if !((unsafe {
                        stricmp_0(
                            ((*(*(unsafe {
                                DynamicVectorClass_PlayerClass_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_44,
                                    ))
                                    .Players,
                                    i,
                                )
                            })))
                            .Name
                            .as_mut_ptr())
                            .cast_const(),
                            ((*housep).IniName.as_mut_ptr()).cast_const(),
                        )
                    }) != 0)
                    {
                        found = 1;
                        break 'loop__8;
                    }
                }
                (unsafe {
                    let _e: *mut HousesType = &mut house;
                    operator_post_inc_60(_e, 0)
                });
            }
            if !(found != 0) {
                return ((false) as i32);
            }
        }
        i.postfix_inc();
    }
    house = HousesType_HOUSE_MULTI1;
    'loop_: while ((house as i32)
        < ((HousesType_HOUSE_MULTI1 as i32)
            + ((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).MaxPlayers)))
    {
        'for_body: {
            housep = (unsafe { HouseClass::As_Pointer(house) });
            if !(!(housep).is_null()) {
                break 'for_body;
            }
            if !((*housep).IsHuman) {
                break 'for_body;
            }
            found = 0;
            i = 0;
            'loop__9: while ((i)
                < (unsafe {
                    DynamicVectorClass_PlayerClass_ptr_::Count(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                            .Players,
                    )
                }))
            {
                'for_body_9: {
                    if !((unsafe {
                        stricmp_0(
                            ((*(*(unsafe {
                                DynamicVectorClass_PlayerClass_ptr_::operator_index_3(
                                    &raw mut (*std::cell::LazyCell::force_mut(
                                        &mut *&raw mut Session_44,
                                    ))
                                    .Players,
                                    i,
                                )
                            })))
                            .Name
                            .as_mut_ptr())
                            .cast_const(),
                            ((*housep).IniName.as_mut_ptr()).cast_const(),
                        )
                    }) != 0)
                    {
                        found = 1;
                        (*(*(unsafe {
                            DynamicVectorClass_PlayerClass_ptr_::operator_index_3(
                                &raw mut (*std::cell::LazyCell::force_mut(
                                    &mut *&raw mut Session_44,
                                ))
                                .Players,
                                i,
                            )
                        })))
                        .Player
                        .ID = house;
                        break 'loop__9;
                    }
                }
                i.postfix_inc();
            }
            if !(found != 0) {
                (*housep).IsHuman = false;
                (*housep).IsStarted = true;
                (*housep).IQ = (*std::cell::LazyCell::force_mut(&mut *&raw mut Rule_47)).MaxIQ;
                (unsafe {
                    cnc_strcpy(
                        (*housep).IniName.as_mut_ptr(),
                        (unsafe { Text_String_91(0) }),
                    )
                });
                (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44))
                    .NumPlayers
                    .postfix_dec();
            }
        }
        (unsafe {
            let _e: *mut HousesType = &mut house;
            operator_post_inc_60(_e, 0)
        });
    }
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).NumPlayers)
        == (unsafe {
            DynamicVectorClass_PlayerClass_ptr_::Count(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Session_44)).Players,
            )
        }))
    {
        return ((true) as i32);
    } else {
        return ((false) as i32);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn MPlayer_Save_Message_92() {}
pub unsafe fn __cpp2rust_init_globals() {
    *NowSavingGame_61_get();
}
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
    let v: Vec<CncMemFile> = (0..16).map(|_| CncMemFile { Name: [0; 64], Data: vec![0u8; 262144].into_boxed_slice(), Len: 0, Used: false }).collect();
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
    let n = len.min(262144) as usize;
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
impl MemFileClass {
    pub unsafe fn Seek(this: *mut Self, pos: i64, dir: i32) -> i64 {
        if dir == 1 { (*this).Pos += pos; } else { (*this).Pos = pos; }
        (*this).Pos
    }
    pub unsafe fn Size(this: *mut Self) -> i64 {
        let f = cnc_mem_find((*this).Name.as_ptr(), false);
        if f.is_null() { 0 } else { (*f).Len }
    }
    pub unsafe fn Is_Available(this: *mut Self) -> bool {
        if CNC_FAIL_OPEN != 0 { return false; }
        !cnc_mem_find((*this).Name.as_ptr(), false).is_null()
    }
    pub unsafe fn Close(this: *mut Self) { (*this).Pos = 0; }
}
impl CCFileClass {
    pub unsafe fn Get_CD_Drive() -> i32 { CNC_Record_Str("Get_CD_Drive"); 0 }
}
pub unsafe fn cnc_noop_key_pipe(_t: *mut Pipe, _k: *mut c_void, _l: i32) {}
pub unsafe fn cnc_noop_key_straw(_t: *mut Straw, _k: *mut c_void, _l: i32) {}
pub unsafe fn SHA_Pipe_Result(_t: *mut Pipe, digest: *mut c_char) {
    for i in 0..20 { *digest.add(i) = 0; }
}
pub unsafe fn SHA_Straw_Result(_t: *mut Straw, digest: *mut c_char) {
    for i in 0..20 { *digest.add(i) = 0; }
}
impl Pipe {
    pub unsafe fn Put(this: *mut Self, buf: *const c_void, size: i32) -> i32 {
        if CNC_FAIL_WRITE != 0 { return 0; }
        if (*this).IsFile {
            let file = (*this).File;
            if file.is_null() { return 0; }
            let f = cnc_mem_find((*file).Name.as_ptr(), true);
            if f.is_null() { return 0; }
            if (*file).Pos + (size as i64) > 262144 { return 0; }
            std::ptr::copy_nonoverlapping(buf as *const u8, (*f).Data.as_mut_ptr().cast::<u8>().add((*file).Pos as usize), size as usize);
            (*file).Pos += size as i64;
            if (*file).Pos > (*f).Len { (*f).Len = (*file).Pos; }
            return size;
        }
        if !(*this).Next.is_null() { return Pipe::Put((*this).Next, buf, size); }
        size
    }
}
impl Straw {
    pub unsafe fn Get(this: *mut Self, buf: *mut c_void, size: i32) -> i32 {
        if (*this).IsFile {
            let file = (*this).File;
            if file.is_null() { return 0; }
            let f = cnc_mem_find((*file).Name.as_ptr(), false);
            if f.is_null() { return 0; }
            let avail = ((*f).Len - (*file).Pos).max(0);
            let n = (size as i64).min(avail) as usize;
            std::ptr::copy_nonoverlapping((*f).Data.as_ptr().cast::<u8>().add((*file).Pos as usize), buf as *mut u8, n);
            (*file).Pos += n as i64;
            return n as i32;
        }
        if !(*this).Next.is_null() { return Straw::Get((*this).Next, buf, size); }
        0
    }
}
unsafe fn heap_save_common(name: &str, id: i32, file: *mut Pipe, fail: bool) -> bool {
    CNC_Record_Str(&format!("Save:{}", name));
    if fail { return false; }
    Pipe::Put(file, &raw const id as *const c_void, 4) == 4
}
unsafe fn heap_load_common(name: &str, id: i32, file: *mut Straw, fail: bool) -> bool {
    CNC_Record_Str(&format!("Load:{}", name));
    if fail { return false; }
    let mut v = 0i32;
    if Straw::Get(file, &raw mut v as *mut c_void, 4) != 4 { return false; }
    v == id
}
impl HeapStub {
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> bool {
        let name = if (*this).Name.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr((*this).Name).to_string_lossy().into_owned() };
        heap_save_common(&name, (*this).Id, file, (*this).FailSave)
    }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool {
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
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> bool { heap_save_common("Layer", 900, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool { heap_load_common("Layer", 900, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Layer"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Layer"); }
}
impl MapClass {
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> bool { heap_save_common("Map", 800, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool { heap_load_common("Map", 800, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Map"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Map"); }
    pub unsafe fn Set_Cursor_Shape(this: *mut Self, shape: *const i16) {
        CNC_Record_Str(&format!("Set_Cursor_Shape:{}", if shape.is_null() { 0 } else { 1 }));
    }
    pub unsafe fn Init_IO(this: *mut Self) { CNC_Record_Str("Map.Init_IO"); }
    pub unsafe fn Flag_To_Redraw(this: *mut Self, v: bool) {
        CNC_Record_Str(&format!("Flag_To_Redraw:{}", if v { 1 } else { 0 }));
    }
    pub unsafe fn Reload_Sidebar(this: *mut Self) { CNC_Record_Str("Map.Reload_Sidebar"); }
}
impl LogicClass {
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> bool { heap_save_common("Logic", 910, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool { heap_load_common("Logic", 910, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Logic"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Logic"); }
}
impl ScoreClass {
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> bool { heap_save_common("Score", 920, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool { heap_load_common("Score", 920, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Score"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Score"); }
}
impl BaseClass {
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> bool { heap_save_common("Base", 930, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool { heap_load_common("Base", 930, file, false) }
    pub unsafe fn Code_Pointers(this: *mut Self) { CNC_Record_Str("Code:Base"); }
    pub unsafe fn Decode_Pointers(this: *mut Self) { CNC_Record_Str("Decode:Base"); }
}
impl ChronalVortexClass {
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> bool { heap_save_common("ChronalVortex", 940, file, false) }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> bool { heap_load_common("ChronalVortex", 940, file, false) }
}
impl SessionClass {
    pub unsafe fn Save(this: *mut Self, file: *mut Pipe) -> i32 { if heap_save_common("Session", 950, file, false) { 1 } else { 0 } }
    pub unsafe fn Load(this: *mut Self, file: *mut Straw) -> i32 { if heap_load_common("Session", 950, file, false) { 1 } else { 0 } }
    pub unsafe fn Read_Scenario_Descriptions(this: *mut Self) { CNC_Record_Str("Session.Read_Scenario_Descriptions"); }
}
impl RuleClass {
    pub unsafe fn General(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.General"); }
    pub unsafe fn Recharge(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.Recharge"); }
    pub unsafe fn AI(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.AI"); }
    pub unsafe fn Powerups(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.Powerups"); }
    pub unsafe fn Land_Types(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.Land_Types"); }
    pub unsafe fn Themes(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.Themes"); }
    pub unsafe fn IQ(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.IQ"); }
    pub unsafe fn Objects(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.Objects"); }
    pub unsafe fn Difficulty(this: *mut Self, _ini: *mut CCINIClass) { CNC_Record_Str("Rule.Difficulty"); }
}
impl ThemeClass {
    pub unsafe fn Queue_Song(this: *mut Self, theme: ThemeType) {
        CNC_Record_Str(&format!("Queue_Song:{}", theme as i32));
    }
}
impl CCINIClass {
    pub unsafe fn Load(this: *mut Self, file: CCFileClass, flag: bool) -> i32 {
        let mut s = String::new();
        let mut i = 0; while i < 64 && file.Name[i] != 0 { s.push(file.Name[i] as u8 as char); i += 1; }
        CNC_Record_Str(&format!("CCINI.Load:{}:{}", s, if flag { 1 } else { 0 }));
        1
    }
}

impl CarryoverClass {
    pub unsafe fn Get_Next(this: *const Self) -> *const c_void {
        let mut n: *mut CarryoverClass = std::ptr::null_mut();
        std::ptr::copy_nonoverlapping((*this).Pad.as_ptr(), &raw mut n as *mut *mut CarryoverClass as *mut c_char, std::mem::size_of::<*mut CarryoverClass>());
        n as *const c_void
    }
    pub unsafe fn Remove(this: *mut Self) { CNC_Record_Str("Carryover.Remove"); }
    pub unsafe fn Zap(this: *mut Self) { CNC_Record_Str("Carryover.Zap"); }
    pub unsafe fn Add_Tail(this: *mut Self, other: *mut CarryoverClass) {
        CNC_Record_Str("Carryover.Add_Tail");
        std::ptr::write_bytes((*this).Pad.as_mut_ptr(), 0, 8);
        let mut tail = other;
        loop {
            let nxt = CarryoverClass::Get_Next(tail as *const CarryoverClass) as *mut CarryoverClass;
            if nxt.is_null() { break; }
            tail = nxt;
        }
        std::ptr::copy_nonoverlapping(&raw const this as *const *mut CarryoverClass as *const c_char, (*tail).Pad.as_mut_ptr(), std::mem::size_of::<*mut CarryoverClass>());
    }
}
impl ObjectTypeClass {
    pub unsafe fn Occupy_List(this: *const Self, _a: bool) -> *const i16 {
        static LIST: [i16; 2] = [0, 32767];
        LIST.as_ptr()
    }
}
pub static mut CNC_AS_OBJ: std::cell::LazyCell<ObjectClass> =
    std::cell::LazyCell::new(|| ObjectClass::default());
pub unsafe fn As_Object_88(target: i64) -> *mut ObjectClass {
    let o = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AS_OBJ);
    o.ITarget = target;
    &raw mut *o
}
pub static mut CNC_AS_TRIG: std::cell::LazyCell<TriggerClass> =
    std::cell::LazyCell::new(|| TriggerClass::default());
pub unsafe fn As_Trigger_81(target: i64) -> *mut TriggerClass {
    let o = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_AS_TRIG);
    o.ITarget = target;
    &raw mut *o
}
pub static mut CNC_HOUSE_TYPES_SL: std::cell::LazyCell<[HouseTypeClass; 20]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|i| {
        let names: [&[u8]; 20] = [b"Spain\0", b"Greece\0", b"USSR\0", b"England\0", b"Ukraine\0", b"Germany\0", b"France\0", b"Turkey\0", b"GoodGuy\0", b"BadGuy\0", b"Neutral\0", b"Special\0", b"Multi1\0", b"Multi2\0", b"Multi3\0", b"Multi4\0", b"Multi5\0", b"Multi6\0", b"Multi7\0", b"Multi8\0"];
        let mut h = HouseTypeClass::default();
        h.House = i as HousesType;
        h.IniName = names[i].as_ptr() as *const c_char;
        h
    }));
pub static mut CNC_HOUSE_OBJS_SL: std::cell::LazyCell<[HouseClass; 20]> =
    std::cell::LazyCell::new(|| std::array::from_fn(|i| {
        let names: [&[u8]; 20] = [b"Spain", b"Greece", b"USSR", b"England", b"Ukraine", b"Germany", b"France", b"Turkey", b"GoodGuy", b"BadGuy", b"Neutral", b"Special", b"Multi1", b"Multi2", b"Multi3", b"Multi4", b"Multi5", b"Multi6", b"Multi7", b"Multi8"];
        let mut h = HouseClass::default();
        h.ActLike = i as HousesType;
        let n = names[i];
        let mut k = 0; while k < n.len() && k < 8 { h.IniName[k] = n[k] as c_char; k += 1; }
        h
    }));
impl HouseClass {
    pub unsafe fn As_Pointer(h: HousesType) -> *mut HouseClass {
        let objs = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_OBJS_SL);
        let types = std::cell::LazyCell::force_mut(&mut *&raw mut CNC_HOUSE_TYPES_SL);
        if (h as i32) < 0 || (h as i32) >= 20 { return std::ptr::null_mut(); }
        objs[h as usize].Class = &raw mut types[h as usize];
        &raw mut objs[h as usize]
    }
    pub unsafe fn Init_Unit_Trackers(this: *mut Self) { CNC_Record_Str("Init_Unit_Trackers"); }
}
fn cnc_mk_techno2(name: &[u8], rtti: RTTIType, itype: i32) -> TechnoTypeClass {
    let mut t = TechnoTypeClass::default();
    let mut i = 0; while i < name.len() && i < 8 { t.IniName[i] = name[i] as c_char; i += 1; }
    t.IRTTI = rtti; t.IType = itype; t
}
pub static mut CNC_INF_TABLE_SL: std::cell::LazyCell<[InfantryTypeClass; 24]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 24] = [b"E1", b"E2", b"E3", b"E4", b"ENGY", b"TANY", b"SPY", b"THIEF", b"MEDIC", b"GENERAL", b"DOG", b"C1", b"C2", b"C3", b"C4", b"C5", b"C6", b"C7", b"C8", b"C9", b"C10", b"EINSTEIN", b"DELPHI", b"CHAN"];
    std::array::from_fn(|i| {
        let mut a = InfantryTypeClass::default();
        a.IniName = cnc_mk_techno2(names[i], RTTIType_RTTI_INFANTRYTYPE, i as i32).IniName;
        a.IRTTI = RTTIType_RTTI_INFANTRYTYPE; a.IType = i as i32; a.Type = i as InfantryType;
        a
    })
});
pub static mut CNC_UNIT_TABLE_SL: std::cell::LazyCell<[UnitTypeClass; 14]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 14] = [b"HTNK", b"MTNK", b"MTNK2", b"LTNK", b"APC", b"MINELAY", b"JEEP", b"HARV", b"ARTY", b"MRJ", b"MGG", b"MCV", b"V2RL", b"TRUCK"];
    std::array::from_fn(|i| {
        let mut a = UnitTypeClass::default();
        a.IniName = cnc_mk_techno2(names[i], RTTIType_RTTI_UNITTYPE, i as i32).IniName;
        a.IRTTI = RTTIType_RTTI_UNITTYPE; a.IType = i as i32; a.Type = i as UnitType;
        a
    })
});
pub static mut CNC_AIR_TABLE_SL: std::cell::LazyCell<[AircraftTypeClass; 7]> = std::cell::LazyCell::new(|| {
    let names: [&[u8]; 7] = [b"TRAN", b"BADGER", b"U2", b"MIG", b"YAK", b"LONGBOW", b"HIND"];
    std::array::from_fn(|i| {
        let mut a = AircraftTypeClass::default();
        a.IniName = cnc_mk_techno2(names[i], RTTIType_RTTI_AIRCRAFTTYPE, i as i32).IniName;
        a.IRTTI = RTTIType_RTTI_AIRCRAFTTYPE; a.IType = i as i32; a.Type = i as AircraftType;
        a
    })
});
pub static mut CNC_BLD_TABLE_SL: std::cell::LazyCell<[BuildingTypeClass; 65]> = std::cell::LazyCell::new(|| {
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
pub unsafe fn Call_Back_63() { CNC_Record_Str("Call_Back"); }
pub unsafe fn Clear_Scenario_76() { CNC_Record_Str("Clear_Scenario"); }
pub unsafe fn Force_CD_Available_78(cd: i32) -> bool {
    CNC_Record_Str(&format!("Force_CD_Available:{}", cd));
    CNC_FORCE_CD != 0
}
pub unsafe fn Prog_End_85(msg: *const c_char, alert: bool) {
    let s = if msg.is_null() { "".to_string() } else { std::ffi::CStr::from_ptr(msg).to_string_lossy().into_owned() };
    CNC_Record_Str(&format!("Prog_End:{}:{}", s, if alert { 1 } else { 0 }));
}
pub unsafe fn DLLSave_71(_file: *mut Pipe) -> bool { CNC_Record_Str("DLLSave"); true }
pub unsafe fn DLLLoad_75(_file: *mut Straw) -> bool { CNC_Record_Str("DLLLoad"); true }
pub unsafe fn DLL_Code_Pointers_86() { CNC_Record_Str("DLL_Code_Pointers"); }
pub unsafe fn DLL_Decode_Pointers_87() { CNC_Record_Str("DLL_Decode_Pointers"); }
pub unsafe fn Post_Load_Game_84(load_net: i32) { CNC_Record_Str(&format!("Post_Load_Game:{}", load_net)); }
pub unsafe fn Emergency_Exit_79(code: i32) { CNC_Record_Str(&format!("Emergency_Exit:{}", code)); }
pub unsafe fn Text_String_91(_id: i32) -> *const c_char { c"Computer".as_ptr() }
pub static mut CNC_IS_COUNTERSTRIKE: i32 = 0;
pub unsafe fn Is_Mission_Counterstrike_77(_f: *mut c_char) -> bool { CNC_Record_Str("Is_Mission_Counterstrike"); CNC_IS_COUNTERSTRIKE != 0 }
pub unsafe fn Get_CD_Index_80(drive: i32, minimum: i32) -> i32 { CNC_Record_Str(&format!("Get_CD_Index:{}:{}", drive, minimum)); 0 }
pub unsafe fn cpp2rust_exit(code: i32) -> ! { std::process::exit(code); }
pub static mut CNC_HEAP_NAMES_INIT: bool = false;
pub unsafe fn CNC_HeapNames_Init() {
    if CNC_HEAP_NAMES_INIT { return; }
    CNC_HEAP_NAMES_INIT = true;
    let defs: [&[u8]; 17] = [b"Houses\0", b"TeamTypes\0", b"Teams\0", b"TriggerTypes\0", b"Triggers\0", b"Aircraft\0", b"Anims\0", b"Buildings\0", b"Bullets\0", b"Infantry\0", b"Overlays\0", b"Smudges\0", b"Templates\0", b"Terrains\0", b"Units\0", b"Factories\0", b"Vessels\0"];
    let heaps: [*mut HeapStub; 17] = [
        std::cell::LazyCell::force_mut(&mut *&raw mut Houses_18),
        std::cell::LazyCell::force_mut(&mut *&raw mut TeamTypes_19),
        std::cell::LazyCell::force_mut(&mut *&raw mut Teams_20),
        std::cell::LazyCell::force_mut(&mut *&raw mut TriggerTypes_21),
        std::cell::LazyCell::force_mut(&mut *&raw mut Triggers_22),
        std::cell::LazyCell::force_mut(&mut *&raw mut Aircraft_23),
        std::cell::LazyCell::force_mut(&mut *&raw mut Anims_24),
        std::cell::LazyCell::force_mut(&mut *&raw mut Buildings_25),
        std::cell::LazyCell::force_mut(&mut *&raw mut Bullets_26),
        std::cell::LazyCell::force_mut(&mut *&raw mut Infantry_27),
        std::cell::LazyCell::force_mut(&mut *&raw mut Overlays_28),
        std::cell::LazyCell::force_mut(&mut *&raw mut Smudges_29),
        std::cell::LazyCell::force_mut(&mut *&raw mut Templates_30),
        std::cell::LazyCell::force_mut(&mut *&raw mut Terrains_31),
        std::cell::LazyCell::force_mut(&mut *&raw mut Units_32),
        std::cell::LazyCell::force_mut(&mut *&raw mut Factories_33),
        std::cell::LazyCell::force_mut(&mut *&raw mut Vessels_34),
    ];
    let ids: [i32; 17] = [100,101,102,115,103,104,105,106,107,108,109,110,111,112,113,114,116];
    for (i, n) in defs.iter().enumerate() {
        let h = &mut *heaps[i];
        h.Name = n.as_ptr() as *const c_char;
        h.Id = ids[i];
    }
}

pub static mut Map_14: std::cell::LazyCell<MapClass> = std::cell::LazyCell::new(|| MapClass::default());
pub static mut Logic_15: std::cell::LazyCell<LogicClass> = std::cell::LazyCell::new(|| LogicClass::default());
pub static mut Score_16: std::cell::LazyCell<ScoreClass> = std::cell::LazyCell::new(|| ScoreClass::default());
pub static mut Base_17: std::cell::LazyCell<BaseClass> = std::cell::LazyCell::new(|| BaseClass::default());
pub static mut Houses_18: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut TeamTypes_19: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Teams_20: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut TriggerTypes_21: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Triggers_22: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Aircraft_23: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Anims_24: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Buildings_25: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Bullets_26: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Infantry_27: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Overlays_28: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Smudges_29: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Templates_30: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Terrains_31: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Units_32: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Factories_33: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut Vessels_34: std::cell::LazyCell<HeapStub> = std::cell::LazyCell::new(|| HeapStub::default());
pub static mut CurrentObject_35: std::cell::LazyCell<SelectedObjectsType> = std::cell::LazyCell::new(|| SelectedObjectsType::default());
pub static mut PlayerPtr_36: std::cell::LazyCell<*mut HouseClass> = std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut Frame_37: std::cell::LazyCell<i64> = std::cell::LazyCell::new(|| 0);
pub static mut BuildLevel_38: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| 0);
pub static mut RunningAsDLL_39: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut RequiredCD_40: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| -2);
pub static mut ScenarioInit_41: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut Whom_42: std::cell::LazyCell<HousesType> = std::cell::LazyCell::new(|| HousesType_HOUSE_NONE);
pub static mut Scen_43: std::cell::LazyCell<ScenarioClass> = std::cell::LazyCell::new(|| ScenarioClass::default());
pub static mut Session_44: std::cell::LazyCell<SessionClass> = std::cell::LazyCell::new(|| SessionClass::default());
pub static mut Special_45: std::cell::LazyCell<SpecialClass> = std::cell::LazyCell::new(|| SpecialClass::default());
pub static mut Options_46: std::cell::LazyCell<GameOptionsClass> = std::cell::LazyCell::new(|| GameOptionsClass::default());
pub static mut Rule_47: std::cell::LazyCell<RuleClass> = std::cell::LazyCell::new(|| RuleClass::default());
pub static mut RuleINI_48: std::cell::LazyCell<CCINIClass> = std::cell::LazyCell::new(|| CCINIClass::default());
pub static mut Theme_49: std::cell::LazyCell<ThemeClass> = std::cell::LazyCell::new(|| ThemeClass::default());
pub static mut Carryover_50: std::cell::LazyCell<*mut CarryoverClass> = std::cell::LazyCell::new(|| std::ptr::null_mut());
pub static mut MapTriggers_51: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> = std::cell::LazyCell::new(|| DynamicVectorClass_TriggerClass_ptr_::default());
pub static mut LogicTriggers_52: std::cell::LazyCell<DynamicVectorClass_TriggerClass_ptr_> = std::cell::LazyCell::new(|| DynamicVectorClass_TriggerClass_ptr_::default());
pub static mut HouseTriggers_53: std::cell::LazyCell<[DynamicVectorClass_TriggerClass_ptr_; 20]> = std::cell::LazyCell::new(|| std::array::from_fn(|_| DynamicVectorClass_TriggerClass_ptr_::default()));
pub static mut ChronalVortex_54: std::cell::LazyCell<ChronalVortexClass> = std::cell::LazyCell::new(|| ChronalVortexClass::default());
pub static mut IsTanyaDead_55: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut SaveTanya_56: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut Debug_Unshroud_57: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| false);
pub static mut Seed_58: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| 0);
pub static mut GameVersion_59: std::cell::LazyCell<u64> = std::cell::LazyCell::new(|| 0);
pub static mut FastKey_11: std::cell::LazyCell<[c_char; 64]> = std::cell::LazyCell::new(|| [0; 64]);
pub static mut _staging_buffer_12: std::cell::LazyCell<[c_char; 4096]> = std::cell::LazyCell::new(|| [0; 4096]);
