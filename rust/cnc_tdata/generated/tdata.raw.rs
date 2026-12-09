extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub type TerrainType = libc::c_char;
pub const TerrainType_TERRAIN_NONE: TerrainType = -1;
pub const TerrainType_TERRAIN_TREE1: TerrainType = 0;
pub const TerrainType_TERRAIN_TREE2: TerrainType = 1;
pub const TerrainType_TERRAIN_TREE3: TerrainType = 2;
pub const TerrainType_TERRAIN_TREE5: TerrainType = 3;
pub const TerrainType_TERRAIN_TREE6: TerrainType = 4;
pub const TerrainType_TERRAIN_TREE7: TerrainType = 5;
pub const TerrainType_TERRAIN_TREE8: TerrainType = 6;
pub const TerrainType_TERRAIN_TREE10: TerrainType = 7;
pub const TerrainType_TERRAIN_TREE11: TerrainType = 8;
pub const TerrainType_TERRAIN_TREE12: TerrainType = 9;
pub const TerrainType_TERRAIN_TREE13: TerrainType = 10;
pub const TerrainType_TERRAIN_TREE14: TerrainType = 11;
pub const TerrainType_TERRAIN_TREE15: TerrainType = 12;
pub const TerrainType_TERRAIN_TREE16: TerrainType = 13;
pub const TerrainType_TERRAIN_TREE17: TerrainType = 14;
pub const TerrainType_TERRAIN_CLUMP1: TerrainType = 15;
pub const TerrainType_TERRAIN_CLUMP2: TerrainType = 16;
pub const TerrainType_TERRAIN_CLUMP3: TerrainType = 17;
pub const TerrainType_TERRAIN_CLUMP4: TerrainType = 18;
pub const TerrainType_TERRAIN_CLUMP5: TerrainType = 19;
pub const TerrainType_TERRAIN_ICE01: TerrainType = 20;
pub const TerrainType_TERRAIN_ICE02: TerrainType = 21;
pub const TerrainType_TERRAIN_ICE03: TerrainType = 22;
pub const TerrainType_TERRAIN_ICE04: TerrainType = 23;
pub const TerrainType_TERRAIN_ICE05: TerrainType = 24;
pub const TerrainType_TERRAIN_BOXES01: TerrainType = 25;
pub const TerrainType_TERRAIN_BOXES02: TerrainType = 26;
pub const TerrainType_TERRAIN_BOXES03: TerrainType = 27;
pub const TerrainType_TERRAIN_BOXES04: TerrainType = 28;
pub const TerrainType_TERRAIN_BOXES05: TerrainType = 29;
pub const TerrainType_TERRAIN_BOXES06: TerrainType = 30;
pub const TerrainType_TERRAIN_BOXES07: TerrainType = 31;
pub const TerrainType_TERRAIN_BOXES08: TerrainType = 32;
pub const TerrainType_TERRAIN_BOXES09: TerrainType = 33;
pub const TerrainType_TERRAIN_MINE: TerrainType = 34;
pub const TerrainType_TERRAIN_COUNT: TerrainType = 35;
pub const TerrainType_TERRAIN_FIRST: TerrainType = 0;
pub unsafe fn operator_inc_0(n: *mut TerrainType) -> TerrainType {
    (*n) = ((((*n) as i32) + (1)) as TerrainType);
    return (*n);
}
pub unsafe fn operator_post_inc_1(n: *mut TerrainType, mut _a1: i32) -> TerrainType {
    let mut old: TerrainType = (*n);
    (*n) = ((((*n) as i32) + (1)) as TerrainType);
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
pub struct TheaterDataType {
    pub Name: [libc::c_char; 16],
    pub Root: [libc::c_char; 10],
    pub Suffix: [libc::c_char; 4],
}
pub unsafe fn Pixel_To_Lepton_5(mut pixel: i32) -> u16 {
    return ((((((pixel) * (256)) + ((24) / (2)))
        - (if ((pixel) < (0)) { ((24) - (1)) } else { 0 }))
        / (24)) as u16);
}
pub unsafe fn XY_Coord_6(mut x: u16, mut y: u16) -> u32 {
    return ((((y as u32) << (16)) | (x as u32)) as u32);
}
pub unsafe fn XYP_COORD_7(mut x: i32, mut y: i32) -> u32 {
    return (unsafe {
        let _x: u16 = (unsafe { Pixel_To_Lepton_5(x) });
        let _y: u16 = (unsafe { Pixel_To_Lepton_5(y) });
        XY_Coord_6(_x, _y)
    });
}
pub unsafe fn Coord_Whole_8(mut coord: u32) -> u32 {
    return (((coord) & (4278255360_u32)) as u32);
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
pub struct TerrainClass {
    pub Type: TerrainType,
    pub Cell: i16,
}
impl TerrainClass {}
pub type anon_11 = u32;
pub const anon_11_TERRAIN_HEAP_CAPACITY: anon_11 = 64;
pub const anon_11_TERRAIN_HEAP_SLOT: anon_11 = 512;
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
pub union TerrainHeapStorage {
    pub Bytes: [u8; 32768],
    pub Alignment: *mut ::libc::c_void,
}
impl Default for TerrainHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass {
    Storage: TerrainHeapStorage,
    FreeFlag: [bool; 64],
    ActivePointers: [*mut TerrainTypeClass; 64],
    ActiveCount: i32,
}
impl TFixedIHeapClass {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut TerrainTypeClass {
        return ((*this).ActivePointers[(index) as usize]);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Storage).write(<TerrainHeapStorage>::default());
        (&raw mut (*this).FreeFlag).write([false; 64]);
        (&raw mut (*this).ActivePointers).write([std::ptr::null_mut(); 64]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_11_TERRAIN_HEAP_CAPACITY as i32)) {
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
            strncpy_21(___dest, ini, ___n)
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
pub struct TerrainTypeClass {
    pub Type: TerrainType,
    pub CenterBase: u32,
    pub Theater: i32,
    pub IsWaterBased: u32,
    Occupy: *const i16,
    Overlap: *const i16,
}
impl TerrainTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut terrain: TerrainType,
        mut theater: i32,
        mut centerbase: u32,
        mut is_immune: bool,
        mut is_water: bool,
        mut ininame: *const libc::c_char,
        mut fullname: i32,
        mut occupy: *const i16,
        mut overlap: *const i16,
    ) {
        (&raw mut (*this).Type).write(terrain);
        (&raw mut (*this).CenterBase).write(centerbase);
        (&raw mut (*this).Theater).write(theater);
        (&raw mut (*this).IsWaterBased).write((is_water as u32));
        (&raw mut (*this).Occupy).write(occupy);
        (&raw mut (*this).Overlap).write(overlap);
        (*this).MaxStrength = 800_u16;
        (*this).Armor = ArmorType_ARMOR_WOOD;
    }
}
impl TFixedIHeapClass {
    pub unsafe fn Alloc(this: *mut Self) -> *mut TerrainTypeClass {
        if (((*this).ActiveCount) < (anon_11_TERRAIN_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_11_TERRAIN_HEAP_CAPACITY as i32)) {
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
                let mut pointer: *mut TerrainTypeClass =
                    (((*this).Storage.Bytes.as_mut_ptr().offset(
                        ((index) * (::std::mem::size_of::<TerrainTypeClass>() as i32)) as isize,
                    )) as *mut TerrainTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
}
impl TFixedIHeapClass {
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut TerrainTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 = ((((((pointer as *mut u8) as usize
                - (*this).Storage.Bytes.as_mut_ptr() as usize)
                / ::std::mem::size_of::<u8>()) as i64)
                / ((::std::mem::size_of::<TerrainTypeClass>() as i32) as i64))
                as i32);
            if ((index) >= (0)) && ((index) < (anon_11_TERRAIN_HEAP_CAPACITY as i32)) {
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
pub static mut _List000011101000_22: std::cell::LazyCell<[i16; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            128_i16,
            (((128) + (1)) as i16),
            (((128) + (2)) as i16),
            (((128) * (2)) as i16),
            32767_i16,
        ]
    });
pub static mut _List000110_23: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [128_i16, (((128) + (1)) as i16), 32767_i16] });
pub static mut _List001011100110_24: std::cell::LazyCell<[i16; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            2_i16,
            128_i16,
            (((128) + (1)) as i16),
            (((128) + (2)) as i16),
            ((((128) * (2)) + (1)) as i16),
            ((((128) * (2)) + (2)) as i16),
            32767_i16,
        ]
    });
pub static mut _List0010_25: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [128_i16, 32767_i16] });
pub static mut _List0011_26: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [128_i16, (((128) + (1)) as i16), 32767_i16] });
pub static mut _List001_27: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [2_i16, 32767_i16] });
pub static mut _List010110_28: std::cell::LazyCell<[i16; 4]> =
    std::cell::LazyCell::new(|| unsafe { [1_i16, 128_i16, (((128) + (1)) as i16), 32767_i16] });
pub static mut _List01_29: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [1_i16, 32767_i16] });
pub static mut _List11_30: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 32767_i16] });
pub static mut _List1001_31: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, (((128) + (1)) as i16), 32767_i16] });
pub static mut _List1010_32: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 128_i16, 32767_i16] });
pub static mut _List101001_33: std::cell::LazyCell<[i16; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 2_i16, (((128) + (2)) as i16), 32767_i16] });
pub static mut _List10_34: std::cell::LazyCell<[i16; 2]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 32767_i16] });
pub static mut _List110000011001_35: std::cell::LazyCell<[i16; 6]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_i16,
            1_i16,
            (((128) + (3)) as i16),
            (((128) * (2)) as i16),
            ((((128) * (2)) + (3)) as i16),
            32767_i16,
        ]
    });
pub static mut _List110001_36: std::cell::LazyCell<[i16; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, (((128) + (2)) as i16), 32767_i16] });
pub static mut _List1100_37: std::cell::LazyCell<[i16; 3]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, 32767_i16] });
pub static mut _List110110_38: std::cell::LazyCell<[i16; 5]> =
    std::cell::LazyCell::new(|| unsafe {
        [0_i16, 1_i16, 128_i16, (((128) + (1)) as i16), 32767_i16]
    });
pub static mut _List1101_39: std::cell::LazyCell<[i16; 4]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16, 1_i16, (((128) + (1)) as i16), 32767_i16] });
pub static mut _List1111_40: std::cell::LazyCell<[i16; 5]> = std::cell::LazyCell::new(|| unsafe {
    [0_i16, 1_i16, 128_i16, (((128) + (1)) as i16), 32767_i16]
});
pub static mut _List111000010110_41: std::cell::LazyCell<[i16; 7]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            0_i16,
            1_i16,
            2_i16,
            (((128) + (3)) as i16),
            ((((128) * (2)) + (1)) as i16),
            ((((128) * (2)) + (2)) as i16),
            32767_i16,
        ]
    });
pub static mut Mine_42: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_MINE,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"MINE".as_ptr(),
                505,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_34)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Boxes01_43: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES01,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES01".as_ptr(),
                220,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_34)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Boxes02_44: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES02,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES02".as_ptr(),
                220,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_34)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Boxes03_45: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES03,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES03".as_ptr(),
                220,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_34)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Boxes04_46: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES04,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES04".as_ptr(),
                220,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_34)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Boxes05_47: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES05,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES05".as_ptr(),
                220,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_34)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Boxes06_48: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES06,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES06".as_ptr(),
                220,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_34)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Boxes07_49: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES07,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES07".as_ptr(),
                220,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_34)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Boxes08_50: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES08,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES08".as_ptr(),
                220,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_34)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Boxes09_51: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_BOXES09,
                ((1) << (TheaterType_THEATER_INTERIOR as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                false,
                c"BOXES09".as_ptr(),
                220,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_34)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Ice01_52: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ICE01,
                ((1) << (TheaterType_THEATER_SNOW as i32)),
                (unsafe { XYP_COORD_7(24, 24) }),
                true,
                true,
                c"ICE01".as_ptr(),
                480,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1111_40)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Ice02_53: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ICE02,
                ((1) << (TheaterType_THEATER_SNOW as i32)),
                (unsafe { XYP_COORD_7(12, 24) }),
                true,
                true,
                c"ICE02".as_ptr(),
                480,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1010_32)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Ice03_54: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ICE03,
                ((1) << (TheaterType_THEATER_SNOW as i32)),
                (unsafe { XYP_COORD_7(24, 12) }),
                true,
                true,
                c"ICE03".as_ptr(),
                480,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List11_30)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Ice04_55: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ICE04,
                ((1) << (TheaterType_THEATER_SNOW as i32)),
                (unsafe { XYP_COORD_7(12, 12) }),
                true,
                true,
                c"ICE04".as_ptr(),
                480,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_34)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Ice05_56: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_ICE05,
                ((1) << (TheaterType_THEATER_SNOW as i32)),
                (unsafe { XYP_COORD_7(12, 12) }),
                true,
                true,
                c"ICE05".as_ptr(),
                480,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_34)).as_ptr(),
                std::ptr::null(),
            );
            __v
        }
    });
pub static mut Tree1Class_57: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE1,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(11, 41) }),
                false,
                false,
                c"T01".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_25)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_31)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree2Class_58: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE2,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(11, 44) }),
                false,
                false,
                c"T02".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_25)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_31)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree3Class_59: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE3,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(12, 45) }),
                false,
                false,
                c"T03".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_25)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_31)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree5Class_60: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE5,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(15, 41) }),
                false,
                false,
                c"T05".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_25)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_31)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree6Class_61: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE6,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(16, 37) }),
                false,
                false,
                c"T06".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_25)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_31)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree7Class_62: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE7,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(15, 41) }),
                false,
                false,
                c"T07".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_25)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_31)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree8Class_63: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE8,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(14, 22) }),
                false,
                false,
                c"T08".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List10_34)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List01_29)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree10Class_64: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE10,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(25, 43) }),
                false,
                false,
                c"T10".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0011_26)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1100_37)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree11Class_65: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE11,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(23, 44) }),
                false,
                false,
                c"T11".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0011_26)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1100_37)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree12Class_66: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE12,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(14, 36) }),
                false,
                false,
                c"T12".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_25)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_31)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree13Class_67: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE13,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(19, 40) }),
                false,
                false,
                c"T13".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_25)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1101_39)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree14Class_68: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE14,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(19, 40) }),
                false,
                false,
                c"T14".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0011_26)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1100_37)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree15Class_69: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE15,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(19, 40) }),
                false,
                false,
                c"T15".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0011_26)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1100_37)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree16Class_70: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE16,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(13, 36) }),
                false,
                false,
                c"T16".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_25)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_31)).as_ptr(),
            );
            __v
        }
    });
pub static mut Tree17Class_71: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_TREE17,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(18, 44) }),
                false,
                false,
                c"T17".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List0010_25)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List1001_31)).as_ptr(),
            );
            __v
        }
    });
pub static mut Clump1Class_72: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP1,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(28, 41) }),
                true,
                false,
                c"TC01".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List000110_23)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List110001_36)).as_ptr(),
            );
            __v
        }
    });
pub static mut Clump2Class_73: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP2,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(38, 41) }),
                true,
                false,
                c"TC02".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List010110_28)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List101001_33)).as_ptr(),
            );
            __v
        }
    });
pub static mut Clump3Class_74: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP3,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(33, 35) }),
                true,
                false,
                c"TC03".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List110110_38)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List001_27)).as_ptr(),
            );
            __v
        }
    });
pub static mut Clump4Class_75: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP4,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(44, 49) }),
                true,
                false,
                c"TC04".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List000011101000_22)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List111000010110_41)).as_ptr(),
            );
            __v
        }
    });
pub static mut Clump5Class_76: std::cell::LazyCell<TerrainTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TerrainTypeClass = <TerrainTypeClass>::zero_init();
            TerrainTypeClass::construct(
                &raw mut __v,
                TerrainType_TERRAIN_CLUMP5,
                (((1) << (TheaterType_THEATER_TEMPERATE as i32))
                    | ((1) << (TheaterType_THEATER_SNOW as i32))),
                (unsafe { XYP_COORD_7(49, 58) }),
                true,
                false,
                c"TC05".as_ptr(),
                24,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List001011100110_24)).as_ptr(),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut _List110000011001_35)).as_ptr(),
            );
            __v
        }
    });
impl TerrainTypeClass {}
impl TerrainTypeClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTypes_12)),
            )
        }) as *mut ::libc::c_void);
    }
}
impl TerrainTypeClass {
    pub unsafe fn operator_delete(mut pointer: *mut ::libc::c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTypes_12)),
                (pointer as *mut TerrainTypeClass),
            )
        });
    }
}
impl TerrainTypeClass {
    pub unsafe fn Init_Heap() {
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree1Class_57)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree2Class_58)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree3Class_59)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree5Class_60)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree6Class_61)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree7Class_62)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree8Class_63)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree10Class_64)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree11Class_65)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree12Class_66)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree13Class_67)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree14Class_68)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree15Class_69)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree16Class_70)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Tree17Class_71)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Clump1Class_72)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Clump2Class_73)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Clump3Class_74)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Clump4Class_75)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Clump5Class_76)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Ice01_52)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Ice02_53)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Ice03_54)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Ice04_55)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Ice05_56)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Boxes01_43)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Boxes02_44)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Boxes03_45)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Boxes04_46)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Boxes05_47)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Boxes06_48)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Boxes07_49)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Boxes08_50)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Boxes09_51)),
        )) as *mut TerrainTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Mine_42)),
        )) as *mut TerrainTypeClass);
    }
}
impl TerrainTypeClass {
    pub unsafe fn One_Time() {}
}
impl TerrainTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_3)) as i32))
        {
            {
                let mut index: TerrainType = TerrainType_TERRAIN_FIRST;
                'loop_: while ((index as i32) < (TerrainType_TERRAIN_COUNT as i32)) {
                    'for_body: {
                        let terrain: *const TerrainTypeClass =
                            (unsafe { TerrainTypeClass::As_Reference(index) });
                        let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                        (*(&raw const (*terrain).ImageData).cast_mut()) = std::ptr::null();
                        if ((((*terrain).Theater) & ((1) << (theater as i32))) != 0) {
                            (unsafe {
                                _makepath_9(
                                    fullname.as_mut_ptr(),
                                    std::ptr::null(),
                                    std::ptr::null(),
                                    (*terrain).IniName.as_ptr(),
                                    (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_2))
                                        [(theater) as usize]
                                        .Suffix
                                        .as_ptr(),
                                )
                            });
                            (*(&raw const (*terrain).ImageData).cast_mut()) =
                                (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_4)) =
                                true;
                            if !(((*terrain).RadarIcon).is_null()) {
                                {
                                    let __p = ((*terrain).RadarIcon as *mut libc::c_char);
                                    if !__p.is_null() {
                                        ::std::mem::drop(Box::from_raw(
                                            ::std::slice::from_raw_parts_mut(
                                                __p,
                                                libcc2rs::malloc_usable_size(
                                                    __p as *mut ::libc::c_void,
                                                ) / ::std::mem::size_of::<libc::c_char>(),
                                            ),
                                        ))
                                    }
                                };
                            }
                            (*(&raw const (*terrain).RadarIcon).cast_mut()) = (unsafe {
                                Get_Radar_Icon_77(
                                    (unsafe {
                                        ObjectTypeClass::Get_Image_Data(&raw const (*terrain))
                                    }),
                                    0,
                                    1,
                                    3,
                                )
                            });
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_4)) =
                                false;
                        }
                    }
                    (unsafe {
                        let _n: *mut TerrainType = &mut index;
                        operator_post_inc_1(_n, 0)
                    });
                }
            }
        }
    }
}
impl TerrainTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> TerrainType {
        let mut index: TerrainType = (0 as libc::c_char);
        if !((name).is_null()) {
            index = TerrainType_TERRAIN_FIRST;
            'loop_: while ((index as i32) < (TerrainType_TERRAIN_COUNT as i32)) {
                'for_body: {
                    if ((unsafe {
                        stricmp_78(
                            name,
                            ((*(unsafe { TerrainTypeClass::As_Reference(index) }))
                                .IniName
                                .as_mut_ptr())
                            .cast_const(),
                        )
                    }) == (0))
                    {
                        return (index);
                    }
                }
                (unsafe {
                    let _n: *mut TerrainType = &mut index;
                    operator_post_inc_1(_n, 0)
                });
            }
        }
        return (TerrainType_TERRAIN_NONE);
    }
}
impl TerrainTypeClass {
    pub unsafe fn Create_And_Place(this: *const Self, mut cell: i16, mut _a1: HousesType) -> bool {
        if !({
            let __p: *mut TerrainClass = Box::leak(Box::new(<TerrainClass>::zero_init()));
            TerrainClass::construct(__p, (*this).Type, cell);
            __p
        })
        .is_null()
        {
            return (true);
        }
        return (false);
    }
}
impl TerrainTypeClass {
    pub unsafe fn Create_One_Of(
        this: *const Self,
        mut _a0: *mut TerrainTypeClass_HouseClass,
    ) -> *mut ObjectClass {
        return ({
            let __p: *mut TerrainClass = Box::leak(Box::new(<TerrainClass>::zero_init()));
            TerrainClass::construct(__p, (*this).Type, (-1_i32 as i16));
            __p
        });
    }
}
impl TerrainTypeClass {
    pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        if !(((*this).Occupy).is_null()) {
            return ((*this).Occupy);
        };
        return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _simple_79))[(0) as usize]
            as *const i16);
    }
}
static mut _simple_79: std::cell::LazyCell<[i16; 1]> =
    std::cell::LazyCell::new(|| unsafe { [32767_i16] });
impl TerrainTypeClass {
    pub unsafe fn Overlap_List(this: *const Self) -> *const i16 {
        if !(((*this).Overlap).is_null()) {
            return ((*this).Overlap);
        };
        return (&(*std::cell::LazyCell::force_mut(&mut *&raw mut _simple_80))[(0) as usize]
            as *const i16);
    }
}
static mut _simple_80: std::cell::LazyCell<[i16; 1]> =
    std::cell::LazyCell::new(|| unsafe { [32767_i16] });
impl TerrainTypeClass {
    pub unsafe fn As_Reference(mut type_: TerrainType) -> *mut TerrainTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut TerrainTypes_12)),
                (type_ as i32),
            )
        }));
    }
}
impl TerrainTypeClass {
    pub unsafe fn Coord_Fixup(this: *const Self, mut coord: u32) -> u32 {
        return (unsafe { Coord_Whole_8(coord) });
    }
}
impl TerrainClass {
    pub unsafe fn construct(this: *mut Self, mut type_: TerrainType, mut cell: i16) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Cell).write(cell);
        let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataCreateCalls_18));
        if ((index) < (32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataCreateType_19))
                [(index) as usize] = (type_ as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataCreateCell_20))
                [(index) as usize] = (cell as i32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataCreateCalls_18)).postfix_inc();
    }
}
pub static mut TerrainTypes_12: std::cell::LazyCell<TFixedIHeapClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass = <TFixedIHeapClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut Theaters_2: std::cell::LazyCell<[TheaterDataType; 3]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            TheaterDataType {
                Name: std::mem::transmute(*b"TEMPERATE\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"TEMPERAT\0\0"),
                Suffix: std::mem::transmute(*b"TEM\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"SNOW\0\0\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"SNOW\0\0\0\0\0\0"),
                Suffix: std::mem::transmute(*b"SNO\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"INTERIOR\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"INTERIOR\0\0"),
                Suffix: std::mem::transmute(*b"INT\0"),
            },
        ]
    });
pub static mut LastTheater_3: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
pub static mut IsTheaterShape_4: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut TdataRadarCalls_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TdataRadarShape_14: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut TdataRadarNum_15: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut TdataRadarFrames_16: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut TdataRadarZoom_17: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut TdataCreateCalls_18: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut TdataCreateType_19: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut TdataCreateCell_20: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub unsafe fn Get_Radar_Icon_77(
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut frames: i32,
    mut zoomfactor: i32,
) -> *const ::libc::c_void {
    let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataRadarCalls_13));
    if ((index) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataRadarShape_14))[(index) as usize] =
            ((shapefile as usize) as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataRadarNum_15))[(index) as usize] =
            shapenum;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataRadarFrames_16))[(index) as usize] =
            frames;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataRadarZoom_17))[(index) as usize] =
            zoomfactor;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut TdataRadarCalls_13)).postfix_inc();
    return std::ptr::null();
}
impl TerrainClass {}
pub unsafe fn stricmp_78(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_81((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_81((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_81((((*a) as u8) as i32)) })
        - (unsafe { tolower_81((((*b) as u8) as i32)) }));
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct Rect;
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct TerrainTypeClass_HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const _List000011101000_22);
    std::cell::LazyCell::force(&*&raw const _List000110_23);
    std::cell::LazyCell::force(&*&raw const _List001011100110_24);
    std::cell::LazyCell::force(&*&raw const _List0010_25);
    std::cell::LazyCell::force(&*&raw const _List0011_26);
    std::cell::LazyCell::force(&*&raw const _List001_27);
    std::cell::LazyCell::force(&*&raw const _List010110_28);
    std::cell::LazyCell::force(&*&raw const _List01_29);
    std::cell::LazyCell::force(&*&raw const _List11_30);
    std::cell::LazyCell::force(&*&raw const _List1001_31);
    std::cell::LazyCell::force(&*&raw const _List1010_32);
    std::cell::LazyCell::force(&*&raw const _List101001_33);
    std::cell::LazyCell::force(&*&raw const _List10_34);
    std::cell::LazyCell::force(&*&raw const _List110000011001_35);
    std::cell::LazyCell::force(&*&raw const _List110001_36);
    std::cell::LazyCell::force(&*&raw const _List1100_37);
    std::cell::LazyCell::force(&*&raw const _List110110_38);
    std::cell::LazyCell::force(&*&raw const _List1101_39);
    std::cell::LazyCell::force(&*&raw const _List1111_40);
    std::cell::LazyCell::force(&*&raw const _List111000010110_41);
    std::cell::LazyCell::force(&*&raw const Mine_42);
    std::cell::LazyCell::force(&*&raw const Boxes01_43);
    std::cell::LazyCell::force(&*&raw const Boxes02_44);
    std::cell::LazyCell::force(&*&raw const Boxes03_45);
    std::cell::LazyCell::force(&*&raw const Boxes04_46);
    std::cell::LazyCell::force(&*&raw const Boxes05_47);
    std::cell::LazyCell::force(&*&raw const Boxes06_48);
    std::cell::LazyCell::force(&*&raw const Boxes07_49);
    std::cell::LazyCell::force(&*&raw const Boxes08_50);
    std::cell::LazyCell::force(&*&raw const Boxes09_51);
    std::cell::LazyCell::force(&*&raw const Ice01_52);
    std::cell::LazyCell::force(&*&raw const Ice02_53);
    std::cell::LazyCell::force(&*&raw const Ice03_54);
    std::cell::LazyCell::force(&*&raw const Ice04_55);
    std::cell::LazyCell::force(&*&raw const Ice05_56);
    std::cell::LazyCell::force(&*&raw const Tree1Class_57);
    std::cell::LazyCell::force(&*&raw const Tree2Class_58);
    std::cell::LazyCell::force(&*&raw const Tree3Class_59);
    std::cell::LazyCell::force(&*&raw const Tree5Class_60);
    std::cell::LazyCell::force(&*&raw const Tree6Class_61);
    std::cell::LazyCell::force(&*&raw const Tree7Class_62);
    std::cell::LazyCell::force(&*&raw const Tree8Class_63);
    std::cell::LazyCell::force(&*&raw const Tree10Class_64);
    std::cell::LazyCell::force(&*&raw const Tree11Class_65);
    std::cell::LazyCell::force(&*&raw const Tree12Class_66);
    std::cell::LazyCell::force(&*&raw const Tree13Class_67);
    std::cell::LazyCell::force(&*&raw const Tree14Class_68);
    std::cell::LazyCell::force(&*&raw const Tree15Class_69);
    std::cell::LazyCell::force(&*&raw const Tree16Class_70);
    std::cell::LazyCell::force(&*&raw const Tree17Class_71);
    std::cell::LazyCell::force(&*&raw const Clump1Class_72);
    std::cell::LazyCell::force(&*&raw const Clump2Class_73);
    std::cell::LazyCell::force(&*&raw const Clump3Class_74);
    std::cell::LazyCell::force(&*&raw const Clump4Class_75);
    std::cell::LazyCell::force(&*&raw const Clump5Class_76);
    std::cell::LazyCell::force(&*&raw const TerrainTypes_12);
    std::cell::LazyCell::force(&*&raw const Theaters_2);
    std::cell::LazyCell::force(&*&raw const LastTheater_3);
    std::cell::LazyCell::force(&*&raw const IsTheaterShape_4);
    std::cell::LazyCell::force(&*&raw const TdataRadarCalls_13);
    std::cell::LazyCell::force(&*&raw const TdataRadarShape_14);
    std::cell::LazyCell::force(&*&raw const TdataRadarNum_15);
    std::cell::LazyCell::force(&*&raw const TdataRadarFrames_16);
    std::cell::LazyCell::force(&*&raw const TdataRadarZoom_17);
    std::cell::LazyCell::force(&*&raw const TdataCreateCalls_18);
    std::cell::LazyCell::force(&*&raw const TdataCreateType_19);
    std::cell::LazyCell::force(&*&raw const TdataCreateCell_20);
}
