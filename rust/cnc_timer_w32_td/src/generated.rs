const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type BaseTimerEnum = u32;
pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;
pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;
#[repr(C)]
#[derive(Clone)]
pub struct WinTimerClass {
    TimerHandle: u32,
    Frequency: u32,
    TrueRate: u32,
    SysTicks: u32,
    UserTicks: u32,
    UserRate: u32,
}
impl WinTimerClass {
pub unsafe fn construct(this: *mut Self, mut freq: u32, mut partial: i32) {
        (&raw mut (*this).TimerHandle).write(0_u32);
        (&raw mut (*this).Frequency).write(0_u32);
        (&raw mut (*this).TrueRate).write(0_u32);
        (&raw mut (*this).SysTicks).write(0_u32);
        (&raw mut (*this).UserTicks).write(0_u32);
        (&raw mut (*this).UserRate).write(0_u32);
        (*this).TimerHandle = 0_u32;
        (*this).Frequency = freq;
        (*this).TrueRate = 0_u32;
        (*this).SysTicks = 0_u32;
        (*this).UserTicks = 0_u32;
        (*this).UserRate = 0_u32;
    }
pub unsafe fn Update_Tick_Count(this: *mut Self) {
        (*this).SysTicks = (*StubSysTick_2_get_mut());
        (*this).UserTicks = (*StubUserTick_3_get_mut());
    }
pub unsafe fn Get_System_Tick_Count(this: *mut Self) -> u32 {
        return (*StubSysTick_2_get_mut());
    }
pub unsafe fn Get_User_Tick_Count(this: *mut Self) -> u32 {
        return (*StubUserTick_3_get_mut());
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct TimerClass {
    Started: i32,
    Accumulated: i32,
    TickType: BaseTimerEnum,
}
impl TimerClass {
pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i32 {
        return (unsafe { TimerClass::Set(this, 0, start) });
    }
pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut on: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).Accumulated).write(0_i32);
        (&raw mut (*this).TickType).write(0_u32);
        (*this).Accumulated = 0;
        (*this).Started = 0;
        (*this).TickType = timer;
        if (on != 0) && ((*TimerSystemOn_1_get_mut()) != 0) {
            (unsafe { TimerClass::Start(this) });
        }
    }
unsafe fn Get_Ticks(this: *mut Self) -> i32 {
        if !(*WindowsTimer_0_get_mut()).is_null() {
            'switch: {
                match { ((*this).TickType as i32) } {
                    __v if __v == (BaseTimerEnum_BT_SYSTEM as i32) => {
                        return ((unsafe {
                            WinTimerClass::Get_System_Tick_Count(
                                &raw mut (*(*WindowsTimer_0_get_mut())),
                            )
                        }) as i32);
                    }
                    __v if __v == (BaseTimerEnum_BT_USER as i32) => {
                        return ((unsafe {
                            WinTimerClass::Get_User_Tick_Count(
                                &raw mut (*(*WindowsTimer_0_get_mut())),
                            )
                        }) as i32);
                    }
                    _ => {}
                }
            };
        }
        return 0;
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
struct StubSysTick_2_SyncCell<T>(T);
impl<T> std::ops::Deref for StubSysTick_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubSysTick_2_SyncCell<T> {}
unsafe impl<T> Send for StubSysTick_2_SyncCell<T> {}

unsafe fn __static_init_StubSysTick_2() -> StubSysTick_2_SyncCell<u32> {
    StubSysTick_2_SyncCell(unsafe {  1000_u32
    })
}

/// The static, initialised exactly once.
pub static StubSysTick_2: std::sync::OnceLock<StubSysTick_2_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubSysTick_2_get() -> &'static u32 {
    &StubSysTick_2.get_or_init(|| unsafe { __static_init_StubSysTick_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubSysTick_2_get_mut() -> &'static mut u32 {
    let cell = StubSysTick_2.get_or_init(|| unsafe { __static_init_StubSysTick_2() });
    &mut (*(cell as *const StubSysTick_2_SyncCell<u32> as *mut StubSysTick_2_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubUserTick_3_SyncCell<T>(T);
impl<T> std::ops::Deref for StubUserTick_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubUserTick_3_SyncCell<T> {}
unsafe impl<T> Send for StubUserTick_3_SyncCell<T> {}

unsafe fn __static_init_StubUserTick_3() -> StubUserTick_3_SyncCell<u32> {
    StubUserTick_3_SyncCell(unsafe {  500_u32
    })
}

/// The static, initialised exactly once.
pub static StubUserTick_3: std::sync::OnceLock<StubUserTick_3_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubUserTick_3_get() -> &'static u32 {
    &StubUserTick_3.get_or_init(|| unsafe { __static_init_StubUserTick_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubUserTick_3_get_mut() -> &'static mut u32 {
    let cell = StubUserTick_3.get_or_init(|| unsafe { __static_init_StubUserTick_3() });
    &mut (*(cell as *const StubUserTick_3_SyncCell<u32> as *mut StubUserTick_3_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubWinTimer_4_SyncCell<T>(T);
impl<T> std::ops::Deref for StubWinTimer_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubWinTimer_4_SyncCell<T> {}
unsafe impl<T> Send for StubWinTimer_4_SyncCell<T> {}

unsafe fn __static_init_StubWinTimer_4() -> StubWinTimer_4_SyncCell<WinTimerClass> {
    StubWinTimer_4_SyncCell(unsafe {
        {
            let mut __static = {
                let mut __v: WinTimerClass = std::mem::zeroed();
                WinTimerClass::construct(&raw mut __v, 60_u32, 0);
                __v
            };
            __static
        }

    })
}

/// The static, initialised exactly once.
pub static StubWinTimer_4: std::sync::OnceLock<StubWinTimer_4_SyncCell<WinTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubWinTimer_4_get() -> &'static WinTimerClass {
    &StubWinTimer_4.get_or_init(|| unsafe { __static_init_StubWinTimer_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubWinTimer_4_get_mut() -> &'static mut WinTimerClass {
    let cell = StubWinTimer_4.get_or_init(|| unsafe { __static_init_StubWinTimer_4() });
    &mut (*(cell as *const StubWinTimer_4_SyncCell<WinTimerClass> as *mut StubWinTimer_4_SyncCell<WinTimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TimerSystemOn_1_SyncCell<T>(T);
impl<T> std::ops::Deref for TimerSystemOn_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TimerSystemOn_1_SyncCell<T> {}
unsafe impl<T> Send for TimerSystemOn_1_SyncCell<T> {}

unsafe fn __static_init_TimerSystemOn_1() -> TimerSystemOn_1_SyncCell<i32> {
    TimerSystemOn_1_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static TimerSystemOn_1: std::sync::OnceLock<TimerSystemOn_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TimerSystemOn_1_get() -> &'static i32 {
    &TimerSystemOn_1.get_or_init(|| unsafe { __static_init_TimerSystemOn_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TimerSystemOn_1_get_mut() -> &'static mut i32 {
    let cell = TimerSystemOn_1.get_or_init(|| unsafe { __static_init_TimerSystemOn_1() });
    &mut (*(cell as *const TimerSystemOn_1_SyncCell<i32> as *mut TimerSystemOn_1_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowsTimer_0_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowsTimer_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowsTimer_0_SyncCell<T> {}
unsafe impl<T> Send for WindowsTimer_0_SyncCell<T> {}

unsafe fn __static_init_WindowsTimer_0() -> WindowsTimer_0_SyncCell<*mut WinTimerClass> {
    WindowsTimer_0_SyncCell(unsafe {
        (&raw mut (*StubWinTimer_4_get_mut())
            as *mut WinTimerClass)

    })
}

/// The static, initialised exactly once.
pub static WindowsTimer_0: std::sync::OnceLock<WindowsTimer_0_SyncCell<*mut WinTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowsTimer_0_get() -> &'static *mut WinTimerClass {
    &WindowsTimer_0.get_or_init(|| unsafe { __static_init_WindowsTimer_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowsTimer_0_get_mut() -> &'static mut *mut WinTimerClass {
    let cell = WindowsTimer_0.get_or_init(|| unsafe { __static_init_WindowsTimer_0() });
    &mut (*(cell as *const WindowsTimer_0_SyncCell<*mut WinTimerClass> as *mut WindowsTimer_0_SyncCell<*mut WinTimerClass>)).0
}

pub unsafe fn CNC_TIMER_W32_TD_Reset() {
    (*StubSysTick_2_get_mut()) = 1000_u32;
    (*StubUserTick_3_get_mut()) = 500_u32;
    (*TimerSystemOn_1_get_mut()) = 1;
    (*WindowsTimer_0_get_mut()) =
        (&raw mut (*StubWinTimer_4_get_mut())
            as *mut WinTimerClass);
}
pub unsafe fn CNC_TIMER_W32_TD_SetSysTick(mut value: u32) {
    (*StubSysTick_2_get_mut()) = value;
}
pub unsafe fn CNC_TIMER_W32_TD_SetUserTick(mut value: u32) {
    (*StubUserTick_3_get_mut()) = value;
}
pub unsafe fn CNC_TIMER_W32_TD_GetSysTick() -> u32 {
    return (*StubSysTick_2_get_mut());
}
pub unsafe fn CNC_TIMER_W32_TD_GetUserTick() -> u32 {
    return (*StubUserTick_3_get_mut());
}
pub unsafe fn CNC_TIMER_W32_TD_SetTimerSystemOn(mut value: i32) {
    (*TimerSystemOn_1_get_mut()) = value;
}
pub unsafe fn CNC_TIMER_W32_TD_GetTimerSystemOn() -> i32 {
    return (*TimerSystemOn_1_get_mut());
}
pub unsafe fn CNC_TIMER_W32_TD_SetWindowsTimerNull(mut null_value: i32) {
    (*WindowsTimer_0_get_mut()) = if (null_value != 0) {
        std::ptr::null_mut()
    } else {
        (&raw mut (*StubWinTimer_4_get_mut())
            as *mut WinTimerClass)
    };
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);

pub unsafe fn __cpp2rust_init_globals() {
    *StubSysTick_2_get();
    *StubUserTick_3_get();
    StubWinTimer_4_get();
    *TimerSystemOn_1_get();
    *WindowsTimer_0_get();
}
