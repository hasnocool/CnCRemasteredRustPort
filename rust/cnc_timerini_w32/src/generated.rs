use std::ffi::{c_char, c_void};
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
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type BaseTimerEnum = u32;
pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;
pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;
#[repr(C)]
#[derive(Clone)]
pub struct TimerClass {
    pub Started: i32,
    pub Accumulated: i32,
    pub TickType: BaseTimerEnum,
}
impl TimerClass {
pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut start: i32) {
        (&raw mut (*this).Started).write(0_i32);
        (&raw mut (*this).Accumulated).write(0_i32);
        (&raw mut (*this).TickType).write(0_u32);
        (*this).Started = 0;
        (*this).Accumulated = 0;
        (*this).TickType = timer;
    }
pub unsafe fn Start(this: *mut Self) -> i32 {
        (*StartCalls_18_get_mut()).postfix_inc();
        return (unsafe { TimerClass::Time(this) });
    }
pub unsafe fn Time(this: *mut Self) -> i32 {
        return ((*this).Accumulated);
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct CountDownTimerClass {
    pub DelayTime: i32,
    pub Base: TimerClass,
}
impl CountDownTimerClass {
    pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut on: i32) {
        (&raw mut (*this).DelayTime).write(0_i32);
        TimerClass::construct(&raw mut (*this).Base, timer, 0);
        (*this).DelayTime = 0;
    }
}
#[repr(C)]
#[derive(Clone)]
pub struct WinTimerClass {
    pub TimerHandle: u32,
    pub Frequency: u32,
    pub TrueRate: u32,
    pub SysTicks: u32,
    pub UserTicks: u32,
    pub UserRate: u32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BeginCalls_6_SyncCell<T>(T);
impl<T> std::ops::Deref for BeginCalls_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BeginCalls_6_SyncCell<T> {}
unsafe impl<T> Send for BeginCalls_6_SyncCell<T> {}

unsafe fn __static_init_BeginCalls_6() -> BeginCalls_6_SyncCell<i32> {
    BeginCalls_6_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BeginCalls_6: std::sync::OnceLock<BeginCalls_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BeginCalls_6_get() -> &'static i32 {
    &BeginCalls_6.get_or_init(|| unsafe { __static_init_BeginCalls_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BeginCalls_6_get_mut() -> &'static mut i32 {
    let cell = BeginCalls_6.get_or_init(|| unsafe { __static_init_BeginCalls_6() });
    &mut (*(cell as *const BeginCalls_6_SyncCell<i32> as *mut BeginCalls_6_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BeginPeriod_7_SyncCell<T>(T);
impl<T> std::ops::Deref for BeginPeriod_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BeginPeriod_7_SyncCell<T> {}
unsafe impl<T> Send for BeginPeriod_7_SyncCell<T> {}

unsafe fn __static_init_BeginPeriod_7() -> BeginPeriod_7_SyncCell<u32> {
    BeginPeriod_7_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static BeginPeriod_7: std::sync::OnceLock<BeginPeriod_7_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BeginPeriod_7_get() -> &'static u32 {
    &BeginPeriod_7.get_or_init(|| unsafe { __static_init_BeginPeriod_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BeginPeriod_7_get_mut() -> &'static mut u32 {
    let cell = BeginPeriod_7.get_or_init(|| unsafe { __static_init_BeginPeriod_7() });
    &mut (*(cell as *const BeginPeriod_7_SyncCell<u32> as *mut BeginPeriod_7_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EndCalls_8_SyncCell<T>(T);
impl<T> std::ops::Deref for EndCalls_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EndCalls_8_SyncCell<T> {}
unsafe impl<T> Send for EndCalls_8_SyncCell<T> {}

unsafe fn __static_init_EndCalls_8() -> EndCalls_8_SyncCell<i32> {
    EndCalls_8_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static EndCalls_8: std::sync::OnceLock<EndCalls_8_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EndCalls_8_get() -> &'static i32 {
    &EndCalls_8.get_or_init(|| unsafe { __static_init_EndCalls_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EndCalls_8_get_mut() -> &'static mut i32 {
    let cell = EndCalls_8.get_or_init(|| unsafe { __static_init_EndCalls_8() });
    &mut (*(cell as *const EndCalls_8_SyncCell<i32> as *mut EndCalls_8_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EndPeriod_9_SyncCell<T>(T);
impl<T> std::ops::Deref for EndPeriod_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EndPeriod_9_SyncCell<T> {}
unsafe impl<T> Send for EndPeriod_9_SyncCell<T> {}

unsafe fn __static_init_EndPeriod_9() -> EndPeriod_9_SyncCell<u32> {
    EndPeriod_9_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static EndPeriod_9: std::sync::OnceLock<EndPeriod_9_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EndPeriod_9_get() -> &'static u32 {
    &EndPeriod_9.get_or_init(|| unsafe { __static_init_EndPeriod_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EndPeriod_9_get_mut() -> &'static mut u32 {
    let cell = EndPeriod_9.get_or_init(|| unsafe { __static_init_EndPeriod_9() });
    &mut (*(cell as *const EndPeriod_9_SyncCell<u32> as *mut EndPeriod_9_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetCalls_10_SyncCell<T>(T);
impl<T> std::ops::Deref for SetCalls_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetCalls_10_SyncCell<T> {}
unsafe impl<T> Send for SetCalls_10_SyncCell<T> {}

unsafe fn __static_init_SetCalls_10() -> SetCalls_10_SyncCell<i32> {
    SetCalls_10_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static SetCalls_10: std::sync::OnceLock<SetCalls_10_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetCalls_10_get() -> &'static i32 {
    &SetCalls_10.get_or_init(|| unsafe { __static_init_SetCalls_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetCalls_10_get_mut() -> &'static mut i32 {
    let cell = SetCalls_10.get_or_init(|| unsafe { __static_init_SetCalls_10() });
    &mut (*(cell as *const SetCalls_10_SyncCell<i32> as *mut SetCalls_10_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetDelay_11_SyncCell<T>(T);
impl<T> std::ops::Deref for SetDelay_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetDelay_11_SyncCell<T> {}
unsafe impl<T> Send for SetDelay_11_SyncCell<T> {}

unsafe fn __static_init_SetDelay_11() -> SetDelay_11_SyncCell<u32> {
    SetDelay_11_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static SetDelay_11: std::sync::OnceLock<SetDelay_11_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetDelay_11_get() -> &'static u32 {
    &SetDelay_11.get_or_init(|| unsafe { __static_init_SetDelay_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetDelay_11_get_mut() -> &'static mut u32 {
    let cell = SetDelay_11.get_or_init(|| unsafe { __static_init_SetDelay_11() });
    &mut (*(cell as *const SetDelay_11_SyncCell<u32> as *mut SetDelay_11_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetResolution_12_SyncCell<T>(T);
impl<T> std::ops::Deref for SetResolution_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetResolution_12_SyncCell<T> {}
unsafe impl<T> Send for SetResolution_12_SyncCell<T> {}

unsafe fn __static_init_SetResolution_12() -> SetResolution_12_SyncCell<u32> {
    SetResolution_12_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static SetResolution_12: std::sync::OnceLock<SetResolution_12_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetResolution_12_get() -> &'static u32 {
    &SetResolution_12.get_or_init(|| unsafe { __static_init_SetResolution_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetResolution_12_get_mut() -> &'static mut u32 {
    let cell = SetResolution_12.get_or_init(|| unsafe { __static_init_SetResolution_12() });
    &mut (*(cell as *const SetResolution_12_SyncCell<u32> as *mut SetResolution_12_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SetEvent_13_SyncCell<T>(T);
impl<T> std::ops::Deref for SetEvent_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SetEvent_13_SyncCell<T> {}
unsafe impl<T> Send for SetEvent_13_SyncCell<T> {}

unsafe fn __static_init_SetEvent_13() -> SetEvent_13_SyncCell<u32> {
    SetEvent_13_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static SetEvent_13: std::sync::OnceLock<SetEvent_13_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SetEvent_13_get() -> &'static u32 {
    &SetEvent_13.get_or_init(|| unsafe { __static_init_SetEvent_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SetEvent_13_get_mut() -> &'static mut u32 {
    let cell = SetEvent_13.get_or_init(|| unsafe { __static_init_SetEvent_13() });
    &mut (*(cell as *const SetEvent_13_SyncCell<u32> as *mut SetEvent_13_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KillCalls_14_SyncCell<T>(T);
impl<T> std::ops::Deref for KillCalls_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KillCalls_14_SyncCell<T> {}
unsafe impl<T> Send for KillCalls_14_SyncCell<T> {}

unsafe fn __static_init_KillCalls_14() -> KillCalls_14_SyncCell<i32> {
    KillCalls_14_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static KillCalls_14: std::sync::OnceLock<KillCalls_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KillCalls_14_get() -> &'static i32 {
    &KillCalls_14.get_or_init(|| unsafe { __static_init_KillCalls_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KillCalls_14_get_mut() -> &'static mut i32 {
    let cell = KillCalls_14.get_or_init(|| unsafe { __static_init_KillCalls_14() });
    &mut (*(cell as *const KillCalls_14_SyncCell<i32> as *mut KillCalls_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KillId_15_SyncCell<T>(T);
impl<T> std::ops::Deref for KillId_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KillId_15_SyncCell<T> {}
unsafe impl<T> Send for KillId_15_SyncCell<T> {}

unsafe fn __static_init_KillId_15() -> KillId_15_SyncCell<u32> {
    KillId_15_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static KillId_15: std::sync::OnceLock<KillId_15_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KillId_15_get() -> &'static u32 {
    &KillId_15.get_or_init(|| unsafe { __static_init_KillId_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KillId_15_get_mut() -> &'static mut u32 {
    let cell = KillId_15.get_or_init(|| unsafe { __static_init_KillId_15() });
    &mut (*(cell as *const KillId_15_SyncCell<u32> as *mut KillId_15_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct NextTimerId_16_SyncCell<T>(T);
impl<T> std::ops::Deref for NextTimerId_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for NextTimerId_16_SyncCell<T> {}
unsafe impl<T> Send for NextTimerId_16_SyncCell<T> {}

unsafe fn __static_init_NextTimerId_16() -> NextTimerId_16_SyncCell<u32> {
    NextTimerId_16_SyncCell(unsafe {  42_u32
    })
}

/// The static, initialised exactly once.
pub static NextTimerId_16: std::sync::OnceLock<NextTimerId_16_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn NextTimerId_16_get() -> &'static u32 {
    &NextTimerId_16.get_or_init(|| unsafe { __static_init_NextTimerId_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn NextTimerId_16_get_mut() -> &'static mut u32 {
    let cell = NextTimerId_16.get_or_init(|| unsafe { __static_init_NextTimerId_16() });
    &mut (*(cell as *const NextTimerId_16_SyncCell<u32> as *mut NextTimerId_16_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastErrorValue_17_SyncCell<T>(T);
impl<T> std::ops::Deref for LastErrorValue_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastErrorValue_17_SyncCell<T> {}
unsafe impl<T> Send for LastErrorValue_17_SyncCell<T> {}

unsafe fn __static_init_LastErrorValue_17() -> LastErrorValue_17_SyncCell<u32> {
    LastErrorValue_17_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static LastErrorValue_17: std::sync::OnceLock<LastErrorValue_17_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastErrorValue_17_get() -> &'static u32 {
    &LastErrorValue_17.get_or_init(|| unsafe { __static_init_LastErrorValue_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastErrorValue_17_get_mut() -> &'static mut u32 {
    let cell = LastErrorValue_17.get_or_init(|| unsafe { __static_init_LastErrorValue_17() });
    &mut (*(cell as *const LastErrorValue_17_SyncCell<u32> as *mut LastErrorValue_17_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StartCalls_18_SyncCell<T>(T);
impl<T> std::ops::Deref for StartCalls_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StartCalls_18_SyncCell<T> {}
unsafe impl<T> Send for StartCalls_18_SyncCell<T> {}

unsafe fn __static_init_StartCalls_18() -> StartCalls_18_SyncCell<i32> {
    StartCalls_18_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StartCalls_18: std::sync::OnceLock<StartCalls_18_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StartCalls_18_get() -> &'static i32 {
    &StartCalls_18.get_or_init(|| unsafe { __static_init_StartCalls_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StartCalls_18_get_mut() -> &'static mut i32 {
    let cell = StartCalls_18.get_or_init(|| unsafe { __static_init_StartCalls_18() });
    &mut (*(cell as *const StartCalls_18_SyncCell<i32> as *mut StartCalls_18_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DebugBuf_19_SyncCell<T>(T);
impl<T> std::ops::Deref for DebugBuf_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DebugBuf_19_SyncCell<T> {}
unsafe impl<T> Send for DebugBuf_19_SyncCell<T> {}

unsafe fn __static_init_DebugBuf_19() -> DebugBuf_19_SyncCell<[c_char; 256]> {
    DebugBuf_19_SyncCell(unsafe {  [(0 as c_char); 256]
    })
}

/// The static, initialised exactly once.
pub static DebugBuf_19: std::sync::OnceLock<DebugBuf_19_SyncCell<[c_char; 256]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DebugBuf_19_get() -> &'static [c_char; 256] {
    &DebugBuf_19.get_or_init(|| unsafe { __static_init_DebugBuf_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DebugBuf_19_get_mut() -> &'static mut [c_char; 256] {
    let cell = DebugBuf_19.get_or_init(|| unsafe { __static_init_DebugBuf_19() });
    &mut (*(cell as *const DebugBuf_19_SyncCell<[c_char; 256]> as *mut DebugBuf_19_SyncCell<[c_char; 256]>)).0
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
    WindowsTimer_0_SyncCell(unsafe {  std::ptr::null_mut()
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
pub unsafe fn timeBeginPeriod(mut uPeriod: u32) -> u32 {
    (*BeginCalls_6_get_mut()).postfix_inc();
    (*BeginPeriod_7_get_mut()) = uPeriod;
    return ((0) as u32);
}
pub unsafe fn timeEndPeriod(mut uPeriod: u32) -> u32 {
    (*EndCalls_8_get_mut()).postfix_inc();
    (*EndPeriod_9_get_mut()) = uPeriod;
    return ((0) as u32);
}
pub unsafe fn timeSetEvent(
    mut uDelay: u32,
    mut uResolution: u32,
    mut lpFunction: Option<
unsafe fn(u32, u32, u64, u64, u64)>,
    mut dwUser: u64,
    mut fuEvent: u32,
) -> u32 {
    (*SetCalls_10_get_mut()).postfix_inc();
    (*SetDelay_11_get_mut()) = uDelay;
    (*SetResolution_12_get_mut()) = uResolution;
    (*SetEvent_13_get_mut()) = fuEvent;
    return (*NextTimerId_16_get_mut());
}
pub unsafe fn timeKillEvent(mut uTimerID: u32) -> u32 {
    (*KillCalls_14_get_mut()).postfix_inc();
    (*KillId_15_get_mut()) = uTimerID;
    return ((0) as u32);
}
pub unsafe fn GetLastError() -> u64 {
    return ((*LastErrorValue_17_get_mut()) as u64);
}
pub unsafe fn OutputDebugString(mut str: *const c_char) {
    (unsafe {
        let ___dest: *mut c_char =
            (*DebugBuf_19_get_mut()).as_mut_ptr();
        let ___n: usize =
            (::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize);
        cnc_strncpy(___dest, str, ___n)
    });
    (*DebugBuf_19_get_mut())
        [((::std::mem::size_of::<[c_char; 256]>() as usize).wrapping_sub(1_usize))] =
        ('\0' as c_char);
}

pub unsafe fn CNC_TIMERINI_W32_Reset() {
    (*BeginCalls_6_get_mut()) = 0;
    (*BeginPeriod_7_get_mut()) = 0_u32;
    (*EndCalls_8_get_mut()) = 0;
    (*EndPeriod_9_get_mut()) = 0_u32;
    (*SetCalls_10_get_mut()) = 0;
    (*SetDelay_11_get_mut()) = 0_u32;
    (*SetResolution_12_get_mut()) = 0_u32;
    (*SetEvent_13_get_mut()) = 0_u32;
    (*KillCalls_14_get_mut()) = 0;
    (*KillId_15_get_mut()) = 0_u32;
    (*NextTimerId_16_get_mut()) = 42_u32;
    (*LastErrorValue_17_get_mut()) = 0_u32;
    (*StartCalls_18_get_mut()) = 0;
    (*DebugBuf_19_get_mut())[(0) as usize] =
        ('\0' as c_char);
    (*WindowsTimer_0_get_mut()) = std::ptr::null_mut();
}
pub unsafe fn CNC_TIMERINI_W32_BeginCalls() -> i32 {
    return (*BeginCalls_6_get_mut());
}
pub unsafe fn CNC_TIMERINI_W32_BeginPeriod() -> u32 {
    return (*BeginPeriod_7_get_mut());
}
pub unsafe fn CNC_TIMERINI_W32_EndCalls() -> i32 {
    return (*EndCalls_8_get_mut());
}
pub unsafe fn CNC_TIMERINI_W32_EndPeriod() -> u32 {
    return (*EndPeriod_9_get_mut());
}
pub unsafe fn CNC_TIMERINI_W32_SetCalls() -> i32 {
    return (*SetCalls_10_get_mut());
}
pub unsafe fn CNC_TIMERINI_W32_SetDelay() -> u32 {
    return (*SetDelay_11_get_mut());
}
pub unsafe fn CNC_TIMERINI_W32_SetResolution() -> u32 {
    return (*SetResolution_12_get_mut());
}
pub unsafe fn CNC_TIMERINI_W32_SetEvent() -> u32 {
    return (*SetEvent_13_get_mut());
}
pub unsafe fn CNC_TIMERINI_W32_KillCalls() -> i32 {
    return (*KillCalls_14_get_mut());
}
pub unsafe fn CNC_TIMERINI_W32_KillId() -> u32 {
    return (*KillId_15_get_mut());
}
pub unsafe fn CNC_TIMERINI_W32_SetNextTimerId(mut value: u32) {
    (*NextTimerId_16_get_mut()) = value;
}
pub unsafe fn CNC_TIMERINI_W32_SetLastError(mut value: u32) {
    (*LastErrorValue_17_get_mut()) = value;
}
pub unsafe fn CNC_TIMERINI_W32_StartCalls() -> i32 {
    return (*StartCalls_18_get_mut());
}
pub unsafe fn CNC_TIMERINI_W32_DebugString(mut buf: *mut c_char, mut cap: i32) {
    (unsafe {
        cnc_strncpy(
            buf,
            ((*DebugBuf_19_get_mut()).as_mut_ptr())
                .cast_const(),
            (((cap) - (1)) as usize),
        )
    });
    (*buf.offset(((cap) - (1)) as isize)) = ('\0' as c_char);
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
impl WinTimerClass {
pub unsafe fn construct(this: *mut Self, mut freq: u32, mut partial: i32) {
        (&raw mut (*this).TimerHandle).write(0_u32);
        (&raw mut (*this).Frequency).write(0_u32);
        (&raw mut (*this).TrueRate).write(0_u32);
        (&raw mut (*this).SysTicks).write(0_u32);
        (&raw mut (*this).UserTicks).write(0_u32);
        (&raw mut (*this).UserRate).write(0_u32);
        let mut success: i32 = 0_i32;
        (unsafe { timeBeginPeriod((1000_u32).wrapping_div(freq)) });
        (*this).Frequency = freq;
        (*this).SysTicks = 0_u32;
        (*this).UserTicks = 0_u32;
        (*this).TimerHandle = (unsafe {
            timeSetEvent(
                (1000_u32).wrapping_div(freq),
                1_u32,
                Some(Timer_Callback),
                0_u64,
                (((1) | (256)) as u32),
            )
        });
        (*TimerSystemOn_1_get_mut()) = {
            success = ((((*this).TimerHandle) != (0_u32)) as i32);
            success
        };
        if (success != 0) {
            if !(partial != 0) {
                (*WindowsTimer_0_get_mut()) = this;
                (unsafe {
                    TimerClass::Start(
                        &raw mut (*TickCount_2_get_mut()),
                    )
                });
            }
        } else {
            let mut error_str: [c_char; 128] = [(0 as c_char); 128];
            (unsafe {
                cnc_sprintf(
                    error_str.as_mut_ptr(),
                    c"Error - timer system failed to start. Error code %d\n".as_ptr(),
                    Box::new([((unsafe { GetLastError() }) as i32).into()]),
                )
            });
            (unsafe { OutputDebugString((error_str.as_mut_ptr()).cast_const()) });
        }
    }
pub unsafe fn Update_Tick_Count(this: *mut Self) {
        (*this).SysTicks.postfix_inc();
        (*this).UserTicks.postfix_inc();
    }
pub unsafe fn Get_System_Tick_Count(this: *mut Self) -> u32 {
        return ((*this).SysTicks);
    }
pub unsafe fn Get_User_Tick_Count(this: *mut Self) -> u32 {
        return ((*this).UserTicks);
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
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
    TimerSystemOn_1_SyncCell(unsafe {  0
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
struct TickCount_2_SyncCell<T>(T);
impl<T> std::ops::Deref for TickCount_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TickCount_2_SyncCell<T> {}
unsafe impl<T> Send for TickCount_2_SyncCell<T> {}

unsafe fn __static_init_TickCount_2() -> TickCount_2_SyncCell<TimerClass> {
    TickCount_2_SyncCell(unsafe {
    {
        let mut __static = {
            let mut __v: TimerClass = std::mem::zeroed();
            TimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM, 0);
            __v
        };
        __static
    }

    })
}

/// The static, initialised exactly once.
pub static TickCount_2: std::sync::OnceLock<TickCount_2_SyncCell<TimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TickCount_2_get() -> &'static TimerClass {
    &TickCount_2.get_or_init(|| unsafe { __static_init_TickCount_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TickCount_2_get_mut() -> &'static mut TimerClass {
    let cell = TickCount_2.get_or_init(|| unsafe { __static_init_TickCount_2() });
    &mut (*(cell as *const TickCount_2_SyncCell<TimerClass> as *mut TickCount_2_SyncCell<TimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CountDown_3_SyncCell<T>(T);
impl<T> std::ops::Deref for CountDown_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CountDown_3_SyncCell<T> {}
unsafe impl<T> Send for CountDown_3_SyncCell<T> {}

unsafe fn __static_init_CountDown_3() -> CountDown_3_SyncCell<CountDownTimerClass> {
    CountDown_3_SyncCell(unsafe {
        {
            let mut __static = {
                let mut __v: CountDownTimerClass = std::mem::zeroed();
                CountDownTimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM, 0);
                __v
            };
            __static
        }

    })
}

/// The static, initialised exactly once.
pub static CountDown_3: std::sync::OnceLock<CountDown_3_SyncCell<CountDownTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CountDown_3_get() -> &'static CountDownTimerClass {
    &CountDown_3.get_or_init(|| unsafe { __static_init_CountDown_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CountDown_3_get_mut() -> &'static mut CountDownTimerClass {
    let cell = CountDown_3.get_or_init(|| unsafe { __static_init_CountDown_3() });
    &mut (*(cell as *const CountDown_3_SyncCell<CountDownTimerClass> as *mut CountDown_3_SyncCell<CountDownTimerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TimerThreadHandle_4_SyncCell<T>(T);
impl<T> std::ops::Deref for TimerThreadHandle_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TimerThreadHandle_4_SyncCell<T> {}
unsafe impl<T> Send for TimerThreadHandle_4_SyncCell<T> {}

unsafe fn __static_init_TimerThreadHandle_4() -> TimerThreadHandle_4_SyncCell<*mut c_void> {
    TimerThreadHandle_4_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static TimerThreadHandle_4: std::sync::OnceLock<TimerThreadHandle_4_SyncCell<*mut c_void>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TimerThreadHandle_4_get() -> &'static *mut c_void {
    &TimerThreadHandle_4.get_or_init(|| unsafe { __static_init_TimerThreadHandle_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TimerThreadHandle_4_get_mut() -> &'static mut *mut c_void {
    let cell = TimerThreadHandle_4.get_or_init(|| unsafe { __static_init_TimerThreadHandle_4() });
    &mut (*(cell as *const TimerThreadHandle_4_SyncCell<*mut c_void> as *mut TimerThreadHandle_4_SyncCell<*mut c_void>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InTimerCallback_5_SyncCell<T>(T);
impl<T> std::ops::Deref for InTimerCallback_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InTimerCallback_5_SyncCell<T> {}
unsafe impl<T> Send for InTimerCallback_5_SyncCell<T> {}

unsafe fn __static_init_InTimerCallback_5() -> InTimerCallback_5_SyncCell<i32> {
    InTimerCallback_5_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static InTimerCallback_5: std::sync::OnceLock<InTimerCallback_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InTimerCallback_5_get() -> &'static i32 {
    &InTimerCallback_5.get_or_init(|| unsafe { __static_init_InTimerCallback_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InTimerCallback_5_get_mut() -> &'static mut i32 {
    let cell = InTimerCallback_5.get_or_init(|| unsafe { __static_init_InTimerCallback_5() });
    &mut (*(cell as *const InTimerCallback_5_SyncCell<i32> as *mut InTimerCallback_5_SyncCell<i32>)).0
}
pub unsafe fn Timer_Callback(
    mut _a0: u32,
    mut _a1: u32,
    mut _a2: u64,
    mut _a3: u64,
    mut _a4: u64,
) {
    (*InTimerCallback_5_get_mut()).postfix_inc();
    if !(*WindowsTimer_0_get_mut()).is_null() {
        (unsafe {
            WinTimerClass::Update_Tick_Count(
                &raw mut (*(*WindowsTimer_0_get_mut())),
            )
        });
    }
    (*InTimerCallback_5_get_mut()).postfix_dec();
}

pub unsafe fn __cpp2rust_init_globals() {
    *BeginCalls_6_get();
    *BeginPeriod_7_get();
    *EndCalls_8_get();
    *EndPeriod_9_get();
    *SetCalls_10_get();
    *SetDelay_11_get();
    *SetResolution_12_get();
    *SetEvent_13_get();
    *KillCalls_14_get();
    *KillId_15_get();
    *NextTimerId_16_get();
    *LastErrorValue_17_get();
    *StartCalls_18_get();
    *DebugBuf_19_get();
    *WindowsTimer_0_get();
    *TimerSystemOn_1_get();
    TickCount_2_get();
    CountDown_3_get();
    *TimerThreadHandle_4_get();
    *InTimerCallback_5_get();
}

impl WinTimerClass {
    pub unsafe fn destroy_wintimer(this: *mut Self) {
        if ((*this).TimerHandle != 0) {
            timeKillEvent((*this).TimerHandle);
            (*this).TimerHandle = 0;
        }
        *TimerSystemOn_1_get_mut() = 0;
        timeEndPeriod((1000_u32).wrapping_div((*this).Frequency));
    }
}
