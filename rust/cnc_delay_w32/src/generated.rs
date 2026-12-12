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
        (*StubCtorCount_0_get_mut()).postfix_inc();
        if (on != 0) {
            (unsafe { TimerClass::Start(this) });
        }
    }
pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i32 {
        return (unsafe { TimerClass::Set(this, 0, start) });
    }
unsafe fn Get_Ticks(this: *mut Self) -> i32 {
        return ((*StubTick_1_get_mut()).postfix_inc());
    }
pub unsafe fn Time(this: *mut Self) -> i32 {
        (*StubTimeCalls_2_get_mut()).postfix_inc();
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
struct StubTick_1_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTick_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTick_1_SyncCell<T> {}
unsafe impl<T> Send for StubTick_1_SyncCell<T> {}

unsafe fn __static_init_StubTick_1() -> StubTick_1_SyncCell<i32> {
    StubTick_1_SyncCell(unsafe {  1000
    })
}

/// The static, initialised exactly once.
pub static StubTick_1: std::sync::OnceLock<StubTick_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTick_1_get() -> &'static i32 {
    &StubTick_1.get_or_init(|| unsafe { __static_init_StubTick_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTick_1_get_mut() -> &'static mut i32 {
    let cell = StubTick_1.get_or_init(|| unsafe { __static_init_StubTick_1() });
    &mut (*(cell as *const StubTick_1_SyncCell<i32> as *mut StubTick_1_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubTimeCalls_2_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTimeCalls_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTimeCalls_2_SyncCell<T> {}
unsafe impl<T> Send for StubTimeCalls_2_SyncCell<T> {}

unsafe fn __static_init_StubTimeCalls_2() -> StubTimeCalls_2_SyncCell<i32> {
    StubTimeCalls_2_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubTimeCalls_2: std::sync::OnceLock<StubTimeCalls_2_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTimeCalls_2_get() -> &'static i32 {
    &StubTimeCalls_2.get_or_init(|| unsafe { __static_init_StubTimeCalls_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTimeCalls_2_get_mut() -> &'static mut i32 {
    let cell = StubTimeCalls_2.get_or_init(|| unsafe { __static_init_StubTimeCalls_2() });
    &mut (*(cell as *const StubTimeCalls_2_SyncCell<i32> as *mut StubTimeCalls_2_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubCtorCount_0_SyncCell<T>(T);
impl<T> std::ops::Deref for StubCtorCount_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubCtorCount_0_SyncCell<T> {}
unsafe impl<T> Send for StubCtorCount_0_SyncCell<T> {}

unsafe fn __static_init_StubCtorCount_0() -> StubCtorCount_0_SyncCell<i32> {
    StubCtorCount_0_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubCtorCount_0: std::sync::OnceLock<StubCtorCount_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubCtorCount_0_get() -> &'static i32 {
    &StubCtorCount_0.get_or_init(|| unsafe { __static_init_StubCtorCount_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubCtorCount_0_get_mut() -> &'static mut i32 {
    let cell = StubCtorCount_0.get_or_init(|| unsafe { __static_init_StubCtorCount_0() });
    &mut (*(cell as *const StubCtorCount_0_SyncCell<i32> as *mut StubCtorCount_0_SyncCell<i32>)).0
}

pub unsafe fn CNC_DELAY_W32_Reset() {
    (*StubTick_1_get_mut()) = 1000;
    (*StubTimeCalls_2_get_mut()) = 0;
    (*StubCtorCount_0_get_mut()) = 0;
}
pub unsafe fn CNC_DELAY_W32_SetTick(mut value: i32) {
    (*StubTick_1_get_mut()) = value;
}
pub unsafe fn CNC_DELAY_W32_Tick() -> i32 {
    return (*StubTick_1_get_mut());
}
pub unsafe fn CNC_DELAY_W32_TimeCalls() -> i32 {
    return (*StubTimeCalls_2_get_mut());
}
pub unsafe fn CNC_DELAY_W32_CtorCount() -> i32 {
    return (*StubCtorCount_0_get_mut());
}
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub unsafe fn Delay(mut duration: i32) {
    let mut count: u32 = 0_u32;
    let mut timer: TimerClass = std::mem::zeroed();
    TimerClass::construct(&raw mut timer, BaseTimerEnum_BT_SYSTEM, 1);
    'loop_: while (duration.postfix_dec() != 0) {
        count = ((((unsafe { TimerClass::Time(&raw mut timer) }) as i64) + (1_i64)) as u32);
        'loop__2: while ((count) >= ((unsafe { TimerClass::Time(&raw mut timer) }) as u32)) {}
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    *StubTick_1_get();
    *StubTimeCalls_2_get();
    *StubCtorCount_0_get();
}
