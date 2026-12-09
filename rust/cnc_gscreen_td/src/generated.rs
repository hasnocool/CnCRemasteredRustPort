use std::ffi::{c_char, c_void};
pub type TheaterType = i32;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CellClass {}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct VectorClass_CellClass_ {}
impl Default for VectorClass_CellClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VectorClass_CellClass_ = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
    pub CNC_ID: i32,
}
impl GraphicViewPortClass {
pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return (*this).Width;
    }
pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return (*this).Height;
    }
pub unsafe fn Blit(
        this: *mut Self,
        dest: *mut GraphicViewPortClass,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
        mut _a4: i32,
        mut _a5: i32,
        mut _a6: i32,
        mut _a7: i32,
    ) {
        (unsafe {
            let _src: i32 = (*this).CNC_ID;
            let _dst: i32 = (*dest).CNC_ID;
            CNC_Record_Blit_8(_src, _dst)
        });
    }
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GraphicBufferClass {
    // The shipped `GraphicViewPortClass` base, flattened in C++ order.
    pub Width: i32,
    pub Height: i32,
    pub CNC_ID: i32,
    pub Buffer: [c_char; 8],
}
impl GraphicBufferClass {
pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32) {
        (&raw mut (*this).Buffer).write([(0 as c_char); 8]);
        (*this).Width = w;
        (*this).Height = h;
        (*this).Buffer[(0) as usize] = (0 as c_char);
        (*this).CNC_ID = 3;
        (unsafe { CNC_Record_NewShadow_0(w, h) });
    }
pub unsafe fn Get_Buffer(this: *mut Self) -> *mut c_char {
        return (*this).Buffer.as_mut_ptr();
    }
pub unsafe fn Clear(this: *mut Self) {
        (unsafe { CNC_Record_Clear_7((*this).CNC_ID) });
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct Keyboard {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MouseClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MapClass {
    pub TacLeptonWidth: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MessageListClass {
    pub Count: i32,
}
impl MessageListClass {
pub unsafe fn Num_Messages(this: *const Self) -> i32 {
        return (*this).Count;
    }
pub unsafe fn Set_Width(this: *mut Self, mut width: i32) {
        (unsafe { CNC_Record_MsgWidth_47(width) });
    }
pub unsafe fn Draw(this: *mut Self) {
        (unsafe { CNC_Record_MsgDraw_48((*this).Count) });
    }
}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
#[repr(C)]
#[derive(Copy, Clone)]
pub struct GadgetClass {
    pub X: i32,
    pub Y: i32,
    pub Width: i32,
    pub Height: i32,
    pub Flags: u32,
    pub IsToRepaint: u32,
    pub IsSticky: u32,
    pub IsDisabled: u32,
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub CNC_ID: u32,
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
        (&raw mut (*this).Flags).write(0_u32);
        (&raw mut (*this).IsToRepaint).write(0_u32);
        (&raw mut (*this).IsSticky).write(0_u32);
        (&raw mut (*this).IsDisabled).write(0_u32);
        (&raw mut (*this).Next).write(std::ptr::null_mut());
        (&raw mut (*this).Prev).write(std::ptr::null_mut());
        (&raw mut (*this).CNC_Kind).write(0_u32);
        (&raw mut (*this).CNC_ID).write(0_u32);
        (*this).X = x;
        (*this).Y = y;
        (*this).Width = w;
        (*this).Height = h;
        (*this).Flags = flags;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (sticky as u32);
        (*this).IsDisabled = (false as u32);
        if ((*this).IsSticky != 0) {
            (*this).Flags |= (((GadgetClass_FlagEnum_LEFTPRESS as i32)
                | (GadgetClass_FlagEnum_LEFTRELEASE as i32)) as u32);
        }
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 0_u32;
        (*this).CNC_ID = 0_u32;
    }
pub unsafe fn Get_Next(this: *const Self) -> *mut GadgetClass {
        return (*this).Next;
    }
pub unsafe fn Flag_To_Redraw(this: *mut Self) {
        (*this).IsToRepaint = (true as u32);
    }
pub unsafe fn Add_Tail(this: *mut Self, object: *mut GadgetClass) -> *mut GadgetClass {
        (unsafe {
            let _this_kind: i32 = ((*this).CNC_Kind as i32);
            let _this_id: i32 = ((*this).CNC_ID as i32);
            let _list_kind: i32 = ((*object).CNC_Kind as i32);
            let _list_id: i32 = ((*object).CNC_ID as i32);
            CNC_Record_AddTail_9(_this_kind, _this_id, _list_kind, _list_id)
        });
        let mut ptr: *mut GadgetClass = (object);
        'loop_: while !((*ptr).Next).is_null() {
            ptr = (*ptr).Next;
        }
        (*ptr).Next = this;
        (*this).Prev = ptr;
        (*this).Next = std::ptr::null_mut();
        let mut link: *mut GadgetClass = this;
        'loop_: while !((*link).Prev).is_null() {
            link = (*link).Prev;
        }
        return &mut (*link);
    }
pub unsafe fn Remove(this: *mut Self) -> *mut GadgetClass {
        let mut head: *mut GadgetClass = this;
        let mut tail: *mut GadgetClass = this;
        'loop_: while !((*head).Prev).is_null() {
            head = (*head).Prev;
        }
        'loop_: while !((*tail).Next).is_null() {
            tail = (*tail).Next;
        }
        if !((*this).Prev).is_null() {
            (*(*this).Prev).Next = (*this).Next;
        }
        if !((*this).Next).is_null() {
            (*(*this).Next).Prev = (*this).Prev;
        }
        (*this).Prev = std::ptr::null_mut();
        (*this).Next = std::ptr::null_mut();
        (unsafe { CNC_Record_Remove_10(((*this).CNC_ID as i32)) });
        if ((head) == (this)) {
            if ((tail) == (this)) {
                return std::ptr::null_mut();
            }
            return (tail);
        }
        return (head);
    }
pub unsafe fn Is_List_To_Redraw(this: *mut Self) -> i32 {
        let mut gadget: *mut GadgetClass = this;
        let mut result: i32 = (false as i32);
        'loop_: while !((gadget).is_null()) {
            if ((*gadget).IsToRepaint != 0) {
                result = (true as i32);
                break;
            }
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
        (unsafe { CNC_Record_IsList_11(result) });
        return (result);
    }
pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            (*gadget).IsToRepaint = (true as u32);
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        (unsafe { CNC_Record_DrawAll_12((forced as i32)) });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            let mut redrew: i32 = (unsafe { (*gadget).Draw_Me((forced as i32)) });
            (unsafe {
                let _kind: i32 = ((*gadget).CNC_Kind as i32);
                let _id: i32 = ((*gadget).CNC_ID as i32);
                let _repaint: i32 = ((*gadget).IsToRepaint as i32);
                CNC_Record_DrawVisit_13(_kind, _id, redrew, _repaint)
            });
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        let mut key: i32 = (unsafe { CNC_Next_Input_14() });
        (unsafe { CNC_Record_Input_15((key as i32)) });
        return (key);
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_GScreen_Record {
    pub NewShadowCalls: i32,
    pub ShadowW: i32,
    pub ShadowH: i32,
    pub ShadowClears: i32,
    pub HiddenClears: i32,
    pub SetLogicCalls: i32,
    pub SetLogicPages: [i32; 8],
    pub AddTailCalls: i32,
    pub AddTailThisID: [i32; 8],
    pub AddTailListID: [i32; 8],
    pub RemoveCalls: i32,
    pub RemoveID: [i32; 8],
    pub DrawAllCalls: i32,
    pub DrawAllForced: [i32; 8],
    pub VisitCalls: i32,
    pub InputCalls: i32,
    pub InputKeys: [i32; 8],
    pub IsListCalls: i32,
    pub IsListResult: [i32; 8],
    pub KeyCheckCalls: i32,
    pub KeyCheckResult: [i32; 8],
    pub KeyGetCalls: i32,
    pub KeyGetResult: [i32; 8],
    pub MouseXCalls: i32,
    pub MouseYCalls: i32,
    pub DrawItCalls: i32,
    pub DrawItForced: [i32; 8],
    pub AICalls: i32,
    pub AIKeys: [i32; 8],
    pub MapFlagCalls: i32,
    pub MapRenderCalls: i32,
    pub MsgWidthCalls: i32,
    pub MsgWidth: i32,
    pub MsgDrawCalls: i32,
    pub BlitCalls: i32,
    pub BlitSrc: i32,
    pub BlitDst: i32,
    pub MouseDrawCalls: i32,
    pub MouseEraseCalls: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct GScreenClass {
    IsToRedraw: u32,
    IsToUpdate: u32,
    SaveLoadPadding: [u8; 1024],
}
impl Default for GScreenClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GScreenClass = std::mem::zeroed();
                
                __v
            }
        }
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Buttons_16_SyncCell<T>(T);
impl<T> std::ops::Deref for Buttons_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buttons_16_SyncCell<T> {}
unsafe impl<T> Send for Buttons_16_SyncCell<T> {}

unsafe fn __static_init_Buttons_16() -> Buttons_16_SyncCell<*mut GadgetClass> {
    Buttons_16_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static Buttons_16: std::sync::OnceLock<Buttons_16_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buttons_16_get() -> &'static *mut GadgetClass {
    &Buttons_16.get_or_init(|| unsafe { __static_init_Buttons_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buttons_16_get_mut() -> &'static mut *mut GadgetClass {
    let cell = Buttons_16.get_or_init(|| unsafe { __static_init_Buttons_16() });
    &mut (*(cell as *const Buttons_16_SyncCell<*mut GadgetClass> as *mut Buttons_16_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShadowPage_17_SyncCell<T>(T);
impl<T> std::ops::Deref for ShadowPage_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShadowPage_17_SyncCell<T> {}
unsafe impl<T> Send for ShadowPage_17_SyncCell<T> {}

unsafe fn __static_init_ShadowPage_17() -> ShadowPage_17_SyncCell<*mut GraphicBufferClass> {
    ShadowPage_17_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static ShadowPage_17: std::sync::OnceLock<ShadowPage_17_SyncCell<*mut GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShadowPage_17_get() -> &'static *mut GraphicBufferClass {
    &ShadowPage_17.get_or_init(|| unsafe { __static_init_ShadowPage_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShadowPage_17_get_mut() -> &'static mut *mut GraphicBufferClass {
    let cell = ShadowPage_17.get_or_init(|| unsafe { __static_init_ShadowPage_17() });
    &mut (*(cell as *const ShadowPage_17_SyncCell<*mut GraphicBufferClass> as *mut ShadowPage_17_SyncCell<*mut GraphicBufferClass>)).0
}
impl GScreenClass {
pub unsafe fn One_Time(&mut self) {
        (*Buttons_16_get_mut()) = std::ptr::null_mut();
        (*ShadowPage_17_get_mut()) = {
            let __p: *mut GraphicBufferClass =
                Box::leak(Box::new(std::mem::zeroed()));
            GraphicBufferClass::construct_1(__p, 320, 200);
            __p
        };
        if !(*ShadowPage_17_get_mut()).is_null() {
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*(*ShadowPage_17_get_mut())),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*HiddenPage_3_get_mut()),
                )
            });
        }
    }
pub unsafe fn Init(&mut self, theater: TheaterType) {
        (unsafe { self.Init_Clear() });
        (unsafe { self.Init_IO() });
        (unsafe { self.Init_Theater(theater) });
    }
pub unsafe fn Init_Clear(&mut self) {
        if !(*ShadowPage_17_get_mut()).is_null() {
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*(*ShadowPage_17_get_mut())),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*HiddenPage_3_get_mut()),
                )
            });
        }
        self.IsToRedraw = (true as u32);
    }
pub unsafe fn Init_Theater(&mut self, _a0: TheaterType) {}
pub unsafe fn Init_IO(&mut self) {
        (*Buttons_16_get_mut()) = std::ptr::null_mut();
    }
pub unsafe fn Flag_To_Redraw(&mut self, complete: bool) {
        self.IsToUpdate = (true as u32);
        if complete {
            self.IsToRedraw = (true as u32);
        }
    }
pub unsafe fn Input(&mut self, key: *mut i32, x: *mut i32, y: *mut i32) {
        (*key) = (unsafe { Keyboard::Check() });
        (*x) = (unsafe { Keyboard::Mouse_X() });
        (*y) = (unsafe { Keyboard::Mouse_Y() });
        if !(*Buttons_16_get_mut()).is_null() {
            if ((unsafe {
                GadgetClass::Is_List_To_Redraw(
                    &raw mut (*(*Buttons_16_get_mut())),
                )
            }) != 0)
            {
                (unsafe { self.Flag_To_Redraw(false) });
            }
            let oldpage: *mut GraphicViewPortClass = (unsafe {
                (Set_Logic_Page_18(((&raw mut (*HidPage_2_get_mut())) as *mut GraphicBufferClass) as *mut GraphicViewPortClass) as *mut GraphicViewPortClass)
            });
            (*key) = (unsafe {
                GadgetClass::Input(
                    &raw mut (*(*Buttons_16_get_mut())),
                )
            });
            (unsafe { Set_Logic_Page_19(oldpage) });
        } else {
            if ((*key) != 0) {
                (*key) = (unsafe { Keyboard::Get() });
            }
        }
        (unsafe { self.AI(key, (*x), (*y)) });
    }
pub unsafe fn Add_A_Button(&mut self, mut gadget: *mut GadgetClass) {
        if ((*Buttons_16_get_mut()) == (gadget)) {
            (unsafe { self.Remove_A_Button(gadget) });
        } else {
            (unsafe { GadgetClass::Remove(&raw mut (*gadget)) });
        }
        if !(*Buttons_16_get_mut()).is_null() {
            (unsafe {
                GadgetClass::Add_Tail(
                    &raw mut (*gadget),
                    &mut (*(*Buttons_16_get_mut())),
                )
            });
        } else {
            (*Buttons_16_get_mut()) = (gadget);
        }
    }
pub unsafe fn Remove_A_Button(&mut self, mut gadget: *mut GadgetClass) {
        (*Buttons_16_get_mut()) =
            (unsafe { GadgetClass::Remove(&raw mut (*gadget)) });
    }
pub unsafe fn Render(&mut self) {
        if (self.IsToUpdate != 0) || (self.IsToRedraw != 0) {
            let oldpage: *mut GraphicViewPortClass = (unsafe {
                (Set_Logic_Page_18(((&raw mut (*HidPage_2_get_mut())) as *mut GraphicBufferClass) as *mut GraphicViewPortClass) as *mut GraphicViewPortClass)
            });
            (unsafe {
                let _forced: bool = (self.IsToRedraw != 0);
                self.Draw_It(_forced)
            });
            if !(*Buttons_16_get_mut()).is_null() {
                (unsafe {
                    GadgetClass::Draw_All(
                        &raw mut (*(*Buttons_16_get_mut())),
                        false,
                    )
                });
            }
            if ((unsafe {
                MessageListClass::Num_Messages(
                    &raw const (*Messages_6_get_mut()),
                )
            }) > (0))
            {
                (unsafe {
                    MessageListClass::Set_Width(
                        &raw mut (*Messages_6_get_mut()),
                        ((unsafe {
                            Lepton_To_Cell_21(
                                (*Map_5_get_mut())
                                    .TacLeptonWidth,
                            )
                        }) * (24)),
                    )
                });
            }
            (unsafe {
                MessageListClass::Draw(
                    &raw mut (*Messages_6_get_mut()),
                )
            });
            self.IsToUpdate = (false as u32);
            self.IsToRedraw = (false as u32);
            (unsafe { Set_Logic_Page_19(oldpage) });
        }
    }
pub unsafe fn Blit_Display() {
        if ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*SeenBuff_1_get_mut()),
            )
        }) != (320))
        {
            (unsafe {
                MouseClass::Draw_Mouse(
                    &raw mut (*(*WWMouse_4_get_mut())),
                    (&raw mut (*HidPage_2_get_mut())
                        as *mut GraphicBufferClass),
                )
            });
            (unsafe {
                let _arg5: i32 = (unsafe {
                    GraphicViewPortClass::Get_Width(
                        ((&raw mut (*HidPage_2_get_mut()))
                            as *mut GraphicBufferClass) as *mut GraphicViewPortClass,
                    )
                });
                let _arg6: i32 = (unsafe {
                    GraphicViewPortClass::Get_Height(
                        ((&raw mut (*HidPage_2_get_mut()))
                            as *mut GraphicBufferClass) as *mut GraphicViewPortClass,
                    )
                });
                GraphicViewPortClass::Blit(
                    ((&raw mut (*HidPage_2_get_mut()))
                        as *mut GraphicBufferClass) as *mut GraphicViewPortClass,
                    &mut (*SeenBuff_1_get_mut()),
                    0,
                    0,
                    0,
                    0,
                    _arg5,
                    _arg6,
                    (0 as i32),
                )
            });
            (unsafe {
                MouseClass::Erase_Mouse(
                    &raw mut (*(*WWMouse_4_get_mut())),
                    (&raw mut (*HidPage_2_get_mut())
                        as *mut GraphicBufferClass),
                    0,
                )
            });
        } else {
        }
    }
unsafe fn AI(&mut self, key: *mut i32, _a1: i32, _a2: i32) {
        (unsafe { CNC_Record_AI_20(((*key) as i32)) });
    }
unsafe fn Draw_It(&mut self, forced: bool) {
        (unsafe { CNC_Record_DrawIt_22((forced as i32)) });
    }
unsafe fn Shadow_Address(&mut self) -> *mut c_void {
        return ((*ShadowPage_17_get_mut())
            as *mut c_void);
    }
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RECORD_24_SyncCell<T>(T);
impl<T> std::ops::Deref for RECORD_24_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RECORD_24_SyncCell<T> {}
unsafe impl<T> Send for RECORD_24_SyncCell<T> {}

unsafe fn __static_init_RECORD_24() -> RECORD_24_SyncCell<CNC_GScreen_Record> {
    RECORD_24_SyncCell(unsafe {  <CNC_GScreen_Record>::default() 
    })
}

/// The static, initialised exactly once.
pub static RECORD_24: std::sync::OnceLock<RECORD_24_SyncCell<CNC_GScreen_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RECORD_24_get() -> &'static CNC_GScreen_Record {
    &RECORD_24.get_or_init(|| unsafe { __static_init_RECORD_24() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RECORD_24_get_mut() -> &'static mut CNC_GScreen_Record {
    let cell = RECORD_24.get_or_init(|| unsafe { __static_init_RECORD_24() });
    &mut (*(cell as *const RECORD_24_SyncCell<CNC_GScreen_Record> as *mut RECORD_24_SyncCell<CNC_GScreen_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KEY_QUEUE_25_SyncCell<T>(T);
impl<T> std::ops::Deref for KEY_QUEUE_25_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KEY_QUEUE_25_SyncCell<T> {}
unsafe impl<T> Send for KEY_QUEUE_25_SyncCell<T> {}

unsafe fn __static_init_KEY_QUEUE_25() -> KEY_QUEUE_25_SyncCell<[i32; 16]> {
    KEY_QUEUE_25_SyncCell(unsafe {  [0_i32; 16] 
    })
}

/// The static, initialised exactly once.
pub static KEY_QUEUE_25: std::sync::OnceLock<KEY_QUEUE_25_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KEY_QUEUE_25_get() -> &'static [i32; 16] {
    &KEY_QUEUE_25.get_or_init(|| unsafe { __static_init_KEY_QUEUE_25() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KEY_QUEUE_25_get_mut() -> &'static mut [i32; 16] {
    let cell = KEY_QUEUE_25.get_or_init(|| unsafe { __static_init_KEY_QUEUE_25() });
    &mut (*(cell as *const KEY_QUEUE_25_SyncCell<[i32; 16]> as *mut KEY_QUEUE_25_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KEY_HEAD_26_SyncCell<T>(T);
impl<T> std::ops::Deref for KEY_HEAD_26_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KEY_HEAD_26_SyncCell<T> {}
unsafe impl<T> Send for KEY_HEAD_26_SyncCell<T> {}

unsafe fn __static_init_KEY_HEAD_26() -> KEY_HEAD_26_SyncCell<i32> {
    KEY_HEAD_26_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static KEY_HEAD_26: std::sync::OnceLock<KEY_HEAD_26_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KEY_HEAD_26_get() -> &'static i32 {
    &KEY_HEAD_26.get_or_init(|| unsafe { __static_init_KEY_HEAD_26() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KEY_HEAD_26_get_mut() -> &'static mut i32 {
    let cell = KEY_HEAD_26.get_or_init(|| unsafe { __static_init_KEY_HEAD_26() });
    &mut (*(cell as *const KEY_HEAD_26_SyncCell<i32> as *mut KEY_HEAD_26_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KEY_TAIL_27_SyncCell<T>(T);
impl<T> std::ops::Deref for KEY_TAIL_27_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KEY_TAIL_27_SyncCell<T> {}
unsafe impl<T> Send for KEY_TAIL_27_SyncCell<T> {}

unsafe fn __static_init_KEY_TAIL_27() -> KEY_TAIL_27_SyncCell<i32> {
    KEY_TAIL_27_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static KEY_TAIL_27: std::sync::OnceLock<KEY_TAIL_27_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KEY_TAIL_27_get() -> &'static i32 {
    &KEY_TAIL_27.get_or_init(|| unsafe { __static_init_KEY_TAIL_27() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KEY_TAIL_27_get_mut() -> &'static mut i32 {
    let cell = KEY_TAIL_27.get_or_init(|| unsafe { __static_init_KEY_TAIL_27() });
    &mut (*(cell as *const KEY_TAIL_27_SyncCell<i32> as *mut KEY_TAIL_27_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INPUT_QUEUE_28_SyncCell<T>(T);
impl<T> std::ops::Deref for INPUT_QUEUE_28_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INPUT_QUEUE_28_SyncCell<T> {}
unsafe impl<T> Send for INPUT_QUEUE_28_SyncCell<T> {}

unsafe fn __static_init_INPUT_QUEUE_28() -> INPUT_QUEUE_28_SyncCell<[i32; 16]> {
    INPUT_QUEUE_28_SyncCell(unsafe {  [0_i32; 16] 
    })
}

/// The static, initialised exactly once.
pub static INPUT_QUEUE_28: std::sync::OnceLock<INPUT_QUEUE_28_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INPUT_QUEUE_28_get() -> &'static [i32; 16] {
    &INPUT_QUEUE_28.get_or_init(|| unsafe { __static_init_INPUT_QUEUE_28() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INPUT_QUEUE_28_get_mut() -> &'static mut [i32; 16] {
    let cell = INPUT_QUEUE_28.get_or_init(|| unsafe { __static_init_INPUT_QUEUE_28() });
    &mut (*(cell as *const INPUT_QUEUE_28_SyncCell<[i32; 16]> as *mut INPUT_QUEUE_28_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INPUT_HEAD_29_SyncCell<T>(T);
impl<T> std::ops::Deref for INPUT_HEAD_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INPUT_HEAD_29_SyncCell<T> {}
unsafe impl<T> Send for INPUT_HEAD_29_SyncCell<T> {}

unsafe fn __static_init_INPUT_HEAD_29() -> INPUT_HEAD_29_SyncCell<i32> {
    INPUT_HEAD_29_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static INPUT_HEAD_29: std::sync::OnceLock<INPUT_HEAD_29_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INPUT_HEAD_29_get() -> &'static i32 {
    &INPUT_HEAD_29.get_or_init(|| unsafe { __static_init_INPUT_HEAD_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INPUT_HEAD_29_get_mut() -> &'static mut i32 {
    let cell = INPUT_HEAD_29.get_or_init(|| unsafe { __static_init_INPUT_HEAD_29() });
    &mut (*(cell as *const INPUT_HEAD_29_SyncCell<i32> as *mut INPUT_HEAD_29_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INPUT_TAIL_30_SyncCell<T>(T);
impl<T> std::ops::Deref for INPUT_TAIL_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INPUT_TAIL_30_SyncCell<T> {}
unsafe impl<T> Send for INPUT_TAIL_30_SyncCell<T> {}

unsafe fn __static_init_INPUT_TAIL_30() -> INPUT_TAIL_30_SyncCell<i32> {
    INPUT_TAIL_30_SyncCell(unsafe {  0_i32 
    })
}

/// The static, initialised exactly once.
pub static INPUT_TAIL_30: std::sync::OnceLock<INPUT_TAIL_30_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INPUT_TAIL_30_get() -> &'static i32 {
    &INPUT_TAIL_30.get_or_init(|| unsafe { __static_init_INPUT_TAIL_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INPUT_TAIL_30_get_mut() -> &'static mut i32 {
    let cell = INPUT_TAIL_30.get_or_init(|| unsafe { __static_init_INPUT_TAIL_30() });
    &mut (*(cell as *const INPUT_TAIL_30_SyncCell<i32> as *mut INPUT_TAIL_30_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct SeenBuff_1_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenBuff_1_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenBuff_1_SyncCell<T> {}
unsafe impl<T> Send for SeenBuff_1_SyncCell<T> {}

unsafe fn __static_init_SeenBuff_1() -> SeenBuff_1_SyncCell<GraphicViewPortClass> {
    SeenBuff_1_SyncCell(unsafe {  <GraphicViewPortClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static SeenBuff_1: std::sync::OnceLock<SeenBuff_1_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_1_get() -> &'static GraphicViewPortClass {
    &SeenBuff_1.get_or_init(|| unsafe { __static_init_SeenBuff_1() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenBuff_1_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenBuff_1.get_or_init(|| unsafe { __static_init_SeenBuff_1() });
    &mut (*(cell as *const SeenBuff_1_SyncCell<GraphicViewPortClass> as *mut SeenBuff_1_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HidPage_2_SyncCell<T>(T);
impl<T> std::ops::Deref for HidPage_2_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HidPage_2_SyncCell<T> {}
unsafe impl<T> Send for HidPage_2_SyncCell<T> {}

unsafe fn __static_init_HidPage_2() -> HidPage_2_SyncCell<GraphicBufferClass> {
    HidPage_2_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HidPage_2: std::sync::OnceLock<HidPage_2_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_2_get() -> &'static GraphicBufferClass {
    &HidPage_2.get_or_init(|| unsafe { __static_init_HidPage_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_2_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HidPage_2.get_or_init(|| unsafe { __static_init_HidPage_2() });
    &mut (*(cell as *const HidPage_2_SyncCell<GraphicBufferClass> as *mut HidPage_2_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct HiddenPage_3_SyncCell<T>(T);
impl<T> std::ops::Deref for HiddenPage_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for HiddenPage_3_SyncCell<T> {}
unsafe impl<T> Send for HiddenPage_3_SyncCell<T> {}

unsafe fn __static_init_HiddenPage_3() -> HiddenPage_3_SyncCell<GraphicBufferClass> {
    HiddenPage_3_SyncCell(unsafe { 
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();
            
            __v
        }
    
    })
}

/// The static, initialised exactly once.
pub static HiddenPage_3: std::sync::OnceLock<HiddenPage_3_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_3_get() -> &'static GraphicBufferClass {
    &HiddenPage_3.get_or_init(|| unsafe { __static_init_HiddenPage_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HiddenPage_3_get_mut() -> &'static mut GraphicBufferClass {
    let cell = HiddenPage_3.get_or_init(|| unsafe { __static_init_HiddenPage_3() });
    &mut (*(cell as *const HiddenPage_3_SyncCell<GraphicBufferClass> as *mut HiddenPage_3_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WWMouse_4_SyncCell<T>(T);
impl<T> std::ops::Deref for WWMouse_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WWMouse_4_SyncCell<T> {}
unsafe impl<T> Send for WWMouse_4_SyncCell<T> {}

unsafe fn __static_init_WWMouse_4() -> WWMouse_4_SyncCell<*mut MouseClass> {
    WWMouse_4_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static WWMouse_4: std::sync::OnceLock<WWMouse_4_SyncCell<*mut MouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_4_get() -> &'static *mut MouseClass {
    &WWMouse_4.get_or_init(|| unsafe { __static_init_WWMouse_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_4_get_mut() -> &'static mut *mut MouseClass {
    let cell = WWMouse_4.get_or_init(|| unsafe { __static_init_WWMouse_4() });
    &mut (*(cell as *const WWMouse_4_SyncCell<*mut MouseClass> as *mut WWMouse_4_SyncCell<*mut MouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_5_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_5_SyncCell<T> {}
unsafe impl<T> Send for Map_5_SyncCell<T> {}

unsafe fn __static_init_Map_5() -> Map_5_SyncCell<MapClass> {
    Map_5_SyncCell(unsafe {  <MapClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Map_5: std::sync::OnceLock<Map_5_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_5_get() -> &'static MapClass {
    &Map_5.get_or_init(|| unsafe { __static_init_Map_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_5_get_mut() -> &'static mut MapClass {
    let cell = Map_5.get_or_init(|| unsafe { __static_init_Map_5() });
    &mut (*(cell as *const Map_5_SyncCell<MapClass> as *mut Map_5_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Messages_6_SyncCell<T>(T);
impl<T> std::ops::Deref for Messages_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Messages_6_SyncCell<T> {}
unsafe impl<T> Send for Messages_6_SyncCell<T> {}

unsafe fn __static_init_Messages_6() -> Messages_6_SyncCell<MessageListClass> {
    Messages_6_SyncCell(unsafe {  <MessageListClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static Messages_6: std::sync::OnceLock<Messages_6_SyncCell<MessageListClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Messages_6_get() -> &'static MessageListClass {
    &Messages_6.get_or_init(|| unsafe { __static_init_Messages_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Messages_6_get_mut() -> &'static mut MessageListClass {
    let cell = Messages_6.get_or_init(|| unsafe { __static_init_Messages_6() });
    &mut (*(cell as *const Messages_6_SyncCell<MessageListClass> as *mut Messages_6_SyncCell<MessageListClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MOUSE_31_SyncCell<T>(T);
impl<T> std::ops::Deref for MOUSE_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MOUSE_31_SyncCell<T> {}
unsafe impl<T> Send for MOUSE_31_SyncCell<T> {}

unsafe fn __static_init_MOUSE_31() -> MOUSE_31_SyncCell<MouseClass> {
    MOUSE_31_SyncCell(unsafe {  <MouseClass>::default() 
    })
}

/// The static, initialised exactly once.
pub static MOUSE_31: std::sync::OnceLock<MOUSE_31_SyncCell<MouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MOUSE_31_get() -> &'static MouseClass {
    &MOUSE_31.get_or_init(|| unsafe { __static_init_MOUSE_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MOUSE_31_get_mut() -> &'static mut MouseClass {
    let cell = MOUSE_31.get_or_init(|| unsafe { __static_init_MOUSE_31() });
    &mut (*(cell as *const MOUSE_31_SyncCell<MouseClass> as *mut MOUSE_31_SyncCell<MouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LOGIC_PAGE_32_SyncCell<T>(T);
impl<T> std::ops::Deref for LOGIC_PAGE_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LOGIC_PAGE_32_SyncCell<T> {}
unsafe impl<T> Send for LOGIC_PAGE_32_SyncCell<T> {}

unsafe fn __static_init_LOGIC_PAGE_32() -> LOGIC_PAGE_32_SyncCell<*mut GraphicViewPortClass> {
    LOGIC_PAGE_32_SyncCell(unsafe {  std::ptr::null_mut() 
    })
}

/// The static, initialised exactly once.
pub static LOGIC_PAGE_32: std::sync::OnceLock<LOGIC_PAGE_32_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LOGIC_PAGE_32_get() -> &'static *mut GraphicViewPortClass {
    &LOGIC_PAGE_32.get_or_init(|| unsafe { __static_init_LOGIC_PAGE_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LOGIC_PAGE_32_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LOGIC_PAGE_32.get_or_init(|| unsafe { __static_init_LOGIC_PAGE_32() });
    &mut (*(cell as *const LOGIC_PAGE_32_SyncCell<*mut GraphicViewPortClass> as *mut LOGIC_PAGE_32_SyncCell<*mut GraphicViewPortClass>)).0
}
pub unsafe fn Init_Pages_33() {
    (*SeenBuff_1_get_mut()).Width = 320;
    (*SeenBuff_1_get_mut()).Height = 200;
    (*SeenBuff_1_get_mut()).CNC_ID = 0;
    (*HidPage_2_get_mut()).Width = 320;
    (*HidPage_2_get_mut()).Height = 200;
    (*HidPage_2_get_mut()).CNC_ID = 1;
    (*HiddenPage_3_get_mut()).Width = 320;
    (*HiddenPage_3_get_mut()).Height = 200;
    (*HiddenPage_3_get_mut()).CNC_ID = 2;
    (*WWMouse_4_get_mut()) =
        (&raw mut (*MOUSE_31_get_mut()) as *mut MouseClass);
    (*LOGIC_PAGE_32_get_mut()) =
        (&raw mut (*SeenBuff_1_get_mut())
            as *mut GraphicViewPortClass);
    (*Map_5_get_mut()).TacLeptonWidth = 24;
    (*Messages_6_get_mut()).Count = 1;
}
pub unsafe fn cnc_gscreen_record_get() -> *const CNC_GScreen_Record {
    return (&raw mut (*RECORD_24_get_mut())
        as *mut CNC_GScreen_Record)
        .cast_const();
}
pub unsafe fn cnc_gscreen_record_reset_fn() {
    (unsafe { Init_Pages_33() });
    (*RECORD_24_get_mut()) = <CNC_GScreen_Record>::default();
    (*KEY_HEAD_26_get_mut()) = 0;
    (*KEY_TAIL_27_get_mut()) = 0;
    (*INPUT_HEAD_29_get_mut()) = 0;
    (*INPUT_TAIL_30_get_mut()) = 0;
    (*LOGIC_PAGE_32_get_mut()) =
        (&raw mut (*SeenBuff_1_get_mut())
            as *mut GraphicViewPortClass);
}
pub unsafe fn cnc_gscreen_push_key_fn(mut key: i32) {
    (*KEY_QUEUE_25_get_mut())
        [((*KEY_TAIL_27_get_mut()) % (16)) as usize] = key;
    (*KEY_TAIL_27_get_mut()).postfix_inc();
}
pub unsafe fn cnc_gscreen_push_input_fn(mut key: i32) {
    (*INPUT_QUEUE_28_get_mut())
        [((*INPUT_TAIL_30_get_mut()) % (16)) as usize] = key;
    (*INPUT_TAIL_30_get_mut()).postfix_inc();
}
pub unsafe fn CNC_Peek_Key_38() -> i32 {
    if ((*KEY_HEAD_26_get_mut())
        == (*KEY_TAIL_27_get_mut()))
    {
        return (0);
    }
    return ((*KEY_QUEUE_25_get_mut())
        [((*KEY_HEAD_26_get_mut()) % (16)) as usize]);
}
pub unsafe fn CNC_Next_Key_39() -> i32 {
    if ((*KEY_HEAD_26_get_mut())
        == (*KEY_TAIL_27_get_mut()))
    {
        return (0);
    }
    let mut key: i32 = (*KEY_QUEUE_25_get_mut())
        [((*KEY_HEAD_26_get_mut()) % (16)) as usize];
    (*KEY_HEAD_26_get_mut()).postfix_inc();
    return (key);
}
pub unsafe fn CNC_Next_Input_14() -> i32 {
    if ((*INPUT_HEAD_29_get_mut())
        == (*INPUT_TAIL_30_get_mut()))
    {
        return (0);
    }
    let mut key: i32 = (*INPUT_QUEUE_28_get_mut())
        [((*INPUT_HEAD_29_get_mut()) % (16)) as usize];
    (*INPUT_HEAD_29_get_mut()).postfix_inc();
    return (key);
}
pub unsafe fn CNC_Record_NewShadow_0(mut w: i32, mut h: i32) {
    (*RECORD_24_get_mut())
        .NewShadowCalls
        .postfix_inc();
    (*RECORD_24_get_mut()).ShadowW = w;
    (*RECORD_24_get_mut()).ShadowH = h;
}
pub unsafe fn CNC_Record_Clear_7(mut page: i32) {
    if ((page) == (2)) {
        (*RECORD_24_get_mut())
            .HiddenClears
            .postfix_inc();
    } else {
        (*RECORD_24_get_mut())
            .ShadowClears
            .postfix_inc();
    }
}
pub unsafe fn CNC_Record_SetLogicPage_40(mut page: i32) {
    if (((*RECORD_24_get_mut()).SetLogicCalls) < (8)) {
        (*RECORD_24_get_mut()).SetLogicPages
            [((*RECORD_24_get_mut()).SetLogicCalls)
                as usize] = page;
    }
    (*RECORD_24_get_mut())
        .SetLogicCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_AddTail_9(
    mut this_kind: i32,
    mut this_id: i32,
    mut list_kind: i32,
    mut list_id: i32,
) {
    if (((*RECORD_24_get_mut()).AddTailCalls) < (8)) {
        (*RECORD_24_get_mut()).AddTailThisID
            [((*RECORD_24_get_mut()).AddTailCalls) as usize] =
            this_id;
        (*RECORD_24_get_mut()).AddTailListID
            [((*RECORD_24_get_mut()).AddTailCalls) as usize] =
            list_id;
    }
    (*RECORD_24_get_mut())
        .AddTailCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Remove_10(mut page: i32) {
    if (((*RECORD_24_get_mut()).RemoveCalls) < (8)) {
        (*RECORD_24_get_mut()).RemoveID
            [((*RECORD_24_get_mut()).RemoveCalls) as usize] =
            page;
    }
    (*RECORD_24_get_mut())
        .RemoveCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DrawAll_12(mut forced: i32) {
    if (((*RECORD_24_get_mut()).DrawAllCalls) < (8)) {
        (*RECORD_24_get_mut()).DrawAllForced
            [((*RECORD_24_get_mut()).DrawAllCalls) as usize] =
            forced;
    }
    (*RECORD_24_get_mut())
        .DrawAllCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DrawVisit_13(mut _a0: i32, mut _a1: i32, mut _a2: i32, mut _a3: i32) {
    (*RECORD_24_get_mut())
        .VisitCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Input_15(mut key: i32) {
    if (((*RECORD_24_get_mut()).InputCalls) < (8)) {
        (*RECORD_24_get_mut()).InputKeys
            [((*RECORD_24_get_mut()).InputCalls) as usize] =
            key;
    }
    (*RECORD_24_get_mut())
        .InputCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_IsList_11(mut result: i32) {
    if (((*RECORD_24_get_mut()).IsListCalls) < (8)) {
        (*RECORD_24_get_mut()).IsListResult
            [((*RECORD_24_get_mut()).IsListCalls) as usize] =
            result;
    }
    (*RECORD_24_get_mut())
        .IsListCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_KeyCheck_41(mut key: i32) {
    if (((*RECORD_24_get_mut()).KeyCheckCalls) < (8)) {
        (*RECORD_24_get_mut()).KeyCheckResult
            [((*RECORD_24_get_mut()).KeyCheckCalls)
                as usize] = key;
    }
    (*RECORD_24_get_mut())
        .KeyCheckCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_KeyGet_42(mut key: i32) {
    if (((*RECORD_24_get_mut()).KeyGetCalls) < (8)) {
        (*RECORD_24_get_mut()).KeyGetResult
            [((*RECORD_24_get_mut()).KeyGetCalls) as usize] =
            key;
    }
    (*RECORD_24_get_mut())
        .KeyGetCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MouseX_43(mut _a0: i32) {
    (*RECORD_24_get_mut())
        .MouseXCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MouseY_44(mut _a0: i32) {
    (*RECORD_24_get_mut())
        .MouseYCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DrawIt_22(mut forced: i32) {
    if (((*RECORD_24_get_mut()).DrawItCalls) < (8)) {
        (*RECORD_24_get_mut()).DrawItForced
            [((*RECORD_24_get_mut()).DrawItCalls) as usize] =
            forced;
    }
    (*RECORD_24_get_mut())
        .DrawItCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_AI_20(mut key: i32) {
    if (((*RECORD_24_get_mut()).AICalls) < (8)) {
        (*RECORD_24_get_mut()).AIKeys
            [((*RECORD_24_get_mut()).AICalls) as usize] = key;
    }
    (*RECORD_24_get_mut())
        .AICalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MapFlag_45(mut _a0: bool) {
    (*RECORD_24_get_mut())
        .MapFlagCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MapRender_46() {
    (*RECORD_24_get_mut())
        .MapRenderCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MsgWidth_47(mut width: i32) {
    (*RECORD_24_get_mut())
        .MsgWidthCalls
        .postfix_inc();
    (*RECORD_24_get_mut()).MsgWidth = width;
}
pub unsafe fn CNC_Record_MsgDraw_48(mut _a0: i32) {
    (*RECORD_24_get_mut())
        .MsgDrawCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Blit_8(mut src: i32, mut dst: i32) {
    (*RECORD_24_get_mut())
        .BlitCalls
        .postfix_inc();
    (*RECORD_24_get_mut()).BlitSrc = src;
    (*RECORD_24_get_mut()).BlitDst = dst;
}
pub unsafe fn CNC_Record_MouseDraw_49(mut _a0: i32) {
    (*RECORD_24_get_mut())
        .MouseDrawCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MouseErase_50(mut _a0: i32) {
    (*RECORD_24_get_mut())
        .MouseEraseCalls
        .postfix_inc();
}
pub unsafe fn Set_Logic_Page_18(page: *mut GraphicViewPortClass) -> *mut GraphicBufferClass {
    (unsafe { CNC_Record_SetLogicPage_40((*page).CNC_ID) });
    let mut old: *mut GraphicViewPortClass =
        (*LOGIC_PAGE_32_get_mut());
    (*LOGIC_PAGE_32_get_mut()) = (page);
    return (old as *mut GraphicBufferClass);
}
pub unsafe fn Set_Logic_Page_19(mut page: *mut GraphicViewPortClass) -> *mut GraphicBufferClass {
    if (page).is_null() {
        return std::ptr::null_mut();
    }
    (unsafe { CNC_Record_SetLogicPage_40((*page).CNC_ID) });
    let mut old: *mut GraphicViewPortClass =
        (*LOGIC_PAGE_32_get_mut());
    (*LOGIC_PAGE_32_get_mut()) = page;
    return (old as *mut GraphicBufferClass);
}
impl Keyboard {
pub unsafe fn Check() -> i32 {
        let mut key: i32 = (unsafe { CNC_Peek_Key_38() });
        (unsafe { CNC_Record_KeyCheck_41((key as i32)) });
        return (key);
    }
pub unsafe fn Get() -> i32 {
        let mut key: i32 = (unsafe { CNC_Next_Key_39() });
        (unsafe { CNC_Record_KeyGet_42((key as i32)) });
        return (key);
    }
pub unsafe fn Mouse_X() -> i32 {
        (unsafe { CNC_Record_MouseX_43(10) });
        return (10);
    }
pub unsafe fn Mouse_Y() -> i32 {
        (unsafe { CNC_Record_MouseY_44(20) });
        return (20);
    }
}

impl MouseClass {
pub unsafe fn Draw_Mouse(this: *mut Self, mut page: *mut GraphicBufferClass) {
        (unsafe {
            CNC_Record_MouseDraw_49(if !(page).is_null() {
                (*page).CNC_ID
            } else {
                -1_i32
            })
        });
    }
pub unsafe fn Erase_Mouse(this: *mut Self, mut page: *mut GraphicBufferClass, mut _a1: i32) {
        (unsafe {
            CNC_Record_MouseErase_50(if !(page).is_null() {
                (*page).CNC_ID
            } else {
                -1_i32
            })
        });
    }
}

impl MapClass {
pub unsafe fn Flag_To_Redraw(this: *mut Self, mut complete: bool) {
        (unsafe { CNC_Record_MapFlag_45(complete) });
    }
pub unsafe fn Render(this: *mut Self) {
        (unsafe { CNC_Record_MapRender_46() });
    }
}

pub unsafe fn Lepton_To_Cell_21(mut leptons: i32) -> i32 {
    return (((((leptons) + (128)) as u32) >> (8)) as i32);
}

pub unsafe fn __cpp2rust_init_globals() {
    *Buttons_16_get();
    *ShadowPage_17_get();
    *RECORD_24_get();
    *KEY_QUEUE_25_get();
    *KEY_HEAD_26_get();
    *KEY_TAIL_27_get();
    *INPUT_QUEUE_28_get();
    *INPUT_HEAD_29_get();
    *INPUT_TAIL_30_get();
    *SeenBuff_1_get();
    *HidPage_2_get();
    *HiddenPage_3_get();
    *WWMouse_4_get();
    *Map_5_get();
    *Messages_6_get();
    *MOUSE_31_get();
    *LOGIC_PAGE_32_get();
}

// ---------------------------------------------------------------------------
// What the translation cannot spell: the shipped constructor, the state the
// crate wrapper reads, and the harness knobs for the recorders defined in
// `gscreenstub.cpp`.
// ---------------------------------------------------------------------------

impl GScreenClass {
    /// `GSCREEN.CPP:91-95`: the constructor sets both redraw flags.
    pub unsafe fn construct(this: *mut Self) {
        (*this).IsToUpdate = (true as u32);
        (*this).IsToRedraw = (true as u32);
    }
}

pub unsafe fn cnc_gscreen_flags(this: *const GScreenClass) -> i32 {
    ((((*this).IsToUpdate != 0) as i32) | (((*this).IsToRedraw != 0) as i32) << 1)
}

pub unsafe fn cnc_gscreen_set_seen_width(width: i32) {
    (*SeenBuff_1_get_mut()).Width = width;
    (*SeenBuff_1_get_mut()).Height = 200;
}

pub unsafe fn cnc_gscreen_expect_gadget(
    this: *mut GadgetClass, id: u32, kind: u32,
) {
    (*this).CNC_ID = id;
    (*this).CNC_Kind = kind;
}

pub unsafe fn cnc_gscreen_record_ptr() -> *const CNC_GScreen_Record {
    cnc_gscreen_record_get()
}

pub unsafe fn cnc_gscreen_record_reset() {
    cnc_gscreen_record_reset_fn();
}

pub unsafe fn cnc_gscreen_push_key(key: i32) {
    cnc_gscreen_push_key_fn(key);
}

pub unsafe fn cnc_gscreen_push_input(key: i32) {
    cnc_gscreen_push_input_fn(key);
}
