extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub type TheaterType = i32;
pub const TheaterType_THEATER_NONE: TheaterType = -1;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct NoInitClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct CellClass {}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct VectorClass_CellClass_ {}
impl DefaultConstructibleUnsafe for VectorClass_CellClass_ {
    unsafe fn default_constructor(this: *mut Self) {}
}
impl Default for VectorClass_CellClass_ {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: VectorClass_CellClass_ = <VectorClass_CellClass_>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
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
}
#[repr(C)]
#[derive(Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, TriviallyCopyableUnsafe)]
pub struct GraphicBufferClass {
    pub Buffer: [libc::c_char; 8],
}
impl GraphicBufferClass {
    pub unsafe fn construct_1(this: *mut Self, mut w: i32, mut h: i32) {
        (&raw mut (*this).Buffer).write([(0 as libc::c_char); 8]);
        (*this).Width = w;
        (*this).Height = h;
        (*this).Buffer[(0) as usize] = (0 as libc::c_char);
        (*this).CNC_ID = 3;
        (unsafe { CNC_Record_NewShadow_0(w, h) });
    }
    pub unsafe fn Get_Buffer(this: *mut Self) -> *mut libc::c_char {
        return (*this).Buffer.as_mut_ptr();
    }
}
impl DefaultConstructibleUnsafe for GraphicBufferClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).Buffer).write([(0 as libc::c_char); 8]);
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).Buffer[(0) as usize] = (0 as libc::c_char);
        (*this).CNC_ID = 3;
    }
}
impl Default for GraphicBufferClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct Keyboard {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct MouseClass {}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct MapClass {
    pub TacLeptonWidth: i32,
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
pub struct MessageListClass {
    pub Count: i32,
}
impl MessageListClass {
    pub unsafe fn Num_Messages(this: *const Self) -> i32 {
        return (*this).Count;
    }
}
pub type GadgetClass_FlagEnum = u32;
pub const GadgetClass_FlagEnum_LEFTPRESS: GadgetClass_FlagEnum = 1;
pub const GadgetClass_FlagEnum_LEFTRELEASE: GadgetClass_FlagEnum = 4;
pub const GadgetClass_FlagEnum_RIGHTPRESS: GadgetClass_FlagEnum = 16;
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    DestructibleUnsafe,
    MemberwiseUnsafe,
    CopyConstructibleUnsafe,
    MoveConstructibleUnsafe,
    SwappableUnsafe,
)]
#[memberwise(copy_assign, move_assign)]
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
}
impl DefaultConstructibleUnsafe for GadgetClass {
    unsafe fn default_constructor(this: *mut Self) {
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
        (*this).X = 0;
        (*this).Y = 0;
        (*this).Width = 0;
        (*this).Height = 0;
        (*this).Flags = 0_u32;
        (*this).IsToRepaint = (false as u32);
        (*this).IsSticky = (false as u32);
        (*this).IsDisabled = (false as u32);
        (*this).Next = std::ptr::null_mut();
        (*this).Prev = std::ptr::null_mut();
        (*this).CNC_Kind = 0_u32;
        (*this).CNC_ID = 0_u32;
    }
}
impl Default for GadgetClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GadgetClass = <GadgetClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(
    Copy,
    Clone,
    VaArg,
    FnPtrArg,
    ZeroInitializationUnsafe,
    TriviallyDefaultConstructibleUnsafe,
    TriviallyCopyableUnsafe,
    Default,
)]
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
impl GraphicBufferClass {}
impl GraphicBufferClass {
    pub unsafe fn Clear(this: *mut Self) {
        (unsafe { CNC_Record_Clear_7((*this).CNC_ID) });
    }
}
impl GraphicViewPortClass {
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
impl GadgetClass {}
impl GadgetClass {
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
}
impl GadgetClass {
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
}
impl GadgetClass {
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
}
impl GadgetClass {
    pub unsafe fn Flag_List_To_Redraw(this: *mut Self) {
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            (*gadget).IsToRepaint = (true as u32);
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
}
impl GadgetClass {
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
}
impl GadgetClass {
    unsafe fn Draw_Me(&mut self, forced: i32) -> i32 {
        if (forced != 0) || (self.IsToRepaint != 0) {
            self.IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
}
impl GadgetClass {
    pub unsafe fn Input(this: *mut Self) -> i32 {
        let mut key: i32 = (unsafe { CNC_Next_Input_14() });
        (unsafe { CNC_Record_Input_15((key as i32)) });
        return (key);
    }
}
#[repr(C)]
#[derive(
    Copy, Clone, VaArg, FnPtrArg, ZeroInitializationUnsafe, DestructibleUnsafe, CopyableUnsafe,
)]
pub struct GScreenClass {
    IsToRedraw: u32,
    IsToUpdate: u32,
    SaveLoadPadding: [u8; 1024],
}
impl DefaultConstructibleUnsafe for GScreenClass {
    unsafe fn default_constructor(this: *mut Self) {
        (&raw mut (*this).IsToRedraw).write(0_u32);
        (&raw mut (*this).IsToUpdate).write(0_u32);
        (&raw mut (*this).SaveLoadPadding).write([0_u8; 1024]);
        (*this).IsToUpdate = (true as u32);
        (*this).IsToRedraw = (true as u32);
    }
}
impl Default for GScreenClass {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: GScreenClass = <GScreenClass>::zero_init();
                DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
                __v
            }
        }
    }
}
pub static mut Buttons_16: std::cell::LazyCell<*mut GadgetClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut ShadowPage_17: std::cell::LazyCell<*mut GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
impl GScreenClass {
    unsafe fn One_Time(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)) = std::ptr::null_mut();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowPage_17)) = {
            let __p: *mut GraphicBufferClass =
                Box::leak(Box::new(<GraphicBufferClass>::zero_init()));
            GraphicBufferClass::construct_2(__p, 320, 200);
            __p
        };
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowPage_17)).is_null() {
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowPage_17))),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_3)),
                )
            });
        }
    }
}
impl GScreenClass {
    unsafe fn Init(&mut self, theater: TheaterType) {
        (unsafe { self.Init_Clear() });
        (unsafe { self.Init_IO() });
        (unsafe { self.Init_Theater(theater) });
    }
}
impl GScreenClass {
    unsafe fn Init_Clear(&mut self) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowPage_17)).is_null() {
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowPage_17))),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_3)),
                )
            });
        }
        self.IsToRedraw = (true as u32);
    }
}
impl GScreenClass {
    unsafe fn Init_Theater(&mut self, _a0: TheaterType) {}
}
impl GScreenClass {
    unsafe fn Init_IO(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)) = std::ptr::null_mut();
    }
}
impl GScreenClass {
    unsafe fn Flag_To_Redraw(&mut self, complete: bool) {
        self.IsToUpdate = (true as u32);
        if complete {
            self.IsToRedraw = (true as u32);
        }
    }
}
impl GScreenClass {
    unsafe fn Input(&mut self, key: *mut i32, x: *mut i32, y: *mut i32) {
        (*key) = (unsafe { Keyboard::Check() });
        (*x) = (unsafe { Keyboard::Mouse_X() });
        (*y) = (unsafe { Keyboard::Mouse_Y() });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)).is_null() {
            if ((unsafe {
                GadgetClass::Is_List_To_Redraw(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16))),
                )
            }) != 0)
            {
                (unsafe { self.Flag_To_Redraw(false) });
            }
            let oldpage: *mut GraphicViewPortClass = (unsafe {
                Set_Logic_Page_18(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2)))
            });
            (*key) = (unsafe {
                GadgetClass::Input(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16))),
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
}
impl GScreenClass {
    unsafe fn Add_A_Button(&mut self, gadget: *mut GadgetClass) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)) == (gadget)) {
            (unsafe { self.Remove_A_Button(gadget) });
        } else {
            (unsafe { GadgetClass::Remove(&raw mut (*gadget)) });
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)).is_null() {
            (unsafe {
                GadgetClass::Add_Tail(
                    &raw mut (*gadget),
                    &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16))),
                )
            });
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)) = (gadget);
        }
    }
}
impl GScreenClass {
    unsafe fn Remove_A_Button(&mut self, gadget: *mut GadgetClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)) =
            (unsafe { GadgetClass::Remove(&raw mut (*gadget)) });
    }
}
impl GScreenClass {
    unsafe fn Render(&mut self) {
        if (self.IsToUpdate != 0) || (self.IsToRedraw != 0) {
            let oldpage: *mut GraphicViewPortClass = (unsafe {
                Set_Logic_Page_18(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2)))
            });
            (unsafe {
                let _forced: bool = (self.IsToRedraw != 0);
                self.Draw_It(_forced)
            });
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)).is_null() {
                (unsafe {
                    GadgetClass::Draw_All(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16))),
                        false,
                    )
                });
            }
            if ((unsafe {
                MessageListClass::Num_Messages(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_6)),
                )
            }) > (0))
            {
                (unsafe {
                    MessageListClass::Set_Width(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_6)),
                        ((unsafe {
                            Lepton_To_Cell_21(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5))
                                    .TacLeptonWidth,
                            )
                        }) * (24)),
                    )
                });
            }
            (unsafe {
                MessageListClass::Draw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_6)),
                )
            });
            self.IsToUpdate = (false as u32);
            self.IsToRedraw = (false as u32);
            (unsafe { Set_Logic_Page_19(oldpage) });
        }
    }
}
impl GScreenClass {
    pub unsafe fn Blit_Display() {
        if ((unsafe {
            GraphicViewPortClass::Get_Width(
                &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)),
            )
        }) != (320))
        {
            (unsafe {
                MouseClass::Draw_Mouse(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_4))),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2))
                        as *mut GraphicBufferClass),
                )
            });
            (unsafe {
                let _arg5: i32 = (unsafe {
                    GraphicViewPortClass::Get_Width(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2)),
                    )
                });
                let _arg6: i32 = (unsafe {
                    GraphicViewPortClass::Get_Height(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2)),
                    )
                });
                GraphicViewPortClass::Blit(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2)),
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)),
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
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_4))),
                    (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2))
                        as *mut GraphicBufferClass),
                    0,
                )
            });
        } else {
        }
    }
}
pub static mut RECORD_24: std::cell::LazyCell<CNC_GScreen_Record> =
    std::cell::LazyCell::new(|| unsafe { <CNC_GScreen_Record>::default() });
pub static mut KEY_QUEUE_25: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut KEY_HEAD_26: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut KEY_TAIL_27: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut INPUT_QUEUE_28: std::cell::LazyCell<[i32; 16]> =
    std::cell::LazyCell::new(|| unsafe { [0_i32; 16] });
pub static mut INPUT_HEAD_29: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut INPUT_TAIL_30: std::cell::LazyCell<i32> =
    std::cell::LazyCell::new(|| unsafe { 0_i32 });
pub static mut SeenBuff_1: std::cell::LazyCell<GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { <GraphicViewPortClass>::default() });
pub static mut HidPage_2: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut HiddenPage_3: std::cell::LazyCell<GraphicBufferClass> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let mut __v: GraphicBufferClass = <GraphicBufferClass>::zero_init();
            DefaultConstructibleUnsafe::default_constructor(&raw mut __v);
            __v
        }
    });
pub static mut WWMouse_4: std::cell::LazyCell<*mut MouseClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub static mut Map_5: std::cell::LazyCell<MapClass> =
    std::cell::LazyCell::new(|| unsafe { <MapClass>::default() });
pub static mut Messages_6: std::cell::LazyCell<MessageListClass> =
    std::cell::LazyCell::new(|| unsafe { <MessageListClass>::default() });
pub static mut MOUSE_31: std::cell::LazyCell<MouseClass> =
    std::cell::LazyCell::new(|| unsafe { <MouseClass>::default() });
pub static mut LOGIC_PAGE_32: std::cell::LazyCell<*mut GraphicViewPortClass> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
pub unsafe fn Init_Pages_33() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)).Width = 320;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)).Height = 200;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1)).CNC_ID = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2)).Width = 320;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2)).Height = 200;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2)).CNC_ID = 1;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_3)).Width = 320;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_3)).Height = 200;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_3)).CNC_ID = 2;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut WWMouse_4)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut MOUSE_31)) as *mut MouseClass);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LOGIC_PAGE_32)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
            as *mut GraphicViewPortClass);
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5)).TacLeptonWidth = 24;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_6)).Count = 1;
}
pub unsafe fn CNC_GScreen_Record_Get_34() -> *const CNC_GScreen_Record {
    return (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        as *mut CNC_GScreen_Record)
        .cast_const();
}
pub unsafe fn CNC_GScreen_Record_Reset_35() {
    (unsafe { Init_Pages_33() });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)) = <CNC_GScreen_Record>::default();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KEY_HEAD_26)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KEY_TAIL_27)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_HEAD_29)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_TAIL_30)) = 0;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LOGIC_PAGE_32)) =
        (&raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut SeenBuff_1))
            as *mut GraphicViewPortClass);
}
pub unsafe fn CNC_GScreen_Push_Key_36(mut key: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KEY_QUEUE_25))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut KEY_TAIL_27)) % (16)) as usize] = key;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KEY_TAIL_27)).postfix_inc();
}
pub unsafe fn CNC_GScreen_Push_Input_37(mut key: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_QUEUE_28))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_TAIL_30)) % (16)) as usize] = key;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_TAIL_30)).postfix_inc();
}
pub unsafe fn CNC_Peek_Key_38() -> i32 {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut KEY_HEAD_26))
        == (*std::cell::LazyCell::force_mut(&mut *&raw mut KEY_TAIL_27)))
    {
        return (0);
    }
    return ((*std::cell::LazyCell::force_mut(&mut *&raw mut KEY_QUEUE_25))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut KEY_HEAD_26)) % (16)) as usize]);
}
pub unsafe fn CNC_Next_Key_39() -> i32 {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut KEY_HEAD_26))
        == (*std::cell::LazyCell::force_mut(&mut *&raw mut KEY_TAIL_27)))
    {
        return (0);
    }
    let mut key: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut KEY_QUEUE_25))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut KEY_HEAD_26)) % (16)) as usize];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut KEY_HEAD_26)).postfix_inc();
    return (key);
}
pub unsafe fn CNC_Next_Input_14() -> i32 {
    if ((*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_HEAD_29))
        == (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_TAIL_30)))
    {
        return (0);
    }
    let mut key: i32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_QUEUE_28))
        [((*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_HEAD_29)) % (16)) as usize];
    (*std::cell::LazyCell::force_mut(&mut *&raw mut INPUT_HEAD_29)).postfix_inc();
    return (key);
}
pub unsafe fn CNC_Record_NewShadow_0(mut w: i32, mut h: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .NewShadowCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).ShadowW = w;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).ShadowH = h;
}
pub unsafe fn CNC_Record_Clear_7(mut page: i32) {
    if ((page) == (2)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
            .HiddenClears
            .postfix_inc();
    } else {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
            .ShadowClears
            .postfix_inc();
    }
}
pub unsafe fn CNC_Record_SetLogicPage_40(mut page: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).SetLogicCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).SetLogicPages
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).SetLogicCalls)
                as usize] = page;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .SetLogicCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_AddTail_9(
    mut this_kind: i32,
    mut this_id: i32,
    mut list_kind: i32,
    mut list_id: i32,
) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).AddTailCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).AddTailThisID
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).AddTailCalls) as usize] =
            this_id;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).AddTailListID
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).AddTailCalls) as usize] =
            list_id;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .AddTailCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Remove_10(mut page: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).RemoveCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).RemoveID
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).RemoveCalls) as usize] =
            page;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .RemoveCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DrawAll_12(mut forced: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).DrawAllCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).DrawAllForced
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).DrawAllCalls) as usize] =
            forced;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .DrawAllCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DrawVisit_13(mut _a0: i32, mut _a1: i32, mut _a2: i32, mut _a3: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .VisitCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Input_15(mut key: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).InputCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).InputKeys
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).InputCalls) as usize] =
            key;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .InputCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_IsList_11(mut result: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).IsListCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).IsListResult
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).IsListCalls) as usize] =
            result;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .IsListCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_KeyCheck_41(mut key: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).KeyCheckCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).KeyCheckResult
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).KeyCheckCalls)
                as usize] = key;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .KeyCheckCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_KeyGet_42(mut key: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).KeyGetCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).KeyGetResult
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).KeyGetCalls) as usize] =
            key;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .KeyGetCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MouseX_43(mut _a0: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .MouseXCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MouseY_44(mut _a0: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .MouseYCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_DrawIt_22(mut forced: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).DrawItCalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).DrawItForced
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).DrawItCalls) as usize] =
            forced;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .DrawItCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_AI_20(mut key: i32) {
    if (((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).AICalls) < (8)) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).AIKeys
            [((*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).AICalls) as usize] = key;
    }
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .AICalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MapFlag_45(mut _a0: bool) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .MapFlagCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MapRender_46() {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .MapRenderCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MsgWidth_47(mut width: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .MsgWidthCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).MsgWidth = width;
}
pub unsafe fn CNC_Record_MsgDraw_48(mut _a0: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .MsgDrawCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Blit_8(mut src: i32, mut dst: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .BlitCalls
        .postfix_inc();
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).BlitSrc = src;
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24)).BlitDst = dst;
}
pub unsafe fn CNC_Record_MouseDraw_49(mut _a0: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .MouseDrawCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_MouseErase_50(mut _a0: i32) {
    (*std::cell::LazyCell::force_mut(&mut *&raw mut RECORD_24))
        .MouseEraseCalls
        .postfix_inc();
}
pub unsafe fn Set_Logic_Page_18(page: *mut GraphicViewPortClass) -> *mut GraphicBufferClass {
    (unsafe { CNC_Record_SetLogicPage_40((*page).CNC_ID) });
    let mut old: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LOGIC_PAGE_32));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LOGIC_PAGE_32)) = (page);
    return (old as *mut GraphicBufferClass);
}
pub unsafe fn Set_Logic_Page_19(mut page: *mut GraphicViewPortClass) -> *mut GraphicBufferClass {
    if (page).is_null() {
        return std::ptr::null_mut();
    }
    (unsafe { CNC_Record_SetLogicPage_40((*page).CNC_ID) });
    let mut old: *mut GraphicViewPortClass =
        (*std::cell::LazyCell::force_mut(&mut *&raw mut LOGIC_PAGE_32));
    (*std::cell::LazyCell::force_mut(&mut *&raw mut LOGIC_PAGE_32)) = page;
    return (old as *mut GraphicBufferClass);
}
impl Keyboard {
    pub unsafe fn Check() -> i32 {
        let mut key: i32 = (unsafe { CNC_Peek_Key_38() });
        (unsafe { CNC_Record_KeyCheck_41((key as i32)) });
        return (key);
    }
}
impl Keyboard {
    pub unsafe fn Get() -> i32 {
        let mut key: i32 = (unsafe { CNC_Next_Key_39() });
        (unsafe { CNC_Record_KeyGet_42((key as i32)) });
        return (key);
    }
}
impl Keyboard {
    pub unsafe fn Mouse_X() -> i32 {
        (unsafe { CNC_Record_MouseX_43(10) });
        return (10);
    }
}
impl Keyboard {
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
}
impl MouseClass {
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
}
impl MapClass {
    pub unsafe fn Render(this: *mut Self) {
        (unsafe { CNC_Record_MapRender_46() });
    }
}
pub unsafe fn Lepton_To_Cell_21(mut leptons: i32) -> i32 {
    return (((((leptons) + (128)) as u32) >> (8)) as i32);
}
impl MessageListClass {
    pub unsafe fn Set_Width(this: *mut Self, mut width: i32) {
        (unsafe { CNC_Record_MsgWidth_47(width) });
    }
}
impl MessageListClass {
    pub unsafe fn Draw(this: *mut Self) {
        (unsafe { CNC_Record_MsgDraw_48((*this).Count) });
    }
}
unsafe impl VectorClass_CellClass_ for GScreenClass {
    unsafe fn One_Time(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)) = std::ptr::null_mut();
        (*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowPage_17)) = {
            let __p: *mut GraphicBufferClass =
                Box::leak(Box::new(<GraphicBufferClass>::zero_init()));
            GraphicBufferClass::construct_2(__p, 320, 200);
            __p
        };
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowPage_17)).is_null() {
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowPage_17))),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_3)),
                )
            });
        }
    }
    unsafe fn Init(&mut self, theater: TheaterType) {
        (unsafe { self.Init_Clear() });
        (unsafe { self.Init_IO() });
        (unsafe { self.Init_Theater(theater) });
    }
    unsafe fn Init_Clear(&mut self) {
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowPage_17)).is_null() {
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowPage_17))),
                )
            });
            (unsafe {
                GraphicBufferClass::Clear(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HiddenPage_3)),
                )
            });
        }
        self.IsToRedraw = (true as u32);
    }
    unsafe fn Init_IO(&mut self) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)) = std::ptr::null_mut();
    }
    unsafe fn Init_Theater(&mut self, _a0: TheaterType) {}
    unsafe fn Input(&mut self, key: *mut i32, x: *mut i32, y: *mut i32) {
        (*key) = (unsafe { Keyboard::Check() });
        (*x) = (unsafe { Keyboard::Mouse_X() });
        (*y) = (unsafe { Keyboard::Mouse_Y() });
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)).is_null() {
            if ((unsafe {
                GadgetClass::Is_List_To_Redraw(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16))),
                )
            }) != 0)
            {
                (unsafe { self.Flag_To_Redraw(false) });
            }
            let oldpage: *mut GraphicViewPortClass = (unsafe {
                Set_Logic_Page_18(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2)))
            });
            (*key) = (unsafe {
                GadgetClass::Input(
                    &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16))),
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
    unsafe fn AI(&mut self, key: *mut i32, _a1: i32, _a2: i32) {
        (unsafe { CNC_Record_AI_20(((*key) as i32)) });
    }
    unsafe fn Add_A_Button(&mut self, gadget: *mut GadgetClass) {
        if ((*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)) == (gadget)) {
            (unsafe { self.Remove_A_Button(gadget) });
        } else {
            (unsafe { GadgetClass::Remove(&raw mut (*gadget)) });
        }
        if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)).is_null() {
            (unsafe {
                GadgetClass::Add_Tail(
                    &raw mut (*gadget),
                    &mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16))),
                )
            });
        } else {
            (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)) = (gadget);
        }
    }
    unsafe fn Remove_A_Button(&mut self, gadget: *mut GadgetClass) {
        (*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)) =
            (unsafe { GadgetClass::Remove(&raw mut (*gadget)) });
    }
    unsafe fn Flag_To_Redraw(&mut self, complete: bool) {
        self.IsToUpdate = (true as u32);
        if complete {
            self.IsToRedraw = (true as u32);
        }
    }
    unsafe fn Render(&mut self) {
        if (self.IsToUpdate != 0) || (self.IsToRedraw != 0) {
            let oldpage: *mut GraphicViewPortClass = (unsafe {
                Set_Logic_Page_18(&mut (*std::cell::LazyCell::force_mut(&mut *&raw mut HidPage_2)))
            });
            (unsafe {
                let _forced: bool = (self.IsToRedraw != 0);
                self.Draw_It(_forced)
            });
            if !(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16)).is_null() {
                (unsafe {
                    GadgetClass::Draw_All(
                        &raw mut (*(*std::cell::LazyCell::force_mut(&mut *&raw mut Buttons_16))),
                        false,
                    )
                });
            }
            if ((unsafe {
                MessageListClass::Num_Messages(
                    &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_6)),
                )
            }) > (0))
            {
                (unsafe {
                    MessageListClass::Set_Width(
                        &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_6)),
                        ((unsafe {
                            Lepton_To_Cell_21(
                                (*std::cell::LazyCell::force_mut(&mut *&raw mut Map_5))
                                    .TacLeptonWidth,
                            )
                        }) * (24)),
                    )
                });
            }
            (unsafe {
                MessageListClass::Draw(
                    &raw mut (*std::cell::LazyCell::force_mut(&mut *&raw mut Messages_6)),
                )
            });
            self.IsToUpdate = (false as u32);
            self.IsToRedraw = (false as u32);
            (unsafe { Set_Logic_Page_19(oldpage) });
        }
    }
    unsafe fn Draw_It(&mut self, forced: bool) {
        (unsafe { CNC_Record_DrawIt_22((forced as i32)) });
    }
    unsafe fn Shadow_Address(&mut self) -> *mut ::libc::c_void {
        return ((*std::cell::LazyCell::force_mut(&mut *&raw mut ShadowPage_17))
            as *mut ::libc::c_void);
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const Buttons_16);
    std::cell::LazyCell::force(&*&raw const ShadowPage_17);
    std::cell::LazyCell::force(&*&raw const RECORD_24);
    std::cell::LazyCell::force(&*&raw const KEY_QUEUE_25);
    std::cell::LazyCell::force(&*&raw const KEY_HEAD_26);
    std::cell::LazyCell::force(&*&raw const KEY_TAIL_27);
    std::cell::LazyCell::force(&*&raw const INPUT_QUEUE_28);
    std::cell::LazyCell::force(&*&raw const INPUT_HEAD_29);
    std::cell::LazyCell::force(&*&raw const INPUT_TAIL_30);
    std::cell::LazyCell::force(&*&raw const SeenBuff_1);
    std::cell::LazyCell::force(&*&raw const HidPage_2);
    std::cell::LazyCell::force(&*&raw const HiddenPage_3);
    std::cell::LazyCell::force(&*&raw const WWMouse_4);
    std::cell::LazyCell::force(&*&raw const Map_5);
    std::cell::LazyCell::force(&*&raw const Messages_6);
    std::cell::LazyCell::force(&*&raw const MOUSE_31);
    std::cell::LazyCell::force(&*&raw const LOGIC_PAGE_32);
}
