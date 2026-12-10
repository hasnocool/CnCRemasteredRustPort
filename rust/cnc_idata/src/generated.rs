use std::ffi::{c_char, c_void};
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
pub type SpeedType = c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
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
pub unsafe fn operator_add_0(mut f1: DirType, mut f2: DirType) -> DirType {
    return ((((f1 as i32) + (f2 as i32)) & (255)) as DirType);
}
pub unsafe fn operator_add_1(mut f1: DirType, mut f2: i32) -> DirType {
    return ((((f1 as i32) + (f2)) & (255)) as DirType);
}
pub type TheaterType = c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type AnimType = c_char;
pub const AnimType_ANIM_NONE: AnimType = -1;
pub const AnimType_ANIM_FBALL1: AnimType = 0;
pub const AnimType_ANIM_FBALL_FADE: AnimType = 1;
pub const AnimType_ANIM_FRAG1: AnimType = 2;
pub const AnimType_ANIM_VEH_HIT1: AnimType = 3;
pub const AnimType_ANIM_VEH_HIT2: AnimType = 4;
pub const AnimType_ANIM_VEH_HIT3: AnimType = 5;
pub const AnimType_ANIM_ART_EXP1: AnimType = 6;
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
pub unsafe fn operator_inc_2(n: *mut InfantryType) -> InfantryType {
    (*n) = ((((*n) as i32) + (1)) as InfantryType);
    return (*n);
}
pub unsafe fn operator_post_inc_3(n: *mut InfantryType, mut _a1: i32) -> InfantryType {
    let mut old: InfantryType = (*n);
    (*n) = ((((*n) as i32) + (1)) as InfantryType);
    return old;
}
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
pub const DoType_DO_GUN_DEATH: DoType = 11;
pub const DoType_DO_EXPLOSION_DEATH: DoType = 12;
pub const DoType_DO_EXPLOSION2_DEATH: DoType = 13;
pub const DoType_DO_GRENADE_DEATH: DoType = 14;
pub const DoType_DO_FIRE_DEATH: DoType = 15;
pub const DoType_DO_GESTURE1: DoType = 16;
pub const DoType_DO_SALUTE1: DoType = 17;
pub const DoType_DO_GESTURE2: DoType = 18;
pub const DoType_DO_SALUTE2: DoType = 19;
pub const DoType_DO_DOG_MAUL: DoType = 20;
pub const DoType_DO_COUNT: DoType = 21;
pub const DoType_DO_FIRST: DoType = 0;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DoInfoStruct {
    pub Frame: i32,
    pub Count: u8,
    pub Jump: u8,
}
pub type PipEnum = u8;
pub const PipEnum_PIP_EMPTY: PipEnum = 0;
pub const PipEnum_PIP_FULL: PipEnum = 1;
pub const PipEnum_PIP_PRIMARY: PipEnum = 2;
pub const PipEnum_PIP_READY: PipEnum = 3;
pub const PipEnum_PIP_HOLDING: PipEnum = 4;
pub const PipEnum_PIP_ENGINEER: PipEnum = 5;
pub const PipEnum_PIP_CIVILIAN: PipEnum = 6;
pub const PipEnum_PIP_COMMANDO: PipEnum = 7;
pub const PipEnum_PIP_NUMBERS: PipEnum = 8;
pub const PipEnum_PIP_NUMBER1: PipEnum = 9;
pub const PipEnum_PIP_NUMBER2: PipEnum = 10;
pub const PipEnum_PIP_NUMBER3: PipEnum = 11;
pub const PipEnum_PIP_NUMBER4: PipEnum = 12;
pub const PipEnum_PIP_NUMBER5: PipEnum = 13;
pub const PipEnum_PIP_NUMBER6: PipEnum = 14;
pub const PipEnum_PIP_NUMBER7: PipEnum = 15;
pub const PipEnum_PIP_NUMBER8: PipEnum = 16;
pub const PipEnum_PIP_NUMBER9: PipEnum = 17;
pub const PipEnum_PIP_DECOY: PipEnum = 18;
pub const PipEnum_PIP_LETTERF: PipEnum = 19;
pub const PipEnum_PIP_MEDIC: PipEnum = 20;
pub const PipEnum_PIP_PRI: PipEnum = 21;
pub unsafe fn Cell_Coord_4(mut cell: i16) -> u32 {
    let mut x: u32 = ((cell as u32) & (127_u32));
    let mut y: u32 = (((cell as u32) >> (7)) & (127_u32));
    return (((((y) << (8)) | (128_u32)) << (16)) | (((x) << (8)) | (128_u32)));
}
pub unsafe fn _makepath_5(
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
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectClass {}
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
#[derive(Copy, Clone, Default)]
pub struct InfantryClass {
    pub Type: InfantryType,
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseTypeClass {
    pub House: HousesType,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct HouseClass {
    pub Class: *mut HouseTypeClass,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCFileClass {}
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
#[derive(Copy, Clone, Default)]
pub struct CCINIClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CellClass {}
impl CellClass {
    pub unsafe fn Closest_Free_Spot(this: *const Self, mut coord: u32, mut any: bool) -> u32 {
        return (coord);
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct MapClass {
    pub Cells: [CellClass; 16384],
}
impl MapClass {
    pub unsafe fn operator_index(this: *mut Self, mut cell: i16) -> *mut CellClass {
        return &mut ((*this).Cells[(((cell as u16) as i32) % ((128) * (128))) as usize]);
    }
}
impl Default for MapClass {
    fn default() -> Self {
        unsafe {
            MapClass {
                Cells: [<CellClass>::default(); 16384],
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RulesClassStub {
    pub IsNamed: bool,
}
pub type anon_18 = u32;
pub const anon_18_INFANTRY_HEAP_CAPACITY: anon_18 = 32;
pub const anon_18_INFANTRY_HEAP_SLOT: anon_18 = 1024;
#[repr(C)]
#[derive(Copy, Clone)]
pub union InfantryHeapStorage {
    pub Bytes: [u8; 32768],
    pub Alignment: *mut c_void,
}
impl Default for InfantryHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass {
    Storage: InfantryHeapStorage,
    FreeFlag: [bool; 32],
    ActivePointers: [*mut InfantryTypeClass; 32],
    ActiveCount: i32,
}
impl TFixedIHeapClass {
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut InfantryTypeClass {
        return ((*this).ActivePointers[(index) as usize]);
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
pub unsafe fn Alloc(this: *mut Self) -> *mut InfantryTypeClass {
        if (((*this).ActiveCount) < (anon_18_INFANTRY_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_18_INFANTRY_HEAP_CAPACITY as i32)) {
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
                let mut pointer: *mut InfantryTypeClass =
                    (((*this).Storage.Bytes.as_mut_ptr().offset(
                        ((index) * (::std::mem::size_of::<InfantryTypeClass>() as i32)) as isize,
                    )) as *mut InfantryTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Free(this: *mut Self, mut pointer: *mut InfantryTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 = ((((((pointer as *mut u8) as usize
                - (*this).Storage.Bytes.as_mut_ptr() as usize)
                / ::std::mem::size_of::<u8>()) as i64)
                / ((::std::mem::size_of::<InfantryTypeClass>() as i32) as i64))
                as i32);
            if ((index) >= (0)) && ((index) < (anon_18_INFANTRY_HEAP_CAPACITY as i32)) {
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
    pub unsafe fn construct(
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
    pub unsafe fn Name(this: *const Self) -> *const c_char {
        return ((*this).IniName).as_ptr();
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ObjectTypeClass {
    // The flattened shipped base prefix.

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
    pub ImageData: *const c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct(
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
        AbstractTypeClass::construct(this.cast(), rtti, id, fullname, name);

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
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).DimensionData).write(std::ptr::null_mut());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
        (*this).DimensionData = std::ptr::null_mut();
    }
    pub unsafe fn Graphic_Name(this: *const Self) -> *const c_char {
        if (((*this).GraphicName[(0) as usize] as i32) != (('\0' as c_char) as i32)) {
            return ((*this).GraphicName).as_ptr();
        }
        return (unsafe { AbstractTypeClass::Name(this.cast()) });
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const c_void {
        return (*this).ImageData;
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
    // The flattened shipped base prefix.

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
    pub ImageData: *const c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const c_void,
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
    pub CameoData: *const c_void,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub HorizontalOffset: i32,
    pub VerticalOffset: i32,
    pub PrimaryOffset: i32,
    pub PrimaryLateral: i32,
    pub SecondaryOffset: i32,
    pub SecondaryLateral: i32,
    pub Points: i32,
}
impl TechnoTypeClass {
pub unsafe fn construct(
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
        ObjectTypeClass::construct(
            this.cast(),
            rtti,
            id,
            true,
            is_stealthy,
            is_selectable,
            is_legal_target,
            is_insignificant,
            is_immune,
            is_footprint,
            name,
            ininame,
        );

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
        (&raw mut (*this).CameoData).write(std::ptr::null());
        (&raw mut (*this).Rotation).write(rotation);
        (&raw mut (*this).ROT).write(0);
        (&raw mut (*this).PrimaryWeapon).write(std::ptr::null());
        (&raw mut (*this).SecondaryWeapon).write(std::ptr::null());
        (&raw mut (*this).HorizontalOffset).write(horizontaloffset);
        (&raw mut (*this).VerticalOffset).write(verticaloffset);
        (&raw mut (*this).PrimaryOffset).write(primaryoffset);
        (&raw mut (*this).PrimaryLateral).write(primarylateral);
        (&raw mut (*this).SecondaryOffset).write(secondaryoffset);
        (&raw mut (*this).SecondaryLateral).write(secondarylateral);
        (&raw mut (*this).Points).write(0);
    }
pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const c_void {
        return (*this).CameoData;
    }
pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        return ((*this).MaxPassengers);
    }
pub unsafe fn Read_INI(this: *mut Self, _a0: *mut CCINIClass) -> bool {
        return (true);
    }
pub unsafe fn Full_Name(this: *const Self) -> i32 {
        return ((*this).FullName);
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct InfantryTypeClass {
    // The flattened shipped base prefix.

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
    pub ImageData: *const c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const c_void,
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
    pub CameoData: *const c_void,
    pub Rotation: i32,
    pub ROT: i32,
    pub PrimaryWeapon: *const WeaponTypeClass,
    pub SecondaryWeapon: *const WeaponTypeClass,
    pub HorizontalOffset: i32,
    pub VerticalOffset: i32,
    pub PrimaryOffset: i32,
    pub PrimaryLateral: i32,
    pub SecondaryOffset: i32,
    pub SecondaryLateral: i32,
    pub Points: i32,
    pub IsFemale: u32,
    pub IsCrawling: u32,
    pub IsCapture: u32,
    pub IsFraidyCat: u32,
    pub IsCivilian: u32,
    pub IsBomber: u32,
    pub IsDog: u32,
    pub IsRemapOverride: u32,
    pub Type: InfantryType,
    pub Pip: PipEnum,
    pub DoControls: *const DoInfoStruct,
    pub DoControlsVirtual: *const DoInfoStruct,
    pub FireLaunch: c_char,
    pub ProneLaunch: c_char,
    pub OverrideRemap: *const u8,
}
impl InfantryTypeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut type_: InfantryType,
        mut name: i32,
        mut ininame: *const c_char,
        mut verticaloffset: i32,
        mut primaryoffset: i32,
        mut is_female: bool,
        mut is_crawling: bool,
        mut is_civilian: bool,
        mut is_remap_override: bool,
        mut is_nominal: bool,
        mut is_theater: bool,
        mut pip: PipEnum,
        mut control: *const DoInfoStruct,
        mut virtual_control: *const DoInfoStruct,
        mut firelaunch: i32,
        mut pronelaunch: i32,
        mut override_remap: *const u8,
        mut horizontaloffset: i32,
    ) {
        TechnoTypeClass::construct(
            this.cast(),
            RTTIType_RTTI_INFANTRYTYPE,
            type_ as i32,
            name,
            ininame,
            RemapType_REMAP_NORMAL,
            verticaloffset,
            primaryoffset,
            0,
            0,
            0,
            is_nominal,
            true,
            true,
            true,
            false,
            false,
            is_theater,
            false,
            true,
            true,
            8,
            SpeedType_SPEED_FOOT,
            horizontaloffset,
        );

        (&raw mut (*this).IsFemale).write((is_female as u32));
        (&raw mut (*this).IsCrawling).write((is_crawling as u32));
        (&raw mut (*this).IsCapture).write((false as u32));
        (&raw mut (*this).IsFraidyCat).write((false as u32));
        (&raw mut (*this).IsCivilian).write((is_civilian as u32));
        (&raw mut (*this).IsBomber).write((false as u32));
        (&raw mut (*this).IsDog).write((false as u32));
        (&raw mut (*this).IsRemapOverride).write((is_remap_override as u32));
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Pip).write(pip);
        (&raw mut (*this).DoControls).write(control);
        (&raw mut (*this).DoControlsVirtual).write(virtual_control);
        (&raw mut (*this).FireLaunch).write((firelaunch as c_char));
        (&raw mut (*this).ProneLaunch).write((pronelaunch as c_char));
        (&raw mut (*this).OverrideRemap).write(override_remap);
        (*this).IsCrushable = (true as u32);
        (*this).IsScanner = (true as u32);
        (*this).IsRepairable = (false as u32);
        (*this).IsCrew = (false as u32);
        (*this).Speed = SpeedType_SPEED_FOOT;
    }
pub unsafe fn Init(mut _a0: TheaterType) {}
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*InfantryTypes_19_get_mut()),
            )
        }) as *mut c_void);
    }
pub unsafe fn operator_delete(mut pointer: *mut c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*InfantryTypes_19_get_mut()),
                (pointer as *mut InfantryTypeClass),
            )
        });
    }
pub unsafe fn Init_Heap() {
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *E1_52_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *E2_53_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *E3_54_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *E4_55_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *E6_56_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *E7_59_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *E8_57_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *E9_58_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *Medic_60_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *General_61_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *Dog_51_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *C1_62_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *C2_63_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *C3_64_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *C4_65_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *C5_66_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *C6_67_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *C7_68_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *C8_69_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *C9_70_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *C10_71_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *Einstein_72_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *Delphi_73_get_mut();
            }
        }
                {
            let __p = TFixedIHeapClass::Alloc(&raw mut (*InfantryTypes_19_get_mut()))
                as *mut InfantryTypeClass;
            if !__p.is_null() {
                *__p = *DrChan_74_get_mut();
            }
        }
    }
pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let mut __p: *mut InfantryClass = Box::leak(Box::new(std::mem::zeroed()));
            InfantryClass::construct(__p, (*this).Type, (*(*house).Class).House);
            __p as *mut ObjectClass
        });
    }
pub unsafe fn Create_And_Place(
        this: *const Self,
        mut cell: i16,
        mut house: HousesType,
    ) -> bool {
        let mut i: *mut InfantryClass = {
            let mut __p: *mut InfantryClass = Box::leak(Box::new(std::mem::zeroed()));
            InfantryClass::construct(__p, (*this).Type, house);
            __p
        };
        if !((i).is_null()) {
            let mut coord: u32 = (unsafe {
                let _coord: u32 = (unsafe { Cell_Coord_4(cell) });
                CellClass::Closest_Free_Spot(
                    &raw const (*(unsafe {
                        MapClass::operator_index(
                            &raw mut (*Map_15_get_mut()),
                            cell,
                        )
                    })),
                    _coord,
                    false,
                )
            });
            if (coord != 0) {
                return (unsafe { InfantryClass::Unlimbo(&raw mut (*i), coord, DirType_DIR_E) });
            } else {
                {
                    let mut __p = i;
                    if !__p.is_null() {
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
            }
        }
        return (false);
    }
pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        return (&(*_list_75_get_mut())[(0) as usize]
            as *const i16);
    }
pub unsafe fn From_Name(mut name: *const c_char) -> InfantryType {
        if !((name).is_null()) {
            {
                let mut classid: InfantryType = InfantryType_INFANTRY_FIRST;
                'loop_: while ((classid as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_76(
                                ((*(unsafe { InfantryTypeClass::As_Reference(classid) }))
                                    .IniName
                                    .as_mut_ptr())
                                .cast_const(),
                                name,
                            )
                        }) == (0))
                        {
                            return (classid);
                        }
                    }
                    (unsafe {
                        let _n: *mut InfantryType = &mut classid;
                        operator_post_inc_3(_n, 0)
                    });
                }
            }
        }
        return (InfantryType_INFANTRY_NONE);
    }
pub unsafe fn One_Time() {
        {
            let mut index: InfantryType = InfantryType_INFANTRY_FIRST;
            'loop_: while ((index as i32) < (InfantryType_INFANTRY_COUNT as i32)) {
                'for_body: {
                    let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                    let mut uclass: *const InfantryTypeClass = std::ptr::null();
                    let mut file: CCFileClass = std::mem::zeroed();
                    uclass = (unsafe { InfantryTypeClass::As_Reference(index) }).cast_const();
                    (unsafe {
                        _makepath_5(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (unsafe { ObjectTypeClass::Graphic_Name((&raw const (*uclass)).cast()) }),
                            c".SHP".as_ptr(),
                        )
                    });
                    (*(&raw const (*uclass).ImageData).cast_mut()) =
                        (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    let mut buffer: [c_char; 256] = [(0 as c_char); 256];
                    (unsafe {
                        cnc_sprintf(
                            buffer.as_mut_ptr(),
                            c"%.4sICON".as_ptr(),
                            Box::new([CrtArg::Str(unsafe {
                                ObjectTypeClass::Graphic_Name((&raw const (*uclass)).cast())
                            })]),
                        )
                    });
                    (unsafe {
                        _makepath_5(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (buffer.as_mut_ptr()).cast_const(),
                            c".SHP".as_ptr(),
                        )
                    });
                    (*(&raw const (*uclass).CameoData).cast_mut()) =
                        (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                }
                (unsafe {
                    let _n: *mut InfantryType = &mut index;
                    operator_post_inc_3(_n, 0)
                });
            }
        }
    }
pub unsafe fn Full_Name(this: *const Self) -> i32 {
        if (((((*Debug_Map_16_get_mut())
            || (!((*this).IsNominal != 0)))
            || ((*Rule_17_get_mut()).IsNamed))
            || (((*this).Type as i32) == (InfantryType_INFANTRY_C10 as i32)))
            || (((*this).Type as i32) == (InfantryType_INFANTRY_DELPHI as i32)))
            || (((*this).Type as i32) == (InfantryType_INFANTRY_EINSTEIN as i32))
        {
            return (unsafe { TechnoTypeClass::Full_Name(this as *const TechnoTypeClass) });
        }
        return (21);
    }
pub unsafe fn As_Reference(mut type_: InfantryType) -> *mut InfantryTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*InfantryTypes_19_get_mut()),
                (type_ as i32),
            )
        }));
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe { TechnoTypeClass::Read_INI(this.cast(), ini) }) {
            (*this).IsFraidyCat = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this.cast()) });
                let _defvalue: bool = ((*this).IsFraidyCat != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"Fraidycat".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsCapture = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this.cast()) });
                let _defvalue: bool = ((*this).IsCapture != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"Infiltrate".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsBomber = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this.cast()) });
                let _defvalue: bool = ((*this).IsBomber != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"C4".as_ptr(), _defvalue)
            }) as u32);
            (*this).IsDog = ((unsafe {
                let _section: *const c_char = (unsafe { AbstractTypeClass::Name(this.cast()) });
                let _defvalue: bool = ((*this).IsDog != 0);
                CCINIClass::Get_Bool(&raw mut (*ini), _section, c"IsCanine".as_ptr(), _defvalue)
            }) as u32);
            if ((*this).IsBomber != 0) {
                (*this).IsCapture = (true as u32);
            }
            if ((*this).IsDog != 0) {
                (*this).IsLeader = (false as u32);
            }
            return (true);
        }
        return (false);
    }
pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        (*width) = 14;
        (*height) = 20;
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DogDoControls_33_SyncCell<T>(T);
impl<T> std::ops::Deref for DogDoControls_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DogDoControls_33_SyncCell<T> {}
unsafe impl<T> Send for DogDoControls_33_SyncCell<T> {}

unsafe fn __static_init_DogDoControls_33() -> DogDoControls_33_SyncCell<[DoInfoStruct; 21]> {
    DogDoControls_33_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 104,
                Count: 14_u8,
                Jump: 14_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 104,
                Count: 14_u8,
                Jump: 14_u8,
            },
            DoInfoStruct {
                Frame: 216,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 216,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 235,
                Count: 7_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 242,
                Count: 9_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 242,
                Count: 9_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 242,
                Count: 9_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 251,
                Count: 14_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 106,
                Count: 12_u8,
                Jump: 14_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static DogDoControls_33: std::sync::OnceLock<DogDoControls_33_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DogDoControls_33_get() -> &'static [DoInfoStruct; 21] {
    &DogDoControls_33.get_or_init(|| unsafe { __static_init_DogDoControls_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DogDoControls_33_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = DogDoControls_33.get_or_init(|| unsafe { __static_init_DogDoControls_33() });
    &mut (*(cell as *const DogDoControls_33_SyncCell<[DoInfoStruct; 21]> as *mut DogDoControls_33_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E1DoControlsVirtual_34_SyncCell<T>(T);
impl<T> std::ops::Deref for E1DoControlsVirtual_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E1DoControlsVirtual_34_SyncCell<T> {}
unsafe impl<T> Send for E1DoControlsVirtual_34_SyncCell<T> {}

unsafe fn __static_init_E1DoControlsVirtual_34() -> E1DoControlsVirtual_34_SyncCell<[DoInfoStruct; 21]> {
    E1DoControlsVirtual_34_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 1_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 8_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 128,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 144,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 176,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 6_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 256,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 272,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 382,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 398,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 398,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 406,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 418,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 436,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 460,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 484,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 508,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static E1DoControlsVirtual_34: std::sync::OnceLock<E1DoControlsVirtual_34_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E1DoControlsVirtual_34_get() -> &'static [DoInfoStruct; 21] {
    &E1DoControlsVirtual_34.get_or_init(|| unsafe { __static_init_E1DoControlsVirtual_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E1DoControlsVirtual_34_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = E1DoControlsVirtual_34.get_or_init(|| unsafe { __static_init_E1DoControlsVirtual_34() });
    &mut (*(cell as *const E1DoControlsVirtual_34_SyncCell<[DoInfoStruct; 21]> as *mut E1DoControlsVirtual_34_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E2DoControlsVirtual_35_SyncCell<T>(T);
impl<T> std::ops::Deref for E2DoControlsVirtual_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E2DoControlsVirtual_35_SyncCell<T> {}
unsafe impl<T> Send for E2DoControlsVirtual_35_SyncCell<T> {}

unsafe fn __static_init_E2DoControlsVirtual_35() -> E2DoControlsVirtual_35_SyncCell<[DoInfoStruct; 21]> {
    E2DoControlsVirtual_35_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 288,
                Count: 1_u8,
                Jump: 12_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 20_u8,
                Jump: 20_u8,
            },
            DoInfoStruct {
                Frame: 224,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 240,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 272,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 288,
                Count: 8_u8,
                Jump: 12_u8,
            },
            DoInfoStruct {
                Frame: 384,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 400,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 510,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 526,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 526,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 534,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 546,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 564,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 588,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 612,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 636,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static E2DoControlsVirtual_35: std::sync::OnceLock<E2DoControlsVirtual_35_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E2DoControlsVirtual_35_get() -> &'static [DoInfoStruct; 21] {
    &E2DoControlsVirtual_35.get_or_init(|| unsafe { __static_init_E2DoControlsVirtual_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E2DoControlsVirtual_35_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = E2DoControlsVirtual_35.get_or_init(|| unsafe { __static_init_E2DoControlsVirtual_35() });
    &mut (*(cell as *const E2DoControlsVirtual_35_SyncCell<[DoInfoStruct; 21]> as *mut E2DoControlsVirtual_35_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E3DoControlsVirtual_36_SyncCell<T>(T);
impl<T> std::ops::Deref for E3DoControlsVirtual_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E3DoControlsVirtual_36_SyncCell<T> {}
unsafe impl<T> Send for E3DoControlsVirtual_36_SyncCell<T> {}

unsafe fn __static_init_E3DoControlsVirtual_36() -> E3DoControlsVirtual_36_SyncCell<[DoInfoStruct; 21]> {
    E3DoControlsVirtual_36_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 1_u8,
                Jump: 10_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 8_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 128,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 144,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 176,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 10_u8,
                Jump: 10_u8,
            },
            DoInfoStruct {
                Frame: 272,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 288,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 398,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 414,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 414,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 422,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 434,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 452,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 476,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 500,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 524,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static E3DoControlsVirtual_36: std::sync::OnceLock<E3DoControlsVirtual_36_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E3DoControlsVirtual_36_get() -> &'static [DoInfoStruct; 21] {
    &E3DoControlsVirtual_36.get_or_init(|| unsafe { __static_init_E3DoControlsVirtual_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E3DoControlsVirtual_36_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = E3DoControlsVirtual_36.get_or_init(|| unsafe { __static_init_E3DoControlsVirtual_36() });
    &mut (*(cell as *const E3DoControlsVirtual_36_SyncCell<[DoInfoStruct; 21]> as *mut E3DoControlsVirtual_36_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E4DoControlsVirtual_37_SyncCell<T>(T);
impl<T> std::ops::Deref for E4DoControlsVirtual_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E4DoControlsVirtual_37_SyncCell<T> {}
unsafe impl<T> Send for E4DoControlsVirtual_37_SyncCell<T> {}

unsafe fn __static_init_E4DoControlsVirtual_37() -> E4DoControlsVirtual_37_SyncCell<[DoInfoStruct; 21]> {
    E4DoControlsVirtual_37_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 256,
                Count: 1_u8,
                Jump: 16_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 16_u8,
                Jump: 16_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 208,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 240,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 256,
                Count: 16_u8,
                Jump: 16_u8,
            },
            DoInfoStruct {
                Frame: 384,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 400,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 510,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 526,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 526,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 534,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 546,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 564,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 588,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 612,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 636,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static E4DoControlsVirtual_37: std::sync::OnceLock<E4DoControlsVirtual_37_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E4DoControlsVirtual_37_get() -> &'static [DoInfoStruct; 21] {
    &E4DoControlsVirtual_37.get_or_init(|| unsafe { __static_init_E4DoControlsVirtual_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E4DoControlsVirtual_37_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = E4DoControlsVirtual_37.get_or_init(|| unsafe { __static_init_E4DoControlsVirtual_37() });
    &mut (*(cell as *const E4DoControlsVirtual_37_SyncCell<[DoInfoStruct; 21]> as *mut E4DoControlsVirtual_37_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E1DoControls_38_SyncCell<T>(T);
impl<T> std::ops::Deref for E1DoControls_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E1DoControls_38_SyncCell<T> {}
unsafe impl<T> Send for E1DoControls_38_SyncCell<T> {}

unsafe fn __static_init_E1DoControls_38() -> E1DoControls_38_SyncCell<[DoInfoStruct; 21]> {
    E1DoControls_38_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 1_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 8_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 128,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 144,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 176,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 6_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 256,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 272,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((382) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((398) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((398) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((406) - (94)),
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((418) - (94)),
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((436) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((460) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((484) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((508) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static E1DoControls_38: std::sync::OnceLock<E1DoControls_38_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E1DoControls_38_get() -> &'static [DoInfoStruct; 21] {
    &E1DoControls_38.get_or_init(|| unsafe { __static_init_E1DoControls_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E1DoControls_38_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = E1DoControls_38.get_or_init(|| unsafe { __static_init_E1DoControls_38() });
    &mut (*(cell as *const E1DoControls_38_SyncCell<[DoInfoStruct; 21]> as *mut E1DoControls_38_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E2DoControls_39_SyncCell<T>(T);
impl<T> std::ops::Deref for E2DoControls_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E2DoControls_39_SyncCell<T> {}
unsafe impl<T> Send for E2DoControls_39_SyncCell<T> {}

unsafe fn __static_init_E2DoControls_39() -> E2DoControls_39_SyncCell<[DoInfoStruct; 21]> {
    E2DoControls_39_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 288,
                Count: 1_u8,
                Jump: 12_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 20_u8,
                Jump: 20_u8,
            },
            DoInfoStruct {
                Frame: 224,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 240,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 272,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 288,
                Count: 8_u8,
                Jump: 12_u8,
            },
            DoInfoStruct {
                Frame: 384,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 400,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((510) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((526) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((526) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((534) - (94)),
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((546) - (94)),
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((564) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((588) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((612) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((636) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static E2DoControls_39: std::sync::OnceLock<E2DoControls_39_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E2DoControls_39_get() -> &'static [DoInfoStruct; 21] {
    &E2DoControls_39.get_or_init(|| unsafe { __static_init_E2DoControls_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E2DoControls_39_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = E2DoControls_39.get_or_init(|| unsafe { __static_init_E2DoControls_39() });
    &mut (*(cell as *const E2DoControls_39_SyncCell<[DoInfoStruct; 21]> as *mut E2DoControls_39_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E3DoControls_40_SyncCell<T>(T);
impl<T> std::ops::Deref for E3DoControls_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E3DoControls_40_SyncCell<T> {}
unsafe impl<T> Send for E3DoControls_40_SyncCell<T> {}

unsafe fn __static_init_E3DoControls_40() -> E3DoControls_40_SyncCell<[DoInfoStruct; 21]> {
    E3DoControls_40_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 1_u8,
                Jump: 10_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 8_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 128,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 144,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 176,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 10_u8,
                Jump: 10_u8,
            },
            DoInfoStruct {
                Frame: 272,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 288,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((398) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((414) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((414) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((422) - (94)),
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((434) - (94)),
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((452) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((476) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((500) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((524) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static E3DoControls_40: std::sync::OnceLock<E3DoControls_40_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E3DoControls_40_get() -> &'static [DoInfoStruct; 21] {
    &E3DoControls_40.get_or_init(|| unsafe { __static_init_E3DoControls_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E3DoControls_40_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = E3DoControls_40.get_or_init(|| unsafe { __static_init_E3DoControls_40() });
    &mut (*(cell as *const E3DoControls_40_SyncCell<[DoInfoStruct; 21]> as *mut E3DoControls_40_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E4DoControls_41_SyncCell<T>(T);
impl<T> std::ops::Deref for E4DoControls_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E4DoControls_41_SyncCell<T> {}
unsafe impl<T> Send for E4DoControls_41_SyncCell<T> {}

unsafe fn __static_init_E4DoControls_41() -> E4DoControls_41_SyncCell<[DoInfoStruct; 21]> {
    E4DoControls_41_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 256,
                Count: 1_u8,
                Jump: 16_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 16_u8,
                Jump: 16_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 208,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 240,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 256,
                Count: 16_u8,
                Jump: 16_u8,
            },
            DoInfoStruct {
                Frame: 384,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 400,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((510) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((526) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((526) - (94)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((534) - (94)),
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((546) - (94)),
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((564) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((588) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((612) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: ((636) - (94)),
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static E4DoControls_41: std::sync::OnceLock<E4DoControls_41_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E4DoControls_41_get() -> &'static [DoInfoStruct; 21] {
    &E4DoControls_41.get_or_init(|| unsafe { __static_init_E4DoControls_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E4DoControls_41_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = E4DoControls_41.get_or_init(|| unsafe { __static_init_E4DoControls_41() });
    &mut (*(cell as *const E4DoControls_41_SyncCell<[DoInfoStruct; 21]> as *mut E4DoControls_41_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E6DoControls_42_SyncCell<T>(T);
impl<T> std::ops::Deref for E6DoControls_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E6DoControls_42_SyncCell<T> {}
unsafe impl<T> Send for E6DoControls_42_SyncCell<T> {}

unsafe fn __static_init_E6DoControls_42() -> E6DoControls_42_SyncCell<[DoInfoStruct; 21]> {
    E6DoControls_42_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 82,
                Count: 1_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 67,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 82,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 114,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 130,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 130,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 146,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 154,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 162,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 170,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 182,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 200,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 224,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 200,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 224,
                Count: 3_u8,
                Jump: 3_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static E6DoControls_42: std::sync::OnceLock<E6DoControls_42_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E6DoControls_42_get() -> &'static [DoInfoStruct; 21] {
    &E6DoControls_42.get_or_init(|| unsafe { __static_init_E6DoControls_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E6DoControls_42_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = E6DoControls_42.get_or_init(|| unsafe { __static_init_E6DoControls_42() });
    &mut (*(cell as *const E6DoControls_42_SyncCell<[DoInfoStruct; 21]> as *mut E6DoControls_42_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E7DoControls_43_SyncCell<T>(T);
impl<T> std::ops::Deref for E7DoControls_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E7DoControls_43_SyncCell<T> {}
unsafe impl<T> Send for E7DoControls_43_SyncCell<T> {}

unsafe fn __static_init_E7DoControls_43() -> E7DoControls_43_SyncCell<[DoInfoStruct; 21]> {
    E7DoControls_43_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 128,
                Count: 1_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 7_u8,
                Jump: 7_u8,
            },
            DoInfoStruct {
                Frame: 113,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 128,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 161,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 176,
                Count: 7_u8,
                Jump: 7_u8,
            },
            DoInfoStruct {
                Frame: 232,
                Count: 17_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 249,
                Count: 13_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 262,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 270,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 278,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 286,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 298,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static E7DoControls_43: std::sync::OnceLock<E7DoControls_43_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E7DoControls_43_get() -> &'static [DoInfoStruct; 21] {
    &E7DoControls_43.get_or_init(|| unsafe { __static_init_E7DoControls_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E7DoControls_43_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = E7DoControls_43.get_or_init(|| unsafe { __static_init_E7DoControls_43() });
    &mut (*(cell as *const E7DoControls_43_SyncCell<[DoInfoStruct; 21]> as *mut E7DoControls_43_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SpyDoControls_44_SyncCell<T>(T);
impl<T> std::ops::Deref for SpyDoControls_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SpyDoControls_44_SyncCell<T> {}
unsafe impl<T> Send for SpyDoControls_44_SyncCell<T> {}

unsafe fn __static_init_SpyDoControls_44() -> SpyDoControls_44_SyncCell<[DoInfoStruct; 21]> {
    SpyDoControls_44_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 144,
                Count: 1_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 16,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 64,
                Count: 8_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 128,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 144,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 176,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 192,
                Count: 8_u8,
                Jump: 8_u8,
            },
            DoInfoStruct {
                Frame: 256,
                Count: 14_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 270,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 288,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 296,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 304,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 312,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 324,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static SpyDoControls_44: std::sync::OnceLock<SpyDoControls_44_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SpyDoControls_44_get() -> &'static [DoInfoStruct; 21] {
    &SpyDoControls_44.get_or_init(|| unsafe { __static_init_SpyDoControls_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SpyDoControls_44_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = SpyDoControls_44.get_or_init(|| unsafe { __static_init_SpyDoControls_44() });
    &mut (*(cell as *const SpyDoControls_44_SyncCell<[DoInfoStruct; 21]> as *mut SpyDoControls_44_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E9DoControls_45_SyncCell<T>(T);
impl<T> std::ops::Deref for E9DoControls_45_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E9DoControls_45_SyncCell<T> {}
unsafe impl<T> Send for E9DoControls_45_SyncCell<T> {}

unsafe fn __static_init_E9DoControls_45() -> E9DoControls_45_SyncCell<[DoInfoStruct; 21]> {
    E9DoControls_45_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 72,
                Count: 1_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 72,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 108,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 120,
                Count: 19_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 120,
                Count: 19_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 139,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 147,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 155,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 163,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 175,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static E9DoControls_45: std::sync::OnceLock<E9DoControls_45_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E9DoControls_45_get() -> &'static [DoInfoStruct; 21] {
    &E9DoControls_45.get_or_init(|| unsafe { __static_init_E9DoControls_45() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E9DoControls_45_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = E9DoControls_45.get_or_init(|| unsafe { __static_init_E9DoControls_45() });
    &mut (*(cell as *const E9DoControls_45_SyncCell<[DoInfoStruct; 21]> as *mut E9DoControls_45_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MedicDoControls_46_SyncCell<T>(T);
impl<T> std::ops::Deref for MedicDoControls_46_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MedicDoControls_46_SyncCell<T> {}
unsafe impl<T> Send for MedicDoControls_46_SyncCell<T> {}

unsafe fn __static_init_MedicDoControls_46() -> MedicDoControls_46_SyncCell<[DoInfoStruct; 21]> {
    MedicDoControls_46_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 130,
                Count: 1_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 28_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 114,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 130,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 162,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 28_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 178,
                Count: 15_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 178,
                Count: 15_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 193,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 210,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 202,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 217,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 229,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static MedicDoControls_46: std::sync::OnceLock<MedicDoControls_46_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MedicDoControls_46_get() -> &'static [DoInfoStruct; 21] {
    &MedicDoControls_46.get_or_init(|| unsafe { __static_init_MedicDoControls_46() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MedicDoControls_46_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = MedicDoControls_46.get_or_init(|| unsafe { __static_init_MedicDoControls_46() });
    &mut (*(cell as *const MedicDoControls_46_SyncCell<[DoInfoStruct; 21]> as *mut MedicDoControls_46_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GeneralDoControls_47_SyncCell<T>(T);
impl<T> std::ops::Deref for GeneralDoControls_47_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GeneralDoControls_47_SyncCell<T> {}
unsafe impl<T> Send for GeneralDoControls_47_SyncCell<T> {}

unsafe fn __static_init_GeneralDoControls_47() -> GeneralDoControls_47_SyncCell<[DoInfoStruct; 21]> {
    GeneralDoControls_47_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 104,
                Count: 1_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 88,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 104,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 136,
                Count: 2_u8,
                Jump: 2_u8,
            },
            DoInfoStruct {
                Frame: 152,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 184,
                Count: 26_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 184,
                Count: 26_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 210,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 226,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 218,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 234,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 246,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static GeneralDoControls_47: std::sync::OnceLock<GeneralDoControls_47_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GeneralDoControls_47_get() -> &'static [DoInfoStruct; 21] {
    &GeneralDoControls_47.get_or_init(|| unsafe { __static_init_GeneralDoControls_47() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GeneralDoControls_47_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = GeneralDoControls_47.get_or_init(|| unsafe { __static_init_GeneralDoControls_47() });
    &mut (*(cell as *const GeneralDoControls_47_SyncCell<[DoInfoStruct; 21]> as *mut GeneralDoControls_47_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CivilianDoControls_48_SyncCell<T>(T);
impl<T> std::ops::Deref for CivilianDoControls_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CivilianDoControls_48_SyncCell<T> {}
unsafe impl<T> Send for CivilianDoControls_48_SyncCell<T> {}

unsafe fn __static_init_CivilianDoControls_48() -> CivilianDoControls_48_SyncCell<[DoInfoStruct; 21]> {
    CivilianDoControls_48_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: ((205) - (85)),
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: ((205) - (85)),
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: ((189) - (85)),
                Count: 10_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((199) - (85)),
                Count: 6_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 152,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 160,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 160,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 168,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 180,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static CivilianDoControls_48: std::sync::OnceLock<CivilianDoControls_48_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CivilianDoControls_48_get() -> &'static [DoInfoStruct; 21] {
    &CivilianDoControls_48.get_or_init(|| unsafe { __static_init_CivilianDoControls_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CivilianDoControls_48_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = CivilianDoControls_48.get_or_init(|| unsafe { __static_init_CivilianDoControls_48() });
    &mut (*(cell as *const CivilianDoControls_48_SyncCell<[DoInfoStruct; 21]> as *mut CivilianDoControls_48_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CivilianDoControlsVirtual_49_SyncCell<T>(T);
impl<T> std::ops::Deref for CivilianDoControlsVirtual_49_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CivilianDoControlsVirtual_49_SyncCell<T> {}
unsafe impl<T> Send for CivilianDoControlsVirtual_49_SyncCell<T> {}

unsafe fn __static_init_CivilianDoControlsVirtual_49() -> CivilianDoControlsVirtual_49_SyncCell<[DoInfoStruct; 21]> {
    CivilianDoControlsVirtual_49_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 205,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 205,
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 189,
                Count: 10_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 199,
                Count: 6_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 329,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 337,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 337,
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 345,
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 357,
                Count: 18_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static CivilianDoControlsVirtual_49: std::sync::OnceLock<CivilianDoControlsVirtual_49_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CivilianDoControlsVirtual_49_get() -> &'static [DoInfoStruct; 21] {
    &CivilianDoControlsVirtual_49.get_or_init(|| unsafe { __static_init_CivilianDoControlsVirtual_49() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CivilianDoControlsVirtual_49_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = CivilianDoControlsVirtual_49.get_or_init(|| unsafe { __static_init_CivilianDoControlsVirtual_49() });
    &mut (*(cell as *const CivilianDoControlsVirtual_49_SyncCell<[DoInfoStruct; 21]> as *mut CivilianDoControlsVirtual_49_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EinsteinDoControls_50_SyncCell<T>(T);
impl<T> std::ops::Deref for EinsteinDoControls_50_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EinsteinDoControls_50_SyncCell<T> {}
unsafe impl<T> Send for EinsteinDoControls_50_SyncCell<T> {}

unsafe fn __static_init_EinsteinDoControls_50() -> EinsteinDoControls_50_SyncCell<[DoInfoStruct; 21]> {
    EinsteinDoControls_50_SyncCell(unsafe { 
        [
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 56,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: ((205) - (92)),
                Count: 4_u8,
                Jump: 4_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 8,
                Count: 6_u8,
                Jump: 6_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 1_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 104,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 104,
                Count: 16_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((212) - (92)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((220) - (92)),
                Count: 8_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((228) - (92)),
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((228) - (92)),
                Count: 12_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: ((240) - (92)),
                Count: 17_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 1_u8,
                Jump: 0_u8,
            },
            DoInfoStruct {
                Frame: 0,
                Count: 0_u8,
                Jump: 0_u8,
            },
        ]
    
    })
}

/// The static, initialised exactly once.
pub static EinsteinDoControls_50: std::sync::OnceLock<EinsteinDoControls_50_SyncCell<[DoInfoStruct; 21]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EinsteinDoControls_50_get() -> &'static [DoInfoStruct; 21] {
    &EinsteinDoControls_50.get_or_init(|| unsafe { __static_init_EinsteinDoControls_50() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EinsteinDoControls_50_get_mut() -> &'static mut [DoInfoStruct; 21] {
    let cell = EinsteinDoControls_50.get_or_init(|| unsafe { __static_init_EinsteinDoControls_50() });
    &mut (*(cell as *const EinsteinDoControls_50_SyncCell<[DoInfoStruct; 21]> as *mut EinsteinDoControls_50_SyncCell<[DoInfoStruct; 21]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Dog_51_SyncCell<T>(T);
impl<T> std::ops::Deref for Dog_51_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Dog_51_SyncCell<T> {}
unsafe impl<T> Send for Dog_51_SyncCell<T> {}

unsafe fn __static_init_Dog_51() -> Dog_51_SyncCell<InfantryTypeClass> {
    Dog_51_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_DOG,
                416,
                c"DOG".as_ptr(),
                21,
                16,
                false,
                false,
                false,
                false,
                false,
                false,
                PipEnum_PIP_FULL,
                ((*DogDoControls_33_get_mut()).as_mut_ptr())
                    .cast_const(),
                ((*DogDoControls_33_get_mut()).as_mut_ptr())
                    .cast_const(),
                1,
                1,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Dog_51: std::sync::OnceLock<Dog_51_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Dog_51_get() -> &'static InfantryTypeClass {
    &Dog_51.get_or_init(|| unsafe { __static_init_Dog_51() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Dog_51_get_mut() -> &'static mut InfantryTypeClass {
    let cell = Dog_51.get_or_init(|| unsafe { __static_init_Dog_51() });
    &mut (*(cell as *const Dog_51_SyncCell<InfantryTypeClass> as *mut Dog_51_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E1_52_SyncCell<T>(T);
impl<T> std::ops::Deref for E1_52_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E1_52_SyncCell<T> {}
unsafe impl<T> Send for E1_52_SyncCell<T> {}

unsafe fn __static_init_E1_52() -> E1_52_SyncCell<InfantryTypeClass> {
    E1_52_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_E1,
                72,
                c"E1".as_ptr(),
                53,
                16,
                false,
                true,
                false,
                false,
                false,
                false,
                PipEnum_PIP_FULL,
                ((*E1DoControls_38_get_mut()).as_mut_ptr())
                    .cast_const(),
                ((*E1DoControlsVirtual_34_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                2,
                2,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static E1_52: std::sync::OnceLock<E1_52_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E1_52_get() -> &'static InfantryTypeClass {
    &E1_52.get_or_init(|| unsafe { __static_init_E1_52() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E1_52_get_mut() -> &'static mut InfantryTypeClass {
    let cell = E1_52.get_or_init(|| unsafe { __static_init_E1_52() });
    &mut (*(cell as *const E1_52_SyncCell<InfantryTypeClass> as *mut E1_52_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E2_53_SyncCell<T>(T);
impl<T> std::ops::Deref for E2_53_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E2_53_SyncCell<T> {}
unsafe impl<T> Send for E2_53_SyncCell<T> {}

unsafe fn __static_init_E2_53() -> E2_53_SyncCell<InfantryTypeClass> {
    E2_53_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_E2,
                73,
                c"E2".as_ptr(),
                53,
                16,
                false,
                true,
                false,
                false,
                false,
                false,
                PipEnum_PIP_FULL,
                ((*E2DoControls_39_get_mut()).as_mut_ptr())
                    .cast_const(),
                ((*E2DoControlsVirtual_35_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                14,
                6,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static E2_53: std::sync::OnceLock<E2_53_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E2_53_get() -> &'static InfantryTypeClass {
    &E2_53.get_or_init(|| unsafe { __static_init_E2_53() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E2_53_get_mut() -> &'static mut InfantryTypeClass {
    let cell = E2_53.get_or_init(|| unsafe { __static_init_E2_53() });
    &mut (*(cell as *const E2_53_SyncCell<InfantryTypeClass> as *mut E2_53_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E3_54_SyncCell<T>(T);
impl<T> std::ops::Deref for E3_54_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E3_54_SyncCell<T> {}
unsafe impl<T> Send for E3_54_SyncCell<T> {}

unsafe fn __static_init_E3_54() -> E3_54_SyncCell<InfantryTypeClass> {
    E3_54_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_E3,
                74,
                c"E3".as_ptr(),
                53,
                16,
                false,
                true,
                false,
                false,
                false,
                false,
                PipEnum_PIP_FULL,
                ((*E3DoControls_40_get_mut()).as_mut_ptr())
                    .cast_const(),
                ((*E3DoControlsVirtual_36_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                3,
                3,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static E3_54: std::sync::OnceLock<E3_54_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E3_54_get() -> &'static InfantryTypeClass {
    &E3_54.get_or_init(|| unsafe { __static_init_E3_54() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E3_54_get_mut() -> &'static mut InfantryTypeClass {
    let cell = E3_54.get_or_init(|| unsafe { __static_init_E3_54() });
    &mut (*(cell as *const E3_54_SyncCell<InfantryTypeClass> as *mut E3_54_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E4_55_SyncCell<T>(T);
impl<T> std::ops::Deref for E4_55_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E4_55_SyncCell<T> {}
unsafe impl<T> Send for E4_55_SyncCell<T> {}

unsafe fn __static_init_E4_55() -> E4_55_SyncCell<InfantryTypeClass> {
    E4_55_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_E4,
                75,
                c"E4".as_ptr(),
                53,
                16,
                false,
                true,
                false,
                false,
                false,
                false,
                PipEnum_PIP_FULL,
                ((*E4DoControls_41_get_mut()).as_mut_ptr())
                    .cast_const(),
                ((*E4DoControlsVirtual_37_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static E4_55: std::sync::OnceLock<E4_55_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E4_55_get() -> &'static InfantryTypeClass {
    &E4_55.get_or_init(|| unsafe { __static_init_E4_55() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E4_55_get_mut() -> &'static mut InfantryTypeClass {
    let cell = E4_55.get_or_init(|| unsafe { __static_init_E4_55() });
    &mut (*(cell as *const E4_55_SyncCell<InfantryTypeClass> as *mut E4_55_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E6_56_SyncCell<T>(T);
impl<T> std::ops::Deref for E6_56_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E6_56_SyncCell<T> {}
unsafe impl<T> Send for E6_56_SyncCell<T> {}

unsafe fn __static_init_E6_56() -> E6_56_SyncCell<InfantryTypeClass> {
    E6_56_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_RENOVATOR,
                288,
                c"E6".as_ptr(),
                53,
                16,
                false,
                false,
                false,
                false,
                false,
                false,
                PipEnum_PIP_ENGINEER,
                ((*E6DoControls_42_get_mut()).as_mut_ptr())
                    .cast_const(),
                ((*E6DoControls_42_get_mut()).as_mut_ptr())
                    .cast_const(),
                3,
                3,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static E6_56: std::sync::OnceLock<E6_56_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E6_56_get() -> &'static InfantryTypeClass {
    &E6_56.get_or_init(|| unsafe { __static_init_E6_56() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E6_56_get_mut() -> &'static mut InfantryTypeClass {
    let cell = E6_56.get_or_init(|| unsafe { __static_init_E6_56() });
    &mut (*(cell as *const E6_56_SyncCell<InfantryTypeClass> as *mut E6_56_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E8_57_SyncCell<T>(T);
impl<T> std::ops::Deref for E8_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E8_57_SyncCell<T> {}
unsafe impl<T> Send for E8_57_SyncCell<T> {}

unsafe fn __static_init_E8_57() -> E8_57_SyncCell<InfantryTypeClass> {
    E8_57_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_SPY,
                289,
                c"SPY".as_ptr(),
                53,
                16,
                false,
                false,
                false,
                false,
                false,
                false,
                PipEnum_PIP_ENGINEER,
                ((*SpyDoControls_44_get_mut()).as_mut_ptr())
                    .cast_const(),
                ((*SpyDoControls_44_get_mut()).as_mut_ptr())
                    .cast_const(),
                3,
                3,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static E8_57: std::sync::OnceLock<E8_57_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E8_57_get() -> &'static InfantryTypeClass {
    &E8_57.get_or_init(|| unsafe { __static_init_E8_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E8_57_get_mut() -> &'static mut InfantryTypeClass {
    let cell = E8_57.get_or_init(|| unsafe { __static_init_E8_57() });
    &mut (*(cell as *const E8_57_SyncCell<InfantryTypeClass> as *mut E8_57_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E9_58_SyncCell<T>(T);
impl<T> std::ops::Deref for E9_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E9_58_SyncCell<T> {}
unsafe impl<T> Send for E9_58_SyncCell<T> {}

unsafe fn __static_init_E9_58() -> E9_58_SyncCell<InfantryTypeClass> {
    E9_58_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_THIEF,
                363,
                c"THF".as_ptr(),
                53,
                16,
                false,
                false,
                false,
                false,
                false,
                false,
                PipEnum_PIP_ENGINEER,
                ((*E9DoControls_45_get_mut()).as_mut_ptr())
                    .cast_const(),
                ((*E9DoControls_45_get_mut()).as_mut_ptr())
                    .cast_const(),
                3,
                3,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static E9_58: std::sync::OnceLock<E9_58_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E9_58_get() -> &'static InfantryTypeClass {
    &E9_58.get_or_init(|| unsafe { __static_init_E9_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E9_58_get_mut() -> &'static mut InfantryTypeClass {
    let cell = E9_58.get_or_init(|| unsafe { __static_init_E9_58() });
    &mut (*(cell as *const E9_58_SyncCell<InfantryTypeClass> as *mut E9_58_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct E7_59_SyncCell<T>(T);
impl<T> std::ops::Deref for E7_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for E7_59_SyncCell<T> {}
unsafe impl<T> Send for E7_59_SyncCell<T> {}

unsafe fn __static_init_E7_59() -> E7_59_SyncCell<InfantryTypeClass> {
    E7_59_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_TANYA,
                407,
                c"E7".as_ptr(),
                53,
                16,
                false,
                true,
                false,
                false,
                false,
                false,
                PipEnum_PIP_COMMANDO,
                ((*E7DoControls_43_get_mut()).as_mut_ptr())
                    .cast_const(),
                ((*E7DoControls_43_get_mut()).as_mut_ptr())
                    .cast_const(),
                2,
                2,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static E7_59: std::sync::OnceLock<E7_59_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn E7_59_get() -> &'static InfantryTypeClass {
    &E7_59.get_or_init(|| unsafe { __static_init_E7_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn E7_59_get_mut() -> &'static mut InfantryTypeClass {
    let cell = E7_59.get_or_init(|| unsafe { __static_init_E7_59() });
    &mut (*(cell as *const E7_59_SyncCell<InfantryTypeClass> as *mut E7_59_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Medic_60_SyncCell<T>(T);
impl<T> std::ops::Deref for Medic_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Medic_60_SyncCell<T> {}
unsafe impl<T> Send for Medic_60_SyncCell<T> {}

unsafe fn __static_init_Medic_60() -> Medic_60_SyncCell<InfantryTypeClass> {
    Medic_60_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_MEDIC,
                404,
                c"MEDI".as_ptr(),
                53,
                16,
                false,
                true,
                false,
                false,
                false,
                false,
                PipEnum_PIP_ENGINEER,
                ((*MedicDoControls_46_get_mut()).as_mut_ptr())
                    .cast_const(),
                ((*MedicDoControls_46_get_mut()).as_mut_ptr())
                    .cast_const(),
                25,
                25,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Medic_60: std::sync::OnceLock<Medic_60_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Medic_60_get() -> &'static InfantryTypeClass {
    &Medic_60.get_or_init(|| unsafe { __static_init_Medic_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Medic_60_get_mut() -> &'static mut InfantryTypeClass {
    let cell = Medic_60.get_or_init(|| unsafe { __static_init_Medic_60() });
    &mut (*(cell as *const Medic_60_SyncCell<InfantryTypeClass> as *mut Medic_60_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct General_61_SyncCell<T>(T);
impl<T> std::ops::Deref for General_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for General_61_SyncCell<T> {}
unsafe impl<T> Send for General_61_SyncCell<T> {}

unsafe fn __static_init_General_61() -> General_61_SyncCell<InfantryTypeClass> {
    General_61_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_GENERAL,
                406,
                c"GNRL".as_ptr(),
                53,
                16,
                false,
                true,
                false,
                false,
                false,
                false,
                PipEnum_PIP_ENGINEER,
                ((*GeneralDoControls_47_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ((*GeneralDoControls_47_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                2,
                2,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static General_61: std::sync::OnceLock<General_61_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn General_61_get() -> &'static InfantryTypeClass {
    &General_61.get_or_init(|| unsafe { __static_init_General_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn General_61_get_mut() -> &'static mut InfantryTypeClass {
    let cell = General_61.get_or_init(|| unsafe { __static_init_General_61() });
    &mut (*(cell as *const General_61_SyncCell<InfantryTypeClass> as *mut General_61_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C1_62_SyncCell<T>(T);
impl<T> std::ops::Deref for C1_62_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C1_62_SyncCell<T> {}
unsafe impl<T> Send for C1_62_SyncCell<T> {}

unsafe fn __static_init_C1_62() -> C1_62_SyncCell<InfantryTypeClass> {
    C1_62_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C1,
                161,
                c"C1".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                false,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*CivilianDoControls_48_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ((*CivilianDoControlsVirtual_49_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static C1_62: std::sync::OnceLock<C1_62_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C1_62_get() -> &'static InfantryTypeClass {
    &C1_62.get_or_init(|| unsafe { __static_init_C1_62() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C1_62_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C1_62.get_or_init(|| unsafe { __static_init_C1_62() });
    &mut (*(cell as *const C1_62_SyncCell<InfantryTypeClass> as *mut C1_62_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C2_63_SyncCell<T>(T);
impl<T> std::ops::Deref for C2_63_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C2_63_SyncCell<T> {}
unsafe impl<T> Send for C2_63_SyncCell<T> {}

unsafe fn __static_init_C2_63() -> C2_63_SyncCell<InfantryTypeClass> {
    C2_63_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C2,
                162,
                c"C2".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*CivilianDoControls_48_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ((*CivilianDoControlsVirtual_49_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*RemapCiv2_7_get_mut()).as_ptr(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static C2_63: std::sync::OnceLock<C2_63_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C2_63_get() -> &'static InfantryTypeClass {
    &C2_63.get_or_init(|| unsafe { __static_init_C2_63() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C2_63_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C2_63.get_or_init(|| unsafe { __static_init_C2_63() });
    &mut (*(cell as *const C2_63_SyncCell<InfantryTypeClass> as *mut C2_63_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C3_64_SyncCell<T>(T);
impl<T> std::ops::Deref for C3_64_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C3_64_SyncCell<T> {}
unsafe impl<T> Send for C3_64_SyncCell<T> {}

unsafe fn __static_init_C3_64() -> C3_64_SyncCell<InfantryTypeClass> {
    C3_64_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C3,
                163,
                c"C3".as_ptr(),
                53,
                16,
                true,
                false,
                true,
                false,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*CivilianDoControls_48_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ((*CivilianDoControlsVirtual_49_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static C3_64: std::sync::OnceLock<C3_64_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C3_64_get() -> &'static InfantryTypeClass {
    &C3_64.get_or_init(|| unsafe { __static_init_C3_64() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C3_64_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C3_64.get_or_init(|| unsafe { __static_init_C3_64() });
    &mut (*(cell as *const C3_64_SyncCell<InfantryTypeClass> as *mut C3_64_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C4_65_SyncCell<T>(T);
impl<T> std::ops::Deref for C4_65_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C4_65_SyncCell<T> {}
unsafe impl<T> Send for C4_65_SyncCell<T> {}

unsafe fn __static_init_C4_65() -> C4_65_SyncCell<InfantryTypeClass> {
    C4_65_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C4,
                164,
                c"C4".as_ptr(),
                53,
                16,
                true,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*CivilianDoControls_48_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ((*CivilianDoControlsVirtual_49_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*RemapCiv4_8_get_mut()).as_ptr(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static C4_65: std::sync::OnceLock<C4_65_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C4_65_get() -> &'static InfantryTypeClass {
    &C4_65.get_or_init(|| unsafe { __static_init_C4_65() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C4_65_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C4_65.get_or_init(|| unsafe { __static_init_C4_65() });
    &mut (*(cell as *const C4_65_SyncCell<InfantryTypeClass> as *mut C4_65_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C5_66_SyncCell<T>(T);
impl<T> std::ops::Deref for C5_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C5_66_SyncCell<T> {}
unsafe impl<T> Send for C5_66_SyncCell<T> {}

unsafe fn __static_init_C5_66() -> C5_66_SyncCell<InfantryTypeClass> {
    C5_66_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C5,
                165,
                c"C5".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*CivilianDoControls_48_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ((*CivilianDoControlsVirtual_49_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*RemapCiv5_9_get_mut()).as_ptr(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static C5_66: std::sync::OnceLock<C5_66_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C5_66_get() -> &'static InfantryTypeClass {
    &C5_66.get_or_init(|| unsafe { __static_init_C5_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C5_66_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C5_66.get_or_init(|| unsafe { __static_init_C5_66() });
    &mut (*(cell as *const C5_66_SyncCell<InfantryTypeClass> as *mut C5_66_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C6_67_SyncCell<T>(T);
impl<T> std::ops::Deref for C6_67_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C6_67_SyncCell<T> {}
unsafe impl<T> Send for C6_67_SyncCell<T> {}

unsafe fn __static_init_C6_67() -> C6_67_SyncCell<InfantryTypeClass> {
    C6_67_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C6,
                166,
                c"C6".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*CivilianDoControls_48_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ((*CivilianDoControlsVirtual_49_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*RemapCiv6_10_get_mut()).as_ptr(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static C6_67: std::sync::OnceLock<C6_67_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C6_67_get() -> &'static InfantryTypeClass {
    &C6_67.get_or_init(|| unsafe { __static_init_C6_67() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C6_67_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C6_67.get_or_init(|| unsafe { __static_init_C6_67() });
    &mut (*(cell as *const C6_67_SyncCell<InfantryTypeClass> as *mut C6_67_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C7_68_SyncCell<T>(T);
impl<T> std::ops::Deref for C7_68_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C7_68_SyncCell<T> {}
unsafe impl<T> Send for C7_68_SyncCell<T> {}

unsafe fn __static_init_C7_68() -> C7_68_SyncCell<InfantryTypeClass> {
    C7_68_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C7,
                167,
                c"C7".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*CivilianDoControls_48_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ((*CivilianDoControlsVirtual_49_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*RemapCiv7_11_get_mut()).as_ptr(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static C7_68: std::sync::OnceLock<C7_68_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C7_68_get() -> &'static InfantryTypeClass {
    &C7_68.get_or_init(|| unsafe { __static_init_C7_68() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C7_68_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C7_68.get_or_init(|| unsafe { __static_init_C7_68() });
    &mut (*(cell as *const C7_68_SyncCell<InfantryTypeClass> as *mut C7_68_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C8_69_SyncCell<T>(T);
impl<T> std::ops::Deref for C8_69_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C8_69_SyncCell<T> {}
unsafe impl<T> Send for C8_69_SyncCell<T> {}

unsafe fn __static_init_C8_69() -> C8_69_SyncCell<InfantryTypeClass> {
    C8_69_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C8,
                168,
                c"C8".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*CivilianDoControls_48_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ((*CivilianDoControlsVirtual_49_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*RemapCiv8_12_get_mut()).as_ptr(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static C8_69: std::sync::OnceLock<C8_69_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C8_69_get() -> &'static InfantryTypeClass {
    &C8_69.get_or_init(|| unsafe { __static_init_C8_69() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C8_69_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C8_69.get_or_init(|| unsafe { __static_init_C8_69() });
    &mut (*(cell as *const C8_69_SyncCell<InfantryTypeClass> as *mut C8_69_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C9_70_SyncCell<T>(T);
impl<T> std::ops::Deref for C9_70_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C9_70_SyncCell<T> {}
unsafe impl<T> Send for C9_70_SyncCell<T> {}

unsafe fn __static_init_C9_70() -> C9_70_SyncCell<InfantryTypeClass> {
    C9_70_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C9,
                169,
                c"C9".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_CIVILIAN,
                ((*CivilianDoControls_48_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ((*CivilianDoControlsVirtual_49_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*RemapCiv9_13_get_mut()).as_ptr(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static C9_70: std::sync::OnceLock<C9_70_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C9_70_get() -> &'static InfantryTypeClass {
    &C9_70.get_or_init(|| unsafe { __static_init_C9_70() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C9_70_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C9_70.get_or_init(|| unsafe { __static_init_C9_70() });
    &mut (*(cell as *const C9_70_SyncCell<InfantryTypeClass> as *mut C9_70_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct C10_71_SyncCell<T>(T);
impl<T> std::ops::Deref for C10_71_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for C10_71_SyncCell<T> {}
unsafe impl<T> Send for C10_71_SyncCell<T> {}

unsafe fn __static_init_C10_71() -> C10_71_SyncCell<InfantryTypeClass> {
    C10_71_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_C10,
                300,
                c"C10".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                true,
                true,
                false,
                PipEnum_PIP_ENGINEER,
                ((*CivilianDoControls_48_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ((*CivilianDoControlsVirtual_49_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                (*RemapCiv10_14_get_mut()).as_ptr(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static C10_71: std::sync::OnceLock<C10_71_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn C10_71_get() -> &'static InfantryTypeClass {
    &C10_71.get_or_init(|| unsafe { __static_init_C10_71() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn C10_71_get_mut() -> &'static mut InfantryTypeClass {
    let cell = C10_71.get_or_init(|| unsafe { __static_init_C10_71() });
    &mut (*(cell as *const C10_71_SyncCell<InfantryTypeClass> as *mut C10_71_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Einstein_72_SyncCell<T>(T);
impl<T> std::ops::Deref for Einstein_72_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Einstein_72_SyncCell<T> {}
unsafe impl<T> Send for Einstein_72_SyncCell<T> {}

unsafe fn __static_init_Einstein_72() -> Einstein_72_SyncCell<InfantryTypeClass> {
    Einstein_72_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_EINSTEIN,
                170,
                c"EINSTEIN".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                false,
                true,
                false,
                PipEnum_PIP_ENGINEER,
                ((*EinsteinDoControls_50_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ((*EinsteinDoControls_50_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                0,
                0,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Einstein_72: std::sync::OnceLock<Einstein_72_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Einstein_72_get() -> &'static InfantryTypeClass {
    &Einstein_72.get_or_init(|| unsafe { __static_init_Einstein_72() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Einstein_72_get_mut() -> &'static mut InfantryTypeClass {
    let cell = Einstein_72.get_or_init(|| unsafe { __static_init_Einstein_72() });
    &mut (*(cell as *const Einstein_72_SyncCell<InfantryTypeClass> as *mut Einstein_72_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Delphi_73_SyncCell<T>(T);
impl<T> std::ops::Deref for Delphi_73_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Delphi_73_SyncCell<T> {}
unsafe impl<T> Send for Delphi_73_SyncCell<T> {}

unsafe fn __static_init_Delphi_73() -> Delphi_73_SyncCell<InfantryTypeClass> {
    Delphi_73_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_DELPHI,
                308,
                c"DELPHI".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                false,
                true,
                false,
                PipEnum_PIP_ENGINEER,
                ((*CivilianDoControls_48_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ((*CivilianDoControlsVirtual_49_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static Delphi_73: std::sync::OnceLock<Delphi_73_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Delphi_73_get() -> &'static InfantryTypeClass {
    &Delphi_73.get_or_init(|| unsafe { __static_init_Delphi_73() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Delphi_73_get_mut() -> &'static mut InfantryTypeClass {
    let cell = Delphi_73.get_or_init(|| unsafe { __static_init_Delphi_73() });
    &mut (*(cell as *const Delphi_73_SyncCell<InfantryTypeClass> as *mut Delphi_73_SyncCell<InfantryTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DrChan_74_SyncCell<T>(T);
impl<T> std::ops::Deref for DrChan_74_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DrChan_74_SyncCell<T> {}
unsafe impl<T> Send for DrChan_74_SyncCell<T> {}

unsafe fn __static_init_DrChan_74() -> DrChan_74_SyncCell<InfantryTypeClass> {
    DrChan_74_SyncCell(unsafe { 
        {
            let mut __v: InfantryTypeClass = std::mem::zeroed();
            InfantryTypeClass::construct(
                &raw mut __v,
                InfantryType_INFANTRY_CHAN,
                323,
                c"CHAN".as_ptr(),
                53,
                16,
                false,
                false,
                true,
                false,
                true,
                false,
                PipEnum_PIP_ENGINEER,
                ((*EinsteinDoControls_50_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                ((*EinsteinDoControls_50_get_mut())
                    .as_mut_ptr())
                .cast_const(),
                2,
                0,
                std::ptr::null(),
                0,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static DrChan_74: std::sync::OnceLock<DrChan_74_SyncCell<InfantryTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DrChan_74_get() -> &'static InfantryTypeClass {
    &DrChan_74.get_or_init(|| unsafe { __static_init_DrChan_74() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DrChan_74_get_mut() -> &'static mut InfantryTypeClass {
    let cell = DrChan_74.get_or_init(|| unsafe { __static_init_DrChan_74() });
    &mut (*(cell as *const DrChan_74_SyncCell<InfantryTypeClass> as *mut DrChan_74_SyncCell<InfantryTypeClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _list_75_SyncCell<T>(T);
impl<T> std::ops::Deref for _list_75_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _list_75_SyncCell<T> {}
unsafe impl<T> Send for _list_75_SyncCell<T> {}

unsafe fn __static_init__list_75() -> _list_75_SyncCell<[i16; 2]> {
    _list_75_SyncCell(unsafe {  [0_i16, 32767_i16] 
    })
}

/// The static, initialised exactly once.
pub static _list_75: std::sync::OnceLock<_list_75_SyncCell<[i16; 2]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _list_75_get() -> &'static [i16; 2] {
    &_list_75.get_or_init(|| unsafe { __static_init__list_75() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _list_75_get_mut() -> &'static mut [i16; 2] {
    let cell = _list_75.get_or_init(|| unsafe { __static_init__list_75() });
    &mut (*(cell as *const _list_75_SyncCell<[i16; 2]> as *mut _list_75_SyncCell<[i16; 2]>)).0
}

impl InfantryClass {
pub unsafe fn construct(this: *mut Self, mut type_: InfantryType, mut house: HousesType) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).House).write(house);
        let mut index: i32 = (*IdataCreateCalls_20_get_mut());
        if ((index) < (32)) {
            (*IdataCreateType_21_get_mut())
                [(index) as usize] = (type_ as i32);
            (*IdataCreateHouse_22_get_mut())
                [(index) as usize] = (house as i32);
        }
        (*IdataCreateCalls_20_get_mut()).postfix_inc();
    }
pub unsafe fn Unlimbo(this: *mut Self, mut pos: u32, mut dir: DirType) -> bool {
        let mut index: i32 = (*IdataUnlimboCalls_23_get_mut());
        if ((index) < (32)) {
            (*IdataUnlimboType_24_get_mut())
                [(index) as usize] = ((*this).Type as i32);
            (*IdataUnlimboCoord_25_get_mut())
                [(index) as usize] = (pos as u32);
            (*IdataUnlimboDir_26_get_mut())
                [(index) as usize] = (dir as i32);
        }
        (*IdataUnlimboCalls_23_get_mut()).postfix_inc();
        return (true);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InfantryTypes_19_SyncCell<T>(T);
impl<T> std::ops::Deref for InfantryTypes_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InfantryTypes_19_SyncCell<T> {}
unsafe impl<T> Send for InfantryTypes_19_SyncCell<T> {}

unsafe fn __static_init_InfantryTypes_19() -> InfantryTypes_19_SyncCell<TFixedIHeapClass> {
    InfantryTypes_19_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static InfantryTypes_19: std::sync::OnceLock<InfantryTypes_19_SyncCell<TFixedIHeapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InfantryTypes_19_get() -> &'static TFixedIHeapClass {
    &InfantryTypes_19.get_or_init(|| unsafe { __static_init_InfantryTypes_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InfantryTypes_19_get_mut() -> &'static mut TFixedIHeapClass {
    let cell = InfantryTypes_19.get_or_init(|| unsafe { __static_init_InfantryTypes_19() });
    &mut (*(cell as *const InfantryTypes_19_SyncCell<TFixedIHeapClass> as *mut InfantryTypes_19_SyncCell<TFixedIHeapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv2_7_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv2_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RemapCiv2_7_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv2_7_SyncCell<T> {}

unsafe fn __static_init_RemapCiv2_7() -> RemapCiv2_7_SyncCell<[u8; 256]> {
    RemapCiv2_7_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static RemapCiv2_7: std::sync::OnceLock<RemapCiv2_7_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv2_7_get() -> &'static [u8; 256] {
    &RemapCiv2_7.get_or_init(|| unsafe { __static_init_RemapCiv2_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv2_7_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv2_7.get_or_init(|| unsafe { __static_init_RemapCiv2_7() });
    &mut (*(cell as *const RemapCiv2_7_SyncCell<[u8; 256]> as *mut RemapCiv2_7_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv4_8_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv4_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RemapCiv4_8_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv4_8_SyncCell<T> {}

unsafe fn __static_init_RemapCiv4_8() -> RemapCiv4_8_SyncCell<[u8; 256]> {
    RemapCiv4_8_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static RemapCiv4_8: std::sync::OnceLock<RemapCiv4_8_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv4_8_get() -> &'static [u8; 256] {
    &RemapCiv4_8.get_or_init(|| unsafe { __static_init_RemapCiv4_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv4_8_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv4_8.get_or_init(|| unsafe { __static_init_RemapCiv4_8() });
    &mut (*(cell as *const RemapCiv4_8_SyncCell<[u8; 256]> as *mut RemapCiv4_8_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv5_9_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv5_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RemapCiv5_9_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv5_9_SyncCell<T> {}

unsafe fn __static_init_RemapCiv5_9() -> RemapCiv5_9_SyncCell<[u8; 256]> {
    RemapCiv5_9_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static RemapCiv5_9: std::sync::OnceLock<RemapCiv5_9_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv5_9_get() -> &'static [u8; 256] {
    &RemapCiv5_9.get_or_init(|| unsafe { __static_init_RemapCiv5_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv5_9_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv5_9.get_or_init(|| unsafe { __static_init_RemapCiv5_9() });
    &mut (*(cell as *const RemapCiv5_9_SyncCell<[u8; 256]> as *mut RemapCiv5_9_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv6_10_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv6_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RemapCiv6_10_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv6_10_SyncCell<T> {}

unsafe fn __static_init_RemapCiv6_10() -> RemapCiv6_10_SyncCell<[u8; 256]> {
    RemapCiv6_10_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static RemapCiv6_10: std::sync::OnceLock<RemapCiv6_10_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv6_10_get() -> &'static [u8; 256] {
    &RemapCiv6_10.get_or_init(|| unsafe { __static_init_RemapCiv6_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv6_10_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv6_10.get_or_init(|| unsafe { __static_init_RemapCiv6_10() });
    &mut (*(cell as *const RemapCiv6_10_SyncCell<[u8; 256]> as *mut RemapCiv6_10_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv7_11_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv7_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RemapCiv7_11_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv7_11_SyncCell<T> {}

unsafe fn __static_init_RemapCiv7_11() -> RemapCiv7_11_SyncCell<[u8; 256]> {
    RemapCiv7_11_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static RemapCiv7_11: std::sync::OnceLock<RemapCiv7_11_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv7_11_get() -> &'static [u8; 256] {
    &RemapCiv7_11.get_or_init(|| unsafe { __static_init_RemapCiv7_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv7_11_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv7_11.get_or_init(|| unsafe { __static_init_RemapCiv7_11() });
    &mut (*(cell as *const RemapCiv7_11_SyncCell<[u8; 256]> as *mut RemapCiv7_11_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv8_12_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv8_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RemapCiv8_12_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv8_12_SyncCell<T> {}

unsafe fn __static_init_RemapCiv8_12() -> RemapCiv8_12_SyncCell<[u8; 256]> {
    RemapCiv8_12_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static RemapCiv8_12: std::sync::OnceLock<RemapCiv8_12_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv8_12_get() -> &'static [u8; 256] {
    &RemapCiv8_12.get_or_init(|| unsafe { __static_init_RemapCiv8_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv8_12_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv8_12.get_or_init(|| unsafe { __static_init_RemapCiv8_12() });
    &mut (*(cell as *const RemapCiv8_12_SyncCell<[u8; 256]> as *mut RemapCiv8_12_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv9_13_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv9_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RemapCiv9_13_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv9_13_SyncCell<T> {}

unsafe fn __static_init_RemapCiv9_13() -> RemapCiv9_13_SyncCell<[u8; 256]> {
    RemapCiv9_13_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static RemapCiv9_13: std::sync::OnceLock<RemapCiv9_13_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv9_13_get() -> &'static [u8; 256] {
    &RemapCiv9_13.get_or_init(|| unsafe { __static_init_RemapCiv9_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv9_13_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv9_13.get_or_init(|| unsafe { __static_init_RemapCiv9_13() });
    &mut (*(cell as *const RemapCiv9_13_SyncCell<[u8; 256]> as *mut RemapCiv9_13_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RemapCiv10_14_SyncCell<T>(T);
impl<T> std::ops::Deref for RemapCiv10_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RemapCiv10_14_SyncCell<T> {}
unsafe impl<T> Send for RemapCiv10_14_SyncCell<T> {}

unsafe fn __static_init_RemapCiv10_14() -> RemapCiv10_14_SyncCell<[u8; 256]> {
    RemapCiv10_14_SyncCell(unsafe {  [0_u8; 256] 
    })
}

/// The static, initialised exactly once.
pub static RemapCiv10_14: std::sync::OnceLock<RemapCiv10_14_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv10_14_get() -> &'static [u8; 256] {
    &RemapCiv10_14.get_or_init(|| unsafe { __static_init_RemapCiv10_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RemapCiv10_14_get_mut() -> &'static mut [u8; 256] {
    let cell = RemapCiv10_14.get_or_init(|| unsafe { __static_init_RemapCiv10_14() });
    &mut (*(cell as *const RemapCiv10_14_SyncCell<[u8; 256]> as *mut RemapCiv10_14_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_15_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_15_SyncCell<T> {}
unsafe impl<T> Send for Map_15_SyncCell<T> {}

unsafe fn __static_init_Map_15() -> Map_15_SyncCell<MapClass> {
    Map_15_SyncCell(unsafe {  <MapClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Map_15: std::sync::OnceLock<Map_15_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_15_get() -> &'static MapClass {
    &Map_15.get_or_init(|| unsafe { __static_init_Map_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_15_get_mut() -> &'static mut MapClass {
    let cell = Map_15.get_or_init(|| unsafe { __static_init_Map_15() });
    &mut (*(cell as *const Map_15_SyncCell<MapClass> as *mut Map_15_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Debug_Map_16_SyncCell<T>(T);
impl<T> std::ops::Deref for Debug_Map_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Debug_Map_16_SyncCell<T> {}
unsafe impl<T> Send for Debug_Map_16_SyncCell<T> {}

unsafe fn __static_init_Debug_Map_16() -> Debug_Map_16_SyncCell<bool> {
    Debug_Map_16_SyncCell(unsafe {  false 
    })
}

/// The static, initialised exactly once.
pub static Debug_Map_16: std::sync::OnceLock<Debug_Map_16_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_16_get() -> &'static bool {
    &Debug_Map_16.get_or_init(|| unsafe { __static_init_Debug_Map_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Debug_Map_16_get_mut() -> &'static mut bool {
    let cell = Debug_Map_16.get_or_init(|| unsafe { __static_init_Debug_Map_16() });
    &mut (*(cell as *const Debug_Map_16_SyncCell<bool> as *mut Debug_Map_16_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Rule_17_SyncCell<T>(T);
impl<T> std::ops::Deref for Rule_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Rule_17_SyncCell<T> {}
unsafe impl<T> Send for Rule_17_SyncCell<T> {}

unsafe fn __static_init_Rule_17() -> Rule_17_SyncCell<RulesClassStub> {
    Rule_17_SyncCell(unsafe {  RulesClassStub { IsNamed: false } 
    })
}

/// The static, initialised exactly once.
pub static Rule_17: std::sync::OnceLock<Rule_17_SyncCell<RulesClassStub>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Rule_17_get() -> &'static RulesClassStub {
    &Rule_17.get_or_init(|| unsafe { __static_init_Rule_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Rule_17_get_mut() -> &'static mut RulesClassStub {
    let cell = Rule_17.get_or_init(|| unsafe { __static_init_Rule_17() });
    &mut (*(cell as *const Rule_17_SyncCell<RulesClassStub> as *mut Rule_17_SyncCell<RulesClassStub>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataCreateCalls_20_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataCreateCalls_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataCreateCalls_20_SyncCell<T> {}
unsafe impl<T> Send for IdataCreateCalls_20_SyncCell<T> {}

unsafe fn __static_init_IdataCreateCalls_20() -> IdataCreateCalls_20_SyncCell<i32> {
    IdataCreateCalls_20_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static IdataCreateCalls_20: std::sync::OnceLock<IdataCreateCalls_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataCreateCalls_20_get() -> &'static i32 {
    &IdataCreateCalls_20.get_or_init(|| unsafe { __static_init_IdataCreateCalls_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataCreateCalls_20_get_mut() -> &'static mut i32 {
    let cell = IdataCreateCalls_20.get_or_init(|| unsafe { __static_init_IdataCreateCalls_20() });
    &mut (*(cell as *const IdataCreateCalls_20_SyncCell<i32> as *mut IdataCreateCalls_20_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataCreateType_21_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataCreateType_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataCreateType_21_SyncCell<T> {}
unsafe impl<T> Send for IdataCreateType_21_SyncCell<T> {}

unsafe fn __static_init_IdataCreateType_21() -> IdataCreateType_21_SyncCell<[i32; 32]> {
    IdataCreateType_21_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static IdataCreateType_21: std::sync::OnceLock<IdataCreateType_21_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataCreateType_21_get() -> &'static [i32; 32] {
    &IdataCreateType_21.get_or_init(|| unsafe { __static_init_IdataCreateType_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataCreateType_21_get_mut() -> &'static mut [i32; 32] {
    let cell = IdataCreateType_21.get_or_init(|| unsafe { __static_init_IdataCreateType_21() });
    &mut (*(cell as *const IdataCreateType_21_SyncCell<[i32; 32]> as *mut IdataCreateType_21_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataCreateHouse_22_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataCreateHouse_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataCreateHouse_22_SyncCell<T> {}
unsafe impl<T> Send for IdataCreateHouse_22_SyncCell<T> {}

unsafe fn __static_init_IdataCreateHouse_22() -> IdataCreateHouse_22_SyncCell<[i32; 32]> {
    IdataCreateHouse_22_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static IdataCreateHouse_22: std::sync::OnceLock<IdataCreateHouse_22_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataCreateHouse_22_get() -> &'static [i32; 32] {
    &IdataCreateHouse_22.get_or_init(|| unsafe { __static_init_IdataCreateHouse_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataCreateHouse_22_get_mut() -> &'static mut [i32; 32] {
    let cell = IdataCreateHouse_22.get_or_init(|| unsafe { __static_init_IdataCreateHouse_22() });
    &mut (*(cell as *const IdataCreateHouse_22_SyncCell<[i32; 32]> as *mut IdataCreateHouse_22_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataUnlimboCalls_23_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataUnlimboCalls_23_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataUnlimboCalls_23_SyncCell<T> {}
unsafe impl<T> Send for IdataUnlimboCalls_23_SyncCell<T> {}

unsafe fn __static_init_IdataUnlimboCalls_23() -> IdataUnlimboCalls_23_SyncCell<i32> {
    IdataUnlimboCalls_23_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static IdataUnlimboCalls_23: std::sync::OnceLock<IdataUnlimboCalls_23_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboCalls_23_get() -> &'static i32 {
    &IdataUnlimboCalls_23.get_or_init(|| unsafe { __static_init_IdataUnlimboCalls_23() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboCalls_23_get_mut() -> &'static mut i32 {
    let cell = IdataUnlimboCalls_23.get_or_init(|| unsafe { __static_init_IdataUnlimboCalls_23() });
    &mut (*(cell as *const IdataUnlimboCalls_23_SyncCell<i32> as *mut IdataUnlimboCalls_23_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataUnlimboType_24_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataUnlimboType_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataUnlimboType_24_SyncCell<T> {}
unsafe impl<T> Send for IdataUnlimboType_24_SyncCell<T> {}

unsafe fn __static_init_IdataUnlimboType_24() -> IdataUnlimboType_24_SyncCell<[i32; 32]> {
    IdataUnlimboType_24_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static IdataUnlimboType_24: std::sync::OnceLock<IdataUnlimboType_24_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboType_24_get() -> &'static [i32; 32] {
    &IdataUnlimboType_24.get_or_init(|| unsafe { __static_init_IdataUnlimboType_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboType_24_get_mut() -> &'static mut [i32; 32] {
    let cell = IdataUnlimboType_24.get_or_init(|| unsafe { __static_init_IdataUnlimboType_24() });
    &mut (*(cell as *const IdataUnlimboType_24_SyncCell<[i32; 32]> as *mut IdataUnlimboType_24_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataUnlimboCoord_25_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataUnlimboCoord_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataUnlimboCoord_25_SyncCell<T> {}
unsafe impl<T> Send for IdataUnlimboCoord_25_SyncCell<T> {}

unsafe fn __static_init_IdataUnlimboCoord_25() -> IdataUnlimboCoord_25_SyncCell<[u32; 32]> {
    IdataUnlimboCoord_25_SyncCell(unsafe {  [0_u32; 32] 
    })
}

/// The static, initialised exactly once.
pub static IdataUnlimboCoord_25: std::sync::OnceLock<IdataUnlimboCoord_25_SyncCell<[u32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboCoord_25_get() -> &'static [u32; 32] {
    &IdataUnlimboCoord_25.get_or_init(|| unsafe { __static_init_IdataUnlimboCoord_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboCoord_25_get_mut() -> &'static mut [u32; 32] {
    let cell = IdataUnlimboCoord_25.get_or_init(|| unsafe { __static_init_IdataUnlimboCoord_25() });
    &mut (*(cell as *const IdataUnlimboCoord_25_SyncCell<[u32; 32]> as *mut IdataUnlimboCoord_25_SyncCell<[u32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataUnlimboDir_26_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataUnlimboDir_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataUnlimboDir_26_SyncCell<T> {}
unsafe impl<T> Send for IdataUnlimboDir_26_SyncCell<T> {}

unsafe fn __static_init_IdataUnlimboDir_26() -> IdataUnlimboDir_26_SyncCell<[i32; 32]> {
    IdataUnlimboDir_26_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static IdataUnlimboDir_26: std::sync::OnceLock<IdataUnlimboDir_26_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboDir_26_get() -> &'static [i32; 32] {
    &IdataUnlimboDir_26.get_or_init(|| unsafe { __static_init_IdataUnlimboDir_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataUnlimboDir_26_get_mut() -> &'static mut [i32; 32] {
    let cell = IdataUnlimboDir_26.get_or_init(|| unsafe { __static_init_IdataUnlimboDir_26() });
    &mut (*(cell as *const IdataUnlimboDir_26_SyncCell<[i32; 32]> as *mut IdataUnlimboDir_26_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataDeleteCalls_27_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataDeleteCalls_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataDeleteCalls_27_SyncCell<T> {}
unsafe impl<T> Send for IdataDeleteCalls_27_SyncCell<T> {}

unsafe fn __static_init_IdataDeleteCalls_27() -> IdataDeleteCalls_27_SyncCell<i32> {
    IdataDeleteCalls_27_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static IdataDeleteCalls_27: std::sync::OnceLock<IdataDeleteCalls_27_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataDeleteCalls_27_get() -> &'static i32 {
    &IdataDeleteCalls_27.get_or_init(|| unsafe { __static_init_IdataDeleteCalls_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataDeleteCalls_27_get_mut() -> &'static mut i32 {
    let cell = IdataDeleteCalls_27.get_or_init(|| unsafe { __static_init_IdataDeleteCalls_27() });
    &mut (*(cell as *const IdataDeleteCalls_27_SyncCell<i32> as *mut IdataDeleteCalls_27_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataIniCalls_28_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataIniCalls_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataIniCalls_28_SyncCell<T> {}
unsafe impl<T> Send for IdataIniCalls_28_SyncCell<T> {}

unsafe fn __static_init_IdataIniCalls_28() -> IdataIniCalls_28_SyncCell<i32> {
    IdataIniCalls_28_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static IdataIniCalls_28: std::sync::OnceLock<IdataIniCalls_28_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataIniCalls_28_get() -> &'static i32 {
    &IdataIniCalls_28.get_or_init(|| unsafe { __static_init_IdataIniCalls_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataIniCalls_28_get_mut() -> &'static mut i32 {
    let cell = IdataIniCalls_28.get_or_init(|| unsafe { __static_init_IdataIniCalls_28() });
    &mut (*(cell as *const IdataIniCalls_28_SyncCell<i32> as *mut IdataIniCalls_28_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataIniSection_29_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataIniSection_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataIniSection_29_SyncCell<T> {}
unsafe impl<T> Send for IdataIniSection_29_SyncCell<T> {}

unsafe fn __static_init_IdataIniSection_29() -> IdataIniSection_29_SyncCell<[[c_char; 32]; 8]> {
    IdataIniSection_29_SyncCell(unsafe {  [[(0 as c_char); 32]; 8] 
    })
}

/// The static, initialised exactly once.
pub static IdataIniSection_29: std::sync::OnceLock<IdataIniSection_29_SyncCell<[[c_char; 32]; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataIniSection_29_get() -> &'static [[c_char; 32]; 8] {
    &IdataIniSection_29.get_or_init(|| unsafe { __static_init_IdataIniSection_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataIniSection_29_get_mut() -> &'static mut [[c_char; 32]; 8] {
    let cell = IdataIniSection_29.get_or_init(|| unsafe { __static_init_IdataIniSection_29() });
    &mut (*(cell as *const IdataIniSection_29_SyncCell<[[c_char; 32]; 8]> as *mut IdataIniSection_29_SyncCell<[[c_char; 32]; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataIniEntry_30_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataIniEntry_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataIniEntry_30_SyncCell<T> {}
unsafe impl<T> Send for IdataIniEntry_30_SyncCell<T> {}

unsafe fn __static_init_IdataIniEntry_30() -> IdataIniEntry_30_SyncCell<[[c_char; 32]; 8]> {
    IdataIniEntry_30_SyncCell(unsafe {  [[(0 as c_char); 32]; 8] 
    })
}

/// The static, initialised exactly once.
pub static IdataIniEntry_30: std::sync::OnceLock<IdataIniEntry_30_SyncCell<[[c_char; 32]; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataIniEntry_30_get() -> &'static [[c_char; 32]; 8] {
    &IdataIniEntry_30.get_or_init(|| unsafe { __static_init_IdataIniEntry_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataIniEntry_30_get_mut() -> &'static mut [[c_char; 32]; 8] {
    let cell = IdataIniEntry_30.get_or_init(|| unsafe { __static_init_IdataIniEntry_30() });
    &mut (*(cell as *const IdataIniEntry_30_SyncCell<[[c_char; 32]; 8]> as *mut IdataIniEntry_30_SyncCell<[[c_char; 32]; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct IdataIniDefault_31_SyncCell<T>(T);
impl<T> std::ops::Deref for IdataIniDefault_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for IdataIniDefault_31_SyncCell<T> {}
unsafe impl<T> Send for IdataIniDefault_31_SyncCell<T> {}

unsafe fn __static_init_IdataIniDefault_31() -> IdataIniDefault_31_SyncCell<[i32; 8]> {
    IdataIniDefault_31_SyncCell(unsafe {  [0_i32; 8] 
    })
}

/// The static, initialised exactly once.
pub static IdataIniDefault_31: std::sync::OnceLock<IdataIniDefault_31_SyncCell<[i32; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn IdataIniDefault_31_get() -> &'static [i32; 8] {
    &IdataIniDefault_31.get_or_init(|| unsafe { __static_init_IdataIniDefault_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn IdataIniDefault_31_get_mut() -> &'static mut [i32; 8] {
    let cell = IdataIniDefault_31.get_or_init(|| unsafe { __static_init_IdataIniDefault_31() });
    &mut (*(cell as *const IdataIniDefault_31_SyncCell<[i32; 8]> as *mut IdataIniDefault_31_SyncCell<[i32; 8]>)).0
}

impl CCINIClass {
    pub unsafe fn Get_Bool(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: bool,
    ) -> bool {
        let mut index: i32 = (*IdataIniCalls_28_get_mut());
        if ((index) < (8)) {
            (unsafe {
                cnc_strncpy(
                    (*IdataIniSection_29_get_mut())
                        [(index) as usize]
                        .as_mut_ptr(),
                    if !(section).is_null() {
                        section
                    } else {
                        c"".as_ptr()
                    },
                    31_usize,
                )
            });
            (*IdataIniSection_29_get_mut())
                [(index) as usize][(31) as usize] = ('\0' as c_char);
            (unsafe {
                cnc_strncpy(
                    (*IdataIniEntry_30_get_mut())
                        [(index) as usize]
                        .as_mut_ptr(),
                    if !(entry).is_null() {
                        entry
                    } else {
                        c"".as_ptr()
                    },
                    31_usize,
                )
            });
            (*IdataIniEntry_30_get_mut())[(index) as usize]
                [(31) as usize] = ('\0' as c_char);
            (*IdataIniDefault_31_get_mut())
                [(index) as usize] = if defvalue { 1 } else { 0 };
        }
        (*IdataIniCalls_28_get_mut()).postfix_inc();
        return (defvalue);
    }
}
pub unsafe fn stricmp_76(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
#[derive(Clone, Copy, Default)]
pub struct Rect;
#[derive(Clone, Copy, Default)]
pub struct WeaponTypeClass;
pub unsafe fn __cpp2rust_init_globals() {
    *DogDoControls_33_get();
    *E1DoControlsVirtual_34_get();
    *E2DoControlsVirtual_35_get();
    *E3DoControlsVirtual_36_get();
    *E4DoControlsVirtual_37_get();
    *E1DoControls_38_get();
    *E2DoControls_39_get();
    *E3DoControls_40_get();
    *E4DoControls_41_get();
    *E6DoControls_42_get();
    *E7DoControls_43_get();
    *SpyDoControls_44_get();
    *E9DoControls_45_get();
    *MedicDoControls_46_get();
    *GeneralDoControls_47_get();
    *CivilianDoControls_48_get();
    *CivilianDoControlsVirtual_49_get();
    *EinsteinDoControls_50_get();
    *Dog_51_get();
    *E1_52_get();
    *E2_53_get();
    *E3_54_get();
    *E4_55_get();
    *E6_56_get();
    *E8_57_get();
    *E9_58_get();
    *E7_59_get();
    *Medic_60_get();
    *General_61_get();
    *C1_62_get();
    *C2_63_get();
    *C3_64_get();
    *C4_65_get();
    *C5_66_get();
    *C6_67_get();
    *C7_68_get();
    *C8_69_get();
    *C9_70_get();
    *C10_71_get();
    *Einstein_72_get();
    *Delphi_73_get();
    *DrChan_74_get();
    *InfantryTypes_19_get();
    *RemapCiv2_7_get();
    *RemapCiv4_8_get();
    *RemapCiv5_9_get();
    *RemapCiv6_10_get();
    *RemapCiv7_11_get();
    *RemapCiv8_12_get();
    *RemapCiv9_13_get();
    *RemapCiv10_14_get();
    *Map_15_get();
    *Debug_Map_16_get();
    *Rule_17_get();
    *IdataCreateCalls_20_get();
    *IdataCreateType_21_get();
    *IdataCreateHouse_22_get();
    *IdataUnlimboCalls_23_get();
    *IdataUnlimboType_24_get();
    *IdataUnlimboCoord_25_get();
    *IdataUnlimboDir_26_get();
    *IdataDeleteCalls_27_get();
    *IdataIniCalls_28_get();
    *IdataIniSection_29_get();
    *IdataIniEntry_30_get();
    *IdataIniDefault_31_get();
}
