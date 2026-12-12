use std::ffi::{c_char, c_void};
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
#[derive(Clone)]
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
unsafe fn Get_Ticks(this: *mut Self) -> i32 {
        return ((*StubTick_2_get_mut()).postfix_inc());
    }
pub unsafe fn Time(this: *mut Self) -> i32 {
        if ((*this).Started != 0) {
            let mut ticks: i32 = (unsafe { TimerClass::Get_Ticks(this) });
            (*this).Accumulated += ((ticks) - (((*this).Started) - (1)));
            (*this).Started = ((ticks) + (1));
        }
        return ((*this).Accumulated);
    }
pub unsafe fn Stop(this: *mut Self) -> i32 {
        let mut time: i32 = (unsafe { TimerClass::Time(this) });
        (*this).Started = 0;
        return (time);
    }
pub unsafe fn Start(this: *mut Self) -> i32 {
        if !((*this).Started != 0) {
            (*this).Started = ((unsafe { TimerClass::Get_Ticks(this) }) + (1));
        }
        return (unsafe { TimerClass::Time(this) });
    }
pub unsafe fn Set(this: *mut Self, mut value: i32, mut start: i32) -> i32 {
        (*this).Started = 0;
        (*this).Accumulated = value;
        if (start != 0) {
            return (unsafe { TimerClass::Start(this) });
        }
        return (unsafe { TimerClass::Time(this) });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubTick_2_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTick_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTick_2_SyncCell<T> {}
unsafe impl<T> Send for StubTick_2_SyncCell<T> {}

unsafe fn __static_init_StubTick_2() -> StubTick_2_SyncCell<i32> {
    StubTick_2_SyncCell(unsafe {  1000
    })
}

/// The static, initialised exactly once.
pub static StubTick_2: std::sync::OnceLock<StubTick_2_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTick_2_get() -> &'static i32 {
    &StubTick_2.get_or_init(|| unsafe { __static_init_StubTick_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTick_2_get_mut() -> &'static mut i32 {
    let cell = StubTick_2.get_or_init(|| unsafe { __static_init_StubTick_2() });
    &mut (*(cell as *const StubTick_2_SyncCell<i32> as *mut StubTick_2_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetPaletteCount_3_SyncCell<T>(T);
impl<T> std::ops::Deref for SetPaletteCount_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetPaletteCount_3_SyncCell<T> {}
unsafe impl<T> Send for SetPaletteCount_3_SyncCell<T> {}

unsafe fn __static_init_SetPaletteCount_3() -> SetPaletteCount_3_SyncCell<i32> {
    SetPaletteCount_3_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetPaletteCount_3: std::sync::OnceLock<SetPaletteCount_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetPaletteCount_3_get() -> &'static i32 {
    &SetPaletteCount_3.get_or_init(|| unsafe { __static_init_SetPaletteCount_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetPaletteCount_3_get_mut() -> &'static mut i32 {
    let cell = SetPaletteCount_3.get_or_init(|| unsafe { __static_init_SetPaletteCount_3() });
    &mut (*(cell as *const SetPaletteCount_3_SyncCell<i32> as *mut SetPaletteCount_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastPalettePtr_4_SyncCell<T>(T);
impl<T> std::ops::Deref for LastPalettePtr_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastPalettePtr_4_SyncCell<T> {}
unsafe impl<T> Send for LastPalettePtr_4_SyncCell<T> {}

unsafe fn __static_init_LastPalettePtr_4() -> LastPalettePtr_4_SyncCell<*mut c_void> {
    LastPalettePtr_4_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static LastPalettePtr_4: std::sync::OnceLock<LastPalettePtr_4_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastPalettePtr_4_get() -> &'static *mut c_void {
    &LastPalettePtr_4.get_or_init(|| unsafe { __static_init_LastPalettePtr_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastPalettePtr_4_get_mut() -> &'static mut *mut c_void {
    let cell = LastPalettePtr_4.get_or_init(|| unsafe { __static_init_LastPalettePtr_4() });
    &mut (*(cell as *const LastPalettePtr_4_SyncCell<*mut c_void> as *mut LastPalettePtr_4_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastPalette_5_SyncCell<T>(T);
impl<T> std::ops::Deref for LastPalette_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastPalette_5_SyncCell<T> {}
unsafe impl<T> Send for LastPalette_5_SyncCell<T> {}

unsafe fn __static_init_LastPalette_5() -> LastPalette_5_SyncCell<[u8; 768]> {
    LastPalette_5_SyncCell(unsafe {  [0_u8; 768]
    })
}

/// The static, initialised exactly once.
pub static LastPalette_5: std::sync::OnceLock<LastPalette_5_SyncCell<[u8; 768]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastPalette_5_get() -> &'static [u8; 768] {
    &LastPalette_5.get_or_init(|| unsafe { __static_init_LastPalette_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastPalette_5_get_mut() -> &'static mut [u8; 768] {
    let cell = LastPalette_5.get_or_init(|| unsafe { __static_init_LastPalette_5() });
    &mut (*(cell as *const LastPalette_5_SyncCell<[u8; 768]> as *mut LastPalette_5_SyncCell<[u8; 768]>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TickCount_0_SyncCell<T>(T);
impl<T> std::ops::Deref for TickCount_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TickCount_0_SyncCell<T> {}
unsafe impl<T> Send for TickCount_0_SyncCell<T> {}

unsafe fn __static_init_TickCount_0() -> TickCount_0_SyncCell<TimerClass> {
    TickCount_0_SyncCell(unsafe {
    {
        let mut __static = {
            let mut __v: TimerClass = std::mem::zeroed();
            TimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM, 1);
            __v
        };
        __static
    }

    })
}

/// The static, initialised exactly once.
pub static TickCount_0: std::sync::OnceLock<TickCount_0_SyncCell<TimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TickCount_0_get() -> &'static TimerClass {
    &TickCount_0.get_or_init(|| unsafe { __static_init_TickCount_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TickCount_0_get_mut() -> &'static mut TimerClass {
    let cell = TickCount_0.get_or_init(|| unsafe { __static_init_TickCount_0() });
    &mut (*(cell as *const TickCount_0_SyncCell<TimerClass> as *mut TickCount_0_SyncCell<TimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct cb_ptr_1_SyncCell<T>(T);
impl<T> std::ops::Deref for cb_ptr_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for cb_ptr_1_SyncCell<T> {}
unsafe impl<T> Send for cb_ptr_1_SyncCell<T> {}

unsafe fn __static_init_cb_ptr_1() -> cb_ptr_1_SyncCell<Option<
unsafe fn()>> {
    cb_ptr_1_SyncCell(unsafe {  None
    })
}

/// The static, initialised exactly once.
pub static cb_ptr_1: std::sync::OnceLock<cb_ptr_1_SyncCell<Option<
unsafe fn()>>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn cb_ptr_1_get() -> &'static Option<
unsafe fn()> {
    &cb_ptr_1.get_or_init(|| unsafe { __static_init_cb_ptr_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn cb_ptr_1_get_mut() -> &'static mut Option<
unsafe fn()> {
    let cell = cb_ptr_1.get_or_init(|| unsafe { __static_init_cb_ptr_1() });
    &mut (*(cell as *const cb_ptr_1_SyncCell<Option<
unsafe fn()>> as *mut cb_ptr_1_SyncCell<Option<
unsafe fn()>>)).0
}
pub unsafe fn Set_Palette(mut palette: *mut c_void) {
    (*SetPaletteCount_3_get_mut()).postfix_inc();
    (*LastPalettePtr_4_get_mut()) = palette;
    if !(palette).is_null() {
        {
            let mut __tmp_0 = { (palette).cast_const() };
            if 768_usize != 0 {
                ::std::ptr::copy_nonoverlapping(
                    __tmp_0,
                    ((*LastPalette_5_get_mut()).as_mut_ptr()
                        as *mut c_void),
                    768_usize,
                )
            }
            ((*LastPalette_5_get_mut()).as_mut_ptr()
                as *mut c_void)
        };
    }
}
pub unsafe fn CNC_MORPHPAL_W32_TD_Reset() {
    (*StubTick_2_get_mut()) = 1000;
    (*SetPaletteCount_3_get_mut()) = 0;
    (*LastPalettePtr_4_get_mut()) = std::ptr::null_mut();
    {
        let mut byte_0 = ((*LastPalette_5_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[u8; 768]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*LastPalette_5_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*cb_ptr_1_get_mut()) = None;
    (unsafe {
        TimerClass::Set(
            &raw mut (*TickCount_0_get_mut()),
            0,
            1,
        )
    });
}
pub unsafe fn CNC_MORPHPAL_W32_TD_SetPaletteCount() -> i32 {
    return (*SetPaletteCount_3_get_mut());
}
pub unsafe fn CNC_MORPHPAL_W32_TD_LastPalettePtr() -> *mut c_void {
    return (*LastPalettePtr_4_get_mut());
}
pub unsafe fn CNC_MORPHPAL_W32_TD_PaletteByte(mut index: i32) -> u8 {
    return ((*LastPalette_5_get_mut())[(index) as usize]);
}
pub unsafe fn CNC_MORPHPAL_W32_TD_CbPtr() -> *mut c_void {
    return (std::mem::transmute::<Option<unsafe fn()>, *mut c_void>(
        (*cb_ptr_1_get_mut()),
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
pub unsafe fn Morph_Palette(
    mut src_pal: *mut c_void,
    mut dst_pal: *mut c_void,
    mut delay: u32,
    mut callback: Option<
unsafe fn()>,
) {
    let mut result: i32 = 0_i32;
    let mut pal_start: u32 = ((unsafe {
        TimerClass::Time(&raw mut (*TickCount_0_get_mut()))
    }) as u32);
    (*cb_ptr_1_get_mut()) = callback;
    'loop_: while true {
        if (!(src_pal).is_null()) && (!(dst_pal).is_null()) {
            result = (unsafe {
                Palette_To_Palette(
                    src_pal,
                    dst_pal,
                    (((unsafe {
                        TimerClass::Time(
                            &raw mut (*TickCount_0_get_mut()),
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
                (unsafe { (*cb_ptr_1_get_mut()).unwrap()() });
            }
        }
    }
    return;
}
pub unsafe fn Palette_To_Palette(
    mut src_palette: *mut c_void,
    mut dst_palette: *mut c_void,
    mut current_time: u32,
    mut delay: u32,
) -> i32 {
    let mut colour: c_char = (0 as c_char);
    let mut diff: c_char = (0 as c_char);
    let mut chgval: i32 = 0_i32;
    let mut lp: i32 = 0_i32;
    let mut change: i32 = 0_i32;
    let mut src_pal: *mut c_char = (src_palette as *mut c_char);
    let mut dst_pal: *mut c_char = (dst_palette as *mut c_char);
    change = {
        lp = 0;
        lp
    };
    'loop_: while ((lp) < (768)) {
        'for_body: {
            if ((current_time) < (delay)) {
                diff = ((((*dst_pal.offset((lp) as isize)) as i32) & ((63 as c_char) as i32))
                    as c_char);
                diff = ((diff as i32)
                    - (((*src_pal.offset((lp) as isize)) as i32) & ((63 as c_char) as i32)))
                    as c_char;
                if (diff != 0) {
                    change = 1;
                }
                chgval = ((((((((diff) as i32) << (8)) / ((delay) as i32)) as u32)
                    .wrapping_mul((current_time)))
                    >> (8)) as i32);
                colour = ((((*src_pal.offset((lp) as isize)) as i32)
                    & ((63 as c_char) as i32)) as c_char);
                colour = ((colour as i32) + ((chgval as c_char) as i32)) as c_char;
            } else {
                colour = ((((*dst_pal.offset((lp) as isize)) as i32)
                    & ((63 as c_char) as i32)) as c_char);
                change = 0;
            }
            (*palette_14_get_mut())[(lp) as usize] = colour;
        }
        lp.postfix_inc();
    }
    (unsafe {
        Set_Palette(
            ((*palette_14_get_mut()).as_mut_ptr()
                as *mut c_void),
        )
    });
    return (change);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct palette_14_SyncCell<T>(T);
impl<T> std::ops::Deref for palette_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for palette_14_SyncCell<T> {}
unsafe impl<T> Send for palette_14_SyncCell<T> {}

unsafe fn __static_init_palette_14() -> palette_14_SyncCell<[c_char; 768]> {
    palette_14_SyncCell(unsafe {  [(0 as c_char); 768]
    })
}

/// The static, initialised exactly once.
pub static palette_14: std::sync::OnceLock<palette_14_SyncCell<[c_char; 768]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn palette_14_get() -> &'static [c_char; 768] {
    &palette_14.get_or_init(|| unsafe { __static_init_palette_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn palette_14_get_mut() -> &'static mut [c_char; 768] {
    let cell = palette_14.get_or_init(|| unsafe { __static_init_palette_14() });
    &mut (*(cell as *const palette_14_SyncCell<[c_char; 768]> as *mut palette_14_SyncCell<[c_char; 768]>)).0
}
pub unsafe fn __cpp2rust_init_globals() {
    *StubTick_2_get();
    *SetPaletteCount_3_get();
    *LastPalettePtr_4_get();
    *LastPalette_5_get();
    let _ = TickCount_0_get();
    *cb_ptr_1_get();
}
