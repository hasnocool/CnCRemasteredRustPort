use std::ffi::{c_char, c_void};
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
pub unsafe fn operator_inc_0(n: *mut UnitType) -> UnitType {
    (*n) = ((((*n) as i32) + (1)) as UnitType);
    return (*n);
}
pub unsafe fn operator_post_inc_1(n: *mut UnitType, mut _a1: i32) -> UnitType {
    let mut old: UnitType = (*n);
    (*n) = ((((*n) as i32) + (1)) as UnitType);
    return old;
}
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
pub type anon_2 = u32;
pub const anon_2_STRUCTF_NONE: anon_2 = 0;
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
pub unsafe fn Cell_Coord_3(mut cell: i16) -> u32 {
    let mut x: u32 = ((cell as u32) & (127_u32));
    let mut y: u32 = (((cell as u32) >> (7)) & (127_u32));
    return (((((y) << (8)) | (128_u32)) << (16)) | (((x) << (8)) | (128_u32)));
}
pub unsafe fn Random_Pick_4(mut a: DirType, mut b: DirType) -> DirType {
    return ((((a as i32) + (b as i32)) / (2)) as DirType);
}
pub unsafe fn Dir_To_32_6(mut facing: DirType) -> i32 {
    return ((*Facing32_5_get_mut())[(facing) as usize]
        as i32);
}
pub unsafe fn Get_Build_Frame_Width_7(mut _a0: *const c_void) -> i32 {
    return (0);
}
pub unsafe fn Get_Build_Frame_Height_8(mut _a0: *const c_void) -> i32 {
    return (0);
}
pub unsafe fn _makepath_9(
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
pub type anon_11 = u32;
pub const anon_11_MAX_UNIT_INI_ENTRIES: anon_11 = 32;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CCINIClass_UnitIniEntry {
    pub Section: *const c_char,
    pub Name: *const c_char,
    pub Value: *const c_char,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CCINIClass {
    pub Entries: [CCINIClass_UnitIniEntry; 32],
    pub Count: i32,
}
impl CCINIClass {
    pub unsafe fn Put_String(
        this: *mut Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut value: *const c_char,
    ) -> bool {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((cnc_strcmp((*this).Entries[(index) as usize].Section, section)) == (0))
                        && ((cnc_strcmp((*this).Entries[(index) as usize].Name, entry)) == (0))
                    {
                        (*this).Entries[(index) as usize].Value = value;
                        return true;
                    }
                }
                index.postfix_inc();
            }
        }
        if (((*this).Count) >= (anon_11_MAX_UNIT_INI_ENTRIES as i32)) {
            return false;
        }
        (*this).Entries[((*this).Count) as usize].Section = section;
        (*this).Entries[((*this).Count) as usize].Name = entry;
        (*this).Entries[((*this).Count) as usize].Value = value;
        (*this).Count.postfix_inc();
        return true;
    }
    pub unsafe fn Find_Entry(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> *const CCINIClass_UnitIniEntry {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((cnc_strcmp((*this).Entries[(index) as usize].Section, section)) == (0)) {
                        if ((entry).is_null())
                            || ((cnc_strcmp((*this).Entries[(index) as usize].Name, entry))
                                == (0))
                        {
                            return (&(*this).Entries[(index) as usize]
                                as *const CCINIClass_UnitIniEntry);
                        }
                    }
                }
                index.postfix_inc();
            }
        }
        return std::ptr::null();
    }
    pub unsafe fn Is_Present(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
    ) -> bool {
        if (entry).is_null() {
            return (!((unsafe { CCINIClass::Find_Entry(this, section, std::ptr::null()) })
                .is_null()));
        }
        return (!((unsafe { CCINIClass::Find_Entry(this, section, entry) }).is_null()));
    }
    pub unsafe fn Get_Bool(
        this: *const Self,
        mut section: *const c_char,
        mut entry: *const c_char,
        mut defvalue: bool,
    ) -> bool {
        if ((section).is_null()) || ((entry).is_null()) {
            return (defvalue);
        }
        let mut entryptr: *const CCINIClass_UnitIniEntry =
            (unsafe { CCINIClass::Find_Entry(this, section, entry) });
        if (!(entryptr).is_null()) && (!(((*entryptr).Value).is_null())) {
            'switch: {
                match { ((*(*entryptr).Value) as i32) } {
                    __v if __v == (('Y' as c_char) as i32)
                        || __v == (('y' as c_char) as i32)
                        || __v == (('T' as c_char) as i32)
                        || __v == (('t' as c_char) as i32)
                        || __v == (('1' as c_char) as i32) =>
                    {
                        return (true);
                    }
                    __v if __v == (('N' as c_char) as i32)
                        || __v == (('n' as c_char) as i32)
                        || __v == (('F' as c_char) as i32)
                        || __v == (('f' as c_char) as i32)
                        || __v == (('0' as c_char) as i32) =>
                    {
                        return (false);
                    }
                    _ => {}
                }
            };
        }
        return (defvalue);
    }
}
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
pub struct UnitClass {
    pub Type: UnitType,
    pub House: HousesType,
}
pub type anon_12 = u32;
pub const anon_12_UNIT_HEAP_CAPACITY: anon_12 = 32;
pub const anon_12_UNIT_HEAP_SLOT: anon_12 = 1024;
#[repr(C)]
#[derive(Copy, Clone)]
pub union UnitHeapStorage {
    pub Bytes: [u8; 32768],
    pub Alignment: *mut c_void,
}
impl Default for UnitHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TFixedIHeapClass {
    Storage: UnitHeapStorage,
    FreeFlag: [bool; 32],
    ActivePointers: [*mut UnitTypeClass; 32],
    ActiveCount: i32,
}
impl TFixedIHeapClass {
pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut UnitTypeClass {
        return ((*this).ActivePointers[(index) as usize]);
    }
pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
pub unsafe fn Alloc(this: *mut Self) -> *mut UnitTypeClass {
        if (((*this).ActiveCount) < (anon_12_UNIT_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_12_UNIT_HEAP_CAPACITY as i32)) {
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
                let mut pointer: *mut UnitTypeClass =
                    (((*this).Storage.Bytes.as_mut_ptr().offset(
                        ((index) * (::std::mem::size_of::<UnitTypeClass>() as i32)) as isize,
                    )) as *mut UnitTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Free(this: *mut Self, mut pointer: *mut UnitTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 = ((((((pointer as *mut u8) as usize
                - (*this).Storage.Bytes.as_mut_ptr() as usize)
                / ::std::mem::size_of::<u8>()) as i64)
                / ((::std::mem::size_of::<UnitTypeClass>() as i32) as i64))
                as i32);
            if ((index) >= (0)) && ((index) < (anon_12_UNIT_HEAP_CAPACITY as i32)) {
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
        (&raw mut (*this).Prerequisite).write((anon_2_STRUCTF_NONE as i32));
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
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        (*TechnoReadIniCalls_14_get_mut()).postfix_inc();
        return (*TechnoReadIniAnswer_15_get_mut());
    }
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct UnitTypeClass {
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
    pub IsCrateGoodie: u32,
    pub IsCrusher: u32,
    pub IsToHarvest: u32,
    pub IsRadarEquipped: u32,
    pub IsFireAnim: u32,
    pub IsLockTurret: u32,
    pub IsGigundo: u32,
    pub IsAnimating: u32,
    pub IsJammer: u32,
    pub IsGapper: u32,
    pub IsNoFireWhileMoving: u32,
    pub Type: UnitType,
    pub TurretOffset: i8,
    pub Mission: MissionType,
    pub Explosion: AnimType,
    pub MaxSize: i32,
}
impl UnitTypeClass {
pub unsafe fn construct(
        this: *mut Self,
        mut type_: UnitType,
        mut name: i32,
        mut ininame: *const c_char,
        mut exp: AnimType,
        mut remap: RemapType,
        mut verticaloffset: i32,
        mut primaryoffset: i32,
        mut primarylateral: i32,
        mut secondaryoffset: i32,
        mut secondarylateral: i32,
        mut is_goodie: bool,
        mut is_nominal: bool,
        mut is_crusher: bool,
        mut is_harvest: bool,
        mut is_stealthy: bool,
        mut is_insignificant: bool,
        mut is_turret_equipped: bool,
        mut is_radar_equipped: bool,
        mut is_fire_anim: bool,
        mut is_lock_turret: bool,
        mut is_gigundo: bool,
        mut is_animating: bool,
        mut is_jammer: bool,
        mut is_gapper: bool,
        mut rotation: i32,
        mut toffset: i32,
        mut order: MissionType,
    ) {
        TechnoTypeClass::construct(
            this.cast(),
            RTTIType_RTTI_UNITTYPE,
            type_ as i32,
            name,
            ininame,
            remap,
            verticaloffset,
            primaryoffset,
            primarylateral,
            secondaryoffset,
            secondarylateral,
            is_nominal,
            is_stealthy,
            true,
            true,
            is_insignificant,
            false,
            false,
            is_turret_equipped,
            true,
            true,
            rotation,
            SpeedType_SPEED_TRACK,
            0,
        );

        (&raw mut (*this).IsCrateGoodie).write((is_goodie as u32));
        (&raw mut (*this).IsCrusher).write((is_crusher as u32));
        (&raw mut (*this).IsToHarvest).write((is_harvest as u32));
        (&raw mut (*this).IsRadarEquipped).write((is_radar_equipped as u32));
        (&raw mut (*this).IsFireAnim).write((is_fire_anim as u32));
        (&raw mut (*this).IsLockTurret).write((is_lock_turret as u32));
        (&raw mut (*this).IsGigundo).write((is_gigundo as u32));
        (&raw mut (*this).IsAnimating).write((is_animating as u32));
        (&raw mut (*this).IsJammer).write((is_jammer as u32));
        (&raw mut (*this).IsGapper).write((is_gapper as u32));
        (&raw mut (*this).IsNoFireWhileMoving).write((false as u32));
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).TurretOffset).write((toffset as i8));
        (&raw mut (*this).Mission).write(order);
        (&raw mut (*this).Explosion).write(exp);
        (&raw mut (*this).MaxSize).write(0);
        (*this).Speed = SpeedType_SPEED_WHEEL;
    }
pub unsafe fn Init(mut _a0: TheaterType) {}
pub unsafe fn operator_new(mut _a0: usize) -> *mut c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*UnitTypes_13_get_mut()),
            )
        }) as *mut c_void);
    }
pub unsafe fn operator_delete(mut pointer: *mut c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*UnitTypes_13_get_mut()),
                (pointer as *mut UnitTypeClass),
            )
        });
    }
pub unsafe fn Init_Heap() {
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *UnitTypes_13_get_mut());
            if !__p.is_null() {
                *__p = *UnitHTank_35_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *UnitTypes_13_get_mut());
            if !__p.is_null() {
                *__p = *UnitMTank_33_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *UnitTypes_13_get_mut());
            if !__p.is_null() {
                *__p = *UnitMTank2_34_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *UnitTypes_13_get_mut());
            if !__p.is_null() {
                *__p = *UnitLTank_32_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *UnitTypes_13_get_mut());
            if !__p.is_null() {
                *__p = *UnitAPC_42_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *UnitTypes_13_get_mut());
            if !__p.is_null() {
                *__p = *UnitMineLayer_43_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *UnitTypes_13_get_mut());
            if !__p.is_null() {
                *__p = *UnitJeep_41_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *UnitTypes_13_get_mut());
            if !__p.is_null() {
                *__p = *UnitHarvester_39_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *UnitTypes_13_get_mut());
            if !__p.is_null() {
                *__p = *UnitArty_38_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *UnitTypes_13_get_mut());
            if !__p.is_null() {
                *__p = *UnitMRJammer_36_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *UnitTypes_13_get_mut());
            if !__p.is_null() {
                *__p = *UnitMGG_37_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *UnitTypes_13_get_mut());
            if !__p.is_null() {
                *__p = *UnitMCV_40_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *UnitTypes_13_get_mut());
            if !__p.is_null() {
                *__p = *UnitV2Launcher_31_get_mut();
            }
        }
        {
            let __p = TFixedIHeapClass::Alloc(&raw mut *UnitTypes_13_get_mut());
            if !__p.is_null() {
                *__p = *UnitConvoyTruck_44_get_mut();
            }
        }
    }
pub unsafe fn From_Name(mut name: *const c_char) -> UnitType {
        if !((name).is_null()) {
            {
                let mut classid: UnitType = UnitType_UNIT_FIRST;
                'loop_: while ((classid as i32) < (UnitType_UNIT_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_45(
                                ((*(unsafe { UnitTypeClass::As_Reference(classid) }))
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
                        let _n: *mut UnitType = &mut classid;
                        operator_post_inc_1(_n, 0)
                    });
                }
            }
        }
        return (UnitType_UNIT_NONE);
    }
pub unsafe fn One_Time() {
        {
            let mut index: UnitType = UnitType_UNIT_FIRST;
            'loop_: while ((index as i32) < (UnitType_UNIT_COUNT as i32)) {
                'for_body: {
                    let mut fullname: [c_char; 512] = [(0 as c_char); 512];
                    let mut buffer: [c_char; 256] = [(0 as c_char); 256];
                    let uclass: *const UnitTypeClass =
                        (unsafe { UnitTypeClass::As_Reference(index) });
                    let mut file: CCFileClass = std::mem::zeroed();
                    let mut ptr: *const c_void = std::ptr::null();
                    let mut largest: i32 = 0;
                    (unsafe {
                        cnc_sprintf(
                            buffer.as_mut_ptr(),
                            c"%sICON".as_ptr(),
                            Box::new([CrtArg::Str(unsafe {
                                ObjectTypeClass::Graphic_Name((&raw const (*uclass)).cast())
                            })]),
                        )
                    });
                    (unsafe {
                        _makepath_9(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (buffer.as_mut_ptr()).cast_const(),
                            c".SHP".as_ptr(),
                        )
                    });
                    (*(&raw const (*uclass).CameoData).cast_mut()) =
                        (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    (unsafe {
                        _makepath_9(
                            fullname.as_mut_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            (unsafe { ObjectTypeClass::Graphic_Name((&raw const (*uclass)).cast()) }),
                            c".SHP".as_ptr(),
                        )
                    });
                    ptr = (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    (*(&raw const (*uclass).ImageData).cast_mut()) = ptr;
                    if !((ptr).is_null()) {
                        largest = (if ((largest) > (unsafe { Get_Build_Frame_Width_7(ptr) })) {
                            (largest)
                        } else {
                            (unsafe { Get_Build_Frame_Width_7(ptr) })
                        });
                        largest = (if ((largest) > (unsafe { Get_Build_Frame_Height_8(ptr) })) {
                            (largest)
                        } else {
                            (unsafe { Get_Build_Frame_Height_8(ptr) })
                        });
                    }
                    (*(&raw const (*uclass).MaxSize).cast_mut()) =
                        (if ((largest) > (8)) { (largest) } else { (8) });
                }
                (unsafe {
                    let _n: *mut UnitType = &mut index;
                    operator_post_inc_1(_n, 0)
                });
            }
        }
        if (*WakeShapes_24_get_mut()).is_null() {
            (*WakeShapes_24_get_mut()) =
                (unsafe { MFCD::Retrieve(c"WAKE.SHP".as_ptr()) });
        }
        if (*TurretShapes_25_get_mut()).is_null() {
            (*TurretShapes_25_get_mut()) =
                (unsafe { MFCD::Retrieve(c"TURR.SHP".as_ptr()) });
        }
        if (*SamShapes_26_get_mut()).is_null() {
            (*SamShapes_26_get_mut()) =
                (unsafe { MFCD::Retrieve(c"SSAM.SHP".as_ptr()) });
        }
        if (*MGunShapes_27_get_mut()).is_null() {
            (*MGunShapes_27_get_mut()) =
                (unsafe { MFCD::Retrieve(c"MGUN.SHP".as_ptr()) });
        }
    }
pub unsafe fn Create_And_Place(
        this: *const Self,
        mut cell: i16,
        mut house: HousesType,
    ) -> bool {
        let mut unit: *mut UnitClass = {
            let __p: *mut UnitClass = Box::leak(Box::new(std::mem::zeroed()));
            UnitClass::construct(__p, (*this).Type, house);
            __p
        };
        if !((unit).is_null()) {
            return (unsafe {
                UnitClass::Unlimbo(
                    &raw mut (*unit),
                    (unsafe { Cell_Coord_3(cell) }),
                    (unsafe { Random_Pick_4(DirType_DIR_N, DirType_DIR_MAX) }),
                )
            });
        }
        return (false);
    }
pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let __p: *mut UnitClass = Box::leak(Box::new(std::mem::zeroed()));
            UnitClass::construct(__p, (*this).Type, (*(*house).Class).House);
            __p as *mut ObjectClass
        });
    }
pub unsafe fn As_Reference(mut type_: UnitType) -> *mut UnitTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*UnitTypes_13_get_mut()),
                (type_ as i32),
            )
        }));
    }
pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        (*width) = (((*this).MaxSize) - (((*this).MaxSize) / (4)));
        (*width) = (if ((*width) < (48)) { (*width) } else { (48) });
        (*height) = (((*this).MaxSize) - (((*this).MaxSize) / (4)));
        (*height) = (if ((*height) < (48)) { (*height) } else { (48) });
    }
pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        if (((*this).Type as i32) == (UnitType_UNIT_HARVESTER as i32)) {
            return (7);
        }
        if (((*this).Type as i32) == (UnitType_UNIT_MINELAYER as i32)) {
            return ((*this).MaxAmmo);
        }
        return (unsafe { TechnoTypeClass::Max_Passengers(this.cast()) });
    }
pub unsafe fn Turret_Adjust(this: *const Self, mut dir: DirType, x: *mut i32, y: *mut i32) {
        let mut index: i32 = 0;
        'switch: {
            match { ((*this).Type as i32) } {
                __v if __v == (UnitType_UNIT_JEEP as i32) => {
                    (*y) -= 4;
                    break 'switch;
                }
                __v if __v == (UnitType_UNIT_MGG as i32) => {
                    index = (unsafe { Dir_To_32_6(dir) });
                    (*x) += ((*_adjust_48_get_mut())
                        [(index) as usize]
                        .X as i32);
                    (*y) += ((*_adjust_48_get_mut())
                        [(index) as usize]
                        .Y as i32);
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe { TechnoTypeClass::Read_INI(this.cast(), ini) }) {
            (*this).IsNoFireWhileMoving = ((unsafe {
                let _section: *const c_char = ((*this).IniName.as_mut_ptr()).cast_const();
                let _defvalue: bool = ((*this).IsNoFireWhileMoving != 0);
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    _section,
                    c"NoMovingFire".as_ptr(),
                    _defvalue,
                )
            }) as u32);
            (*this).Speed = if (unsafe {
                let _section: *const c_char = ((*this).IniName.as_mut_ptr()).cast_const();
                let _defvalue: bool = (((*this).Speed as i32) == (SpeedType_SPEED_TRACK as i32));
                CCINIClass::Get_Bool(&raw const (*ini), _section, c"Tracked".as_ptr(), _defvalue)
            }) {
                SpeedType_SPEED_TRACK
            } else {
                SpeedType_SPEED_WHEEL
            };
            if (((*this).MZone as i32) < (MZoneType_MZONE_CRUSHER as i32))
                && ((*this).IsCrusher != 0)
            {
                (*this).MZone = MZoneType_MZONE_CRUSHER;
            }
            return (true);
        }
        return (false);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Harvester_Dump_List_28_SyncCell<T>(T);
impl<T> std::ops::Deref for Harvester_Dump_List_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Harvester_Dump_List_28_SyncCell<T> {}
unsafe impl<T> Send for Harvester_Dump_List_28_SyncCell<T> {}

unsafe fn __static_init_Harvester_Dump_List_28() -> Harvester_Dump_List_28_SyncCell<[i32; 22]> {
    Harvester_Dump_List_28_SyncCell(unsafe { 
        [
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 6, 5, 4, 3, 2, 1, 0,
        ]
    
    })
}

/// The static, initialised exactly once.
pub static Harvester_Dump_List_28: std::sync::OnceLock<Harvester_Dump_List_28_SyncCell<[i32; 22]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Harvester_Dump_List_28_get() -> &'static [i32; 22] {
    &Harvester_Dump_List_28.get_or_init(|| unsafe { __static_init_Harvester_Dump_List_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Harvester_Dump_List_28_get_mut() -> &'static mut [i32; 22] {
    let cell = Harvester_Dump_List_28.get_or_init(|| unsafe { __static_init_Harvester_Dump_List_28() });
    &mut (*(cell as *const Harvester_Dump_List_28_SyncCell<[i32; 22]> as *mut Harvester_Dump_List_28_SyncCell<[i32; 22]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Harvester_Load_List_29_SyncCell<T>(T);
impl<T> std::ops::Deref for Harvester_Load_List_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Harvester_Load_List_29_SyncCell<T> {}
unsafe impl<T> Send for Harvester_Load_List_29_SyncCell<T> {}

unsafe fn __static_init_Harvester_Load_List_29() -> Harvester_Load_List_29_SyncCell<[i32; 9]> {
    Harvester_Load_List_29_SyncCell(unsafe {  [0, 1, 2, 3, 4, 5, 6, 7, 0] 
    })
}

/// The static, initialised exactly once.
pub static Harvester_Load_List_29: std::sync::OnceLock<Harvester_Load_List_29_SyncCell<[i32; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Harvester_Load_List_29_get() -> &'static [i32; 9] {
    &Harvester_Load_List_29.get_or_init(|| unsafe { __static_init_Harvester_Load_List_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Harvester_Load_List_29_get_mut() -> &'static mut [i32; 9] {
    let cell = Harvester_Load_List_29.get_or_init(|| unsafe { __static_init_Harvester_Load_List_29() });
    &mut (*(cell as *const Harvester_Load_List_29_SyncCell<[i32; 9]> as *mut Harvester_Load_List_29_SyncCell<[i32; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Harvester_Load_Count_30_SyncCell<T>(T);
impl<T> std::ops::Deref for Harvester_Load_Count_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Harvester_Load_Count_30_SyncCell<T> {}
unsafe impl<T> Send for Harvester_Load_Count_30_SyncCell<T> {}

unsafe fn __static_init_Harvester_Load_Count_30() -> Harvester_Load_Count_30_SyncCell<i32> {
    Harvester_Load_Count_30_SyncCell(unsafe {  8 
    })
}

/// The static, initialised exactly once.
pub static Harvester_Load_Count_30: std::sync::OnceLock<Harvester_Load_Count_30_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Harvester_Load_Count_30_get() -> &'static i32 {
    &Harvester_Load_Count_30.get_or_init(|| unsafe { __static_init_Harvester_Load_Count_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Harvester_Load_Count_30_get_mut() -> &'static mut i32 {
    let cell = Harvester_Load_Count_30.get_or_init(|| unsafe { __static_init_Harvester_Load_Count_30() });
    &mut (*(cell as *const Harvester_Load_Count_30_SyncCell<i32> as *mut Harvester_Load_Count_30_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitV2Launcher_31_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitV2Launcher_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitV2Launcher_31_SyncCell<T> {}
unsafe impl<T> Send for UnitV2Launcher_31_SyncCell<T> {}

unsafe fn __static_init_UnitV2Launcher_31() -> UnitV2Launcher_31_SyncCell<UnitTypeClass> {
    UnitV2Launcher_31_SyncCell(unsafe { 
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_V2_LAUNCHER,
                426,
                c"V2RL".as_ptr(),
                AnimType_ANIM_FRAG1,
                RemapType_REMAP_NORMAL,
                0,
                0,
                0,
                0,
                0,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitV2Launcher_31: std::sync::OnceLock<UnitV2Launcher_31_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitV2Launcher_31_get() -> &'static UnitTypeClass {
    &UnitV2Launcher_31.get_or_init(|| unsafe { __static_init_UnitV2Launcher_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitV2Launcher_31_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitV2Launcher_31.get_or_init(|| unsafe { __static_init_UnitV2Launcher_31() });
    &mut (*(cell as *const UnitV2Launcher_31_SyncCell<UnitTypeClass> as *mut UnitV2Launcher_31_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitLTank_32_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitLTank_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitLTank_32_SyncCell<T> {}
unsafe impl<T> Send for UnitLTank_32_SyncCell<T> {}

unsafe fn __static_init_UnitLTank_32() -> UnitLTank_32_SyncCell<UnitTypeClass> {
    UnitLTank_32_SyncCell(unsafe { 
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_LTANK,
                63,
                c"1TNK".as_ptr(),
                AnimType_ANIM_FRAG1,
                RemapType_REMAP_NORMAL,
                32,
                192,
                0,
                0,
                0,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitLTank_32: std::sync::OnceLock<UnitLTank_32_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitLTank_32_get() -> &'static UnitTypeClass {
    &UnitLTank_32.get_or_init(|| unsafe { __static_init_UnitLTank_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitLTank_32_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitLTank_32.get_or_init(|| unsafe { __static_init_UnitLTank_32() });
    &mut (*(cell as *const UnitLTank_32_SyncCell<UnitTypeClass> as *mut UnitLTank_32_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitMTank_33_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitMTank_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitMTank_33_SyncCell<T> {}
unsafe impl<T> Send for UnitMTank_33_SyncCell<T> {}

unsafe fn __static_init_UnitMTank_33() -> UnitMTank_33_SyncCell<UnitTypeClass> {
    UnitMTank_33_SyncCell(unsafe { 
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_MTANK,
                64,
                c"3TNK".as_ptr(),
                AnimType_ANIM_FRAG1,
                RemapType_REMAP_NORMAL,
                64,
                128,
                24,
                128,
                24,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitMTank_33: std::sync::OnceLock<UnitMTank_33_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitMTank_33_get() -> &'static UnitTypeClass {
    &UnitMTank_33.get_or_init(|| unsafe { __static_init_UnitMTank_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitMTank_33_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitMTank_33.get_or_init(|| unsafe { __static_init_UnitMTank_33() });
    &mut (*(cell as *const UnitMTank_33_SyncCell<UnitTypeClass> as *mut UnitMTank_33_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitMTank2_34_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitMTank2_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitMTank2_34_SyncCell<T> {}
unsafe impl<T> Send for UnitMTank2_34_SyncCell<T> {}

unsafe fn __static_init_UnitMTank2_34() -> UnitMTank2_34_SyncCell<UnitTypeClass> {
    UnitMTank2_34_SyncCell(unsafe { 
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_MTANK2,
                65,
                c"2TNK".as_ptr(),
                AnimType_ANIM_FRAG1,
                RemapType_REMAP_NORMAL,
                48,
                192,
                0,
                192,
                0,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitMTank2_34: std::sync::OnceLock<UnitMTank2_34_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitMTank2_34_get() -> &'static UnitTypeClass {
    &UnitMTank2_34.get_or_init(|| unsafe { __static_init_UnitMTank2_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitMTank2_34_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitMTank2_34.get_or_init(|| unsafe { __static_init_UnitMTank2_34() });
    &mut (*(cell as *const UnitMTank2_34_SyncCell<UnitTypeClass> as *mut UnitMTank2_34_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitHTank_35_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitHTank_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitHTank_35_SyncCell<T> {}
unsafe impl<T> Send for UnitHTank_35_SyncCell<T> {}

unsafe fn __static_init_UnitHTank_35() -> UnitHTank_35_SyncCell<UnitTypeClass> {
    UnitHTank_35_SyncCell(unsafe { 
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_HTANK,
                66,
                c"4TNK".as_ptr(),
                AnimType_ANIM_ART_EXP1,
                RemapType_REMAP_NORMAL,
                32,
                192,
                40,
                8,
                64,
                true,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitHTank_35: std::sync::OnceLock<UnitHTank_35_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitHTank_35_get() -> &'static UnitTypeClass {
    &UnitHTank_35.get_or_init(|| unsafe { __static_init_UnitHTank_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitHTank_35_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitHTank_35.get_or_init(|| unsafe { __static_init_UnitHTank_35() });
    &mut (*(cell as *const UnitHTank_35_SyncCell<UnitTypeClass> as *mut UnitHTank_35_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitMRJammer_36_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitMRJammer_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitMRJammer_36_SyncCell<T> {}
unsafe impl<T> Send for UnitMRJammer_36_SyncCell<T> {}

unsafe fn __static_init_UnitMRJammer_36() -> UnitMRJammer_36_SyncCell<UnitTypeClass> {
    UnitMRJammer_36_SyncCell(unsafe { 
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_MRJ,
                364,
                c"MRJ".as_ptr(),
                AnimType_ANIM_FRAG1,
                RemapType_REMAP_NORMAL,
                0,
                0,
                0,
                0,
                0,
                false,
                false,
                true,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitMRJammer_36: std::sync::OnceLock<UnitMRJammer_36_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitMRJammer_36_get() -> &'static UnitTypeClass {
    &UnitMRJammer_36.get_or_init(|| unsafe { __static_init_UnitMRJammer_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitMRJammer_36_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitMRJammer_36.get_or_init(|| unsafe { __static_init_UnitMRJammer_36() });
    &mut (*(cell as *const UnitMRJammer_36_SyncCell<UnitTypeClass> as *mut UnitMRJammer_36_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitMGG_37_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitMGG_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitMGG_37_SyncCell<T> {}
unsafe impl<T> Send for UnitMGG_37_SyncCell<T> {}

unsafe fn __static_init_UnitMGG_37() -> UnitMGG_37_SyncCell<UnitTypeClass> {
    UnitMGG_37_SyncCell(unsafe { 
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_MGG,
                395,
                c"MGG".as_ptr(),
                AnimType_ANIM_FRAG1,
                RemapType_REMAP_NORMAL,
                0,
                0,
                0,
                0,
                0,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                true,
                false,
                false,
                true,
                32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitMGG_37: std::sync::OnceLock<UnitMGG_37_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitMGG_37_get() -> &'static UnitTypeClass {
    &UnitMGG_37.get_or_init(|| unsafe { __static_init_UnitMGG_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitMGG_37_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitMGG_37.get_or_init(|| unsafe { __static_init_UnitMGG_37() });
    &mut (*(cell as *const UnitMGG_37_SyncCell<UnitTypeClass> as *mut UnitMGG_37_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitArty_38_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitArty_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitArty_38_SyncCell<T> {}
unsafe impl<T> Send for UnitArty_38_SyncCell<T> {}

unsafe fn __static_init_UnitArty_38() -> UnitArty_38_SyncCell<UnitTypeClass> {
    UnitArty_38_SyncCell(unsafe { 
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_ARTY,
                71,
                c"ARTY".as_ptr(),
                AnimType_ANIM_ART_EXP1,
                RemapType_REMAP_NORMAL,
                64,
                96,
                0,
                0,
                0,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitArty_38: std::sync::OnceLock<UnitArty_38_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitArty_38_get() -> &'static UnitTypeClass {
    &UnitArty_38.get_or_init(|| unsafe { __static_init_UnitArty_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitArty_38_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitArty_38.get_or_init(|| unsafe { __static_init_UnitArty_38() });
    &mut (*(cell as *const UnitArty_38_SyncCell<UnitTypeClass> as *mut UnitArty_38_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitHarvester_39_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitHarvester_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitHarvester_39_SyncCell<T> {}
unsafe impl<T> Send for UnitHarvester_39_SyncCell<T> {}

unsafe fn __static_init_UnitHarvester_39() -> UnitHarvester_39_SyncCell<UnitTypeClass> {
    UnitHarvester_39_SyncCell(unsafe { 
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_HARVESTER,
                70,
                c"HARV".as_ptr(),
                AnimType_ANIM_FBALL1,
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                0,
                0,
                true,
                true,
                true,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                32,
                0,
                MissionType_MISSION_HARVEST,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitHarvester_39: std::sync::OnceLock<UnitHarvester_39_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitHarvester_39_get() -> &'static UnitTypeClass {
    &UnitHarvester_39.get_or_init(|| unsafe { __static_init_UnitHarvester_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitHarvester_39_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitHarvester_39.get_or_init(|| unsafe { __static_init_UnitHarvester_39() });
    &mut (*(cell as *const UnitHarvester_39_SyncCell<UnitTypeClass> as *mut UnitHarvester_39_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitMCV_40_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitMCV_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitMCV_40_SyncCell<T> {}
unsafe impl<T> Send for UnitMCV_40_SyncCell<T> {}

unsafe fn __static_init_UnitMCV_40() -> UnitMCV_40_SyncCell<UnitTypeClass> {
    UnitMCV_40_SyncCell(unsafe { 
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_MCV,
                125,
                c"MCV".as_ptr(),
                AnimType_ANIM_FBALL1,
                RemapType_REMAP_ALTERNATE,
                0,
                0,
                0,
                0,
                0,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitMCV_40: std::sync::OnceLock<UnitMCV_40_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitMCV_40_get() -> &'static UnitTypeClass {
    &UnitMCV_40.get_or_init(|| unsafe { __static_init_UnitMCV_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitMCV_40_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitMCV_40.get_or_init(|| unsafe { __static_init_UnitMCV_40() });
    &mut (*(cell as *const UnitMCV_40_SyncCell<UnitTypeClass> as *mut UnitMCV_40_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitJeep_41_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitJeep_41_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitJeep_41_SyncCell<T> {}
unsafe impl<T> Send for UnitJeep_41_SyncCell<T> {}

unsafe fn __static_init_UnitJeep_41() -> UnitJeep_41_SyncCell<UnitTypeClass> {
    UnitJeep_41_SyncCell(unsafe { 
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_JEEP,
                68,
                c"JEEP".as_ptr(),
                AnimType_ANIM_FRAG1,
                RemapType_REMAP_NORMAL,
                48,
                48,
                0,
                48,
                0,
                true,
                false,
                false,
                false,
                false,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitJeep_41: std::sync::OnceLock<UnitJeep_41_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitJeep_41_get() -> &'static UnitTypeClass {
    &UnitJeep_41.get_or_init(|| unsafe { __static_init_UnitJeep_41() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitJeep_41_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitJeep_41.get_or_init(|| unsafe { __static_init_UnitJeep_41() });
    &mut (*(cell as *const UnitJeep_41_SyncCell<UnitTypeClass> as *mut UnitJeep_41_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitAPC_42_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitAPC_42_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitAPC_42_SyncCell<T> {}
unsafe impl<T> Send for UnitAPC_42_SyncCell<T> {}

unsafe fn __static_init_UnitAPC_42() -> UnitAPC_42_SyncCell<UnitTypeClass> {
    UnitAPC_42_SyncCell(unsafe { 
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_APC,
                78,
                c"APC".as_ptr(),
                AnimType_ANIM_FRAG1,
                RemapType_REMAP_NORMAL,
                48,
                48,
                0,
                48,
                0,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitAPC_42: std::sync::OnceLock<UnitAPC_42_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitAPC_42_get() -> &'static UnitTypeClass {
    &UnitAPC_42.get_or_init(|| unsafe { __static_init_UnitAPC_42() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitAPC_42_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitAPC_42.get_or_init(|| unsafe { __static_init_UnitAPC_42() });
    &mut (*(cell as *const UnitAPC_42_SyncCell<UnitTypeClass> as *mut UnitAPC_42_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitMineLayer_43_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitMineLayer_43_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitMineLayer_43_SyncCell<T> {}
unsafe impl<T> Send for UnitMineLayer_43_SyncCell<T> {}

unsafe fn __static_init_UnitMineLayer_43() -> UnitMineLayer_43_SyncCell<UnitTypeClass> {
    UnitMineLayer_43_SyncCell(unsafe { 
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_MINELAYER,
                429,
                c"MNLY".as_ptr(),
                AnimType_ANIM_FRAG1,
                RemapType_REMAP_NORMAL,
                0,
                0,
                0,
                0,
                0,
                true,
                false,
                true,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                32,
                0,
                MissionType_MISSION_HUNT,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitMineLayer_43: std::sync::OnceLock<UnitMineLayer_43_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitMineLayer_43_get() -> &'static UnitTypeClass {
    &UnitMineLayer_43.get_or_init(|| unsafe { __static_init_UnitMineLayer_43() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitMineLayer_43_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitMineLayer_43.get_or_init(|| unsafe { __static_init_UnitMineLayer_43() });
    &mut (*(cell as *const UnitMineLayer_43_SyncCell<UnitTypeClass> as *mut UnitMineLayer_43_SyncCell<UnitTypeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitConvoyTruck_44_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitConvoyTruck_44_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitConvoyTruck_44_SyncCell<T> {}
unsafe impl<T> Send for UnitConvoyTruck_44_SyncCell<T> {}

unsafe fn __static_init_UnitConvoyTruck_44() -> UnitConvoyTruck_44_SyncCell<UnitTypeClass> {
    UnitConvoyTruck_44_SyncCell(unsafe { 
        {
            let mut __v: UnitTypeClass = std::mem::zeroed();
            UnitTypeClass::construct(
                &raw mut __v,
                UnitType_UNIT_TRUCK,
                422,
                c"TRUK".as_ptr(),
                AnimType_ANIM_FRAG1,
                RemapType_REMAP_NORMAL,
                0,
                0,
                0,
                0,
                0,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                false,
                32,
                0,
                MissionType_MISSION_GUARD,
            );
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitConvoyTruck_44: std::sync::OnceLock<UnitConvoyTruck_44_SyncCell<UnitTypeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitConvoyTruck_44_get() -> &'static UnitTypeClass {
    &UnitConvoyTruck_44.get_or_init(|| unsafe { __static_init_UnitConvoyTruck_44() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitConvoyTruck_44_get_mut() -> &'static mut UnitTypeClass {
    let cell = UnitConvoyTruck_44.get_or_init(|| unsafe { __static_init_UnitConvoyTruck_44() });
    &mut (*(cell as *const UnitConvoyTruck_44_SyncCell<UnitTypeClass> as *mut UnitConvoyTruck_44_SyncCell<UnitTypeClass>)).0
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct anon_47 {
    pub X: i8,
    pub Y: i8,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _adjust_48_SyncCell<T>(T);
impl<T> std::ops::Deref for _adjust_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _adjust_48_SyncCell<T> {}
unsafe impl<T> Send for _adjust_48_SyncCell<T> {}

unsafe fn __static_init__adjust_48() -> _adjust_48_SyncCell<[anon_47; 32]> {
    _adjust_48_SyncCell(unsafe { 
    [
        anon_47 { X: 1_i8, Y: 2_i8 },
        anon_47 {
            X: (-1_i32 as i8),
            Y: 1_i8,
        },
        anon_47 {
            X: (-2_i32 as i8),
            Y: 0_i8,
        },
        anon_47 {
            X: (-3_i32 as i8),
            Y: 0_i8,
        },
        anon_47 {
            X: (-3_i32 as i8),
            Y: 1_i8,
        },
        anon_47 {
            X: (-4_i32 as i8),
            Y: (-1_i32 as i8),
        },
        anon_47 {
            X: (-4_i32 as i8),
            Y: (-1_i32 as i8),
        },
        anon_47 {
            X: (-5_i32 as i8),
            Y: (-2_i32 as i8),
        },
        anon_47 {
            X: (-5_i32 as i8),
            Y: (-3_i32 as i8),
        },
        anon_47 {
            X: (-5_i32 as i8),
            Y: (-3_i32 as i8),
        },
        anon_47 {
            X: (-3_i32 as i8),
            Y: (-3_i32 as i8),
        },
        anon_47 {
            X: (-3_i32 as i8),
            Y: (-4_i32 as i8),
        },
        anon_47 {
            X: (-3_i32 as i8),
            Y: (-4_i32 as i8),
        },
        anon_47 {
            X: (-3_i32 as i8),
            Y: (-5_i32 as i8),
        },
        anon_47 {
            X: (-2_i32 as i8),
            Y: (-5_i32 as i8),
        },
        anon_47 {
            X: (-1_i32 as i8),
            Y: (-5_i32 as i8),
        },
        anon_47 {
            X: 0_i8,
            Y: (-5_i32 as i8),
        },
        anon_47 {
            X: 1_i8,
            Y: (-6_i32 as i8),
        },
        anon_47 {
            X: 2_i8,
            Y: (-5_i32 as i8),
        },
        anon_47 {
            X: 3_i8,
            Y: (-5_i32 as i8),
        },
        anon_47 {
            X: 4_i8,
            Y: (-5_i32 as i8),
        },
        anon_47 {
            X: 6_i8,
            Y: (-4_i32 as i8),
        },
        anon_47 {
            X: 6_i8,
            Y: (-3_i32 as i8),
        },
        anon_47 {
            X: 6_i8,
            Y: (-3_i32 as i8),
        },
        anon_47 {
            X: 6_i8,
            Y: (-3_i32 as i8),
        },
        anon_47 {
            X: 5_i8,
            Y: (-1_i32 as i8),
        },
        anon_47 {
            X: 5_i8,
            Y: (-1_i32 as i8),
        },
        anon_47 { X: 4_i8, Y: 0_i8 },
        anon_47 { X: 3_i8, Y: 0_i8 },
        anon_47 { X: 2_i8, Y: 0_i8 },
        anon_47 { X: 2_i8, Y: 1_i8 },
        anon_47 { X: 1_i8, Y: 2_i8 },
    ]

    })
}

/// The static, initialised exactly once.
pub static _adjust_48: std::sync::OnceLock<_adjust_48_SyncCell<[anon_47; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _adjust_48_get() -> &'static [anon_47; 32] {
    &_adjust_48.get_or_init(|| unsafe { __static_init__adjust_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _adjust_48_get_mut() -> &'static mut [anon_47; 32] {
    let cell = _adjust_48.get_or_init(|| unsafe { __static_init__adjust_48() });
    &mut (*(cell as *const _adjust_48_SyncCell<[anon_47; 32]> as *mut _adjust_48_SyncCell<[anon_47; 32]>)).0
}

impl UnitClass {
pub unsafe fn construct(this: *mut Self, mut type_: UnitType, mut house: HousesType) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).House).write(house);
        let mut index: i32 = (*UdataCreateCalls_16_get_mut());
        if ((index) < (32)) {
            (*UdataCreateType_17_get_mut())
                [(index) as usize] = (type_ as i32);
            (*UdataCreateHouse_18_get_mut())
                [(index) as usize] = (house as i32);
        }
        (*UdataCreateCalls_16_get_mut()).postfix_inc();
    }
pub unsafe fn Unlimbo(this: *mut Self, mut pos: u32, mut dir: DirType) -> bool {
        let mut index: i32 = (*UdataUnlimboCalls_19_get_mut());
        if ((index) < (32)) {
            (*UdataUnlimboType_20_get_mut())
                [(index) as usize] = ((*this).Type as i32);
            (*UdataUnlimboCoord_21_get_mut())
                [(index) as usize] = (pos as u32);
            (*UdataUnlimboDir_22_get_mut())
                [(index) as usize] = (dir as i32);
        }
        (*UdataUnlimboCalls_19_get_mut()).postfix_inc();
        return (true);
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Facing32_5_SyncCell<T>(T);
impl<T> std::ops::Deref for Facing32_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Facing32_5_SyncCell<T> {}
unsafe impl<T> Send for Facing32_5_SyncCell<T> {}

unsafe fn __static_init_Facing32_5() -> Facing32_5_SyncCell<[u8; 256]> {
    Facing32_5_SyncCell(unsafe { 
    [
        0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 1_u8, 2_u8,
        2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 2_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8, 3_u8,
        3_u8, 3_u8, 3_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 4_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8, 5_u8,
        5_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 6_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8, 7_u8,
        8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 8_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 9_u8, 10_u8,
        10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 10_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8, 11_u8,
        12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 12_u8, 13_u8, 13_u8, 13_u8, 13_u8, 13_u8,
        13_u8, 13_u8, 13_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 14_u8, 15_u8,
        15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 15_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8,
        16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 16_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8, 17_u8,
        17_u8, 17_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 18_u8, 19_u8, 19_u8,
        19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 19_u8, 20_u8, 20_u8, 20_u8, 20_u8, 20_u8,
        20_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 21_u8, 22_u8, 22_u8, 22_u8, 22_u8, 22_u8,
        22_u8, 22_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 23_u8, 24_u8, 24_u8, 24_u8, 24_u8,
        24_u8, 24_u8, 24_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 25_u8, 26_u8, 26_u8, 26_u8,
        26_u8, 26_u8, 26_u8, 26_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 27_u8, 28_u8, 28_u8,
        28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 28_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8, 29_u8,
        29_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 30_u8, 31_u8, 31_u8, 31_u8,
        31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 31_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8, 0_u8,
    ]

    })
}

/// The static, initialised exactly once.
pub static Facing32_5: std::sync::OnceLock<Facing32_5_SyncCell<[u8; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Facing32_5_get() -> &'static [u8; 256] {
    &Facing32_5.get_or_init(|| unsafe { __static_init_Facing32_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Facing32_5_get_mut() -> &'static mut [u8; 256] {
    let cell = Facing32_5.get_or_init(|| unsafe { __static_init_Facing32_5() });
    &mut (*(cell as *const Facing32_5_SyncCell<[u8; 256]> as *mut Facing32_5_SyncCell<[u8; 256]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WakeShapes_24_SyncCell<T>(T);
impl<T> std::ops::Deref for WakeShapes_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WakeShapes_24_SyncCell<T> {}
unsafe impl<T> Send for WakeShapes_24_SyncCell<T> {}

unsafe fn __static_init_WakeShapes_24() -> WakeShapes_24_SyncCell<*const c_void> {
    WakeShapes_24_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static WakeShapes_24: std::sync::OnceLock<WakeShapes_24_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WakeShapes_24_get() -> &'static *const c_void {
    &WakeShapes_24.get_or_init(|| unsafe { __static_init_WakeShapes_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WakeShapes_24_get_mut() -> &'static mut *const c_void {
    let cell = WakeShapes_24.get_or_init(|| unsafe { __static_init_WakeShapes_24() });
    &mut (*(cell as *const WakeShapes_24_SyncCell<*const c_void> as *mut WakeShapes_24_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TurretShapes_25_SyncCell<T>(T);
impl<T> std::ops::Deref for TurretShapes_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TurretShapes_25_SyncCell<T> {}
unsafe impl<T> Send for TurretShapes_25_SyncCell<T> {}

unsafe fn __static_init_TurretShapes_25() -> TurretShapes_25_SyncCell<*const c_void> {
    TurretShapes_25_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static TurretShapes_25: std::sync::OnceLock<TurretShapes_25_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TurretShapes_25_get() -> &'static *const c_void {
    &TurretShapes_25.get_or_init(|| unsafe { __static_init_TurretShapes_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TurretShapes_25_get_mut() -> &'static mut *const c_void {
    let cell = TurretShapes_25.get_or_init(|| unsafe { __static_init_TurretShapes_25() });
    &mut (*(cell as *const TurretShapes_25_SyncCell<*const c_void> as *mut TurretShapes_25_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SamShapes_26_SyncCell<T>(T);
impl<T> std::ops::Deref for SamShapes_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SamShapes_26_SyncCell<T> {}
unsafe impl<T> Send for SamShapes_26_SyncCell<T> {}

unsafe fn __static_init_SamShapes_26() -> SamShapes_26_SyncCell<*const c_void> {
    SamShapes_26_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static SamShapes_26: std::sync::OnceLock<SamShapes_26_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SamShapes_26_get() -> &'static *const c_void {
    &SamShapes_26.get_or_init(|| unsafe { __static_init_SamShapes_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SamShapes_26_get_mut() -> &'static mut *const c_void {
    let cell = SamShapes_26.get_or_init(|| unsafe { __static_init_SamShapes_26() });
    &mut (*(cell as *const SamShapes_26_SyncCell<*const c_void> as *mut SamShapes_26_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MGunShapes_27_SyncCell<T>(T);
impl<T> std::ops::Deref for MGunShapes_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MGunShapes_27_SyncCell<T> {}
unsafe impl<T> Send for MGunShapes_27_SyncCell<T> {}

unsafe fn __static_init_MGunShapes_27() -> MGunShapes_27_SyncCell<*const c_void> {
    MGunShapes_27_SyncCell(unsafe {  std::ptr::null() 
    })
}

/// The static, initialised exactly once.
pub static MGunShapes_27: std::sync::OnceLock<MGunShapes_27_SyncCell<*const c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MGunShapes_27_get() -> &'static *const c_void {
    &MGunShapes_27.get_or_init(|| unsafe { __static_init_MGunShapes_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MGunShapes_27_get_mut() -> &'static mut *const c_void {
    let cell = MGunShapes_27.get_or_init(|| unsafe { __static_init_MGunShapes_27() });
    &mut (*(cell as *const MGunShapes_27_SyncCell<*const c_void> as *mut MGunShapes_27_SyncCell<*const c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnitTypes_13_SyncCell<T>(T);
impl<T> std::ops::Deref for UnitTypes_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnitTypes_13_SyncCell<T> {}
unsafe impl<T> Send for UnitTypes_13_SyncCell<T> {}

unsafe fn __static_init_UnitTypes_13() -> UnitTypes_13_SyncCell<TFixedIHeapClass> {
    UnitTypes_13_SyncCell(unsafe { 
        {
            let mut __v: TFixedIHeapClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static UnitTypes_13: std::sync::OnceLock<UnitTypes_13_SyncCell<TFixedIHeapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnitTypes_13_get() -> &'static TFixedIHeapClass {
    &UnitTypes_13.get_or_init(|| unsafe { __static_init_UnitTypes_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnitTypes_13_get_mut() -> &'static mut TFixedIHeapClass {
    let cell = UnitTypes_13.get_or_init(|| unsafe { __static_init_UnitTypes_13() });
    &mut (*(cell as *const UnitTypes_13_SyncCell<TFixedIHeapClass> as *mut UnitTypes_13_SyncCell<TFixedIHeapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TechnoReadIniCalls_14_SyncCell<T>(T);
impl<T> std::ops::Deref for TechnoReadIniCalls_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TechnoReadIniCalls_14_SyncCell<T> {}
unsafe impl<T> Send for TechnoReadIniCalls_14_SyncCell<T> {}

unsafe fn __static_init_TechnoReadIniCalls_14() -> TechnoReadIniCalls_14_SyncCell<i32> {
    TechnoReadIniCalls_14_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static TechnoReadIniCalls_14: std::sync::OnceLock<TechnoReadIniCalls_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TechnoReadIniCalls_14_get() -> &'static i32 {
    &TechnoReadIniCalls_14.get_or_init(|| unsafe { __static_init_TechnoReadIniCalls_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TechnoReadIniCalls_14_get_mut() -> &'static mut i32 {
    let cell = TechnoReadIniCalls_14.get_or_init(|| unsafe { __static_init_TechnoReadIniCalls_14() });
    &mut (*(cell as *const TechnoReadIniCalls_14_SyncCell<i32> as *mut TechnoReadIniCalls_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TechnoReadIniAnswer_15_SyncCell<T>(T);
impl<T> std::ops::Deref for TechnoReadIniAnswer_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TechnoReadIniAnswer_15_SyncCell<T> {}
unsafe impl<T> Send for TechnoReadIniAnswer_15_SyncCell<T> {}

unsafe fn __static_init_TechnoReadIniAnswer_15() -> TechnoReadIniAnswer_15_SyncCell<bool> {
    TechnoReadIniAnswer_15_SyncCell(unsafe {  true 
    })
}

/// The static, initialised exactly once.
pub static TechnoReadIniAnswer_15: std::sync::OnceLock<TechnoReadIniAnswer_15_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TechnoReadIniAnswer_15_get() -> &'static bool {
    &TechnoReadIniAnswer_15.get_or_init(|| unsafe { __static_init_TechnoReadIniAnswer_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TechnoReadIniAnswer_15_get_mut() -> &'static mut bool {
    let cell = TechnoReadIniAnswer_15.get_or_init(|| unsafe { __static_init_TechnoReadIniAnswer_15() });
    &mut (*(cell as *const TechnoReadIniAnswer_15_SyncCell<bool> as *mut TechnoReadIniAnswer_15_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UdataCreateCalls_16_SyncCell<T>(T);
impl<T> std::ops::Deref for UdataCreateCalls_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UdataCreateCalls_16_SyncCell<T> {}
unsafe impl<T> Send for UdataCreateCalls_16_SyncCell<T> {}

unsafe fn __static_init_UdataCreateCalls_16() -> UdataCreateCalls_16_SyncCell<i32> {
    UdataCreateCalls_16_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static UdataCreateCalls_16: std::sync::OnceLock<UdataCreateCalls_16_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UdataCreateCalls_16_get() -> &'static i32 {
    &UdataCreateCalls_16.get_or_init(|| unsafe { __static_init_UdataCreateCalls_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UdataCreateCalls_16_get_mut() -> &'static mut i32 {
    let cell = UdataCreateCalls_16.get_or_init(|| unsafe { __static_init_UdataCreateCalls_16() });
    &mut (*(cell as *const UdataCreateCalls_16_SyncCell<i32> as *mut UdataCreateCalls_16_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UdataCreateType_17_SyncCell<T>(T);
impl<T> std::ops::Deref for UdataCreateType_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UdataCreateType_17_SyncCell<T> {}
unsafe impl<T> Send for UdataCreateType_17_SyncCell<T> {}

unsafe fn __static_init_UdataCreateType_17() -> UdataCreateType_17_SyncCell<[i32; 32]> {
    UdataCreateType_17_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static UdataCreateType_17: std::sync::OnceLock<UdataCreateType_17_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UdataCreateType_17_get() -> &'static [i32; 32] {
    &UdataCreateType_17.get_or_init(|| unsafe { __static_init_UdataCreateType_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UdataCreateType_17_get_mut() -> &'static mut [i32; 32] {
    let cell = UdataCreateType_17.get_or_init(|| unsafe { __static_init_UdataCreateType_17() });
    &mut (*(cell as *const UdataCreateType_17_SyncCell<[i32; 32]> as *mut UdataCreateType_17_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UdataCreateHouse_18_SyncCell<T>(T);
impl<T> std::ops::Deref for UdataCreateHouse_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UdataCreateHouse_18_SyncCell<T> {}
unsafe impl<T> Send for UdataCreateHouse_18_SyncCell<T> {}

unsafe fn __static_init_UdataCreateHouse_18() -> UdataCreateHouse_18_SyncCell<[i32; 32]> {
    UdataCreateHouse_18_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static UdataCreateHouse_18: std::sync::OnceLock<UdataCreateHouse_18_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UdataCreateHouse_18_get() -> &'static [i32; 32] {
    &UdataCreateHouse_18.get_or_init(|| unsafe { __static_init_UdataCreateHouse_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UdataCreateHouse_18_get_mut() -> &'static mut [i32; 32] {
    let cell = UdataCreateHouse_18.get_or_init(|| unsafe { __static_init_UdataCreateHouse_18() });
    &mut (*(cell as *const UdataCreateHouse_18_SyncCell<[i32; 32]> as *mut UdataCreateHouse_18_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UdataUnlimboCalls_19_SyncCell<T>(T);
impl<T> std::ops::Deref for UdataUnlimboCalls_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UdataUnlimboCalls_19_SyncCell<T> {}
unsafe impl<T> Send for UdataUnlimboCalls_19_SyncCell<T> {}

unsafe fn __static_init_UdataUnlimboCalls_19() -> UdataUnlimboCalls_19_SyncCell<i32> {
    UdataUnlimboCalls_19_SyncCell(unsafe {  0 
    })
}

/// The static, initialised exactly once.
pub static UdataUnlimboCalls_19: std::sync::OnceLock<UdataUnlimboCalls_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboCalls_19_get() -> &'static i32 {
    &UdataUnlimboCalls_19.get_or_init(|| unsafe { __static_init_UdataUnlimboCalls_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboCalls_19_get_mut() -> &'static mut i32 {
    let cell = UdataUnlimboCalls_19.get_or_init(|| unsafe { __static_init_UdataUnlimboCalls_19() });
    &mut (*(cell as *const UdataUnlimboCalls_19_SyncCell<i32> as *mut UdataUnlimboCalls_19_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UdataUnlimboType_20_SyncCell<T>(T);
impl<T> std::ops::Deref for UdataUnlimboType_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UdataUnlimboType_20_SyncCell<T> {}
unsafe impl<T> Send for UdataUnlimboType_20_SyncCell<T> {}

unsafe fn __static_init_UdataUnlimboType_20() -> UdataUnlimboType_20_SyncCell<[i32; 32]> {
    UdataUnlimboType_20_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static UdataUnlimboType_20: std::sync::OnceLock<UdataUnlimboType_20_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboType_20_get() -> &'static [i32; 32] {
    &UdataUnlimboType_20.get_or_init(|| unsafe { __static_init_UdataUnlimboType_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboType_20_get_mut() -> &'static mut [i32; 32] {
    let cell = UdataUnlimboType_20.get_or_init(|| unsafe { __static_init_UdataUnlimboType_20() });
    &mut (*(cell as *const UdataUnlimboType_20_SyncCell<[i32; 32]> as *mut UdataUnlimboType_20_SyncCell<[i32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UdataUnlimboCoord_21_SyncCell<T>(T);
impl<T> std::ops::Deref for UdataUnlimboCoord_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UdataUnlimboCoord_21_SyncCell<T> {}
unsafe impl<T> Send for UdataUnlimboCoord_21_SyncCell<T> {}

unsafe fn __static_init_UdataUnlimboCoord_21() -> UdataUnlimboCoord_21_SyncCell<[u32; 32]> {
    UdataUnlimboCoord_21_SyncCell(unsafe {  [0_u32; 32] 
    })
}

/// The static, initialised exactly once.
pub static UdataUnlimboCoord_21: std::sync::OnceLock<UdataUnlimboCoord_21_SyncCell<[u32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboCoord_21_get() -> &'static [u32; 32] {
    &UdataUnlimboCoord_21.get_or_init(|| unsafe { __static_init_UdataUnlimboCoord_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboCoord_21_get_mut() -> &'static mut [u32; 32] {
    let cell = UdataUnlimboCoord_21.get_or_init(|| unsafe { __static_init_UdataUnlimboCoord_21() });
    &mut (*(cell as *const UdataUnlimboCoord_21_SyncCell<[u32; 32]> as *mut UdataUnlimboCoord_21_SyncCell<[u32; 32]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UdataUnlimboDir_22_SyncCell<T>(T);
impl<T> std::ops::Deref for UdataUnlimboDir_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UdataUnlimboDir_22_SyncCell<T> {}
unsafe impl<T> Send for UdataUnlimboDir_22_SyncCell<T> {}

unsafe fn __static_init_UdataUnlimboDir_22() -> UdataUnlimboDir_22_SyncCell<[i32; 32]> {
    UdataUnlimboDir_22_SyncCell(unsafe {  [0_i32; 32] 
    })
}

/// The static, initialised exactly once.
pub static UdataUnlimboDir_22: std::sync::OnceLock<UdataUnlimboDir_22_SyncCell<[i32; 32]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboDir_22_get() -> &'static [i32; 32] {
    &UdataUnlimboDir_22.get_or_init(|| unsafe { __static_init_UdataUnlimboDir_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UdataUnlimboDir_22_get_mut() -> &'static mut [i32; 32] {
    let cell = UdataUnlimboDir_22.get_or_init(|| unsafe { __static_init_UdataUnlimboDir_22() });
    &mut (*(cell as *const UdataUnlimboDir_22_SyncCell<[i32; 32]> as *mut UdataUnlimboDir_22_SyncCell<[i32; 32]>)).0
}

pub unsafe fn stricmp_45(mut a: *const c_char, mut b: *const c_char) -> i32 {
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
    *Harvester_Dump_List_28_get();
    *Harvester_Load_List_29_get();
    *Harvester_Load_Count_30_get();
    *UnitV2Launcher_31_get();
    *UnitLTank_32_get();
    *UnitMTank_33_get();
    *UnitMTank2_34_get();
    *UnitHTank_35_get();
    *UnitMRJammer_36_get();
    *UnitMGG_37_get();
    *UnitArty_38_get();
    *UnitHarvester_39_get();
    *UnitMCV_40_get();
    *UnitJeep_41_get();
    *UnitAPC_42_get();
    *UnitMineLayer_43_get();
    *UnitConvoyTruck_44_get();
    *Facing32_5_get();
    *WakeShapes_24_get();
    *TurretShapes_25_get();
    *SamShapes_26_get();
    *MGunShapes_27_get();
    *UnitTypes_13_get();
    *TechnoReadIniCalls_14_get();
    *TechnoReadIniAnswer_15_get();
    *UdataCreateCalls_16_get();
    *UdataCreateType_17_get();
    *UdataCreateHouse_18_get();
    *UdataUnlimboCalls_19_get();
    *UdataUnlimboType_20_get();
    *UdataUnlimboCoord_21_get();
    *UdataUnlimboDir_22_get();
}
