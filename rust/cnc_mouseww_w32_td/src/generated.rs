use std::ffi::{c_char, c_void};
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagPOINT {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct tagRECT {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}
const _: () = assert!(
    ((::std::mem::size_of::<tagPOINT>()) == (8_usize)),
    "sizeof(POINT) == 8"
);
const _: () = assert!(
    ((::std::mem::size_of::<tagRECT>()) == (16_usize)),
    "sizeof(RECT) == 16"
);
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CRITICAL_SECTION {
    pub EnterCount: i32,
    pub LeaveCount: i32,
    pub InitCount: i32,
    pub DeleteCount: i32,
}
#[repr(C)]
#[derive(Clone)]
pub struct GraphicBufferClass {
    pub StubId: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicViewPortClass {
    pub GfxBuff: *mut GraphicBufferClass,
    pub Width: i32,
    pub Height: i32,
    pub LockCount: i32,
}
impl GraphicViewPortClass {
    pub unsafe fn construct_1(
        this: *mut Self,
        mut gbuf: *mut GraphicBufferClass,
        mut width: i32,
        mut height: i32,
    ) {
        (&raw mut (*this).GfxBuff).write(std::ptr::null_mut());
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).LockCount).write(0_i32);
        (*this).GfxBuff = gbuf;
        (*this).Width = width;
        (*this).Height = height;
        (*this).LockCount = 0;
    }
    pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return ((*this).Width);
    }
    pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return ((*this).Height);
    }
    pub unsafe fn Get_LockCount(this: *mut Self) -> i32 {
        return ((*this).LockCount);
    }
    pub unsafe fn Get_Graphic_Buffer(this: *mut Self) -> *mut GraphicBufferClass {
        return ((*this).GfxBuff);
    }
}
impl Default for GraphicViewPortClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicViewPortClass = std::mem::zeroed();

                __v
            }
        }
    }
}
pub type anon_0 = u32;
pub const anon_0_CONDHIDE: anon_0 = 1;
pub const anon_0_CONDHIDDEN: anon_0 = 2;
#[repr(C)]
#[derive(Clone)]
pub struct WWMouseClass {
    pub MouseCursor: *mut c_char,
    pub MouseXHot: i32,
    pub MouseYHot: i32,
    pub CursorWidth: i32,
    pub CursorHeight: i32,
    pub MouseBuffer: *mut c_char,
    pub MouseBuffX: i32,
    pub MouseBuffY: i32,
    pub MaxWidth: i32,
    pub MaxHeight: i32,
    pub MouseCXLeft: i32,
    pub MouseCYUpper: i32,
    pub MouseCXRight: i32,
    pub MouseCYLower: i32,
    pub MCFlags: c_char,
    pub MCCount: c_char,
    pub Screen: *mut GraphicViewPortClass,
    pub PrevCursor: *mut c_char,
    pub MouseUpdate: i32,
    pub State: i32,
    pub EraseBuffer: *mut c_char,
    pub EraseBuffX: i32,
    pub EraseBuffY: i32,
    pub EraseBuffHotX: i32,
    pub EraseBuffHotY: i32,
    pub EraseFlags: i32,
    pub MouseCriticalSection: CRITICAL_SECTION,
    pub TimerHandle: u32,
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubCursorX_1_SyncCell<T>(T);
impl<T> std::ops::Deref for StubCursorX_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubCursorX_1_SyncCell<T> {}
unsafe impl<T> Send for StubCursorX_1_SyncCell<T> {}

unsafe fn __static_init_StubCursorX_1() -> StubCursorX_1_SyncCell<i32> {
    StubCursorX_1_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubCursorX_1: std::sync::OnceLock<StubCursorX_1_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubCursorX_1_get() -> &'static i32 {
    &StubCursorX_1.get_or_init(|| unsafe { __static_init_StubCursorX_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubCursorX_1_get_mut() -> &'static mut i32 {
    let cell = StubCursorX_1.get_or_init(|| unsafe { __static_init_StubCursorX_1() });
    &mut (*(cell as *const StubCursorX_1_SyncCell<i32> as *mut StubCursorX_1_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StubCursorY_2_SyncCell<T>(T);
impl<T> std::ops::Deref for StubCursorY_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StubCursorY_2_SyncCell<T> {}
unsafe impl<T> Send for StubCursorY_2_SyncCell<T> {}

unsafe fn __static_init_StubCursorY_2() -> StubCursorY_2_SyncCell<i32> {
    StubCursorY_2_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static StubCursorY_2: std::sync::OnceLock<StubCursorY_2_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StubCursorY_2_get() -> &'static i32 {
    &StubCursorY_2.get_or_init(|| unsafe { __static_init_StubCursorY_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StubCursorY_2_get_mut() -> &'static mut i32 {
    let cell = StubCursorY_2.get_or_init(|| unsafe { __static_init_StubCursorY_2() });
    &mut (*(cell as *const StubCursorY_2_SyncCell<i32> as *mut StubCursorY_2_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CursorPosCalls_3_SyncCell<T>(T);
impl<T> std::ops::Deref for CursorPosCalls_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CursorPosCalls_3_SyncCell<T> {}
unsafe impl<T> Send for CursorPosCalls_3_SyncCell<T> {}

unsafe fn __static_init_CursorPosCalls_3() -> CursorPosCalls_3_SyncCell<i32> {
    CursorPosCalls_3_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static CursorPosCalls_3: std::sync::OnceLock<CursorPosCalls_3_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CursorPosCalls_3_get() -> &'static i32 {
    &CursorPosCalls_3.get_or_init(|| unsafe { __static_init_CursorPosCalls_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CursorPosCalls_3_get_mut() -> &'static mut i32 {
    let cell = CursorPosCalls_3.get_or_init(|| unsafe { __static_init_CursorPosCalls_3() });
    &mut (*(cell as *const CursorPosCalls_3_SyncCell<i32> as *mut CursorPosCalls_3_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct BeginCalls_4_SyncCell<T>(T);
impl<T> std::ops::Deref for BeginCalls_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for BeginCalls_4_SyncCell<T> {}
unsafe impl<T> Send for BeginCalls_4_SyncCell<T> {}

unsafe fn __static_init_BeginCalls_4() -> BeginCalls_4_SyncCell<i32> {
    BeginCalls_4_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static BeginCalls_4: std::sync::OnceLock<BeginCalls_4_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn BeginCalls_4_get() -> &'static i32 {
    &BeginCalls_4.get_or_init(|| unsafe { __static_init_BeginCalls_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn BeginCalls_4_get_mut() -> &'static mut i32 {
    let cell = BeginCalls_4.get_or_init(|| unsafe { __static_init_BeginCalls_4() });
    &mut (*(cell as *const BeginCalls_4_SyncCell<i32> as *mut BeginCalls_4_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct EndCalls_5_SyncCell<T>(T);
impl<T> std::ops::Deref for EndCalls_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for EndCalls_5_SyncCell<T> {}
unsafe impl<T> Send for EndCalls_5_SyncCell<T> {}

unsafe fn __static_init_EndCalls_5() -> EndCalls_5_SyncCell<i32> {
    EndCalls_5_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static EndCalls_5: std::sync::OnceLock<EndCalls_5_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn EndCalls_5_get() -> &'static i32 {
    &EndCalls_5.get_or_init(|| unsafe { __static_init_EndCalls_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn EndCalls_5_get_mut() -> &'static mut i32 {
    let cell = EndCalls_5.get_or_init(|| unsafe { __static_init_EndCalls_5() });
    &mut (*(cell as *const EndCalls_5_SyncCell<i32> as *mut EndCalls_5_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KillCalls_6_SyncCell<T>(T);
impl<T> std::ops::Deref for KillCalls_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KillCalls_6_SyncCell<T> {}
unsafe impl<T> Send for KillCalls_6_SyncCell<T> {}

unsafe fn __static_init_KillCalls_6() -> KillCalls_6_SyncCell<i32> {
    KillCalls_6_SyncCell(unsafe {  0
    })
}

/// The static, initialised exactly once.
pub static KillCalls_6: std::sync::OnceLock<KillCalls_6_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KillCalls_6_get() -> &'static i32 {
    &KillCalls_6.get_or_init(|| unsafe { __static_init_KillCalls_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KillCalls_6_get_mut() -> &'static mut i32 {
    let cell = KillCalls_6.get_or_init(|| unsafe { __static_init_KillCalls_6() });
    &mut (*(cell as *const KillCalls_6_SyncCell<i32> as *mut KillCalls_6_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct GameInFocus_7_SyncCell<T>(T);
impl<T> std::ops::Deref for GameInFocus_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for GameInFocus_7_SyncCell<T> {}
unsafe impl<T> Send for GameInFocus_7_SyncCell<T> {}

unsafe fn __static_init_GameInFocus_7() -> GameInFocus_7_SyncCell<bool> {
    GameInFocus_7_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static GameInFocus_7: std::sync::OnceLock<GameInFocus_7_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn GameInFocus_7_get() -> &'static bool {
    &GameInFocus_7.get_or_init(|| unsafe { __static_init_GameInFocus_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn GameInFocus_7_get_mut() -> &'static mut bool {
    let cell = GameInFocus_7.get_or_init(|| unsafe { __static_init_GameInFocus_7() });
    &mut (*(cell as *const GameInFocus_7_SyncCell<bool> as *mut GameInFocus_7_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DLLForceMouseX_8_SyncCell<T>(T);
impl<T> std::ops::Deref for DLLForceMouseX_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DLLForceMouseX_8_SyncCell<T> {}
unsafe impl<T> Send for DLLForceMouseX_8_SyncCell<T> {}

unsafe fn __static_init_DLLForceMouseX_8() -> DLLForceMouseX_8_SyncCell<i32> {
    DLLForceMouseX_8_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static DLLForceMouseX_8: std::sync::OnceLock<DLLForceMouseX_8_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DLLForceMouseX_8_get() -> &'static i32 {
    &DLLForceMouseX_8.get_or_init(|| unsafe { __static_init_DLLForceMouseX_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DLLForceMouseX_8_get_mut() -> &'static mut i32 {
    let cell = DLLForceMouseX_8.get_or_init(|| unsafe { __static_init_DLLForceMouseX_8() });
    &mut (*(cell as *const DLLForceMouseX_8_SyncCell<i32> as *mut DLLForceMouseX_8_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DLLForceMouseY_9_SyncCell<T>(T);
impl<T> std::ops::Deref for DLLForceMouseY_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DLLForceMouseY_9_SyncCell<T> {}
unsafe impl<T> Send for DLLForceMouseY_9_SyncCell<T> {}

unsafe fn __static_init_DLLForceMouseY_9() -> DLLForceMouseY_9_SyncCell<i32> {
    DLLForceMouseY_9_SyncCell(unsafe {  -1_i32
    })
}

/// The static, initialised exactly once.
pub static DLLForceMouseY_9: std::sync::OnceLock<DLLForceMouseY_9_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DLLForceMouseY_9_get() -> &'static i32 {
    &DLLForceMouseY_9.get_or_init(|| unsafe { __static_init_DLLForceMouseY_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DLLForceMouseY_9_get_mut() -> &'static mut i32 {
    let cell = DLLForceMouseY_9.get_or_init(|| unsafe { __static_init_DLLForceMouseY_9() });
    &mut (*(cell as *const DLLForceMouseY_9_SyncCell<i32> as *mut DLLForceMouseY_9_SyncCell<i32>)).0
}
pub unsafe fn InitializeCriticalSection(mut cs: *mut CRITICAL_SECTION) {
    (*cs).EnterCount = 0;
    (*cs).LeaveCount = 0;
    (*cs).InitCount = 1;
    (*cs).DeleteCount = 0;
}
pub unsafe fn DeleteCriticalSection(mut cs: *mut CRITICAL_SECTION) {
    (*cs).DeleteCount.postfix_inc();
}
pub unsafe fn EnterCriticalSection(mut cs: *mut CRITICAL_SECTION) {
    (*cs).EnterCount.postfix_inc();
}
pub unsafe fn LeaveCriticalSection(mut cs: *mut CRITICAL_SECTION) {
    (*cs).LeaveCount.postfix_inc();
}
pub unsafe fn GetCursorPos(mut pt: *mut tagPOINT) -> i32 {
    (*CursorPosCalls_3_get_mut()).postfix_inc();
    (*pt).x = (*StubCursorX_1_get_mut());
    (*pt).y = (*StubCursorY_2_get_mut());
    return (1);
}
pub unsafe fn timeBeginPeriod(mut uPeriod: u32) -> u32 {
    (*BeginCalls_4_get_mut()).postfix_inc();
    return ((0) as u32);
}
pub unsafe fn timeEndPeriod(mut uPeriod: u32) -> u32 {
    (*EndCalls_5_get_mut()).postfix_inc();
    return ((0) as u32);
}
pub unsafe fn timeSetEvent(
    mut uDelay: u32,
    mut uResolution: u32,
    mut lpFunction: Option<
unsafe fn(u32, u32, u32, u32, u32)>,
    mut dwUser: u32,
    mut fuEvent: u32,
) -> u32 {
    return ((42) as u32);
}
pub unsafe fn timeKillEvent(mut uTimerID: u32) -> u32 {
    (*KillCalls_6_get_mut()).postfix_inc();
    return ((0) as u32);
}
pub unsafe fn CNC_MOUSEWW_W32_TD_Reset() {
    (*StubCursorX_1_get_mut()) = 0;
    (*StubCursorY_2_get_mut()) = 0;
    (*CursorPosCalls_3_get_mut()) = 0;
    (*BeginCalls_4_get_mut()) = 0;
    (*EndCalls_5_get_mut()) = 0;
    (*KillCalls_6_get_mut()) = 0;
    (*GameInFocus_7_get_mut()) = false;
    (*DLLForceMouseX_8_get_mut()) = -1_i32;
    (*DLLForceMouseY_9_get_mut()) = -1_i32;
}
pub unsafe fn CNC_MOUSEWW_W32_TD_SetCursorPos(mut x: i32, mut y: i32) {
    (*StubCursorX_1_get_mut()) = x;
    (*StubCursorY_2_get_mut()) = y;
}
pub unsafe fn CNC_MOUSEWW_W32_TD_CursorPosCalls() -> i32 {
    return (*CursorPosCalls_3_get_mut());
}
pub unsafe fn CNC_MOUSEWW_W32_TD_SetForceMouseX(mut value: i32) {
    (*DLLForceMouseX_8_get_mut()) = value;
}
pub unsafe fn CNC_MOUSEWW_W32_TD_SetForceMouseY(mut value: i32) {
    (*DLLForceMouseY_9_get_mut()) = value;
}
pub unsafe fn CNC_MOUSEWW_W32_TD_BeginCalls() -> i32 {
    return (*BeginCalls_4_get_mut());
}
pub unsafe fn CNC_MOUSEWW_W32_TD_EndCalls() -> i32 {
    return (*EndCalls_5_get_mut());
}
pub unsafe fn CNC_MOUSEWW_W32_TD_KillCalls() -> i32 {
    return (*KillCalls_6_get_mut());
}
const _: () = assert!(
    ((::std::mem::size_of::<i32>()) == (4_usize)),
    "sizeof(cnc_long) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<tagPOINT>()) == (8_usize)),
    "sizeof(POINT) == 8"
);
const _: () = assert!(
    ((::std::mem::size_of::<tagRECT>()) == (16_usize)),
    "sizeof(RECT) == 16"
);
pub unsafe fn MAX_27(mut a: i32, mut b: i32) -> i32 {
    return if ((b) > (a)) { b } else { a };
}
pub unsafe fn MIN_28(mut a: i32, mut b: i32) -> i32 {
    return if ((b) < (a)) { b } else { a };
}
impl WWMouseClass {
pub unsafe fn construct(
        this: *mut Self,
        mut scr: *mut GraphicViewPortClass,
        mut mouse_max_width: i32,
        mut mouse_max_height: i32,
    ) {
        (&raw mut (*this).MouseCursor).write(std::ptr::null_mut());
        (&raw mut (*this).MouseXHot).write(0_i32);
        (&raw mut (*this).MouseYHot).write(0_i32);
        (&raw mut (*this).CursorWidth).write(0_i32);
        (&raw mut (*this).CursorHeight).write(0_i32);
        (&raw mut (*this).MouseBuffer).write(std::ptr::null_mut());
        (&raw mut (*this).MouseBuffX).write(0_i32);
        (&raw mut (*this).MouseBuffY).write(0_i32);
        (&raw mut (*this).MaxWidth).write(0_i32);
        (&raw mut (*this).MaxHeight).write(0_i32);
        (&raw mut (*this).MouseCXLeft).write(0_i32);
        (&raw mut (*this).MouseCYUpper).write(0_i32);
        (&raw mut (*this).MouseCXRight).write(0_i32);
        (&raw mut (*this).MouseCYLower).write(0_i32);
        (&raw mut (*this).MCFlags).write((0 as c_char));
        (&raw mut (*this).MCCount).write((0 as c_char));
        (&raw mut (*this).Screen).write(std::ptr::null_mut());
        (&raw mut (*this).PrevCursor).write(std::ptr::null_mut());
        (&raw mut (*this).MouseUpdate).write(0_i32);
        (&raw mut (*this).State).write(0_i32);
        (&raw mut (*this).EraseBuffer).write(std::ptr::null_mut());
        (&raw mut (*this).EraseBuffX).write(0_i32);
        (&raw mut (*this).EraseBuffY).write(0_i32);
        (&raw mut (*this).EraseBuffHotX).write(0_i32);
        (&raw mut (*this).EraseBuffHotY).write(0_i32);
        (&raw mut (*this).EraseFlags).write(0_i32);
        (&raw mut (*this).MouseCriticalSection).write(<CRITICAL_SECTION>::default());
        (&raw mut (*this).TimerHandle).write(0_u32);
        (*this).MouseCursor = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(((mouse_max_width) * (mouse_max_height)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        (*this).MouseXHot = 0;
        (*this).MouseYHot = 0;
        (*this).CursorWidth = 0;
        (*this).CursorHeight = 0;
        (*this).MouseBuffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(((mouse_max_width) * (mouse_max_height)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        (*this).MouseBuffX = -1_i32;
        (*this).MouseBuffY = -1_i32;
        (*this).MaxWidth = mouse_max_width;
        (*this).MaxHeight = mouse_max_height;
        (*this).MouseCXLeft = 0;
        (*this).MouseCYUpper = 0;
        (*this).MouseCXRight = 0;
        (*this).MouseCYLower = 0;
        (*this).MCFlags = (0 as c_char);
        (*this).MCCount = (0 as c_char);
        (*this).Screen = scr;
        (*this).PrevCursor = std::ptr::null_mut();
        (*this).MouseUpdate = 0;
        (*this).State = 1;
        (unsafe { timeBeginPeriod((((1000) / (60)) as u32)) });
        (unsafe {
            InitializeCriticalSection(
                (&mut (*this).MouseCriticalSection as *mut CRITICAL_SECTION),
            )
        });
        (*this).EraseBuffer = ({ let mut __v: ::std::vec::Vec<c_char> = ::std::vec::from_elem((0 as c_char), (0..(((mouse_max_width) * (mouse_max_height)) as usize)).count()); let __p = __v.as_mut_ptr(); ::std::mem::forget(__v); __p });
        (*this).EraseBuffX = -1_i32;
        (*this).EraseBuffY = -1_i32;
        (*this).EraseBuffHotX = -1_i32;
        (*this).EraseBuffHotY = -1_i32;
        (*this).EraseFlags = 0;
        (*_Mouse_29_get_mut()) = this;
        (unsafe { WWMouseClass::Set_Cursor_Clip(this) });
    }
pub unsafe fn Block_Mouse(this: *mut Self, mut buffer: *mut GraphicBufferClass) {
        if ((buffer)
            == (unsafe { GraphicViewPortClass::Get_Graphic_Buffer(&raw mut (*(*this).Screen)) }))
        {
            (unsafe {
                EnterCriticalSection(
                    (&mut (*this).MouseCriticalSection as *mut CRITICAL_SECTION),
                )
            });
        }
    }
pub unsafe fn Unblock_Mouse(this: *mut Self, mut buffer: *mut GraphicBufferClass) {
        if ((buffer)
            == (unsafe { GraphicViewPortClass::Get_Graphic_Buffer(&raw mut (*(*this).Screen)) }))
        {
            (unsafe {
                LeaveCriticalSection(
                    (&mut (*this).MouseCriticalSection as *mut CRITICAL_SECTION),
                )
            });
        }
    }
pub unsafe fn Set_Cursor_Clip(this: *mut Self) {}
pub unsafe fn Clear_Cursor_Clip(this: *mut Self) {}
pub unsafe fn Process_Mouse(this: *mut Self) {
        return;
    }
pub unsafe fn Set_Cursor(
        this: *mut Self,
        mut xhotspot: i32,
        mut yhotspot: i32,
        mut cursor: *mut c_void,
    ) -> *mut c_void {
        xhotspot;
        yhotspot;
        cursor;
        return cursor;
    }
pub unsafe fn Low_Hide_Mouse(this: *mut Self) {
        (*this).State.postfix_inc();
    }
pub unsafe fn Hide_Mouse(this: *mut Self) {
        (*this).MouseUpdate.postfix_inc();
        (unsafe { WWMouseClass::Low_Hide_Mouse(this) });
        (*this).MouseUpdate.postfix_dec();
    }
pub unsafe fn Low_Show_Mouse(this: *mut Self, mut x: i32, mut y: i32) {
        if (((*this).State) == (0)) {
            return;
        }
        (*this).State.postfix_dec();
    }
pub unsafe fn Show_Mouse(this: *mut Self) {
        let mut pt: tagPOINT = <tagPOINT>::default();
        (unsafe { GetCursorPos((&mut pt as *mut tagPOINT)) });
        (*this).MouseUpdate.postfix_inc();
        (unsafe {
            let _x: i32 = pt.x;
            let _y: i32 = pt.y;
            WWMouseClass::Low_Show_Mouse(this, _x, _y)
        });
        (*this).MouseUpdate.postfix_dec();
    }
pub unsafe fn Conditional_Hide_Mouse(
        this: *mut Self,
        mut x1: i32,
        mut y1: i32,
        mut x2: i32,
        mut y2: i32,
    ) {
        let mut pt: tagPOINT = <tagPOINT>::default();
        (*this).MouseUpdate.postfix_inc();
        x1 -= (((*this).CursorWidth) - ((*this).MouseXHot));
        x1 = (unsafe { MAX_27(0, x1) });
        y1 -= (((*this).CursorHeight) - ((*this).MouseYHot));
        y1 = (unsafe { MAX_27(0, y1) });
        x2 += (*this).MouseXHot;
        x2 = (unsafe {
            MIN_28(
                x2,
                (unsafe { GraphicViewPortClass::Get_Width(&raw mut (*(*this).Screen)) }),
            )
        });
        y2 += (*this).MouseYHot;
        y2 = (unsafe {
            MIN_28(
                y2,
                (unsafe { GraphicViewPortClass::Get_Height(&raw mut (*(*this).Screen)) }),
            )
        });
        if !((*this).MCCount != 0) {
            (*this).MouseCXLeft = x1;
            (*this).MouseCYUpper = y1;
            (*this).MouseCXRight = x2;
            (*this).MouseCYLower = y2;
        } else {
            (*this).MouseCXLeft = (unsafe { MIN_28(x1, (*this).MouseCXLeft) });
            (*this).MouseCYUpper = (unsafe { MIN_28(y1, (*this).MouseCYUpper) });
            (*this).MouseCXRight = (unsafe { MAX_27(x2, (*this).MouseCXRight) });
            (*this).MouseCYLower = (unsafe { MAX_27(y2, (*this).MouseCYLower) });
        }
        if !((((*this).MCFlags as i32) & (anon_0_CONDHIDDEN as i32)) != 0) {
            (unsafe { GetCursorPos((&mut pt as *mut tagPOINT)) });
            if (((((*this).MouseBuffX) >= ((*this).MouseCXLeft))
                && (((*this).MouseBuffX) <= ((*this).MouseCXRight)))
                && (((*this).MouseBuffY) >= ((*this).MouseCYUpper)))
                && (((*this).MouseBuffY) <= ((*this).MouseCYLower))
            {
                (unsafe { WWMouseClass::Low_Hide_Mouse(this) });
                (*this).MCFlags =
                    (((*this).MCFlags as i32) | (anon_0_CONDHIDDEN as i32)) as c_char;
            }
        }
        (*this).MCFlags = (((*this).MCFlags as i32) | (anon_0_CONDHIDE as i32)) as c_char;
        (*this).MCCount.postfix_inc();
        (*this).MouseUpdate.postfix_dec();
    }
pub unsafe fn Conditional_Show_Mouse(this: *mut Self) {
        (*this).MouseUpdate.postfix_inc();
        if ((*this).MCCount != 0) {
            (*this).MCCount.postfix_dec();
            if !((*this).MCCount != 0) {
                if ((((*this).MCFlags as i32) & (anon_0_CONDHIDDEN as i32)) != 0) {
                    (unsafe { WWMouseClass::Show_Mouse(this) });
                }
                (*this).MCFlags = (0 as c_char);
            }
        }
        (*this).MouseUpdate.postfix_dec();
    }
pub unsafe fn Draw_Mouse(this: *mut Self, mut scr: *mut GraphicViewPortClass) {
        scr;
        return;
    }
pub unsafe fn Erase_Mouse(
        this: *mut Self,
        mut scr: *mut GraphicViewPortClass,
        mut forced: i32,
    ) {
        scr;
        forced;
        return;
    }
pub unsafe fn Get_Mouse_State(this: *mut Self) -> i32 {
        return ((*this).State);
    }
pub unsafe fn Get_Mouse_X(this: *mut Self) -> i32 {
        let mut pt: tagPOINT = <tagPOINT>::default();
        (unsafe { GetCursorPos((&mut pt as *mut tagPOINT)) });
        return (pt.x);
    }
pub unsafe fn Get_Mouse_Y(this: *mut Self) -> i32 {
        let mut pt: tagPOINT = <tagPOINT>::default();
        (unsafe { GetCursorPos((&mut pt as *mut tagPOINT)) });
        return (pt.y);
    }
pub unsafe fn Get_Mouse_XY(this: *mut Self, x: *mut i32, y: *mut i32) {
        let mut pt: tagPOINT = <tagPOINT>::default();
        (unsafe { GetCursorPos((&mut pt as *mut tagPOINT)) });
        (*x) = pt.x;
        (*y) = pt.y;
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct _Mouse_29_SyncCell<T>(T);
impl<T> std::ops::Deref for _Mouse_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for _Mouse_29_SyncCell<T> {}
unsafe impl<T> Send for _Mouse_29_SyncCell<T> {}

unsafe fn __static_init__Mouse_29() -> _Mouse_29_SyncCell<*mut WWMouseClass> {
    _Mouse_29_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static _Mouse_29: std::sync::OnceLock<_Mouse_29_SyncCell<*mut WWMouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn _Mouse_29_get() -> &'static *mut WWMouseClass {
    &_Mouse_29.get_or_init(|| unsafe { __static_init__Mouse_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn _Mouse_29_get_mut() -> &'static mut *mut WWMouseClass {
    let cell = _Mouse_29.get_or_init(|| unsafe { __static_init__Mouse_29() });
    &mut (*(cell as *const _Mouse_29_SyncCell<*mut WWMouseClass> as *mut _Mouse_29_SyncCell<*mut WWMouseClass>)).0
}
pub unsafe fn Block_Mouse(mut buffer: *mut GraphicBufferClass) {
    if !(*_Mouse_29_get_mut()).is_null() {
        (unsafe {
            WWMouseClass::Block_Mouse(
                &raw mut (*(*_Mouse_29_get_mut())),
                buffer,
            )
        });
    }
}
pub unsafe fn Unblock_Mouse(mut buffer: *mut GraphicBufferClass) {
    if !(*_Mouse_29_get_mut()).is_null() {
        (unsafe {
            WWMouseClass::Unblock_Mouse(
                &raw mut (*(*_Mouse_29_get_mut())),
                buffer,
            )
        });
    }
}

pub unsafe fn Process_Mouse(
    mut event_id: u32,
    mut res1: u32,
    mut user: u32,
    mut res2: u32,
    mut res3: u32,
) {
    if (!(*_Mouse_29_get_mut()).is_null())
        && (!((*in_mouse_callback_33_get_mut()) != 0))
    {
        (*in_mouse_callback_33_get_mut()) = 1;
        (unsafe {
            WWMouseClass::Process_Mouse(
                &raw mut (*(*_Mouse_29_get_mut())),
            )
        });
        (*in_mouse_callback_33_get_mut()) = 0;
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct in_mouse_callback_33_SyncCell<T>(T);
impl<T> std::ops::Deref for in_mouse_callback_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for in_mouse_callback_33_SyncCell<T> {}
unsafe impl<T> Send for in_mouse_callback_33_SyncCell<T> {}

unsafe fn __static_init_in_mouse_callback_33() -> in_mouse_callback_33_SyncCell<i32> {
    in_mouse_callback_33_SyncCell(unsafe {  (false as i32)
    })
}

/// The static, initialised exactly once.
pub static in_mouse_callback_33: std::sync::OnceLock<in_mouse_callback_33_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn in_mouse_callback_33_get() -> &'static i32 {
    &in_mouse_callback_33.get_or_init(|| unsafe { __static_init_in_mouse_callback_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn in_mouse_callback_33_get_mut() -> &'static mut i32 {
    let cell = in_mouse_callback_33.get_or_init(|| unsafe { __static_init_in_mouse_callback_33() });
    &mut (*(cell as *const in_mouse_callback_33_SyncCell<i32> as *mut in_mouse_callback_33_SyncCell<i32>)).0
}
pub unsafe fn Hide_Mouse() {
    if !(!(*_Mouse_29_get_mut()).is_null()) {
        return;
    }
    (unsafe {
        WWMouseClass::Hide_Mouse(
            &raw mut (*(*_Mouse_29_get_mut())),
        )
    });
}
pub unsafe fn Show_Mouse() {
    if !(!(*_Mouse_29_get_mut()).is_null()) {
        return;
    }
    (unsafe {
        WWMouseClass::Show_Mouse(
            &raw mut (*(*_Mouse_29_get_mut())),
        )
    });
}
pub unsafe fn Conditional_Hide_Mouse(mut x1: i32, mut y1: i32, mut x2: i32, mut y2: i32) {
    if !(!(*_Mouse_29_get_mut()).is_null()) {
        return;
    }
    (unsafe {
        WWMouseClass::Conditional_Hide_Mouse(
            &raw mut (*(*_Mouse_29_get_mut())),
            x1,
            y1,
            x2,
            y2,
        )
    });
}
pub unsafe fn Conditional_Show_Mouse() {
    if !(!(*_Mouse_29_get_mut()).is_null()) {
        return;
    }
    (unsafe {
        WWMouseClass::Conditional_Show_Mouse(
            &raw mut (*(*_Mouse_29_get_mut())),
        )
    });
}
pub unsafe fn Get_Mouse_State() -> i32 {
    if !(!(*_Mouse_29_get_mut()).is_null()) {
        return (0);
    }
    return (unsafe {
        WWMouseClass::Get_Mouse_State(
            &raw mut (*(*_Mouse_29_get_mut())),
        )
    });
}
pub unsafe fn Set_Mouse_Cursor(
    mut hotx: i32,
    mut hoty: i32,
    mut cursor: *mut c_void,
) -> *mut c_void {
    if !(!(*_Mouse_29_get_mut()).is_null()) {
        return std::ptr::null_mut();
    }
    return (unsafe {
        WWMouseClass::Set_Cursor(
            &raw mut (*(*_Mouse_29_get_mut())),
            hotx,
            hoty,
            cursor,
        )
    });
}
pub unsafe fn Get_Mouse_X() -> i32 {
    if ((*DLLForceMouseX_8_get_mut()) >= (0)) {
        return (*DLLForceMouseX_8_get_mut());
    }
    if !(!(*_Mouse_29_get_mut()).is_null()) {
        return (0);
    }
    return (unsafe {
        WWMouseClass::Get_Mouse_X(
            &raw mut (*(*_Mouse_29_get_mut())),
        )
    });
}
pub unsafe fn Get_Mouse_Y() -> i32 {
    if ((*DLLForceMouseY_9_get_mut()) >= (0)) {
        return (*DLLForceMouseY_9_get_mut());
    }
    if !(!(*_Mouse_29_get_mut()).is_null()) {
        return (0);
    }
    return (unsafe {
        WWMouseClass::Get_Mouse_Y(
            &raw mut (*(*_Mouse_29_get_mut())),
        )
    });
}
pub unsafe fn __cpp2rust_init_globals() {
    *StubCursorX_1_get();
    *StubCursorY_2_get();
    *CursorPosCalls_3_get();
    *BeginCalls_4_get();
    *EndCalls_5_get();
    *KillCalls_6_get();
    *GameInFocus_7_get();
    *DLLForceMouseX_8_get();
    *DLLForceMouseY_9_get();
    *_Mouse_29_get();
}

impl WWMouseClass {
    pub unsafe fn destroy_mouse(this: *mut Self) {
        (*this).MouseUpdate += 1;
        if !((*this).MouseCursor).is_null() {
            drop(::std::vec::Vec::from_raw_parts(
                (*this).MouseCursor,
                ((*this).MaxWidth * (*this).MaxHeight) as usize,
                ((*this).MaxWidth * (*this).MaxHeight) as usize,
            ));
        }
        if !((*this).MouseBuffer).is_null() {
            drop(::std::vec::Vec::from_raw_parts(
                (*this).MouseBuffer,
                ((*this).MaxWidth * (*this).MaxHeight) as usize,
                ((*this).MaxWidth * (*this).MaxHeight) as usize,
            ));
        }
        if ((*this).TimerHandle != 0) {
            timeKillEvent((*this).TimerHandle);
            (*this).TimerHandle = 0;
        }
        timeEndPeriod((1000_u32).wrapping_div(60));
        DeleteCriticalSection(&raw mut (*this).MouseCriticalSection);
        WWMouseClass::Clear_Cursor_Clip(this);
    }
}
