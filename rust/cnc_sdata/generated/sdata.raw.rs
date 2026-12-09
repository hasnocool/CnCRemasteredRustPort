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
pub type SmudgeType = libc::c_char;
pub const SmudgeType_SMUDGE_NONE: SmudgeType = -1;
pub const SmudgeType_SMUDGE_CRATER1: SmudgeType = 0;
pub const SmudgeType_SMUDGE_CRATER2: SmudgeType = 1;
pub const SmudgeType_SMUDGE_CRATER3: SmudgeType = 2;
pub const SmudgeType_SMUDGE_CRATER4: SmudgeType = 3;
pub const SmudgeType_SMUDGE_CRATER5: SmudgeType = 4;
pub const SmudgeType_SMUDGE_CRATER6: SmudgeType = 5;
pub const SmudgeType_SMUDGE_SCORCH1: SmudgeType = 6;
pub const SmudgeType_SMUDGE_SCORCH2: SmudgeType = 7;
pub const SmudgeType_SMUDGE_SCORCH3: SmudgeType = 8;
pub const SmudgeType_SMUDGE_SCORCH4: SmudgeType = 9;
pub const SmudgeType_SMUDGE_SCORCH5: SmudgeType = 10;
pub const SmudgeType_SMUDGE_SCORCH6: SmudgeType = 11;
pub const SmudgeType_SMUDGE_BIB1: SmudgeType = 12;
pub const SmudgeType_SMUDGE_BIB2: SmudgeType = 13;
pub const SmudgeType_SMUDGE_BIB3: SmudgeType = 14;
pub const SmudgeType_SMUDGE_COUNT: SmudgeType = 15;
pub const SmudgeType_SMUDGE_FIRST: SmudgeType = 0;
pub unsafe fn operator_inc_0(n: *mut SmudgeType) -> SmudgeType {
    (*n) = ((((*n) as i32) + (1)) as SmudgeType);
    return (*n);
}
pub unsafe fn operator_post_inc_1(n: *mut SmudgeType, mut _a1: i32) -> SmudgeType {
    let mut old: SmudgeType = (*n);
    (*n) = ((((*n) as i32) + (1)) as SmudgeType);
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
pub type WindowNumberType = u8;
pub const WindowNumberType_WINDOW_MAIN: WindowNumberType = 0;
pub const WindowNumberType_WINDOW_ERROR: WindowNumberType = 1;
pub const WindowNumberType_WINDOW_TACTICAL: WindowNumberType = 2;
pub const WindowNumberType_WINDOW_MENU: WindowNumberType = 3;
pub const WindowNumberType_WINDOW_SIDEBAR: WindowNumberType = 4;
pub const WindowNumberType_WINDOW_EDITOR: WindowNumberType = 5;
pub const WindowNumberType_WINDOW_PARTIAL: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 7;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 8;
pub type anon_4 = u32;
pub const anon_4_SHAPE_WIN_REL: anon_4 = 16;
pub unsafe fn Cell_Coord_6(mut cell: i16) -> u32 {
    let mut x: u32 = ((cell as u32) & (127_u32));
    let mut y: u32 = (((cell as u32) >> (7)) & (127_u32));
    return (((((y) << (8)) | (128_u32)) << (16)) | (((x) << (8)) | (128_u32)));
}
pub unsafe fn _makepath_7(
    mut path: *mut libc::c_char,
    mut _a1: *const libc::c_char,
    mut _a2: *const libc::c_char,
    mut name: *const libc::c_char,
    mut ext: *const libc::c_char,
) {
    (*path.offset((0) as isize)) = ('\0' as libc::c_char);
    (unsafe { strncat_8(path, name, (((260) - (1)) as usize)) });
    if (!(ext).is_null()) && ((*ext.offset((0) as isize)) != 0) {
        (unsafe {
            let ___dest: *mut libc::c_char = path;
            let ___n: usize =
                ((260_usize).wrapping_sub(libc::strlen((path).cast_const()))).wrapping_sub(1_usize);
            strncat_8(___dest, ext, ___n)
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
pub struct SmudgeClass {
    pub Type: SmudgeType,
    pub Pos: u32,
}
impl SmudgeClass {}
pub type anon_9 = u32;
pub const anon_9_SMUDGE_HEAP_CAPACITY: anon_9 = 32;
pub const anon_9_SMUDGE_HEAP_SLOT: anon_9 = 512;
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
pub union SmudgeHeapStorage {
    pub Bytes: [u8; 16384],
    pub Alignment: *mut ::libc::c_void,
}
impl Default for SmudgeHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass {
    Storage: SmudgeHeapStorage,
    FreeFlag: [bool; 32],
    ActivePointers: [*mut SmudgeTypeClass; 32],
    ActiveCount: i32,
}
impl TFixedIHeapClass {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut SmudgeTypeClass {
        return ((*this).ActivePointers[(index) as usize]);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Storage).write(<SmudgeHeapStorage>::default());
        (&raw mut (*this).FreeFlag).write([false; 32]);
        (&raw mut (*this).ActivePointers).write([std::ptr::null_mut(); 32]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_9_SMUDGE_HEAP_CAPACITY as i32)) {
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
            strncpy_22(___dest, ini, ___n)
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
pub struct SmudgeTypeClass {
    pub Type: SmudgeType,
    pub Width: i32,
    pub Height: i32,
    pub IsCrater: u32,
    pub IsBib: u32,
}
impl SmudgeTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut smudge: SmudgeType,
        mut ininame: *const libc::c_char,
        mut fullname: i32,
        mut width: i32,
        mut height: i32,
        mut isbib: bool,
        mut iscrater: bool,
    ) {
        (&raw mut (*this).Type).write(smudge);
        (&raw mut (*this).Width).write(width);
        (&raw mut (*this).Height).write(height);
        (&raw mut (*this).IsCrater).write((iscrater as u32));
        (&raw mut (*this).IsBib).write((isbib as u32));
    }
}
impl TFixedIHeapClass {
    pub unsafe fn Alloc(this: *mut Self) -> *mut SmudgeTypeClass {
        if (((*this).ActiveCount) < (anon_9_SMUDGE_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_9_SMUDGE_HEAP_CAPACITY as i32)) {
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
                let mut pointer: *mut SmudgeTypeClass =
                    (((*this).Storage.Bytes.as_mut_ptr().offset(
                        ((index) * (::std::mem::size_of::<SmudgeTypeClass>() as i32)) as isize,
                    )) as *mut SmudgeTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
}
impl TFixedIHeapClass {
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut SmudgeTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 = ((((((pointer as *mut u8) as usize
                - (*this).Storage.Bytes.as_mut_ptr() as usize)
                / ::std::mem::size_of::<u8>()) as i64)
                / ((::std::mem::size_of::<SmudgeTypeClass>() as i32) as i64))
                as i32);
            if ((index) >= (0)) && ((index) < (anon_9_SMUDGE_HEAP_CAPACITY as i32)) {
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
pub static mut Crater1_23: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER1,
                c"CR1".as_ptr(),
                49,
                1,
                1,
                false,
                true,
            );
            __v
        }
    });
pub static mut Crater2_24: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER2,
                c"CR2".as_ptr(),
                49,
                1,
                1,
                false,
                true,
            );
            __v
        }
    });
pub static mut Crater3_25: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER3,
                c"CR3".as_ptr(),
                49,
                1,
                1,
                false,
                true,
            );
            __v
        }
    });
pub static mut Crater4_26: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER4,
                c"CR4".as_ptr(),
                49,
                1,
                1,
                false,
                true,
            );
            __v
        }
    });
pub static mut Crater5_27: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER5,
                c"CR5".as_ptr(),
                49,
                1,
                1,
                false,
                true,
            );
            __v
        }
    });
pub static mut Crater6_28: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER6,
                c"CR6".as_ptr(),
                49,
                1,
                1,
                false,
                true,
            );
            __v
        }
    });
pub static mut Scorch1_29: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH1,
                c"SC1".as_ptr(),
                50,
                1,
                1,
                false,
                false,
            );
            __v
        }
    });
pub static mut Scorch2_30: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH2,
                c"SC2".as_ptr(),
                50,
                1,
                1,
                false,
                false,
            );
            __v
        }
    });
pub static mut Scorch3_31: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH3,
                c"SC3".as_ptr(),
                50,
                1,
                1,
                false,
                false,
            );
            __v
        }
    });
pub static mut Scorch4_32: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH4,
                c"SC4".as_ptr(),
                50,
                1,
                1,
                false,
                false,
            );
            __v
        }
    });
pub static mut Scorch5_33: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH5,
                c"SC5".as_ptr(),
                50,
                1,
                1,
                false,
                false,
            );
            __v
        }
    });
pub static mut Scorch6_34: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH6,
                c"SC6".as_ptr(),
                50,
                1,
                1,
                false,
                false,
            );
            __v
        }
    });
pub static mut Bibx1_35: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_BIB1,
                c"BIB1".as_ptr(),
                171,
                4,
                2,
                true,
                false,
            );
            __v
        }
    });
pub static mut Bibx2_36: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_BIB2,
                c"BIB2".as_ptr(),
                171,
                3,
                2,
                true,
                false,
            );
            __v
        }
    });
pub static mut Bibx3_37: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_BIB3,
                c"BIB3".as_ptr(),
                171,
                2,
                2,
                true,
                false,
            );
            __v
        }
    });
impl SmudgeTypeClass {}
impl SmudgeTypeClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypes_10)),
            )
        }) as *mut ::libc::c_void);
    }
}
impl SmudgeTypeClass {
    pub unsafe fn operator_delete(mut pointer: *mut ::libc::c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypes_10)),
                (pointer as *mut SmudgeTypeClass),
            )
        });
    }
}
impl SmudgeTypeClass {
    pub unsafe fn Init_Heap() {
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Crater1_23)),
        )) as *mut SmudgeTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Crater2_24)),
        )) as *mut SmudgeTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Crater3_25)),
        )) as *mut SmudgeTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Crater4_26)),
        )) as *mut SmudgeTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Crater5_27)),
        )) as *mut SmudgeTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Crater6_28)),
        )) as *mut SmudgeTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scorch1_29)),
        )) as *mut SmudgeTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scorch2_30)),
        )) as *mut SmudgeTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scorch3_31)),
        )) as *mut SmudgeTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scorch4_32)),
        )) as *mut SmudgeTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scorch5_33)),
        )) as *mut SmudgeTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Scorch6_34)),
        )) as *mut SmudgeTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Bibx1_35)),
        )) as *mut SmudgeTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Bibx2_36)),
        )) as *mut SmudgeTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Bibx3_37)),
        )) as *mut SmudgeTypeClass);
    }
}
impl SmudgeTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> SmudgeType {
        if !((name).is_null()) {
            {
                let mut index: SmudgeType = SmudgeType_SMUDGE_FIRST;
                'loop_: while ((index as i32) < (SmudgeType_SMUDGE_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_38(
                                ((*(unsafe { SmudgeTypeClass::As_Reference(index) }))
                                    .IniName
                                    .as_mut_ptr())
                                .cast_const(),
                                name,
                            )
                        }) == (0))
                        {
                            return (index);
                        }
                    }
                    (unsafe {
                        let _n: *mut SmudgeType = &mut index;
                        operator_post_inc_1(_n, 0)
                    });
                }
            }
        }
        return (SmudgeType_SMUDGE_NONE);
    }
}
impl SmudgeTypeClass {
    pub unsafe fn Occupy_List(this: *const Self, mut _a0: bool) -> *const i16 {
        let mut ptr: *mut i16 = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _occupy_39))
            [(0) as usize] as *mut i16);
        {
            let mut x: i32 = 0;
            'loop_: while ((x) < ((*this).Width)) {
                'for_body: {
                    {
                        let mut y: i32 = 0;
                        'loop_: while ((y) < ((*this).Height)) {
                            'for_body: {
                                (*ptr.postfix_inc()) = (((x) + ((y) * (128))) as i16);
                            }
                            y.postfix_inc();
                        }
                    }
                }
                x.postfix_inc();
            }
        }
        (*ptr) = 32767_i16;
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _occupy_39)).as_mut_ptr())
            .cast_const();
    }
}
static mut _occupy_39: std::cell::LazyCell<[i16; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i16; 16] });
impl SmudgeTypeClass {
    pub unsafe fn Init(mut theater: TheaterType) {
        if ((theater as i32)
            != ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastTheater_3)) as i32))
        {
            {
                let mut index: SmudgeType = SmudgeType_SMUDGE_FIRST;
                'loop_: while ((index as i32) < (SmudgeType_SMUDGE_COUNT as i32)) {
                    'for_body: {
                        let smudge: *const SmudgeTypeClass =
                            (unsafe { SmudgeTypeClass::As_Reference(index) });
                        let mut fullname: [libc::c_char; 512] = [(0 as libc::c_char); 512];
                        (unsafe {
                            _makepath_7(
                                fullname.as_mut_ptr(),
                                std::ptr::null(),
                                std::ptr::null(),
                                (*smudge).IniName.as_ptr(),
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Theaters_2))
                                    [(theater) as usize]
                                    .Suffix
                                    .as_ptr(),
                            )
                        });
                        (*(&raw const (*smudge).ImageData).cast_mut()) =
                            (unsafe { MFCD::Retrieve((fullname.as_mut_ptr()).cast_const()) });
                    }
                    (unsafe {
                        let _n: *mut SmudgeType = &mut index;
                        operator_post_inc_1(_n, 0)
                    });
                }
            }
        }
    }
}
impl SmudgeTypeClass {
    pub unsafe fn Create_And_Place(this: *const Self, mut cell: i16, mut _a1: HousesType) -> bool {
        if !({
            let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
            SmudgeClass::construct(
                __p,
                (*this).Type,
                (unsafe { Cell_Coord_6(cell) }),
                HousesType_HOUSE_NONE,
            );
            __p
        })
        .is_null()
        {
            return (true);
        }
        return (false);
    }
}
impl SmudgeTypeClass {
    pub unsafe fn Create_One_Of(this: *const Self, mut _a0: *mut HouseClass) -> *mut ObjectClass {
        return ({
            let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
            SmudgeClass::construct(__p, (*this).Type, (-1_i32 as u32), HousesType_HOUSE_NONE);
            __p
        });
    }
}
impl SmudgeTypeClass {
    pub unsafe fn Draw_It(this: *const Self, mut x: i32, mut y: i32, mut data: i32) {
        let mut ptr: *const ::libc::c_void = (unsafe { ObjectTypeClass::Get_Image_Data(this) });
        if !((ptr).is_null()) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_5)) = true;
            (unsafe {
                CC_Draw_Shape_40(
                    ptr,
                    data,
                    x,
                    y,
                    WindowNumberType_WINDOW_TACTICAL,
                    (anon_4_SHAPE_WIN_REL as i32),
                    std::ptr::null(),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_5)) = false;
        }
    }
}
impl SmudgeTypeClass {
    pub unsafe fn One_Time() {}
}
impl SmudgeTypeClass {
    pub unsafe fn As_Reference(mut type_: SmudgeType) -> *mut SmudgeTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut SmudgeTypes_10)),
                (type_ as i32),
            )
        }));
    }
}
impl SmudgeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut type_: SmudgeType,
        mut pos: u32,
        mut _a2: HousesType,
    ) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Pos).write(pos);
        let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataCreateCalls_19));
        if ((index) < (32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataCreateType_20))
                [(index) as usize] = (type_ as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataCreateCoord_21))
                [(index) as usize] = (pos as u32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataCreateCalls_19)).postfix_inc();
    }
}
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
pub static mut IsTheaterShape_5: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SdataDrawCalls_11: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SdataDrawShape_12: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataDrawNum_13: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataDrawX_14: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataDrawY_15: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataDrawWindow_16: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataDrawFlags_17: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataDrawTheater_18: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataCreateCalls_19: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SdataCreateType_20: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataCreateCoord_21: std::cell::LazyCell<[u32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32; 32] });
pub static mut SmudgeTypes_10: std::cell::LazyCell<TFixedIHeapClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: TFixedIHeapClass = <TFixedIHeapClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub unsafe fn CC_Draw_Shape_40(
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
    mut _a6: *const ::libc::c_void,
) {
    let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawCalls_11));
    if ((index) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawShape_12))[(index) as usize] =
            ((shapefile as usize) as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawNum_13))[(index) as usize] =
            shapenum;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawX_14))[(index) as usize] = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawY_15))[(index) as usize] = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawWindow_16))[(index) as usize] =
            (window as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawFlags_17))[(index) as usize] =
            flags;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawTheater_18))[(index) as usize] =
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_5)) {
                1
            } else {
                0
            };
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawCalls_11)).postfix_inc();
}
impl SmudgeClass {}
pub unsafe fn stricmp_38(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_41((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_41((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_41((((*a) as u8) as i32)) })
        - (unsafe { tolower_41((((*b) as u8) as i32)) }));
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct Rect;
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Crater1_23);
    std::cell::LazyCell::force(&*&raw const Crater2_24);
    std::cell::LazyCell::force(&*&raw const Crater3_25);
    std::cell::LazyCell::force(&*&raw const Crater4_26);
    std::cell::LazyCell::force(&*&raw const Crater5_27);
    std::cell::LazyCell::force(&*&raw const Crater6_28);
    std::cell::LazyCell::force(&*&raw const Scorch1_29);
    std::cell::LazyCell::force(&*&raw const Scorch2_30);
    std::cell::LazyCell::force(&*&raw const Scorch3_31);
    std::cell::LazyCell::force(&*&raw const Scorch4_32);
    std::cell::LazyCell::force(&*&raw const Scorch5_33);
    std::cell::LazyCell::force(&*&raw const Scorch6_34);
    std::cell::LazyCell::force(&*&raw const Bibx1_35);
    std::cell::LazyCell::force(&*&raw const Bibx2_36);
    std::cell::LazyCell::force(&*&raw const Bibx3_37);
    std::cell::LazyCell::force(&*&raw const Theaters_2);
    std::cell::LazyCell::force(&*&raw const LastTheater_3);
    std::cell::LazyCell::force(&*&raw const IsTheaterShape_5);
    std::cell::LazyCell::force(&*&raw const SdataDrawCalls_11);
    std::cell::LazyCell::force(&*&raw const SdataDrawShape_12);
    std::cell::LazyCell::force(&*&raw const SdataDrawNum_13);
    std::cell::LazyCell::force(&*&raw const SdataDrawX_14);
    std::cell::LazyCell::force(&*&raw const SdataDrawY_15);
    std::cell::LazyCell::force(&*&raw const SdataDrawWindow_16);
    std::cell::LazyCell::force(&*&raw const SdataDrawFlags_17);
    std::cell::LazyCell::force(&*&raw const SdataDrawTheater_18);
    std::cell::LazyCell::force(&*&raw const SdataCreateCalls_19);
    std::cell::LazyCell::force(&*&raw const SdataCreateType_20);
    std::cell::LazyCell::force(&*&raw const SdataCreateCoord_21);
    std::cell::LazyCell::force(&*&raw const SmudgeTypes_10);
}
