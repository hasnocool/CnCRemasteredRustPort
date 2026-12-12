use std::ffi::{c_char};
pub type TheaterType = i32;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct NoInitClass {}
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
            CNC_Record_ShadowBlit_11(_src, _dst)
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
        (unsafe { CNC_Record_Clear_9((*this).CNC_ID) });
    }
pub unsafe fn To_Buffer(
        this: *mut Self,
        mut _a0: i32,
        mut _a1: i32,
        mut _a2: i32,
        mut _a3: i32,
        mut dest: *mut GraphicBufferClass,
    ) {
        (unsafe {
            let _page: i32 = (*this).CNC_ID;
            let _dest: i32 = if !(dest).is_null() {
                (*dest).CNC_ID
            } else {
                -1_i32
            };
            CNC_Record_ToBuffer_10(_page, _dest)
        });
    }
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
            CNC_Record_ShadowBlit_11(_src, _dst)
        });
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
pub type anon_4 = u32;
pub const anon_4_BENCH_GSCREEN_RENDER: anon_4 = 1;
pub const anon_4_BENCH_BLIT_DISPLAY: anon_4 = 2;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct KeyboardClass {}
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
        (unsafe { CNC_Record_MsgWidth_55(width) });
    }
pub unsafe fn Draw(this: *mut Self) {
        (unsafe { CNC_Record_MsgDraw_56((*this).Count) });
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SessionClass {
    pub Messages: MessageListClass,
    pub Type: i32,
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
            CNC_Record_AddTail_12(_this_kind, _this_id, _list_kind, _list_id)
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
        (unsafe { CNC_Record_Remove_13(((*this).CNC_ID as i32)) });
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
        (unsafe { CNC_Record_IsList_14(result) });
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
        (unsafe { CNC_Record_DrawAll_15((forced as i32)) });
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            let mut redrew: i32 = (unsafe { (*gadget).Draw_Me((forced as i32)) });
            (unsafe {
                let _kind: i32 = ((*gadget).CNC_Kind as i32);
                let _id: i32 = ((*gadget).CNC_ID as i32);
                let _repaint: i32 = ((*gadget).IsToRepaint as i32);
                CNC_Record_DrawVisit_16(_kind, _id, redrew, _repaint)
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
        let mut key: i32 = (unsafe { CNC_Next_Input_17() });
        (unsafe { CNC_Record_Input_18((key as i32)) });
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
    pub HidClears: i32,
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
    pub HideMouseCalls: i32,
    pub ShowMouseCalls: i32,
    pub ToBufferCalls: i32,
    pub ShadowBlitCalls: i32,
    pub BStartCalls: i32,
    pub BEndCalls: i32,
}

#[repr(C)]
#[derive(Copy, Clone)]
pub struct GScreenClass {
    IsToRedraw: u32,
    IsToUpdate: u32,
    SaveLoadPadding: [u8; 1024],
}
impl GScreenClass {
pub unsafe fn construct_1(this: *mut Self, _a0: *const NoInitClass) {
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).IsToUpdate).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 1024]);
    }
pub unsafe fn One_Time(&mut self) {
        (*Buttons_19_get_mut()) = std::ptr::null_mut();
        (*ShadowPage_20_get_mut()) = {
            let __p: *mut GraphicBufferClass =
                Box::leak(Box::new(std::mem::zeroed()));
            GraphicBufferClass::construct_1(__p, 320, 200);
            __p
        };
        if !(*ShadowPage_20_get_mut()).is_null() {
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*(*ShadowPage_20_get_mut())),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*HidPage_2_get_mut()),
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
        if !(*ShadowPage_20_get_mut()).is_null() {
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*(*ShadowPage_20_get_mut())),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*HidPage_2_get_mut()),
                )
            });
        }
        self.IsToRedraw = (true as u32);
    }
pub unsafe fn Init_Theater(&mut self, _a0: TheaterType) {}
pub unsafe fn Init_IO(&mut self) {
        (*Buttons_19_get_mut()) = std::ptr::null_mut();
    }
pub unsafe fn Flag_To_Redraw(&mut self, complete: bool) {
        self.IsToUpdate = (true as u32);
        if complete {
            self.IsToRedraw = (true as u32);
        }
    }
pub unsafe fn Input(&mut self, key: *mut i32, x: *mut i32, y: *mut i32) {
        (*key) = (unsafe { KeyboardClass::Check() });
        (*x) = (unsafe { KeyboardClass::Mouse_X() });
        (*y) = (unsafe { KeyboardClass::Mouse_Y() });
        if !((*Buttons_19_get_mut()).is_null()) {
            if ((unsafe {
                GadgetClass::Is_List_To_Redraw(
                    &raw mut (*(*Buttons_19_get_mut())),
                )
            }) != 0)
            {
                (unsafe { self.Flag_To_Redraw(false) });
            }
            let oldpage: *mut GraphicBufferClass = (unsafe {
                Set_Logic_Page_21(((&raw mut (*HidPage_2_get_mut())) as *mut GraphicBufferClass) as *mut GraphicViewPortClass)
            });
            (*key) = (unsafe {
                GadgetClass::Input(
                    &raw mut (*(*Buttons_19_get_mut())),
                )
            });
            (unsafe { Set_Logic_Page_22(oldpage as *mut GraphicBufferClass as *mut GraphicViewPortClass) });
        } else {
            if ((*key) != (0)) {
                (*key) = (unsafe { KeyboardClass::Get() });
            }
        }
        (unsafe { self.AI(key, (*x), (*y)) });
    }
pub unsafe fn Add_A_Button(&mut self, mut gadget: *mut GadgetClass) {
        if ((*Buttons_19_get_mut()) == (gadget)) {
            (unsafe { self.Remove_A_Button(gadget) });
        } else {
            (unsafe { GadgetClass::Remove(&raw mut (*gadget)) });
        }
        if !(*Buttons_19_get_mut()).is_null() {
            (unsafe {
                GadgetClass::Add_Tail(
                    &raw mut (*gadget),
                    &mut (*(*Buttons_19_get_mut())),
                )
            });
        } else {
            (*Buttons_19_get_mut()) = (gadget);
        }
    }
pub unsafe fn Remove_A_Button(&mut self, mut gadget: *mut GadgetClass) {
        (*Buttons_19_get_mut()) =
            (unsafe { GadgetClass::Remove(&raw mut (*gadget)) });
    }
pub unsafe fn Render(&mut self) {
        if (self.IsToUpdate != 0) || (self.IsToRedraw != 0) {
            (unsafe { BStart_23((anon_4_BENCH_GSCREEN_RENDER as i32)) });
            let oldpage: *mut GraphicBufferClass = (unsafe {
                Set_Logic_Page_21(((&raw mut (*HidPage_2_get_mut())) as *mut GraphicBufferClass) as *mut GraphicViewPortClass)
            });
            if (self.IsToRedraw != 0) {
                (unsafe { Hide_Mouse_24() });
                (unsafe {
                    GraphicBufferClass::To_Buffer(
                        &raw mut (*SeenPage_3_get_mut()),
                        0,
                        0,
                        320,
                        200,
                        (*ShadowPage_20_get_mut()),
                    )
                });
                (unsafe { Show_Mouse_25() });
            }
            (unsafe {
                let _forced: bool = (self.IsToRedraw != 0);
                self.Draw_It(_forced)
            });
            if !(*Buttons_19_get_mut()).is_null() {
                (unsafe {
                    GadgetClass::Draw_All(
                        &raw mut (*(*Buttons_19_get_mut())),
                        false,
                    )
                });
            }
            if ((unsafe {
                MessageListClass::Num_Messages(
                    &raw const (*Session_8_get_mut()).Messages,
                )
            }) > (0))
            {
                (unsafe {
                    MessageListClass::Set_Width(
                        &raw mut (*Session_8_get_mut())
                            .Messages,
                        ((unsafe {
                            Lepton_To_Cell_26(
                                (*Map_7_get_mut())
                                    .TacLeptonWidth,
                            )
                        }) * (24)),
                    )
                });
            }
            (unsafe {
                MessageListClass::Draw(
                    &raw mut (*Session_8_get_mut()).Messages,
                )
            });
            self.IsToUpdate = (false as u32);
            self.IsToRedraw = (false as u32);
            (unsafe { BEnd_27((anon_4_BENCH_GSCREEN_RENDER as i32)) });
            (unsafe { Set_Logic_Page_22(oldpage as *mut GraphicBufferClass as *mut GraphicViewPortClass) });
        }
    }
pub unsafe fn Blit_Display(&mut self) {
        (unsafe { BStart_23((anon_4_BENCH_BLIT_DISPLAY as i32)) });
        (unsafe {
            Shadow_Blit_28(
                0,
                0,
                320,
                200,
                &mut (*HidPage_2_get_mut()),
                &mut (*SeenPage_3_get_mut()),
                (unsafe {
                    GraphicBufferClass::Get_Buffer(
                        &raw mut (*(*ShadowPage_20_get_mut())),
                    )
                }),
            )
        });
        (unsafe { BEnd_27((anon_4_BENCH_BLIT_DISPLAY as i32)) });
    }
pub unsafe fn AI(&mut self, key: *mut i32, _a1: i32, _a2: i32) {
        (unsafe { cnc_gscreen_rec_ai(((*key) as i32)) });
    }
pub unsafe fn Draw_It(&mut self, forced: bool) {
        (unsafe { cnc_gscreen_rec_draw_it((forced as i32)) });
    }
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
struct Buttons_19_SyncCell<T>(T);
impl<T> std::ops::Deref for Buttons_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Buttons_19_SyncCell<T> {}
unsafe impl<T> Send for Buttons_19_SyncCell<T> {}

unsafe fn __static_init_Buttons_19() -> Buttons_19_SyncCell<*mut GadgetClass> {
    Buttons_19_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static Buttons_19: std::sync::OnceLock<Buttons_19_SyncCell<*mut GadgetClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Buttons_19_get() -> &'static *mut GadgetClass {
    &Buttons_19.get_or_init(|| unsafe { __static_init_Buttons_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Buttons_19_get_mut() -> &'static mut *mut GadgetClass {
    let cell = Buttons_19.get_or_init(|| unsafe { __static_init_Buttons_19() });
    &mut (*(cell as *const Buttons_19_SyncCell<*mut GadgetClass> as *mut Buttons_19_SyncCell<*mut GadgetClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct ShadowPage_20_SyncCell<T>(T);
impl<T> std::ops::Deref for ShadowPage_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for ShadowPage_20_SyncCell<T> {}
unsafe impl<T> Send for ShadowPage_20_SyncCell<T> {}

unsafe fn __static_init_ShadowPage_20() -> ShadowPage_20_SyncCell<*mut GraphicBufferClass> {
    ShadowPage_20_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static ShadowPage_20: std::sync::OnceLock<ShadowPage_20_SyncCell<*mut GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn ShadowPage_20_get() -> &'static *mut GraphicBufferClass {
    &ShadowPage_20.get_or_init(|| unsafe { __static_init_ShadowPage_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn ShadowPage_20_get_mut() -> &'static mut *mut GraphicBufferClass {
    let cell = ShadowPage_20.get_or_init(|| unsafe { __static_init_ShadowPage_20() });
    &mut (*(cell as *const ShadowPage_20_SyncCell<*mut GraphicBufferClass> as *mut ShadowPage_20_SyncCell<*mut GraphicBufferClass>)).0
}

/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RECORD_31_SyncCell<T>(T);
impl<T> std::ops::Deref for RECORD_31_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RECORD_31_SyncCell<T> {}
unsafe impl<T> Send for RECORD_31_SyncCell<T> {}

unsafe fn __static_init_RECORD_31() -> RECORD_31_SyncCell<CNC_GScreen_Record> {
    RECORD_31_SyncCell(unsafe {  <CNC_GScreen_Record>::default()
    })
}

/// The static, initialised exactly once.
pub static RECORD_31: std::sync::OnceLock<RECORD_31_SyncCell<CNC_GScreen_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RECORD_31_get() -> &'static CNC_GScreen_Record {
    &RECORD_31.get_or_init(|| unsafe { __static_init_RECORD_31() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RECORD_31_get_mut() -> &'static mut CNC_GScreen_Record {
    let cell = RECORD_31.get_or_init(|| unsafe { __static_init_RECORD_31() });
    &mut (*(cell as *const RECORD_31_SyncCell<CNC_GScreen_Record> as *mut RECORD_31_SyncCell<CNC_GScreen_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KEY_QUEUE_32_SyncCell<T>(T);
impl<T> std::ops::Deref for KEY_QUEUE_32_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KEY_QUEUE_32_SyncCell<T> {}
unsafe impl<T> Send for KEY_QUEUE_32_SyncCell<T> {}

unsafe fn __static_init_KEY_QUEUE_32() -> KEY_QUEUE_32_SyncCell<[i32; 16]> {
    KEY_QUEUE_32_SyncCell(unsafe {  [0_i32; 16]
    })
}

/// The static, initialised exactly once.
pub static KEY_QUEUE_32: std::sync::OnceLock<KEY_QUEUE_32_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KEY_QUEUE_32_get() -> &'static [i32; 16] {
    &KEY_QUEUE_32.get_or_init(|| unsafe { __static_init_KEY_QUEUE_32() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KEY_QUEUE_32_get_mut() -> &'static mut [i32; 16] {
    let cell = KEY_QUEUE_32.get_or_init(|| unsafe { __static_init_KEY_QUEUE_32() });
    &mut (*(cell as *const KEY_QUEUE_32_SyncCell<[i32; 16]> as *mut KEY_QUEUE_32_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KEY_HEAD_33_SyncCell<T>(T);
impl<T> std::ops::Deref for KEY_HEAD_33_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KEY_HEAD_33_SyncCell<T> {}
unsafe impl<T> Send for KEY_HEAD_33_SyncCell<T> {}

unsafe fn __static_init_KEY_HEAD_33() -> KEY_HEAD_33_SyncCell<i32> {
    KEY_HEAD_33_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static KEY_HEAD_33: std::sync::OnceLock<KEY_HEAD_33_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KEY_HEAD_33_get() -> &'static i32 {
    &KEY_HEAD_33.get_or_init(|| unsafe { __static_init_KEY_HEAD_33() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KEY_HEAD_33_get_mut() -> &'static mut i32 {
    let cell = KEY_HEAD_33.get_or_init(|| unsafe { __static_init_KEY_HEAD_33() });
    &mut (*(cell as *const KEY_HEAD_33_SyncCell<i32> as *mut KEY_HEAD_33_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KEY_TAIL_34_SyncCell<T>(T);
impl<T> std::ops::Deref for KEY_TAIL_34_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KEY_TAIL_34_SyncCell<T> {}
unsafe impl<T> Send for KEY_TAIL_34_SyncCell<T> {}

unsafe fn __static_init_KEY_TAIL_34() -> KEY_TAIL_34_SyncCell<i32> {
    KEY_TAIL_34_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static KEY_TAIL_34: std::sync::OnceLock<KEY_TAIL_34_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KEY_TAIL_34_get() -> &'static i32 {
    &KEY_TAIL_34.get_or_init(|| unsafe { __static_init_KEY_TAIL_34() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KEY_TAIL_34_get_mut() -> &'static mut i32 {
    let cell = KEY_TAIL_34.get_or_init(|| unsafe { __static_init_KEY_TAIL_34() });
    &mut (*(cell as *const KEY_TAIL_34_SyncCell<i32> as *mut KEY_TAIL_34_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INPUT_QUEUE_35_SyncCell<T>(T);
impl<T> std::ops::Deref for INPUT_QUEUE_35_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INPUT_QUEUE_35_SyncCell<T> {}
unsafe impl<T> Send for INPUT_QUEUE_35_SyncCell<T> {}

unsafe fn __static_init_INPUT_QUEUE_35() -> INPUT_QUEUE_35_SyncCell<[i32; 16]> {
    INPUT_QUEUE_35_SyncCell(unsafe {  [0_i32; 16]
    })
}

/// The static, initialised exactly once.
pub static INPUT_QUEUE_35: std::sync::OnceLock<INPUT_QUEUE_35_SyncCell<[i32; 16]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INPUT_QUEUE_35_get() -> &'static [i32; 16] {
    &INPUT_QUEUE_35.get_or_init(|| unsafe { __static_init_INPUT_QUEUE_35() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INPUT_QUEUE_35_get_mut() -> &'static mut [i32; 16] {
    let cell = INPUT_QUEUE_35.get_or_init(|| unsafe { __static_init_INPUT_QUEUE_35() });
    &mut (*(cell as *const INPUT_QUEUE_35_SyncCell<[i32; 16]> as *mut INPUT_QUEUE_35_SyncCell<[i32; 16]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INPUT_HEAD_36_SyncCell<T>(T);
impl<T> std::ops::Deref for INPUT_HEAD_36_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INPUT_HEAD_36_SyncCell<T> {}
unsafe impl<T> Send for INPUT_HEAD_36_SyncCell<T> {}

unsafe fn __static_init_INPUT_HEAD_36() -> INPUT_HEAD_36_SyncCell<i32> {
    INPUT_HEAD_36_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static INPUT_HEAD_36: std::sync::OnceLock<INPUT_HEAD_36_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INPUT_HEAD_36_get() -> &'static i32 {
    &INPUT_HEAD_36.get_or_init(|| unsafe { __static_init_INPUT_HEAD_36() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INPUT_HEAD_36_get_mut() -> &'static mut i32 {
    let cell = INPUT_HEAD_36.get_or_init(|| unsafe { __static_init_INPUT_HEAD_36() });
    &mut (*(cell as *const INPUT_HEAD_36_SyncCell<i32> as *mut INPUT_HEAD_36_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct INPUT_TAIL_37_SyncCell<T>(T);
impl<T> std::ops::Deref for INPUT_TAIL_37_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for INPUT_TAIL_37_SyncCell<T> {}
unsafe impl<T> Send for INPUT_TAIL_37_SyncCell<T> {}

unsafe fn __static_init_INPUT_TAIL_37() -> INPUT_TAIL_37_SyncCell<i32> {
    INPUT_TAIL_37_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static INPUT_TAIL_37: std::sync::OnceLock<INPUT_TAIL_37_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn INPUT_TAIL_37_get() -> &'static i32 {
    &INPUT_TAIL_37.get_or_init(|| unsafe { __static_init_INPUT_TAIL_37() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn INPUT_TAIL_37_get_mut() -> &'static mut i32 {
    let cell = INPUT_TAIL_37.get_or_init(|| unsafe { __static_init_INPUT_TAIL_37() });
    &mut (*(cell as *const INPUT_TAIL_37_SyncCell<i32> as *mut INPUT_TAIL_37_SyncCell<i32>)).0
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
struct SeenPage_3_SyncCell<T>(T);
impl<T> std::ops::Deref for SeenPage_3_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for SeenPage_3_SyncCell<T> {}
unsafe impl<T> Send for SeenPage_3_SyncCell<T> {}

unsafe fn __static_init_SeenPage_3() -> SeenPage_3_SyncCell<GraphicBufferClass> {
    SeenPage_3_SyncCell(unsafe {
        {
            let mut __v: GraphicBufferClass = std::mem::zeroed();

            __v
        }

    })
}

/// The static, initialised exactly once.
pub static SeenPage_3: std::sync::OnceLock<SeenPage_3_SyncCell<GraphicBufferClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_3_get() -> &'static GraphicBufferClass {
    &SeenPage_3.get_or_init(|| unsafe { __static_init_SeenPage_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_3_get_mut() -> &'static mut GraphicBufferClass {
    let cell = SeenPage_3.get_or_init(|| unsafe { __static_init_SeenPage_3() });
    &mut (*(cell as *const SeenPage_3_SyncCell<GraphicBufferClass> as *mut SeenPage_3_SyncCell<GraphicBufferClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_5_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_5_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_5_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_5_SyncCell<T> {}

unsafe fn __static_init_Keyboard_5() -> Keyboard_5_SyncCell<*mut KeyboardClass> {
    Keyboard_5_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static Keyboard_5: std::sync::OnceLock<Keyboard_5_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_5_get() -> &'static *mut KeyboardClass {
    &Keyboard_5.get_or_init(|| unsafe { __static_init_Keyboard_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_5_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_5.get_or_init(|| unsafe { __static_init_Keyboard_5() });
    &mut (*(cell as *const Keyboard_5_SyncCell<*mut KeyboardClass> as *mut Keyboard_5_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WWMouse_6_SyncCell<T>(T);
impl<T> std::ops::Deref for WWMouse_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WWMouse_6_SyncCell<T> {}
unsafe impl<T> Send for WWMouse_6_SyncCell<T> {}

unsafe fn __static_init_WWMouse_6() -> WWMouse_6_SyncCell<*mut MouseClass> {
    WWMouse_6_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static WWMouse_6: std::sync::OnceLock<WWMouse_6_SyncCell<*mut MouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_6_get() -> &'static *mut MouseClass {
    &WWMouse_6.get_or_init(|| unsafe { __static_init_WWMouse_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WWMouse_6_get_mut() -> &'static mut *mut MouseClass {
    let cell = WWMouse_6.get_or_init(|| unsafe { __static_init_WWMouse_6() });
    &mut (*(cell as *const WWMouse_6_SyncCell<*mut MouseClass> as *mut WWMouse_6_SyncCell<*mut MouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Map_7_SyncCell<T>(T);
impl<T> std::ops::Deref for Map_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Map_7_SyncCell<T> {}
unsafe impl<T> Send for Map_7_SyncCell<T> {}

unsafe fn __static_init_Map_7() -> Map_7_SyncCell<MapClass> {
    Map_7_SyncCell(unsafe {  <MapClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Map_7: std::sync::OnceLock<Map_7_SyncCell<MapClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_7_get() -> &'static MapClass {
    &Map_7.get_or_init(|| unsafe { __static_init_Map_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_7_get_mut() -> &'static mut MapClass {
    let cell = Map_7.get_or_init(|| unsafe { __static_init_Map_7() });
    &mut (*(cell as *const Map_7_SyncCell<MapClass> as *mut Map_7_SyncCell<MapClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Session_8_SyncCell<T>(T);
impl<T> std::ops::Deref for Session_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Session_8_SyncCell<T> {}
unsafe impl<T> Send for Session_8_SyncCell<T> {}

unsafe fn __static_init_Session_8() -> Session_8_SyncCell<SessionClass> {
    Session_8_SyncCell(unsafe {  <SessionClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Session_8: std::sync::OnceLock<Session_8_SyncCell<SessionClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Session_8_get() -> &'static SessionClass {
    &Session_8.get_or_init(|| unsafe { __static_init_Session_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Session_8_get_mut() -> &'static mut SessionClass {
    let cell = Session_8.get_or_init(|| unsafe { __static_init_Session_8() });
    &mut (*(cell as *const Session_8_SyncCell<SessionClass> as *mut Session_8_SyncCell<SessionClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KEYBOARD_38_SyncCell<T>(T);
impl<T> std::ops::Deref for KEYBOARD_38_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KEYBOARD_38_SyncCell<T> {}
unsafe impl<T> Send for KEYBOARD_38_SyncCell<T> {}

unsafe fn __static_init_KEYBOARD_38() -> KEYBOARD_38_SyncCell<KeyboardClass> {
    KEYBOARD_38_SyncCell(unsafe {  <KeyboardClass>::default()
    })
}

/// The static, initialised exactly once.
pub static KEYBOARD_38: std::sync::OnceLock<KEYBOARD_38_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KEYBOARD_38_get() -> &'static KeyboardClass {
    &KEYBOARD_38.get_or_init(|| unsafe { __static_init_KEYBOARD_38() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KEYBOARD_38_get_mut() -> &'static mut KeyboardClass {
    let cell = KEYBOARD_38.get_or_init(|| unsafe { __static_init_KEYBOARD_38() });
    &mut (*(cell as *const KEYBOARD_38_SyncCell<KeyboardClass> as *mut KEYBOARD_38_SyncCell<KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MOUSE_39_SyncCell<T>(T);
impl<T> std::ops::Deref for MOUSE_39_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MOUSE_39_SyncCell<T> {}
unsafe impl<T> Send for MOUSE_39_SyncCell<T> {}

unsafe fn __static_init_MOUSE_39() -> MOUSE_39_SyncCell<MouseClass> {
    MOUSE_39_SyncCell(unsafe {  <MouseClass>::default()
    })
}

/// The static, initialised exactly once.
pub static MOUSE_39: std::sync::OnceLock<MOUSE_39_SyncCell<MouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MOUSE_39_get() -> &'static MouseClass {
    &MOUSE_39.get_or_init(|| unsafe { __static_init_MOUSE_39() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MOUSE_39_get_mut() -> &'static mut MouseClass {
    let cell = MOUSE_39.get_or_init(|| unsafe { __static_init_MOUSE_39() });
    &mut (*(cell as *const MOUSE_39_SyncCell<MouseClass> as *mut MOUSE_39_SyncCell<MouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct LOGIC_PAGE_40_SyncCell<T>(T);
impl<T> std::ops::Deref for LOGIC_PAGE_40_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for LOGIC_PAGE_40_SyncCell<T> {}
unsafe impl<T> Send for LOGIC_PAGE_40_SyncCell<T> {}

unsafe fn __static_init_LOGIC_PAGE_40() -> LOGIC_PAGE_40_SyncCell<*mut GraphicViewPortClass> {
    LOGIC_PAGE_40_SyncCell(unsafe {  std::ptr::null_mut()
    })
}

/// The static, initialised exactly once.
pub static LOGIC_PAGE_40: std::sync::OnceLock<LOGIC_PAGE_40_SyncCell<*mut GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn LOGIC_PAGE_40_get() -> &'static *mut GraphicViewPortClass {
    &LOGIC_PAGE_40.get_or_init(|| unsafe { __static_init_LOGIC_PAGE_40() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn LOGIC_PAGE_40_get_mut() -> &'static mut *mut GraphicViewPortClass {
    let cell = LOGIC_PAGE_40.get_or_init(|| unsafe { __static_init_LOGIC_PAGE_40() });
    &mut (*(cell as *const LOGIC_PAGE_40_SyncCell<*mut GraphicViewPortClass> as *mut LOGIC_PAGE_40_SyncCell<*mut GraphicViewPortClass>)).0
}
pub unsafe fn Init_Pages_41() {
    (*SeenBuff_1_get_mut()).Width = 320;
    (*SeenBuff_1_get_mut()).Height = 200;
    (*SeenBuff_1_get_mut()).CNC_ID = 0;
    (*HidPage_2_get_mut()).Width = 320;
    (*HidPage_2_get_mut()).Height = 200;
    (*HidPage_2_get_mut()).CNC_ID = 1;
    (*SeenPage_3_get_mut()).Width = 320;
    (*SeenPage_3_get_mut()).Height = 200;
    (*SeenPage_3_get_mut()).CNC_ID = 2;
    (*Keyboard_5_get_mut()) =
        (&raw mut (*KEYBOARD_38_get_mut())
            as *mut KeyboardClass);
    (*WWMouse_6_get_mut()) =
        (&raw mut (*MOUSE_39_get_mut()) as *mut MouseClass);
    (*LOGIC_PAGE_40_get_mut()) =
        (&raw mut (*SeenBuff_1_get_mut())
            as *mut GraphicViewPortClass);
    (*Map_7_get_mut()).TacLeptonWidth = 24;
    (*Session_8_get_mut())
        .Messages
        .Count = 1;
    (*Session_8_get_mut()).Type = 0;
}
pub unsafe fn cnc_gscreen_record_get() -> *const CNC_GScreen_Record {
    return (&raw mut (*RECORD_31_get_mut())
        as *mut CNC_GScreen_Record)
        .cast_const();
}
pub unsafe fn cnc_gscreen_record_reset_fn() {
    (unsafe { Init_Pages_41() });
    (*RECORD_31_get_mut()) = <CNC_GScreen_Record>::default();
    (*KEY_HEAD_33_get_mut()) = 0;
    (*KEY_TAIL_34_get_mut()) = 0;
    (*INPUT_HEAD_36_get_mut()) = 0;
    (*INPUT_TAIL_37_get_mut()) = 0;
    (*LOGIC_PAGE_40_get_mut()) =
        (&raw mut (*SeenBuff_1_get_mut())
            as *mut GraphicViewPortClass);
}
pub unsafe fn cnc_gscreen_push_key_fn(mut key: i32) {
    (*KEY_QUEUE_32_get_mut())
        [((*KEY_TAIL_34_get_mut()) % (16)) as usize] = key;
    (*KEY_TAIL_34_get_mut()).postfix_inc();
}
pub unsafe fn cnc_gscreen_push_input_fn(mut key: i32) {
    (*INPUT_QUEUE_35_get_mut())
        [((*INPUT_TAIL_37_get_mut()) % (16)) as usize] = key;
    (*INPUT_TAIL_37_get_mut()).postfix_inc();
}
pub unsafe fn CNC_Peek_Key_46() -> i32 {
    if ((*KEY_HEAD_33_get_mut())
        == (*KEY_TAIL_34_get_mut()))
    {
        return (0);
    }
    return ((*KEY_QUEUE_32_get_mut())
        [((*KEY_HEAD_33_get_mut()) % (16)) as usize]);
}
pub unsafe fn CNC_Next_Key_47() -> i32 {
    if ((*KEY_HEAD_33_get_mut())
        == (*KEY_TAIL_34_get_mut()))
    {
        return (0);
    }
    let mut key: i32 = (*KEY_QUEUE_32_get_mut())
        [((*KEY_HEAD_33_get_mut()) % (16)) as usize];
    (*KEY_HEAD_33_get_mut()).postfix_inc();
    return (key);
}
pub unsafe fn CNC_Next_Input_17() -> i32 {
    if ((*INPUT_HEAD_36_get_mut())
        == (*INPUT_TAIL_37_get_mut()))
    {
        return (0);
    }
    let mut key: i32 = (*INPUT_QUEUE_35_get_mut())
        [((*INPUT_HEAD_36_get_mut()) % (16)) as usize];
    (*INPUT_HEAD_36_get_mut()).postfix_inc();
    return (key);
}
pub unsafe fn CNC_Record_NewShadow_0(mut w: i32, mut h: i32) {
    (*RECORD_31_get_mut())
        .NewShadowCalls
        .postfix_inc();
    (*RECORD_31_get_mut()).ShadowW = w;
    (*RECORD_31_get_mut()).ShadowH = h;
}
pub unsafe fn CNC_Record_Clear_9(mut page: i32) {
    if ((page) == (1)) {
        (*RECORD_31_get_mut())
            .HidClears
            .postfix_inc();
    } else {
        (*RECORD_31_get_mut())
            .ShadowClears
            .postfix_inc();
    }
}
pub unsafe fn CNC_Record_SetLogicPage_48(mut page: i32) {
    if (((*RECORD_31_get_mut()).SetLogicCalls) < (8)) {
        (*RECORD_31_get_mut()).SetLogicPages
            [((*RECORD_31_get_mut()).SetLogicCalls)
                as usize] = page;
    }
    (*RECORD_31_get_mut())
        .SetLogicCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_AddTail_12(
    mut this_kind: i32,
    mut this_id: i32,
    mut list_kind: i32,
    mut list_id: i32,
) {
    if (((*RECORD_31_get_mut()).AddTailCalls) < (8)) {
        (*RECORD_31_get_mut()).AddTailThisID
            [((*RECORD_31_get_mut()).AddTailCalls) as usize] =
            this_id;
        (*RECORD_31_get_mut()).AddTailListID
            [((*RECORD_31_get_mut()).AddTailCalls) as usize] =
            list_id;
    }
    (*RECORD_31_get_mut())
        .AddTailCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Remove_13(mut page: i32) {
    if (((*RECORD_31_get_mut()).RemoveCalls) < (8)) {
        (*RECORD_31_get_mut()).RemoveID
            [((*RECORD_31_get_mut()).RemoveCalls) as usize] =
            page;
    }
    (*RECORD_31_get_mut())
        .RemoveCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DrawAll_15(mut forced: i32) {
    if (((*RECORD_31_get_mut()).DrawAllCalls) < (8)) {
        (*RECORD_31_get_mut()).DrawAllForced
            [((*RECORD_31_get_mut()).DrawAllCalls) as usize] =
            forced;
    }
    (*RECORD_31_get_mut())
        .DrawAllCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DrawVisit_16(mut _a0: i32, mut _a1: i32, mut _a2: i32, mut _a3: i32) {
    (*RECORD_31_get_mut())
        .VisitCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Input_18(mut key: i32) {
    if (((*RECORD_31_get_mut()).InputCalls) < (8)) {
        (*RECORD_31_get_mut()).InputKeys
            [((*RECORD_31_get_mut()).InputCalls) as usize] =
            key;
    }
    (*RECORD_31_get_mut())
        .InputCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_IsList_14(mut result: i32) {
    if (((*RECORD_31_get_mut()).IsListCalls) < (8)) {
        (*RECORD_31_get_mut()).IsListResult
            [((*RECORD_31_get_mut()).IsListCalls) as usize] =
            result;
    }
    (*RECORD_31_get_mut())
        .IsListCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_KeyCheck_49(mut key: i32) {
    if (((*RECORD_31_get_mut()).KeyCheckCalls) < (8)) {
        (*RECORD_31_get_mut()).KeyCheckResult
            [((*RECORD_31_get_mut()).KeyCheckCalls)
                as usize] = key;
    }
    (*RECORD_31_get_mut())
        .KeyCheckCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_KeyGet_50(mut key: i32) {
    if (((*RECORD_31_get_mut()).KeyGetCalls) < (8)) {
        (*RECORD_31_get_mut()).KeyGetResult
            [((*RECORD_31_get_mut()).KeyGetCalls) as usize] =
            key;
    }
    (*RECORD_31_get_mut())
        .KeyGetCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MouseX_51(mut _a0: i32) {
    (*RECORD_31_get_mut())
        .MouseXCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MouseY_52(mut _a0: i32) {
    (*RECORD_31_get_mut())
        .MouseYCalls
        .postfix_inc();
}
pub unsafe fn cnc_gscreen_rec_draw_it(mut forced: i32) {
    if (((*RECORD_31_get_mut()).DrawItCalls) < (8)) {
        (*RECORD_31_get_mut()).DrawItForced
            [((*RECORD_31_get_mut()).DrawItCalls) as usize] =
            forced;
    }
    (*RECORD_31_get_mut())
        .DrawItCalls
        .postfix_inc();
}
pub unsafe fn cnc_gscreen_rec_ai(mut key: i32) {
    if (((*RECORD_31_get_mut()).AICalls) < (8)) {
        (*RECORD_31_get_mut()).AIKeys
            [((*RECORD_31_get_mut()).AICalls) as usize] = key;
    }
    (*RECORD_31_get_mut())
        .AICalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MapFlag_53(mut _a0: bool) {
    (*RECORD_31_get_mut())
        .MapFlagCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MapRender_54() {
    (*RECORD_31_get_mut())
        .MapRenderCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MsgWidth_55(mut width: i32) {
    (*RECORD_31_get_mut())
        .MsgWidthCalls
        .postfix_inc();
    (*RECORD_31_get_mut()).MsgWidth = width;
}
pub unsafe fn CNC_Record_MsgDraw_56(mut _a0: i32) {
    (*RECORD_31_get_mut())
        .MsgDrawCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_HideMouse_57() {
    (*RECORD_31_get_mut())
        .HideMouseCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_ShowMouse_58() {
    (*RECORD_31_get_mut())
        .ShowMouseCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_ToBuffer_10(mut page: i32, mut dest: i32) {
    (*RECORD_31_get_mut())
        .ToBufferCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_ShadowBlit_11(mut src: i32, mut dst: i32) {
    (*RECORD_31_get_mut())
        .ShadowBlitCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_BStart_59(mut _a0: i32) {
    (*RECORD_31_get_mut())
        .BStartCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_BEnd_60(mut _a0: i32) {
    (*RECORD_31_get_mut())
        .BEndCalls
        .postfix_inc();
}
pub unsafe fn Set_Logic_Page_21(page: *mut GraphicViewPortClass) -> *mut GraphicBufferClass {
    (unsafe { CNC_Record_SetLogicPage_48((*page).CNC_ID) });
    let mut old: *mut GraphicViewPortClass =
        (*LOGIC_PAGE_40_get_mut());
    (*LOGIC_PAGE_40_get_mut()) = (page);
    return (old as *mut GraphicBufferClass);
}
pub unsafe fn Set_Logic_Page_22(mut page: *mut GraphicViewPortClass) -> *mut GraphicBufferClass {
    if (page).is_null() {
        return std::ptr::null_mut();
    }
    (unsafe { CNC_Record_SetLogicPage_48((*page).CNC_ID) });
    let mut old: *mut GraphicViewPortClass =
        (*LOGIC_PAGE_40_get_mut());
    (*LOGIC_PAGE_40_get_mut()) = page;
    return (old as *mut GraphicBufferClass);
}
pub unsafe fn Shadow_Blit_28(
    mut _a0: i32,
    mut _a1: i32,
    mut _a2: i32,
    mut _a3: i32,
    source: *mut GraphicBufferClass,
    dest: *mut GraphicBufferClass,
    mut _a6: *mut c_char,
) {
    (unsafe {
        let _src: i32 = (*source).CNC_ID;
        let _dst: i32 = (*dest).CNC_ID;
        CNC_Record_ShadowBlit_11(_src, _dst)
    });
}
pub unsafe fn BStart_23(mut id: i32) {
    (unsafe { CNC_Record_BStart_59(id) });
}
pub unsafe fn BEnd_27(mut id: i32) {
    (unsafe { CNC_Record_BEnd_60(id) });
}
pub unsafe fn Hide_Mouse_24() {
    (unsafe { CNC_Record_HideMouse_57() });
}
pub unsafe fn Show_Mouse_25() {
    (unsafe { CNC_Record_ShowMouse_58() });
}
impl KeyboardClass {
pub unsafe fn Check() -> i32 {
        let mut key: i32 = (unsafe { CNC_Peek_Key_46() });
        (unsafe { CNC_Record_KeyCheck_49((key as i32)) });
        return (key);
    }
pub unsafe fn Get() -> i32 {
        let mut key: i32 = (unsafe { CNC_Next_Key_47() });
        (unsafe { CNC_Record_KeyGet_50((key as i32)) });
        return (key);
    }
pub unsafe fn Mouse_X() -> i32 {
        (unsafe { CNC_Record_MouseX_51(10) });
        return (10);
    }
pub unsafe fn Mouse_Y() -> i32 {
        (unsafe { CNC_Record_MouseY_52(20) });
        return (20);
    }
}

impl MouseClass {
pub unsafe fn Draw_Mouse(this: *mut Self, mut page: *mut GraphicBufferClass) {}
pub unsafe fn Erase_Mouse(this: *mut Self, mut page: *mut GraphicBufferClass, mut _a1: i32) {}
}

impl MapClass {
pub unsafe fn Flag_To_Redraw(this: *mut Self, mut complete: bool) {
        (unsafe { CNC_Record_MapFlag_53(complete) });
    }
pub unsafe fn Render(this: *mut Self) {
        (unsafe { CNC_Record_MapRender_54() });
    }
}

pub unsafe fn Lepton_To_Cell_26(mut leptons: i32) -> i32 {
    return (((((leptons) + (128)) as u32) >> (8)) as i32);
}

pub unsafe fn __cpp2rust_init_globals() {
    *Buttons_19_get();
    *ShadowPage_20_get();
    *RECORD_31_get();
    *KEY_QUEUE_32_get();
    *KEY_HEAD_33_get();
    *KEY_TAIL_34_get();
    *INPUT_QUEUE_35_get();
    *INPUT_HEAD_36_get();
    *INPUT_TAIL_37_get();
    *SeenBuff_1_get();
    *HidPage_2_get();
    *SeenPage_3_get();
    *Keyboard_5_get();
    *WWMouse_6_get();
    *Map_7_get();
    *Session_8_get();
    *KEYBOARD_38_get();
    *MOUSE_39_get();
    *LOGIC_PAGE_40_get();
}

// ---------------------------------------------------------------------------
// What the translation cannot spell: the shipped constructor, the state the
// crate wrapper reads, and the harness knobs for the recorders defined in
// `gscreenstub.cpp`.
// ---------------------------------------------------------------------------

impl GScreenClass {
    /// `GSCREEN.CPP`: the constructor sets both redraw flags.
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
