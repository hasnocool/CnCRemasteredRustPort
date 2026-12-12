extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type BaseTimerEnum = u32;
pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;
pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;
#[repr(C)]
#[derive(
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MovableUnsafe,
)]
#[memberwise(copy_assign)]
pub struct TimerClass {
    Started: i32,
    Accumulated: i32,
    TickType: BaseTimerEnum,
}
impl TimerClass {
    pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut on: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).Accumulated).write(0_i32);
        (&raw mut (*this).TickType).write(0_u32);
        (*this).Accumulated = 0;
        (*this).Started = 0;
        (*this).TickType = timer;
        if (on != 0) {
            (unsafe { TimerClass::Start(this) });
        }
    }
    pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i32 {
        return (unsafe { TimerClass::Set(this, 0, start) });
    }
}
impl DestructibleUnsafe for TimerClass {
    unsafe fn destroy(this: *mut Self) {}
}
impl DefaultConstructibleUnsafe for TimerClass {
    unsafe fn default_constructor(this: *mut Self) {
        unsafe {
            TimerClass::construct(this, BaseTimerEnum_BT_SYSTEM, 0);
        }
    }
}
pub static mut StubTick_2: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1000 });
pub static mut SetPaletteCount_3: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut LastPalettePtr_4: std::cell::LazyCell<*mut ::libc::c_void> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut LastPalette_5: std::cell::LazyCell<[u8; 768]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 768] });
impl TimerClass {}
impl TimerClass {
    unsafe fn Get_Ticks(this: *mut Self) -> i32 {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_2)).postfix_inc());
    }
}
impl TimerClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        if ((*this).Started != 0) {
            let mut ticks: i32 = (unsafe { TimerClass::Get_Ticks(this) });
            (*this).Accumulated += ((ticks) - (((*this).Started) - (1)));
            (*this).Started = ((ticks) + (1));
        }
        return ((*this).Accumulated);
    }
}
impl TimerClass {
    pub unsafe fn Stop(this: *mut Self) -> i32 {
        let mut time: i32 = (unsafe { TimerClass::Time(this) });
        (*this).Started = 0;
        return (time);
    }
}
impl TimerClass {
    pub unsafe fn Start(this: *mut Self) -> i32 {
        if !((*this).Started != 0) {
            (*this).Started = ((unsafe { TimerClass::Get_Ticks(this) }) + (1));
        }
        return (unsafe { TimerClass::Time(this) });
    }
}
impl TimerClass {
    pub unsafe fn Set(this: *mut Self, mut value: i32, mut start: i32) -> i32 {
        (*this).Started = 0;
        (*this).Accumulated = value;
        if (start != 0) {
            return (unsafe { TimerClass::Start(this) });
        }
        return (unsafe { TimerClass::Time(this) });
    }
}
pub static mut TickCount_0: std::cell::LazyCell<TimerClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static = {
            let mut __v: TimerClass = <TimerClass>::zero_init();
            TimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM, 1);
            __v
        };
        libcc2rs::register_static_destructor(|| {
            DestructibleUnsafe::destroy(std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_0))
        });
        __static
    }
});
pub static mut cb_ptr_1: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn Set_Palette_6(mut palette: *mut ::libc::c_void) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetPaletteCount_3)).postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastPalettePtr_4)) = palette;
    if !(palette).is_null() {
        {
            let mut __tmp_0 = { (palette).cast_const() };
            if 768_usize != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_0,
                    ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastPalette_5)).as_mut_ptr()
                        as *mut ::libc::c_void),
                    768_usize,
                )
            }
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastPalette_5)).as_mut_ptr()
                as *mut ::libc::c_void)
        };
    }
}
pub unsafe fn CNC_MORPHPAL_W32_TD_Reset_7() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_2)) = 1000;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SetPaletteCount_3)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LastPalettePtr_4)) = std::ptr::null_mut();
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastPalette_5)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[u8; 768]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastPalette_5)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut cb_ptr_1)) = None;
    (unsafe {
        TimerClass::Set(
            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_0)),
            0,
            1,
        )
    });
}
pub unsafe fn CNC_MORPHPAL_W32_TD_SetPaletteCount_8() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut SetPaletteCount_3));
}
pub unsafe fn CNC_MORPHPAL_W32_TD_LastPalettePtr_9() -> *mut ::libc::c_void {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut LastPalettePtr_4));
}
pub unsafe fn CNC_MORPHPAL_W32_TD_PaletteByte_10(mut index: i32) -> u8 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut LastPalette_5))[(index) as usize]);
}
pub unsafe fn CNC_MORPHPAL_W32_TD_CbPtr_11() -> *mut ::libc::c_void {
    return (std::mem::transmute::<Option<unsafe fn()>, *mut ::libc::c_void>(
        (*std::cell::LazyCell::force_mut(&mut *&raw mut cb_ptr_1)),
    ));
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn Morph_Palette_12(
    mut src_pal: *mut ::libc::c_void,
    mut dst_pal: *mut ::libc::c_void,
    mut delay: u32,
    mut callback: Option<unsafe fn()>,
) {
    let mut result: i32 = 0_i32;
    let mut pal_start: u32 = ((unsafe {
        TimerClass::Time(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_0)))
    }) as u32);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut cb_ptr_1)) = callback;
    'loop_: while true {
        if (!(src_pal).is_null()) && (!(dst_pal).is_null()) {
            result = (unsafe {
                Palette_To_Palette_13(
                    src_pal,
                    dst_pal,
                    (((unsafe {
                        TimerClass::Time(
                            &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_0)),
                        )
                    }) as u32)
                        .wrapping_sub(pal_start)),
                    (delay as u32),
                )
            });
            if !(result != 0) {
                break;
            }
            if !(callback).is_none() {
                (unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut cb_ptr_1)).unwrap()() });
            }
        }
    }
    return;
}
pub unsafe fn Palette_To_Palette_13(
    mut src_palette: *mut ::libc::c_void,
    mut dst_palette: *mut ::libc::c_void,
    mut current_time: u32,
    mut delay: u32,
) -> i32 {
    let mut colour: libc::c_char = (0 as libc::c_char);
    let mut diff: libc::c_char = (0 as libc::c_char);
    let mut chgval: i32 = 0_i32;
    let mut lp: i32 = 0_i32;
    let mut change: i32 = 0_i32;
    let mut src_pal: *mut libc::c_char = (src_palette as *mut libc::c_char);
    let mut dst_pal: *mut libc::c_char = (dst_palette as *mut libc::c_char);
    change = {
        lp = 0;
        lp
    };
    'loop_: while ((lp) < (768)) {
        'for_body: {
            if ((current_time) < (delay)) {
                diff = ((((*dst_pal.offset((lp) as isize)) as i32) & ((63 as libc::c_char) as i32))
                    as libc::c_char);
                diff = ((diff as i32)
                    - (((*src_pal.offset((lp) as isize)) as i32) & ((63 as libc::c_char) as i32)))
                    as libc::c_char;
                if (diff != 0) {
                    change = 1;
                }
                chgval = ((((((((diff) as i32) << (8)) / ((delay) as i32)) as u32)
                    .wrapping_mul((current_time)))
                    >> (8)) as i32);
                colour = ((((*src_pal.offset((lp) as isize)) as i32)
                    & ((63 as libc::c_char) as i32)) as libc::c_char);
                colour = ((colour as i32) + ((chgval as libc::c_char) as i32)) as libc::c_char;
            } else {
                colour = ((((*dst_pal.offset((lp) as isize)) as i32)
                    & ((63 as libc::c_char) as i32)) as libc::c_char);
                change = 0;
            }
            (*std::cell::LazyCell::force_mut(&mut *&raw mut palette_14))[(lp) as usize] = colour;
        }
        lp.postfix_inc();
    }
    (unsafe {
        Set_Palette_6(
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut palette_14)).as_mut_ptr()
                as *mut ::libc::c_void),
        )
    });
    return (change);
}
static mut palette_14: std::cell::LazyCell<[libc::c_char; 768]> =
    std::cell::LazyCell::new(|| unsafe { [(0 as libc::c_char); 768] });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const StubTick_2);
    std::cell::LazyCell::force(&*&raw const SetPaletteCount_3);
    std::cell::LazyCell::force(&*&raw const LastPalettePtr_4);
    std::cell::LazyCell::force(&*&raw const LastPalette_5);
    std::cell::LazyCell::force(&*&raw const TickCount_0);
    std::cell::LazyCell::force(&*&raw const cb_ptr_1);
}
