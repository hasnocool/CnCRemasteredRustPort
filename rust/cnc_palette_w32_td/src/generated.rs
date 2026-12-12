use std::ffi::{c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(Copy, Clone)]
pub struct TimerClass {}
impl Default for TimerClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: TimerClass = std::mem::zeroed();

                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CurrentPalette_0_SyncCell<T>(T);
impl<T> std::ops::Deref for CurrentPalette_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CurrentPalette_0_SyncCell<T> {}
unsafe impl<T> Send for CurrentPalette_0_SyncCell<T> {}

unsafe fn __static_init_CurrentPalette_0() -> CurrentPalette_0_SyncCell<[u8; 768]> {
    CurrentPalette_0_SyncCell(unsafe {  [0_u8; 768]
    })
}

/// The static, initialised exactly once.
pub static CurrentPalette_0: std::sync::OnceLock<CurrentPalette_0_SyncCell<[u8; 768]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CurrentPalette_0_get() -> &'static [u8; 768] {
    &CurrentPalette_0.get_or_init(|| unsafe { __static_init_CurrentPalette_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CurrentPalette_0_get_mut() -> &'static mut [u8; 768] {
    let cell = CurrentPalette_0.get_or_init(|| unsafe { __static_init_CurrentPalette_0() });
    &mut (*(cell as *const CurrentPalette_0_SyncCell<[u8; 768]> as *mut CurrentPalette_0_SyncCell<[u8; 768]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RecPalette_3_SyncCell<T>(T);
impl<T> std::ops::Deref for RecPalette_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RecPalette_3_SyncCell<T> {}
unsafe impl<T> Send for RecPalette_3_SyncCell<T> {}

unsafe fn __static_init_RecPalette_3() -> RecPalette_3_SyncCell<[u8; 768]> {
    RecPalette_3_SyncCell(unsafe {  [0_u8; 768]
    })
}

/// The static, initialised exactly once.
pub static RecPalette_3: std::sync::OnceLock<RecPalette_3_SyncCell<[u8; 768]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RecPalette_3_get() -> &'static [u8; 768] {
    &RecPalette_3.get_or_init(|| unsafe { __static_init_RecPalette_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RecPalette_3_get_mut() -> &'static mut [u8; 768] {
    let cell = RecPalette_3.get_or_init(|| unsafe { __static_init_RecPalette_3() });
    &mut (*(cell as *const RecPalette_3_SyncCell<[u8; 768]> as *mut RecPalette_3_SyncCell<[u8; 768]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RecCount_4_SyncCell<T>(T);
impl<T> std::ops::Deref for RecCount_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RecCount_4_SyncCell<T> {}
unsafe impl<T> Send for RecCount_4_SyncCell<T> {}

unsafe fn __static_init_RecCount_4() -> RecCount_4_SyncCell<i32> {
    RecCount_4_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static RecCount_4: std::sync::OnceLock<RecCount_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RecCount_4_get() -> &'static i32 {
    &RecCount_4.get_or_init(|| unsafe { __static_init_RecCount_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RecCount_4_get_mut() -> &'static mut i32 {
    let cell = RecCount_4.get_or_init(|| unsafe { __static_init_RecCount_4() });
    &mut (*(cell as *const RecCount_4_SyncCell<i32> as *mut RecCount_4_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubTick_5_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTick_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTick_5_SyncCell<T> {}
unsafe impl<T> Send for StubTick_5_SyncCell<T> {}

unsafe fn __static_init_StubTick_5() -> StubTick_5_SyncCell<i32> {
    StubTick_5_SyncCell(unsafe {  1000
    })
}

/// The static, initialised exactly once.
pub static StubTick_5: std::sync::OnceLock<StubTick_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTick_5_get() -> &'static i32 {
    &StubTick_5.get_or_init(|| unsafe { __static_init_StubTick_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTick_5_get_mut() -> &'static mut i32 {
    let cell = StubTick_5.get_or_init(|| unsafe { __static_init_StubTick_5() });
    &mut (*(cell as *const StubTick_5_SyncCell<i32> as *mut StubTick_5_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubTimeCalls_6_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTimeCalls_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTimeCalls_6_SyncCell<T> {}
unsafe impl<T> Send for StubTimeCalls_6_SyncCell<T> {}

unsafe fn __static_init_StubTimeCalls_6() -> StubTimeCalls_6_SyncCell<i32> {
    StubTimeCalls_6_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubTimeCalls_6: std::sync::OnceLock<StubTimeCalls_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTimeCalls_6_get() -> &'static i32 {
    &StubTimeCalls_6.get_or_init(|| unsafe { __static_init_StubTimeCalls_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTimeCalls_6_get_mut() -> &'static mut i32 {
    let cell = StubTimeCalls_6.get_or_init(|| unsafe { __static_init_StubTimeCalls_6() });
    &mut (*(cell as *const StubTimeCalls_6_SyncCell<i32> as *mut StubTimeCalls_6_SyncCell<i32>)).0
}
pub unsafe fn Set_Palette_Range(mut palette: *mut c_void) {
    {
        let mut __tmp_0 = { (palette).cast_const() };
        if 768_usize != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_0,
                ((*CurrentPalette_0_get_mut()).as_mut_ptr()
                    as *mut c_void),
                768_usize,
            )
        }
        ((*CurrentPalette_0_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut __tmp_1 = { (palette).cast_const() };
        if 768_usize != 0 {
            ::std::ptr::copy_nonoverlapping(
                __tmp_1,
                ((*RecPalette_3_get_mut()).as_mut_ptr()
                    as *mut c_void),
                768_usize,
            )
        }
        ((*RecPalette_3_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*RecCount_4_get_mut()).postfix_inc();
}
impl TimerClass {
    pub unsafe fn Time(this: *mut Self) -> i32 {
        (*StubTimeCalls_6_get_mut()).postfix_inc();
        return ((*StubTick_5_get_mut()).postfix_inc());
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TickCount_1_SyncCell<T>(T);
impl<T> std::ops::Deref for TickCount_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TickCount_1_SyncCell<T> {}
unsafe impl<T> Send for TickCount_1_SyncCell<T> {}

unsafe fn __static_init_TickCount_1() -> TickCount_1_SyncCell<TimerClass> {
    TickCount_1_SyncCell(unsafe {
    {
        let mut __v: TimerClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static TickCount_1: std::sync::OnceLock<TickCount_1_SyncCell<TimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TickCount_1_get() -> &'static TimerClass {
    &TickCount_1.get_or_init(|| unsafe { __static_init_TickCount_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TickCount_1_get_mut() -> &'static mut TimerClass {
    let cell = TickCount_1.get_or_init(|| unsafe { __static_init_TickCount_1() });
    &mut (*(cell as *const TickCount_1_SyncCell<TimerClass> as *mut TickCount_1_SyncCell<TimerClass>)).0
}
pub unsafe fn CNC_PALETTE_W32_TD_Reset() {
    {
        let mut byte_0 = ((*CurrentPalette_0_get_mut())
            .as_mut_ptr() as *mut c_void) as *mut u8;
        for offset in 0..768_usize {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*CurrentPalette_0_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*RecPalette_3_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..768_usize {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*RecPalette_3_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*RecCount_4_get_mut()) = 0;
    (*StubTick_5_get_mut()) = 1000;
    (*StubTimeCalls_6_get_mut()) = 0;
    (*cb_ptr_2_get_mut()) = None;
}
pub unsafe fn CNC_PALETTE_W32_TD_CurrentByte(mut index: i32) -> u8 {
    return ((*CurrentPalette_0_get_mut())[(index) as usize]);
}
pub unsafe fn CNC_PALETTE_W32_TD_SetCurrentByte(mut index: i32, mut value: u8) {
    (*CurrentPalette_0_get_mut())[(index) as usize] = value;
}
pub unsafe fn CNC_PALETTE_W32_TD_RecByte(mut index: i32) -> u8 {
    return ((*RecPalette_3_get_mut())[(index) as usize]);
}
pub unsafe fn CNC_PALETTE_W32_TD_RecCount() -> i32 {
    return (*RecCount_4_get_mut());
}
pub unsafe fn CNC_PALETTE_W32_TD_SetTick(mut value: i32) {
    (*StubTick_5_get_mut()) = value;
}
pub unsafe fn CNC_PALETTE_W32_TD_Tick() -> i32 {
    return (*StubTick_5_get_mut());
}
pub unsafe fn CNC_PALETTE_W32_TD_TimeCalls() -> i32 {
    return (*StubTimeCalls_6_get_mut());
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
pub unsafe fn Set_Palette(mut palette: *mut c_void) {
    (unsafe { Set_Palette_Range(palette) });
}
pub unsafe fn Set_Palette_Color(
    mut palette: *mut c_void,
    mut color: i32,
    mut data: *mut c_void,
) {
    if !(!(palette).is_null()) {
        return;
    }
    {
        let mut __tmp_0 = {
            ((&mut (*(palette as *mut u8).offset(((color) * (3)) as isize)) as *mut u8)
                as *mut c_void)
        };
        let mut __tmp_1 = { (data).cast_const() };
        if 3_usize != 0 {
            ::std::ptr::copy_nonoverlapping(__tmp_1, __tmp_0, 3_usize)
        }
        __tmp_0
    };
    (unsafe { Set_Palette_Range(palette) });
}
pub unsafe fn Fade_Palette_To(
    mut palette1: *mut c_void,
    mut delay: u32,
    mut callback: Option<
unsafe fn()>,
) {
    let mut changed: i32 = 0_i32;
    let mut jump: i16 = 0_i16;
    let mut timer: u32 = 0_u32;
    let mut ticksper: i16 = 0_i16;
    let mut tickaccum: i32 = 0_i32;
    (*cb_ptr_2_get_mut()) = callback;
    if !(!(palette1).is_null()) {
        return;
    }
    (unsafe {
        Determine_Bump_Rate(
            palette1,
            (delay as i32),
            (&mut ticksper as *mut i16),
            (&mut jump as *mut i16),
        )
    });
    tickaccum = 0;
    timer = ((unsafe {
        TimerClass::Time(&raw mut (*TickCount_1_get_mut()))
    }) as u32);
    let mut __do_while = true;
    'loop_: while __do_while || (changed != 0) {
        __do_while = false;
        changed = 0;
        tickaccum += (ticksper as i32);
        timer = (timer).wrapping_add((((tickaccum) >> (8)) as u32));
        tickaccum &= 255;
        changed = (unsafe { Bump_Palette(palette1, (jump as u32)) });
        if (changed != 0) {
            'loop__2: while ((unsafe {
                TimerClass::Time(
                    &raw mut (*TickCount_1_get_mut()),
                )
            }) < (timer as i32))
            {
                if !(callback).is_none() {
                    (unsafe {
                        (*cb_ptr_2_get_mut()).unwrap()()
                    });
                }
            }
        }
        if !(callback).is_none() {
            (unsafe { (*cb_ptr_2_get_mut()).unwrap()() });
        }
    }
}
pub unsafe fn Determine_Bump_Rate(
    mut palette: *mut c_void,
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
            gun2 = ((*CurrentPalette_0_get_mut())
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
pub unsafe fn Bump_Palette(mut palette1: *mut c_void, mut step: u32) -> i32 {
    let mut changed: i32 = 0;
    let mut index: i32 = 0_i32;
    let mut gun1: i32 = 0_i32;
    let mut gun2: i32 = 0_i32;
    let mut palette: [u8; 768] = [0_u8; 768];
    if !(!(palette1).is_null()) {
        return (0);
    }
    {
        let mut __tmp_2 = { (palette.as_mut_ptr() as *mut c_void) };
        if 768_usize != 0 {
            ::std::ptr::copy_nonoverlapping(
                ((*CurrentPalette_0_get_mut()).as_mut_ptr()
                    as *const c_void),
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
            Set_Palette(((&mut palette[(0) as usize] as *mut u8) as *mut c_void))
        });
    }
    return (changed);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct cb_ptr_2_SyncCell<T>(T);
impl<T> std::ops::Deref for cb_ptr_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for cb_ptr_2_SyncCell<T> {}
unsafe impl<T> Send for cb_ptr_2_SyncCell<T> {}

unsafe fn __static_init_cb_ptr_2() -> cb_ptr_2_SyncCell<Option<
unsafe fn()>> {
    cb_ptr_2_SyncCell(unsafe {  None
    })
}

/// The static, initialised exactly once.
pub static cb_ptr_2: std::sync::OnceLock<cb_ptr_2_SyncCell<Option<
unsafe fn()>>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn cb_ptr_2_get() -> &'static Option<
unsafe fn()> {
    &cb_ptr_2.get_or_init(|| unsafe { __static_init_cb_ptr_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn cb_ptr_2_get_mut() -> &'static mut Option<
unsafe fn()> {
    let cell = cb_ptr_2.get_or_init(|| unsafe { __static_init_cb_ptr_2() });
    &mut (*(cell as *const cb_ptr_2_SyncCell<Option<
unsafe fn()>> as *mut cb_ptr_2_SyncCell<Option<
unsafe fn()>>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *CurrentPalette_0_get();
    *RecPalette_3_get();
    *RecCount_4_get();
    *StubTick_5_get();
    *StubTimeCalls_6_get();
    *TickCount_1_get();
    *cb_ptr_2_get();
}
