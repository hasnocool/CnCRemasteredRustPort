const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type KeyNumType = u32;
pub const KeyNumType_KN_NONE: KeyNumType = 0;
pub const KeyNumType_KN_BUTTON: KeyNumType = 32768;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SystemTimerClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CDTimerClass_SystemTimerClass_ {
    pub DelayTime: u32,
}
impl CDTimerClass_SystemTimerClass_ {
    pub unsafe fn construct_1(this: *mut Self, mut set: u32) {
        (&raw mut (*this).DelayTime).write(set);
    }
    pub unsafe fn operator_assign_3(
        this: *mut Self,
        mut set: u32,
    ) -> *mut CDTimerClass_SystemTimerClass_ {
        (*this).DelayTime = set;
        return &mut (*this);
    }
}
impl Default for CDTimerClass_SystemTimerClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: CDTimerClass_SystemTimerClass_ =
                    std::mem::zeroed();
                CDTimerClass_SystemTimerClass_::construct_1(&raw mut __v, 0_u32);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct HelpClass {}
impl HelpClass {
pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {}
pub unsafe fn AI(&mut self, input: *mut KeyNumType, x: i32, y: i32) {
        let mut i: i32 = (*BaseRecord_1_get_mut()).AICalls;
        if ((i) < (4)) {
            (*BaseRecord_1_get_mut()).AIX[(i) as usize] = x;
            (*BaseRecord_1_get_mut()).AIY[(i) as usize] = y;
            (*BaseRecord_1_get_mut()).AIInput[(i) as usize] =
                ((*input) as u32);
        }
        (*BaseRecord_1_get_mut())
            .AICalls
            .postfix_inc();
    }
pub unsafe fn Init_IO(&mut self) {
        (*BaseRecord_1_get_mut())
            .InitIOCalls
            .postfix_inc();
    }
}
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
impl ScrollClass {
    /// `ScrollClass::ScrollClass(void)` -- `SCROLL.CPP:56-59`, restored.
    ///
    /// cpp2rust emitted this body inside `DefaultConstructibleUnsafe`, which
    /// the normaliser drops. Autoscroll starts on, the static counter is armed
    /// to `SCROLL_DELAY` (1 in the shipped Win32 build), inertia starts at 0.
    pub unsafe fn construct_0(this: *mut Self) {
        (*this).IsAutoScroll = (true as u32);
        (unsafe {
            CDTimerClass_SystemTimerClass_::operator_assign_3(
                &raw mut (*Counter_0_get_mut()),
                1_u32,
            )
        });
        (*this).Inertia = 0;
    }

pub unsafe fn construct_1(this: *mut Self, x: *const NoInitClass) {
        (&raw mut (*this).IsAutoScroll).write(0_u32);
        (&raw mut (*this).Inertia).write(0_i32);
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
            CDTimerClass_SystemTimerClass_::operator_assign_3(
                &raw mut (*Counter_0_get_mut()),
                0_u32,
            )
        });
        (unsafe { HelpClass::Init_IO(&mut *(self as *mut ScrollClass as *mut HelpClass)) });
    }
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
struct Counter_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Counter_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Counter_0_SyncCell<T> {}
unsafe impl<T> Send for Counter_0_SyncCell<T> {}

unsafe fn __static_init_Counter_0() -> Counter_0_SyncCell<CDTimerClass_SystemTimerClass_> {
    Counter_0_SyncCell(unsafe {
        {
            let mut __v: CDTimerClass_SystemTimerClass_ =
                std::mem::zeroed();
            CDTimerClass_SystemTimerClass_::construct_1(&raw mut __v, 0_u32);
            __v
        }

    })
}

/// The static, initialised exactly once.
pub static Counter_0: std::sync::OnceLock<Counter_0_SyncCell<CDTimerClass_SystemTimerClass_>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Counter_0_get() -> &'static CDTimerClass_SystemTimerClass_ {
    &Counter_0.get_or_init(|| unsafe { __static_init_Counter_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Counter_0_get_mut() -> &'static mut CDTimerClass_SystemTimerClass_ {
    let cell = Counter_0.get_or_init(|| unsafe { __static_init_Counter_0() });
    &mut (*(cell as *const Counter_0_SyncCell<CDTimerClass_SystemTimerClass_> as *mut Counter_0_SyncCell<CDTimerClass_SystemTimerClass_>)).0
}

const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_Scroll_BaseRecord {
    pub AICalls: i32,
    pub AIX: [i32; 4],
    pub AIY: [i32; 4],
    pub AIInput: [u32; 4],
    pub InitIOCalls: i32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BaseRecord_1_SyncCell<T>(T);
impl<T> std::ops::Deref for BaseRecord_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BaseRecord_1_SyncCell<T> {}
unsafe impl<T> Send for BaseRecord_1_SyncCell<T> {}

unsafe fn __static_init_BaseRecord_1() -> BaseRecord_1_SyncCell<CNC_Scroll_BaseRecord> {
    BaseRecord_1_SyncCell(unsafe {  <CNC_Scroll_BaseRecord>::default()
    })
}

/// The static, initialised exactly once.
pub static BaseRecord_1: std::sync::OnceLock<BaseRecord_1_SyncCell<CNC_Scroll_BaseRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BaseRecord_1_get() -> &'static CNC_Scroll_BaseRecord {
    &BaseRecord_1.get_or_init(|| unsafe { __static_init_BaseRecord_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BaseRecord_1_get_mut() -> &'static mut CNC_Scroll_BaseRecord {
    let cell = BaseRecord_1.get_or_init(|| unsafe { __static_init_BaseRecord_1() });
    &mut (*(cell as *const BaseRecord_1_SyncCell<CNC_Scroll_BaseRecord> as *mut BaseRecord_1_SyncCell<CNC_Scroll_BaseRecord>)).0
}

pub unsafe fn CNC_Scroll_Base_Record_Get_2() -> *const CNC_Scroll_BaseRecord {
    return (&raw mut (*BaseRecord_1_get_mut())
        as *mut CNC_Scroll_BaseRecord)
        .cast_const();
}
pub unsafe fn CNC_Scroll_Base_Record_Reset_3() {
    (*BaseRecord_1_get_mut()).AICalls = 0;
    (*BaseRecord_1_get_mut()).InitIOCalls = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*BaseRecord_1_get_mut()).AIX[(i) as usize] =
                    -1_i32;
                (*BaseRecord_1_get_mut()).AIY[(i) as usize] =
                    -1_i32;
                (*BaseRecord_1_get_mut()).AIInput
                    [(i) as usize] = 4294967295_u32;
            }
            i.postfix_inc();
        }
    }
}

pub unsafe fn __cpp2rust_init_globals() {
    *Counter_0_get();
    *BaseRecord_1_get();
}

// ---------------------------------------------------------------------------
// Stable names for the module's state and its closure recorder. cpp2rust
// numbers globals per translation unit; the crate wrapper must not depend on
// those numbers. The values are the shipped `SCROLL.CPP:56-59` state and the
// `scrollstub.cpp` record of the base help/sidebar input calls.
// ---------------------------------------------------------------------------

pub unsafe fn cnc_scroll_counter() -> u32 {
    ((*Counter_0_get()).DelayTime) as u32
}

pub unsafe fn cnc_scroll_get_auto_scroll(this: *const ScrollClass) -> bool {
    ((*this).IsAutoScroll != 0)
}

pub unsafe fn cnc_scroll_get_inertia(this: *const ScrollClass) -> i32 {
    (*this).Inertia
}

pub unsafe fn cnc_scroll_base_record() -> *const CNC_Scroll_BaseRecord {
    CNC_Scroll_Base_Record_Get_2()
}

pub unsafe fn cnc_scroll_base_reset() {
    CNC_Scroll_Base_Record_Reset_3()
}
