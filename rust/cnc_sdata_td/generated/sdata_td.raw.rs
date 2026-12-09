extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type ArmorType = u8;
pub const ArmorType_ARMOR_NONE: ArmorType = 0;
pub const ArmorType_ARMOR_WOOD: ArmorType = 1;
pub const ArmorType_ARMOR_ALUMINUM: ArmorType = 2;
pub const ArmorType_ARMOR_STEEL: ArmorType = 3;
pub const ArmorType_ARMOR_CONCRETE: ArmorType = 4;
pub const ArmorType_ARMOR_COUNT: ArmorType = 5;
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
pub type TheaterType = libc::c_char;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
pub const TheaterType_THEATER_DESERT: TheaterType = 0;
pub const TheaterType_THEATER_JUNGLE: TheaterType = 1;
pub const TheaterType_THEATER_TEMPERATE: TheaterType = 2;
pub const TheaterType_THEATER_WINTER: TheaterType = 3;
pub const TheaterType_THEATER_COUNT: TheaterType = 4;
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
pub const WindowNumberType_WINDOW_CUSTOM: WindowNumberType = 6;
pub const WindowNumberType_WINDOW_VIRTUAL: WindowNumberType = 7;
pub type anon_4 = u32;
pub const anon_4_SHAPE_WIN_REL: anon_4 = 16;
pub unsafe fn Cell_Coord_6(mut cell: i16) -> u32 {
    return (((((((cell as i32) & (4032)) << (2)) | (128)) << (16)) as u32)
        | (((((((cell as i32) & (63)) << (1)) + (1)) << (7)) & (65535)) as u32));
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
pub struct MixFileClass {}
impl MixFileClass {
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
    pub IniName: [libc::c_char; 9],
    pub Name: i32,
}
impl AbstractTypeClass {
    pub unsafe fn construct(this: *mut Self, mut name: i32, mut ini: *const libc::c_char) {
        (&raw mut (*this).IniName).write([(0 as libc::c_char); 9]);
        (&raw mut (*this).Name).write(0_i32);
        (*this).Name = name;
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).IniName.as_mut_ptr();
            let ___n: usize = ::std::mem::size_of::<[libc::c_char; 9]>();
            strncpy_20(___dest, ini, ___n)
        });
        ((*this).IniName
            [((::std::mem::size_of::<[libc::c_char; 9]>() as usize).wrapping_sub(1_usize))]) =
            ('\0' as libc::c_char);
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
pub struct ObjectTypeClass {
    pub IsCrushable: u32,
    pub IsStealthy: u32,
    pub IsSelectable: u32,
    pub IsLegalTarget: u32,
    pub IsInsignificant: u32,
    pub IsImmune: u32,
    pub IsFlammable: u32,
    pub IsSentient: u32,
    pub Armor: ArmorType,
    pub MaxStrength: u16,
    pub ImageData: *const ::libc::c_void,
    pub RadarIcon: *const ::libc::c_void,
}
impl ObjectTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut is_sentient: bool,
        mut is_flammable: bool,
        mut is_crushable: bool,
        mut is_stealthy: bool,
        mut is_selectable: bool,
        mut is_legal_target: bool,
        mut is_insignificant: bool,
        mut is_immune: bool,
        mut fullname: i32,
        mut name: *const libc::c_char,
        mut armor: ArmorType,
        mut strength: u16,
    ) {
        (&raw mut (*this).IsCrushable).write(0_u32);
        (&raw mut (*this).IsStealthy).write(0_u32);
        (&raw mut (*this).IsSelectable).write(0_u32);
        (&raw mut (*this).IsLegalTarget).write(0_u32);
        (&raw mut (*this).IsInsignificant).write(0_u32);
        (&raw mut (*this).IsImmune).write(0_u32);
        (&raw mut (*this).IsFlammable).write(0_u32);
        (&raw mut (*this).IsSentient).write(0_u32);
        (&raw mut (*this).Armor).write(0_u8);
        (&raw mut (*this).MaxStrength).write(0_u16);
        (&raw mut (*this).ImageData).write(std::ptr::null());
        (&raw mut (*this).RadarIcon).write(std::ptr::null());
        (*this).IsSentient = (is_sentient as u32);
        (*this).IsFlammable = (is_flammable as u32);
        (*this).IsCrushable = (is_crushable as u32);
        (*this).IsStealthy = (is_stealthy as u32);
        (*this).IsSelectable = (is_selectable as u32);
        (*this).IsLegalTarget = (is_legal_target as u32);
        (*this).IsInsignificant = (is_insignificant as u32);
        (*this).IsImmune = (is_immune as u32);
        (*this).Armor = armor;
        (*this).MaxStrength = strength;
        (*this).ImageData = std::ptr::null();
    }
    pub unsafe fn Get_Image_Data(this: *const Self) -> *const ::libc::c_void {
        return (*this).ImageData;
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
pub struct SmudgeTypeClass {
    pub Type: SmudgeType,
    pub FullName: i32,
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
        (&raw mut (*this).Type).write((0 as libc::c_char));
        (&raw mut (*this).FullName).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).IsCrater).write(0_u32);
        (&raw mut (*this).IsBib).write(0_u32);
        (*this).IsBib = (isbib as u32);
        (*this).Width = width;
        (*this).Height = height;
        (*this).IsCrater = (iscrater as u32);
        (*this).Type = smudge;
    }
    pub unsafe fn As_Reference(mut type_: SmudgeType) -> *const SmudgeTypeClass {
        return &(*(*std::cell::LazyCell::force_mut(&mut *&raw mut Pointers_21))[(type_) as usize]);
    }
}
pub static mut Crater1_22: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER1,
                c"CR1".as_ptr(),
                70,
                1,
                1,
                false,
                true,
            );
            __v
        }
    });
pub static mut Crater2_23: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER2,
                c"CR2".as_ptr(),
                70,
                1,
                1,
                false,
                true,
            );
            __v
        }
    });
pub static mut Crater3_24: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER3,
                c"CR3".as_ptr(),
                70,
                1,
                1,
                false,
                true,
            );
            __v
        }
    });
pub static mut Crater4_25: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER4,
                c"CR4".as_ptr(),
                70,
                1,
                1,
                false,
                true,
            );
            __v
        }
    });
pub static mut Crater5_26: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER5,
                c"CR5".as_ptr(),
                70,
                1,
                1,
                false,
                true,
            );
            __v
        }
    });
pub static mut Crater6_27: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_CRATER6,
                c"CR6".as_ptr(),
                70,
                1,
                1,
                false,
                true,
            );
            __v
        }
    });
pub static mut Scorch1_28: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH1,
                c"SC1".as_ptr(),
                71,
                1,
                1,
                false,
                false,
            );
            __v
        }
    });
pub static mut Scorch2_29: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH2,
                c"SC2".as_ptr(),
                71,
                1,
                1,
                false,
                false,
            );
            __v
        }
    });
pub static mut Scorch3_30: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH3,
                c"SC3".as_ptr(),
                71,
                1,
                1,
                false,
                false,
            );
            __v
        }
    });
pub static mut Scorch4_31: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH4,
                c"SC4".as_ptr(),
                71,
                1,
                1,
                false,
                false,
            );
            __v
        }
    });
pub static mut Scorch5_32: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH5,
                c"SC5".as_ptr(),
                71,
                1,
                1,
                false,
                false,
            );
            __v
        }
    });
pub static mut Scorch6_33: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_SCORCH6,
                c"SC6".as_ptr(),
                71,
                1,
                1,
                false,
                false,
            );
            __v
        }
    });
pub static mut Bibx1_34: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_BIB1,
                c"BIB1".as_ptr(),
                228,
                4,
                2,
                true,
                false,
            );
            __v
        }
    });
pub static mut Bibx2_35: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_BIB2,
                c"BIB2".as_ptr(),
                228,
                3,
                2,
                true,
                false,
            );
            __v
        }
    });
pub static mut Bibx3_36: std::cell::LazyCell<SmudgeTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: SmudgeTypeClass = <SmudgeTypeClass>::zero_init();
            SmudgeTypeClass::construct(
                &raw mut __v,
                SmudgeType_SMUDGE_BIB3,
                c"BIB3".as_ptr(),
                228,
                2,
                2,
                true,
                false,
            );
            __v
        }
    });
static mut Pointers_21: std::cell::LazyCell<[*const SmudgeTypeClass; 15]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Crater1_22))
                as *const SmudgeTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Crater2_23))
                as *const SmudgeTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Crater3_24))
                as *const SmudgeTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Crater4_25))
                as *const SmudgeTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Crater5_26))
                as *const SmudgeTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Crater6_27))
                as *const SmudgeTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scorch1_28))
                as *const SmudgeTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scorch2_29))
                as *const SmudgeTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scorch3_30))
                as *const SmudgeTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scorch4_31))
                as *const SmudgeTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scorch5_32))
                as *const SmudgeTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Scorch6_33))
                as *const SmudgeTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bibx1_34))
                as *const SmudgeTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bibx2_35))
                as *const SmudgeTypeClass),
            ((&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Bibx3_36))
                as *const SmudgeTypeClass) as *const SmudgeTypeClass),
        ]
    });
impl SmudgeTypeClass {}
impl SmudgeTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> SmudgeType {
        if !(name).is_null() {
            {
                let mut index: SmudgeType = SmudgeType_SMUDGE_FIRST;
                'loop_: while ((index as i32) < (SmudgeType_SMUDGE_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_37(
                                (*(unsafe { SmudgeTypeClass::As_Reference(index) }))
                                    .IniName
                                    .as_ptr(),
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
        let mut ptr: *mut i16 = (&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut _occupy_38))
            [(0) as usize] as *mut i16);
        {
            let mut x: i32 = 0;
            'loop_: while ((x) < ((*this).Width)) {
                'for_body: {
                    {
                        let mut y: i32 = 0;
                        'loop_: while ((y) < ((*this).Height)) {
                            'for_body: {
                                (*ptr.postfix_inc()) = (((x) + ((y) * (64))) as i16);
                            }
                            y.postfix_inc();
                        }
                    }
                }
                x.postfix_inc();
            }
        }
        (*ptr) = 32767_i16;
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut _occupy_38)).as_mut_ptr())
            .cast_const();
    }
}
static mut _occupy_38: std::cell::LazyCell<[i16; 16]> =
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
                        (*(&raw const (*smudge).ImageData).cast_mut()) = (unsafe {
                            MixFileClass::Retrieve((fullname.as_mut_ptr()).cast_const())
                        });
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
            SmudgeClass::construct(__p, (*this).Type, (unsafe { Cell_Coord_6(cell) }));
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
    pub unsafe fn Create_One_Of(
        this: *const Self,
        mut _a0: *mut SmudgeTypeClass_HouseClass,
    ) -> *mut ObjectClass {
        return ({
            let __p: *mut SmudgeClass = Box::leak(Box::new(<SmudgeClass>::zero_init()));
            SmudgeClass::construct(__p, (*this).Type, (-1_i32 as u32));
            __p
        });
    }
}
impl SmudgeTypeClass {
    pub unsafe fn Draw_It(this: *const Self, mut x: i32, mut y: i32, mut data: i32) {
        let mut ptr: *const ::libc::c_void = (unsafe { ObjectTypeClass::Get_Image_Data(this) });
        if !(ptr).is_null() {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_5)) = true;
            (unsafe {
                CC_Draw_Shape_39(
                    ptr,
                    data,
                    x,
                    y,
                    WindowNumberType_WINDOW_TACTICAL,
                    (anon_4_SHAPE_WIN_REL as i32),
                )
            });
            (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_5)) = false;
        }
    }
}
impl SmudgeTypeClass {
    pub unsafe fn One_Time() {}
}
impl SmudgeClass {
    pub unsafe fn construct(this: *mut Self, mut type_: SmudgeType, mut pos: u32) {
        (&raw mut (*this).Type).write(type_);
        (&raw mut (*this).Pos).write(pos);
        let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataCreateCalls_17));
        if ((index) < (32)) {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataCreateType_18))
                [(index) as usize] = (type_ as i32);
            (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataCreateCoord_19))
                [(index) as usize] = (pos as u32);
        }
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataCreateCalls_17)).postfix_inc();
    }
}
pub static mut Theaters_2: std::cell::LazyCell<[TheaterDataType; 4]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            TheaterDataType {
                Name: std::mem::transmute(*b"DESERT\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"DESERT\0\0\0\0"),
                Suffix: std::mem::transmute(*b"DES\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"JUNGLE\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"JUNGLE\0\0\0\0"),
                Suffix: std::mem::transmute(*b"JUN\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"TEMPERATE\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"TEMPERAT\0\0"),
                Suffix: std::mem::transmute(*b"TEM\0"),
            },
            TheaterDataType {
                Name: std::mem::transmute(*b"WINTER\0\0\0\0\0\0\0\0\0\0"),
                Root: std::mem::transmute(*b"WINTER\0\0\0\0"),
                Suffix: std::mem::transmute(*b"WIN\0"),
            },
        ]
    });
pub static mut LastTheater_3: std::cell::LazyCell<TheaterType> =
    std::cell::LazyCell::new(|| unsafe { TheaterType_THEATER_NONE });
pub static mut IsTheaterShape_5: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut SdataDrawCalls_9: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SdataDrawShape_10: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataDrawNum_11: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataDrawX_12: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataDrawY_13: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataDrawWindow_14: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataDrawFlags_15: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataDrawTheater_16: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataCreateCalls_17: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut SdataCreateType_18: std::cell::LazyCell<[i32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 32] });
pub static mut SdataCreateCoord_19: std::cell::LazyCell<[u32; 32]> =
    std::cell::LazyCell::new(|| unsafe { [0_u32; 32] });
pub unsafe fn CC_Draw_Shape_39(
    mut shapefile: *const ::libc::c_void,
    mut shapenum: i32,
    mut x: i32,
    mut y: i32,
    mut window: WindowNumberType,
    mut flags: i32,
) {
    let mut index: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawCalls_9));
    if ((index) < (32)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawShape_10))[(index) as usize] =
            ((shapefile as usize) as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawNum_11))[(index) as usize] =
            shapenum;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawX_12))[(index) as usize] = x;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawY_13))[(index) as usize] = y;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawWindow_14))[(index) as usize] =
            (window as i32);
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawFlags_15))[(index) as usize] =
            flags;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawTheater_16))[(index) as usize] =
            if (*std::cell::LazyCell::force_mut(&mut *&raw mut IsTheaterShape_5)) {
                1
            } else {
                0
            };
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SdataDrawCalls_9)).postfix_inc();
}
impl SmudgeClass {}
pub unsafe fn stricmp_37(mut a: *const libc::c_char, mut b: *const libc::c_char) -> i32 {
    'loop_: while ((*a) != 0) && ((*b) != 0) {
        let mut ca: i32 = (unsafe { tolower_40((((*a) as u8) as i32)) });
        let mut cb: i32 = (unsafe { tolower_40((((*b) as u8) as i32)) });
        if ((ca) != (cb)) {
            return ((ca) - (cb));
        }
        a.postfix_inc();
        b.postfix_inc();
    }
    return ((unsafe { tolower_40((((*a) as u8) as i32)) })
        - (unsafe { tolower_40((((*b) as u8) as i32)) }));
}
#[derive(Clone, Copy, Default, VaArg, FnPtrArg)]
pub struct SmudgeTypeClass_HouseClass;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Crater1_22);
    std::cell::LazyCell::force(&*&raw const Crater2_23);
    std::cell::LazyCell::force(&*&raw const Crater3_24);
    std::cell::LazyCell::force(&*&raw const Crater4_25);
    std::cell::LazyCell::force(&*&raw const Crater5_26);
    std::cell::LazyCell::force(&*&raw const Crater6_27);
    std::cell::LazyCell::force(&*&raw const Scorch1_28);
    std::cell::LazyCell::force(&*&raw const Scorch2_29);
    std::cell::LazyCell::force(&*&raw const Scorch3_30);
    std::cell::LazyCell::force(&*&raw const Scorch4_31);
    std::cell::LazyCell::force(&*&raw const Scorch5_32);
    std::cell::LazyCell::force(&*&raw const Scorch6_33);
    std::cell::LazyCell::force(&*&raw const Bibx1_34);
    std::cell::LazyCell::force(&*&raw const Bibx2_35);
    std::cell::LazyCell::force(&*&raw const Bibx3_36);
    std::cell::LazyCell::force(&*&raw const Pointers_21);
    std::cell::LazyCell::force(&*&raw const Theaters_2);
    std::cell::LazyCell::force(&*&raw const LastTheater_3);
    std::cell::LazyCell::force(&*&raw const IsTheaterShape_5);
    std::cell::LazyCell::force(&*&raw const SdataDrawCalls_9);
    std::cell::LazyCell::force(&*&raw const SdataDrawShape_10);
    std::cell::LazyCell::force(&*&raw const SdataDrawNum_11);
    std::cell::LazyCell::force(&*&raw const SdataDrawX_12);
    std::cell::LazyCell::force(&*&raw const SdataDrawY_13);
    std::cell::LazyCell::force(&*&raw const SdataDrawWindow_14);
    std::cell::LazyCell::force(&*&raw const SdataDrawFlags_15);
    std::cell::LazyCell::force(&*&raw const SdataDrawTheater_16);
    std::cell::LazyCell::force(&*&raw const SdataCreateCalls_17);
    std::cell::LazyCell::force(&*&raw const SdataCreateType_18);
    std::cell::LazyCell::force(&*&raw const SdataCreateCoord_19);
}
