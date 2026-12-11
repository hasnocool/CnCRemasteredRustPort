#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Keyboard {}
impl Keyboard {
    pub unsafe fn Get() -> i32 {
        return (unsafe { crate::keyboard_get() });
    }
    pub unsafe fn Check() -> i32 {
        return (unsafe { crate::keyboard_check() });
    }
    pub unsafe fn Down(mut key: i32) -> i32 {
        return (unsafe { crate::keyboard_down(key) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct KeyboardState {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct LinkClass {
    pub Next: *mut LinkClass,
    pub Prev: *mut LinkClass,
}
impl Default for LinkClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: LinkClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
impl LinkClass {
pub unsafe fn Get_Next(this: *const Self) -> *mut LinkClass {
        return ((*this).Next);
    }
pub unsafe fn Get_Prev(this: *const Self) -> *mut LinkClass {
        return ((*this).Prev);
    }
pub unsafe fn Head_Of_List_4(this: *const Self) -> *const LinkClass {
        let mut link: *const LinkClass = this;
        'loop_: while !((*link).Prev).is_null() {
            link = ((*link).Prev).cast_const();
            if ((link) == (this)) {
                break;
            }
        }
        return &(*link);
    }
pub unsafe fn Head_Of_List_5(this: *mut Self) -> *mut LinkClass {
        return &mut (*(&raw const (*(unsafe {
            LinkClass::Head_Of_List_4(&raw const (*(this as *const LinkClass)))
        })))
            .cast_mut());
    }
pub unsafe fn Tail_Of_List_6(this: *const Self) -> *const LinkClass {
        let mut link: *const LinkClass = this;
        'loop_: while !((*link).Next).is_null() {
            link = ((*link).Next).cast_const();
            if ((link) == (this)) {
                break;
            }
        }
        return &(*link);
    }
pub unsafe fn Tail_Of_List_7(this: *mut Self) -> *mut LinkClass {
        return &mut (*(&raw const (*(unsafe {
            LinkClass::Tail_Of_List_6(&raw const (*(this as *const LinkClass)))
        })))
            .cast_mut());
    }
pub unsafe fn Add_Tail(this: *mut Self, list: *mut LinkClass) -> *mut LinkClass {
        let mut ptr: *mut LinkClass = std::ptr::null_mut();
        ptr = (unsafe { LinkClass::Tail_Of_List_7(&raw mut (*list)) });
        (*ptr).Next = this;
        (*this).Prev = ptr;
        (*this).Next = std::ptr::null_mut();
        return &mut (*(unsafe { LinkClass::Head_Of_List_5(this) }));
    }
pub unsafe fn Remove(this: *mut Self) -> *mut LinkClass {
        let mut head: *mut LinkClass = (unsafe { LinkClass::Head_Of_List_5(this) });
        let mut tail: *mut LinkClass = (unsafe { LinkClass::Tail_Of_List_7(this) });
        if !((*this).Prev).is_null() {
            (*(*this).Prev).Next = (*this).Next;
        }
        if !((*this).Next).is_null() {
            (*(*this).Next).Prev = (*this).Prev;
        }
        (*this).Prev = std::ptr::null_mut();
        (*this).Next = std::ptr::null_mut();
        if ((head) == (this)) {
            if ((tail) == (this)) {
                return std::ptr::null_mut();
            }
            return (unsafe { LinkClass::Head_Of_List_5(&raw mut (*tail)) });
        }
        return (head);
    }
}

pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTHELD: GadgetClass_FlagEnum = 2;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_LEFTUP: GadgetClass_FlagEnum = 8;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
pub const GadgetClass_FlagEnum_RIGHTHELD: GadgetClass_FlagEnum = 32;
pub const GadgetClass_FlagEnum_RIGHTRELEASE: GadgetClass_FlagEnum = 64;
pub const GadgetClass_FlagEnum_RIGHTUP: GadgetClass_FlagEnum = 128;
pub const GadgetClass_FlagEnum_KEYBOARD: GadgetClass_FlagEnum = 256;
#[repr(C)]
#[derive(Clone)]
pub struct GadgetClass {
    pub Next: *mut LinkClass,
    pub Prev: *mut LinkClass,

    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Flags: u32,
}
impl GadgetClass {
pub unsafe fn construct_1(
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
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).Flags).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= ((unsafe {
                operator_bitor_7(
                    GadgetClass_FlagEnum_LEFTPRESS,
                    GadgetClass_FlagEnum_LEFTRELEASE,
                )
            }) as u32);
        }
    }
pub unsafe fn Clicked_On(&mut self, mut key: *mut i32, mut flags: u32, mut mousex: i32, mut mousey: i32) -> i32 {
        flags &= self.Flags;
        if (((self as *mut GadgetClass)
            == (*StuckOn_4_get_mut()))
            || (((flags) & (GadgetClass_FlagEnum_KEYBOARD as u32)) != 0))
            || (((flags != 0) && (((mousex) - (self.X)) < (self.Width)))
                && (((mousey) - (self.Y)) < (self.Height)))
        {
            return (unsafe { self.Action(flags, key) });
        }
        return ((false) as i32);
    }
pub unsafe fn Enable(&mut self) {
        self.IsDisabled = (false as u32);
        self.IsToRepaint = (true as u32);
        (unsafe { self.Clear_Focus() });
    }
pub unsafe fn Disable(&mut self) {
        self.IsDisabled = (true as u32);
        self.IsToRepaint = (true as u32);
        (unsafe { self.Clear_Focus() });
    }
pub unsafe fn Remove(&mut self) -> *mut GadgetClass {
        (unsafe { self.Clear_Focus() });
        return ((unsafe { LinkClass::Remove((self as *mut GadgetClass) as *mut LinkClass) }) as *mut GadgetClass);
    }
pub unsafe fn Get_Next(&self) -> *mut GadgetClass {
        return ((unsafe { LinkClass::Get_Next((self as *const GadgetClass) as *const LinkClass) })
            as *mut GadgetClass);
    }
pub unsafe fn Get_Prev(&self) -> *mut GadgetClass {
        return ((unsafe { LinkClass::Get_Prev((self as *const GadgetClass) as *const LinkClass) })
            as *mut GadgetClass);
    }
pub unsafe fn Delete_List(&mut self) {
        let mut g: *mut GadgetClass = (self as *mut GadgetClass);
        'loop_: while !(unsafe { (*(g).cast_const()).Get_Prev() }).is_null() {
            g = (unsafe { (*(g).cast_const()).Get_Prev() });
        }
        'loop_: while !(g).is_null() {
            (unsafe { (*g).Clear_Focus() });
            let temp: *mut GadgetClass = g;
            g = (unsafe { (*(g).cast_const()).Get_Next() });
            {
                let mut __p = temp;
                if !__p.is_null() {
                    
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
        }
    }
pub unsafe fn Action(&mut self, mut flags: u32, _a1: *mut i32) -> i32 {
        if (flags != 0) {
            self.IsToRepaint = (true as u32);
            (unsafe { self.Sticky_Process(flags) });
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Draw_Me(&mut self, mut forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Draw_All(&mut self, mut forced: bool) {
        let mut gadget: *mut GadgetClass = (self as *mut GadgetClass);
        'loop_: while !((gadget).is_null()) {
            (unsafe { (*gadget).Draw_Me((forced as i32)) });
            gadget = (unsafe { (*(gadget).cast_const()).Get_Next() });
        }
    }
pub unsafe fn Input(&mut self) -> i32 {
        let mut mousex: i32 = 0_i32;
        let mut mousey: i32 = 0_i32;
        let mut key: i32 = 0_i32;
        let mut flags: u32 = 0_u32;
        let mut forced: i32 = (false as i32);
        if ((*LastList_5_get_mut())
            != (self as *mut GadgetClass))
        {
            (*LastList_5_get_mut()) =
                (self as *mut GadgetClass);
            forced = (true as i32);
            (*StuckOn_4_get_mut()) = std::ptr::null_mut();
            (*Focused_6_get_mut()) = std::ptr::null_mut();
        }
        key = (unsafe { Keyboard::Check() });
        if (key != 0) {
            key = (unsafe { Keyboard::Get() });
        }
        if (((key) & (4351)) == (4097)) || (((key) & (4351)) == (4098)) {
            mousex = crate::mouse_queue_x();
            mousey = crate::mouse_queue_y();
        } else {
            mousex = (unsafe { crate::mouse_x() });
            mousey = (unsafe { crate::mouse_y() });
        }
        flags = 0_u32;
        if (key != 0) {
            if ((key) == (4097)) {
                flags |= (GadgetClass_FlagEnum_LEFTPRESS as u32);
            }
            if ((key) == (4098)) {
                flags |= (GadgetClass_FlagEnum_RIGHTPRESS as u32);
            }
            if ((key) == ((4097) | (2048))) {
                flags |= (GadgetClass_FlagEnum_LEFTRELEASE as u32);
            }
            if ((key) == ((4098) | (2048))) {
                flags |= (GadgetClass_FlagEnum_RIGHTRELEASE as u32);
            }
        }
        if (key != 0) && (!(flags != 0)) {
            flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        }
        if !(key != 0) {
            if ((unsafe { Keyboard::Down(4097) }) != 0) {
                flags |= (GadgetClass_FlagEnum_LEFTHELD as u32);
            } else {
                flags |= (GadgetClass_FlagEnum_LEFTUP as u32);
            }
            if ((unsafe { Keyboard::Down(4098) }) != 0) {
                flags |= (GadgetClass_FlagEnum_RIGHTHELD as u32);
            } else {
                flags |= (GadgetClass_FlagEnum_RIGHTUP as u32);
            }
        }
        if !(*StuckOn_4_get_mut()).is_null() {
            (unsafe {
                (*(*StuckOn_4_get_mut()))
                    .Draw_Me((false as i32))
            });
            (unsafe {
                (*(*StuckOn_4_get_mut()))
                    .Clicked_On(&mut key, flags, mousex, mousey)
            });
            if !(*StuckOn_4_get_mut()).is_null() {
                (unsafe {
                    (*(*StuckOn_4_get_mut()))
                        .Draw_Me((false as i32))
                });
            }
        } else {
            if (!(*Focused_6_get_mut()).is_null())
                && (((flags) & (GadgetClass_FlagEnum_KEYBOARD as u32)) != 0)
            {
                (unsafe {
                    (*(*Focused_6_get_mut()))
                        .Draw_Me((false as i32))
                });
                (unsafe {
                    (*(*Focused_6_get_mut()))
                        .Clicked_On(&mut key, flags, mousex, mousey)
                });
                if !(*Focused_6_get_mut()).is_null() {
                    (unsafe {
                        (*(*Focused_6_get_mut()))
                            .Draw_Me((false as i32))
                    });
                }
            } else {
                let mut next_button: *mut GadgetClass = (self as *mut GadgetClass);
                'loop_: while !((next_button).is_null()) {
                    (unsafe { (*next_button).Draw_Me(forced) });
                    if !((*next_button).IsDisabled != 0) {
                        if ((unsafe { (*next_button).Clicked_On(&mut key, flags, mousex, mousey) })
                            != 0)
                        {
                            (unsafe { (*next_button).Draw_Me((false as i32)) });
                            break;
                        }
                    }
                    next_button = (unsafe { (*(next_button).cast_const()).Get_Next() });
                }
            }
        }
        return (key);
    }
pub unsafe fn Extract_Gadget(&mut self, id: u32) -> *mut ControlClass {
        let mut g: *mut GadgetClass = (self as *mut GadgetClass);
        if (id != 0) {
            'loop_: while !(g).is_null() {
                if ((unsafe { (*(g).cast_const()).Get_ID() }) == (id)) {
                    return (g as *mut ControlClass);
                }
                g = (unsafe { (*(g).cast_const()).Get_Next() });
            }
        }
        return std::ptr::null_mut();
    }
pub unsafe fn Flag_To_Redraw(&mut self) {
        self.IsToRepaint = (true as u32);
    }
pub unsafe fn Sticky_Process(&mut self, mut flags: u32) {
        if (self.IsSticky != 0) && (((flags) & (GadgetClass_FlagEnum_LEFTPRESS as u32)) != 0) {
            (*StuckOn_4_get_mut()) =
                (self as *mut GadgetClass);
        }
        if ((*StuckOn_4_get_mut())
            == (self as *mut GadgetClass))
            && (((flags) & (GadgetClass_FlagEnum_LEFTRELEASE as u32)) != 0)
        {
            (*StuckOn_4_get_mut()) = std::ptr::null_mut();
        }
    }
pub unsafe fn Set_Focus(&mut self) {
        if !(*Focused_6_get_mut()).is_null() {
            (unsafe {
                (*(*Focused_6_get_mut())).Flag_To_Redraw()
            });
            (unsafe {
                (*(*Focused_6_get_mut())).Clear_Focus()
            });
        }
        self.Flags |= (GadgetClass_FlagEnum_KEYBOARD as u32);
        (*Focused_6_get_mut()) = (self as *mut GadgetClass);
    }
pub unsafe fn Clear_Focus(&mut self) {
        if ((*Focused_6_get_mut())
            == (self as *mut GadgetClass))
        {
            self.Flags &= ((unsafe { operator_bitnot_10(GadgetClass_FlagEnum_KEYBOARD) }) as u32);
            (*Focused_6_get_mut()) = std::ptr::null_mut();
        }
    }
pub unsafe fn Has_Focus(&mut self) -> bool {
        return ((self as *mut GadgetClass)
            == (*Focused_6_get_mut()));
    }
pub unsafe fn Is_List_To_Redraw(&mut self) -> i32 {
        let mut gadget: *mut GadgetClass = (self as *mut GadgetClass);
        'loop_: while !((gadget).is_null()) {
            if ((*gadget).IsToRepaint != 0) {
                return ((true) as i32);
            }
            gadget = (unsafe { (*(gadget).cast_const()).Get_Next() });
        }
        return ((false) as i32);
    }
pub unsafe fn Flag_List_To_Redraw(&mut self) {
        (*LastList_5_get_mut()) = std::ptr::null_mut();
    }
pub unsafe fn Get_ID(&self) -> u32 {
        return 0_u32;
    }
pub unsafe fn Peer_To_Peer(&mut self, _a0: u32, _a1: *mut i32, _a2: *mut ControlClass) {}
}
pub unsafe fn operator_bitor_7(
    mut a: GadgetClass_FlagEnum,
    mut b: GadgetClass_FlagEnum,
) -> GadgetClass_FlagEnum {
    return (((a as i32) | (b as i32)) as GadgetClass_FlagEnum);
}
pub unsafe fn operator_bitand_11(
    mut a: GadgetClass_FlagEnum,
    mut b: GadgetClass_FlagEnum,
) -> GadgetClass_FlagEnum {
    return (((a as i32) & (b as i32)) as GadgetClass_FlagEnum);
}
pub unsafe fn operator_bitnot_10(mut a: GadgetClass_FlagEnum) -> GadgetClass_FlagEnum {
    return ((!(a as i32)) as GadgetClass_FlagEnum);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct StuckOn_4_SyncCell<T>(T);
impl<T> std::ops::Deref for StuckOn_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for StuckOn_4_SyncCell<T> {}
unsafe impl<T> Send for StuckOn_4_SyncCell<T> {}

pub unsafe fn __static_init_StuckOn_4() -> StuckOn_4_SyncCell<*mut GadgetClass> {
    StuckOn_4_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static StuckOn_4: std::sync::OnceLock<StuckOn_4_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_4_get() -> &'static *mut GadgetClass {
    &StuckOn_4.get_or_init(|| unsafe { __static_init_StuckOn_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn StuckOn_4_get_mut() -> &'static mut *mut GadgetClass {
    let cell = StuckOn_4.get_or_init(|| unsafe { __static_init_StuckOn_4() });
    &mut (*(cell as *const StuckOn_4_SyncCell<*mut GadgetClass> as *mut StuckOn_4_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LastList_5_SyncCell<T>(T);
impl<T> std::ops::Deref for LastList_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LastList_5_SyncCell<T> {}
unsafe impl<T> Send for LastList_5_SyncCell<T> {}

pub unsafe fn __static_init_LastList_5() -> LastList_5_SyncCell<*mut GadgetClass> {
    LastList_5_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static LastList_5: std::sync::OnceLock<LastList_5_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LastList_5_get() -> &'static *mut GadgetClass {
    &LastList_5.get_or_init(|| unsafe { __static_init_LastList_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LastList_5_get_mut() -> &'static mut *mut GadgetClass {
    let cell = LastList_5.get_or_init(|| unsafe { __static_init_LastList_5() });
    &mut (*(cell as *const LastList_5_SyncCell<*mut GadgetClass> as *mut LastList_5_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Focused_6_SyncCell<T>(T);
impl<T> std::ops::Deref for Focused_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Focused_6_SyncCell<T> {}
unsafe impl<T> Send for Focused_6_SyncCell<T> {}

pub unsafe fn __static_init_Focused_6() -> Focused_6_SyncCell<*mut GadgetClass> {
    Focused_6_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Focused_6: std::sync::OnceLock<Focused_6_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Focused_6_get() -> &'static *mut GadgetClass {
    &Focused_6.get_or_init(|| unsafe { __static_init_Focused_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Focused_6_get_mut() -> &'static mut *mut GadgetClass {
    let cell = Focused_6.get_or_init(|| unsafe { __static_init_Focused_6() });
    &mut (*(cell as *const Focused_6_SyncCell<*mut GadgetClass> as *mut Focused_6_SyncCell<*mut GadgetClass>)).0
}

#[derive(Clone, Copy, Default)]
pub struct ControlClass;

pub unsafe fn __cpp2rust_init_globals() {
    *StuckOn_4_get();
    *LastList_5_get();
    *Focused_6_get();
}

// ---------------------------------------------------------------------------
// Stable names for the lowered C++ statics. cpp2rust numbers globals per
// translation unit, and the crate wrapper must not depend on those numbers.
// The state is the three shipped class pointers:
//
//   * `StuckOn`  (`GADGET.CPP:64`) -- the gadget the input system is stuck on;
//   * `LastList` (`GADGET.CPP:70`) -- the last list passed to `Input`;
//   * `Focused`  (`GADGET.CPP:76`) -- the gadget that intercepts the keyboard.
// ---------------------------------------------------------------------------

pub unsafe fn cnc_gadget_stuck() -> *mut GadgetClass {
    *StuckOn_4_get()
}

pub unsafe fn cnc_gadget_stuck_set(value: *mut GadgetClass) {
    *StuckOn_4_get_mut() = value;
}

pub unsafe fn cnc_gadget_focused() -> *mut GadgetClass {
    *Focused_6_get()
}

pub unsafe fn cnc_gadget_focused_set(value: *mut GadgetClass) {
    *Focused_6_get_mut() = value;
}

pub unsafe fn cnc_gadget_last_list() -> *mut GadgetClass {
    *LastList_5_get()
}

pub unsafe fn cnc_gadget_last_list_reset() {
    *LastList_5_get_mut() = std::ptr::null_mut();
}

/// The packed `KeyNumType` flags `Input` derives: the four button states and
/// the keyboard bit. The harness compares this against the C++ side.
pub unsafe fn cnc_gadget_input_flags(key: i32) -> u32 {
    let mut flags = 0_u32;
    if key != 0 {
        if key == 0x1001 {
            flags |= GadgetClass_FlagEnum_LEFTPRESS as u32;
        }
        if key == 0x1002 {
            flags |= GadgetClass_FlagEnum_RIGHTPRESS as u32;
        }
        if key == (0x1001 | 0x0800) {
            flags |= GadgetClass_FlagEnum_LEFTRELEASE as u32;
        }
        if key == (0x1002 | 0x0800) {
            flags |= GadgetClass_FlagEnum_RIGHTRELEASE as u32;
        }
    }
    if key != 0 && flags == 0 {
        flags |= GadgetClass_FlagEnum_KEYBOARD as u32;
    }
    flags
}
