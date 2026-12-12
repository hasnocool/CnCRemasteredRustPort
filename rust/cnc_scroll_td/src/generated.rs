const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
pub type BaseTimerEnum = u32;
pub const BaseTimerEnum_BT_SYSTEM: BaseTimerEnum = 0;
pub const BaseTimerEnum_BT_USER: BaseTimerEnum = 1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TimerClass {
    Started: i32,
    Accumulated: i32,
    TickType: BaseTimerEnum,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CountDownTimerClass {
    // The shipped private base `TimerClass` (`TIMER.H:64-88`), flattened ahead
    // of the derived storage exactly as the C++ layout places it.
    // cnc_long pin: long -> i32.
    Started: i32,
    Accumulated: i32,
    TickType: BaseTimerEnum,
    pub DelayTime: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HelpClass {}
impl Default for HelpClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: HelpClass = std::mem::zeroed();

                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct ScrollClass {
    IsAutoScroll: u32,
    Inertia: i32,
}
impl Default for ScrollClass {
    fn default() -> Self {
        unsafe {
            let mut __v: ScrollClass = std::mem::zeroed();
            ScrollClass::construct_0(&raw mut __v);
            __v
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Counter_2_SyncCell<T>(T);
impl<T> std::ops::Deref for Counter_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Counter_2_SyncCell<T> {}
unsafe impl<T> Send for Counter_2_SyncCell<T> {}

unsafe fn __static_init_Counter_2() -> Counter_2_SyncCell<CountDownTimerClass> {
    Counter_2_SyncCell(unsafe {
        {
            let mut __v: CountDownTimerClass = std::mem::zeroed();
            CountDownTimerClass::construct(&raw mut __v, BaseTimerEnum_BT_SYSTEM, 0);
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Counter_2: std::sync::OnceLock<Counter_2_SyncCell<CountDownTimerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Counter_2_get() -> &'static CountDownTimerClass {
    &Counter_2.get_or_init(|| unsafe { __static_init_Counter_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Counter_2_get_mut() -> &'static mut CountDownTimerClass {
    let cell = Counter_2.get_or_init(|| unsafe { __static_init_Counter_2() });
    &mut (*(cell as *const Counter_2_SyncCell<CountDownTimerClass> as *mut Counter_2_SyncCell<CountDownTimerClass>)).0
}
impl ScrollClass {
    /// `ScrollClass::ScrollClass(void)` -- `SCROLL.CPP:60-66`, restored.
    ///
    /// cpp2rust emitted this body inside `DefaultConstructibleUnsafe`, which
    /// the normaliser drops. Autoscroll starts on, the static counter is armed
    /// to `SCROLL_DELAY` (the shipped unconditional 1) and started, and
    /// inertia starts at 0.
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).IsAutoScroll = (true as u32);
        (unsafe {
            CountDownTimerClass::Set(
                &raw mut (*Counter_2_get_mut()),
                1_i32,
                1,
            )
        });
        (*this).Inertia = 0;
        (unsafe {
            CountDownTimerClass::Start(&raw mut (*Counter_2_get_mut()))
        });
    }

pub unsafe fn Set_Autoscroll(this: *mut Self, mut control: i32) -> bool {
        let mut old: bool = ((*this).IsAutoScroll != 0);
        'switch: {
            match { control } {
                __v if __v == -1_i32 => {
                    (*this).IsAutoScroll = (!((*this).IsAutoScroll != 0) as u32);
                    break 'switch;
                }
                _ => {
                    (*this).IsAutoScroll = (control as u32);
                    break 'switch;
                }
            }
        };
        return (old);
    }
pub unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        (unsafe { HelpClass::AI(&mut *(self as *mut ScrollClass as *mut HelpClass), input, x, y) });
    }
pub unsafe fn Init_IO(&mut self) {
        (unsafe {
            CountDownTimerClass::Set(
                &raw mut (*Counter_2_get_mut()),
                0,
                1,
            )
        });
        (unsafe { HelpClass::Init_IO(&mut *(self as *mut ScrollClass as *mut HelpClass)) });
    }
pub unsafe fn Code_Pointers(&mut self) {
        (unsafe { HelpClass::Code_Pointers(&mut *(self as *mut ScrollClass as *mut HelpClass)) });
    }
pub unsafe fn Decode_Pointers(&mut self) {
        (unsafe { HelpClass::Decode_Pointers(&mut *(self as *mut ScrollClass as *mut HelpClass)) });
    }
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
impl TimerClass {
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
        return (*CountDownStubTicks_0_get_mut());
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
pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i32 {
        return (unsafe { TimerClass::Set(this, 0, start) });
    }
}
impl CountDownTimerClass {
pub unsafe fn construct(this: *mut Self, mut timer: BaseTimerEnum, mut on: i32) {
        (&raw mut (*this).DelayTime).write(0_i32);
        (*this).DelayTime = 0;
        if (on != 0) {
            (unsafe { CountDownTimerClass::Start(this) });
        }
    }
pub unsafe fn Time(this: *mut Self) -> i32 {
        let mut ticks: i32 = (((*this).DelayTime) - (unsafe { TimerClass::Time(&mut *(this as *mut CountDownTimerClass as *mut TimerClass)) }));
        if ((ticks) < (0)) {
            ticks = 0;
        }
        return (ticks);
    }
pub unsafe fn Set(this: *mut Self, mut value: i32, mut start: i32) -> i32 {
        (*this).DelayTime = value;
        (unsafe { TimerClass::Reset(&mut *(this as *mut CountDownTimerClass as *mut TimerClass), start) });
        return (unsafe { CountDownTimerClass::Time(this) });
    }
pub unsafe fn Stop(this: *mut Self) -> i32 {
        (unsafe { TimerClass::Stop(&mut *(this as *mut CountDownTimerClass as *mut TimerClass)) });
        return (unsafe { CountDownTimerClass::Time(this) });
    }
pub unsafe fn Start(this: *mut Self) -> i32 {
        (unsafe { TimerClass::Start(&mut *(this as *mut CountDownTimerClass as *mut TimerClass)) });
        return (unsafe { CountDownTimerClass::Time(this) });
    }
pub unsafe fn Reset(this: *mut Self, mut start: i32) -> i32 {
        return (unsafe { TimerClass::Reset(&mut *(this as *mut CountDownTimerClass as *mut TimerClass), start) });
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CountDownStubTicks_0_SyncCell<T>(T);
impl<T> std::ops::Deref for CountDownStubTicks_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CountDownStubTicks_0_SyncCell<T> {}
unsafe impl<T> Send for CountDownStubTicks_0_SyncCell<T> {}

unsafe fn __static_init_CountDownStubTicks_0() -> CountDownStubTicks_0_SyncCell<i32> {
    CountDownStubTicks_0_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CountDownStubTicks_0: std::sync::OnceLock<CountDownStubTicks_0_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CountDownStubTicks_0_get() -> &'static i32 {
    &CountDownStubTicks_0.get_or_init(|| unsafe { __static_init_CountDownStubTicks_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CountDownStubTicks_0_get_mut() -> &'static mut i32 {
    let cell = CountDownStubTicks_0.get_or_init(|| unsafe { __static_init_CountDownStubTicks_0() });
    &mut (*(cell as *const CountDownStubTicks_0_SyncCell<i32> as *mut CountDownStubTicks_0_SyncCell<i32>)).0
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

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_Scroll_BaseRecord {
    pub AICalls: i32,
    pub AIX: [i32; 4],
    pub AIY: [i32; 4],
    pub AIInput: [u32; 4],
    pub InitIOCalls: i32,
    pub CodeCalls: i32,
    pub DecodeCalls: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BaseRecord_3_SyncCell<T>(T);
impl<T> std::ops::Deref for BaseRecord_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BaseRecord_3_SyncCell<T> {}
unsafe impl<T> Send for BaseRecord_3_SyncCell<T> {}

unsafe fn __static_init_BaseRecord_3() -> BaseRecord_3_SyncCell<CNC_Scroll_BaseRecord> {
    BaseRecord_3_SyncCell(unsafe {  <CNC_Scroll_BaseRecord>::default()
    })
}

/// The static, initialised exactly once.
pub static BaseRecord_3: std::sync::OnceLock<BaseRecord_3_SyncCell<CNC_Scroll_BaseRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BaseRecord_3_get() -> &'static CNC_Scroll_BaseRecord {
    &BaseRecord_3.get_or_init(|| unsafe { __static_init_BaseRecord_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BaseRecord_3_get_mut() -> &'static mut CNC_Scroll_BaseRecord {
    let cell = BaseRecord_3.get_or_init(|| unsafe { __static_init_BaseRecord_3() });
    &mut (*(cell as *const BaseRecord_3_SyncCell<CNC_Scroll_BaseRecord> as *mut BaseRecord_3_SyncCell<CNC_Scroll_BaseRecord>)).0
}
impl HelpClass {
pub unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        let mut i: i32 = (*BaseRecord_3_get_mut()).AICalls;
        if ((i) < (4)) {
            (*BaseRecord_3_get_mut()).AIX[(i) as usize] = x;
            (*BaseRecord_3_get_mut()).AIY[(i) as usize] = y;
            (*BaseRecord_3_get_mut()).AIInput[(i) as usize] =
                ((*input) as u32);
        }
        (*BaseRecord_3_get_mut())
            .AICalls
            .postfix_inc();
    }
pub unsafe fn Init_IO(&mut self) {
        (*BaseRecord_3_get_mut())
            .InitIOCalls
            .postfix_inc();
    }
pub unsafe fn Code_Pointers(&mut self) {
        (*BaseRecord_3_get_mut())
            .CodeCalls
            .postfix_inc();
    }
pub unsafe fn Decode_Pointers(&mut self) {
        (*BaseRecord_3_get_mut())
            .DecodeCalls
            .postfix_inc();
    }
}

pub unsafe fn CNC_Scroll_Base_Record_Get_4() -> *const CNC_Scroll_BaseRecord {
    return (&raw mut (*BaseRecord_3_get_mut())
        as *mut CNC_Scroll_BaseRecord)
        .cast_const();
}
pub unsafe fn CNC_Scroll_Base_Record_Reset_5() {
    (*BaseRecord_3_get_mut()).AICalls = 0;
    (*BaseRecord_3_get_mut()).InitIOCalls = 0;
    (*BaseRecord_3_get_mut()).CodeCalls = 0;
    (*BaseRecord_3_get_mut()).DecodeCalls = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*BaseRecord_3_get_mut()).AIX[(i) as usize] =
                    -1_i32;
                (*BaseRecord_3_get_mut()).AIY[(i) as usize] =
                    -1_i32;
                (*BaseRecord_3_get_mut()).AIInput
                    [(i) as usize] = 4294967295_u32;
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn CNC_Scroll_Set_Ticks_6(mut ticks: i32) {
    (*CountDownStubTicks_0_get_mut()) = ticks;
}
pub unsafe fn CNC_Scroll_Get_Ticks_7() -> i32 {
    return (*CountDownStubTicks_0_get_mut());
}

pub unsafe fn __cpp2rust_init_globals() {
    *Counter_2_get();
    *CountDownStubTicks_0_get();
    *TimerSystemOn_1_get();
    *BaseRecord_3_get();
}

// ---------------------------------------------------------------------------
// Stable names for the module's state and its closure recorder. cpp2rust
// numbers globals per translation unit; the crate wrapper must not depend on
// those numbers. The values are the shipped `SCROLL.CPP:60-66` state and the
// `scrollstub.cpp` record of the base hooks.
// ---------------------------------------------------------------------------

pub unsafe fn cnc_scroll_td_counter() -> i32 {
    (*Counter_2_get()).DelayTime
}

pub unsafe fn cnc_scroll_td_get_auto_scroll(this: *const ScrollClass) -> bool {
    ((*this).IsAutoScroll != 0)
}

pub unsafe fn cnc_scroll_td_get_inertia(this: *const ScrollClass) -> i32 {
    (*this).Inertia
}

pub unsafe fn cnc_scroll_td_base_record() -> *const CNC_Scroll_BaseRecord {
    CNC_Scroll_Base_Record_Get_4()
}

pub unsafe fn cnc_scroll_td_base_reset() {
    CNC_Scroll_Base_Record_Reset_5()
}

pub unsafe fn cnc_scroll_td_set_ticks(ticks: i32) {
    CNC_Scroll_Set_Ticks_6(ticks);
}

pub unsafe fn cnc_scroll_td_get_ticks() -> i32 {
    CNC_Scroll_Get_Ticks_7()
}
