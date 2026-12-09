extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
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
pub type PlayerColorType = libc::c_char;
pub const PlayerColorType_REMAP_NONE: PlayerColorType = -1;
pub const PlayerColorType_REMAP_GOLD: PlayerColorType = 0;
pub const PlayerColorType_REMAP_FIRST: PlayerColorType = 0;
pub const PlayerColorType_REMAP_LTBLUE: PlayerColorType = 1;
pub const PlayerColorType_REMAP_RED: PlayerColorType = 2;
pub const PlayerColorType_REMAP_GREEN: PlayerColorType = 3;
pub const PlayerColorType_REMAP_ORANGE: PlayerColorType = 4;
pub const PlayerColorType_REMAP_BLUE: PlayerColorType = 5;
pub const PlayerColorType_REMAP_LAST: PlayerColorType = 5;
pub const PlayerColorType_REMAP_COUNT: PlayerColorType = 6;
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
pub struct HouseTypeClass {
    pub House: HousesType,
    pub IniName: *const libc::c_char,
    pub FullName: i32,
    pub Suffix: [libc::c_char; 4],
    pub Lemon: u32,
    pub Color: u8,
    pub BrightColor: u8,
    pub RemapTable: *const u8,
    pub RemapColor: PlayerColorType,
    pub Prefix: libc::c_char,
    pub FirepowerBias: f32,
    pub GroundspeedBias: f32,
    pub AirspeedBias: f32,
    pub ArmorBias: f32,
    pub ROFBias: f32,
    pub CostBias: f32,
    pub BuildSpeedBias: f32,
}
impl HouseTypeClass {
    pub unsafe fn construct(
        this: *mut Self,
        mut house: HousesType,
        mut ini: *const libc::c_char,
        mut fullname: i32,
        mut ext: *const libc::c_char,
        mut lemon: i32,
        mut color: i32,
        mut bright_color: i32,
        mut remapcolor: PlayerColorType,
        mut remap: *const u8,
        mut prefix: libc::c_char,
    ) {
        (&raw mut (*this).House).write((0 as libc::c_char));
        (&raw mut (*this).IniName).write(std::ptr::null());
        (&raw mut (*this).FullName).write(0_i32);
        (&raw mut (*this).Suffix).write([(0 as libc::c_char); 4]);
        (&raw mut (*this).Lemon).write(0_u32);
        (&raw mut (*this).Color).write(0_u8);
        (&raw mut (*this).BrightColor).write(0_u8);
        (&raw mut (*this).RemapTable).write(std::ptr::null());
        (&raw mut (*this).RemapColor).write((0 as libc::c_char));
        (&raw mut (*this).Prefix).write((0 as libc::c_char));
        (&raw mut (*this).FirepowerBias).write(0_f32);
        (&raw mut (*this).GroundspeedBias).write(0_f32);
        (&raw mut (*this).AirspeedBias).write(0_f32);
        (&raw mut (*this).ArmorBias).write(0_f32);
        (&raw mut (*this).ROFBias).write(0_f32);
        (&raw mut (*this).CostBias).write(0_f32);
        (&raw mut (*this).BuildSpeedBias).write(0_f32);
        (*this).RemapTable = remap;
        (*this).RemapColor = remapcolor;
        (*this).House = house;
        (*this).IniName = ini;
        (*this).FullName = fullname;
        (unsafe { strncpy_8((*this).Suffix.as_mut_ptr(), ext, 3_usize) });
        (*this).Suffix[(3) as usize] = ('\0' as libc::c_char);
        (*this).Lemon = (lemon as u32);
        (*this).Color = (color as u8);
        (*this).BrightColor = (bright_color as u8);
        (*this).Prefix = prefix;
        (*this).FirepowerBias = 1_f32;
        (*this).GroundspeedBias = 1_f32;
        (*this).AirspeedBias = 1_f32;
        (*this).ArmorBias = 1_f32;
        (*this).ROFBias = 1_f32;
        (*this).CostBias = 1_f32;
        (*this).BuildSpeedBias = 1_f32;
    }
}
pub static mut COLOR_GOOD_9: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 180 });
pub static mut COLOR_BRIGHT_GOOD_10: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 176 });
pub static mut COLOR_BAD_11: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 123 });
pub static mut COLOR_BRIGHT_BAD_12: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 127 });
pub static mut COLOR_NEUTRAL_13: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 205 });
pub static mut COLOR_BRIGHT_NEUTRAL_14: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 202 });
pub static mut HouseGood_15: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_GOOD,
                c"GoodGuy".as_ptr(),
                33,
                c"GDI".as_ptr(),
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_GOOD_9)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_BRIGHT_GOOD_10)),
                PlayerColorType_REMAP_GOLD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapGold_4)).as_ptr(),
                ('G' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseBad_16: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_BAD,
                c"BadGuy".as_ptr(),
                34,
                c"NOD".as_ptr(),
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_BAD_11)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_BRIGHT_BAD_12)),
                PlayerColorType_REMAP_LTBLUE,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapLtBlue_6)).as_ptr(),
                ('B' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseCivilian_17: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_NEUTRAL,
                c"Neutral".as_ptr(),
                35,
                c"CIV".as_ptr(),
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_NEUTRAL_13)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_BRIGHT_NEUTRAL_14)),
                PlayerColorType_REMAP_GOLD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapNone_3)).as_ptr(),
                ('C' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseJP_18: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_JP,
                c"Special".as_ptr(),
                36,
                c"JP".as_ptr(),
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_NEUTRAL_13)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_BRIGHT_NEUTRAL_14)),
                PlayerColorType_REMAP_GOLD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapNone_3)).as_ptr(),
                ('J' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseMulti1_19: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI1,
                c"Multi1".as_ptr(),
                35,
                c"MP1".as_ptr(),
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_NEUTRAL_13)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_BRIGHT_NEUTRAL_14)),
                PlayerColorType_REMAP_LTBLUE,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapLtBlue_6)).as_ptr(),
                ('M' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseMulti2_20: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI2,
                c"Multi2".as_ptr(),
                35,
                c"MP2".as_ptr(),
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_NEUTRAL_13)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_BRIGHT_NEUTRAL_14)),
                PlayerColorType_REMAP_ORANGE,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapOrange_2)).as_ptr(),
                ('M' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseMulti3_21: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI3,
                c"Multi3".as_ptr(),
                35,
                c"MP3".as_ptr(),
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_NEUTRAL_13)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_BRIGHT_NEUTRAL_14)),
                PlayerColorType_REMAP_GREEN,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapGreen_0)).as_ptr(),
                ('M' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseMulti4_22: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI4,
                c"Multi4".as_ptr(),
                35,
                c"MP4".as_ptr(),
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_NEUTRAL_13)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_BRIGHT_NEUTRAL_14)),
                PlayerColorType_REMAP_BLUE,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapBlue_1)).as_ptr(),
                ('M' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseMulti5_23: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI5,
                c"Multi5".as_ptr(),
                35,
                c"MP5".as_ptr(),
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_NEUTRAL_13)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_BRIGHT_NEUTRAL_14)),
                PlayerColorType_REMAP_GOLD,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapGold_4)).as_ptr(),
                ('M' as libc::c_char),
            );
            __v
        }
    });
pub static mut HouseMulti6_24: std::cell::LazyCell<HouseTypeClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: HouseTypeClass = <HouseTypeClass>::zero_init();
            HouseTypeClass::construct(
                &raw mut __v,
                HousesType_HOUSE_MULTI6,
                c"Multi6".as_ptr(),
                35,
                c"MP6".as_ptr(),
                0,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_NEUTRAL_13)),
                (*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_BRIGHT_NEUTRAL_14)),
                PlayerColorType_REMAP_RED,
                (*std::cell::LazyCell::force_mut(&mut *&raw mut RemapRed_5)).as_ptr(),
                ('M' as libc::c_char),
            );
            __v
        }
    });
static mut Pointers_7: std::cell::LazyCell<[*const HouseTypeClass; 10]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseGood_15))
                as *const HouseTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseBad_16))
                as *const HouseTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseCivilian_17))
                as *const HouseTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseJP_18))
                as *const HouseTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseMulti1_19))
                as *const HouseTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseMulti2_20))
                as *const HouseTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseMulti3_21))
                as *const HouseTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseMulti4_22))
                as *const HouseTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseMulti5_23))
                as *const HouseTypeClass),
            (&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseMulti6_24))
                as *const HouseTypeClass),
        ]
    });
impl HouseTypeClass {}
impl HouseTypeClass {
    pub unsafe fn From_Name(mut name: *const libc::c_char) -> HousesType {
        if !(name).is_null() {
            {
                let mut house: HousesType = HousesType_HOUSE_FIRST;
                'loop_: while ((house as i32) < (HousesType_HOUSE_COUNT as i32)) {
                    'for_body: {
                        if ((unsafe {
                            stricmp_25(
                                (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Pointers_7))
                                    [(house) as usize])
                                    .IniName,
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
    pub unsafe fn One_Time() {
        (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseJP_18)).Color)
            .cast_mut()) = ((*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_BAD_11)) as u8);
        (*(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut HouseJP_18)).BrightColor)
            .cast_mut()) =
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut COLOR_BRIGHT_BAD_12)) as u8);
    }
}
impl HouseTypeClass {
    pub unsafe fn As_Reference(mut house: HousesType) -> *const HouseTypeClass {
        return &(*(*std::cell::LazyCell::force_mut(&mut *&raw mut Pointers_7))[(house) as usize]);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const COLOR_GOOD_9);
    std::cell::LazyCell::force(&*&raw const COLOR_BRIGHT_GOOD_10);
    std::cell::LazyCell::force(&*&raw const COLOR_BAD_11);
    std::cell::LazyCell::force(&*&raw const COLOR_BRIGHT_BAD_12);
    std::cell::LazyCell::force(&*&raw const COLOR_NEUTRAL_13);
    std::cell::LazyCell::force(&*&raw const COLOR_BRIGHT_NEUTRAL_14);
    std::cell::LazyCell::force(&*&raw const HouseGood_15);
    std::cell::LazyCell::force(&*&raw const HouseBad_16);
    std::cell::LazyCell::force(&*&raw const HouseCivilian_17);
    std::cell::LazyCell::force(&*&raw const HouseJP_18);
    std::cell::LazyCell::force(&*&raw const HouseMulti1_19);
    std::cell::LazyCell::force(&*&raw const HouseMulti2_20);
    std::cell::LazyCell::force(&*&raw const HouseMulti3_21);
    std::cell::LazyCell::force(&*&raw const HouseMulti4_22);
    std::cell::LazyCell::force(&*&raw const HouseMulti5_23);
    std::cell::LazyCell::force(&*&raw const HouseMulti6_24);
    std::cell::LazyCell::force(&*&raw const Pointers_7);
}
