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
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
pub type BoxStyleEnum = u32;
pub const BoxStyleEnum_BOXSTYLE_DOWN: BoxStyleEnum = 0;
pub const BoxStyleEnum_BOXSTYLE_RAISED: BoxStyleEnum = 1;
pub const BoxStyleEnum_BOXSTYLE_DIS_DOWN: BoxStyleEnum = 2;
pub const BoxStyleEnum_BOXSTYLE_DIS_RAISED: BoxStyleEnum = 3;
pub const BoxStyleEnum_BOXSTYLE_BOX: BoxStyleEnum = 4;
pub const BoxStyleEnum_BOXSTYLE_BORDER: BoxStyleEnum = 5;
pub const BoxStyleEnum_BOXSTYLE_COUNT: BoxStyleEnum = 6;
pub type MenuIndexType = u32;
pub const MenuIndexType_MENUX: MenuIndexType = 0;
pub const MenuIndexType_MENUY: MenuIndexType = 1;
pub const MenuIndexType_ITEMWIDTH: MenuIndexType = 2;
pub const MenuIndexType_ITEMSHIGH: MenuIndexType = 3;
pub const MenuIndexType_MSELECTED: MenuIndexType = 4;
pub const MenuIndexType_NORMCOL: MenuIndexType = 5;
pub const MenuIndexType_HILITE: MenuIndexType = 6;
pub const MenuIndexType_MENUPADDING: MenuIndexType = 4096;
pub type WindowIndexType = u32;
pub const WindowIndexType_WINDOWX: WindowIndexType = 0;
pub const WindowIndexType_WINDOWY: WindowIndexType = 1;
pub const WindowIndexType_WINDOWWIDTH: WindowIndexType = 2;
pub const WindowIndexType_WINDOWHEIGHT: WindowIndexType = 3;
pub const WindowIndexType_WINDOWFCOL: WindowIndexType = 4;
pub const WindowIndexType_WINDOWBCOL: WindowIndexType = 5;
pub const WindowIndexType_WINDOWCURSORX: WindowIndexType = 6;
pub const WindowIndexType_WINDOWCURSORY: WindowIndexType = 7;
pub const WindowIndexType_WINDOWPADDING: WindowIndexType = 4096;
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RemapControlType {
    pub BrightColor: u8,
    pub Color: u8,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct fixed {
    pub Value: i32,
}
impl fixed {
    pub unsafe fn construct_1(this: *mut Self, mut value: i32) {
        (&raw mut (*this).Value).write(0_i32);
        (*this).Value = value;
    }
    pub unsafe fn construct_2(this: *mut Self, mut numerator: i32, mut denominator: i32) {
        (&raw mut (*this).Value).write(0_i32);
        (*this).Value = if (denominator != 0) {
            (((numerator) << (8)) / (denominator))
        } else {
            0
        };
    }
    pub unsafe fn to_i32(this: *const Self) -> i32 {
        return ((*this).Value);
    }
}
impl Default for fixed {
    fn default() -> Self {
        unsafe {
            {
                let mut __v: fixed = std::mem::zeroed();
                fixed::construct_1(&raw mut __v, 0);
                __v
            }
        }
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SYSTEMTIME {
    pub wMilliseconds: u16,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct GraphicViewPortClass {
    pub Width: i32,
    pub Height: i32,
}
impl GraphicViewPortClass {
pub unsafe fn Get_Width(this: *mut Self) -> i32 {
        return ((*this).Width);
    }
pub unsafe fn Get_Height(this: *mut Self) -> i32 {
        return ((*this).Height);
    }
pub unsafe fn Blit(this: *mut Self, _a0: *mut GraphicViewPortClass) {
        (*Record_57_get_mut())
            .BlitCalls
            .postfix_inc();
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct SurfaceMonitorClass {
    pub SurfacesRestored: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct MouseClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ThemeClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct PaletteClass {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct RandomStraw {}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct OptionsClass {
    pub ScoreVolume: fixed,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct KeyboardClass {
    pub MouseQX: i32,
    pub MouseQY: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct DDEServerClass {}
pub unsafe fn cnc_toupper_23(mut c: i32) -> i32 {
    return (if (((c) >= (('a' as c_char) as i32)) && ((c) <= (('z' as c_char) as i32)))
    {
        ((c) - ((('a' as c_char) as i32) - (('A' as c_char) as i32)))
    } else {
        c
    });
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_Menus_Plain {
    pub ch: i32,
    pub x: i32,
    pub y: i32,
    pub fore: i32,
    pub back: i32,
    pub flag: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_Menus_Fancy {
    pub text: i32,
    pub x: i32,
    pub y: i32,
    pub color: i32,
    pub back: i32,
    pub flag: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_Menus_Toggle {
    pub on: i32,
    pub id: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_Menus_AddTail {
    pub this_kind: i32,
    pub this_id: i32,
    pub this_x: i32,
    pub this_y: i32,
    pub this_w: i32,
    pub this_h: i32,
    pub list_kind: i32,
    pub list_id: i32,
    pub list_x: i32,
    pub list_y: i32,
    pub list_w: i32,
    pub list_h: i32,
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct CNC_Menus_Visit {
    pub kind: i32,
    pub id: i32,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub redrew: i32,
    pub repaint: i32,
}
#[repr(C)]
#[derive(Copy, Clone)]
pub struct CNC_Menus_Record {
    pub LogicPageSets: i32,
    pub CallBacks: i32,
    pub HideMouse: i32,
    pub ShowMouse: i32,
    pub Delays: i32,
    pub BlitCalls: i32,
    pub LoadTitle: i32,
    pub PaletteSets: i32,
    pub MapFlagCalls: i32,
    pub StringWidthCalls: i32,
    pub PlainCalls: i32,
    pub Plain: [CNC_Menus_Plain; 64],
    pub FancyCalls: i32,
    pub Fancy: [CNC_Menus_Fancy; 16],
    pub ChangeWindowCalls: i32,
    pub ChangeWindow: [i32; 8],
    pub BoxCalls: i32,
    pub BoxWindow: [i32; 8],
    pub BoxStyle: [i32; 8],
    pub ThemeCalls: i32,
    pub ThemeSong: [i32; 8],
    pub CryptCalls: i32,
    pub CryptSeed: [i32; 8],
    pub ScoreVolumeSets: i32,
    pub ScoreVolumeValue: i32,
    pub ForceCDCalls: i32,
    pub ForceCDArg: i32,
    pub InputCalls: i32,
    pub InputKeys: [i32; 32],
    pub KeyboardChecks: i32,
    pub KeyboardGets: i32,
    pub KeyboardClears: i32,
    pub KeyboardDownds: i32,
    pub KeyboardAscii: i32,
    pub AddTailCalls: i32,
    pub AddTail: [CNC_Menus_AddTail; 16],
    pub DrawAllCalls: i32,
    pub DrawAllForced: [i32; 8],
    pub DrawAllVisits: [i32; 8],
    pub VisitCalls: i32,
    pub Visit: [CNC_Menus_Visit; 32],
    pub ToggleCalls: i32,
    pub Toggle: [CNC_Menus_Toggle; 32],
    pub TextCalls: i32,
    pub TextID: [i32; 32],
    pub DdeCalls: i32,
    pub Expansions: i32,
    pub MouseX: i32,
    pub MouseY: i32,
}
impl Default for CNC_Menus_Record {
    fn default() -> Self {
        unsafe {
            CNC_Menus_Record {
                LogicPageSets: 0_i32,
                CallBacks: 0_i32,
                HideMouse: 0_i32,
                ShowMouse: 0_i32,
                Delays: 0_i32,
                BlitCalls: 0_i32,
                LoadTitle: 0_i32,
                PaletteSets: 0_i32,
                MapFlagCalls: 0_i32,
                StringWidthCalls: 0_i32,
                PlainCalls: 0_i32,
                Plain: [<CNC_Menus_Plain>::default(); 64],
                FancyCalls: 0_i32,
                Fancy: [<CNC_Menus_Fancy>::default(); 16],
                ChangeWindowCalls: 0_i32,
                ChangeWindow: [0_i32; 8],
                BoxCalls: 0_i32,
                BoxWindow: [0_i32; 8],
                BoxStyle: [0_i32; 8],
                ThemeCalls: 0_i32,
                ThemeSong: [0_i32; 8],
                CryptCalls: 0_i32,
                CryptSeed: [0_i32; 8],
                ScoreVolumeSets: 0_i32,
                ScoreVolumeValue: 0_i32,
                ForceCDCalls: 0_i32,
                ForceCDArg: 0_i32,
                InputCalls: 0_i32,
                InputKeys: [0_i32; 32],
                KeyboardChecks: 0_i32,
                KeyboardGets: 0_i32,
                KeyboardClears: 0_i32,
                KeyboardDownds: 0_i32,
                KeyboardAscii: 0_i32,
                AddTailCalls: 0_i32,
                AddTail: [<CNC_Menus_AddTail>::default(); 16],
                DrawAllCalls: 0_i32,
                DrawAllForced: [0_i32; 8],
                DrawAllVisits: [0_i32; 8],
                VisitCalls: 0_i32,
                Visit: [<CNC_Menus_Visit>::default(); 32],
                ToggleCalls: 0_i32,
                Toggle: [<CNC_Menus_Toggle>::default(); 32],
                TextCalls: 0_i32,
                TextID: [0_i32; 32],
                DdeCalls: 0_i32,
                Expansions: 0_i32,
                MouseX: 0_i32,
                MouseY: 0_i32,
            }
        }
    }
}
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
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub CNC_ID: u32,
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
            (*this).Flags |= (((1) | (4)) as u32);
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
            let _this_x: i32 = (*this).X;
            let _this_y: i32 = (*this).Y;
            let _this_w: i32 = (*this).Width;
            let _this_h: i32 = (*this).Height;
            let _list_kind: i32 = ((*object).CNC_Kind as i32);
            let _list_id: i32 = ((*object).CNC_ID as i32);
            let _list_x: i32 = (*object).X;
            let _list_y: i32 = (*object).Y;
            let _list_w: i32 = (*object).Width;
            let _list_h: i32 = (*object).Height;
            CNC_Record_AddTail_24(
                _this_kind, _this_id, _this_x, _this_y, _this_w, _this_h, _list_kind, _list_id,
                _list_x, _list_y, _list_w, _list_h,
            )
        });
        let mut ptr: *mut GadgetClass = (object);
        'loop_: while !((*ptr).Next).is_null() {
            ptr = (*ptr).Next;
        }
        (*ptr).Next = this;
        (*this).Prev = ptr;
        (*this).Next = std::ptr::null_mut();
        return &mut (*this);
    }
pub unsafe fn Draw_All(this: *mut Self, mut forced: bool) {
        let mut gadget: *mut GadgetClass = this;
        'loop_: while !((gadget).is_null()) {
            (unsafe { GadgetClass::Draw_Me(&raw mut (*gadget), (forced as i32)) });
            gadget = (unsafe { GadgetClass::Get_Next(&raw const (*(gadget).cast_const())) });
        }
    }
pub unsafe fn Draw_Me(this: *mut Self, mut forced: i32) -> i32 {
        if (forced != 0) || ((*this).IsToRepaint != 0) {
            (*this).IsToRepaint = (false as u32);
            return ((true) as i32);
        }
        return ((false) as i32);
    }
pub unsafe fn Input(this: *mut Self) -> i32 {
        return (unsafe { CNC_Next_Input_25() });
    }
pub unsafe fn Get_Color_Scheme() -> *mut RemapControlType {
        return (&raw mut (*Scheme_66_get_mut())
            as *mut RemapControlType);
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
    pub Next: *mut GadgetClass,
    pub Prev: *mut GadgetClass,
    pub CNC_Kind: u32,
    pub CNC_ID: u32,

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
        GadgetClass::construct(this as *mut GadgetClass as *mut GadgetClass, x, y, w, h, flags, sticky);
        (&raw mut (*this).ID).write(id);
        (&raw mut (*this).Peer).write(std::ptr::null_mut());
        (*this).CNC_Kind = 1_u32;
        (*this).CNC_ID = id;
    }
}
#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct ToggleClass {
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

    pub ID: u32,
    pub Peer: *mut GadgetClass,

    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,
}
impl ToggleClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
    ) {
        ControlClass::construct(this as *mut ControlClass, id, x, y, w, h, 5, 1);
        (&raw mut (*this).IsPressed).write((false as u32));
        (&raw mut (*this).IsOn).write((false as u32));
        (&raw mut (*this).IsToggleType).write((false as u32));
        (*this).CNC_Kind = 2_u32;
    }
pub unsafe fn Turn_On(this: *mut Self) {
        (*this).IsOn = (true as u32);
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
        (unsafe { CNC_Record_Toggle_26(1, (*this).CNC_ID) });
    }
pub unsafe fn Turn_Off(this: *mut Self) {
        (*this).IsOn = (false as u32);
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
        (unsafe { CNC_Record_Toggle_26(0, (*this).CNC_ID) });
    }
}

#[repr(C)]
#[derive(Copy, Clone, Default)]
pub struct TextButtonClass {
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

    pub ID: u32,
    pub Peer: *mut GadgetClass,

    pub IsPressed: u32,
    pub IsOn: u32,
    pub IsToggleType: u32,

    pub IsBlackBorder: u32,
    pub String: *const c_char,
    pub PrintFlags: u16,
}
impl TextButtonClass {
pub unsafe fn construct(
        this: *mut Self,
        mut id: u32,
        mut text: i32,
        mut style: u16,
        mut x: i32,
        mut y: i32,
        mut w: i32,
        mut h: i32,
        mut blackborder: i32,
    ) {
        ToggleClass::construct(this as *mut ToggleClass, id, x, y, w, h);
        (&raw mut (*this).IsBlackBorder).write((blackborder as u32));
        (&raw mut (*this).String).write(std::ptr::null());
        (&raw mut (*this).PrintFlags).write(0_u16);
        (*this).PrintFlags = style;
        (unsafe { TextButtonClass::Set_Text_2(this, text, false) });
        if ((w) == (-1_i32)) || ((h) == (-1_i32)) {
            if ((w) == (-1_i32)) {
                (*this).Width = ((unsafe { String_Pixel_Width_27((*this).String) }) + (8));
            }
            if ((h) == (-1_i32)) {
                (*this).Height =
                    (((*FontHeight_20_get_mut())
                        + (*FontYSpacing_21_get_mut()))
                        + (2));
            }
        }
        (*this).CNC_Kind = 3_u32;
    }
pub unsafe fn Set_Text_3(this: *mut Self, mut text: *const c_char, mut resize: bool) {
        (*this).String = text;
        (unsafe { GadgetClass::Flag_To_Redraw(this as *mut GadgetClass) });
        if (resize) && (!((*this).String).is_null()) {
            (*this).Width = ((unsafe { String_Pixel_Width_27((*this).String) }) + (8));
            (*this).Height = (((*FontHeight_20_get_mut())
                + (*FontYSpacing_21_get_mut()))
                + (2));
        }
    }
pub unsafe fn Set_Text_2(this: *mut Self, mut text: i32, mut resize: bool) {
        if ((text) != (0)) {
            (unsafe {
                TextButtonClass::Set_Text_3(this, (unsafe { Text_String_28(text) }), resize)
            });
        }
    }
}

const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct UnknownKey_14_SyncCell<T>(T);
impl<T> std::ops::Deref for UnknownKey_14_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for UnknownKey_14_SyncCell<T> {}
unsafe impl<T> Send for UnknownKey_14_SyncCell<T> {}

unsafe fn __static_init_UnknownKey_14() -> UnknownKey_14_SyncCell<i32> {
    UnknownKey_14_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static UnknownKey_14: std::sync::OnceLock<UnknownKey_14_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn UnknownKey_14_get() -> &'static i32 {
    &UnknownKey_14.get_or_init(|| unsafe { __static_init_UnknownKey_14() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn UnknownKey_14_get_mut() -> &'static mut i32 {
    let cell = UnknownKey_14.get_or_init(|| unsafe { __static_init_UnknownKey_14() });
    &mut (*(cell as *const UnknownKey_14_SyncCell<i32> as *mut UnknownKey_14_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MenuUpdate_29_SyncCell<T>(T);
impl<T> std::ops::Deref for MenuUpdate_29_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MenuUpdate_29_SyncCell<T> {}
unsafe impl<T> Send for MenuUpdate_29_SyncCell<T> {}

unsafe fn __static_init_MenuUpdate_29() -> MenuUpdate_29_SyncCell<i32> {
    MenuUpdate_29_SyncCell(unsafe {  1
    })
}

/// The static, initialised exactly once.
pub static MenuUpdate_29: std::sync::OnceLock<MenuUpdate_29_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MenuUpdate_29_get() -> &'static i32 {
    &MenuUpdate_29.get_or_init(|| unsafe { __static_init_MenuUpdate_29() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MenuUpdate_29_get_mut() -> &'static mut i32 {
    let cell = MenuUpdate_29.get_or_init(|| unsafe { __static_init_MenuUpdate_29() });
    &mut (*(cell as *const MenuUpdate_29_SyncCell<i32> as *mut MenuUpdate_29_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MenuSkip_30_SyncCell<T>(T);
impl<T> std::ops::Deref for MenuSkip_30_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MenuSkip_30_SyncCell<T> {}
unsafe impl<T> Send for MenuSkip_30_SyncCell<T> {}

unsafe fn __static_init_MenuSkip_30() -> MenuSkip_30_SyncCell<i32> {
    MenuSkip_30_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static MenuSkip_30: std::sync::OnceLock<MenuSkip_30_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MenuSkip_30_get() -> &'static i32 {
    &MenuSkip_30.get_or_init(|| unsafe { __static_init_MenuSkip_30() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MenuSkip_30_get_mut() -> &'static mut i32 {
    let cell = MenuSkip_30.get_or_init(|| unsafe { __static_init_MenuSkip_30() });
    &mut (*(cell as *const MenuSkip_30_SyncCell<i32> as *mut MenuSkip_30_SyncCell<i32>)).0
}
pub unsafe fn Select_To_Entry_31(mut select: i32, mut bitfield: u32, mut index: i32) -> i32 {
    let mut placement: i32 = 0_i32;
    if ((bitfield as i64) == (4294967295_i64)) {
        return (select);
    }
    placement = 0;
    'loop_: while (select != 0) {
        if (((bitfield as i64) & ((1_i64) << ((placement) + (index)))) != 0) {
            select.postfix_dec();
        }
        placement.postfix_inc();
    }
    'loop_: while !(((bitfield as i64) & ((1_i64) << ((placement) + (index)))) != 0) {
        placement.postfix_inc();
    }
    return (placement);
}
pub unsafe fn Flash_Line_32(
    mut text: *const c_char,
    mut xpix: i32,
    mut ypix: i32,
    mut nfgc: u32,
    mut hfgc: u32,
    mut bgc: u32,
) {
    let mut loop_: i32 = 0_i32;
    loop_ = 0;
    'loop_: while ((loop_) < (3)) {
        'for_body: {
            (unsafe { Hide_Mouse_33() });
            (unsafe { Plain_Text_Print_34(text, xpix, ypix, hfgc, bgc, (((2) | (32)) as u16)) });
            (unsafe { Delay_35(2) });
            (unsafe { Plain_Text_Print_34(text, xpix, ypix, nfgc, bgc, (((2) | (32)) as u16)) });
            (unsafe { Show_Mouse_36() });
            (unsafe { Delay_35(2) });
        }
        loop_.postfix_inc();
    }
}
pub unsafe fn Coordinates_In_Region_37(
    mut x: i32,
    mut y: i32,
    mut inx1: i32,
    mut iny1: i32,
    mut inx2: i32,
    mut iny2: i32,
) -> i32 {
    return ((((((x) >= (inx1)) && ((x) <= (inx2))) && ((y) >= (iny1))) && ((y) <= (iny2))) as i32);
}
pub unsafe fn Setup_Menu_38(
    mut menu: i32,
    mut text: *mut *const c_char,
    mut field: u32,
    mut index: i32,
    mut skip: i32,
) {
    let mut menuptr: *mut i32 = std::ptr::null_mut();
    let mut lp: i32 = 0_i32;
    let mut menuy: i32 = 0_i32;
    let mut menux: i32 = 0_i32;
    let mut idx: i32 = 0_i32;
    let mut item: i32 = 0_i32;
    let mut num: i32 = 0_i32;
    let mut drawy: i32 = 0_i32;
    menuptr = (&mut (*MenuList_15_get_mut())[(menu) as usize]
        [(0) as usize] as *mut i32);
    menuy = (((*WinY_18_get_mut())
        .wrapping_add(((*menuptr.offset((MenuIndexType_MENUY) as isize)) as u32)))
        as i32);
    menux = (((*WinX_17_get_mut())
        .wrapping_add(((*menuptr.offset((MenuIndexType_MENUX) as isize)) as u32)))
        as i32);
    item = (unsafe {
        Select_To_Entry_31(
            (*menuptr.offset((MenuIndexType_MSELECTED) as isize)),
            field,
            index,
        )
    });
    num = (*menuptr.offset((MenuIndexType_ITEMSHIGH) as isize));
    (unsafe { Plain_Text_Print_34(std::ptr::null(), 0, 0, 0_u32, 0_u32, (((2) | (32)) as u16)) });
    (unsafe { Hide_Mouse_33() });
    lp = 0;
    'loop_: while ((lp) < (num)) {
        'for_body: {
            idx = (unsafe { Select_To_Entry_31(lp, field, index) });
            drawy = (((menuy)
                + ((lp) * (*FontHeight_20_get_mut())))
                + ((lp) * (skip)));
            (unsafe {
                let _text: *const c_char = (*text.offset((idx) as isize));
                let _fore: u32 = ((*menuptr.offset(
                    (if (((idx) == (item))
                        && ((*MenuUpdate_29_get_mut()) != 0))
                    {
                        MenuIndexType_HILITE
                    } else {
                        MenuIndexType_NORMCOL
                    }) as isize,
                )) as u32);
                Plain_Text_Print_34(_text, menux, drawy, _fore, 0_u32, (((2) | (32)) as u16))
            });
        }
        lp.postfix_inc();
    }
    (*MenuSkip_30_get_mut()) = skip;
    (unsafe { Show_Mouse_36() });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*Keyboard_0_get_mut())),
        )
    });
}
pub unsafe fn Check_Menu_39(
    mut menu: i32,
    mut text: *mut *const c_char,
    mut _a2: *mut c_char,
    mut field: i32,
    mut index: i32,
) -> i32 {
    let mut maxitem: i32 = 0_i32;
    let mut select: i32 = 0_i32;
    let mut key: i32 = 0_i32;
    let mut menuy: i32 = 0_i32;
    let mut menux: i32 = 0_i32;
    let mut mx1: i32 = 0_i32;
    let mut mx2: i32 = 0_i32;
    let mut my1: i32 = 0_i32;
    let mut my2: i32 = 0_i32;
    let mut tempy: i32 = 0_i32;
    let mut drawy: i32 = 0_i32;
    let mut menuskip: i32 = 0_i32;
    let mut halfskip: i32 = 0_i32;
    let mut normcol: i32 = 0_i32;
    let mut litcol: i32 = 0_i32;
    let mut item: i32 = 0_i32;
    let mut newitem: i32 = 0_i32;
    let mut idx: i32 = 0_i32;
    let mut menuptr: *mut i32 = std::ptr::null_mut();
    menuptr = (&mut (*MenuList_15_get_mut())[(menu) as usize]
        [(0) as usize] as *mut i32);
    maxitem = ((*menuptr.offset((MenuIndexType_ITEMSHIGH) as isize)) - (1));
    newitem = {
        item = ((*menuptr.offset((MenuIndexType_MSELECTED) as isize)) % ((maxitem) + (1)));
        item
    };
    select = -1_i32;
    menuskip = ((*FontHeight_20_get_mut())
        + (*MenuSkip_30_get_mut()));
    halfskip = ((*MenuSkip_30_get_mut()) >> (1));
    menuy = (((*WinY_18_get_mut())
        .wrapping_add(((*menuptr.offset((MenuIndexType_MENUY) as isize)) as u32)))
        as i32);
    menux = (((*WinX_17_get_mut())
        .wrapping_add(((*menuptr.offset((MenuIndexType_MENUX) as isize)) as u32)))
        as i32);
    normcol = (*menuptr.offset((MenuIndexType_NORMCOL) as isize));
    litcol = (*menuptr.offset((MenuIndexType_HILITE) as isize));
    key = 0;
    (*UnknownKey_14_get_mut()) = 0;
    if ((unsafe {
        KeyboardClass::Check(
            &raw mut (*(*Keyboard_0_get_mut())),
        )
    }) != 0)
    {
        key = ((unsafe {
            KeyboardClass::Get(
                &raw mut (*(*Keyboard_0_get_mut())),
            )
        }) & (!(((256) | (1024)) | (512))));
    }
    mx1 = (((*WinX_17_get_mut()).wrapping_add(
        (((*menuptr.offset((MenuIndexType_MENUX) as isize))
            * (*FontWidth_19_get_mut())) as u32),
    )) as i32);
    my1 = ((((*WinY_18_get_mut())
        .wrapping_add(((*menuptr.offset((MenuIndexType_MENUY) as isize)) as u32)))
    .wrapping_sub((halfskip as u32))) as i32);
    mx2 = (((mx1)
        + ((*menuptr.offset((MenuIndexType_ITEMWIDTH) as isize))
            * (*FontWidth_19_get_mut())))
        - (1));
    my2 = (((my1) + ((*menuptr.offset((MenuIndexType_ITEMSHIGH) as isize)) * (menuskip))) - (1));
    tempy = (unsafe { Get_Mouse_Y_40() });
    if ((unsafe {
        Coordinates_In_Region_37((unsafe { Get_Mouse_X_41() }), tempy, mx1, my1, mx2, my2)
    }) != 0)
        && ((*MenuUpdate_29_get_mut()) != 0)
    {
        newitem = (((tempy) - (my1)) / (menuskip));
    }
    'switch_: { match key {
        __v if __v == 4134 => {
            newitem.postfix_dec();
            if ((newitem) < (0)) {
                newitem = maxitem;
            }
            break 'switch_;
        }
        __v if __v == 4136 => {
            newitem.postfix_inc();
            if ((newitem) > (maxitem)) {
                newitem = 0;
            }
            break 'switch_;
        }
        __v if __v == 4132 || __v == 4129 => {
            newitem = 0;
            break 'switch_;
        }
        __v if __v == 4131 || __v == 4130 => {
            newitem = maxitem;
            break 'switch_;
        }
        __v if __v == 4098 || __v == 4097 => {
            if ((unsafe {
                let _x: i32 =
                    (*(*Keyboard_0_get_mut())).MouseQX;
                let _y: i32 =
                    (*(*Keyboard_0_get_mut())).MouseQY;
                Coordinates_In_Region_37(_x, _y, mx1, my1, mx2, my2)
            }) != 0)
            {
                newitem = ((((*(*Keyboard_0_get_mut()))
                    .MouseQY)
                    - (my1))
                    / (menuskip));
                select = newitem;
                break 'switch_;

            } else {
                (*UnknownKey_14_get_mut()) = key;
                break 'switch_;
            }
        }
        __v if __v == 4109 || __v == 4128 || __v == 4108 => {
            select = newitem;
            break 'switch_;
        }
        __v if __v == 0 => {
            break 'switch_;
        }
        _ => {
            idx = 0;
            'loop_: while ((idx) < (*menuptr.offset((MenuIndexType_ITEMSHIGH) as isize))) {
                'for_body: {
                    if ((unsafe {
                        cnc_toupper_23(
                            ((*(*text.offset(
                                (unsafe { Select_To_Entry_31(idx, (field as u32), index) })
                                    as isize,
                            ))) as i32),
                        )
                    }) == (unsafe {
                        cnc_toupper_23(
                            (unsafe {
                                KeyboardClass::To_ASCII(
                                    &raw mut (*(*Keyboard_0_get_mut())),
                                    (((key) & (255)) as i32),
                                )
                            }),
                        )
                    })) {
                        newitem = {
                            select = idx;
                            select
                        };
                        break 'loop_;
                    }
                }
                idx.postfix_inc();
            }
            (*UnknownKey_14_get_mut()) = key;
            break 'switch_;
        }
    } };
    if ((newitem) != (item)) {
        (unsafe { Hide_Mouse_33() });
        idx = (unsafe { Select_To_Entry_31(item, (field as u32), index) });
        drawy = ((menuy) + ((item) * (menuskip)));
        (unsafe {
            Plain_Text_Print_34(
                (*text.offset((idx) as isize)),
                menux,
                drawy,
                (normcol as u32),
                0_u32,
                (((2) | (32)) as u16),
            )
        });
        idx = (unsafe { Select_To_Entry_31(newitem, (field as u32), index) });
        drawy = ((menuy) + ((newitem) * (menuskip)));
        (unsafe {
            Plain_Text_Print_34(
                (*text.offset((idx) as isize)),
                menux,
                drawy,
                (litcol as u32),
                0_u32,
                (((2) | (32)) as u16),
            )
        });
        (unsafe { Show_Mouse_36() });
    }
    if ((select) != (-1_i32)) {
        idx = (unsafe { Select_To_Entry_31(select, (field as u32), index) });
        (unsafe { Hide_Mouse_33() });
        drawy = ((menuy) + ((newitem) * (menuskip)));
        (unsafe {
            Flash_Line_32(
                (*text.offset((idx) as isize)),
                menux,
                drawy,
                (normcol as u32),
                (litcol as u32),
                0_u32,
            )
        });
        (unsafe { Show_Mouse_36() });
        select = idx;
    }
    (*menuptr.offset((MenuIndexType_MSELECTED) as isize)) = newitem;
    return (select);
}
pub unsafe fn Do_Menu_42(mut strings: *mut *const c_char, mut _a1: bool) -> i32 {
    let mut count: i32 = 0_i32;
    let mut length: i32 = 0_i32;
    let mut ptr: *mut *const c_char = std::ptr::null_mut();
    let mut selection: i32 = 0_i32;
    if !(!(strings).is_null()) {
        return (-1_i32);
    }
    (unsafe {
        Set_Logic_Page_43(&mut (*SeenBuff_1_get_mut()))
    });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*Keyboard_0_get_mut())),
        )
    });
    ptr = strings;
    count = 0;
    'loop_: while !(*ptr.postfix_inc()).is_null() {
        count.postfix_inc();
    }
    (*MenuList_15_get_mut())[(0) as usize]
        [(MenuIndexType_ITEMSHIGH) as usize] = count;
    (unsafe { Plain_Text_Print_34(std::ptr::null(), 0, 0, 0_u32, 0_u32, (((2) | (32)) as u16)) });
    length = 0;
    ptr = strings;
    'loop_: while !(*ptr).is_null() {
        length = (if ((length) > (unsafe { String_Pixel_Width_27((*ptr)) })) {
            (length)
        } else {
            (unsafe { String_Pixel_Width_27((*ptr)) })
        });
        ptr.postfix_inc();
    }
    length += 7;
    (*MenuList_15_get_mut())[(0) as usize]
        [(MenuIndexType_ITEMWIDTH) as usize] = ((length) >> (3));
    (*WindowList_16_get_mut())[(2) as usize]
        [(WindowIndexType_WINDOWWIDTH) as usize] =
        ((((*MenuList_15_get_mut())[(0) as usize]
            [(MenuIndexType_ITEMWIDTH) as usize])
            + (2))
            * (8));
    (*WindowList_16_get_mut())[(2) as usize]
        [(WindowIndexType_WINDOWX) as usize] = (((19) - ((length) >> (4))) * (8));
    (*WindowList_16_get_mut())[(2) as usize]
        [(WindowIndexType_WINDOWY) as usize] = (((174_u32).wrapping_sub(
        ((((*MenuList_15_get_mut())[(0) as usize]
            [(MenuIndexType_ITEMSHIGH) as usize])
            * ((*FontHeight_20_get_mut())
                + (*FontYSpacing_21_get_mut())))
            as u32),
    )) as i32);
    (*WindowList_16_get_mut())[(2) as usize]
        [(WindowIndexType_WINDOWHEIGHT) as usize] =
        ((((*MenuList_15_get_mut())[(0) as usize]
            [(MenuIndexType_ITEMSHIGH) as usize])
            * (*FontHeight_20_get_mut()))
            + (5));
    (unsafe { Change_Window_44(2) });
    (unsafe { Show_Mouse_36() });
    (unsafe { Window_Box_45(2, BoxStyleEnum_BOXSTYLE_RAISED) });
    (unsafe { Setup_Menu_38(0, strings, 65535_u32, 0, 0) });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*Keyboard_0_get_mut())),
        )
    });
    selection = -1_i32;
    (*UnknownKey_14_get_mut()) = 0;
    'loop_: while ((selection) == (-1_i32)) {
        (unsafe { Call_Back_46() });
        selection = (unsafe { Check_Menu_39(0, strings, std::ptr::null_mut(), 255_i32, 0) });
        if ((((*UnknownKey_14_get_mut()) != (0))
            || ((*UnknownKey_14_get_mut()) == (4123)))
            || ((*UnknownKey_14_get_mut()) == (4097)))
            || ((*UnknownKey_14_get_mut()) == (4098))
        {
            break;
        }
    }
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*Keyboard_0_get_mut())),
        )
    });
    (unsafe { Hide_Mouse_33() });
    (unsafe {
        GraphicViewPortClass::Blit(
            &raw mut (*HidPage_2_get_mut()),
            &mut (*SeenPage_3_get_mut()),
        )
    });
    (unsafe { Change_Window_44(0) });
    (unsafe {
        MouseClass::Flag_To_Redraw(
            &raw mut (*Map_5_get_mut()),
            true,
        )
    });
    return (selection);
}
pub unsafe fn Main_Menu_47(mut _a0: u32) -> i32 {
    let mut d_dialog_w: i32 = ((152) * (2));
    let mut d_dialog_h: i32 = ((100) * (2));
    let mut d_dialog_x: i32 = ((85) * (2));
    let mut d_dialog_y: i32 = ((75) * (2));
    let mut d_dialog_cx: i32 = ((d_dialog_x) + ((d_dialog_w) / (2)));
    let mut d_start_w: i32 = ((118) * (2));
    let mut d_start_h: i32 = ((9) * (2));
    let mut d_start_x: i32 = ((102) * (2));
    let mut d_internet_w: i32 = ((118) * (2));
    let mut d_internet_h: i32 = ((9) * (2));
    let mut d_internet_x: i32 = ((102) * (2));
    let mut d_load_w: i32 = ((118) * (2));
    let mut d_load_h: i32 = ((9) * (2));
    let mut d_load_x: i32 = ((102) * (2));
    let mut d_multi_w: i32 = ((118) * (2));
    let mut d_multi_h: i32 = ((9) * (2));
    let mut d_multi_x: i32 = ((102) * (2));
    let mut d_intro_w: i32 = ((118) * (2));
    let mut d_intro_h: i32 = ((9) * (2));
    let mut d_intro_x: i32 = ((102) * (2));
    let mut d_exit_w: i32 = ((118) * (2));
    let mut d_exit_h: i32 = ((9) * (2));
    let mut d_exit_x: i32 = ((102) * (2));
    let mut starty: i32 = ((d_dialog_y) + ((12) * (2)));
    let mut expansions: bool = (unsafe { Expansion_CS_Present_50() });
    let mut input: i32 = 0_i32;
    let mut retval: i32 = 0_i32;
    let mut curbutton: i32 = 0_i32;
    let mut buttons: [*mut TextButtonClass; 7] = [std::ptr::null_mut(); 7];
    let mut starttime: u32 = 0_u32;
    let mut commands: *mut ControlClass = std::ptr::null_mut();
    let mut ystep: i32 = ((12) * (2));
    if expansions {
        ystep = ((10) * (2));
    }
    let mut expandbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut expandbtn,
            (anon_49_BUTTON_EXPAND as u32),
            362,
            ((((256) | (6)) | (16)) as u16),
            d_start_x,
            starty,
            d_start_w,
            d_start_h,
            (false as i32)
        );
    if expansions {
        starty += ystep;
    }
    let mut startbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut startbtn,
            (anon_49_BUTTON_START as u32),
            17,
            ((((256) | (6)) | (16)) as u16),
            d_start_x,
            starty,
            d_start_w,
            d_start_h,
            (false as i32)
        );
    starty += ystep;
    let mut internetbutton: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut internetbutton,
            (anon_49_BUTTON_INTERNET as u32),
            479,
            ((((256) | (6)) | (16)) as u16),
            d_internet_x,
            starty,
            d_internet_w,
            d_internet_h,
            (false as i32)
        );
    starty += ystep;
    let mut loadbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut loadbtn,
            (anon_49_BUTTON_LOAD as u32),
            35,
            ((((256) | (6)) | (16)) as u16),
            d_load_x,
            starty,
            d_load_w,
            d_load_h,
            (false as i32)
        );
    starty += ystep;
    let mut multibtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut multibtn,
            (anon_49_BUTTON_MULTI as u32),
            154,
            ((((256) | (6)) | (16)) as u16),
            d_multi_x,
            starty,
            d_multi_w,
            d_multi_h,
            (false as i32)
        );
    starty += ystep;
    let mut introbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut introbtn,
            (anon_49_BUTTON_INTRO as u32),
            18,
            ((((256) | (6)) | (16)) as u16),
            d_intro_x,
            starty,
            d_intro_w,
            d_intro_h,
            (false as i32)
        );
    starty += ystep;
    let mut exitbtn: TextButtonClass = std::mem::zeroed();
    TextButtonClass::construct(&raw mut exitbtn,
            (anon_49_BUTTON_EXIT as u32),
            46,
            ((((256) | (6)) | (16)) as u16),
            d_exit_x,
            starty,
            d_exit_w,
            d_exit_h,
            (false as i32)
        );
    starty += ystep;
    if ((*RequiredCD_11_get_mut()) != (-2_i32)) {
        (*RequiredCD_11_get_mut()) = -1_i32;
        (unsafe {
            Force_CD_Available_51((*RequiredCD_11_get_mut()))
        });
    }
    (unsafe {
        Set_Logic_Page_43(&mut (*SeenBuff_1_get_mut()))
    });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*Keyboard_0_get_mut())),
        )
    });
    starttime = (*TickCount_10_get_mut());
    commands = (&mut startbtn as *mut TextButtonClass as *mut ControlClass);
    if expansions {
        (unsafe { GadgetClass::Add_Tail(&raw mut expandbtn as *mut TextButtonClass as *mut GadgetClass, &mut (*commands) as *mut ControlClass as *mut GadgetClass) });
    }
    (unsafe { GadgetClass::Add_Tail(&raw mut internetbutton as *mut TextButtonClass as *mut GadgetClass, &mut (*commands) as *mut ControlClass as *mut GadgetClass) });
    (unsafe { GadgetClass::Add_Tail(&raw mut loadbtn as *mut TextButtonClass as *mut GadgetClass, &mut (*commands) as *mut ControlClass as *mut GadgetClass) });
    (unsafe { GadgetClass::Add_Tail(&raw mut multibtn as *mut TextButtonClass as *mut GadgetClass, &mut (*commands) as *mut ControlClass as *mut GadgetClass) });
    (unsafe { GadgetClass::Add_Tail(&raw mut introbtn as *mut TextButtonClass as *mut GadgetClass, &mut (*commands) as *mut ControlClass as *mut GadgetClass) });
    (unsafe { GadgetClass::Add_Tail(&raw mut exitbtn as *mut TextButtonClass as *mut GadgetClass, &mut (*commands) as *mut ControlClass as *mut GadgetClass) });
    if expansions {
        curbutton = 0;
    } else {
        curbutton = 1;
    }
    buttons[(0) as usize] = (&mut expandbtn as *mut TextButtonClass);
    buttons[(1) as usize] = (&mut startbtn as *mut TextButtonClass);
    buttons[(2) as usize] = (&mut internetbutton as *mut TextButtonClass);
    buttons[(3) as usize] = (&mut loadbtn as *mut TextButtonClass);
    buttons[(4) as usize] = (&mut multibtn as *mut TextButtonClass);
    buttons[(5) as usize] = (&mut introbtn as *mut TextButtonClass);
    buttons[(6) as usize] = (&mut exitbtn as *mut TextButtonClass);
    (unsafe { ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut ToggleClass) });
    (unsafe {
        KeyboardClass::Clear(
            &raw mut (*(*Keyboard_0_get_mut())),
        )
    });
    (unsafe {
        Fancy_Text_Print_52(
            std::ptr::null(),
            0,
            0,
            (unsafe { GadgetClass::Get_Color_Scheme() }),
            0_u32,
            (((((256) | (6)) | (16384)) | (16)) as u16),
        )
    });
    let mut oldvolume: fixed =
        (*Options_9_get_mut()).ScoreVolume;
    if ((unsafe { fixed::to_i32(&raw const oldvolume) }) == (0)) {
        (unsafe {
            OptionsClass::Set_Score_Volume(
                &raw mut (*Options_9_get_mut()),
                {
                    let mut __v: fixed = std::mem::zeroed();
                    fixed::construct_2(&raw mut __v, 4, 10);
                    __v
                },
                false,
            )
        });
    }
    (unsafe {
        ThemeClass::Play_Song(
            &raw mut (*Theme_6_get_mut()),
            21,
        )
    });
    let mut display: bool = true;
    let mut process: bool = true;
    'loop_: while process {
        if ((*AllSurfaces_4_get_mut()).SurfacesRestored != 0) {
            (*AllSurfaces_4_get_mut()).SurfacesRestored = 0;
            display = true;
        }
        (unsafe { Call_Back_46() });
        if display {
            (unsafe { Load_Title_Page_53(false) });
            (unsafe {
                PaletteClass::Set(
                    &raw mut (*CCPalette_7_get_mut()),
                )
            });
            (unsafe {
                Set_Logic_Page_43(&mut (*HidPage_2_get_mut()))
            });
            (unsafe { GadgetClass::Draw_All(&raw mut (*commands) as *mut ControlClass as *mut GadgetClass, true) });
            (unsafe {
                Fancy_Text_Print_54(
                    c"V%s".as_ptr(),
                    (((d_dialog_x) + (d_dialog_w)) - ((18) * (2))),
                    (((d_dialog_y) + (d_dialog_h)) - ((11) * (2))),
                    (unsafe { GadgetClass::Get_Color_Scheme() }),
                    0_u32,
                    ((((9) | (16)) | (512)) as u16),
                    (unsafe { Version_Name_55() }),
                )
            });
            (unsafe { Hide_Mouse_33() });
            (unsafe {
                GraphicViewPortClass::Blit(
                    &raw mut (*HidPage_2_get_mut()),
                    &mut (*SeenPage_3_get_mut()),
                )
            });
            (unsafe { Show_Mouse_36() });
            (unsafe {
                Set_Logic_Page_43(&mut (*SeenBuff_1_get_mut()))
            });
            display = false;
        } else {
            if ((*RunningAsDLL_12_get_mut()) != 0) {
                retval = -1_i32;
                process = false;
            }
        }
        input = (unsafe { GadgetClass::Input(&raw mut (*commands) as *mut ControlClass as *mut GadgetClass) });
        if !(unsafe {
            DDEServerClass::Get_MPlayer_Game_Info(
                &raw mut (*DDEServer_22_get_mut()),
            )
        })
        .is_null()
        {
            retval = ((anon_49_BUTTON_INTERNET as i32) - (anon_49_BUTTON_EXPAND as i32));
            process = false;
            input = 0;
        }
        if ((input) != (0)) {
            let mut t: SYSTEMTIME = <SYSTEMTIME>::default();
            (unsafe { GetSystemTime_56((&mut t as *mut SYSTEMTIME)) });
            (unsafe {
                RandomStraw::Seed_Byte(
                    &raw mut (*CryptRandom_8_get_mut()),
                    (t.wMilliseconds as c_char),
                )
            });
        }
        'switch: {
            match { input } {
                __v if __v == ((anon_49_BUTTON_EXPAND as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_49_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_49_BUTTON_START as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_49_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_49_BUTTON_INTERNET as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_49_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_49_BUTTON_LOAD as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_49_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_49_BUTTON_MULTI as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_49_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_49_BUTTON_INTRO as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_49_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == ((anon_49_BUTTON_EXIT as i32) | (32768)) => {
                    retval = (((input) & (32767)) - (anon_49_BUTTON_EXPAND as i32));
                    process = false;
                    break 'switch;
                }
                __v if __v == 4134 => {
                    (unsafe { ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut ToggleClass) });
                    (unsafe {
                        GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                    });
                    curbutton.postfix_dec();
                    if expansions {
                        if ((curbutton) < (0)) {
                            curbutton =
                                ((*max_buttons_48_get_mut())
                                    - (1));
                        }
                    } else {
                        if ((curbutton) < (1)) {
                            curbutton =
                                ((*max_buttons_48_get_mut())
                                    - (1));
                        }
                    }
                    (unsafe { ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut ToggleClass) });
                    (unsafe {
                        GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                    });
                    break 'switch;
                }
                __v if __v == 4136 => {
                    (unsafe { ToggleClass::Turn_Off(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut ToggleClass) });
                    (unsafe {
                        GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                    });
                    curbutton.postfix_inc();
                    if ((curbutton)
                        > ((*max_buttons_48_get_mut()) - (1)))
                    {
                        if expansions {
                            curbutton = 0;
                        } else {
                            curbutton = 1;
                        }
                    }
                    (unsafe { ToggleClass::Turn_On(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut ToggleClass) });
                    (unsafe {
                        GadgetClass::Flag_To_Redraw(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass)
                    });
                    break 'switch;
                }
                __v if __v == 4109 => {
                    (*buttons[(curbutton) as usize]).IsPressed = (true as u32);
                    (unsafe {
                        GadgetClass::Draw_Me(&raw mut (*buttons[(curbutton) as usize]) as *mut TextButtonClass as *mut GadgetClass,
                            (true as i32),
                        )
                    });
                    retval = curbutton;
                    process = false;
                    break 'switch;
                }
                _ => {
                    break 'switch;
                }
            }
        };
    }
    (unsafe {
        OptionsClass::Set_Score_Volume(
            &raw mut (*Options_9_get_mut()),
            oldvolume,
            false,
        )
    });
    return (retval);
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct max_buttons_48_SyncCell<T>(T);
impl<T> std::ops::Deref for max_buttons_48_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for max_buttons_48_SyncCell<T> {}
unsafe impl<T> Send for max_buttons_48_SyncCell<T> {}

unsafe fn __static_init_max_buttons_48() -> max_buttons_48_SyncCell<i32> {
    max_buttons_48_SyncCell(unsafe {  7
    })
}

/// The static, initialised exactly once.
pub static max_buttons_48: std::sync::OnceLock<max_buttons_48_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn max_buttons_48_get() -> &'static i32 {
    &max_buttons_48.get_or_init(|| unsafe { __static_init_max_buttons_48() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn max_buttons_48_get_mut() -> &'static mut i32 {
    let cell = max_buttons_48.get_or_init(|| unsafe { __static_init_max_buttons_48() });
    &mut (*(cell as *const max_buttons_48_SyncCell<i32> as *mut max_buttons_48_SyncCell<i32>)).0
}
pub type anon_49 = u32;
pub const anon_49_BUTTON_EXPAND: anon_49 = 100;
pub const anon_49_BUTTON_START: anon_49 = 101;
pub const anon_49_BUTTON_INTERNET: anon_49 = 102;
pub const anon_49_BUTTON_LOAD: anon_49 = 103;
pub const anon_49_BUTTON_MULTI: anon_49 = 104;
pub const anon_49_BUTTON_INTRO: anon_49 = 105;
pub const anon_49_BUTTON_EXIT: anon_49 = 106;
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
const _: () = assert!(
    ((::std::mem::size_of::<u32>()) == (4_usize)),
    "sizeof(cnc_ulong) == 4"
);
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Record_57_SyncCell<T>(T);
impl<T> std::ops::Deref for Record_57_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Record_57_SyncCell<T> {}
unsafe impl<T> Send for Record_57_SyncCell<T> {}

unsafe fn __static_init_Record_57() -> Record_57_SyncCell<CNC_Menus_Record> {
    Record_57_SyncCell(unsafe {  <CNC_Menus_Record>::default()
    })
}

/// The static, initialised exactly once.
pub static Record_57: std::sync::OnceLock<Record_57_SyncCell<CNC_Menus_Record>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Record_57_get() -> &'static CNC_Menus_Record {
    &Record_57.get_or_init(|| unsafe { __static_init_Record_57() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Record_57_get_mut() -> &'static mut CNC_Menus_Record {
    let cell = Record_57.get_or_init(|| unsafe { __static_init_Record_57() });
    &mut (*(cell as *const Record_57_SyncCell<CNC_Menus_Record> as *mut Record_57_SyncCell<CNC_Menus_Record>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InputQueue_58_SyncCell<T>(T);
impl<T> std::ops::Deref for InputQueue_58_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InputQueue_58_SyncCell<T> {}
unsafe impl<T> Send for InputQueue_58_SyncCell<T> {}

unsafe fn __static_init_InputQueue_58() -> InputQueue_58_SyncCell<[i32; 64]> {
    InputQueue_58_SyncCell(unsafe {  [0_i32; 64]
    })
}

/// The static, initialised exactly once.
pub static InputQueue_58: std::sync::OnceLock<InputQueue_58_SyncCell<[i32; 64]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InputQueue_58_get() -> &'static [i32; 64] {
    &InputQueue_58.get_or_init(|| unsafe { __static_init_InputQueue_58() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InputQueue_58_get_mut() -> &'static mut [i32; 64] {
    let cell = InputQueue_58.get_or_init(|| unsafe { __static_init_InputQueue_58() });
    &mut (*(cell as *const InputQueue_58_SyncCell<[i32; 64]> as *mut InputQueue_58_SyncCell<[i32; 64]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InputHead_59_SyncCell<T>(T);
impl<T> std::ops::Deref for InputHead_59_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InputHead_59_SyncCell<T> {}
unsafe impl<T> Send for InputHead_59_SyncCell<T> {}

unsafe fn __static_init_InputHead_59() -> InputHead_59_SyncCell<i32> {
    InputHead_59_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static InputHead_59: std::sync::OnceLock<InputHead_59_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InputHead_59_get() -> &'static i32 {
    &InputHead_59.get_or_init(|| unsafe { __static_init_InputHead_59() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InputHead_59_get_mut() -> &'static mut i32 {
    let cell = InputHead_59.get_or_init(|| unsafe { __static_init_InputHead_59() });
    &mut (*(cell as *const InputHead_59_SyncCell<i32> as *mut InputHead_59_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct InputTail_60_SyncCell<T>(T);
impl<T> std::ops::Deref for InputTail_60_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for InputTail_60_SyncCell<T> {}
unsafe impl<T> Send for InputTail_60_SyncCell<T> {}

unsafe fn __static_init_InputTail_60() -> InputTail_60_SyncCell<i32> {
    InputTail_60_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static InputTail_60: std::sync::OnceLock<InputTail_60_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn InputTail_60_get() -> &'static i32 {
    &InputTail_60.get_or_init(|| unsafe { __static_init_InputTail_60() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn InputTail_60_get_mut() -> &'static mut i32 {
    let cell = InputTail_60.get_or_init(|| unsafe { __static_init_InputTail_60() });
    &mut (*(cell as *const InputTail_60_SyncCell<i32> as *mut InputTail_60_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct KeyboardInstance_61_SyncCell<T>(T);
impl<T> std::ops::Deref for KeyboardInstance_61_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for KeyboardInstance_61_SyncCell<T> {}
unsafe impl<T> Send for KeyboardInstance_61_SyncCell<T> {}

unsafe fn __static_init_KeyboardInstance_61() -> KeyboardInstance_61_SyncCell<KeyboardClass> {
    KeyboardInstance_61_SyncCell(unsafe {  <KeyboardClass>::default()
    })
}

/// The static, initialised exactly once.
pub static KeyboardInstance_61: std::sync::OnceLock<KeyboardInstance_61_SyncCell<KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_61_get() -> &'static KeyboardClass {
    &KeyboardInstance_61.get_or_init(|| unsafe { __static_init_KeyboardInstance_61() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn KeyboardInstance_61_get_mut() -> &'static mut KeyboardClass {
    let cell = KeyboardInstance_61.get_or_init(|| unsafe { __static_init_KeyboardInstance_61() });
    &mut (*(cell as *const KeyboardInstance_61_SyncCell<KeyboardClass> as *mut KeyboardInstance_61_SyncCell<KeyboardClass>)).0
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
    SeenBuff_1_SyncCell(unsafe {
        GraphicViewPortClass {
            Width: 320,
            Height: 200,
        }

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

unsafe fn __static_init_HidPage_2() -> HidPage_2_SyncCell<GraphicViewPortClass> {
    HidPage_2_SyncCell(unsafe {
        GraphicViewPortClass {
            Width: 320,
            Height: 200,
        }

    })
}

/// The static, initialised exactly once.
pub static HidPage_2: std::sync::OnceLock<HidPage_2_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn HidPage_2_get() -> &'static GraphicViewPortClass {
    &HidPage_2.get_or_init(|| unsafe { __static_init_HidPage_2() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn HidPage_2_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = HidPage_2.get_or_init(|| unsafe { __static_init_HidPage_2() });
    &mut (*(cell as *const HidPage_2_SyncCell<GraphicViewPortClass> as *mut HidPage_2_SyncCell<GraphicViewPortClass>)).0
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

unsafe fn __static_init_SeenPage_3() -> SeenPage_3_SyncCell<GraphicViewPortClass> {
    SeenPage_3_SyncCell(unsafe {
        GraphicViewPortClass {
            Width: 320,
            Height: 200,
        }

    })
}

/// The static, initialised exactly once.
pub static SeenPage_3: std::sync::OnceLock<SeenPage_3_SyncCell<GraphicViewPortClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_3_get() -> &'static GraphicViewPortClass {
    &SeenPage_3.get_or_init(|| unsafe { __static_init_SeenPage_3() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn SeenPage_3_get_mut() -> &'static mut GraphicViewPortClass {
    let cell = SeenPage_3.get_or_init(|| unsafe { __static_init_SeenPage_3() });
    &mut (*(cell as *const SeenPage_3_SyncCell<GraphicViewPortClass> as *mut SeenPage_3_SyncCell<GraphicViewPortClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AllSurfaces_4_SyncCell<T>(T);
impl<T> std::ops::Deref for AllSurfaces_4_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AllSurfaces_4_SyncCell<T> {}
unsafe impl<T> Send for AllSurfaces_4_SyncCell<T> {}

unsafe fn __static_init_AllSurfaces_4() -> AllSurfaces_4_SyncCell<SurfaceMonitorClass> {
    AllSurfaces_4_SyncCell(unsafe {
        SurfaceMonitorClass {
            SurfacesRestored: 0,
        }

    })
}

/// The static, initialised exactly once.
pub static AllSurfaces_4: std::sync::OnceLock<AllSurfaces_4_SyncCell<SurfaceMonitorClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_4_get() -> &'static SurfaceMonitorClass {
    &AllSurfaces_4.get_or_init(|| unsafe { __static_init_AllSurfaces_4() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AllSurfaces_4_get_mut() -> &'static mut SurfaceMonitorClass {
    let cell = AllSurfaces_4.get_or_init(|| unsafe { __static_init_AllSurfaces_4() });
    &mut (*(cell as *const AllSurfaces_4_SyncCell<SurfaceMonitorClass> as *mut AllSurfaces_4_SyncCell<SurfaceMonitorClass>)).0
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

unsafe fn __static_init_Map_5() -> Map_5_SyncCell<MouseClass> {
    Map_5_SyncCell(unsafe {  <MouseClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Map_5: std::sync::OnceLock<Map_5_SyncCell<MouseClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Map_5_get() -> &'static MouseClass {
    &Map_5.get_or_init(|| unsafe { __static_init_Map_5() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Map_5_get_mut() -> &'static mut MouseClass {
    let cell = Map_5.get_or_init(|| unsafe { __static_init_Map_5() });
    &mut (*(cell as *const Map_5_SyncCell<MouseClass> as *mut Map_5_SyncCell<MouseClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Theme_6_SyncCell<T>(T);
impl<T> std::ops::Deref for Theme_6_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Theme_6_SyncCell<T> {}
unsafe impl<T> Send for Theme_6_SyncCell<T> {}

unsafe fn __static_init_Theme_6() -> Theme_6_SyncCell<ThemeClass> {
    Theme_6_SyncCell(unsafe {  <ThemeClass>::default()
    })
}

/// The static, initialised exactly once.
pub static Theme_6: std::sync::OnceLock<Theme_6_SyncCell<ThemeClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Theme_6_get() -> &'static ThemeClass {
    &Theme_6.get_or_init(|| unsafe { __static_init_Theme_6() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Theme_6_get_mut() -> &'static mut ThemeClass {
    let cell = Theme_6.get_or_init(|| unsafe { __static_init_Theme_6() });
    &mut (*(cell as *const Theme_6_SyncCell<ThemeClass> as *mut Theme_6_SyncCell<ThemeClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CCPalette_7_SyncCell<T>(T);
impl<T> std::ops::Deref for CCPalette_7_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CCPalette_7_SyncCell<T> {}
unsafe impl<T> Send for CCPalette_7_SyncCell<T> {}

unsafe fn __static_init_CCPalette_7() -> CCPalette_7_SyncCell<PaletteClass> {
    CCPalette_7_SyncCell(unsafe {  <PaletteClass>::default()
    })
}

/// The static, initialised exactly once.
pub static CCPalette_7: std::sync::OnceLock<CCPalette_7_SyncCell<PaletteClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_7_get() -> &'static PaletteClass {
    &CCPalette_7.get_or_init(|| unsafe { __static_init_CCPalette_7() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CCPalette_7_get_mut() -> &'static mut PaletteClass {
    let cell = CCPalette_7.get_or_init(|| unsafe { __static_init_CCPalette_7() });
    &mut (*(cell as *const CCPalette_7_SyncCell<PaletteClass> as *mut CCPalette_7_SyncCell<PaletteClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct CryptRandom_8_SyncCell<T>(T);
impl<T> std::ops::Deref for CryptRandom_8_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for CryptRandom_8_SyncCell<T> {}
unsafe impl<T> Send for CryptRandom_8_SyncCell<T> {}

unsafe fn __static_init_CryptRandom_8() -> CryptRandom_8_SyncCell<RandomStraw> {
    CryptRandom_8_SyncCell(unsafe {  <RandomStraw>::default()
    })
}

/// The static, initialised exactly once.
pub static CryptRandom_8: std::sync::OnceLock<CryptRandom_8_SyncCell<RandomStraw>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn CryptRandom_8_get() -> &'static RandomStraw {
    &CryptRandom_8.get_or_init(|| unsafe { __static_init_CryptRandom_8() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn CryptRandom_8_get_mut() -> &'static mut RandomStraw {
    let cell = CryptRandom_8.get_or_init(|| unsafe { __static_init_CryptRandom_8() });
    &mut (*(cell as *const CryptRandom_8_SyncCell<RandomStraw> as *mut CryptRandom_8_SyncCell<RandomStraw>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Options_9_SyncCell<T>(T);
impl<T> std::ops::Deref for Options_9_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Options_9_SyncCell<T> {}
unsafe impl<T> Send for Options_9_SyncCell<T> {}

unsafe fn __static_init_Options_9() -> Options_9_SyncCell<OptionsClass> {
    Options_9_SyncCell(unsafe {
    {
        let mut __v: OptionsClass = std::mem::zeroed();

        __v
    }

    })
}

/// The static, initialised exactly once.
pub static Options_9: std::sync::OnceLock<Options_9_SyncCell<OptionsClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Options_9_get() -> &'static OptionsClass {
    &Options_9.get_or_init(|| unsafe { __static_init_Options_9() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Options_9_get_mut() -> &'static mut OptionsClass {
    let cell = Options_9.get_or_init(|| unsafe { __static_init_Options_9() });
    &mut (*(cell as *const Options_9_SyncCell<OptionsClass> as *mut Options_9_SyncCell<OptionsClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Keyboard_0_SyncCell<T>(T);
impl<T> std::ops::Deref for Keyboard_0_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Keyboard_0_SyncCell<T> {}
unsafe impl<T> Send for Keyboard_0_SyncCell<T> {}

unsafe fn __static_init_Keyboard_0() -> Keyboard_0_SyncCell<*mut KeyboardClass> {
    Keyboard_0_SyncCell(unsafe {
        (&raw mut (*KeyboardInstance_61_get_mut())
            as *mut KeyboardClass)

    })
}

/// The static, initialised exactly once.
pub static Keyboard_0: std::sync::OnceLock<Keyboard_0_SyncCell<*mut KeyboardClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_0_get() -> &'static *mut KeyboardClass {
    &Keyboard_0.get_or_init(|| unsafe { __static_init_Keyboard_0() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Keyboard_0_get_mut() -> &'static mut *mut KeyboardClass {
    let cell = Keyboard_0.get_or_init(|| unsafe { __static_init_Keyboard_0() });
    &mut (*(cell as *const Keyboard_0_SyncCell<*mut KeyboardClass> as *mut Keyboard_0_SyncCell<*mut KeyboardClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct DDEServer_22_SyncCell<T>(T);
impl<T> std::ops::Deref for DDEServer_22_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for DDEServer_22_SyncCell<T> {}
unsafe impl<T> Send for DDEServer_22_SyncCell<T> {}

unsafe fn __static_init_DDEServer_22() -> DDEServer_22_SyncCell<DDEServerClass> {
    DDEServer_22_SyncCell(unsafe {  <DDEServerClass>::default()
    })
}

/// The static, initialised exactly once.
pub static DDEServer_22: std::sync::OnceLock<DDEServer_22_SyncCell<DDEServerClass>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_22_get() -> &'static DDEServerClass {
    &DDEServer_22.get_or_init(|| unsafe { __static_init_DDEServer_22() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn DDEServer_22_get_mut() -> &'static mut DDEServerClass {
    let cell = DDEServer_22.get_or_init(|| unsafe { __static_init_DDEServer_22() });
    &mut (*(cell as *const DDEServer_22_SyncCell<DDEServerClass> as *mut DDEServer_22_SyncCell<DDEServerClass>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct TickCount_10_SyncCell<T>(T);
impl<T> std::ops::Deref for TickCount_10_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for TickCount_10_SyncCell<T> {}
unsafe impl<T> Send for TickCount_10_SyncCell<T> {}

unsafe fn __static_init_TickCount_10() -> TickCount_10_SyncCell<u32> {
    TickCount_10_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static TickCount_10: std::sync::OnceLock<TickCount_10_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn TickCount_10_get() -> &'static u32 {
    &TickCount_10.get_or_init(|| unsafe { __static_init_TickCount_10() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn TickCount_10_get_mut() -> &'static mut u32 {
    let cell = TickCount_10.get_or_init(|| unsafe { __static_init_TickCount_10() });
    &mut (*(cell as *const TickCount_10_SyncCell<u32> as *mut TickCount_10_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RequiredCD_11_SyncCell<T>(T);
impl<T> std::ops::Deref for RequiredCD_11_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RequiredCD_11_SyncCell<T> {}
unsafe impl<T> Send for RequiredCD_11_SyncCell<T> {}

unsafe fn __static_init_RequiredCD_11() -> RequiredCD_11_SyncCell<i32> {
    RequiredCD_11_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static RequiredCD_11: std::sync::OnceLock<RequiredCD_11_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_11_get() -> &'static i32 {
    &RequiredCD_11.get_or_init(|| unsafe { __static_init_RequiredCD_11() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RequiredCD_11_get_mut() -> &'static mut i32 {
    let cell = RequiredCD_11.get_or_init(|| unsafe { __static_init_RequiredCD_11() });
    &mut (*(cell as *const RequiredCD_11_SyncCell<i32> as *mut RequiredCD_11_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct RunningAsDLL_12_SyncCell<T>(T);
impl<T> std::ops::Deref for RunningAsDLL_12_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for RunningAsDLL_12_SyncCell<T> {}
unsafe impl<T> Send for RunningAsDLL_12_SyncCell<T> {}

unsafe fn __static_init_RunningAsDLL_12() -> RunningAsDLL_12_SyncCell<i32> {
    RunningAsDLL_12_SyncCell(unsafe {  0_i32
    })
}

/// The static, initialised exactly once.
pub static RunningAsDLL_12: std::sync::OnceLock<RunningAsDLL_12_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_12_get() -> &'static i32 {
    &RunningAsDLL_12.get_or_init(|| unsafe { __static_init_RunningAsDLL_12() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn RunningAsDLL_12_get_mut() -> &'static mut i32 {
    let cell = RunningAsDLL_12.get_or_init(|| unsafe { __static_init_RunningAsDLL_12() });
    &mut (*(cell as *const RunningAsDLL_12_SyncCell<i32> as *mut RunningAsDLL_12_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct AntsEnabled_13_SyncCell<T>(T);
impl<T> std::ops::Deref for AntsEnabled_13_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for AntsEnabled_13_SyncCell<T> {}
unsafe impl<T> Send for AntsEnabled_13_SyncCell<T> {}

unsafe fn __static_init_AntsEnabled_13() -> AntsEnabled_13_SyncCell<bool> {
    AntsEnabled_13_SyncCell(unsafe {  false
    })
}

/// The static, initialised exactly once.
pub static AntsEnabled_13: std::sync::OnceLock<AntsEnabled_13_SyncCell<bool>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn AntsEnabled_13_get() -> &'static bool {
    &AntsEnabled_13.get_or_init(|| unsafe { __static_init_AntsEnabled_13() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn AntsEnabled_13_get_mut() -> &'static mut bool {
    let cell = AntsEnabled_13.get_or_init(|| unsafe { __static_init_AntsEnabled_13() });
    &mut (*(cell as *const AntsEnabled_13_SyncCell<bool> as *mut AntsEnabled_13_SyncCell<bool>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct MenuList_15_SyncCell<T>(T);
impl<T> std::ops::Deref for MenuList_15_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for MenuList_15_SyncCell<T> {}
unsafe impl<T> Send for MenuList_15_SyncCell<T> {}

unsafe fn __static_init_MenuList_15() -> MenuList_15_SyncCell<[[i32; 8]; 8]> {
    MenuList_15_SyncCell(unsafe {  [[0_i32; 8]; 8]
    })
}

/// The static, initialised exactly once.
pub static MenuList_15: std::sync::OnceLock<MenuList_15_SyncCell<[[i32; 8]; 8]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn MenuList_15_get() -> &'static [[i32; 8]; 8] {
    &MenuList_15.get_or_init(|| unsafe { __static_init_MenuList_15() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn MenuList_15_get_mut() -> &'static mut [[i32; 8]; 8] {
    let cell = MenuList_15.get_or_init(|| unsafe { __static_init_MenuList_15() });
    &mut (*(cell as *const MenuList_15_SyncCell<[[i32; 8]; 8]> as *mut MenuList_15_SyncCell<[[i32; 8]; 8]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WindowList_16_SyncCell<T>(T);
impl<T> std::ops::Deref for WindowList_16_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WindowList_16_SyncCell<T> {}
unsafe impl<T> Send for WindowList_16_SyncCell<T> {}

unsafe fn __static_init_WindowList_16() -> WindowList_16_SyncCell<[[i32; 9]; 9]> {
    WindowList_16_SyncCell(unsafe {  [[0_i32; 9]; 9]
    })
}

/// The static, initialised exactly once.
pub static WindowList_16: std::sync::OnceLock<WindowList_16_SyncCell<[[i32; 9]; 9]>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WindowList_16_get() -> &'static [[i32; 9]; 9] {
    &WindowList_16.get_or_init(|| unsafe { __static_init_WindowList_16() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WindowList_16_get_mut() -> &'static mut [[i32; 9]; 9] {
    let cell = WindowList_16.get_or_init(|| unsafe { __static_init_WindowList_16() });
    &mut (*(cell as *const WindowList_16_SyncCell<[[i32; 9]; 9]> as *mut WindowList_16_SyncCell<[[i32; 9]; 9]>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinX_17_SyncCell<T>(T);
impl<T> std::ops::Deref for WinX_17_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinX_17_SyncCell<T> {}
unsafe impl<T> Send for WinX_17_SyncCell<T> {}

unsafe fn __static_init_WinX_17() -> WinX_17_SyncCell<u32> {
    WinX_17_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static WinX_17: std::sync::OnceLock<WinX_17_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinX_17_get() -> &'static u32 {
    &WinX_17.get_or_init(|| unsafe { __static_init_WinX_17() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinX_17_get_mut() -> &'static mut u32 {
    let cell = WinX_17.get_or_init(|| unsafe { __static_init_WinX_17() });
    &mut (*(cell as *const WinX_17_SyncCell<u32> as *mut WinX_17_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct WinY_18_SyncCell<T>(T);
impl<T> std::ops::Deref for WinY_18_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for WinY_18_SyncCell<T> {}
unsafe impl<T> Send for WinY_18_SyncCell<T> {}

unsafe fn __static_init_WinY_18() -> WinY_18_SyncCell<u32> {
    WinY_18_SyncCell(unsafe {  0_u32
    })
}

/// The static, initialised exactly once.
pub static WinY_18: std::sync::OnceLock<WinY_18_SyncCell<u32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn WinY_18_get() -> &'static u32 {
    &WinY_18.get_or_init(|| unsafe { __static_init_WinY_18() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn WinY_18_get_mut() -> &'static mut u32 {
    let cell = WinY_18.get_or_init(|| unsafe { __static_init_WinY_18() });
    &mut (*(cell as *const WinY_18_SyncCell<u32> as *mut WinY_18_SyncCell<u32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontWidth_19_SyncCell<T>(T);
impl<T> std::ops::Deref for FontWidth_19_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontWidth_19_SyncCell<T> {}
unsafe impl<T> Send for FontWidth_19_SyncCell<T> {}

unsafe fn __static_init_FontWidth_19() -> FontWidth_19_SyncCell<i32> {
    FontWidth_19_SyncCell(unsafe {  8
    })
}

/// The static, initialised exactly once.
pub static FontWidth_19: std::sync::OnceLock<FontWidth_19_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontWidth_19_get() -> &'static i32 {
    &FontWidth_19.get_or_init(|| unsafe { __static_init_FontWidth_19() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontWidth_19_get_mut() -> &'static mut i32 {
    let cell = FontWidth_19.get_or_init(|| unsafe { __static_init_FontWidth_19() });
    &mut (*(cell as *const FontWidth_19_SyncCell<i32> as *mut FontWidth_19_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontHeight_20_SyncCell<T>(T);
impl<T> std::ops::Deref for FontHeight_20_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontHeight_20_SyncCell<T> {}
unsafe impl<T> Send for FontHeight_20_SyncCell<T> {}

unsafe fn __static_init_FontHeight_20() -> FontHeight_20_SyncCell<i32> {
    FontHeight_20_SyncCell(unsafe {  8
    })
}

/// The static, initialised exactly once.
pub static FontHeight_20: std::sync::OnceLock<FontHeight_20_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_20_get() -> &'static i32 {
    &FontHeight_20.get_or_init(|| unsafe { __static_init_FontHeight_20() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontHeight_20_get_mut() -> &'static mut i32 {
    let cell = FontHeight_20.get_or_init(|| unsafe { __static_init_FontHeight_20() });
    &mut (*(cell as *const FontHeight_20_SyncCell<i32> as *mut FontHeight_20_SyncCell<i32>)).0
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct FontYSpacing_21_SyncCell<T>(T);
impl<T> std::ops::Deref for FontYSpacing_21_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for FontYSpacing_21_SyncCell<T> {}
unsafe impl<T> Send for FontYSpacing_21_SyncCell<T> {}

unsafe fn __static_init_FontYSpacing_21() -> FontYSpacing_21_SyncCell<i32> {
    FontYSpacing_21_SyncCell(unsafe {  2
    })
}

/// The static, initialised exactly once.
pub static FontYSpacing_21: std::sync::OnceLock<FontYSpacing_21_SyncCell<i32>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_21_get() -> &'static i32 {
    &FontYSpacing_21.get_or_init(|| unsafe { __static_init_FontYSpacing_21() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn FontYSpacing_21_get_mut() -> &'static mut i32 {
    let cell = FontYSpacing_21.get_or_init(|| unsafe { __static_init_FontYSpacing_21() });
    &mut (*(cell as *const FontYSpacing_21_SyncCell<i32> as *mut FontYSpacing_21_SyncCell<i32>)).0
}
pub unsafe fn Record_Plain_62(
    mut ch: i32,
    mut x: i32,
    mut y: i32,
    mut fore: u32,
    mut back: u32,
    mut flag: u32,
) {
    if (((*Record_57_get_mut()).PlainCalls) < (64)) {
        let mut p: *mut CNC_Menus_Plain =
            (&mut (*Record_57_get_mut()).Plain
                [((*Record_57_get_mut()).PlainCalls) as usize]
                as *mut CNC_Menus_Plain);
        (*p).ch = ch;
        (*p).x = x;
        (*p).y = y;
        (*p).fore = (fore as i32);
        (*p).back = (back as i32);
        (*p).flag = (flag as i32);
    }
    (*Record_57_get_mut())
        .PlainCalls
        .postfix_inc();
}
pub unsafe fn Record_Fancy_63(
    mut text: i32,
    mut x: i32,
    mut y: i32,
    mut color: i32,
    mut back: u32,
    mut flag: u32,
) {
    if (((*Record_57_get_mut()).FancyCalls) < (16)) {
        let mut f: *mut CNC_Menus_Fancy =
            (&mut (*Record_57_get_mut()).Fancy
                [((*Record_57_get_mut()).FancyCalls) as usize]
                as *mut CNC_Menus_Fancy);
        (*f).text = text;
        (*f).x = x;
        (*f).y = y;
        (*f).color = color;
        (*f).back = (back as i32);
        (*f).flag = (flag as i32);
    }
    (*Record_57_get_mut())
        .FancyCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Toggle_26(mut on: i32, mut id: u32) {
    if (((*Record_57_get_mut()).ToggleCalls) < (32)) {
        (*Record_57_get_mut()).Toggle
            [((*Record_57_get_mut()).ToggleCalls) as usize]
            .on = on;
        (*Record_57_get_mut()).Toggle
            [((*Record_57_get_mut()).ToggleCalls) as usize]
            .id = (id as i32);
    }
    (*Record_57_get_mut())
        .ToggleCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_AddTail_24(
    mut this_kind: i32,
    mut this_id: i32,
    mut this_x: i32,
    mut this_y: i32,
    mut this_w: i32,
    mut this_h: i32,
    mut list_kind: i32,
    mut list_id: i32,
    mut list_x: i32,
    mut list_y: i32,
    mut list_w: i32,
    mut list_h: i32,
) {
    if (((*Record_57_get_mut()).AddTailCalls) < (16)) {
        let mut a: *mut CNC_Menus_AddTail =
            (&mut (*Record_57_get_mut()).AddTail
                [((*Record_57_get_mut()).AddTailCalls)
                    as usize] as *mut CNC_Menus_AddTail);
        (*a).this_kind = this_kind;
        (*a).this_id = this_id;
        (*a).this_x = this_x;
        (*a).this_y = this_y;
        (*a).this_w = this_w;
        (*a).this_h = this_h;
        (*a).list_kind = list_kind;
        (*a).list_id = list_id;
        (*a).list_x = list_x;
        (*a).list_y = list_y;
        (*a).list_w = list_w;
        (*a).list_h = list_h;
    }
    (*Record_57_get_mut())
        .AddTailCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Text_64(mut id: i32) {
    if (((*Record_57_get_mut()).TextCalls) < (32)) {
        (*Record_57_get_mut()).TextID
            [((*Record_57_get_mut()).TextCalls) as usize] = id;
    }
    (*Record_57_get_mut())
        .TextCalls
        .postfix_inc();
}
pub unsafe fn CNC_Record_Input_65(mut key: i32) {
    if (((*Record_57_get_mut()).InputCalls) < (32)) {
        (*Record_57_get_mut()).InputKeys
            [((*Record_57_get_mut()).InputCalls) as usize] =
            key;
    }
    (*Record_57_get_mut())
        .InputCalls
        .postfix_inc();
}
pub unsafe fn CNC_Next_Input_25() -> i32 {
    let mut key: i32 = 0;
    if ((*InputHead_59_get_mut())
        < (*InputTail_60_get_mut()))
    {
        key = (*InputQueue_58_get_mut())
            [((*InputHead_59_get_mut()) % (64)) as usize];
        (*InputHead_59_get_mut()).postfix_inc();
    }
    (unsafe { CNC_Record_Input_65(key) });
    return (key);
}
impl KeyboardClass {
pub unsafe fn Get(this: *mut Self) -> i32 {
        (*Record_57_get_mut())
            .KeyboardGets
            .postfix_inc();
        let mut key: i32 = 0;
        if ((*InputHead_59_get_mut())
            < (*InputTail_60_get_mut()))
        {
            key = (*InputQueue_58_get_mut())
                [((*InputHead_59_get_mut()) % (64)) as usize];
            (*InputHead_59_get_mut()).postfix_inc();
        }
        return (key);
    }
pub unsafe fn Check(this: *mut Self) -> i32 {
        (*Record_57_get_mut())
            .KeyboardChecks
            .postfix_inc();
        return (((*InputHead_59_get_mut())
            < (*InputTail_60_get_mut()))
            as i32);
    }
pub unsafe fn To_ASCII(this: *mut Self, mut key: i32) -> i32 {
        (*Record_57_get_mut()).KeyboardAscii = ((key) & (255));
        return ((key) & (255));
    }
pub unsafe fn Clear(this: *mut Self) {
        (*Record_57_get_mut())
            .KeyboardClears
            .postfix_inc();
    }
pub unsafe fn Down(this: *mut Self, mut _a0: i32) -> i32 {
        (*Record_57_get_mut())
            .KeyboardDownds
            .postfix_inc();
        return (0);
    }
}

impl MouseClass {
    pub unsafe fn Flag_To_Redraw(this: *mut Self, mut _a0: bool) {
        (*Record_57_get_mut())
            .MapFlagCalls
            .postfix_inc();
    }
}
impl ThemeClass {
    pub unsafe fn Play_Song(this: *mut Self, mut index: i32) -> i32 {
        if (((*Record_57_get_mut()).ThemeCalls) < (8)) {
            (*Record_57_get_mut()).ThemeSong
                [((*Record_57_get_mut()).ThemeCalls)
                    as usize] = index;
        }
        (*Record_57_get_mut())
            .ThemeCalls
            .postfix_inc();
        return (0);
    }
}
impl PaletteClass {
    pub unsafe fn Set(this: *mut Self) {
        (*Record_57_get_mut())
            .PaletteSets
            .postfix_inc();
    }
}
impl RandomStraw {
    pub unsafe fn Seed_Byte(this: *mut Self, mut seed: c_char) {
        if (((*Record_57_get_mut()).CryptCalls) < (8)) {
            (*Record_57_get_mut()).CryptSeed
                [((*Record_57_get_mut()).CryptCalls)
                    as usize] = ((seed as u8) as i32);
        }
        (*Record_57_get_mut())
            .CryptCalls
            .postfix_inc();
    }
}
impl OptionsClass {
    pub unsafe fn Set_Score_Volume(this: *mut Self, mut volume: fixed, mut _a1: bool) {
        (*Record_57_get_mut()).ScoreVolumeValue =
            (unsafe { fixed::to_i32(&raw const volume) });
        (*Record_57_get_mut())
            .ScoreVolumeSets
            .postfix_inc();
    }
}
pub unsafe fn Set_Logic_Page_43(_a0: *mut GraphicViewPortClass) {
    (*Record_57_get_mut())
        .LogicPageSets
        .postfix_inc();
}
pub unsafe fn Hide_Mouse_33() {
    (*Record_57_get_mut())
        .HideMouse
        .postfix_inc();
}
pub unsafe fn Show_Mouse_36() {
    (*Record_57_get_mut())
        .ShowMouse
        .postfix_inc();
}
pub unsafe fn Delay_35(mut _a0: i32) {
    (*Record_57_get_mut())
        .Delays
        .postfix_inc();
}
pub unsafe fn Call_Back_46() {
    (*Record_57_get_mut())
        .CallBacks
        .postfix_inc();
}
pub unsafe fn Change_Window_44(mut windnum: i32) -> i32 {
    if (((*Record_57_get_mut()).ChangeWindowCalls) < (8)) {
        (*Record_57_get_mut()).ChangeWindow
            [((*Record_57_get_mut()).ChangeWindowCalls)
                as usize] = windnum;
    }
    (*Record_57_get_mut())
        .ChangeWindowCalls
        .postfix_inc();
    return (0);
}
pub unsafe fn Window_Box_45(mut windnum: i32, mut style: BoxStyleEnum) {
    if (((*Record_57_get_mut()).BoxCalls) < (8)) {
        (*Record_57_get_mut()).BoxWindow
            [((*Record_57_get_mut()).BoxCalls) as usize] =
            windnum;
        (*Record_57_get_mut()).BoxStyle
            [((*Record_57_get_mut()).BoxCalls) as usize] =
            (style as i32);
    }
    (*Record_57_get_mut())
        .BoxCalls
        .postfix_inc();
}
pub unsafe fn Load_Title_Page_53(mut _a0: bool) {
    (*Record_57_get_mut())
        .LoadTitle
        .postfix_inc();
}
pub unsafe fn GetSystemTime_56(mut time: *mut SYSTEMTIME) {
    if !(time).is_null() {
        (*time).wMilliseconds = 0_u16;
    }
}
pub unsafe fn Version_Name_55() -> *const c_char {
    return (c"V1.000").as_ptr();
}
pub unsafe fn Force_CD_Available_51(mut cd: i32) -> bool {
    (*Record_57_get_mut()).ForceCDArg = cd;
    (*Record_57_get_mut())
        .ForceCDCalls
        .postfix_inc();
    return (true);
}
pub unsafe fn Expansion_CS_Present_50() -> bool {
    return (((*Record_57_get_mut()).Expansions) != (0));
}
pub unsafe fn Plain_Text_Print_34(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut fore: u32,
    mut back: u32,
    mut flag: u16,
) {
    let mut ch: i32 = if ((!(text).is_null()) && ((*text.offset((0) as isize)) != 0)) {
        (((*text.offset((0) as isize)) as u8) as i32)
    } else {
        0
    };
    (unsafe { Record_Plain_62(ch, x, y, fore, back, (flag as u32)) });
}
pub unsafe fn Fancy_Text_Print_54(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
    mut _a6: *const c_char,
) {
    let mut ch: i32 = if ((!(text).is_null()) && ((*text.offset((0) as isize)) != 0)) {
        (((*text.offset((0) as isize)) as u8) as i32)
    } else {
        0
    };
    let mut color: i32 = if !(fore).is_null() {
        ((*fore).Color as i32)
    } else {
        0
    };
    (unsafe { Record_Fancy_63(ch, x, y, color, back, (flag as u32)) });
}
pub unsafe fn Fancy_Text_Print_52(
    mut text: *const c_char,
    mut x: i32,
    mut y: i32,
    mut fore: *mut RemapControlType,
    mut back: u32,
    mut flag: u16,
) {
    let mut ch: i32 = if ((!(text).is_null()) && ((*text.offset((0) as isize)) != 0)) {
        (((*text.offset((0) as isize)) as u8) as i32)
    } else {
        0
    };
    let mut color: i32 = if !(fore).is_null() {
        ((*fore).Color as i32)
    } else {
        0
    };
    (unsafe { Record_Fancy_63(ch, x, y, color, back, (flag as u32)) });
}
pub unsafe fn String_Pixel_Width_27(mut text: *const c_char) -> i32 {
    (*Record_57_get_mut())
        .StringWidthCalls
        .postfix_inc();
    return (if !(text).is_null() {
        (((6_usize).wrapping_mul(cnc_strlen(text))) as i32)
    } else {
        0
    });
}
pub unsafe fn Text_String_28(mut text: i32) -> *const c_char {
    (unsafe { CNC_Record_Text_64(text) });
    return (c"T").as_ptr();
}
pub unsafe fn Get_Mouse_X_41() -> i32 {
    return ((*Record_57_get_mut()).MouseX);
}
pub unsafe fn Get_Mouse_Y_40() -> i32 {
    return ((*Record_57_get_mut()).MouseY);
}
impl DDEServerClass {
    pub unsafe fn Get_MPlayer_Game_Info(this: *mut Self) -> *mut c_char {
        (*Record_57_get_mut())
            .DdeCalls
            .postfix_inc();
        return std::ptr::null_mut();
    }
}
/// `Send + Sync` wrapper for a lowered C++ static's value. See
/// `fix_static_lazy_cells`.
#[allow(non_camel_case_types)]
struct Scheme_66_SyncCell<T>(T);
impl<T> std::ops::Deref for Scheme_66_SyncCell<T> {
    type Target = T;
    fn deref(&self) -> &T { &self.0 }
}
unsafe impl<T> Sync for Scheme_66_SyncCell<T> {}
unsafe impl<T> Send for Scheme_66_SyncCell<T> {}

unsafe fn __static_init_Scheme_66() -> Scheme_66_SyncCell<RemapControlType> {
    Scheme_66_SyncCell(unsafe {
        RemapControlType {
            BrightColor: 15_u8,
            Color: 0_u8,
        }

    })
}

/// The static, initialised exactly once.
pub static Scheme_66: std::sync::OnceLock<Scheme_66_SyncCell<RemapControlType>> = std::sync::OnceLock::new();

/// Accessor: hands out `&T` so every read site keeps its shape.
#[allow(non_snake_case)]
pub unsafe fn Scheme_66_get() -> &'static RemapControlType {
    &Scheme_66.get_or_init(|| unsafe { __static_init_Scheme_66() }).0
}

/// `&mut` accessor for the sites cpp2rust lowered through
/// `LazyCell::force_mut`. See the note on the cast in
/// `fix_static_lazy_cells`.
#[allow(non_snake_case)]
pub unsafe fn Scheme_66_get_mut() -> &'static mut RemapControlType {
    let cell = Scheme_66.get_or_init(|| unsafe { __static_init_Scheme_66() });
    &mut (*(cell as *const Scheme_66_SyncCell<RemapControlType> as *mut Scheme_66_SyncCell<RemapControlType>)).0
}

pub unsafe fn CNC_Menus_Record_Reset_67() {
    {
        let mut byte_0 = ((&raw mut (*Record_57_get_mut())
            as *mut CNC_Menus_Record) as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<CNC_Menus_Record>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((&raw mut (*Record_57_get_mut())
            as *mut CNC_Menus_Record) as *mut c_void)
    };
    (*InputHead_59_get_mut()) = 0;
    (*InputTail_60_get_mut()) = 0;
    {
        let mut byte_0 = ((*MenuList_15_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 8]; 8]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*MenuList_15_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    {
        let mut byte_0 = ((*WindowList_16_get_mut()).as_mut_ptr()
            as *mut c_void) as *mut u8;
        for offset in 0..::std::mem::size_of::<[[i32; 9]; 9]>() {
            *byte_0.offset(offset as isize) = 0 as u8;
        }
        ((*WindowList_16_get_mut()).as_mut_ptr()
            as *mut c_void)
    };
    (*WinX_17_get_mut()) = 0_u32;
    (*WinY_18_get_mut()) = 0_u32;
    (*FontWidth_19_get_mut()) = 8;
    (*FontHeight_20_get_mut()) = 8;
    (*FontYSpacing_21_get_mut()) = 2;
    (*TickCount_10_get_mut()) = 0_u32;
    (*RequiredCD_11_get_mut()) = 0;
    (*RunningAsDLL_12_get_mut()) = 0;
    (*AntsEnabled_13_get_mut()) = false;
    (*Options_9_get_mut()).ScoreVolume = {
        let mut __v: fixed = std::mem::zeroed();
        fixed::construct_1(&raw mut __v, 0);
        __v
    };
    (*AllSurfaces_4_get_mut()).SurfacesRestored = 0;
    (*KeyboardInstance_61_get_mut()).MouseQX = 0;
    (*KeyboardInstance_61_get_mut()).MouseQY = 0;
}
pub unsafe fn CNC_Menus_Record_Get_68() -> *const CNC_Menus_Record {
    return (&raw mut (*Record_57_get_mut())
        as *mut CNC_Menus_Record)
        .cast_const();
}
pub unsafe fn CNC_Menus_Push_Input_69(mut key: i32) {
    (*InputQueue_58_get_mut())
        [((*InputTail_60_get_mut()) % (64)) as usize] = key;
    (*InputTail_60_get_mut()).postfix_inc();
}
pub unsafe fn CNC_Menus_Set_Mouse_70(mut x: i32, mut y: i32) {
    (*Record_57_get_mut()).MouseX = x;
    (*Record_57_get_mut()).MouseY = y;
    (*KeyboardInstance_61_get_mut()).MouseQX = x;
    (*KeyboardInstance_61_get_mut()).MouseQY = y;
}
pub unsafe fn CNC_Menus_Set_Expansions_71(mut on: i32) {
    (*Record_57_get_mut()).Expansions =
        if (on != 0) { 1 } else { 0 };
}
pub unsafe fn CNC_Menus_Set_Running_As_DLL_72(mut on: i32) {
    (*RunningAsDLL_12_get_mut()) =
        if (on != 0) { 1 } else { 0 };
}
pub unsafe fn CNC_Menus_Set_Required_CD_73(mut cd: i32) {
    (*RequiredCD_11_get_mut()) = cd;
}
pub unsafe fn CNC_Menus_Set_Options_Volume_74(mut volume: i32) {
    (*Options_9_get_mut()).ScoreVolume = {
        let mut __v: fixed = std::mem::zeroed();
        fixed::construct_1(&raw mut __v, volume);
        __v
    };
}
pub unsafe fn __cpp2rust_init_globals() {
    *UnknownKey_14_get();
    *MenuUpdate_29_get();
    *MenuSkip_30_get();
    *Record_57_get();
    *InputQueue_58_get();
    *InputHead_59_get();
    *InputTail_60_get();
    *KeyboardInstance_61_get();
    *SeenBuff_1_get();
    *HidPage_2_get();
    *SeenPage_3_get();
    *AllSurfaces_4_get();
    *Map_5_get();
    *Theme_6_get();
    *CCPalette_7_get();
    *CryptRandom_8_get();
    *Options_9_get();
    *Keyboard_0_get();
    *DDEServer_22_get();
    *TickCount_10_get();
    *RequiredCD_11_get();
    *RunningAsDLL_12_get();
    *AntsEnabled_13_get();
    *MenuList_15_get();
    *WindowList_16_get();
    *WinX_17_get();
    *WinY_18_get();
    *FontWidth_19_get();
    *FontHeight_20_get();
    *FontYSpacing_21_get();
    *Scheme_66_get();
}

pub unsafe fn cnc_menus_impl_reset() { CNC_Menus_Record_Reset_67() }
pub unsafe fn cnc_menus_impl_record() -> *const CNC_Menus_Record { CNC_Menus_Record_Get_68() }
pub unsafe fn cnc_menus_impl_push_input(key: i32) { CNC_Menus_Push_Input_69(key) }
pub unsafe fn cnc_menus_impl_set_mouse(x: i32, y: i32) { CNC_Menus_Set_Mouse_70(x, y) }
pub unsafe fn cnc_menus_impl_set_expansions(on: i32) { CNC_Menus_Set_Expansions_71(on) }
pub unsafe fn cnc_menus_impl_set_running_as_dll(on: i32) { CNC_Menus_Set_Running_As_DLL_72(on) }
pub unsafe fn cnc_menus_impl_set_required_cd(cd: i32) { CNC_Menus_Set_Required_CD_73(cd) }
pub unsafe fn cnc_menus_impl_set_options_volume(volume: i32) { CNC_Menus_Set_Options_Volume_74(volume) }
pub unsafe fn cnc_menus_impl_setup_menu(menu: i32, text: *mut *const c_char, field: u32, index: i32, skip: i32) { Setup_Menu_38(menu, text, field, index, skip) }
pub unsafe fn cnc_menus_impl_check_menu(menu: i32, text: *mut *const c_char, selection: *mut c_char, field: i32, index: i32) -> i32 { Check_Menu_39(menu, text, selection, field, index) }
pub unsafe fn cnc_menus_impl_do_menu(text: *mut *const c_char) -> i32 { Do_Menu_42(text, false) }
pub unsafe fn cnc_menus_impl_main_menu(timeout: u32) -> i32 { Main_Menu_47(timeout) }
pub unsafe fn cnc_menus_impl_select(select: i32, bitfield: u32, index: i32) -> i32 { Select_To_Entry_31(select, bitfield, index) }
pub unsafe fn cnc_menus_impl_coords(x: i32, y: i32, inx1: i32, iny1: i32, inx2: i32, iny2: i32) -> i32 { Coordinates_In_Region_37(x, y, inx1, iny1, inx2, iny2) }
pub unsafe fn cnc_menus_impl_flash(text: *const c_char, x: i32, y: i32, nfgc: u32, hfgc: u32, bgc: u32) { Flash_Line_32(text, x, y, nfgc, hfgc, bgc) }
pub unsafe fn cnc_menus_tick_count_mut() -> &'static mut u32 { TickCount_10_get_mut() }
pub unsafe fn cnc_menus_win_x_mut() -> &'static mut u32 { WinX_17_get_mut() }
pub unsafe fn cnc_menus_win_y_mut() -> &'static mut u32 { WinY_18_get_mut() }
pub unsafe fn cnc_menus_font_width_mut() -> &'static mut i32 { FontWidth_19_get_mut() }
pub unsafe fn cnc_menus_font_height_mut() -> &'static mut i32 { FontHeight_20_get_mut() }
pub unsafe fn cnc_menus_font_spacing_mut() -> &'static mut i32 { FontYSpacing_21_get_mut() }
pub unsafe fn cnc_menus_menu_list_mut() -> &'static mut [[i32; 8]; 8] { MenuList_15_get_mut() }
pub unsafe fn cnc_menus_window_list_mut() -> &'static mut [[i32; 9]; 9] { WindowList_16_get_mut() }
pub unsafe fn cnc_menus_unknown_key_mut() -> &'static mut i32 { UnknownKey_14_get_mut() }
