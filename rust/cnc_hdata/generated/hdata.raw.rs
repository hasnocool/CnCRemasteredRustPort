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
pub type PlayerColorType = libc::c_char;
pub const PlayerColorType_PCOLOR_NONE: PlayerColorType = -1;
pub const PlayerColorType_PCOLOR_GOLD: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_PCOLOR_RED: PlayerColorType = 2;
pub const PlayerColorType_PCOLOR_GREEN: PlayerColorType = 3;
pub const PlayerColorType_PCOLOR_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_PCOLOR_BLUE: PlayerColorType = 5;
pub const PlayerColorType_PCOLOR_GREY: PlayerColorType = 6;
pub const PlayerColorType_PCOLOR_BROWN: PlayerColorType = 7;
pub const PlayerColorType_PCOLOR_TYPE: PlayerColorType = 8;
pub const PlayerColorType_PCOLOR_REALLY_BLUE: PlayerColorType = 9;
pub const PlayerColorType_PCOLOR_DIALOG_BLUE: PlayerColorType = 10;
pub const PlayerColorType_PCOLOR_COUNT: PlayerColorType = 11;
pub const PlayerColorType_PCOLOR_FIRST: PlayerColorType = 0;
pub const PlayerColorType_PCOLOR_LAST: PlayerColorType = 10;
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
pub struct RemapControlType {
    pub BrightColor: u8,
    pub Color: u8,
    pub RemapTable: *const u8,
    pub FontRemap: [u8; 16],
    pub Shadow: u8,
    pub Background: u8,
    pub Corners: u8,
    pub Highlight: u8,
    pub Box: u8,
    pub Bright: u8,
    pub Underline: u8,
    pub Bar: u8,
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
pub struct CCINIClass_Entry {
    pub Section: [libc::c_char; 32],
    pub Name: [libc::c_char; 32],
    pub Value: i32,
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct CCINIClass {
    pub Entries: [CCINIClass_Entry; 64],
    pub Count: i32,
}
impl CCINIClass {
    pub unsafe fn Put_Fixed(
        this: *mut Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut value: i32,
    ) -> bool {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((libc::strcmp(
                        ((*this).Entries[(index) as usize].Section.as_mut_ptr()).cast_const(),
                        section,
                    )) == (0))
                        && ((libc::strcmp(
                            ((*this).Entries[(index) as usize].Name.as_mut_ptr()).cast_const(),
                            entry,
                        )) == (0))
                    {
                        (*this).Entries[(index) as usize].Value = value;
                        return (true);
                    }
                }
                index.postfix_inc();
            }
        }
        if (((*this).Count) >= (64)) {
            return (false);
        }
        (unsafe {
            let ___dest: *mut libc::c_char = (*this).Entries[((*this).Count) as usize]
                .Section
                .as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 32]>() as usize).wrapping_sub(1_usize);
            strncpy_1(___dest, section, ___n)
        });
        (*this).Entries[((*this).Count) as usize].Section
            [((::std::mem::size_of::<[libc::c_char; 32]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as libc::c_char);
        (unsafe {
            let ___dest: *mut libc::c_char =
                (*this).Entries[((*this).Count) as usize].Name.as_mut_ptr();
            let ___n: usize =
                (::std::mem::size_of::<[libc::c_char; 32]>() as usize).wrapping_sub(1_usize);
            strncpy_1(___dest, entry, ___n)
        });
        (*this).Entries[((*this).Count) as usize].Name
            [((::std::mem::size_of::<[libc::c_char; 32]>() as usize).wrapping_sub(1_usize))] =
            ('\0' as libc::c_char);
        (*this).Entries[((*this).Count) as usize].Value = value;
        (*this).Count.postfix_inc();
        return (true);
    }
    pub unsafe fn Find_Entry(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
    ) -> *const CCINIClass_Entry {
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < ((*this).Count)) {
                'for_body: {
                    if ((libc::strcmp((*this).Entries[(index) as usize].Section.as_ptr(), section))
                        == (0))
                    {
                        if ((entry).is_null())
                            || ((libc::strcmp(
                                (*this).Entries[(index) as usize].Name.as_ptr(),
                                entry,
                            )) == (0))
                        {
                            return (&(*this).Entries[(index) as usize] as *const CCINIClass_Entry);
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
    pub unsafe fn Get_Fixed(
        this: *const Self,
        mut section: *const libc::c_char,
        mut entry: *const libc::c_char,
        mut defvalue: i32,
    ) -> i32 {
        let mut found: *const CCINIClass_Entry =
            (unsafe { CCINIClass::Find_Entry(this, section, entry) });
        if !(found).is_null() {
            return ((*found).Value);
        }
        return (defvalue);
    }
}
impl DefaultConstructibleUnsafe for CCINIClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Entries).write([<CCINIClass_Entry>::default(); 64]);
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
pub type anon_2 = u32;
pub const anon_2_HOUSE_HEAP_CAPACITY: anon_2 = 32;
pub const anon_2_HOUSE_HEAP_SLOT: anon_2 = 512;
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
pub union HouseHeapStorage {
    pub Bytes: [u8; 16384],
    pub Alignment: *mut ::libc::c_void,
}
impl Default for HouseHeapStorage {
    fn default() -> Self {
        unsafe { std::mem::zeroed() }
    }
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TFixedIHeapClass {
    Storage: HouseHeapStorage,
    FreeFlag: [bool; 32],
    ActivePointers: [*mut HouseTypeClass; 32],
    ActiveCount: i32,
}
impl TFixedIHeapClass {
    pub unsafe fn Ptr(this: *const Self, mut index: i32) -> *mut HouseTypeClass {
        return ((*this).ActivePointers[(index) as usize]);
    }
    pub unsafe fn Count(this: *const Self) -> i32 {
        return ((*this).ActiveCount);
    }
}
impl DefaultConstructibleUnsafe for TFixedIHeapClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Storage).write(<HouseHeapStorage>::default());
        (&raw mut (*this).FreeFlag).write([false; 32]);
        (&raw mut (*this).ActivePointers).write([std::ptr::null_mut(); 32]);
        (&raw mut (*this).ActiveCount).write(0);
        {
            let mut index: i32 = 0;
            'loop_: while ((index) < (anon_2_HOUSE_HEAP_CAPACITY as i32)) {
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
            strncpy_1(___dest, ini, ___n)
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
pub struct HouseTypeClass {
    pub House: HousesType,
    pub Suffix: [libc::c_char; 256],
    pub Lemon: u32,
    pub RemapColor: PlayerColorType,
    pub Prefix: libc::c_char,
    pub FirepowerBias: i32,
    pub GroundspeedBias: i32,
    pub AirspeedBias: i32,
    pub ArmorBias: i32,
    pub ROFBias: i32,
    pub CostBias: i32,
    pub BuildSpeedBias: i32,
}
impl HouseTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut house: HousesType,
        mut ini: *const libc::c_char,
        mut fullname: i32,
        mut ext: *const libc::c_char,
        mut lemon: i32,
        mut remapcolor: PlayerColorType,
        mut prefix: libc::c_char,
    ) {
        (&raw mut (*this).House).write(house);
        (&raw mut (*this).Suffix).write([(0 as libc::c_char); 256]);
        (&raw mut (*this).Lemon).write((lemon as u32));
        (&raw mut (*this).RemapColor).write(remapcolor);
        (&raw mut (*this).Prefix).write(prefix);
        (&raw mut (*this).FirepowerBias).write(1);
        (&raw mut (*this).GroundspeedBias).write(1);
        (&raw mut (*this).AirspeedBias).write(1);
        (&raw mut (*this).ArmorBias).write(1);
        (&raw mut (*this).ROFBias).write(1);
        (&raw mut (*this).CostBias).write(1);
        (&raw mut (*this).BuildSpeedBias).write(1);
        (unsafe { strncpy_1((*this).Suffix.as_mut_ptr(), ext, 3_usize) });
        (*this).Suffix[(3) as usize] = ('\0' as libc::c_char);
    }
}
impl Default for HouseTypeClass {
    fn default() -> Self {
        unsafe { <HouseTypeClass>::zero_init() }
    }
}
impl TFixedIHeapClass {
    pub unsafe fn Alloc(this: *mut Self) -> *mut HouseTypeClass {
        if (((*this).ActiveCount) < (anon_2_HOUSE_HEAP_CAPACITY as i32)) {
            let mut index: i32 = -1_i32;
            {
                let mut scan: i32 = 0;
                'loop_: while ((scan) < (anon_2_HOUSE_HEAP_CAPACITY as i32)) {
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
                let mut pointer: *mut HouseTypeClass =
                    (((*this).Storage.Bytes.as_mut_ptr().offset(
                        ((index) * (::std::mem::size_of::<HouseTypeClass>() as i32)) as isize,
                    )) as *mut HouseTypeClass);
                (*this).ActivePointers[(((*this).ActiveCount) - (1)) as usize] = pointer;
                return (pointer);
            }
        }
        return std::ptr::null_mut();
    }
}
impl TFixedIHeapClass {
    pub unsafe fn Free(this: *mut Self, mut pointer: *mut HouseTypeClass) -> i32 {
        if (!(pointer).is_null()) && ((*this).ActiveCount != 0) {
            let mut index: i32 = ((((((pointer as *mut u8) as usize
                - (*this).Storage.Bytes.as_mut_ptr() as usize)
                / ::std::mem::size_of::<u8>()) as i64)
                / ((::std::mem::size_of::<HouseTypeClass>() as i32) as i64))
                as i32);
            if ((index) >= (0)) && ((index) < (anon_2_HOUSE_HEAP_CAPACITY as i32)) {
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
pub static mut HouseEngland_4: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_ENGLAND,
                c"England".as_ptr(),
                369,
                c"ENG".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GREEN,
                ('E' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseGermany_5: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_GERMANY,
                c"Germany".as_ptr(),
                370,
                c"GER".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GREY,
                ('G' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseFrance_6: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_FRANCE,
                c"France".as_ptr(),
                375,
                c"FRA".as_ptr(),
                0,
                PlayerColorType_PCOLOR_BLUE,
                ('F' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseUkraine_7: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_UKRAINE,
                c"Ukraine".as_ptr(),
                373,
                c"UKA".as_ptr(),
                0,
                PlayerColorType_PCOLOR_ORANGE,
                ('K' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseUSSR_8: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_USSR,
                c"USSR".as_ptr(),
                372,
                c"RED".as_ptr(),
                0,
                PlayerColorType_PCOLOR_RED,
                ('U' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseGreece_9: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_GREECE,
                c"Greece".as_ptr(),
                374,
                c"GRE".as_ptr(),
                0,
                PlayerColorType_PCOLOR_LTBLUE,
                ('G' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseTurkey_10: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_TURKEY,
                c"Turkey".as_ptr(),
                376,
                c"TRK".as_ptr(),
                0,
                PlayerColorType_PCOLOR_BROWN,
                ('T' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseSpain_11: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_SPAIN,
                c"Spain".as_ptr(),
                371,
                c"SPN".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GOLD,
                ('S' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseGood_12: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_GOOD,
                c"GoodGuy".as_ptr(),
                458,
                c"GDI".as_ptr(),
                0,
                PlayerColorType_PCOLOR_LTBLUE,
                ('G' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseBad_13: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_BAD,
                c"BadGuy".as_ptr(),
                459,
                c"NOD".as_ptr(),
                0,
                PlayerColorType_PCOLOR_RED,
                ('B' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseCivilian_14: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_NEUTRAL,
                c"Neutral".as_ptr(),
                21,
                c"CIV".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GOLD,
                ('C' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseJP_15: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_JP,
                c"Special".as_ptr(),
                22,
                c"JP".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GOLD,
                ('J' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseMulti1_16: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI1,
                c"Multi1".as_ptr(),
                21,
                c"MP1".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GOLD,
                ('M' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseMulti2_17: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI2,
                c"Multi2".as_ptr(),
                21,
                c"MP2".as_ptr(),
                0,
                PlayerColorType_PCOLOR_LTBLUE,
                ('M' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseMulti3_18: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI3,
                c"Multi3".as_ptr(),
                21,
                c"MP3".as_ptr(),
                0,
                PlayerColorType_PCOLOR_RED,
                ('M' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseMulti4_19: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI4,
                c"Multi4".as_ptr(),
                21,
                c"MP4".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GREEN,
                ('M' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseMulti5_20: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI5,
                c"Multi5".as_ptr(),
                21,
                c"MP5".as_ptr(),
                0,
                PlayerColorType_PCOLOR_ORANGE,
                ('M' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseMulti6_21: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI6,
                c"Multi6".as_ptr(),
                21,
                c"MP6".as_ptr(),
                0,
                PlayerColorType_PCOLOR_GREY,
                ('M' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseMulti7_22: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI7,
                c"Multi7".as_ptr(),
                21,
                c"MP7".as_ptr(),
                0,
                PlayerColorType_PCOLOR_BLUE,
                ('M' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseMulti8_23: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI8,
                c"Multi8".as_ptr(),
                21,
                c"MP8".as_ptr(),
                0,
                PlayerColorType_PCOLOR_BROWN,
                ('M' as libc::c_char),
            );
            __v
        }
    });
impl HouseTypeClass {}
impl HouseTypeClass {
    pub unsafe fn operator_new(mut _a0: usize) -> *mut ::libc::c_void {
        return ((unsafe {
            TFixedIHeapClass::Alloc(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_3)),
            )
        }) as *mut ::libc::c_void);
    }
}
impl HouseTypeClass {
    pub unsafe fn operator_delete(mut ptr: *mut ::libc::c_void) {
        (unsafe {
            TFixedIHeapClass::Free(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_3)),
                (ptr as *mut HouseTypeClass),
            )
        });
    }
}
impl HouseTypeClass {
    pub unsafe fn Init_Heap() {
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseSpain_11)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseGreece_9)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseUSSR_8)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseEngland_4)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseUkraine_7)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseGermany_5)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseFrance_6)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTurkey_10)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseGood_12)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseBad_13)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseCivilian_14)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseJP_15)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseMulti1_16)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseMulti2_17)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseMulti3_18)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseMulti4_19)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseMulti5_20)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseMulti6_21)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseMulti7_22)),
        )) as *mut HouseTypeClass);
        (Box::leak(Box::new(
            (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseMulti8_23)),
        )) as *mut HouseTypeClass);
    }
}
impl HouseTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> HousesType {
        if !((name).is_null()) {
            {
                let mut house: HousesType = HousesType_HOUSE_FIRST;
                'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_24(
                                ((*(unsafe { HouseTypeClass::As_Reference(house) }))
                                    .IniName
                                    .as_mut_ptr())
                                .cast_const(),
                                name,
                            )
                        }) == (0))
                        {
                            return (house);
                        }
                    }
                    house = (((house as i32) + (1)) as HousesType);
                }
            }
        }
        return (HousesType_HOUSE_NONE);
    }
}
impl HouseTypeClass {
    pub unsafe fn One_Time() {}
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *mut HouseTypeClass {
        return &mut (*(unsafe {
            TFixedIHeapClass::Ptr(
                &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseTypes_3)),
                (house as i32),
            )
        }));
    }
}
impl HouseTypeClass {
    pub unsafe fn Remap_Table(this: *const Self) -> *const u8 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut ColorRemaps_0))
            [((*this).RemapColor) as usize]
            .RemapTable);
    }
}
impl HouseTypeClass {
    pub unsafe fn Read_INI(this: *mut Self, ini: *mut CCINIClass) -> bool {
        if (unsafe {
            CCINIClass::Is_Present(
                &raw const (*ini),
                (unsafe { AbstractTypeClass::Name(this) }),
                std::ptr::null(),
            )
        }) {
            (*this).FirepowerBias = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _defvalue: i32 = (*this).FirepowerBias;
                CCINIClass::Get_Fixed(
                    &raw const (*ini),
                    _section,
                    c"Firepower".as_ptr(),
                    _defvalue,
                )
            });
            (*this).GroundspeedBias = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _defvalue: i32 = (*this).GroundspeedBias;
                CCINIClass::Get_Fixed(
                    &raw const (*ini),
                    _section,
                    c"Groundspeed".as_ptr(),
                    _defvalue,
                )
            });
            (*this).AirspeedBias = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _defvalue: i32 = (*this).AirspeedBias;
                CCINIClass::Get_Fixed(&raw const (*ini), _section, c"Airspeed".as_ptr(), _defvalue)
            });
            (*this).ArmorBias = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _defvalue: i32 = (*this).ArmorBias;
                CCINIClass::Get_Fixed(&raw const (*ini), _section, c"Armor".as_ptr(), _defvalue)
            });
            (*this).ROFBias = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _defvalue: i32 = (*this).ROFBias;
                CCINIClass::Get_Fixed(&raw const (*ini), _section, c"ROF".as_ptr(), _defvalue)
            });
            (*this).CostBias = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _defvalue: i32 = (*this).CostBias;
                CCINIClass::Get_Fixed(&raw const (*ini), _section, c"Cost".as_ptr(), _defvalue)
            });
            (*this).BuildSpeedBias = (unsafe {
                let _section: *const libc::c_char = (unsafe { AbstractTypeClass::Name(this) });
                let _defvalue: i32 = (*this).BuildSpeedBias;
                CCINIClass::Get_Fixed(
                    &raw const (*ini),
                    _section,
                    c"BuildTime".as_ptr(),
                    _defvalue,
                )
            });
            return (true);
        }
        return (false);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const HouseEngland_4);
    std::cell::LazyCell::force(&*&raw const HouseGermany_5);
    std::cell::LazyCell::force(&*&raw const HouseFrance_6);
    std::cell::LazyCell::force(&*&raw const HouseUkraine_7);
    std::cell::LazyCell::force(&*&raw const HouseUSSR_8);
    std::cell::LazyCell::force(&*&raw const HouseGreece_9);
    std::cell::LazyCell::force(&*&raw const HouseTurkey_10);
    std::cell::LazyCell::force(&*&raw const HouseSpain_11);
    std::cell::LazyCell::force(&*&raw const HouseGood_12);
    std::cell::LazyCell::force(&*&raw const HouseBad_13);
    std::cell::LazyCell::force(&*&raw const HouseCivilian_14);
    std::cell::LazyCell::force(&*&raw const HouseJP_15);
    std::cell::LazyCell::force(&*&raw const HouseMulti1_16);
    std::cell::LazyCell::force(&*&raw const HouseMulti2_17);
    std::cell::LazyCell::force(&*&raw const HouseMulti3_18);
    std::cell::LazyCell::force(&*&raw const HouseMulti4_19);
    std::cell::LazyCell::force(&*&raw const HouseMulti5_20);
    std::cell::LazyCell::force(&*&raw const HouseMulti6_21);
    std::cell::LazyCell::force(&*&raw const HouseMulti7_22);
    std::cell::LazyCell::force(&*&raw const HouseMulti8_23);
}
