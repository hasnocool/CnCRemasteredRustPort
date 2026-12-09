extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCFileClass {}
impl DefaultConstructibleUnsafe for CCFileClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for CCFileClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCFileClass = <CCFileClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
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
pub type SpeedType = libc::c_char;
pub const SpeedType_SPEED_NONE: SpeedType = -1;
pub const SpeedType_SPEED_FOOT: SpeedType = 0;
pub const SpeedType_SPEED_TRACK: SpeedType = 1;
pub const SpeedType_SPEED_WHEEL: SpeedType = 2;
pub const SpeedType_SPEED_WINGED: SpeedType = 3;
pub const SpeedType_SPEED_FLOAT: SpeedType = 4;
pub const SpeedType_SPEED_COUNT: SpeedType = 5;
pub const SpeedType_SPEED_FIRST: SpeedType = 0;
pub type MissionType = libc::c_char;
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
pub type AnimType = libc::c_char;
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
pub type UnitType = libc::c_char;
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
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 0;
pub const TheaterType_THEATER_SNOW: TheaterType = 1;
pub const TheaterType_THEATER_INTERIOR: TheaterType = 2;
pub const TheaterType_THEATER_COUNT: TheaterType = 3;
pub const TheaterType_THEATER_FIRST: TheaterType = 0;
pub type anon_2 = u32;
pub const anon_2_STRUCTF_NONE: anon_2 = 0;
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
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut Facing32_5))[(facing) as usize]
        as i32);
}
pub unsafe fn Get_Build_Frame_Width_7(mut _a0: *const ::libc::c_void) -> i32 {
    return (0);
}
pub unsafe fn Get_Build_Frame_Height_8(mut _a0: *const ::libc::c_void) -> i32 {
    return (0);
}
pub unsafe fn _makepath_9(
    mut path: *mut libc::c_char,
    mut _a1: *const libc::c_char,
    mut _a2: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as libc::c_char);
    (unsafe { strncat_10(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut libc::c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(libc::strlen((path).cast_const()))).wrapping_sub(1_usize);
            strncat_10(___dest, ext, ___n)
        });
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
pub struct MFCD {}
impl MFCD {
    pub unsafe fn Retrieve(mut filename: *const libc::c_char) -> *const ::libc::c_void {
        let mut hash: u32 = 2166136261_u32;
        'loop_: while ((*filename) != 0) {
            hash ^= (((*filename) as u8) as u32);
            hash = (hash).wrapping_mul((16777619_u32 as u32));
            filename.postfix_inc();
        }
        return ((((hash) | (1_u32)) as usize) as *const ::libc::c_void);
    }
}
pub type anon_11 = u32;
pub const anon_11_MAX_UNIT_INI_ENTRIES: anon_11 = 32;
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
pub struct CCINIClass_UnitIniEntry {
    pub Section: *const libc::c_char,
    pub Name: *const libc::c_char,
    pub Value: *const libc::c_char,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCINIClass {
    pub Entries: [CCINIClass_UnitIniEntry; 32],
    pub Count: i32,
}
impl CCINIClass {
    pub unsafe fn Put_String(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut value: *const libc::c_char,
    ) -> bool {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((libc::strcmp((*this).Entries[(index) as usize].Section, section)) == (0))
                        && ((libc::strcmp((*this).Entries[(index) as usize].Name, entry)) == (0))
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
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
    ) -> *const CCINIClass_UnitIniEntry {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((libc::strcmp((*this).Entries[(index) as usize].Section, section)) == (0)) {
                        if ((entry).is_null())
                            || ((libc::strcmp((*this).Entries[(index) as usize].Name, entry))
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
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
    ) -> bool {
        if (entry).is_null() {
            return (!((unsafe { CCINIClass::Find_Entry(this, section, std::ptr::null()) })
                .is_null()));
        }
        return (!((unsafe { CCINIClass::Find_Entry(this, section, entry) }).is_null()));
    }
    pub unsafe fn Get_Bool(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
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
                    __v if __v == (('Y' as libc::c_char) as i32)
                        || __v == (('y' as libc::c_char) as i32)
                        || __v == (('T' as libc::c_char) as i32)
                        || __v == (('t' as libc::c_char) as i32)
                        || __v == (('1' as libc::c_char) as i32) =>
                    {
                        return (true);
                    }
                    __v if __v == (('N' as libc::c_char) as i32)
                        || __v == (('n' as libc::c_char) as i32)
                        || __v == (('F' as libc::c_char) as i32)
                        || __v == (('f' as libc::c_char) as i32)
                        || __v == (('0' as libc::c_char) as i32) =>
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
impl DefaultConstructibleUnsafe for CCINIClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Entries).write([<CCINIClass_UnitIniEntry>::default(); 32]);
        (&raw mut (*this).Count).write(0);
    }
}
impl Default for CCINIClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CCINIClass = <CCINIClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct ObjectClass {}
impl DefaultConstructibleUnsafe for ObjectClass {
    unsafe fn default_constructor(this: *mut Self) {}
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
pub struct UnitClass {
    pub Type: UnitType,
    pub House: HousesType,
}
impl UnitClass {}
pub type anon_12 = u32;
pub const anon_12_UNIT_HEAP_CAPACITY: anon_12 = 32;
pub const anon_12_UNIT_HEAP_SLOT: anon_12 = 1024;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    FnPtrArg,
    VaArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
)]
pub union UnitHeapStorage {
    pub Bytes: [u8; 32768],
    pub Alignment: *mut ::libc::c_void,
}
impl Default for UnitHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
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
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Storage).write(<UnitHeapStorage>::default());
        (&raw mut (*this).FreeFlag).write([false; 32]);
        (&raw mut (*this).ActivePointers).write([std::ptr::null_mut(); 32]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_12_UNIT_HEAP_CAPACITY as i32)) {
                'for_body: {
                    (*this).FreeFlag[(index) as usize] = false;
                    (*this).ActivePointers[(index) as usize] = std::ptr::null_mut();
                }
                index.postfix_inc();
            }
        }
    }
}
impl Default for TFixedIHeapClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TFixedIHeapClass = <TFixedIHeapClass>::zero_init();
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
pub struct AbstractTypeClass {
    pub RTTI: RTTIType,
    pub ID: i32,
    pub IniName: [libc::c_char; 24],
    pub FullName: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut rtti: RTTIType,
        mut id: i32,
        mut name: i32,
        mut ini: *const libc::c_char,
    ) {
        (&raw mut (*this).RTTI).write(rtti);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 24]);
        (&raw mut (*this).FullName).write(name);
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 24]>();
            strncpy_23(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 24]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as libc::c_char);
    }
    pub unsafe fn Name(this: *const Self) -> *const libc::c_char {
        return ((*this).IniName).as_ptr();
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
)]
pub struct ObjectTypeClass {
    pub GraphicName: [libc::c_char; 256],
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
    pub ImageData: *const ::libc::c_void,
    pub DimensionData: *mut Rect,
    pub RadarIcon: *const ::libc::c_void,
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
        mut name: *const libc::c_char,
    ) {
        (&raw mut (*this).GraphicName).write([(0 as libc::c_char); 256]);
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
    pub unsafe fn Graphic_Name(this: *const Self) -> *const libc::c_char {
        if (((*this).GraphicName[(0) as usize] as i32) != (('\0' as libc::c_char) as i32)) {
            return ((*this).GraphicName).as_ptr();
        }
        return (unsafe { AbstractTypeClass::Name(this) });
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).ImageData;
    }
}
impl Default for ObjectTypeClass {
    fn default() -> Self {
        unsafe { <ObjectTypeClass>::zero_init() }
    }
}
impl ObjectTypeClass {}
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
pub struct TechnoTypeClass {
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
    pub CameoData: *const ::libc::c_void,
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
        mut ininame: *const libc::c_char,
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
    pub unsafe fn Get_Cameo_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).CameoData;
    }
    pub unsafe fn Max_Passengers(this: *const Self) -> i32 {
        return ((*this).MaxPassengers);
    }
}
impl TechnoTypeClass {}
impl TechnoTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TechnoReadIniCalls_14)).postfix_inc();
        return (*std::cell::LazyCell::force_mut(&mut *&raw mut TechnoReadIniAnswer_15));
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
pub struct UnitTypeClass {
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
        mut ininame: *const libc::c_char,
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
}
impl TFixedIHeapClass {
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
}
impl TFixedIHeapClass {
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
                                        'loop_: while ((shift) < ((*this).ActiveCount)) {
                                            'for_body: {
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
pub static mut Harvester_Dump_List_28: std::cell::LazyCell<[i32; 22]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 6, 5, 4, 3, 2, 1, 0,
        ]
    });
pub static mut Harvester_Load_List_29: std::cell::LazyCell<[i32; 9]> =
    std::cell::LazyCell::new(|| unsafe { [0, 1, 2, 3, 4, 5, 6, 7, 0] });
pub static mut Harvester_Load_Count_30: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 8 });
pub static mut UnitV2Launcher_31: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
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
    });
pub static mut UnitLTank_32: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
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
    });
pub static mut UnitMTank_33: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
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
    });
pub static mut UnitMTank2_34: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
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
    });
pub static mut UnitHTank_35: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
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
    });
pub static mut UnitMRJammer_36: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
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
    });
pub static mut UnitMGG_37: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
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
    });
pub static mut UnitArty_38: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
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
    });
pub static mut UnitHarvester_39: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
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
    });
pub static mut UnitMCV_40: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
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
    });
pub static mut UnitJeep_41: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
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
    });
pub static mut UnitAPC_42: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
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
    });
pub static mut UnitMineLayer_43: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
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
    });
pub static mut UnitConvoyTruck_44: std::cell::LazyCell<UnitTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: UnitTypeClass = <UnitTypeClass>::zero_init();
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
    });
impl UnitTypeClass {}
impl UnitTypeClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_13)),
            )
        }) as *mut ::libc::c_void);
    }
}
impl UnitTypeClass {
    pub unsafe fn operator_delete(mut pointer: *mut ::libc::c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_13)),
                (pointer as *mut UnitTypeClass),
            )
        });
    }
}
impl UnitTypeClass {
    pub unsafe fn Init_Heap() {
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitHTank_35)),
        )) as *mut UnitTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitMTank_33)),
        )) as *mut UnitTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitMTank2_34)),
        )) as *mut UnitTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitLTank_32)),
        )) as *mut UnitTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitAPC_42)),
        )) as *mut UnitTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitMineLayer_43)),
        )) as *mut UnitTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitJeep_41)),
        )) as *mut UnitTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitHarvester_39)),
        )) as *mut UnitTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitArty_38)),
        )) as *mut UnitTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitMRJammer_36)),
        )) as *mut UnitTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitMGG_37)),
        )) as *mut UnitTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitMCV_40)),
        )) as *mut UnitTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitV2Launcher_31)),
        )) as *mut UnitTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitConvoyTruck_44)),
        )) as *mut UnitTypeClass);
    }
}
impl UnitTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> UnitType {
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
}
impl UnitTypeClass {
    pub unsafe fn One_Time() {
        {
            let mut index: UnitType = UnitType_UNIT_FIRST;
            'loop_: while ((index as i32) < (UnitType_UNIT_COUNT as i32)) {
                'for_body: {
                    let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                    let mut buffer: [libc::c_char; 256] = [(0 as libc::c_char); 256];
                    let uclass: *const UnitTypeClass =
                        (unsafe { UnitTypeClass::As_Reference(index) });
                    object_unsafe!(file, CCFileClass);
                    let mut ptr: *const ::libc::c_void = std::ptr::null();
                    let mut largest: i32 = 0;
                    (unsafe {
                        sprintf_46(
                            buffer.as_mut_ptr(),
                            c"%sICON".as_ptr(),
                            Box::new([(unsafe {
                                ObjectTypeClass::Graphic_Name(&raw const (*uclass))
                            })
                            .into()]),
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
                            (unsafe { ObjectTypeClass::Graphic_Name(&raw const (*uclass)) }),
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
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut WakeShapes_24)).is_null() {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut WakeShapes_24)) =
                (unsafe { MFCD::Retrieve(c"WAKE.SHP".as_ptr()) });
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut TurretShapes_25)).is_null() {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TurretShapes_25)) =
                (unsafe { MFCD::Retrieve(c"TURR.SHP".as_ptr()) });
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut SamShapes_26)).is_null() {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SamShapes_26)) =
                (unsafe { MFCD::Retrieve(c"SSAM.SHP".as_ptr()) });
        }
        if (*std::cell::LazyCell::force_mut(&mut *&raw mut MGunShapes_27)).is_null() {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut MGunShapes_27)) =
                (unsafe { MFCD::Retrieve(c"MGUN.SHP".as_ptr()) });
        }
    }
}
impl UnitTypeClass {
    pub unsafe fn Create_And_Place(
        this: *const Self,
        mut cell: i16,
        mut house: HousesType,
    ) -> bool {
        let mut unit: *mut UnitClass = {
            let __p: *mut UnitClass = Box::leak(Box::new(<UnitClass>::zero_init()));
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
}
impl UnitTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self, mut house: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let __p: *mut UnitClass = Box::leak(Box::new(<UnitClass>::zero_init()));
            UnitClass::construct(__p, (*this).Type, (*(*house).Class).House);
            __p
        });
    }
}
impl UnitTypeClass {
    pub unsafe fn As_Reference(mut type_: UnitType) -> *mut UnitTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut UnitTypes_13)),
                (type_ as i32),
            )
        }));
    }
}
impl UnitTypeClass {
    pub unsafe fn Dimensions(this: *const Self, width: *mut i32, height: *mut i32) {
        (*width) = (((*this).MaxSize) - (((*this).MaxSize) / (4)));
        (*width) = (if ((*width) < (48)) { (*width) } else { (48) });
        (*height) = (((*this).MaxSize) - (((*this).MaxSize) / (4)));
        (*height) = (if ((*height) < (48)) { (*height) } else { (48) });
    }
}
impl UnitTypeClass {
    pub unsafe fn Max_Pips(this: *const Self) -> i32 {
        if (((*this).Type as i32) == (UnitType_UNIT_HARVESTER as i32)) {
            return (7);
        }
        if (((*this).Type as i32) == (UnitType_UNIT_MINELAYER as i32)) {
            return ((*this).MaxAmmo);
        }
        return (unsafe { TechnoTypeClass::Max_Passengers(this) });
    }
}
impl UnitTypeClass {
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
                    (*x) += ((*std::cell::LazyCell::force_mut(&mut *&raw mut _adjust_48))
                        [(index) as usize]
                        .X as i32);
                    (*y) += ((*std::cell::LazyCell::force_mut(&mut *&raw mut _adjust_48))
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
pub struct anon_47 {
    pub X: i8,
    pub Y: i8,
}
static mut _adjust_48: std::cell::LazyCell<[anon_47; 32]> = std::cell::LazyCell::new(|| unsafe {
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
});
impl UnitTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe { TechnoTypeClass::Read_INI(this, ini) }) {
            (*this).IsNoFireWhileMoving = ((unsafe {
                let _section: *const libc::c_char = ((*this).IniName.as_mut_ptr()).cast_const();
                let _defvalue: bool = ((*this).IsNoFireWhileMoving != 0);
                CCINIClass::Get_Bool(
                    &raw const (*ini),
                    _section,
                    c"NoMovingFire".as_ptr(),
                    _defvalue,
                )
            }) as u32);
            (*this).Speed = if (unsafe {
                let _section: *const libc::c_char = ((*this).IniName.as_mut_ptr()).cast_const();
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
impl UnitClass {
    pub unsafe fn construct(this: *mut Self, mut type_: UnitType, mut house: HousesType) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).House).write(house);
        let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataCreateCalls_16));
        if ((index) < (32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataCreateType_17))
                [(index) as usize] = (type_ as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataCreateHouse_18))
                [(index) as usize] = (house as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataCreateCalls_16)).postfix_inc();
    }
}
pub static mut Facing32_5: std::cell::LazyCell<[u8; 256]> = std::cell::LazyCell::new(|| unsafe {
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
});
pub static mut WakeShapes_24: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut TurretShapes_25: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut SamShapes_26: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut MGunShapes_27: std::cell::LazyCell<*const ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null() });
pub static mut UnitTypes_13: std::cell::LazyCell<TFixedIHeapClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass = <TFixedIHeapClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut TechnoReadIniCalls_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TechnoReadIniAnswer_15: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
pub static mut UdataCreateCalls_16: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UdataCreateType_17: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut UdataCreateHouse_18: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut UdataUnlimboCalls_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut UdataUnlimboType_20: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut UdataUnlimboCoord_21: std::cell::LazyCell<[u32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32; 32] });
pub static mut UdataUnlimboDir_22: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
impl UnitClass {}
impl UnitClass {
    pub unsafe fn Unlimbo(this: *mut Self, mut pos: u32, mut dir: DirType) -> bool {
        let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataUnlimboCalls_19));
        if ((index) < (32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataUnlimboType_20))
                [(index) as usize] = ((*this).Type as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataUnlimboCoord_21))
                [(index) as usize] = (pos as u32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataUnlimboDir_22))
                [(index) as usize] = (dir as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut UdataUnlimboCalls_19)).postfix_inc();
        return (true);
    }
}
pub unsafe fn stricmp_45(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_49((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_49((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_49((((*a) as u8) as i32)) })
        - (unsafe { tolower_49((((*b) as u8) as i32)) }));
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct Rect;
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct WeaponTypeClass;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Harvester_Dump_List_28);
    std::cell::LazyCell::force(&*&raw const Harvester_Load_List_29);
    std::cell::LazyCell::force(&*&raw const Harvester_Load_Count_30);
    std::cell::LazyCell::force(&*&raw const UnitV2Launcher_31);
    std::cell::LazyCell::force(&*&raw const UnitLTank_32);
    std::cell::LazyCell::force(&*&raw const UnitMTank_33);
    std::cell::LazyCell::force(&*&raw const UnitMTank2_34);
    std::cell::LazyCell::force(&*&raw const UnitHTank_35);
    std::cell::LazyCell::force(&*&raw const UnitMRJammer_36);
    std::cell::LazyCell::force(&*&raw const UnitMGG_37);
    std::cell::LazyCell::force(&*&raw const UnitArty_38);
    std::cell::LazyCell::force(&*&raw const UnitHarvester_39);
    std::cell::LazyCell::force(&*&raw const UnitMCV_40);
    std::cell::LazyCell::force(&*&raw const UnitJeep_41);
    std::cell::LazyCell::force(&*&raw const UnitAPC_42);
    std::cell::LazyCell::force(&*&raw const UnitMineLayer_43);
    std::cell::LazyCell::force(&*&raw const UnitConvoyTruck_44);
    std::cell::LazyCell::force(&*&raw const Facing32_5);
    std::cell::LazyCell::force(&*&raw const WakeShapes_24);
    std::cell::LazyCell::force(&*&raw const TurretShapes_25);
    std::cell::LazyCell::force(&*&raw const SamShapes_26);
    std::cell::LazyCell::force(&*&raw const MGunShapes_27);
    std::cell::LazyCell::force(&*&raw const UnitTypes_13);
    std::cell::LazyCell::force(&*&raw const TechnoReadIniCalls_14);
    std::cell::LazyCell::force(&*&raw const TechnoReadIniAnswer_15);
    std::cell::LazyCell::force(&*&raw const UdataCreateCalls_16);
    std::cell::LazyCell::force(&*&raw const UdataCreateType_17);
    std::cell::LazyCell::force(&*&raw const UdataCreateHouse_18);
    std::cell::LazyCell::force(&*&raw const UdataUnlimboCalls_19);
    std::cell::LazyCell::force(&*&raw const UdataUnlimboType_20);
    std::cell::LazyCell::force(&*&raw const UdataUnlimboCoord_21);
    std::cell::LazyCell::force(&*&raw const UdataUnlimboDir_22);
}
