use std::ffi::{c_void};
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
}
impl GadgetClass {
pub unsafe fn construct(
        this: *mut Self,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        (&raw mut (*this).X).write(0_i32);
        (&raw mut (*this).Y).write(0_i32);
        (&raw mut (*this).Width).write(0_i32);
        (&raw mut (*this).Height).write(0_i32);
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((1) | (4)) as u32);
        }
    }
pub unsafe fn Get_ID(&self) -> u32 {
        return ((0) as u32);
    }
pub unsafe fn Action(&mut self, flags: u32, _a1: *mut i32) -> i32 {
        if (flags != 0) {
            self.IsToRepaint = (true as u32);
            (unsafe { self.Sticky_Process(flags) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Sticky_Process(&mut self, flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (1_u32)) != 0) {
            (*StuckOn_0_get_mut()) =
                (self as *mut GadgetClass);
        }
        if ((*StuckOn_0_get_mut())
            == (self as *mut GadgetClass))
            && (((flags) & (4_u32)) != 0)
        {
            (*StuckOn_0_get_mut()) = std::ptr::null_mut();
        }
    }
pub unsafe fn Peer_To_Peer(&mut self, flags: u32, key: *mut i32, from: *mut ControlClass) {
        (unsafe { CNC_Control_Peer_Notify_1(flags, (*key), (*from).ID) });
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ControlClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,

    pub ID: u32,
    pub Peer: *mut GadgetClass,
}
impl ControlClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut flags: u32,
        mut sticky: i32,
    ) {
        // `ControlClass(unsigned id, int x, int y, int w, int h, unsigned
        // flags, int sticky) : GadgetClass(x, y, w, h, flags, sticky)` from
        // `CONTROL.CPP:70-74`; the flattened layout is identical.
        GadgetClass::construct(
            this as *mut ControlClass as *mut GadgetClass,
            x,
            y,
            w,
            h,
            flags,
            sticky,
        );
        (&raw mut (*this).ID).write(0_u32);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
        (*this).ID = id;
        (*this).Peer = std::ptr::null_mut();
    }
pub unsafe fn Make_Peer(&mut self, gadget: *mut GadgetClass) {
        self.Peer = (gadget);
    }
pub unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if !(self.Peer).is_null() {
            (unsafe { (*self.Peer).Draw_Me((false as i32)) });
        }
        return (unsafe { GadgetClass::Draw_Me(&mut *(self as *mut ControlClass as *mut GadgetClass), forced) });
    }
pub unsafe fn Get_ID(&self) -> u32 {
        return (self.ID);
    }
pub unsafe fn Action(&mut self, flags: u32, key: *mut i32) -> i32 {
        if !(self.Peer).is_null() {
            (unsafe {
                let _from: *mut ControlClass = &mut (*(self as *mut ControlClass));
                (*self.Peer).Peer_To_Peer(flags, key, _from)
            });
        }
        if (flags != 0) {
            if (self.ID != 0) {
                (*key) = (((self.ID) | (32768_u32)) as i32);
            } else {
                (*key) = 0;
            }
        }
        return (unsafe { GadgetClass::Action(&mut *(self as *mut ControlClass as *mut GadgetClass), flags, key) });
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StuckOn_0_SyncCell<T>(T);
impl<T> std::ops::Deref for StuckOn_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StuckOn_0_SyncCell<T> {}
unsafe impl<T> Send for StuckOn_0_SyncCell<T> {}

unsafe fn __static_init_StuckOn_0() -> StuckOn_0_SyncCell<*mut GadgetClass> {
    StuckOn_0_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static StuckOn_0: std::sync::OnceLock<StuckOn_0_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_0_get() -> &'static *mut GadgetClass {
    &StuckOn_0.get_or_init(|| unsafe { __static_init_StuckOn_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_0_get_mut() -> &'static mut *mut GadgetClass {
    let cell = StuckOn_0.get_or_init(|| unsafe { __static_init_StuckOn_0() });
    &mut (*(cell as *const StuckOn_0_SyncCell<*mut GadgetClass> as *mut StuckOn_0_SyncCell<*mut GadgetClass>)).0
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_Control_PeerRecord {
    pub Calls: i32,
    pub Flags: [u32; 4],
    pub Key: [i32; 4],
    pub FromID: [u32; 4],
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct PeerRecord_2_SyncCell<T>(T);
impl<T> std::ops::Deref for PeerRecord_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for PeerRecord_2_SyncCell<T> {}
unsafe impl<T> Send for PeerRecord_2_SyncCell<T> {}

unsafe fn __static_init_PeerRecord_2() -> PeerRecord_2_SyncCell<CNC_Control_PeerRecord> {
    PeerRecord_2_SyncCell(unsafe {  <CNC_Control_PeerRecord>::default() 
    })
}

/// The static, initialised exactly once.
pub static PeerRecord_2: std::sync::OnceLock<PeerRecord_2_SyncCell<CNC_Control_PeerRecord>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn PeerRecord_2_get() -> &'static CNC_Control_PeerRecord {
    &PeerRecord_2.get_or_init(|| unsafe { __static_init_PeerRecord_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn PeerRecord_2_get_mut() -> &'static mut CNC_Control_PeerRecord {
    let cell = PeerRecord_2.get_or_init(|| unsafe { __static_init_PeerRecord_2() });
    &mut (*(cell as *const PeerRecord_2_SyncCell<CNC_Control_PeerRecord> as *mut PeerRecord_2_SyncCell<CNC_Control_PeerRecord>)).0
}
pub unsafe fn CNC_Control_Peer_Notify_1(mut flags: u32, mut key: i32, mut from_id: u32) {
    let mut i: i32 = (*PeerRecord_2_get_mut()).Calls;
    if ((i) < (4)) {
        (*PeerRecord_2_get_mut()).Flags[(i) as usize] = flags;
        (*PeerRecord_2_get_mut()).Key[(i) as usize] = key;
        (*PeerRecord_2_get_mut()).FromID[(i) as usize] =
            from_id;
    }
    (*PeerRecord_2_get_mut())
        .Calls
        .postfix_inc();
}
pub unsafe fn CNC_Control_Peer_Record_Get_3() -> *const CNC_Control_PeerRecord {
    return (&raw mut (*PeerRecord_2_get_mut())
        as *mut CNC_Control_PeerRecord)
        .cast_const();
}
pub unsafe fn CNC_Control_Peer_Record_Reset_4() {
    (*PeerRecord_2_get_mut()).Calls = 0;
    {
        let mut i: i32 = 0;
        'loop_: while ((i) < (4)) {
            'for_body: {
                (*PeerRecord_2_get_mut()).Flags
                    [(i) as usize] = 4294967295_u32;
                (*PeerRecord_2_get_mut()).Key[(i) as usize] =
                    -1_i32;
                (*PeerRecord_2_get_mut()).FromID
                    [(i) as usize] = 4294967295_u32;
            }
            i.postfix_inc();
        }
    }
}
pub unsafe fn CNC_Control_Stuck_Reset_5() {
    (*StuckOn_0_get_mut()) = std::ptr::null_mut();
}
pub unsafe fn CNC_Control_Stuck_Get_6() -> *mut c_void {
    return ((*StuckOn_0_get_mut()) as *mut c_void);
}

pub unsafe fn __cpp2rust_init_globals() {
    *StuckOn_0_get();
    *PeerRecord_2_get();
}

// ---------------------------------------------------------------------------
// Stable names for the lowered C++ statics. cpp2rust numbers globals per
// translation unit, and the crate wrapper must not depend on those numbers.
// The state is the shipped `GADGET.CPP:64` sticky pointer and the peer
// notification recorder in `controlstub.cpp`.
// ---------------------------------------------------------------------------

pub unsafe fn cnc_control_peer_get() -> *const CNC_Control_PeerRecord {
    CNC_Control_Peer_Record_Get_3()
}

pub unsafe fn cnc_control_peer_reset() {
    CNC_Control_Peer_Record_Reset_4()
}

pub unsafe fn cnc_control_stuck_reset() {
    CNC_Control_Stuck_Reset_5()
}

pub unsafe fn cnc_control_stuck_get() -> *mut GadgetClass {
    CNC_Control_Stuck_Get_6() as *mut GadgetClass
}
