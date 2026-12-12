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
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct TimerClass {}
impl DefaultConstructibleUnsafe for TimerClass {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for TimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TimerClass = <TimerClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut CurrentPalette_0: std::cell::LazyCell<[u8; 768]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 768] });
pub static mut RecPalette_3: std::cell::LazyCell<[u8; 768]> =
    std::cell::LazyCell::new(|| unsafe { [0_u8; 768] });
pub static mut RecCount_4: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
pub static mut StubTick_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 1000 });
pub static mut StubTimeCalls_6: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0 });
pub unsafe fn Set_Palette_Range_7(mut palette: *mut ::libc::c_void) {
    {
        let mut __tmp_0 = { (palette).cast_const() };
        if 768_usize != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_0,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_0)).as_mut_ptr()
                    as *mut ::libc::c_void),
                768_usize,
            )
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_0)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let mut __tmp_1 = { (palette).cast_const() };
        if 768_usize != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_1,
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut RecPalette_3)).as_mut_ptr()
                    as *mut ::libc::c_void),
                768_usize,
            )
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut RecPalette_3)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RecCount_4)).postfix_inc();
}
impl TimerClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTimeCalls_6)).postfix_inc();
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_5)).postfix_inc());
    }
}
pub static mut TickCount_1: std::cell::LazyCell<TimerClass> = std::cell::LazyCell::new(|| unsafe {
    {
        let mut __v: TimerClass = <TimerClass>::zero_init();
        DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
        __v
    }
});
pub unsafe fn CNC_PALETTE_W32_TD_Reset_8() {
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_0))
            .as_mut_ptr() as *mut ::libc::c_void) as *mut u8;
        for offset in 0..768_usize {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_0)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    {
        let byte_0 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut RecPalette_3)).as_mut_ptr()
            as *mut ::libc::c_void) as *mut u8;
        for offset in 0..768_usize {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*std::cell::LazyCell::force_mut(&mut *&raw mut RecPalette_3)).as_mut_ptr()
            as *mut ::libc::c_void)
    };
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RecCount_4)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_5)) = 1000;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTimeCalls_6)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut cb_ptr_2)) = None;
}
pub unsafe fn CNC_PALETTE_W32_TD_CurrentByte_9(mut index: i32) -> u8 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_0))[(index) as usize]);
}
pub unsafe fn CNC_PALETTE_W32_TD_SetCurrentByte_10(mut index: i32, mut value: u8) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_0))[(index) as usize] = value;
}
pub unsafe fn CNC_PALETTE_W32_TD_RecByte_11(mut index: i32) -> u8 {
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut RecPalette_3))[(index) as usize]);
}
pub unsafe fn CNC_PALETTE_W32_TD_RecCount_12() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut RecCount_4));
}
pub unsafe fn CNC_PALETTE_W32_TD_SetTick_13(mut value: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_5)) = value;
}
pub unsafe fn CNC_PALETTE_W32_TD_Tick_14() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTick_5));
}
pub unsafe fn CNC_PALETTE_W32_TD_TimeCalls_15() -> i32 {
    return (*std::cell::LazyCell::force_mut(&mut *&raw mut StubTimeCalls_6));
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
pub unsafe fn ABS_16(mut a: i32) -> i32 {
    return if ((a) < (0)) { -a } else { a };
}
pub unsafe fn MIN_17(mut a: i32, mut b: i32) -> i32 {
    return if ((b) < (a)) { b } else { a };
}
pub unsafe fn MAX_18(mut a: i32, mut b: i32) -> i32 {
    return if ((b) > (a)) { b } else { a };
}
pub unsafe fn Set_Palette_19(mut palette: *mut ::libc::c_void) {
    (unsafe { Set_Palette_Range_7(palette) });
}
pub unsafe fn Set_Palette_Color_20(
    mut palette: *mut ::libc::c_void,
    mut color: i32,
    mut data: *mut ::libc::c_void,
) {
    if !(!(palette).is_null()) {
        return;
    }
    {
        let mut __tmp_0 = {
            ((&mut (*(palette as *mut u8).offset(((color) * (3)) as isize)) as *mut u8)
                as *mut ::libc::c_void)
        };
        let mut __tmp_1 = { (data).cast_const() };
        if 3_usize != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, 3_usize)
        }
        __tmp_0
    };
    (unsafe { Set_Palette_Range_7(palette) });
}
pub unsafe fn Fade_Palette_To_21(
    mut palette1: *mut ::libc::c_void,
    mut delay: u32,
    mut callback: Option<unsafe fn()>,
) {
    let mut changed: i32 = 0_i32;
    let mut jump: i16 = 0_i16;
    let mut timer: u32 = 0_u32;
    let mut ticksper: i16 = 0_i16;
    let mut tickaccum: i32 = 0_i32;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut cb_ptr_2)) = callback;
    if !(!(palette1).is_null()) {
        return;
    }
    (unsafe {
        Determine_Bump_Rate_22(
            palette1,
            (delay as i32),
            (&mut ticksper as *mut i16),
            (&mut jump as *mut i16),
        )
    });
    tickaccum = 0;
    timer = ((unsafe {
        TimerClass::Time(&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_1)))
    }) as u32);
    let mut __do_while = true;
    'loop_: while __do_while || (changed != 0) {
        __do_while = false;
        changed = 0;
        tickaccum += (ticksper as i32);
        timer = (timer).wrapping_add((((tickaccum) >> (8)) as u32));
        tickaccum &= 255;
        changed = (unsafe { Bump_Palette_23(palette1, (jump as u32)) });
        if (changed != 0) {
            'loop_: while ((unsafe {
                TimerClass::Time(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut TickCount_1)),
                )
            }) < (timer as i32))
            {
                if !(callback).is_none() {
                    (unsafe {
                        (*std::cell::LazyCell::force_mut(&mut *&raw mut cb_ptr_2)).unwrap()()
                    });
                }
            }
        }
        if !(callback).is_none() {
            (unsafe { (*std::cell::LazyCell::force_mut(&mut *&raw mut cb_ptr_2)).unwrap()() });
        }
    }
}
pub unsafe fn Determine_Bump_Rate_22(
    mut palette: *mut ::libc::c_void,
    mut delay: i32,
    mut ticks: *mut i16,
    mut rate: *mut i16,
) {
    let mut gun1: i32 = 0_i32;
    let mut gun2: i32 = 0_i32;
    let mut diff: i32 = 0_i32;
    let mut tp: i32 = 0_i32;
    let mut index: i32 = 0_i32;
    let mut t: i32 = 0_i32;
    let mut adiff: i32 = 0_i32;
    diff = 0;
    index = 0;
    'loop_: while ((index) < (768)) {
        'for_body: {
            gun1 = ((*(palette as *mut u8).offset((index) as isize)) as i32);
            gun2 = ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_0))
                [(index) as usize] as i32);
            adiff = (unsafe { ABS_16(((gun1) - (gun2))) });
            diff = (unsafe { MAX_18(diff, adiff) });
        }
        index.postfix_inc();
    }
    t = ((delay as i32) << (8));
    if (diff != 0) {
        t /= diff;
        t = (unsafe { MIN_17(t, (32767 as i32)) });
    }
    (*ticks) = (t as i16);
    tp = ((*ticks) as i32);
    (*rate) = 1_i16;
    'loop_: while (((*rate) as i32) <= (diff)) && (((*ticks) as i32) < (256)) {
        (*ticks) = (((*ticks) as i32) + tp) as i16;
        (*rate) = (((*rate) as i32) + 1) as i16;
    }
}
pub unsafe fn Bump_Palette_23(mut palette1: *mut ::libc::c_void, mut step: u32) -> i32 {
    let mut changed: i32 = 0;
    let mut index: i32 = 0_i32;
    let mut gun1: i32 = 0_i32;
    let mut gun2: i32 = 0_i32;
    let mut palette: [u8; 768] = [0_u8; 768];
    if !(!(palette1).is_null()) {
        return (0);
    }
    {
        let mut __tmp_2 = { (palette.as_mut_ptr() as *mut ::libc::c_void) };
        if 768_usize != 0 {
            ::std::ptr::copy_nonoverlapping(
                ((*std::cell::LazyCell::force_mut(&mut *&raw mut CurrentPalette_0)).as_mut_ptr()
                    as *const ::libc::c_void),
                __tmp_2,
                768_usize,
            )
        }
        __tmp_2
    };
    index = 0;
    'loop_: while ((index) < (768)) {
        'for_body: {
            gun1 = ((*(palette1 as *mut u8).offset((index) as isize)) as i32);
            gun2 = (palette[(index) as usize] as i32);
            if ((gun1) == (gun2)) {
                break 'for_body;
            }
            changed = 1;
            if ((gun2) < (gun1)) {
                gun2 = ((gun2 as u32).wrapping_add(step)) as i32;
                gun2 = (unsafe { MIN_17(gun2, gun1) });
            } else {
                gun2 = ((gun2 as u32).wrapping_sub(step)) as i32;
                gun2 = (unsafe { MAX_18(gun2, gun1) });
            }
            palette[(index) as usize] = (gun2 as u8);
        }
        index.postfix_inc();
    }
    if (changed != 0) {
        (unsafe {
            Set_Palette_19(((&mut palette[(0) as usize] as *mut u8) as *mut ::libc::c_void))
        });
    }
    return (changed);
}
pub static mut cb_ptr_2: std::cell::LazyCell<Option<unsafe fn()>> =
    std::cell::LazyCell::new(|| unsafe { None });
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const CurrentPalette_0);
    std::cell::LazyCell::force(&*&raw const RecPalette_3);
    std::cell::LazyCell::force(&*&raw const RecCount_4);
    std::cell::LazyCell::force(&*&raw const StubTick_5);
    std::cell::LazyCell::force(&*&raw const StubTimeCalls_6);
    std::cell::LazyCell::force(&*&raw const TickCount_1);
    std::cell::LazyCell::force(&*&raw const cb_ptr_2);
}
