pub type BaseTimerEnum = u32;
pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;
pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;
#[repr(C)]
#[derive(Clone)]
pub struct TimerClass {
    Started: i64,
    Accumulated: i64,
    TickType: BaseTimerEnum,
}
impl TimerClass {
pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut on: i32) {
        (&raw mut (*this).Started).write(0_i64);
        (&raw mut (*this).Accumulated).write(0_i64);
        (&raw mut (*this).TickType).write(0_u32);
        (*this).Accumulated = 0_i64;
        (*this).Started = 0_i64;
        (*this).TickType = timer;
        if (on != 0) {
            (unsafe { TimerClass::Start(this as *mut TimerClass) });
        }
    }
pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i64 {
        return (unsafe { TimerClass::Set(this as *mut TimerClass, 0_i64, start) });
    }
unsafe fn Get_Ticks(this: *mut Self) -> i64 {
        return ((*StubTick_0_get_mut()).postfix_inc());
    }
pub unsafe fn Time(this: *mut Self) -> i64 {
        if ((*this).Started != 0) {
            let mut ticks: i64 = (unsafe { TimerClass::Get_Ticks(this) });
            (*this).Accumulated += ((ticks) - (((*this).Started) - (1_i64)));
            (*this).Started = ((ticks) + (1_i64));
        }
        return ((*this).Accumulated);
    }
pub unsafe fn Stop(this: *mut Self) -> i64 {
        let mut time: i64 = (unsafe { TimerClass::Time(this as *mut TimerClass) });
        (*this).Started = 0_i64;
        return (time);
    }
pub unsafe fn Start(this: *mut Self) -> i64 {
        if !((*this).Started != 0) {
            (*this).Started = ((unsafe { TimerClass::Get_Ticks(this) }) + (1_i64));
        }
        return (unsafe { TimerClass::Time(this as *mut TimerClass) });
    }
pub unsafe fn Set(this: *mut Self, mut value: i64, mut start: i32) -> i64 {
        (*this).Started = 0_i64;
        (*this).Accumulated = value;
        if (start != 0) {
            return (unsafe { TimerClass::Start(this as *mut TimerClass) });
        }
        return (unsafe { TimerClass::Time(this as *mut TimerClass) });
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct CountDownTimerClass {
    Started: i64,
    Accumulated: i64,
    TickType: BaseTimerEnum,
    DelayTime: i64,
}
impl CountDownTimerClass {
pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i64 {
        return (unsafe { TimerClass::Reset(this as *mut TimerClass, start) });
    }
pub unsafe fn Stop(this: *mut Self) -> i64 {
        (unsafe { TimerClass::Stop(this as *mut TimerClass) });
        return (unsafe { CountDownTimerClass::Time(this) });
    }
pub unsafe fn Start(this: *mut Self) -> i64 {
        (unsafe { TimerClass::Start(this as *mut TimerClass) });
        return (unsafe { CountDownTimerClass::Time(this) });
    }
pub unsafe fn construct_1(
        this: *mut Self,
        mut timer: BaseTimerEnum,
        mut set: i64,
        mut on: i32,
    ) {
        (&raw mut (*this).DelayTime).write(0_i64);
        (unsafe { TimerClass::construct(this as *mut TimerClass, timer, on) });
        (unsafe { CountDownTimerClass::Set(this, set, on) });
    }
pub unsafe fn construct_2(this: *mut Self, mut timer: BaseTimerEnum, mut on: i32) {
        (&raw mut (*this).DelayTime).write(0_i64);
        (unsafe { TimerClass::construct(this as *mut TimerClass, timer, 0) });
        (*this).DelayTime = 0_i64;
        if (on != 0) {
            (unsafe { CountDownTimerClass::Start(this) });
        }
    }
pub unsafe fn Time(this: *mut Self) -> i64 {
        let mut ticks: i64 = (((*this).DelayTime) - (unsafe { TimerClass::Time(this as *mut TimerClass) }));
        if ((ticks) < (0_i64)) {
            ticks = 0_i64;
        }
        return (ticks);
    }
pub unsafe fn Set(this: *mut Self, mut value: i64, mut start: i32) -> i64 {
        (*this).DelayTime = value;
        (unsafe { TimerClass::Reset(this as *mut TimerClass, start) });
        return (unsafe { CountDownTimerClass::Time(this) });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubTick_0_SyncCell<T>(T);
impl<T> std::ops::Deref for StubTick_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubTick_0_SyncCell<T> {}
unsafe impl<T> Send for StubTick_0_SyncCell<T> {}

unsafe fn __static_init_StubTick_0() -> StubTick_0_SyncCell<i64> {
    StubTick_0_SyncCell(unsafe {  1000_i64 
    })
}

/// The static, initialised exactly once.
pub static StubTick_0: std::sync::OnceLock<StubTick_0_SyncCell<i64>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubTick_0_get() -> &'static i64 {
    &StubTick_0.get_or_init(|| unsafe { __static_init_StubTick_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubTick_0_get_mut() -> &'static mut i64 {
    let cell = StubTick_0.get_or_init(|| unsafe { __static_init_StubTick_0() });
    &mut (*(cell as *const StubTick_0_SyncCell<i64> as *mut StubTick_0_SyncCell<i64>)).0
}

pub unsafe fn CNC_TIMERDWN_W32_TD_Reset() {
    (*StubTick_0_get_mut()) = 1000_i64;
}
pub unsafe fn CNC_TIMERDWN_W32_TD_SetTick(mut value: i64) {
    (*StubTick_0_get_mut()) = value;
}
pub unsafe fn CNC_TIMERDWN_W32_TD_Tick() -> i64 {
    return (*StubTick_0_get_mut());
}

pub unsafe fn __cpp2rust_init_globals() {
    *StubTick_0_get();
}
