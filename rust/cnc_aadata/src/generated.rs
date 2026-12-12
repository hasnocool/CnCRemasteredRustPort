use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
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
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
pub const ArmorType_ARMOR_FIRST: ArmorType = 0;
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
pub type StructType = c_char;
pub const StructType_STRUCT_NONE: StructType = -1;
pub const StructType_STRUCT_ADVANCED_TECH: StructType = 0;
pub const StructType_STRUCT_IRON_CURTAIN: StructType = 1;
pub const StructType_STRUCT_WEAP: StructType = 2;
pub const StructType_STRUCT_CHRONOSPHERE: StructType = 3;
pub const StructType_STRUCT_PILLBOX: StructType = 4;
pub const StructType_STRUCT_CAMOPILLBOX: StructType = 5;
pub const StructType_STRUCT_RADAR: StructType = 6;
pub const StructType_STRUCT_GAP: StructType = 7;
pub const StructType_STRUCT_TURRET: StructType = 8;
pub const StructType_STRUCT_AAGUN: StructType = 9;
pub const StructType_STRUCT_FLAME_TURRET: StructType = 10;
pub const StructType_STRUCT_CONST: StructType = 11;
pub const StructType_STRUCT_REFINERY: StructType = 12;
pub const StructType_STRUCT_STORAGE: StructType = 13;
pub const StructType_STRUCT_HELIPAD: StructType = 14;
pub const StructType_STRUCT_SAM: StructType = 15;
pub const StructType_STRUCT_AIRSTRIP: StructType = 16;
pub const StructType_STRUCT_POWER: StructType = 17;
pub const StructType_STRUCT_ADVANCED_POWER: StructType = 18;
pub const StructType_STRUCT_SOVIET_TECH: StructType = 19;
pub const StructType_STRUCT_HOSPITAL: StructType = 20;
pub const StructType_STRUCT_BARRACKS: StructType = 21;
pub const StructType_STRUCT_TENT: StructType = 22;
pub const StructType_STRUCT_KENNEL: StructType = 23;
pub const StructType_STRUCT_REPAIR: StructType = 24;
pub const StructType_STRUCT_BIO_LAB: StructType = 25;
pub const StructType_STRUCT_MISSION: StructType = 26;
pub const StructType_STRUCT_SHIP_YARD: StructType = 27;
pub const StructType_STRUCT_SUB_PEN: StructType = 28;
pub const StructType_STRUCT_MSLO: StructType = 29;
pub const StructType_STRUCT_FORWARD_COM: StructType = 30;
pub const StructType_STRUCT_TESLA: StructType = 31;
pub const StructType_STRUCT_FAKEWEAP: StructType = 32;
pub const StructType_STRUCT_FAKECONST: StructType = 33;
pub const StructType_STRUCT_FAKE_YARD: StructType = 34;
pub const StructType_STRUCT_FAKE_PEN: StructType = 35;
pub const StructType_STRUCT_FAKE_RADAR: StructType = 36;
pub const StructType_STRUCT_SANDBAG_WALL: StructType = 37;
pub const StructType_STRUCT_CYCLONE_WALL: StructType = 38;
pub const StructType_STRUCT_BRICK_WALL: StructType = 39;
pub const StructType_STRUCT_BARBWIRE_WALL: StructType = 40;
pub const StructType_STRUCT_WOOD_WALL: StructType = 41;
pub const StructType_STRUCT_FENCE: StructType = 42;
pub const StructType_STRUCT_AVMINE: StructType = 43;
pub const StructType_STRUCT_APMINE: StructType = 44;
pub const StructType_STRUCT_V01: StructType = 45;
pub const StructType_STRUCT_V02: StructType = 46;
pub const StructType_STRUCT_V03: StructType = 47;
pub const StructType_STRUCT_V04: StructType = 48;
pub const StructType_STRUCT_V05: StructType = 49;
pub const StructType_STRUCT_V06: StructType = 50;
pub const StructType_STRUCT_V07: StructType = 51;
pub const StructType_STRUCT_V08: StructType = 52;
pub const StructType_STRUCT_V09: StructType = 53;
pub const StructType_STRUCT_V10: StructType = 54;
pub const StructType_STRUCT_V11: StructType = 55;
pub const StructType_STRUCT_V12: StructType = 56;
pub const StructType_STRUCT_V13: StructType = 57;
pub const StructType_STRUCT_V14: StructType = 58;
pub const StructType_STRUCT_V15: StructType = 59;
pub const StructType_STRUCT_V16: StructType = 60;
pub const StructType_STRUCT_V17: StructType = 61;
pub const StructType_STRUCT_V18: StructType = 62;
pub const StructType_STRUCT_PUMP: StructType = 63;
pub const StructType_STRUCT_V20: StructType = 64;
pub const StructType_STRUCT_V21: StructType = 65;
pub const StructType_STRUCT_V22: StructType = 66;
pub const StructType_STRUCT_V23: StructType = 67;
pub const StructType_STRUCT_V24: StructType = 68;
pub const StructType_STRUCT_V25: StructType = 69;
pub const StructType_STRUCT_V26: StructType = 70;
pub const StructType_STRUCT_V27: StructType = 71;
pub const StructType_STRUCT_V28: StructType = 72;
pub const StructType_STRUCT_V29: StructType = 73;
pub const StructType_STRUCT_V30: StructType = 74;
pub const StructType_STRUCT_V31: StructType = 75;
pub const StructType_STRUCT_V32: StructType = 76;
pub const StructType_STRUCT_V33: StructType = 77;
pub const StructType_STRUCT_V34: StructType = 78;
pub const StructType_STRUCT_V35: StructType = 79;
pub const StructType_STRUCT_V36: StructType = 80;
pub const StructType_STRUCT_V37: StructType = 81;
pub const StructType_STRUCT_BARREL: StructType = 82;
pub const StructType_STRUCT_BARREL3: StructType = 83;
pub const StructType_STRUCT_COUNT: StructType = 84;
pub const StructType_STRUCT_FIRST: StructType = 0;
pub type RemapType = u8;
pub const RemapType_REMAP_NONE: RemapType = 0;
pub const RemapType_REMAP_NORMAL: RemapType = 1;
pub const RemapType_REMAP_ALTERNATE: RemapType = 2;
pub type MZoneType = u8;
pub const MZoneType_MZONE_NORMAL: MZoneType = 0;
pub const MZoneType_MZONE_CRUSHER: MZoneType = 1;
pub const MZoneType_MZONE_DESTROYER: MZoneType = 2;
pub const MZoneType_MZONE_WATER: MZoneType = 3;
pub const MZoneType_MZONE_COUNT: MZoneType = 4;
pub const MZoneType_MZONE_FIRST: MZoneType = 0;
pub type MPHType = u8;
pub const MPHType_MPH_IMMOBILE: MPHType = 0;
pub const MPHType_MPH_VERY_SLOW: MPHType = 5;
pub const MPHType_MPH_KINDA_SLOW: MPHType = 6;
pub const MPHType_MPH_SLOW: MPHType = 8;
pub const MPHType_MPH_SLOW_ISH: MPHType = 10;
pub const MPHType_MPH_MEDIUM_SLOW: MPHType = 12;
pub const MPHType_MPH_MEDIUM: MPHType = 18;
pub const MPHType_MPH_MEDIUM_FAST: MPHType = 30;
pub const MPHType_MPH_MEDIUM_FASTER: MPHType = 35;
pub const MPHType_MPH_FAST: MPHType = 40;
pub const MPHType_MPH_ROCKET: MPHType = 60;
pub const MPHType_MPH_VERY_FAST: MPHType = 100;
pub const MPHType_MPH_LIGHT_SPEED: MPHType = 255;
pub type SpeedType = c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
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
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub unsafe fn stricmp_0(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ObjectClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass {
    pub Class: *const HouseTypeClass,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AircraftClass {}
impl AircraftClass {
    pub unsafe fn construct(this: *mut Self, mut type_: AircraftType, mut house: HousesType) {
        (unsafe { CNC_Record_Aircraft_2((type_ as i32), (house as i32)) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct WeaponTypeClass {
    pub IsCamera: u32,
}
pub unsafe fn _makepath_3(
    mut path: *mut c_char,
    mut _a1: *const c_char,
    mut _a2: *const c_char,
    mut name: *const c_char,
    mut ext: *const c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as c_char);
    (unsafe { cnc_strncat(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(cnc_strlen((path).cast_const()))).wrapping_sub(1_usize);
            cnc_strncat(___dest, ext, ___n)
        });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MFCD {}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const c_char) -> *const c_void {
        let mut hash: u32 = 2166136261_u32;
        'loop_: while ((*filename) != 0) {
            hash ^= (((*filename) as u8) as u32);
            hash = (hash).wrapping_mul((16777619_u32 as u32));
            filename.postfix_inc();
        }
        return ((((hash) | (1_u32)) as usize) as *const c_void);
    }
}
pub type anon_5 = u32;
pub const anon_5_AIRCRAFT_HEAP_CAPACITY: anon_5 = 7;
pub const anon_5_AIRCRAFT_HEAP_SLOT: anon_5 = 1024;
#[repr(C)]
#[derive(Copy, Clone)]
pub union AircraftHeapStorage {
    pub Bytes: [u8; 7168],
    pub Alignment: *mut c_void,
}
impl Default for AircraftHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass {
    Storage: AircraftHeapStorage,
    FreeFlag: [bool; 7],
    ActivePointers: [*mut AircraftTypeClass; 7],
    ActiveCount: i32,
}
impl TFixedIHeapClass {
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut AircraftTypeClass {
        return ((*this).ActivePointers[(index) as usize]);
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
pub unsafe fn Alloc(this: *mut Self) -> *mut AircraftTypeClass {
        if (((*this).ActiveCount) < (anon_5_AIRCRAFT_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_5_AIRCRAFT_HEAP_CAPACITY as i32)) {
                    'for_body: {
                        if !((*this).FreeFlag[(scan) as usize]) {
                            index = scan;
                            break 'loop_;
                        }
                    }
                    scan.postfix_inc();
                }
            }
            if ((index) != (-1_i32)) {
                (*this).ActiveCount.postfix_inc();
                (*this).FreeFlag[(index) as usize] = true;
                let mut pointer: *mut AircraftTypeClass =
                    (((*this).Storage.Bytes.as_mut_ptr().offset(
                        ((index) * (::std::mem::size_of::<AircraftTypeClass>() as i32)) as isize,
                    )) as *mut AircraftTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Free(this: *mut Self, mut pointer: *mut AircraftTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 = ((((((pointer as *mut u8) as usize
                - (*this).Storage.Bytes.as_mut_ptr() as usize)
                / ::std::mem::size_of::<u8>()) as i64)
                / ((::std::mem::size_of::<AircraftTypeClass>() as i32) as i64))
                as i32);
            if ((index) >= (0)) && ((index) < (anon_5_AIRCRAFT_HEAP_CAPACITY as i32)) {
                if (*this).FreeFlag[(index) as usize] {
                    let mut oldcount: i32 = (*this).ActiveCount;
                    (*this).ActiveCount.postfix_dec();
                    (*this).FreeFlag[(index) as usize] = false;
                    {
                        let mut slot: i32 = 0;
                        'loop_: while ((slot) < (oldcount)) {
                            'for_body: {
                                if (((*this).ActivePointers[(slot) as usize]) == (pointer)) {
                                    {
                                        let mut shift: i32 = slot;
                                        'loop__2: while ((shift) < ((*this).ActiveCount)) {
                                            'for_body_2: {
                                                (*this).ActivePointers[(shift) as usize] = (*this)
                                                    .ActivePointers
                                                    [((shift) + (1)) as usize];
                                            }
                                            shift.postfix_inc();
                                        }
                                    }
                                    break 'loop_;
                                }
                            }
                            slot.postfix_inc();
                        }
                    }
                }
            }
        }
        return ((false) as i32);
    }
}
impl Default for TFixedIHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ini: *const c_char,
    ) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        (&raw mut (*this).FullName).write(name);
        (unsafe {
            let ___dest: *mut c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[c_char; 24]>();
            cnc_strncpy(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as c_char);
    }
    pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).RTTI).write(0_u8);
        (&raw mut (*this).ID).write(0_i32);
        (&raw mut (*this).IniName).write([(0 as c_char); 24]);
        (&raw mut (*this).FullName).write(0_i32);
    }
    pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName).as_ptr();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,

    pub GraphicName: [c_char; 256],
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsSentient: u32,
    pub IsFootprint: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: usize,
    pub DimensionData: usize,
    pub RadarIcon: usize,
}
impl ObjectTypeClass {
    pub unsafe fn construct_2(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut is_sentient: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut is_footprint: bool,
        mut fullname: i32,
        mut name: *const c_char,
    ) {
        (*this).RTTI = rtti;
        (*this).ID = id;
        (*this).FullName = fullname;
        (unsafe { let ___dest: *mut c_char = (*this).IniName.as_mut_ptr(); let ___n: usize = ::std::mem::size_of::<[c_char; 24]>(); cnc_strncpy(___dest, name, ___n) });
        ((*this).IniName[((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))]) = ('\0' as c_char);

        (&raw mut (*this).GraphicName).write([(0 as c_char); 256]);
        (&raw mut (*this).IsCrushable).write((false as u32));
        (&raw mut (*this).IsStealthy).write((is_stealthy as u32));
        (&raw mut (*this).IsSelectable).write((is_selectable as u32));
        (&raw mut (*this).IsLegalTarget).write((is_legal_target as u32));
        (&raw mut (*this).IsInsignificant).write((is_insignificant as u32));
        (&raw mut (*this).IsImmune).write((is_immune as u32));
        (&raw mut (*this).IsSentient).write((is_sentient as u32));
        (&raw mut (*this).IsFootprint).write((is_footprint as u32));
        (&raw mut (*this).Armor).write(ArmorType_ARMOR_NONE);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(0_usize);
        (&raw mut (*this).DimensionData).write(0_usize);
        (&raw mut (*this).RadarIcon).write(0_usize);
        (*this).DimensionData = 0;
    }
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).GraphicName).write([(0 as c_char); 256]);
        (&raw mut (*this).IsCrushable).write(0_u32);
        (&raw mut (*this).IsStealthy).write(0_u32);
        (&raw mut (*this).IsSelectable).write(0_u32);
        (&raw mut (*this).IsLegalTarget).write(0_u32);
        (&raw mut (*this).IsInsignificant).write(0_u32);
        (&raw mut (*this).IsImmune).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).IsFootprint).write(0_u32);
        (&raw mut (*this).Armor).write(0_u8);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(0_usize);
        (&raw mut (*this).DimensionData).write(0_usize);
        (&raw mut (*this).RadarIcon).write(0_usize);
    }
    pub unsafe fn Graphic_Name(this: *const Self) -> *const c_char {
        if (((*this).GraphicName[(0) as usize] as i32) != (('\0' as c_char) as i32)) {
            return ((*this).GraphicName).as_ptr();
        }
        return (unsafe { AbstractTypeClass::Name(this as *const AbstractTypeClass) });
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return (*this).ImageData as *const c_void;
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TechnoTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,

    pub GraphicName: [c_char; 256],
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsSentient: u32,
    pub IsFootprint: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: usize,
    pub DimensionData: usize,
    pub RadarIcon: usize,

    pub Remap: RemapType,
    pub IsDoubleOwned: u32,
    pub IsInvisible: u32,
    pub IsLeader: u32,
    pub IsScanner: u32,
    pub IsNominal: u32,
    pub IsTheater: u32,
    pub IsTurretEquipped: u32,
    pub IsRepairable: u32,
    pub IsCrew: u32,
    pub IsRemappable: u32,
    pub IsCloakable: u32,
    pub IsSelfHealing: u32,
    pub IsExploding: u32,
    pub MZone: MZoneType,
    pub ThreatRange: u16,
    pub MaxPassengers: i32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Level: u32,
    pub Prerequisite: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub MaxAmmo: i32,
    pub Ownable: i32,
    pub CameoData: usize,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: usize,
    pub SecondaryWeapon: usize,
    pub HorizontalOffset: i32,
    pub VerticalOffset: i32,
    pub PrimaryOffset: i32,
    pub PrimaryLateral: i32,
    pub SecondaryOffset: i32,
    pub SecondaryLateral: i32,
    pub Points: i32,
}
impl TechnoTypeClass {
    pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).Remap).write(0_u8);
        (&raw mut (*this).IsDoubleOwned).write(0_u32);
        (&raw mut (*this).IsInvisible).write(0_u32);
        (&raw mut (*this).IsLeader).write(0_u32);
        (&raw mut (*this).IsScanner).write(0_u32);
        (&raw mut (*this).IsNominal).write(0_u32);
        (&raw mut (*this).IsTheater).write(0_u32);
        (&raw mut (*this).IsTurretEquipped).write(0_u32);
        (&raw mut (*this).IsRepairable).write(0_u32);
        (&raw mut (*this).IsCrew).write(0_u32);
        (&raw mut (*this).IsRemappable).write(0_u32);
        (&raw mut (*this).IsCloakable).write(0_u32);
        (&raw mut (*this).IsSelfHealing).write(0_u32);
        (&raw mut (*this).IsExploding).write(0_u32);
        (&raw mut (*this).MZone).write(0_u8);
        (&raw mut (*this).ThreatRange).write(0_u16);
        (&raw mut (*this).MaxPassengers).write(0_i32);
        (&raw mut (*this).SightRange).write(0_i32);
        (&raw mut (*this).Cost).write(0_i32);
        (&raw mut (*this).Level).write(0_u32);
        (&raw mut (*this).Prerequisite).write(0_i32);
        (&raw mut (*this).Risk).write(0_i32);
        (&raw mut (*this).Reward).write(0_i32);
        (&raw mut (*this).MaxSpeed).write(0_u8);
        (&raw mut (*this).Speed).write((0 as c_char));
        (&raw mut (*this).MaxAmmo).write(0_i32);
        (&raw mut (*this).Ownable).write(0_i32);
        (&raw mut (*this).CameoData).write(0_usize);
        (&raw mut (*this).Rotation).write(0_i32);
        (&raw mut (*this).ROT).write(0_i32);
        (&raw mut (*this).PrimaryWeapon).write(0_usize);
        (&raw mut (*this).SecondaryWeapon).write(0_usize);
        (&raw mut (*this).HorizontalOffset).write(0_i32);
        (&raw mut (*this).VerticalOffset).write(0_i32);
        (&raw mut (*this).PrimaryOffset).write(0_i32);
        (&raw mut (*this).PrimaryLateral).write(0_i32);
        (&raw mut (*this).SecondaryOffset).write(0_i32);
        (&raw mut (*this).SecondaryLateral).write(0_i32);
        (&raw mut (*this).Points).write(0_i32);
    }
    pub unsafe fn construct_2(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ininame: *const c_char,
        mut remap: RemapType,
        mut verticaloffset: i32,
        mut primaryoffset: i32,
        mut primarylateral: i32,
        mut secondaryoffset: i32,
        mut secondarylateral: i32,
        mut is_nominal: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut is_theater: bool,
        mut is_turret_equipped: bool,
        mut is_remappable: bool,
        mut is_footprint: bool,
        mut rotation: i32,
        mut speed: SpeedType,
        mut horizontaloffset: i32,
    ) {
        (*this).RTTI = rtti;
        (*this).ID = id;
        (*this).FullName = name;
        (unsafe { let ___dest: *mut c_char = (*this).IniName.as_mut_ptr(); let ___n: usize = ::std::mem::size_of::<[c_char; 24]>(); cnc_strncpy(___dest, ininame, ___n) });
        ((*this).IniName[((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))]) = ('\0' as c_char);

        (*this).GraphicName = [(0 as c_char); 256];
        (*this).IsSentient = (true as u32);
        (*this).IsCrushable = (false as u32);
        (*this).IsStealthy = (is_stealthy as u32);
        (*this).IsSelectable = (is_selectable as u32);
        (*this).IsLegalTarget = (is_legal_target as u32);
        (*this).IsInsignificant = (is_insignificant as u32);
        (*this).IsImmune = (is_immune as u32);
        (*this).IsFootprint = (is_footprint as u32);
        (*this).Armor = ArmorType_ARMOR_NONE;
        (*this).MaxStrength = 0;
        (*this).ImageData = 0;
        (*this).DimensionData = 0;
        (*this).RadarIcon = 0;

        (&raw mut (*this).Remap).write(remap);
        (&raw mut (*this).IsDoubleOwned).write((false as u32));
        (&raw mut (*this).IsInvisible).write((false as u32));
        (&raw mut (*this).IsLeader).write((false as u32));
        (&raw mut (*this).IsScanner).write((false as u32));
        (&raw mut (*this).IsNominal).write((is_nominal as u32));
        (&raw mut (*this).IsTheater).write((is_theater as u32));
        (&raw mut (*this).IsTurretEquipped).write((is_turret_equipped as u32));
        (&raw mut (*this).IsRepairable).write((true as u32));
        (&raw mut (*this).IsCrew).write((false as u32));
        (&raw mut (*this).IsRemappable).write((is_remappable as u32));
        (&raw mut (*this).IsCloakable).write((false as u32));
        (&raw mut (*this).IsSelfHealing).write((false as u32));
        (&raw mut (*this).IsExploding).write((false as u32));
        (&raw mut (*this).MZone).write(MZoneType_MZONE_NORMAL);
        (&raw mut (*this).ThreatRange).write(0_u16);
        (&raw mut (*this).MaxPassengers).write(0);
        (&raw mut (*this).SightRange).write(0);
        (&raw mut (*this).Cost).write(0);
        (&raw mut (*this).Level).write((-1_i32 as u32));
        (&raw mut (*this).Prerequisite).write(0_i32);
        (&raw mut (*this).Risk).write(0);
        (&raw mut (*this).Reward).write(0);
        (&raw mut (*this).MaxSpeed).write(MPHType_MPH_IMMOBILE);
        (&raw mut (*this).Speed).write(speed);
        (&raw mut (*this).MaxAmmo).write(-1_i32);
        (&raw mut (*this).Ownable).write(0);
        (&raw mut (*this).CameoData).write(0_usize);
        (&raw mut (*this).Rotation).write(rotation);
        (&raw mut (*this).ROT).write(0);
        (&raw mut (*this).PrimaryWeapon).write(0_usize);
        (&raw mut (*this).SecondaryWeapon).write(0_usize);
        (&raw mut (*this).HorizontalOffset).write(horizontaloffset);
        (&raw mut (*this).VerticalOffset).write(verticaloffset);
        (&raw mut (*this).PrimaryOffset).write(primaryoffset);
        (&raw mut (*this).PrimaryLateral).write(primarylateral);
        (&raw mut (*this).SecondaryOffset).write(secondaryoffset);
        (&raw mut (*this).SecondaryLateral).write(secondarylateral);
        (&raw mut (*this).Points).write(0);
    }
    pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        return ((*this).MaxPassengers);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct AircraftTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [c_char; 24],
    pub FullName: i32,

    pub GraphicName: [c_char; 256],
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsSentient: u32,
    pub IsFootprint: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: usize,
    pub DimensionData: usize,
    pub RadarIcon: usize,

    pub Remap: RemapType,
    pub IsDoubleOwned: u32,
    pub IsInvisible: u32,
    pub IsLeader: u32,
    pub IsScanner: u32,
    pub IsNominal: u32,
    pub IsTheater: u32,
    pub IsTurretEquipped: u32,
    pub IsRepairable: u32,
    pub IsCrew: u32,
    pub IsRemappable: u32,
    pub IsCloakable: u32,
    pub IsSelfHealing: u32,
    pub IsExploding: u32,
    pub MZone: MZoneType,
    pub ThreatRange: u16,
    pub MaxPassengers: i32,
    pub SightRange: i32,
    pub Cost: i32,
    pub Level: u32,
    pub Prerequisite: i32,
    pub Risk: i32,
    pub Reward: i32,
    pub MaxSpeed: MPHType,
    pub Speed: SpeedType,
    pub MaxAmmo: i32,
    pub Ownable: i32,
    pub CameoData: usize,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: usize,
    pub SecondaryWeapon: usize,
    pub HorizontalOffset: i32,
    pub VerticalOffset: i32,
    pub PrimaryOffset: i32,
    pub PrimaryLateral: i32,
    pub SecondaryOffset: i32,
    pub SecondaryLateral: i32,
    pub Points: i32,

    pub IsFixedWing: u32,
    pub IsLandable: u32,
    pub IsRotorEquipped: u32,
    pub IsRotorCustom: u32,
    pub Type: AircraftType,
    pub Mission: MissionType,
    pub Building: StructType,
    pub LandingSpeed: i32,
}
impl AircraftTypeClass {
pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsFixedWing).write(0_u32);
        (&raw mut (*this).IsLandable).write(0_u32);
        (&raw mut (*this).IsRotorEquipped).write(0_u32);
        (&raw mut (*this).IsRotorCustom).write(0_u32);
        (&raw mut (*this).Type).write((0 as c_char));
        (&raw mut (*this).Mission).write((0 as c_char));
        (&raw mut (*this).Building).write((0 as c_char));
        (&raw mut (*this).LandingSpeed).write(0_i32);
    }
pub unsafe fn construct_2(
        this: *mut Self,
        mut airtype: AircraftType,
        mut name: i32,
        mut ininame: *const c_char,
        mut verticaloffset: i32,
        mut primaryoffset: i32,
        mut primarylateral: i32,
        mut is_fixedwing: bool,
        mut is_rotorequipped: bool,
        mut is_rotorcustom: bool,
        mut is_landable: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut building: StructType,
        mut landingspeed: i32,
        mut rotation: i32,
        mut deforder: MissionType,
    ) {
        (*this).RTTI = RTTIType_RTTI_AIRCRAFTTYPE;
        (*this).ID = (airtype as i32);
        (*this).FullName = name;
        (unsafe { let ___dest: *mut c_char = (*this).IniName.as_mut_ptr(); let ___n: usize = ::std::mem::size_of::<[c_char; 24]>(); cnc_strncpy(___dest, ininame, ___n) });
        ((*this).IniName[((::std::mem::size_of::<[c_char; 24]>() as usize).wrapping_sub(1_usize))]) = ('\0' as c_char);

        (*this).GraphicName = [(0 as c_char); 256];
        (*this).IsSentient = (true as u32);
        (*this).IsCrushable = (false as u32);
        (*this).IsStealthy = (is_stealthy as u32);
        (*this).IsSelectable = (is_selectable as u32);
        (*this).IsLegalTarget = (is_legal_target as u32);
        (*this).IsInsignificant = (is_insignificant as u32);
        (*this).IsImmune = (is_immune as u32);
        (*this).IsFootprint = (true as u32);
        (*this).Armor = ArmorType_ARMOR_NONE;
        (*this).MaxStrength = 0;
        (*this).ImageData = 0;
        (*this).DimensionData = 0;
        (*this).RadarIcon = 0;

        (*this).Remap = RemapType_REMAP_NORMAL;
        (*this).IsDoubleOwned = (false as u32);
        (*this).IsInvisible = (false as u32);
        (*this).IsLeader = (false as u32);
        (*this).IsScanner = (false as u32);
        (*this).IsNominal = (false as u32);
        (*this).IsTheater = (false as u32);
        (*this).IsTurretEquipped = (false as u32);
        (*this).IsRepairable = (true as u32);
        (*this).IsCrew = (false as u32);
        (*this).IsRemappable = (true as u32);
        (*this).IsCloakable = (false as u32);
        (*this).IsSelfHealing = (false as u32);
        (*this).IsExploding = (false as u32);
        (*this).MZone = MZoneType_MZONE_NORMAL;
        (*this).ThreatRange = 0;
        (*this).MaxPassengers = 0;
        (*this).SightRange = 0;
        (*this).Cost = 0;
        (*this).Level = (-1_i32 as u32);
        (*this).Prerequisite = 0;
        (*this).Risk = 0;
        (*this).Reward = 0;
        (*this).MaxSpeed = MPHType_MPH_IMMOBILE;
        (*this).Speed = SpeedType_SPEED_WINGED;
        (*this).MaxAmmo = -1;
        (*this).Ownable = 0;
        (*this).CameoData = 0;
        (*this).Rotation = rotation;
        (*this).ROT = 0;
        (*this).PrimaryWeapon = 0;
        (*this).SecondaryWeapon = 0;
        (*this).HorizontalOffset = 0;
        (*this).VerticalOffset = verticaloffset;
        (*this).PrimaryOffset = primaryoffset;
        (*this).PrimaryLateral = primarylateral;
        (*this).SecondaryOffset = primaryoffset;
        (*this).SecondaryLateral = primarylateral;
        (*this).Points = 0;

        (&raw mut (*this).IsFixedWing).write((is_fixedwing as u32));
        (&raw mut (*this).IsLandable).write((is_landable as u32));
        (&raw mut (*this).IsRotorEquipped).write((is_rotorequipped as u32));
        (&raw mut (*this).IsRotorCustom).write((is_rotorcustom as u32));
        (&raw mut (*this).Type).write(airtype);
        (&raw mut (*this).Mission).write(deforder);
        (&raw mut (*this).Building).write(building);
        (&raw mut (*this).LandingSpeed).write(landingspeed);
        (*this).Speed = SpeedType_SPEED_WINGED;
    }
pub unsafe fn operator_new_4(
        mut _a0: usize,
        mut ptr: *mut c_void,
    ) -> *mut c_void {
        return (ptr);
    }
pub unsafe fn Init(mut _a0: TheaterType) {}
pub unsafe fn operator_new_3(mut _a0: usize) -> *mut c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*AircraftTypes_7_get_mut()),
            )
        }) as *mut c_void);
    }
pub unsafe fn operator_delete(mut pointer: *mut c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*AircraftTypes_7_get_mut()),
                (pointer as *mut AircraftTypeClass),
            )
        });
    }
pub unsafe fn Init_Heap() {
        { let __p: *mut AircraftTypeClass = (unsafe { TFixedIHeapClass::Alloc(&raw mut (*AircraftTypes_7_get_mut())) }); if !__p.is_null() { *__p = *TransportHeli_14_get_mut(); } }
        { let __p: *mut AircraftTypeClass = (unsafe { TFixedIHeapClass::Alloc(&raw mut (*AircraftTypes_7_get_mut())) }); if !__p.is_null() { *__p = *BadgerPlane_10_get_mut(); } }
        { let __p: *mut AircraftTypeClass = (unsafe { TFixedIHeapClass::Alloc(&raw mut (*AircraftTypes_7_get_mut())) }); if !__p.is_null() { *__p = *U2Plane_11_get_mut(); } }
        { let __p: *mut AircraftTypeClass = (unsafe { TFixedIHeapClass::Alloc(&raw mut (*AircraftTypes_7_get_mut())) }); if !__p.is_null() { *__p = *MigPlane_12_get_mut(); } }
        { let __p: *mut AircraftTypeClass = (unsafe { TFixedIHeapClass::Alloc(&raw mut (*AircraftTypes_7_get_mut())) }); if !__p.is_null() { *__p = *YakPlane_13_get_mut(); } }
        { let __p: *mut AircraftTypeClass = (unsafe { TFixedIHeapClass::Alloc(&raw mut (*AircraftTypes_7_get_mut())) }); if !__p.is_null() { *__p = *AttackHeli_15_get_mut(); } }
        { let __p: *mut AircraftTypeClass = (unsafe { TFixedIHeapClass::Alloc(&raw mut (*AircraftTypes_7_get_mut())) }); if !__p.is_null() { *__p = *OrcaHeli_16_get_mut(); } }
    }
pub unsafe fn From_Name(mut name: *const c_char) -> AircraftType {
        if !((name).is_null()) {
            {
                let mut classid: i32 = (AircraftType_AIRCRAFT_FIRST as i32);
                'loop_: while ((classid) < (AircraftType_AIRCRAFT_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_0(
                                ((*(unsafe {
                                    AircraftTypeClass::As_Reference(((classid) as AircraftType))
                                }))
                                .IniName
                                .as_mut_ptr())
                                .cast_const(),
                                name,
                            )
                        }) == (0))
                        {
                            return ((classid) as AircraftType);
                        }
                    }
                    classid.postfix_inc();
                }
            }
        }
        return (AircraftType_AIRCRAFT_NONE);
    }
pub unsafe fn One_Time() {
        {
            let mut index: i32 = (AircraftType_AIRCRAFT_FIRST as i32);
            'loop_: while ((index) < (AircraftType_AIRCRAFT_COUNT as i32)) {
                'for_body: {
                    let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                    let uclass: *const AircraftTypeClass =
                        (unsafe { AircraftTypeClass::As_Reference(((index) as AircraftType)) });
                    let mut buffer: [c_char; 256] = [(0 as c_char); 256];
                    (unsafe {
                        cnc_sprintf(
                            buffer.as_mut_ptr(),
                            c"%sICON".as_ptr(),
                            Box::new([CrtArg::Str(unsafe {
                                ObjectTypeClass::Graphic_Name(uclass as *const ObjectTypeClass)
                            })]),
                        )
                    });
                    (unsafe {
                        _makepath_3(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (buffer.as_mut_ptr()).cast_const(),
                            c".SHP".as_ptr(),
                        )
                    });
                    (*(&raw const (*uclass).CameoData).cast_mut()) =
                        (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) as usize });
                    (unsafe {
                        _makepath_3(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (unsafe { ObjectTypeClass::Graphic_Name(uclass as *const ObjectTypeClass) }),
                            c".SHP".as_ptr(),
                        )
                    });
                    (*(&raw const (*uclass).ImageData).cast_mut()) =
                        (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) as usize });
                }
                index.postfix_inc();
            }
        }
        (*LRotorData_8_get_mut()) =
            (unsafe { MFCD::Retrieve(c"LROTOR.SHP".as_ptr()) });
        (*RRotorData_9_get_mut()) =
            (unsafe { MFCD::Retrieve(c"RROTOR.SHP".as_ptr()) });
    }
pub unsafe fn Create_One_Of(self: &Self, house: &HouseClass) -> AircraftClass {
        let __p: *mut AircraftClass = Box::leak(Box::new(std::mem::zeroed()));
        AircraftClass::construct(__p, self.Type, (*house.Class).House);
        *__p
    }
pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        return (*_list_18_get_mut()).as_ptr();
    }
pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        return (*_list_19_get_mut()).as_ptr();
    }
pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        if (((*this).PrimaryWeapon) != 0) {
            if !((*(((*this).PrimaryWeapon) as *const WeaponTypeClass)).IsCamera != 0) {
                return (5);
            }
        }
        return (unsafe { TechnoTypeClass::Max_Passengers(this as *const TechnoTypeClass) });
    }
pub unsafe fn Create_And_Place(this: *const Self, mut _a0: i16, mut _a1: HousesType) -> bool {
        return (false);
    }
pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        if (((*this).Type as i32) == (AircraftType_AIRCRAFT_BADGER as i32)) {
            (*width) = 56;
            (*height) = 56;
        } else {
            (*width) = 21;
            (*height) = 20;
        }
    }
pub unsafe fn As_Reference(mut aircraft: AircraftType) -> &'static mut AircraftTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*AircraftTypes_7_get_mut()),
                (aircraft as i32),
            )
        }));
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LRotorData_8_SyncCell<T>(T);
impl<T> std::ops::Deref for LRotorData_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LRotorData_8_SyncCell<T> {}
unsafe impl<T> Send for LRotorData_8_SyncCell<T> {}

unsafe fn __static_init_LRotorData_8() -> LRotorData_8_SyncCell<*const c_void> {
    LRotorData_8_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static LRotorData_8: std::sync::OnceLock<LRotorData_8_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LRotorData_8_get() -> &'static *const c_void {
    &LRotorData_8.get_or_init(|| unsafe { __static_init_LRotorData_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LRotorData_8_get_mut() -> &'static mut *const c_void {
    let cell = LRotorData_8.get_or_init(|| unsafe { __static_init_LRotorData_8() });
    &mut (*(cell as *const LRotorData_8_SyncCell<*const c_void> as *mut LRotorData_8_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RRotorData_9_SyncCell<T>(T);
impl<T> std::ops::Deref for RRotorData_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RRotorData_9_SyncCell<T> {}
unsafe impl<T> Send for RRotorData_9_SyncCell<T> {}

unsafe fn __static_init_RRotorData_9() -> RRotorData_9_SyncCell<*const c_void> {
    RRotorData_9_SyncCell(unsafe {  std::ptr::null()
    })
}

/// The static, initialised exactly once.
pub static RRotorData_9: std::sync::OnceLock<RRotorData_9_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RRotorData_9_get() -> &'static *const c_void {
    &RRotorData_9.get_or_init(|| unsafe { __static_init_RRotorData_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RRotorData_9_get_mut() -> &'static mut *const c_void {
    let cell = RRotorData_9.get_or_init(|| unsafe { __static_init_RRotorData_9() });
    &mut (*(cell as *const RRotorData_9_SyncCell<*const c_void> as *mut RRotorData_9_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BadgerPlane_10_SyncCell<T>(T);
impl<T> std::ops::Deref for BadgerPlane_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BadgerPlane_10_SyncCell<T> {}
unsafe impl<T> Send for BadgerPlane_10_SyncCell<T> {}

unsafe fn __static_init_BadgerPlane_10() -> BadgerPlane_10_SyncCell<AircraftTypeClass> {
    BadgerPlane_10_SyncCell(unsafe {
        {
            let mut __v: AircraftTypeClass = std::mem::zeroed();
            AircraftTypeClass::construct_2(
                &raw mut __v,
                AircraftType_AIRCRAFT_BADGER,
                400,
                c"BADR".as_ptr(),
                0,
                0,
                0,
                true,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                false,
                StructType_STRUCT_NONE,
                255,
                16,
                MissionType_MISSION_HUNT,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static BadgerPlane_10: std::sync::OnceLock<BadgerPlane_10_SyncCell<AircraftTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BadgerPlane_10_get() -> &'static AircraftTypeClass {
    &BadgerPlane_10.get_or_init(|| unsafe { __static_init_BadgerPlane_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BadgerPlane_10_get_mut() -> &'static mut AircraftTypeClass {
    let cell = BadgerPlane_10.get_or_init(|| unsafe { __static_init_BadgerPlane_10() });
    &mut (*(cell as *const BadgerPlane_10_SyncCell<AircraftTypeClass> as *mut BadgerPlane_10_SyncCell<AircraftTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct U2Plane_11_SyncCell<T>(T);
impl<T> std::ops::Deref for U2Plane_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for U2Plane_11_SyncCell<T> {}
unsafe impl<T> Send for U2Plane_11_SyncCell<T> {}

unsafe fn __static_init_U2Plane_11() -> U2Plane_11_SyncCell<AircraftTypeClass> {
    U2Plane_11_SyncCell(unsafe {
        {
            let mut __v: AircraftTypeClass = std::mem::zeroed();
            AircraftTypeClass::construct_2(
                &raw mut __v,
                AircraftType_AIRCRAFT_U2,
                415,
                c"U2".as_ptr(),
                0,
                0,
                0,
                true,
                false,
                false,
                false,
                true,
                false,
                true,
                false,
                false,
                StructType_STRUCT_NONE,
                255,
                16,
                MissionType_MISSION_HUNT,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static U2Plane_11: std::sync::OnceLock<U2Plane_11_SyncCell<AircraftTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn U2Plane_11_get() -> &'static AircraftTypeClass {
    &U2Plane_11.get_or_init(|| unsafe { __static_init_U2Plane_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn U2Plane_11_get_mut() -> &'static mut AircraftTypeClass {
    let cell = U2Plane_11.get_or_init(|| unsafe { __static_init_U2Plane_11() });
    &mut (*(cell as *const U2Plane_11_SyncCell<AircraftTypeClass> as *mut U2Plane_11_SyncCell<AircraftTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MigPlane_12_SyncCell<T>(T);
impl<T> std::ops::Deref for MigPlane_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MigPlane_12_SyncCell<T> {}
unsafe impl<T> Send for MigPlane_12_SyncCell<T> {}

unsafe fn __static_init_MigPlane_12() -> MigPlane_12_SyncCell<AircraftTypeClass> {
    MigPlane_12_SyncCell(unsafe {
        {
            let mut __v: AircraftTypeClass = std::mem::zeroed();
            AircraftTypeClass::construct_2(
                &raw mut __v,
                AircraftType_AIRCRAFT_MIG,
                401,
                c"MIG".as_ptr(),
                0,
                32,
                32,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                StructType_STRUCT_AIRSTRIP,
                192,
                16,
                MissionType_MISSION_HUNT,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static MigPlane_12: std::sync::OnceLock<MigPlane_12_SyncCell<AircraftTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MigPlane_12_get() -> &'static AircraftTypeClass {
    &MigPlane_12.get_or_init(|| unsafe { __static_init_MigPlane_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MigPlane_12_get_mut() -> &'static mut AircraftTypeClass {
    let cell = MigPlane_12.get_or_init(|| unsafe { __static_init_MigPlane_12() });
    &mut (*(cell as *const MigPlane_12_SyncCell<AircraftTypeClass> as *mut MigPlane_12_SyncCell<AircraftTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct YakPlane_13_SyncCell<T>(T);
impl<T> std::ops::Deref for YakPlane_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for YakPlane_13_SyncCell<T> {}
unsafe impl<T> Send for YakPlane_13_SyncCell<T> {}

unsafe fn __static_init_YakPlane_13() -> YakPlane_13_SyncCell<AircraftTypeClass> {
    YakPlane_13_SyncCell(unsafe {
        {
            let mut __v: AircraftTypeClass = std::mem::zeroed();
            AircraftTypeClass::construct_2(
                &raw mut __v,
                AircraftType_AIRCRAFT_YAK,
                402,
                c"YAK".as_ptr(),
                0,
                32,
                32,
                true,
                false,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                StructType_STRUCT_AIRSTRIP,
                255,
                16,
                MissionType_MISSION_HUNT,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static YakPlane_13: std::sync::OnceLock<YakPlane_13_SyncCell<AircraftTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn YakPlane_13_get() -> &'static AircraftTypeClass {
    &YakPlane_13.get_or_init(|| unsafe { __static_init_YakPlane_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn YakPlane_13_get_mut() -> &'static mut AircraftTypeClass {
    let cell = YakPlane_13.get_or_init(|| unsafe { __static_init_YakPlane_13() });
    &mut (*(cell as *const YakPlane_13_SyncCell<AircraftTypeClass> as *mut YakPlane_13_SyncCell<AircraftTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TransportHeli_14_SyncCell<T>(T);
impl<T> std::ops::Deref for TransportHeli_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TransportHeli_14_SyncCell<T> {}
unsafe impl<T> Send for TransportHeli_14_SyncCell<T> {}

unsafe fn __static_init_TransportHeli_14() -> TransportHeli_14_SyncCell<AircraftTypeClass> {
    TransportHeli_14_SyncCell(unsafe {
        {
            let mut __v: AircraftTypeClass = std::mem::zeroed();
            AircraftTypeClass::construct_2(
                &raw mut __v,
                AircraftType_AIRCRAFT_TRANSPORT,
                69,
                c"TRAN".as_ptr(),
                0,
                0,
                0,
                false,
                true,
                true,
                true,
                true,
                true,
                true,
                false,
                false,
                StructType_STRUCT_NONE,
                255,
                32,
                MissionType_MISSION_HUNT,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static TransportHeli_14: std::sync::OnceLock<TransportHeli_14_SyncCell<AircraftTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TransportHeli_14_get() -> &'static AircraftTypeClass {
    &TransportHeli_14.get_or_init(|| unsafe { __static_init_TransportHeli_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TransportHeli_14_get_mut() -> &'static mut AircraftTypeClass {
    let cell = TransportHeli_14.get_or_init(|| unsafe { __static_init_TransportHeli_14() });
    &mut (*(cell as *const TransportHeli_14_SyncCell<AircraftTypeClass> as *mut TransportHeli_14_SyncCell<AircraftTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AttackHeli_15_SyncCell<T>(T);
impl<T> std::ops::Deref for AttackHeli_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AttackHeli_15_SyncCell<T> {}
unsafe impl<T> Send for AttackHeli_15_SyncCell<T> {}

unsafe fn __static_init_AttackHeli_15() -> AttackHeli_15_SyncCell<AircraftTypeClass> {
    AttackHeli_15_SyncCell(unsafe {
        {
            let mut __v: AircraftTypeClass = std::mem::zeroed();
            AircraftTypeClass::construct_2(
                &raw mut __v,
                AircraftType_AIRCRAFT_LONGBOW,
                76,
                c"HELI".as_ptr(),
                0,
                64,
                0,
                false,
                true,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                StructType_STRUCT_HELIPAD,
                255,
                32,
                MissionType_MISSION_HUNT,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static AttackHeli_15: std::sync::OnceLock<AttackHeli_15_SyncCell<AircraftTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AttackHeli_15_get() -> &'static AircraftTypeClass {
    &AttackHeli_15.get_or_init(|| unsafe { __static_init_AttackHeli_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AttackHeli_15_get_mut() -> &'static mut AircraftTypeClass {
    let cell = AttackHeli_15.get_or_init(|| unsafe { __static_init_AttackHeli_15() });
    &mut (*(cell as *const AttackHeli_15_SyncCell<AircraftTypeClass> as *mut AttackHeli_15_SyncCell<AircraftTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct OrcaHeli_16_SyncCell<T>(T);
impl<T> std::ops::Deref for OrcaHeli_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for OrcaHeli_16_SyncCell<T> {}
unsafe impl<T> Send for OrcaHeli_16_SyncCell<T> {}

unsafe fn __static_init_OrcaHeli_16() -> OrcaHeli_16_SyncCell<AircraftTypeClass> {
    OrcaHeli_16_SyncCell(unsafe {
        {
            let mut __v: AircraftTypeClass = std::mem::zeroed();
            AircraftTypeClass::construct_2(
                &raw mut __v,
                AircraftType_AIRCRAFT_HIND,
                77,
                c"HIND".as_ptr(),
                0,
                64,
                0,
                false,
                true,
                false,
                false,
                true,
                true,
                true,
                false,
                false,
                StructType_STRUCT_HELIPAD,
                255,
                32,
                MissionType_MISSION_HUNT,
            );
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static OrcaHeli_16: std::sync::OnceLock<OrcaHeli_16_SyncCell<AircraftTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn OrcaHeli_16_get() -> &'static AircraftTypeClass {
    &OrcaHeli_16.get_or_init(|| unsafe { __static_init_OrcaHeli_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn OrcaHeli_16_get_mut() -> &'static mut AircraftTypeClass {
    let cell = OrcaHeli_16.get_or_init(|| unsafe { __static_init_OrcaHeli_16() });
    &mut (*(cell as *const OrcaHeli_16_SyncCell<AircraftTypeClass> as *mut OrcaHeli_16_SyncCell<AircraftTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_18_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_18_SyncCell<T> {}
unsafe impl<T> Send for _list_18_SyncCell<T> {}

unsafe fn __static_init__list_18() -> _list_18_SyncCell<[i16; 2]> {
    _list_18_SyncCell(unsafe {  [0_i16, 32767_i16]
    })
}

/// The static, initialised exactly once.
pub static _list_18: std::sync::OnceLock<_list_18_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_18_get() -> &'static [i16; 2] {
    &_list_18.get_or_init(|| unsafe { __static_init__list_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_18_get_mut() -> &'static mut [i16; 2] {
    let cell = _list_18.get_or_init(|| unsafe { __static_init__list_18() });
    &mut (*(cell as *const _list_18_SyncCell<[i16; 2]> as *mut _list_18_SyncCell<[i16; 2]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_19_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_19_SyncCell<T> {}
unsafe impl<T> Send for _list_19_SyncCell<T> {}

unsafe fn __static_init__list_19() -> _list_19_SyncCell<[i16; 9]> {
    _list_19_SyncCell(unsafe {
    [
        (-((128) - (1)) as i16),
        (-128_i32 as i16),
        (-((128) + (1)) as i16),
        (-1_i32 as i16),
        1_i16,
        (((128) - (1)) as i16),
        128_i16,
        (((128) + (1)) as i16),
        32767_i16,
    ]

    })
}

/// The static, initialised exactly once.
pub static _list_19: std::sync::OnceLock<_list_19_SyncCell<[i16; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_19_get() -> &'static [i16; 9] {
    &_list_19.get_or_init(|| unsafe { __static_init__list_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_19_get_mut() -> &'static mut [i16; 9] {
    let cell = _list_19.get_or_init(|| unsafe { __static_init__list_19() });
    &mut (*(cell as *const _list_19_SyncCell<[i16; 9]> as *mut _list_19_SyncCell<[i16; 9]>)).0
}

const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AircraftTypes_7_SyncCell<T>(T);
impl<T> std::ops::Deref for AircraftTypes_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AircraftTypes_7_SyncCell<T> {}
unsafe impl<T> Send for AircraftTypes_7_SyncCell<T> {}

unsafe fn __static_init_AircraftTypes_7() -> AircraftTypes_7_SyncCell<TFixedIHeapClass> {
    AircraftTypes_7_SyncCell(unsafe {
        {
            let mut __v: TFixedIHeapClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static AircraftTypes_7: std::sync::OnceLock<AircraftTypes_7_SyncCell<TFixedIHeapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AircraftTypes_7_get() -> &'static TFixedIHeapClass {
    &AircraftTypes_7.get_or_init(|| unsafe { __static_init_AircraftTypes_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AircraftTypes_7_get_mut() -> &'static mut TFixedIHeapClass {
    let cell = AircraftTypes_7.get_or_init(|| unsafe { __static_init_AircraftTypes_7() });
    &mut (*(cell as *const AircraftTypes_7_SyncCell<TFixedIHeapClass> as *mut AircraftTypes_7_SyncCell<TFixedIHeapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Aircraft_Type_20_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Aircraft_Type_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Aircraft_Type_20_SyncCell<T> {}
unsafe impl<T> Send for CNC_Aircraft_Type_20_SyncCell<T> {}

unsafe fn __static_init_CNC_Aircraft_Type_20() -> CNC_Aircraft_Type_20_SyncCell<i32> {
    CNC_Aircraft_Type_20_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static CNC_Aircraft_Type_20: std::sync::OnceLock<CNC_Aircraft_Type_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Aircraft_Type_20_get() -> &'static i32 {
    &CNC_Aircraft_Type_20.get_or_init(|| unsafe { __static_init_CNC_Aircraft_Type_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Aircraft_Type_20_get_mut() -> &'static mut i32 {
    let cell = CNC_Aircraft_Type_20.get_or_init(|| unsafe { __static_init_CNC_Aircraft_Type_20() });
    &mut (*(cell as *const CNC_Aircraft_Type_20_SyncCell<i32> as *mut CNC_Aircraft_Type_20_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CNC_Aircraft_House_21_SyncCell<T>(T);
impl<T> std::ops::Deref for CNC_Aircraft_House_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CNC_Aircraft_House_21_SyncCell<T> {}
unsafe impl<T> Send for CNC_Aircraft_House_21_SyncCell<T> {}

unsafe fn __static_init_CNC_Aircraft_House_21() -> CNC_Aircraft_House_21_SyncCell<i32> {
    CNC_Aircraft_House_21_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static CNC_Aircraft_House_21: std::sync::OnceLock<CNC_Aircraft_House_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CNC_Aircraft_House_21_get() -> &'static i32 {
    &CNC_Aircraft_House_21.get_or_init(|| unsafe { __static_init_CNC_Aircraft_House_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CNC_Aircraft_House_21_get_mut() -> &'static mut i32 {
    let cell = CNC_Aircraft_House_21.get_or_init(|| unsafe { __static_init_CNC_Aircraft_House_21() });
    &mut (*(cell as *const CNC_Aircraft_House_21_SyncCell<i32> as *mut CNC_Aircraft_House_21_SyncCell<i32>)).0
}
pub unsafe fn CNC_Record_Aircraft_2(mut type_: i32, mut house: i32) {
    (*CNC_Aircraft_Type_20_get_mut()) = type_;
    (*CNC_Aircraft_House_21_get_mut()) = house;
}
pub unsafe fn CNC_Aircraft_Type_Get_22() -> i32 {
    return (*CNC_Aircraft_Type_20_get_mut());
}
pub unsafe fn CNC_Aircraft_House_Get_23() -> i32 {
    return (*CNC_Aircraft_House_21_get_mut());
}
#[derive(Clone, Copy, Default)]
pub struct Rect;
pub unsafe fn __cpp2rust_init_globals() {
    *LRotorData_8_get();
    *RRotorData_9_get();
    *BadgerPlane_10_get();
    *U2Plane_11_get();
    *MigPlane_12_get();
    *YakPlane_13_get();
    *TransportHeli_14_get();
    *AttackHeli_15_get();
    *OrcaHeli_16_get();
    *AircraftTypes_7_get();
    *CNC_Aircraft_Type_20_get();
    *CNC_Aircraft_House_21_get();
}
